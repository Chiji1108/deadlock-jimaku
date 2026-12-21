# /// script
# requires-python = ">=3.12"
# dependencies = ["httpx"]
# ///
"""Replay the five synthetic English lines. No network requests unless --qwen is set.

python3 experiments/english_eval.py --verify  # committed snapshot only
uv run experiments/tts_generate.py --english
uv run experiments/english_eval.py --wav /tmp/english.wav
uv run experiments/english_eval.py --results events.jsonl
uv run experiments/english_eval.py --snapshot /tmp/english.json  # cached data only
uv run experiments/english_eval.py --qwen --glossary /path/to/assets/v11/BUILD/glossary.json
"""

import argparse
import hashlib
import json
import re
from statistics import mean, median
import wave
from pathlib import Path

DATA = Path(__file__).parent / "data"
CLIPS = DATA / "tts/en-will"
SCRIPT = json.loads((DATA / "english_script.json").read_text())
RATE = 16000
TARGETS = ["ja", "ru", "zh-Hans", "es"]


def keywords(glossary: Path) -> list[str]:
    """Mirror the default app order. Never send people, custom terms or settings."""
    entities = json.loads(glossary.read_text())["entities"]
    names = {
        key: e["names"]["en"]
        for key, e in entities.items()
        if re.fullmatch(r"(hero|term|item|ability):[0-9]+", key) and e["names"].get("en")
    }
    vocabulary = (DATA.parents[1] / "crates/core/src/vocabulary.rs").read_text()
    standard = vocabulary.split("const STANDARD:", 1)[1].split("];", 1)[0]
    for key, label in re.findall(r'\("(\w+)", "([^"]+)",', standard):
        names[f"term:{key}"] = label
    return list(dict.fromkeys(
        names[key] for kind in ("hero", "term", "item", "ability")
        for key in sorted(names) if key.startswith(kind + ":")
    ))


def audio(path: Path) -> bytes:
    with wave.open(str(path), "rb") as f:
        if (f.getframerate(), f.getnchannels(), f.getsampwidth()) != (RATE, 1, 2):
            raise ValueError(f"Expected 16 kHz 16-bit mono WAV: {path}")
        return f.readframes(f.getnframes())


def combine(paths: list[Path], output: Path) -> None:
    with wave.open(str(output), "wb") as f:
        f.setnchannels(1)
        f.setsampwidth(2)
        f.setframerate(RATE)
        silence = bytes(2 * RATE)
        f.writeframes(silence)
        f.writeframes(bytes(3 * RATE).join(map(audio, paths)))
        f.writeframes(silence)


def transcribe(path: Path, hints: list[str]) -> dict:
    """Commit the result after every request. Refuse to silently re-bill a changed test."""
    from stt_eval_xai_qwen import QWEN_AUDIO, qwen_audio

    wav = path.read_bytes()
    key = hashlib.sha256(wav + json.dumps([QWEN_AUDIO, "en", hints]).encode()).hexdigest()
    dest = path.with_name(f"qwen-{path.stem}.json")
    if dest.exists():
        cached = json.loads(dest.read_text())
        if cached["key"] != key:
            raise ValueError(f"Inputs changed. Move {dest} before requesting a new transcription.")
        return cached
    with dest.open("x") as f:
        result = qwen_audio(wav, hints, language="en", audio_format="wav")
        result["usage"] = {k: result["usage"].get(k, 0) for k in ("input_tokens", "output_tokens")}
        result["key"] = key
        json.dump(result, f, indent=2)
        return result


def words(text: str) -> list[str]:
    return re.findall(r"[a-z0-9]+(?:'[a-z]+)?", text.lower().replace("&", " and ").replace("’", "'"))


def edits(ref: list[str], hyp: list[str]) -> int:
    prev = list(range(len(hyp) + 1))
    for i, word in enumerate(ref, 1):
        row = [i]
        for j, other in enumerate(hyp, 1):
            row.append(min(prev[j] + 1, row[-1] + 1, prev[j - 1] + (word != other)))
        prev = row
    return prev[-1]


def report(lines: list[dict]) -> None:
    if len(lines) != len(SCRIPT):
        raise ValueError(f"Expected {len(SCRIPT)} transcripts, got {len(lines)}")
    errors = count = found = total = 0
    for i, row in enumerate(lines):
        ref = SCRIPT[i]
        expected = words(ref["text"])
        actual = words(row["text"])
        errors += edits(expected, actual)
        count += len(expected)
        total += len(ref["terms"])
        missing = [term for term in ref["terms"] if f" {' '.join(words(term))} " not in f" {' '.join(actual)} "]
        found += len(ref["terms"]) - len(missing)
        print(f"{i}: {row['text']}", f"missing {missing}" if missing else "")
    print(f"WER {errors}/{count} ({errors / count:.1%}) | exact terms {found}/{total}")


def refs(tokens: list[dict]) -> list[str]:
    return sorted(t["ref"] for t in tokens if t["t"] == "entity")


def verify() -> None:
    """Check the public artifact against IDs from the script without audio, services or keys."""
    result = json.loads((DATA.parent / "results/english-015.json").read_text())
    rows = result["lines"]
    report(rows)
    times = []
    count = 0
    for i, row in enumerate(rows):
        ids = sorted(SCRIPT[i]["terms"].values())
        for lang in ["source", *TARGETS]:
            text = row["source"] if lang == "source" else row["translations"][lang]
            if not text.strip() or sorted(re.findall(r"\[([^\]]+)\]", text)) != ids:
                raise ValueError(f"Missing text or incorrect references on line {i} in {lang}")
        if set(row["matched"]) != set(TARGETS) or set(row["translationMs"]) != set(TARGETS):
            raise ValueError(f"Incorrect destinations on line {i}")
        count += len(ids)
        times.extend(row["translationMs"].values())
    metrics = result["metrics"]
    if metrics["matched"] != len(times) or metrics["translationMedianMs"] != median(times):
        raise ValueError("Incorrect aggregate translation metrics")
    print(f"{count} source entities, {count * len(TARGETS)} translated entities, {len(times)} translations verified")


def app_results(path: Path) -> None:
    segments = {}
    for event in map(json.loads, path.read_text().splitlines()):
        if event["type"] == "segment.upsert" and event["segment"]["stage"] == "enriched":
            segment = event["segment"]
            segments[segment["id"]] = segment
    lines = list(segments.values())
    report(lines)
    languages = sorted({lang for row in lines for lang in row["enriched"]["translations"]})
    for i, row in enumerate(lines):
        content = row["enriched"]
        source = refs(content["source"])
        print(f"{i}: {source}")
        if source != sorted(SCRIPT[i]["terms"].values()):
            print("  unexpected highlighted terms")
        for lang in languages:
            if lang not in content["translations"] or refs(content["translations"][lang]) != source:
                print(f"  missing translation or changed terms: {lang}")
    print("Translation languages:", ", ".join(languages))


def snapshot(dest: Path, paths: list[Path]) -> None:
    """Export only synthetic transcripts, term IDs and measurements. Never copy provider metadata."""
    rows = []
    stt_cost = 0.0
    last_tokens = 0
    last_cost = 0.0
    times = []

    def render(tokens):
        return "".join(t["text"] if t["t"] == "text" else f'[{t["ref"]}]' for t in tokens)

    for i, path in enumerate(paths):
        stt = json.loads(path.with_name(f"qwen-{i:03}.json").read_text())
        mt = json.loads(path.with_name(f"gemma-4-26b-{i:03}.json").read_text())
        usage = mt["sessionUsage"]
        if usage["unpriced"] or usage["tokens"] <= last_tokens or usage["usd"] < last_cost:
            raise ValueError("Use one complete session. Per-session counters cannot be added across restarts.")
        last_tokens, last_cost = usage["tokens"], usage["usd"]
        stt_cost += stt["usd"]
        terms = refs(mt["source"])
        if terms != sorted(SCRIPT[i]["terms"].values()):
            raise ValueError(f"Review references in line {i}")
        if set(mt["latencyMs"]) != set(TARGETS):
            raise ValueError("Missing latency measurements")
        times.extend(mt["latencyMs"].values())
        translations = mt["translations"]
        retained = [lang for lang in TARGETS if translations.get(lang) and refs(translations[lang]) == terms]
        rows.append({
            "text": stt["text"].strip(),
            "sttMs": round(stt["latency_s"] * 1000),
            "source": render(mt["source"]),
            "translations": {lang: render(tokens) for lang, tokens in translations.items()},
            "translationMs": mt["latencyMs"],
            "matched": retained,
        })
    report(rows)
    total = {
        "seconds": round(sum(len(audio(p)) for p in paths) / (RATE * 2), 2),
        "sttMeanMs": round(mean(row["sttMs"] for row in rows)),
        "sttEstimatedUsd": round(stt_cost, 12),
        "translationTokens": last_tokens,
        "translationUsd": round(last_cost, 12),
        "translationMedianMs": median(times),
        "translationMinMs": min(times),
        "translationMaxMs": max(times),
        "matched": sum(len(row["matched"]) for row in rows),
    }
    print(total)
    dest.write_text(json.dumps({"metrics": total, "lines": rows}, ensure_ascii=False, indent=2) + "\n")


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--verify", action="store_true", help="Verify the committed snapshot offline")
    parser.add_argument("--wav", type=Path)
    parser.add_argument("--results", type=Path)
    parser.add_argument("--snapshot", type=Path, help="Export a redacted Qwen and Gemma run from the cache")
    parser.add_argument("--qwen", action="store_true")
    parser.add_argument("--glossary", type=Path)
    args = parser.parse_args()
    paths = [CLIPS / f"{i:03}.wav" for i in range(len(SCRIPT))]
    if args.verify:
        verify()
    if args.wav:
        combine(paths, args.wav)
    if args.results:
        app_results(args.results)
    if args.qwen:
        if not args.glossary:
            parser.error("--qwen needs --glossary")
        hints = keywords(args.glossary)
        seconds = sum(len(audio(path)) for path in paths) / (RATE * 2)
        rows = [transcribe(path, hints) for path in paths]
        report(rows)
        print(f"{seconds:.2f}s audio | request durations:", [row["latency_s"] for row in rows])
        for k in ("input_tokens", "output_tokens"):
            print(k, sum(row["usage"][k] for row in rows))
        usd = sum(row["usd"] for row in rows)
        print(f"Estimated STT USD {usd:.7f} (USD {usd * 3600 / seconds:.4f}/audio hour at this clip length)")
    if args.snapshot:
        snapshot(args.snapshot, paths)
    if not (args.verify or args.wav or args.results or args.qwen or args.snapshot):
        parser.print_help()


if __name__ == "__main__":
    main()
