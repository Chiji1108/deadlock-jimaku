import { expect, test } from "vitest";
import { rankBasis, rankSize } from "./overlay-size";

test("文字の大きさが標準なら、箱は前のまま", () => {
  expect(rankBasis("gauge", "row")).toEqual([400, 112]);
  expect(rankBasis("name", "column")).toEqual([220, 164]);
  expect(rankBasis("bar", "row")).toEqual([330, 112]);
  expect(rankBasis("bar", "column")).toEqual([190, 140]);
  expect(rankBasis("icon", "column", 2)).toEqual([112, 112]);
  expect(rankSize("gauge", "row")).toEqual([330, 92]);
});

test("文字を大きくすると、文字が占める分だけ箱が広がる", () => {
  // 横は幅が伸び、高さは文字がアイコンを超えるまで変わらない
  expect(rankBasis("gauge", "row", 1.5)).toEqual([537, 112]);
  expect(rankBasis("gauge", "row", 2)).toEqual([674, 116]);
  // 縦は幅も高さも伸びる
  expect(rankBasis("gauge", "column", 2)).toEqual([424, 188]);
  // 小さくしても、アイコンの箱より小さくはならない
  expect(rankBasis("gauge", "column", 0.5)).toEqual([118, 152]);
  expect(rankBasis("bar", "column", 0.5)).toEqual([112, 131]);
});
