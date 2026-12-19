// LP（jimaku.deadlock.jp）。Cloudflare のアダプターで Worker にする（cloudflare.config.ts）。ページはすべて前もって書き出し、
// Workers の静的ファイル配信で返す
import cloudflare from "@astrojs/cloudflare";
import sitemap from "@astrojs/sitemap";
import svelte from "@astrojs/svelte";
import tailwindcss from "@tailwindcss/vite";
import { defineConfig } from "astro/config";

export default defineConfig({
  site: "https://jimaku.deadlock.jp",

  // /privacy を privacy.html にする（Workers の静的配信は /privacy をそのまま返し、/privacy/ に転送しない）
  build: { format: "file" },

  // 字幕とランクは、アプリの部品（frontend/src/lib）をそのまま使う
  // 検索のためのページの一覧（/sitemap-index.xml。404 は入らない）。robots.txt から案内する
  integrations: [svelte(), sitemap()],

  // 画像は変換せず、セッション（KV）も使わない。どちらも使えば、アダプターがバインディングを足す
  adapter: cloudflare({ imageService: "passthrough" }),
  session: false,

  vite: { plugins: [tailwindcss()] },
});
