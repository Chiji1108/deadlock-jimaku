// 管理画面の入口（DESIGN.md 17.3）。入れる人は、前に立つ Cloudflare Access が決める（入口は admin.jimaku.deadlock.jp だけで、
// Access の後ろにある）。書き換える要求（フォーム）がこのページから来たかは、SvelteKit が Origin を見て確かめる

import type { Handle } from "@sveltejs/kit/hooks";

export const handle: Handle = async ({ event, resolve }) => {
  const response = await resolve(event);
  // 残させず、枠の中に入れさせない（スクリプトの制限は vite.config.ts の csp）
  response.headers.set("Cache-Control", "no-store");
  response.headers.set("X-Frame-Options", "DENY");
  response.headers.set("Referrer-Policy", "no-referrer");
  response.headers.set("X-Content-Type-Options", "nosniff");
  return response;
};
