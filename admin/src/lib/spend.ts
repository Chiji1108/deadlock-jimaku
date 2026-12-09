// 費用の記録（日・仕事・モデルごと）を、表とグラフの形にまとめる

/** 管理の処理の `spending`（server/src/admin.ts）の 1 行 */
export interface Spend {
  day: string;
  task: string;
  model: string;
  usd: number;
  count: number;
  label: string;
  modelLabel: string;
}

/** グラフの系列（仕事）。色は仕事に付けて、並びを変えない。知らない仕事（0.9.9 までの途中の文字起こし）は `other` */
export const SERIES = ["transcribe", "translate", "decide", "read", "other"] as const;
export type Series = (typeof SERIES)[number];
const series = (task: string): Series => SERIES.find((name) => name === task) ?? "other";

/** これより長い期間は、日ごとではなく月ごとの棒にする */
const DAILY_BARS = 92;
const DAY_MS = 86_400_000;

/** 仕事とモデルごとの合計。額の大きい順 */
export function byModel(rows: Spend[]) {
  const totals = new Map<string, Omit<Spend, "day">>();
  for (const { day: _, ...row } of rows) {
    const key = row.task + "\n" + row.model;
    const total = totals.get(key);
    totals.set(
      key,
      total ? { ...total, usd: total.usd + row.usd, count: total.count + row.count } : row,
    );
  }
  return [...totals.values()].sort((a, b) => b.usd - a.usd);
}

/**
 * グラフの棒。`from` から `to` まで（UTC の日。記録のない日も 0 で入れる）の、仕事ごとの額。
 * 長い期間は月ごとにまとめる
 */
export function bars(rows: Spend[], from: string, to: string) {
  const days: string[] = [];
  for (let at = Date.parse(from); at <= Date.parse(to); at += DAY_MS)
    days.push(new Date(at).toISOString().slice(0, 10));
  const monthly = days.length > DAILY_BARS;
  const bucket = (day: string) => (monthly ? day.slice(0, 7) : day);
  const empty = () => Object.fromEntries(SERIES.map((name) => [name, 0])) as Record<Series, number>;
  const stacks = new Map(days.map((day) => [bucket(day), empty()]));
  for (const row of rows) {
    const stack = stacks.get(bucket(row.day));
    if (stack) stack[series(row.task)] += row.usd;
  }
  return { monthly, bars: [...stacks].map(([bucket, stack]) => ({ bucket, ...stack })) };
}

/** 系列の名前（凡例に出す）。記録のある仕事だけ */
export function labels(rows: Spend[]) {
  const found = new Map<Series, string>();
  for (const row of rows) found.set(series(row.task), row.label);
  return SERIES.filter((name) => found.has(name)).map((name) => ({
    key: name,
    label: found.get(name)!,
  }));
}
