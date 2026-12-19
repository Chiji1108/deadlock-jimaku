// LP（jimaku.deadlock.jp）
import { defineConfig } from "cf/config";

export default defineConfig({
  worker: {
    name: "deadlock-jimaku-web",
    compatibilityDate: "2026-12-16",
    domains: ["jimaku.deadlock.jp"],
    // 書き出したページにない道は、404 のページを返す
    assets: { notFoundHandling: "404-page" },
    // コードが出すログだけを残す（要求ごとのログは、ヘッダーに IP アドレスが入るので切る。server と同じ）
    observability: { enabled: true, logs: { invocationLogs: false } },
  },
});
