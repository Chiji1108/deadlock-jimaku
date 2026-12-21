import { expect, test } from "vitest";
import { languages, sample } from "./samples";
import { sitePaths } from "../site";

test("The preview supports every app language as speech, a translation or captions alone", () => {
  expect(languages).toHaveLength(29);
  for (const { code } of languages) {
    for (const [i, ref] of ["hero:13", undefined, "item:1548066885"].entries()) {
      const caption = sample(code, "", i);
      expect(caption.text).not.toMatch(/[{}[\]|]/);
      expect(caption.text.trim()).not.toBe("");
      const source = caption.enriched!.source;
      expect(source.find(t => t.t === "entity")?.ref).toBe(ref);
      expect(caption.enriched!.translations).toEqual({});
      const translated = sample(code === "en" ? "ja" : "en", code, i);
      expect(translated.enriched!.translations[code]).toEqual(source);
    }
  }
});

test("English and Japanese versions link to one another without .html or trailing redirects", () => {
  for (const [ja, en] of [["/", "/en"], ["/terms", "/en/terms"], ["/privacy", "/en/privacy"], ["/models", "/en/models"]]) {
    expect(sitePaths(ja!).alternate).toBe(en);
    expect(sitePaths(en!).alternate).toBe(ja);
    expect(sitePaths(ja === "/" ? "/index.html" : ja + ".html").locale).toBe("ja");
    expect(sitePaths(en + ".html").locale).toBe("en");
    expect(sitePaths(en + "/").page).toBe(en);
  }
  expect(sitePaths("/en/index.html").page).toBe("/en");
});
