import type { RankContent } from "../generated/RankContent";
import type { RankLayout } from "../generated/RankLayout";

/** OBS のブラウザソースの既定の大きさ（操作パネルの案内と、オーバーレイの基準を同じ値にする） */
export const SUBTITLE_SIZE: [number, number] = [1000, 400];
export const ITEMS_SIZE: [number, number] = [420, 480];
/** 買ったアイテム。3 つまで縦に並ぶ */
export const PURCHASES_SIZE: [number, number] = [380, 330];
/** アイテム説明のカード（deadlock-ui）の幅。既定のソースでは、カードを縮めてソースの幅に合わせる */
export const ITEM_CARD_WIDTH = 450;

/** アイコンだけの箱（アイコン 96 と、まわりの余白） */
const ICON = 112;
/**
 * 箱のうち、文字の大きさで変わらない分（アイコン、余白、ゲージ）と、文字が占める分（文字の大きさが標準のとき）。
 * 足すと、標準の箱になる（横は 400×112、縦は 220×164。名前を出さないときは 330×112 と 190×140）。
 * 縦に並べるときは、名前を小さく出す。幅を長いランク名に、高さをアイコン・名前・ゲージの 3 段に合わせる。
 * 名前を出さないときは、幅をエターナスの順位（#1,234 N. America）に合わせる。
 * 横の高さはアイコンで決まる（文字は、アイコンより高くなるまで箱を広げない）
 */
const BOXES = {
  row: {
    named: { fixed: [126, 34], text: [274, 41] },
    bar: { fixed: [126, 16], text: [204, 24] },
  },
  column: {
    named: { fixed: [16, 140], text: [204, 24] },
    bar: { fixed: [16, 121], text: [174, 19] },
  },
} as const;

/**
 * ランクの中身を描くときの基準の大きさ。出すものと並べ方、文字の大きさに合わせる
 * （アイコンだけなのに箱が横に広いと OBS で置きにくい。文字を大きくしたのに箱がそのままだと切れる）。
 * `textScale` は文字の大きさの、標準に対する倍率
 */
export const rankBasis = (
  content: RankContent,
  layout: RankLayout,
  textScale = 1,
): [number, number] => {
  if (content === "icon") return [ICON, ICON];
  const { fixed, text } = BOXES[layout][content === "bar" ? "bar" : "named"];
  const side = (i: 0 | 1) => Math.max(ICON, Math.round(fixed[i] + text[i] * textScale));
  return [side(0), side(1)];
};

/**
 * ランクの既定のソースの大きさ。基準を同じ比で縮めて、標準の横並びの幅を 330 にする。
 * 1080p の画面の左上に置くと、ゲームの上部バー（ヒーローの絵は x 336 から）の手前にちょうど収まる。
 * 基準のまま（幅 400）だと、長いランク名が上部バーに重なる。縦に並べるときも同じ比で縮める（アイコンの大きさが変わらない）
 */
export const rankSize = (
  content: RankContent,
  layout: RankLayout,
  textScale = 1,
): [number, number] => {
  const [width, height] = rankBasis(content, layout, textScale);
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
