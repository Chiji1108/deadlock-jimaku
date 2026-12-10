// D1 の表（DESIGN.md 17 章）。キーとコードは、そのものを保存しない（キーは暗号化、コードはハッシュ）。
// user・session・account・verification は Better Auth の表（auth.ts。形は Better Auth が決める）。
// 列の名前は snake_case（db.ts の casing）。変えたら `pnpm db:generate` で migrations/ に SQL を足す（DESIGN.md 17 章）
import { index, integer, primaryKey, real, sqliteTable, text } from "drizzle-orm/sqlite-core";

/**
 * 使う人（DESIGN.md 17.5）。Better Auth の表に、費用の上限を数える列を足したもの。払うまでは匿名（`isAnonymous`）で、
 * アプリが自動でサインインする。古い版のアプリ（0.14 まで）のコードにも、1 つずつ匿名の人がいる（`codes`）。
 * `name`・`email`・`image` は Better Auth が要る列で、匿名の人には決まった名前と、届かないアドレスが入る
 */
export const user = sqliteTable("user", {
  id: text().primaryKey(),
  name: text().notNull(),
  email: text().notNull().unique(),
  emailVerified: integer({ mode: "boolean" }).notNull().default(false),
  image: text(),
  createdAt: integer({ mode: "timestamp_ms" }).notNull(),
  updatedAt: integer({ mode: "timestamp_ms" }).notNull(),
  isAnonymous: integer({ mode: "boolean" }).notNull().default(false),
  /** 止めた人（管理画面から）。仕事を頼めない */
  revoked: integer({ mode: "boolean" }).notNull().default(false),
  /** 1 日の上限（ドル）。NULL は既定の額（db.ts の USER_DAILY_USD） */
  dailyLimitUsd: real(),
  /** dayUsd を数えている日（UTC の "2026-11-06"）。今の日の分だけを持ち、日が変わったら上書きする */
  day: text(),
  dayUsd: real().notNull().default(0),
  /**
   * アプリが最後に状態を確かめた日（UTC の "2026-11-21"）と、そのときのアプリの版（"0.9.7"）。アプリは字幕を始めるときと
   * 「おすすめ」を選ぶときに確かめ、0.9.7 から版を伝える。版を伝えないアプリ（0.9.6 まで）は NULL。古い口をいつやめられるかを見る
   */
  seenDay: text(),
  appVersion: text(),
});

/**
 * サインインした印（Better Auth）。アプリは `token` に署名の付いたものを資格情報ストアに持ち、`Authorization: Bearer` で送る。
 * `ipAddress` は入れない設定にしている（auth.ts。IP アドレスそのものは保存しない）
 */
export const session = sqliteTable(
  "session",
  {
    id: text().primaryKey(),
    expiresAt: integer({ mode: "timestamp_ms" }).notNull(),
    token: text().notNull().unique(),
    createdAt: integer({ mode: "timestamp_ms" }).notNull(),
    updatedAt: integer({ mode: "timestamp_ms" }).notNull(),
    ipAddress: text(),
    userAgent: text(),
    userId: text()
      .notNull()
      .references(() => user.id, { onDelete: "cascade" }),
  },
  (t) => [index("session_user_id").on(t.userId)],
);

/** 外のアカウントとの結びつき（Better Auth）。Twitch と Google の連携を足すまでは、行がない */
export const account = sqliteTable(
  "account",
  {
    id: text().primaryKey(),
    accountId: text().notNull(),
    providerId: text().notNull(),
    userId: text()
      .notNull()
      .references(() => user.id, { onDelete: "cascade" }),
    accessToken: text(),
    refreshToken: text(),
    idToken: text(),
    accessTokenExpiresAt: integer({ mode: "timestamp_ms" }),
    refreshTokenExpiresAt: integer({ mode: "timestamp_ms" }),
    scope: text(),
    password: text(),
    createdAt: integer({ mode: "timestamp_ms" }).notNull(),
    updatedAt: integer({ mode: "timestamp_ms" }).notNull(),
  },
  (t) => [index("account_user_id").on(t.userId)],
);

/** 連携の途中の値（Better Auth）。連携を足すまでは、行がない */
export const verification = sqliteTable(
  "verification",
  {
    id: text().primaryKey(),
    identifier: text().notNull(),
    value: text().notNull(),
    expiresAt: integer({ mode: "timestamp_ms" }).notNull(),
    createdAt: integer({ mode: "timestamp_ms" }).notNull(),
    updatedAt: integer({ mode: "timestamp_ms" }).notNull(),
  },
  (t) => [index("verification_identifier").on(t.identifier)],
);

/**
 * ベータのコード（DESIGN.md 17.2）。0.14 までのアプリが自動でもらい、`Authorization: Bearer` で送る。コードごとに匿名の人が
 * 1 人いて、費用はその人に数える。0.15 からのアプリは、手元のコードを示して、その人としてサインインする（引き継ぎ）。
 * 表の名前が `codes` でないのは、0.14 までの `codes`（額も持っていた）を残したまま、新しい表を足せるようにするため（17.5）
 */
export const codes = sqliteTable("user_codes", {
  codeHash: text().primaryKey(),
  userId: text()
    .notNull()
    .references(() => user.id, { onDelete: "cascade" }),
});

/** その人が使った額（月ごと。月は UTC の "2026-11"） */
export const userUsage = sqliteTable(
  "user_usage",
  {
    userId: text()
      .notNull()
      .references(() => user.id, { onDelete: "cascade" }),
    month: text().notNull(),
    usd: real().notNull().default(0),
  },
  (t) => [primaryKey({ columns: [t.userId, t.month] })],
);

/**
 * 新しく作った人の数（匿名サインインと、古い版のアプリに出したコード。DESIGN.md 17.2）。同じ所に作りすぎないために数える。古い日の行は使わない。
 * 用語の共有で受けた新しい番号の数（8.7）も、ここで数える（`place` が "words"）
 */
export const betaGrants = sqliteTable(
  "beta_grants",
  {
    /** UTC の "2026-11-11" */
    day: text().notNull(),
    /** IP アドレス（IPv6 は先頭の 64 ビット）と日付のハッシュ（IP アドレスそのものは保存しない）。"*" はその日の合計、"words" は用語の共有の新しい番号 */
    place: text().notNull(),
    count: integer().notNull().default(0),
  },
  (t) => [primaryKey({ columns: [t.day, t.place] })],
);

/** ベータの全員が、その日（UTC）に使った額。上限を、1 行の読み書きで確かめるために持つ */
export const betaSpend = sqliteTable("beta_spend", {
  day: text().primaryKey(),
  usd: real().notNull().default(0),
});

/**
 * 仕事とモデルごとの、その日（UTC）に使った額と、料金のかかった回数（DESIGN.md 17.3）。費用の内訳を見るためのもので、
 * 人とは結びつけない。途中の文字起こし（0.9.9 までのアプリ）は、30 秒ごとの見積もりを 1 回と数える
 */
export const taskSpend = sqliteTable(
  "task_spend",
  {
    day: text().notNull(),
    /** "translate" など（tasks.ts の TASKS）と、0.9.9 までのアプリだけが使う "live" */
    task: text().notNull(),
    /** tasks.ts でのモデルの名前 */
    model: text().notNull(),
    usd: real().notNull().default(0),
    count: integer().notNull().default(0),
  },
  (t) => [primaryKey({ columns: [t.day, t.task, t.model] })],
);

/**
 * ベータで使う開発者のキー（DESIGN.md 17.3）。会社ごとに複数置ける（回数の上限に当たったら、次のキーに回す）。
 * 管理画面から足す。キーそのものは保存しない（暗号化）
 */
export const betaKeys = sqliteTable(
  "beta_keys",
  {
    id: text().primaryKey(),
    provider: text({ enum: ["qwen", "openrouter", "perplexity", "openai"] }).notNull(),
    /** base64(iv || AES-GCM の暗号文) */
    encryptedKey: text().notNull(),
    /** 見分けるための、キーの終わりの 4 文字 */
    tail: text().notNull(),
    memo: text().notNull().default(""),
    enabled: integer({ mode: "boolean" }).notNull().default(true),
    /** 外に断られた回数と、最後に断られたとき（ミリ秒）とその理由（HTTP の番号と、外が返した本文の先頭） */
    failures: integer().notNull().default(0),
    failedAt: integer(),
    failedStatus: integer(),
    failedReason: text(),
    createdAt: integer().notNull(),
  },
  (t) => [index("beta_keys_provider").on(t.provider)],
);

/** ベータの設定（管理画面から変える）。`closed` が "1" なら、新しい人を受けず、中継もしない */
export const betaSettings = sqliteTable("beta_settings", {
  name: text().primaryKey(),
  value: text().notNull(),
});

/**
 * 仕事の口（/v2。DESIGN.md 17.4）ごとの、どのモデルで作るかと、動かすか止めるか。管理画面から替える。
 * 行のない仕事は、既定のモデルで動かす（tasks.ts）
 */
export const tasks = sqliteTable("tasks", {
  /** "translate" など（tasks.ts の TASKS） */
  name: text().primaryKey(),
  /** tasks.ts が知っているモデルの名前。知らない名前（消したモデル）なら、既定のモデルで作る */
  model: text().notNull(),
  enabled: integer({ mode: "boolean" }).notNull().default(true),
});

/**
 * 共有された用語（DESIGN.md 8.7）。「用語を送って協力する」を選んだ人のアプリが送る、自分で足した用語（`added`）と、
 * 切った標準の用語（`off`）。標準の用語の一覧を手で直すときの材料にする。誰のものかは持たない: `install` はアプリが作る
 * でたらめな番号で、使う人（`user`）とも IP アドレスとも結びつけない。同じ人の分をまとめて入れ替える・消すためだけに使う
 */
export const sharedWords = sqliteTable(
  "shared_words",
  {
    install: text().notNull(),
    kind: text({ enum: ["added", "off"] }).notNull(),
    /** `added` は言語ごとの書き方の JSON（言語の順に並べる。`{"en":"Gank","ja":"ガンク"}`）。`off` は用語の参照（`term:farm`） */
    word: text().notNull(),
    /** 最後に送られた日（UTC の "2026-12-01"） */
    day: text().notNull(),
  },
  (t) => [primaryKey({ columns: [t.install, t.kind, t.word] }), index("shared_words_word").on(t.kind, t.word)],
);
