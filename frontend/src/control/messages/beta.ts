import type { Locale } from "../../generated/Locale";

const ja = {
  title: "無料ベータを有効にしますか？",
  storage: "無料ベータの利用情報をこの PC で読み書きできません。Chrome モードはそのまま使えます。",
  enable: "有効にする",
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
