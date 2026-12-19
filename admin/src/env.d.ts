// cf workers types が作る型（.cloudflare/types）にない値。秘密（`cf workers secrets update`）か .dev.vars で入れる
declare namespace Cloudflare {
  interface Env {
    /** Cloudflare Zero Trust のチームの URL。入れなければ、管理画面は閉じている */
    TEAM_DOMAIN?: string;
    /** Access のアプリケーションの AUD */
    POLICY_AUD?: string;
    /** 手元で画面を確かめるときだけ使う（server/src/access.ts の `admitted`） */
    ADMIN_DEV_EMAIL?: string;
  }
}
