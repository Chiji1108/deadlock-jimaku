// 字幕の作り方。モードで工程ごとの作り方がまとめて決まり、詳しく選ぶと工程ごとに変えられる。
// モードは `crates/core/src/settings.rs` の `Engines` の定数と同じ組み合わせ
// 操作パネルのモードの欄と LP のモードの節が、同じ並びと言い方で出す
import { ENGINE_PROVIDERS, PROVIDERS } from "../generated/catalog";
import type { Engines } from "../generated/Engines";
import type { Provider } from "../generated/Provider";
import type { ServerModel } from "../generated/ServerModel";

type Item = keyof Engines;

export type Option<K extends Item = Item> = {
  value: Engines[K];
  label: string;
  /** 正確さ。工程の `scale` の物差しで測った値（DESIGN.md 3 章、6.4、9.7）。測っていなければ省く */
  accuracy?: string;
  /** 確定の字幕が出るまでに、この工程がかける時間。測っていなければ省く */
  speed?: string;
  /** 話し続けた 1 時間の料金の目安（1 ドル 150 円）。無料なら「無料」。
   * 使う会社は `ENGINE_PROVIDERS`（core が決める）にあるので、ここには書かない */
  price: string;
  /** 選ぶ前に知っておくこと */
  note?: string;
};
import { engines } from "./engines-messages";
import type { Locale } from "../generated/Locale";

export const STAGES = [
  "live",
  "transcription",
  "terms",
  "translation",
  "furigana",
] as const satisfies readonly Item[];
/** モードの組み合わせ */
export const CHROME: Engines = {
  live: "chrome",
  transcription: "chrome",
  terms: "dictionary",
  translation: "chromeTranslator",
  furigana: "dictionary",
};
/** ベータ期間中は無料の組み合わせ。途中の字幕は Chrome、ほかは開発者のサーバーに頼む。モデルは、サーバーが決める（DESIGN.md 17.4） */
export const BETA: Engines = {
  live: "chrome",
  transcription: "server",
  terms: "server",
  translation: "server",
  furigana: "server",
};

/** 最高精度の組み合わせ（0.5 までの「スタンダード」）。確定の文字起こし・翻訳と用語・ふりがなを GPT で作る */
export const BEST: Engines = {
  live: "chrome",
  transcription: "gptTranscribe",
  terms: "dictionary",
  translation: "gpt61Terra",
  furigana: "llm",
};

/** Chrome+ のモード。Chrome のモードに、Chrome の中の Gemini Nano での用語の判定を足す */
export const CHROME_PLUS: Engines = { ...CHROME, terms: "geminiNano" };

/** クラウドのモード。「おすすめ」の途中の字幕を Qwen で作り、Chrome を使わない。途中の字幕には、Qwen の自分のキーが要る */
export const CLOUD: Engines = { ...BETA, live: "qwenAudioStreaming" };

/** 音声も字幕の文字も PC から出さない組み合わせ。3 つとも PC の中で動かす（DESIGN.md 9.7） */
export const LOCAL: Engines = {
  live: "haasJa",
  transcription: "whisperTurbo",
  terms: "gemma",
  translation: "gemma",
  furigana: "dictionary",
};

/** 月の目安の使い方（毎日 3 時間、30 日） */
const MONTHLY_HOURS = 3 * 30;
/** 月の目安を円にするときの 1 ドル（為替で動くので目安） */
export const YEN_PER_USD = 150;

/** 翻訳が GPT なら、用語も GPT が同時に判定する（用語の選択は使わない） */
export const llmTranslation = (t: Engines) => t.translation === "gpt61Terra";

/** 設定を辞書のみに変えた後も、同じ画面で元の判定方法へ戻せるようにする。 */
export const canCheckTerms = (t: Engines, spoken: string, targets: readonly string[]) =>
  llmTranslation(t)
    ? spoken === "ja" || targets.some((code) => code !== spoken)
    : t.terms === "server" || (spoken === "ja" && t.terms !== "dictionary");

/** 実際に使う用語の作り方 */
const effective = (t: Engines): Engines => (llmTranslation(t) ? { ...t, terms: "dictionary" } : t);

const same = (a: Engines, b: Engines) =>
  STAGES.every((item) => effective(a)[item] === effective(b)[item]);

/** 英語などでローカルの一部だけを変えるとき、途中字幕の Whisper を引き継ぐ。
 * ベータの上限で一時的に Chrome になった工程や、日本語専用の設定は保存し直さない。 */
export function editableEngines(saved: Engines, speech: string): Engines {
  return speech !== "ja" && same(saved, LOCAL) ? { ...saved, live: "whisper" } : saved;
}

/** 途中の字幕をアプリが作る（有料の音声認識につなぐ） */
export const paidLive = (t: Engines) => providerOfOption("live", t.live) !== null;

/** Chrome のウィンドウを使う（途中の字幕が Chrome） */
export const usesChrome = (t: Engines) => t.live === "chrome";

/** 発話の区切りを Chrome が決める（アプリはマイクを開かない） */
export const chromeFinals = (t: Engines) => t.transcription === "chrome";

/** その選択肢が使う会社（その鍵が要る）。無料なら null */
export const providerOfOption = <K extends Item>(item: K, value: Engines[K]): Provider | null =>
  (ENGINE_PROVIDERS[item] as Record<string, Provider | null>)[value] ?? null;

const providerOf = (t: Engines, item: Item) => providerOfOption(item, effective(t)[item]);

/** 有料の工程で使う会社（その鍵が要る）。OpenAI を先に置く */
export const providers = (t: Engines): Provider[] =>
  PROVIDERS.map((p) => p.id).filter((p) => STAGES.some((item) => providerOf(t, item) === p));

/** 有料の工程がある（鍵が要る） */
export const anyPaid = (t: Engines) => providers(t).length > 0;

/** 会社の名前 */
export const PROVIDER_NAMES = Object.fromEntries(PROVIDERS.map((p) => [p.id, p.name])) as Record<
  Provider,
  string
>;

/** Deadlock字幕のサーバーに、仕事として頼む工程がある（DESIGN.md 17.4）。会社のキーは使わず、ベータのコードが要る */
export const usesServer = (t: Engines) => STAGES.some((item) => effective(t)[item] === "server");

/** サーバーが仕事ごとに今使っているモデル（`GET /v2/models`） */
export type ServerModels = Record<string, ServerModel>;

/** サーバーに頼める工程: サーバーの仕事の名前と、サーバーのモデルを自分のキーで使う選択肢。
 * モデルの名前は `server/src/tasks.ts` のもの */
const SERVER_TASKS: { [K in Item]?: { task: string; same: Record<string, Engines[K]> } } = {
  transcription: { task: "transcribe", same: { "qwen-audio": "qwenAudio" } },
  terms: {
    task: "decide",
    same: { "pplx-decider": "pplxDecider", "pplx-decider-direct": "pplxDecider" },
  },
  translation: {
    task: "translate",
    same: {
      "hy-mt2": "hyMt2",
      "qwen-mt-flash": "qwenMtFlash",
      "qwen3.8-flash": "qwen38Flash",
      "gpt-6-luna": "gpt6LunaMt",
      "gemma-4-26b": "gemma26b",
    },
  },
  furigana: {
    task: "read",
    same: { "pplx-decider": "decider", "pplx-decider-direct": "decider" },
  },
};

/** 今の仕組みで作れない選び方。core の `Engines::sanitized` と同じ決まり。
 * Chrome の翻訳を使っている間は途中の字幕も Chrome にする。 */
export function unavailable<K extends Item>(t: Engines, item: K, value: Engines[K], speech = "ja") {
  if (speech !== "ja" && (value === "haasJa" || value === "reazonSpeech")) return true;
  if (item === "live")
    return (chromeFinals(t) || t.translation === "chromeTranslator") && value !== "chrome";
  if (item === "translation") return !usesChrome(t) && value === "chromeTranslator";
  // Gemini Nano は Chrome のページの中にある
  if (item === "terms") return llmTranslation(t) || (value === "geminiNano" && !usesChrome(t));
  return false;
}

/**
 * 正確さを、一目で比べられる 3 段階にする（値の初めの数字で決める。90% 以上は ◎、70% 以上は ○、それより下は △）。
 * 数字のないもの（GPT が翻訳と同時に判定する用語）は、いちばん正確なので ◎
 */
function grade(accuracy: string) {
  const percent = Number(/\d+/.exec(accuracy)?.[0] ?? 100);
  if (percent >= 90) return "◎";
  return percent >= 70 ? "○" : "△";
}

export type Mode = {
  name: string;
  label: string;
  /** 選ぶ理由と条件。名前の横に、短い札で出す */
  traits: string[];
  /** 1 時間の目安（DESIGN.md 3.3）。無料なら 0 */
  hourlyUsd: number;
  hint: string;
  engines: Engines;
  /** 料金の代わりに出すひとこと */
  badge?: string;
  /** 「その他のモード」を開くと出る（選ぶ人が限られる。LP には出さない） */
  more?: true;
};

/** 表示名・料金だけを切り替える。エンジンの ID、組み合わせ、課金先は全言語で共通。 */
function catalog(locale: Locale) {
  const labels = engines[locale];
  const cost = (yen: number, under = false) => {
    if (locale === "ja") return under ? `1 時間 ${yen} 円未満` : `1 時間 約 ${yen} 円`;
    const digits = yen < 5 ? 3 : 2;
    return `${under ? "Under " : "≈"}$${(yen / YEN_PER_USD).toFixed(digits)}/hr`;
  };
  /** 工程と、その作り方。無料のものを先に置く。どの選択肢も、正確さ・速さ・料金を同じ物差しで並べる */
  const ITEMS: {
    [K in Item]: { label: string; hint: string; scale: string; options: Option<K>[] };
  } = {
    live: {
      label: labels.interim,
      hint: labels.interimHint,
      scale: labels.interimScale,
      options: [
        {
          value: "chrome",
          label: "Chrome",
          accuracy: "93–96%",
          price: labels.free,
          note: labels.google,
        },
        {
          value: "gptLiveTranscribe",
          label: "GPT-Live-Transcribe",
          accuracy: "95–96%",
          price: cost(150),
        },
        {
          value: "qwenAudioStreaming",
          label: "Qwen-Audio-3.1-ASR-Flash-Streaming",
          accuracy: "95–98%",
          price: cost(7),
          note: labels.qwenLive,
        },
        {
          value: "haasJa",
          label: labels.haas,
          price: labels.free,
          note: labels.haasLive,
        },
        {
          value: "whisper",
          label: labels.whisper,
          price: labels.free,
          note: labels.whisperLive,
        },
        { value: "off", label: labels.off, price: labels.free },
      ],
    },
    transcription: {
      label: labels.final,
      hint: labels.finalHint,
      scale: labels.finalScale,
      options: [
        {
          value: "chrome",
          label: "Chrome",
          accuracy: "93–96%",
          price: labels.free,
          note: labels.chromeFinal,
        },
        {
          value: "gptTranscribe",
          label: "GPT-Transcribe",
          accuracy: "96–99%",
          speed: labels.gptTime,
          price: cost(40),
        },
        {
          value: "server",
          label: labels.server,
          price: labels.betaFree,
          note: labels.serverFinal,
        },
        {
          value: "grokVoiceTranscribe",
          label: "Grok Voice Transcribe",
          accuracy: "94–98%",
          speed: labels.grokTime,
          price: cost(15),
        },
        {
          value: "qwenAudio",
          label: "Qwen-Audio-3.1-ASR-Flash",
          accuracy: "95–98%",
          speed: labels.qwenTime,
          price: cost(2),
        },
        {
          value: "maiTranscribe",
          label: "MAI-Transcribe 2.5",
          accuracy: "97–98%",
          speed: labels.maiTime,
          price: cost(15),
          note: labels.mai,
        },
        {
          value: "haasJa",
          label: labels.haas,
          accuracy: "95–97%",
          speed: labels.haasTime,
          price: labels.free,
          note: labels.haasFinal,
        },
        {
          value: "reazonSpeech",
          label: labels.reazon,
          accuracy: "86–96%",
          speed: labels.cpuTime,
          price: labels.free,
          note: labels.reazonFinal,
        },
        {
          value: "whisperTurbo",
          label: labels.turbo,
          accuracy: "94–98%",
          speed: labels.gpuThree,
          price: labels.free,
          note: labels.turboFinal,
        },
        {
          value: "whisperLarge",
          label: labels.large,
          accuracy: "95–98%",
          speed: labels.gpuFive,
          price: labels.free,
          note: labels.largeFinal,
        },
      ],
    },
    terms: {
      label: labels.terms,
      hint: labels.termsHint,
      scale: labels.termsScale,
      options: [
        {
          value: "dictionary",
          label: labels.dictionary,
          accuracy: "43%",
          speed: labels.instant,
          price: labels.free,
          note: labels.exact,
        },
        {
          value: "geminiNano",
          label: labels.nano,
          accuracy: "71%",
          speed: labels.nanoTime,
          price: labels.free,
          note: labels.nanoHint,
        },
        {
          value: "gemma",
          label: labels.gemma,
          accuracy: "83%",
          speed: labels.gpuOne,
          price: labels.free,
          note: labels.gemmaHint,
        },
        {
          value: "decisions",
          label: labels.luna,
          accuracy: "92%",
          speed: labels.quarter,
          price: cost(4),
        },
        {
          value: "jev",
          label: "Jev",
          accuracy: "91%",
          speed: labels.fifth,
          price: cost(2),
        },
        {
          value: "drexMax",
          label: "Drex Max",
          accuracy: "96%",
          speed: labels.fourTenths,
          price: cost(2),
        },
        {
          value: "decision1",
          label: "Microsoft Decision 1",
          accuracy: "95%",
          speed: labels.half,
          price: cost(1),
        },
        {
          value: "pplxDecider",
          label: "Perplexity Decider",
          accuracy: "94%",
          speed: labels.half,
          price: cost(1, true),
        },
        {
          value: "server",
          label: labels.server,
          price: labels.betaFree,
          note: labels.serverTerms,
        },
      ],
    },
    translation: {
      label: labels.translation,
      hint: labels.translationHint,
      scale: labels.translationScale,
      options: [
        {
          value: "server",
          label: labels.server,
          price: labels.betaFree,
          note: labels.serverTranslation,
        },
        {
          value: "chromeTranslator",
          label: labels.chromeTranslation,
          accuracy: "94% / 30%",
          speed: labels.instant,
          price: labels.free,
          note: labels.chromeNote,
        },
        {
          value: "gemma",
          label: labels.gemma,
          accuracy: "100% / 100%",
          speed: labels.gpuThree,
          price: labels.free,
          note: labels.sharedGemma,
        },
        {
          value: "qwenMtFlash",
          label: "Qwen-MT-Flash",
          accuracy: "94% / 88%",
          speed: labels.quarter,
          price: cost(3),
        },
        {
          value: "hyMt2",
          label: "Hy-MT2",
          accuracy: "99% / 99%",
          speed: labels.eightTenths,
          price: cost(1),
        },
        {
          value: "qwen38Flash",
          label: "Qwen3.8 Flash",
          accuracy: "100% / 95%",
          speed: labels.second,
          price: cost(2),
          note: labels.qwenNote,
        },
        {
          value: "gpt6LunaMt",
          label: "GPT-6 Luna",
          accuracy: "98% / 98%",
          speed: labels.oneHalf,
          price: cost(2),
          note: labels.lunaNote,
        },
        {
          value: "gemma26b",
          label: "Gemma 4 26B",
          accuracy: "99% / 99%",
          speed: labels.sevenTenths,
          price: cost(1),
          note: labels.gemmaNote,
        },
        {
          value: "gpt61Terra",
          label: labels.terra,
          accuracy: "98% / 98%",
          speed: labels.twoHalf,
          price: cost(45),
          note: labels.terraHint,
        },
      ],
    },
    furigana: {
      label: labels.furigana,
      hint: labels.readingHint,
      scale: labels.readingScale,
      options: [
        {
          value: "dictionary",
          label: labels.readings,
          accuracy: "85%",
          speed: labels.instant,
          price: labels.free,
          note: labels.readingsHint,
        },
        {
          value: "server",
          label: labels.serverReadings,
          price: labels.betaFree,
          note: labels.serverReadingsHint,
        },
        {
          value: "decider",
          label: labels.decider,
          accuracy: "95%",
          speed: labels.half,
          price: cost(1, true),
          note: labels.deciderHint,
        },
        {
          value: "llm",
          label: labels.terraReading,
          accuracy: "100%",
          speed: labels.oneHalf,
          price: cost(35),
          note: labels.readingNote,
        },
        {
          value: "luna",
          label: labels.lunaReading,
          accuracy: "99%",
          speed: labels.oneTwo,
          price: cost(4),
          note: labels.readingNote,
        },
      ],
    },
  };

  /** 月の目安。「毎日 3 時間で月 約 ¥8,100（$54）」 */
  function monthly(hourlyUsd: number) {
    const usd = hourlyUsd * MONTHLY_HOURS;
    const yen = Math.round((usd * YEN_PER_USD) / 100) * 100;
    return labels.monthly(yen.toLocaleString("ja-JP"), Math.round(usd));
  }

  /** おすすめの組み合わせ。`crates/core/src/settings.rs` の `Engines::MODES` と同じ。ほかの組み合わせは「カスタム」 */
  const MODES: Mode[] = [
    {
      name: "beta",
      label: labels.recommended,
      traits: [labels.precision],
      hourlyUsd: 0,
      hint: labels.betaHint,
      engines: BETA,
      badge: labels.betaFree,
    },
    {
      name: "chrome",
      label: "Chrome",
      traits: [labels.noRelay],
      hourlyUsd: 0,
      hint: labels.chromeHint,
      engines: CHROME,
    },
    {
      name: "chromePlus",
      label: "Chrome+",
      traits: [labels.noRelay, labels.eightGb],
      hourlyUsd: 0,
      hint: labels.plusHint,
      engines: CHROME_PLUS,
    },
    {
      name: "best",
      label: labels.best,
      traits: [labels.openaiKey],
      hourlyUsd: 0.6,
      hint: labels.bestHint,
      engines: BEST,
      more: true,
    },
    {
      name: "cloud",
      label: labels.cloud,
      traits: [labels.lowMemory, labels.qwenKey],
      hourlyUsd: 0.05,
      hint: labels.cloudHint,
      engines: CLOUD,
      more: true,
    },
    {
      name: "local",
      label: labels.local,
      traits: [labels.privateMode, labels.twelveGb],
      hourlyUsd: 0,
      hint: labels.localHint,
      engines: LOCAL,
      more: true,
    },
  ];

  /** 今の選び方に合うモード。詳しく選んで変えたなら undefined */
  const modeOf = (t: Engines) => MODES.find((m) => same(m.engines, t));

  /** 画面に出す選択肢。「Deadlock字幕のサーバー」には、サーバーが今使っているモデルの名前と、同じモデルの選択肢の正確さと速さを足す。
   * モデルはサーバーが替えるので、数字はここに書かない。モデルが分からない間と、知らないモデルのときは、数字を出さない */
  function shown<K extends Item>(
    item: K,
    option: Option<K>,
    models: ServerModels | undefined,
  ): Option<K> & { model?: string } {
    const spec = SERVER_TASKS[item];
    const model = option.value === "server" && spec ? models?.[spec.task] : undefined;
    if (!spec || !model) return option;
    const match = ITEMS[item].options.find((o) => o.value === spec.same[model.id]);
    return { ...option, accuracy: match?.accuracy, speed: match?.speed, model: model.label };
  }

  /** 要る鍵の名前 */
  const keyNames = (list: Provider[]) => {
    const names = list.map((p) => PROVIDER_NAMES[p]);
    return locale === "ja"
      ? `${names.join(" と ")} の API キー`
      : `${new Intl.ListFormat("en").format(names)} API ${list.length === 1 ? "key" : "keys"}`;
  };
  /**
   * モードを見比べるための、工程ごとの正確さ（その工程で選んだ選択肢の、測った値。物差しは工程ごとに違う）。
   * 翻訳を GPT にしたモードは、用語を GPT が翻訳と同時に判定するので、用語の値はない。
   * サーバーに頼む工程は、サーバーが今使っているモデル（`models`）の値。分からなければ、その工程は出さない
   */
  function modeStats(
    t: Engines,
    models?: ServerModels,
  ): { label: string; value: string; grade: string }[] {
    const accuracy = <K extends Item>(item: K) => {
      const option = ITEMS[item].options.find((o) => o.value === t[item]);
      return option && shown(item, option, models).accuracy;
    };
    const terms = llmTranslation(t) ? labels.gpt : accuracy("terms");
    return [
      { label: labels.transcription, value: accuracy("transcription") },
      { label: labels.terms, value: terms },
      { label: labels.furigana, value: accuracy("furigana") },
    ].flatMap((stat) =>
      stat.value ? [{ label: stat.label, value: stat.value, grade: grade(stat.value) }] : [],
    );
  }

  /** 有料の工程の名前（詳しく選んだときの説明に使う） */
  const paidItems = (t: Engines) =>
    STAGES.filter((item) => providerOf(t, item)).map((item) => ITEMS[item].label);

  /** モードの値段。「無料」か「約 $0.6／時間」 */
  const price = (hourlyUsd: number) => (hourlyUsd ? labels.hourly(hourlyUsd) : labels.free);

  return {
    ITEMS,
    MODES,
    modeOf,
    shown,
    keyNames,
    price,
    monthly,
    modeStats,
    paidItems,
    enterKeys: labels.enterKeys,
  };
}

export const engineCatalog = { ja: catalog("ja"), en: catalog("en") } satisfies Record<
  Locale,
  ReturnType<typeof catalog>
>;
