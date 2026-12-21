import type { Settings } from "../generated/Settings";
import type { SettingsPatch } from "../generated/SettingsPatch";

export const MAX_TRANSLATE_TO = 4;
type Languages = Pick<Settings, "micLanguage" | "translateTo"> & {
  subtitleDisplay: Pick<Settings["subtitleDisplay"], "sourcePosition" | "showSource">;
};

export function captionRows({ micLanguage, translateTo, subtitleDisplay }: Languages) {
  const rows = [...translateTo];
  rows.splice(subtitleDisplay.sourcePosition, 0, micLanguage);
  return rows;
}

/** 翻訳先のひとつを話す言語に選んだら、元の言語と交換する。原文の段とフォント設定は保つ。 */
export function changeSpeaker(
  { micLanguage, translateTo }: Languages,
  next: string,
): SettingsPatch {
  if (!translateTo.includes(next)) return { micLanguage: next };
  return {
    micLanguage: next,
    translateTo: translateTo.map((code) => (code === next ? micLanguage : code)),
  };
}

/** 変更は保存する直前の行から計算し、原文だけになったら必ず表示する。 */
export const changeRows =
  (change: (rows: string[]) => string[]) =>
  (settings: Languages): SettingsPatch => {
    const rows = [...new Set(change(captionRows(settings)))];
    const at = rows.indexOf(settings.micLanguage);
    if (at < 0 || rows.length > MAX_TRANSLATE_TO + 1) return {};
    rows.splice(at, 1);
    return {
      translateTo: rows,
      subtitleDisplay: { sourcePosition: at, ...(rows.length ? {} : { showSource: true }) },
    };
  };

export const addTranslation = (code: string) => changeRows((rows) => [...rows, code]);
export const removeTranslation = (code: string) =>
  changeRows((rows) => rows.filter((row) => row !== code));

export const captionPreview = (live = false) =>
  live ? "/overlay/subtitles.html" : "/overlay/subtitles.html?preview";
