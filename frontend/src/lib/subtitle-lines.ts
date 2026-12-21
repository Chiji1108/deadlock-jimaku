import type { Segment } from "../generated/Segment";
import type { Settings } from "../generated/Settings";
import type { SubtitleDisplay } from "../generated/SubtitleDisplay";
import type { Token } from "../generated/Token";

/** 翻訳先を外したとき、表示中の発話にだけ直前の段の並びを残す。 */
type Layout = { targets: string[]; position: number };
export type Caption = Segment & { fixedRows?: Layout };

export function keepCaptionRows(
  segments: Map<string, Caption>,
  layout: Layout,
  nextTargets: string[],
) {
  if (layout.targets.every((code) => nextTargets.includes(code))) return;
  for (const [id, segment] of segments) {
    if (!segment.fixedRows) segments.set(id, { ...segment, fixedRows: layout });
  }
}

/** 翻訳だけを出すか。翻訳先がなければ、話した言葉を出す */
export const translationOnly = (s: Settings) =>
  !s.subtitleDisplay.showSource && s.translateTo.length > 0;

/** 届いている訳文。書きかけのうちから出す */
export const translationsOf = (s: Segment) => s.enriched?.translations ?? s.draft ?? {};

/**
 * 1 つの字幕の中の行の並び。null は話した言葉、ほかは翻訳の言語。翻訳は `targets`（操作パネルで決めた並び）の順で、
 * 話した言葉はその `position` 番目に挟む。届いていない翻訳は飛ばす（あとから届いても、ほかの行の順は変わらない）
 */
export function rowOrder(
  translated: string[],
  targets: string[] | undefined,
  position: number,
): (string | null)[] {
  const all = [...(targets ?? []), ...translated.filter((lang) => !targets?.includes(lang))];
  const at = Math.min(position, targets?.length ?? all.length);
  return [...all.slice(0, at), null, ...all.slice(at)].filter(
    (lang) => lang === null || translated.includes(lang),
  );
}

/** 翻訳だけを出すときは、翻訳が届くまで字幕を出さない */
export const isReady = (s: Segment, { showSource }: Pick<SubtitleDisplay, "showSource">) =>
  showSource || s.enriched !== undefined || s.draft !== undefined;

/** 話した言葉の行を出すか。翻訳に失敗したら、字幕が消えないよう出す */
export const showsSource = (s: Segment, display?: Pick<SubtitleDisplay, "showSource">) =>
  display?.showSource !== false ||
  !Object.values(translationsOf(s)).some((tokens) => tokens?.length);

const written = (token: Token) => (token.t === "text" ? token.text : (token.spoken ?? ""));

/** 途中の字幕に付いていた用語 */
export const draftTerms = (s: Segment) =>
  new Set(s.tokens?.flatMap((token) => (token.t === "entity" ? [token.ref] : [])));

/** 出す文字数までのトークン。途中で切れた語はただの文字にする（ふりがなもアイコンも付けない） */
export function revealed(tokens: Token[], count: number): Token[] {
  let rest = count;
  return tokens.flatMap((token): Token[] => {
    if (rest <= 0) return [];
    const text = written(token);
    const cut = text.slice(0, rest);
    rest -= cut.length;
    return [cut === text ? token : { t: "text", text: cut }];
  });
}

type Timing = Pick<SubtitleDisplay, "maxLines" | "minReadSeconds" | "maxWaitSeconds">;

/**
 * 同時に出す数に収める。一番古い行を読み終えていれば消し、まだなら一番新しい行を待たせる。
 * 新しい行が待ちすぎたら、読み終えていなくても古い行を押し出す。`live` は話した順。
 * どちらの条件も時間がたつほど成り立つ方にしか変わらないので、消えた行は戻らない。
 * `maxLines` が 0 なら制限なし
 */
export function visibleLines(
  live: Caption[],
  now: number,
  { maxLines, minReadSeconds, maxWaitSeconds }: Timing,
): Caption[] {
  if (maxLines === 0) return live;
  const lines = [...live];
  while (lines.length > maxLines) {
    const { settledAt } = lines[0]!;
    const read = settledAt !== undefined && now - settledAt >= minReadSeconds * 1000;
    const waited = Math.max(0, now - lines.at(-1)!.startedAt) >= maxWaitSeconds * 1000;
    if (read || waited) lines.shift();
    else lines.pop();
  }
  return lines;
}
