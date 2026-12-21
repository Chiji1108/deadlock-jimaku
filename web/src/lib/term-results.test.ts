import { expect, test } from "vitest";
import { decisions } from "./term-results";

test("The cost and latency use only eligible speech clips, accuracy uses only the new written sentences", () => {
  expect(decisions).toMatchObject({requests: 4, medianMs: 160, newSentences: 32, local: 18, all: 31});
  expect(decisions.usd).toBeCloseTo(0.00002630, 9);
});
