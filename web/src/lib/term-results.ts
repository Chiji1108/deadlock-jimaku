// /models の試験結果はビルド時に集計する。音声由来の 5 文と別に用意した評価文を混ぜない。
import run from "../../../experiments/results/term-context-015.json";

const clips = run.rows.filter(r => r.set === "clips");
const unseen = run.rows.filter(r => r.set === "unseen");
const receipts = new Map(Object.values(run.calls).map(call => [call.id, call]));
const requests = clips.flatMap(({all}) => {
  if (!all.request) return [];
  const call = receipts.get(all.request);
  if (!call) throw new Error("Missing decision receipt");
  return [call];
});
const times = requests.map(r => r.ms).sort((a, b) => a - b);
const midpoint = Math.floor(times.length / 2);
const middle = times[midpoint];
if (middle === undefined) throw new Error("No decision measurements");

export const decisions = {
  requests: requests.length,
  usd: requests.reduce((sum, r) => sum + r.input, 0) * 0.02 / 1_000_000,
  medianMs: times.length % 2 ? middle : ((times[midpoint - 1] ?? middle) + middle) / 2,
  newSentences: unseen.length,
  local: unseen.filter(r => r.local.marked === r.expected).length,
  all: unseen.filter(r => r.all.marked === r.expected).length,
};
