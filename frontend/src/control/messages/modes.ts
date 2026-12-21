import type { Locale } from "../../generated/Locale";

const ja = {
  dictionaryHint: "「用語」で判定を試す・AI に確認する範囲を選ぶ",
  bestGpu: "いちばん高性能な GPU",
  integrated: "内蔵・",
  gpu: "ローカルの AI に使う GPU",
  gpuHelp:
    "自動は、内蔵でない GPU を使います。ゲームと分けたいときは、内蔵の GPU を選べます（遅くなります）",
  perMonth: (cost: string) => `（${cost}）`,
  mode: "モード",
  others: "その他のモード（最高精度、クラウド、ローカル）",
  custom: "カスタム",
  customHint: "工程ごとに選んだ組み合わせを使っています",
  needs: "。鍵の要る工程:",
  comma: "、",
  keyList: (keys: string) => `（${keys}が要ります）`,
  noKeys: "。鍵は要りません",
  restore: "前に組んだカスタムに戻す",
  key: (provider: string) => `${provider} のキー`,
  translationOnly: "翻訳だけを出しているので、途中の字幕は出ません",
  chromeFinal: "確定の文字起こしが Chrome なら、途中の字幕も Chrome です",
  chromeTranslate: "Chrome の翻訳を使っている間は、途中の字幕も Chrome です",
  together:
    "GPT を選ぶと翻訳と用語判定を 1 回にまとめます。別の判定先を使うには翻訳方法を変更してください。",
  chromeRequired: "Chrome の翻訳は、途中の字幕が Chrome のときだけ選べます",
  title: "字幕をどこで作るか",
  modeHint: "正確さ、速さ、料金、音声の送り先が変わります。切り替えると、字幕は始め直します",
  measure: (rate: number) =>
    `料金は話し続けた1時間あたりの目安です（1ドル ${rate} 円換算）。正確さと速さは日本語音声での実測値です。`,
  advanced: "工程ごとに選ぶ",
  advancedHint: "モードは、下の工程の組み合わせです。工程ごとに変えると「カスタム」になります",
  collapse: "選択肢を閉じる",
  expand: "選択肢を開く",
  note: (text: string | undefined) => `。${text}`,
  accuracy: (value: string) => `正確さ ${value}`,
  speed: (value: string) => `速さ ${value}`,
  period: "。",
  model: (name: string) => `今のモデルは ${name}`,
};

const en: typeof ja = {
  dictionaryHint: "Test matches and choose when to use AI in Glossary",
  bestGpu: "Most powerful GPU",
  integrated: "Integrated · ",
  gpu: "GPU for local AI",
  gpuHelp:
    "Auto prefers a dedicated GPU. Choose the integrated GPU to leave the dedicated one for the game. Processing may be slower.",
  perMonth: (cost) => ` (${cost})`,
  mode: "Caption mode",
  others: "More modes",
  custom: "Custom",
  customHint: "Using a custom combination of engines",
  needs: ". Keys required for ",
  comma: ", ",
  keyList: (keys) => ` (${keys})`,
  noKeys: ". No API keys required",
  restore: "Restore previous custom settings",
  key: (provider) => `${provider} key`,
  translationOnly: "Interim captions are hidden when showing only translations.",
  chromeFinal: "Chrome handles interim captions when selected for final transcription.",
  chromeTranslate: "Chrome handles interim captions when Chrome translation is on.",
  together:
    "GPT can check terms in the same request as translation. Choose another translation method to use a separate term model.",
  chromeRequired: "Chrome translation requires Chrome for interim captions.",
  title: "How captions are made",
  modeHint:
    "Your choice affects delay, cost and where audio is processed. Switching modes restarts captions.",
  measure: (rate) =>
    `Prices are estimates per hour of continuous speech at ¥${rate} per US dollar. Accuracy and speed were measured on Japanese recordings.`,
  advanced: "Choose individual engines",
  advancedHint: "Each mode combines several engines. Changing an engine creates a custom setup.",
  collapse: "Hide options",
  expand: "Show options",
  note: (text) => `. ${text}`,
  accuracy: (value) => `Accuracy ${value}`,
  speed: (value) => `Speed ${value}`,
  period: ". ",
  model: (name) => `Current model · ${name}`,
};

export const modes = { ja, en } satisfies Record<Locale, typeof ja>;
