// 人や用語の、言語ごとの名前。名前を入れる言語と、入れていない言語で使う名前を、1 か所で決める
// （「プロフィール」と「用語」のタブが、同じ決まりで欄を出す）
import type { Segment } from "../generated/Segment";
import type { Settings } from "../generated/Settings";

export type Names = Record<string, string>;

/** 名前を入れる言語。話す言語、英語、翻訳先の順。英語は、翻訳先でなくても出す（ほかの言語で、入れていないときの名前になる） */
export const nameLanguages = ({
  micLanguage,
  translateTo,
}: Pick<Settings, "micLanguage" | "translateTo">) => [
  ...new Set([micLanguage, "en", ...translateTo]),
];

/** その言語の名前を替えた名前（空なら、その言語の名前を消す） */
export function renamed(names: Names, lang: string, name: string): Names {
  const next = { ...names, [lang]: name.trim() };
  if (!next[lang]) delete next[lang];
  return next;
}

/** その言語の名前を入れていないときに、字幕に出る名前。英語、日本語、ほかの順に使う（core の `vocabulary::filled` と同じ） */
export function fallbackName(names: Names, lang: string): string | undefined {
  const others = Object.entries(names).filter(([code, name]) => code !== lang && name);
  const pick = (code: string) => others.find(([other]) => other === code)?.[1];
  return pick("en") ?? pick("ja") ?? others[0]?.[1];
}

/** 見本の字幕の、名前のあとに続ける言葉。ない言語は「!」だけ */
const PRAISE: Names = {
  ja: "、ナイス！",
  en: ", nice!",
  ru: ", отлично!",
  "zh-Hans": "，打得好！",
  "zh-Hant": "，打得好！",
  ko: ", 나이스!",
};
const praise = (lang: string) => PRAISE[lang] ?? "!";

const FOLLOW: Names = {
  en: "Follow me.",
  ru: "Иди за мной.",
  "zh-Hans": "跟我来。",
  "zh-Hant": "跟我來。",
  ko: "나를 따라와.",
};

/** 一人称の見本の字幕（話す言語が日本語のとき）。一人称に印が付き、訳文は変わらない */
export function firstPersonSample(
  { translateTo }: Pick<Settings, "translateTo">,
  reference: string,
  word: string,
): Segment {
  const rest = "についてきて";
  return {
    id: "first",
    startedAt: 0,
    stage: "enriched",
    lang: "ja",
    text: word + rest,
    enriched: {
      source: [
        { t: "entity", ref: reference, spoken: word },
        { t: "text", text: rest },
      ],
      translations: Object.fromEntries(
        translateTo.map((lang) => [lang, [{ t: "text", text: FOLLOW[lang] ?? FOLLOW.en! }]]),
      ),
    },
  };
}

/** 名前を呼ぶ見本の字幕。話した文と、翻訳先ごとの訳文に、その名前（参照）を入れる */
export function nameSample(
  { micLanguage, translateTo }: Pick<Settings, "micLanguage" | "translateTo">,
  reference: string,
  spoken: string,
): Segment {
  const rest = praise(micLanguage);
  return {
    id: "name",
    startedAt: 0,
    stage: "enriched",
    lang: micLanguage,
    text: spoken + rest,
    enriched: {
      source: [
        { t: "entity", ref: reference, spoken },
        { t: "text", text: rest },
      ],
      translations: Object.fromEntries(
        translateTo.map((lang) => [
          lang,
          [
            { t: "entity", ref: reference },
            { t: "text", text: praise(lang) },
          ],
        ]),
      ),
    },
  };
}
