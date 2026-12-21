import { describe, expect, it } from "vitest";
import { fitCaptions } from "./fit-captions";

describe("fitCaptions", () => {
  it("shows whole utterances with their translations, including the inter-utterance gap", () => {
    expect(fitCaptions([182, 154, 60], 384, 12)).toEqual({ first: 1, scale: 1 });
    expect(fitCaptions([182, 154, 60], 420, 12)).toEqual({ first: 0, scale: 1 });
    expect(fitCaptions([25, 300, 40], 200, 12)).toEqual({ first: 2, scale: 1 });
  });

  it("shrinks only a single oversized utterance and releases it when space returns", () => {
    expect(fitCaptions([60, 480], 240, 12)).toEqual({ first: 1, scale: 0.5 });
    expect(fitCaptions([60, 480], 480, 12)).toEqual({ first: 1, scale: 1 });
    expect(fitCaptions([], 480, 12)).toEqual({ first: 0, scale: 1 });
    expect(fitCaptions([0], 0, 12)).toEqual({ first: 0, scale: 1 });
  });
});
