# 29 言語の用語とテスト字幕を確かめる

0.15.0-rc.1 で、[内蔵のテスト字幕](../../crates/core/src/demo-lines.json)をプレーンテキストに戻し、通常の字幕と同じ辞書、候補抽出、確定時の文脈判定に通した。2026 年 12 月 20 日（UTC）に、[無料ベータのモデル一覧](https://api.jimaku.deadlock.jp/v2/models)の判定モデルと同じ Perplexity Decider V1.2 を使用した。実際のアプリの「テスト字幕」と「用語」の判定テストは端末内で完結し、判定 API を呼ばない。

**調べたのは、明確な名前の位置と ID を取り戻せるかどうか。** 1 言語につき、左レーンの Haze（`hero:13`）、集合を促す用語なしの文、Extended Magazine（`item:1548066885`）の購入を提案する文の 3 文。各言語の音声認識、翻訳、一般語との区別や配信中の精度はここでは測っていない。[英語 149 文の比較](term-decisions-015.md)と[合成音声 5 本の結果](english-015.md)を別に掲載している。

| 確認した段階 | 一致 | 補足 |
|---|---:|---|
| 初回のローカル判定 | 85 / 87 文 | 韓国語で助詞が続く名前を 2 件拾えなかった |
| 助詞への対応後 | 87 / 87 文 | 正式名を 58 件検出。残る 29 文は候補なし |
| Decider の回答 | 58 / 58 箇所 | 全 29 言語に 2 回ずつ。用語のない文は送信しなかった |
| 「おすすめ」で表示する最終結果 | 87 / 87 文 | 文字列、用語 ID、強調の開始位置と終了位置が一致 |

韓国語の `헤이즈가` では `헤이즈` だけ、`확장 탄창을` では `확장 탄창` だけをゲーム名にする。助詞の `가`、`을` は字幕に残す。同じつづりを含む長い単語は分割しない。辞書に単語全体があればそちらを優先する。[対象の助詞](../../crates/core/src/terms/korean-particles.json)は判定処理とフレーズ条件の編集で共用する。複数の助詞の組み合わせ、ロシア語の格変化、中国語の語境界などは引き続き検証を要する。

## 速度と費用

[Decisions API](https://docs.perplexity.ai/docs/decisions/quickstart) の `pplx-decider-v1.2` に、アプリと同じ質問を 1 回に 1 文ずつ、送信前に毎回 1.25 秒以上空けて送信した。所要時間は HTTP の送信開始から JSON の読み取りまで。送信間隔、アプリの中継サーバー、辞書の準備、音声認識、翻訳、描画は含まない。

- 成功 58 回、429 は 0 回。中央値 152 ms、95 パーセンタイル 501 ms（昇順の 56 件目）、最小 141 ms、最大 865 ms。
- 応答に記載された入力は計 11,454 トークン。[公開単価](https://docs.perplexity.ai/docs/getting-started/pricing#decisions-api-pricing) の入力 100 万トークンあたり $0.02、出力無料で **$0.00022908** と試算した。請求の丸めやクレジットの適用前の値。
- 各応答の `x-ratelimit-limit` は 10、残りは 9。現在の契約で保証される処理量や同時配信者数はこの試験からは分からない。[レート制限時のローカル代替と混雑の試算](term-decisions-015.md)はオフラインで確認した。

## ゲーム内の表記

公開ビルド 6916 の 399 件を 29 言語で取得し、アプリの組み込み用語を加えた。表記が英語と同一のものもある。

| 399 件の名前 | 言語コード |
|---|---|
| 英語の基準 | `en` |
| 一部に英語と異なる名前がある | `cs` `de` `es` `es-419` `fr` `id` `it` `ja` `ko` `pl` `pt-BR` `ru` `th` `tr` `uk` `zh-Hans` |
| 全件が英語と同じ | `bg` `da` `el` `fi` `hu` `nl` `no` `pt-PT` `ro` `sv` `vi` `zh-Hant` |

## 再現する

[保存した 87 文と 58 件の回答](global-015.json)と[公開辞書の抜粋](../data/global_game_6916.json)を使用する。次の 2 つは API キーもゲームのインストールも不要。Rust では内蔵の台詞から位置と ID を再計算し、Python ではリクエスト数、費用、速度を集計する。

```sh
mise exec -- cargo test -p overlays-core replay_saved_global
python3 experiments/term_eval.py
```

再計測時は `JIMAKU_EVAL_GLOSSARY` に未変更の公開辞書 `assets/v11/BUILD/glossary.json` を指定し、`JIMAKU_EVAL_STAGE=dry` で `cargo test -p overlays-core compare_global_decisions -- --ignored --nocapture` を実行すると未保存の件数だけを確認できる。`JIMAKU_EVAL_STAGE=release` でキャッシュを再利用する。未保存分を送るには別途 `JIMAKU_DECIDER_BILLING=enabled` と `PERPLEXITY_API_KEY` が必要。キー、ローカルキャッシュ、音声はリポジトリに含めない。
