// 管理画面の入口（DESIGN.md 17.3）。Cloudflare Access を通った人の要求だけを受ける。
// 書き換える要求（フォーム）がこのページから来たかは、SvelteKit が Origin を見て確かめる

import { error } from "@sveltejs/kit";
import type { Handle } from "@sveltejs/kit/hooks";
import { env } from "cloudflare:workers";
import { accessEmail } from "deadlock-jimaku-server/access";

export const handle: Handle = async ({ event, resolve }) => {
  // 手元で画面を確かめるとき（.dev.vars の ADMIN_DEV_EMAIL）だけ、Access を通さない。
  // 本番のホストは localhost にならないので、設定を入れても効かない
  const { hostname } = event.url;
  const local =
    hostname === "localhost" || hostname === "127.0.0.1" ? env.ADMIN_DEV_EMAIL : undefined;
  if (!local && (!env.TEAM_DOMAIN || !env.POLICY_AUD))
    error(503, "Access の設定（TEAM_DOMAIN と POLICY_AUD）がありません");
  const email = local ?? (await accessEmail(event.request, env));
  if (!email) error(401, "Cloudflare Access を通っていません");
  event.locals.email = email;

  const response = await resolve(event);
  // 残させず、枠の中に入れさせない（スクリプトの制限は vite.config.ts の csp）
  response.headers.set("Cache-Control", "no-store");
  response.headers.set("X-Frame-Options", "DENY");
  response.headers.set("Referrer-Policy", "no-referrer");
  response.headers.set("X-Content-Type-Options", "nosniff");
  return response;
};
