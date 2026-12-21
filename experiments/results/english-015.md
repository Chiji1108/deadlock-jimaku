# English captions in 0.15

The [live model list](https://api.jimaku.deadlock.jp/v2/models) on 2026-12-20 listed **Qwen Audio 3.1 ASR Flash** for transcription, **Perplexity Decider V1.2** for game terms and **Gemma 4 26B on OpenRouter** (`gemma-4-26b`) for translation. Keep these as the baseline for the free beta. The Worker uses Hy-MT2 only as the initial selection when there is no translation configuration in the database. Language selection does not switch the beta to a more expensive model.

## What was measured

Five [scripted English lines](../data/english_script.json), one synthetic voice (ElevenLabs Will, `eleven_v4`), 16.16 seconds of speech. The four game lines contain nine distinct game terms. The microphone check has none. The [sanitized output](english-015.json) includes the recognized text, entity IDs, translations and observed request times.

Each cached clip went to the Singapore Qwen endpoint once with English game vocabulary. The app's annotator processed each transcript. The translator sent the same marked-up input to four destinations in parallel through OpenRouter with the Gemma 4 26B prompt and a three-second timeout. No player profiles, user audio or server account were used. Measurements cover the direct provider calls. Microphone segmentation, Chrome drafts, the beta relay, OBS rendering and network conditions for other streamers can change the perceived delay.

| Stage | Result | Time | Cost in USD for this run |
|---|---|---|---|
| Qwen ASR | 2 word edits in 49 words (4.1%), 8/9 exact names | Mean 1,882 ms, range 1,580–2,160 ms | 0.00007454 estimated |
| Dictionary | 9/9 correct source IDs, no false hit on the microphone check | Local | 0 |
| Perplexity Decider V1.2 | 4 eligible transcripts, 9/9 correct IDs, no request for the control | Median 160 ms, p95 229 ms | 0.00002630 estimated |
| Gemma 4 26B | 20/20 nonempty translations, 36/36 game IDs retained, all four control translations clear of IDs | Median 534 ms, p95 739 ms, range 302–753 ms | 0.000209754234 reported |

The word score ignores punctuation and case, keeps contractions and expands `&` to “and”. “Zipline” became “zip line”, accounting for both edits. The dictionary resolved this to the correct game term. The slowest translation of each group took 753, 578, 736, 566 and 687 ms. The p95 uses the nearest rank of the 20 individual requests.

Keeping IDs measures whether the overlay can still show the correct name and icon. Two issues caught on reading the replies were a misspelled Russian “left” (`ленюю` instead of `левую`) and the Japanese version turning “My microphone is working” into a question. These five clean clips offer no coverage of accents, crosstalk or game audio. The same clips were used to tune English spelling corrections. In a separate local Whisper and Gemma E4B replay, exact terms improved from 6/9 to 9/9 and Japanese and Spanish retained the nine IDs each. This is a regression check on the tuning set.

### What the free beta pays for

The [international Qwen prices](https://docs.modelstudio.console.alibabacloud.com/en/model-studio/qwen-audio-3-1-asr-flash) were $0.15 per million input tokens and $0.47 per million output tokens. Qwen reported 287 input and 67 output tokens. The 20 Gemma calls reported a total of 2,344 tokens and the aggregate cost above. Together this works out to **$0.00028429** for five short utterances translated four ways. At 600 utterances of the same length per hour, the two stages alone would cost about $0.00894 for recognition plus $0.00629 per destination, or **$0.0341 per hour with four destinations**. This estimate excludes fixtures, other tasks, failures, infrastructure and any free credits. Longer sentences and different prompts change both counts.

The [separate English term decision test](term-decisions-015.md) reused the same transcripts. Checking all eligible matches on four lines used 1,315 input tokens and added about $0.00002630. The resulting **three-stage estimate is $0.00031059 for five lines with four translations, or about $0.0373 per hour** at 600 similarly short lines. Each eligible utterance needs one decision regardless of the number of translations. The term test includes a separate set of 32 new English sentences that the model saw only after we froze the policy.

### Earlier comparison with Hy-MT2

An earlier run using the same inputs and four concurrent targets returned only 4/20 translations with matching references. The replies accounted for 570 tokens and $0.000067816. This is an incomplete cost. The earlier path used a two-second timeout per attempt and different retries. It did not capture a status code for every missing reply. A separate retry of one missing Japanese request succeeded in 1.67 seconds. We cannot attribute all 16 missing replies to 429s or infer the provider's current capacity from these calls.

## How many streams fit?

A streamer producing 10 utterances per minute uses 10 final transcription requests per minute (RPM). One batched translation request to the Worker fans out to one upstream request **per destination**. The [published Qwen limit](https://docs.modelstudio.console.alibabacloud.com/en/model-studio/qwen-audio-3-1-asr-flash) of 600 RPM gives a theoretical 60 such streams before bursts, retries or other traffic. The Worker's own per-user request limit is separate. [OpenRouter's paid model limits](https://openrouter.ai/pricing) depend on the upstream provider. [Additional keys](https://openrouter.ai/docs/api_reference/limits) do not establish extra capacity.

**60 translation RPM is a hypothetical stress case** based on a recollection about Hy-MT2. We did not establish that limit for either model. The table shows mean demand with no margin for retries or bursts.

| Destinations | 1 stream | 3 streams | 6 streams | 12 streams | Streams at 60 RPM |
|---|---:|---:|---:|---:|---:|
| 1 | 10 | 30 | 60 | 120 | 6 |
| 2 | 20 | 60 | 120 | 240 | 3 |
| 3 | 30 | 90 | 180 | 360 | 2 |
| 4 | 40 | 120 | 240 | 480 | 1 |

### Offline 429 simulation

The [simulator](../beta-capacity.mts) runs the [Worker retry policy](../../server/src/translation-retry.ts) on a virtual clock. One shared key, 534 ms successes and 100 ms rejections are explicit assumptions. There was no load test of any live service. The Worker waits for all destinations, so a slow one can delay all four.

| One utterance, four targets | Requests sent | Missing final translations | Group time |
|---|---:|---:|---:|
| All calls succeed | 4 | 0 | 534 ms |
| One transient 429 | 5 | 0 | 1,334 ms |
| All four initially busy, then available | 8 | 0 | 1,868 ms |
| Persistent 429 | 5 | 4 | 900 ms |
| Persistent 429 with Retry-After of 60 s | 4 | 4 | 100 ms |

In a one-minute simulation with evenly spaced utterances, only accepted requests consumed slots in a 60-second rolling window. At three streams and two targets all 60 translations arrived. At three streams and four targets the Worker sent 135 requests including retries, missed 60 of 120 translations and had 15 of 30 groups with no final translation. At six streams and four targets it sent 285 requests and missed 180 of 240 translations. Retrying cannot make up a sustained capacity shortfall.

The Worker respects Retry-After and caps waits and retries. When several targets are rejected together, one pending translation checks for recovery before the others retry. The app keeps available draft translations for missing targets. If no translation exists, it shows the source even in translation-only mode. A missed final translation does not imply a blank caption. For release monitoring, use observed 429s, response time, missing destinations and cost per **delivered** translation together.

## Reproduce without network access

From the repository root, with Python 3.12 or newer and the project's Node version, run

```sh
python3 experiments/english_eval.py --verify
mise exec -- node experiments/beta-capacity.mts 60 10
```

The first command checks the public fixture against the script, including entity identities in every translation. The second takes a translation RPM and utterances per minute per stream. The optional audio and paid-provider paths in [english_eval.py](../english_eval.py) and the ignored Rust test `translate_synthetic_english` are separate. Keep audio and provider responses in the ignored local cache. Do not include credentials or recordings in a report.
