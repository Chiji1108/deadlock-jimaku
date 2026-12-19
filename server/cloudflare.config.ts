// API（api.jimaku.deadlock.jp。DESIGN.md 17 章）
import { bindings, defineConfig } from "cf/config";

export default defineConfig({
  worker: {
    name: "deadlock-jimaku-api",
    compatibilityDate: "2026-12-16",
    entrypoint: "src/worker.ts",
    domains: ["api.jimaku.deadlock.jp"],
    // Workers Logs には、コードが出すログ（console.error など）だけを残す。要求ごとのログ（invocation logs）は
    // 要求のヘッダーを残し、そこに IP アドレス（cf-connecting-ip）が入るので切る（プライバシーポリシーの「おすすめ」の節）
    observability: { enabled: true, logs: { invocationLogs: false } },
    env: {
      // 使う人（Better Auth の表）と使われた額、開発者のキー。表は migrations/ にあり、
      // `cf d1 migrations apply <id>` で当てる（手元は --local）。手元のテストと開発では、本番の表を使わない
      DB: bindings.d1({ name: "deadlock-jimaku", id: "946da22e-8b7f-4caa-93e2-f4a0bf37508c" }),
      // 人ごとの 1 分あたりの要求数（index.ts の relayCode、v2.ts の asker。名前は、コードで見分けていたころのもの）。
      // 根拠は DESIGN.md 17.2。場所ごとの近似の値
      CODE_RATE: bindings.rateLimit({ namespace: "1006", simple: { limit: 600, period: 60 } }),
      // 用語の共有（v2.ts の /words）。コードが要らない口なので、同じ所からの数を限る。アプリは、変えて少し待ってから 1 回だけ送る
      WORDS_RATE: bindings.rateLimit({ namespace: "1007", simple: { limit: 10, period: 60 } }),
      // SHARE_KEY（キーを暗号化する鍵）と BETTER_AUTH_SECRET（セッションのトークンに署名する鍵。`openssl rand -base64 32`）は、
      // `cf workers secrets update` で入れる。手元では server/.dev.vars に書く
    },
  },
});
