// ベータ期間中の無料の提供（DESIGN.md 17.2）。開発者のキーで、いちばん安い組み合わせ（Qwen と OpenRouter）を中継する。
// 使う人は、アプリが自動でする匿名サインイン（auth.ts。0.14 まではコード）で見分ける。人ごとに 1 日の上限があり、管理画面から止められる

import { and, eq, inArray, sql } from "drizzle-orm";
import { day, month, USER_DAILY_USD, VERSION, type Db } from "./db";
import { anonymousCredentials, betaGrants, betaKeys, betaSettings, betaSpend, taskSpend, user, userUsage } from "./schema";
import type { TaskName } from "./tasks";
import { decrypt, newCode, newId, normalizeCode, sha256 } from "./secrets";

/** 開発者のキーを持つ会社。Perplexity は、仕事の口（/v2）からだけ頼む */
export const BETA_PROVIDERS = ["qwen", "openrouter", "perplexity", "openai"] as const;
export type BetaProvider = (typeof BETA_PROVIDERS)[number];

export interface BetaEnv {
  /** 開発者のキー（管理画面ができる前の入れ方。`cf workers secrets update`）。管理画面で足したキーがあれば、そちらを先に使う */
  BETA_QWEN_KEY?: string;
  BETA_OPENROUTER_KEY?: string;
}

/** ベータ全体の 1 日の上限（ドル）の既定。届いたら、その日は誰にも中継しない（悪用されても、ここで止まる）。
 * 最後の 1 回は上限を少し越える（届く前の要求は通す）ので、越える幅は 1 回の見積もりまで */
export const BETA_DAILY_USD = 5;
/** 管理画面から入れられる上限のいちばん大きい値（ドル）。桁を打ち間違えても、ここで止まる */
export const BETA_LIMIT_MAX_USD = 1000;
/** 同じ所（IP アドレス）から 1 日に受ける、新しい人の数 */
export const BETA_USERS_PER_IP = 3;
/** 1 日に受ける、新しい人の数 */
export const BETA_USERS_PER_DAY = 100;

/** 外に送るときに使う開発者のキー。`id` があれば管理画面で足したキー（断られた回数を数える）、なければ秘密の設定のキー */
export interface RelayKey {
  id?: string;
  key: () => Promise<string>;
}

/** ベータを閉じている（管理画面で閉じた）。新しい人を受けず、中継もしない */
export async function betaClosed(db: Db): Promise<boolean> {
  const row = await db.select().from(betaSettings).where(eq(betaSettings.name, "closed")).get();
  return row?.value === "1";
}

/**
 * この版より前のアプリには、もう答えない（管理画面で決める。決めていなければ undefined）。
 * アプリは 0.9.7 から、断られると「アプリを更新してください」と出して、サーバーを使わない作り方で続ける
 */
export async function betaMinVersion(db: Db): Promise<string | undefined> {
  const row = await db.select().from(betaSettings).where(eq(betaSettings.name, "minVersion")).get();
  return row && VERSION.test(row.value) ? row.value : undefined;
}

/** 1 日の上限（ドル）。管理画面で変えていなければ、既定の値（DESIGN.md 17.3） */
export async function betaLimits(db: Db): Promise<{ dailyUsd: number; userDailyUsd: number }> {
  const rows = await db
    .select()
    .from(betaSettings)
    .where(inArray(betaSettings.name, ["dailyUsd", "userDailyUsd"]));
  const saved = (name: string, standard: number) => {
    const value = Number(rows.find((row) => row.name === name)?.value);
    return value > 0 ? value : standard;
  };
  return { dailyUsd: saved("dailyUsd", BETA_DAILY_USD), userDailyUsd: saved("userDailyUsd", USER_DAILY_USD) };
}

/**
 * その会社に送るキーを、使う順に並べる（DESIGN.md 17.3）。管理画面で足した有効なキーを、最近断られていないものから。
 * 同じ条件のキーは毎回並べ替えて、負荷を分ける。最後に、秘密の設定のキー（あれば）
 */
export async function betaRelayKeys(db: Db, env: BetaEnv, provider: BetaProvider, secret: string): Promise<RelayKey[]> {
  const rows = await db
    .select({ id: betaKeys.id, sealed: betaKeys.encryptedKey, failedAt: betaKeys.failedAt })
    .from(betaKeys)
    .where(and(eq(betaKeys.provider, provider), eq(betaKeys.enabled, true)));
  const shuffled = rows
    .map((row) => ({ row, order: Math.random() }))
    .sort((a, b) => (a.row.failedAt ?? 0) - (b.row.failedAt ?? 0) || a.order - b.order);
  const keys: RelayKey[] = shuffled.map(({ row }) => ({ id: row.id, key: () => decrypt(row.sealed, secret) }));
  const fallback = fallbackKey(env, provider);
  if (fallback) keys.push({ key: async () => fallback });
  return keys;
}

/** 秘密の設定のキー。あるのは、管理画面ができる前からの 2 社だけ */
const fallbackKey = (env: BetaEnv, provider: BetaProvider) =>
  ({ qwen: env.BETA_QWEN_KEY, openrouter: env.BETA_OPENROUTER_KEY, perplexity: undefined, openai: undefined })[provider];

/** 開発者のキーがある会社。閉じていれば、どの会社もない */
export async function betaProviders(db: Db, env: BetaEnv): Promise<BetaProvider[]> {
  if (await betaClosed(db)) return [];
  const rows = await db
    .selectDistinct({ provider: betaKeys.provider })
    .from(betaKeys)
    .where(eq(betaKeys.enabled, true));
  return BETA_PROVIDERS.filter((p) => rows.some((r) => r.provider === p) || !!fallbackKey(env, p));
}

/** 断られた理由として覚える、外が返した本文の長さ（文字数）。何の上限に当たったかが分かれば足りる */
const MAX_REASON = 300;

/**
 * キーが外に断られたことを、その理由（外が返した本文）と一緒に覚える（管理画面に出す。次は、ほかのキーを先に使う）
 */
export async function keyFailed(db: Db, id: string, status: number, reason: string, now: number) {
  const failedReason = reason.trim().slice(0, MAX_REASON);
  await db
    .update(betaKeys)
    .set({ failures: sql`${betaKeys.failures} + 1`, failedAt: now, failedStatus: status, failedReason })
    .where(eq(betaKeys.id, id));
}

/** 断られた応答の本文（読めなければ空）。読み切るので、応答はもう使えない */
export const reasonOf = (res: Response | undefined) => res?.text().catch(() => "") ?? Promise.resolve("");

/** 新しい人を受けた所を数えるための値。IPv6 は先頭の 64 ビット（1 台が持つ範囲）にまとめる */
export function network(ip: string): string {
  if (!ip.includes(":")) return ip;
  const [head = "", tail] = ip.toLowerCase().split("::");
  const groups = (part: string) => (part ? part.split(":") : []);
  const [before, after] = [groups(head), groups(tail ?? "")];
  const zeros = tail === undefined ? [] : Array<string>(Math.max(8 - before.length - after.length, 0)).fill("0");
  const all = [...before, ...zeros, ...after];
  return all
    .slice(0, 4)
    .map((group) => group.replace(/^0+(?=.)/, ""))
    .join(":");
}

/** どの版のアプリも、その日の同じネットワークの受付数に数える。 */
export const grantPlace = (today: string, ip: string, secret: string) => sha256(`beta:${today}:${network(ip)}:${secret}`);

/** 新しい人を受けない理由。`closed` はベータを閉じている、`tooMany` は同じ所から作りすぎ、`full` は今日の分が終わり */
export type Unadmitted = "closed" | "tooMany" | "full";

/**
 * 新しい人を 1 人受けてよいかを確かめて、数える（匿名サインインと、古い版のアプリに出すコード）。誰でも頼めるので、
 * 同じ所から受ける数と、1 日に受ける数を限る。開発者がキーを入れていなければ閉じている。
 * 同じ所かは、IP アドレスと日付のハッシュで数える（IP アドレスそのものは保存しない。日をまたいで同じ所だと分からない）。
 * 数は「足してから見る」ので、同時に頼まれても上限を越えて受けない。同じ所から頼みすぎても、その日の合計は減らさない
 */
export async function admit(db: Db, env: BetaEnv, ip: string, secret: string, now: number): Promise<Unadmitted | undefined> {
  if ((await betaProviders(db, env)).length === 0) return "closed";
  const today = day(now);
  const place = await grantPlace(today, ip, secret);
  const counted = (where: string) =>
    db
      .insert(betaGrants)
      .values({ day: today, place: where, count: 1 })
      .onConflictDoUpdate({
        target: [betaGrants.day, betaGrants.place],
        set: { count: sql`${betaGrants.count} + 1` },
      })
      .returning({ count: betaGrants.count })
      .get();
  if ((await counted(place)).count > BETA_USERS_PER_IP) return "tooMany";
  if ((await counted(ALL_PLACES)).count > BETA_USERS_PER_DAY) return "full";
  return undefined;
}

/** その日に受けた新しい人の合計を数える行 */
export const ALL_PLACES = "*";

/** 匿名の人のアドレス（Better Auth が要る列。届かない） */
export const anonymousEmail = (id: string) => `${id}@anonymous.placeholder.invalid`;
/** 匿名の人の名前（Better Auth の既定と同じ） */
export const ANONYMOUS_NAME = "Anonymous";

/**
 * 古い版のアプリ（0.14 まで）にコードを 1 つ出す。コードの人（匿名）も作る。受けてよいかは、先に `admit` で確かめる。
 * 0.15 からのアプリは、コードをもらわずに匿名でサインインする（auth.ts）
 */
export async function grantBetaCode(db: Db, now: number): Promise<string> {
  const code = newCode();
  const id = newId();
  const { userDailyUsd } = await betaLimits(db);
  const at = new Date(now);
  await db.batch([
    db.insert(user).values({
      id,
      name: ANONYMOUS_NAME,
      email: anonymousEmail(id),
      isAnonymous: true,
      dailyLimitUsd: userDailyUsd,
      createdAt: at,
      updatedAt: at,
    }),
    db.insert(anonymousCredentials).values({ codeHash: await sha256(normalizeCode(code)), userId: id }),
  ]);
  return code;
}

/**
 * 外に送る前に、かかりそうな額（`estimate`。多めの見積もり）を、その人の今日の分とベータ全体の今日の分に先に足す。
 * どちらかが上限に届いていたら足さずに false（中継しない）。「見てから足す」と、同時に送られた要求がどれも通って
 * しまうので、上限に届いていないことを条件にした 1 つの文で足す。応答のあとに `settleBeta` で実際の額に直す
 */
export async function reserveBeta(db: Db, userId: string, estimate: number, now: number): Promise<boolean> {
  const today = day(now);
  const spentToday = sql`CASE WHEN ${user.day} = ${today} THEN ${user.dayUsd} ELSE 0 END`;
  const mine = await db
    .update(user)
    .set({ dayUsd: sql`${spentToday} + ${estimate}`, day: today })
    .where(and(eq(user.id, userId), sql`${spentToday} < COALESCE(${user.dailyLimitUsd}, ${USER_DAILY_USD})`))
    .returning({ id: user.id })
    .get();
  if (!mine) return false;
  const { dailyUsd } = await betaLimits(db);
  const all = await db
    .insert(betaSpend)
    .values({ day: today, usd: estimate })
    .onConflictDoUpdate({
      target: betaSpend.day,
      set: { usd: sql`${betaSpend.usd} + ${estimate}` },
      setWhere: sql`${betaSpend.usd} < ${dailyUsd}`,
    })
    .returning({ usd: betaSpend.usd })
    .get();
  if (all) return true;
  // 全体の上限に届いていた。その人に足した分を戻す
  await db
    .update(user)
    .set({ dayUsd: sql`MAX(${user.dayUsd} - ${estimate}, 0)` })
    .where(and(eq(user.id, userId), eq(user.day, today)));
  return false;
}

/** 何の仕事を、どのモデルに頼んだか（tasks.ts での名前）。費用の内訳に数える */
export interface Work {
  task: TaskName | "live";
  model: string;
}

/**
 * 先に足した見積もりを、実際の額に直す。月の集計と、仕事ごとの内訳には実際の額を足す。
 * 日が変わっていたら、今日の分は直さない
 */
export async function settleBeta(db: Db, userId: string, work: Work, estimate: number, actual: number, now: number) {
  const today = day(now);
  const diff = actual - estimate;
  await db.batch([
    db
      .insert(taskSpend)
      .values({ day: today, ...work, usd: actual, count: actual > 0 ? 1 : 0 })
      .onConflictDoUpdate({
        target: [taskSpend.day, taskSpend.task, taskSpend.model],
        set: { usd: sql`${taskSpend.usd} + excluded.usd`, count: sql`${taskSpend.count} + excluded.count` },
      }),
    db
      .insert(userUsage)
      .values({ userId, month: month(now), usd: actual })
      .onConflictDoUpdate({
        target: [userUsage.userId, userUsage.month],
        set: { usd: sql`${userUsage.usd} + excluded.usd` },
      }),
    db
      .update(user)
      .set({ dayUsd: sql`MAX(${user.dayUsd} + ${diff}, 0)` })
      .where(and(eq(user.id, userId), eq(user.day, today))),
    db
      .update(betaSpend)
      .set({ usd: sql`MAX(${betaSpend.usd} + ${diff}, 0)` })
      .where(eq(betaSpend.day, today)),
  ]);
}
