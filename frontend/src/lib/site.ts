import type { Locale } from "../generated/Locale";

/** アプリと同じ言語で案内を開く。 */
export const site = (locale: Locale) =>
  locale === "en" ? "https://jimaku.deadlock.jp/en" : "https://jimaku.deadlock.jp";
