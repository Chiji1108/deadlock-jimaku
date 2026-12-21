// 「mise run account-smoke」専用。Rust の通信と Better Auth、D1 の移行をまとめて通す。
// リレーや外部のモデルを呼べる経路は公開しない。D1 は毎回作って捨てる。
import { execFile } from "node:child_process";
import { createServer } from "node:http";
import { promisify } from "node:util";
import { expect, test } from "vitest";
import { day } from "../src/db";
import { app } from "../src/index";
import { normalizeCode, sha256 } from "../src/secrets";
import { migrate, testD1 } from "../src/test-d1";

test.runIf(process.env.JIMAKU_ACCOUNT_SMOKE === "1")(
  "upgrades a 0.14 desktop profile, enrolls a new device and restores both against the same local Worker",
  async () => {
    const local = testD1();
    const DB = await local.open();
    const rate = { limit: async () => ({ success: true }) };
    const env = {
      DB,
      CODE_RATE: rate,
      WORDS_RATE: rate,
      BETA_QWEN_KEY: "fixture",
      SHARE_KEY: Buffer.alloc(32, 7).toString("base64"),
      BETTER_AUTH_SECRET: "fixture-only-local-0123456789abcdef",
    };
    const allowed = new Set(["/auth/sign-in/code", "/auth/sign-in/device", "/auth/register-device", "/v2/status"]);
    const server = createServer(async (req, res) => {
      try {
        if (req.method === "POST" && req.url === "/fixture/expire") {
          await DB.prepare("UPDATE session SET expires_at = 0").run();
          res.writeHead(204).end();
          return;
        }
        if (!allowed.has(req.url)) {
          res.writeHead(404).end();
          return;
        }
        const pending = [];
        const ctx = { waitUntil: (p) => pending.push(p), passThroughOnException() {}, props: {} };
        const headers = new Headers(req.headers);
        headers.set("CF-Connecting-IP", "203.0.113.5");
        const reply = await app.request(req.url, { method: req.method, headers }, env, ctx);
        await Promise.all(pending);
        const token = reply.headers.get("set-auth-token");
        if (token) res.setHeader("set-auth-token", token);
        res.writeHead(reply.status, { "Content-Type": "application/json" }).end(await reply.text());
      } catch {
        res.writeHead(500).end();
      }
    });
    try {
      await migrate(DB, 1, 12);
      await DB.prepare(`INSERT INTO codes (id,code_hash,created_at,day,day_usd,daily_limit_usd)
        VALUES ('prior', ?, 10, ?, 0.125, 0.75)`)
        .bind(await sha256(normalizeCode("K7M2-9QXT-4HNB")), day(Date.now()))
        .run();
      await DB.prepare("INSERT INTO code_usage VALUES ('prior','2026-11',1.25)").run();
      await migrate(DB, 13);
      await new Promise((resolve, reject) => server.on("error", reject).listen(0, "127.0.0.1", resolve));
      const paths = [
        "PATH",
        "HOME",
        "USER",
        "TMPDIR",
        "TEMP",
        "TMP",
        "RUSTUP_HOME",
        "RUSTUP_TOOLCHAIN",
        "CARGO_HOME",
        "CARGO_TARGET_DIR",
        "SystemRoot",
        "USERPROFILE",
        "APPDATA",
        "LOCALAPPDATA",
        "PATHEXT",
        "SDKROOT",
      ];
      const child = Object.fromEntries(paths.filter((name) => process.env[name]).map((name) => [name, process.env[name]]));
      const { stdout } = await promisify(execFile)(
        "cargo",
        ["test", "--locked", "-p", "overlays-core", "--lib", "beta_local_worker_client", "--", "--ignored"],
        { env: { ...child, JIMAKU_TEST_WORKER_PORT: String(server.address().port) }, timeout: 580000 },
      );
      expect(stdout).toContain("1 passed");
      const scalar = (sql) => DB.prepare(sql).first("n");
      expect(await scalar("SELECT COUNT(*) AS n FROM user")).toBe(2);
      expect(await scalar("SELECT count AS n FROM beta_grants WHERE place = '*'")).toBe(1);
      expect(await scalar("SELECT COUNT(DISTINCT user_id) AS n FROM session")).toBe(2);
      expect(await scalar("SELECT COUNT(*) AS n FROM user_codes WHERE code_hash LIKE 'device:%'")).toBe(1);
      expect(
        await DB.prepare(`SELECT u.day_usd, u.daily_limit_usd, m.usd FROM user u
        JOIN user_usage m ON m.user_id=u.id WHERE u.id = 'prior'`).first(),
      ).toEqual({ day_usd: 0.125, daily_limit_usd: 0.75, usd: 1.25 });
    } finally {
      server.closeAllConnections();
      if (server.listening) await new Promise((resolve) => server.close(resolve));
      await local.dispose();
    }
  },
  600000,
);
