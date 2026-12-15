import { expect, test } from "vitest";
import { rankBasis, rankSize, subtitleSize } from "./overlay-size";

test("標準の見た目の箱", () => {
  expect(rankBasis("gauge", "row")).toEqual([400, 112]);
  expect(rankBasis("name", "row")).toEqual([400, 112]);
  expect(rankBasis("bar", "row")).toEqual([330, 112]);
  expect(rankBasis("gauge", "column")).toEqual([220, 164]);
  // 名前だけなら、ゲージの段がないぶん低い
  expect(rankBasis("name", "column")).toEqual([220, 140]);
  expect(rankBasis("bar", "column")).toEqual([190, 136]);
  expect(rankBasis("icon", "column", { size: 2 })).toEqual([112, 112]);
  expect(rankSize("gauge", "row")).toEqual([330, 92]);
});

test("文字を大きくすると、文字が占める分だけ箱が広がる", () => {
  // 横は幅が伸び、高さは文字がアイコンを超えてから伸びる
  expect(rankBasis("gauge", "row", { size: 1.25 })).toEqual([469, 112]);
  expect(rankBasis("gauge", "row", { size: 2 })).toEqual([674, 152]);
  // 縦は幅も高さも伸びる
  expect(rankBasis("gauge", "column", { size: 2 })).toEqual([424, 207]);
  // 小さくしても、アイコンの箱より小さくはならない
  expect(rankBasis("gauge", "column", { size: 0.5 })).toEqual([118, 144]);
  expect(rankBasis("bar", "column", { size: 0.5 })).toEqual([112, 128]);
});

test("ゲージを太くすると、縦に並べた箱が高くなる", () => {
  const thick = { gauge: { height: 24 } };
  expect(rankBasis("gauge", "column", thick)).toEqual([220, 168]);
  expect(rankBasis("bar", "column", thick)).toEqual([190, 140]);
  // 横はアイコンの高さに収まる
  expect(rankBasis("gauge", "row", thick)).toEqual([400, 112]);
  // 標準に戻した（null）なら、標準の箱
  expect(rankBasis("gauge", "column", { size: null, gauge: { height: null } })).toEqual([220, 164]);
});

const captions = (
  display: object = {},
  style: object = {},
  translateTo = ["en"],
): Parameters<typeof subtitleSize>[0] => ({
  micLanguage: "ja",
  translateTo,
  subtitleDisplay: {
    showSource: true,
    maxLines: 1,
    wrap: false,
    fontSize: 40,
    translationFontSize: 26,
    ...display,
  } as Parameters<typeof subtitleSize>[0]["subtitleDisplay"],
  subtitleStyle: {
    lineHeight: null,
    languages: {},
    outline: { width: null, color: null },
    shadow: { enabled: null, blur: null, color: null },
    background: { enabled: false, color: null, opacity: null },
    color: null,
    ...style,
  } as Parameters<typeof subtitleSize>[0]["subtitleStyle"],
});

test("字幕の箱は、折り返さず、出す数に限りがあるときだけ、出す行に合わせる", () => {
  // 8 + 40 × 1.5 + 26 × 1.5 = 107 に、上の空き 20 を足して、10 の倍数に切り上げる
  expect(subtitleSize(captions())).toEqual([1000, 130]);
  expect(subtitleSize(captions({ wrap: true }))).toEqual([1000, 400]);
  // 積み重ねるときは、その数だけ取り、間に 12 ずつ空ける（8 + 99 × 3 + 12 × 2 + 20 = 349）
  expect(subtitleSize(captions({ maxLines: 3 }))).toEqual([1000, 350]);
  expect(subtitleSize(captions({ maxLines: 3, wrap: true }))).toEqual([1000, 400]);
  // 制限なし
  expect(subtitleSize(captions({ maxLines: 0 }))).toEqual([1000, 400]);
  // 出す行がない（翻訳だけにして、翻訳先がない）
  expect(subtitleSize(captions({ showSource: false }, {}, []))).toEqual([1000, 400]);
});

test("字幕の箱の高さは、出す言葉と文字の見た目で変わる", () => {
  expect(subtitleSize(captions({}, {}, ["en", "ko"]))).toEqual([1000, 170]);
  expect(subtitleSize(captions({ showSource: false }))).toEqual([1000, 60]);
  // 言語ごとの大きさが優先する
  expect(subtitleSize(captions({}, { languages: { ja: { size: 64 }, en: { size: 40 } } }))).toEqual(
    [1000, 200],
  );
  expect(subtitleSize(captions({}, { lineHeight: 2 }))).toEqual([1000, 160]);
  // 帯は行ごとに上下の余白が付く
  expect(
    subtitleSize(captions({}, { background: { enabled: true, color: null, opacity: null } })),
  ).toEqual([1000, 140]);
});
