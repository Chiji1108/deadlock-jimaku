import { describe, expect, test } from "vitest";
import type { Glossary } from "../../generated/Glossary";
import {
  newRule,
  numbered,
  pattern,
  phraseContains,
  searchDictionary,
  updateRule,
  type Match,
} from "./review";

const seven: Match = {
  type: "match",
  text: "seven",
  reference: "hero:2",
  include: false,
  check: true,
  alternatives: [],
  reason: { type: "builtin", id: "sevenCount" },
};

describe("条件を辞書の一致箇所から作る", () => {
  test("直後の数量表現だけを変える。文末では直前の単語を使う", () => {
    const change = newRule("en", "seven", seven, " seconds.", "for ").rule;
    expect(change).toMatchObject({
      word: "seven",
      condition: "after",
      value: "seconds",
      action: "keep",
    });
    expect(pattern(change)).toBe("seven seconds");
    const final = newRule(
      "en",
      "Seven",
      { ...seven, include: true },
      "!",
      "Stand by Seven and focus ",
    ).rule;
    expect(final).toMatchObject({
      word: "Seven",
      condition: "before",
      value: "focus",
      action: "exclude",
    });
    expect(pattern(final)).toBe("focus Seven");
    expect(pattern(newRule("ja", "ポケット", undefined, "に入れる。").rule)).toBe(
      "ポケットに入れる",
    );
    expect(newRule("en", "Seven", seven, ".", "").rule.condition).toBe("always");
  });

  test("英語では部分一致を除く。全角・複数空白・繰り返しを扱う", () => {
    expect(phraseContains("en", "seventeen seconds", "seven")).toBe(false);
    expect(phraseContains("en", "seventeen, ＳＥＶＥＮ seconds", "seven")).toBe(true);
    expect(phraseContains("en", "A rapid air    drop!", "Air Drop")).toBe(true);
    expect(phraseContains("ru", "наКармане", "Карман")).toBe(false);
    expect(phraseContains("ja", "ポケットに入れる", "ポケット")).toBe(true);
    expect(phraseContains("ko", "헤이즈가 왔어.", "헤이즈")).toBe(true);
    expect(phraseContains("ko", "헤이즈가방", "헤이즈")).toBe(false);
    expect(phraseContains("ko", "내포켓을", "포켓")).toBe(false);
    expect(pattern(newRule("ko", "헤이즈", undefined, "가 뛰어.").rule)).toBe("헤이즈가");
    expect(phraseContains("zh-Hans", "击败七号英雄", "七号")).toBe(true);
    expect(phraseContains("zh-Hant", "測試", "")).toBe(false);
  });

  test("編集は優先順を保ち、削除は指定した規則だけを外す", () => {
    const first = newRule("en", "Seven").rule;
    const second = newRule("en", "Seven", seven, " seconds").rule;
    const created = updateRule([first], second);
    expect(created).toEqual([second, first]);
    const edit = { ...first, enabled: false };
    expect(updateRule(created, edit)).toEqual([second, edit]);
    expect(updateRule(created, first, true)).toEqual([second]);
    expect(created[1]?.enabled).toBe(true);
  });

  test("同じ名前の並びと元のテキスト位置を混同しない", () => {
    const parts = numbered([
      { type: "text", text: "🎮 " },
      { ...seven, include: true },
      { type: "text", text: " for " },
      seven,
    ]);
    expect(parts[1]).toMatchObject({ number: 1, index: 1, include: true });
    expect(parts[3]).toMatchObject({ number: 2, index: 3, include: false });
  });
});

test("画面言語に関係なく公式名・別名・プロフィールを検索できる", () => {
  const dictionary: Glossary = {
    clientVersion: 1,
    languages: ["ja", "en", "ru"],
    entities: {
      "hero:50": {
        kind: "hero",
        className: "pocket",
        names: { en: "Pocket", ja: "ポケット", ru: "Карман" },
        aliases: [],
      },
      "person:7": {
        kind: "person",
        className: "7",
        names: { en: "Pocket Watch", ja: "時計" },
        aliases: ["Tick"],
      },
    },
  };
  expect(searchDictionary(dictionary, "ja", "", "ＰＯＣＫＥＴ").map((r) => r.name)).toEqual([
    "ポケット",
    "時計",
  ]);
  expect(searchDictionary(dictionary, "en", "hero", "карман")[0]).toMatchObject({
    name: "Pocket",
    detail: "Карман",
  });
  expect(searchDictionary(dictionary, "ru", "person", "tick")[0]?.name).toBe("Pocket Watch");
  expect(searchDictionary(dictionary, "ja", "hero", "tick")).toEqual([]);
});
