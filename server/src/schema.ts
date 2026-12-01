// D1 の表（DESIGN.md 17 章）。キーとコードは、そのものを保存しない（キーは暗号化、コードはハッシュ）。
// 列の名前は snake_case（db.ts の casing）。変えたら `pnpm db:generate` で migrations/ に SQL を足す（DESIGN.md 17 章）
import { index, integer, primaryKey, real, sqliteTable, text } from "drizzle-orm/sqlite-core";

/** ベータのコード（DESIGN.md 17.2）。アプリが自動でもらい、これで使う人を見分ける */
export const codes = sqliteTable("codes", {
    id: text().primaryKey(),
    codeHash: text().notNull().unique(),
    revoked: integer({ mode: "boolean" }).notNull().default(false),
    createdAt: integer().notNull(),
    /** 1 日の上限（ドル）。NULL は既定の額（db.ts の CODE_DAILY_USD） */
    dailyLimitUsd: real(),
    /** dayUsd を数えている日（UTC の "2026-11-06"）。今の日の分だけを持ち、日が変わったら上書きする */
    day: text(),
    dayUsd: real().notNull().default(0),
    /**
     * アプリが最後にコードを確かめた日（UTC の "2026-11-21"）と、そのときのアプリの版（"0.9.7"）。アプリは字幕を始めるときと
     * 「おすすめ」を選ぶときにコードを確かめ、0.9.7 から版を伝える。版を伝えないアプリ（0.9.6 まで）は NULL。古い口をいつやめられるかを見る
     */
    seenDay: text(),
    appVersion: text(),
});

/** コードで使われた額（月ごと。月は UTC の "2026-11"） */
export const codeUsage = sqliteTable(
  "code_usage",
  {
    codeId: text()
      .notNull()
      .references(() => codes.id, { onDelete: "cascade" }),
    month: text().notNull(),
    usd: real().notNull().default(0),
  },
  (t) => [primaryKey({ columns: [t.codeId, t.month] })],
);

/**
 * ベータのコードを出した数（DESIGN.md 17.2）。同じ所に出しすぎないために数える。古い日の行は使わない。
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

/** ベータの全部のコードが、その日（UTC）に使った額。上限を、1 行の読み書きで確かめるために持つ */
export const betaSpend = sqliteTable("beta_spend", {
  day: text().primaryKey(),
  usd: real().notNull().default(0),
});

/**
 * 仕事とモデルごとの、その日（UTC）に使った額と、料金のかかった回数（DESIGN.md 17.3）。費用の内訳を見るためのもので、
 * コードとは結びつけない。途中の文字起こし（0.9.9 までのアプリ）は、30 秒ごとの見積もりを 1 回と数える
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

/** ベータの設定（管理画面から変える）。`closed` が "1" なら、コードを出さず、中継もしない */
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
 * でたらめな番号で、コードとも IP アドレスとも結びつけない。同じ人の分をまとめて入れ替える・消すためだけに使う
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
