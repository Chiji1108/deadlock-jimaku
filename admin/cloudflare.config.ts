// 管理画面（DESIGN.md 17.3）。SvelteKit を Worker にして出す。API とは別の Worker にして、Worker ごと Cloudflare Access の後ろに置く
// （API は誰でも叩けるので、同じ Worker には置けない）。
// Access は、Cloudflare の管理画面の Workers & Pages → この Worker → Access で「All traffic」を守る。
// Access を有効にしたときに出る TEAM_DOMAIN と POLICY_AUD は、`cf workers secrets update` で秘密として入れる
// （秘密は出し直しても消えない）。入れるまで、管理画面は誰も通さない
import { bindings, defineConfig } from "cf/config";

export default defineConfig({
  worker: {
    name: "deadlock-jimaku-admin",
    compatibilityDate: "2026-12-16",
    compatibilityFlags: ["nodejs_als"],
    // 覚えやすいアドレス。Access の守る対象にも、このドメインを足しておく（足すまでは、Worker が 401 で断る）
    domains: ["admin.jimaku.deadlock.jp"],
    workersDev: true,
    previewUrls: false,
    // コードが出すログだけを残す（要求ごとのログは、ヘッダーに IP アドレスが入るので切る。server と同じ）
    observability: { enabled: true, logs: { invocationLogs: false } },
    env: {
      // API の Worker と同じデータベース（表は API の側の server/migrations/ で作る）
      DB: bindings.d1({ name: "deadlock-jimaku", id: "946da22e-8b7f-4caa-93e2-f4a0bf37508c" }),
      // キーの暗号化は API の Worker に頼む（暗号化の鍵を、こちらには置かない）
      VAULT: bindings.worker({ worker: "deadlock-jimaku-api", exportName: "Vault" }),
    },
  },
});
