// 管理の処理（server/src/admin.ts）に渡す、データベースと、キーの暗号化の口。断られた変更は、フォームの失敗として返す

import { fail } from "@sveltejs/kit";
import { env } from "cloudflare:workers";
import { Refused, type Vault } from "deadlock-jimaku-server/admin";
import { open } from "deadlock-jimaku-server/db";

export const db = () => open(env.DB);
/** API の Worker の `Vault`（server/src/worker.ts） */
export const vault = () => env.VAULT as unknown as Vault;

/** 変更を試す。断られたら、その理由をページに返す（ページは `form.refused` を出す） */
export async function attempt(change: () => Promise<unknown>) {
  try {
    await change();
  } catch (refused) {
    if (refused instanceof Refused) return fail(400, { refused: refused.reason });
    throw refused;
  }
}
