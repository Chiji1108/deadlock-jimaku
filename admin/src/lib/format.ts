export const usd = (n: number) => "$" + n.toFixed(n < 1 ? 4 : 2);
/** 1 回あたりの額（とても小さいので、桁を多く出す） */
export const each = (usd: number, count: number) => "$" + (usd / count).toFixed(6);
export const date = (at: number | Date) =>
  new Date(at).toLocaleString("ja-JP", { dateStyle: "short", timeStyle: "short" });
/** アプリの版。0.9.6 までは版を伝えない */
export const version = (v: string | null) => v ?? "0.9.6 以前";
/** 古い口（/v1）だけを使う版か: 0.9.9 までと、版を伝えない 0.9.6 まで */
export function old(v: string | null) {
  const [major, minor] = (v ?? "0.0").split(".").map(Number);
  return major === 0 && minor! < 10;
}
