import languages from "../../crates/core/src/languages.json";

/** アプリと同じ言語表。BCP 47 のコードが一致したときだけ翻訳を受け付ける。 */
const byCode = new Map(languages.map((entry) => [entry.code, entry]));

export const languageCount = byCode.size;
export const language = (code: unknown) => typeof code === "string" ? byCode.get(code) : undefined;
