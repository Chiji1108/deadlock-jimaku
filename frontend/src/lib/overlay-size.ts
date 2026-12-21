import type { RankContent } from "../generated/RankContent";
import type { RankLayout } from "../generated/RankLayout";
import type { Settings } from "../generated/Settings";
import { LINE_HEIGHT, shadowOn } from "./text-style";

/** OBS のブラウザソースの既定の大きさ（操作パネルの案内と、オーバーレイの基準を同じ値にする） */
export const SUBTITLE_SIZE: [number, number] = [1000, 400];
/**
 * 字幕の既定のソースの大きさ。折り返さず、出す数にも限りがあるときは、行の数が決まるので、ちょうど収まる高さにする
 * （画面に字幕の帯を作って、場所を取らずに出す人向け）。折り返すときと制限なしのときは、行の数が決まらないので広く取る。
 * Captions.svelte の CSS と同じ値を持つ: 端の余白 8（縁取りと影が太ければ、その幅）、行の高さ、帯の上下の余白（0.08em ずつ）、
 * 字幕どうしの間 12。
 * 上には、ふりがなと縁取りと影がはみ出すぶんを空ける（いちばん大きい行の半分か、縁取りと影の幅の、大きいほう）
 */
export function subtitleSize({
  micLanguage,
  translateTo,
  subtitleDisplay: d,
  subtitleStyle: look,
}: Pick<Settings, "micLanguage" | "translateTo" | "subtitleDisplay" | "subtitleStyle">): [
  number,
  number,
] {
  const rows = [
    ...(d.showSource ? [look.languages[micLanguage]?.size ?? d.fontSize] : []),
    ...translateTo.map((lang) => look.languages[lang]?.size ?? d.translationFontSize),
  ];
  if (d.maxLines === 0 || d.wrap || rows.length === 0) return SUBTITLE_SIZE;
  const line = (look.lineHeight ?? LINE_HEIGHT) + (look.background.enabled ? 0.16 : 0);
  const edge = (look.outline.width ?? 0) / 2 + (shadowOn(look) ? (look.shadow.blur ?? 0) : 0);
  const largest = Math.max(...rows);
  const height =
    Math.max(8, largest * edge) +
    d.maxLines * rows.reduce((sum, size) => sum + size * line, 0) +
    (d.maxLines - 1) * 12 +
    largest * Math.max(0.5, edge);
  return [SUBTITLE_SIZE[0], Math.ceil(height / 10) * 10];
}
export const ITEMS_SIZE: [number, number] = [420, 480];
/** 買ったアイテム。3 つまで縦に並ぶ */
export const PURCHASES_SIZE: [number, number] = [380, 330];
/** アイテム説明のカード（deadlock-ui）の幅。既定のソースでは、カードを縮めてソースの幅に合わせる */
export const ITEM_CARD_WIDTH = 450;

/** ゲージの標準の見た目（太さは基準の箱での px） */
export const GAUGE = { height: 12, color: "#ffffff" };

/** 箱の大きさを変える見た目（文字の大きさの倍率と、ゲージの太さ） */
type RankShape = { size?: number | null; gauge?: { height?: number | null } };

/** アイコン（96）と、まわりの余白（8）。RankBadge.svelte の CSS と同じ値 */
const BADGE = 96;
const PAD = 8;
const LINE = 1.2;
/**
 * 並べ方ごとの、アイコンとの間、文字の大きさ（名前、エターナスの順位・ポイント）、名前とゲージの間、
 * 文字の幅（名前を出すときは長いランク名、出さないときはエターナスの順位「#1,234 N. America」）。
 * 縦に並べるときは、名前を小さく出す
 */
const TEXT = {
  row: { gap: 14, name: 34, points: 20, between: 6, width: { named: 274, bar: 204 } },
  column: { gap: 4, name: 20, points: 16, between: 4, width: { named: 204, bar: 174 } },
};

/**
 * ランクの中身を描くときの基準の大きさ。出すものと並べ方、文字の大きさ、ゲージの太さに合わせる
 * （アイコンだけなのに箱が横に広いと OBS で置きにくい。文字を大きくしたのに箱がそのままだと切れる）。
 * 標準の見た目では、横は 400×112（名前を出さないなら 330×112）、縦は 220×164（同じく 190×136）
 */
export const rankBasis = (
  content: RankContent,
  layout: RankLayout,
  shape: RankShape = {},
): [number, number] => {
  const icon = BADGE + PAD * 2;
  if (content === "icon") return [icon, icon];
  const t = TEXT[layout];
  const scale = shape.size ?? 1;
  const named = content !== "bar";
  const width = t.width[named ? "named" : "bar"] * scale;
  // 名前の下は、ゲージか、エターナスの順位・ポイント。高いほうに合わせる（「名前」だけのときは出さない）
  const below =
    content === "name" ? 0 : Math.max(shape.gauge?.height ?? GAUGE.height, t.points * LINE * scale);
  const height = (named ? t.name * LINE * scale + (below && t.between) : 0) + below;
  const [w, h] =
    layout === "column"
      ? [PAD * 2 + width, PAD * 2 + BADGE + t.gap + height]
      : [PAD * 2 + BADGE + t.gap + width, PAD * 2 + height];
  return [Math.max(icon, Math.ceil(w)), Math.max(icon, Math.ceil(h))];
};

/**
 * ランクの既定のソースの大きさ。基準を同じ比で縮めて、標準の横並びの幅を 330 にする。
 * 1080p の画面の左上に置くと、ゲームの上部バー（ヒーローの絵は x 336 から）の手前にちょうど収まる。
 * 基準のまま（幅 400）だと、長いランク名が上部バーに重なる。縦に並べるときも同じ比で縮める（アイコンの大きさが変わらない）
 */
export const rankSize = (
  content: RankContent,
  layout: RankLayout,
  shape?: RankShape,
): [number, number] => {
  const [width, height] = rankBasis(content, layout, shape);
  const factor = 330 / 400;
  return [Math.round(width * factor), Math.round(height * factor)];
};

/**
 * ブラウザソースの大きさと既定の大きさの比（幅と高さの小さい方。片方だけ変えても切れない）を求め、変わるたびに渡す。
 * OBS でソースを引き伸ばすと描いた絵を拡大するのでぼやけるが、プロパティの幅と高さを変えれば描き直すのでくっきりする。
 * 字幕は幅で折り返すので使わない
 */
export function fitSource(
  [width, height]: [number, number],
  apply: (scale: number) => void,
): () => void {
  const fit = () => {
    // 隠れているソースは大きさが 0 のことがある。0 倍にすると何も見えなくなるので、決まるまで待つ
    if (window.innerWidth === 0 || window.innerHeight === 0) return;
    apply(Math.min(window.innerWidth / width, window.innerHeight / height));
  };
  fit();
  window.addEventListener("resize", fit);
  return () => window.removeEventListener("resize", fit);
}

/** 長いランク名やアイテム説明がソースを超えるときだけ、選んだ位置を基準に縮める。
 * 文字や画像が読み込まれたあとも測り直す。scale は観測中のレイアウト寸法を変えない。 */
export function fitCard(card: HTMLElement) {
  const stage = card.parentElement;
  if (!stage) return;
  const sizes = new ResizeObserver(() => {
    if (!stage.clientWidth || !stage.clientHeight || !card.offsetWidth || !card.offsetHeight)
      return;
    const factor = Math.min(
      1,
      stage.clientWidth / card.offsetWidth,
      stage.clientHeight / card.offsetHeight,
    );
    card.style.scale = String(factor);
  });
  sizes.observe(card);
  sizes.observe(stage);
  return { destroy: () => sizes.disconnect() };
}
