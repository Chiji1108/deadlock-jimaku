// 端末鍵は「初めて無料ベータを有効にする」時に端末で作る。D1 に入るのはハッシュだけ。
// 登録と復帰を分けて、復帰の失敗で別の人や新しい利用枠を作らない（DESIGN.md 17.5）。

import {
  ALL_PLACES,
  ANONYMOUS_NAME,
  BETA_USERS_PER_DAY,
  BETA_USERS_PER_IP,
  anonymousEmail,
  betaLimits,
  betaProviders,
  grantPlace,
  type Unadmitted,
} from "./beta";
import { day, userByCredential, type Db, type User } from "./db";
import type { Env } from "./relay";
import { newId, sha256 } from "./secrets";

type Resolved = User | Unadmitted | null;

/** Rust と同じく、32 バイトをパディングなしの base64url で表したときの正規形だけを受ける。 */
function isDeviceKey(proof: string): boolean {
  if (!/^[a-zA-Z0-9_-]{43}$/.test(proof)) return false;
  const encoded = proof.replaceAll("-", "+").replaceAll("_", "/") + "=";
  return btoa(atob(encoded)) === encoded;
}

export async function deviceUser(db: Db, env: Env, proof: string, registerFrom?: string): Promise<Resolved> {
  if (!isDeviceKey(proof)) return null;
  const hash = `device:${await sha256(proof)}`;
  const known = await userByCredential(db, hash);
  if (known || registerFrom === undefined) return known;
  if ((await betaProviders(db, env)).length === 0) return "closed";
  return enroll(db, env, hash, registerFrom);
}

/**
 * 合意済みの同じ要求が、応答の紛失などで重なって届くことがある。未登録か、受付枠が残っているかを
 * D1 の同一トランザクションで確認し、本人・鍵・受付数をまとめて書く。ID はサーバーで毎回発行する。
 */
async function enroll(db: Db, env: Env, hash: string, ip: string): Promise<Resolved> {
  const now = Date.now();
  const today = day(now);
  const place = await grantPlace(today, ip, env.SHARE_KEY);
  const id = newId();
  const { userDailyUsd } = await betaLimits(db);
  const sql = env.DB;
  const create = sql
    .prepare(
      `INSERT INTO user (id, name, email, is_anonymous, daily_limit_usd, created_at, updated_at)
     SELECT ?, ?, ?, 1, ?, ?, ?
     WHERE NOT EXISTS (SELECT 1 FROM user_codes WHERE code_hash = ?)
       AND NOT EXISTS (SELECT 1 FROM beta_grants WHERE day = ?
         AND ((place = ? AND count >= ?) OR (place = ? AND count >= ?)))`,
    )
    .bind(
      id,
      ANONYMOUS_NAME,
      anonymousEmail(id),
      userDailyUsd,
      now,
      now,
      hash,
      today,
      place,
      BETA_USERS_PER_IP,
      ALL_PLACES,
      BETA_USERS_PER_DAY,
    );
  const assign = sql.prepare("INSERT INTO user_codes (code_hash, user_id) SELECT ?, id FROM user WHERE id = ?").bind(hash, id);
  const count = (bucket: string) =>
    sql
      .prepare(
        `INSERT INTO beta_grants (day, place, count)
     SELECT ?, ?, 1 WHERE EXISTS (SELECT 1 FROM user_codes WHERE code_hash = ? AND user_id = ?)
     ON CONFLICT(day, place) DO UPDATE SET count = count + 1`,
      )
      .bind(today, bucket, hash, id);
  const limit = sql
    .prepare(
      `SELECT CASE
       WHEN EXISTS (SELECT 1 FROM user_codes WHERE code_hash = ?) THEN NULL
       WHEN EXISTS (SELECT 1 FROM beta_grants WHERE day = ? AND place = ? AND count >= ?) THEN 'tooMany'
       ELSE 'full' END AS reason`,
    )
    .bind(hash, today, place, BETA_USERS_PER_IP);
  const [, , , , result] = await sql.batch<{ reason: Unadmitted | null }>([create, assign, count(place), count(ALL_PLACES), limit]);
  return result?.results[0]?.reason ?? userByCredential(db, hash);
}
