import type { Locale } from "../../generated/Locale";

const ja = {
  title: "無料ベータを有効にしますか？",
  storage: "無料ベータの利用情報をこの PC で読み書きできません。Chrome モードはそのまま使えます。",
  enable: "有効にする",
  missingTitle: "以前の無料ベータの利用情報が見つかりません",
  missing:
    "このまま有効にすると新しい利用者として登録される場合があります。以前の利用を引き継ぐには、先に OS の資格情報を復元してください。",
  failed: "字幕モードを変更できませんでした",
  permission:
    "OS の資格情報ストアのロックを解除し、Deadlock字幕に読み書きを許可してから、もう一度お試しください。",
  saveMode: "無料ベータは利用できます。設定を保存できることを確認して、もう一度お試しください。",
  retry: "もう一度試す",
  details: "無料ベータの条件とデータの送信先",
  otherKeys: (keys: string) =>
    `ベータ期間中は、Deadlock字幕のサーバーに頼む分を無料で使えます。この作り方には、ほかに${keys}が要ります。`,
  free: "ベータ期間中は、無料で使えます。API キーは要りません。",
  limits: "1 日に使える量には上限があり、提供は予告なく止まったり終わったりすることがあります。",
  fallback: "そのときも字幕は止まらず、Chrome の作り方で続きます。",
  paid: "その場合、必要な API キーがすべて保存済みなら、ご自身の負担で字幕を続けます。そろっていなければ字幕は止まります。",
  data: "字幕を出している間、話している間の音声と字幕の文字が、Deadlock字幕のサーバーを通って、モデルの会社に送られます。サーバーは音声と文字を保存しません（",
  privacy: "プライバシーポリシー",
  period: "）。",
  credit:
    "よければ、配信の概要欄でこのツールを紹介してください。無料提供を続ける助けになります。紹介は任意です。",
};

const en: typeof ja = {
  title: "Use the free beta service?",
  storage:
    "Jimaku can’t access the free beta sign-in on this computer. You can still use Chrome mode.",
  enable: "Enable",
  missingTitle: "Previous beta access not found on this device",
  missing:
    "Enabling now may create a new anonymous account. To keep your previous access, restore your system credentials first.",
  failed: "Couldn’t change caption mode",
  permission:
    "Unlock your system credential manager and allow Jimaku to read and save beta access. Then try again.",
  saveMode: "Beta access is ready. Check that Jimaku can save settings, then try again.",
  retry: "Try again",
  details: "Beta limits and data sharing",
  otherKeys: (keys) =>
    `Processing on the Deadlock Jimaku server is free during the beta. This mode also needs ${keys}.`,
  free: "There’s no charge during the beta. You don’t need an API key.",
  limits: "Daily limits apply. The service may pause or end without notice.",
  fallback: "Captions will continue in Chrome mode if this happens.",
  paid: "If all required API keys are saved, captioning will continue using your account at your expense. Otherwise, captions will stop.",
  data: "While captions are on, speech audio and caption text pass through the Deadlock Jimaku server to the model providers. The server doesn’t store either. See our ",
  privacy: "privacy policy",
  period: ".",
  credit:
    "Crediting Deadlock Jimaku in your stream description helps keep the service free. It’s optional.",
};

export const beta = { ja, en } satisfies Record<Locale, typeof ja>;
