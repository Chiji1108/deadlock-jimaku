// 仕事ごとの口（/v2。DESIGN.md 17.4）。アプリは「何をしてほしいか」を送り、モデルと頼み方は Worker が決める（tasks.ts）。
// 断り方は、どの口も同じ（`refuse`）。使う人は、匿名サインインのセッション（0.14 まではベータのコード）で見分ける（auth.ts）

import { Hono } from "hono";
import { eq, sql } from "drizzle-orm";
import { betaClosed, betaMinVersion, betaProviders, betaRelayKeys, network, reserveBeta, settleBeta, type Work } from "./beta";
import { bearerUser } from "./auth";
import { appVersion, day, olderThan, refusal, seen, todayUsd, USER_DAILY_USD, type User } from "./db";
import { language } from "./lang";
import { tokensOf } from "./price";
import { betaGrants, sharedWords } from "./schema";
import { openrouterUsd, parsed, sent, usdOf, type App, type Ctx } from "./relay";
import { allTasks, MAX_TRANSLATION_TOKENS, openTasks, taskOf, type Model, type TaskName } from "./tasks";
import { chat, openrouter, perplexity, qwen, wait } from "./upstream";

export const v2 = new Hono<App>();

/**
 * 断る理由。アプリは、理由ごとに続け方を決める:
 * `unknown`（知らない人。切れたセッション、ないコード）、`revoked`（止められた）、`limit`（今日の上限）、`outdated`（この版のアプリには、もう答えない）は、
 * どの仕事も同じに断られるので、サーバーを使わない作り方に替える。`stopped`（この仕事を止めている）は、その工程だけ。
 * `busy`（混んでいる）は、その 1 回だけ
 */
type Refusal = "unknown" | "revoked" | "limit" | "outdated" | "stopped" | "busy";

const STATUS = { unknown: 401, revoked: 403, limit: 403, outdated: 403, stopped: 403, busy: 429 } as const;

/** 理由はヘッダーにも載せる（WebSocket のクライアントは、断られたときの本文を読みきれるとは限らない） */
const refuse = (c: Ctx, error: Refusal) => c.json({ error }, STATUS[error], { "X-Refusal": error });

/**
 * その人の状態。アプリは動いていない字幕を始めるときに、これで確かめる。答えるのは、今頼める仕事、
 * 中継する会社（/v1。仕事の口に移し終えたらなくなる）、今日の残り（0〜1）
 */
export async function status(c: Ctx) {
  const user = await bearerUser(c.env, c.var.db, c.req.raw);
  if (!user) return refuse(c, "unknown");
  const now = Date.now();
  // 覚えられなくても、答えは返す（アプリは、答えが来ないと字幕を始めない）
  const version = appVersion(c.req.header("User-Agent"));
  const noted = seen(c.var.db, user.id, version, now);
  c.executionCtx.waitUntil(noted.catch((e: unknown) => console.error("seen", e)));
  const error = refusal(user, now);
  if (error) return refuse(c, error);
  // 古い版は、字幕を始めるときのこの確かめで断る（版を伝えない 0.9.6 までは、どの版より古い）
  const min = await betaMinVersion(c.var.db);
  if (min && (version === null || olderThan(version, min))) return refuse(c, "outdated");
  const all = await betaProviders(c.var.db, c.env);
  // 中継する会社として答えるのは、/v1 にある 2 社だけ（古い版のアプリは、知らない名前があると答えを読めない）
  const providers = all.filter((p) => p === "qwen" || p === "openrouter");
  const remaining = Math.max(1 - todayUsd(user, now) / (user.dailyLimitUsd ?? USER_DAILY_USD), 0);
  return c.json({ tasks: await openTasks(c.var.db, all), providers, remaining });
}

v2.get("/status", status);

/**
 * 仕事ごとの、今のモデル（名前と、画面に出す言い方）。サインインは要らない: どのモデルに送るかは、サーバーを使うと決める前の人にも見せる。
 * アプリは、同じモデルを知っていれば、その正確さと速さを出す。LP の測定結果のページも、ブラウザから読んで印を付けるので、
 * この口だけ、どのサイトからも読めるようにする（誰でも読める中身で、誰かを見分けない）
 */
v2.get("/models", async (c) => {
  const all = await allTasks(c.var.db);
  const models = Object.fromEntries(all.map((t) => [t.task, { id: t.id, label: t.model.label }]));
  return c.json(models, 200, { "Access-Control-Allow-Origin": "*" });
});

/** 仕事を頼める人。頼めなければ、断る答え。上限は、送る直前に額を先に足して確かめる（`reserveBeta`） */
async function asker(c: Ctx): Promise<User | Response> {
  const user = await bearerUser(c.env, c.var.db, c.req.raw);
  if (!user) return refuse(c, "unknown");
  const error = refusal(user, Date.now());
  if (error) return refuse(c, error);
  const { success } = await c.env.CODE_RATE.limit({ key: user.id });
  return success ? user : refuse(c, "busy");
}

/** その仕事のモデルと、開発者のキー（使う順）、費用の内訳に数える名前。止めているか、その会社のキーがなければ undefined */
async function worker<T extends TaskName>(c: Ctx, name: T) {
  const { id, model, enabled } = await taskOf(c.var.db, name);
  const closed = !enabled || (await betaClosed(c.var.db));
  const keys = closed ? [] : await betaRelayKeys(c.var.db, c.env, model.provider, c.env.SHARE_KEY);
  return keys.length > 0 ? { model, keys, work: { task: name, model: id } satisfies Work } : undefined;
}

/**
 * 外に 1 回頼んで、答えを返す。送る前に、かかりそうな額（多めの見積もり）を先に足し、応答のあとに実際の額に直す。
 * 外の不調（開発者のキーが使えない、残高がないなど）は、利用者には関係がないので、中身を返さない
 */
async function asked(
  c: Ctx,
  user: User,
  work: Work,
  estimate: number,
  send: () => Promise<Response | undefined>,
  usd: (answer: Record<string, unknown>) => number | undefined,
): Promise<Record<string, unknown> | Response> {
  const now = Date.now();
  if (!(await reserveBeta(c.var.db, user.id, estimate, now))) return refuse(c, "limit");
  const settle = (actual: number) => c.executionCtx.waitUntil(settleBeta(c.var.db, user.id, work, estimate, actual, now));
  const res = await send();
  if (!res?.ok) {
    settle(0);
    return res?.status === 429 ? refuse(c, "busy") : c.json({ error: "upstream" }, 502);
  }
  // 本文を読めなくても（途中で切れた）、外は作って請求しているので、見積もりのまま数える
  const answer = parsed<Record<string, unknown>>(await res.text().catch(() => "")) ?? {};
  settle(usd(answer) ?? estimate);
  return answer;
}

/** 応答のトークンの数と、モデルの単価から出した額 */
function priced(usage: unknown, model: Model) {
  const { input, output } = tokensOf(usage);
  return usdOf(input, model.price.input) + usdOf(output, model.price.output);
}

/** 1 回に訳す文の長さの上限（文字数）。1 発話は長くても 13 秒ほどで、200 文字に届かない */
const MAX_TEXT = 1000;
/** 翻訳先の数の上限（アプリは 3 つまで選べる） */
const MAX_TARGETS = 4;
/** 訳し方の指示文の長さ（文字数。見積もりに足す） */
const PROMPT_CHARS = 500;
/** 回数の上限（429）で断られたら、待って送り直す（訳が遅れても、抜けるよりよい） */
const RETRY_AFTER_MS = [700, 1500];

/**
 * 翻訳。用語を `⟦英語名⟧` で囲んだ文を、翻訳先ごとに訳す。翻訳先ごとに 1 回ずつ、同時に外に聞く。
 * 訳せなかった翻訳先は、答えに入れない（アプリは、届いた分だけを出す）
 */
v2.post("/translate", async (c) => {
  const user = await asker(c);
  if (user instanceof Response) return user;
  const body = parsed<Record<string, unknown>>(await c.req.text()) ?? {};
  const { text, source } = body;
  const targets = Array.isArray(body.targets) ? [...new Set(body.targets as unknown[])] : [];
  if (
    typeof text !== "string" ||
    text.length === 0 ||
    text.length > MAX_TEXT ||
    typeof source !== "string" ||
    !language(source) ||
    targets.length === 0 ||
    targets.length > MAX_TARGETS ||
    !targets.every((target): target is string => !!language(target))
  ) {
    return c.json({ error: "invalid" }, 400);
  }
  const db = c.var.db;
  const task = await worker(c, "translate");
  if (!task) return refuse(c, "stopped");
  const { model, keys, work } = task;

  // 文字数より多いトークンにはならない。出力は上限まで見ておく
  const one = usdOf(text.length + PROMPT_CHARS, model.price.input) + usdOf(MAX_TRANSLATION_TOKENS, model.price.output);
  const estimate = one * targets.length;
  const now = Date.now();
  if (!(await reserveBeta(db, user.id, estimate, now))) return refuse(c, "limit");

  const asked = await Promise.all(
    targets.map(async (target) => {
      let reached = false;
      const send = (key: string) => {
        reached = true;
        return chat(model.provider, key, model.body({ text, source, target }), model.timeoutMs);
      };
      let res = await sent(c, keys, send);
      for (const ms of RETRY_AFTER_MS) {
        if (res?.status !== 429) break;
        await wait(ms);
        res = await sent(c, keys, send);
      }
      const answer = res?.ok ? await res.json<Answer>().catch(() => undefined) : undefined;
      const translated = answer?.choices?.[0]?.message?.content;
      return {
        target,
        translated: typeof translated === "string" ? translated.trim() : "",
        // 外が断った分と、送れなかった分（キーを読めない）は数えない。送ったのに答えを読めなかった分（待ちきれなかった、
        // 本文が壊れていた）は、外が作って請求しているかもしれないので、見積もりのまま数える
        usd: (res && !res.ok) || !reached ? 0 : ((answer && chatUsd(answer.usage, model)) ?? one),
      };
    }),
  );
  const actual = asked.reduce((sum, { usd }) => sum + usd, 0);
  c.executionCtx.waitUntil(settleBeta(db, user.id, work, estimate, actual, now));
  const translations = Object.fromEntries(asked.filter((a) => a.translated).map((a) => [a.target, a.translated]));
  return c.json({ translations });
});

/** 選ばせる・文字起こしの答えを待つ時間（ミリ秒）。アプリは、これより長くは待たない */
const ANSWER_TIMEOUT_MS = 15_000;

/** 選ばせる本文の上限（文字数）。アプリは 1 発話で、多くて 10 ほどの問い（1 問 1,000 文字ほど）を送る */
const MAX_DECISION_BODY = 32_000;
/** 問いの数の上限 */
const MAX_QUESTIONS = 40;

const text = (value: unknown): value is string => typeof value === "string";

/**
 * 選ばせる。文と前の文（`state`）と、候補つきの問いを受けて、問いごとに選んだ値を返す。
 * 候補を出すのはアプリ（辞書はアプリの中にある）。答えのない問いは、返さない。
 * 用語（`/decide`）と読み（`/read`）は、同じ形の問いで、仕事が別（合うモデルが違う。DESIGN.md 9.3）。
 * 0.10.0 までのアプリは、読みも `/decide` に頼む
 */
const choose = (name: "decide" | "read") => async (c: Ctx) => {
  const user = await asker(c);
  if (user instanceof Response) return user;
  const received = await c.req.text();
  if (received.length > MAX_DECISION_BODY) return c.json({ error: "invalid" }, 400);
  const { state, questions } = parsed<Record<string, unknown>>(received) ?? {};
  const listed = Array.isArray(questions) ? (questions as Record<string, unknown>[]) : [];
  const valid = (q: Record<string, unknown> | null) =>
    text(q?.name) &&
    text(q.instructions) &&
    Array.isArray(q.choices) &&
    q.choices.length > 0 &&
    q.choices.every((choice: Record<string, unknown> | null) => text(choice?.value) && text(choice.description));
  if (
    !text(state) ||
    listed.length === 0 ||
    listed.length > MAX_QUESTIONS ||
    !listed.every(valid) ||
    new Set(listed.map((q) => q.name)).size !== listed.length
  ) {
    return c.json({ error: "invalid" }, 400);
  }
  const task = await worker(c, name);
  if (!task) return refuse(c, "stopped");
  const { model, keys, work } = task;
  const body = model.body({ state, questions: listed as never });
  // 文字数より多いトークンにはならない。出力は数えられない
  const estimate = usdOf(received.length, model.price.input);
  const answer = await asked(
    c,
    user,
    work,
    estimate,
    () => sent(c, keys, (key) => (model.provider === "perplexity" ? perplexity : openrouter)(model.path, key, body, ANSWER_TIMEOUT_MS)),
    // OpenRouter は料金を答えに入れる。Perplexity は入れないので、トークンの数と単価から数える
    (answer) => openrouterUsd(answer.usage) ?? (answer.usage === undefined ? undefined : priced(answer.usage, model)),
  );
  if (answer instanceof Response) return answer;
  const answers = (answer.answers ?? {}) as Record<string, { choice?: unknown } | null>;
  // 頼んだ値のどれかだけを返す
  const chosen = listed.flatMap((q) => {
    const choice = answers[q.name as string]?.choice;
    const offered = (q.choices as { value: string }[]).some((c) => c.value === choice);
    return offered ? [[q.name, choice]] : [];
  });
  return c.json({ choices: Object.fromEntries(chosen) });
};

v2.post("/decide", choose("decide"));
v2.post("/read", choose("read"));

/** 文字起こしの本文の上限（文字数）。発話はいちばん長くて 13 秒ほど（WAV で 0.4 MB、base64 で 0.6 MB） */
const MAX_AUDIO_BODY = 2_000_000;
/** 手がかりにする言葉の数と、1 つの長さの上限 */
const MAX_HINTS = 200;
const MAX_HINT_CHARS = 100;
/** 話す言語（ISO 639-1） */
const SPOKEN = /^[a-z]{2,3}$/;

/** 確定の文字起こし。発話の WAV（16kHz・16bit、base64）と、話す言語、出てきそうな言葉を受けて、文を返す */
v2.post("/transcribe", async (c) => {
  const user = await asker(c);
  if (user instanceof Response) return user;
  const received = await c.req.text();
  if (received.length > MAX_AUDIO_BODY) return c.json({ error: "invalid" }, 400);
  const { audio, language, hints = [] } = parsed<Record<string, unknown>>(received) ?? {};
  if (
    !text(audio) ||
    !/^[A-Za-z0-9+/]+={0,2}$/.test(audio) ||
    !text(language) ||
    !SPOKEN.test(language) ||
    !Array.isArray(hints) ||
    hints.length > MAX_HINTS ||
    !hints.every((hint): hint is string => text(hint) && hint.length <= MAX_HINT_CHARS)
  ) {
    return c.json({ error: "invalid" }, 400);
  }
  const task = await worker(c, "transcribe");
  if (!task) return refuse(c, "stopped");
  const { model, keys, work } = task;
  const body = model.body({ wav: audio, language, hints });
  // 16kHz・16bit の WAV として、音声 1 秒が入力約 11 トークン。出力は長くても数百トークン。倍を見ておく
  const seconds = (audio.length * 0.75) / 32_000;
  const estimate = 2 * (usdOf(seconds * 11 + 500, model.price.input) + usdOf(300, model.price.output));
  const answer = await asked(
    c,
    user,
    work,
    estimate,
    () => sent(c, keys, (key) => qwen(model.path, key, body, ANSWER_TIMEOUT_MS)),
    (answer) => (answer.usage === undefined ? undefined : priced(answer.usage, model)),
  );
  if (answer instanceof Response) return answer;
  const output = (answer.output ?? {}) as {
    text?: unknown;
    sentence?: { text?: unknown };
    choices?: { message?: { content?: { text?: unknown }[] } }[];
  };
  const said = [output.text, output.sentence?.text, output.choices?.[0]?.message?.content?.[0]?.text].find(text);
  return said === undefined ? c.json({ error: "upstream" }, 502) : c.json({ text: said.trim() });
});

/** 用語の共有の本文の上限（文字数）。100 個の用語（1 つ 40 文字までの書き方がいくつか）で、これに届かない */
const MAX_WORDS_BODY = 64_000;
/** 1 人が送れる用語の数と、切った標準の用語の数（どちらも、アプリが保存できる数と同じ） */
const MAX_SHARED = 100;
/**
 * 1 日（UTC）に受ける、新しい番号の数。番号は誰でも作れるので、限らないと表がいくらでも大きくなる。
 * 届いたら、新しい人だけをその日は断る（アプリは、あとで送り直す）。送ったことのある番号は、入れ替えも消すのもできる
 */
export const NEW_SHARERS_PER_DAY = 300;
/** その日に受けた新しい番号を数える行（`beta_grants` の `place`。新しい人を受けた数と同じ表で数える） */
const NEW_SHARERS = "words";
/** 1 つの用語の書き方の数（言語の数）と、書き方の長さ（文字数。アプリと同じ） */
const MAX_NAMES = 8;
const NAME_CHARS = { min: 2, max: 40 };
/** アプリが作る番号（16 バイトを 16 進で） */
const INSTALL = /^[0-9a-f]{32}$/;
/** アプリの言語の名前（"ja"、"zh-Hans"、"es-419"） */
const LANG = /^[a-z]{2,3}(-[A-Za-z0-9]{2,4})?$/;
const TERM = /^term:[\w-]{1,59}$/;
/** D1 は 1 つの文に 100 個までしか値を渡せない（1 行に 4 個） */
const ROWS_PER_INSERT = 20;

/** 言語ごとの書き方を、言語の順に並べた JSON にする（同じ用語を、同じ文字の並びにして数える）。形が違えば undefined */
function spelled(word: unknown): string | undefined {
  const names = (word as { names?: unknown } | null)?.names;
  const listed = names !== null && typeof names === "object" ? Object.entries(names) : [];
  const valid = listed.every(([lang, name]) => {
    const chars = text(name) ? [...name].length : 0;
    return LANG.test(lang) && chars >= NAME_CHARS.min && chars <= NAME_CHARS.max;
  });
  if (listed.length === 0 || listed.length > MAX_NAMES || !valid) return undefined;
  return JSON.stringify(Object.fromEntries(listed.sort(([a], [b]) => (a < b ? -1 : 1))));
}

/**
 * 用語の共有（DESIGN.md 8.7）。「用語を送って協力する」を選んだ人のアプリが、自分で足した用語と、切った標準の用語を送る。
 * 送られたもので、その番号（`install`）の分を丸ごと入れ替える。どちらも空なら、その番号の分を消す（やめたとき）。
 * サインインは要らない（自分のキーで使う人も送れる）。誰でも送れるので、同じ所からの数を限る
 */
v2.put("/words", async (c) => {
  const { success } = await c.env.WORDS_RATE.limit({ key: network(c.req.header("CF-Connecting-IP") ?? "") });
  if (!success) return refuse(c, "busy");
  const received = await c.req.text();
  if (received.length > MAX_WORDS_BODY) return c.json({ error: "invalid" }, 400);
  const { install, words, off } = parsed<Record<string, unknown>>(received) ?? {};
  const added = Array.isArray(words) ? words.map(spelled) : undefined;
  if (
    !text(install) ||
    !INSTALL.test(install) ||
    !added ||
    added.length > MAX_SHARED ||
    !added.every(text) ||
    !Array.isArray(off) ||
    off.length > MAX_SHARED ||
    !off.every((reference): reference is string => text(reference) && TERM.test(reference))
  ) {
    return c.json({ error: "invalid" }, 400);
  }
  const db = c.var.db;
  const today = day(Date.now());
  const known = await db.select({ day: sharedWords.day }).from(sharedWords).where(eq(sharedWords.install, install)).limit(1).get();
  if (!known) {
    // 消すものがない
    if (added.length + off.length === 0) return c.body(null, 204);
    const counted = await db
      .insert(betaGrants)
      .values({ day: today, place: NEW_SHARERS, count: 1 })
      .onConflictDoUpdate({ target: [betaGrants.day, betaGrants.place], set: { count: sql`${betaGrants.count} + 1` } })
      .returning({ count: betaGrants.count })
      .get();
    if (counted.count > NEW_SHARERS_PER_DAY) return refuse(c, "busy");
  }
  const rows = [
    ...[...new Set(added)].map((word) => ({ install, kind: "added" as const, word, day: today })),
    ...[...new Set(off)].map((word) => ({ install, kind: "off" as const, word, day: today })),
  ];
  const inserts = [];
  for (let i = 0; i < rows.length; i += ROWS_PER_INSERT) {
    inserts.push(db.insert(sharedWords).values(rows.slice(i, i + ROWS_PER_INSERT)));
  }
  // 消すのと入れるのを、まとめて行う（途中で失敗しても、前の分が残る）
  await db.batch([db.delete(sharedWords).where(eq(sharedWords.install, install)), ...inserts]);
  return c.body(null, 204);
});

/** 文字のやりとりの答え（OpenAI 互換） */
interface Answer {
  choices?: { message?: { content?: unknown } }[];
  usage?: { prompt_tokens?: number; completion_tokens?: number; cost?: unknown };
}

/** 答えの料金。OpenRouter は料金を答えに入れる。ほかは、トークンの数と単価から出す */
function chatUsd(usage: Answer["usage"], model: Model): number | undefined {
  const billed = openrouterUsd(usage);
  if (billed !== undefined || !usage) return billed;
  return usdOf(usage.prompt_tokens ?? 0, model.price.input) + usdOf(usage.completion_tokens ?? 0, model.price.output);
}
