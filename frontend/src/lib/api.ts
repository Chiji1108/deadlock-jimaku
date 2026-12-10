import { CALLS, type Api } from "../generated/Api";
import type { Fetched } from "../generated/Fetched";
import type { SettingsView } from "../generated/SettingsView";

/** エラーのときは本文（サーバーの説明）を投げる */
async function send<T>(path: string, init: RequestInit): Promise<T> {
  const res = await fetch(path, { method: "POST", ...init });
  if (!res.ok) throw new Error((await res.text()) || res.statusText);
  return (await res.json()) as T;
}

/** 入力がない関数は、何も渡さずに呼ぶ。出力がない関数は、何も返さない */
type Call<K extends keyof Api> = (
  ...args: Api[K]["input"] extends null
    ? [input?: null, signal?: AbortSignal]
    : [input: Api[K]["input"], signal?: AbortSignal]
) => Promise<Api[K]["output"] extends null ? void : Api[K]["output"]>;

const call =
  (name: keyof Api) =>
  (input: unknown = null, signal?: AbortSignal) =>
    send(`/api/rpc/${name}`, {
      headers: { "content-type": "application/json" },
      body: JSON.stringify(input),
      signal,
    });

export const api = {
  // core の関数。名前と型は `crates/core/src/server.rs` の `calls` から作られる
  ...(Object.fromEntries(CALLS.map((name) => [name, call(name)])) as { [K in keyof Api]: Call<K> }),
  /** 人の辞書のアイコンに、選んだ画像を保存する */
  savePersonIcon: (image: Blob) => send<Fetched>("/api/people/icon", { body: image }),
  /** 書き出したファイルの中身を読み込んで、人の辞書に足す */
  importPeople: (file: string) =>
    send<SettingsView>("/api/people/import", {
      body: file,
      headers: { "content-type": "text/plain" },
    }),
};
