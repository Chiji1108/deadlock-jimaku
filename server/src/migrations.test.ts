import { afterAll, expect, it } from "vitest";
import { betaLimits } from "./beta";
import { open, userByCode } from "./db";
import { normalizeCode, sha256 } from "./secrets";
import { taskOf } from "./tasks";
import { migrate, testD1 } from "./test-d1";

const local = testD1();
afterAll(() => local.dispose());

it("preserves existing beta access, mixed-version usage and model choices through both 0.15 migration steps", async () => {
  const d1 = await local.open();
  const db = open(d1);
  const write = (sql: string, ...values: (number | string)[]) => d1.prepare(sql).bind(...values).run();
  const issue = async (id: string, code: string, revoked = 0) =>
    write("INSERT INTO codes (id, code_hash, created_at, day, day_usd, revoked) VALUES (?, ?, 10, '2026-12-20', 0.125, ?)",
      id, await sha256(normalizeCode(code)), revoked);
  const oldTables = () =>
    d1.prepare("SELECT COUNT(*) AS n FROM sqlite_master WHERE type = 'table' AND name IN ('codes', 'code_usage')").first<number>("n");

  await migrate(d1, 1, 12);
  await issue("one", "demo-code-1");
  await issue("two", "demo-code-2", 1);
  await write("INSERT INTO code_usage VALUES ('one','2026-12',1.25)");
  await write("INSERT INTO beta_settings VALUES ('codeDailyUsd','0.75')");
  await write("INSERT INTO tasks(name, model) VALUES ('translate','gemma-4-26b')");

  await migrate(d1, 13, 13);
  expect(await oldTables()).toBe(2);
  expect(await userByCode(db, "demo-code-1")).toMatchObject({ id: "one", dayUsd: 0.125 });
  // 旧 Worker からの新規登録、同じ人への新旧双方からの加算と管理画面での上限変更。
  await issue("three", "demo-code-3");
  await write("INSERT INTO code_usage VALUES ('three', '2026-12', 0.125)");
  await write("UPDATE user SET day_usd = day_usd + 0.125, daily_limit_usd = 0.625 WHERE id = 'one'");
  await write("UPDATE user_usage SET usd = usd + 0.125 WHERE user_id = 'one'");
  await write("UPDATE codes SET day_usd = day_usd + 0.25 WHERE id = 'one'");
  await write("UPDATE code_usage SET usd = usd + 0.25 WHERE code_id = 'one'");

  async function check() {
    expect(await userByCode(db, "demo-code-1")).toMatchObject({ id: "one", dayUsd: 0.5, dailyLimitUsd: 0.625 });
    expect(await userByCode(db, "demo-code-2")).toMatchObject({ id: "two", revoked: true });
    expect(await userByCode(db, "demo-code-3")).toMatchObject({ id: "three", dayUsd: 0.125 });
    expect((await betaLimits(db)).userDailyUsd).toBe(0.75);
    expect((await taskOf(db, "translate")).id).toBe("gemma-4-26b");
    expect((await d1.prepare("SELECT user_id, usd FROM user_usage ORDER BY user_id").all()).results).toEqual([
      { user_id: "one", usd: 1.625 },
      { user_id: "three", usd: 0.125 },
    ]);
    expect((await d1.prepare("PRAGMA foreign_key_check").all()).results).toEqual([]);
  }

  await check();
  await migrate(d1, 14, 14);
  expect(await oldTables()).toBe(0);
  await check();
});
