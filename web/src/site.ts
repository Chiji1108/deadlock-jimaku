/** リポジトリ（ダウンロード、ライセンス） */
export const REPO = "https://github.com/Chiji1108/deadlock-jimaku";
/** 連絡先（不具合の報告・要望） */
export const DISCORD = "https://discord.gg/QdVFzMBBD2";
/** 作者の配信 */
export const TWITCH = "https://www.twitch.tv/miri_ch_";

/** The static host serves /en.html as /en, and /en/privacy.html as /en/privacy. */
export function sitePaths(path: string) {
  const page = path.replace(/(index)?\.html$/, "").replace(/\/$/, "") || "/";
  const ja = page.replace(/^\/en(\/|$)/, "/");
  const en = ja === "/" ? "/en" : `/en${ja}`;
  const english = page === en;
  return {
    page, ja, en, english,
    locale: english ? "en" : "ja",
    home: english ? "/en" : "/",
    alternate: english ? ja : en,
  };
}

export const releaseFile = (name: string) => `${REPO}/releases/latest/download/${name}`;
