<div align="center">

<a href="https://jimaku.deadlock.jp"><img src="web/src/assets/og.jpg" alt="Deadlock字幕 — 「ドアマンのカートはディスペルで対策できます。」の字幕と英訳" width="720"></a>

# Deadlock字幕

[English setup guide](README.en.md) ・ [使い方](#はじめかた)

配信者の声を字幕にして、ゲーム内の名前や翻訳と一緒に OBS に表示します（非公式）

[![最新版](https://img.shields.io/github/v/release/Chiji1108/deadlock-jimaku?label=%E6%9C%80%E6%96%B0%E7%89%88&color=ffcf33&labelColor=12110e)](https://github.com/Chiji1108/deadlock-jimaku/releases/latest)
[![ダウンロード数](https://img.shields.io/github/downloads/Chiji1108/deadlock-jimaku/total?label=%E3%83%80%E3%82%A6%E3%83%B3%E3%83%AD%E3%83%BC%E3%83%89&color=ffcf33&labelColor=12110e)](https://github.com/Chiji1108/deadlock-jimaku/releases)
[![Discord](https://img.shields.io/badge/Discord-%E5%8F%82%E5%8A%A0%E3%81%99%E3%82%8B-5865F2?logo=discord&logoColor=white&labelColor=12110e)](https://discord.gg/QdVFzMBBD2)
[![サイト](https://img.shields.io/badge/jimaku.deadlock.jp-%E3%82%B5%E3%82%A4%E3%83%88-ffcf33?labelColor=12110e)](https://jimaku.deadlock.jp)

<br>

[![Windows 版をダウンロード](https://img.shields.io/badge/Windows-%E3%83%80%E3%82%A6%E3%83%B3%E3%83%AD%E3%83%BC%E3%83%89-0078D4?style=for-the-badge)](https://github.com/Chiji1108/deadlock-jimaku/releases/latest/download/deadlock-jimaku_x64-setup.exe)
[![Mac 版をダウンロード](https://img.shields.io/badge/macOS-%E3%83%80%E3%82%A6%E3%83%B3%E3%83%AD%E3%83%BC%E3%83%89-000000?style=for-the-badge&logo=apple&logoColor=white)](https://github.com/Chiji1108/deadlock-jimaku/releases/latest/download/deadlock-jimaku_universal.dmg)
[![Linux 版をダウンロード](https://img.shields.io/badge/Linux-%E3%83%80%E3%82%A6%E3%83%B3%E3%83%AD%E3%83%BC%E3%83%89-FCC624?style=for-the-badge&logo=linux&logoColor=black)](https://github.com/Chiji1108/deadlock-jimaku/releases/latest/download/deadlock-jimaku_amd64.AppImage)

<sub>Windows 10 / 11 ・ macOS 11 以降（Apple シリコン・Intel）・ Linux（AppImage ／ <a href="https://github.com/Chiji1108/deadlock-jimaku/releases/latest/download/deadlock-jimaku_amd64.deb">.deb</a> ／ <a href="https://github.com/Chiji1108/deadlock-jimaku/releases/latest/download/deadlock-jimaku.x86_64.rpm">.rpm</a>）</sub>

</div>

---

## できること

- 💬 **字幕** — マイクの声をリアルタイムに字幕にし、日本語のふりがなや翻訳（最大 4 言語）を付ける。ヒーロー・アイテム・スキルの名前はアイコン付きで強調する
- 🏆 **ランク** — ランクのアイコン・名前・ポイントのゲージ
- 🃏 **アイテム説明** — 字幕でアイテム名が出たら、その説明をゲーム内と同じカードで出す
- 🛒 **買ったアイテム** — ゲームでアイテムを買うと、配信に小さく出す。購入率などの統計も付く（Windows 版は Deadlock のウィンドウから、2 PC 配信や Linux では OBS のソースから読む）
- 📖 **用語** — 自分の言葉を追加したり、ゲーム用語として扱う条件を文章で試したりできます
- 📊 **統計** — よく呼んだヒーローやアイテム、字幕を出した日が記録に残る

## はじめかた

1. **ダウンロード** — 上のボタンから、使う PC に合ったものを入れます。2 PC 配信なら、配信用の PC（マイクと OBS がある方）に入れます。「買ったアイテム」は、OBS に映っているゲームの画面から読めます
2. **スタジオで設定** — 0.15 から、画面右上で日本語と英語を切り替えられます。「話す言語」とマイクを選び、必要なら「翻訳先」を追加します。画面の言語を変更しても、配信の言語は変わりません
3. **OBS に追加** — 「OBS にドラッグ」を OBS Studio 31 以降のシーンにドロップします。手動で追加するときは「URL をコピー」を押し、OBS のブラウザソースに貼り付けます。サイズは「追加方法」で確認できます
4. **字幕を確認** — 配信を始める前に「テスト字幕を流す」を押すと、マイクを使わずに表示を確かめられます。OBS に字幕が出たら「字幕を開始」を押し、マイクの使用を許可して話してください

話す言語、翻訳先、テスト字幕、ゲーム用語、ランクやアイテムの表示は 29 言語から選べます。ゲームのデータに翻訳がない名前は英語で表示します。音声認識や翻訳が使える言語は、選んだモードや環境によって異なります。

### 配信前に用語の判定を試す

**「用語」→「判定テスト」** で、発話の言語を選んで文章を入力します。「スマホをポケットに入れる。ポケットを倒した。」のように同じ語が別の意味で出てきたら、番号を選んで理由を確認できます。用語から外しても、字幕の本文は残ります。入力した文は PC 内で判定し、外部の AI や OBS には送りません。初めて選ぶ言語ではゲーム辞書を取得することがあります。

**「ルール」** で言葉の直前・直後やフレーズを指定したり、組み込みの除外条件を個別に切り替えたりできます。自分で追加したルールは上から順に適用します。**「辞書」** では英語名や表示名・呼び名を検索できます。言葉や別の言語での表記は **「自分の用語」**、人名や呼び名は **「プロフィール」** に追加します。

「おすすめ」は途中の字幕を PC で判定し、確定時に自分のルール・用語・人名を優先して、残る候補をサーバーの AI に確認します。確認を曖昧な候補に絞るか、辞書だけにすることもできます。配信時の判定はテスト結果と分けて表示します。[英語での判定精度・費用・速度](experiments/results/term-decisions-015.md) と [29 言語での辞書と判定の検証範囲](experiments/results/global-015.md) をまとめています。

> [!NOTE]
> 既定のモードは途中の字幕を Chrome で作るので、**Google Chrome が必要**です。字幕を始めると小さな Chrome のウィンドウが開きます（クラウドとローカルのモードは Chrome を使いません）。

<details>
<summary><b>初めて開くとき</b></summary>

公式リリースの macOS 版は Apple の署名と公証を済ませています。Windows 版はまだコード署名をしていないので、初回は警告が出ます。

- **Windows**: 「Windows によって PC が保護されました」と出たら、「詳細情報」→「実行」
- **macOS**: dmg を開いて、アプリを「アプリケーション」にドラッグする。初回にマイクの使用を許可する
- **Linux**: AppImage は「プログラムとして実行」を許可してから開く（`chmod +x` でも可）。外部サービスとの通信には OS の証明書（`ca-certificates`）、API キーの保存には Secret Service（GNOME キーリングや KWallet）を使います

</details>

## モード

字幕の作り方はモードから選べます。設定はアプリの操作パネルから行います。

| モード | 料金 | ひとこと |
|---|---|---|
| **Chrome**（既定） | 無料 | 音声は Chrome を通じて Google に送る。開発者のサーバーに音声や字幕は送らない |
| **おすすめ** | ベータ期間中は無料 | 確定の字幕や翻訳を Deadlock字幕のサーバー経由で作る。1 日の上限に達したら、個人のキーがあっても Chrome で続ける |
| **Chrome+**（日本語） | 無料 | Chrome の中の AI で日本語の用語を判定する。VRAM 8 GB 以上推奨 |

<details>
<summary><b>その他のモード</b></summary>

| モード | 料金 | ひとこと |
|---|---|---|
| **最高精度** | OpenAI の API キー | 確定の文字起こしや翻訳に OpenAI のモデルを使う |
| **クラウド** | Qwen の API キー | Chrome を開かず、音声を Google に送らない。使用メモリ最小 |
| **ローカル** | 無料 | PC の中の AI だけで作り、外に送らない。VRAM 12 GB 以上推奨 |

</details>

「字幕モード」で、工程（途中の字幕・確定の文字起こし・用語・翻訳・ふりがな）ごとに作り方を変えることもできます。

---

<div align="center">

**🛠️ ここから下は開発する人向けです**

</div>

## しくみ

開発する人のための地図です。理由は [DESIGN.md](DESIGN.md) を見てください（モードは 9.6、ローカルの AI は 9.8〜9.11 と 9.14、数字と句読点は 9.15、開発者のサーバーと LP は 17 章、買ったアイテムの表示は 18 章）。

字幕は 5 つの工程で作ります。工程ごとに何を使うかは設定の `engines` にあり、モードはその組み合わせに付けた名前です（`Engines::MODES`。`crates/core/src/settings.rs`）。操作パネルでモードを選ぶと 5 つがまとめて決まり、「字幕モード」で工程ごとに変えると「カスタム」になります。

| 工程 | おすすめ | Chrome（既定） | Chrome+ | 最高精度 | クラウド | ローカル |
|---|---|---|---|---|---|---|
| 途中の字幕 | Chrome | Chrome | Chrome | Chrome | Qwen-Audio-3.1-ASR-Flash-Streaming | Haas-ja |
| 確定の文字起こし | サーバーが決める | Chrome | Chrome | GPT-Transcribe | サーバーが決める | Whisper large-v3-turbo |
| 用語 | サーバーが決める | 辞書の一致 | Gemini Nano | GPT-6.1 Terra | サーバーが決める | Gemma 4 E4B |
| 翻訳 | サーバーが決める | Chrome Translator | Chrome Translator | GPT-6.1 Terra | サーバーが決める | Gemma 4 E4B |
| ふりがな | 辞書 + サーバーが決める | 辞書 | 辞書 | 辞書 + GPT-6.1 Terra | 辞書 + サーバーが決める | 辞書 |
| 要るもの | なし（ベータ期間中） | なし | なし | OpenAI の API キー | Qwen の API キー（途中の字幕） | なし |
| 声と文字の送り先 | Google、開発者のサーバー | Google | Google | Google、OpenAI | Qwen、開発者のサーバー | PC から出ない |

- 「サーバーが決める」は、開発者のサーバーが、そのときのおすすめのモデルに頼む工程です。モデルはアプリを更新しなくても替わるので、ここには書きません。今のモデルは、[測定の結果のページ](https://jimaku.deadlock.jp/models)に印が付いています。
- 途中の字幕が Chrome のときは、話している途中から訳も出ます（Chrome Translator）。途中の字幕には、辞書の読みと、辞書の一致で見つけた用語が付きます。
- 翻訳先が空なら翻訳を省きます。話す言語が日本語以外なら、原文のふりがなを省き、用語はその言語の辞書から探します。設定と `engines` から、実際に何を動かすかを `Settings::plan` が決めます。
- 作れない組み合わせは `Engines::sanitized` が直します。確定の文字起こしが Chrome なら途中の字幕も Chrome（発話の区切りを Chrome が決める）、Chrome の翻訳は途中の字幕が Chrome のときだけです。GPT による翻訳では、用語判定も 1 回にまとめます。「辞書のみ」を選ぶと用語は PC で確定し、翻訳先がある場合は GPT に翻訳を頼みます。このときも翻訳の料金がかかります。

**工程ごとに選べるもの。** 表のほかにも選べます。会社のモデルを名指しで選んだ工程には、その会社の自分の API キーが要ります（「Deadlock字幕のサーバー」に頼む工程と、PC の中で動くものは要りません）。

- **途中の字幕と確定の文字起こし**（`stt/`、`local.rs`、`whisper.rs`、`reazon.rs`）: Chrome、OpenAI（GPT-Live-Transcribe、GPT-Transcribe）、xAI の Grok Voice Transcribe、Qwen-Audio-3.1-ASR-Flash（DESIGN.md 3.4）、OpenRouter の MAI-Transcribe 2.5、PC の中の Haas-ja（speech.cpp）と Whisper（whisper.cpp。ヒーローの名前を教える）。確定だけなら、PC の中の ReazonSpeech k2（補助プログラム `crates/sherpa`。辞書の用語をホットワードで教える。DESIGN.md 9.14）も選べます。
- **用語**（`terms.rs`、`decide.rs`）: 辞書の一致か、PC の中で出した候補を判定モデルに確かめさせます。判定モデルは、Chrome の中の Gemini Nano、PC の中の Gemma 4 E4B、OpenAI の Decisions API、TypeSafe AI の Jev、OpenRouter の Drex Max・Microsoft Decision 1・Perplexity Decider（DESIGN.md 9.7）。
- **翻訳**（`mt.rs`、`enrich.rs`）: 用語を英語名に置き換えた文を、Chrome Translator、PC の中の Gemma 4 E4B、翻訳専門のモデル（Qwen-MT-Flash、OpenRouter の Hy-MT2）、汎用のモデル（Qwen3.8 Flash、GPT-6 Luna、OpenRouter の Gemma 4 26B）に渡します。「おすすめ」では、文と翻訳先だけを Deadlock字幕のサーバーに送り、モデルはサーバーが決めます（`server/src/tasks.ts`）。GPT-6.1 Terra は、用語と翻訳を 1 回の問い合わせで作ります。
- **ふりがな**（`reading.rs`、`furigana.rs`）: 辞書の読み（vibrato と話し言葉の UniDic）をそのまま使うか、判定モデルか GPT に直させます。

確定の文には、どの組み合わせでも `finish.rs` が工程ごとに用語・ふりがな・翻訳を付け、1 つの字幕にまとめます。その前に、日本語の文は `tidy.rs` が数字と句読点を整えます（DESIGN.md 9.15）。数のすぐ後ろに数える言葉があれば算用数字にし（「三十五秒」→「35秒」）、句読点を書かない文字起こし（Chrome、ReazonSpeech k2）の文には、話の間の空白から「、」と「。」を付けます。ふりがなと同じ形態素解析の辞書を使い、モデルは使いません。

```mermaid
flowchart LR
  subgraph pc["配信 PC"]
    obs["OBS<br/>オーバーレイ<br/>ドック"]
    subgraph app["Tauri アプリ（app/）"]
      panel["操作パネル<br/>control.html"]
      core["中核（crates/core）<br/>字幕の処理、Store<br/>localhost:4510 の /api、/ws、/overlay/*"]
      shell["トレイ、通知、ホットキー<br/>自動更新"]
    end
    tab["Chrome のウィンドウ<br/>/chrome<br/>音声認識、翻訳、Gemini Nano"]
    local["ローカルの AI<br/>speech.cpp、whisper.cpp、llama.cpp"]
  end
  worker["Cloudflare Worker（server/）<br/>ベータの無料の提供"]
  openai["OpenAI"]
  xai["xAI"]
  qwen["Qwen"]
  others["OpenRouter<br/>TypeSafe AI"]
  google["Google の音声認識"]
  deadlockapi["deadlock-api"]
  releases["GitHub Releases"]
  lp["LP（web/）<br/>jimaku.deadlock.jp"]

  obs --> core
  panel --> core
  tab <-- "文と訳" --> core
  core -- "起動、閉じる" --> tab
  core <-- "音声、文字" --> local
  tab -- "声" --> google
  core -- "無料ベータのセッション" --> worker
  worker -- "開発者のキー" --> qwen
  worker -- "開発者のキー" --> others
  core -- "自分の API キー" --> openai
  core -- "自分の API キー" --> xai
  core -- "自分の API キー" --> qwen
  core -- "自分の API キー" --> others
  core -- "ランク、辞書、購入率" --> deadlockapi
  shell -- "新しい版を確認" --> releases
  lp -- "ダウンロードのリンク" --> releases
```

- 操作パネルは Tauri のウィンドウでも OBS のドックでも同じ画面で、`/api` と `/ws` だけを使います。
- 買ったアイテムの表示は、ゲームの画面の上の端と左下を 1 秒に 3 回ほど読みます（`crates/core/src/screen/`。DESIGN.md 18 章）。読むのは、この PC の Deadlock のウィンドウ（Windows）か、OBS のソース（2 PC 配信や Linux。OBS の WebSocket サーバーから、同じ PC の中で絵をもらう。18.8）。枠の絵を deadlock-api の画像と比べて持ち物を当て、増えたものを「買った」として流します。画像は PC の中だけで見て、保存も送信もしません。読むのは、このオーバーレイが OBS につながっている間だけです。
- 途中の字幕が Chrome の組み合わせでは、アプリが専用のプロファイルの Chrome を起動します。音声認識と翻訳は Chrome が行い、ふりがなと辞書の一致は中核の中で行います。
- ローカルの AI（Haas-ja、Whisper、Gemma 4 E4B）は、選んだときに初めてダウンロードし、別のプロセスで立てて、OpenAI と同じ形の口で頼みます。字幕を止めると終わります。
- OpenAI・xAI・Qwen・OpenRouter・TypeSafe AI には、工程でその会社のモデルを選んだときに、自分の API キーで直接送ります。「サーバーが決める」工程は、無料ベータのセッションで Worker の仕事の口（`/v2/transcribe`・`/v2/decide`・`/v2/read`・`/v2/translate`）に頼み、Worker が開発者のキーで、そのときのモデルに送ります（`server/src/tasks.ts`。DESIGN.md 17.4）。
- 「用語」タブで「用語の改善に協力する」をオンにした人の分だけ、自分で足した用語と、切った標準の用語を、開発者のサーバーに送ります（`shared_words.rs`。DESIGN.md 8.7）。はじめはオフです。誰のものかは記録せず、オフに戻すとサーバーの分を消します。

### 声と文字の流れ

代表の 3 つのモードの、処理の順です。黄色は PC の外です。字幕は `/ws` でオーバーレイと操作パネルに届きます。

**おすすめ。** 途中の字幕は Chrome で作ります。発話が終わると、アプリのマイクの声を開発者のサーバーに送り、確定の文に用語・翻訳・ふりがなを付けます。Chrome にも同じマイクを渡します（渡せない環境では Chrome の既定のマイクを使い、操作パネルに出します）。「最高精度」も同じ形で、送り先が OpenAI（自分の API キー）になります。「クラウド」は、途中の字幕を Qwen（自分の API キー）で作り、Chrome を開きません。

```mermaid
flowchart LR
  mic["マイク"] --> core["中核<br/>発話を区切る<br/>読み、用語の候補"]
  mic --> tab["Chrome のウィンドウ<br/>/chrome<br/>途中の翻訳"]
  tab -- "声" --> google["Google の音声認識"]
  google -- "途中の文" --> tab
  tab <-- "/api/chrome/ws" --> core
  core -- "区切った音声" --> worker["開発者のサーバー"]
  worker --> stt["確定の文字起こし<br/>（モデルはサーバーが決める）"]
  stt --> words["用語、翻訳、ふりがな<br/>（モデルはサーバーが決める）"]
  core --> ws["/ws"]
  words --> ws
  classDef cloud fill:#ffcf33,stroke:#12110e,color:#12110e
  class google,worker,stt,words cloud
```

**Chrome。** 音声認識も翻訳も Chrome で行い、声は Chrome を通じて Google に送られます。読みと用語は中核で付け、ほかには何も送りません。「Chrome+」は、用語の候補を Chrome の中の Gemini Nano に確かめさせます。

```mermaid
flowchart LR
  mic["マイク"] --> tab["Chrome のウィンドウ<br/>/chrome<br/>翻訳"]
  tab -- "声" --> google["Google の音声認識"]
  google -- "途中と確定の文" --> tab
  tab <-- "/api/chrome/ws" --> core["中核<br/>読み、用語"]
  core --> ws["/ws"]
  classDef cloud fill:#ffcf33,stroke:#12110e,color:#12110e
  class google cloud
```

**ローカル。** 声も文字も PC から出しません。Chrome も開きません。

```mermaid
flowchart LR
  mic["マイク"] --> core["中核<br/>発話を区切る<br/>読み、用語の候補"]
  core -- "話している間の音声" --> live["speech.cpp（Haas-ja）<br/>途中の字幕"]
  core -- "区切った音声" --> stt["whisper.cpp（Whisper）<br/>確定の文字起こし"]
  stt --> words["llama.cpp（Gemma 4 E4B）<br/>用語、翻訳"]
  live --> ws["/ws"]
  words --> ws
```

英語の合成実況を使った[用語、翻訳、費用の測定結果](experiments/results/english-015.md)を公開しています。混雑時の挙動は、実サービスに負荷をかけずにローカルで再現できます。

## 0.14 からの引き継ぎ

同じ PC と OS ユーザーで更新すると、設定・人名・用語・統計を自動で引き継ぎます。無料ベータは従来どおり、登録フォームやログイン操作なしで使えます。以前のコードから同じ利用者に戻るので、使った額と上限はそのままです。

設定・人名・用語・統計は `data.db` に保存し、同じフォルダーに `data.db.backup` を作ります。破損した場合は端末に残った変更記録やバックアップから復旧を試み、マイクを停止した状態で開きます。「停止状態を保存」が出たときは、空き容量と書き込み権限を確認し、アプリを閉じる前にもう一度保存してください。

API キーや無料ベータの認証情報は OS の資格情報ストアにあります。DB を別の PC にコピーしても無料ベータの利用者は移りません。認証情報をすべて失うと、以前の利用者には戻れません。[引き継ぎと復旧の検証結果](experiments/results/storage-015.md)も参照してください。

## リリースの作り方

0.15 の配布前に `mise run account-smoke` で旧版からの引き継ぎと新規利用者の復帰を手元で確認します。端末鍵による登録と復帰を扱う Worker をアプリより先に公開します。本番 D1 では 2026-12-21 に 0013 と 0014 の適用を確認済みです。今回の変更に追加の D1 移行はありません。[無料ベータの配布前確認と移行履歴](DESIGN.md#beta-015)を参照してください。

使う人に関係のある変更があれば、`CHANGELOG.md` と `CHANGELOG.en.md` に同じ版の見出しで内容を書きます（更新したあとの最初の起動で、アプリがこの内容を出します。アプリはサイトの `/changelog.md` と `/en/changelog.md` から読むので、タグを打つ前に `pnpm --dir web run deploy` で LP を出しておきます。プレリリースの間は、本リリースの版の見出しに書き足します）。`Cargo.toml` の `version` を上げてコミットし、同じ版のタグ（例: `v0.2.0`。`-` の付いた `v0.2.0-rc.1` はプレリリース）を push すると、GitHub Actions が 3 つの OS のインストーラーを作って下書きのリリースに載せます（`.github/workflows/release.yml`）。プレリリースでは `.rpm` を作りません。中身を確かめてから GitHub で公開します。main に次の版の変更があってパッチを別のブランチ（`release-0.14.x` など）から出したときは、版を上げたコミットを main にも入れます（main からビルドしたものが古い版を名乗らないように）。main に入ったときも同じビルドが走り（`build.yml`）、作ったインストーラーは Actions の成果物から落とせます。PR ではビルドしません。整形・リント・型・テストは、PR と main のたびに `ci.yml` が `mise run check` を流します（main に入れるのに必須のチェック）。push の前にも、lefthook が手元で流します。OS ごとに分かれたコードを触った PR は、`build` を手で実行して確かめます。

macOS 版の署名と公証には、リポジトリの Actions の Secrets に次を入れておきます（リリースのときだけ使い、PR と main ではアドホック署名）。

| Secret | 中身 |
|---|---|
| `APPLE_CERTIFICATE` | Developer ID Application 証明書（1 つだけ）の `.p12` を base64 にしたもの |
| `APPLE_CERTIFICATE_PASSWORD` | `.p12` を書き出したときのパスワード |
| `APPLE_API_ISSUER` | App Store Connect の API キーの Issuer ID |
| `APPLE_API_KEY` | 同じく Key ID |
| `APPLE_API_KEY_P8` | 同じく `.p8` ファイルの中身 |

自動更新の署名には、`TAURI_SIGNING_PRIVATE_KEY` と `TAURI_SIGNING_PRIVATE_KEY_PASSWORD` も入れておきます。

## 開発

```bash
mise install
pnpm install
mise run dev
```

先に `pnpm --dir web build` でサイトを作り、整形・リント・型チェック・テストを `mise run check` でまとめて実行します。`mise run account-smoke` で、テスト用の Worker・D1 と Rust アプリを使い、無料ベータと旧データの引き継ぎを確認できます。Chrome があれば、`mise run studio-smoke` で 0.14 のテストデータからの移行、日英の操作、29 言語のプレビューと OBS に渡す URL を確認できます。いつもの設定やマイク、API キーは使いません。

依存の更新は [Renovate](https://docs.renovatebot.com/) が週に 1 度 PR にします（`renovate.json`。大きい版でないものは 1 つにまとめ、公開から 3 日たったものだけ）。アプリに入る依存が変わった PR は、ライセンス表示が古いと `check` が落ちるので、その PR のブランチで `mise run notices` を流してコミットします。

使っているアプリを動かしたまま、別の場所で起動して試せます。`DEADLOCK_JIMAKU_DATA_DIR`（設定と辞書を置くフォルダ）と `DEADLOCK_JIMAKU_PORT`（ポート）を付けます。フォルダを替えると、API キーも別の名前で持つので、使っているアプリのキーは読みません。

```bash
pnpm --dir frontend build
DEADLOCK_JIMAKU_DATA_DIR=/tmp/jimaku-dev DEADLOCK_JIMAKU_PORT=4599 cargo run -p overlays-core --bin overlays-headless
```

操作パネルは `http://127.0.0.1:4599/` で開きます。

スマホなど別の端末から画面を確かめるときは、[Tailscale](https://tailscale.com/) で流します。アプリは `localhost` で呼ばれたときだけ応えるので、`DEADLOCK_JIMAKU_ALLOW_HOST` に Mac の tailnet での名前を足します（開発のビルドでだけ効きます）。

```bash
DEADLOCK_JIMAKU_ALLOW_HOST=<マシン名>.<tailnet>.ts.net DEADLOCK_JIMAKU_DATA_DIR=/tmp/jimaku-dev DEADLOCK_JIMAKU_PORT=4599 cargo run -p overlays-core --bin overlays-headless
```

```bash
tailscale serve --bg --http 4599 http://localhost:4599
```

別の端末では `http://<マシン名>.<tailnet>.ts.net:4599/` を開きます。終わったら `tailscale serve --http=4599 off` で止めます。

報告や提案に AI を使うときは、[AI の利用について](AI_POLICY.md)を読んでください。

## ライセンス

[PolyForm Strict License 1.0.0](LICENSE.md)。ソースは公開していますが、改変や再配布はできません。個人の利用はできます（詳しくは本文を見てください）。

<sub>参考にしたプロジェクト: [音声認識字幕ちゃん](https://github.com/sayonari/jimakuChan)（sayonari さん。Chrome の音声認識の扱いの設計）、[ゆかりねっとコネクター NEO](https://nmori.github.io/yncneo-Docs/)（Chrome の音声認識を選ぶきっかけ）、[Mojicast](https://github.com/ishiki-emo/mojicast)（ishiki-emo さん。ローカルの音声認識）。ありがとうございます。</sub>
