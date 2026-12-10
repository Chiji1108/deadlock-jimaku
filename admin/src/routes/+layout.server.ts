import { summary } from "deadlock-jimaku-server/admin";
import { db } from "#lib/server/admin.ts";
import type { LayoutServerLoad } from "./$types";

/** どのページでも使う、今の状態（閉じているか、今日の費用、利用者の数、来ている版） */
export const load: LayoutServerLoad = async ({ locals }) => ({
  email: locals.email,
  summary: await summary(db()),
});
