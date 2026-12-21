import type { Locale } from "../../generated/Locale";

const ja = {
  reset: "標準に戻す",
  close: "閉じる",
  help: "説明",
  cancel: "やめる",
  save: "保存",
};

const en: typeof ja = {
  reset: "Reset to default",
  close: "Close",
  help: "Help",
  cancel: "Cancel",
  save: "Save",
};

export const common = { ja, en } satisfies Record<Locale, typeof ja>;
