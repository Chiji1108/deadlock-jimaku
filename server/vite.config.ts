// `cf dev` と `cf build` が使う（Cloudflare の Vite の部品が、cloudflare.config.ts を読む）
import { cloudflare } from "@cloudflare/vite-plugin";
import { defineConfig } from "vite";

export default defineConfig({
  plugins: [cloudflare()],
});
