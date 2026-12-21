// D1 の読み書き（表は schema.ts）

import { and, eq, sql } from "drizzle-orm";
import { drizzle, type DrizzleD1Database } from "drizzle-orm/d1";
import { anonymousCredentials, user } from "./schema";
import { normalizeCode, sha256 } from "./secrets";

/** 1 人（1 台）の 1 日の上限（ドル）の既定。いちばん安い組み合わせで約 14 時間分。ふつうの配信では届かない */
export const USER_DAILY_USD = 0.5;

export type Db = DrizzleD1Database;

/** D1 を Drizzle で開く。列の名前は snake_case（schema.ts） */
export function open(d1: D1Database): Db {
  return drizzle(d1, { casing: "snake_case" });
}

/** 使う人の、仕事を頼めるかを決める列 */
export type User = Pick<typeof user.$inferSelect, "id" | "revoked" | "dailyLimitUsd" | "day" | "dayUsd">;

const userColumns = {
  id: user.id,
  revoked: user.revoked,
  dailyLimitUsd: user.dailyLimitUsd,
  day: user.day,
  dayUsd: user.dayUsd,
};

/** 認証方法が変わっても、料金と停止の対象は同じ利用者。外部連携後は匿名の認証情報で入れない。 */
export async function userByCredential(db: Db, hash: string): Promise<User | null> {
  const found = db
    .select(userColumns)
    .from(anonymousCredentials)
    .innerJoin(user, eq(user.id, anonymousCredentials.userId))
    .where(and(eq(anonymousCredentials.codeHash, hash), eq(user.isAnonymous, true)));
  return (await found.get()) ?? null;
}

/** 旧アプリからの直接利用は従来のコードだけ。端末鍵のハッシュにはこの値に含まれない接頭辞が付く。 */
export async function userByCode(db: Db, code: string): Promise<User | null> {
  return userByCredential(db, await sha256(normalizeCode(code)));
}

export async function userById(db: Db, id: string): Promise<User | null> {
  return (await db.select(userColumns).from(user).where(eq(user.id, id)).get()) ?? null;
}

/** `User-Agent` の `deadlock-jimaku/0.9.7 (windows)` から、アプリの版。ほかの形なら null（0.9.6 までは伝えない） */
export function appVersion(agent: string | undefined): string | null {
  return agent?.match(/^deadlock-jimaku\/(\d+\.\d+\.\d+(?:-[0-9A-Za-z.]+)?) /)?.[1] ?? null;
}

/** 版の形（"0.9.7"、"0.10.0-rc.1"） */
export const VERSION = /^\d+\.\d+\.\d+(?:-[0-9A-Za-z.]+)?$/;

/**
 * `version` が `min` より古いか（SemVer の順。"0.10.0-rc.1" は "0.10.0" より古い）。
 * どちらも `VERSION` の形のものを渡す
 */
export function olderThan(version: string, min: string): boolean {
  const parts = (v: string) => {
    const [core, pre] = v.split(/-(.*)/s);
    return { core: core!.split(".").map(Number), pre: pre?.split(".") };
  };
  const [a, b] = [parts(version), parts(min)];
  for (let i = 0; i < 3; i++) if (a.core[i] !== b.core[i]) return a.core[i]! < b.core[i]!;
  // 番号が同じなら、rc などの付いたほうが古い
  if (!a.pre || !b.pre) return !!a.pre && !b.pre;
  for (let i = 0; i < Math.max(a.pre.length, b.pre.length); i++) {
    const [x, y] = [a.pre[i], b.pre[i]];
    if (x === y) continue;
    if (x === undefined || y === undefined) return x === undefined;
    const [n, m] = [Number(x), Number(y)];
    return Number.isNaN(n) || Number.isNaN(m) ? x < y : n < m;
  }
  return false;
}

/** 状態を確かめに来た（字幕を始めた）日と、アプリの版を覚える。同じ日に同じ版なら書かない */
export async function seen(db: Db, id: string, version: string | null, now: number) {
  const today = day(now);
  await db
    .update(user)
    .set({ seenDay: today, appVersion: version })
    .where(and(eq(user.id, id), sql`(${user.seenDay} IS NOT ${today} OR ${user.appVersion} IS NOT ${version})`));
}

/** 中継しない理由。使えれば undefined */
export function refusal(user: User, now: number): "revoked" | "limit" | undefined {
  if (user.revoked) return "revoked";
  if (todayUsd(user, now) >= (user.dailyLimitUsd ?? USER_DAILY_USD)) return "limit";
  return undefined;
}

/** 今日（UTC）使われた額。`dayUsd` が前の日のものなら 0 */
export function todayUsd(user: Pick<User, "day" | "dayUsd">, now: number): number {
  return user.day === day(now) ? user.dayUsd : 0;
}

export function month(now: number): string {
  return new Date(now).toISOString().slice(0, 7);
}

export function day(now: number): string {
  return new Date(now).toISOString().slice(0, 10);
}
