import { Miniflare } from "miniflare";

export function testD1() {
  // 手元の D1（保存しない）。Worker の設定（cloudflare.config.ts）には頼らない
  const mf = new Miniflare({
    telemetry: { enabled: false },
    workers: [
      {
        config: {
          name: "test",
          compatibilityDate: "2026-12-16",
          env: { DB: { type: "d1" } },
          manifest: { mainModule: "index.js", modules: { "index.js": { type: "esm", contents: "export default {}" } } },
        },
      },
    ],
  });
  return {
    open: () => mf.getD1Database("DB"),
    dispose: () => mf.dispose(),
  };
}

export async function migrate(target: D1Database, first = 1, last = Infinity) {
  // 本番と同じく、migrations/ の SQL を番号の順に当てる
  const migrations = import.meta.glob<string>("../migrations/*.sql", { query: "?raw", import: "default", eager: true });
  const sql = Object.keys(migrations)
    .filter((name) => {
      const number = Number(name.match(/\/(\d+)_/)?.[1]);
      if (!Number.isInteger(number)) throw new Error(`Invalid migration filename: ${name}`);
      return number >= first && number <= last;
    })
    .sort()
    .map((name) => migrations[name])
    .join("\n")
    .replace(/--.*$/gm, "")
    // トリガーは、中の文ごと 1 つの文
    .match(/\s*CREATE TRIGGER[\s\S]*?\bEND;|[^;]+;/g)!
    .map((s) => s.trim())
    .filter(Boolean);
  for (const statement of sql) await target.prepare(statement).run();
}
