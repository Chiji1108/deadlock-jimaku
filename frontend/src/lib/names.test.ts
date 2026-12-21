import { describe, expect, it } from "vitest";
import { firstPersonSample, fallbackName, nameLanguages, nameSample, renamed } from "./names";

describe("nameLanguages", () => {
  it("lists the spoken language, English, then the targets, once each", () => {
    expect(nameLanguages({ micLanguage: "ja", translateTo: ["en"] })).toEqual(["ja", "en"]);
    expect(nameLanguages({ micLanguage: "ja", translateTo: ["ru", "zh-Hans"] })).toEqual([
      "ja",
      "en",
      "ru",
      "zh-Hans",
    ]);
    expect(nameLanguages({ micLanguage: "en", translateTo: ["ja"] })).toEqual(["en", "ja"]);
  });
});

describe("renamed", () => {
  it("trims the name and drops a language left empty", () => {
    expect(renamed({ ja: "ガンク" }, "ru", " Ганк ")).toEqual({ ja: "ガンク", ru: "Ганк" });
    expect(renamed({ ja: "ガンク", en: "Gank" }, "en", "  ")).toEqual({ ja: "ガンク" });
  });
});

describe("fallbackName", () => {
  it("uses English, then Japanese, then any other name", () => {
    expect(fallbackName({ ja: "ガンク", en: "Gank" }, "ru")).toBe("Gank");
    expect(fallbackName({ ja: "ガンク", ko: "갱크" }, "ru")).toBe("ガンク");
    expect(fallbackName({ ko: "갱크" }, "ru")).toBe("갱크");
  });

  it("never offers the language's own name, and has nothing when no other name exists", () => {
    expect(fallbackName({ ja: "ガンク", en: "Gank" }, "en")).toBe("ガンク");
    expect(fallbackName({ ja: "ガンク" }, "ja")).toBeUndefined();
  });
});

describe("nameSample", () => {
  it("puts the name in the spoken line and in every target", () => {
    const sample = nameSample(
      { micLanguage: "ja", translateTo: ["en", "ru", "tr"] },
      "term:w1",
      "ガンク",
    );
    expect(sample.text).toBe("ガンク、ナイス！");
    expect(Object.keys(sample.enriched!.translations)).toEqual(["en", "ru", "tr"]);
    expect(sample.enriched!.translations.ru).toEqual([
      { t: "entity", ref: "term:w1" },
      { t: "text", text: ", отлично!" },
    ]);
    expect(sample.enriched!.translations.tr![1]).toEqual({ t: "text", text: ", harika!" });
  });
});

it("marks the English pronoun in the source only", () => {
  const sample = firstPersonSample({ micLanguage: "en", translateTo: ["ja"] }, "person:a1", "me");
  expect(sample.lang).toBe("en");
  expect(sample.text).toBe("Follow me.");
  expect(sample.enriched?.source[1]).toEqual({ t: "entity", ref: "person:a1", spoken: "me" });
  expect(sample.enriched?.translations.ja).toEqual([{ t: "text", text: "私についてきて。" }]);
});

it("keeps a standalone pronoun short in every target", () => {
  const segment = firstPersonSample(
    { micLanguage: "ru", translateTo: ["en", "ja", "de"] },
    "person:a1",
    "Я",
  );
  expect(segment.text).toBe("Я!");
  expect(segment.enriched?.translations).toEqual({
    en: [{ t: "text", text: "Me!" }],
    ja: [{ t: "text", text: "私！" }],
    de: [{ t: "text", text: "Ich!" }],
  });
});
