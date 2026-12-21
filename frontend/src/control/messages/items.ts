import type { Locale } from "../../generated/Locale";

const ja = {
  customTime: "数値で指定",
  itemTime: "アイテム説明を出しておく時間",
  itemTimeHelp: (min: number, max: number) =>
    `1 枚のカードを出しておく秒数（${min}〜${max}）。出しているアイテムをもう一度話すと、最初から数え直します`,
  duration: "出しておく時間（秒）",
  preview: "アイテム説明オーバーレイのプレビュー",
  title: "アイテム説明",
  resize: "大きさは、ソースを引き伸ばさずにプロパティの幅と高さを同じ割合で変えてください",
  overlay: "アイテム説明オーバーレイ",
  help: "字幕でアイテム名が出たら、そのアイテムの説明をゲーム内と同じカードで出します",
  disabled:
    "デッドロックモードがオフなので、アイテム説明は出ません（「スタジオ」か「用語」で変えられます）",
  hold: "出しておく時間",
  holdHint:
    "続けて話したアイテムは順番に 1 枚ずつ出します。出しているアイテムをもう一度話すと、最初から数え直します",
  seconds: (seconds: number) => `${seconds} 秒`,
  custom: (seconds: number) => `数値で指定しています（${seconds} 秒）`,
  language: "説明の言語",
  notSupported: "カードが対応していない言語は英語で出します",
  match: (language: string) => `話す言語に合わせる（${language}）`,
  position: "カードの位置",
  positionHint: "OBS のソースの箱の中で、カードを寄せる位置です",
  purchasePreview: "買ったアイテムのオーバーレイのプレビュー",
  purchases: "買ったアイテム",
  test: "テスト表示を出す",
  testHint: "OBS に、見本を 1 回出します",
  connect: "OBS に追加すると使えます",
  purchaseOverlay: "買ったアイテムのオーバーレイ",
  purchaseHint:
    "ゲームの画面を PC の中だけで見て、持ち物が増えたときに、買ったアイテムを出します。画像は保存も送信もしません。見るのは、このオーバーレイが OBS につながっている間だけです。ショップを開いている間は出さず、閉じたときに、増えた分をまとめて出します。売ったアイテムを買い直すと、もう一度出します（ショップを開いたまま売って買い直したときは、出しません）",
  detection:
    "OBS に追加すると、ゲームの画面を読んで、買ったアイテムを出します。ヒーローやアイテム、HUD の見た目を変える MOD を入れていると読めません。ゲームのアップデートで画面の見た目が変わったときも、読めなくなることがあります",
  placement: "位置",
  alignHint: "OBS のソースの箱の中で、表示を寄せる位置です",
  purchasesPosition: "買ったアイテムの位置",
  displayLanguage: "表示言語",
  available: "アイテム名と購入率などのラベルを表示する言語です。字幕の翻訳先には影響しません。",
  stats: "統計を添える",
  statsHelp:
    "自分のヒーローでそのアイテムが買われる割合（最近 30 日の試合）と、買われる時刻の平均を出します。めったに買われないアイテムには「珍しい」、半分以上の試合で買われるアイテムには「定番」と付けます",
};

const en: typeof ja = {
  customTime: "Custom",
  itemTime: "Item display time",
  itemTimeHelp: (min, max) =>
    `Seconds to show each card (${min}–${max}). Mentioning the item again resets its timer.`,
  duration: "Duration (seconds)",
  preview: "Item details preview",
  title: "Item details",
  resize: "Set width and height proportionally in the source properties to keep the overlay sharp.",
  overlay: "Item details overlay",
  help: "Show an in-game info card when an item is mentioned in captions.",
  disabled: "Item details are hidden. Enable Deadlock mode in Studio or Glossary.",
  hold: "Display time",
  holdHint:
    "Cards appear one at a time in the order you mention them. Repeating a name restarts the timer.",
  seconds: (seconds) => `${seconds} s`,
  custom: (seconds) => `Custom (${seconds} s)`,
  language: "Card language",
  notSupported: "Cards use English when a language is unavailable.",
  match: (language) => `Match speech (${language})`,
  position: "Card position",
  positionHint: "Choose where the card appears inside the OBS source.",
  purchasePreview: "Purchases overlay preview",
  purchases: "Purchases",
  test: "Test in OBS",
  testHint: "Show a sample purchase in OBS.",
  connect: "Add this overlay to OBS to enable testing.",
  purchaseOverlay: "Purchases overlay",
  purchaseHint:
    "While this source is connected in OBS, the app checks your inventory on this computer. It never saves or sends screenshots. New purchases appear together when you close the shop. Buying an item again shows it again, unless you sell and repurchase it in the same visit.",
  detection:
    "Add this overlay to OBS to show new purchases. Mods that change heroes, items or the HUD can interfere with detection. Game updates may also affect it.",
  placement: "Position",
  alignHint: "Choose where purchases appear inside the OBS source.",
  purchasesPosition: "Purchase position",
  displayLanguage: "Display language",
  available:
    "Choose a language for item names and stats. This won’t change your caption languages.",
  stats: "Show purchase stats",
  statsHelp:
    "Show purchase rate and average purchase time for your hero over the past 30 days. Rarely purchased items are marked “Rare”. Items bought in at least half of matches are marked “Staple”.",
};

export const items = { ja, en } satisfies Record<Locale, typeof ja>;
