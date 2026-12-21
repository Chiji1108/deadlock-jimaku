import type { Locale } from "../../generated/Locale";

const ja = {
  closed: "字幕が止まっているので閉じています",
  opening: "Chrome のウィンドウを開いています",
  listening: "聞き取っています",
  preparing: "字幕の準備をしています",
  resetChrome: "Chrome をリセット",
  partialProblem: "確定の字幕は出ています。話している途中の字幕だけが止まっています。",
  install: "Google Chrome をインストールする",
  keepOpen:
    "字幕を始めると、小さな Chrome のウィンドウが開きます（閉じないでください）。音声は Google に送られます",
  reopen: "Chrome を開き直す",
  resetTitle: "Chrome をリセットしますか？",
  reset: "リセットする",
  resetData:
    "字幕に使う Chrome のウィンドウを閉じて、専用のデータを消します。ふだん使っている Chrome には影響しません。",
  resetEffect:
    "マイクの許可はもう一度聞かれ、ウィンドウで選んだマイクは戻ります。翻訳のモデルもダウンロードし直すことがあります。",
  restart: "字幕を出している間なら、Chrome は自動で起動し直します。",
  invalidKey: "英字・数字・F1〜F24 のキーを使ってください",
  modifier: "Ctrl や Shift と一緒に押してください（F1〜F24 は 1 つでも使えます）",
  shortcut: "ホットキー",
  shortcutHint:
    "ゲームをしたまま、キーで字幕を始めたり止めたりできます。押すと、始めたか止めたかを OS の通知で知らせます。デスクトップアプリが動いている間だけ効きます",
  setShortcut: "ホットキーを決める",
  press: "キーを押してください…",
  record: "キーを決める",
  clear: "外す",
  escape: "Esc でやめます",
  level: "入力レベル",
  choose: "マイクを選ぶ",
  bluetooth: "マイクが Bluetooth のイヤホンになっています",
  bluetoothHelp:
    "このまま字幕を始めると、イヤホンやヘッドホンから聞こえる音が悪くなります（Bluetooth は、マイクを使うと通話用の音に切り替わります）。配信で使っているマイクを選んでください",
  different: "Chrome が別のマイクを使っています",
  differentHelp: (wanted: string, actual: string | undefined, device: string) =>
    `Chrome が『${wanted}』を使えず、『${actual}』で聞き取っています。字幕に使う Chrome のウィンドウでマイクを選ぶか、OS の既定のマイクを『${device}』にしてください`,
  silent: "音が届いていません",
  silentHelp:
    "マイクの選択と、OS のマイクの許可（macOS: システム設定 → プライバシーとセキュリティ → マイク）を確認してください",
  customTime: "数値で指定",
  pause: "文の区切り",
  pauseHelp: (min: number, max: number) =>
    `話し終えてから、何ミリ秒黙ったら 1 つの字幕として確定するか（${min}〜${max}）`,
  silence: "黙っている長さ（ミリ秒）",
  short: "すぐ",
  shortHint: "早く確定する。文の途中で切れやすい",
  standard: "ふつう",
  recommended: "おすすめ",
  long: "つなぐ",
  longHint: "文がまとまる。確定まで少し待つ",
  microphone: "マイク",
  help: "配信に乗せている声のマイクを選んでください",
  meterHint: "字幕を始めると、マイクに届いている音の大きさが出ます",
  pauseHint: "話し終えてから、どれだけ黙ったら 1 つの字幕として確定するか",
  seconds: (seconds: number) => `${seconds} 秒`,
  custom: (ms: number) => `数値で指定しています（${ms} ミリ秒）`,
};

const en: typeof ja = {
  closed: "Closed while captions are stopped",
  opening: "Opening Chrome…",
  listening: "Listening",
  preparing: "Preparing captions…",
  resetChrome: "Reset Chrome",
  partialProblem: "Final captions are still active. Interim captions are unavailable.",
  install: "Install Google Chrome",
  keepOpen:
    "A small Chrome window opens when you start captions. Keep it open. Chrome sends your audio to Google.",
  reopen: "Reopen Chrome",
  resetTitle: "Reset Chrome?",
  reset: "Reset",
  resetData:
    "This closes the captioning window and clears its dedicated Chrome profile. Your usual Chrome profile is unaffected.",
  resetEffect:
    "You’ll need to grant microphone access again and reselect any custom microphone. Translation models may need to download again.",
  restart: "Chrome will reopen automatically if captions are running.",
  invalidKey: "Use a letter, a number or F1–F24.",
  modifier: "Add a modifier such as Ctrl or Shift. F1–F24 work on their own.",
  shortcut: "Keyboard shortcut",
  shortcutHint:
    "Start and stop captions in-game. A system notification confirms the change. Requires the desktop app to be running.",
  setShortcut: "Set caption shortcut",
  press: "Press your shortcut…",
  record: "Set shortcut",
  clear: "Remove",
  escape: "Press Esc to cancel.",
  level: "Input level",
  choose: "Choose microphone",
  bluetooth: "Bluetooth headset microphone selected",
  bluetoothHelp:
    "Using a Bluetooth microphone can switch your headphones to call quality. Select your streaming microphone to keep playback quality high.",
  different: "Chrome is using a different microphone",
  differentHelp: (wanted, actual, device) =>
    `Chrome couldn’t use “${wanted}” and is using “${actual}”. Choose a microphone in the Chrome captioning window or set “${device}” as your system default.`,
  silent: "No audio detected",
  silentHelp:
    "Check the selected microphone and system permissions. On macOS, go to System Settings → Privacy & Security → Microphone.",
  customTime: "Custom",
  pause: "Pause between captions",
  pauseHelp: (min, max) =>
    `How long to wait after you stop speaking before finalizing a caption (${min}–${max} ms).`,
  silence: "Silence (ms)",
  short: "Short",
  shortHint: "Finalize quickly. Captions may break in the middle of a sentence.",
  standard: "Normal",
  recommended: "Recommended for most speakers.",
  long: "Long",
  longHint: "Keep phrases together with a longer wait for final captions.",
  microphone: "Microphone",
  help: "Choose the microphone you use on stream.",
  meterHint: "Start captions to see the microphone level.",
  pauseHint: "How long to wait after you stop speaking before finalizing a caption.",
  seconds: (seconds) => `${seconds} s`,
  custom: (ms) => `Custom (${ms} ms)`,
};

export const audio = { ja, en } satisfies Record<Locale, typeof ja>;
