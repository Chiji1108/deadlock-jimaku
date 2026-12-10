// 管理画面（別の Worker。admin/。DESIGN.md 17.3）が呼ぶ処理。ベータの費用と使う人を見て、開発者のキーを管理する。
// 誰が呼んでよいかは、ここでは見ない（入口の Cloudflare Access を、管理画面の Worker が確かめる）

import { and, desc, eq, gte, isNotNull, sql } from "drizzle-orm";
import {
  BETA_LIMIT_MAX_USD,
  BETA_PROVIDERS,
  BETA_USERS_PER_DAY,
  BETA_USERS_PER_IP,
  betaClosed,
  betaLimits,
  betaMinVersion,
  type BetaProvider,
} from "./beta";
import { day, month, olderThan, VERSION, type Db } from "./db";
import { betaGrants, betaKeys, betaSettings, betaSpend, sharedWords, tasks, taskSpend, user, userUsage } from "./schema";
import { newId } from "./secrets";
import { allTasks, isModel, isTask, TASKS } from "./tasks";

/** API の Worker の `Vault`（worker.ts）。キーの暗号化を頼む */
export interface Vault {
  seal(plain: string): Promise<string>;
  fallbacks(): Promise<{ qwen: boolean; openrouter: boolean }>;
}

/** 断った変更。`invalid` は読めない値、`notFound` は相手がない、`noKey` はその会社のキーがない */
export class Refused extends Error {
  constructor(readonly reason: "invalid" | "notFound" | "noKey") {
    super(reason);
  }
}

/** 一覧に出す人の数（今日よく使った順） */
const LISTED_USERS = 100;
/** 一覧に出す、共有された用語の数（人の多い順） */
const LISTED_WORDS = 300;
/** キーの長さ。短すぎるもの（打ち間違い）は、終わりの 4 文字を出すと中身が分かってしまう */
const MIN_KEY = 20;
const MAX_KEY = 400;
const MAX_MEMO = 100;
const DAY_MS = 86_400_000;

/** 今の状態。費用（今日と今月）、使う人の数、上限、閉じているか、使われているアプリの版 */
export async function summary(db: Db, now = Date.now()) {
  const today = day(now);
  const [spend, monthUsd, total, active, granted, closed, limits, min, versions] = await Promise.all([
    db.select({ usd: betaSpend.usd }).from(betaSpend).where(eq(betaSpend.day, today)).get(),
    db
      .select({ usd: sql<number>`COALESCE(SUM(${userUsage.usd}), 0)` })
      .from(userUsage)
      .where(eq(userUsage.month, month(now)))
      .get(),
    db.select({ n: sql<number>`COUNT(*)` }).from(user).get(),
    db
      .select({ n: sql<number>`COUNT(*)` })
      .from(user)
      .where(and(eq(user.day, today), sql`${user.dayUsd} > 0`))
      .get(),
    db
      .select({ n: betaGrants.count })
      .from(betaGrants)
      .where(and(eq(betaGrants.day, today), eq(betaGrants.place, "*")))
      .get(),
    betaClosed(db),
    betaLimits(db),
    betaMinVersion(db),
    // アプリの版ごとの、確かめに来た人（止めた人は除く）の数と、最後に来た日。新しく来た版から（版を伝えない 0.9.6 までは null）
    db
      .select({ version: user.appVersion, users: sql<number>`COUNT(*)`, lastDay: sql<string>`MAX(${user.seenDay})` })
      .from(user)
      .where(and(eq(user.revoked, false), isNotNull(user.seenDay)))
      .groupBy(user.appVersion)
      .orderBy(desc(sql`MAX(${user.seenDay})`), desc(sql`COUNT(*)`), desc(user.appVersion)),
  ]);
  return {
    closed,
    today: { usd: spend?.usd ?? 0, limitUsd: limits.dailyUsd, users: granted?.n ?? 0, usersLimit: BETA_USERS_PER_DAY },
    month: { usd: monthUsd?.usd ?? 0 },
    users: { total: total?.n ?? 0, activeToday: active?.n ?? 0 },
    limits: { userDailyUsd: limits.userDailyUsd, usersPerPlace: BETA_USERS_PER_IP, maxUsd: BETA_LIMIT_MAX_USD },
    // 「この版より前は断る」と、今それで断られている版（版を伝えない 0.9.6 までは、どの版より古い）
    minVersion: min ?? "",
    versions: versions.map((v) => ({ ...v, refused: !!min && (v.version === null || olderThan(v.version, min)) })),
  };
}

/**
 * 日・仕事・モデルごとの額と、料金のかかった回数（UTC の日。古い日から）。`days` は今日を含む日数で、
 * 渡さなければ記録のある日すべて
 */
export async function spending(db: Db, days?: number, now = Date.now()) {
  const rows = await db
    .select({ day: taskSpend.day, task: taskSpend.task, model: taskSpend.model, usd: taskSpend.usd, count: taskSpend.count })
    .from(taskSpend)
    .where(and(days ? gte(taskSpend.day, day(now - (days - 1) * DAY_MS)) : undefined, sql`${taskSpend.usd} > 0`))
    .orderBy(taskSpend.day);
  return rows.map((row) => ({ ...row, ...named(row.task, row.model) }));
}

/** 内訳に出す、仕事とモデルの名前。なくしたモデルは、記録した名前のまま出す */
function named(task: string, model: string) {
  if (!isTask(task)) return { label: "途中の文字起こし（0.9.9 以前）", modelLabel: "Qwen-Audio-3.1-ASR-Flash-Streaming" };
  return { label: TASKS[task].label, modelLabel: TASKS[task].models[model]?.label ?? model };
}

/** 使う人（匿名サインインの人と、古い版のアプリのコードの人）。今日よく使った順 */
export function listUsers(db: Db, now = Date.now()) {
  const today = day(now);
  const todayUsd = sql<number>`CASE WHEN ${user.day} = ${today} THEN ${user.dayUsd} ELSE 0 END`;
  return db
    .select({
      id: user.id,
      createdAt: user.createdAt,
      seenDay: user.seenDay,
      version: user.appVersion,
      revoked: user.revoked,
      todayUsd,
      monthUsd: sql<number>`COALESCE(SUM(CASE WHEN ${userUsage.month} = ${month(now)} THEN ${userUsage.usd} END), 0)`,
      usd: sql<number>`COALESCE(SUM(${userUsage.usd}), 0)`,
    })
    .from(user)
    .leftJoin(userUsage, eq(userUsage.userId, user.id))
    .groupBy(user.id)
    .orderBy(desc(todayUsd), desc(user.createdAt))
    .limit(LISTED_USERS);
}

/** 人を止める・戻す。止めた人は、セッションでも古いコードでも、仕事を頼めない */
export async function setUser(db: Db, id: string, revoked: boolean) {
  const { meta } = await db.update(user).set({ revoked }).where(eq(user.id, id));
  if (!meta.changes) throw new Refused("notFound");
}

/**
 * 共有された用語（DESIGN.md 8.7）。足した人の多い順と、切った人の多い順。標準の用語の一覧（アプリの `vocabulary.rs`）を
 * 手で直すときの材料にする。誰が送ったかは分からない
 */
export async function listWords(db: Db) {
  const people = sql<number>`COUNT(*)`;
  const counted = (kind: "added" | "off") =>
    db
      .select({ word: sharedWords.word, people, lastDay: sql<string>`MAX(${sharedWords.day})` })
      .from(sharedWords)
      .where(eq(sharedWords.kind, kind))
      .groupBy(sharedWords.word)
      .orderBy(desc(people), desc(sql`MAX(${sharedWords.day})`), sharedWords.word)
      .limit(LISTED_WORDS);
  const [added, off, total] = await Promise.all([
    counted("added"),
    counted("off"),
    db.select({ n: sql<number>`COUNT(DISTINCT ${sharedWords.install})` }).from(sharedWords).get(),
  ]);
  const names = (word: string) => {
    try {
      return JSON.parse(word) as Record<string, string>;
    } catch {
      return {};
    }
  };
  return {
    people: total?.n ?? 0,
    added: added.map(({ word, ...row }) => ({ ...row, names: names(word) })),
    off: off.map(({ word, ...row }) => ({ ...row, reference: word })),
  };
}

/** 開発者のキー。キーそのものは返さない（終わりの 4 文字だけ）。`fallback` は、秘密の設定（wrangler）に予備のキーがある会社 */
export async function listKeys(db: Db, vault: Vault) {
  const [keys, fallback] = await Promise.all([
    db
      .select({
        id: betaKeys.id,
        provider: betaKeys.provider,
        tail: betaKeys.tail,
        memo: betaKeys.memo,
        enabled: betaKeys.enabled,
        failures: betaKeys.failures,
        failedAt: betaKeys.failedAt,
        failedStatus: betaKeys.failedStatus,
        failedReason: betaKeys.failedReason,
        createdAt: betaKeys.createdAt,
      })
      .from(betaKeys)
      .orderBy(betaKeys.provider, betaKeys.createdAt),
    vault.fallbacks(),
  ]);
  return { keys, fallback };
}

/** キーを足す。足したキーの id を返す */
export async function addKey(db: Db, vault: Vault, input: { provider: string; key: string; memo?: string }) {
  const provider = BETA_PROVIDERS.find((p) => p === input.provider);
  const key = input.key.trim();
  const memo = (input.memo ?? "").trim();
  if (!provider || key.length < MIN_KEY || key.length > MAX_KEY || memo.length > MAX_MEMO) throw new Refused("invalid");
  const id = newId();
  await db.insert(betaKeys).values({
    id,
    provider,
    encryptedKey: await vault.seal(key),
    tail: key.slice(-4),
    memo,
    createdAt: Date.now(),
  });
  return id;
}

/** キーを止める・戻す。戻すときは、断られた記録を消す（また先に使う） */
export async function setKey(db: Db, id: string, enabled: boolean) {
  const cleared = enabled ? { failures: 0, failedAt: null, failedStatus: null, failedReason: null } : {};
  const { meta } = await db
    .update(betaKeys)
    .set({ enabled, ...cleared })
    .where(eq(betaKeys.id, id));
  if (!meta.changes) throw new Refused("notFound");
}

export async function removeKey(db: Db, id: string) {
  await db.delete(betaKeys).where(eq(betaKeys.id, id));
}

/** 仕事の口（/v2。DESIGN.md 17.4）ごとの、今のモデルと、選べるモデル、動かしているか */
export async function listTasks(db: Db, vault: Vault) {
  const [all, providers] = await Promise.all([allTasks(db), keyed(db, vault)]);
  return all.map(({ task, id, model, enabled }) => {
    const { label, models } = TASKS[task];
    const options = Object.entries(models).map(([name, { label, provider }]) => ({
      id: name,
      label,
      keyed: providers.includes(provider),
    }));
    return { name: task, label, model: id, enabled, keyed: providers.includes(model.provider), models: options };
  });
}

/** キーがあって頼める会社（動かしているキーか、秘密の設定の予備のキーがある） */
async function keyed(db: Db, vault: Vault): Promise<BetaProvider[]> {
  const [rows, fallback] = await Promise.all([
    db.selectDistinct({ provider: betaKeys.provider }).from(betaKeys).where(eq(betaKeys.enabled, true)),
    vault.fallbacks(),
  ]);
  const spare: Partial<Record<BetaProvider, boolean>> = fallback;
  return BETA_PROVIDERS.filter((p) => rows.some((row) => row.provider === p) || !!spare[p]);
}

/** 仕事のモデルを替える、止める・動かす。渡した項目だけを変える。次の要求から効く（アプリのリリースは要らない） */
export async function setTask(db: Db, vault: Vault, name: string, change: { model?: string; enabled?: boolean }) {
  if (!isTask(name)) throw new Refused("notFound");
  const { model, enabled } = change;
  if ((model === undefined && enabled === undefined) || (model !== undefined && !isModel(name, model))) {
    throw new Refused("invalid");
  }
  // キーのない会社のモデルには替えさせない（替えると、その仕事が丸ごと断られる）
  if (model !== undefined && !(await keyed(db, vault)).includes(TASKS[name].models[model]!.provider)) {
    throw new Refused("noKey");
  }
  const now = (await allTasks(db)).find((t) => t.task === name)!;
  const row = { name, model: model ?? now.id, enabled: enabled ?? now.enabled };
  await db.insert(tasks).values(row).onConflictDoUpdate({ target: tasks.name, set: row });
}

/**
 * ベータの設定を変える。渡した項目だけを変える。`closed` は、閉じると新しい人を受けず、中継もしない（いる人は残る）。
 * `dailyUsd` はベータ全体の 1 日の上限、`userDailyUsd` は 1 人の 1 日の上限（もういる人にも当てる）。
 * `minVersion` は「この版より前は断る」で、空なら、どの版も断らない。1 つでも読めない値があれば、何も変えない
 */
export async function setSettings(
  db: Db,
  change: { closed?: boolean; dailyUsd?: number; userDailyUsd?: number; minVersion?: string },
) {
  const usd = (value: number) => value > 0 && value <= BETA_LIMIT_MAX_USD;
  const values = {
    closed: change.closed === undefined ? undefined : change.closed ? "1" : "0",
    dailyUsd: change.dailyUsd === undefined ? undefined : usd(change.dailyUsd) ? String(change.dailyUsd) : null,
    userDailyUsd: change.userDailyUsd === undefined ? undefined : usd(change.userDailyUsd) ? String(change.userDailyUsd) : null,
    minVersion: change.minVersion === undefined || change.minVersion === "" || VERSION.test(change.minVersion) ? change.minVersion : null,
  };
  const known = Object.entries(values).filter(([, value]) => value !== undefined);
  if (known.length === 0 || known.some(([, value]) => value === null)) throw new Refused("invalid");
  for (const [name, value] of known as [string, string][]) {
    await db
      .insert(betaSettings)
      .values({ name, value })
      .onConflictDoUpdate({ target: betaSettings.name, set: { value } });
  }
  if (values.userDailyUsd) {
    await db.update(user).set({ dailyLimitUsd: Number(values.userDailyUsd) });
  }
}
