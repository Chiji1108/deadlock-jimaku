import { expect, test } from "vitest";
import {
  addTranslation,
  captionRows,
  changeRows,
  changeSpeaker,
  removeTranslation,
} from "./caption-languages";

const base = {
  micLanguage: "en",
  translateTo: ["ja", "de"],
  subtitleDisplay: { sourcePosition: 1, showSource: false },
};

test("changing speech to an existing target swaps them and preserves row positions", () => {
  expect(changeSpeaker(base, "de")).toEqual({ micLanguage: "de", translateTo: ["ja", "en"] });
  expect(changeSpeaker(base, "fr")).toEqual({ micLanguage: "fr" });
  expect(captionRows(base)).toEqual(["ja", "en", "de"]);
});
test("removal keeps the source anchored to its neighbours and restores a visible last row", () => {
  expect(removeTranslation("ja")(base)).toEqual({
    translateTo: ["de"],
    subtitleDisplay: { sourcePosition: 0 },
  });
  expect(removeTranslation("ja")({ ...base, translateTo: ["ja"] })).toEqual({
    translateTo: [],
    subtitleDisplay: { sourcePosition: 0, showSource: true },
  });
});
test("reorder, quick add and remove share one limit and cannot lose the spoken row", () => {
  expect(changeRows((rows) => [...rows.slice(1), rows[0]!])(base)).toEqual({
    translateTo: ["de", "ja"],
    subtitleDisplay: { sourcePosition: 0 },
  });
  expect(addTranslation("ja")(base).translateTo).toEqual(base.translateTo);
  expect(addTranslation("fr")({ ...base, translateTo: ["ja", "de", "es", "pt-PT"] })).toEqual({});
  expect(removeTranslation("en")(base)).toEqual({});
});
