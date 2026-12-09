import adapter from "@sveltejs/adapter-cloudflare";
import { sveltekit } from "@sveltejs/kit/vite";
import tailwindcss from "@tailwindcss/vite";
import { defineConfig } from "vite";

export default defineConfig({
  // 開発サーバーに、SvelteKit と Svelte をまとめ直させない（サーバー側）。まとめ直すと二重に読み込まれて、
  // fail() の返す値を SvelteKit が自分のものと見分けられなくなる
  environments: { ssr: { optimizeDeps: { exclude: ["@sveltejs/kit", "svelte"] } } },
  plugins: [
    tailwindcss(),
    sveltekit({
      compilerOptions: {
        runes: ({ filename }) => (filename.includes("node_modules") ? undefined : true),
      },
      // 手元では、API の Worker（server/ の wrangler dev）と同じデータベースを開く
      adapter: adapter({ platformProxy: { persist: { path: "../server/.wrangler/state/v3" } } }),
      // SvelteKit のスクリプトだけを動かす（ほかのスクリプトが紛れ込んでも動かない）。枠の中に入れさせない
      csp: {
        directives: {
          "default-src": ["none"],
          "script-src": ["self"],
          "style-src": ["self", "unsafe-inline"],
          "img-src": ["self"],
          "connect-src": ["self"],
          "frame-ancestors": ["none"],
          "base-uri": ["none"],
          "form-action": ["self"],
        },
      },
    }),
  ],
});
