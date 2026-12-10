// 使う人を見分ける（DESIGN.md 17.5）。Better Auth を載せる。払うまでは匿名サインイン（アプリが自動でする）で、
// あとから Twitch と Google の連携を足す。メールとパスワードは作らない。アプリは Web ページではないので、
// クッキーの代わりに、サインインの答えの `set-auth-token` を `Authorization: Bearer` で送る（bearer プラグイン）。
// 0.14 までのアプリはベータのコードを同じヘッダーで送る。どちらも `bearerUser` が 1 か所で受ける

import { betterAuth, type BetterAuthPlugin } from "better-auth";
import { drizzleAdapter } from "@better-auth/drizzle-adapter";
import { APIError, createAuthEndpoint, createAuthMiddleware } from "better-auth/api";
import { setSessionCookie } from "better-auth/cookies";
import { anonymous, bearer } from "better-auth/plugins";
import { admit, ANONYMOUS_NAME, anonymousEmail, betaLimits } from "./beta";
import { open, userByCode, type Db, type User } from "./db";
import type { Env } from "./relay";
import { account, session, user, verification } from "./schema";
import { newId } from "./secrets";

/** 認証の口の場所。版（`/v1`、`/v2`）の外に置く（サインインの形は Better Auth が決めるので、仕事の口の版とは別に変わる） */
export const AUTH_PATH = "/auth";

/**
 * セッションの期限（秒）。1 年。匿名の人は、切れるともう同じ人としては戻れない（サインインし直す手がかりがない）ので、
 * 長くする。使うたびに延びる（1 日に 1 度、`updateAge` の既定）ので、1 年使わなかった PC だけが切れる
 */
const SESSION_SECONDS = 60 * 60 * 24 * 365;

/** `Authorization: Bearer` の中身。認証の方式の名前は、大文字と小文字を区別しない（0.10 までのアプリは Qwen の途中の字幕だけ小文字で送る） */
const bearerOf = (headers: Headers | undefined) => headers?.get("Authorization")?.match(/^Bearer (.+)$/i)?.[1];

/**
 * コードからの引き継ぎ（`POST /auth/sign-in/code`）。0.15 からのアプリが、手元のベータのコードを `Authorization: Bearer` で示して、
 * そのコードの人としてサインインする。使った額も上限も止めた印も、その人の行にあるので、そのまま引き継がれる。
 * コードは残す（答えが届かなくても、やり直せる。0.14 に戻しても使える）。新しい人は増えないので、受ける数には数えない
 */
const codeSignIn = (db: Db, rate: RateLimit) =>
  ({
    id: "code-sign-in",
    endpoints: {
      signInCode: createAuthEndpoint("/sign-in/code", { method: "POST" }, async (ctx) => {
        const code = bearerOf(ctx.request?.headers ?? ctx.headers);
        const known = code ? await userByCode(db, code) : null;
        const found = known ? await ctx.context.internalAdapter.findUserById(known.id) : null;
        if (!found) throw new APIError("UNAUTHORIZED");
        // 引き継ぐたびにセッションが 1 つ増えるので、仕事の口と同じ数え方で限る（人ごとの 1 分あたりの回数）
        if (!(await rate.limit({ key: found.id })).success) throw new APIError("TOO_MANY_REQUESTS");
        const created = await ctx.context.internalAdapter.createSession(found.id);
        await setSessionCookie(ctx, { session: created, user: found });
        return ctx.json({ token: created.token });
      }),
    },
  }) satisfies BetterAuthPlugin;

/** 匿名サインインの口（Better Auth の中での名前） */
const ANONYMOUS_SIGN_IN = "/sign-in/anonymous";

function build(env: Env, baseURL: string) {
  const db = open(env.DB);
  return betterAuth({
    baseURL,
    basePath: AUTH_PATH,
    secret: env.BETTER_AUTH_SECRET,
    database: drizzleAdapter(db, { provider: "sqlite", schema: { user, session, account, verification } }),
    session: { expiresIn: SESSION_SECONDS },
    user: {
      // 費用の上限を数える列（schema.ts）。外からは書けない。seenDay と appVersion は、Better Auth を通さずに読み書きする
      additionalFields: {
        revoked: { type: "boolean", required: false, defaultValue: false, input: false },
        dailyLimitUsd: { type: "number", required: false, input: false },
        day: { type: "string", required: false, input: false },
        dayUsd: { type: "number", required: false, defaultValue: 0, input: false },
      },
    },
    databaseHooks: {
      user: {
        create: {
          // 新しい人の 1 日の上限は、今の設定の額（管理画面で変えると、いる人の分もまとめて書き直す。admin.ts）
          before: async (created) => ({ data: { ...created, dailyLimitUsd: (await betaLimits(db)).userDailyUsd } }),
        },
      },
    },
    hooks: {
      /**
       * 匿名サインインは、新しい人が 1 人できる。誰でも頼めるので、コードを出すのと同じ数え方で限る（beta.ts の `admit`）。
       * 断る形もコードのときと同じ（429 の `tooMany`・`full`、503 の `closed`）。Better Auth が口を決めたあとのここで
       * 確かめるので、パスの書き方で抜けられない
       */
      before: createAuthMiddleware(async (ctx) => {
        if (ctx.path !== ANONYMOUS_SIGN_IN) return;
        const ip = ctx.request?.headers.get("CF-Connecting-IP") ?? "";
        const error = await admit(db, env, ip, env.SHARE_KEY, Date.now());
        if (error) return ctx.json({ error }, { status: error === "closed" ? 503 : 429 });
      }),
    },
    advanced: {
      // IP アドレスそのものは保存しない（session.ipAddress は空になる）。Better Auth の回数の制限も IP アドレスで数えるので、
      // 一緒に切れる。新しい人を受ける数は、IP アドレスのハッシュで自前で数える（上の hooks）
      ipAddress: { disableIpTracking: true },
      database: { generateId: () => newId() },
    },
    // 名前と画像は使わない（匿名の人が好きな文字を保存できる口になる）
    disabledPaths: ["/update-user"],
    plugins: [
      anonymous({ generateName: () => ANONYMOUS_NAME, generateRandomEmail: () => anonymousEmail(newId()) }),
      // 署名のないトークンは受けない（署名の付かないベータのコードを、セッションとして探しに行かない）
      bearer({ requireSignature: true }),
      codeSignIn(db, env.CODE_RATE),
    ],
  });
}

type Auth = ReturnType<typeof build>;

/** D1 ごとに 1 つ（Worker が動いている間は使い回す） */
const built = new WeakMap<D1Database, Auth>();

/** `origin` は、この Worker の根元（`https://api.jimaku.deadlock.jp`）。要求の URL から取る */
export function authOf(env: Env, origin: string): Auth {
  let auth = built.get(env.DB);
  if (!auth) built.set(env.DB, (auth = build(env, origin)));
  return auth;
}

/**
 * `Authorization: Bearer` で送られたものの人。セッションのトークン（署名が `.` でつながっている）か、0.14 までのアプリが送る
 * ベータのコード（`.` を含まない）。どちらでもなければ null。セッションは、確かめたときに期限が延びる（1 日に 1 度）
 */
export async function bearerUser(env: Env, db: Db, request: Request): Promise<User | null> {
  const sent = bearerOf(request.headers);
  if (!sent) return null;
  if (!sent.includes(".")) return userByCode(db, sent);
  const { origin } = new URL(request.url);
  // ほかのヘッダー（クッキーなど）は渡さない。アプリが送るのは Bearer だけ
  const found = await authOf(env, origin).api.getSession({ headers: new Headers({ Authorization: `Bearer ${sent}` }) });
  if (!found) return null;
  const { id, revoked, dailyLimitUsd, day, dayUsd } = found.user;
  return { id, revoked: !!revoked, dailyLimitUsd: dailyLimitUsd ?? null, day: day ?? null, dayUsd: dayUsd ?? 0 };
}
