import type { Locale } from "../../generated/Locale";

const ja = {
  standard: "標準",
  synthetic: "（合成）",
  synthesized: "・合成",
  loading: "読み込み中…",
  failed: "読み込めませんでした。開き直すと読み直します",
  noMatches: "見つかりません",
  more: "検索するとほかのフォントも出ます",
  downloading: "ダウンロード中…",
  downloadSize: (size: string) => `ダウンロード（${size}）`,
  weightFor: (subject: string) => `${subject}のフォントの太さ`,
  changeFor: (subject: string) => `${subject}のフォントを変更`,
  change: "変更",
  fontFor: (subject: string) => `${subject}のフォント`,
  find: "フォントを検索",
  installed: "この PC のフォント",
  confirm: (name: string) => `${name} をダウンロードしますか`,
  download: "ダウンロード",
  size: (size: string) => `大きさ: ${size}`,
  note: "ダウンロードしたフォントはこの PC に保存し、OBS の字幕とランクにも使います。",
};

const en: typeof ja = {
  standard: "Default",
  synthetic: "  (synthesized)",
  synthesized: "  · Synthesized",
  loading: "Loading…",
  failed: "Couldn’t load fonts. Reopen to retry.",
  noMatches: "No matching fonts",
  more: "Search to see more fonts",
  downloading: "Downloading…",
  downloadSize: (size) => `Download (${size})`,
  weightFor: (subject) => `${subject} font weight`,
  changeFor: (subject) => `Change ${subject} font`,
  change: "Change",
  fontFor: (subject) => `${subject} font`,
  find: "Search fonts",
  installed: "Installed fonts",
  confirm: (name) => `Download ${name}?`,
  download: "Download",
  size: (size) => `File size ${size}`,
  note: "Fonts are saved on this computer and available for captions and rank in OBS.",
};

export const fonts = { ja, en } satisfies Record<Locale, typeof ja>;
