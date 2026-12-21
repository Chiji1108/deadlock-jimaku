// 更新の内容（リポジトリの CHANGELOG.md）。書く場所は 1 つにして、サイトがそれを配り、アプリはサイトから読む。
// アプリに入れないのは、版を重ねるほど増えていく文を、動くのに要らないのに抱えないため。あとから直せて、画像も置ける。
// つながらないときは出せないので、「更新しました」は、次につながった起動で出る
import type { Locale } from "../generated/Locale";
import { site } from "./site";

/** 1 つの版の内容。`body` はマークダウン（箇条書き、画像、リンク） */
export type Release = { version: string; body: string };

/** `## 版` の見出しで分ける。新しい版が先。`* ` の箇条書きは、アプリに出さない細かい変更なので除く */
export function parse(markdown: string): Release[] {
  const releases: { version: string; lines: string[] }[] = [];
  for (const line of markdown.split("\n")) {
    if (line.startsWith("## ")) releases.push({ version: line.slice(3).trim(), lines: [] });
    else if (!line.startsWith("* ")) releases.at(-1)?.lines.push(line);
  }
  return releases.map(({ version, lines }) => ({ version, body: lines.join("\n").trim() }));
}

const loading: Partial<Record<Locale, Promise<Release[]>>> = {};

/** サイトから読む。読めたら覚えておき、読めなかったら次に呼ばれたときに読み直す */
export const load = (locale: Locale) =>
  (loading[locale] ??= fetch(`${site(locale)}/changelog.md`)
    .then(async (res) => {
      if (!res.ok) throw new Error(res.statusText);
      return parse(await res.text());
    })
    .catch((e: unknown) => {
      delete loading[locale];
      throw e;
    }));

/** 画像のある内容（広く出す） */
export const pictured = (releases: Release[]) => releases.some((r) => r.body.includes("!["));

/** プレリリースの印を除いた版（`0.6.0-rc.11` なら `0.6.0`）。更新の内容は、この版ごとに書く */
export const releaseOf = (version: string) => version.split("-")[0]!;

const numbers = (version: string) => version.split(".").map(Number);

/** a が b より新しい */
const newer = (a: string, b: string) => {
  const [x, y] = [numbers(a), numbers(b)];
  const at = x.findIndex((n, i) => n !== (y[i] ?? 0));
  return at !== -1 && x[at]! > (y[at] ?? 0);
};

/** まだ見ていない版の内容。`seen` がなければ（この仕組みができる前から使っている人）、今の版まで全部 */
export const unseen = (releases: Release[], seen: string | undefined, current: string) =>
  releases.filter(
    (r) => !newer(r.version, releaseOf(current)) && (seen === undefined || newer(r.version, seen)),
  );
