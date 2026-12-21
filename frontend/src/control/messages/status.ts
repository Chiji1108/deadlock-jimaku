import type { Locale } from "../../generated/Locale";
import type { StorageNotice } from "../../generated/StorageNotice";

const ja = {
  stopped: "止まっています",
  needChrome: "Google Chrome が必要です",
  chromeClosed: "Chrome が閉じられました。開き直すと字幕を再開できます。",
  chromeUnreachable: "Chrome に接続できません。Chrome を開き直してください。",
  chromeCrashed: "字幕用のページが停止しました。Chrome を開き直してください。",
  japaneseOnly: "選択中の文字起こしは日本語専用です。",
  changeEngine: "字幕モードを変更",
  noWindow: "Chrome のウィンドウが開いていません",
  paused: "再開を待っています",
  active: "字幕を出しています",
  preparing: "準備しています…",
  connecting: "アプリに接続しています…",
  idle: "停止中",
  progress: (done: string, total: string) =>
    `ローカルのモデルをダウンロードしています（${done} / ${total} GB）…`,
  model: "ローカルのモデルを準備しています（初回はダウンロードします）…",
  silent: "音が届いていません",
  reset: "Chrome をリセットしました",
  sessionDeleted: "回を削除しました",
  statsDeleted: "統計をすべて削除しました",
  saved: "保存しました",
  deleted: "削除しました",
  downloading: (font: string) => `${font} をダウンロードしています`,
  downloaded: (font: string) => `${font} をダウンロードしました`,
  loadingGame: "ゲームのデータを読み込んでいます。少し待ってから、もう一度押してください",
  ownKeys: "自分の API キーで続けています",
  chrome: "Chrome の作り方で続けています",
  retryStop: "停止状態を保存",
  storage: {
    stopPending: {
      title: "マイクは停止しました。停止状態を保存できません",
      detail:
        "次の起動時にマイクが再開する可能性があります。ディスクの空き容量と書き込み権限を確認し、終了前にもう一度保存してください。",
    },
    recovered: {
      title: "設定と統計を復旧しました",
      detail:
        "破損したファイルと、この端末に残っていた変更記録から復旧しました。マイクは停止しています。設定を確認してから字幕を開始してください。",
    },
    restored: {
      title: "この端末のバックアップから復元しました",
      detail:
        "直近の変更や統計が含まれていない場合があります。マイクと字幕の設定を確認してから字幕を開始してください。",
    },
    reset: {
      title: "以前のデータを読み込めませんでした",
      detail:
        "破損したファイルを退避し、新しいデータベースで起動しました。以前の設定と統計が表示されない場合があります。",
    },
    settingsReset: {
      title: "以前の設定を読み込めませんでした",
      detail: "元の設定ファイルは残してあります。マイクと字幕の設定を確認してください。",
    },
    statisticsPending: {
      title: "以前の統計の引き継ぎを保留しています",
      detail: "元の統計は残してあります。次の起動時にもう一度試します。",
    },
    backupUnavailable: {
      title: "バックアップを更新できません",
      detail:
        "通常の保存は続きます。ディスクの空き容量とデータフォルダーの書き込み権限を確認してください。",
    },
  } satisfies Record<StorageNotice, { title: string; detail: string }>,
  unsaved: "この端末に設定と統計を保存できません",
  unsavedHelp: (error: string) => `設定を読めないため、変更は保存されません（${error}）`,
  required: (keys: string) => `このモードには ${keys}が要ります`,
  useChrome: "無料の Chrome モードで始める",
  interrupted: "字幕が止まっています",
  restart: (reason: string) =>
    `${reason}。問題を解消したら「字幕を停止」→「字幕を開始」で再開してください`,
  resetTime: "日本時間の朝 9 時（UTC の 0 時）にまた使えます",
  missingKey: (key: string) => `${key}が設定されていません`,
  dailyLimit: (reset: string) =>
    `ベータ期間中の無料の提供の、今日の上限に達しました。${reset}。ほかのモードなら、今すぐ使えます`,
  betaRecovery: "この端末の情報では以前の無料ベータに戻れません。新しい利用者は作成していません",
  betaStorage: "無料ベータの利用情報を読み書きできません。OS の資格情報ストアを確認してください",
  betaBusy: "無料ベータへの再接続が集中しています。少し待ってからもう一度お試しください",
  betaOff: "この PC では無料ベータを利用できません。別のモードをお試しください",
  betaUpdate:
    "この版のアプリでは、ベータ期間中の無料の提供を使えなくなりました。アプリを更新してください",
  invalidKey: (provider: string) => `${provider} の API キーが使えません。キーを確かめてください`,
  audioLost: "マイクの入力が途切れました",
  failure: (reason: string) => `エラーで止まりました: ${reason}`,
  crash: (reason: string) => `内部エラーで止まりました: ${reason}`,
  deviceList: (reason: string) => `マイクの一覧を取れません（${reason}）`,
  noDevice: "マイクが見つかりません。マイクをつないでください",
  missingDevice: (device: string) => `マイク「${device}」が見つかりません`,
  noDefault: "既定のマイクがありません",
  unknown: (detail: string) => `止まりました（${detail}）`,
  closed: "ベータの無料の提供は終わりました。ほかのモードを選んでください",
  tooMany: "今日の無料ベータへの登録回数が上限に達しました。明日また試してください",
  full: "今日のベータの受け付けは終わりました。明日また試してください",
  unavailable: (reason: string) => `ベータのサーバーにつながりません（${reason}）`,
  withKeys: "自分の API キーで",
  withChrome: "Chrome の作り方で",
  outdated: (method: string) =>
    `この版のアプリでは、ベータ期間中の無料の提供を使えなくなりました。字幕は止めずに、${method}続けています。アプリを更新すると、選んだモードに戻ります`,
  exhausted: (reset: string) => `今日の無料の分を使い切りました。${reset}`,
  betaPaused: "ベータ期間中の無料の提供が止まっています",
  billing: "字幕は止めずに、自分の API キーで続けています（ここからの料金は、自分に請求されます）",
  continuing: "字幕は止めずに、Chrome の作り方で続けています",
  fallback: (reason: string, method: string) =>
    `${reason}。${method}。字幕を始め直すと、選んだモードの無料の分に戻ります`,
};

const en: typeof ja = {
  stopped: "Captioning stopped",
  needChrome: "Google Chrome required",
  chromeClosed: "Chrome was closed. Reopen it to resume captions.",
  chromeUnreachable: "Couldn’t connect to Chrome. Try reopening it.",
  chromeCrashed: "The caption window crashed. Reopen Chrome to resume.",
  japaneseOnly: "The selected speech engine only recognizes Japanese.",
  changeEngine: "Change caption mode",
  noWindow: "Chrome window closed",
  paused: "Waiting to resume",
  active: "Live",
  preparing: "Starting…",
  connecting: "Connecting…",
  idle: "Stopped",
  progress: (done, total) => `Downloading models (${done} / ${total} GB)…`,
  model: "Preparing local models. First use includes a download.",
  silent: "No audio detected",
  reset: "Chrome reset",
  sessionDeleted: "Session deleted",
  statsDeleted: "All statistics deleted",
  saved: "Saved",
  deleted: "Deleted",
  downloading: (font) => `Downloading ${font}`,
  downloaded: (font) => `Downloaded ${font}`,
  loadingGame: "Game data is still loading. Try again in a moment.",
  ownKeys: "Using your API keys",
  chrome: "Continuing in Chrome mode",
  retryStop: "Retry save",
  storage: {
    stopPending: {
      title: "Your microphone is off, but Jimaku couldn’t save that change",
      detail:
        "Your mic may turn on the next time you open Jimaku. Check disk space and write access, then retry before quitting.",
    },
    recovered: {
      title: "Recovered your settings and stats",
      detail:
        "Jimaku used the changes recorded on this device to repair the database. Your microphone is off. Check your settings before starting captions.",
    },
    restored: {
      title: "Restored a local backup",
      detail:
        "Recent changes and stats may be missing. Check your microphone and caption settings before starting captions.",
    },
    reset: {
      title: "Couldn’t load your previous data",
      detail:
        "The damaged files were set aside. The app opened a new database, so some settings and stats may be missing.",
    },
    settingsReset: {
      title: "Couldn’t import your previous settings",
      detail: "The original file was kept. Check your microphone and caption settings.",
    },
    statisticsPending: {
      title: "Your previous stats haven’t been imported yet",
      detail: "The original stats are safe. The app will try again the next time it starts.",
    },
    backupUnavailable: {
      title: "Can’t update the local backup",
      detail:
        "Regular saves continue. Check available disk space and write access to the app’s data folder.",
    },
  },
  unsaved: "Can’t save settings or stats on this device",
  unsavedHelp: (error) => `The app couldn’t read your settings. Changes won’t be saved (${error}).`,
  required: (keys) => `This mode requires ${keys}`,
  useChrome: "Start in free Chrome mode",
  interrupted: "Captioning stopped",
  restart: (reason) =>
    `${reason}. Fix the issue, then select Stop captions and Start captions to try again.`,
  resetTime: "The limit resets at 00:00 UTC",
  missingKey: (key) => `Missing ${key}`,
  dailyLimit: (reset) =>
    `You’ve reached today’s free beta limit. ${reset}. You can switch modes now`,
  betaRecovery:
    "Jimaku couldn’t restore your free beta access on this device. No new account was created",
  betaStorage: "Jimaku can’t read or save your beta access. Check your system credential manager",
  betaBusy: "Too many attempts to reconnect to the beta. Please wait a moment before trying again",
  betaOff: "Free beta access is unavailable on this computer. Try another mode",
  betaUpdate: "Update the app to keep using the free beta service",
  invalidKey: (provider) => `Check your ${provider} API key`,
  audioLost: "Microphone input stopped",
  failure: (reason) => `Captioning failed (${reason})`,
  crash: (reason) => `Internal error (${reason})`,
  deviceList: (reason) => `Couldn’t list microphones (${reason})`,
  noDevice: "Connect a microphone to start captions",
  missingDevice: (device) => `Couldn’t find the microphone “${device}”`,
  noDefault: "No default microphone is set",
  unknown: (detail) => `Captioning stopped (${detail})`,
  closed: "The free beta has ended. Choose another mode.",
  tooMany: "The daily sign-up limit has been reached. Try again tomorrow.",
  full: "All beta slots for today have been taken. Try again tomorrow.",
  unavailable: (reason) => `Couldn’t reach the beta service (${reason}).`,
  withKeys: "with your own API keys at your expense",
  withChrome: "in Chrome mode",
  outdated: (method) =>
    `This version can no longer use the beta service. Captioning continues ${method}. Update the app to restore your selected mode.`,
  exhausted: (reset) => `You’ve used today’s free allowance. ${reset}`,
  betaPaused: "The free beta service is unavailable",
  billing: "Captioning continues with your API keys. Your providers will charge you from now on",
  continuing: "Captioning continues in Chrome mode",
  fallback: (reason, method) =>
    `${reason}. ${method}. Restart captions to retry the free service for your selected mode.`,
};

export const status = { ja, en } satisfies Record<Locale, typeof ja>;
