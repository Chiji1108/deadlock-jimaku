import { expect, test } from "vitest";
import { rankBasis, rankSize } from "./overlay-size";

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
