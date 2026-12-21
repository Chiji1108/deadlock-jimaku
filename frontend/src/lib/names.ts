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

// 一人称は原文の単語だけを強調する。単独の呼びかけなら、訳文も一人称だけにする。
type Lines = { praise: string; help: string; follow: string; me: string };

const english: Lines = { praise: ", nice!", help: "I need help!", follow: "Follow me.", me: "Me!" };
const spanish: Lines = {
  praise: ", ¡bien hecho!",
  help: "¡Necesito ayuda!",
  follow: "Sígueme.",
  me: "¡Yo!",
};
const lines: Record<string, Lines> = {
  en: english,
  ja: { praise: "、ナイス！", help: "助けて！", follow: "私についてきて。", me: "私！" },
  ru: { praise: ", отлично!", help: "Мне нужна помощь!", follow: "Иди за мной.", me: "Я!" },
  "zh-Hans": { praise: "，打得好！", help: "我需要帮助！", follow: "跟我来。", me: "我！" },
  "zh-Hant": { praise: "，打得好！", help: "我需要幫忙！", follow: "跟我來。", me: "我！" },
  ko: { praise: ", 나이스!", help: "도와줘!", follow: "나를 따라와.", me: "나!" },
  th: { praise: " เก่งมาก!", help: "ช่วยหน่อย!", follow: "ตามฉันมา", me: "ฉัน!" },
  vi: { praise: ", hay lắm!", help: "Giúp tôi với!", follow: "Theo tôi.", me: "Tôi!" },
  id: { praise: ", mantap!", help: "Aku butuh bantuan!", follow: "Ikuti aku.", me: "Aku!" },
  de: { praise: ", gut gemacht!", help: "Ich brauche Hilfe!", follow: "Folge mir.", me: "Ich!" },
  fr: { praise: ", bien joué !", help: "J’ai besoin d’aide !", follow: "Suis-moi.", me: "Moi !" },
  es: spanish,
  "es-419": spanish,
  "pt-PT": { praise: ", boa!", help: "Preciso de ajuda!", follow: "Segue-me.", me: "Eu!" },
  "pt-BR": { praise: ", mandou bem!", help: "Preciso de ajuda!", follow: "Me siga.", me: "Eu!" },
  it: { praise: ", ottimo!", help: "Mi serve aiuto!", follow: "Seguimi.", me: "Io!" },
  nl: { praise: ", goed gedaan!", help: "Ik heb hulp nodig!", follow: "Volg mij.", me: "Ik!" },
  pl: { praise: ", świetnie!", help: "Potrzebuję pomocy!", follow: "Chodź za mną.", me: "Ja!" },
  uk: { praise: ", чудово!", help: "Мені потрібна допомога!", follow: "Іди за мною.", me: "Я!" },
  cs: { praise: ", skvěle!", help: "Potřebuju pomoc!", follow: "Pojď za mnou.", me: "Já!" },
  tr: { praise: ", harika!", help: "Yardıma ihtiyacım var!", follow: "Beni takip et.", me: "Ben!" },
  el: { praise: ", μπράβο!", help: "Χρειάζομαι βοήθεια!", follow: "Ακολούθησέ με.", me: "Εγώ!" },
  hu: { praise: ", szép volt!", help: "Segítség kell!", follow: "Kövess!", me: "Én!" },
  ro: { praise: ", bravo!", help: "Am nevoie de ajutor!", follow: "Urmează-mă.", me: "Eu!" },
  bg: { praise: ", браво!", help: "Имам нужда от помощ!", follow: "Следвай ме.", me: "Аз!" },
  sv: { praise: ", snyggt!", help: "Jag behöver hjälp!", follow: "Följ mig.", me: "Jag!" },
  da: { praise: ", flot!", help: "Jeg har brug for hjælp!", follow: "Følg mig.", me: "Mig!" },
  no: { praise: ", bra jobba!", help: "Jeg trenger hjelp!", follow: "Følg meg.", me: "Jeg!" },
  fi: { praise: ", hienoa!", help: "Tarvitsen apua!", follow: "Seuraa minua.", me: "Minä!" },
};
const sample = (lang: string) => lines[lang] ?? english;

function pronounSample(lang: string, word: string) {
  if (lang === "en" && word.toLowerCase() === "i") {
    return { prefix: "", rest: " need help!", key: "help" } as const;
  }
  if (lang === "en" && word.toLowerCase() === "me") {
    return { prefix: "Follow ", rest: ".", key: "follow" } as const;
  }
  if (lang === "ja") return { prefix: "", rest: "についてきて", key: "follow" } as const;
  return { prefix: "", rest: lang.startsWith("zh-") ? "！" : "!", key: "me" } as const;
}

/** 一人称の見本の字幕。一人称に印が付き、訳文は変わらない */
export function firstPersonSample(
  { micLanguage, translateTo }: Pick<Settings, "micLanguage" | "translateTo">,
  reference: string,
  word: string,
): Segment {
  const { prefix, rest, key } = pronounSample(micLanguage, word);

  return {
    id: "first",
    startedAt: 0,
    stage: "enriched",
    lang: micLanguage,
    text: prefix + word + rest,
    enriched: {
      source: [
        ...(prefix ? [{ t: "text" as const, text: prefix }] : []),
        { t: "entity", ref: reference, spoken: word },
        { t: "text", text: rest },
      ],
      translations: Object.fromEntries(
        translateTo.map((lang) => [lang, [{ t: "text", text: sample(lang)[key] }]]),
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
  const rest = sample(micLanguage).praise;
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
            { t: "text", text: sample(lang).praise },
          ],
        ]),
      ),
    },
  };
}
