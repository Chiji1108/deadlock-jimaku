import type { Locale } from "../generated/Locale";

const labels = {
  ja: new Intl.DisplayNames("ja", { type: "language" }),
  en: new Intl.DisplayNames("en", { type: "language" }),
} satisfies Record<Locale, Intl.DisplayNames>;

/** 初回の応答を待つ間だけブラウザーの言語を使う。設定を受けたら core の判定に揃える。 */
class InterfaceLanguage {
  locale = $state<Locale>(
    typeof navigator === "undefined" || navigator.language.startsWith("ja") ? "ja" : "en",
  );

  get name() {
    return this.locale === "ja" ? "Deadlock字幕" : "Deadlock Jimaku";
  }

  set(locale: Locale) {
    this.locale = locale;
    document.documentElement.lang = locale;
    document.title = this.name;
  }

  /** 同じ言語に地域別の選択肢があるときは、両方の地域が分かる表記にする。 */
  language = (code: string) => labels[this.locale].of(code === "es" ? "es-ES" : code) ?? code;

  list(items: string[]) {
    return new Intl.ListFormat(this.locale, { type: "conjunction" }).format(items);
  }
}

export const ui = new InterfaceLanguage();
