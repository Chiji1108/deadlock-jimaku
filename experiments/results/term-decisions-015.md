# English game term decisions in 0.15

**Recommended checks all eligible matches in a final caption.** On 32 new English sentences written after freezing the decision policy, Perplexity Decider V1.2 got every occurrence right in 31. Restricting checks to ambiguous matches got 24 right. Local scoring got 18 right. The broader policy cost an estimated $0.00016860 for all 32 sentences. Its median request took 154 ms.

These are deliberately difficult examples. A live stream can contain accents, overlapping voices, noise and names outside the dictionary. Only five of the 149 inputs came from speech recognition. An English accuracy estimate from real streamers would need a separate, consented sample.

## What ships

- The PC finds candidate spans in the speaking language. Interim captions, Chrome mode and this screen's free sentence test use local decisions. The test can download a missing game dictionary. The sentence and optional previous captions stay on the device.
- Explicit conditions win in list order. Profile names and custom terms also resolve locally. In Recommended, the remaining candidates in a final caption go into **one request shared by all translations**. A caption without eligible candidates costs no decision request. The app considers up to 40 candidates for AI review per caption.
- A valid AI answer can overturn a local guess in either direction. A plain-text decision keeps the words in the transcript. Missing or invalid answers use the local result at those positions. If the service is busy, the app uses the local result for that caption and continues without switching models.
- For two English occurrences of the same unambiguous dictionary name, one question offers four answers, first only, second only, both, or neither. Three or more occurrences, competing IDs and approximate matches get separate questions in the same request. A user rule can settle just one occurrence.
- Glossary shows a local explanation, optional scoring details and the current interim and final methods. The latest completed on-stream result is labeled separately. The user can limit AI to ambiguous matches or switch it off.

## Method

On December 20, 2026, [the beta model list](https://api.jimaku.deadlock.jp/v2/models) identified Perplexity Decider V1.2 for `decide`. We used the app's question builder and called the [Decisions API](https://docs.perplexity.ai/docs/decisions/quickstart) directly with `pplx-decider-v1.2`. Requests ran serially with a pause of at least 1.25 seconds before each new call. Identical requests reused their first response. Timings cover the direct HTTP request through reading the JSON. They exclude the pause, local matching, transcription, the beta relay, translation and OBS. The p95 is the nearest rank.

The test used public game build 6915 and bundled vocabulary, with no personal data, profile or custom rules. We preserved the input spellings to isolate term decisions. The expected annotation specifies **the exact start and end and the game ID**. Picking the wrong occurrence of the right word counts as both an extra and a miss. An exact sentence has neither. Each policy is priced as if run alone, using actual input token counts and the [published $0.02 per million input tokens](https://docs.perplexity.ai/docs/getting-started/pricing#decisions-api-pricing). Output is free. These figures are estimates before any credits or billing rounding.

| Inputs | Purpose |
|---|---|
| [5 cached transcripts, 18 development and 22 initial evaluation cases](../data/english_terms.json) | Verbatim Qwen results and short controls, including time, temperature, names and everyday phrases |
| [32 context cases](../data/english_context_terms.json) | Development of the local scores and wording of the AI questions |
| [24 follow-ups](../data/english_followup_terms.json) | Checked the revised prompt and exposed errors with repeated names |
| [16 balanced pairs](../data/english_pairs.json) | Compared the two question formats with four examples of each possible answer |
| [32 new sentences](../data/english_unseen_terms.json) | Evaluated once with frozen prompts, weights and reference annotations, including ordinary uses of item names and three repetitions |

## Results on the 32 new sentences

| Policy | Exact sentences | Correct hits | Extras | Misses | Calls | Questions | Input tokens | USD | Median / p95 ms |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| Dictionary and exceptions | 16/32 | 28 | 17 | 1 | 0 | 0 | 0 | 0 | — |
| Local score | 18/32 | 29 | 15 | 0 | 0 | 0 | 0 | 0 | — |
| AI on ambiguous matches | 24/32 | 27 | 6 | 2 | 19 | 23 | 4,339 | 0.00008678 | 148 / 462 |
| AI on all eligible matches | 31/32 | 28 | 0 | 1 | 32 | 50 | 8,430 | 0.00016860 | 153.5 / 290 |

The ambiguous-only policy left ordinary uses of “lucky shot”, “return fire”, “knockdown”, “calico” and “the doorman” marked as game terms. Checking all candidates fixed those. In “Silver's out, Pocket's in, and we still have seven.” both AI policies missed the last hero. The local score kept all three. A streamer can use a condition covering that specific phrase. The small number of requests makes p95 sensitive to one slow response.

## All 149 examples, including development

| Policy | Exact sentences | Correct hits | Extras | Misses | Calls | Questions | Input tokens | USD | Median / p95 ms |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| Dictionary and exceptions | 93/149 | 113 | 53 | 9 | 0 | 0 | 0 | 0 | — |
| Local score | 112/149 | 118 | 37 | 4 | 0 | 0 | 0 | 0 | — |
| AI on ambiguous matches | 135/149 | 115 | 7 | 7 | 93 | 103 | 19,834 | 0.00039668 | 151 / 211 |
| AI on all eligible matches | 148/149 | 121 | 0 | 1 | 146 | 184 | 34,706 | 0.00069412 | 154 / 222 |

The broader policy added 53 calls and about $0.00030 for the corpus. It resolved 13 more whole sentences correctly. The [saved measurements](term-context-015.json) include 214 distinct calls across these policies and the separate-question comparison. The entire experiment, including discarded prompts and the [earlier 77-case trial](term-decisions-015.json), used 312 distinct successful requests and 73,773 reported input tokens, about $0.00147546. There was no new audio generation or ASR charge for this evaluation.

### Why use scores locally?

The initial [rules](../../crates/core/src/terms/rules.rs) got 49 of the first 77 sentences right. The first local score got 57 and the revised score got 65. On the 32 subsequent unseen sentences the gain was two. The score is useful for interim captions, Chrome, outage fallback and explaining decisions. It is too permissive on some names to be the default gate for AI.

The [local evidence](../../crates/core/src/terms/evidence.rs) assigns +3 for a name or −1 for a similar sound, −2 for common names, −3 for competing IDs, +3 for gameplay language, +1 for a nearby match and +2 for a recent mention in the last two captions. A built-in exception or everyday context subtracts 5. Strong unit or quantity patterns skip the nearby and recent bonuses. Positive totals favor a game term, negative totals favor ordinary words, and zero uses the original local rule. Scores from −2 to +2 count as ambiguous. These weights are heuristic. They do not represent probabilities.

On an Apple M5 Pro in a release build, 100 warm passes through the original 45 examples took a median 2.25 μs per sentence with exceptions alone and 2.79 μs with scores. The p95 values were 6.25 and 6.08 μs. These timings cover lookup and evaluation with no prior captions. They exclude loading the dictionary and UI work.

### Why pair two occurrences?

On the first 117 sentences, asking a separate question per occurrence got 114 right with 3 misses. Pairing two occurrences of a name got 117 right. Both formats used 114 requests. Pairing reduced questions from 166 to 134 and input from 27,568 to 26,276 tokens. Median / p95 fell from 155.5 / 235 ms to 154 / 222 ms. Both got all 16 balanced pairs right. Examples corrected by pairing included “Stay with Pocket, I need to empty my pocket.” and “Kelvin just saved me. Anyway, try 4200 kelvin.” In “Seven is down for seven seconds.” only the first occurrence names a hero.

### Five actual Qwen transcripts

All four policies identified all nine game terms without marking the microphone check. The broad policy made 4 requests, 9 questions, 1,315 tokens, $0.00002630, median 160 ms and p95 229 ms. The selective one made 1 request, 2 questions, 296 tokens, $0.00000592, 165 ms. Combining the broad policy with [Qwen and four Gemma translations](english-015.md) gives about $0.00031059 for five short lines. These stages were measured independently with the same transcripts.

## Capacity and failures

No live load test was run. For 215 responses with numeric rate headers, the observed limit was 10, remaining was 8 or 9, and the reported reset time was approximately −0.075 to +0.936 seconds relative to the local clock. Rounding and clock skew affect this calculation. The [provider's rate limit guide](https://docs.perplexity.ai/docs/admin/rate-limits-usage-tiers) does not establish a guaranteed Decisions quota for the production account. Check the real account before setting capacity targets.

The [offline model](../decision_capacity.py) assumes **10 requests per fixed second** for illustration. Each streamer has 10 eligible final captions per minute. With the five-clip mix that would be 8 eligible per minute. The table assumes all 10 need a check and excludes simultaneous Japanese reading requests or other clients sharing that quota.

| Concurrent streams | Decision RPM | Spread peak/s | Local fallbacks/min, spread | Local fallbacks/min, synchronized | Translation RPM for 4 targets |
|---|---:|---:|---:|---:|---:|
| 10 | 100 | 2 | 0 | 0 | 400 |
| 30 | 300 | 5 | 0 | 200 | 1,200 |
| 60 | 600 | 10 | 0 | 500 | 2,400 |
| 90 | 900 | 15 | 300 | 800 | 3,600 |

A [mock Worker](../../server/src/index.test.ts) returned busy on the first provider 429 even with two keys and Retry-After of 60 seconds. A [loopback client test](../../crates/core/src/finish/term_tests.rs) confirmed one request, preserved text and local marks. At an assumed 100 ms to receive the rejection, this adds 100 ms before moving on, with no further decision wait or dropped source captions. A stalled upstream has a 2-second Worker timeout and a 3-second client timeout. Translation has [different limits and retry behavior](english-015.md#offline-429-simulation). No live 429 latency was inferred.

## Scope and reproduction

This comparison covers **English only**. Earlier Japanese measurements use a different dataset. A [separate check of 29 languages](global-015.md) used two clear game names per language and one sentence without a match. All 58 direct Decider requests kept the expected name. The 29 controls required no API call. The local dictionary now handles a short list of Korean particles as well as Japanese readings and English word boundaries. Russian inflections, combinations of particles and segmentation without spaces need further linguistic testing. Some game locales only supply English names.

Run the following offline from the repository root. The Rust replay uses a [small subset of public names](../data/english_game_6915.json) and the saved model answers. The Python report validates the input, exact positions, totals, responses, prices and timings.

```sh
python3 experiments/term_eval.py
python3 experiments/decision_capacity.py --qps 10 --utterances 10
mise exec -- cargo test -p overlays-core replay_saved_english
mise exec -- cargo test -p overlays-core multilingual_tests
mise exec -- cargo test -p overlays-core finish::term_tests
mise exec -- pnpm --dir server test
```

For a fresh timing run, set `JIMAKU_EVAL_GLOSSARY` to an unmodified public `assets/v11/BUILD/glossary.json` and run `mise exec -- cargo test --release -p overlays-core local_term_timing -- --ignored --nocapture`. The optional ignored test `compare_english_decisions` uses the same file and an ignored cache in `experiments/data/tts/decisions/`. Stage `JIMAKU_EVAL_STAGE=dry` counts cache misses, and `release` evaluates all groups. It refuses uncached calls unless the operator sets `JIMAKU_DECIDER_BILLING=enabled` and provides `PERPLEXITY_API_KEY`. Keep the keys, raw responses and audio outside version control.
