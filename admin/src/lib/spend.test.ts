import { expect, it } from "vitest";
import { bars, byModel, labels, type Spend } from "./spend.ts";

const row = (day: string, task: string, model: string, usd: number, count = 1): Spend => ({
  day,
  task,
  model,
  usd,
  count,
  label: task,
  modelLabel: model,
});
const rows = [
  row("2026-12-01", "translate", "hy-mt2", 1, 10),
  row("2026-12-01", "transcribe", "qwen-audio", 4, 20),
  row("2026-12-03", "translate", "hy-mt2", 2, 30),
  row("2026-12-03", "live", "qwen-live", 0.5),
];

it("adds up each task and model, the most expensive first", () => {
  expect(byModel(rows).map((r) => [r.task, r.model, r.usd, r.count])).toEqual([
    ["transcribe", "qwen-audio", 4, 20],
    ["translate", "hy-mt2", 3, 40],
    ["live", "qwen-live", 0.5, 1],
  ]);
});

it("stacks each day by task, with the days nothing was spent, and unknown tasks as other", () => {
  const { monthly, bars: stacked } = bars(rows, "2026-12-01", "2026-12-04");
  expect(monthly).toBe(false);
  expect(stacked.map((b) => [b.bucket, b.transcribe, b.translate, b.other])).toEqual([
    ["2026-12-01", 4, 1, 0],
    ["2026-12-02", 0, 0, 0],
    ["2026-12-03", 0, 2, 0.5],
    ["2026-12-04", 0, 0, 0],
  ]);
  // 記録のある仕事だけを、決まった順で凡例に出す
  expect(labels(rows).map((s) => s.key)).toEqual(["transcribe", "translate", "other"]);
});

it("stacks by month over a long period", () => {
  const long = [
    row("2026-07-30", "translate", "hy-mt2", 1),
    row("2026-08-02", "translate", "hy-mt2", 2),
    ...rows,
  ];
  const { monthly, bars: stacked } = bars(long, "2026-07-30", "2026-12-04");
  expect(monthly).toBe(true);
  expect(stacked.map((b) => [b.bucket, b.translate])).toEqual([
    ["2026-07", 1],
    ["2026-08", 2],
    ["2026-09", 0],
    ["2026-10", 0],
    ["2026-11", 0],
    ["2026-12", 3],
  ]);
});
