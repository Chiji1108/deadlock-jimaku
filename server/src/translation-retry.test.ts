import { describe, expect, it } from "vitest";
import { retryAfterMs, translationRetries } from "./translation-retry";

describe("translation rate limits", () => {
  it("reads both Retry-After formats and ignores expired or invalid dates", () => {
    const now = Date.UTC(2026, 0, 1);
    expect(retryAfterMs(null, now)).toBe(0);
    expect(retryAfterMs("2", now)).toBe(2000);
    expect(retryAfterMs("Thu, 01 Jan 2026 00:00:01 GMT", now)).toBe(1000);
    expect(retryAfterMs("Wed, 31 Dec 2025 23:59:59 GMT", now)).toBe(0);
    expect(retryAfterMs("busy", now)).toBe(0);
  });

  it("does not start a retry that could overrun the caption deadline", () => {
    const { schedule } = translationRetries(3000, 0);
    expect(schedule(0, null, 0, 4000)).toBeUndefined();
    expect(schedule(0, "60", 0, 100)).toBeUndefined();
    expect(schedule(0, "1", 0, 100)).toBe(1000);
    expect(schedule(1, null, 1000, 1300)).toBeUndefined();
    expect(schedule(0, null, 0, 2000)).toBe(700);
    expect(schedule(0, null, 0, 2000)).toBeUndefined();
  });

  it("counts 429 key rotation and delayed retries in a single utterance budget", () => {
    const { schedule, rotate } = translationRetries(3000);
    expect(rotate(new Response("", { headers: { "Retry-After": "60" } }))).toBe(false);
    expect(rotate(new Response(""))).toBe(true);
    expect(schedule(0, null, 0)).toBe(700);
    expect(rotate(new Response(""))).toBe(false);
    expect(schedule(1, null, 700)).toBeUndefined();
  });
});
