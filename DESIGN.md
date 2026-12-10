# Deadlock字幕 設計書

Deadlock字幕。Deadlock 配信者向けの OBS オーバーレイツール。

- **字幕**: 配信者の声をリアルタイムで字幕にする。ふりがな付きの日本語と、翻訳を表示する。ヒーロー・アイテム・スキル名はゲームアイコン付きで強調する。
- **ランク**: 配信者の現在のランクを表示する。

## 目的

- 無音でも配信を楽しめるようにする
- 日本語を学んでいる海外の視聴者の教材になる（日本語には常にふりがなを付ける）
- ゲーム用語は各言語の公式名で表示し、アイコンで一目でわかるようにする

## スコープ

- 字幕にするのは**配信者のマイクだけ**。ゲーム内 VC や Discord の声は扱わない（理由は「14. 将来の拡張案」を参照）。
- 翻訳先は deadlock-api が対応している 29 言語から選ぶ。既定は英語のみ。

## 前提

- 配信 PC は Windows が中心（Deadlock・OBS・本ツールを同じマシンで動かす。macOS と Linux の版も配る）
- ヘッドホンを使う（マイクにゲーム音が回り込まない）
- 音声認識: OpenAI（GPT-Live-Transcribe と GPT-Transcribe）か xAI（Grok Voice Transcribe。確定だけ）。3 章。確定は、OpenRouter の MAI-Transcribe 2（9.7）と、PC の中の Haas-ja（9.8）も選べる。Qwen-Audio-3.1-ASR-Flash は、途中の字幕（Streaming）にも確定にも選べる（3.4）
- 翻訳と用語: OpenAI GPT-6.1 Terra。詳しく選べば、用語を判定モデル（Decisions API、Jev、OpenRouter の判定モデル）、翻訳を翻訳専門のモデル（Qwen-MT-Flash、Hy-MT2）で別々に作れる（9.7）。辞書の漢字名の読みは GPT-6.1 Terra（どちらも推論なし。9.3）
- ふりがな: GPT-6.1 Terra（文ごと。答えは確かめてから使う）、固有名詞: 翻訳と同じ問い合わせで GPT-6.1 Terra に辞書の用語から選ばせる（9 章）
- ゲームデータ: [deadlock-api](https://api.deadlock-api.com/docs)（MIT）

---

## 1. 全体アーキテクチャ

```
┌──────────────────── Tauri v2 アプリ（Windows 常駐・トレイ）────────────────────┐
│                                                                                │
│  mic ──▶ subtitles pipeline ──┐                                                │
│                               ├──▶ store + broadcast ──▶ axum (localhost:PORT) │
│  assets (glossary / icons) ───┤                          ├─ GET  /overlay/*    │
│  rank (polling) ──────────────┘                          ├─ GET  /assets/*     │
│                                                          ├─ WS   /ws           │
│                                                          └─ REST /api/*        │
│                                                                                │
│  Tauri ウィンドウ = control.html（/api と /ws を使うだけ）                     │
└────────────────────────────────────────────────────────────────────────────────┘
        ▲                                         ▲
        │ OBS カスタムブラウザドック              │ OBS ブラウザソース
        │ （control.html をそのまま表示できる）   │ （/overlay/subtitles, /overlay/rank）
```

### 方針

- **API は 1 つ**: 操作パネルは Tauri IPC を使わず、`localhost` の `/api` と `/ws` を使う。同じ画面が Tauri のウィンドウでも OBS のドックでも動く。Tauri 側で扱うのは、トレイ常駐・自動更新・API キーの保存だけ。
- **状態はサーバーが持ち、画面は表示に徹する**: OBS でソースを再読み込みしても、接続直後のスナップショットで表示が元に戻る。
- **機能はモジュール、表示はトピック**: オーバーレイは必要なトピック（`subtitle`, `rank`）だけを購読する。機能を足しても中核の構造は変わらない。
- **言語はデータ**: 言語ごとの分岐をコードに書かない。言語の対応表（「6. 言語」）に 1 行足せば対応言語が増える。

## 2. 技術スタック

| 層 | 採用 | 理由 |
|---|---|---|
| デスクトップ | **Tauri v2** | インストーラー（Windows は NSIS、macOS は dmg、Linux は AppImage・deb・rpm）、自動更新、トレイ常駐、Rust の中核 |
| HTTP / WS | **axum** | Tauri と同じ tokio ランタイム、WS が標準で使える、tower エコシステム |
| 静的配信 | `rust-embed`（本番）/ Vite dev server（開発） | 本番は 1 つの exe に同梱 |
| 型共有 | **ts-rs** | Rust の型から TS の型を生成し、フロントとの型ずれをなくす |
| マイク入力 | `cpal`（WASAPI） | |
| VAD | **earshot**（純 Rust、16ms フレーム） | 字幕の区切りを決める（3.1）。Silero と違って ONNX Runtime が要らず、exe に 100KB 程度しか足さない |
| リサンプル | `rubato` | 16kHz mono に揃える |
| OpenAI | `reqwest` + `tokio-tungstenite` | 公式の Rust SDK がないので直接呼ぶ |
| API キー | `keyring`（v1） | Windows の資格情報マネージャー / macOS のキーチェーン |
| 設定 | JSON（アプリの設定ディレクトリ） | |
| フロント | **Svelte 5 (runes) + Vite + TypeScript** | 下記 |
| スタイル | オーバーレイ: 素の CSS + CSS 変数 / 操作パネル: shadcn-svelte（Tailwind CSS v4） | オーバーレイは OBS の「カスタム CSS」で見た目を上書きできる |

### フロントに Svelte 5 を選ぶ理由

- このオーバーレイの中心は「行が現れる・中身が変わる・押し上がる・消える」というアニメーション。Svelte は `transition:` と `animate:` が標準で入っていて、追加のライブラリなしで書ける。
- partial 字幕は頻繁に更新される。runes の細かい単位の反応性で、変わった部分だけを描き直す。
- ランタイムが小さく、OBS の CEF でも軽い。
- SvelteKit は使わない。Vite のマルチエントリで `control.html` / `overlay/subtitles.html` / `overlay/rank.html` を作る（SSR もルーターも要らない）。

### 開発時

- Vite dev server で HMR を使う。`/ws` `/api` `/assets` は axum にプロキシする。
- 開発中も OBS から Vite の URL を指せば、HMR しながらオーバーレイを調整できる。
- ツールのバージョンは `mise.toml` で固定する（Rust / Node / pnpm）。

| コマンド | 内容 |
|---|---|
| `mise run dev` | Tauri アプリを開発モードで起動（Vite の HMR 付き） |
| `mise run headless` | Tauri なしで中核だけ起動し、ダミー字幕を流し続ける（`--demo`。`http://127.0.0.1:4510/overlay/subtitles`） |
| `mise run check` | oxfmt / oxlint / svelte-check / rustfmt / clippy / cargo test |

アプリは環境変数の API キーを読まない（開発中も操作パネルで保存する）。`experiments/` のスクリプト用のキーは、リポジトリ直下の `.env.local`（`OPENAI_API_KEY=…`。コミットしない）に書けば、mise が環境変数として渡す（`mise run` で起動したアプリにも入るが、アプリは読まない）。

ヘッドレスの `overlays-headless` も Tauri アプリと同じ `data.db` と API キーを使い、操作パネル（`http://127.0.0.1:4510/`）で設定する。引数は開発用の `--demo` と、マイクの代わりに録音を実時間で流す `--input-file PATH.wav` だけ。

- Git フック（**lefthook**）: commit 時に変更ファイルへ oxfmt / oxlint / cargo fmt、push 時に `mise run check`。clone 後に `mise exec -- lefthook install` を一度実行する。
- 整形とリント: フロントは **oxfmt**（`svelte: true` で `.svelte` も整形）と **oxlint**、Rust は rustfmt と clippy。
- TypeScript は 6 系に固定する（svelte-check がまだ 7 系に対応していない）。
- `frontend/src/generated/` は ts-rs の出力（`cargo test -p overlays-core` で更新）。手で編集しない。Rust を変えてここを入れ忘れると、画面の型チェックは古い型のまま通ってしまうので、`mise run check` はテストのあとで、書き直されたのにステージしていないファイルがあれば止める

## 3. 音声認識: OpenAI と xAI（2026-11 時点のドキュメントで確認）

| 用途 | モデル ID | 料金 | 備考 |
|---|---|---|---|
| partial | `gpt-live-transcribe` | $0.017/分 | Realtime の文字起こしセッション（WebSocket）。サーバーは発話を区切らない |
| final | `gpt-transcribe` | $0.0045/分 | `/v1/audio/transcriptions`。精度が最も高い |
| final（ライト） | `grok-voice-transcribe-2.0`（xAI） | $0.10/時間 | `https://api.x.ai/v1/stt`。GPT-Transcribe の約 3 分の 1 の料金で、精度は同じか少し下（3.2） |
| （翻訳・読みも OpenAI `gpt-6.1-terra`。9.3） | — | — | スタンダードと OpenAI のモードは OpenAI のキー 1 つで済む。確定を Grok にすると xAI のキーも要る |

モデル ID はすべて設定で持つ（`models.realtime` / `models.batch`）。

**Mistral Voxtral から切り替えた理由**（2026-11、`experiments/stt_eval*.py`。用語のヒントあり）:

| | sample01 | sample02 |
|---|---|---|
| partial: Voxtral Mini Transcribe Realtime 3 | 4.8% | 12.7%（拡マガ → 隠間が） |
| partial: GPT-Live-Transcribe | 4.0% | 4.9% |
| final: Voxtral Small Transcribe 3 | 5.6% | 7.8%（取りたい → 撮りたい） |
| final: GPT-Transcribe | 0.8% | 3.9% |

（文字誤り率）。速さはアプリで同じ録音を流して測った: 話し始めから最初の partial まで OpenAI 約 0.9〜1.1 秒 / Voxtral 約 1.6 秒、最後の partial から final まで OpenAI 約 1.2〜1.7 秒 / Voxtral 約 0.7〜1.0 秒。単価は約 2 倍だが、話していない間は送らなくなったので、1 時間あたりの費用はほぼ変わらない（3.3）。

**ElevenLabs Scribe v2 も比べたが、切り替えない**（2026-11、`experiments/stt_eval_elevenlabs.py`）:

| | sample01 | sample02 |
|---|---|---|
| Scribe v2 Realtime（確定した文をつなげたもの。用語なし / ヒーロー名 44 件） | 0.8% / 0.8% | 9.8% / 7.8%（「い--」「うん」など言いよどみまで書く） |
| 同（ヒーロー名 44 件 + `no_verbatim`） | 6.5%（「えーね」→「いいね」） | 7.8% |
| final: Scribe v2（用語なし / 634 件） | 0.8〜1.6% / 1.6% | 3.9% / 5.9% |

- final は GPT-Transcribe と同じか、用語を渡すと少し悪い（「だな」→「だなあ」、「まあ」を落とす）。同じ設定でも回によって「だな」「だなー」と揺れる
- Realtime は用語が 50 件・20 文字までで、公式名も渡しきれない。区切りはサーバーの VAD（無音 0.75 秒）と最後の手動 commit で、アプリの区切りとは同じでない（用語なし / ありで区切りの数も違った）
- 最初の partial が出るまで（接続から）はどちらも約 2.5 秒で差がない

**xAI と Qwen の final も比べた**（2026-11、`experiments/stt_eval_xai_qwen.py`。各 3 回。用語は辞書の日本語の公式名）:

| | sample01 | sample02 | 1 時間あたり | 応答 |
|---|---|---|---|---|
| Grok Voice Transcribe 2.0（用語なし / ありは先頭の 100 件） | 1.6〜4.0% / 1.6〜4.8% | 5.9% / 5.9%（拡マガ → 角魔蛾） | $0.10 | 0.6〜1.0 秒 |
| Qwen3-ASR-Flash（用語なし / 393 件を文脈に） | 4.0% / 4.0% | 2.0% / 2.0% | $0.126 | 1.4〜2.5 秒 |
| Qwen-Audio-3.1-ASR-Flash（用語なし / 400 文字まで文脈に） | 2.4〜3.2% / 3.2% | 4.9% / 3.9% | 約 $0.014（トークン課金。音声 1 秒あたり約 14 トークン） | 1.3〜3.1 秒 |
| （GPT-Transcribe、上の表） | 0.8% | 3.9% | $0.27 | 1.6〜2.3 秒 |

- どれも「拡マガ」を書けない（角魔蛾・角マガ）。辞書の公式名は「拡張マガジン」で、用語を渡しても略称は直らない
- Grok は同じ音声でも回によって「強そうである」「強そうだよね」と揺れる。用語を渡しても良くならない。いちばん速い
- Qwen3-ASR-Flash は sample02 でいちばん良いが、sample01 で「いやー楽しみだなー」を「いや楽しみだな」、「強そうではある」を「強そうだよね」と言い換える。用語を渡すと読点が消える
- Qwen-Audio-3.1-ASR-Flash は OpenAI 互換の口では使えず、QwenCloud 独自の口（`/api/v1/services/aigc/multimodal-generation/generation`）で送る。単語の間に空白を入れ、「えーね」を「えね」、「取りたい」を「撮りたい」と書く
- Qwen の音声認識はシンガポールの鍵でしか使えない（東京の鍵では `model_not_found`）。翻訳と用語の Qwen3.8 は東京でも使える
- 録音 2 本だけなので差は小さく、どれも GPT-Transcribe を確かに上回るとは言えない。値段は Grok と Qwen3-ASR-Flash が約半分、Qwen-Audio-3.1 が約 20 分の 1

**合成音声で、用語を書けるかを測った**（2026-11-12。`experiments/tts_generate.py`、`crates/core/examples/stt_terms_eval.rs`、`experiments/results/stt_terms.json`）。上の録音は 2 本で、用語が数個しか出てこない。ゲーム実況風の 42 の発話（`experiments/data/stt_script.json`。辞書の公式名を 69 個。ヒーロー 31 人）を、ElevenLabs の Eleven v4 で、日本語の話者の声 3 つ（Aya、Hijiri、Kano）に読ませた（126 本、約 9 分）。読ませた文がそのまま正解になる。アプリと同じ部品（`stt::transcribe`）に、アプリと同じヒント（辞書の公式名）を渡した。合成音声ははっきり話すので、ふだんの配信の正確さより甘く出る（文字誤り率は、エンジンどうしを比べる目安）。

| | 用語を書けた（207 個中） | 文字誤り率 | 応答（中央値） |
|---|---|---|---|
| GPT-Transcribe | 191（92%） | 2.7% | 0.84 秒 |
| Grok Voice Transcribe | 186（90%） | 3.4% | 0.39 秒 |
| MAI-Transcribe 2 | 186（90%） | 3.3% | 0.63 秒 |
| Qwen-Audio-3.1-ASR-Flash | 182（88%） | 4.1% | 0.77 秒 |
| Haas-ja（Mac の GPU） | 177（86%） | 4.9% | 0.02 秒 |
| Chrome（声ごとに 1 本につなげて、偽のマイクで聞かせた） | 171（83%） | 6.1% | — |

- 書けなかった用語は、ほとんどが聞き違いではなく、書き方の違い。「ヴィスカス」を「ビスカス」（どのエンジンも 3 回とも）、「ヴァイパー」を「バイパー」、「ホリデイ」を「ホリデー」、「レディガイスト」を「レディーガイスト」、「ペイジ」を「ページ」、「シヴ」を「シブ」。用語のヒントを渡しても直らない（GPT-Transcribe がいちばん直す）。PC の中の一致（9.6）は書き方が同じでないと当たらないので、そこで、読みを比べる前に、同じ音の書き方をそろえるようにした（0.6.0-rc.13。`terms::fold`。ヴの行をバの行に、長音符を落とし、エの段のあとの「い」も落とす）。この測定の文に PC の中の一致を当てると、見つかる用語は 207 個中、GPT-Transcribe 191 → 194、Grok 186 → 196、Qwen-Audio 182 → 191、MAI-Transcribe 2 186 → 197、Haas-ja 177 → 186。短い名前（読みが 4 文字より短い「シヴ」「ペイジ」）は、ふつうの言葉（「支部」「ページ」）に当たるので、今までどおり比べない
- 「おひるね」は、どのエンジンも「お昼寝」と書く。同じ言葉なので、書けたと数えた（アプリは読みで一致させる）
- 順位は録音 2 本のときと同じ向き（GPT-Transcribe がいちばん良く、Chrome がいちばん悪い）。差は小さく、いちばん安い Qwen-Audio でも Chrome より良い
- 合成音声の読み違いは、耳では何本かしか確かめていない。どのエンジンも同じ書き方をした所（上の書き方の違い）は、音声の側が原因の可能性が残る

**PC の中の文字起こしを、同じ合成音声で比べた**（2026-11-13。0.7 に向けて。`experiments/stt_terms_eval_local.py`。speech.cpp 0.10.1 の `speech serve` に 1 発話ずつ送る。Apple M5 Pro の GPU）。Haas-ja より良いものはなかった。

| | 用語を書けた（207 個中） | 文字誤り率 | 応答（中央値） |
|---|---|---|---|
| Haas-ja v1.0（Q4_K。今使っているもの） | 177（86%） | 4.9% | 0.02 秒 |
| Qwen3-ASR-1.7B（Q8_0） | 157 | 5.8% | 0.19 秒 |
| 同 ＋ ヒーローの名前 44 個を `prompt` に | 165 | 6.5% | 0.24 秒 |
| 同 ＋ 辞書の公式名を全部 | 152 | 90%（話していない用語を書き並べる） | 0.74 秒 |
| Qwen3-ASR-1.7B（Q4_K） | 151 | 7.4% | 0.14 秒 |
| Parakeet-TDT_CTC-0.6b-ja | 149 | 6.9% | 0.02 秒 |
| Qwen3-ASR-0.6B | 125 | 11.6% | 0.09 秒 |
| ReazonSpeech v2 | 84 | 37.9% | 0.04 秒 |

- 用語を教えられる Qwen3-ASR に期待したが、ヒーローの名前を渡しても、何も渡さない Haas-ja に届かない。全部渡すと壊れる（Haas-ja と同じ）
- 途中の字幕に向くモデル（Nemotron 3.5 Streaming、Voxtral Realtime）は、speech.cpp に入っていないので測っていない

**Whisper は、ヒーローの名前を渡すと Haas-ja を超える**（同じ日、同じ道具。whisper.cpp 1.9.5 の `whisper-server`。`prompt` に名前を「、」でつないで渡す）。

| | 何も渡さない | ヒーローの名前 44 個 | 辞書の公式名を全部 | 応答（中央値） |
|---|---|---|---|---|
| Whisper large-v3（3.1 GB） | 182（文字誤り率 4.0%） | **202**（3.0%） | 182 | 0.49〜0.54 秒 |
| 同 q5_0（1.08 GB） | — | **203**（2.9%） | — | 0.49 秒 |
| Whisper large-v3-turbo（1.6 GB） | 180（4.4%） | **194**（4.4%） | 181 | 0.22〜0.24 秒 |
| 同 q5_0（574 MB） | 179（4.5%） | 194（4.2%） | — | 0.22〜0.24 秒 |
| kotoba-whisper v2.0（1.5 GB。q5_0 も同じ） | 164（7.0%） | 0（何も書かない） | — | 0.21 秒 |

- large-v3 にヒーローの名前を渡した 202 は、会社のモデルで一番良かった GPT（191）より上。turbo の 194 も上
- 全部渡しても効かない（Whisper が `prompt` として読むのは終わりの 224 トークンまで。応答は 2.4 秒以上に延びる）。渡すのは、ヒーローの名前くらいの量にする
- 小さくした turbo（q5_0）は、精度も速さも元と変わらない
- 応答は Haas-ja（0.02 秒）の 10〜25 倍。Windows の GPU での速さと、ゲームへの影響はまだ測っていない

**CPU だけで動かす場合と、SenseVoice**（同じ日。SenseVoice-Small は sherpa-onnx 2.0.1 で、CPU の 4 スレッド。`experiments/stt_terms_eval_sherpa.py`。Haas-ja と Parakeet は speech.cpp に `--device cpu`）。

| | 用語を書けた（207 個中） | 文字誤り率 | 応答（中央値） |
|---|---|---|---|
| Haas-ja v1.0（Q4_K）を CPU で | 177 | 4.8% | 0.13 秒 |
| SenseVoice-Small（0.93 GB） | 153 | 6.1% | 0.05 秒 |
| 同 int8（0.24 GB） | 149 | 6.2% | 0.05 秒 |
| Parakeet-TDT_CTC-0.6b-ja を CPU で | 150 | 6.8% | 0.14 秒 |

- Haas-ja は、CPU だけでも精度が変わらず、1 発話 0.13 秒で返る。GPU をゲームに空けたい人は、CPU で動かせる
- SenseVoice は CPU で Haas-ja の 2.5 倍速いが、用語は 24 個少ない。途中の字幕に使うなら、Haas-ja を CPU で動かすほうが良い（speech.cpp は、話している途中の文字を返す口 `/v1/realtime` も持っている。まだ試していない）
- sherpa-onnx の配布物のうち `…-2025-09-09` は、広東語向けに鍛え直した別のモデル（日本語を書けない）。測ったのは `…-2024-07-17`

**ReazonSpeech k2 v2 は、ホットワードを渡すと、合成音声の用語で Haas-ja と Chrome を超える**（2026-11-18。Mojicast の既定の認識。sherpa-onnx 1.13.3、CPU の 1 スレッド。`experiments/stt_terms_eval_k2.py`。ホットワードは辞書の日本語の公式名で、Mojicast と同じく、渡すときだけ `modified_beam_search`、強さ 2.0）。

| | 用語を書けた（207 個中） | 文字誤り率 | 応答（中央値） |
|---|---|---|---|
| k2 v2（fp32、0.62 GB）＋ 辞書の公式名を全部 | **185** | 5.0% | 0.10 秒 |
| 同 ＋ ヒーローの名前 44 個 | 184 | 4.9% | 0.10 秒 |
| 同 何も渡さない（`greedy_search`） | 168 | 5.5% | 0.08 秒 |
| k2 v2（int8、0.16 GB）＋ 辞書の公式名を全部 | 186 | 6.9% | 0.09 秒 |

- 前後に 0.9 秒の無音を足さないと、最後の句より前が抜ける（足さないと文字誤り率 44%。ReazonSpeech の公式の処理と Mojicast は足している）。上の表の「ReazonSpeech v2」（speech.cpp、37.9%）も同じ抜け方なので、モデルの力ではない
- Whisper と違い、全部渡しても壊れない。強さ 3.0 で 187（5.2%）、4.0 で 185（7.0%）。2.0〜3.0 がよい
- 書けなかった用語は、ほかのエンジンと同じく書き方の違い（「シヴ」「ヴァイパー」「ヴィスカス」）がほとんど
- 句読点を出さないので、確定の字幕に使うなら別に付ける。Mojicast の BERT（`ishiki-emo/mojicast-punct-onnx`、Apache-2.0。`experiments/punct_eval.py`）を台本の 42 文で測ると、文末の「。」は 41 で合う。文の中の区切りは、位置は 46 個中 29 で合うが、ほとんど「、」のところに「。」を打つ（「ヘイズ来てる。来てる。スモークボムで…」）。1 文 5 ミリ秒。int8 も同じ
- 話している途中の文字は出さない（オフラインのモデル。Mojicast は途中の音声を何度も認識し直している）。途中の字幕に使うなら、その負荷はまだ測っていない
- モデルは Apache-2.0
- 本物の録音 2 本では逆で、Chrome と Haas-ja より誤りが多い（文字誤り率はアプリの区切りで 10.5% と 9.8%。`experiments/stt_eval_k2.py` と 9.14）。用語には強いが、ふだんの言葉は弱い

**partial の候補として Qwen-Audio-3.1-ASR-Flash-Streaming も測った**（2026-11、`experiments/stt_eval_qwen_streaming.py`。各 3 回、100ms ずつ実時間で送る。用語なし）:

| | sample01 | sample02 | 話した 1 分 | 最初の partial（送り始めから） |
|---|---|---|---|---|
| Qwen-Audio-3.1-ASR-Flash-Streaming | 2.4〜4.8% | 2.9〜4.9% | 約 $0.0008（トークン課金。音声 1 秒あたり入力約 11 トークン） | 1.8〜2.6 秒 |
| （GPT-Live-Transcribe、用語あり。上の表） | 4.0% | 4.9% | $0.017 | 2.3〜2.6 秒（接続から） |

- 精度は GPT-Live-Transcribe と同じか少し良く、値段は約 20 分の 1（話している 26 分で 1 時間あたり約 $0.02）
- 口は QwenCloud 独自の WebSocket（`wss://ap-southeast-1.maas.qwencloudapi.com/api-ws/v1/inference`、`run-task` → 音声のバイナリ → `finish-task`）。接続から `task-started` まで約 0.4〜0.7 秒
- 文の区切りはサーバーの VAD が決める（`sentence_id` と `sentence_end`）。1 本の録音が 3〜4 文に分かれ、アプリの区切りとは同じでない。最後の文は音声の終わりから約 0.3 秒で確定する（`finish-task` から `task-finished` までは約 10 秒かかる）
- 「取りたい」を「撮りたい」と書く回があり、回によって語尾が揺れる（「強そうである」「強そうだよね」）
- 用語（ホットワード）の渡し方はこのモデルの例に載っておらず、今回は試していない

### 3.1 Realtime（GPT-Live-Transcribe）

- URL: `wss://api.openai.com/v1/realtime?intent=transcription`。認証は `Authorization: Bearer <key>` ヘッダー（ブラウザの WebSocket では付けられないので、Rust の中核から接続する）
- 流れ: 接続 → `session.created` → `session.update` → `session.updated` → 発話を開いたら `input_audio_buffer.append`（24kHz の PCM を base64。100ms ずつ）を送り始める → **発話を閉じたら `input_audio_buffer.commit`**（100ms 未満なら commit できないので `input_audio_buffer.clear`）
- 話していない間の音声は送らない（リアルタイムは送った音声の長さで課金される）。発話を開く前の 0.3 秒だけ手元に持ち、開いたら先に送る（VAD が開くのは話し始めより少し遅い）
- 16kHz → 24kHz はちょうど 3/2 倍なので、ため込まない線形補間で変換する（発話の終わりまでその場で送れる）
- 接続と設定には 10 秒の上限を付ける。接続している間・切れている間に溜まった音声は送らず、今の発話の続きから送る
- `turn_detection` は使わない（`null`。このモデルはサーバー側の VAD に対応していない）。区切りはローカルの VAD で決める（下記）

```json
{
  "type": "session.update",
  "session": {
    "type": "transcription",
    "audio": { "input": {
      "format": { "type": "audio/pcm", "rate": 24000 },
      "transcription": {
        "model": "gpt-live-transcribe",
        "languages": ["ja"],
        "prompt": "Live commentary by a streamer playing the video game Deadlock (Valve).",
        "keywords": ["インファーナス", "基礎拡張マガジン", "..."],
        "delay": "low"
      },
      "turn_detection": null
    }}
  }
}
```

| フィールド | 値 |
|---|---|
| `delay` | `minimal` / `low` / `medium` / `high` / `xhigh`。低いほど早く、高いほど正確（設定の `realtimeDelay`。既定 `low`） |
| `languages` | 話す言語（ISO 639-1）。単数の `language` と一緒には送らない |
| `prompt` | 録音の説明 |
| `keywords` | 出てきそうな用語（8.4）。`<` `>` と改行を含めない |

サーバーからのイベント:

| type | 内容 |
|---|---|
| `conversation.item.input_audio_transcription.delta` | `item_id`, `delta`。**commit の前から流れる**。過去のテキストは訂正されない（追記のみ） |
| `input_audio_buffer.committed` | `item_id`。commit した順に届く |
| `conversation.item.input_audio_transcription.completed` | `transcript`（その item の全文。final はバッチで取り直すので使わない） |
| `error` | 1 つの要求の失敗（短すぎる commit など）。セッションは続く |

**commit と item**: 1 回の commit までの音声が 1 つの item になり、次の音声は新しい item になる。delta には最初から `item_id` が付くので、item と Segment を commit の順で 1 対 1 に結びつける（7.2）。対応は音声認識の接続の中だけで持ち（`stt.rs`）、字幕の流れには Segment の ID 付きで delta を返す。張り直したら対応も作り直すので、イベントが 1 つ欠けても以降がずれない。確認の前に初めて見る item は推測で付けるが、commit の確認（`input_audio_buffer.committed`）で commit した順の Segment に付け直すので、推測が違っていても直る（ずれた数文字も final で置き換わる）。commit には `event_id` に Segment の ID を付け、断られたら（`error.event_id`）その音声を消して Segment の対応も消す。文字が届き終わった item（`completed`）の対応は消す。入力が終わったら最後の発話を閉じて終わる（確定はバッチで取る）。

**発話の区切り方**: 区切りはローカルの VAD（earshot）で決める。会話の「話す番」を判定するターン検出は字幕の区切りと目的が違い、話し続ける配信者では区切りがいつまでも来ない（Voxtral の検証で、間を挟みながら 22 秒話した音声が 1 ターンになった）。

- 無音が `minSilenceMs`（既定 750ms。操作パネルで すぐ 500 / ふつう 750 / つなぐ 1000 か、「数値で指定」のダイアログで 200〜2000 を選ぶ）続いたら Segment を閉じる。話している途中は partial が出続けるので、長くしても字幕が出始めるのは遅れない（確定と翻訳が遅れる）
- 長さが `maxSegmentSeconds`（既定 8 秒）を超えたら、次の短い無音で強制的に閉じる（字幕が長くなりすぎないように）
- 音声は手元にあるので、区切りの位置が正確にわかり、追加のコストもかからない

### 3.2 GPT-Transcribe（バッチ）

- `/v1/audio/transcriptions` に multipart で `model`, `file`（Segment の区間の WAV。16kHz）, `prompt`, `languages[]`, `keywords[]`（realtime と同じもの）を送る
- 確定の文字起こしを Grok にしたら、同じ WAV を xAI の `https://api.x.ai/v1/stt` に送る（`Access` の会社が xAI。`stt::transcribe`）。multipart で `model`（`grok-voice-transcribe-2.0`）, `language`, `keyterm`（同じ用語の先頭から、50 文字までのものを 100 件）, `file`（ファイルより後ろの欄は読まれないことがあるので最後）。録音の説明（prompt）は渡せない。鍵は自分の xAI の API キー。間違った鍵には 401 ではなく 400 と「Incorrect API key provided」が返る（実測）ので、その 400 を 401 とみなして OpenAI と同じく `relay::refusal` に渡し、字幕を止める（`InvalidKey { provider: xai }`）。料金は 1 時間 $0.10

### 3.3 1 時間あたりのコスト見積もり

| 項目 | 見積もり |
|---|---|
| Realtime（話している間だけ送る。仮に 40% + 発話ごとの前後） | 約 26 分 × $0.017 = **約 $0.44** |
| GPT-Transcribe（発話区間のみ） | 約 26 分 × $0.0045 = **約 $0.12** |
| 翻訳（GPT-6.1 Terra。1 時間に約 600 発話） | 翻訳先 1 言語で **約 $0.3**、1 言語増えるごとに **+約 $0.3** |
| ふりがな（GPT-6.1 Terra。漢字を含む発話だけ） | **約 $0.3** |
| 合計（翻訳先が英語のみ、ふりがなあり） | **約 $1.2/時間**（話し続けると約 $2。下の実測） |

前のライトのモード（確定は Grok、翻訳と用語は GPT-6 Luna、ふりがなは PC の中。0.6.0 で翻訳の選択肢から Luna を消した。9.6）は、Grok が約 26 分 × $0.0017 = 約 $0.04、Luna の翻訳が Terra の約 6 分の 1 で約 $0.05、合わせて **約 $0.1/時間**（推定。アプリでは測っていない）

「話している途中から字幕を出す」をオフにすると Realtime につながず、確定の字幕だけを出す。途中の字幕の分がなくなり、sample02 では料金が約 46% 下がった（字幕は話し終えてから出るので、長い発話ほど最初の字幕が遅くなる。sample02 の最初の発話で 6.5 秒が 11.3 秒に）。

アプリで数えた実測（sample02、29 秒・5 発話）: 途中の字幕 $0.0058（21 秒）、確定の字幕 $0.0015（20 秒）、翻訳 $0.0024（1,771 トークン）、ふりがな $0.0026（1,333 トークン）、合計 $0.012。話し続けた 1 時間に直すと、sample01 で約 $1.9、sample02 で約 $1.5。LP には「話し続けて約 $2」と書く。操作パネルの「料金」タブに出す（13 章）。

話した言葉を出さないようにすると（翻訳だけを出す。設定の `showSource` がオフ）、途中の字幕とふりがなが動かない。sample02 の実測で $0.0141 が $0.0062 になり、約 56% 下がった（最初の字幕は 2.7 秒が 15.0 秒に。最初の長い発話を話し終えて、翻訳が届くまで出ないため）。1 時間の目安は約 $0.5。

Voxtral のときはリアルタイムに無音も含めて送り続けていた（delta を届いた時刻で発話に振り分けていたので、途中を抜けなかった）。OpenAI では発話ごとに commit するので、話していない間は送らない。

### 3.4 Qwen-Audio-3.1-ASR-Flash（`stt/qwen.rs`）

測った結果（上の表）が、途中の字幕は GPT-Live-Transcribe の約 20 分の 1、確定は Grok の約 7 分の 1 の料金で、精度は同じくらいだったので、0.6.0-rc.3 で選択肢に入れた。鍵は QwenCloud のシンガポールのもの（翻訳の Qwen-MT-Flash と同じ）。OpenAI 互換の口では使えず、独自の口に送る。

- **確定（`qwen-audio-3.1-asr-flash`）:** `POST /api/v1/services/aigc/multimodal-generation/generation` に、発話の WAV を base64 で 1 回送る。用語は、前の発話の文として 400 文字まで添える（ヒーローの名前から）。料金は答えのトークン数で数える。22 秒の録音で約 5 秒かかった（発話はふつうもっと短い）
- **途中の字幕（`qwen-audio-3.1-asr-flash-streaming`）:** WebSocket（`/api-ws/v1/inference`。`run-task` → 16kHz の PCM のバイナリ → `finish-task`）。OpenAI の Realtime と違い、文の区切りはサーバーが決める。アプリの発話（VAD の区切り）と合わせるために:
  - 話している間の音声だけを流し、流したサンプル数を数える。発話を開いた位置を覚えておく
  - 届く文には、文字ごとの時刻（流した音声の先頭からのミリ秒）が付く。その時刻に開いていた発話に、文字を割り当てる。サーバーの文はアプリの発話をまたぐことがある（発話の終わりで文が終わるとは限らない。実測）ので、文ではなく文字で分ける
  - 文は書きかけのうちから何度も届き、届くたびに文字が置き換わる。だから字幕の処理には、追記ではなく「発話の今の文字の全部」を渡す（`Delta::whole`）
  - 発話を閉じたら 0.6 秒の無音を流す（次の発話とつなげない）。音声を 23 秒送らないと切られる（実測）ので、黙っている間は 10 秒ごとに 0.1 秒の無音を流す（マイクの音は送らない）
  - 使用量は接続を始めてからの合計で届くので、増えた分を数える
- 確かめ方: `cargo test -p overlays-core qwen -- --ignored --nocapture`（本物に録音を送る。途中の字幕は、録音を 2 つの発話にして間を 30 秒空ける）。最初の文字は、つなぎ始めてから約 2 秒（接続に 1.4 秒）
- 用語のヒントは、途中の字幕には渡せない。単価は料金の比較サイトの値（100 万トークンで、確定は入力 $0.15・出力 $0.47、途中の字幕は入力 $0.93・出力 $0.70。音声 1 秒が入力約 11 トークン）

**クラウドの 4 つを、合成音声で測り直した（2026-11-24。LP の `/models` の「確定の文字起こし」の表）:** `stt_terms_eval` の要約に、聞かせた発話の数（`runs`）、料金（`usd`）、測り終えた時刻（`at`）を足した。126 本のうち、書けた用語（207 個中）・文字の誤り・応答の中央値（9 割）・料金: GPT-Transcribe は 192・2.6%・0.81 秒（1.08 秒）・$0.0397、MAI-Transcribe 2 は 186・3.3%・0.61 秒（0.68 秒）・$0.0147、Grok Voice Transcribe 2.0 は 186・3.4%・0.67 秒（0.91 秒）・$0.0147、Qwen-Audio-3.1-ASR-Flash は 185・4.1%・0.46 秒（0.94 秒）・$0.0026。失敗はどれも 0。PC の中の 4 つ（Whisper の 2 つ、ReazonSpeech k2、Haas-ja）は、同じ台本・同じ音声・同じ数え方の前の結果（11-13、11-19）を、測った日を添えて並べた。表に載せていないもの: Chrome（1 発話ずつではなく、声ごとに 1 本につないで聞かせた結果で、時間もない）、途中の文字起こし（同じ物差しで全部の選択肢を比べた結果がない。GPT-Live と Qwen の Streaming は録音 2 本の確定の文字、PC の中の 2 つは途中の文字の揺れを測っていて、並べられない）

### 3.5 発話の区切りを会社に任せるか（任せない）

区切りはアプリの VAD（`segment.rs`。無音 0.75 秒）が決める。会社に任せる形（「自動」）も測ったが、良くならないので入れていない（2026-11、`experiments/segment_eval.py` と `crates/core/examples/segments.rs`。録音を実時間で流す）。

| | sample01（22 秒、7 文） | sample02（29 秒、7 文） | 区切りが届くまで（話し終えてから） |
|---|---|---|---|
| アプリの VAD（無音 0.75 秒） | 3 つ | 5 つ | 0.75 秒（設定の値） |
| アプリの VAD（無音 0.3 秒） | 6 つ | 8 つ | 0.3 秒 |
| Qwen-Audio-3.1-ASR-Flash-Streaming の文 | 2 つ（2 つ目は 15 秒） | 5 つ（アプリの 0.75 秒と同じ位置） | 1.0〜1.6 秒 |
| Chrome の確定 | 3 つ（アプリの 0.75 秒と同じ位置） | 5 つ（同じ位置） | — |
| GPT-Live-Transcribe の `turn_detection` | 使えない（「Turn detection is not supported for this transcription model」） | | |

- Qwen の文の区切りも、文の意味ではなく無音の長さで決まっている（1 秒ほどの無音では切れず、アプリより長い無音を待つ）。句点は文の中に付くが、そこでは切れない。だから任せても、区切りが粗くなり（15 秒の文）、届くのが遅くなるだけ
- Chrome の確定も、アプリの 0.75 秒とほぼ同じ位置で切れる
- 文の終わりで切りたいなら、会社に任せるのではなく、途中の文字の句点を見てアプリが切る形になる（Qwen は文字ごとの時刻と句点を返す）。どの会社でも同じに効くが、途中の字幕の誤りで切れ方が変わるので、入れるなら測ってから

## 4. リポジトリ構成

```
deadlock-jimaku/
├─ DESIGN.md
├─ Cargo.toml                 # Rust の workspace（crates/core と app）
├─ package.json               # pnpm の workspace（frontend・web・server）
├─ pnpm-workspace.yaml
├─ crates/
│  ├─ core/                   # Tauri に依存しない。単体でヘッドレス起動・テストできる
│  │  └─ src/
│  │     ├─ audio.rs          # マイク → 16kHz mono フレーム + リングバッファ
│  │     ├─ segment.rs        # 発話の区切り（VAD）
│  │     ├─ stt.rs            # 音声認識の共通の型と、会社への振り分け
│  │     ├─ stt/              # 途中の字幕を発話に合わせる（openai.rs、qwen.rs）
│  │     ├─ local.rs          # PC の中の文字起こし（speech.cpp を立てる）
│  │     ├─ decide.rs         # 用語の候補出しと、判定モデルの確かめ
│  │     ├─ mt.rs             # 翻訳専門のモデル
│  │     ├─ enrich.rs         # 翻訳（OpenAI）の呼び出し・出力の検証
│  │     ├─ subtitles.rs      # パイプライン（Segment の状態遷移）
│  │     ├─ chrome.rs         # 聞き取りのページを Chrome で開く
│  │     ├─ annotate.rs       # 読みと用語を付ける（専用のスレッド）
│  │     ├─ reading.rs        # 形態素解析（vibrato + 話し言葉の UniDic）
│  │     ├─ terms.rs          # 速い用語の判定
│  │     ├─ assets/           # deadlock-api → glossary + アイコンのキャッシュ
│  │     ├─ rank.rs           # ランクのポーリング
│  │     ├─ screen/           # ゲームの画面の絵を、見本と比べて当てる（18 章）
│  │     ├─ lang.rs           # 言語の対応表
│  │     ├─ store.rs          # 状態ストア + broadcast
│  │     ├─ server.rs         # axum のルーティング
│  │     └─ types.rs          # ts-rs で TS に出力する型
├─ app/                       # Tauri シェル（トレイ、keyring、自動更新、core の起動）
├─ data/                      # 手で管理する辞書データ（git 管理）
├─ notices/                   # 第三者のライセンス表示（13.7）
└─ frontend/
   ├─ control.html
   ├─ overlay/subtitles.html
   ├─ overlay/rank.html
   └─ src/
      ├─ lib/ws.ts            # 再接続付きの WS クライアント（トピック購読）
      ├─ lib/Rich.svelte      # Rich テキストの描画（ルビ・アイコン・ハイライト）
      ├─ lib/lang.css         # 言語ごとのフォント
      └─ generated/           # ts-rs の出力（言語の対応表もここに出す）
```

## 5. 設定（`settings.rs`, `secrets.rs`, `runtime.rs`）

- 設定は `{データディレクトリ}/data.db`（SQLite。`db.rs`。データディレクトリは Tauri の `app_data_dir` で、ヘッドレスも同じ場所）に保存する（0.15 から。0.14 までは `settings.json`）
  - **行の形:** 設定は項目ごとに 1 行（`settings`。キーは `micLanguage` などのいちばん上の項目、値は JSON）、人の辞書と自分の用語は 1 件ごとに 1 行（`people`、`words`。`id`、並び順、JSON の値）。値を JSON のままにするのは、項目を足すたびに表を変えないため。メモリの中の `Settings` の形は変えていない（読むときに行を 1 つの JSON にまとめ、今までどおりの `parse` に通す。書くときは、保存する中身を行に分けて、1 つのトランザクションで入れ替える）
  - **なぜ JSON のファイルをやめたか:** PC の間で同期する（計画。0.15）と、やりとりするのは「この項目」「この人」の単位になる。丸ごと 1 つの文書だと、項目ごとの版や、まだ送っていない変更を持たせる場所がなく、「変える」と「送る予定に積む」を 1 回の書き込みにもできない（別々のファイルだと、片方だけ書けた状態で落ちると食い違う）。同期の相手（Durable Object）の保存先も SQLite で、両側を同じ形にできる。統計も同じファイルに置く（`stats.rs`。0.14 までは `stats.db`）
  - **PC ごとの項目と、人についてくる項目:** 表は分けない。同期するとき（19 章）に、どの項目を送るかの一覧をコードに持つ（項目を移すたびに表を作り直さなくて済む）。PC ごとにするもの: マイク（`micDevice`）、GPU（`localGpu`）、工程の組み合わせ（`engines`・`customEngines`。API キーは PC ごとの資格情報ストアにあり、PC の中の AI は PC の性能で決まる）、字幕を動かしているか（`transcriptionEnabled`）、OBS から読む設定（`purchaseCards` の `fromObs`・`obsPort`・`obsInput`）、ショートカットキー、「見た」の印（`obsSeen` など）。ほか（言語、見た目、人の辞書、用語、ランク）は人についてくる
  - **0.14 までのファイルを移す:** `data.db` に何もなく `settings.json` があれば、今までどおりに読んで（古い版の読み替えも通す）`data.db` に入れ、ファイルは `settings.json.migrated` に名前を変えて残す。古い版に戻すと設定は既定値から始まる（自動更新は前にしか進まないので、戻す道は用意しない）
  - 項目が欠けていれば既定値。壊れていれば（SQLite のファイルとして読めない、中身が設定として読めない。0.14 までのファイルも同じ）`.broken` に退けて既定値から始める。権限などで読めないときは既定値で動き、変更はメモリにだけ当てて**保存しない**（既定値で上書きしない。操作パネルにその旨を出す）
  - 既定値から変えた項目だけを書く（VS Code の `settings.json` と同じ。0.14.0 から。それまでは、詳細項目（`models` など）だけがこの形で、ほかは全部書いていた）。全部を書くと、最初に保存した版の既定値がファイルに固まり、既定値を直しても使っている人に届かない。自分で選んだ値と既定値のままの値も区別できず、既定値を変えるたびに読み替えを書くことになる（0.9.7 の「おすすめ」）。構造体は入れ子の中まで項目ごとに比べ、配列は丸ごと比べる（`settings::changed`）。工程の組み合わせ（`engines`）は 1 つの選択なので、変えていたら丸ごと書く（一部だけ書くと、既定の組み合わせを変えたときに、自分で組んだ組み合わせの残りの工程まで変わる）。形の番号（`format`）はいつも書く。たまたま既定値と同じ値を気に入っていた人も、既定値を変えると一緒に変わる（見た目の既定値を変えるときは、更新の内容に書く）。0.14.0 より前に保存したファイルは、次に保存したとき、今の既定値と同じ項目が消える
  - 項目がないことを、古い版の印にしない（既定値のままの項目はない）。古い版かどうかは `format` で見る（`from_modes` は、`format` も `engines` もないファイルだけを 0.4 までのものとして読み替える）
  - 保存は読み込み〜書き込みをまとめて排他する（同時の変更が消えない）
  - 型は `types.rs` と同じく ts-rs で TS に出す（`Settings`, `SettingsPatch`）
- **API キーは設定に入れない**。OS の資格情報ストア（Windows の資格情報マネージャー、macOS のキーチェーン。`keyring` クレート）に保存し、画面には「保存済み / 未設定 / 読めない（理由）」だけを返す。環境変数は読まない（ほかのツールのために設定した `OPENAI_API_KEY` を黙って使うと、思わぬキーに請求が付く）
- **変更はその場で反映する**: `Store` が設定を watch チャンネルで持ち、`runtime` が「辞書・ランク・字幕」の処理を設定から起動する。設定か API キーが変わったら、**入力が変わった処理だけ**止めて張り直す（ランクの ID を変えても字幕は止めない）
  - 辞書: 言語・OpenAI のキー / ランク: アカウント・言語・間隔（アカウントが変わったら前のランクを消す）/ 字幕: 開始・停止、マイク、言語、翻訳先、モデル、区切り、キー
  - 張り直すときは前の処理が止まりきってから始める。字幕を止めたり張り直したりしたら、確定していない字幕を消す（`discarded`）。字幕は、話す言語の名前が入った辞書ができてから用語のヒントを作る
  - 始められない・止まった理由（キーがない、マイクが開けない、マイクの入力が途切れた、など）は `transcription.status`（トピック `status`）で操作パネルに出す

```ts
interface Settings {
  transcriptionEnabled: boolean;   // 字幕の開始・停止（既定 false）
  micLanguage: LangCode;           // 既定 "ja"
  micDevice?: string;              // なければ OS の既定の入力デバイス
  translateTo: LangCode[];         // 既定 ["en"]。最大 4。micLanguage は除く
  subtitleDisplay: SubtitleDisplay; // 字幕オーバーレイの見せ方（11 章）
  subtitleStyle: SubtitleStyle;    // 字幕の文字の見た目（11.1）
  rankStyle: RankStyle;            // ランクの文字の見た目（11.1）
  rankLanguage?: LangCode;         // ランク名の言語。なければ話す言語に合わせる。新しく使い始める人は en（設定ファイルがないときだけ。保存済みの値は変えない）
  models: { realtime; batch; translate; readings; reasoningEffort? };
  realtimeDelay: string;           // 既定 "low"（3.1）
  segmentation: { minSilenceMs: number; maxSegmentMs: number };  // 既定 750 / 8000
  rankAccount?: number;            // Steam の 32bit アカウント ID
  toggleHotkey?: string;           // 字幕を始める・止めるキー（`Ctrl+Shift+F9` の形。13.6）
  rankPollSeconds: number;         // 既定 180
}
```

操作パネルからは `SettingsPatch`（変える項目だけ）を送る。`rankAccount` は文字列で受け、SteamID64 でも 32bit の ID でも読む（JS の number では SteamID64 を正確に扱えないため）。読めない値は何も変えずに 400 を返す。

## 6. 言語

### 6.1 方針

- 内部の言語コードは BCP 47。deadlock-api の言語名と音声認識の ISO 639-1 コードは対応表で変換する。
- **配信者が話す言語（`mic.language`）も翻訳先も、対応表のどれでも選べる**。日本語の配信者を前提にしているので既定は `ja` だが、言語ごとの分岐はコードに書かない。
- 制約になるのは deadlock-api（公式名がある言語）と LLM の翻訳の質だけ。音声認識の対応言語が効くのは `mic.language` だけ。

### 6.2 対応表（`lang.rs` → ts-rs で TS に出す）

| LangCode | deadlock-api | 音声認識 | 表示名 |
|---|---|---|---|
| `ja` | `japanese` | `ja` | 日本語 |
| `en` | `english` | `en` | English |
| `ru` | `russian` | `ru` | Русский |
| `zh-Hans` | `schinese` | `zh` | 简体中文 |
| `zh-Hant` | `tchinese` | `zh` | 繁體中文 |
| `ko` | `koreana` | `ko` | 한국어 |
| `th` | `thai` | `th` | ไทย |
| `vi` | `vietnamese` | `vi` | Tiếng Việt |
| `id` | `indonesian` | `id` | Bahasa Indonesia |
| `de` | `german` | `de` | Deutsch |
| `fr` | `french` | `fr` | Français |
| `es` | `spanish` | `es` | Español |
| `es-419` | `latam` | `es` | Español (Latinoamérica) |
| `pt-PT` | `portuguese` | `pt` | Português |
| `pt-BR` | `brazilian` | `pt` | Português (Brasil) |
| `it` | `italian` | `it` | Italiano |
| `nl` | `dutch` | `nl` | Nederlands |
| `pl` | `polish` | `pl` | Polski |
| `uk` | `ukrainian` | `uk` | Українська |
| `cs` | `czech` | `cs` | Čeština |
| `tr` | `turkish` | `tr` | Türkçe |
| `el` | `greek` | `el` | Ελληνικά |
| `hu` | `hungarian` | `hu` | Magyar |
| `ro` | `romanian` | `ro` | Română |
| `bg` | `bulgarian` | `bg` | Български |
| `sv` | `swedish` | `sv` | Svenska |
| `da` | `danish` | `da` | Dansk |
| `no` | `norwegian` | `no` | Norsk |
| `fi` | `finnish` | `fi` | Suomi |

29 言語の中に右から左に書く言語はないので、RTL への対応は要らない。

### 6.3 表示

- 描画する要素にはすべて `lang` 属性を付ける。CJK は同じ漢字でも言語によって字形が違うため。
- 標準のフォントは Windows のシステムフォントを優先し、同梱はしない。

```css
[lang]         { --font: initial; font-family: var(--font,) "Noto Sans", "Segoe UI", system-ui, sans-serif; }
:lang(ja)      { font-family: var(--font,) "Noto Sans JP", "Yu Gothic UI", "Meiryo", sans-serif; }
:lang(zh-Hans) { font-family: var(--font,) "Noto Sans SC", "Microsoft YaHei UI", sans-serif; }
:lang(zh-Hant) { font-family: var(--font,) "Noto Sans TC", "Microsoft JhengHei UI", sans-serif; }
:lang(ko)      { font-family: var(--font,) "Noto Sans KR", "Malgun Gothic", sans-serif; }
:lang(th)      { font-family: var(--font,) "Noto Sans Thai", "Leelawadee UI", sans-serif; }
```

- 字幕のフォントは言語ごとに選ぶ（設定の `subtitleStyle.languages.ja.font`）。キーは 6.2 の言語コードで、キーがない言語は標準のまま。操作パネルの字幕タブに、話す言語と翻訳先の行が並ぶ。
- ランクのフォントは 1 つで（設定の `rankStyle.font`）、なければ標準。操作パネルのランクタブの 1 行で選び、ランク名の言語にかかわらず全部の文字に当てる。字幕とランクは別々に選ぶので、片方の変更は他方に効かない。アイテム説明のカードはゲームと同じ見た目にするので対象外。
- 保存するのはファミリー名と、太さ、字間（`FontStyle`、11.1）。変更は JSON Merge Patch で、字幕は言語ごとの項目単位で重ね、字幕もランクも `null` で標準に戻す。知らない言語コード、256 文字を超える名前、制御文字を含む名前は変更なら拒否し、設定ファイルならその項目だけ捨てる。PC にあるかは確かめない。
- v0.3.2 の帯（`subtitleDisplay.background`）とフォント（`overlayFonts`）は移さない。使った人がほぼいないので、知らない項目として捨て、標準に戻す。ほかの設定は残る。
- 選んだフォントは `display` で届く。字幕は `subtitleStyle.languages`、ランクは `rankStyle.font` で、別々の項目にしているので、字幕の変更でランクの規則は変わらない。`Captions` と `RankBadge` は、`lang` 属性を持つ要素（字幕の行、ランクの根の要素）に `--font: "名前",` を直に書く（`overlay-fonts.ts` の `fontVar`。`"` と `\` はエスケープする）。字幕は行の言語のキーで `languages` を引くので、`es` の設定が `es-419` の行に当たらない。ランクは 1 つのフォントを根に書き、ランク名とポイントを同じフォントで描く。LP の見本も同じ部品に同じ値を渡すだけでフォントが当たる。`Subtitles.svelte` と `Rank.svelte` は自分のページの 1 つの `<style>` に、選んだフォントごとの `@import url("/api/fonts/名前/faces.css");` だけを入れる。`display` はフォント以外の変更でも届き、`@import` を書き直すと読み終えるまで一瞬標準に戻るので、中身が同じならシートを書き直さない。末尾のカンマで標準の候補につながるので、PC にないフォントは標準に落ちる。`--font` も継承されるので、`lang` 属性を持つ要素ごとに `initial` へ戻す（直に書いた値はこれより強い）。これで `<html lang="ja">` のフォントが `lang="en"` の子に移らず、選んでいなければ `var()` の空の代替値で標準だけになる。
- 選べる一覧は `/api/rpc/fonts`（`fonts.rs`）。`fontdb` で PC のフォントを読み、英語のファミリー名に、下の Google Fonts のフォントを重ねた `{ family, languages?, sizeBytes?, downloaded }` の配列を、カタログの順の Google Fonts のフォント、名前順の PC のフォントの順に返す。`languages` があるものは Google Fonts のフォント、`sizeBytes` があるものは未取得、`downloaded` は PC になくダウンロードで置いたもの。`.` で始まる macOS の内部用の名前と、設定に保存できない名前は除く。呼ばれるたびに `fontdb` を読み直す（下の配信もこの `fontdb` を使う）。操作パネルは起動したとき（`Panel.start`）と、フォントの行を出したときと、フォントを選ぶダイアログを開いたときに読み、同時には 1 回だけ走らせる。読み直しの間と失敗したときは、前の一覧を出したままにする。ダウンロードのあとは、走行中の読み込みが終わるのを待って読み直す。これで、あとから入れたフォントが起動し直さなくても一覧に出る。
- 名前の指定だけでは、あとから入れたフォントは描けない。WebView と OBS は起動時のフォントの情報を持ち続けるので、core がファイルを配って `@font-face` で読む（Windows と OBS で、再起動なしに描けることを確認した）。一覧の見本は名前で描くので、最初の一覧のあとに増えたフォントと、`downloaded` のフォントだけ `faces.css` を読み込む。最初の一覧は操作パネルの起動時に読むので、WebView が起動した時点のフォントとそろう（フォントの行を初めて出すまで待つと、その間に入れたフォントを描けるものと取り違える）
- 配信はどちらも `/api` の下で、`local_only` の内側。通信は `127.0.0.1` の中だけで、ファイルは外に出ない。
  - `GET /api/fonts/{family}/faces.css`: そのファミリーの直立で標準幅の面を `@font-face` で書く。そういう面がないファミリー（Impact、Arial Narrow、Condensed だけのフォント）は、全部の面を候補にする。`@font-face` は太さしか書かず、同じ太さの規則は後が前を隠すので、太さごとに 1 面だけを残す。直立の面を優先し、次に PostScript 名の短い面、同点は名前順で、読み込み順によらず、通常の面が Bold や Ornaments に隠れない。`font-weight` は実際の値で、可変フォントは `fvar` の `wght` の範囲。`font-display: swap`。`font-family` は選んだ名前のままなので、`--font` の規則は変わらない。面がなければ 404
  - `GET /api/fonts/{family}/{postscript}`: 1 面の sfnt。`faces.css` の `src` はこの相対の URL
- `fontdb` は `Store` の `fonts::Library` が 1 つ持ち、読み直すのは `/api/rpc/fonts` とダウンロードを終えたときだけ（一覧をまだ読んでいなければ、初めて配るときに読む）。リクエストごとに PC の全部のフォントを読むと 1 回 6ms ほどかかり、並べて読むと重なって遅くなるため。一覧に出るファミリーの、名前と PostScript 名が一致した面だけを返す。URL の値は `fontdb` の結果と比べるだけで、ファイルパスを作らないので、任意のファイルは読めない。どちらも `no-cache` に `ETag` を付け、変わっていなければ `If-None-Match` に 304 を返す。面の `ETag` はファイルの大きさと更新時刻と面の index、`faces.css` は内容のハッシュ。フォントを入れ替えれば同じ URL で新しい面が届く。
- `.ttc` と `.otc` は 1 面の sfnt に組み直して返す。Chromium は `url(...#1)` の面の指定を無視する。それ以外のフォントはファイルの中身をそのまま返す。どちらも 1 面をメモリに載せて返す（ファイルは `fontdb` と同じくマップするので、コレクション全体は載らない）。ローカルの配信で、ブラウザは描く面しか取りに来ないので、大きさの上限は置かない。
- ファイルが読めないとき（OTS に拒否される、404）は、ブラウザが同じ名前の `font-family` を PC のフォントとして探し、なければ標準の候補へ進む。なので `src` に `local()` は足さない。macOS の Courier は OTS に拒否されるが、この経路で描ける
- Google Fonts のフォントは同梱せず、選んだ人だけがダウンロードする。
  - カタログは `crates/core/src/font-catalog.json`。`google/fonts` のコミットを固定し、ファミリー名、言語、見本の文字、ファイルごとの名前と大きさと SHA-256、ライセンスを持つ。OFL だけを載せる。日本語と英語は上限なしで、ラテン文字、キリル文字、ギリシャ文字の言語には文字を持つフォントだけが出る。韓国語、中国語、タイ語は 3〜5 種類を目安に並べる。ハングルのフォントは大きいので、ほかの言語の行に出さず、韓国語の枠に入らないものは載せない（Hi Melody、Gamja Flower、Poor Story）。並びはカタログの順で、系統でまとめる（丸い、かわいい、手書き、ポップ、太い、レトロ、上品、本文）。Noto Sans JP や Noto Sans のような本文向けが最後に来る。ファミリー名はファイルの中の名前（`Rounded Mplus 1c` は Google Fonts の名前と違う）。`languages` は勧める言語で、文字を持つ言語の全部ではない
  - `/api/rpc/downloadFont`（`local_only` の内側）はカタログの名前だけを受ける。URL は受け取らない。ファイルごとに `res.chunk()` で受け、カタログの大きさを超えたら止め、SHA-256 を確かめる。全部のファイルが揃ってから `write_atomic` で `data_dir/fonts` に置く。全部のファイルを受け終えるまで 1 回 10 分までで、全体の時間は `download_from` の 1 か所で切る。`http()` の 60 秒を持たない専用のクライアントを使う。次のデータが 30 秒届かなければ止める。同じファミリーの同時実行は 409
  - `data_dir/fonts` は PC のフォントと同じ `fontdb` に読むので、`faces.css` と面の配信はそのまま使う。ダウンロードを終えたら読み直すので、一覧を読み直す前から配れる。一覧の PC のフォントには数えない（ファイルが `data_dir/fonts` の下の面は除く）。一覧の未取得の判定はファイルの有無で、書き込みの途中で失敗して欠けたファミリーは未取得のまま出て取り直せる
  - PC に同じ名前があれば PC を優先し、未取得として出さない。削除はまだない
  - 字のあるフォントだけを言語に載せる。`mise run font-samples` がファイルの中の名前と、言語ごとの文字が全部あることを確かめて、失敗する
- 字幕タブとランクタブのフォントは、帯のボタン（今のフォント名を出す。11.1）から開く枠に置く。中身は同じ部品（`FontPicker.svelte`）で、今のフォント名、太さ、「変更」のボタンだけを出し（行の見本は 0.14.0 で外した。見た目はタブのプレビューが設定のまま出しているので、同じものを 2 回見せていた）、ボタンでダイアログを開く。ランクのダイアログはランクの言語（`rankLanguage ?? micLanguage`）で絞る。ダイアログは上に検索欄、続けて「標準」、見出し「Google Fonts」にその行の言語のカタログのフォント、見出し「この PC のフォント」にそれ以外を名前順に並べる。Google Fonts のフォントはカタログの順。ほかの言語のものは、取得済みか PC にあれば「この PC のフォント」に出し、未取得なら出さない。検索は全部を通して絞る。各フォントは見本（28px）と名前のカードで、ボタンにする。広い画面は 2 列、狭い画面は 1 列。矢印キーで検索欄とカードを移り、検索語があれば Enter で先頭のカードを押す。取得済みと PC のフォントは押すとすぐ適用して閉じる。未取得のフォントを押すと `ConfirmDialog` で大きさを確かめる。やめれば一覧に戻り、進めたらダイアログを閉じて裏でダウンロードする。その間はトーストとカードに進行中を出し、タブを移っても続く。成功したら適用する。待つ間にその言語のフォントを選び直していたら、選び直したものを残す。失敗はトーストで出す。
- 未取得のカードの見本は、文字をパスにした SVG（`frontend/src/control/font-samples/`）。`mise run font-samples` が `fontkit` で作ってコミットし、アプリに同梱する。`currentColor` で描くので、`?raw` で読んでインラインに置く。合わせて 350 KB あるので操作パネルの初めの読み込みに入れず、ダイアログを初めて開いたときに 1 つのチャンクで読む。読み終えるまでカードは名前と大きさだけで、押して選べる。見本の文字はそのフォントの主な言語（日本語、한국어、简体中文、繁體中文、ไทย、Latin は Abc）。em ではなく実際の字の高さで大きさを揃えるので、字の小さいドットフォントも潰れず、高い字も切れない。実行時の通信はなく、ダイアログを開いても外に接続しない。
- 取得済みのカードは、名前を UI のフォントで、見本をそのフォントで描く。カードの見本は、その言語での言語名（日本語だけ、かなと漢字を混ぜた文字列）（`Intl.DisplayNames([lang], { type: "language" }).of(lang)`）を使う。見本の `font-family` は標準の候補につなげない。画面外のカードは `content-visibility: auto` で描かない。

### 6.4 ふりがな

- ルビは**日本語のテキストにだけ**付ける。配信者が日本語で話すとき（既定）は原文に付き、翻訳先に `ja` を選んだときはその訳文の用語（辞書の読み）に付く。
- **読みの辞書は、vibrato と「現代話し言葉 UniDic」（0.6.0-rc.9 から。`reading.rs`）。** 0.6.0-rc.8 までは Lindera + IPADIC だった。辞書を 5 つ比べて決めた（2026-11。辞書だけで読んで、正しく読めた文の数。難しい 60 文は `experiments/data/furigana_cases.json`、ふだんの文は用語のテストの 63 文、短い話し言葉は助詞を省いた言い方 40 個）:

  | 辞書 | 難しい 60 文 | ふだんの 63 文 | 短い話し言葉 40 個 | 大きさ |
  |---|---|---|---|---|
  | IPADIC（Lindera に同梱） | 42 | 62 | 33 | 45 MB |
  | IPADIC NEologd | 44 | — | — | 701 MB |
  | Sudachi（sudachi.rs、small。core と full、A・B・C 単位も同じ結果） | 49 | 61 | 34 | 115 MB |
  | 現代話し言葉 UniDic 2025.12（表をそのまま。MeCab と同じ結果） | 53 | 63 | 38 | 1,053 MB |
  | 同じ辞書を vibrato の小さい形にしたもの（**これを使う**） | 51 | 63 | 38 | 74 MB（圧縮して 12 MB） |

  - 書き言葉の辞書（Sudachi、書き言葉の UniDic）は、助詞を省く話し言葉を名詞の連続として読む（「ヘイズ強い」の「強い」を名詞の「しい」、「弾速い」を「弾速」「い」、「上行こう」を「上行」「こう」）。語のつながりやすさが、新聞や Web の文で調整されているため。IPADIC は語彙が少ないぶん引っ張られにくいが、数と人数（二人、一人、一回）と「金（かね）」を読み違える。話し言葉の UniDic は、話し言葉のコーパスで調整されていて、どちらも読める
  - 話し言葉の UniDic の配布物は MeCab 用で、語のつながりやすさの表（matrix）が 1 GB ある。vibrato は、この表を、もとになった規則（`feature.def`）と重み（`model.def`）の形で持てる（`vibrato::mecab::generate_bigram_info`。値をその場で計算するので 1 文 0.03 → 0.12 ミリ秒に遅くなるが、字幕には響かない）。素性も品詞と読みだけにして、74 MB、圧縮して 12 MB。計算し直した値がわずかに違うので、難しい文で 2 文だけ落ちる（「弾」「他」「角」を読み違え、「大分」が直る）。今の辞書（45 MB）より小さいので、ダウンロードにせず、アプリに入れる（`crates/core/dictionary/unidic-csj.dic.gz`。初めて使うときに 0.7 秒かけて広げる）
  - 辞書は `cargo run --release -p overlays-core --example build_dictionary -- ソースのフォルダ` で組み立てて、リポジトリに入れる（ソースは 3 GB あるので、ビルドのたびには作らない。配布元が新しい版を出したら作り直す）。ライセンスは修正 BSD を選ぶ（`notices/unidic.txt`）
  - Sudachi（sudachi.rs）への入れ替えも最後まで作って測ったが、上の読み違いが出るのでやめた。辞書を初回にダウンロードする形も、その中で作った（`download.rs`。今は PC の中の文字起こしだけが使う）
  - 読みの数字は変（「10 秒」を「いちぜろびょう」）だが、数字にはふりがなを付けないので出ない
  - 用語の一致（9.6）は、辞書の区切りを使う。新しい辞書は、知らないカタカナの語を知っている語に割ることがある（「レムソン」を「レム」「ソン」）ので、カタカナが続く途中では用語にしない決まりを足した（`terms::whole`）。用語のテストの 63 文で、PC の中の一致が正解と同じになる文は 25 → 27（`annotate::tests::local_terms_on_the_cases`。「アポロチョコ」「アイビーリーグ」の誤った一致が消え、悪くなった文はない）
  - 判定モデルに選ばせる形（下）の候補の出し方も替えた。vibrato は上位の分け方を返さないので、同じ文字で読みが 2 つ以上ある語の表（`dictionary/homographs.tsv.gz`、約 1.7 万語）を辞書から作っておき、辞書の選んだ語ごとに、表にある別の読みを候補にする（`Furigana::alternatives`）。表からは、複合語の中でだけ出る濁った読み（「辛い」の「がらい」）、固有名詞の読み（「金」の「きむ」）、めったに使わない読み（いちばんよく使う読みより語のコストが 5000 より大きいもの。「何」の「なぬ」、「大会」の「だいえ」）を外す。数と、その直後の数え方は聞かない（辞書は「一発」「三日」「四人」「二個」を組で正しく読むが、1 語ずつ選ばせると「いっはっ」「さんひ」「よんにん」「にいこ」に崩れた）。結果（Perplexity Decider、各 3 回）: 難しい 60 文は、辞書だけで 180 回中 153 回が正しく、選ばせると 172 回（直す 21、壊す 2。壊したのは「何か」を「なんか」と読んだ 1 文で、話し言葉としては正しい。残る間違いは「一日中」と「弾（たま）」）。ふだんの 63 文は、辞書だけで 189 回すべて正しく、選ばせても変わらない（聞いたのは 57 回）。前の辞書では、選ばせて 165 回だった
- **Chrome の中の Gemini Nano に、同じ候補から選ばせる形も測った（2026-11。まだ入れていない）:** 候補はアプリが判定モデルに渡すものと同じ（`examples/readings.rs` で書き出し、`experiments/chrome_eval.mjs choose` が Prompt API に聞く。答えは候補の番号に決める。日本語の文字を答えの決まりに入れると、Prompt API がエラーを返した）。難しい 60 文（180 回。辞書だけで 153）は 157 が正しい（直す 12、壊す 8。「金（かね→きん）」「上から（うえ→じょう）」「上方修正（→かみがた）」を壊す）。Perplexity Decider は 172（直す 21、壊す 2）。ふだんの 63 文（189 回）は、聞いた 60 回で 1 つも壊さない。1 問 0.27 秒。モデルは約 4 GB で、Chrome が初回に取る。前に測った「読みを自由に書かせる形」（直す 6、壊す 26）よりずっと良いが、難しい文での得は小さい（+4）
- **辞書が読めない語だけを Gemini Nano に聞く形は、聞く場面がない（2026-11-22。入れない）:** 「ルビ振り自動化ツール by tAIo」（furigana.pages.dev）は、kuromoji（IPADIC）の読みが空の漢字の語だけを、1 語ずつ Prompt API に読ませる。辞書の読みには触らせないので、Nano が正しい読みを壊すこと（上）は起きない。今の辞書（話し言葉の UniDic）で数えると、難しい 60 文・ふだんの 63 文・文字起こしの 42 文の 165 文に、読みのない漢字の語は 1 つもなかった。読めなさそうな語を 200 個ほど足して試しても（人名・地名・難読語・配信やゲームの言葉。小鳥遊、勘解由小路、躑躅、鯖落ち、被ダメ）、読みがないのは珍しい字の 3 個（﨑山、𠮷田、鈺）だけ。今の辞書の間違いは、読めないことではなく、別の読みを付けること（「ガチ勢」の「ぜい」、「脳筋」の「すじ」、「確殺」の「かた」、「四月一日」の「よがつついたち」）で、これは語だけを渡しても直らない。文と一緒に直させる形（上）が要る
- **0.6.0-rc.7 から: 辞書の読みを LLM に直させる。** 文を辞書（Lindera）で語に分けて読みを付け、漢字を含む語と辞書の読みを、文と直前の発話と一緒に LLM に渡して、文に合わない読みだけを直させる（`furigana::ask`）。答えのうち、ひらがなでない読みと、語のかなに合わない読み（「避け」に「さける」）は使わず、その語は辞書の読みのまま。下の「文全体を LLM に読ませる」形（0.6.0-rc.6 まで）と同じ 60 文で比べると、正しく読めた回数・使えない答え・応答の中央値・180 回の料金は、Terra が 178・2・4.3 秒・$0.21 から 180・0・1.9 秒・$0.086、Luna が 167・11・4.9 秒・$0.030 から 172・0・3.2 秒・$0.012（OpenRouter を通した値。OpenAI に直接聞くと Luna は 1〜2.5 秒）。文全体を読ませる形は、答えが文と合わないとその文のふりがながすべて消えたが、直させる形は辞書の読みが残る。モデルは GPT-6.1 Terra（`RubySource::Llm`。`models.readings`）か GPT-6 Luna（`RubySource::Luna`。Terra の約 7 分の 1 の料金）。辞書の漢字名の読み（8.2）は今までどおり Terra に読ませる
- 原文の読みは文ごとに LLM（辞書の名前の読みと同じ `models.readings`、推論なし）に聞く（`furigana.rs`、9.2）。文脈で読みが決まる語（一人・上方修正・金・一日中）や造語も正しく読む。形態素解析（Lindera + IPADIC）は造語や文脈に弱く（「上方(かみがた)修正」「金(かね)」）、併用すると実装が増えるだけなので使わない。読みが取れなかった文はふりがななしで出す（ふりがなは補助なので困らない）
- 直前の発話を文脈に付ける。比較（`experiments/furigana_context.py`、文脈で読みが変わりうる短い発話と対照の 10 件 × 5 回。文脈はアプリと同じく 3 発話で、1 つは関係のない雑談）: 文だけでも金(かね)・一日(ついたち)・辛(つら)い・角(かど)・一枚上手(うわて)は正しく、誤ったのは「人気ないね」の人気(にんき)だけだったが、文脈（「このレーン誰もいない」）を付けると 5/5 で ひとけ になった（全体で 45/50 → 50/50）。文脈を付けても区切りが崩れる答えはなかった
- **辞書の読みを直させるモデルの比較（2026-11 に測った。小さいモデルは入れない）:** 読み分けの要る語を含む 60 文（`experiments/data/furigana_cases.json`。辞書の弱いところを狙った文で、辞書だけだと 42 文が正しい）の、辞書（Lindera）の語と読みを渡して、文に合わない読みだけを直させた（各 3 回で 180 回。辞書が正しいのは 126 回）。Chrome の中の Gemini Nano（Prompt API。`experiments/chrome_eval.mjs furigana`）は、間違いの 54 回のうち 6 回を直し、正しい 126 回のうち 26 回を壊した（送り仮名まで含めた読みを返す。「避け」に「さける」）。正しく読めたのは 106 回で、辞書だけより悪い。応答の中央値は 0.57 秒。同じ問いを OpenRouter のモデルに送ると（`experiments/furigana_fix.py`。正しく読めた回数・直した・壊した・応答の中央値・180 回の料金）: GPT-6.1 Terra 180・54・0・1.9 秒・$0.086、GPT-6 Luna 172・46・0・3.2 秒・$0.012、Gemma 4 26B 154・34・6・0.6 秒・$0.003、Gemini 2.5 Flash Lite 143・29・12・0.8 秒・$0.005、Gemma 3 12B 53・4・77、Gemma 3 4B 88・0・38。Qwen3.5-Flash は答えの形が崩れて測れなかった。壊さないのは Terra と Luna だけで、Luna は Terra の約 7 分の 1 の料金だが遅い。この結果から、Terra と Luna を選択肢にした（上）
- **今の辞書（話し言葉の UniDic）で、3 つの作り方を測り直した（2026-11-12。`examples/furigana_eval.rs`。難しい 60 文を 3 回ずつで 180 回、辞書だけで 153）:** Perplexity Decider に選ばせる形は 171（直す 21、壊す 3、聞けなかった 2）・応答の中央値 0.47 秒・$0.0005。GPT-6.1 Terra に直させる形は 180（直す 27、壊す 0）・1.5 秒・$0.071。GPT-6 Luna に直させる形は 179（直す 26、壊す 0）・1.2 秒・$0.0071。下の記録（前の辞書、OpenRouter を通した Luna は 172・3.2 秒）より、Luna がよく直し、速い。操作パネルの選択肢の説明は、この値を出す
- **ふりがなを同じ日に測り直し、結果をファイルに残した（2026-11-24。LP の `/models` の表はこの結果）:** `furigana_eval` は数字を画面に出すだけだったので、`experiments/results/furigana_eval.json` に書くようにした（`summary.right` が正しく読めた回数。聞き方に `dictionary`（辞書の読みのまま）を足した）。60 文 × 3 回 = 180 回のうち正しく読めた回数（直した・壊した）・応答の中央値・料金: 辞書だけは 153、Perplexity Decider V1.2 に候補から選ばせる形（OpenRouter）は 171（21・3）・0.47 秒・$0.0005、GPT-6 Luna に直させる形は 180（27・0）・1.11 秒・$0.0071、GPT-6.1 Terra は 180（27・0）・1.98 秒・$0.0709。Luna は前の 179 から 1 つ増えたが、聞けなかった 1 回が、辞書の読みで合っていた文だった。Perplexity に直接頼む形は、このツールには口がないので測っていない（同じモデル）
- **辞書の候補から判定モデルに選ばせる形（2026-11 に測り、0.6.0-rc.8 でベータのふりがなにした。`RubySource::Decider`、`furigana::choose`）:** ここからは、前の辞書（Lindera + IPADIC）で測ったときの記録。今の辞書での候補の出し方と結果は、上の「読みの辞書」に書いた。 まず文全体の読みを選ばせる形で測った。 Lindera の上位 20 個の分け方（`segment_nbest`）から文全体の読みを集めると、1 文あたり平均 5.6 通りで、同じ 60 文のうち 58 文、辞書が間違える 18 文のうち 16 文で、正しい読みが候補に入っている（そのときの測定の例は、辞書を替えたときに消した。入らないのは「一日（ついたち）」と「四人（よにん）」）。この候補を、用語の判定と同じ口（OpenRouter の `/systemone`）で判定モデルに選ばせた（`experiments/furigana_choose.py`。各 3 回で 180 回。正しく読めた・直した・壊した・応答の中央値・180 回の料金）: Perplexity Decider V1.2 162・42・6・0.47 秒・$0.0007、Nace Drex Max 158・35・3・0.63 秒・$0.002、Microsoft Decision 1 140・26・12・0.44 秒・$0.001。辞書だけの 126 より良く、Luna に直させる形（172・46・0・3.2 秒・$0.012）より少し落ちるが、速さは約 7 倍、料金は約 17 分の 1。Perplexity Decider が壊した 6 回は 2 文で、「弾（たま→だん）」と「空いてる（あいてる→すいてる。どちらとも読める）」。候補の中からしか選べないので、語の範囲を壊す答えは出ない。ベータの中継（用語の判定と同じ口、同じモデル）にそのまま載る（Worker は変えていない）。**入れた形**は、文全体ではなく、読みが分かれるところごとに聞く（`reading::Furigana::alternatives`。上位 20 個の分け方のうち、いちばん良い分け方と読みが違う範囲を集め、重なる範囲は 1 つにまとめる）。候補は「同じ語の別の読み（辛い）」と「語をまとめた分け方（一＋人 → 一人）」だけで、辞書の語をさらに割った分け方は出さない（出すと「火力」を「ひりょく」、「大会」を「だいかい」と選ぶことがあった。ふだんの配信の文 63 個で、直す 1・壊す 2 が、直す 1・壊す 0 になった）。選択肢には続くかなを 4 文字まで付ける（語だけを見せると、「来てね」の「来」を「こ」と選んだ）。答えの確からしさで絞る形は、壊す数より直す数のほうが大きく減ったので入れていない（しきい値 0.8 で、60 文のうち直す 16 → 12、壊す 2 → 1）。入れた形の結果（各 3 回）: 難しい 60 文は、辞書の間違い 54 回のうち 48 回を直し、合っていた 126 回のうち 9 回を壊した（3 文。「弾（たま→だん）」「大分（だいぶ→だいぶん）」「何か（なにか→なんか）」。後の 2 つは、そうも読む）。正しく読めたのは 165 回（辞書だけは 126、Luna に直させる形は 172）。ふだんの文 63 個（`experiments/data/terms_cases.json`。GPT-6.1 Terra に直させた読みを基準にした）は、189 回のうち直す 3、壊す 0（聞いたのは 54 回。読みが分かれるところのない文は聞かない）。応答の中央値は 0.47 秒、料金は 180 文で $0.0006（`crates/core/examples/furigana_eval.rs`）。確定の文には、まず辞書の読みを付けて出し、答えが届いたら替える（聞けなかった文は辞書の読みのまま。LLM に直させる形も同じ）

## 7. 字幕パイプライン

### 7.1 Segment（1 発話 = 1 Segment）

```ts
type Stage = "partial" | "final" | "enriched" | "discarded";

interface Segment {
  id: string;
  startedAt: number;          // epoch ms。表示順のキー
  stage: Stage;
  lang: LangCode;             // 話された言語（= mic.language）
  text: string;               // 最新の認識テキスト（partial → final で上書き）
  enriched?: Enriched;        // stage === "enriched" のとき
  settledAt?: number;         // 表示時間の起点: enriched になった時刻、または enrich が失敗した時刻
}
```

### 7.2 状態遷移

```
mic ─┬─▶ ローカル VAD（earshot）── 発話の開始 → Segment を開く
     │                         └─ 無音 ≥ minSilenceMs、または長さ ≥ maxSegmentSeconds → Segment を閉じる
     │
     └─▶ GPT-Live-Transcribe（WS。セッションを張りっぱなしにする。Segment を閉じたら commit）
           │ delta（item_id 付き）→ その item の Segment に upsert(stage=partial, text += delta)
           ▼
  Segment が閉じたら、リングバッファから区間 [start-300ms, end+300ms] を切り出す
         ▼
  GPT-Transcribe（バッチ）+ keywords  → upsert(stage=final, text)
         │   失敗したとき: realtime で溜めたテキストを final にする
         ▼
  GPT-6.1 Terra（構造化出力。9 章）
         ├─ kind=speech → upsert(stage=enriched, enriched, settledAt)
         ├─ kind=noise  → upsert(stage=discarded)
         └─ 失敗・タイムアウト → final のまま settledAt を付ける（翻訳なしで表示して消える）
```

- **区切りはローカルの VAD で決める**（3.1 の「発話の区切り方」を参照）。
- **delta と Segment の対応**: 字幕の流れは音声認識に「開いた（Segment の ID）」「音声」「閉じた」を順に送るだけ。捨てる短い発話も閉じる。item は commit した順に並ぶので、初めて見る `item_id` は「commit したが確認がまだの Segment のうち最も古いもの」、なければ「今話している Segment」のものとする（3.1）。
- Segment ごとに独立した非同期タスクで処理する。enrich の完了順が前後しても、表示順は `startedAt` で固定する。
- enrich には直前 2〜3 発話の final テキストを文脈として渡す（代名詞や話の流れのため）。
- Realtime セッションが切れたら、新しいセッションを張り直す。切れている間の音声は捨て、今の Segment の続きから送る（final はバッチで取れる）。

### 7.3 遅延の目安

| 段階 | 目安 |
|---|---|
| partial | 話し始めから約 1 秒（`delay: low`） |
| final | 発話終了から 1〜2 秒 |
| enriched | さらに 2〜4 秒 |

字幕と画面のずれを減らしたいときは、OBS 側で映像に遅延をかける。

## 8. 用語辞書（glossary）

### 8.1 データソース（deadlock-api、確認済み）

| 対象 | エンドポイント | 備考 |
|---|---|---|
| ヒーロー | `GET /v1/assets/heroes?language=…` | `player_selectable && !disabled` で絞る。**`only_active` / `in_development` では絞らない**（最近リリースされたバイオレットは `in_development: true` のまま）。`images.icon_image_small(_webp)` |
| アイテム | `GET /v1/assets/items?language=…` | `type=upgrade && shopable` が 173 個。すべてに `shop_image(_webp)` がある |
| スキル | 同じエンドポイントの `type=ability` | ヒーローの `items`（signature スロット）から、実際に使われるものだけを抜き出す |
| 基本用語 | `items` と `GET /v1/assets/npc-units?language=…` | パリィ、魂の壺、パトロンは `items` に、建物（ガーディアン・ベース・ガーディアン・ウォーカー）は `npc-units` にある。API に「基本用語」の印がないので、`class_name` を名指しする（`glossary.rs` の `TERMS`）。名前は言語ごとに API から取る。近接・ダッシュ・ジャンプ・スライディング・乗り越えも `items` にあるが、ふつうの言葉なので載せない |
| ランク | `GET /v1/assets/ranks?language=…` | 名前・色・バッジ画像 |
| バージョン | `GET /v1/assets/client-versions` | 更新の検知 |

- `id` は全言語で共通なので、言語の対応づけに使う。
- レート制限は 1 IP あたり 200 req/分。CORS は `*`。

### 8.2 生成と更新（`crates/core/src/assets/`）

アプリの起動時に `client-versions` の最新を確認し、その版のキャッシュがなければ作る。トレイに常駐すると起動し直さないので、字幕を始めるときにも裏で確かめる（`assets::watch_versions`）。字幕の開始は待たせず、新しい版があれば今の処理で作り直して差し替え、`glossary.updated` を流す。用語の表も辞書の変更に合わせて作り直す。確認に失敗したら今の辞書で続ける。

1. **`mic.language`・`en`・`translateTo` の言語だけ**を取得し、`id` で結合する（アイテム一覧は 1 言語で約 7MB あるので、29 言語をまとめて取らない）。どのエンティティを載せるかは英語版で決める（英語名がないものは載せない）。
2. アイコンを `{データディレクトリ}/assets/{形式}/{clientVersion}/icons/{kind}/{id}.webp` にダウンロードし、`/assets/{clientVersion}/icons/...` で配信する（配信中に外部へ依存しない。URL に版を含むので `immutable` で長くキャッシュできる）。ファイルは一時ファイルに書いてから置き換える。取れなかったアイコンはそのエンティティから外して表示せず、辞書も保存しない（次の起動で作り直し、欠けた分だけ取り直す）。
3. **辞書の漢字名の読みは LLM（`models.readings`、既定 `gpt-6.1-terra`、推論なし）に読ませ、名前ごとにキャッシュする**（`assets/readings.rs`）
   - 辞書は読みなしで保存し、読み込むたびにキャッシュ（`{データディレクトリ}/assets/readings-llm.ja.json`）の LLM の読みを重ねて配信する。キャッシュにない名前は配信した後に 40 件ずつ問い合わせ、届いたら配信し直す
   - 辞書の保存と切り離しているので、キーが無効・未設定でも辞書は保存され（読みなしで動く）、キーを後から設定すれば次の起動で効く。問い合わせが失敗したら次の起動で問い直す
   - 答えは、つなげると名前になること・読みがひらがなであること（カタカナはひらがなにする）・漢字には必ず読みがあることを確かめ、読みを漢字の部分ごとに割り当てる（かなの部分を読みの中で探して区切る。「取り扱い」→ 取(と)り扱(あつか)い、「魔呪の罠」→ 魔呪(まじゅ)の罠(わな)。字幕の文のふりがなにも同じ確かめ方を使う）。通らなかった名前はキャッシュせず、次の起動で問い直す（答えは揺れるので、たいてい次は通る）
   - キャッシュが壊れていたら `.broken` に退けて空から始める。読めない（権限など）ときは LLM の読みを使わない（黙って上書きしない）
   - client 6839: 漢字を含む名前 35 件すべてに正しい読みが付いた（人狼・屍鬼累々・魔瓶・聖別手榴弾・五芒星・魔呪・一意専心・餌付け・袋叩き など）。初回の問い合わせは約 19 秒、2 回目以降はキャッシュから
   - 比較（35 件、判断が難しい 10 件で採点）: GPT-6.1 Terra（推論なし）と Claude Sonnet 5.5（推論あり low）が 0 件、Sonnet 5.5（推論なし）1 件、Mistral Large 4 2 件（一意→いつい、餌付け→えさつけ）、Haiku 5.5 2〜3 件。形態素解析（IPADIC）は造語 7 件を誤る（知らない複合語を 1 文字ずつ訓読みする。「人(ひと)狼(おおかみ)」）
   - キーがなければ LLM の読みはない。用語の判定は、読みの辞書（6.4）が名前を読んだ結果を使う（9.6）。手で保守する読みは持たない
   - 推論の深さは `models.reasoning_effort`（既定 `none`。推論しないモデルにするときは未設定にしてパラメータを送らない）

- キャッシュに必要な言語が揃っていれば作り直さない（2 回目以降の起動は 1 秒未満）。初回の生成は 3 言語で約 8 秒。`languages` には実際に名前が取れた言語だけを載せる。
- `{形式}`（`CACHE_FORMAT`）は Glossary の形やアイコンの置き方を変えたら上げ、古いキャッシュを読まないようにする。
- 同じスキルを複数のヒーローが持つ場合は、最初のヒーローのものとして 1 件だけ載せる。
- 通信できないときは、手元にある最新の版を使う（言語が足りなくても使う）。
- データディレクトリは Tauri の `app_data_dir`（ヘッドレスでは `dirs::data_dir()/jp.deadlock.jimaku`。同じ場所）。
- 辞書ができたら `glossary.updated` を流し、オーバーレイは `/api/rpc/glossary` を取り直す（まだないときは null）。`glossary.updated` は接続直後と取りこぼし後にも送る（10 章）。
- 実測（client 6839）: ヒーロー 44、アイテム 173、スキル 176。

### 8.3 形式（`types.rs` の `Glossary`）

```jsonc
{
  "clientVersion": 6839,
  "languages": ["en", "ja", "ru"],
  "entities": {
    "hero:13": {
      "kind": "hero",
      "className": "hero_haze",
      "names": { "en": "Haze", "ja": "ヘイズ", "ru": "Пелена" },
      "icon": "/assets/6839/icons/hero/13.webp"
    },
    "item:1548066885": {
      "kind": "item",
      "className": "upgrade_clip_size",
      "names": { "en": "Extended Magazine", "ja": "基礎拡張マガジン", "ru": "Увеличенный магазин" },
      "ruby": [{ "text": "基礎拡張", "ruby": "きそかくちょう" }, { "text": "マガジン" }],
      "icon": "/assets/6839/icons/item/1548066885.webp",
      "slot": "weapon"
    },
    "ability:731943444": {
      "kind": "ability",
      "className": "ability_bullet_flurry",
      "names": { "en": "Bullet Dance", "ja": "バレットダンス", "ru": "Танец пуль" },
      "icon": "/assets/6839/icons/ability/731943444.webp",
      "hero": "hero:13"
    }
  }
}
```

- エンティティの参照は `"{kind}:{id}"`（`hero:13`, `item:…`, `ability:…`, `term:…`）で統一する。
- `kind: "term"` は基本用語（0.9.6）。辞書にないと、「ウォーカー」が名前の一部の重なる「ベールウォーカー」に、「パリィ」が翻訳で Paris になった。文字起こしに教え、候補では完全に一致する用語として先に当たり、翻訳では正式名になる。アイコンがなく、「ジャンプ」「ダッシュ」のような普通の言葉も多いので、字幕では色を付けない（`EntityRef.svelte`）。別名はアイテムと同じく LLM に作らせる。
- 基本用語に載せないもの: 「ソウル」（名前だけの項目が API にない。「+N ソウル」の表示の一部としてしかない）、中立の敵と銃の名前（配信で口にしない）、ジップライン・ヘビーメレー・ファームなどの API にない言葉は、手で登録する（8.6）。wiki は使わない（deadlock.wiki の Universal_Tech には技の一覧があり MediaWiki API で取れるが、CC BY-NC-SA 4.0 で非営利に限られる）。
- `ruby` は日本語の名前の読み（`names.ja` 用）。漢字を含む名前だけに付ける。
- `slot`（`weapon` / `vitality` / `spirit`）はアイテムの色分けに使う。
- 訳文では、発話された略称ではなく公式名を出す（`拡マガ` → `Extended Magazine`）。辞書にない言語の名前は英語名で出す。

### 8.4 音声認識への用語ヒント

`keywords` には、`mic.language` での公式名を入れる（上限 500 件。送りすぎない。人 → ヒーロー → 基本用語 → アイテム → スキルの順に残す。Grok の文字起こしは先頭の 100 件だけを受け取るので、数の少ない基本用語をアイテムより先にする）。略称や言い間違いは、音声認識ではなく用語の判定（9 章）の側で公式名に結びつける。

### 8.5 スキルの番号（`abilitySlot`）

辞書のスキルに、持ち主の何番目のスキルか（`abilitySlot`。API の `signature1`〜`signature4`。4 がウルト）を入れる。用語の判定（9 章）で LLM に渡し、「ヘイズのウルト」「グレイブスの3番」「ドアマンのカート」のように、番号や名前の一部で呼んだスキルを決めさせる。

- 原文では話した言葉のまま（ウルト）にスキルのアイコンと色を付ける。翻訳では公式名になる（Haze's [アイコン] Bullet Dance）。略称も同じ（11 章）
- 以前は手で集めた別名と、書き方の揺れを揃える処理、「ウルト」「N番スキル」「ヒーロー名の後ろのスキル名の一部」を探す処理で照合していた。LLM に任せたら（9.1）どれも要らなくなったので消した。LLM を使わない判定（9.6）も別名を持たず、公式名だけを見る

### 8.6 手で登録する用語（`vocabulary.rs`、0.13.0）

deadlock-api に項目のないゲームの言葉を、手で辞書に入れる。聞き取りたいのは、カタカナと英語の言葉そのもの（ADS が翻訳で「広告」に、ディナイが「拒否する」にならないように）。

- **標準の言葉は、コードに書く**（`STANDARD`。id、英語、日本語）。ADS、ファーム、ディナイ、ガンク、ローム、ジップライン、トルーパー、ミッドボス、リジュビネーター。パッチで変わらない、ジャンルの言い方だけにする（ヒーローやアイテムと違って、一度書けば直さずに済む）。ふつうの言葉と重なるもの（プッシュ、ウェーブ、ビルド）は、関係ない文で当たるので載せない。ピール、カイト、ラストヒット、ヘビーメレー、ライトメレー、「リジュビ」は、Deadlock では言わないので載せない。「ウルト」は、持ち主のスキルにする仕組みが別にある（8.5）
- **入れるのは、入れないと外れる言葉だけ**（2026-12-01 の実測。`experiments/data/standard_terms_script.json` の 42 文を ElevenLabs の 3 つの声で読ませた 126 本。結果は `experiments/results/standard_terms_stt.json`、`split_eval.standard_terms_{with,without}.json`、`standard_terms_chrome.json`）。辞書に入れた場合と入れない場合で、聞き取り（GPT-Transcribe、Grok、Qwen-Audio、MAI-Transcribe-2）と英語への翻訳（サーバーと同じ Perplexity Decider + Gemma 4 26B、Chrome Translator）を比べた。
  - **聞き取りは、ほとんど変わらない。** 教えて良くなったのはパリィだけ（GPT 0/6 → 4/6、Grok 0/6 → 3/6。Qwen と MAI は教えても「パリ」）。ADS、ガンク、ディナイ、リジュビネーターは、教えなくても 4 つとも全部書けた。合成音声ははっきり話すので、本物の声より甘い
  - **効くのは翻訳。Chrome Translator は、入れないと外す:** ディナイ（gone out、deina）、ガンク（消える）、ローム（go to Rome）、ファーム（on the farm）、魂の壺（the pot of the soul）、ベース・ガーディアン（Bass Guardians）、裏取り（backing up）、ハイグラ（high gras）、腰撃ち（hit the hips）
  - **Gemma は、ゲームの言葉をほとんど自分で訳せる。** 入れないと外したのは、ウォーカー（別名の重なるアイテムの Veil Walker になる）、ガーディアン（Guardian Ward になる）、ジップライン・魂の壺・ベース・ガーディアン（日本語のまま残ることがある）、ハイグラ（High Gear）
  - **入れても変わらなかったもの:** ジャングル、ヘッドショット、リロード、リコイル、ベイト、ラストヒット、射線。載せない（ジャングルは外した）。ADS、トルーパー、ミッドボス、リジュビネーターも合成音声では差が出なかったが、Deadlock の言葉で、本物の声での聞き取りを確かめられていないので残す
  - **入れると少し崩れるもの:** 動詞として使う言葉は、Gemma の訳で語尾が付く（`⟦Deny⟧ed`、`⟦Farm⟧ing`）。Chrome で外れるほうが重いので残す
  - 「決め撃ち」は、4 つとも「決め打ち」と書く（教えても同じ）ので、入れても当たらない。載せない
  - **裏取り、ハイグラ、腰撃ちは、測ると外れるが載せない。** いったん足して、作り手の判断で外した（2026-12-03）。「裏取り」は「情報の裏を取る」の意味でも当たる。要る人は「用語」タブで足せる
- **別名は持たせない。** 言い換え（「森」を Jungle に、「エイム」を ADS に）を当てると、関係ない文で引っかかる。略した言い方は、同じ英語に当たる別の 1 行として書く。LLM にも別名を作らせない（別名のキャッシュは、API から取った辞書を元に作るので、手で入れた言葉は対象にならない）
- **使う人も足せる**（設定の `words`。100 個まで）。もう入っている書き方（ヒーロー、アイテム、スキル、人の名前、標準の用語、自分で足した言葉）は、足すときに断る（操作パネルの `glossary.taken`。同じ書き方が 2 つあると、字幕でどちらを指すかが決まらず、自分の言葉が選ばれると色とアイコンが消える）。切ってある標準の用語は辞書にないので、足せる。話す言語での書き方と、英語。英語を空にすると、そのまま出す。ほかの翻訳先には、英語の書き方を使う（言語ごとに入れさせると、入力が重い）。1 字の言葉は入れられない（字幕の中で探すのは 2 字から。9 章）
- **標準の用語は、1 つずつ切れる**（設定の `wordsOff`。`term:{id}` の一覧）。API から取った基本用語（パリィ、ウォーカーなど 6 個）も、同じ一覧に出して切れる
- **辞書に足すのは、人の辞書と同じ所**（`assets::load_into` の `publish`）。種類は基本用語（`kind: "term"`）なので、文字起こしへのヒント、候補の当て方（完全に一致したときだけ）、翻訳での書き方は、API の基本用語と同じに効く。字幕で色は付かない
- **id:** 標準の言葉は英字だけ、API の用語は数字だけ、自分の言葉は英字と数字の両方（重ならない）
- **設定ファイルに置く。** SQLite にはしない。量が小さく（全部をメモリに載せて使う）、検索も履歴も要らない。人の辞書と同じ保存と検査を使える
- **タブ「用語」**（`WordsTab.svelte`。「プロフィール」の下）: 上に自分の用語、下に標準の用語（スイッチ）。自分の用語は「プロフィール」と同じ一覧で、行には話す言語の書き方と、ほかの言語での書き方を並べ、選んだ言葉だけ入力欄を開く（0.14.1。それまでは、言葉と英語の 2 つの欄を 1 行に並べていた。翻訳先を英語のほかにすると、その言語の書き方を入れる所がなかった）。右に見本の字幕を止めておく。標準の一覧は `/api/rpc/standardWords`（切ってあるものも含む。辞書を作るたびに `Store` に置く）
- **言語ごとの名前の欄（`control/parts/NameFields.svelte`、`lib/names.ts`。0.14.1）:** 「プロフィール」と「用語」は、同じ部品で名前を入れる。欄は、話す言語・英語・翻訳先の順（`nameLanguages`）。英語は、翻訳先でなくても出す（ほかの言語で、入れていないときの名前になる）。入れていない言語の欄には、字幕に出る名前を薄く出す（`fallbackName`。英語、日本語、ほかの順で、core の `vocabulary::filled` と同じ）。全部の言語を埋めなくてよい、と分かるようにする。見本の字幕（`SampleCaptions.svelte`、`nameSample`）は、翻訳先を全部出す（名前のあとに続ける言葉は、言語ごとに持つ。持っていない言語は「!」だけ）
- **訳文に名前を出す仕組みは、言語を選ばない:** 翻訳には用語を英語の名前で印を付けて渡し（`mt::tagged`）、返ってきた訳文の中の印を用語の参照に戻す。画面は、参照からその言語の名前を引く（`entityName`）。英語の名前は印に使うだけなので、ロシア語や中国語の名前を入れれば、その言語の訳文に出る。足りない言語は `filled` が埋める
- **確かめていないこと:** 本物の声と翻訳で、それぞれの言葉がどう出るか（辞書に入ること、切ると外れること、足すと入ることは確かめた）

### 8.7 用語の共有（`shared_words.rs`、`server/src/v2.ts` の `/words`、0.13.0）

標準の用語は手書きの一覧なので、次に何を入れるか・外すかの材料がほしい。使う人が選んだときだけ、足した用語と切った用語を開発者のサーバーに送ってもらう。

- **はじめはオフ**（設定の `shareWords`。「用語」タブのいちばん下）。足す言葉には、身内の呼び名が混ざる。選んでいない人のアプリは、この口に何も頼まない
- **送るもの:** 自分で足した用語の書き方（言語ごと。アプリの中の id は送らない）と、切った標準の用語の参照（`term:farm`）。声や字幕、ベータのコードは送らない。切った言葉は「関係ない所で当たって邪魔」という合図で、足した言葉と同じくらい役に立つ
- **誰のものかは持たない。** アプリが作るでたらめな番号（16 バイト。データの場所の `shared-words`）だけを付ける。コードとも IP アドレスとも結びつけない。番号は、同じ人の分を入れ替える・消すためと、「何人が足したか」を数えるためにある
- **口は 1 つ**（`PUT /v2/words`。`{ install, words: [{ names }], off }`）。送ったもので、その番号の分を丸ごと入れ替える。どちらも空なら消す。コードは要らない（自分のキーで使う人も送れる）ので、同じ所からの数を限る（1 分に 10 回。`WORDS_RATE`）。番号は誰でも作れるので、新しい番号を受ける数も限る（1 日に 300。`beta_grants` の "words" の行で数える。届いたら、新しい人だけをその日は断り、アプリは後で送り直す）。形（用語と切った用語は 100 個まで、書き方は 8 言語まで・2〜40 字）は、アプリの検査（`vocabulary.rs`）と同じ
- **アプリは、変えて 5 秒待ってから送る**（続けて足している間は送らない）。起動のたびに 1 回送る（前に送れなかった分も、これで合う）。送れなければ 10 分後に送り直す
- **やめたら消す。** オフにすると、空を送ってサーバーの分を消し、それから番号のファイルを消す。送れなければ番号を残して、あとで消しに行く
- **表は 1 つ**（`shared_words`。番号、種類、用語、最後に送られた日）。管理画面の「用語」タブに、足した人の多い順と、切った人の多い順で出す
- **自動では配らない。** 集まった言葉は開発者が見て、`STANDARD` に手で足す。そのまま全員に配ると、いたずらや、間違った書き方、身内の呼び名が混ざる
- **確かめていないこと:** 本番のサーバーで、回数の上限（`WORDS_RATE`）が効くこと（手元のテストでは、上限の答えを偽物で作っている）

## 9. enrich（`enrich.rs`, `furigana.rs`）

### 9.1 方針: 用語の判定と翻訳を LLM に任せ、答えは確かめてから使う

最初は「トークン分け・ふりがな・固有名詞・翻訳・雑音の判定」をすべて LLM（Mistral Small 4）に返させたが、問題が出たので役割を分けた。その後、モデルを GPT-6.1 Terra にして、用語の判定を LLM に戻した（16 章）。

| 問題 | 対応 |
|---|---|
| ふりがながずれる（`僕(ぼ)`、`最(さい)近(き)`）、送り仮名ごと付ける（`強い(つよい)`）（Small 4） | 読みは**語ごとの区切りと読み**だけを返させ、つなげると原文になること・読みがひらがなであることを確かめ、送り仮名を外す割り当てはコードでする（GPT-6.1 Terra。形態素解析より造語・文脈に強い）。初めは形態素解析（Lindera + IPADIC）にしたが、文脈で決まる読み（上方修正・金・一人）を誤るのでやめた |
| 名前の途中で区切る（`ヘ⟨イズ⟩`）、同じ名前を付けたり付けなかったりする（Small 4） | 一度は辞書の名前と別名の最長一致にした。しかし略称・言い間違い（リコセ）・番号で呼んだスキル（グレイブスの3番）は別名を手で足し続けても拾いきれず、「ページ」を Paige にするような誤りも出た。GPT-6.1 Terra に辞書の公式名だけを渡して判定させたら、37 文 × 3 回で正しく、答えのぶれも区切りの崩れもなかった（`experiments/results/entity_llm.json`）ので、LLM に戻した |
| 普通の文を「雑音」と判定して消す（Small 4） | 判定しない。咳やフィラーだけの音声はバッチの文字起こしが空になり、そこで捨てる |
| 訳文で記号を使わず名前をそのまま書く（`Haze's`）（Small 4） | 訳文の用語は `⟦hero:13⟧` のように参照で書かせ、各言語の公式名は描画時に辞書から出す |

実験（`gpt-6.1-terra`、推論なし、client 6842）: 辞書の公式名だけ（別名なし）で、次をすべて正しく判定した。

- 略称・言い間違い・英語名のカタカナ読み: 拡マガ、エコシャ、カース、リコセ、リコシェット、ページ（Paige の聞き違い。「ページのウルト」）
- 番号や名前の一部で呼んだスキル: ヘイズのウルト、ヘイズの2、グレイブスの３番、ドアマンのカート、ドアマンカート（「の」なし）、前の発話がドアマンの「カートに気をつけて」
- 用語にしないもの: 1番強いキャラ、次のページを見て、コンビニでカート、チャージ、マーク、ソウル、ミッド、ガーディアン、ヒーロー名のない「ウルト溜まった」、スマホはポケットに、セブンイレブン、最初からラッシュしよう（「ポケットのウルト」「セブン止めないと」「ラッシュに飛び込まれた」はヒーローにする）
- 返答は 1.6〜3.8 秒（平均 2.3 秒）。用語の一覧で入力が約 9,700 トークン増えるが、system の先頭に固定で置くのでほぼキャッシュから読まれる（1 発話あたり約 0.0005 ドル増える）

### 9.2 処理の流れ

1. 日本語で漢字を含む文なら（ふりがなを出す設定のときだけ）、辞書の読みを LLM（`models.readings`。ふりがなが Luna なら GPT-6 Luna）に直させる（2 と同時に。6.4）。直前 3 発話を文脈に付ける。答えが使えない語は辞書の読みのまま。聞けなかったら（回線、タイムアウト）PC の中で付けた読みを使う
2. 字幕と直前 3 発話を LLM（`models.translate`）に渡し、字幕を「ふつうの文字」と「用語（辞書の参照）」の区切りに分けたものと、翻訳先ごとの訳文（用語は `⟦参照⟧`）を返させる
3. 区切りをつなげて字幕にならなければ、どこが用語か分からないので原文に用語を付けない。辞書にない参照はふつうの文字にする
4. 訳文の `⟦参照⟧` をエンティティに戻す。戻すのは 3 で原文の区切りに見つけた用語だけ（原文にない用語を訳文にだけ出さない）。ほかの参照は捨て、空いた空白を詰める（後ろの 's も）。同じ用語が続く区切り（「基礎」「拡張マガジン」）は 1 つにまとめる
5. 1 の読みを文字の位置で区切りに当てはめる。用語の中に収まる読みは用語のルビ（`Token` の `ruby`。「一番(いちばん)スキル」）、区切りをまたぐ読みは付けない

- system（役割・ルール・用語の一覧）は辞書の版と言語が変わったら作り直す（辞書が後から届いても、パッチで用語が増えても、言語を足しても効く）
- 翻訳先がなくても、辞書があれば用語のために 2 を聞く（訳文は聞かない）。辞書も翻訳先もなければ聞かない
- 2 に失敗したら、原文（とふりがな）だけで enriched にする
- デッドロックモードをオフにすると、用語は判定せず、1 と 2 のプロンプトからゲームの前提も外す（2 は翻訳だけを聞く。翻訳先がなければ聞かない）。文字起こしにも用語ヒントを渡さず、`PLAIN_PROMPT` を使う

### 9.3 LLM の入出力

- モデル: OpenAI `gpt-6.1-terra`（設定の `models.translate`、`reasoning_effort: none`）。速さより訳の質を優先した（確定字幕から翻訳まで 1.6〜3.8 秒）
  - Mistral Large 4 は推論を止められず（`reasoning_effort` は low / medium / high のみ）、1 発話に 21〜24 秒かかり、出力が途中で切れることもあったので使わない
  - Z.ai GLM 5.3 Flash（`zai-glm-5-3-flash`）も推論するモデルで、1 発話 5.5〜23 秒。訳の質は Small 4 とほぼ同じ。ふりがなを付けさせると普通の文は正しいが 20 秒かかり、造語の多い文では原文と無関係な文を作った
  - Small 4 は 1 発話 0.8〜1.8 秒、記号は 4/4 で保たれた
  - OpenAI `gpt-6-luna`（`reasoning_effort: none`）は 1.1〜3.4 秒。ロシア語訳に日本語の「実況」が残った
    - 2026-11 にアプリと同じ問い合わせで測り直した（`crates/core/examples/terms_eval.rs`、`experiments/results/terms_eval.json`。9.1 の 37 文 × 3 回、訳は英語とロシア語）。用語の判定は Terra の 106/111（外れた 3 回のうち 2 回は「ヘイズの2で寝かせてからウルト」のウルトも用語にしたもので、むしろ正しい。ほかに 1 回タイムアウト）に対して Luna は 97/111。Luna は「〇〇のウルト」のウルトを落とす（ページのウルト 3/3）、「のウルト」と助詞ごと区切る（4 回）、区切りが原文とつながらず用語がすべて落ちる（ヘイズの2… 2/3）、ふつうの言葉を用語にする（スマホはポケットに 1/3）。訳文に日本語が残ったのはどちらも 0 回。訳はどちらも自然で、Luna は「⟦Haze⟧'s ult」のようにスキルを参照にせず書くことがある。応答の中央値は Terra 1.9 秒、Luna 1.7 秒。料金は 1 発話あたり Terra 約 $0.0010、Luna 約 $0.00017（単価から。入力のほとんどがキャッシュから読まれる）
    - この結果から、翻訳と用語の選択肢に Luna を足した（安いが用語の判定は弱い、と添える）。おすすめは Terra のまま。ふりがなに Luna を使えるかは測っていない。0.6.0 で、この選択肢は消した（9.6）
    - Claude Haiku 5.5 も同じ問い合わせ（`Enricher::question` を Messages API の構造化出力で送り、`Enricher::read` で確かめる。推論は止め、effort `low`）で測った。用語は 85/111（ほかに 1 回タイムアウト）。ほかのスキルや別のアイテムの参照を選ぶ（カース、グレイブスの３番、ページのウルト）、区切りが原文とつながらず用語がすべて落ちる（ヘイズのウルト 3/3、カースは最終盤に 2/3）、ふつうの言葉を用語にする（スマホはポケットに 3/3、ヒーロー名のないウルト 2/3、ソウル、ラッシュ）。訳は原文にない言葉を足す（「no question」）、用語を落とす（「⟦Haze⟧'s hits so hard」）、ロシア語に英語を残す（「Guardian слишком…」）。応答の中央値は 1.3 秒でいちばん速く、料金は 1 発話あたり約 $0.00022（測った usage から）。推論を入れた場合は測っていない
    - Qwen3.8-Flash と Qwen3.8-Max も同じ問い合わせ（QwenCloud シンガポールの OpenAI 互換の口に Chat Completions の構造化出力で送る。思考は止め、辞書の一覧は明示のキャッシュに置く）で測った。用語は Flash 83/111、Max 81/111 で、どちらも Haiku 並み。外れ方は Max も Flash もほぼ同じで、「〇〇のウルト」のウルトを落とす（ポケット・バイオレットはどちらも 3/3、ヘイズ・ページは Max 3/3）、「カース」を用語にしない、「ガーディアン硬すぎる」の守護者をアイテムにする。Max は「拡マガ」を別のアイテムにする（3/3）。訳文に日本語が残ったのはどちらも 0 回だが、**Flash は 222 文のうち 36 文で参照を `⟦…⟧` で囲まずに `[hero:67]` と書き、字幕にそのまま出る**（Max は 0 回。`rawReferencesInTranslation`）。応答の中央値は Flash 1.3 秒、Max 2.3 秒。料金は 1 発話あたり Flash 約 $0.00024、Max 約 $0.0031（測った usage から。キャッシュの読みは入力の 0.1 倍で数えた）。Flash は Luna と同じくらいの値段で用語は弱く、Max は Terra の 3 倍の値段で用語は弱いので、どちらも選択肢に足さない
  - OpenAI `gpt-6.1-terra`（同）は 1.7〜3.8 秒。所有格のルールを守り、ロシア語がいちばん自然 → **採用**
  - Claude Haiku 5.5（推論なし）2.4〜3.9 秒、Claude Sonnet 5.5（推論なし）2.3〜9.2 秒。Sonnet の訳は自然
- system: 役割とルールと用語の一覧（1 行に 1 つ。`hero:13 | hero | ヘイズ | Haze`、スキルは `| ability 4 of Haze (hero:13)` を足す。話す言語の名前と英語名）
  - 略称・聞き違い・言い間違い、番号・「ult」・名前の一部で呼んだスキルも用語にする。ふつうの言葉（1番強い、ページ、買い物のカート）は用語にしない。用語の区切りは名前の部分だけ（「グレイブスの3番」は「グレイブス」「の」「3番」）
  - 用語に語尾を付けない（ロシア語の格変化などで名前が崩れる）。英語の所有格 's だけは許す（名前の後ろに付くだけで崩れない）
  - 英語名が冠詞から始まる用語（The Doorman）の前に冠詞を付けない
- user: `{ "context": [直前の確定字幕], "transcript": "ヘイズのウルト強い" }`
- OpenAI の Responses API（`/v1/responses`。`instructions` に system、`input` に user）。Chat Completions も使えるが、OpenAI が新しく作るものに勧めているほうにした。前の応答を引き継いで使わないので `store: false`（OpenAI に応答を保存させない）
- 構造化出力（`text.format`: `json_schema`, `strict`）: `{ "segments": [{ "text": "ヘイズ", "ref": "hero:13" }, { "text": "の", "ref": null }, …], "translations": { "en": "⟦hero:13⟧'s ⟦ability:…⟧ is strong" } }`。`translations` のキーは設定の翻訳先から毎回作る（翻訳先がなければ `translations` を聞かない）
- OpenAI の API キーがなければ聞かない（原文だけ）
- タイムアウト 8 秒
- 用語と翻訳はストリームで受け、訳文を書きかけのうちから字幕に出す（`Segment.draft`）。答えの JSON は訳文を先に書かせる。sample01・02 の 8 発話の中央値で、訳文の最初の文字は順番を変えて 1.70 秒が 1.11 秒になり、全部を待つ 2.14 秒より約 1 秒早い。原文の区切りがまだ届かないので、書きかけの用語は辞書にある参照をそのまま出し、完成したら確かめ直す。閉じていない `⟦` からあとは出さない

### 9.4 出力の型

```ts
type Token =
  | { t: "text"; text: string; ruby?: string }      // ruby は日本語の漢字を含む語にだけ
  | { t: "entity"; ref: string; spoken?: string; ruby?: RubySegment[] };
    // spoken = 原文で発話された表現（そのまま出す）。ruby = その読み（漢字を含むときだけ）

interface Enriched {
  source: Token[];                               // 原文（固有名詞 + ふりがな）
  translations: Partial<Record<LangCode, Token[]>>;
}
```

### 9.5 制約

- 訳文の固有名詞は辞書の形（主格）のまま差し込むので、格変化する言語（ロシア語など）では文法的に不自然になることがある（`У Пелена`）
- 日本語への翻訳（話す言語が日本語以外のとき）は、訳文にふりがなが付かない（訳文は文字列で返させているため）。必要になったら訳文にも 9.2 の 1 を通す

### 9.6 モードと Chrome（`engines`、`finish.rs`、`chrome.rs`、`annotate.rs`、`reading.rs`、`terms.rs`、`frontend/src/chrome/`）

字幕の作り方を 3 つから選ぶ。新しく使い始める人の既定は `chrome`（インストール直後からキーなしで字幕が出せる）で、おすすめは `standard`。Chrome のモードで自分の OpenAI のキーを保存すると（`panel.standardReady`）、モードの欄に「スタンダードにする」の提案を出し、押して切り替える（設定を黙って変えない）。提案は閉じられて、閉じたら保存して再び出さない（`hybridHintClosed`。モードの欄から選べるので困らない）。スタンダードを選んで鍵がない人は「キーなしで始める（Chrome）」で、これも押して切り替える。途中と確定の文字、翻訳、ふりがな、強調を何で作るかは、工程ごとの選択（`Engines`）と設定から `Settings::plan` が 1 か所で決める（README の表と同じ。テストに同じ値を書く）。Chrome が要るかもここから分かる。OpenAI のモードの途中の字幕にも読みと用語を付ける。

**モードの整理（0.6.0-rc.5、rc.6）:** 操作パネルのモードは、ベータ・Chrome と、最高精度（`Engines::MODES`）。rc.5 から並べていた「ローカル」（途中の字幕も確定も Haas-ja）は、モードから外した（0.6.0-rc.11）。Windows の実機で、カタカナの用語に弱く（Grok のほうがずっと良い）、途中の字幕で CPU を使うので、薦める組み合わせではなかった。用語と翻訳は外に出るので、名前も誤解を招いた。Haas-ja は工程ごとの選択に残る（9.8）。`beta` のモードは、画面では「おすすめ」と出す（0.6.0-rc.11。コードと設定の名前は `beta` のまま。この文書の「ベータのモード」も同じもの）。「ベータ」は無料で出している期間の名前で、字幕の中身を言っておらず、試験中で不安定とも読め、v1.0 で有料にすると名前が合わなくなる。「ベータ期間中は無料」は、名前の横のバッジと説明で伝える。前のライトと OpenAI は、ベータの無料の提供（17.2）を始めてからは薦める理由がなくなった（ライトより、ベータのほうが安くて精度も上。Chrome を使わない組み合わせは、工程ごとの選択で組める）。前のスタンダードは「最高精度」として 1 つ残す。用語の正解が 189 回中 186（ベータの組み合わせは 178）、文字誤り率が 0.8% と 3.9%（Qwen は 2.4〜3.2% と 3.9〜4.9%）で、差は数ポイントだが、確定の字幕が約 1.5 秒遅く、費用は約 17 倍（9.7、3.4）。お金を払ってでも良い字幕を出したい人の行き先で、0.5 から使っている人が迷わず、サブスクの上位プランの形にもなる。選択肢は工程ごとの選択に残っている（`Engines::LIGHT` などの定数は、テストで組み合わせの決まりを確かめるために残す）。自分で組んだ組み合わせは「カスタム」として 1 つ覚える（`Settings::custom_engines`。モードを試したあとに戻れる。名前を付けて何個も保存する機能は、使う人がいないので作らない）。工程の選択肢が増えてダイアログに収まらなくなったので、「モード」のタブ（`EnginesTab.svelte`）にした。上にモード、下に工程ごとの一覧（名前、料金、要る鍵、ひとこと）を置く。モードを選ぶのはこのタブだけで、「マイク」のタブは今のモードと「変える」のボタンだけを出す（同じ選択を 2 か所に置かない）。**GPT-6 Luna を翻訳の選択肢から消した（0.6.0-rc.7）:** 用語と翻訳を Luna に同時に頼む形は、用語の正解が 189 回中 142、応答が 2.2 秒、189 回で $0.027。判定モデルと翻訳専門のモデルに分けた形（Decisions → Qwen-MT-Flash は 177・0.55 秒・約 $0.02、ベータの Perplexity Decider → Hy-MT2 は用語が 178）が、精度も速さも料金も上（9.7）。残る利点は OpenAI のキー 1 つで安く済むことだけで、ベータが無料の間は意味がない。保存されている `gpt6Luna` は、ベータの用語と翻訳（Perplexity Decider と Hy-MT2）として読む（`SavedEngines`。0.5 のライトの人。文字の送り先が OpenAI から開発者の中継に変わるので、リリースノートに書く。ベータのコードがまだない人には、鍵が要るという案内が出るので、「モード」のタブで選び直してもらう）。Decisions API のモデルとしての `gpt-6-luna` は変わらない。Chrome を使わずにすべてクラウドで作る組み合わせ（途中の字幕も確定も Qwen）は、途中の字幕の中継を Worker に足したので（17.2）、ベータのコードで選べる。モードとして並べるかは決めていない

**「おすすめ」の翻訳を、Hy-MT2 から Chrome にした（0.9.7）:** 翻訳専門のモデルは、使う人が増えると詰まる。Hy-MT2 を動かしているのは Tencent の 1 社だけで、こちらが 1 分に 15 回ほどしか送っていなくても 429 で断られることがあり、キーを増やしても変わらない。Qwen-MT-Flash は、アカウントごとに 1 分 60 回まで（シンガポール）。翻訳は翻訳先ごとに 1 回送るので、話し続ける配信者が 3〜4 人で届く（確定の文字起こしの Qwen-Audio は 1 分 600 回）。Chrome の翻訳は使う人の PC の中で動くので、上限も費用もない。無料で配っている間は、人数に比例して詰まるものを既定にしない。確定の訳が途中の訳と同じ作り方になるので、確定したときに訳が書き換わらず、待ちもない（約 0.01 秒。Hy-MT2 は約 0.8 秒）。失うもの: 訳の自然さと、英語以外の翻訳先での用語の名前。同じ 63 文で、用語の英語名が訳文に残るのは、英語で 61 文（Hy-MT2 は 63）、ロシア語で 19 文（Hy-MT2 は 55）。Chrome は英語以外では名前ごと訳し（Grit →「зернистость」）、指示を渡す口がないので守らせられない（9.7）。英語でも主語を取り違えやすく、ゲームの言い回しを外す（「ウルト」→ wort、「ソウル」→ Seoul）。用語の判定は Perplexity Decider のまま（用語を決めてから、英語名に置き換えた文を Chrome に渡す。`finish.rs`）。Hy-MT2 と Qwen-MT-Flash は工程ごとの選択に残す（自分のキーなら、上限は自分だけのもの。ベータのコードでの Hy-MT2 の中継も続ける）。クラウドのモードは Chrome を開かないので、Hy-MT2 のまま。0.9.6 までの「おすすめ」のままの人は、読み込むときに移した（設定ファイルに形の番号 `format` を足し、番号のないファイルだけを移した）。考えて採らなかったもの: 翻訳先が英語なら Chrome、ほかは翻訳専門のモデルに送る形は、仕組みが 2 本になる。英語以外の翻訳先を使う人がどのくらいいるかを見てから考える。v1.0 で有料にするときは、人数が絞られて費用も回収できるので、翻訳専門のモデルを既定に戻せる

**「おすすめ」の翻訳を、Hy-MT2 に戻した（0.9.8）:** 0.9.7 の判断は、「上限で断られると訳が抜ける」という前提が違っていた。途中の字幕が Chrome なら、途中の訳は Chrome が作っていて、確定の訳が届かなければそれが確定に残る（`subtitles::settled`）。つまり、上限に届くまでは Hy-MT2 の訳（名前が正式名になる）、届いている間は Chrome の訳で、訳は抜けない。0.9.8 で、届かなかった言語だけ途中の訳を残すようにした（それまでは、どの言語も届かなかったときだけ残した）。断られたときは、送り直し（0.7 秒と 1.5 秒）のぶん確定が遅れるが、その間も途中の訳は出ている。クラウドのモードは Chrome の途中の訳がないので、断られると訳が抜ける（前から同じ）。0.9.7 が保存した設定で「おすすめ」のままの人は、読み込むときに今の「おすすめ」に移す（`settings::from_chrome_beta`。`format` が 1 のファイルだけ。今の番号は 2。あとから自分で Chrome の翻訳を選んだ人は変えない。0.9.7 より前に同じ組み合わせを自分で組み、0.9.7 で保存した人は見分けられないので、一緒に移る）。Tencent に直接つなぐ形（TokenHub の `hy-mt2-pro`・`plus`・`lite`）は、1 分 60 回までと聞いて、測るのをやめた（OpenRouter 経由は実測で 1 分 100 回ほど）

**工程ごとの選択（`engines`）:** 設定には、モードの名前ではなく、工程（途中の字幕・確定の文字起こし・用語・翻訳・ふりがな）ごとに何で作るかを持つ。モードは決まった組み合わせ（`Engines::CHROME`・`LIGHT`・`STANDARD`・`OPENAI`）で、操作パネルの「詳しく選ぶ」のダイアログ（`EnginesDialog.svelte`）から工程ごとに変えられる。人それぞれの事情で値段と精度を選べ、料金の内訳も見え、OpenAI 以外のモデルも工程の選択肢として足せる。選んだ組み合わせがどのモードにも当たらなければ、モードの欄はどれも選ばず、有料の工程を書き出す。ふだんの人は 4 つのモードから選ぶだけで済むよう、工程の選択はダイアログに置く。0.4 までの設定ファイルは `load` が `speechEngine` と `liveSubtitles` から置き換える（0.3 より前の `speechEngine` のない設定ファイルは `openai` のまま。Chrome のウィンドウを黙って開かない）。鍵が要るかは工程の選択だけで決める（`Engines::paid`。有料の工程が 1 つでもあれば要る。どの会社の鍵かは下の「組み合わせの決まり」）。翻訳先やふりがなの表示で決めると、表示を切り替えるたびに字幕の処理を始め直すことになるため。

| モード | 途中の字幕 | 確定の字幕・翻訳・用語 | 特徴 |
|---|---|---|---|
| `beta`（画面の名前は「おすすめ」） | Chrome（Google）。途中の訳は Translator | 確定の文・用語・翻訳・読みの選び方は、開発者のサーバーに頼む（17.4。モデルはサーバーが決める。2026-11 は Qwen-Audio、Perplexity Decider、Hy-MT2。0.10.0 までは、アプリがこの 3 つを名指しして、サーバーが中継していた） | ベータ期間中は無料で、鍵が要らない。音声は Google と、サーバーを通って Qwen に送られる |
| `chrome` | Chrome（Google） | 確定の文は Chrome、翻訳は Translator、読みと用語は PC の中 | 無料、API キー不要。音声は Google に送られる。翻訳は Chrome の中で動く |
| `best`（最高精度。0.5 までのスタンダード） | Chrome（Google）。途中の訳は Translator | OpenAI（GPT-Transcribe、GPT-6.1 Terra） | 用語の判定と文字起こしがいちばん正確。OpenAI の鍵が要る。約 $0.6/時間。確定の字幕は 1〜2 秒長くかかる。音声は Google と OpenAI に送られる |

| 工程 | 無料 | 有料 |
|---|---|---|
| 途中の字幕 | Chrome（Google）。途中の訳は Translator | GPT-Live-Transcribe か Qwen-Audio-3.1-ASR-Flash-Streaming（3.4。どちらも途中の訳なし）。「出さない」も選べる |
| 確定の文字起こし | Chrome（発話の区切りも Chrome が決める）。PC の中の Haas-ja（9.8。日本語だけ。アプリのマイクと VAD で区切る） | GPT-Transcribe、xAI の Grok Voice Transcribe、Qwen-Audio-3.1-ASR-Flash（3.4）、OpenRouter の MAI-Transcribe 2（アプリのマイクと VAD で区切る。3.2） |
| 用語（翻訳が GPT でないとき） | 辞書の一致（`terms.rs`、日本語だけ） | PC の中の候補を判定モデルに確かめさせる（9.7。日本語だけ）。OpenAI の Decisions API（GPT-6 Luna）、TypeSafe AI の Jev、OpenRouter の Drex Max・Microsoft Decision 1・Perplexity Decider |
| 翻訳 | Chrome の Translator | 翻訳専門のモデル（9.7。Qwen-MT-Flash、OpenRouter の Hy-MT2）か、GPT-6.1 Terra（用語も同時に判定する。9.3） |
| ふりがな | 辞書（vibrato + 話し言葉の UniDic。日本語だけ。6.4） | 辞書の候補から Perplexity Decider に選ばせるか、辞書の読みを GPT-6.1 Terra・GPT-6 Luna に直させる（6.4。日本語だけ） |

**組み合わせの決まり:** 今の仕組みで作れない組み合わせは `Engines::sanitized` が直し、操作パネルでは選べなくする（`frontend/src/lib/engines.ts` の `unavailable`）。

- 確定の文字起こしが Chrome なら、途中の字幕も Chrome。発話の区切りを Chrome の確定で決めるので、アプリはマイクを開かない（`chrome::run`）
- Chrome の翻訳は Chrome のページの中で動くので、途中の字幕が Chrome のときだけ選べる。途中の字幕が Chrome でないのにページを開くと、使わない音声認識まで動いて音声を Google に送ってしまう。操作パネルでは、Chrome の翻訳を使っている間は途中の字幕を Chrome から変えさせない（変えると翻訳が OpenAI に直り、黙って料金がかかる）
- 用語と翻訳は、訳文の名前を用語の判定の結果から作る（LLM は訳文の用語を参照 `⟦hero:13⟧` で書き、ほかは用語を英語の名前に置き換えてから訳す）。だから翻訳を GPT にしたら、用語も同じ問い合わせで判定する（設定の `terms` は使わない。別のもので作ると、順に 2 回聞くので 3〜4 秒かかる）。翻訳が Chrome か翻訳専門のモデルなら、用語を決めてから訳す（9.7）
- ふりがなは別の工程にする。今も翻訳とは別の問い合わせで同時に投げているので、分けても遅くならない
- 有料の工程は会社ごとに鍵が要る（`Engines::providers`。工程の選択肢が、会社とモデルの名前を決める）。鍵は自分のキー（`Keys::access`）。ベータのコードは会社のキーの代わりにならず、コードで頼めるのは、選択肢の「Deadlock字幕のサーバー」（どの工程にもある。`Engines::server`。17.4）だけ。0.10.0 までは、Qwen と OpenRouter の一部のモデルを、コードがあればサーバーが中継していた（17.2）。工程が使う会社の送り先と鍵は、1 つの一覧（`Accesses`）にして字幕の処理に渡す（会社を足しても、引き回す引数が増えない）。会社ごとの決まり（名前、送り先）は `Provider::info` の 1 つの表、選択肢ごとの会社は工程ごとの `provider` に書く。画面と LP の一覧は、そこから `settings::catalog` が `frontend/src/generated/catalog.ts` に書き出す（`cargo test`。TypeScript に同じ表を手で書かない）。v1.0 でサブスクにして鍵の登録を減らすまでは、鍵が増えることより、選択肢を試せることを優先する。始めるときに足りない鍵を 1 つ選んで `MissingKey { provider }` で止め、操作パネルは足りない鍵を全部出す（`panel.missingKeys`。中継する会社は、ベータのコードがあれば足りるとみなす）。使わない会社には鍵があっても何も送らない
- 工程の選択肢には、正確さ・速さ・料金を、同じ物差しで同じ順に添える（0.6.0-rc.12。`engines.ts` の `ITEMS`）。前は選択肢ごとに違うことを書き（「Grok の約 7 分の 1」「100 万トークンで入力 $0.1」）、基準のモデルを知らない人には比べられなかった。物差しは工程ごとに 1 つで、欄の説明に書く（`scale`）
  - 正確さ: 文字起こしは、正しく書けた文字の割合（100 − 文字誤り率。録音 2 本の幅。3 章）。用語は、63 文のテストの正解の割合（9.7。辞書の一致は 63 文中 27）。翻訳は、用語の英語名が訳文に残った割合（英語 / ロシア語。9.7。Terra は、用語と同時に聞いた結果のうち用語が合っていた 186 回で数えて 185 / 184）。ふりがなは、難しい 60 文の正解の割合（6.4）
  - 速さ: 測った応答の中央値か幅。Gemini Nano の用語は 1 問 0.37 秒（276 問の中央値）
  - 料金: 話し続けた 1 時間の目安を円で書く（1 ドル 150 円）。文字起こしは 1 分の単価 × 60。用語・翻訳・ふりがなは、測ったときの料金を 1 時間 600 発話に直した概算（翻訳は 1 言語あたり。ふりがなは難しい文で測ったので、ふだんより高めに出る）
  - 測っていないものは書かない（途中の字幕の速さは、選択肢ごとに測り方が違う。Chrome の確定の速さ、Haas-ja の途中の字幕の正確さ）。使った分は「料金」タブの使い道ごとの額で見てもらう
- モードには 1 時間の目安（`hourlyUsd`。3.3）と、毎日 3 時間配信したときの月の目安を出す（`engines.ts` の `monthly`）。1 時間の値段だけでは配信を続けたときの負担が分かりにくいため。月の目安は円も出し、1 ドル 150 円（`YEN_PER_USD`）で計算する（為替で動くので目安。LP にも書く）

**確定の仕上げ（`finish.rs`）:** 確定の文を Chrome と OpenAI のどちらが作っても、`Finisher` が工程ごとに用語・ふりがな・翻訳を付ける。PC の中の読みと用語（`Annotator`）を先に付け、LLM に聞く工程（`enrich.rs`）と Chrome の翻訳（`chrome::final_translation`。頼んだときから聞くので取りこぼさない）を同時に待ち、聞かなかった工程は PC の中で付けたものを使って、文字の位置で 1 つの字幕にまとめる（`enrich::source_tokens`）。どちらの経路でも、結果はチャンネルで字幕の処理に返し、Segment を書き換えるのは字幕の処理だけにする。LLM に鍵やコードが断られたら（`relay::refusal`）、確定の文字起こしと同じく字幕を止める（どちらの経路でも）。Chrome の確定の訳は 10 秒待って来なければ訳なしで仕上げる（ページが固まっても字幕を残さない）。

**起動:** `transcriptionEnabled` がオンで途中の字幕が Chrome なら、アプリが Chrome を起動し、止めたら閉じる（`Store::sync_chrome`。字幕の処理とは別に持つので、設定を変えて字幕の処理を作り直してもウィンドウは閉じない）。全画面のゲームに隠れると Chrome が処理を絞ることがあるので、省電力の働きを切るフラグを付ける。フラグは起動時にしか効かないので、専用のプロファイル（`chrome-profile`）を使う。`--app` で、タブのない小さなウィンドウにする。Chrome を起動できなければ、操作パネルに「Google Chrome が必要です」とインストールのページへのボタンを出す（`LiveState::Missing`）。字幕の途中で閉じられたら「Chrome が閉じられました」と出し、「Chrome を開き直す」で戻せる。閉じられたら、字幕を始め直すか「Chrome を開き直す」を押すまで起動しない（`Browser` を残し、プロセスが終わっているかは見ない）。設定が変わるたびに `sync_chrome` が呼ばれるので、OBS の見た目を変えただけでウィンドウが開いてフォーカスを奪わないようにする。マイクや言語の変更でも起動しない。ページは開いたときに設定を読むので、開き直せば反映される。スタンダードと Chrome の間のモードの切り替えでも起動しない（閉じられたという表示と開き直すボタンが残る）。OpenAI のモードを通るとウィンドウは要らなくなるので忘れ、次に Chrome を使うモードへ切り替えると起動する。Mac ではウィンドウを閉じてもプロセスが残る（Chrome 156 の実測）ので、プロセスの状態では閉じられたかを判断できない。OpenAI を使う工程があって字幕が止まったら Chrome も閉じる（確定の字幕にならない音声を Google に送らない）。Chrome を開いておくかは `Store::chrome_needed` だけで決める（字幕がオンで、途中の字幕が Chrome で、鍵が要るのに字幕が止まっていない）。鍵がないときも `MissingKey` で止まっているので、別の条件は要らない。

**マイクの許可:** 初回に Chrome の確認で利用者が「サイトへのアクセス時は許可」を押す（「今回のみ許可」は次回また聞かれる）。許可は専用のプロファイルに保存されるので、次回からは聞かれない。権限がないと `enumerateDevices` がマイクの名前と ID を隠すので、ページは一覧を読む前に `getUserMedia` で確認を出し、答えを待つ間は「許可してください」と出す。ブロックしたら確認は出なくなるので、操作パネルの「Chrome をリセット」か OS の設定を案内する。

- リセット（`/api/rpc/resetChrome`、`Store::reset_chrome`）は、Chrome を止めてプロセスの終了を待ち、専用のプロファイルを丸ごと消して、字幕が動いていれば起動し直す。プロファイルがなくても成功する。プロファイルに入っているものはすべて消えるので、翻訳のモデルもダウンロードし直すことがある。マイクの許可だけを `Preferences` から消す案は、Chrome の内部形式に依存するので採らない。操作パネルでは Chrome の問題（止まった、待っている）を出すときはその中に置く。それ以外は、何のためのボタンか分かるよう「マイクの許可をやり直したいとき、字幕が出ないときに」と添えて小さく置く
- `Browser` の `Drop` が待てるのは本体だけで、子プロセスは遅れて終わる。Windows ではそれまでファイルを消せないはずなので、最大 5 秒試し直し、消せなければ操作パネルにエラーを出す。消している間は `browser` のロックを持ち、`sync_chrome` が同じプロファイルで起動しないようにする
- ボタンは「マイク」の Chrome の欄に、Chrome を使うモードならいつも出す。`failed` はマイク以外の理由でも出て、字幕を止めると状態も消えるので、状態では出し分けない

- CDP で許可しない。`--auto-accept-camera-and-microphone-capture` は権限として残らず、`Browser.setPermission` の許可は CDP の接続が切れると消える。さらに、ページは許可より先に動き始めるので読み直しが要るが、最初のページの読み込み中に `Page.navigate` が当たると renderer が `STATUS_ACCESS_VIOLATION` で落ちた（Windows の Chrome 158。起動から 226〜236 ms の送信で落ち、246 ms 以降は 16 回落ちなかった）

**自動化:** 翻訳モデルのダウンロードにはユーザーの操作が要るので、開発者ツールの仕組み（CDP。`--remote-debugging-port=0`）の `userGesture` で満たす。翻訳先を増やすとまた要るので、Chrome が閉じるまで 1 秒ごとに確かめる。失敗したときのために、ページに手で押せるボタンも置く。

- 閉じられたと判断するのは、ページのタブの `Target.targetDestroyed` か CDP の接続が切れたときだけ（`drive`）。`Runtime.evaluate` の応答は読まない。Chrome 156（Mac）の実測では、ページの再読み込みでは失敗しない（1 シナリオ約 550 回）。ページが落ちると応答が来なくなり、そのあと読み込み直すと、待っていた応答に `-32000 Target crashed` が返る。このときプロセス、タブ、セッションはどれも生きていて、同じセッションで動き続ける。ページが固まったままウィンドウを閉じると応答はそのまま来ず、Mac ではウィンドウを閉じてもプロセスと接続が残る。つまり、応答を待つ形では、落ちたページで見張りが止まり、閉じたことにも気づけず、読み込み直すと閉じたと誤る
- ページが落ちただけのときは閉じたと扱わない。`Target.targetCrashed` を見て操作パネルに案内を出し、見張りは続ける。Chrome のウィンドウの「再読み込み」か「Chrome を開き直す」で戻る

**ページ:** `core` が配る `/chrome` のページが `SpeechRecognition`（`continuous`、`interimResults`、`lang` は話す言語）と `Translator` を動かす。文は WS `/api/chrome/ws` でやりとりする（`ChromeMsg`、`ChromeCommand`）。順番が保たれ、切れたらページが閉じられたと分かるので、WS にする。`/ws` と同じ `local_only` の内側に置く。

- ページは Google Chrome でだけ動く（`userAgentData` のブランドで見る）。Edge と WebView2 は音声の送り先が違い、認識が失敗する報告もある
- 字幕の処理が文を受け取れる（`live.status`）ときだけ聞く（字幕にならない音声を Google に送らない）。アプリが落ちたらすぐ聞くのをやめ、戻らなければウィンドウも閉じる
- 聞くのは 1 つのページだけにする。core が `/api/chrome/ws` の接続を持ち、新しい接続が古い接続を閉じる（閉じる理由のコード 4001）。Web Locks はオリジンごとなので、`127.0.0.1` と `localhost` の 2 つのページを止められない。古い接続の後始末は、番号を比べて新しい接続の状態を消さない
- ページの状態は `chrome.status` で操作パネルに出す。`null` はページが開いていない。ページが閉じられたら開いている発話を捨て、訳を待っている発話は訳なしで閉じる
- 回線が切れても、マイクを抜いても止まらない（止めるのは `not-allowed`、`service-not-allowed`、`language-not-supported` だけ）。エラーで終わった認識が 3 回続いたら操作パネルに知らせ（`LiveState::Blocked`）、間隔を最大 15 秒まで広げて聞き直し続ける。文が届く、エラーなく終わる、エラーなく 5 秒続く、のどれかで回線が戻ったとみなす
- マイクのトラックを持ち続ける（キャプチャ中のページは Chrome に凍結されない）。聞き直しはタイマーを待たず `onend` の中で行う。Chromium のコードでは隠れていても認識を止めないが、音声認識字幕ちゃんの説明では最小化すると止まるので、最小化しないよう案内する
- 完全に隠す方法は見つからなかった。`--headless=new` は音声の動作が保証されず、`--silent-launch` はページを開かない
- 操作パネルで選んだマイクのトラックを `recognition.start(track)` に渡す。ブラウザのデバイス ID とアプリのマイク名は別のものなので、ラベルを名前で比べて選ぶ（全体の一致を優先し、なければ末尾の括弧を 1 つ除いた一致。Chrome が足す機器の ID や接続の種類の語の表は持たない。部分一致は別のマイクに当たるので使わない。「既定」「通信」の別名はデバイス ID で除く）。自動で見つからなければ、Chrome のウィンドウに一覧の選択欄を出す。選んだマイクはデバイス ID とラベルを `localStorage` に覚え、アプリのマイクが同じ間は次回も使う（「Chrome の既定のマイク」も選択として覚える。読めなければ選択なしとして続ける）。覚えたマイクを開けないか見つからなければアプリのマイクを試し、使えなかったマイクの名前と使っているマイクを出す。選択欄は実際に開いたマイクに揃え、同じマイクを選び直しても開き直す。マイクだけ開き直すときは翻訳の Translator を作り直さない。`start(track)` のない Chrome 135 より古い版では理由を出す。見つからない、開けない、受け付けない、受け付けても黙って結果が来ない環境（Windows 11 の報告がある）では、結果が来ないまま 2 回作り直したら `start()` に戻す。既定に戻すときは選んだマイクを閉じ、理由と OS の既定のマイクを合わせる案内を操作パネルと Chrome のウィンドウに出す。一度でも結果が届いたら戻さない。Chrome のウィンドウから、マイク名、ラベルの一覧、エラー名、`start(track)` の結果の記録をコピーできる（機器の名前が入るので外に送らない）。入力レベルのメーターは Chrome のモードでは出さない
- 始めてから `onstart` まで 8 秒、動き始めてから 90 秒なにも届かなければ、止まったとみなしてインスタンスを作り直す（`continuous` の認識は黙っている間なにも届かないことがあるので長くする。`onend` のあとの聞き直しの待ちは数えない。無音の `no-speech` は終わりの知らせが届くので数えない）。長時間の配信で黙って止まらないため

**文の流れ:** ページが認識した文 → core（`annotate.rs` で読みと用語を付け、用語を英語の名前に置き換える）→ ページ（`Translator` で訳し、訳文に残った英語の名前を用語に戻す）→ core の順に一巡する。用語の判定は core、翻訳は Chrome の中にしかないので、この順になる。途中の訳は最新だけを作り、確定の訳はすべて作る。読みと用語は 1 文 1ms ほどなので、文を受け取った場所で同期で作り、文とトークンを同時に発話へ載せる（`Annotator`）。読みが遅れて届かないので、文とトークンがずれず、確定でふりがなやアイコンが一瞬消えることもない。

- `chrome`（`chrome::run`）: core はマイクを開かず、VAD も通さない。発話の区切りは Chrome の確定で決まる。文字が文の区切りの時間（`minSilenceMs`）増えなければ、ページがそこまでを確定として渡す。認識は止めない。Chrome の文字は声より 0.6 秒ほど遅れて届くので、文字が止まったと分かるころには次の文が始まっていることがあり、止めるとその頭を落とす（合成音声 12 文を間 0.5〜1.3 秒で流すと、止める方式は間が 1.0 秒のあとの 2 文で頭が落ち、止めない方式は落ちなかった。3 回ずつ）。区切った分は文字で覚え、Chrome が同じ文を伸ばしたり確定したりしたら、そこから先だけを渡す。区切ったあとに Chrome が前の部分を書き換えても、渡した文は直さない。書き換えられるとどこまで渡したかが分からなくなるので、Chrome の確定の代わりに、見せていた途中の文を確定にする（実際の声の録音 2 本では、書き換えは 7 回の区切りで 0 回）。認識を止めない考え方は jimakuChan（https://github.com/sayonari/jimakuChan）の連続モードと同じ。音声の処理と共有するのは、発話の形、読みと用語、確定の仕上げ（`Finisher`）、オーバーレイへの出力だけ
- `standard`（`subtitles::run`）: 確定の字幕と翻訳は今までどおりアプリのマイクと VAD から OpenAI で作り、Chrome の文は開いている発話（`Stage::Partial`）に載せるだけ。発話が閉じたら番号付きの `cut` を送り、ページはそこまでの文を区切る（認識は止めない）。区切りで聞き直す形（0.10.0-rc.1 まで）と、本物の `listen` に同じ録音を流して比べた。無音での区切り 9 か所では、どちらも重なりも頭の欠けもなく、聞き直すと次の最初の途中の字幕が 0.1〜0.4 秒遅い。話している最中の区切り 2 か所では、止めないと Chrome の遅れのぶん、区切りより前の 1 語が次の途中の字幕の頭に出る（確定で消える）。聞き直すとその 1 語は出ないが、次の途中の字幕が 0.7 秒遅い（2〜3 回ずつ）。遅れないほうを取って、止めない。ページは文にその番号を付けて送るので、区切られたあとに届いた前の発話の文は捨てる。発話の途中で Chrome が確定した文はつなげる。文の境界はアプリの VAD で決まる。Chrome が動いていなくても、途中の字幕が出ないだけで確定の字幕は出る。OpenAI の確定の文も、工程の選択どおりに `Finisher` が仕上げる
- 話す言語が日本語でなくても Chrome は認識できるので、どちらのモードも使える。形態素解析（6.4）は日本語だけなので、ほかの言語の文は読みと用語を付けずに流す
- 翻訳先は Translator が対応する言語すべて。対応しない組み合わせは省いて、操作パネルに知らせる。モデルは Chrome が持つ（初回に Chrome がダウンロードし、進み具合を出す）

**途中で変えた判断:** rc.4 までは途中の字幕を PC の中の認識（SenseVoice）で作り、翻訳を Bergamot で作った。無料のモードの精度が競合の Chrome の認識より低いと使ってもらえず、翻訳先も 4 言語に限られ、別プログラムのダウンロードも要った。そこでどちらも Chrome に任せ、補助プログラム（`jimaku-local`）をやめた。形態素解析は core に組み込む。音声が Google に送られることは、操作パネル、プライバシーポリシー、LP に書く。ふつうのタブで開く形も試したが、フラグが効かないので、専用のプロファイルの起動に戻した。

| 用途 | 採用 | 理由 |
|---|---|---|
| ふりがな、用語の判定 | vibrato + 話し言葉の UniDic（6.4） | 辞書引きなので速く、API も要らない。文脈で決まる読みや造語は誤るので、`standard` の確定の字幕は LLM で読む。辞書はアプリに組み込まれる（無圧縮で約 46MB。Lindera に圧縮の設定はない） |

**速い用語の判定（`terms.rs`）:** デッドロックモードがオンなら、LLM を使わずに字幕の中の用語を探す。規則は 1 つで、**書き方か読みが公式名と同じなら用語にする**。手で保守する表（別名、聞き違いの書き方、除外する言葉）は持たない。辞書から用語の表（`terms::Term`。公式名ごとに、参照、読み、英語名）を作って探す。辞書はあとから届いたり、LLM の読みが増えて作り直されたりするので、変わるたびに作り直す。

1. 書き方の一致: 形態素の区切りに沿って公式名を探す。同じ位置からは長いものを取る
2. 読みの一致: 形態素の読みをつなげたものを、公式名の読みと比べる（呪いの異物 → のろいのいぶつ → 呪いの遺物）。4 文字より短い読みは比べない

読みの長さの下限だけは残す。外すと公式名と違う書き方の言葉が用語になる。「皆」がミナ、「見な」がミナ、「山と」がヤマトになり、訳文の名前も置き換わる（3 文字まで下げても「山と」が残る）。漢字を含む公式名の読みはどれも 4 文字以上なので、下限が外すのは「へいず」のようなかな書きの短い名前だけ。

漢字を含む公式名の読みは、LLM の読みのキャッシュ（8.2）があればそれを、なければ読みの辞書（6.4）が名前を読んだ結果を使う。手で保守する読みは持たない。辞書は固有の名前を読み誤る（人狼 → ひとおおかみ、殺魂剤 → やたましいざい）が、読みの一致で見つからないだけで、書き方の一致は効く。誤った読みは普通の言葉の読みと重ならない。正しい読みの同音語（奇襲と紀州、近接と緊切）は用語になることがあるが、例外の表は足さない。

あいまいな一致はしない。文脈を見ないので、結果は次のようになる。

- 公式名と同じふつうの言葉も用語になる（ポケット、ラッシュ、セブン、シルバーなど）。アイテムと同じ言葉（コンデンサー、サイレンサーなど）は `chrome` ならカードも出る
- 略称（カクマガ）と、読みが公式名と違う聞き違い（角磨が）は用語にならない。`chrome` ではアイコンが付かない
- カタカナの複合語（ヘイズウルト）は 1 つの形態素になるので、用語にならず、翻訳の前の置き換えも効かない。カーストの中のカースのように、文字の並びだけでは別の言葉と見分けられない
- どちらも `standard` と `openai` では LLM が文脈から判定するので、確定で直る。略称と言い間違いは LLM に任せる（9.1）

見つけた用語は `Token::Entity` にする（原文は話した言葉のまま）。翻訳の前に英語名へ置き換え、訳文に残った英語名も用語にする。同じ名前のスキルとアイテムはアイテムにする。`chrome` のアイテム説明はこの確定の字幕から出る。`standard` のアイテム説明は OpenAI の結果（`enriched`）を待つ。途中の字幕は揺れるので、カードを出さない。

途中の字幕は認識が進むたびに文が変わるので、用語のアイコンは文に合わせて付いたり消えたりする。`GrowingText` は用語の全体が出てからアイコンを付ける。OpenAI の確定の文には、受け取った時点で読みと用語を付けて、文とトークンを同時に入れ替える。`enriched` が来たら置き換える。途中から付いていた用語とふりがなには、`enriched` の演出を重ねない。途中の字幕になく、LLM だけが見つけた用語には、原文でも訳文でも演出を付ける（`tokens` と比べる）。

### 9.7 用語と翻訳を分ける（`decide.rs`、`mt.rs`、`assets/aliases.rs`）

LLM に用語と翻訳を 1 回で聞く形（9.1）は、いちばん正確だが、遅くて高い（Terra で中央値 2.5 秒。料金の大半は、毎回渡す辞書の一覧）。安いモデルにすると、用語の判定が大きく落ちる。そこで、用語と翻訳を別々の工程として選べるようにした。LLM の形は残す（OpenAI の鍵だけで最高精度が出る。分けた形を実際の配信で確かめるまでは消さない）。

**用語: PC の中で候補を出し、Decisions API に確かめさせる（`decide.rs`）。** OpenAI の Decisions API（`POST /v1/decisions`、モデルは `gpt-6-luna` だけ）は、文を書かずに選択肢から選ぶだけなので、応答が約 0.2 秒で、出力は課金されない。ただ文の中から用語を探すことはできないので、候補は PC の中で出す。

- 候補: 辞書の名前と別名の一致（長い名前を先に）、どれとも一致しないカタカナの言葉に名前の似た用語（字の 3 分の 2 以上、2 字以上が順に名前に入っているものを 5 つまで。略称「エコシャ」、名前の一部「カート」、聞き違い「リコセ」「ページ」。「ヴァ」と「バ」は同じに扱う）、「ウルト」と番号（文と前の発話に出たヒーローのスキルから。ヒーローが分からなければ候補にしない）
- 問い: 候補ごとに 1 つの選択の問い（その言葉が指しうる用語と「どれでもない」）。1 発話の問いを 1 回で送る。候補は多めに出し、ふつうの言葉かどうか・どのスキルかは文ごとに選ばせる
- 名前が似ているだけの言葉が、同じ文でもう呼ばれた用語を指したら、用語にしない（「インファーナスのウルトでスタン入った」の「スタン」は、ウルトの名前「スタンバースト」の一部だが効果の話。訳文に同じ名前が 2 度出てしまう）
- 断られたら（鍵やコード）字幕を止め、ほかの失敗（3 秒のタイムアウト、古い Worker の 404）は PC の中の辞書の一致で続ける。だから Decisions を選んでも、PC の中の一致は付けておく（`Phase::local_terms`）
- 候補の出し方がかなに頼るので、話す言語が日本語のときだけ（ほかの言語では用語を付けない）

**名前が似ているだけのスキルは、持ち主が出ているときだけ（0.9.3）:** 名前の似た言葉（略称、名前の一部、聞き違い）から出した候補のうち、スキルは、持ち主のヒーローの名前が文か前の発話に出ているときだけ残す（`decide::candidates`）。「ウルト」や番号と同じ決まり。名前そのものと別名は、持ち主が出ていなくても候補にする。アイテムとヒーローは今までどおり。きっかけは配信での誤り: 「インスタントエアダッシュ中にヘビーメレー」（動きと近接攻撃の、ゲームの一般の言葉）が、「インスタント」は Concussive Combustion（スタンバースト）、「ダッシュ」は Flame Dash、「ヘビメ」は Heavy Barrage と、3 つとも話に出ていないヒーローのスキルになった（「おすすめ」のモードの Perplexity Decider）。間違えると翻訳にスキルの名前が入り、拾えないより害が大きい。失うのは、ヒーローの名前を言わずに略したスキル（「カートで逃げる」だけでは、キャリーカートにならない）。考えて採らなかったもの: ゲームの一般の言葉の一覧を持って候補から外す案は、言葉が増えるたびに足す保守が要る。似ているかの基準（字の 3 分の 2）を厳しくする案は、聞き違いを拾えなくなり、1 つの例に合わせた調整になる。残るもの: 一般の言葉がアイテムの名前に似ているとき（「ダッシュ」とキネティックダッシュ）は、今までどおり判定モデルが決める。判定モデルを通した精度は、この変更では測り直していない

**基本用語は、似ているだけでは候補にしない（0.9.7）:** 名前の似た言葉から出した候補のうち、基本用語（`kind: "term"`）は残さない（`decide::candidates`）。名前そのものと別名（「ウォーカー」「ウルン」）は、今までどおり候補にする。きっかけは、判定モデルを測っていて見つけた誤り: 「ソウル差が5000ある」の「ソウル」が、魂の壺の別名「ソウルアーン」（LLM が作る）の一部として候補になり、5 つの判定モデルのうち 4 つが 3 回とも魂の壺を選んだ。基本用語はもともとゲームの一般の言葉なので、その一部はさらに一般の言葉になる。失うのは、基本用語を略したり聞き違えたりした言葉

**名前の終わりだけを言った言葉は、そう終わる名前の数で決める（0.9.9。`decide::candidates`）:** 複合の名前は終わりが主になるので、終わりだけで呼ぶことがある（「ミニタレット」の「タレット」）。0.9.3 の決まりは、これもひとまとめに「持ち主が出ているときだけ」にしていた。(1) その言葉が入る名前が辞書に 1 つだけで、名前の終わりにあるなら、スキルでも持ち主を求めない（「タレット」「カート」。アイテムは前からこの扱い）。名前の途中にたまたま入っているだけの言葉（「タワー」と「ネコマタワード」）と、名前の頭だけの言葉（「スモーク」。別名にあれば別名として当たる）は、今までどおり。(2) その言葉で終わる名前がいくつもあり、その中のスキルの持ち主が誰も出ていなければ、そのどれも候補にしない（「ビーム」は「アークティックビーム」「ハイパービーム」とアイテムの「レスキュービーム」。持ち主で外したスキルの代わりに、残ったアイテムを選ばせていた）。名前の頭や聞き違いで当たった用語は残す（「ヴィン」は「ケルビン」「キネティックカービン」の終わりでもあるが、「ヴィンディクタ」の頭）。辞書は API から取るので、手で保守する一覧は要らず、名前が増えれば (1) から (2) に自動で移る。測った結果（Perplexity Decider、各 3 回）: 評価用の 189 回は 176 のまま。確認用に書いた 15 文は 45 回中 33 → 35 で、「タレット」「カート」が 0/3 → 3/3、代わりに「キックされて落ちた」が毎回「ブーツキック」に、「トラップに引っかかった」が 3 回に 1 回「シルクトラップ」になる（「パンチ」「ダンス」は候補に入るが、判定モデルが外す）。この誤りは、持ち主がその試合にいないときだけなので、試合の顔ぶれが分かれば解ける（ゲームのログ `console.log` の試合 ID から deadlock-api の中継で 12 人のヒーローが取れることは確かめた。0.10 の候補）。「一度名前の出たヒーローを長く覚える」は採らない: 直前の 3 文の一覧は「ウルト」が誰のスキルかにも使っていて、長くすると選ぶ相手が増えて濁る（「いる」と「今話している」は別の情報）

**名前の似た言葉は、2 つの形だけ（0.9.4。`decide::similar`）:** 名前の似たカタカナの言葉を候補にするのは、次のどちらかのとき。(1) 名前の一部: 言葉が、そのまま名前の中に続けて入っている（「カート」とキャリーカート、「グレイ」とグレイ・タロン、「マガ」と拡張マガジン）。(2) 名前全体の聞き違い: 初めの字が同じで、言葉の字の 3 分の 2 以上（2 字以上）が順に名前に入っていて、それが名前の半分以上を占める（「ページ」とペイジ、「リコセ」とリコシェ、「エコシャ」とエコーシャード、「インフェルナス」とインファーナス）。0.9.3 までは「言葉の字の 3 分の 2 以上が、順に名前に入っている」だけだったので、長い名前のあちこちの字にたまたま当たる言葉も候補になっていた。きっかけは配信での誤り: 「どうやってデッドロックをプレイするのか」の「デッドロック」が Develop Queen（デベロップ・クイーン）、「プレイ」が Grey Talon（グレイ・タロン）になった（判定モデルが選んだ）。本物の辞書と評価の 37 文（`entity_llm.json`。前の発話も渡す）で比べると、正解の用語の候補は 1 つも減らず、残る候補は略称・名前の一部・聞き違いだけになった（キャラ、ダメージ、ソウル、ミッド、スマホ、コメント、ゲーム、プレイ、デッドロックは候補に出ない。「ダッシュ」とキネティックダッシュ、「ガーディアン」とガーディアンワード、「チャージ」とメレーチャージは、名前の一部なので残り、判定モデルが決める）。失うのは、略したうえに聞き違えた言葉（長い名前の一部に、字が違って当たるもの）と、初めの字が変わる聞き違い。判定モデルを通した精度は、測り直していない

**別名（`assets/aliases.rs`）:** 略称や英語名のカタカナは、辞書の読み（8.2）と同じく LLM（`models.readings`）に一度だけ作らせて、名前ごとに `aliases-llm.ja.json` に置く。人の手では書かない（パッチで用語が増えたら、次の起動で足りない分だけ聞く）。作るのは用語を Decisions で確かめるときだけ。別名は候補を出すだけなので、多少外れていてもよい（確かめるのは Decisions）。別名だけでは足りず（LLM は「カース」や「エコシャ」を出さなかった）、名前の似た言葉を候補に足して初めて揃った

**翻訳: 翻訳専門のモデル（`mt.rs`）。** Qwen-MT-Flash（QwenCloud シンガポールの OpenAI 互換の口、`translation_options`）に、用語を `⟦英語名⟧` に置き換えた文を渡す。翻訳先ごとに 1 回ずつ同時に聞く（1 回 0.2〜0.3 秒）。

- 分野の指定（`domains`）で「括弧の中はゲームの用語で、そのまま残す」と伝える。これがないと括弧を外すことが多い（実測）。それでも外したり引用符に替えたりするので、訳文に残った英語名は括弧がなくても用語に戻す（Chrome の翻訳と同じ考え方）。名前まで訳された用語は、ふつうの文字のまま出る
- 言語コードは `stt` の 2 文字で、簡体字は `zh`、繁体字は `zh_tw`、ノルウェー語は `nb`（`no` は断られる）
- 回数の上限（429）は 2 度まで待って送り直す。上限の値は公開されておらず、続けて送ると 1 分に 100 回ほどで断られた。1 発話につき翻訳先の数だけ送るので、翻訳先が多く話し続ける配信では遅れることがある
- 鍵は地域ごとに別で、シンガポール（国際）の鍵だけが使える（ほかの地域の鍵は 401）
- 単価（100 万トークンで入力 $0.16・出力 $0.49）は料金の比較サイトの値で、公式のページでは確かめていない
- 翻訳が Chrome のときは、決めた用語を英語名に置き換えて Chrome のページに渡す（`finish::translatable`。用語を PC の中の一致で決めるなら今までどおりすぐ頼み、Decisions なら用語が決まってから頼む）

**測った結果**（2026-11、`crates/core/examples/split_eval.rs` と `terms_eval.rs`。文と正解は人が書いた 63 文 `experiments/data/terms_cases.json`、各 3 回で 189 回。候補の出し方を直すときに見ていない文。訳は英語とロシア語）:

| 形 | 用語の正解 | 応答（中央値） | 189 回の料金 |
|---|---|---|---|
| Terra に用語と翻訳を同時（今の最高精度） | 186（98%） | 2.5 秒 | $0.18 |
| Luna に同時（ライト） | 142（75%） | 2.2 秒 | $0.027 |
| 用語だけを一覧で返させる: Terra / Luna | 185 / 150 | 1.8 / 1.6 秒 | $0.12 / $0.022 |
| PC の中の候補 + Decisions（用語だけ） | 174〜176（92〜93%） | 0.22〜0.27 秒 | $0.0075 |
| PC の中の候補 + Jev（用語だけ） | 172（91%） | 0.17 秒 | $0.0046 |
| **アプリの処理をつなげたもの（Decisions → Qwen-MT-Flash。訳まで）** | 177（94%） | 0.55 秒（遅いとき 0.85 秒） | 約 $0.02 |

| 翻訳だけ（正解の用語を `⟦英語名⟧` にした文） | 用語が崩れなかった回数 | 応答（中央値） | 189 回の料金 |
|---|---|---|---|
| Qwen-MT-Flash | 168 / 179 | 0.25 秒 | $0.011 |
| DeepL（`ignore_tags`。無料プラン） | 186 / 189 | 0.60 秒 | 約 $0.1〜0.2（API Pro の単価で） |
| GPT-6 Luna | 178 / 183 | 3.0 秒 | $0.011 |

- つなげたものは、発話の間を 2.5 秒空けて送った（続けて送ると Qwen の回数の上限に当たり、63 回中 19 回で英語の訳が抜けた）。空ければ 189 回すべて訳が返った。ロシア語では 189 回中 19 回、用語の名前まで訳された（その用語は色もアイコンも付かず、訳された名前の文字で出る）
- TypeSafe AI の Jev（`POST https://api.typesafe.ai/v1/systemone`。選択肢から選ぶだけのモデル）も、同じ候補と問いで測った。精度は Decisions と同じくらいで、0.1 秒速く、料金は約 6 割（単価は 10 億トークン $42、出力は無料。料金のページはなく、解説の記事の値）。外し方は違う（Jev は正式な名前「アンストッパブル」を用語にせず、Decisions は「サイレンス食らった」をアイテムにした）。0.6.0-rc.2 で、用語の選択肢として入れた（`TermsEngine::Jev`。問いの形だけ Jev に合わせる `Asked::systemone`）
- **用語の判定を、Chrome の中の Gemini Nano にさせる（2026-11 に測り、0.6.0-rc.10 で用語の選択肢にした。`TermsEngine::GeminiNano`）:** core が候補と問いを作り（`decide::Asker`。会社の判定モデルに送るものと同じ）、Chrome のページに送る（`ChromeCommand::Decide`）。ページは Prompt API で 1 問ずつ聞き、選ばれた選択肢を返す（`frontend/src/chrome/judge.ts`、`ChromeMsg::Decided`）。答えが 5 秒来ない、Gemini Nano を使えない、ページが閉じているなら、PC の中の辞書の一致のまま。モデルの用意（初回は約 4 GB）は、翻訳のモデルと同じ流れ（クリックが要るので、アプリが代わりに押す）。途中の字幕が Chrome のときだけ選べる（`Engines::sanitized`）。実際のアプリで、ページを通した動きはまだ確かめていない（測ったのは、同じ聞き方を測定用の Chrome に直接送ったもの）。測ったときの記録: Gemini Nano を判定モデルと同じ形の口で待たせて（`experiments/chrome_eval.mjs decider`）、アプリと同じ候補と問いを 1 問ずつ聞いた（`split_eval terms-jev local-gemini-nano`。答えは選択肢の番号）。189 回中 135 が正しい（71%）。応答の中央値は 1 文 0.44 秒（1 問 0.38 秒）。Perplexity Decider V1.2 は 178、OpenAI の Decisions は 175。PC の中の辞書の一致だけだと、同じ 63 文で正解と同じになるのは 27 文（43%。`annotate::tests::local_terms_on_the_cases`）なので、サーバーを使わない Chrome のモードでは、用語の強調が大きく良くなる見込み。GPU をゲームと取り合うこと、使える PC が限られることは、ふりがなと同じ（6.4）
- **PC の中で動く汎用の小さい LLM で、翻訳・用語の判定・ふりがなをまかなえるかを測った（2026-11-13。0.7 に向けて。llama.cpp 0.9.0 の `llama-server` に GGUF を載せ、Apple M5 Pro の GPU で。`experiments/llama_decider_server.py`、`mt_eval_llama.py`。答える前の「考え」は `chat_template_kwargs.enable_thinking = false` で止める）:** 対象は、2 台の PC で配信している人か、GPU に余裕がある人。

  | モデル（どれも Apache 2.0、4 bit） | 大きさ | 用語の判定（189 回） | 翻訳（63 文。縛りなし → 縛りあり） | ふりがな（180 回。辞書だけは 153） |
  |---|---|---|---|---|
  | Gemma 4 E4B（Google の公式の QAT q4_0） | 5.15 GB | 156（83%）・中央値 0.06 秒 | 46 → **63**（英語 63 / ロシア語 63）・1 言語 0.28 秒 | 150（直す 15、壊す 18） |
  | Gemma 4 12B（同） | 6.98 GB | 132（70%）・0.12 秒 | 55 → 62・0.61 秒 | 165（直す 18、壊す 6） |
  | Qwen3.5-4B（bartowski の Q4_K_M） | 3.01 GB | 66（35%）・0.05 秒 | 55 → 58・0.29 秒 | 129（直す 12、壊す 36） |
  | Gemma 4 E2B（Google の公式の QAT q4_0） | 3.35 GB | 138（73%）・0.04 秒 | 47 → 58・0.15 秒 | 129（直す 12、壊す 36） |
  | Qwen3.5-9B（bartowski の Q4_K_M） | 6.17 GB | 63（33%）・0.07 秒 | 42 → 45・0.42〜0.49 秒 | 147（直す 18、壊す 24） |
  | Hy-MT2 7B（unsloth の Q4_K_M。翻訳専用） | 4.62 GB | — | 36 → 60（英語 61 / ロシア語 61）・0.42 秒 | — |

  - 翻訳は、Gemma 4 E4B に llama.cpp の文法（GBNF）で縛りをかけると、63 文すべてで用語の名前が崩れなかった。前に測った PLaMo 2B（59〜60、0.44 秒。ライセンスが独自）より正確で速い。縛りは「`⟦` のあとは、その文の用語の名前しか書けない」「用語のない文では括弧を書けない」「括弧の直後に字を続けられない（`⟦Sticky Bomb⟧s`。`'s` は書ける）」。縛りなしで崩れた 15 文は、どれも所有の `'s` を括弧の中に入れたもの（`⟦Kelvin's⟧`）。訳は、ゲームの話し言葉として自然（「遠くから抜かれた」を Got sniped … from way out there。Qwen-MT-Flash は passed と取り違えた）。ロシア語の質は判断しきれていない
  - 用語の判定は、選択肢に A、B、… の記号を振って、記号 1 文字だけを答えさせた（文法で縛る）。Gemma 4 E4B の 83% は、Chrome の Gemini Nano（71%）より良く、Perplexity Decider Flash のローカル版（86〜89%。1.0 秒、GPU のメモリ 19 GB）に近い。大きい 12B のほうが悪い（「用語ではない」を選びすぎる）。Qwen3.5-4B は使えない（ヒーローの「ケルビン」を、ふつうの言葉と答える）
  - ふりがなの読み分けは、どれも辞書だけより良くならないか、少し良いだけ（12B の 165 でも、クラウドの判定モデルの 171 に届かない）。小さいモデルは音読みを選ぶ（「店」を「てん」、「金」を「きん」、「床」を「とこ」）。ローカルでは、辞書のままにする
  - 小さい E2B は、どの工程でも E4B より下（速さは約 2 倍）。Qwen3.5 は、9B でも用語の判定が 33%（「用語ではない」を選ぶ）。翻訳専用の Hy-MT2 7B は、縛りをかけると 36 から 60 に上がるが、E4B（63、0.28 秒）に届かず、遅い
  - Perplexity Decider Flash の公式の GGUF（Q8_0、5.16 GB、Apache 2.0）は、素の llama-server では動かない（モデルの説明に、専用の読み出し方を実装した実行環境が要るとある）。
  - 判定モデル用の実行環境 Ollaya 0.18.0（Apache 2.0。Jev と同じ形の口を `127.0.0.1:11435` に開く）で、判定用に作られたモデルを同じ 189 回で測った（2026-11-13。`split_eval terms-jev ollaya-モデル名`）。どれも、汎用の Gemma 4 E4B（156・0.06 秒）より良くて速い、とはならなかった

    | | 大きさ | 正解 | 応答（中央値） | 動いた場所 |
    |---|---|---|---|---|
    | Perplexity Decider（`pplx-decider`。ONNX、32 bit） | 9.1 GB | 161（85%） | 2.0 秒 | — |
    | Kev | 9.5 GB | 155（82%） | 2.0 秒 | CPU |
    | JevK5（Q8_0） | 4.5 GB | 144（76%） | 0.23 秒 | GPU |
    | Winnow E4B（Gemma 4 E4B を判定用に鍛えたもの。Q8_0） | 8.0 GB | 141（75%） | 0.21 秒 | GPU |
    | Laya（多言語版は 683 MB） | — | 54（29%） | 0.04 秒 | GPU |

    Decider は 5 点だけ上だが、30 倍以上遅く、大きい。PC の中の用語の判定は、Gemma 4 E4B を llama.cpp で動かす案のまま
  - 見立て: 翻訳と用語の判定は、Gemma 4 E4B の 1 つ（約 5 GB、llama.cpp）でまかなえる。メモリの使用量と、Windows の GPU での速さ、ゲームと同時に動かしたときの FPS は、まだ測っていない

- **Google の Gemini も測ったが、入れない（2026-11-12。Gemini API のキーで直接。`experiments/gemini_decider_server.py`、`mt_eval_gemini.py`、`stt_eval_gemini.py`）:**
  - 判定モデルの Gemini Decision 1（`POST /v1beta/decisions`。問いと答えの形は Jev とほぼ同じで、文を `input` の text で渡す。入力 100 万トークン $0.10、出力は無料）は、同じ候補と問いで 189 回中 168・中央値 0.44 秒・約 $0.006。今の選択肢のどれよりも下で、Perplexity Decider の約 5 倍の料金。ふつうの言葉を用語にする（レム睡眠、ビリーって友達、アイビーリーグ、ストーカー）
  - 翻訳だけ（`split_eval translate` と同じ文と数え方、63 文を 1 回ずつ）の Gemini 3.5 Flash-Lite は、用語が崩れなかったのが 51（英語 55 / ロシア語 56）。Qwen-MT-Flash（93%）と Hy-MT2（85%）より下。応答は、無料枠のキーで直接送ると中央値 8 秒、OpenRouter を通すと約 0.8 秒（無料枠は後回しにされる）。Gemini 3.8 Flash は、OpenRouter でも 6〜7 秒かかる（答える前に考える）
  - 文字起こしの Gemini 3.5 Transcribe（`POST /v1beta/interactions`。音声を base64 で渡し、用語は `transcription_config.custom_vocabulary`。1 分 約 $0.005 で、GPT-Transcribe とほぼ同じ）は、測れていない。無料枠は 1 日 25 回までで、合成音声の 126 本を流しきれなかった（途中の結果も残していなかった）。試しの 1 本では、用語を渡すと「ヴィスカス」を公式名どおりに書いた（ほかのエンジンは「ビスカス」）。判定モデルと文字起こしのモデルは、OpenRouter にはない
- OpenRouter には判定モデルが 36 個あり、Jev と同じ形の口（`POST https://openrouter.ai/api/v1/systemone`）で呼べる。同じ候補と問いで 9 個を測った（189 回中の正解、応答の中央値、189 回の料金）: Nace Drex Max 182・0.43 秒・$0.0040、Microsoft Decision 1 179・0.46 秒・$0.0021、Perplexity Decider V1.2 178・0.47 秒・$0.0012、OpenAI の Decisions 175・0.58 秒・$0.0070、Jev 1.14 171・0.33 秒・$0.0045、Perplexity Decider Flash V1.2 165・0.40 秒・$0.0006、Parallel Decisions Fast（無料。Web を調べる）152・0.67 秒、Nace Drex v1.5 152・0.48 秒、Nace Drex v2.0 143・0.42 秒。同じモデルでも OpenRouter を通すと遅い（OpenAI の Decisions は 0.27 → 0.58 秒、Jev は 0.17 → 0.33 秒）。上位は OpenAI に直接聞くのと同じくらい当たり、Perplexity Decider V1.2 は料金が約 6 分の 1。0.6.0-rc.2 で、上位の 3 つ（Drex Max、Microsoft Decision 1、Perplexity Decider V1.2）を用語の選択肢に、Hy-MT2 を翻訳の選択肢に、MAI-Transcribe 2 を確定の文字起こしの選択肢に入れた（鍵は OpenRouter の 1 つ。料金は答えの `usage.cost` をそのまま数える）。既定は、速い OpenAI の Decisions API のまま
- **Perplexity Decider V1.3 も測ったが、まだ入れない（2026-11-14。OpenRouter に 11-12 に載った）:** 今あるのは無料版（`perplexity/pplx-decider-v1.3:free` と `perplexity/pplx-decider-flash-v1.3:free`）だけで、有料の ID（`perplexity/pplx-decider-v1.3`）には提供元がまだなく、料金も出ていない。問いと答えの形は V1.2 と同じ（`/systemone`）。無料版は、アカウントごとに 1 分 20 回・1 日 1000 回までなので、ベータの中継には使えない。同じ日に同じ候補と問いで測った（189 回中の正解・聞けなかった回数・応答の中央値と遅いとき）: V1.2 は 178・2・0.45 秒・0.91 秒・$0.0012、V1.3 は 179・4（どれも 8 秒の待ち時間切れ）・2.1 秒・3.5 秒、Flash V1.3 は 153・0・0.26 秒・0.28 秒。V1.3 は「ビリーって友達」を用語にしなくなったが、ほかの間違い（ビバップのフック、インフェルノスのアフターバーン）は同じで、差は聞けなかった回数の中に収まる。Flash V1.3 は Flash V1.2（165）より下で、ふつうの言葉を用語にする（ヤマトの荷物、アポロチョコ、ストーカー、アイビーリーグ）。ふりがなの選択（`furigana_eval.rs` に `FURIGANA_EVAL_JUDGE`。180 回）は、V1.2 が 172（直す 21、壊す 2）・0.46 秒、V1.3 が 165（直す 18、壊す 6）・0.37 秒で、V1.3 のほうが下（「空いてる」を壊し、「世界中」を直せない）。有料の ID に提供元が付いたら、速さと料金を測り直す
- **Perplexity に直接頼んで、V1.2 と V1.3 を測り直した（2026-11-22。Decisions API `POST https://api.perplexity.ai/v1/decisions`。問いと答えの形は `/systemone` と同じ）:** 測定の例の問いを、そのまま Perplexity に取り次いだ（用語は `split_eval terms-jev` の 63 文 × 3 回、ふりがなは `furigana_eval` の `furigana_cases.json` × 3 回。失敗は 0 件）。用語（正しい文・応答の中央値・9 割）: V1.2 177/189・0.33 秒・0.45 秒、V1.3 179・0.39 秒・0.49 秒、Flash V1.2 165・0.24 秒・0.27 秒、Flash V1.3 153・0.29 秒・0.40 秒。ふりがな（180 回のうち正しく読めた・直した・壊した。辞書だけなら 153）: V1.2 171・21・3、V1.3 160・18・11、Flash V1.3 154・18・17、Flash V1.2 150・15・18。料金はどれも入力 100 万トークンあたり V1.x が $0.02、Flash が $0.01 で、OpenRouter 経由と同じ（用語 189 回で約 $0.001）。**V1.2 のままにする:** V1.3 は用語で 2 文良いだけ（ぶれの内）で、ふりがなは辞書が正しく読めていた語を壊す回数が 3 から 11 に増える。Flash はどちらの版も用語で落ち、ふりがなは辞書だけと変わらない。直接頼むと、V1.2 の用語の応答は OpenRouter 経由（0.49 秒）より 0.17 秒ほど速い。**サーバーは、Perplexity に直接頼めるようにした（2026-11-23）:** 選ぶ仕事（`decide`）のモデルに `pplx-decider-direct`（`POST https://api.perplexity.ai/v1/decisions`、`pplx-decider-v1.2`）を足した。開発者のキーを持つ会社に Perplexity が増える（管理画面から足す。秘密の設定のキーはない）。料金は答えに入らないので、トークンの数と単価（入力 100 万あたり $0.02）から数える。初めのモデルは OpenRouter 経由のままで、切り替えは、Perplexity のキーを足してから管理画面で行う（キーのない間に切り替えると、選ぶ仕事は `stopped` で断られ、用語は辞書の一致のまま、読みは辞書のままになる）。`/v2/status` の `providers` には Perplexity を入れない（古い版のアプリは、知らない会社の名前があると答えを読めない）。手元の Worker と本物のキーで確かめた（答えが返り、303 トークンで $0.000006 と数えた）。自分のキーで使う「Perplexity Decider」の選択肢は、OpenRouter のキーのまま
  - **ふりがなも、Perplexity に直接頼んで測り直した（2026-11-25。LP の `/models` のふりがなの表に、V1.3 と、直接の V1.2 の行を足した）:** `furigana_eval` の問いを、小さい中継で `api.perplexity.ai/v1/decisions` に送った（アプリに Perplexity へ直接頼む口はないので。問いと答えの形は同じ）。180 回（60 文を 3 回。辞書だけで 153）のうち、V1.2 は 171（直した 21、壊した 3、中央値 0.32 秒）、V1.3 は 159（直した 18、壊した 12、0.40 秒）。11-22 の結果（171 と 160）と同じ傾向で、V1.3 は辞書で合っていた読みを選び替えて壊す。読みを選ぶ仕事（`read`）を V1.2 のままにする理由は変わらない
- MAI-Transcribe 2（OpenRouter の `/api/v1/audio/transcriptions`、`experiments/stt_eval_openrouter.py`）の確定の文字起こしは、文字誤り率が sample01 で 3.2%、sample02 で 5.9%（「拡マガ」を「カクマガ」と書く）、応答 0.8〜1.5 秒、1 時間 $0.10。Grok と同じくらいで、用語を渡す欄はない
- **判定モデル 12 個を、今の候補の出し方で同じ日に測り直した（2026-11-24。LP の `/models` の表はこの結果）:** 候補の出し方は 11-20 のあとも変わった（名前の終わりだけを言った言葉の扱い）ので、前の結果とは並べられない。`split_eval terms-jev` に、Perplexity に直接送る形を足した（会社の名前なしの `pplx-decider-v1.2` など。`POST https://api.perplexity.ai/v1/decisions`、`PERPLEXITY_API_KEY`。11-22 は手元の取り次ぎを通して測り、生の結果が残っていなかった）。189 回中の正解・失敗・応答の中央値（9 割）・料金: Perplexity に直接の Decider V1.3 は 180・0・0.34 秒（0.37 秒）・$0.0010、V1.2 は 177・0・0.28 秒（0.31 秒）・$0.0010、Flash V1.2 は 165・0・0.21 秒（0.31 秒）・$0.0005、Flash V1.3 は 152・1・0.50 秒（0.91 秒）・$0.0005。OpenRouter 経由の Decider V1.2 は 176・1・0.45 秒（0.52 秒）・$0.0010、Drex Max は 179・1・0.39 秒（0.65 秒）・$0.0033、Microsoft Decision 1 は 176・1・0.45 秒（0.55 秒）・$0.0018。Nace に直接の Drex Max v1.1 は 177・0・0.38 秒（0.47 秒）・$0.0030（続けて送ると 189 回中 48 回が 1 分あたりの回数の上限で断られたので、1 秒おきに測った）。OpenAI の Decisions API（GPT-6 Luna）は 177・0・0.22 秒（0.29 秒）・$0.0061、Jev は 168・0・0.13 秒（0.18 秒）・$0.0040、Liquid の d1.2-ultra は 173・1・0.25 秒、d1.2 は 172・0・0.25 秒。上の 6 つ（176〜180）の差は、測るたびに動く幅の中。Perplexity は、直接頼むと OpenRouter 経由より 0.17 秒速い。サーバーの `pplx-decider-direct` の印は、直接の V1.2 の行に付ける
- **Liquid AI の判定モデル d1.2 と d1.2-ultra、Nace の Drex Max v1.1 も測ったが、入れない（2026-11-20）:** Liquid は Jev と同じ形の口（`POST https://api.liquid.ai/decisions/v1/systemone`、`LIQUID_API_KEY`。入力 100 万トークン d1.2 が $0.02、d1.2-ultra が $0.042、出力は無料）。0.9.6 の辞書（基本用語あり）と、下の「基本用語は似ているだけでは候補にしない」を入れた候補で、同じ 189 回を同じ日に測った（正解・聞けなかった回数・応答の中央値・料金。`split_eval terms-jev d1.2`）: d1.2 は 173・0・0.28 秒・$0.0008、d1.2-ultra は 174・0・0.27 秒・$0.0017、Perplexity Decider V1.2 は 176・1・0.49 秒・$0.0010、Drex Max v1.1（Nace に直接、`drex-max-v1.1`）は 177・0・0.41 秒・$0.0030、Drex Max（OpenRouter）は 178・2・0.55 秒・$0.0033。Liquid は 0.2 秒速いが、ふつうの言葉を用語にする（d1.2 は「ストーカー」と「アイビーリーグ」、ultra は「アイビーリーグ」）。Drex Max v1.1 は、アカウントごとの 1 分あたりの回数の上限があり、続けて送ると 189 回中 51 回が 429 になった（上の値は 0.9 秒ずつ空けて測った。料金は Drex Max の単価 $0.06 で数えていて、v1.1 の単価は確かめていない）。どれも 173〜178 で、63 文では差と言い切れない。どのモデルでも外す 9 回（「ビバップのフック」「インフェルノスのアフターバーン」「ワーデンのウルト」）は、候補の出し方の側
- Nace に直接聞いた Drex Max（`POST https://console.nace.ai/v1/systemone`）は 178・0.39 秒・$0.0036。OpenRouter を通すより少し速いだけで、OpenAI に直接聞く Decisions（0.22〜0.27 秒）より遅い
- OpenRouter の無料のモデルに回す口（`openrouter/free`。`terms_eval.rs` で用語と翻訳を同時に聞く形）は、字幕には使えない。63 文を 1 回ずつで、用語の正解は 22、失敗 32（半分が 30 秒の待ち時間切れ）、応答は平均 22 秒。どのモデルに当たるかは毎回違う（9 種類）。推論を止める指定を付けると、指定を知らないモデルが断って 12 だった
- PC の中で動くモデルも測った（Apple M5 Pro、メモリ 64 GB）。どれも、モデルと一緒に配られている開発元のコードで動く
  - 翻訳の PLaMo 3 Translate（MLX の 4 bit 版、`experiments/local_translate_eval.py`。用語は用語集の機能で「話した言葉 → `⟦英語名⟧`」と渡す。63 文を 1 回ずつ、英語とロシア語を順に訳す時間）: 2B は用語が崩れなかった文が 59、中央値 0.60 秒（遅いとき 0.84 秒）、メモリ約 2.7 GB。0.8B は 48、0.25 秒、約 1.1 GB で、ヒーローの名前ごと落とすことが多い（「ケルビンのアイスパスで逃げられた」が「I got out on ⟦Ice Path⟧.」）。2B は Qwen-MT-Flash と同じくらい用語を守り、1 言語なら同じくらいの速さ。ライセンスは、個人と非商用は無料、商用は売上 10 億円以下なら登録して無料
  - 判定の Perplexity Decider Flash V1.2（45 億パラメータ、重み約 9 GB。`experiments/local_decider_server.py` で Jev と同じ形の口にして、同じ候補と問いを送る）: GPU（MPS）で 189 回中 162、中央値 1.0 秒（遅いとき 1.4 秒）、GPU のメモリ約 19 GB（開発元のコードは CUDA 以外では 32 bit で読む）。問いを 1 つずつに分けると 168 で、遅いときが 2.1 秒。CPU だけだと中央値 6 秒で、63 回中 48 回が 8 秒の待ち時間切れ。精度は OpenRouter の同じモデル（165）と同じだが、API（0.2〜0.4 秒、189 回で 1 セント未満）より遅く、ゲームと同じ PC の GPU を 19 GB 使うので、入れない
  - PLaMo の 2B は llama.cpp（0.9.0、`llama-server` の `/completion` に同じ形の文を送る。GGUF の Q4_K_M、1.8 GB）でも動き、Windows でも同じ形で使える。用語が崩れなかった文は 59〜60。Metal で中央値 0.44 秒（遅いとき 0.60 秒）、メモリ約 2.3 GB。CPU だけだと 8 スレッドで 1.3 秒（遅いとき 1.9 秒）、4 スレッドで 2.0 秒（遅いとき 2.8 秒）、メモリ約 3.6 GB
  - PLaMo のライセンス（PLaMo Community License、2026-11-09 改定）は、個人と学術の利用を超えるものをすべて商用とし（製品やサービスの開発と提供を含む）、商用は登録と、売上 10 億円以下が条件。モデルを人に渡すときは、ライセンスの写しを渡して守らせ、「Built with PLaMo」と書く。訳文は表示なしで出せる。収益のある配信で使う人は、それぞれ登録が要ると読める
  - 文字起こしの Haas-ja v1.0（6 億パラメータ、Apache 2.0）は、開発元のコードだと Linux と NVIDIA の GPU が要るが、speech.cpp（0.10.1。MIT。Metal、Windows と Linux は Vulkan、CPU）の GGUF 版で動く（`experiments/stt_eval_speechcpp.py`、各 3 回）。文字誤り率は sample01 で 3.2%、sample02 で 4.9%（「拡マガ」を「角マガ」、「遺物」を「異物」）で、Grok と同じくらい。録音 1 本（22 秒と 29 秒）の認識は GPU で 0.07 秒、CPU だけ（4 スレッド）で 1.0〜1.5 秒。Q8_0（0.66 GB）と Q4_K（0.35 GB）で文字誤り率は同じ。辞書の公式名を全部（約 600 件）用語として渡すと、sample02 で話していないアイテムの名前を書き、16.7% に落ちた（用語は絞らないと渡せない）。途中の字幕は作れない（録音を最後まで聞いてから書く）
  - Chrome と同じ文と録音で比べた（`experiments/chrome_eval.mjs`。別のプロファイルの Chrome 157 を CDP で動かし、認識には録音を偽のマイクとして聞かせる）。翻訳（Translator に、アプリと同じく用語を英語名に置き換えた文を渡す。63 文）は、英語名が訳文に残った文が英語で 41、ロシア語で 19（両方残ったのは 19）。PLaMo 2B は 60 と 60。Chrome は名前の大文字と小文字を変え（「napalm」「METAL SKIN」「SEVEN」）、ロシア語では名前を訳す（Metal Skin →「металлической кожи」、Silver →「серебро」）。ゲームの言い回しも外す（「ウルト二連発」→「two worts in a row」）。ただし 2 言語で約 10 ミリ秒と速い。この結果から、訳文の英語名は大文字と小文字を区別せずに探すようにした（`translation.ts` の `findWord` と `mt.rs`。原文で見つけた用語だけを探すので、ふつうの言葉と取り違えにくい）。同じ訳文で数え直すと、英語は 41 → 59。ロシア語は名前ごと訳されるので 19 のまま。FuguMT（日本語 → 英語だけ。Mojicast の英訳。CTranslate2 の int8、CPU の 4 スレッド、Mojicast と同じ beam 8。`experiments/fugumt_eval.py`）に同じ形の文を渡すと、英語名が残った文は同じ数え方で 59（`⟦ ⟧` で囲むと 55、置き換えないと 29）、1 文 0.055 秒、メモリ約 0.3 GB。用語は Chrome と同じだけ残るが、意味を取り違えやすい（「逃げられた」を rescued、「KelvinのIce Path」に存在しない nephew を足す）。英語しか訳せず、ライセンスは CC BY-SA 4.0。認識（各 3 回、確定した文をつなげたもの）の文字誤り率は sample01 で 4.0%（「いやヘイズの」→「や平日の」）、sample02 で 6.9%（「拡マガ」→「カクマガ」「角マガ」、「最終盤」→「最終話」）で、Haas-ja（3.2%、4.9%）のほうが少し良い。録音 2 本だけなので、差は確かとは言えない
- Decisions の形が外したのは、ふつうの言葉を用語にする（ポケットWi-Fi）、候補に出ない呼び方（ビバップの「フック」）、聞き違いのヒーローを用語にしない（インフェルノス）。Luna に辞書の全部を渡す形は、ふつうの言葉（シルバー帯、アポロチョコ、レム睡眠）を 33 回中 13〜21 回用語にしたが、Decisions の形は 3 回
- 用語だけを聞いても、安いモデルの判定は伸びなかった（Luna は 75% → 79%）。伸びたのは、聞き方を「探して区切る」から「候補を確かめる」に変えたとき
- Qwen-MT の Plus と Lite は括弧を外すか名前を訳すことが多く、使えない（2026-11-12 に同じ 63 文で測り直した。189 回のうち用語が崩れなかった回数、英語 / ロシア語、応答の中央値、料金。発話の間は 1.5 秒）: Lite は 54（82 / 54）・0.27 秒・$0.0087 で、英語でも括弧ごと外す（「The Infernus’s Napalm」）。Plus は 127（180 / 133）・0.31 秒・$0.18 で、英語は守るが、ロシア語で括弧の中の名前を訳す（`⟦Инфернус⟧`、`⟦Липкой бомбы⟧`）。料金は Flash の約 15 倍。同じ条件の Flash は 176（186 / 179）・0.25 秒・$0.012 で、3 つの中でいちばん良く、いちばん速い。Qwen3.8-LiveTranslate は声から直接訳すので、用語を先に決められず、確定の字幕とも文がずれる（途中の訳の候補にはなる）
- **汎用の LLM に訳させる形も測り、Qwen3.8 Flash と GPT-6 Luna を選択肢に足した（2026-11-21。測ったのは Qwen3.8 Flash、GPT-6 Luna、Claude Haiku 5.5）:** きっかけは、翻訳専門のモデルの回数の上限（9.6。Qwen3.8 Flash は 1 分あたりのトークン数で決まり、いちばん下の段でも 1 分 250 万トークン。単価は入力 100 万トークン $0.15、出力 $0.47 で、Qwen-MT-Flash とほぼ同じ）。測り方は 2 つあり、結果が食い違う。**(1) 評価用の送り方**（`split_eval translate MODEL`。正解の用語を `⟦英語名⟧` に置き換えた文を、用語の一覧と一緒に構造化出力で 1 回送り、2 言語をまとめて訳させる。名前の語尾が変わったもの・括弧の中を訳したものも「崩れた」と数える厳しい数え方。189 回中、崩れなかった回数・英語 / ロシア語・応答の中央値・料金）: 推論なしで、GPT-6 Luna は 184（185 / 187）・1.61 秒・$0.0111、Qwen3.8 Flash は 177（178 / 185）・1.36 秒・$0.0118、Claude Haiku 5.5 は 174（185 / 177）・1.62 秒・$0.0088。同じ日の Qwen-MT-Flash は 174（185 / 177）・0.28 秒・$0.0118、Hy-MT2 は 148（175 / 156）・0.68 秒・$0.0049。推論をさせると（モデルの名前に `@強さ` を付ける）、数ポイント上がる代わりに遅く高くなる: Luna の低は 188・2.22 秒・$0.0200、Haiku の低は 174・1.62 秒・$0.0095、中は 182・2.05 秒・$0.0253、高は 183・2.53 秒・$0.0359。Qwen3.8 Flash は推論をさせると 8 秒の待ち時間に収まらない（189 回中 177 回が時間切れ）。**(2) アプリと同じ部品**（`split_eval pipeline pplxDecider+…`。Perplexity Decider で用語を決め、`mt::Translator` が翻訳先ごとに 1 回ずつ送る。汎用の LLM には PC の中の Gemma と同じ指示文を system で渡し、推論は止める。数えるのは、アプリが訳文の名前を用語として出せたか。189 回中、2 言語とも訳文の名前が崩れなかった回数・英語 / ロシア語・用語の判定も合っていた回数・判定を含む応答の中央値・料金）: Hy-MT2 は 183（185 / 186）・174・1.23 秒・$0.0059、GPT-6 Luna は 182（183 / 185）・170・1.94 秒・$0.0081（4 秒の待ち時間で、訳が抜けた回が 3）、Qwen-MT-Flash は 178（184 / 181）・167・0.83 秒・$0.0127、Qwen3.8 Flash は 165（182 / 170）・156・1.44 秒・$0.0087。用語の判定が合っていた回数は、どれも 174〜177（翻訳とは関係がない）。(2) では、Luna は Hy-MT2 と同じくらい名前を守るが、いちばん遅い。Qwen3.8 Flash は、言語ごとに送る形だとロシア語で名前を訳すことが増え、いちばん下になる。(1) で見えた「汎用の LLM のほうが良い」という差は、送り方と数え方によるもので、アプリの字幕では今ある Hy-MT2 を上回らない（先に (1) だけを見て「Luna がいちばん良い」「Qwen3.8 Flash は質がいちばん良い」と読んだのは誤り）。残る利点は、Qwen3.8 Flash が回数の上限に当たりにくいことだが、名前を守れないので、おすすめにはしない（2 言語をまとめて構造化出力で訳させる (1) の形なら、ロシア語は 185 だった）。どちらも Hy-MT2 を上回らないが、v1.0 までは選択肢を増やす方針なので、工程ごとの選択肢には足した（`TranslationEngine::Qwen38Flash`、`Gpt6LunaMt`。自分のキーで使う。ベータの中継は Hy-MT2 だけを通すので、ベータのコードでは使えない）
- **Qwen3.8 Flash より安い汎用のモデルを、OpenRouter と Groq で測った（2026-11-24。選択肢には足していない）:** 上の (1) の評価用の送り方（`split_eval translate`）に、OpenRouter の汎用のモデル（`openrouter:会社/モデル`。`chat/completions` に同じ指示文と構造化出力で送り、推論は `reasoning.effort: none` で止める。料金は答えの `usage.cost`）と、Groq に直接送る形（`groq:モデル`。料金は単価とトークン数から数える）を足した。基準の 4 つも同じ日に測り直した。189 回中、崩れなかった回数（英語 / ロシア語）・失敗・応答の中央値・料金: Gemma 4 26B A4B は 182（183 / 185）・2・0.73 秒・$0.0063、DeepSeek V4.1 Flash 1017 は 179（181 / 181）・4・0.98 秒・$0.0123、GLM 5.3 Flash は 177（178 / 184）・2・1.25 秒・$0.0089（推論を止められないので `@low`）、Groq の GPT-OSS 120B は 176（176 / 186）・3・0.86 秒・$0.0290（推論を止められないので `reasoning_effort: low`）、Qwen3.7 Flash は 175（181 / 181）・1・1.21 秒・$0.0029、DeepSeek V4.1 Flash は 166（176 / 168）・6・0.92 秒・$0.0170、Ling 3.0 Flash は 119（120 / 125）・54・1.00 秒・$0.0007（失敗は、答えが 8 秒で終わらない時間切れ）、Ministral 3 8B は 117（165 / 128）・1・1.65 秒・$0.0053（ロシア語で名前に語尾を付ける、名前を訳す）、Hy4 Flash は 102（143 / 104）・42・2.23 秒・$0.0022（失敗は時間切れ。ロシア語の訳に日本語が残る）、Groq の GPT-OSS 20B は 79（80 / 81）・104・0.43 秒・$0.0069（失敗のほとんどは、答えが決めた形の JSON にならず Groq に断られた回）。基準は、Claude Haiku 5.5 が 173（184 / 177）・1・1.24 秒・$0.0088、Qwen3.8 Flash が 171（173 / 180）・0・1.04 秒・$0.0116、Qwen-MT-Flash が 164（176 / 167）・10・0.26 秒・$0.0112（失敗は回数の上限）、Hy-MT2 が 156（173 / 164）・1・0.65 秒・$0.0049。時間切れの回は答えを読めないので、料金に入っていない（Ling 3.0 Flash と Hy4 Flash の料金は、実際より少ない）。同じモデルでも 11-21 と数ポイント違う（Qwen3.8 Flash は 177 → 171、Hy-MT2 は 148 → 156）ので、数ポイントの差は順位と読まない。Qwen3.8 Flash より安くて同じくらい名前を守るのは、Gemma 4 26B A4B（約半額で、応答も 0.73 秒と速い）と Qwen3.7 Flash（4 分の 1）。Groq は出だしが速いと聞いて測ったが、推論を止められないぶん、120B の応答は 0.86 秒で OpenRouter の Gemma 4 より遅く、料金はいちばん高い。Groq は、無料の段（1 分 8,000 トークン）では続けて送ると 189 回中 165〜170 回が 429 で断られた（4 秒おきに送ると 120B は 183・0.81 秒、20B は 88・失敗 97 で、20B の失敗は上限のせいではない。Developer の段に上げて、ほかと同じく続けて送った数字が上のもの）。上の (2) のとおり、この数え方の差はアプリの字幕での差とは限らないので、選択肢に足すなら、アプリと同じ部品（`pipeline`）で測ってから決める。**測定結果は LP の `/models` に載せた:** 載せるモデルは `experiments/models.json` に並べ（名前、送り先、注記、「おすすめ」の印）、数字は LP のビルドが生の結果（`split_eval.terms_cases.json`）から読む（`web/src/lib/models.ts`。手で写さない。189 回でない結果は並べられず、ビルドが止まる）。測った日は、評価ツールが `summary.at` に書く（この欄より前の結果は、`models.json` の `measured` に、結果がリポジトリに入った日を書く）。用語の判定の表は、候補の出し方を直した 2026-11-20 に同じ日に測った 5 つだけを載せた（それより前の結果は、候補の出し方が違うので並べない）
- **翻訳の測定を、アプリと同じ拾い方でも数えるようにした（2026-11-24。LP の表の主な数字はこちら）:** 上の厳しい数え方（`problems`。`⟦英語名⟧` が括弧ごと残ったか）は、アプリの字幕より悪く見える。アプリは訳文を受け取るとき（`mt.rs` の `tokens`）、括弧がなくても、引用符で囲まれていても、大文字と小文字が違っても、英語名を探して用語にするので、括弧を外すだけのモデルは字幕では用語を出せている。`mt::shown_names`（中身は `tokens`）で訳文から拾えた名前が、渡した名前と数まで同じなら「出せた」と数える（`summary.shown` の `en`・`ru`・`both`。厳しい数え方の `ok` は残す）。前の結果は、記録してある原文と訳文から、API を呼ばずに数え直した（`split_eval recount --cases …`）。189 回中、2 言語とも出せた回数（英語 / ロシア語）と、かっこの中に厳しい数え方: 今日測ったものは、Hy-MT2 30B-A3B が 188（188 / 188。156）、Claude Haiku 5.5 が 188（188 / 188。173）、Gemma 4 26B A4B が 187（187 / 187。182）、Groq の GPT-OSS 120B が 186（186 / 186。176）、GPT-6 Luna が 186（186 / 186。184）、Qwen3.7 Flash が 185（187 / 185。175）、GLM 5.3 Flash が 184（185 / 185。177）、Qwen3.8 Flash が 180（189 / 180。171）、DeepSeek V4.1 Flash 1017 が 176（185 / 176。179）、Ministral 3 8B が 176（184 / 176。117）、Qwen-MT-Flash が 165（177 / 167。164）、DeepSeek V4.1 Flash が 154（183 / 154。166）、Ling 3.0 Flash が 129（135 / 129。119）、Hy4 Flash が 129（147 / 129。102）、Groq の GPT-OSS 20B が 83（85 / 83。79）。11-12 に測ったものは、Hy-MT2 7B が 164（188 / 164。120）、Qwen-MT-Plus が 133（186 / 133。127）、Hy-MT2 1.8B が 131（182 / 136。101）、Qwen-MT-Lite が 84（189 / 84。54）。読み取れること: 「おすすめ」の Hy-MT2 30B-A3B は、厳しい数え方ではいちばん下の組だったが、アプリの拾い方ではいちばん上（括弧を閉じ忘れるだけで、名前は残る）。Ministral も語尾を付けるだけで名前は残る。Qwen-MT-Lite は英語では 189 回とも出せるが、ロシア語で名前を訳すので使えない（前の「英語でも括弧ごと外すので使えない」は、厳しい数え方での話）。逆に、厳しい数え方より下がるモデルもある（DeepSeek の 2 つ）。考えている途中の文や別の案を訳文に書き足し、名前が余計に出るためで、字幕にはその文がそのまま出る
  - **残りの選択肢も、同じ拾い方で数え直した（2026-11-25。API は呼ばず、残っていた訳文から）:** 操作パネルの翻訳の数字のうち、Chrome の翻訳と GPT-6.1 Terra は前の数え方のままだった。Chrome の翻訳（`local_translate_eval.json`、63 文）は英語 59・ロシア語 19 で、94% / 30% のまま変わらない（大文字小文字の違いは拾えるが、ロシア語は名前を訳してしまう）。GPT-6.1 Terra（`terms_eval.terms_cases.json`、189 回）は英語 186・ロシア語 185 で、99% / 99% から 98% / 98% にした（失敗の 1 回も分母に入れる。ほかの行と同じ）。PC の中の Gemma 4 E4B は、もう同じ拾い方の数字（63 / 63）。数え直しは、`split_eval` が書いた `shown` をすべて再現できることを確かめた写しで数えた（`mt::shown_names` と同じ決まり）
- **Gemma 4 26B を、自分のキーで使う翻訳の選択肢に足した（0.10.1。`TranslationEngine::Gemma26b`、OpenRouter の `google/gemma-4-26b-a4b-it`）:** サーバーの「おすすめ」は 11-24 から Gemma で訳しているのに、アプリには同じモデルの選択肢がなく、自分のキーでは選べず、「Deadlock字幕のサーバー」に正確さと速さの数字も出なかった（`engines.ts` の `SERVER_TASKS` は、サーバーのモデルと同じ選択肢の数字を出す）。頼み方はサーバーと同じ（`mt.rs` の `ask`。汎用の LLM への指示文、`reasoning: { enabled: false }`、送った文を残さない会社だけに回す `provider: { data_collection: "deny" }`）。OpenRouter に送るモデルが 2 種類になったので、指示文の形は会社ではなく「翻訳専門のモデルか」（`dedicated`）で先に分ける。画面の翻訳の正確さ（英語 / ロシア語）は、測り直してある 5 つ（Qwen-MT-Flash、Hy-MT2、Qwen3.8 Flash、GPT-6 Luna、Gemma 4 26B）を、アプリと同じ拾い方の数字にそろえた（Hy-MT2 は 99% / 85% から 99% / 99%。前の数字は、括弧ごと残ったかを見る厳しい数え方だった）。Chrome の翻訳・PC の中の Gemma・GPT-6.1 Terra は測り直していないので、前の数字のまま
- **Inkling 2 Mini も測った（2026-11-25。選択肢には足していない）:** Thinking Machines の小さいモデルで、OpenRouter での単価は Gemma 4 26B とほぼ同じ（入力 $0.075、出力 $0.30 / 100 万トークン）。同じ送り方（`openrouter:thinkingmachines/inkling-2-mini`）で、189 回中、アプリの拾い方で英語 188・ロシア語 187、括弧ごと残ったのは 169（172 / 185）、失敗 1（時間切れ）、応答の中央値 0.65 秒、$0.0073。同じ日に測り直した Gemma 4 26B は 188・186、183（185 / 186）、失敗 1、0.67 秒、$0.0058（測り直した結果は残していない。表の Gemma の行は 11-24 のもの）。用語と速さは同じで、料金は 25% ほど高い。訳は、読んだ 15 文ほどでは Gemma のほうが自然だった（Inkling は「セブンでいいか」をロシア語で「7 階でいい？」、「壁抜けた」を wall-walked と訳した）。替える理由がないので、選択肢にもサーバーにも足していない
- **Google に直接頼む Gemini 3.5 Flash-Lite も測った（2026-11-24。選択肢には足していない）:** Gemini の OpenAI と同じ形の口に、ほかの汎用のモデルと同じ指示文で送る（`split_eval translate gemini-3.5-flash-lite`）。推論は指定しない（`reasoning_effort: none` は 400 で断られる。`minimal` と `low` は通るが、速さは変わらなかった）。189 回中、アプリの拾い方で 2 言語とも出せたのは 186（英語 188 / ロシア語 186。厳しい数え方は 181）、失敗 1、応答の中央値 0.85 秒（遅いとき 1.03 秒）、$0.0334（入力 100 万トークン $0.30、出力 $2.50）。名前は Gemma 4 26B A4B（187・0.73 秒・$0.0063）と同じくらい守り、応答のばらつきはいちばん小さいが、料金は約 5 倍で、測った中でいちばん高い。前の結果（63 回。無料枠のキーで 8 秒かかっていた）は、これで置き換えた。Google に直接の Gemma 4（`gemma-4-26b-a4b-it`、`gemma-4-31b-it`）は、訳す前に長く考えて 12〜15 秒かかり、止める指定も断られたので使えない（189 回は測っていない）。**LP の「おすすめ」の印は、ページを開いたときにサーバー（`GET /v2/models`）に聞く:** 管理画面で替えられるので、手で書いても、ビルドのときに読んでも、すぐ古くなる。`experiments/models.json` には、サーバーでのモデルの名前（`server`。`tasks.ts` のキー）を書き、ページのスクリプトがその名前で行を探して印を出す。表にないモデルなら、名前（`label`）だけを一文で出す。読めなければ印なしのまま。ブラウザから読めるよう、この口だけ `Access-Control-Allow-Origin: *` を付けた（コードを使わない、誰でも読める中身。ほかの口には付けない）
- Tencent の翻訳専門のモデル Hy-MT2（Apache 2.0。OpenRouter の `chat/completions` に、モデルの説明にある指示文で送る。system はなく、設定は説明の勧める値。各 189 回、用語が崩れなかった回数、英語 / ロシア語、応答の中央値、料金）: 30B-A3B は 161（187 / 161）・0.77 秒・$0.0050、7B は 120（148 / 137）・0.72 秒・$0.0048、1.8B は 101（162 / 117）・0.68 秒・$0.0028。Qwen-MT-Flash（168、176 / 171、0.25 秒、$0.011）と比べ、30B-A3B は英語でよく守り、ロシア語で少し落ち、料金は半分、応答は 3 倍（OpenRouter を通した時間）。訳はゲームの話し言葉らしい（「I tanked it with ⟦Ivy⟧’s ⟦Stone Form⟧.」）。小さい 2 つは、ロシア語で括弧の中まで訳し（`⟦Металлическая кожа⟧`）、頼んだ言語と違う中国語や、絵文字、指示文の見出しを書くことがある。原文をそのまま渡して用語を指定（「話した言葉 translates to `⟦英語名⟧`」）で伝える形は、30B-A3B で 162、7B で 143、1.8B で 62 で、大きいモデルでしか効かない
- 従来の翻訳 API は文字数で数え、Qwen-MT-Flash より 6〜15 倍高い（100 万文字で Azure $10、Amazon $15、Google $20。比較サイトの値。189 回は約 6,600 文字）。測っていない
- DeepL は用語をいちばん守るが、Qwen-MT-Flash の 10 倍以上高く、無料プランは回数の上限が厳しい
- 前の 37 文（9.3 の正解は Terra の答え）でも測ったが、候補の出し方をその文を見て直したので、数字は参考（Decisions の形は 99/111）

### 9.8 PC の中の文字起こし（`local.rs`）

確定の文字起こしを、PC の中で動く Haas-ja v1.0（Apache 2.0、日本語だけ）にできる。無料で、音声は PC から出ない。精度は Grok と同じくらいで、Chrome より少し良い（9.7 の実測。録音 2 本だけ）。途中の字幕は作れない（録音を最後まで聞いてから書くモデル）ので、途中の字幕は今までどおり Chrome か GPT-Live-Transcribe。

- **動かし方:** speech.cpp（MIT。Metal、Windows と Linux は Vulkan、CPU）を別のプロセスで立て（`speech serve haas-ja-v1.0:q4_k --port N`）、OpenAI と同じ形の口（`/v1/audio/transcriptions`）に発話の WAV を送る。アプリに組み込まず別のプロセスにするのは、C++ のビルドをアプリのビルドに入れずに済み、落ちてもアプリを巻き込まないため。プロセスは字幕を止めると終わる（`kill_on_drop`）
- **入れ方:** 初めて使うときに、GitHub のリリースの zip（版は `local.rs` に固定。Mac は 6 MB、Windows は 30 MB）を取り、SHA-256 を確かめてからデータフォルダの `speech/` に置く。モデル（Q4_K、約 0.35 GB。Q8_0 と文字誤り率が変わらなかった）は speech.cpp が初めての起動で Hugging Face から取る（版は speech.cpp が決めている。`SPEECH_MODEL_DIR` で同じフォルダに置かせる）。待っている間は、操作パネルに「準備しています」と出す（`ServerMsg::TranscriptionStatus` の `preparing`）。M5 Pro で、初回は約 55 秒、22 秒の録音の認識は 0.07 秒
- **途中の字幕（`stt/local.rs`）:** 途中の字幕にも選べる（0.6.0-rc.5）。Haas-ja は最後まで聞いてから書くモデルなので、話している発話を、始まりから今までまとめて 0.3 秒おきに認識し直し、そのたびに発話の文字を置き換える（`Delta::whole`）。途中の字幕と確定は、同じ 1 つのプロセスを使う。録音をアプリの区切りで 3 つの発話にして流すと、文字は 0.3〜0.7 秒おきに進んだ（M5 Pro の GPU。`cargo test -p overlays-core haas_ja_writes -- --ignored --nocapture`）。言い出しは書き直しで揺れる（「いいね。」→「でね、僕の」）。speech.cpp の Realtime の口（OpenAI と同じ形）も試したが、2 回続けて同じだった先頭しか返さないので、言い出しが揺れる発話では 7 秒のあいだ 2 文字しか出なかった。CPU だけのときと、ゲーム中の負荷は測っていない
- **用語は渡さない:** 辞書の公式名を全部渡すと、話していない用語を書いた（9.7）
- **動かない PC:** Intel の Mac（配布物がない）と、日本語以外の話す言語。始めるときにエラーで止める
- **確かめていないこと:** Windows の実機（配布物の SHA-256 と中身は確かめたが、動かしていない）と、ゲームが GPU を使っている最中の速さ。rc.4 まで使っていた別プログラム（SenseVoice）は、Chrome より精度が低く、ダウンロードも要るのでやめた（9.6）。今回は精度が Chrome と同じか少し良く、選んだ人だけがダウンロードする
- **確かめ方:** `cargo test -p overlays-core haas_ja -- --ignored --nocapture`（本物をダウンロードして、録音を文字にする）

### 9.9 PC の中の LLM（`llama.rs`）

翻訳と用語の判定を、PC の中で動く Gemma 4 E4B（Apache 2.0）にできる（0.7.0。`TranslationEngine::Gemma`、`TermsEngine::Gemma`）。無料で、字幕の文字は PC から出ない。配信用の PC が別にある人や、GPU に余裕のある人向け（9.7 の実測と見立て）。文字起こしを Haas-ja（9.8）にすれば、Google と会社のどこにも音声と文字を送らずに、字幕と翻訳を作れる。ふりがなは、辞書より悪かったので足していない（9.7）。

**ローカルのモード（0.7.0-rc.2。`Engines::LOCAL`）:** 途中の字幕は Haas-ja、確定は Whisper large-v3-turbo、用語と翻訳は Gemma 4 E4B、ふりがなは辞書。音声も字幕の文字も PC から出さない（辞書とモデルのダウンロード、ランクの取得は別）。0.6.0-rc.11 でモードから外した「ローカル」（途中も確定も Haas-ja）は、カタカナの用語に弱く、用語と翻訳が外に出るので名前が誤解を招いた。今回は、確定の Whisper にヒーローの名前を渡せて（207 個中 194。Haas-ja は 177）、用語と翻訳も PC の中なので、名前どおりになる。途中の字幕を Whisper に統一すると、プロセスは 1 つ減るが、話している間の半分は GPU が動く（Haas-ja は 4%。9.10）ので、途中の字幕は Haas-ja にした。Haas-ja は日本語だけなので、ほかの言語では途中の字幕を出さず、speech.cpp も立てない（`Settings::plan`、`Settings::uses_speech`）。Windows の実機で、速さと GPU のメモリ、ゲーム中の FPS を確かめてから、正式版に残すかを決める。**「その他のモード」（rc.2 のあと。`ModePicker.svelte`）:** モードの一覧は、迷わず選ぶための場所で、初めから見えるのは、キーなしで無料で始められる 3 つ（「おすすめ」「Chrome」「Chrome+」）。初めは「最高精度」を見せて「Chrome+」をその他に入れていたが、入れ替えた: 最高精度は OpenAI のキーが要り、月 約 8,100 円かかるのに、「おすすめ」との差は数ポイントで、選ぶ人が限られる。Chrome+ は、Chrome の人がサーバーを使わないまま用語を良くできる次の一歩。見える 3 つが全部キー不要になるので、「キー不要」の札はやめた（キーが要るのは、最高精度の札にだけ書く）。Chrome+ は、アプリのページを通した動きと、ゲーム中の FPS を、正式版までに実機で確かめる。選ぶ人が限られるモードは、「その他のモード」を開くと出る（`MODES` の `more`。LP の表にも出さない。その中のモードを使っている間は、開いたまま）。入れているのは 3 つ。「Chrome+」（`Engines::CHROME_PLUS`）は、Chrome のモードの用語だけを、Chrome の中の Gemini Nano に確かめさせる（辞書の一致 43% → 71%。初回に Chrome が約 4 GB を取り、判定のたびに GPU を使う。既定にはせず、選びたい人が選ぶ。名前は、Chrome の上位版だと分かるように）。**モードの説明は札で出す（`MODES` の `traits`）:** 名前の横に、料金（か「ベータ期間中は無料」）と、選ぶ理由を 2 つまで、短い札で並べる（「無料」「使用メモリ最小」「GPU を使う」など）。下の文は、何で作るかだけにする。札は、PC の負担を書く: ローカルは「VRAM 12 GB 以上推奨」（「GPU を使う」「CPU を使う」は仕組みの言葉で、「高スペック PC 向け」はあいまいで、どちらも自分の PC で選んでいいかが読み取りにくい。12 GB は、AI の分の約 6 GB と、Deadlock の約 4 GB（RTX 3070 の実機での値）を足した目安。8 GB の GPU には収まらない。実際に 12 GB で足りるかは、まだ確かめていない）、Chrome+ は「VRAM 8 GB 以上推奨」（Gemini Nano は、判定のときだけでなく、モデルを載せている間ずっと VRAM を約 3 GB 使う。RTX 3070 の実機での値。Deadlock の約 4 GB と足して 8 GB。初めは「判定のたびに GPU を使う」と書いていたが、違った。「用語に強い」のような得の札は付けない: 「おすすめ」より強いと読める。何が良くなるかは、名前の「+」と下の文で伝わる）、クラウドは「使用メモリ最小」。「Chrome を使わない」は札にしない（クラウドだけに付けると、ローカルは使うように見える。どちらも使わないので、下の文に書く）。残りの 2 つは、名前を対にした（全部サーバーで作る「クラウド」と、全部 PC の中で作る「ローカル」。「おすすめ（Chrome なし）」という名前は、おすすめの派生に見えるのでやめた）。「クラウド」の得は、Chrome を開かないので PC の負担がいちばん小さいこと（アプリだけなら、メモリは約 20 MB。ユーザーの実機での値）で、説明に書く。「最低負荷」「軽量」という名前も考えたが、名前は仕組みのままにした。その他のモードの中なので、説明は短くする（細かい注意は、工程ごとの選択肢に書いてある）: 「クラウド」（`Engines::CLOUD`。「おすすめ」の途中の字幕も Qwen で作る。Chrome のウィンドウを開かず、音声を Google に送らない。ベータのコードで使える。上限に届くと Chrome の作り方に切り替わるので、そのときは Chrome が開く）と、「ローカル」。工程ごとの選択を自分で触らなくても、1 回で選べるようにしておく。**カスタムは一覧に入れない（rc.4）:** 自分で組んだ組み合わせは、選ぶものではなく今の状態（下の工程ごとの選択の結果）なので、モードのラジオボタンの列から外した。使っている間は、一覧の下に「カスタム: 下の工程ごとに選んだ組み合わせを使っています」と出す（どのモードも選ばれていない）。モードを使っていて、前のカスタムを覚えている間は、「前に組んだカスタムに戻す」を出す。**期待を上げすぎない（rc.2 のあと）:** Chrome で満足している人が選んで、がっかりしないよう、モードの説明に先に書く。選ぶ理由は「外に送らない」ことで、精度ではない: 文字起こしの正確さは Chrome と同じくらい（録音 2 本で、Chrome 93〜96%、Whisper turbo 94〜98%）。用語（辞書の一致 43% → Gemma 83%）と翻訳は Chrome より良いが、GPU を使わない「おすすめ」のほうが上（用語 94%）。ゲームと同じ GPU を使うので、余裕がないと FPS が落ちたり字幕が遅れたりする

- **動かし方:** llama.cpp（MIT）の `llama-server` を別のプロセスで立て（`--model … --n-gpu-layers 99 --ctx-size 8192 --parallel 4 --no-webui`）、OpenAI と同じ形の口（`/v1/chat/completions`）に頼む。別のプロセスにする理由は speech.cpp と同じ（9.8）。立てて待つ部分は、speech.cpp と共通（`sidecar.rs`）。翻訳と用語の両方に選んでも、プロセスとモデルは 1 つ。頼むことがなければ立てない（翻訳先がない、Deadlock モードでない。`Settings::uses_llama`）。途中の字幕と確定が Chrome でも使える
- **翻訳（`mt.rs`）:** 用語を `⟦英語名⟧` に置き換えた文を、翻訳先ごとに同時に頼む（会社の翻訳専門のモデルと同じ流れ）。答えは文法（llama.cpp の GBNF）で縛る: 括弧の中には、その文の用語の名前しか書けない。用語のない文では括弧を書けない。括弧の直後に字を続けられない（`⟦Sticky Bomb⟧s` を防ぐ）。縛らないと 63 文中 8 文で名前が崩れ、縛ると 0（9.7）
- **用語の判定（`decide.rs`）:** 候補と問いは、会社の判定モデルに送るものと同じ（`Asker`）。問いを 1 つずつ同時に頼み、選択肢に A、B、… を振って、記号 1 文字だけを答えさせる（文法で縛る）。1 つでも答えが返らなければ、その文は辞書の一致のまま
- **考えさせない:** `chat_template_kwargs.enable_thinking = false`。考えを本文に書くと、字幕に間に合わない
- **入れ方:** 初めて使うときに、llama.cpp の配布物（GitHub のリリース。ビルドは `llama.rs` に固定。Mac は tar.gz 17 MB、Windows は Vulkan 版の zip 38 MB）と、モデル（Google の公式の GGUF `gemma-4-E4B_q4_0-it.gguf`、5.15 GB。Hugging Face の、版を固定した URL）を取り、どちらも SHA-256 を確かめてからデータフォルダの `llama/` に置く。モデルは `.part` のファイルに書きためて、止まったら次は続きから取る（`download::model`）。待っている間は、操作パネルに「準備しています」と出す（9.8 と同じ）。進み具合はまだ出していない
- **アプリと同じ処理で測った結果:** 用語の正解は 189 回中 156、訳文の用語は 189 回すべて崩れず、判定と 2 言語の翻訳を合わせて中央値 0.39 秒（遅いとき 0.66 秒。M5 Pro。`SPLIT_EVAL_LLAMA=… split_eval pipeline gemma+gemma`）
- **動かない PC:** Intel の Mac（GPU を使えないので配らない）。始めるときにエラーで止める
- **残ること:** アプリが強制終了されると、llama.cpp のプロセスが残る（speech.cpp も同じ。ふつうに終わるときと、字幕を止めたときは終わらせる）。途中でプロセスが落ちたら、立て直さない（訳と判定が付かなくなる。字幕を始め直すと戻る）
- **確かめていないこと:** 配布物を実際に取って動かす流れ（開発の PC では、同じビルドの Homebrew の `llama-server` で確かめた。配布物の SHA-256 と中身の場所は確かめた）。Windows の実機での速さと GPU のメモリ、ゲームが GPU を使っている最中の速さ。GPU のメモリが足りない PC での動き
- **確かめ方:** `LLAMA_TEST_DIR=… cargo test -p overlays-core local_llm -- --ignored --nocapture`

### 9.10 PC の中の Whisper（`whisper.rs`）

確定の文字起こしを、PC の中で動く Whisper にできる（0.7.0。`FinalSource::WhisperTurbo`、`WhisperLarge`）。無料で、音声は PC から出ない。Haas-ja（9.8）との違いは、用語を少し教えられること: ヒーローの名前（話す言語で、44 個）を `prompt` で渡すと、合成音声の 207 個の用語のうち turbo は 194、large-v3 は 203 を書けた（Haas-ja は 177、会社で一番良かった GPT は 191。3 章）。そのかわり、Haas-ja より 10〜25 倍遅く、GPU を使う。どの言語でも書ける。

- **モデル:** large-v3-turbo の q5_0（0.57 GB）と、large-v3 の q5_0（1.08 GB）。小さくしても、元と精度も速さも変わらなかった（turbo: 元 194 / q5_0 194。large-v3: 元 202 / q5_0 203）。録音 2 本の文字誤り率（ヒーローの名前を渡して）は、turbo が 1.6% と 5.9%、large-v3 が 1.6% と 4.9%
- **渡す用語はヒーローの名前だけ:** 辞書の公式名を全部渡すと効かず（Whisper が読むのは終わりの 224 トークンまで）、応答が 2.4 秒以上に延びる。日本語向けに鍛え直した kotoba-whisper v2 は、何も渡さなくても 164 で、用語を渡すと何も書かなくなる
- **動かし方:** whisper.cpp（MIT）の `whisper-server` を別のプロセスで立て（`--inference-path /v1/audio/transcriptions`）、発話の WAV と、言語、ヒーローの名前を送る。立てて待つ部分は、ほかと共通（`sidecar.rs`）
- **配布物は自分たちで作る（`.github/workflows/whisper.yml`）:** whisper.cpp の公式の配布物には、Mac の実行ファイルと、Windows の GPU 全般（Vulkan）用がない（Windows は CPU 用と、285〜685 MB の NVIDIA 専用だけ）。コミットを固定してビルドし（Mac は Metal、Windows は Vulkan、Linux は CPU。ほかの DLL が要らないように固めて、実行ファイル 1 つ）、zip と SHA-256 を、このリポジトリのリリース `whisper-v版` に載せる。「最新」にはしない（アプリの自動更新は、最新のリリースを見る）。アプリは、その zip とモデル（Hugging Face の、版を固定した URL）を取り、SHA-256 を確かめてからデータフォルダの `whisper/` に置く。faster-whisper は、GPU が NVIDIA だけで、Python ごと配ることになるので使わない（速さは測っていない）
- **途中の字幕（`LiveSource::Whisper`、`stt/local.rs`）:** Haas-ja と同じやり方で出せる（話している発話を、始まりから今までまとめて認識し直す。前の認識が終わってから 0.3 秒あけて次を頼む）。途中の字幕と確定は、同じ 1 つのプロセスとモデルを使う（確定が Whisper ならそのモデル、ほかなら turbo。`Engines::whisper`）。ヒーローの名前を渡せて、日本語以外でも出せるが、GPU の負担が大きい。合成音声 42 発話を、実時間で話しているものとして数えた（`experiments/stt_live_eval_local.py`。M5 Pro）:

  | | 1 回の認識（中央値） | 文字が進む間隔 | 話している時間のうち、認識していた割合 | 途中の文字の違い |
  |---|---|---|---|---|
  | Haas-ja（GPU） | 0.013 秒 | 0.31 秒 | 4% | 11.0% |
  | Haas-ja（CPU） | 0.056 秒 | 0.36 秒 | 16%（CPU） | 12.6% |
  | Whisper large-v3-turbo q5_0 ＋ ヒーローの名前 | 0.22 秒 | 0.52 秒 | 49% | 11.8% |
  | Whisper large-v3 q5_0 ＋ ヒーローの名前 | 0.39 秒 | 0.69 秒 | 73% | 13.0% |

  「途中の文字の違い」は、途中の文字を、同じモデルの確定の書き出しのうちいちばん近いものと比べた文字誤り率（言いかけの揺れ）。モデルによる差は小さい。確定より長く書いた（話していない続きを足した）のは、turbo が 299 回中 2 回、large-v3 が 202 回中 3 回、Haas-ja は 0 回。ローカルの組み合わせの既定は Haas-ja のまま（GPU をゲームに空ける）。Whisper は、日本語以外で途中の字幕を出したい人と、GPU に余裕のある人の選択肢。確定の依頼は、途中の依頼 1 回分（0.2〜0.4 秒）だけ待つことがある（whisper.cpp は 1 つずつ処理する）。アプリを通して動かすと（途中の字幕も確定も turbo、用語と翻訳は Gemma）、合成音声 3 発話で途中の文字が進み、訳文つきの確定まで出た。言い出しの短い音声に、話していない「はい。」を 1 回書いた（すぐ次の認識で置き換わる）
- **確かめたこと:** Mac で、リリースの zip を実際に取り、SHA-256 を確かめて広げ、Metal で合成音声を文字にした（上のテスト）。Mac の実行ファイルは、OS の部品だけを使う。Windows の実行ファイルが要る DLL は、OS のもののほかは `vulkan-1.dll` だけ。全部 PC の中の組み合わせ（途中の字幕 Haas-ja、確定 Whisper、用語と翻訳 Gemma）で、合成音声から訳文つきの字幕まで出た
- **確かめていないこと:** Windows の実機（速さ、GPU のメモリ、ゲーム中の動き。`vulkan-1.dll` は GPU のドライバーが入れるので、ドライバーのない PC では立ち上がらない見込み）。無音や雑音だけの区間を渡したときに、話していない文を書かないか（Whisper の知られた癖。アプリは声のある区間だけを切り出して渡す）
- **確かめ方:** `WHISPER_TEST_DIR=… cargo test -p overlays-core whisper_writes -- --ignored --nocapture`

### 9.11 ローカルの AI に使う GPU（`local.rs` の `Gpu`）

GPU が 2 つ以上ある PC（CPU に内蔵の GPU と、あとから付けた GPU）では、PC の中の AI（speech.cpp、whisper.cpp、llama.cpp）に、どの GPU を使うかを渡す（0.7.0-rc.4）。渡さないと、遅いほうで動く。Windows の実機（内蔵の AMD Radeon と RTX 3070）で、何も渡さないときの動きを一覧から読んだ（rc.3）:

- 一覧は `Vulkan0`（内蔵の Radeon、17 GB）、`Vulkan1`（RTX 3070、8.6 GB）の順。llama.cpp（`--list-devices`）と speech.cpp（`devices`）で、名前も並び順も同じだった（どれも ggml の Vulkan で数える）
- whisper.cpp は 0 番の GPU を使う（＝内蔵）。llama.cpp は、見つけた GPU に層を分けて載せる（内蔵の GPU は、PC のメモリを分け合うので空きが多く見え、多く載る）。speech.cpp は「最初の GPU」
- **メモリの多さでは選べない:** 内蔵の GPU のほうが多く見える。speech.cpp の一覧は、内蔵（`igpu`）とそうでないもの（`gpu`）を分けて出すので、それで選ぶ

**決め方（`local::pick`）:** 設定（`Settings::local_gpu`。GPU の名前）で選んだ GPU があれば、それ。なければ、内蔵でない GPU を優先し、同じ種類ならメモリの多いもの。GPU が 1 つ以下なら、何も渡さない（今までどおり、実行ファイルに任せる。Mac はいつもこちら）。

**渡し方:** 字幕を始めるときに、speech.cpp の `devices` で一覧を取る（数えるためだけに speech.cpp を使うので、Haas-ja を使わない組み合わせでも、PC の中の AI を使うなら speech.cpp を取る。Windows は 30 MB）。3 つとも同じ GPU に: speech.cpp と llama.cpp には `--device Vulkan1`、whisper.cpp には `--device 1`（`Vulkan` の後ろの番号）。llama.cpp は、1 つの GPU だけに載る。

**選ぶ画面（`LocalGpu.svelte`、`/api/rpc/gpus`）:** 「モード」のタブのいちばん下に、GPU が 2 つ以上あるときだけ出す。「自動（RTX 3070）」と、一覧（内蔵かどうかと、メモリ）。ゲームは外付けの GPU、AI は内蔵の GPU、と分けたい人が選び直せる（内蔵は遅い）。一覧は、speech.cpp を取ってあるときだけ出る（見るだけのためには取らない。PC の中の AI を一度動かすと出る）。変えると、字幕を始め直す。

**確かめたこと:** 実機の一覧の文字を読んで、RTX 3070 を選ぶこと（`local::tests`）。同じ一覧を返す見本を置いた環境で、画面に「自動（NVIDIA GeForce RTX 3070）」と出ること。**確かめていないこと:** 実機で、3 つとも選んだ GPU で動くこと（特に、whisper.cpp の番号が、一覧の番号と同じ GPU を指すこと）と、速さがどれだけ変わるか。RTX 3070 のメモリは 8 GB で、Gemma（約 5 GB）と Whisper と Haas-ja を載せると、ゲームの分が足りなくなるかもしれない

### 9.12 人の辞書（プロフィール。`people.rs`）

配信者（自分）と、よく名前を呼ぶ人（一緒に遊ぶ人やリスナー）の、言語ごとの名前・呼ばれ方（あだ名）・アイコンを入れてもらう（0.8.0。設定の `people`、「プロフィール」のタブ）。名前は、文字起こしがいちばん間違えやすい言葉で、翻訳でも崩れやすい。

- **用語の 1 種類として辞書に足す（`people::apply`、`EntityKind::Person`、参照は `person:{id}`）。** 辞書を配るとき（`assets::load_into`）に、設定の人を用語として足す。そうすると、今の仕組みがそのまま効く: 文字起こしへの用語のヒント（先頭に入れる。Whisper にはヒーローの名前と一緒に渡す）、PC の中の一致（名前と、呼ばれ方）、判定モデルの候補（「a person, the streamer or someone they play with」と説明する）、翻訳（その言語の名前に置き換える。名前のない言語は、ある名前で埋める）、字幕での強調とアイコン（黄みの色、丸いアイコン）。人を変えたら、辞書に足し直す（`AssetsInput.people`）
- **この PC にだけ置く。** 人の辞書を、サーバーで全員に共有することはしない（本人の同意がない、荒らしとなりすましを防げない、要るのは自分がよく遊ぶ数人だけ）。呼ばれ方は本人が書き、名前を LLM に送って別名を作らせない（`assets::aliases`）。共有は、ファイルの書き出しと読み込みで行う（下）
- **アイコン:** データフォルダの `people/` に、中身のハッシュを名前にして置く（差し替えると名前が変わるので、画面が古い画像を出し続けない。`GET /people/{file}`）。使われなくなった画像は、人を保存するときに消す。取り方は 3 つ: 画像を選ぶ（`POST /api/people/icon`。PNG・JPEG・GIF・WebP、4 MB まで）、ランクの表示につないである Steam のアカウントから（deadlock-api の `players/steam` の `avatarfull`）、Twitch か YouTube のチャンネルの URL から（ページの `og:image`。認証が要らない。ページの作りが変わると取れなくなる。Twitch の公式の API は認証が要るので、使うならサーバーで中継することになる）。URL は、この 2 つのサイトの https だけを受け付ける
- **書き出しと読み込み（`people::export`、`import`）:** 人の辞書を、アイコン（base64）ごと 1 つの JSON のファイルにして、一緒に配信する人に渡せる。書き出しは、ダウンロードのフォルダの `deadlock-jimaku-people.json` に置いて、場所を知らせる（操作パネルは、アプリの中でも OBS のドックでも開くので、保存の画面に頼らない）。「自分」の印は書き出さない（読み込んだ人から見れば、ほかの人）。読み込みは、今の一覧に足す。同じ id の人は置き換えるので、もう一度読み込んでも増えない
- **一覧（`PeopleTab.svelte`。0.14.0）:** 自分もほかの人も、1 つの一覧「プロフィール」に並べ、選んだ人だけ入力欄を開く（1 人だけ開く。初めは自分）。行には、アイコン、名前、呼ばれ方を出す。自分はいちばん上に置いて「自分」の印を付ける（まだいなければ、一覧の頭に自分を足す欄を出す）。それまでは「自分」と「一緒に遊ぶ人」の 2 つのカードで、どの人の入力欄もいつも開いていた。入れるものはほぼ同じで（違いは一人称の欄と Steam のアイコンだけ）、人が増えると画面が長くなり、リスナーの名前を入れる人には「一緒に遊ぶ人」という見出しが合わなかった。書き出しと読み込みは、一覧の見出しの右に置く。右の見本は、開いている人の名前で出す
- **見本（`PeopleTab.svelte`）:** 何の機能かが一目で分かるよう、タブのいちばん上に、入れた名前と一人称が字幕でどう見えるかを出す。字幕の部品（`Captions`）に、見本の文（「ちじ、ナイス！」と訳、「俺についてきて」と訳）を渡して、その場で描く。見た目は「字幕」のタブの設定のまま（大きさだけ、欄に収まるようにする）。辞書が変わったら、操作パネルも読み直す（`glossary.updated`）
- **効く条件:** 用語の強調と同じ（Deadlock モードがオンで、話す言語が日本語）
- **ひらがなとカタカナ（`people::called`）:** 文字起こしは、同じ音を、ひらがなで書くかカタカナで書くか決まっていない（「ちじ」と「チジ」、「ミリちゃんねる」と「ミリチャンネル」）。かなが 4 字以上の名前は、PC の中の一致が読みで比べるので、もともと拾える。3 字以下は、ふつうの言葉に当たるので読みでは比べない（用語の決まり。「皆」が「ミナ」）。人の名前は本人が入れたものなので、かなだけの名前と呼ばれ方は、ひらがなとカタカナを入れ替えた書き方も、呼ばれ方として辞書に足す（設定には書かない）。言葉の区切りで見るので、「ミリ」は「みりん」には当たらない。漢字とかなの入れ替え（「加藤」と「かとう」）はしない: 同じ読みの別の言葉（加糖、過当）に当たる。そのかなを、呼ばれ方に足してもらう
- **一人称（`Person::first_person`、`annotate::mark_first_person`）:** 自分に、一人称（「私」「俺」「僕」など。自分で入れる。空なら何もしない）を入れておくと、字幕のその言葉も自分の用語にして、アイコンと色を付ける。名前や呼ばれ方と違って、**原文の見た目だけ**を変える: 用語を決めて、翻訳に渡す文を作った**あと**に、原文のトークンに印を付ける（途中の字幕は `Annotator::annotate`、確定は `Finisher::finish` の終わり）。だから、翻訳では名前に置き換わらない（「私が行く」は "I'll go" のまま。用語として扱うと "Chiji will go" になる）。判定モデルには聞かない: 「私」「俺」「僕」は、ほぼ必ず話し手を指すので、言葉の一致だけで足りる（どのモードでも同じに動く）。言葉の区切り（形態素）で見るので、「私立」「下僕」「そのうち」には当たらない。「自分」は、「自分でやる」や相手を指す使い方があるので、入れないよう画面に書いた。人の言葉を真似た「『俺がやる』って言ってた」にも付くが、防がない
- **確かめたこと:** 切り離した環境で、Twitch・YouTube・Steam からアイコンを取れること、人を保存すると辞書に載ること、使わない画像が消えること。名前と呼ばれ方が、PC の中の一致で見つかり、翻訳に渡す文で英語の名前になること（テスト）。**確かめていないこと:** 実際の配信の音声で、名前の書き間違いがどれだけ減るか。オーバーレイでの見た目

### 9.13 ヒーローの名前のない「ウルト」と数字（使っているヒーローは外した）

0.8.0 で、配信者が使っているヒーロー（設定で選ぶか、Steam のアカウントの試合から取る。`playing.rs`）を覚えて、ヒーローの名前のない「ウルト」をそのヒーローのスキルの候補にしていた。0.9.1 で、機能ごと外した。

- **外した理由:** 得るものが小さく、外し方が悪い。効果は、翻訳の "ult" が公式名になってアイコンが付くことだが、"ult" のままでも見ている人に通じる。一方で、試合から取れるのは多くの人では前の試合のヒーロー（進行中の試合の一覧は上位 200 試合だけ）なので、ヒーローを変えた試合では別のヒーローのスキルの名前が出る。相手のウルトを「相手の」と言わずに話したときも、自分のスキルになる。間違えると翻訳にスキルの名前が入り、拾えないより害が大きい
- **今の決まり（`decide::candidates`）:** 「ウルト」は、文か前の発話に名前の出たヒーローのスキルから選ばせる。誰の名前も出ていなければ候補にしない。数字（「2」「2番」）は、ヒーローの名前のすぐ後ろ（「ヘイズの2」「ヘイズ2番」）だけ、そのヒーローのスキルの候補にする。前の発話にヒーローが出ていても、数字だけでは候補にしない。数字は普通の言葉にも出る（「1人」「1番いい」「10秒」）
- **消したもの:** `playing.rs`（deadlock-api の `/matches/active` と `/players/{id}/match-history` を見に行く処理）、設定の `playing`、ホームの「使っているヒーロー」のカード、判定モデルへの問いの「The streamer is playing …」の行。保存されている `playing` は、読まずに捨てる

### 9.14 PC の中の ReazonSpeech k2（`reazon.rs`、`crates/sherpa`）

確定の文字起こしを、PC の中で動く ReazonSpeech k2 v2（Apache-2.0、日本語だけ）にできる（`FinalSource::ReazonSpeech`）。無料で、音声は PC から出ない。Mojicast（配信用の字幕アプリ）の既定の認識。Haas-ja（9.8）や Whisper（9.10）との違いは、辞書の用語（`subtitles::keywords`。人、ヒーロー、アイテム、スキルの名前。391 個）をホットワードで渡せることと、CPU の 1 スレッドで動き、GPU を使わないこと。

- **精度（3 章の実測）:** 合成音声の 207 個の用語のうち 185 を書けた（Haas-ja は 177、Chrome は 171、GPT-Transcribe は 188）。文字誤り率は 5.0%。1 発話 0.10 秒（M5 Pro、CPU の 1 スレッド）。ただし、本物の録音 2 本では Chrome より誤りが多い。まるごと渡すと 11.4% と 3.9%（ホットワードなしでは 11.3% と 3.9%）、アプリの区切りで分けると 10.5% と 9.8%（「取りたい」を「撮りたい」、「角マガ」を「角間側」）。sample01 の誤りの多くは書き方（公式名の「バイオレット」を「ヴァイオレット」、「なんか」を「何か」）で、アプリの用語の一致は書き方をそろえてから比べる（`terms::fold`）ので、強調は付く。Chrome は同じ録音で 4.0% と 6.9%、Haas-ja は 3.2% と 4.9%。用語に強いが、ふだんの言葉はほかより弱い。録音が 2 本だけなので、どちらが上かは確かとは言えない
- **動かし方:** 補助プログラム `jimaku-sherpa`（`crates/sherpa`。sherpa-onnx 2.0.1 の Rust の部品で k2 を読み込み、届いた発話を文字にするだけ）を別のプロセスで立て、標準入出力で 1 発話ずつ頼む（4 バイトのサンプル数と f32 の音声を送り、1 行の JSON が返る）。sherpa-onnx の公式の `sherpa-onnx-offline-websocket-server` は使わない。待ち受けの口を `127.0.0.1` に絞れず（すべての口で待つ）、ファイアウォールの確認が出て、同じ LAN からも頼めるため。標準入出力ならポートを開かない。アプリが終われば入力が閉じて、補助プログラムも終わる（`sidecar.rs` の `stop` が要らない）。答えの行がずれると次の発話に前の答えが付くので、失敗や待ち時間切れのあとは、もう頼まずに止める
- **前後の無音:** 発話の前後に 0.9 秒の無音を足す（補助プログラムの中で）。足さないと、最後の句より前が抜ける（合成音声で文字誤り率 44%）。ReazonSpeech の公式の処理と Mojicast と同じ
- **ホットワード:** 立てるときに、データフォルダの `reazon/hotwords.txt` に 1 行 1 語で書いて渡す（sherpa-onnx は、発話ごとにも渡せるが、補助プログラムを小さく保つ）。ホットワードを渡すときだけ `modified_beam_search`（`greedy_search` はホットワードを使えない）。強さは 2.0（3.0 で 187、4.0 で 185 と文字誤り率 7.0%）。モデルの文字にない語（英字の名前や絵文字）は、その語だけ飛ばす（sherpa-onnx がそうする）。辞書が変わっても、字幕を始め直すまでは前の語のまま（Whisper のヒーローの名前と同じ）
- **入れ方:** 補助プログラムは、`.github/workflows/sherpa.yml` が作って、このリポジトリのリリース `sherpa-v版` に載せた zip を、初めて使うときに取る（SHA-256 は `reazon.rs`。Mac は Apple シリコンと Intel、Windows と Linux は x64）。zip には、実行ファイルと、ONNX Runtime と sherpa-onnx の C の API のライブラリと、ライセンスの文書を入れる。モデル（fp32、4 ファイルで約 0.6 GB）は、Hugging Face の版を固定した URL から取り、SHA-256 を確かめてから `reazon/models/コミット/` に置く。int8（0.16 GB）は、用語は同じだけ書けたが、文字誤り率が 6.9% に上がったので使わない。待っている間は、操作パネルに取った量を出す
- **ライブラリは PyPI の `sherpa-onnx-core` から:** sherpa-onnx の Rust の部品が既定で取る GitHub のリリースのライブラリは、Mac で、同じ版（ONNX Runtime 1.28.2）でも 2.7 倍遅かった（1 発話 0.27 秒と 0.10 秒。ONNX Runtime の `libonnxruntime.dylib` だけを入れ替えると戻る）。0.6 の `jimaku-local` で「static は shared より 3.7 倍遅い」としていたのも、たぶん同じ。Windows は、PyPI のものとリリースのものが同じファイルで、どちらも Visual C++ のランタイムを要らない。CI は、PyPI の wheel（SHA-256 を固定）を広げたフォルダを `SHERPA_ONNX_LIB_DIR` に渡してビルドする。Microsoft の ONNX Runtime のリポジトリは、2026-11 に GitHub から見えなくなった（PyPI には残っている）。配る zip は、自分たちのリリースに置いてあるので影響しない
- **テレメトリー:** Windows の ONNX Runtime には、Windows の診断データ（ETW）に使い方の記録を出す部品が入っている（`WindowsTelemetry`）。音声や文字は入らない。sherpa-onnx の C の API には、これを止める口（`DisableTelemetryEvents`）がない。止めるかは決めていない
- **句読点:** k2 は句読点を出さない。補助プログラムが、文字と文字の間に 0.12 秒以上の無音があれば空白を入れて返す（`with_pauses`。k2 の文字の時刻は出た時刻だけなので、発話の音の大きさで無音を確かめる。いちばん大きい音の 4% か、いちばん小さい 1 割の音の 2 倍より小さい音を無音とする）。Chrome と同じ形になるので、確定の文を整える工程（9.15）が句読点にする。語の途中にも空白が入ることがある（「スモ ークボム」）が、整える工程が消す。無音の長さは 0.08〜0.16 秒で比べ、0.12 秒が釣り合った
- **途中の字幕には選べない:** 話している途中の文字を出さないモデルなので、確定だけ。途中の字幕は Chrome などと組み合わせる。途中の字幕が Chrome でないときは、Chrome の翻訳は使えない（9.6 の決まり）
- **動かない PC:** 日本語以外の話す言語。始めるときにエラーで止める
- **確かめたこと:** Mac（M5 Pro）で、PyPI のライブラリでビルドした補助プログラムで、合成音声の 126 発話が Python の結果と同じ（用語 185、文字の誤り 163）。アプリを通して（`overlays-headless --input-file`）、録音から確定の字幕まで出た
- **確かめたこと（リリースのあと）:** Mac（M5 Pro）で、空のフォルダから、リリース `sherpa-v1.0.0` の zip とモデル（約 0.6 GB）を取り、SHA-256 を確かめて、合成音声を文字にした（44 秒。1 発話 0.10 秒）。CI では、4 つの OS で補助プログラムが立ち上がり、Mac と Linux で単体テストが通った
- **確かめていないこと:** Windows と Linux と Intel の Mac の実機（速さ、ゲーム中の CPU の負荷）
- **確かめ方:** `REAZON_TEST_DIR=… cargo test -p overlays-core reazon_writes -- --ignored --nocapture`（補助プログラムとモデルを取って、合成音声を文字にする）

### 9.15 確定の文の数字と句読点（`tidy.rs`）

確定した日本語の文を、読みと用語を付ける前に整える（`Annotator::tidy`。アプリが文字起こしを頼んだ文と、Chrome の確定の文の両方。途中の文は、話すたびに変わるので整えない）。ふりがなと同じ形態素解析の辞書（vibrato と話し言葉の UniDic）を使い、新しいモデルは使わない。

- **数字:** 数の語のすぐ後ろに数える言葉（秒、回、番、キル、ソウル、パーセントなど。`COUNTERS`）があるときだけ、算用数字にする。「三十五秒」→「35秒」、「一万五千ソウル」→「1万5000ソウル」（1 万より大きい数は、万と億を残す）。「レベル五」と「二対一」も。語の区切りで見るので、「一気」「一緒」「一瞬」のような 1 語の言い回しは変わらない。数える言葉の付いた 1 語のうち、言い回しのことが多い「一番」「一人」「一度」「十分」（じゅうぶん）なども変えない（`IDIOMS`。前に数の語があれば「三十分」として数える）。英字の語の間の空白（「Bullet Dance」）は残す。数える言葉のない数（「ヘイズの二」）も変えないので、用語の判定（`decide::ability_word`）は、ヒーローの名前のすぐ後ろの「二」〜「四」も受ける（「一」は「ヘイズの一番いいところ」の「いちばん」と分けられないので受けない）。数える言葉は、数のすぐ後ろならひらがなでも読み、漢字に書き直す（ReazonSpeech は「十ぷん」「二ばん」と書くことがある。「びょう」「ふん」「ぷん」「かい」「ばん」「にん」「まい」。`KANA_COUNTERS`）。句読点を先に付けてから数を読む（ReazonSpeech は「三 割」と、数と数える言葉の間にも話の間の空白を入れる。名詞と名詞の間の空白は句読点の工程が消す）
- **句読点:** 句読点を 1 つも書かない文にだけ付ける（ElevenLabs の 126 発話で、Chrome と ReazonSpeech k2 は 0、Haas-ja は 106、Whisper は 89、会社の文字起こしは 125〜126 の発話に句読点を書いた）。句読点のある文は変えない。Chrome は話の間に空白を入れるので、空白を手がかりにする
  - 空白の次が助詞・助動詞・接尾辞のとき、前が接頭辞のとき、名詞と名詞の間（「デッドロック 実況」）、「は」のあと（「キャラは ヘイズ」）は、ただ消す
  - ほかの空白は、そこまでの区切りに述語（動詞、形容詞、助動詞）があり、言い切りの形（です、ます、ね、よ、かな、じゃん…。`ENDINGS`）で終わるなら「。」、そうでなければ「、」
  - 文の初めの感動詞（「うわ」「よし」「えーと」）のあとに「、」（すぐ後ろが助詞の「えーね」は除く）。終わりに「。」
- **実測（`experiments/tidy_eval.py`。区切りの位置は、句読点を除いた文どうしを文字で突き合わせて比べる）:**

  | | 文の中の区切り（正解の数） | 位置の適合率 | 位置の再現率 | 「、」と「。」の種類 |
  |---|---|---|---|---|
  | 台本の句読点を空白にした文（話の間が完全にわかるとき） | 46 | 100% | 96% | 44 中 38 |
  | Chrome の本物の声（録音 2 本） | 19 | 67% | 63% | 12 中 12 |
  | Chrome の ElevenLabs の 126 発話（声ごとに 1 本につないだもの） | 261 | 67% | 76% | 199 中 116（つないだ発話の切れ目も「、」と数える） |
  | ReazonSpeech k2 の ElevenLabs の 126 発話（話の間の空白なし） | 138 | 100% | 7% | — |
  | ReazonSpeech k2 の ElevenLabs の 126 発話（補助プログラムが話の間に空白を入れる） | 138 | 68% | 57% | 78 中 62 |
  | ReazonSpeech k2 の本物の声（同じ。録音 2 本、まるごと 1 回で） | 19 | 57% | 42% | 8 中 6 |

  数字は、`data/tidy_script.json` の 36 文の算用数字を漢数字に書き換えた文で、26 個中 25 が戻り（「今十分だから」は「じゅうぶん」と同じ字なので残す。「十分強い」を「10分強い」にするほうが害が大きい）、正解にない数字は出ず、言い回し（一気、一緒、一瞬、一番）は 4 つとも残った。文字起こしした文では、`tidy_script.json` を ElevenLabs（v4、126 発話と同じ 3 つの声）で読んで ReazonSpeech k2 で書いた 108 文の、78 個の数のうち 62 個が正解の算用数字になり、正解にない数字は出ず、言い回しは 12 中 12 残った（`results/tidy_k2.json`）。外れの 16 個は「ソウル」を「ソール」と書いたもの（9 個。辞書の用語にない言葉なので、ホットワードでも直らない）、「キル」を「キロ」「切」、「今十分」。同じ文を Mac の読み上げ（Kyoko、Eddy、Flo の 3 つの声）で読んで ReazonSpeech k2 で書いた 108 文の、78 個の数のうち 53 個が正解の算用数字になり（整えないと 0、ひらがなの数える言葉と空白を読む前は 43）、正解にない数字は出なかった。残りの 25 個は聞き違い（「ソウル」を「ソール」、「キル」を「キロ」や「球」、「2対1」を「二十一」）と「今十分」で、整える工程では直せない（`experiments/stt_k2_tidy.py`、`results/tidy_k2_say.json`）。Chrome の本物の声の 1 本目は「さあ、始まりました。デッドロック実況です。えーね、僕の一番好きなキャラはヘイズですね。」と、正解と同じになった
- **ReazonSpeech の話の間:** 品詞だけでは「当たった、今のうちに」（言い切り）と「出たバイオレット」（名詞にかかる形）を分けられない（辞書の素性は品詞の大分類と読みだけで、活用の形を持たない。`build_dictionary.rs`）ので、空白のない k2 の文には、文の初めの感動詞のあとと終わりにしか付かない（再現率 7%）。k2 の文字ごとの時刻だけでは、伸ばした音（「うわー」）でも同じくらい空くので、話の間の代わりにならない。補助プログラムで音の大きさと組み合わせて、再現率が 57% に上がった（9.14）。Mojicast の句読点の BERT（3 章）は、話の間がなくても区切りの位置の 6 割を当てるが、「。」と「、」を取り違えやすく、モデル（0.1 GB）も要るので入れていない
- **確かめていないこと:** Chrome で書いた文の数字。Chrome の確定の文ごとの句読点（上の Chrome の ElevenLabs の数字は、発話をつないだもの）

## 10. イベントプロトコル（WS `/ws`）

差分ではなく、**最新の状態をそのまま upsert** する。

```ts
// client → server
type ClientMsg = { type: "subscribe"; topics: ("subtitle" | "glossary" | "rank" | "status" | "display" | "level" | "usage" | "stats")[] };

// server → client
type ServerMsg =
  | { type: "snapshot"; segments: Segment[]; rank?: RankState }  // 接続直後
  | { type: "segment.upsert"; segment: Segment }
  | { type: "rank.update"; rank: RankState | null }               // null: アカウントを外した・替えた
  | { type: "transcription.status"; error: string | null }        // 操作パネル向け。字幕を始められない・止まった理由
  | { type: "glossary.updated"; clientVersion: number }           // オーバーレイが辞書を取り直す
  | { type: "display"; subtitles: SubtitleDisplay; subtitleStyle: SubtitleStyle; rankLanguage: LangCode; rankAnchor: Anchor; rankStyle: RankStyle; itemCards: { holdSeconds: number; language: string; anchor: Anchor } }  // オーバーレイの見せ方（11・12 章）
  | { type: "audio.level"; db: number }                           // 操作パネルのメーター。字幕を動かしている間、0.1 秒ごとのピーク（dBFS）
  | { type: "usage"; usage: UsageView };                          // 操作パネルの料金。使うたびに
```

- 辞書は `/api/rpc/glossary` で取得し、オーバーレイ側で持つ（Segment には ID しか載らない）。
- サーバーは直近の Segment を（例: 50 件）保持して、snapshot で送る。
- WS クライアントは指数バックオフで再接続し、再接続したら snapshot で状態を置き換える。
- 接続直後と broadcast の取りこぼし（Lagged）の後は、購読しているすべてのトピックの現在の状態（`snapshot`、辞書があれば `glossary.updated`、ランクがあれば `rank.update`、`transcription.status`、`display`、`usage`）。`audio.level` は持たずに流すだけを送る。

## 11. 字幕オーバーレイ

URL: `/overlay/subtitles`（**パラメータはない**。OBS に一度貼れば、あとは貼り直さない）

オーバーレイは**字幕の箱**（推奨 幅 1000・高さ 400。入れ替えて折り返さないときは、出す行の数が決まるので、ちょうど収まる高さを勧める。標準の見た目で日本語と英語なら 130。`overlay-size.ts` の `subtitleSize` が、行の大きさ・行間・帯・縁取りと影から計算し、上にふりがなのぶんを空ける。プレビューと「OBS に追加」もこの大きさにする。OBS のソースの大きさはアプリからは変えられないので、字幕が OBS につながっていて高さが変わったら、トーストで知らせる。高くなるときは合わせ直すよう警告し、低くなるときは「低くできます」とだけ伝える（低くしなくても字幕は出る））。置く場所は OBS で決める（Deadlock は画面下中央にスキル欄があるので、その上や画面の左右に置く）。字幕は箱の下から積み重ね、箱の幅で折り返す（CSS の `word-break: auto-phrase` で文節の切れ目を選ぶ。ふりがなの付いた文は長い 1 文節に見えることがあるので、収まらないときは途中でも折る。BudouX は入れない）。大きさを変えるときはソースを引き伸ばさず、プロパティの幅と高さを変える（引き伸ばすと文字ごと伸びる）。

見せ方は操作パネルで変え、設定（`subtitleDisplay`）に保存する。変更は変えた項目だけを送り、サーバーが今の値に重ねる（続けて変えたとき、前の変更を古い値で戻さない）。大きさと、操作パネルで選んだ色などは操作パネルの値が優先する（OBS のカスタム CSS で変えるときは `.captions` に `!important` で書く）。大きな文字・多い行数・多い翻訳先を組み合わせたら、箱の高さも上げる（はみ出した上の字幕は切れる）。設定ファイルに読めない項目があれば、その項目だけ既定値にする（ほかの設定は残す）。縁取りの太さは行ごとの文字の大きさに合わせる。変えたら `display`（トピック `display`）で表示中のオーバーレイに届き、その場で切り替わる。URL を手で書き換える運用はしない。

| 項目 | 意味 | 既定値 |
|---|---|---|
| `showSource` | 話した言葉を出すか。オフなら翻訳だけを出す（画面では、「字幕に出す言葉」の話した言葉の行の、目のボタン。翻訳先がなければ押せない） | `true`。スイッチの説明は、訳がいつ出るかをモードに合わせて言う（0.10.1）: 途中の字幕が Chrome なら「話している途中から出ます」、アプリが作るなら「話し終えてから出ます（途中の訳は、途中の字幕が Chrome のときだけ出ます）」と「モードを変える」。途中の訳を作れるのは Chrome の翻訳だけで、会社のモデルで途中の文字を訳す形は、話している間ずっと翻訳を呼ぶ（料金と回数の上限）ので作らない。前は、どのモードでも「字幕は翻訳が終わってから出ます」と書いていて、Chrome のときは実際と違っていた |
| `sourcePosition` | 話した言葉を、翻訳の何番目の前に出すか（0 なら一番上。翻訳の数より大きければ一番下）。翻訳どうしの並びは `translateTo` の順。画面に字幕の帯を作ってある配信者が、行の並びを帯に合わせられるように。並びは DOM の順で決める（端の余白や動きの向きを、そのまま使う。`lib/subtitle-lines.ts` の `rowOrder`。まだ届いていない翻訳は飛ばし、あとから届いてもほかの行の順は変えない）。オーバーレイには、表示のメッセージ（`display`）の `translateTo` で翻訳の並びを渡す。0.14.0 の rc.2〜rc.4 にあった `translationFirst` は、読むときにこの値に読み替える（オンなら一番下） | `0` |
| `furigana` | ふりがなを出すか（話した言葉にも、日本語の翻訳にも付く。画面では、「字幕に出す言葉」の日本語の行に出す。日本語の行がなければ出さない）。出さないときは読みを問い合わせない（切り替える前の字幕には付かない） | `true` |
| `align` | 揃え（`left` / `center` / `right`）。箱を置く位置に合わせる | `center` |
| `fontSize` | 話した言葉の文字の大きさ（px。12〜96）。言語ごとの大きさ（`subtitleStyle.languages.<言語>.size`）がないときに使う。画面では直接は変えない（行の「大きさ」は言語ごとの値を書き、この値と同じにすると言語ごとの値を消す） | `40` |
| `translationFontSize` | 翻訳の文字の大きさ（px。12〜96）。言語ごとの大きさがないときに使う | `26` |
| `edge` | 字幕を出す端（`bottom` / `top`）。新しい字幕をこの端に出し、古い字幕を反対の端へ動かす。画面の上のほうに字幕を置く人は `top`。画面では「字幕の出し方」で積み重ねるを選んだときに出る「積み重ねる方向」（上へ = `bottom` / 下へ = `top`）。入れ替えるときは出さない（折り返した字幕がどちらへ伸びるかには効くが、「箱の下 / 箱の上」では伝わらなかったので、積み重ねの設定として見せる） | `bottom` |
| `wrap` | 箱の幅に収まらない字幕を折り返すか。オフなら 1 行のまま出し、収まらない分は最新の側（行の終わり）を残して頭を切る（`overflow-x: clip`。縁取りやふりがなが切れないよう、切るのは横だけ）。頭が切れているときは、切れ目から文字をぼかして消す（続きが左にあると分かるように。音声認識字幕ちゃんの 1 行表示にならった。収まっているかは文字の幅で決まり、OBS 30 の Chromium 103 では CSS だけで分からないので、`clipped.ts` が測って切れ目の位置を `--cut` に入れ、CSS のマスクがそこから消す）。OBS の画面に字幕の帯を作ってあり、高さを変えたくない配信者向け。入れ替えるとき（`maxLines` が 1）だけ効き、積み重ねるときはいつも折り返す（帯に 1 つだけ出す使い方のための設定で、積み重ねるときに見えない設定が効き続けないように）。画面では、入れ替えるを選んだときに「次を待たせる」の下に出る「長い字幕を折り返す」。揃えは、出し方と同じまとまりの最後に置く | `true` |
| `maxLines` | 同時に出す字幕の数（1〜5。0 は制限なし。入りきらない分は、出す端の反対側で切れる）。画面では「字幕の出し方」の 2 択にする（0.14.0）: 「入れ替える」は 1、「積み重ねる」はそれ以外で、積み重ねるときだけ「積み重ねる数」（2 / 3 / 制限なし）を出す。1 のときだけ動きが違う（次の字幕を待たせる）ことを、数の並びの 1 つではなく別の出し方として見せるため。入れ替えるときは「前の字幕を読み終えるまで、次を待たせる」のスイッチを出す（オフは `maxWaitSeconds` を 0 に、オンは 6 に。オフなら、話し始めたらすぐ入れ替わる）。選択肢には、動きを見せる小さな絵を付ける（`control/parts/FlowIcon.svelte`） | `3` |
| `holdSeconds` | 確定してから消すまでの秒数（2〜30） | `6` |

**字幕に出す言葉（0.14.0）:** 「字幕」のタブのいちばん上に、字幕の中の行を出す順に並べたリストを置く（`control/parts/CaptionLanguages.svelte` と、1 行ぶんの `CaptionLanguageRow.svelte`）。行は言語で、話した言葉の行（話す言語）と、翻訳先の行。行の上下が字幕の中の上下になる。ここだけで、翻訳先を足す（下の「翻訳を足す」。4 つまで）・消す（行の ✕）、順番を変える（行の左のつまみを掴む。dnd-kit の Svelte 版。つまみはキーボードでも動かせる）、話した言葉を出さない（目のボタン = 翻訳だけを出す）を決める。大きさ、フォント、字間は、行の 2 行目に、ボタンの帯で並べる（0.14.0。「文字の見た目」と同じ `StyleTool.svelte`。11.1）。大きさとフォントのボタンには今の値を出し（例: 「26px」「標準」）、押すとそばに枠が開く。ふりがな（日本語の行）は、文字の見た目ではなく行に何を出すかなので、1 行目の右（目や ✕ のボタンの左）に置く。オンオフなので、枠が開くボタンと見分けが付くよう、スイッチにする。前は行ごとに入力欄を並べていて、言葉が増えるほど一覧が長くなった。前は「マイクと翻訳」のタブの翻訳先、「翻訳だけを出す」「翻訳を上に出す」のスイッチ、話した言葉と翻訳の大きさ、に分かれていた。翻訳の行に「出さない」を付けないのは、出さない翻訳を作っても料金と時間がかかるだけだから（消すか出すか）。大きさ、フォント、ふりがな（日本語だけ）は言語に付くので、その言語の行に置く（字間は「詳しく」のまま）。大きさは言語ごとに持つ（`LanguageStyle::size`。フォントと同じ場所）。掴んでいる間の並びは画面の中だけで持ち、離したときに `translateTo` と `sourcePosition` を一度に保存する。「マイクと翻訳」のタブは「マイク」に名前を変え、入ってくる声のこと（デバイス、話す言語、文の区切り）だけにした。翻訳先の案内の行は置かない（ベータの間は、前の場所に慣れた人のための案内を残さない）。デッドロックモードは、配信のたびに切り替えるもの（Deadlock の配信か、雑談か）なので、スイッチをホームに移した。切ると中身がまるごと効かなくなる「用語」のタブのいちばん上にも、同じものを出す（`DeadlockModeCard.svelte`）。ホームの言語の欄は、話す言語（「マイク」へ）と翻訳先（「字幕」へ）に分けた。
| `perCharSeconds` | 長い文に足す秒数（1 文字あたり。0〜1） | `0.15` |
| `minReadSeconds` | 翻訳が届いてから、次の字幕に押し出すまでの秒数（1〜30） | `3` |
| `maxWaitSeconds` | 新しい字幕を待たせる上限の秒数（`minReadSeconds` より優先。0 なら待たせない。0〜30） | `6` |

`showSource` をオフにすると、話した言葉を出さず、翻訳だけを届いてから出す。翻訳ができるまで何も出ないが、日本語の字幕が要らない配信者から求められた。見えない途中の字幕とふりがなは動かさないので、料金は半分以下になる（3.3 節）。翻訳先が 0 のときと、翻訳に失敗した発話では、字幕が消えないよう話した言葉を出す。確定の文字起こしに失敗すると、代わりの途中の字幕がないので、その発話は出ない。話した言葉だけにしたいときは翻訳先を 0 にする。訳文は翻訳先（`translateTo`）をすべて出す。出す言語を減らしたいときは翻訳先を減らす（そのぶん費用も減る）。

### 表示ルール

- 映画字幕のような**中央揃え**。下から積み重ね、最新の発話を一番下に出す。partial の行は下端でその場で更新される。`edge` が `top` なら上下が逆になり、上から積み、最新の発話を一番上に出す（並びは `column-reverse`。出てくる向きと、押し出す動きの基準の端も逆にする）。
- 表示時間は `settledAt` から数え、`holdSeconds + 文字数 × perCharSeconds` が過ぎたらフェードアウトする。partial / final の間は消さない。
- `maxLines` を超えたら、一番古い行を読み終えていれば（翻訳が届いてから `minReadSeconds`、既定 3 秒）消す。まだなら一番新しい行を待たせ、`maxWaitSeconds`（既定 6 秒。0 なら待たせない）待ったら古い行を押し出す（`lib/subtitle-lines.ts`。毎回計算するだけで状態は持たない。どちらの条件も時間がたつほど成り立つ方にしか変わらないので、消えた行は戻らない。1 行にしても、翻訳が読めないまま次の発話に切り替わらないように。既定の 3 行なら読み終えた行がたいていあるので、話し続けても途中の字幕はすぐ出る）。秒数はどれも決め打ちの値なので、「字幕の表示時間」のダイアログ（「消すまでの時間」の横の「詳しく設定」）で変えられるようにし、動きの説明もそこに書く。押し出すときは、出す端の反対へ動かす（`animate:slide`。`lib/slide.ts`）。
  - `maxLines` が 1 のとき、次の字幕に入れ替わるなら古い行はフェードさせずに消す（押し出されながら消えて、2 行に見えるため）。時間切れで消えるときはフェードする
  - `animate:flip` は使わない。flip は大きさの変化も scale で補間するので、partial → final で行の幅が変わると文字が潰れて見える。
- 文字の変化:
  - partial が伸びるときは、届いた文字を数文字ずつ順に出す（`GrowingText`）。認識の結果はまとめて届くので、そのまま出すとカクカクする。文字を動かす torph は、更新が速くなると新しい文字が別の行に重なって見えたのでやめた
  - OBS のブラウザソースは開いたままなので、接続し直したときに配信中のスクリプトと違えば読み直す（`ws.ts`）。アプリを更新しても古いオーバーレイが動き続けないように
  - enriched になったら文字はそのままで、ふりがな・アイコンをフェードインし、用語の色を白から変える（CSS のアニメーション）。torph はプレーンなテキストしか扱えないので、ルビやアイコンの入る enriched には使わない。訳文は下からふわっと出す
  - 確定前の灰色から白へは色だけ切り替える
- `discarded` になったらすぐに消す。

### 1 発話の中身

```
   [アイコン]インファーナスのultに気(き)をつけて      ← 原文（大きく。ふりがなは <ruby> で上に出す）
   Watch out for [アイコン]Infernus's ult             ← 訳文（小さく。翻訳先の分だけ並べる）
```

- エンティティはアイコンを付けてハイライトする（色は種類ごと: hero / item / ability）。原文では話した言葉のまま（拡マガ、ウルト、一番スキル）、訳文では公式名を出す。話した言葉を公式名に置き換えると、「ヘイズの一番スキルって何だっけ」が「ヘイズのスリープダガーって何だっけ」になり、字幕として話と食い違う
- 原文の用語のふりがなは、公式名どおりに話していれば辞書の読み（名前ごとに確かめたもの。8.2）、略称などなら文の読み（9.2）
- partial は灰色、final は通常の色（翻訳待ち）、enriched で完成形になる。

### 11.1 文字の見た目

配信者が字幕とランクの文字の見た目を操作パネルで調整する。

```ts
interface TextLook {
  color: string | null;   // 通常の文字の色（#rrggbb）
  outline: { width: number | null; color: string | null };  // 幅は文字の大きさとの比（0〜0.5）
  shadow: { enabled: boolean | null; blur: number | null; color: string | null };  // ぼかしは 0〜1
}
interface FontStyle {
  font: string | null;
  weight: number | null;         // 1〜1000（CSS の font-weight と同じ。選択肢は faces.css の面から出す）
  letterSpacing: number | null;  // 字間。文字の大きさとの比（-0.1〜0.5。ランクは -0.1〜0.1）
}
type SubtitleStyle = TextLook & {
  background: { enabled: boolean; color: string | null; opacity: number | null };  // 行の後ろの半透明の帯。濃さは 0〜1
  lineHeight: number | null;  // 行間は 1〜3
  languages: Record<LangCode, FontStyle>;
};
type RankStyle = TextLook & FontStyle;  // 帯はない
```

- 字幕とランクで共通の項目が `TextLook`、言語ごと（フォントに付く）項目が `FontStyle`。帯は字幕だけが持つ。話した言葉と翻訳で別なのは大きさだけで、これは `subtitleDisplay` のまま。言語ごとに色なども変えるときは、`languages` の値に項目を足す
- `null` は標準。オーバーレイは値を受けても CSS を書かず、`Captions.svelte` と `RankBadge.svelte` の既定の見た目を使う。OBS のカスタム CSS で `:root` の `--text-color` などを上書きしている人は、操作パネルで色を選ぶまでそのまま効く。既定の見た目は 0.3 とピクセルまで同じ。LP はこれらを渡さないので既定の見た目になる
- 標準の値は `text-style.ts` にも持つ。操作パネルが今の値として出すためで、描くのは CSS
- 字幕に帯を敷くと、標準では縁取りを 0.08 に細くし、影を消す（`text-style.ts`）。縁取りの幅と影を選んでいれば、そちらを優先する。標準では敷かない
- ランクには帯を敷かない。アイコンの画像は透明な縁を含み、その幅がティアごとに違うので、帯の左右の余白がそろわない。`RankStyle` に帯の項目を持たせず、表せないようにする。v0.4.0 の rc で書いた `rankStyle.background` は、知らない項目として読み捨てる（ほかの項目は残る）
- 変更は JSON Merge Patch で送る（`SettingsPatch.subtitleStyle` / `rankStyle`）。書いた項目だけを変え、`null` で標準に戻す。今の値に重ねてから型と範囲を確かめるので、読めない値はエラーになり何も変えない。全部が標準になった言語はキーごと消す
- 通常の文字の色を変えても、ヒーロー名、スキル名、アイテム名の色分けは変わらない（`--hero-color` などのまま）。ただし文字が縁取りより暗い（相対輝度で比べる）ときは、明るい用語の色が縁取りに紛れるので、OKLCH の色相と彩度を残して明るさを反転した色にする。反転は、白と黒へのコントラスト比（WCAG）が入れ替わる明るさへ移す（`1 - L` では黒に近づきすぎて色味が残らない）。sRGB に収まらなければ彩度を落とす。このときは操作パネルの値として `.captions` に書くので、色分けを変えるなら OBS のカスタム CSS で `.captions` に `!important` で書く
- 確定前の話した言葉は、文字の色を縁取りの色へ寄せて落とす（`--pending-color`。標準の白と黒で #c8c8c8 になる比。透明にすると、太い字の中で後ろの映像が透ける）
- OBS 30 のブラウザソース（Chromium 103）は `color-mix()` や `oklch()` を読めないので、色の計算は `color.ts` で行い、結果を CSS 変数に入れる
- 縁取りと影はどちらも `-webkit-text-stroke` と `text-shadow` で両立する。幅とぼかしは em の値を CSS 変数で渡し、`p` で解決するので、行ごとの文字の大きさに合う。ランクの縁取りは標準も選んだ値も根の要素の文字の大きさ（16px）で決まり、`--scale` に比例しない。ランクの影は標準も選んだ値も 16px に `--scale` を掛ける
- 太さと字間は `p` に inline で書き、カスタム CSS より操作パネルの値を優先する。選べる太さは `faces.css` の `font-weight` から読む（可変フォントは範囲の中の 100 刻み）。面のない太さは、ブラウザが最も近い面に置き換える。太字を合成するのは 600 以上を選び、そのフォントに 600 以上の面がないときだけで、そのときだけ「合成」と出す。読めなかった太さは覚えず、選択肢を開いたときに読み直す。標準のフォントは OS で違うので 400、500、700、800、900 を並べる。フォントを選び直しても太さは残す
- 太い縁取りや大きな影が箱の端で切れないよう、選んだ縁取りとぼかしの幅が余白（左右 12px、下 8px）を超えた分だけ行を内側に寄せる。ランクは右の余白（8px）を同じように広げる（左はアイコンがあり、上下はアイコンの高さの中に文字が収まる）。標準のときは寄せない
- ランクの字間を 10% までにするのは、標準のフォントで長い名前（Ascendant III）がアイコン付きで 400×112 に収まる上限だから（Georgia の 900 のように幅の広いフォントは 5% まで。収まらなければ名前が折り返して下が切れるので、ソースの幅を広げる）。縁取りと影は文字の大きさを変えないので、箱の大きさに影響しない
- 画面は字幕タブとランクタブの「文字の見た目」（`TextStyleFields.svelte`）。項目ごとのボタンを 1 列の帯に並べる（0.14.0。`StyleTool.svelte`）。字幕は、色、縁取り、影、行間、帯。ランクは、フォント、色、縁取り、影、字間。字幕のフォントと字間は言語ごとなので、「字幕に出す言葉」の行の帯に置く（11 章）。ボタンを押すと、そばに枠が開いて、その項目を変えられる（ダイアログにしないのは、右のプレビューを隠さず、変えながら見え方を確かめられるように）。標準から変えてある項目のボタンには、印の点を付ける（読み上げの名前には「（変更中）」。`isSet`、`shadowSet`）。効かない項目（影を消したときのぼかしと色）は見ない。帯のボタンの印は、帯を敷いているかだけで付ける（敷いていないときの色と濃さは効かない）。帯のスイッチも帯のボタンの中に置く。「標準に戻す」は見出しの右。前は、フォントと帯のスイッチだけを見せて、残りを「詳しく」に畳んでいた（開くと長い列になり、どれを変えたかも数でしか分からなかった）。字幕とランクで違うボタンは、それぞれのタブから snippet で渡す。色は `<input type="color">` で、動かしている間も、応答を待ちながら最後の色だけを送る。「標準に戻す」も同じ列で送り、待っている色を取り消す。数は選択肢と「数値で指定」のダイアログ（`StyleNumber.svelte`）
- プレビューは字幕がなくても見本を出す。字幕は `/overlay/subtitles.html?preview=ja,en` で言語ごとの見本、ランクは `/overlay/rank.html?preview` でアイコン付きの見本のランク（アイコンは 12 章）。OBS のソースには `preview` を付けないので出ない

## 12. ランクオーバーレイ（`rank.rs`, `/overlay/rank`）

URL: `/overlay/rank`（パラメータはない。ブラウザソースは出すものに合わせる。中身を描く基準は、名前やポイントも出すなら 400×112、アイコンだけなら 112×112（`rankBasis`。アイコンだけなのに箱が横に広いと OBS で置きにくいため）。既定のソースは、基準を同じ比で縮めた 330×92 と 92×92（`rankSize`）。1080p の画面の左上に置くと、ゲームの上部バー（ヒーローの絵は x 336 から）の手前にちょうど収まる。基準のままの幅 400 だと、長いランク名（日本語で 365〜400 画素）が上部バーに重なる。前の既定（400×112）で足したソースは、そのままの大きさで出る。大きさは下の「大きさ」）。ランク名の言語は操作パネルで選ぶ（`rankLanguage`。話す言語・英語・翻訳先から。既定は話す言語）。名前がない言語は英語で出す。ランクは箱の中の操作パネルで選んだ位置（3×3。既定は左上）に寄せる（`rankAnchor`）

表示は **アイコン（サブランク付き）・ランク名（サブランク付き。例: エミッサリー III）・今のサブランクの中での進み具合のゲージ**。出すものは操作パネルで選ぶ。画面では、字幕の「字幕に出す言葉」と同じ形のリストに「ランク名」と「次のランクまでのゲージ」の 2 行を並べ、目のボタンで出すか隠すかを決める（アイコンはいつも出す）。行の中に、その行の見た目のボタンを置く（名前は文字の大きさ・フォント・字間、ゲージは太さと色）ので、出すものと見た目を同じ所で決められる。色・縁取り・影は、名前にもエターナスの順位とポイントにも効くので、下の「文字の見た目」に残す。保存するのは前と同じ `rankContent`（名前とゲージの組み合わせ）で、並べ替えはない（`rankContent`: すべて（`gauge`。既定。アイコン・名前・ゲージ）/ 名前（`name`。アイコンと名前）/ ゲージ（`bar`。アイコンとゲージ。名前は出さない。基準は横 330×112、縦 190×140 で、幅はエターナスの順位の文字に合わせる。縦のときのゲージは、アイコンの見えている形の幅（72px）にする）/ アイコン（`icon`））。「出すもの」と「並べ方」の選択肢には、丸（アイコン）・太い線（名前）・左だけ塗った棒（ゲージ）の小さな絵を付け、もう片方でいま選んでいるものと組み合わせた形を描く（`control/parts/RankShapeIcon.svelte`。言葉だけでは「ゲージ」と「すべて」の違いが分かりにくいため）。並べ方も選ぶ（`rankLayout`: 横（`row`。既定。アイコンの横に名前とゲージ）/ 縦（`column`。アイコンの下に、名前とゲージを中央で揃える。カメラの横など、幅を取れない所に置く人向け）。アイコンだけのときは選ばせない）。縦のときは、名前を小さく出す（34px → 20px。順位やポイントは 20px → 16px。横と同じ大きさだと、名前がアイコンの 3 倍の幅になり、幅を取れない所に置けない）。縦のときの基準は 220×164、既定のソースは同じ比で縮めた 182×135（アイコンの大きさは横と同じ）。出すものや並べ方を変えるとソースの大きさが変わるので、ランクが OBS につながっているときは、新しい幅と高さをトーストで知らせる（OBS のソースの大きさはアプリからは変えられない。合わせないと、箱に収まるよう小さく出る。箱を広く取って位置で寄せている人もいるので、大きさが違うこと自体は警告にしない）。サブランクはゲームと同じローマ数字（I〜VI）。 縦に並べるときは、アイコンと名前を左寄せ・中央・右寄せのどれで揃えるかを選べる（`rankAlign`。字幕の「揃え」と同じ型 `Align`、同じ部品 `AlignPicker.svelte` で、言葉とアイコンを揃える。標準は中央。画面の端やカメラの横に置くとき、端に揃えられるように。選択肢は名前を出すときだけ出す）。文字の大きさは、標準に対する倍率で選べる（`rankStyle.size`。50〜200%。名前と、エターナスの順位・ポイントに効く。アイコンとゲージの太さは変えない）。ゲージは、太さ（基準の箱での px。4〜40、標準 12）と色を選べる（`rankStyle.gauge`。タブの「ゲージの見た目」。ゲージを出すときだけ出す。「文字の見た目」を標準に戻しても残る）。太さを文字の大きさに連動させないのは、好みが分かれるため。文字を大きくしたりゲージを太くしたりすると箱から出るので、基準の箱も、アイコン・余白・文字・ゲージの大きさから計算する（`rankBasis`。CSS と同じ値を持つ。標準の見た目では、縦の「名前」が 220×140、縦の「ゲージ」が 190×136 になるほかは前のまま）。箱が変わるので、OBS に置いてあれば、出すものや並べ方を変えたときと同じく、合わせ直すよう知らせる。

- 文字の見た目は字幕とは別に決める（`rankStyle`。11.1）。フォントは 1 つで、ランク名の言語によらず全部の文字に当てる（6.3）
- 標準の色は字幕と同じく白に黒の縁取り（ゲージの塗りも白）。deadlock-api にはティアの色があるが、ゲームの中では見かけないので使わない
- エターナス（最上位）は上のティアがないのでゲージを出さない。リーダーボードの地域（`rankRegion`）を選んでいて、載っていれば順位（日本語は「アジア 123位」、ほかは「#123 Asia」）、なければ累積のランクポイント（例: 72,000 RP）を出す
- エターナス以外でゲージを計算できないとき（点数がそのサブランクの開始より小さいなど）は、ランク名だけを出す。累積のポイントはエターナスの代わりの表示なので、ほかのランクには出さない
- 順位は `GET /v1/leaderboard/{region}`（Europe / Asia / NAmerica / SAmerica / Oceania。Valve の更新は 1 時間ごと）。各行のアカウントは表示名から推定した候補（`possible_account_ids`）なので、候補が自分の ID だけの行を使う（候補が何人もいる行は同じ名前の別人かもしれないので使わず、ポイントを出す）。リーダーボードは取れてから 15 分経ったら取り直す（取れなければ次の回にまた取りに行き、それまでは前の順位のまま）。2 時間より古い順位は出さない。順位はランク名と同じ言語で書く（ランク名が英語にフォールバックしたら順位も英語の形）

| 用途 | エンドポイント |
|---|---|
| 現在のランク | `GET /v1/players/{account_id}/rank`（最後のランクマッチが終わった時点。`badge` = `tier * 10 + subrank`） |
| ランクポイント | 同じ応答の `last_match.player_rank_final_flat_progress`（累積。サブランク 1 つが 1000、6 番目だけ 1500 なので 1 ティアは 6500（2026-11-05 のシーズン 2 から。前のシーズンは 6 番目が 2000）。ティア t・サブランク s の始まりは `(t-1)*6500 + (s-1)*1000`。7-3 の始まりが 44,000） |
| ランク名 | `GET /v1/assets/ranks?language=…`（設定の言語の分だけ取る） |
| アイコン | `GET /v1/assets/ranks/{tier}/{subrank}/image?format=webp`（サブランクのないティアは `large_webp`） |

- アカウントは Steam の 32bit アカウント ID（SteamID64 からは `76561197960265728` を引く。どちらでも受け付ける）。操作パネルで設定する
- `rank_poll_seconds`（既定 180 秒）ごとに取りに行き、変わったら `rank.update`（トピック `rank`）を流す。接続直後にも送る
- データの取り込みに時間がかかるので、試合が終わってすぐには反映されない（deadlock-api の bot とフレンドになるか、Patreon の優先取り込みで速くなる）
- アイコン（約 75KB）は**バッジと元の画像の URL ごとに** `{データディレクトリ}/rank/{badge}-{URL の SHA-256 の先頭 16 桁}.webp` に保存し（一時ファイルから置き換える）、同じ名前の `/assets/rank/…` で配信する。名前が同じなら中身も同じなので `immutable` で返す。WebP（`RIFF` の `WEBP`）であることを確かめてから保存し、エラーのページなどは保存しない。同じ名前のものがあれば取りに行かない。新しく保存したら、そのバッジの前のアイコン（元の URL が変わる前のものと、以前の `{badge}.webp`）は消す。取れていない間は `image` を出さず、次の回に取り直す。オーバーレイはその間、アイコンと同じ大きさの空の枠だけを出す（届いたときに文字がずれない）
- 操作パネルのプレビューは、出すランクを選べる（プレビューの下の選択。保存しない。OBS には効かない）。選ばなければ自分のランクで、アカウントを入れる前は標準の見本。自分のランクでは見られない形を確かめるために、「長い名前」（アセンダント VI の 100 / 1500。幅が足りるかと、ほぼ空のゲージ）、「エターナス（順位）」（選んだ地域、なければアジアの 123 位）、「エターナス（ポイント）」を選べる（`/overlay/rank.html?preview=long` など。`rank.rs` の `RankSample`）。全部のランクは並べない（選ぶ手間のほうが大きい）
- 標準の見本（エミッサリー III の 640 / 1000）もほかの見本も、`/api/rpc/rankSample`（言語と、どの見本か）が `RankState` を返し、オーバーレイはそれを描くだけ。本物と同じく、ティア・サブランク・累積ポイントから `state()` で作る。名前は英語（名前のない言語は英語で出す）とランクの言語の分だけティアの一覧から取り、取れた言語は覚えて取り直さない（返す `names` にはそれまでに取れた言語の分も入る）。取りに行っている間は覚えたものをロックしないので、言語を続けて変えても前の要求を待たない。同じ言語の名前やアイコンを同時に求められたら、取りに行っているものを待つ。取りに行ったものは、要求が取り消されても最後まで取って覚える。オーバーレイは開いたらすぐ英語で取り始め、`display` で届くランクの言語の名前かアイコンがなければ、その言語で取る（前の要求は取り消す。取れなかったら、次に `display` が届いたときに取り直す）。届くまでは前の言語の名前のまま出す。本物のランクが届いていれば取らない。進み具合は `progress()`、アイコンは上と同じく取ってきて保存する。ゲームの画像なのでアプリにもリポジトリにも同梱しない。取れなかった名前とアイコンは欠けたまま返して次に開いたときに取り直し、アイコンがなければ（ネットにつながらないなど）灰色の盾の仮の形を出す
- ランク名は言語ごとに（まだ取れていない言語を並べて）取り、失敗した言語だけ次の回に取り直す。外部 API の呼び出しには既定のタイムアウト（接続 10 秒、全体 60 秒）を付け、応答が返らずに止まらないようにする
- アカウント ID を読み取れなければ警告してランクを止める
- 並びは 1 行目にランク名、2 行目に細いゲージ。ゲージに数字は出さず、幅をランク名に合わせる（最低 120px。小さく置いても潰れない）。OBS のカスタム CSS では `--gauge-thin-width` と `--gauge-thin-height` で変えられる。アイコンだけ以外もアイコンは出す
- ゲージのないエターナスは、順位か累積のポイントを出す。ポイントが変わったら torph で桁ごとに数字を動かす
- ゲージに数字（`650 / 1,000`）を重ねる表示（`full`）はやめた。古い設定の `full` は読めない値として既定（ゲージ）に戻り、ほかの設定は残る（`keep_readable`）
- バッジが変わると拡大しながら入れ替わり、ゲージは伸び縮みする
- 当日の勝敗などは今は出さない（必要になったら `match-history` を使う）

### 12.5 アイテム説明オーバーレイ（`/overlay/items`）

字幕でアイテム名が出たら、そのアイテムの説明をゲーム内のツールチップと同じカードで出す。ブラウザソースは幅 420・高さ 480（カードは幅 450 で、ソースの幅に合わせて縮め、箱の中の操作パネルで選んだ位置（3×3。既定は右下。カードの高さはアイテムごとに違うので、下に揃えると下端が動かない）に寄せて出る。`itemCards.anchor`）。

**大きさ**（ランクとアイテム説明）: ブラウザソースの大きさに合わせて描き直す（`lib/overlay-size.ts` の `fitSource`）。既定の大きさ（操作パネルの案内と同じ定数）との比は、幅と高さの小さい方にする（片方だけ変えても切れない）。OBS でソースを引き伸ばすと描いた絵を拡大するのでぼやけるが、プロパティの幅と高さを変えれば描き直すのでくっきりする。大きさの設定は操作パネルに増やさない（OBS でいつもやる操作で済む）。
- ランクは比を `--scale` にして、各部の px に掛ける。ページを `zoom` すると、ポイントの数字のアニメーション（torph）が位置を測って動かすときにずれるため
- アイテム説明のカード（deadlock-ui）は中で大きさが決まっているので、カードを `zoom` する（アニメーションはない）。既定のソースではカード（幅 450）をソースの幅 420 に合わせる（比 × 420 / 450）。ページごと `zoom` しないのは、寄せる位置を決める箱（ソースいっぱい）まで大きくなってしまうため
- 字幕は幅で折り返すので、大きさに合わせて大きくしない（文字の大きさは操作パネルで決める）

- カードは [deadlock-ui](https://github.com/deadlock-api/deadlock-ui)（`@deadlock-api/ui-core`。Stencil 製の Web Components、MIT）の `dl-item-tooltip` を使う。Web Components なので Svelte からそのまま使える。使う部品だけを `dist/components/*.js` から読み込む。開発中のライブラリなのでバージョンは固定する
- 説明のデータは部品が deadlock-api から取る（こちらでは持たない）。言語は `<dl-provider language>` で渡す
- 翻訳まで済んだ字幕（`enriched`）の用語から `kind = item` のものを話した順に拾い、辞書の `className` でカードを出す。1 枚ずつ `holdSeconds`（既定 6 秒）出し、続けて話したものは順番に出す
- 出しているアイテムをもう一度話したら、残りの時間を最初に戻す。待っているアイテムなら何もしない。待ちは 3 枚までにし、それより古いものは捨てる（話から大きく遅れない）
- 接続した時点で説明まで済んでいた字幕では出さない（つなぎ直すたびに出し直さない）。途中の字幕は説明が付いたときに拾う。辞書を読む前に届いた字幕は、読めてから拾う
- 操作パネルのプレビュー（`/overlay/items.html?preview`）では、アイテム名を話していなくても見本のカード（基礎拡張マガジン）を出しておく（位置や大きさをすぐ確かめられる。テスト字幕を流して待たなくてよい）。OBS のソースには `preview` を付けないので出ない
- 設定（`itemCards`）: 出しておく時間（3〜30 秒。読み込んだ値が範囲外なら既定値）、説明の言語（既定は話す言語）、カードの位置（`anchor`）。`display` メッセージで deadlock-api の言語名（例: `japanese`）にして届ける。deadlock-ui が対応していない言語は英語で出す

## 13. 操作パネル（control.html）

Tauri のウィンドウでも OBS のカスタムブラウザドックでも同じ画面（`http://127.0.0.1:4510/`）。shadcn-svelte（Tailwind CSS v4）で作る。オーバーレイは軽さと OBS のカスタム CSS での上書きやすさを優先し、Tailwind を入れずに素の CSS のまま。

- **上部に固定**: 状態（停止中 / 準備しています / 字幕を出しています / 音が届いていません / 止まっています）、起動してからの料金（押すと「API キーと料金」のタブの料金の欄。`panel.show`。自分で払う分があるときだけ出す）、開始・停止のボタン。ボタンはいつも同じ所に同じ名前で置く（0.8 までは、鍵がないと「キーを入れる」と「無料の Chrome モードで始める」の 2 つに入れ替わり、いつものボタンがなくなっていた）。選んだモードに要る鍵がなければ押せず、下の注意が入れ方を案内する。アプリの名前はウィンドウ（OBS ならドックのタブ）に出ているので置かない。ホームでは、状態の帯が同じボタンを大きく出すので、ここには出さない。設定を保存できたら、2 秒だけ「保存しました」と出す（変えたらすぐ保存する作りなので、押せたかが分かるように。字幕を始める・止めるでは出さない）
- **設定の保存は 1 つずつ順に送る（`panel.update`。0.14.0）**: 前の変更の答えが届いてから、次を送る。一覧（人、用語、切った標準の用語、字幕に出す言葉）は、まるごと保存する。今の値から次の値を作る変更は関数で渡し、送る番が来たときの設定から作る。それまでは、画面が持っている値（答えが届いてから新しくなる）から作ってすぐ送っていたので、答えが届く前に続けて変えると、古い一覧から作った保存が前の変更を上書きした（答えが届く前に次を足すと、前に足した人が消える）。保存の答えは 2 ミリ秒ほどで届く（2026-12-09 に手元で測った。人の保存も同じ）ので、手で操作する速さではまず起きず、画面に「保存中」は出さない
- **はじめかた**: ホームのタブの一番上にチェックリストを出す（0.8 までは、どのタブでも中身の上に出て、設定を 1 画面ぶん押し下げていた）（OBS に字幕を追加 → 字幕を始める → 字幕が出る。鍵の要るモードを選んだ人にだけ、先頭に API キーの手順を足す）。全画面の案内にしないのは、途中で OpenAI のサイトへ移る流れと相性が悪く、閉じると見返せないため。チェックは今の状態から付けるので「完了」の操作はない。OBS は、字幕オーバーレイが `window.obsstudio` を見て `obsSeen` を書き（操作パネルのプレビューは iframe なので除く）、初めて書かれたら `settings.changed` を流して操作パネルに知らせる。最後の手順は音量ではなく字幕が実際に出たかで見る（無効なキーでも音は届くし、雑音でも音量は上がるため）。全部終えるか閉じたら `onboardingClosed` を書いて、次からは出さない
- **版と About**: サイドバーの下（狭いときはページの一番下）にアプリの版を小さく出す（不具合の報告と、更新できたかの確認のため）。押すとダイアログを開き、作者、使い方、Discord、利用規約、プライバシーポリシー、ライセンスへのリンクを出す。毎日見るものではないので、サイドバーの項目にしない。OBS のドックのように狭いときは出さない（Tauri のウィンドウで見られる）
- **注意は中身の欄の上に出す**: 選んだモードに要る鍵がない（有料のモードで、その会社の API キーがない。「API キーを入れる」と「無料の Chrome モードで始める」。ホームで「はじめかた」が同じ案内を出している間は重ねない）、字幕が止まった理由、設定を保存できない
- **無料のモードが基本**: 新しく入れた人の既定は Chrome のモードで、使う人の大半はこのまま。モードの選択肢は Chrome を先頭に置き、説明は、途中の字幕に Chrome を使う 3 つを「高速」（確定まで待つ OpenAI だけのモードより、途中の字幕が速い）、確定と翻訳に GPT を使うスタンダードと OpenAI を「最高精度」にする。スタンダードにおすすめの印を付ける（OpenAI のキー 1 つで済み、精度も一番高い。ライトは安いが、OpenAI と xAI の 2 つのキーが要る）。鍵の話は鍵の要るモードを選んだときだけ出す
- **ホーム（`HomeTab.svelte`）**: 開いたときの画面。配信の間に見るものを 1 つに集める: いちばん上に状態の中身（今のモードと言語、OBS とのつながり。止まっているときは理由と直し方を出し、中身の上の注意は重ねない。状態のひとことと開始・停止のボタンは、上の帯の 1 か所にだけ出す。rc.3 まではホームにも大きく出していて、同じものが 2 つ並んでいた）、その下は広いとき 2 列（左に字幕、右にモードと言語。コンテナクエリで 52rem 以上）。出すものは、今出ている字幕（動いている間は OBS と同じ字幕、止まっている間は言語ごとの見本。字幕のオーバーレイを iframe で開く）、マイクに届いている音、今のモード（「おすすめ」の提案と、Chrome のウィンドウの状態・開き直す・リセット。`ChromeWindow.svelte`）、話す言語と翻訳先、デッドロックモードのスイッチ（0.14.0 から。オフにすると用語ヒント・用語の判定・アイテム説明を止める。用語ヒントはセッションの開始時にしか渡せないので、切り替えると字幕を始め直す）。細かい設定は、それぞれのタブへ送る。0.8 までは開くと「マイク」の設定が出て、状態は上の帯の 1 行だけだった。状態の帯には、OBS の中で字幕オーバーレイがつながっているかも出す（字幕を作っていても、OBS につながっていなければ配信には出ない）。字幕オーバーレイは、OBS の中で開かれたとき（`window.obsstudio` があり、iframe の中でない）だけ、購読のメッセージに `obs: true` を付ける。中核はつながっている数を数え（`Store::obs_subtitles`。接続が切れると外れる）、0 と 1 以上が切り替わったときに `obs.status` を流す
- **タブの並び**: ホーム / 字幕の作り方（マイク・モード・プロフィール・用語）/ オーバーレイ（字幕・アイテム説明・ランク・買ったアイテム）/ 統計 / API キーと料金。OBS に置く 4 つは同じ種類なので、名前の形を揃えて「オーバーレイ」の見出しの下にまとめる。API キーと料金は、自分のキーを使う人だけが開くので、1 つのタブにしていちばん下に置く（狭いときは見出しを出さない）。統計は配信の記録で、料金と同じ区切りの下に置く
- **配色とフォントは LP と同じ（0.9。`app.css`）**: LP の色（紙色 `#f1efe9`、墨 `#12110e`、金 `#ffcf33`）から shadcn の変数を作る。明るいときは紙色の地に墨の文字と墨のボタン、暗いときは墨の地に紙色の文字で、主なボタンを金にする（0.8 までは shadcn の既定の無彩色で、LP と別のアプリに見えた）。明るいか暗いかは OS の設定に合わせる（mode-watcher）。フォントも LP と同じく読み込まず、端末のものを使う（Inter をやめた。日本語は元から端末のフォントで出ていた）
- **説明文は「?」の中に**: 画面にそのまま出す文は、今の状態と、しないと困ること（エラー、警告、字幕を始めると何が起きるか、件数の上限）だけにする。何をする設定か、仕組み、保存先や送り先、細かい決まりは、見出しや項目名の横の「?」（`parts/Help.svelte`。押すと出る）に入れる。気になった人だけが読めばよく、ふだんは画面が静かになる。ダイアログの中の説明は、開いた人が読むものなのでそのまま出す。どちらでも、1 つの説明は 1〜2 文にする
- **ボタンの文字はよく見る言葉で**: 足す・消すのような操作は、ほかのアプリでも見る「追加」「削除」にそろえる（「足す」は足し算にも読める。同じ操作が画面ごとに「消す」と「削除」に分かれていた）。押すと何が起きるかが分かるアイコン（lucide）を文字の左に付ける。ダイアログの確定と取り消し（やめる・保存・閉じる）には付けない。説明文や更新の内容は、話しかけるような柔らかい言い方のままにする
- **モードは見比べられるように**: モードの一覧は、どのモードも同じ並びで、工程ごとの正確さ（文字起こし・用語・ふりがな）を 3 段階で出す（90% 以上は ◎、70% 以上は ○、それより下は △。数字は `title` と、工程ごとの選択肢に出る）（`engines.ts` の `modeStats`。そのモードが選ぶ選択肢の測った値をそのまま出すので、モードごとの数字を別に持たない。翻訳を GPT にしたモードは、用語を GPT が翻訳と同時に判定するので「GPT が判定」と出す）。説明文を読まなくても、何が違うかが分かる
- **長い一覧は畳む**: 「モード」のタブは、モードの一覧と、今の工程の組み合わせの要約だけを出し、工程ごとの選択肢は「選択肢を開く」で出す（カスタムを使っている間は開いたまま。0.8 までは全部が開いていて、タブの高さが約 3,900px あった）。翻訳先は選んだ言語だけを並べ、ほかは「ほかの言語を選ぶ」で出す。API キーは、今のモードが使う会社と保存してある会社を上に出し、ほかは「ほかの会社のキー」で出す
- **タブは左のサイドバー**: タブをアイコン付きで左のサイドバーに縦に並べ、中身の欄だけをスクロールする。幅が 768px より狭いとき（OBS のドックや、細くしたウィンドウ）は、サイドバーをアイコンだけの細い帯（56px）にする（名前は `title` で出し、見出しの代わりに線で区切る）。開け閉めのボタンは置かない（幅で決まるので、畳んだまま忘れない）。0.9.0-rc.2 までは、狭いとタブを上に横に並べていたが、8 つは入りきらず、右のタブがあることに気づけなかった。帯のときは、開いているタブの名前を中身の上に見出しで出す
- **見本のあるタブは 2 列、ないタブは 1 列**: 2 列が効くのは、設定を変えながら結果を見る画面だけ（入力欄が並ぶだけの画面を 2 列にすると、読む順番が分かりにくくなる）。見本のある字幕・アイテム説明・ランク・プロフィールは `OverlayPage.svelte` で並べる（プロフィールは 0.9 から。それまでは見本が上にあり、名前を入れている間はスクロールで見えなくなっていた）。ホームも 2 列（左に字幕）。マイク、モード、API キーと料金は、読みやすい幅の 1 列のまま。中身の欄が 44rem 以上（コンテナクエリ）なら左右半分ずつにし、左に設定、右にプレビューと OBS に追加（`AddToObs.svelte`）を止めておく（設定を変えながら見た目を確かめられる）。狭いときは 1 列にしてプレビューを上に置く。プレビューの下に OBS のソースの大きさを書く。OBS に追加は小さくまとめ、長い説明と URL は「うまくいかないとき」の窓に入れる（ドラッグする部分は窓の外）。同じ窓に、OBS に出した表示の動きがカクつくときは、ゲームの FPS に上限を付けると書く（実機で、ゲームが上限なしの 400 FPS で GPU を使い切っていると、OBS が前面にない間、ブラウザソースの描画が 1 秒に 5 回ほどに落ちた。字幕もカードも同じ。上限を付けると直り、OBS を管理者として実行しても直らなかった。確かめたのは、AtlasOS の 1 台だけ。OBS とブラウザソースは、ゲームと同じ GPU を使っていた）。同じことを、LP の「よくある質問」にも書く（追加はできたのに動きがカクつく人は、「うまくいかないとき」を開かないかもしれない）。ほかのタブは読みやすい幅に留める
- **URL を手で書き換えさせない**: 見せ方はすべて画面の操作で変え、OBS に貼る URL はコピーするだけ
- **OBS へはドラッグで追加**: 「OBS に追加する」のボタンを OBS のプレビューかソースの一覧にドラッグすると、名前と大きさを合わせたブラウザソースができる（URL に `layer-name` / `layer-width` / `layer-height` を付ける。OBS 25 以降。OBS を管理者として起動していると使えない）。うまくいかないときのために URL のコピーも残す。名前に空白は使わない（`+` になり、OBS がそのまま読むことがある）。ドラッグする部品はリンクにせず、渡すのは URL だけ（ブラウザが付けるショートカットのファイルなどを OBS が先に読むと、ソースができない）。Tauri の画面はファイルを落とす処理を切る（Windows ではページの中のドラッグが働かなくなる）

| タブ | 内容 |
|---|---|
| ホーム | はじめかた、今出ている字幕（止まっている間は見本）とテスト字幕、入力レベル、「音が届いていません」、今のモードと Chrome のウィンドウ、言語の要約 |
| マイク | 入力デバイス（一覧の更新つき。見つからなければそう出す）、入力レベルのメーター（-60〜0 dB）、字幕を始めてから 5 秒間、一度も -60 dB を超えなければ「音が届いていません」、話す言語、話している途中から字幕を出すか、文の区切り（すぐ 0.5 秒 / ふつう 0.75 秒 / つなぐ 1 秒。ミリ秒は「数値で指定」のダイアログ） |
| 字幕 | プレビュー（オーバーレイを推奨サイズ 1000×400 で開いて縮めたもの）とテスト字幕、11 章の見せ方（揃え、文字の大きさは話した言葉と翻訳を別々に、px の数値の選択肢で（話した言葉 16 / 24 / 32 / 40、翻訳 16 / 20 / 26。既定が一番大きい。もっと大きくするなら「数値で指定」）、大きさは「数値で指定」でも決められる）、「文字の見た目」の節（11.1）に話す言語と翻訳先の行ごとのフォントと太さ（6.3。ダイアログで検索してカードから選ぶ。先頭は「標準」で、Google Fonts、この PC のフォントの順に並べる。この PC のフォントは一度に 500 件まで描く）と半透明の帯。「詳しく」に文字の色、縁取り、影、行間、字間、帯の色と濃さ。文字の色で変わるのは通常の文字だけで、ヒーロー名はピンク、スキル名は水色、アイテム名はゲーム内のスロットの色のまま（縁取りより暗い文字では、同じ色味の濃い色）。この色分けを変えたい人は OBS のカスタム CSS で `--hero-color`・`--ability-color` を上書きする。並べた選択肢で足りない値は、どの設定も見出しの横のボタンから開くダイアログで決める（変えた項目だけを送る）、OBS に貼る URL と置き方 |
| 買ったアイテム | プレビュー（380×330。見本を 2 つ並べておく。実際の試合で出た組み合わせと数字（ミナのスイフトストライカーとエクストラスピリット））、出しておく時間（4 / 6 / 8 / 12 秒）、位置（3×3）、表示言語、統計を添えるか、OBS に貼る URL。Windows 以外では、使えない理由と見本だけ（18.5） |
| アイテム説明 | プレビュー（420×480。見本のカードを出しておく）、出しておく時間（4 / 6 / 8 / 12 秒か「数値で指定」）、説明の言語、位置（3×3）、OBS に貼る URL |
| ランク | プレビュー、位置（3×3）、Steam のアカウント（フレンドコード。`SteamAccount.svelte`。0.9.0 で「プロフィール」に移したが、使っているヒーローを外して（9.13）使うのがほぼランクだけになったので、0.9.1 で戻した。「フレンドを追加」に出ている番号。SteamID64 も可）、ランク名の言語、「文字の見た目」の節（11.1。行間と帯はない）、OBS に貼る URL |
| 統計 | 確定した字幕から数えた、字幕を出していた時間と字幕を出した日の数、字幕の数と喋った量（日本語・中国語・タイ語など空白で区切らない言語は文字数、ほかは語の数）、よく呼んだヒーロー・アイテム・スキル（種類ごとに上位 5 つ）。上に前回の回（出している間は今回。長さ・喋った量・字幕の数・名前）、今週・今月・ぜんぶを切り替える合計（PC の時刻で、週は月曜から。開いたときは今週）、直近 1 年の日ごとの喋った量の草（GitHub のように 1 日 1 マス）、直近 90 日の時間帯の表（曜日 × 時。字幕を出していた時間）、下に字幕を始めてから止めるまでの回ごとの一覧（新しい順に 50 回。「もっと見る」で 50 回ずつ増やす。何回分を送るかは窓ごとに WebSocket で core に伝え（`ClientMsg::Stats`）、core がその数で一覧を作って送る。窓が取ってきた回を自分で持たないので、別の窓で消しても食い違わない。日時・長さ・喋った量・字幕の数。押すとその回の名前と「この回を削除」）、いちばん下に「統計をすべて削除」（どちらも確かめてから消す） |
| API キーと料金 | OpenAI の API キーの作り方（登録 → クレジットカードの登録と前払いのチャージ → キーの作成 → 貼り付け。OpenAI を使ったことのない配信者向け。キーが保存されていなければ開いておく）。OpenAI（文字起こし・翻訳・読み）と xAI（ライトなどの Grok の確定の文字起こし）。状態（保存済み・未設定・読めない。読めないときは理由を出す）、キーの作成ページへのリンク、新しいキーの保存・削除。キーそのものは表示しない。下に料金の概算: OpenAI と xAI の料金の概算を、使い道（途中の字幕・確定した字幕・用語と翻訳・ふりがな・辞書の読み）ごとに「起動してから」と「今月（UTC）」で出す。ベータのコードで使っているときは、どの会社の分が自分に請求されないかを添える（`panel.codePaid`）。正確な額は OpenAI と xAI の使用量のページへ |

**料金の概算**（`usage.rs`）: 音声は送った長さ（途中の字幕は commit しなかった分も含む。確定の字幕は WAV の長さ）、LLM は応答の `usage` のトークン数（キャッシュから読んだ分は安い単価）を数え、モデルの単価を掛ける。単価はアプリに持つ（OpenAI の料金ページ、2026-11）。知らないモデルを設定したら、その分は合計に入れず「単価が分からない」と出す。途中の字幕は 0.1 秒ごとに音声を送るたびに数える（接続が切れても送った分は数える）。応答が届かなかった分（タイムアウトなど）は数えられないので、少なめに出ることがある。画面には最新の値だけを流し（`watch`。入力レベルと同じく字幕などの broadcast には混ぜない）、月ごとの分は変わってから 5 秒待ってまとめて `{データディレクトリ}/usage.json` に保存する（一時ファイルから置き換える）（`monthly.rs`）

**統計**（`stats.rs`）: 字幕が確定したとき（`Store::settle_segment`。テスト字幕は数えない）に、今の回の字幕の数、空白を除いた文字数、語の数と、原文の用語のうちヒーロー・アイテム・スキルの参照（`hero:13` など）ごとの回数を足す。略称で呼んでも、参照で数えるので同じものになる。人と基本用語は数えない（プロフィールを使う人が少なく、基本用語はゲームの名前ではない）。文そのものは残さず、数だけを `{データディレクトリ}/data.db`（SQLite。rusqlite に SQLite を同梱。設定と同じファイル。5 章）に書く。回の id は乱数にする（PC の間で統計を合わせても重ならない。0.14 までは連番で、`stats.db` にあった。初めて起動したときに id を振り直して移し、ファイルは `stats.db.migrated` に名前を変えて残す）。

- **回**: 字幕を始めてから止めるまで（`transcriptionEnabled` が変わったとき。設定を変えて字幕の処理を作り直しても分けない）。行は最初の字幕が確定したときに作る（何も出なかった回は残さない）。止めたあとに仕上がった字幕は、止めた回に数える。`ended_at` は止めた時刻か最後に確定した時刻なので、止めずにアプリを閉じても長さが残る
- **テーブル**: `sessions`（始めた・終えた時刻と数）、`session_names`（回・参照・回数）、`utterances`（確定した字幕ごとに、回・話し始めた時刻・言語・文字数・語の数。時刻は `Segment::spoken_at`。表示順の `started_at` は、途中の字幕を出さないときなどに見せ始めた時刻へ書き換わるので使わない）。形を変えたら `PRAGMA user_version` を上げて `migrate` に足す
- **字幕ごとの行（2026-11-26）**: 今の画面は回ごとの数だけで足りるが、回の中の流れ（どこでよく喋ったか）、日付をまたいだ回を 0 時で分けること、喋った量での時間帯、配信のほかの記録と時刻で合わせることは、字幕ごとの時刻がないと後からできない。記録していない過去の分は埋められないので、統計を出す 0.11.0 から残す。1 年毎日配信して数十万行（数十 MB）。文は残さない。後で文を残せるようにするなら、この表に列を足す。rc の間に作った DB（版 1 で `utterances` がない）は移さない。rc を使ったのは開発者だけなので、手で消す
- **前回、今週・今月・ぜんぶ**: 期間ごとの数は持たず、見せるときにその期間に始めた回を足す（SQLite の `localtime` で PC の時刻。週は月曜の 0 時から）。3 つとも毎回送るので、切り替えは画面の中だけで済む。操作パネルがつながるたびに数え直すので、日付が変わっても前の日の数は残らない。日付をまたいだ回は、始めた日に数える。「今日」は置かない。配信は夜から日付をまたぐことが多く、0 時で区切ると配信の途中で 0 に戻る。配信を振り返る単位は日ではなく 1 回なので、いちばん上に前回の回（回ごとの一覧の 1 つ目）を出す
- **時間**: 回の長さ（終えた時刻 − 始めた時刻）を足す。今出している回は、最後に字幕が確定した時刻までしか DB にないので、画面で今までの分を足す
- **草と時間帯**: 草は、今週の月曜から 52 週前の月曜から、回を始めた日ごとに足す（`days`。回のあった日だけ送り、画面で空の日を埋める）。時間帯は、直近 90 日の回を 1 時間の区切りで切り、切れ端の長さを PC の時刻の曜日と時に足す（`hours`。SQLite の再帰 CTE。7 × 24 個を毎回送る）。どちらも 1 つの色（primary）の濃さを 5 段階にし、いちばん多いマスに対する割合で決める。配信の振り返りには「いつ、どれだけ」が分かれば十分なので、細かい目盛りは出さず、マスに指を乗せると日付と量が出る
- **なぜ SQLite か**: 回は増え続ける（このときは、設定は丸ごと読み書きするので JSON でよい、としていた。0.15 で設定も SQLite に移した。5 章）。JSON では足すたびに全体を書き直し、上限を決めて捨てるしかない。SQLite なら 1 行足すだけで、全部を残しても軽く、集計は問い合わせで出せる。0.11.0-rc.1 の `stats.json`（今月の合計だけ）は引き継がない
- 名前とアイコンは、操作パネルが辞書から引く

- プレビューの iframe は `color-scheme` を中身（ライト）に合わせる。ダークの画面に違う color-scheme の iframe を置くと、背景が白く塗られて透過しない
- Tauri のウィンドウで外部へのリンクを開いたら、ふだんのブラウザで開く（`on_new_window`）

API（すべて `/api`）:

- **画面が呼ぶ関数（`POST /api/rpc/<名前>`。`rpc.rs`）:** 本文は入力の JSON（入力がなければ `null`）、返事は出力の JSON。失敗は状態コードと、画面にそのまま出す説明の文。理由を画面で使い分けるもの（ベータのコードをもらえない、OBS につながらない）は、失敗ではなく出力（`{ Ok } | { Err }`）で返す
  - 関数は `server.rs` の `calls` に、名前を付けて並べる（`settings`、`updateSettings`、`setKey`、`devices`、`languages` など）。どれも `async fn(Arc<Store>, 入力) -> Result<出力, Failure>` の形
  - その一覧（名前と、入力・出力の型）を、ts-rs の型と同じく `cargo test` が `frontend/src/generated/Api.ts` に書き出す。画面の `api`（`lib/api.ts`）はこの一覧から作るので、ない名前や違う型では呼べない（前は、パスと型の対応を Rust と TypeScript の両方に手で書いていて、片方だけ変えても気づけなかった）
  - `languages` は言語のコードだけを返す。表示名は操作パネルが `Intl.DisplayNames` で画面の言語（日本語）で作る（翻訳先は配信者が読める名前で選ぶ。`pt-PT` は「ポルトガル語」と出す）
- **本文が JSON でないもの:** 人の辞書のアイコンの画像（`POST /people/icon`）と、人に渡すファイルの中身（`POST /people/import`）。フォントの配信（`GET /fonts/…`）と Chrome のページの WS（`/chrome/ws`）も、関数にはしない
- 検討して見送ったもの（2026-12-10）: ConnectRPC（Rust の型ではなく proto が正になる）、OpenAPI（ts-rs と別に、型の derive がもう 1 つ要る）、qubit（ts-rs の上の RPC。クライアントが、切れたあと購読し直さず、引数のおかしい呼び出しでサーバー側が panic する）。`/ws` は型がもう付いていて、再接続も `ws.ts` にあるので、そのままにした

- `/api` と `/ws` は Host ヘッダーが `127.0.0.1` / `localhost` / `[::1]` のときだけ受け付ける（DNS リバインディング対策）。Origin があれば、呼ばれたアドレスと同じもの（`http://{Host}`）だけを通す（別のサイトからの呼び出しの対策。WebSocket や、本文を読まない POST はプリフライトなしで届くので、JSON に限るだけでは防げない）。`Origin: null` も通さない。no-cors の GET（`<img src>` など）には Origin が付かないので、`Sec-Fetch-Site: cross-site` も断る（`same-site` は Origin の判定に任せる）。どちらも付かないもの（curl など）は通す。ポートの値は持たない。Vite の開発時は、プロキシが Host も Origin も `localhost:5173` のまま渡すので同じ形になる（文字列の proxy は Host を書き換えるので、`vite.config.ts` の `/api` はオブジェクトの形にする）
- **Bluetooth のマイクの注意（0.10.1）:** Bluetooth のイヤホンは、マイクを開くと通話用の接続（HFP）に替わり、聞こえる音が悪くなる。字幕を始めたら急に音が悪くなった、という声が届いた（既定のマイクがイヤホンだった）。字幕に使うマイク（選んでいなければ OS の既定）が Bluetooth なら、どのタブでも、いちばん上の警告の並び（`Control.svelte`）に警告を出す（`MicAlerts.svelte`。配信者がわざわざ選ぶマイクではないので、間違いとして強く出す。前はホームの字幕の見本の下で、小さいウィンドウでは見えなかった）。音が届いていないときの警告も、同じ場所に移した（前はホームと「マイク」のタブの中）。警告は 1 つずつ中身とボタンが違うので、データの一覧にはせず、この並びに足していく。開くのを止めはしない（Bluetooth のマイクしかない人もいる）。Bluetooth かどうかは OS に聞く（`bluetooth.rs`。macOS は機器の接続の種類、Windows は機器を見つけたバスの名前が `BTH` で始まるか）。cpal の `interface_type` は、macOS では接続の種類を返さず、Windows でも通話用の口（`BTHHFENUM`）を Bluetooth と見なさないので使わない。名前（「Hands-Free」など）で当てる形は、Windows 11 で名前から消えたので採らない。Linux は聞いていない（注意は出ない）。**Chrome が開いたマイクも見る:** Chrome のウィンドウは、アプリのマイクと違うマイクを開くことがある（アプリのマイクを開けずに Chrome の既定に戻った、古い Chrome、Chrome の既定だけが OS の既定と違う、ウィンドウで選んだ）。ウィンドウは、開いたマイクのラベルを送る（`ChromeMsg::Mic` → `chrome.mic`。閉じたら None）。操作パネルは、ラベルを OS の名前と突き合わせて（`mic-names.ts`。アプリのマイクを Chrome の中で探すのと同じ決まり）、そのマイクが Bluetooth でも同じ警告を出す。突き合わせられなければ、分からないままにして何も出さない（嘘の警告は、出ない警告より害が大きい）。アプリのマイクを使えずに Chrome の既定へ戻ったとき（`instead_of`）は、「Chrome が別のマイクを使っています」も出す（違うマイクの声で字幕になる。前は、ホームの小さい字の行にだけ出ていた）。戻った先が同じマイクなら出さない。ウィンドウで選んだマイクは、アプリのマイクと同じものとして扱う（選択欄は、アプリのマイクが Chrome の中で見つからないときに、同じマイクを Chrome の名前で教えるためのもの）。Windows の判定は、Bluetooth のマイクがある実機ではまだ確かめていない。あとからつないだイヤホンを拾うために、操作パネルに戻ったとき（`focus`）に一覧を読み直す
- 残り: 辞書の状態、直近の Segment のログ、ミュート（グローバルショートカット）

## 13.6 トレイ常駐（`app/src/tray.rs`）

ウィンドウの閉じるボタンでは終了せず、WebView ごとウィンドウを閉じる（隠すだけだと WebKit のメモリが残る）。開くときに作り直す。設定と字幕はアプリの本体が持ち、ウィンドウの大きさと位置は tauri-plugin-window-state が保つ。字幕とオーバーレイはアプリが配信しているので、誤って閉じると配信中に全部止まるため。

- トレイのアイコンを押すとウィンドウが戻る。メニューは 開く / 字幕を始める・止める / 終了。メニューの文字と説明は設定の `transcriptionEnabled` に合わせて変える
- 初めて閉じたときだけ、動き続けていることと終了の仕方を知らせる（`trayNoticeSeen`）。気づかずに字幕が動き続けると料金がかかるため
- 字幕が止まったら説明の文字で分かるようにする（ウィンドウを閉じていても）。エラーで止まったときは、OS の通知も出す（`app/src/notice.rs`、tauri-plugin-notification。0.9。配信の間はゲームが前にあって、操作パネルもトレイも見ていない）。操作パネルが前にあるときは出さない（画面に理由が出ている）。自分で止めたときと、音が届かないだけのときは出さない（マイクを切るのはよくある）。キーがなければ、トレイの「字幕を始める」は操作パネルを開く
- ホットキー（字幕を始める・止めるキー。画面でも「ホットキー」と呼ぶ。`app/src/hotkey.rs`、tauri-plugin-global-shortcut、設定の `toggleHotkey`。0.9）: どのアプリが前にあっても、決めたキーで字幕を始める・止める。既定では使わない（頼まれていないキーを取らない）。キーはホームの「始める・止めるキー」で、実際に押して決める（`HotkeyCard.svelte`。修飾キー + `KeyboardEvent.code` の形で保存する。文字のキーだけは、打つたびに切り替わるので受けない。F1〜F24 は 1 つでもよい）。押した結果は OS の通知で返す（画面を見ていない）。登録できなかったとき（ほかのアプリが使っている）も通知で知らせる。鍵がなければ、トレイと同じく操作パネルを開く
- 更新は起動したときに確かめ、そのあとは字幕を止めている間に 6 時間ごとに確かめる。「あとで」を選んだら、次に起動するまで聞かない
- 単一起動にする。閉じているときにもう一度起動すると、ポートを取り合わずにウィンドウを出す
- Mac は Dock のアイコンを押しても戻る
- Linux はトレイの出ない環境があり、閉じると戻せなくなるので、今までどおり閉じたら終了する
- Linux では `tray-icon` を有効にしない（`app/Cargo.toml`）。有効にすると GPL-3 の libayatana-indicator と ayatana-ido が AppImage に入る。Tauri の CLI は `Cargo.toml` の `tauri` の features を OS を区別せずに読み、`tray-icon` があれば deb の依存と AppImage に libayatana-appindicator を足す。`workspace = true` の依存の features は読まないので、`tauri` は workspace の依存にする

## 13.5 自動更新（`app/src/main.rs`、tauri-plugin-updater）

- 起動したときに GitHub の最新のリリースの `latest.json` を読み、新しい版があれば「更新しますか？」のダイアログを出す。「更新する」で入れ替えて再起動する（字幕は一度止まる）。開発中のビルドでは確かめない
- **新しい版があることを、操作パネルに出し続ける（0.9.7。`watch_updates`、`Store::set_update`、`UpdateNotice.svelte`）:** 0.9.6 までは、ダイアログを「あとで」で閉じると次に起動するまで聞かず、新しい版があることがどこにも見えなかった。常駐させたまま起動し直さない人は古い版のままになる（2026-11-20 に届いた誤りの報告 3 件は、どれも直したあとの版に更新していない人だった）。新しい版を見つけたら、デスクトップアプリが core に知らせ（`SettingsView::update`）、操作パネルのどのタブにも「新しい版（0.9.8）があります」と「更新する」を出し続ける。確かめるのは、起動したときと 6 時間ごとで、字幕を出している間も確かめる（出すだけで、勝手には更新しない）。ダイアログで聞くのは今までどおり、起動したときか字幕を止めている間に 1 度だけ。「更新する」を押すと（`/api/rpc/updateApp` → `Store::request_update`）、もう聞かずに入れ替えて再起動する（操作パネルは IPC を使わないので、デスクトップアプリが core の合図を待つ）。入れ替えられなければ、ダイアログで知らせる。ダイアログで聞いている間や入れ替えている間に押された「更新する」は、待たせておかずに忘れる（`Store::forget_update_request`。残すと、「あとで」と答えたあとに黙って入れ替えが始まる）。最新の版は今までどおり GitHub の `latest.json` で見る（実際に入れ替えるファイルの出どころと同じなので、食い違わない）。実際の更新（古い版から新しい版への入れ替え）は、この変更では確かめていない（開発中のビルドは更新を確かめない）
- 更新のファイルは署名して配り、アプリは `tauri.conf.json` の公開鍵で確かめる。秘密鍵とそのパスワードは Secrets（`TAURI_SIGNING_PRIVATE_KEY` / `TAURI_SIGNING_PRIVATE_KEY_PASSWORD`）にだけ置き、リリースのビルドの「署名して作る」手順にだけ渡す。秘密鍵をなくすと、今のアプリに更新を配れなくなる
- 更新のファイルはリリースのときだけ作る（`--config '{"bundle":{"createUpdaterArtifacts":true}}'`。main や手で実行したビルドに秘密鍵を渡さない）
  - macOS: `deadlock-jimaku_universal.app.tar.gz`（Apple シリコンと Intel の両方入り。`darwin-aarch64` と `darwin-x86_64` に同じものを書く）
  - Windows: NSIS のインストーラー（`windows-x86_64-nsis`）
  - Linux: AppImage だけ（`linux-x86_64-appimage`）。deb・rpm はそれぞれのパッケージの仕組みで入れ直すので、更新の知らせを出さない（`latest.json` に載せない）
- `latest.json` はリリースのワークフローで作る（署名の `.sig` の中身を入れ、`.sig` 自体はリリースに載せない）
- v0.1.2 までのアプリには自動更新がないので、一度だけ手で入れ直す
- **更新の内容（`CHANGELOG.md`、`WhatsNew.svelte`、`lib/changelog.ts`。0.6.0-rc.11）:** 更新したあとの最初の起動で、何が変わったかをダイアログで出す。GitHub のリリースノートは読まれないので、画面の場所や送り先が変わることをアプリの中で知らせる。使う人向けの文を、リポジトリの `CHANGELOG.md` に版ごとに書き（書く場所は 1 つ）、サイトが `/changelog.md` として配り（`web/src/pages/changelog.md.ts`。別のオリジンから読めるよう `_headers` で許す）、アプリはそこから読む（0.14.0 から。それまではビルドのときに埋め込んでいた）。埋め込まないのは、版を重ねるほど増える文を、動くのに要らないのにアプリが抱えないため。出したあとでも直せ、画像も置ける。中身はマークダウンで、`@humanspeak/svelte-markdown` で出す（`ReleaseNotes.svelte`。箇条書き、リンク、画像）。`* ` の箇条書きは、アプリに出さない細かい変更として読むときに除く。読めなかったとき（つながらない、LP をまだ出していない）は、ダイアログを出さず、見たことにもしないので、次につながった起動で出る。「このアプリについて」の「更新の内容」は、開いたときに読む。設定に、最後に見た版（`notes_seen`。プレリリースの印は付けない）を持ち、それより新しくて今の版までの内容をまとめて出す（何版か飛ばした人には、見ていない分を全部）。プレリリースは本リリースの版の内容を 1 回だけ出す（rc ごとには出さない）。新しく入れた人には出さない（設定のファイルがなければ、今の版まで見たことにする。はじめかたがある）。この項目ができる前（0.5 まで）から使っている人には、今の版までの内容を出す。「このアプリについて」からも開ける 大きい版では、見出しのすぐ下に告知の画像を置く（`![…](https://jimaku.deadlock.jp/announce/<版>.png)`。画像は `web/public/announce/`）。まだ見ていない内容に画像があれば、ダイアログを広げる（読む前に分かるので、あとから幅が変わらない）。押すと、元の大きさで開く

## 13.7 第三者のライセンス表示（`notices/`、`frontend/scripts/notices.ts`）

- `notices/third-party.txt` は `mise run notices` で作ってコミットする。手で編集しない。読みの辞書（現代話し言葉 UniDic）の表示は別のファイル（`notices/unidic.txt`。利用規約でも読む）
- 載せるのは配るものだけ。Rust は `cargo tree --edges normal,no-proc-macro` を build.yml の 4 つのターゲットごとに解決し、リンクされる crate を集める（dev-dependencies、build-dependencies、proc-macro は成果物に入らない）。フロントはほぼ全部が devDependencies なので、`vite build` の結果に実際に残ったモジュール、フォントなどのアセット、CSS の `@import` から取る
- 外の道具（`cargo-about` など）は使わない。フロントの分と NOTICE は結局自分で書くので、Node のスクリプト 1 つのほうが単純で、版の固定も要らない
- 著作権表示はパッケージの中のライセンスファイル（サブフォルダの分も）から取る。同じ本文は 1 度だけ書く。`OR` のものも選り分けず全部のファイルを載せる（本文は重ねないので大きくならず、SPDX の式を読まなくて済む）。ファイルがないものは、推測で埋めず一覧に分けて出す
- crate とバンドルから分からないもの（Rust の標準ライブラリ、WebView2 SDK の静的ライブラリ、NSIS、AppImage のランタイムと同梱ライブラリ）は `notices/platform.txt` に手で書き、生成のときに差し込む。WebView2 SDK や Ubuntu の版を上げたら見直す
- About からは開いたときに読み込む（`import("...?raw")`。全文を初期のバンドルに入れない）
- Google Fonts のフォントはアプリに含まないが、`notices/fonts.txt`（手で管理。ファミリーごとの著作権表示と OFL の本文を 1 度）を About に出す。`font-catalog.json` の全部のファミリーが載っていることをテストで確かめる。見本の SVG は数文字の輪郭で、OFL の及ばないフォントを使って作った文書として扱い、同じファイルに出所を書く。利用規約の「使っているソフトウェア」はアプリに組み込むものの表示なので、含めない
- `mise run check` と build.yml（Linux）が `--check` で作り直して比べ、古ければ失敗する。3 秒ほどで済む

## 14. 実装フェーズ

| Phase | 内容 | 完了条件 |
|---|---|---|
| 0 | 土台: workspace、Tauri + axum + Svelte、WS upsert、ダミーの Segment ✅ | OBS にダミー字幕が流れて消える |
| 1 | 言語の対応表、assets（glossary 生成、アイコンのキャッシュ）、Rich の描画 ✅ | ダミーの Enriched がアイコン・ルビ付きで、複数の言語で表示される |
| 2 | mic → VAD で区切り → Voxtral Realtime（partial）→ Small Transcribe 3（final） ✅（2026-11 に OpenAI へ切り替え。3 章） | 自分の声が字幕になる |
| 3 | enrich（ふりがな、翻訳、エンティティ） ✅ | 3 段階の表示が通しで動く |
| 4 | ランクオーバーレイ ✅ | ランクバッジが表示され、更新される |
| 5 | 仕上げ: 設定の保存と操作パネル ✅、インストーラー、自動更新、見た目（torph など） | 配布できる |

Phase 2 の前に、録音した実況音声で Voxtral 3 の精度（`context_bias` あり / なし、realtime / batch）を確かめる。

## 15. 将来の拡張案（今はスコープ外）

- **ゲーム内 VC・Discord の字幕と逆翻訳**: Windows のプロセス単位の録音（WASAPI Process Loopback）で取れる。Realtime の話者分離（`diarize`, `speaker_references`）が使える。外した理由は、チームメイトの同意、キャラのボイスや効果音の混入による精度の限界、コストと複雑さが倍になること。
- **チャット形式のバブル表示**: 上の機能を入れるときに、左右の配置と一緒に入れる。
- **話す言語の自動判定**: 音声認識は言語を省略すると自動で判定する。ただし短い発話や英単語の多い日本語では誤判定しやすく、用語ヒントの言語も決められなくなるので、今は明示的に設定する。
- **日本語以外の読み補助**（中国語のピンインなど）: Rich の `ruby` の仕組みをそのまま使える。
- **課金と OpenAI の中継**: サーバー（17 章）が OpenAI を代わりに呼び、利用者に API キーを用意させない。利用者の認証と使用量の上限が要る
- **画面からの読み取り**: ゲームの画面を取り込み、その試合に出ているヒーローを読んで、聞き取りと翻訳の手がかりにする。画面を見るだけなので、OBS の取り込みと同じ扱いになる。まず、読めるかどうかだけを測った（`cargo run -p overlays-core --release --example heroes_eval`）
  - 上部バーの枠は、deadlock-api のカード画像（`icon_hero_card`、280×380）を 70×95 に縮めて、上の端に付けて置いたもの（1080p）。枠の中心は、画面の中央から左右に 146 画素、そこから外へ 88 画素おき。`top_bar_vertical_image` と顔のアイコン（`icon_image_small`）は、ヒーローごとに縮尺も絵も違い、使えない
  - 枠ごとに全ヒーローのカードと比べる（色の正規化相互相関、位置は ±2 画素まで探す）。1080p の 5 枚（開始前、試合中、死亡中、調子がいいとき、瀕死のとき）の 60 枠で、正解 55、不明 5、間違い 0。合っている枠は 0.92 以上、合っていない相手と、読めない枠、誰もいない枠は 0.57 以下（しきい値 0.8）。12 枠で約 0.16 秒（1 スレッド、絞り込みなし）
  - 不明の 5 枠は、死亡中の暗い枠（2 つ）、キルの直後に大きく出る枠、調子がいいときと瀕死のときの別の絵（`hero_card_gloat`、`hero_card_critical`）。メンバーは試合の間に変わらないので、ふだんの絵だけを見本にして、読めた枠から埋めていけばよい。別の絵も見本にすると 0.93 で当たるが、見本が 3 倍になり、誰もいない枠の点数が 0.70 まで上がる。ショップを開いている間は上部バーごと消える
  - 確かめていないこと: 1080p 以外の解像度と HUD の大きさの設定、16:9 以外、圧縮していない画面（測った画像は WebP から起こした）、ストリートブロール（4 対 4。枠は内側から 4 つ）。ヒーローの見た目を変える MOD が入っていると、絵が変わって読めない
  - 左下のアイテム欄も同じ方法で読める（`--example items_eval`）。枠は、ショップの画像（`shop_image`、200×200）を 54×54 に縮めたもので、左上の枠は (26, 946)、横も縦も 62 画素おきに 6 列 2 段（1080p）。右上の段の印と縁を外して、173 個のアイテムと比べる。1080p の 8 枚の 96 枠で、正解 93、不明 3、間違い 0。合っている枠は 0.83 以上（Disarming Hex だけが 0.83〜0.89 と低く、ほかは 0.93 以上。理由は分かっていない）、空の枠は 0.73 以下。12 枠で約 0.6 秒（あとで 9 ミリ秒にした。18.2）。試合を 23 分記録した画面（`experiments/data/item_slots_match/`、`top_bar_match/`）では、空の枠が 0.82 まで上がったので、しきい値は 0.83 にした（18.3）。観戦中の上部バーも、その画面で確かめた（25 枚で、観戦中かどうかを全部当てた）
  - 不明の 3 枠は、クールダウンで暗い枠（0.67〜0.77）。暗くても、いちばん近い見本は合っている。クールダウンは、使ったアクティブにも、発動したパッシブにも出る（どちらかは API の `is_active_item` で分かる）
  - 前に読んだときになかったアイテムが、買ったアイテムになる（並びは入れ替わるので、枠ではなく名前の集まりで比べる）。買った瞬間に、アイテム説明のカードを出せる。自分のヒーローも分かるので、deadlock-api の `analytics/item-stats?hero_id=` と `analytics/hero-stats` から、そのヒーローでそのアイテムが買われる割合（買った試合 ÷ ヒーローの全試合）も出せる。使った瞬間に出すのは、うるさいのでやらない
  - ショップを開いている間は、欄がちょうど 40 画素上にずれる（大きさと横の位置は同じ）。ショップを開かずに、近くでショートカットで買うことも多いので、買った瞬間はどちらの位置にも出る。買うと並びが大きく入れ替わる（新しいアイテムが先頭に入り、段ごと入れ替わることもある）
  - 買うと、画面の右に「ITEM PURCHASED」の通知が出る（アイコン、名前、値段）。アイコンは同じ 54×54 の絵で、左上は (1646, 418)。同じ照合で Extra Regen が 0.98（次点 0.56）。通知のない画面では、同じ場所が 0.76 まで上がる（のっぺりした背景に合いやすい見本がある）ので、しきい値との余裕は小さい。ただし、ショップの中で買ったときは出ない（開発者がゲームで確かめた）。片方の買い方でしか出ないので使わず、どちらの買い方でも分かる持ち物の差で決める
  - アイテム欄で確かめていないこと: ストリートブロール（並びが違う）、作り替えたとき
  - Windows の実機で、取り込みを確かめた（`--example capture`。Windows 11、1920×1080、ボーダーレス全画面、サンドボックス）。Windows.Graphics.Capture（`CreateForWindow`）で、Deadlock のウィンドウを 1920×1080 のまま取れる。ほかのアプリの後ろにあっても取れる。始めるまで 56〜83 ミリ秒、1 枚の読み出しは 12〜14 ミリ秒。枠を消す設定とカーソルを外す設定は通った（枠が出ていないことは、目では見ていない）
  - 取り込んだ生の画像でも、上の配置の数値は手直しなしで合う（ヒーロー 0.96〜0.97、アイテム 0.85〜0.99、空の枠 0.67〜0.70）。1 秒おきに 60 枚取りながら売り買いすると、買ったアイテムは次の 1 枚で読めた。買った直後の演出で読めなくなることはなかった（正解は目で見ただけで、評価のデータにはしていない）
  - ショップでアイテムにカーソルを合わせると、説明のカードが左下に出て、アイテム欄を隠す。その間は 12 枠のうち 9 枠ほどが不明になる（60 枚のうち 3 枚。間違った名前は出ない。カードの掛かった枠は 0.76 まで上がる）。読めなくなった枠を「売った」と数えると、カードが消えたときに「また買った」と間違えるので、ショップを開いている間は、売ったとは決めない（18.3）
  - 取り込みの負荷を測った（`--example capture_load` と `experiments/capture_load.ps1`。サンドボックスで立ったまま、FPS の上限なし、1 秒に 3 回、OBS に映した状態で、30 秒を 2 周。FPS は PresentMon）。取り込みの有無で、ゲームの FPS に差は出なかった（平均は 421 前後で差は 0.2% 未満、下位 1% は 280〜287 で、取り込まないとき同士でも 4 ほど揺れる）。読み出し 1 回は、画面全体で 3.9 ミリ秒、上の端と左下だけ（`CopySubresourceRegion`）なら 0.6〜0.9 ミリ秒。取り込みのプロセスの CPU は 1 コアの 0.4%（上の端と左下だけ）〜1.4%（画面全体）、GPU は 0.2% 以下
  - フレームプールを 1 枚にすると、手元のフレームを閉じた直後に次の 1 枚が入って止まる。次に読むときプールにあるのは、前に読んだ直後の古い画面なので、それを捨ててから次を待つ（届くまで平均 10 ミリ秒ほど、最大 20 ミリ秒弱）。Deadlock が裏にあると、ゲームが 46 FPS 前後に落とす（取り込みは続く）
  - 取り込みで確かめていないこと: 実際の試合（CPU が忙しい場面）での負荷、OBS で録画や配信をしている間の負荷、排他の全画面、FPS に上限を掛けたとき、1080p 以外、HDR
  - 画面にはほかに、右下の試合 ID、左のキルログ、中央下の復活までの秒数、左下のアイテム欄が出ている。スコアボードと ESC のメニューには、ヒーローの名前が文字で出る

## 16. 未確認事項（実装前に確かめる）

- [x] Voxtral 3 Realtime の WS プロトコル（3.1 にまとめた）
- [x] 用語ヒント（`context_bias`）
- [x] モデル ID（`/v1/models` で確認）: `voxtral-mini-transcribe-realtime-3`, `voxtral-small-transcribe-3`, `mistral-large-4`
- [x] 日本語の精度（`experiments/stt_eval.py`, sample01: iPad で録った 22 秒の独り言）
  - 文字誤り率は全条件で約 5%。誤りは「えーね」「いや」などのフィラーが落ちたことと「ではある → である」だけ
  - ヘイズ・バイオレット・バレットダンス・ウルト・デッドロックは、`context_bias` なしでも全条件で正解
  - realtime は句読点なし、batch は句読点あり。batch の応答は 22 秒の音声で約 2.7 秒
  - realtime の最初の delta は、発話開始から約 1.5 秒後
  - ターン検出は 22 秒全体で 1 ターンになった → VAD で区切る設計に変えた（3.1）
- [x] パイプラインを通しで確認（`--input-file` で sample01 を実時間で流す）
  - VAD で 4 発話に区切られ、partial → final が順に届いた。final は発話終了から 1〜3 秒
  - 0.43〜0.45 秒の間（`min_silence_ms` 400 より少し長い程度）は区切られず、3 文が 1 つの字幕になった。実際のマイクで長すぎると感じたら 350ms 程度に下げる
  - `context_bias` は 392 語（日本語の名前と略称）で、Realtime もバッチも 400 エラーにならなかった
- [ ] 実際のマイクでの確認（このパイプラインはファイル入力でしか通していない。Windows の WASAPI と macOS のマイク許可を含めて確認する）
- [ ] 音声認識の候補: Microsoft MAI-Transcribe-2（Artificial Analysis の英語中心の WER で 2.0%、Voxtral Small 3 は 2.1%。日本語対応、`phraseList` で用語ヒント、リアルタイム版は public preview で SLA なし）。準備の手間（Azure のリソース）と preview であることから今は採用しない。確定字幕の文字起こしだけなら `stt.rs` で差し替えられるので、正式版になって日本語で上回れば検討する
- [ ] 本番に近い条件（配信用マイク、プレイしながら 5〜10 分、用語を多めに）でもう一度測る。`context_bias` の効果はこの条件でないと見えない
- [ ] Realtime セッションの最大接続時間と、切れたときの挙動
- [x] Large 4 / Small 4 の比較（同じ文で Large 4 は 21〜24 秒・推論 2,400〜2,900 トークン、Small 4 は 3 秒・推論なし）→ Small 4 を採用
- [x] `response_format: { type: "json_schema", json_schema: { name, strict, schema } }` が使える
- [x] enrich を通しで確認（sample01）: 4 発話すべてが enriched になり、ふりがな・固有名詞は正しく、final から 0.5〜2 秒
- [ ] プロンプトキャッシュが効いているか（`usage.prompt_tokens_details.cached_tokens`）を配信の長さで確認する
- [ ] 翻訳の質: 英語・ロシア語・中国語以外の言語で、ゲーム実況の口語がどこまで自然に訳せるか
- [ ] ヒーローの `items` から signature スキルを引くときの対応関係

## 17. LP とサーバー（`web/`, `server/`）

どちらも pnpm workspace のパッケージで、Cloudflare Workers に置く。`deadlock.jp` には別の Worker がいるので、サブドメインを分け、Worker も分ける（LP の文言を直してもアプリの使う API に響かず、別々にデプロイできる）。

| | ドメイン | 中身 |
|---|---|---|
| `web/` | `jimaku.deadlock.jp` | Astro の静的なページ（トップ・プライバシーポリシー・404）を Workers の静的ファイル配信で配る。サーバーで動かす処理はないので Astro のサーバー機能は使わない |
| `server/` | `api.jimaku.deadlock.jp` | Hono。パスは版（`/v1`）で区切る。アプリ専用なので `jimaku` の下に置く（`deadlock.jp` 全体の API に見えないように） |

- **リリースのファイル名**: 版の番号を付けない（`deadlock-jimaku_x64-setup.exe`、`deadlock-jimaku_universal.dmg`、`deadlock-jimaku_amd64.AppImage` / `.deb`、`deadlock-jimaku.x86_64.rpm`）。LP は `releases/latest/download/<ファイル名>` で最新版を直接落とすので、名前が変わらないようにする。版はリリースの名前で分かる（v0.1.2 から）
- **名前**: 表示名は「Deadlock字幕」（画面・ウィンドウ。0.12 までは「デドロ字幕」。「デドロ」と呼ぶ人は少なく、ドメインとも揃うので 0.13 で変えた。インストーラーとアプリ一覧の名前（`productName`）も同じ。Windows のインストーラーは、入れる場所とアンインストールの登録を `productName` から決めるので、名前を変えただけだと前の版が残って 2 つ入る。入れる前に、前の名前の版をアンインストールする（`app/windows/hooks.nsh` の `NSIS_HOOK_PREINSTALL`。設定と統計は識別子の場所にあり、消えない。デスクトップに置いたショートカットは消える）。Mac の自動更新は、いまあるアプリの入れ物の中身を入れ替えるので、Finder での名前は入れ直すまで「デドロ字幕」のまま。Linux だけはパッケージ名に日本語を使えないので、アプリ一覧の名前も `deadlock-jimaku`）。英数字の名前は `deadlock-jimaku`（実行ファイル・インストーラーのファイル名・Linux のパッケージ名。日本語の「デドロ」を知らない人にも Deadlock の道具だと分かり、ドメインとも揃う）。Worker（`deadlock-jimaku-api` / `deadlock-jimaku-web`）とリポジトリ、D1 も同じ名前にする。アプリの識別子は `jp.deadlock.jimaku`（ドメインを逆にしたもの）。データの置き場所と資格情報ストアの名前を兼ねるので、変えると設定とキーは引き継がれない（v0.1.4 で `dev.deadlock-stream-overlays.app` から変えた。開発中で配っていないので、入れ直す）。v0.1.0〜v0.1.1 の英数字の名前は `dedoro-jimaku` だったので、Linux のパッケージはそれを置き換える（deb の replaces / conflicts、rpm の obsoletes）
- **日本語だけ**: ドメインと利用者が日本向けで、ふりがなのように日本語に寄せた機能なので、LP もアプリの画面も日本語だけにする（英語に対応すると、文言を足すたびに両方書く手間が続く）
- **API**: ベータ期間中の無料の提供（17.2）と、その管理画面（17.3）、使う人を見分けるアカウント（17.5）。0.7 までは、おすそ分け（17.1）もここにあった。以前は別名を配っていたが、用語の判定を LLM に任せたのでやめた（9.1）。前のドメインは `api.deadlock.jp`
- **Mac の dmg**: 開くと左にアプリ、右に Applications、間に矢印が出るようにする（`app/tauri.conf.json` の `bundle.macOS.dmg`）。背景は `app/dmg/background.html` から `mise run dmg-background` で作る（1 倍と 2 倍をまとめた tiff なので Retina でもくっきりする）。CI では Tauri が見た目を付ける処理を飛ばすので、`TAURI_BUNDLER_DMG_IGNORE_CI` で飛ばさせない。Finder のアイコンの文字は暗い色なので、背景は明るくする
- **API キーの作り方**: LP にも節を置く（`#openai-key`）。キーが要ることと手順を、入れる前に見られるように。文はアプリの案内（`OpenAiKeyGuide.svelte`）と揃える
- **連絡先**: Discord のサーバー（招待リンクは無期限）。GitHub の Issues より配信者に身近で、ほかの人の質問も見られる
- **ダウンロード**: LP の「ダウンロード」の節に OS ごとのボタンを置き、`releases/latest/download/<ファイル名>` で最新版を直接落とす（GitHub のページに飛ばさない）。見ている OS の欄を目立たせる（iPad は Mac と同じ UA を名乗るのでタッチで見分け、Linux は x86_64 だけ）。一番上の「ダウンロード」は節へ移るだけにする（いきなり落とすと、すぐ下の「初めて開くときの警告の進め方」を見ずに止まってしまう）。警告の進め方や AppImage の実行の許可も欄に書く
- **LP**: 明るい紙色の地に、黒い配信画面を置く。一番上で実際のゲーム映像（`web/src/assets/hero.mp4`。字幕などを切って撮ったもの）の上に見本の字幕を流し、言語を押すと翻訳が変わる（`web/src/components/LiveDemo.svelte`。動画に焼き込まず部品を重ねるので、切り替えられ、スマホでも読める。OS の「動きを減らす」では止める）。見本の台詞はアプリの流れ（途中の字幕 → 色・アイコン・ふりがな → 翻訳）をなぞる。見本のすぐ下に、Deadlock字幕を使っている配信者をアイコン・名前・Twitch へのリンクで並べる（`web/src/lib/streamers.ts`。載せる許可をもらった人だけ。アイコンは `web/src/assets/streamers/` に置き、Twitch から直接は読まない）。字幕とランクはアプリの部品（`frontend/src/lib` の `Captions.svelte`・`RankBadge.svelte`）をそのまま使い、台詞と辞書だけを `web/src/lib/lines.ts` に用意し、`demo.ts` で画像を付けて辞書を渡す（見た目を二重に持たない）。アイテム説明のカードはアプリと同じ deadlock-ui を描く（データはビルドのときに deadlock-api から取って埋める。画像は訪問者のブラウザが取る）。節はほかの字幕アプリとの違いの順に並べる（精度、ふりがな、デッドロックの用語とアイテム説明、ランク、文字の見た目、統計、買ったアイテムの表示、軽さ）。あとから足した機能の段（統計、買ったアイテムの表示）には、見出しの上に、足した版を小さく出す（「v0.12.0 で追加」。NEW と違って、外す時期を決めなくてよい）。統計の絵（`stats-totals.webp`、`stats-days.webp`）は、ドアマンをよく使う配信者という筋で作った見本の記録（半年で 75 回。よく呼んだヒーローは自分と相手、アイテムとスキルは自分のヒーローのもの）を、アプリの統計タブに映して撮ったもの（本物の記録ではない）。買ったアイテムの表示の絵（`web/src/assets/purchases.webp`）は、アプリのオーバーレイに、実機の試合で出た数字（ミナ）を入れて撮ったもの。リアルタイムに出ることは売りにしない。続けて OBS（`obs-drag.mp4`。v0.4 の操作パネルからドラッグして足すところ。止まった 1 枚は字幕が出ているコマから作った `obs-drag.webp`。見えている間だけ流し、「動きを減らす」では流さずこの 1 枚を出す）、料金、はじめかた、ダウンロード（API キーの作り方は開閉式）、よくある質問の順（作者はよくある質問の中）。ほかの人を特定できるもの（名前・試合 ID など）は映さない。フッターに Valve の公式ではないことと、ゲームの画面・データ・アイコンが Valve の著作物で、データとアイコンは deadlock-api から取っていることを書く。プライバシーポリシーには、OpenAI・deadlock-api・開発者のサーバー（おすそ分けのときだけ。何を保存するかは 17.1 の「保存の仕方」と「表」に合わせる）に送るものと、PC の中に保存するものを書く。サイトのアイコン（favicon）は `favicon.svg`（アプリのアイコンと同じ形を手で描いたもの）と `favicon.ico`・`apple-touch-icon.png`（アプリのアイコンから作ったもの）。アプリのアイコンを作り直すときは、元の SVG を 1 つにして両方を作る。
- **新しい版の告知の画像**: Discord などに貼る 1 枚は、`mise run announce` で作る（`web/scripts/announce.ts` が `web/announce/index.html` を Chrome で開いて、2400×1350 の PNG にする）。版、見出し（`[ ]` で帯、`|` で改行）、箇条書き、右に並べる絵（1〜2 枚）を渡す。見た目は LP に合わせる（紙色の地に点、アイコンと版のバッジ、帯の見出し、黄色の四角の箇条書き、暗い板に載せた絵）。絵は、アプリの画面を切り出したものを渡す。見出しのフォント（Noto Sans JP の全部の字）は、初めの 1 回だけ GitHub から取って `target/announce/` に置く（LP に置いてあるものは、LP の見出しに出る字だけ）。0.11.0（統計タブ）と 0.12.0（買ったアイテム）の告知が、この形。アプリの「更新しました」にも出す版は、`--out web/public/announce/<版>.png` に出してコミットし、`CHANGELOG.md` のその版に画像として書いて、LP を出す（先に LP を出してから、アプリをリリースする）
- **LP の静的ファイルのキャッシュ**: 動画・画像・フォントは `web/src/assets/` に置いて `import ... from "...?url"` で読み、Vite が中身のハッシュを名前に付けた `/_astro/*` に出す。`web/public/_headers` で `/_astro/*` を 1 年の `immutable` にする（Workers の静的ファイルの既定は毎回確かめ直す）。中身を変えれば URL が変わるので、同じ名前のまま差し替えてよい。OG 画像も同じにする（Discord や X は URL ごとに画像を覚えていて消せないので、`/og.jpg` のままだと差し替えても前の画像が出続けた）。`public/` には URL を変えられないもの（favicon、`robots.txt`）だけを置く
- **LP のモードの書き方**: モードの欄は操作パネル（`AudioTab.svelte`）と同じ一覧（`frontend/src/lib/engines.ts` の `MODES`。並び、名前、特徴・値段・説明、おすすめ）を読み、LP では必要なものだけを足す。根拠を示せない比較（「業界標準」など）は書かない。見本はスタンダードの字幕で、略称の色・アイコンと正式名への翻訳はスタンダードと OpenAI のモードでしか付かない（9.6）ので、見本の下と節の文でどのモードの話かを書く（Chrome のモードで入れた人が食い違いを感じないように）。Chrome のモードは日本語の文にしか用語を付けない（9.6）ので、色とアイコンが付くのは日本語で正式な名前を話したときだけと書く
- **LP の文字の見た目の見本**: `web/src/components/LookDemo.svelte`。`Captions.svelte`・`RankBadge.svelte` に操作パネルと同じ型の値（`TextLook`・`FontStyle` から作る `SubtitleStyle`・`RankStyle`）を渡し、ボタンで見た目を切り替える。見本の値は `web/src/lib/looks.ts` に置き、操作パネルで選べるものだけにする（アプリで同じ見た目を作れる）。フォントはカタログ（`font-catalog.json`）の日本語のフォントとその太さで、字幕の日本語の行とランクに当て、英語の行は標準のまま（日本語だけのフォントを英語に当てない）。フォントはアプリと同じく `lang.css` の `--font` で当たる（LP も `global.css` で `lang.css` を読む）。背景は `hero.webp` の HUD のないところを拡大する。フォントは見本の字（台詞の `web/src/lib/lines.ts` の日本語と ASCII）だけを入れた woff2 を `web/src/assets/fonts/` に置く（Google Fonts の配信を使わず、訪問者の情報を Google に渡さない。ライセンスは woff2 の名前の表に残し、同じ場所の `OFL.txt` にも置く）。`mise run lp-fonts`（`web/scripts/fonts.ts`）がカタログのコミットのファイルを SHA-256 で確かめて作り、`mise run check` の `--check` が、見本のフォントと太さのファイルがあり、見本の字がすべて入っているかを確かめる。台詞や見本のフォントを変えたら作り直す。見本が画面に入って動き始めたら（`client:visible`）3 つのフォントを `FontFace` で読み始め、押したときは読み終えてから切り替える（別のフォントで一瞬出さない）
- **LP の見出しのフォント**: 本文は端末のフォントのまま（字幕の見本とふりがなの位置をアプリと揃える）で、大きい見出し（`.display`）だけ Noto Sans JP の Black（900）を読み込む。見出しは 900 で組むが、Windows の Yu Gothic UI は Bold までしかなく細く出るため。見出しの字だけを入れた woff2（約 45KB）を `web/scripts/fonts.ts` が作る。字はビルドした LP（`dist/*.html`）の `.display` の要素から拾うので、`mise run lp-fonts` は LP をビルドしてから作る。見出しを変えたら作り直す。字が足りないかは `fonts.ts --check` が確かめ、CI（`web.yml`）とデプロイ（`pnpm deploy`）はビルドしたあとに流す（`mise run check` はビルドしないので、dist がなければ見出しの字は確かめない）。最初に見える見出しのため、Layout で preload する。可変フォントの太さを固定すると名前は既定の面のまま（"Noto Sans JP Thin"）になるので、名前は前の方だけ見て、太さは `usWeightClass` で確かめる
- **D1 の表を変えたとき**: `server/src/schema.ts` を直して `pnpm db:generate`（drizzle-kit）で `server/migrations/` に SQL を足し、デプロイの前に `wrangler d1 migrations apply deadlock-jimaku --remote` を実行する（手元は `--local`）。`deploy` のスクリプトは表を変えない。古い Worker が読む表や列を消す・変えるときは、足す SQL と消す SQL を分け、間で Worker を出す（17.5 の「止めずに出すために」）
- **リポジトリの旧名**: `Chiji1108/deadlock-stream-overlays` は v0.1.3 の自動更新の参照先として GitHub のリダイレクトに頼っているので、同じ名前のリポジトリを作らない（作るとリダイレクトが消え、v0.1.3 が更新を受け取れなくなる）
- **デプロイ**: 手元から `pnpm --dir web run deploy` / `pnpm --dir server run deploy`（`run` を付ける。付けないと、pnpm 自身の `deploy` というコマンドになって失敗する。main に入っただけでは公開されない）（先に `wrangler login`）。カスタムドメインは各 `wrangler.jsonc` の `routes`（`custom_domain: true`）で付く
- サーバーは Hono（最初から Cloudflare Workers 向け）。ElysiaJS も考えたが、Workers 対応が実験的なので選ばない
- D1 は Drizzle ORM で読み書きする。表の形（`schema.ts`）から問い合わせの型と migration の SQL を作り、SQL と型がずれないようにする。migration を当てるのは wrangler のまま（Drizzle の migrator は使わない）。0001〜0003 は Drizzle を入れる前に手で書いたので、`migrations/meta/` にはその 3 つを並べた記録と、0003 を当てたあとの形（`0003_snapshot.json`）を置いた。0004 で表をすべて Drizzle の形（索引の名前も）に作り直したので、本番の表と `schema.ts` は同じになった。表を作り直す変更は、作られた SQL を手で直す: D1 は外部キーを常に確かめ、`PRAGMA foreign_keys=OFF` が効かず、表を消すと `ON DELETE CASCADE` で子の行も消えるため。新しい表を別の名前で作って写し、古い表を子から順に消してから名前を戻す（`0004_share_keys.sql`）。drizzle-kit が名前の変更かを対話で聞くときは、作り直す SQL を手で書き、スナップショットだけを drizzle-kit に作らせる

### 17.1 おすそ分け（0.8 で取り除いた）

自分の API キー（OpenAI か xAI）を持っている配信者が、キーをサーバーに預けて、知り合いに「試しに使ってみて」とコード（ギフトコード）を渡せる仕組みだった。コードを持つ人の通信は Worker が中継し、預かったキーで OpenAI と xAI に送っていた。0.6 で非推奨にし、0.8 でアプリとサーバーから取り除いた。

- **やめた理由**: キーなしで良い字幕を試してもらう役目は、ベータの無料の提供（17.2）が引き継いだ。残る使い道は「最高精度を知り合いに試してもらう」くらいで、本番で使っていたのは開発者 1 人だけだった（おすそ分けをしている人 1、ギフトコード 2）。置いておくと、サーバーが人の API キーを預かり続ける（漏れたときにいちばん困るもの）
- **サーバーから消したもの**: `/v1/share…`（キーを預ける、コードを作る・変える）、`/v1/openai/…` と `/v1/xai/stt`（預かったキーでの中継。Realtime の WebSocket も）、表の `issuers` と `issuer_keys`、`codes` の持ち主・メモ・期限の列。預かっていたキーと、おすそ分けのコード・その使用額は、migration `0007_remove_share.sql` で消した（ベータのコードと使用額は残す。D1 は外部キーを切れず、表を消すと連鎖でつながる行も消えるので、残す行を新しい表に写してから古い表を消す）
- **アプリから消したもの**: 「おすそ分け」のタブ、ギフトコードの欄、`/api/gift` と `/api/share…`。資格情報ストアに残ったギフトコードと管理用の合言葉は、起動のときに消す（`secrets::forget_share`。自分が作ったコードの控え `share-code:{id}` は、名前を並べて探せないので残る。害はない）
- **残した名前**: コードの状態を答える口 `GET /v1/gift`、断った理由のヘッダー `X-Gift-Refusal`、暗号化の鍵の設定 `SHARE_KEY` は、出ているアプリと本番の設定が使うので変えない。今はどれもベータのコードのもの（17.2）
- **0.7 までのアプリ**: おすそ分けのタブとギフトコードは、サーバーに断られて使えなくなる（`/v1/share…` は 404、ギフトコードは「ないコード」の 401）。「おすすめ」のモード（ベータのコード）と自分のキーは、そのまま動く

### 17.2 ベータ期間中の無料の提供（`server/src/beta.ts`、`Engines::BETA`）

使う人が数えられる人数のうちは、いちばん安い組み合わせを開発者の費用負担で無料にする（2026-11。v1.0 でサブスクにするまで）。鍵の登録なしで、Chrome だけのモードより良い字幕（確定の文字起こし、用語、翻訳）を試してもらうため。

- **組み合わせ（ベータのモード）:** 途中の字幕は Chrome、確定は Qwen-Audio-3.1-ASR-Flash、用語は Perplexity Decider、翻訳は Hy-MT2（0.9.7 だけ Chrome。9.6）、ふりがなは辞書の候補から Perplexity Decider が選ぶ（0.6.0-rc.8 から。6.4。費用は 180 文で $0.0009 で、合計はほぼ変わらない）。話し続けた 1 時間で約 $0.035 の概算（9.7 と 3.4 の実測から。毎日 3 時間で月に約 $3）
- **「おすすめ」への導線（0.6.0-rc.15）:** 既定は Chrome のままにする（音声の送り先が変わるので、選ぶのは本人）。そのぶん、気づけるようにする。Chrome のモードの人には、ホームのモードの欄に「『おすすめ』のモードにすると、字幕と翻訳がもっと正確になります」と出し、「おすすめにする」で同意のダイアログに進む（「閉じる」で次から出さない。`hybrid_hint_closed`。0.5 のときの「スタンダードにする」の提案と同じ項目）。「更新しました」のダイアログには出さない（0.9。読んで閉じたいだけの人が、モードを替えるボタンを押しやすかった。閉じるとホームが開いていて、そこに案内がある）。同意のダイアログは、どのタブからも出せるように操作パネルの根元に置く（`Control.svelte`）
- **0.15 から、コードの代わりに匿名サインイン（17.5）:** 下の「コード」から先に書いてある「コード」は、0.14 までのアプリの話。0.15 からのアプリは、同じ所（同意のダイアログの「有効にする」）で、コードをもらう代わりに匿名でサインインし、セッションのトークンを同じ `Authorization: Bearer` で送る。上限・版・止める印は、コードではなく人（`user`）の行に数える（`codes` はコードのハッシュと人の結びつきだけ、`code_usage` は `user_usage`、設定の `codeDailyUsd` は `userDailyUsd` になった）。数え方と値は同じ
- **コード:** ベータのコードが要る作り方（「おすすめ」のモードか、中継する会社の工程。自分のキーもコードもないとき）を選ぶと、変える前に同意のダイアログを出す（`BetaDialog.svelte`、`panel.betaOffer`。0.6.0-rc.11）。書くのは、ベータ期間中は無料なこと、1 日の上限があり予告なく止まること、音声と文字が開発者のサーバーを通って外に出ること。Chrome のモードは開発者のサーバーを使わないので、送り先が変わる前に聞く。「有効にする」を押すと、アプリが `POST /v1/beta/codes` でコードを 1 つもらい、資格情報ストアの `beta` に保存してから、選んだ作り方にする（`panel.acceptBeta` → `/api/rpc/joinBeta`）。もらえなければ、作り方は前のまま。使う人は何も入力しない。ダイアログには、配信の概要欄などに「Deadlock字幕 https://jimaku.deadlock.jp」と載せてもらうお願いと、コピーのボタンも置く（`CreditCopy.svelte`。「このアプリについて」にも置く）。開発者が料金を負担する代わりの広告のつもりだが、条件にはしない（載せたかは確かめられず、条件にすると頼んだ表示として広告の明示が要りうる）。コードは `K7M2-9QXT-4HNB` の形（Crockford Base32 の 12 文字、60 ビット。ランダムなので当てられない）で、Worker は SHA-256 のハッシュだけを `codes` に置く（`code_usage` にコード・月ごとの額）。字幕を始めるときは、使うコードを確かめる（`runtime::code_accepted` → `GET /v1/gift`。動いていない字幕を始めるときだけ。回線の失敗で確かめられなければ始めない）。動いている間に断られたら（`relay::refusal`。401 と、403 の `revoked`・`unsupported` は `BetaRefused`、403 の `limit` は `BetaLimit`。WebSocket のハンドシェイクでは本文を読みきれないので、理由は `X-Gift-Refusal` のヘッダーにも載せる）、下の「断られたら」のとおりに続ける
- **ここから下の中継は、0.10.0 までのアプリのためのもの:** 0.10.1 からのアプリは、中継（`/v1/qwen/…`、`/v1/openrouter/…`）を使わず、仕事の口（`/v2`。17.4）に頼む。Worker の `/v1` は、古い版を使う人がいなくなるまで残す。アプリの側の「コードを会社のキーの代わりに使う」決まり（`Access::code`、`ProviderInfo::relay`、「コードを自分のキーより先に使う」）は消した
- **途中の字幕の中継（0.6.0-rc.7、`server/src/qwenLive.ts`）:** `/v1/qwen/api-ws/v1/inference`（WebSocket）。アプリは自分のキーのときと同じ形で送るので、アプリの側は変えていない。Worker は開発者のキーで Qwen につなぎ、アプリが送る形（`run-task`、16kHz の PCM のバイナリ、`finish-task`）だけを通す。`run-task` は作り直して送る（モデルは Qwen-Audio-3.1-ASR-Flash-Streaming だけ。ほかのパラメータを足させない）。料金は、つなぐ前に音声 30 秒分の見積もり（1 秒あたり入力 11・出力 3 トークンの倍）を先に足し（上限に届いていたら 403 の `limit`）、音声を 30 秒分受けるごとに、Qwen が知らせる使用量で実際の額に直してから次の分を足す（足せなければ `limit` で切る。使用量が届く前は音声の長さで数える）。実時間より速く送られても、音声の長さで区切るので上限を越えるのは 1 回分まで。開発者のキーが断られたとき（つなぐときの 401 など、つないだあとの `task-failed`）は、キーを後回しにして、利用者には中身を渡さずに 502 か 1011 で切る（アプリは張り直す）。手元の Worker から本物の Qwen に通して、アプリの数えた額と Worker の記録が同じ $0.00028（約 50 秒の録音）になることを確かめた。Workers の WebSocket は音声を Blob で渡すのが既定なので、`binaryType` を `arraybuffer` にする
- **中継:** `/v1/qwen/…/generation`、`/v1/openrouter/systemone`、`/v1/openrouter/chat/completions`。開発者のキー（Worker の秘密の設定 `BETA_QWEN_KEY`、`BETA_OPENROUTER_KEY`）で送る。アプリが送る形と、いちばん安いモデルだけを通す。Qwen と OpenRouter のほかの口（ほかのモデル）は 403（`unsupported`）で、アプリは「このコードでは使えない」と止める。おすそ分けのコードでは Qwen と OpenRouter を中継しない（キーを預ける先は OpenAI と xAI のまま）
- **どのコードがどの会社を中継するか:** アプリは会社ごとに「コードで使えるか」だけを持ち（`ProviderInfo::relay`。Qwen と OpenRouter だけ）、そのコードが実際に中継するかは、字幕を始めるときに `GET /v1/gift` の `providers` で確かめる（開発者のキーがない会社と、閉じているときは入らない）
- **上限:** 1 つのコードは 1 日 $0.5（約 14 時間分）。ベータ全体で 1 日 $5（届いたら、その日はどのコードも中継しない。悪用されても、ここで止まる）。コードは同じ所（IP アドレスと日付のハッシュ。IPv6 は先頭の 64 ビットにまとめる。IP アドレスそのものは保存しない）に 1 日 3 つ、全体で 1 日 100 まで。値は `beta.ts` の定数。各社の管理画面でも、キーに月の上限を付けておく
- **ベータのコードを、自分のキーより先に使う（0.6.0-rc.16。`Keys::access`）:** Qwen と OpenRouter は、ベータのコードがあればコードで送り、なければ自分のキーで送る。rc.15 までは自分のキーが先で、キーを入れている人は「おすすめ」のモードでも黙って自分に請求されていた（「おすすめは無料」という案内と合わない）。コードで断られたら（1 日の上限など）、その会社すべてに自分のキーがある人は、同じ作り方のまま自分のキーで続ける（`Fallback::OwnKeys`。精度は落ちない。操作パネルに「自分の API キーで続けています。ここからの料金は、自分に請求されます」と出す）。キーがなければ、下のとおり Chrome の作り方で続ける。自分のキーだけがあってコードのない人には、同意のダイアログを出さず、自分のキーで使う（開発者のサーバーを通したくない人が、キーを入れて「おすすめ」の組み合わせを使える）。上の帯の「起動してからの料金」は、自分のキーで送る会社があるときだけ出す（`panel.pays`。core と同じ決まりで見る）
- **上限に届いても、字幕は止めない（0.6.0-rc.13。`Store::fall_back`）:** 配信者にとっては、精度が落ちるより字幕が止まるほうがずっと困る。ベータのコードで断られたら（1 日の上限、止められた、提供が終わった。字幕を始めるときも、途中でも）、エラーで止めずに、工程を Chrome のモードにして続ける。保存してある設定は変えず（`Store::saved`）、動かす側だけが替えたものを読む（`Store::settings`。操作パネルには `SettingsView::running` と `fallback` で伝え、「Chrome の作り方で続けています」と出す。配信の画面には何も出さない）。字幕を止めるか、作り方を選び直すと、次は選んだ作り方で始める（まだ断られるなら、また Chrome で続く）。途中の字幕を Chrome で作っていない組み合わせでは続けない（開いていない Chrome を開いて、選んでいない送り先に音声を送ることになるので、今までどおりエラーで止める）。上限は管理画面から変えられるので（17.3）、アプリの文には時間の数字を書かず、「上限に届いても、字幕は Chrome の作り方で続きます」と書く。実際に上限に当てて確かめてはいない（`store::tests` で、切り替えと戻し方を確かめた）
- **上限の確かめ方:** 誰でも叩けて、開発者の費用になるので、「見てから足す」ではなく「足してから見る」。外に送る前に、かかりそうな額（本文の長さから出す多めの見積もり）を、コードの今日の分と全体の今日の分（`beta_spend`。1 日 1 行）に、上限に届いていないことを条件にした 1 つの文で足す（`reserveBeta`）。応答のあとに実際の額に直す（`settleBeta`。額が分からない応答は見積もりのまま）。同時に送られても、越えるのは 1 回の見積もりまで。コードを出す数も、同じ理由で足してから見る。おすそ分けの中継（17.1）は、知り合いに渡したコードだけが使うので、今までどおり応答のあとに足す
- **アプリの版を伝える（0.9.7。`relay::app`、`server/src/db.ts` の `seen`）:** アプリは、コードを確かめるとき（字幕を始めるとき）と、コードをもらうときに、`User-Agent: deadlock-jimaku/0.9.7 (windows)` で版と OS を伝える。Worker は、コードごとに、アプリが最後に確かめに来た日とそのときの版を持つ（`codes.seen_day`、`app_version`。同じ日に同じ版なら書かない。0.9.6 までは版を伝えないので NULL。答えを返したあとに書き、書けなくても答えは返す）。管理画面に、確かめに来たコード（止めたものは除く）の版ごとの数と、その版が最後に来た日を出す。コードごとにも、版と最後に来た日を出す（17.3。2026-11-24 に、「この 14 日」の区切りをやめた。配信を見れば誰がいつ使ったかは分かるので、日付があれば、主な使い手がどの版かを突き合わせられる）。中継は、アプリが会社に送る形をそのまま受ける作りなので、古い版のための口を残し続けることになる。どの版がまだ使われているかが見えないと、いつやめられるかを決められない。数えるのはコードで、要求ではない（知りたいのは「古い版の人が何人残っているか」）。中継のほかの要求と、会社へ直接送る要求には付けない。OS は今は保存しない
- **古い版を断る答え（0.9.7 からアプリが読む）:** Worker が 403 の `outdated` を返すと、アプリは「この版では使えなくなりました。アプリを更新してください」と出し、字幕は Chrome の作り方で続ける（`TranscriptionError::BetaOutdated`、`CodeStatus::Outdated`。コードは持ったまま）。Worker の側には、まだ返す所を作っていない（古い口をやめるときに作る）。読む側だけを先に入れるのは、入れた版より前のアプリには伝えようがないため
- **要求の速さの上限:** コードごとに 1 分 600 回まで（`relayCode` が Workers の Rate Limiting で数える。`wrangler.jsonc` の `CODE_RATE`。キーはコードの id）。超えたら 429 `rate` を返す（403 のあとに見るので、止まる理由を隠さない。`GET /v1/gift` は数えない）。アプリの呼び出しは 1 発話につき最大 3 回（確定の文字起こし、用語、翻訳）で、既定の区切りでいちばん速い 1 秒 1 発話を続けても 1 分 180 回。1 回断られても、その発話の確定の文か翻訳が抜けるだけで字幕は止まらない。Rate Limiting は Cloudflare の場所ごとの近似の値で、多少超えて通ることがある（額の上限は上の「足してから見る」で守るので、ここは荒い歯止め）
- **外に送るもの:** 届いた本文をそのまま渡さず、アプリが送る項目だけで作り直す（Qwen のパラメータや、問いの中の余分な項目で、数えられない機能を使わせない）
- **外の不調:** 開発者のキーが使えない・残高がないなどは、中身を返さず 502 にする（401 をそのまま返すと、アプリは「コードが使えない」と出してしまう）。回数の上限（429）だけは、アプリが待って送り直せるように伝える
- **やめ方:** 秘密の設定のキーを消すと、コードは出なくなり（503）、中継は `unsupported` になる
- **確かめ方:** Worker のテスト（外への通信は差し替える）と、`BETA_TEST_API=http://127.0.0.1:8799/v1 cargo test -p overlays-core beta_requests -- --ignored`（手元の Worker に、アプリの部品が実際に送る要求を通す。偽のキーなので「外の不調」の 502 が返る。400 なら形が合っていない）
- 利用者の音声と文字を開発者のキーで送ることになるので、プライバシーポリシーと利用規約に書く（`web/src/pages/privacy.astro`、`terms.astro`）

### 17.3 管理画面（`admin/`、`server/src/admin.ts`、`access.ts`）

ベータを開発者の費用負担で続けるので、費用と使う人を見て、止められる所が要る（2026-11）。下の「コード」は、0.15 からは「利用者」（17.5。匿名サインインの人と、0.14 までのコードの人。画面の言葉も「利用者」にした。一覧も、止める・戻すも、版ごとの数も、人の行で同じにできる。止めた人は、セッションでも古いコードでも断られる）。API とは別の Worker（`deadlock-jimaku-admin`）にする。API は誰でも叩けるので、Worker ごと Access の後ろに置く管理画面とは、同じ Worker にできない（Cloudflare の管理画面の Workers & Pages → Worker → Access で「All traffic」を守る形にすると、その Worker のどのホストも守られる）。API の Worker に管理の口を持たないので、API の側の攻められる所も増えない。データベースは同じものを使う。

画面は SvelteKit（`admin/`。Cloudflare のアダプターで、そのまま Worker にして出す）。ページの `load` とフォームのアクションが、管理の処理（`server/src/admin.ts` の関数。データベースを受け取って読み書きする）をじかに呼ぶので、間に JSON の口（`/api`）はない。処理の返す型が、そのまま画面まで届く。処理のテストは `server/` の側にある（関数を呼んで確かめる）。

- **入口は Cloudflare Access:** ログインの仕組みは自分で書かない（そこが弱点になる）。Access が前に立ち、通した人の JWT を `Cf-Access-Jwt-Assertion` に付けてくる。Worker は、その JWT が Cloudflare の鍵の署名で、この管理画面あて（`ACCESS_AUD`）で、期限内かを確かめる（`access.ts`）。`TEAM_DOMAIN` と `POLICY_AUD`（Access を有効にしたときに Cloudflare が出す名前のまま）を入れるまで、管理の口は誰も通さない（503）
- **ページ:** 応答の CSP で、SvelteKit のスクリプトだけを動かし（`admin/vite.config.ts` の `csp`。応答ごとの nonce）、枠の中に入れさせず、残させない（`Cache-Control: no-store`。`hooks.server.ts`）。入れるかどうかの判定は `access.ts` の `admitted`
- **ほかのサイトからの書き換えを受けない:** Access のクッキーは、ほかのサイトからの要求にも付く。書き換える要求（フォーム）は、SvelteKit が `Origin` を見て、このページから来たものだけを受ける（ほかは 403）
- **見るもの:** 今日と今月の費用（上限との比）、日ごとの費用のグラフと、仕事とモデルごとの内訳（30 日・90 日・全部）、今日出したコードの数、今日使ったコードの数、アプリの版ごとのコードの数と最後に来た日（17.2）、コードごとの使用量と、版、最後に来た日（今日よく使った順に 100）
- **操作:** コードを止める・戻す、ベータを閉じる・開ける（`beta_settings` の `closed`。閉じると、コードを出さず、中継もしない）、開発者のキーを足す・止める・消す
- **開発者のキー（`beta_keys`）:** 会社ごとに複数置ける。暗号化は API の Worker に頼む（`worker.ts` の `Vault`。サービスバインディングの口で、外からは呼べない）。暗号化の鍵（`SHARE_KEY`）は API の Worker だけが持ち、復号する口は作らないので、管理画面の Worker はキーを読めない。暗号化して保存し、画面には終わりの 4 文字だけを出す。中継は、有効なキーを「最近断られていない順」に使い、断られたら（401・402・429。403 は本文が断られたときにも返るので入れない）次のキーに回して、断られたことを覚える。キーを読めないとき（暗号化の鍵を替えた、行が壊れた）も同じ（`betaRelayKeys`、`relayed`）。同じ条件のキーは毎回並べ替えて、負荷を分ける。重み付けや、会社をまたいだ振り分けはしない（要るようになってから）。Worker の秘密の設定のキー（`BETA_QWEN_KEY`、`BETA_OPENROUTER_KEY`）は、管理画面のキーがどれも断られたときの最後の頼みとして残す
- **上限の設定（`beta_settings` の `dailyUsd` と `userDailyUsd`（0.14 までのサーバーでは `codeDailyUsd`）。`betaLimits`）:** ベータ全体の 1 日の上限と、1 つのコードの 1 日の上限を、管理画面から変える（`setSettings`。正の数で $1000 まで。桁の打ち間違いをここで止める）。使う人が増えたら、Worker を出し直さずに上げられる。変えていなければ、既定の値（$5 と $0.5）。1 つのコードの上限は、出してあるコードの行にも書く（中継も `/gift` の答えも、コードの行の値で見ているので、見る所を増やさない）。全体の上限は、料金を先に足すとき（`reserveBeta`）に設定を読む
- **上限の値**（1 つのコードの 1 日、全体の 1 日、出すコードの数）は、まだ `beta.ts` の定数で、画面からは変えられない
- **手元で画面を見る:** `admin/.dev.vars` に `ADMIN_DEV_EMAIL=dev@localhost` と書いて、`pnpm --dir admin dev`。依存を入れた直後の最初の表示だけ 500 になることがある（開発サーバーが依存をまとめ直している間。読み直すと出る）。ホストが localhost のときだけ Access を通さない（本番のホストはそうならないので、設定を入れても効かない）。データベースは、API の Worker の手元のもの（`server/.wrangler/state`）を開く。「モデル」と「キー」のタブは、API の Worker も手元で動かしているとき（`pnpm --dir server dev`）だけ開ける（キーの暗号化の口を呼ぶ）。ビルドしたものを確かめるときは `pnpm --dir admin build` のあと `wrangler dev --local-upstream localhost:8787`（`--local-upstream` がないと、Worker から見たホストが `routes` の本番の名前になり、Access を通さない決まりが効かない）
- **Cloudflare の側の設定（1 度だけ）:** Workers & Pages → `deadlock-jimaku-admin` → Access で、この Worker を守り（All traffic）、入れる人を自分のメールアドレスにする。そこに出る `TEAM_DOMAIN` と `POLICY_AUD` を、この Worker の変数に入れる（`admin/wrangler.jsonc` は `keep_vars` なので、出し直しても消えない）。独自のホスト（`admin.jimaku.deadlock.jp`）を使うなら、Worker の Domains & Routes で足す
- **アドレス:** `https://admin.jimaku.deadlock.jp`（`admin/wrangler.jsonc` の独自のドメイン）と、`https://deadlock-jimaku-admin.chiji.workers.dev`。Access のアプリケーションには、両方のホスト名を入れる（同じアプリケーションに足す。別に作ると `POLICY_AUD` が合わず、Worker が 401 で断る）
- **出し方:** API の Worker を先に（`pnpm deploy`。`Vault` の口が要る）、次に管理画面（`pnpm --dir admin deploy`。ビルドしてから出す）

### 17.4 サーバーの口を、仕事ごとに作り直す（2026-11-21 に決めた設計。5 つの口を作り、アプリは `/v2` だけに頼む。`/v1` は古い版のために残っている）

17.2 の中継は、会社の形の要求をそのまま通す。モデルを決めているのはアプリで、Worker は「この 3 つの形だけ通す」と固定で持つ。困ること: モデルを替えるにはアプリのリリースと Worker の両方が要る（「おすすめ」の翻訳を Hy-MT2 と Chrome で行き来したときは、2 回リリースした）。工程ごとに止められない（止められるのは全体だけ）。鍵を会社ごとに選ぶので、ベータのコードがあると、自分のキーの Qwen-MT-Flash や Qwen3.8 Flash が中継に向いて断られる（`Keys::access`）。v1.0 でサブスクにすると、サーバーを通る道が主になるので、その前に作り直す。

- **口は「何をしてほしいか」にする（`/v2`）:** モデルと頼み方（指示文、要求の形）は Worker が持つ。仕事ごとに「どのモデルで、動かすか止めるか」を表に持ち、管理画面から替える（アプリのリリースは要らない）

  | 口 | アプリが渡すもの | Worker が返すもの |
  |---|---|---|
  | 状況を聞く | PC の印 | 使える仕事、残りの上限、要る版 |
  | 確定の文字起こし | 音声、言語、聞き取りの手がかりにする言葉 | 文 |
  | 選ばせる（用語・読み） | 文、前の文、候補つきの問い、種類 | 問いごとに選んだ候補 |
  | 翻訳 | 用語を `⟦英語名⟧` で囲んだ文、もとの言語、翻訳先（複数） | 翻訳先ごとの訳 |

- **用語の候補を出すのは、アプリのまま（`decide::candidates`）:** 辞書と候補の決まりはアプリの中にある。Worker は、渡された候補のどれかをモデルに聞くだけ
- **用語と読みは、同じ口:** どちらも「候補から選ぶ」仕事。種類を添えて、Worker が種類ごとにモデルを選べるようにする
- **翻訳は、翻訳先をまとめて 1 回で頼む:** 今はアプリが翻訳先ごとに 1 回送る。Worker が分けて送る
- **断り方は、どの口も同じ:** 上限、止めている、版が古い、取り消し、混んでいる。アプリは、断られた工程だけを切り替える（途中の字幕が Chrome なら、翻訳は Chrome の途中の訳が残る。`subtitles::settled`）
- **設定では「サーバー」が選択肢の 1 つになる:** 翻訳なら「サーバー / Qwen-MT-Flash / Chrome …」。鍵を会社ごとに選ぶ決まり（`ProviderInfo::relay`）はなくなり、鍵の取り違えが作りとして起きなくなる。「おすすめ」は、サーバーの仕事を並べた組み合わせになる
- **代わりに増えるもの:** 同じモデルを自分のキーでも選べるときは、頼み方がアプリ（Rust）と Worker（TypeScript）の 2 か所に要る。測定用の道具（`split_eval`）も、Worker の頼み方を測れるようにする
- **使う人の見分け方:** ベータの間は匿名のまま。今のコードを「この PC の印」として扱い、v1.0 でアカウントを作るときに、印をアカウントに結べる形にしておく（ログインは、支払いを受けるときに足す。今足しても、使う人に得がない）。印を取り直せば上限をやり直せる弱さは今と同じで、同じ所からの発行の数で抑える
- **「有効にする」の置き換え:** ボタンは「サーバーを使う」。何がどこに送られるかを短く出し、印をもらう処理は裏で済ませる
- **上限:** Worker の中ではドルで数え続ける。使う人には「今日はあと何時間くらい」と時間で見せる
- **移す順:** 翻訳 → 選ばせる → 確定の文字起こし → 途中の文字起こし。最初の翻訳で、「Worker がモデルを決める」「工程ごとに止める」「状況を聞く」の骨組みがそろう。途中の文字起こしは、今はアプリと Qwen のやりとりをそのまま通していて、仕事の形にするには Worker がやりとりを読み替えるので、最後
- **古い口（`/v1`）:** 管理画面の「アプリの版」（17.3）で使う人がいなくなったのを見てから消す。それまでは、古い版を断る答え（`outdated`）で更新を促せる
- **考えて採らなかったもの:** 中継の形のまま、通すモデルを固定から表に替え、アプリが最初にその表をもらう形。変更は小さく、頼み方もアプリの 1 か所のままだが、替えられるのは「アプリがもう頼み方を知っているモデル」だけで、新しいモデルにはやはりリリースが要る
- **まだ決めていないもの:** 支払いを何で受けるか、アカウントのログインの方法（v1.0）

最初の段（翻訳と「状況を聞く」）で作ったもの:

- **口:** `GET /v2/status`（今頼める仕事、今日の残りの割合。`/v1` の中継がある間は、中継する会社も答える。`/v1/gift` も同じ答えを返す）と `POST /v2/translate`（文、もとの言語、翻訳先 → 翻訳先ごとの訳。訳せなかった翻訳先は、答えに入れない）。コードは今の `/v1/beta/codes` でもらう
- **今のモデルを見せる口（0.10.0）:** `GET /v2/models` は、仕事ごとに、今のモデルの名前と画面に出す言い方を答える（`{"translate":{"id":"hy-mt2","label":"Hy-MT2（OpenRouter）"},…}`）。コードは要らない（どのモデルに送るかは、サーバーを使うと決める前の人にも見せる）。操作パネルは「モード」のタブに来るたびに、アプリの `/api/server/models` 経由で読む。「Deadlock字幕のサーバー」の選択肢には「今のモデルは …」と出し、同じモデルを自分のキーで使う選択肢（`engines.ts` の `SERVER_TASKS`）があれば、その正確さと速さを出す。モードの札の ◎○△ も同じ値から作る。サーバーの選択肢に数字を直に書かないのは、管理画面でモデルを替えると、アプリを更新するまで数字が嘘になるから。読めない間と、アプリの知らないモデルのときは、数字を出さない（知らないモデルは名前だけ出す）
- **断り方（`server/src/v2.ts` の `refuse`）:** `unknown`（401）、`revoked`・`limit`・`outdated`・`stopped`（403）、`busy`（429）。アプリは、`stopped` ではその工程だけを作らずに続け、`busy` やほかの失敗ではその 1 回を諦める。ほかは、どの仕事も同じに断られるので、今までどおり字幕全体をサーバーを使わない作り方に替える（`Store::fall_back`）
- **仕事の表（`tasks`）と頼み方（`server/src/tasks.ts`）:** 仕事ごとに、モデルの名前と、動かすか止めるか。行がなければ初めのモデルで動かす。翻訳で選べるのは Hy-MT2（初め）、Qwen-MT-Flash、Qwen3.8 Flash。頼み方は `mt.rs` と同じ文。回数の上限（429）の送り直しは、Worker の中でする（0.7 秒、1.5 秒。アプリは 9 秒まで待つ）
- **管理画面:** 「仕事」の節で、モデルを選び、止める・動かす
- **アプリ:** 翻訳の選択肢に「Deadlock字幕のサーバー」（`TranslationEngine::Server`）。会社のキーとは別の道（`access::Server`、`Keys::server`）で、要るのはベータのコードだけ。「おすすめ」と「クラウド」の翻訳はこれにし、0.9.9 までに Hy-MT2 のまま保存した人は読むときに移す（設定の `format` を 3 に）。コードが断られて自分のキーで続けるとき（`Store::fall_back`）は、サーバーに頼んでいた翻訳だけを Hy-MT2（OpenRouter のキー）にする（`Engines::with_own_keys`）。自分のキーで同じ組み合わせを使っていてコードのない人も、同じ道で続ける（黙って訳なしにしない）
- **この段では作っていないもの:** 「要る版」で古い版を断ること（アプリは `outdated` をもう読めるので、Worker に足すだけでよい。断る相手ができてから足す）、残りを時間で見せること、「サーバーを使う」への言い換え、測定用の道具（`split_eval`）で Worker の頼み方を測ること。サーバーが訳した分の額は、アプリの「料金」には数えない（払うのは開発者）

残りの仕事の口（サーバーの側）:

- **`POST /v2/decide`（選ばせる）:** 文と前の文（`state`）、問い（名前、指示、選べる値とその説明）→ 問いごとに選んだ値（`choices`）。答えのない問いは返さない。初めのモデルは Perplexity Decider。種類（用語か読みか）は、モデルを分ける必要ができてから足す（足しても、古いアプリは困らない）
- **`POST /v2/transcribe`（確定の文字起こし）:** WAV（16kHz・16bit、base64）、話す言語、出てきそうな言葉 → 文（`text`）。言葉を 400 文字までつなげて前の発話として渡す決まり（Qwen のもの）は、Worker が持つ
- **翻訳に Gemma 4 26B を足した（2026-11-24）:** 同じ日の測定で、アプリの拾い方で 189 回中 187（英語 187 / ロシア語 187）、0.73 秒、Qwen3.8 Flash の半額ほどだった。OpenRouter の `google/gemma-4-26b-a4b-it` に、ほかの汎用の LLM と同じ指示文で送る。推論は止め（`reasoning.enabled: false`）、送った文を学習や保存に使わない会社だけに回す（`provider.data_collection: "deny"`）。どの会社に回るかは OpenRouter が決める（試したときは NextBit、Darkbloom、Parasail、DeepInfra。0.6〜1.2 秒）。既定は変えていない
- **翻訳を OpenAI に直接頼めるようにした（2026-11-24）:** 会社に `openai` を足し（キーは管理画面から。予備のキーはない）、翻訳のモデルに「GPT-6 Luna」を足した。指示文と推論なしの指定は、アプリが自分のキーで頼むとき（`mt.rs`）と同じ。料金は答えに入っていないので、トークンの数と単価（100 万あたり入力 $0.10、出力 $0.50）から数える。`/v2/status` の `providers` に入れるのは、`/v1` にある 2 社（Qwen と OpenRouter）だけにした（古い版のアプリは、知らない会社の名前があると答えを読めない）。既定は変えていない（管理画面で選ぶ）。同じ日に測り直した（63 文を 3 回ずつ、OpenAI に直接。189 回中、2 言語とも用語が崩れなかった回数・英語 / ロシア語・応答の中央値と遅いとき・訳が抜けた回数）: 翻訳だけの形で GPT-6 Luna は 184（184 / 186）・1.69 秒（2.62 秒）・3。アプリと同じ部品（Perplexity Decider で用語を決めてから訳す）で、GPT-6 Luna は 178（183 / 181）・1.70 秒（2.52 秒）・3、Qwen3.8 Flash は 168（184 / 171）・1.26 秒（1.68 秒）・2。Luna は 0.4 秒ほど遅いが、ロシア語で名前を訳さない
- **この版より前は断る（2026-11-24。`beta_settings` の `minVersion`）:** 管理画面の「アプリの版」で版を決めると、それより古いアプリ（版を伝えない 0.9.6 までも）には、字幕を始めるときの確かめ（`/v1/gift` と `/v2/status`）で `outdated` と答える。アプリは 0.9.7 から、この答えで「アプリを更新してください」と出して、サーバーを使わない作り方で字幕を続ける（`relay::CodeStatus::Outdated`）。動いている字幕は止めない（断るのは確かめだけで、中継や仕事の要求は見ない。0.9.9 までは、中継の要求に版が付かない）。版の順は SemVer（rc は同じ番号の正式版より古い）。空にすると断らない。画面は、今断っている版に印を付ける。0.9.6 以前は更新が要ることを伝えられないので、使う人がいなくなってから使う
- **費用の内訳を、仕事とモデルごとに数える（2026-11-24。`task_spend`、`beta.ts` の `settleBeta`）:** それまでは、コードごと・日ごとの合計しか残さず、翻訳・文字起こし・判定のどれにいくらかかっているかは、測定の単価からの見積もりでしか分からなかった。額を実際の値に直すとき（`settleBeta`。答えを返したあとに書く）に、同じまとまりの中で、その日（UTC）・仕事・モデルの行に額と回数を足す（書き込みが 1 つ増えるだけ）。コードとは結びつけない（使う人ごとの内訳は持たない）。回数は料金のかかった要求の数で、外に断られた要求は数えない。翻訳は翻訳先がいくつでも 1 回。`/v1`（0.9.9 まで）の 3 つの口は、モデルが決まっているので、`/v2` での同じモデルの名前（`hy-mt2`、`pplx-decider`、`qwen-audio`）の行に足す。途中の文字起こし（`/v1` だけ）は `live` という仕事として、30 秒ごとの見積もりを 1 回と数える。管理画面は、この 30 日の額・割合・回数・1 回あたりの額を、額の大きい順に出す（`spending`）。この日より前の分は記録がない
- **画面をタブに分けた（2026-11-24。`adminPage.ts`）:** 1 枚に全部を並べていたので、毎日見るもの（費用）と、たまに触るもの（キー、古い版）が同じ重さで並んでいた。5 つのタブにする: 概要（今日と今月の費用、内訳、上限）、モデル（仕事ごとのカード。今のモデルの額と 1 回あたりも出す）、キー、利用者（コード）、アプリの版（来ている版と頼む口、古い口 `/v1` の決まっているモデルと使っているコードの数、古い版を断る設定）。古い口にかかわるものは「アプリの版」に集めた。開いているタブはアドレスの `#` に残す。ベータの開け閉めは、どのタブでも上に出し、押すと確かめる。作りは前と同じ（1 枚の HTML、ビルドなし、スクリプトはハッシュを CSP に書いた 1 つだけ）
- **SvelteKit に作り直し、日ごとの費用のグラフを足した（2026-12-09。`admin/`）:** それまでは、1 枚の HTML を文字列で持ち、`/api` の JSON を文字列につないで描いていた（ビルドなし）。タブが 6 つに増えて、文字列つなぎが読みにくく、スクリプトが文字列なので型が届かず、エスケープも手作業だった。SvelteKit 3 にして、`/api` の層をなくした（上の「画面は SvelteKit」）。部品と配色は、アプリの画面と同じ（shadcn-svelte）。明るいか暗いかは端末の設定に合わせる。タブはページに分けた（`/`、`/models`、`/keys`、`/users`、`/words`、`/versions`）。ベータの開け閉めは「概要」に移した（どのタブにも出すと、フォームの送り先がページをまたぐ）。データの読み書きは、まだ実験中のリモート関数ではなく、`load` とフォームのアクションで書いた。費用は、日ごとに仕事で積んだ棒グラフにした（LayerChart。`task_spend` は初めから日ごとに持っていて、画面が合計しか出していなかった）。期間は 30 日・90 日・全部で、92 日より長いと月ごとの棒にする。上限の線は引かない（今の費用は上限の数十分の 1 で、線を入れると棒が見えなくなる）。色は、色の見え方が違う人にも隣どうしが見分けられる並びを、明るい地と暗い地でそれぞれ確かめた。`task_spend` より前の日は、内訳がないのでグラフに出ない
- **読みを選ぶ仕事を、用語を選ぶ仕事から分けた（2026-11-24。`/v2/read`、仕事 `read`。アプリは 0.10.1 から）:** それまでは、用語の判定もふりがなも `/v2/decide` に頼み、問いの形が同じなので、サーバーからは見分けがつかず、モデルは 1 つしか選べなかった。合うモデルは違う: Perplexity Decider V1.3 は、用語では V1.2 と並ぶかわずかに上（180 対 177）だが、ふりがなでは辞書の正しい読みを壊す回数が 3 から 11 に増える（9.3）。口を 2 つにして（問いと答えの形は同じ。`v2.ts` の `choose`）、仕事ごとにモデルを選び、止め、費用を数える。選べるモデルは同じ一覧で、Perplexity に直接頼む V1.3（`pplx-decider-1.3-direct`）を足した。0.10.0 のアプリは読みも `/v2/decide` に頼み続けるので、その人たちには「用語を選ぶ」のモデルが読みにも使われる。`read` の初めのモデルは OpenRouter 経由の V1.2 なので、デプロイのあと、管理画面で今の用語のモデルに合わせる。アプリの「Deadlock字幕のサーバー」のふりがなの表示と、LP の測定結果の印は、`/v2/models` の `read` を見る
- **キーのない会社のモデルには替えられない（2026-11-24）:** 管理画面の「仕事」は、動かしているキー（か予備のキー）がない会社のモデルを選べないようにし、API も断る（409 `noKey`）。替えてからキーを止めたときは、「キーがないので頼めない」と出す。キーを足す前に Perplexity 直接のモデルへ替えられてしまい、用語とふりがなの判定が丸ごと断られたことがあった（アプリは辞書だけで続けるので、気づきにくい）
- **途中の文字起こしの口（`GET /v2/live`）は外した（2026-11-24）:** rc.3 だけがアプリから頼んだ口で、rc.4 からは誰も頼まない。途中の字幕は工程の中でいちばん高く、コードを持っていれば直接頼めてしまうので、無料の間は受け付けない。管理画面の「仕事」からも消えた。サブスクで要るようになったら、作り直す（Qwen の形を口の形に直す所は、git の履歴にある）。`/v1` の中継（`qwenLive.ts`）は、0.9.9 までの「クラウド」のために残す
- **断り方:** 理由を `X-Refusal` ヘッダーにも載せる（WebSocket は、断られたときの本文を読みきれない）。外の不調は `upstream`（502）で、中身は返さない

残りの仕事を頼む、アプリの側（翻訳の段は 1 つ飛ばしてまとめて移した。少しずつ移す理由がなく、全部移さないと `/v1` を消せない）:

- **選択肢:** 途中の字幕のほかの 4 つの工程に「Deadlock字幕のサーバー」がある（`FinalSource::Server`、`TermsEngine::Server`、`TranslationEngine::Server`、`RubySource::Server`）。「おすすめ」は途中の字幕が Chrome で、ほかの 4 つがサーバー。
- **無料でサーバーに頼めるのは、「おすすめ」の中身だけ（2026-11-22。0.10.0-rc.4）:** 途中の字幕には「サーバー」の選択肢を置かない。「クラウド」は、途中の字幕を Qwen の自分のキーで作り（「最高精度」が OpenAI のキーを要るのと同じ）、ほかの 4 つはサーバーに頼む。0.7.0 から rc.3 までは、「クラウド」の途中の字幕もベータのコードで無料だった（途中の字幕は、工程の中でいちばん高い。Qwen で 1 時間 約 7 円、確定は約 2 円）。Worker の `/v2/live` の口は、あとで外した（下の項目）。0.9.9 までのアプリの「クラウド」は、古い中継（`/v1`）で今までどおり動く（止めるのは、アプリを更新したとき）。rc.3 が「サーバー」で保存した途中の字幕は、Qwen-Audio-Streaming に読み替える（`settings::from_server_live`）。サーバーに送る言葉（用語のヒント）は、サーバーが受け付ける 200 個・1 つ 100 文字までに絞る（辞書からは 500 個まで出る。絞らないと、要求ごと断られる）。同じモデルを名指しした選択肢（Qwen-Audio など）は、自分のキーで使うものになった
- **頼み方:** 確定の文字起こしは `stt/server.rs`、用語と読みは `decide::ask_server`（問いは OpenAI の Decisions API と同じ配列の形のまま送る）、翻訳は `mt::Translator::ask_server`。Qwen の途中の文字起こしで、時刻の付いた文を発話に割り当てる所は `stt/timed.rs` に分けてある（Qwen の形は `qwen.rs` が `Sentence` にする）
- **断られ方:** コードが使えない・今日の上限・古い版は、どの工程でも字幕全体を切り替える（`relay::code_refusal` → `Store::fall_back`）。混んでいる・外の不調は、その 1 回を諦める（確定の文字起こしなら、その発話の確定の文が抜ける。用語は辞書の一致のまま。読みは辞書のまま）。その仕事だけを止めているとき（`stopped`。ベータを閉じたときも同じ答え）は、工程で分ける: 翻訳・用語・読みは、その工程がないまま続ける。確定の文字起こしは、ないと字幕そのものが出ないので、コードが断られたときと同じに、サーバーを使わない作り方に替える（`stt/server.rs` の `refused`。字幕を始めるときの `/v2/status` は、止めている仕事があっても通る）
- **断られたあと、自分のキーで続ける（`Engines::with_own_keys`）:** サーバーに頼んでいた工程を、サーバーの初めのモデルと同じもの（Qwen-Audio、Perplexity Decider、Hy-MT2）に替える。Qwen と OpenRouter の自分のキーが両方あるときだけ。なければ Chrome の作り方
- **保存した設定の移し方（`settings::from_relay`。設定の `format` を 4 に）:** 0.10.0 までに中継されていた選択肢のうち、途中の字幕のほか（確定の Qwen-Audio、用語の Perplexity Decider、翻訳の Hy-MT2、ふりがなの Perplexity Decider）を、**ベータのコードを持っている人だけ**「サーバー」に移す（今までも、コードがあればコードで動いていた）。コードのない人は自分のキーで使っているので変えない。選んでいる組み合わせも、覚えているカスタムの組み合わせも移す。資格情報ストアは、移すものがあるときだけ読む。読み替えた結果は、次に設定を保存するまでファイルに書かない（それまでは、起動のたびにコードの有無で決め直す。読み替えたあとに資格情報ストアを読めない起動があって、そのときに設定を保存すると、名指しのモデルのまま `format` が 4 になり、モードを選び直すまで「キーが要ります」と出る。まれなので、そのままにしている）。0.10.0 の rc が足した「Hy-MT2 のままのおすすめを移す」読み替えは、これに含まれるので消した
- **料金の表示:** サーバーに頼んだ分は、アプリの「料金」に数えない（払うのは開発者）。「料金」のタブに、そう書く（`panel.viaServer`）
- **確かめたこと（2026-11-22）:** 手元の Worker（`wrangler dev`。開発者のキーは本物）に、アプリの部品から頼んだ。確定の文字起こし（21.8 秒の録音が文になった）、用語（`hero:13` を選んだ）、翻訳、読み（難しい 3 文が正しく読めた）、途中の文字起こし（録音を 2 つの発話として実時間で流し、文字がそれぞれの発話に届いた。rc.4 でアプリから頼むのをやめたので、今のアプリにこの道はない）。`relay::tests::beta_requests_pass_the_worker`、`furigana_chooses`、`qwen_streaming`（どれも `--ignored`。`BETA_TEST_API` と `BETA_TEST_CODE` を渡す）。本番の Worker と、アプリ全体（設定の読み替え、断られたときの切り替え）では確かめていない

### 17.5 アカウント（`server/src/auth.ts`。0.15。2026-12-10 に決めた設計）

v1.0 のサブスクは、アカウント制にする。その土台として、0.15 で、使う人を見分ける仕組みを「ベータのコード」から Better Auth のアカウントに替える。払うまでは匿名で、アプリが自動でサインインする（画面の文と流れは 0.14 と同じ。使う人は何も入力しない）。あとから Twitch と Google の連携を足す。メールとパスワードは作らない。

- **アカウント制にする理由:** コードは「この PC の印」でしかない。払った人が PC を替えても、2 台で使っても、同じ人だと分かる必要がある（支払いは人に付く）。設定・辞書・統計を PC の間で同期するのにも（予定。アカウントごとの Durable Object）、誰の分かを決める所が要る。コードに「あとから人を結びつける」形を自前で作ると、サインイン・連携・セッションの期限と取り消しを、ぜんぶ自分で書くことになる（そこが弱点になる。17.3 で管理画面の入口を Access に任せたのと同じ考え）
- **匿名から始める理由:** 無料で試す人に、アカウントを作らせない（今の「有効にする」を押すだけ、を変えない）。匿名でも人の行（`user`）ができるので、あとで Twitch や Google を結びつけたときに、それまでの分がそのまま同じ人のものになる（Better Auth の anonymous プラグインの `onLinkAccount`。連携を足すときに使う）。メールアドレスを集めないので、持つ個人の情報も増えない
- **メールとパスワードを作らない理由:** 配信者は Twitch か Google のアカウントを持っている。パスワードを預かると、漏れたときの害と、忘れた人への案内（メールを送る仕組み）が増える
- **形:** Hono の Worker に Better Auth を載せる（Drizzle のアダプターで D1。表は `user`・`session`・`account`・`verification`。マイグレーションは、ほかの表と同じ drizzle-kit）。プラグインは anonymous と bearer だけ。認証の口は `/auth/*` で、版（`/v1`、`/v2`）の外に置く（サインインの形は Better Auth が決めるので、仕事の口の版とは別に変わる）。アプリは Web ページではないので、クッキーの代わりに、サインインの答えのヘッダー `set-auth-token`（署名の付いたセッションのトークン）を資格情報ストアに置き、`Authorization: Bearer` で送る。署名のないトークンは受けない（`requireSignature`）。使わない口は閉じる（メールとパスワードは既定で無効。名前と画像を書き換える `/update-user` は、匿名の人が好きな文字を保存できる口になるので閉じた）
- **認証は 1 か所（`bearerUser`）:** `/v1` の中継も `/v2` の仕事の口も、`Authorization: Bearer` の中身から「誰か」を出す所は 1 つ。`.` を含めばセッションのトークン（Better Auth の `getSession`）、含まなければ 0.14 までのコード（`user_codes` のハッシュから人を引く）。どちらも同じ形の人（`User`）になり、そこから先（止めた印、上限、要求の速さ、額を足す）は区別しない
- **費用の上限は、人の行に数える:** 0.14 までは `codes` の行に、今日使った額・上限・止めた印・版を持っていた。これを `user` の行に移した（Better Auth の表に列を足す。`additionalFields`。外からは書けない）。月ごとの額は `user_usage`。コードにも 1 つずつ匿名の人がいるので（マイグレーションが、出してあるコードごとに人を作る。id はコードの id のまま）、数える所は 1 つで、コードとセッションで枝分かれしない。コードと人の結びつきは `user_codes`（コードのハッシュと人の id だけ）新しい人の 1 日の上限は、今の設定の額（Better Auth が人を作るときのフックで入れる）
- **コードからの引き継ぎ（`POST /auth/sign-in/code`）:** 0.15 のアプリは、資格情報ストアにあるのが 0.14 までのコードなら、それを `Authorization: Bearer` で示して、コードの人としてサインインする（小さなプラグイン。Better Auth の中でセッションを作るので、トークンの形は匿名サインインと同じ）。同じ人なので、今日使った額も、止めた印も、版も、付け替えずにそのまま続く（「使用量を移す」処理がない。別の人を作って移す形だと、移す途中で失敗したときの直し方と、2 回引き継がれたときの数え方が要る）。新しい人は増えないので、受ける数には数えない（引き継ぐたびにセッションの行は増えるので、仕事の口と同じ、人ごとの 1 分あたりの回数で限る）。コードは消さない: 答えが届かなくてもやり直せて、0.14 に戻してもそのまま使える（コードは 60 ビットのでたらめな値で、資格情報ストアから出ない。`/v1` をやめるときに、表ごと消す）。サーバーがそのコードを知らなければ（401）、アプリは新しい人として匿名でサインインする。つながらないときは、新しい人を作らない（コードは、まだ使えるかもしれない）
- **アプリの側（`relay::sign_in`、`runtime::session`）:** 資格情報ストアの置き場所は、0.14 までのコードと同じ `beta`（変えると、持っているものを引き継げない。中身をコードからトークンに置き替える。1 つの場所なので、「新しいほうを保存して古いほうを消す」の途中で止まることがない）。操作パネルの「有効にする」（`joinBeta`）と、字幕を始めるときの確かめ（`code_accepted`）が、同じ `session` を通る: 使えるセッションがあればそれ、なければ（まだない、切れた = `/v2/status` が 401、0.14 までのコードのまま）サインインして保存し、字幕の処理を作り直す。だから、0.15 に上げた人は、何も押さなくても、次に字幕を始めるときに引き継がれる。切れたセッションも、裏でサインインし直す（新しい人になる。匿名の人には、戻る手がかりがない）。動いている途中に 401 が返ったら、今までどおり、サーバーを使わない作り方で続ける（`Store::fall_back`）。次に始めるときに、サインインし直す
- **セッションの期限は 1 年（`session.expiresIn`）:** Better Auth の既定は 7 日。匿名の人は、切れると同じ人としては戻れない（サインインし直す手がかりがない。新しい人になり、払っていれば払った印を失う）。年に数回しか配信しない人でも切れない長さにする。期限は、使うたびに延びる（`updateAge` の既定で、1 日に 1 度。`/v2` の口でセッションを確かめるとき（`getSession`）にも延びることを、テストで確かめた: 残り 265 日のセッションで翻訳を頼むと、365 日に戻る）。長い期限の代わりに、トークンは OS の資格情報ストアにだけ置き、止めたい人は管理画面から止められる（人の行の `revoked`。セッションが生きていても、仕事は断る）
- **新しい人を受ける数（`beta.ts` の `admit`）:** 匿名サインインは誰でも頼めて、人が増えるたびに 1 日の上限が 1 人分増える。コードを出すのと同じ数え方で限る: 同じ所（IP アドレスと日付のハッシュ）から 1 日 3 人、全体で 1 日 100 人。コード（`/v1/beta/codes`。0.14 までのアプリのために残す）と匿名サインインを、合わせて数える。断る形も同じ（429 の `tooMany`・`full`、503 の `closed`）なので、アプリの読み方は変わらない。確かめるのは Better Auth の中のフック（`hooks.before`。Better Auth が口を決めたあとなので、パスの書き方で抜けられない）。Better Auth の回数の制限は使わない: 既定の置き場所はメモリで、Workers では要求ごとに別の所で動くので数えられない
- **IP アドレスは保存しない:** Better Auth は、セッションに IP アドレスを入れる（`session.ip_address`）。入れない設定にした（`advanced.ipAddress.disableIpTracking`。列は空の文字になる。テストで確かめた）。同じ所かを数えるのは、今までどおりハッシュだけ。`session.user_agent` には、アプリの版と OS（`deadlock-jimaku/0.15.0 (windows)`）が入る（人の行の `app_version` と同じ中身）
- **管理画面:** 「利用者」のタブは、コードの一覧から人の一覧になった（17.3）。止める・戻すは人の行で、セッションでもコードでも効く
- **採らなかったもの:**
  - **コード制のまま伸ばす**（コードに支払いや連携を結びつける）: サインイン・連携・セッションの取り消しを自前で書くことになる。コードは漏れたら替えられない（期限も、取り消して出し直す道もない）。PC ごとに別のコードなので、「同じ人の 2 台」を表せない
  - **Rust の移植版（Alibi、RustAuth）を使う**: サーバーは TypeScript の Worker（Hono、Drizzle、D1）で、Rust の移植版を載せるには、サーバーを Rust で書き直すことになる。移植版は本家のあとを追うものなので、これから使う匿名からの結びつけや Twitch・Google の連携が同じに動くかを、1 つずつ確かめる手間も増える（中身は調べていない。サーバーの言語が合わない時点で採らなかった）。認証は、広く使われているものに任せたい所なので、Better Auth そのものを使う。アプリ（Rust）の側に要るのは、サインインの口を 1 回叩いてヘッダーを 1 つ読むことだけで、ライブラリは要らない
  - **セッションを署名だけで確かめる（JWT、クッキーのキャッシュ）**: D1 を読まずに済むが、止めた人がすぐには止まらない。仕事の口は、どのみち額を足すのに D1 に書くので、読むのを 1 回減らす得が小さい
  - **引き継ぎで、新しい人を作って使用量を移す**: 上の「コードからの引き継ぎ」のとおり、同じ人のままにするほうが、移す処理がなくて済む
- **本番に出すときの手順（この順に。0.15 のアプリを出す前に済ませる）:**
  1. `wrangler secret put BETTER_AUTH_SECRET`（`server/` で。値は `openssl rand -base64 32`。替えると、出してあるトークンがすべて使えなくなり、アプリは新しい人としてサインインし直す。控えておく）
  2. `wrangler d1 migrations apply deadlock-jimaku --remote`（`0013_users.sql`。新しい表を足して写すだけで、古い表は変えない。念のため、先に `wrangler d1 export deadlock-jimaku --remote --output backup.sql` で控える）
  3. `pnpm --dir server deploy`
  4. `pnpm --dir admin deploy`（管理画面。3 までは古い管理画面が古い表を読んで動く。2 から 4 の間は、管理画面で 1 人の上限の設定を変えない: 古い管理画面が書く `codeDailyUsd` は、新しい Worker が読む `userDailyUsd` に写らない）
  5. 確かめる: `curl -X POST https://api.jimaku.deadlock.jp/auth/sign-in/anonymous -i` に `set-auth-token` が付くこと（1 人分、受けた数に数える）。0.14 のアプリが、そのまま字幕を始められること。管理画面の人の数が、前のコードの数と同じこと
  6. 5 を確かめてから、もう一度 `wrangler d1 migrations apply deadlock-jimaku --remote`（`0014_drop_codes.sql`。古い表の `codes`・`code_usage` と、写すトリガーを消す）。これを当てると、3 を前の版に戻す道はなくなる
- **止めずに出すために、足すのと消すのを分けた:** 表を作り直す SQL を 1 回で当てると、当ててから新しい Worker を出すまで、古い Worker が表を読めずに 500 を返す（配信中の人の訳が抜ける）。そこで、`0013` は足すだけにした: 新しい表（`user`・`user_usage`・`user_codes`）を作って古い表から写し、古い表（`codes`・`code_usage`）はそのまま残す。当ててから新しい Worker に替わるまでは、古い Worker が古い表に書き続けるので、その分を SQLite のトリガーで新しい表に写す（コードを出したら人と結びつきを作る。止めた印・上限・版は、古い行で変わったものだけを写し、額は増えた分を足す（人の行のほうが新しい日なら、古い日の分は足さない）。替わる数秒のあいだや前の版に戻したときに、新旧の Worker や管理画面が同じ人に書いても、どちらの分も残る）。新しい表の名前が `codes` でなく `user_codes` なのは、古い `codes` と並べて置くため。`wrangler d1 migrations apply` は、まだ当てていない SQL を全部当てるので、消すほうの SQL（`0014`。`drizzle-kit generate --custom` で作る、表の形を変えない SQL）は、新しい Worker を出してから main に入れた。書き直す前の `0013` を当てた手元の D1 は、`server/.wrangler/state` を消して当て直す（wrangler は名前で当てたかどうかを見るので、中身を変えても当て直さない）。次に表の形を変えるときも、同じ型（足す → Worker を出す → 消す）にする
- **確かめたこと（2026-12-10）:** Worker のテスト（匿名サインイン → `/v2/status` と翻訳、受ける数の上限、切れたセッションと署名の違うトークンを断る、期限が延びる、IP アドレスを残さない、古いコードがそのまま通る、コードからの引き継ぎで使った額が続く）。マイグレーションは、古い表に行を入れた手元の D1 に当てて、人・コード・月ごとの額・設定が写ることを見た。足すのと消すのを分けたあとも、`wrangler d1 migrations apply --local` で同じ D1 に当て、そのあと古い Worker と同じ SQL（コードを出す、額を足す、月ごとの額を足す）を流して、新しい表に写ることを見た（トリガーを本番の D1 に当てるのは、まだ試していない）。手元の Worker（`wrangler dev`。開発者のキーは偽物）に、アプリの部品（`relay::tests::beta_requests_pass_the_worker`）から、匿名サインイン → 状態の確かめ → 文字起こし・用語・翻訳の口（偽のキーなので「外の不調」の 502。形とセッションは通っている）と、古いコードからの引き継ぎを通した。確かめていないこと: 本番の Worker と D1、本物の開発者のキーでの答え、アプリ全体（操作パネルの「有効にする」から資格情報ストアに保存するまで。手元の資格情報ストアにある開発用のものを書き換えてしまうので、通していない） 本番には 2026-12-10 に 1 から 5 までを行った: コード 17 件が人 17 人と月ごとの額 23 行に写り、額の合計も同じ。匿名サインインに `set-auth-token` が返り、そのトークンで `/v2/status` が通る。出したあとも、0.14 のアプリの額が新しい表に足されていた（管理画面の中は、サインインが要るので見ていない）

## 18. 買ったアイテムの表示（計画。0.11.0 を出したあとに実装する）

ゲームの画面を読んで、アイテムを買った瞬間に、買ったアイテムを配信に小さく出す。自分のヒーローでそのアイテムが買われる割合も添える。読めることは評価で確かめてある（15 章「画面からの読み取り」。配置の数値と結果はそちら）。この章は、アプリに入れるときの作りと順番。

### 18.1 決めたこと

- **アイテム説明（12.5）とは別のオーバーレイにする。** きっかけが違う（話した言葉ではなく、ゲームの画面）。字幕を止めていても動く。見せるものも違う（説明ではなく、買ったことと、買われる割合）。ランクと同じ立ち位置
- **設定は新しいタブ**（「オーバーレイ」の見出しの下、ランクの次）。設定はどの OS でも出す。この PC の Deadlock のウィンドウを読めるのは Windows だけだが、OBS のソースからなら、どの OS でも読める（18.8）
- **スイッチは置かない。OBS に足すことが、本人の選択。** 画面を見る機能なので、本人が選んで入れる。初めは「ゲームの画面を読む」のスイッチを置いて初めはオフにしていたが、オーバーレイを OBS に足すのは本人がはっきり選んでやる操作なので、それで足りる。ランクやアイテム説明と同じく、足せば出て、外せば出ない。スイッチがあると、オンにして、さらに OBS に足す、の 2 手になり、片方を忘れると何も出ない
- **OBS につながっている間だけ、画面を読む。** 読むのは、買ったアイテムのオーバーレイが OBS につながっている間だけ。つながっていなければ、取り込みを止める。操作パネルのタブを開いただけでは読まない（スイッチがないので、開いただけで読み始めると、勝手に動くのと同じになる）。タブの「読み取りの状態」は、その結果を見せるだけ。OBS でソースを非表示にしただけだと、つながったままのことがある（OBS の「表示されていないときにソースをシャットダウン」がオフのとき）
- **出すのは買ったときだけ。** 使ったとき（クールダウンに入ったとき）は、パッシブでも起きて数が多く、うるさいので出さない
- **買ったことは、持ち物の差で決める。** 右に出る「ITEM PURCHASED」の通知は、ショップの中で買うと出ないので使わない
- **聞き取りと翻訳の手がかりには使わない。** 試合に出ていないヒーローの話もするので、試合のメンバーを強めると聞き間違いが増える
- **キルやデスの統計には使わない。** 試合のあとに deadlock-api から取れる

### 18.2 流れ

```
Deadlock のウィンドウ ─取り込む→ 上の端と左下の画像 ─読む→ 自分のヒーロー、持ち物 ─比べる→ 買ったアイテム ─WS→ オーバーレイ
   (screen/capture.rs)              (screen/read.rs)                    (screen/purchases.rs)        (/overlay/purchases)
```

- **取り込む:** この PC の Deadlock のウィンドウ（Windows だけ。下の説明）か、OBS のソース（18.8）から読む。読み出したあとの照合は、どちらも同じ。 Windows.Graphics.Capture で Deadlock のウィンドウ（タイトルが `Deadlock`）を取る。取り込みは動かしたままにして、1 秒に 3 回ほど、新しい 1 枚から要るところだけを読み出す（上の端と左下。`CopySubresourceRegion`。1 回 1 ミリ秒未満）。プールは 1 枚で、手元のフレームを閉じた直後に次の 1 枚が入って止まるので、読む前にプールに残っている古い画面を捨てて、次のフレームを待つ（平均 10 ミリ秒ほど）。ウィンドウがなければ数秒おきに探し直す。見せる相手がいなくなったら止める（18.1）。OS の「新しいフレームが来た」の知らせは使わない（ゲームは毎フレーム描き直すので、全部を処理することになる）
- **読む:** 15 章の照合（`crates/core/src/screen/`。評価の例も同じものを呼ぶ）を使う。枠ごとに、まず、ずらさずに画素を 4 個に 1 個に間引いて全部の見本と比べ、近かった 3 個だけ、全部の画素で ±2 画素のずれを探す。全部の見本でずれを探すと、アイテム欄を 1 回読むのに 860 ミリ秒かかった（M シリーズの Mac。Windows の実機では 1〜2 秒）。絞ると 9 ミリ秒、上部バーは 5 ミリ秒で、評価の結果は変わらない。さらに、前の回の答えを渡して、同じ見本がまだ 0.9 以上で合う枠は、ほかの見本と比べない（枠の中身は、買ったときや試合が変わったとき以外は変わらない）。位置（ショップを開いているか、観戦中か）も、前と同じ位置で 1 つでも読めたら、もう一方は読まない。同じ画面を 2 回目に読むと、アイテム欄が 3 ミリ秒、上部バーが 2.5 ミリ秒で、答えは変わらない（評価の例が、2 回目の答えが同じことも確かめる）。空の枠は前の答えがないので、毎回全部の見本と比べる。画像が前と同じなら飛ばす作りは、後ろの景色が透けて毎回変わるので効かず、やめた。読み出した画像が前の回と同じなら、照合を飛ばす（アイテム欄は、買ったとき以外ほとんど変わらない）。見本にするカード画像（`icon_hero_card`）とショップの画像（`shop_image`）は、読み始めるときに取って、手元に置く（`screen/samples.rs`。合わせて 13 MB あるので、辞書のアイコン（8 章）と一緒には取らない。この機能を使わない人と、Windows 以外の人に取らせない）。縮めるのに `image` クレートを使う
- **比べる:** 読んだ持ち物の列から、買ったアイテムを出す。画面も通信も触らない、状態だけの部品にする（18.3）
- **知らせる:** トピック `purchase` を足す。買ったことは出来事なので、つないだときに送る今の状態には入れない（つなぎ直したときに、前の買い物を出し直さない）。一度に買ったものは 1 通にまとめる（並べて出すので、オーバーレイが時刻で束ね直さなくてよい）
- **OBS につながっているオーバーレイを数える:** OBS の中で開いたオーバーレイは、購読のときに `obs` に自分の種類（`subtitles`、`items`、`rank`、`purchases`）を付ける。`Store` が種類ごとに数え（`Store::in_obs`）、つながっている種類が変わったら `obs.status`（`overlays`）で知らせる。操作パネルは、サイドバーのタブの名前の横に緑の丸を出す（何が配信に出ているかが、どのタブからも分かる）。画面を読む処理（`screen/watch.rs`）は、`purchases` がつながっているかを見て始めて止める

```ts
type ServerMsg =
  | { type: "purchase"; purchase: { hero: string | null /* class_name。読めなければ null */; clockSeconds: number | null /* 買ったときの試合の時計。読めなければ null */; items: { item: string /* class_name */; rate: { share: number; boughtAtSeconds: number } | null /* そのヒーローでの集計。分からなければ null */ }[] } }
  | { type: "screen.status"; status: { state: "off" } | { state: "preparing" /* 見本を取っている */ } | { state: "noWindow" } | { state: "reading"; width: number; height: number; heroes: (string | null)[] /* 上部バーの枠の順。読めない枠は null */; items: string[]; shop: boolean; spectating: boolean; own: string | null /* 自分のヒーロー */; clock: number | null /* 試合の時計の秒 */ } | { state: "failed"; detail: string } } // 操作パネル向け。いま読めているもの
```

### 18.3 買ったと決める決まり（`screen/purchases.rs`）

持ち物は、名前の集まりで持つ（買うと並びが入れ替わるので、枠では比べない）。

- **売ったと決めるのは、段の印で確かめられるときだけ。** 持っていたアイテムがどの枠にも読めなくなっても、売ったとは限らない。クールダウン中は絵の全体が黒くなり、明るい部分が扇形に広がっていくので、黒い部分が大きい間は、いちばん近い見本が別のアイテムになる（試合の記録 2 本、2,064 枚で、Mystic Burst が、持っているのに 6〜7 秒続けてどの枠にも出ていないことが 13 回あった）。「どの枠にも薄くすら出ていないのが 5 秒続いたら売った」とする形を一度入れて（#426）、これで取り下げた。間違えると、持っているアイテムがもう一度「買った」と出る。出ないより、間違って出るほうが目立つ。いまは、枠の右上の段の印（三角）を見る（`items::Slots::occupied`）。印は、アイテムの種類の色（武器は色相 36・彩度 0.85 前後、バイタリティは 85・0.8、スピリットは 273・0.42）で塗ってあり、クールダウンで絵が黒い間も出ている（Mystic Burst のクールダウン中の 24 枚で、色相 272〜275、彩度 0.40〜0.43。明るさは 0.28 まで下がる）。空の枠にはない。印の範囲（枠の中で、右上の 42%）の色の中央の値を採り（数字の線が重なるので、平均にしない）、色相が ±8、彩度が幅の中なら、入っている。手元の画像（`item_slots`、`item_slots_match`、`item_slots_cooldown`、`item_slots_sell`、`shop_sequence`）のアイテムの入った枠は、全部入っていると読めた（`items_eval` は、1 つでも外すと落ちる）。逆に、空の枠の後ろに炎が来て、武器の印と同じ色になったことが 1 枚あった（色相 31、彩度 0.70。印が一色かどうかも見てみたが、動画から切り出した画像では本物の印も一色にならず、分けられなかった）。なので、印は「入っている枠を空と読まない」向きにだけ頼る: **印のある枠が全部読めていて、ほかのアイテムが 1 つは読めているのに、どの枠にもないアイテムは、3 秒（9 回）続いたら売ったと決める。** 空の枠を入っていると読み違えている間は、決めるのが遅れるだけ。1 つも読めないときは、欄がほかの表示に隠れているのと見分けられないので、決めない（持ち物が 1 つだけのときにそれを売っても、売ったと分からない）。売ると、残りのアイテムが詰まって並びが変わる（`item_slots_sell`）ので、枠ではなく名前で見る。数えるのは、買ったと数えるときと同じく、上部バーが読めて、ショップを開いておらず、観戦していないときだけ。ショップを開いたまま売って買い直したものは、なくなったところを見ていないので、出ない。試合の記録 2 本（左下、1 秒おき、2,064 枚）を順に流すと、買ったと出たのは 19 件で、実際の買い物と合い、同じアイテムがもう一度出たことは 0 回だった（9 回を 9 秒ぶんにしても、3 秒ぶんにしても同じ）。Mystic Burst がどの枠にも読めなかった間は、どの枚も、印はあるが読めない枠がちょうど 1 つあった。持っているのに印が読めなかったのは、死んだ直後、観戦中、ESC のメニューで欄が隠れた間だけで、どれも数えない場面。空の枠に印があると読んだのは 0.3〜0.6% で、続いても 2 枚ほど。スコアボードやマップで欄の一部だけが隠れる場面は、確かめていない。クールダウン中に読み始めると、そのアイテムは基準に入らず、明けたときに「買った」と出ることがある（読み始めの 1 秒だけ。これは残っている）
- **4 回続けて読めたら、持っていると決める（1 秒あまり）。** 画面の切り替わりの途中を読んだ間違いを出さない。試合中の空の枠は半透明で、後ろに明るい背景が通ると、1 秒ほど、あるアイテムに 0.80〜0.82 で似ることがあった（23 分の試合の 1,364 枚のうち 5 枚）。アイテムのしきい値も 0.83 に上げた（取り込んだ画面では、正しい枠は 0.91 以上。Disarming Hex だけは 0.83 まで下がることがあるので、それより上げない。間は狭いので、続けて読めた回数と合わせて防ぐ）
- **観戦している間は、数えない。** 死んで味方を観戦している間は、左下が相手の持ち物になる。その間は、画面の上の端にチームの色の帯が出て、上部バーが 8 画素下がるので、上部バーを両方の位置で読み、下がった位置のほうが読めたら観戦中とする（`heroes::Bar::spectating`。ショップの位置と同じ決め方）。持ち物が替わるのはバーが下がるより少し早いことがあるので、上部バーがどちらの位置でも読めない間（ショップの中を除く）も数えない
- **ショップを開いている間は、長く読めなくても、試合が変わったとは決めない。基準も作らない。** ショップを開くと、上部バーはショップに、アイテム欄は説明のカードに隠れる。30 秒より長く見ていると「試合が変わった」と決めて基準を作り直し、カードに隠れていた持ち物を、閉じたあとに「買った」と出していた（実機で起きたのを見たわけではなく、作りを読み直して見つけた）。基準は、上部バーが読めて、ショップを開いていないときにだけ作る
- **初めの持ち物は、基準にするだけで出さない。** 読み始めてから 3 回（約 1 秒）は、読めたものを持ち物に入れるだけ。アプリを試合の途中で起動したときと、読み取りを始めた直後のため。この間だけ、クールダウンで暗い枠も持ち物に数える（近さは足りないが、次点と離れている。0.6 以上で、次点との差が 0.2 以上）。そうしないと、明けたときに買ったことになる
- **ショップを開かずに、一度に 3 つ以上増えたら、出さずに持ち物に入れる。** スコアボードを開いたまま読み始めた、など、欄が隠れていただけ。ショートカットで買うときは 1 つずつ増える
- **試合が変わったら、持ち物を空にして、基準から作り直す。** 上部バーもアイテム欄も 30 秒読めなかったときと、上部バーの 2 つ以上の枠が、その試合で初めに読めたのと違うヒーローに変わったとき（同じ画面で揃って読めるとは限らないので、変わった枠を覚えておく）。試合の途中で間違って作り直しても、基準にし直すだけで、買ったとは出ない
- **ショップを開いているかは、両方の位置を読んで決める。** 通常の位置と、40 画素上の位置。読めた枠の多いほうを採り、同じなら開いていないことにする（近さの合計で比べると、アイテムが少ないときに、空の枠の点の揺れで入れ替わる）
- **ショップを開いている間は出さず、閉じたときに、開く前から増えた分を出す。** 間違えて買ってすぐ売ることがよくあるので、途中は出さない。ショップの説明のカードに欄が隠れるのも、開いている間だけ。視聴者も、開いている間はショップの画面を見ている。位置が変わったら数え直すので、出るのは、閉じてから通常の位置で 2 回続けて読めたもの
- **ショップを開かずに買ったとき（ショートカット）は、すぐ出す。**
- **一度に何個か買ったら、並べて一度に出す。** 小さい表示なので、縦に 3 つまで。それより多ければ、新しいほうの 3 つ（決めるのはオーバーレイ）

### 18.4 買われる割合

- 自分のヒーローが読めたら、`GET /v1/analytics/item-stats?hero_id=` と `GET /v1/analytics/hero-stats` を 1 回ずつ取り（`screen/rates.rs`）、ヒーローごとに 1 日置いておく（キーは要らない。CDN が 1 時間持っている）
- 割合は、そのアイテムを買った試合 ÷ そのヒーローの全試合。勝率は出さない（高いアイテムほど、勝っている試合で買われるので高く出て、誤解される）
- 割合は毎回出す。文ではなく、数字と短いラベルで出す（「購入率 12%」。18.5）。めったに買われないアイテムには「珍しい」、ほとんどの試合で買われるアイテムには「定番」と、購入率の横に付ける。線は、実際の数字を見て決める（ドアマンでは、156 個のうち 50% 以上が 10 個、2% 未満が 66 個、1% 未満が 38 個）
- 集計の期間は、最近の 30 日に決めておく（`min_unix_timestamp`）。指定しなくても API は最近の試合だけを数えていて、数字はほとんど変わらない（ドアマンで、どちらも 121 万試合）。ランクの帯（`min_average_badge`、`max_average_badge`）でも絞れるが、初めは絞らない
- 並べる統計は、購入率と、平均の購入の時刻（試合が始まってからの分と秒）の 2 つから始める。API からは、ほかに、売った割合と勝率が取れる。買った時刻が平均よりかなり早いか遅いときは、平均の時刻の横に「早い」「遅い」と出す（平均の 0.6 倍より前、1.5 倍より後。差の秒数で決めると、序盤のアイテムは少し遅れただけで「遅い」になる）。買った時刻は、上の中央の試合の時計を読む（`screen/clock.rs`）。数字は、決まった位置の枠に 1 つずつ入る（1080p で幅 9、高さ 11。分が 2 桁か 1 桁かで、全体が中央に寄って位置が変わるので、両方の並びで読んで近いほうを採る）。数字の絵は deadlock-api にないので、試合の画面から作った型（白黒の形）をソースに持つ。ゲームの画像は配布物に入れない方針の例外で、文字の輪郭だけ。試合の 25 枚（`--example clock_eval`）で、時計の出ている 23 枚を全部読め、ショップに隠れた 2 枚は読めないと答えた。ショップを開いている間は時計が隠れるので、最後に読めた時計から数える（2 分より前なら、分からないとする）。ショップの外で 5 秒より長く読めなければ、時計を忘れる（試合を抜けてサンドボックスに入ると時計がなく、前の試合の時計から数えた時刻が付いていた）。自分のヒーローが決まるまでは、集計がないので「早い」「遅い」も出ない
- 取れなければ、割合なしで出す
- **自分のヒーローは、画面の下の中央に並ぶ 4 つのアビリティの絵から決める**（`screen/abilities.rs`）。上部バーの自分の枠には四角い背景が付くが、調子がいいと水色や炎の形になり、死ぬと消え、観戦している相手にも付き、後ろの景色が平らな色だと見分けられない（試合の 22 枚で、角の色だけで当てられたのは 4 枚）。枠の下の小さい印は、アルティメットの状態で、自分かどうかとは関係がない
  - アビリティの絵は deadlock-api から取る（ヒーローの `items.signature1`〜`4` のアビリティの `image`。44 人で 176 枚）。色は状態で変わる（取れる、取った、使っている最中）ので、明るさの形だけを比べ、白黒が逆でも同じとみなす。取れる状態の絵は 14 画素ほど上に浮き、使っている最中は大きさも動くので、大きさ（40〜61 画素）と位置を探す。3 分の 1 に縮めて全部と比べ、近かった 5 枚だけ細かく比べる（1 回 50 ミリ秒ほど）
  - 4 つのうち 2 つ以上が、同じヒーローの絵に 0.8 以上で合ったら、そのヒーローに決める。決まるまで 1 秒に 1 回比べ、決まったら試合の間は覚えておく（試合が変わったら捨てる。`Tracker::matches`）。観戦中は、相手のアビリティになるので比べない。サンドボックスでは試合の途中でヒーローを変えられ、変わるのは上部バーの自分の枠だけなので、試合が変わったとは数えられない。自分のヒーローが出ていた枠に、別のヒーローが 3 回続けて読めたら、忘れて決め直す（読めないだけの枠では忘れない）。アビリティのところは、決めるときだけ読み出す
  - 評価（`--example abilities_eval`、画面の全体 7 枚、ドアマン・ヘイズ・ソロモン）: 正解 5、不明 2、間違い 0。不明の 2 枚は、試合が始まる前で絵に鍵が掛かり、半透明になっている。アビリティを取ると決まる。それまでに買ったものは、集計なしで出る
  - 決まったら、そのヒーローの集計を取り始める。決まった直後に買ったものは、集計が届くまで知らせるのを待つ（3 秒まで。実機で、決まった 0.4 秒後の買い物が集計なしで出た）。3 秒で届かなければ、集計なしで出す。取れなかったヒーローは、空の集計を置いて、次からは待たない

### 18.5 操作パネルとオーバーレイ

- **タブ「買ったアイテム」:** ランクのタブと同じ並び（プレビュー、OBS に追加、設定）。設定は、出しておく時間、位置、表示言語（アイテムとヒーローの名前、統計のラベルの言語。日本語と英語だけ。0.14.1。名前は API にどの言語もあるが、「購入率」などのラベルは手で書くので、書いてある言語でだけ出す。それまでは話す言語・英語・翻訳先から選べて、ロシア語などを選ぶと名前はその言語、ラベルは英語と混ざった。選んでいなければ話す言語、それが選べなければ英語: `Settings::purchase_language`、`PURCHASE_LANGUAGES`）、割合を出すか
- **「読み取りの状態」の欄（左の列のいちばん上に置き、そのすぐ下に「2 PC 配信の方へ」のカードを置く。設定を変えた結果を、同じ画面で見られる。右の列に置くと、読めているときに縦に長くなって、低いウィンドウで下が隠れる）:** 確かめたのは 1080p だけで、見た目を変える MOD を入れている配信者も多い。読めていなくても、配信の間は何も出ないだけで気づけないので、配信の前にタブを見れば分かるようにする
  - 状態の一文（丸と一文。ホームの OBS の行と同じ形）: 「Deadlock が開いていません」「試合の外です」「試合中」。「開いていません」には、ゲーム用と配信用の PC を分けているときは「2 PC 配信の方へ」のカードで OBS から読むようにする、と添える（18.8）。OBS から読むときは「OBS につながりません」「OBS のパスワードが違うか、まだ入れていません」「ゲームの画面のソースを選んでください」
  - いま読めているもの: 上部バーのヒーローのアイコン（読めない枠は「?」）と、持っているアイテムのアイコンを並べる。ゲームの画面と見比べれば、合っているかが一目で分かる。サンドボックスに入れば、配信の前に試せる
  - 読めないとき: 試合中らしいのに読めない枠が多いとき（上部バーは読めるのにアイテムが読めない、その逆、Deadlock が前面にあるのに何分も何も読めない）は、黄色で「読み取れていません」と出し、考えられる理由を並べる（見た目を変える MOD、HUD の大きさの設定、確かめていない画面の大きさ）
  - 画面の大きさでは止めない。配置を画面の高さに合わせて読んでみて、読めていればそれでよい。1080p 以外は「この画面の大きさは、まだ確かめていません」と添えるだけにする
  - ここまでは `ScreenReading.svelte`。タブを開いている間だけ `screen` を購読するので、OBS につながっていなくても、タブを開けば読む。次の「直近の買い物」は、まだ作っていない
  - 直近の買い物を数件並べる（アイテムと、出したか、出さなかった理由。「起動したときに持っていた」など）。配信のあとに、動いていたかを確かめられる
- **「テスト表示を出す」:** プレビューの下のボタン。押すと、OBS の表示に見本のカードが 1 回出る（`/api/rpc/showPurchase`。操作パネルが見本の買い物を渡し、core が `purchase` で流す。見本はプレビューと同じ `lib/purchase-sample.ts`）。ゲームで買わなくても、位置や大きさ、消えるまでの時間を確かめられる。字幕の「テスト字幕を流す」と同じ役目。OBS につながっていない間は押せず、「OBS に追加すると使えます」と出す。確かめるために何度も買う、をしなくて済むようにする。アイテム説明は、テスト字幕にアイテムの名前が入っているので、そちらで出る。ランクは出っぱなしなので要らない
- **カードの見出しの下に書くこと（いつも見える）:** OBS に追加すると、ゲームの画面を読んで出すこと、 ヒーローやアイテム、HUD の見た目を変える MOD を入れていると読めないこと（入れている配信者が多いので、「?」の中ではなく見える所に書く）、ゲームのアップデートで画面の見た目が変わると読めなくなることがあること、そのときは何も出ないだけで、ほかの機能には影響しないこと。画面の配置と絵に合わせて読むので、ゲームの側が変われば止まる。入れる前に知っておいてもらう
- **「?」に書くこと:** ゲームの画面を PC の中だけで見ること、画像は保存も送信もしないこと、OBS と同じ画面の取り込みであること
- **オーバーレイ `/overlay/purchases`:** 説明のカード（12.5 の `dl-item-tooltip`）は使わず、小さい独自の表示にする。アイテムのアイコンと名前、その下に統計を、大きい数字と小さいラベルの組で並べる（「購入率 12%」「平均の購入 18:30」）。数字が目立つときの一言（定番、珍しい、早い、遅い）は、その数字のすぐ横に付ける（定番と珍しいは購入率について、早いと遅いは購入の時刻についての一言なので、離すと何のことか分からない）。並びの上に、買ったヒーローのアイコンと名前を小さく出す（下の数字が、そのヒーローでの数字だという印）。初めは「購入」とも書いていたが、外した（下に「購入率」と出るし、言葉が無ければ、どの言語の配信でも通じる）。自分のヒーローがまだ分からなければ、出さない。文にしないのは、数字のほうが一目で読めて、視聴者の言語が違っても伝わるから（ラベルだけ、選んだ言語で出す）。大きさは、ゲームが右に出す「ITEM PURCHASED」の通知くらい。買った瞬間に視聴者が読めるのは数秒で、説明の全文は読めない。説明はアイテム説明の役目。アイコンはアセットのキャッシュのショップの画像、名前は辞書から出す（言語は設定で選ぶ）
- **話したときのカードと重ねる決まりは作らない。** 「ヘッドハンター買うわ」と言いながら買うと、アイテム説明（12.5）と両方が出るが、見せるものが違う（説明の全文と、買ったことと割合）。片方を黙って出さないと不具合に見えるし、スイッチを足すほどのことでもない
- **設定の型:** `purchaseCards: { holdSeconds, anchor, language, showRate }`。`ItemCards` と同じ形で、別に持つ。初めの位置は右上。表示言語は、辞書に名前を取っている言語（話す言語、英語、翻訳先）のうち、統計のラベルがある日本語と英語から選ぶ
- **バッジの線:** 購入率が 2% 未満なら「珍しい」、50% 以上なら「定番」（`frontend/src/lib/purchase-stats.ts`。実機で見て直す）。ラベルとバッジの言葉は、日本語と英語だけ用意してあり、ほかの言語は英語で出す
- **Windows かどうか:** 設定を返すとき（`SettingsView.readsScreen`）に知らせ、操作パネルはそれでタブの中身を切り替える

### 18.6 作る前に確かめること（アプリは変えない）

- **負荷:** サンドボックスで立ったままの状態では、取り込みの有無でゲームの FPS に差は出なかった（15 章）。残りは、実際の試合（CPU が忙しい場面）と、OBS で録画や配信をしている間。結果が悪ければ、読む回数と作りを考え直す
- **取り込めない場合:** 排他の全画面、HDR
- **1080p 以外と HUD の大きさの設定:** 配置が画面の高さに比例するか。合わなければ読めないので、タブの「読み取りの状態」に出る（18.5）
- **自分の枠の見分け方:** 四角い背景を、どの画素で判断するか
- **作り替えたとき:** 持ち物がどう変わるか（元がなくなって新しいものが出るはず。元は、売ったときと同じ決まりで持ち物から外れる）
- **ストリートブロール:** アイテム欄の並びが違う。初めの版で対応しないなら、「読み取りの状態」にそう出す

### 18.7 順番

| 段階 | 内容 | 終わりの目安 |
|---|---|---|
| 1 ✅ | 照合を `screen/` に移す | 評価（`heroes_eval`、`items_eval`）が、移す前と同じ結果になる（正解 55 / 不明 5 / 間違い 0 と、正解 93 / 不明 3 / 間違い 0） |
| 2 ✅ | 買ったと決める部品（18.3）と単体テスト | クールダウン、並び替え、起動の直後、試合の切り替わり、売却、ショップの中での買い直し、ショートカットでの購入の筋書きが通る。Mac で確かめられる |
| 3 ✅（実機での確かめはまだ） | 見本を取って手元に置く。取り込みと `screen.status`（Windows） | ヘッドレスで動かし、買うとログに出る。Windows の実機で確かめる |
| 4 ✅ | `purchase` の知らせ、オーバーレイ、タブ、設定（3 の取り込みより先に入れた。取り込みが入るまで、Windows でオンにしても何も読まない。タブの「読み取りの状態」は 3 と一緒に入れる） | プレビューに見本が出る。Mac では、タブに Windows だけの機能だと出て、設定は出ない |
| 5 | 買われる割合 | 割合が出る。API が止まっていても、買ったアイテムは出る |
| 6 | Windows の実機で、配信しながら通しで確かめる | rc を出せる |

段階 1 と 2 は Mac だけで進められる。3 からは、作るたびに Windows の実機で確かめる。

### 18.8 OBS のソースから読む（2 PC 配信）

ゲーム用と配信用の PC を分けている人は、アプリを配信用の PC（マイクと OBS がある方）で動かす。Deadlock はその PC にないので、ウィンドウは読めない。ゲームの画面は、キャプチャーボードから OBS に入っている。

- **OBS に、ソースの絵を 1 枚もらう。** OBS に入っている WebSocket サーバー（obs-websocket 5）の `GetSourceScreenshot` で、選んだソースの今の絵をもらう（`screen/obs.rs`）。もらったあとの照合と、買ったと決める決まりは、ウィンドウから読むときと同じ（`capture.rs` の `Feed` が、ウィンドウか OBS かを分ける）
- **キャプチャーボードを自分では開かない。** Windows と Linux では、キャプチャーボードを開けるのは基本 1 つのアプリで、OBS と取り合う
- **アプリをゲーム用の PC で動かす形にはしない。** オーバーレイを配信用の PC の OBS から開くには、待ち受けを `127.0.0.1` の外に広げる必要があり、マイクも配信用の PC にある
- **絵は JPEG（品質 90）でもらう。** PNG は、OBS が 1080p の 1 枚を固めるのに 0.4〜1.2 秒かかり（OBS の CPU は 1 コアを使い切る）、1 秒に 3 回に間に合わない。JPEG は 1 枚 40 ミリ秒ほどで、OBS の CPU は 1 コアの 10% ほど増えるだけ（M5 Pro の Mac、OBS 33、本物の試合の画面で、1 秒に 3 回を 20 秒）
- **読み取りの結果は変わらなかった。** 評価の 84 枚（`item_slots`、`item_slots_match`、`item_slots_cooldown`、`item_slots_sell`、`shop_sequence`）を 1080p の画面に戻して OBS のソースに入れ、もらった絵で読み直すと、PNG でも JPEG でも、元の絵と同じ（正解 977 / 不明 31 / 間違い 0）。安いキャプチャーボードの劣化をまねて、色を間引いた絵（NV12）と JPEG で荒らした絵（MJPEG）を入れても同じだった
- **同じ PC の OBS にだけつなぐ**（`127.0.0.1`）。ポートは、はじめ 4455（OBS のはじめの値）。パスワードは、OS の資格情報ストアに置く（`secrets.rs` の `obs`）。OBS には、パスワードそのものではなく、OBS の出した問いと合わせたハッシュを送る
- **設定:** `purchaseCards.fromObs`（OBS のソースから読む）、`obsPort`、`obsInput`（ソースの名前）。Windows のほかでは、`fromObs` に関わらず、いつも OBS から読む（`PurchaseCards::reads_obs`）。操作パネルには、この PC のウィンドウを読めるか（`readsWindow`）を返す
- **タブの「2 PC 配信の方へ」のカード**（`ObsSource.svelte`）: 見出しは、設定の名前（はじめは「読む画面」）ではなく、誰に向けたものかにする。2 PC 配信でない人は使わないので、読み飛ばせるようにする。Windows では「OBS に映っているゲームの画面から読む」のスイッチを置く（オフなら、この PC の Deadlock）。ほかの OS ではスイッチを出さず、OBS の設定だけを出す。手順（WebSocket サーバーを有効にする、パスワードを入れる、ソースを選ぶ）、パスワード、ポート、ソースの一覧（`/api/rpc/obsInputs`。つながらなければ、その理由を `{ Err }` で返す）
- **Linux で遊んでいる人も使える。** ゲームの画面を OBS に映していれば、同じ PC でも読める
- **確かめたこと（Mac、本物の OBS 33）:** パスワードつきでつながる、違うパスワード・ないソース・閉じた OBS はそれぞれの理由になる、ショップで 4 つ買う場面の画面を順に流すと、ショップを閉じたあとに 4 つを 1 回で知らせる、OBS を閉じると「OBS につながりません」になる
- **確かめていないこと:** 本物のキャプチャーボードを通った絵（劣化はまねただけ。色の範囲の設定が違う場合や、1440p を 1080p に縮めて送る場合）。Windows の配信用 PC で、配信しながらの負荷。4K のソース（そのままの大きさでもらうので、OBS の負担が増える）

## 19. PC の間の同期（計画。0.15。2026-12-10 に決めた設計。まだ実装していない）

アカウントに結びつけた人は、別の PC でも同じ設定、人の辞書、用語、統計で始められる。片方の PC で変えたら、もう片方にすぐ出る（アプリは立ち上げたままのことが多いので、起動のときだけ取りに行く形にはしない）。ネットにつながっていなくても今までどおり使え、つながったときに追いつく。

### 19.1 なぞる方式: Replicache

同期の決まりは、Replicache のもの（push・pull・poke と、場所ごとに 1 つの版を持つやり方）をそのままなぞる。自分で考えるのは、何を同期するかと、SQLite にどう置くかだけにする。

- **変更に名前と番号を付けて、順に送る:** 手元で何かを変えるたびに、「変更」（名前と中身）を 1 つ作り、手元のデータを変えるのと同じトランザクションで、送る予定の表に積む。番号は、そのアプリ（クライアント）の中で 1 ずつ増える
- **サーバーが受けた順が正:** サーバーは、変更を受けた順に当てて、場所の版を 1 つ上げる。クライアントごとに、どの番号まで当てたかを覚える。同じ番号がもう一度来たら捨てる（送り直しても 2 度は当たらない）。番号が飛んでいたら、当てずに誤りを返す
- **取りに行くと、前との差が返る:** クライアントは、前に受け取った版（cookie）を示す。サーバーは、それより新しい行だけ（patch）と、今の版と、そのクライアントの番号をどこまで当てたかを返す
- **知らせは中身を持たない:** サーバーは、場所が変わったら、つながっているクライアントに「変わった」とだけ知らせる（poke）。クライアントは、知らせを受けたら取りに行く
- **Replicache と違う所:**
  - クライアントの集まり（client group。ブラウザのタブが手元のデータを分け合うためのもの）は持たない。アプリは PC に 1 つで、手元のデータベースも 1 つなので、クライアントだけで足りる。pull の答えの `lastMutationIDChanges` は、そのクライアントの番号 1 つ（`lastMutationId`）になる
  - 変更の種類は「鍵に値を置く」と「鍵を消す」の 2 つだけにする（19.3）。Replicache は、変更ごとにアプリの処理（mutator）をクライアントとサーバーの両方に書くが、こうすると、サーバーの側にアプリの処理が要らなくなる
  - 取り込むときに、手元を巻き戻してやり直さない（19.4。上の 2 つ目のおかげで、同じ結果になる）

### 19.2 言葉と、同期するもの

- **場所:** 1 人のアカウントのデータ。Durable Object が 1 つで、その中の SQLite に置く。版は場所に 1 つ
- **クライアント:** アプリを入れた 1 台。でたらめな id を `data.db` に持つ。アプリを入れ直す・データを消すと、新しいクライアントになる
- **鍵と値:** 同期するものは、すべて「鍵（文字列）と値（JSON）」にする
  - `setting/{項目}`: 設定の 1 項目（`micLanguage` など、いちばん上の項目）。人についてくる項目だけ（PC ごとの項目の一覧は 5 章。コードに一覧を持ち、そこにない項目は積まない）
  - `person/{id}`・`word/{id}`: 人の辞書と用語の 1 件。値に、並び順の鍵（`rank`。前後の鍵の間の文字列を作る fractional indexing）を持つ。並べ替えは、動かした 1 件の `rank` を変えるだけ。今の `position`（通し番号）は、1 件動かすと後ろの全部が変わり、2 台で動かすとぶつかるので、同期を入れるときに `rank` に替える
  - `session/{id}`: 統計の 1 回（始めと終わりの時刻、数、呼んだ名前、字幕ごとの行）。**終わった回だけ**を、止めたときに 1 つの値として置く。出している途中の回は、その PC にしかない。id は乱数にしてある（10 章の「統計」）
- **アイコン:** 人のアイコンの画像は、値に入れない（大きい）。ファイルの名前が中身のハッシュなので（9.12）、その名前のまま R2 に置く（`PUT`・`GET /v2/sync/blobs/{名前}`）。クライアントは、人を置く変更を送る前に画像を上げ、取り込んだ人の画像が手元になければ取りに行く。名前が中身で決まるので、ぶつからない

### 19.3 変更は 2 つだけ

- `put { key, value }`: 鍵に値を置く（あれば置き換える）
- `del { key }`: 鍵を消す

どちらも、鍵 1 つを丸ごと決める。2 台が同じ鍵を変えたら、サーバーがあとに受けたほうが残る（人の辞書の同じ人を 2 台で同時に直したら、あとのほうの 1 件が丸ごと残る。項目ごとには混ぜない）。設定は項目ごとに鍵が別なので、別の項目を変えた分はどちらも残る。統計を「全部消す」は、手元にある回の数だけ `del` を積む。

サーバーが変更を確かめるのは、鍵の頭（`setting/` など、決めた 4 つ）と、値の大きさだけ。知らない名前の変更や、決まりに合わない鍵・値は、当てずに番号だけ進める（Replicache の決まり: 当てられない変更で止まると、うしろが永久に詰まる）。断った変更は、クライアントの手元にはもう当たっているので、そのままだと手元だけが違う値を持ち続ける。そこで、断ったときは、その鍵の行の版だけを上げる（行がなければ、消した印の行を作る）。次の pull の patch にその鍵が入り、手元はサーバーの値に戻る（巻き戻すための控えを、クライアントに持たせない）。クライアントも同じ決まりで先に確かめるので、断るのは、版の食い違いか不具合のときだけ

### 19.4 クライアント（`crates/sync` と、アプリの側）

- **手元の表（`data.db` に足す）:**
  - `sync_outbox(id INTEGER PRIMARY KEY AUTOINCREMENT, name, args)`: 送る予定の変更。`id` が変更の番号（使い回さない）
  - `sync_state(key, value)`: クライアントの id、前に受け取った版（cookie）、結びつけたアカウント
- **変えるとき:** 設定・人・用語・統計の表を書くのと同じトランザクションで、`sync_outbox` に積む。片方だけ書けた状態にはならない
- **送る:** 積んであるものを、番号の順に、まとめて push する。答えの中身は見ない（当たったかどうかは、次の pull の `lastMutationId` で知る）。つながらなければ、間を空けてやり直す
- **取り込む:** pull の答えを 1 つのトランザクションで当てる: `lastMutationId` までの変更を `sync_outbox` から消す → patch を表に当てる（**まだ送る予定に残っている鍵は飛ばす**）→ cookie を書く
  - Replicache は、手元をサーバーの版まで巻き戻して patch を当て、まだ当たっていない変更をやり直す。ここでは変更がどれも「鍵 1 つを丸ごと決める」なので、やり直した結果は、鍵ごとに「送る予定に残っていれば手元の値、なければサーバーの値」になる。飛ばすだけで同じ結果になるので、巻き戻すための控えを持たない
- **いつ取りに行くか:** つないだとき、poke を受けたとき、自分が push したあと。決まった間隔では取りに行かない（poke の WebSocket が切れたら、間を空けてつなぎ直し、つないだら取りに行く）
- **取り込んだあと:** 設定が変わっていれば、メモリの中の設定を入れ替えて、動いている字幕とオーバーレイに届ける（操作パネルから変えたときと同じ道）。操作パネルには「別の PC での変更を反映しました」と出す
- **サーバーがクライアントを知らないとき**（`ClientStateNotFound`。アカウントのデータを消したあとなど）: 同期の状態（cookie、送る予定）を捨て、**新しいクライアントの id を作り、変更の番号も 1 から振り直して**（`sync_outbox` の連番の控えを消す。サーバーは新しいクライアントを 0 から数えるので、前の続きの番号だと「飛んでいる」と断られ続ける）、初めてつなぐとき（19.6）からやり直す。手元のデータは消さない

### 19.5 サーバー（Durable Object）

- **口:** Worker が `Authorization: Bearer` から人を出し（17.5 の `bearerUser`）、その人の Durable Object（名前は人の id）に渡す
  - `POST /v2/sync/push`: `{ pushVersion: 1, schemaVersion, clientId, mutations: [{ id, name, args }] }`。答えは 200（中身なし）
  - `POST /v2/sync/pull`: `{ pullVersion: 1, schemaVersion, clientId, cookie }`（初めては `cookie: null`）。答えは `{ cookie, lastMutationId, patch }` か、`{ error: "ClientStateNotFound" }`・`{ error: "VersionNotSupported" }`。`patch` は `{ op: "put", key, value }`・`{ op: "del", key }`・`{ op: "clear" }` の並び
  - `GET /v2/sync/poke`: WebSocket。サーバーからの知らせだけが流れる（中身なし）。Hibernation を使い、誰も変えていない間は Durable Object を眠らせる
- **表（Durable Object の SQLite）:**
  - `space(version)`: 1 行
  - `entries(key PRIMARY KEY, value, version, deleted)`: 値と、最後に変わったときの版。消した鍵は、行を残して `deleted` を立てる（消したことを、ほかのクライアントに伝えるため）
  - `clients(id PRIMARY KEY, last_mutation_id)`
- **push:** 変更を 1 つずつ。番号が `last_mutation_id` 以下なら飛ばす。`+1` より大きければ、そこでやめて誤りを返す。ちょうど `+1` なら、場所の版を 1 つ上げ、行を書いて（その版を付ける。断る変更なら、その鍵の行の版だけを上げる。19.3）、`last_mutation_id` を進める。Durable Object の中の書き込みは、1 つの要求の中でまとめて確定するので、行と番号は必ず一緒に進む。全部終わったら、つながっている WebSocket に知らせる
- **pull:** `cookie` より版の新しい行を、`deleted` なら `del`、そうでなければ `put` として返す。`cookie` が `null` なら、消していない行を全部。`cookie` が場所の版より大きい（場所を作り直した）ときは、`clear` のあとに全部
- **消すとき:** アカウントを消したら、Durable Object の中身（`deleteAll`）と、R2 の画像を消す

### 19.6 初めてつなぐとき

手元にも、アカウントの側にも、もうデータがあることがある（2 台目の PC を結びつけたとき）。

1. `cookie: null` で pull して、アカウントの側の全部を受け取る
2. 人の辞書・用語・統計は、**両方を足す**: 手元にしかない鍵は `put` を積み、アカウントの側にしかない鍵は手元に入れる。同じ鍵が両方にあれば、アカウントの側を残す（id は乱数なので、別々に作ったものが同じ鍵になることは、まずない。同じ名前の人が 2 件になることはある）
3. 設定は、足せない（項目ごとにどちらかを選ぶしかない）。アカウントの側に設定がなければ、手元の設定を積む。あれば、どちらを使うかを聞く（「この PC の設定を使う」「アカウントの設定を使う」）

### 19.7 決めたことと、その理由

- **匿名の人は同期しない:** 匿名のセッションのトークンは、その PC にしかない。同期する相手がいないのに、設定や統計を開発者のサーバーに置くことになる。Twitch か Google に結びつけた人だけ、Durable Object を作る
- **サインアウトしても、手元のデータは消さない:** 同期を止めるだけ。手元が正で、サーバーは写し（セッションが切れても、つなぎ直すまで手元で使い続けられる）
- **push と pull は HTTP、知らせだけ WebSocket:** Replicache と同じ分け方。WebSocket が切れていても push と pull は動き、テストも要求と答えで書ける。全部を WebSocket に流すと、つなぎ直しの途中の状態を決まりに入れることになる
- **部品をアプリから切り離す:** `crates/sync`（送る予定の表、push・pull・poke の繰り返し、取り込み）と、サーバーの Durable Object は、鍵と値しか知らない。どの鍵をどの表に置くか（設定・人・用語・統計）と、鍵の頭の一覧だけが、このアプリのもの。0.15 を出したあとで、別の公開リポジトリに切り出す
- **比べて採らなかったもの:** CRDT のライブラリ（cr-sqlite、Automerge など。項目ごとに混ぜたい場面がなく、「あとに受けたほうが残る」で足りる）、SQLite ごと同期するサービス（Turso、PowerSync など。サーバーが Cloudflare の中で閉じなくなる）、Zero（Postgres と JavaScript のクライアントが前提）、起動のときだけ D1 から取る形（立ち上げたままの 2 台が食い違う）

### 19.8 あとで変えるとき（どこまで互換性を気にするか）

気にする所は 3 つで、それ以外（`crates/sync` と Durable Object の中の処理）は自由に変えられる。

- **値の形**（`person/{id}` の中身など）: サーバーは値を JSON のまま預かるだけで、形を知らない。サーバーの側にマイグレーションは要らない。気にするのは、古い版のアプリが新しい形を読み違えること（知らない項目を落として、そのまま置き直すと、新しい項目が消える）。そこで、形を変えたらアプリの `schemaVersion` を上げ、場所は「これまでに来たいちばん高い `schemaVersion`」を覚える。それより低いクライアントには `VersionNotSupported` を返す。断られたアプリは**同期だけ**が止まり、手元ではそのまま使える（更新すれば、積んであった変更から続く）。古い版のための口を並べて持つことはしない: 中継（17 章）と違って、同期は止まってもアプリが動くので、古い版は断れる
- **やりとりの形**（push・pull の要求と答え）: `pushVersion`・`pullVersion` で見分ける。変えるときは、サーバーが新旧の両方を受ける期間を作るか、古いほうに `VersionNotSupported` を返す。ここを変えるのは、決まりそのものを変えるときだけ
- **保存の形:** 手元の `data.db` は、今までどおり `user_version` で上げる（その PC だけの話）。Durable Object の表（`space`・`entries`・`clients`）は、D1 でも Drizzle でもない。形を変えたら、Durable Object が起きたときに自分の表を直す（コードと表が一緒に替わるので、17.5 のように足すのと消すのを分ける必要がない）。鍵と値しか持たない表なので、アプリの都合で変わることは、ほぼない

### 19.9 確かめること（実装のとき）

- テスト: 切れている間に両方で変えて、つなぎ直すと同じになる。同じ push を 2 度送っても 1 度しか当たらない。番号が飛んだ push を断る。取り込みの途中でまだ送っていない鍵が上書きされない。`ClientStateNotFound` からやり直せる（新しい番号で push が通る）。サーバーが断った変更の鍵が、次の pull で手元に戻る。初めてつなぐときの足し方
- 統計の 1 回の値の大きさ（長い配信で、字幕ごとの行がいくつになるか）。Durable Object の SQLite は 1 行 2MB までなので、超えそうなら行を分ける決まりを足す
- 消した鍵の行（`deleted`）は、当面ためたままにする。件数が問題になったら、古いものを消して、それより古い cookie には `clear` から返す
- プライバシーポリシー: 結びつけた人の設定・人の辞書・用語・統計・アイコンを、開発者のサーバーに保存することを書く
