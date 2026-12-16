# /// script
# requires-python = ">=3.12"
# dependencies = ["httpx", "websockets"]
# ///
"""アプリにない会社の文字起こしと、渡す用語の違いを、合成音声で比べる（DESIGN.md 3 章、9.7）。
台本・音声・数え方は `crates/core/examples/stt_terms_eval.rs` と同じ（用語を書けたか、文字誤り率）。
MODEL は ElevenLabs の `scribe_v3` などか、OpenRouter の名前（microsoft/mai-transcribe-2.5 など）。
用語は、渡さない（none）、ヒーローの名前だけ（heroes）、辞書の公式名の全部（all）で測る。

usage: uv run stt_terms_eval_api.py MODEL... [--terms none,heroes,all]
  ELEVENLABS_API_KEY か OPENROUTER_API_KEY を使う。結果は results/stt_terms.json に足す（`MODEL+heroes` など）
"""

import json
import os
import sys
import time
from pathlib import Path

import stt_eval_elevenlabs as elevenlabs
import stt_eval_openrouter as openrouter
from stt_eval_gemini import distance, normalize
from stt_eval_openai import load_keywords

HERE = Path(__file__).parent


def transcribe(model: str, wav: Path, terms: list[str]) -> dict:
    """断られたら（回数の上限など）、2 秒待って 3 回までやり直す"""
    for attempt in range(3):
        try:
            if "/" in model:
                return openrouter.transcribe(model, wav.read_bytes(), terms, "audio.wav")
            return elevenlabs.batch(model, wav, os.environ["ELEVENLABS_API_KEY"], elevenlabs.keyterms(terms))
        except Exception as e:
            error = str(e)[:200]
            time.sleep(2)
    return {"text": "", "latency_s": 0, "error": error}


def score(model: str, kind: str, terms: list[str]) -> dict:
    script = json.loads((HERE / "data/stt_script.json").read_text())
    runs, count, edits, length = [], 0, 0, 0
    for voice in sorted(p for p in (HERE / "data/tts").iterdir() if p.is_dir()):
        for i, line in enumerate(script):
            got = transcribe(model, voice / f"{i:03}.wav", terms)
            written = normalize(got["text"])
            accepted = lambda term: [term, *line.get("accept", {}).get(term, [])]
            missed = [t for t in line["terms"] if not any(normalize(s) in written for s in accepted(t))]
            count += len(line["terms"])
            edits += distance(normalize(line["text"]), written)
            length += len(normalize(line["text"]))
            run = {"voice": voice.name, "line": i, "heard": got["text"], "missed": missed, "ms": round(got["latency_s"] * 1000)}
            runs.append(run | ({"error": got["error"]} if "error" in got else {}))
    times = sorted(r["ms"] for r in runs if "error" not in r) or [0]
    summary = {
        "at": int(time.time()),
        "runs": len(runs),
        "model": model,
        "prompt": kind,
        "terms": count,
        "termsWritten": count - sum(len(r["missed"]) for r in runs),
        "characters": length,
        "characterErrors": edits,
        "failed": sum("error" in r for r in runs),
        "medianMs": times[len(times) // 2],
        "p90Ms": times[len(times) * 9 // 10],
    }
    return {"summary": summary, "runs": runs}


def main() -> None:
    args = sys.argv[1:]
    kinds = ["none", "heroes", "all"]
    if "--terms" in args:
        i = args.index("--terms")
        kinds = args[i + 1].split(",")
        del args[i : i + 2]
    terms = {"none": [], "heroes": elevenlabs.hero_names(), "all": load_keywords()}
    path = HERE / "results/stt_terms.json"
    for model in args:
        for kind in kinds:
            result = score(model, kind, terms[kind])
            key = model + ("" if kind == "none" else f"+{kind}")
            print(f"{key}: {json.dumps(result['summary'], ensure_ascii=False)}", flush=True)
            results = json.loads(path.read_text())
            results[key] = result
            path.write_text(json.dumps(results, ensure_ascii=False, indent=1))


if __name__ == "__main__":
    main()
