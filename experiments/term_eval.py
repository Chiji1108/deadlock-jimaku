"""Verify term decisions and report per-occurrence scores from the saved responses.

python3 experiments/term_eval.py
Uses only the standard library. No microphone, network, game installation or keys.
"""
import json
import math
import re
import statistics
from collections import Counter
from decimal import Decimal
from pathlib import Path

ROOT = Path(__file__).resolve().parent
RATE = Decimal("0.02") / 1_000_000
TRIAL = ("local", "scoreLocal", "all", "auto", "scoreAuto")
RELEASE = ("rules", "local", "auto", "separate", "all")
TAG = re.compile(r"\[([a-z]+:[\w-]+)\|([^\]|]+)\]")


def read(path):
    return json.loads((ROOT / path).read_text(encoding="utf-8"))


def unpack(marked):
    """An ID at the wrong occurrence counts as both a miss and an extra match."""
    raw, start, hits = "", 0, set()
    for match in TAG.finditer(marked):
        raw += marked[start:match.start()]
        ref, word = match.groups()
        hits.add((len(raw), len(raw) + len(word), ref))
        raw += word
        start = match.end()
    raw += marked[start:]
    if "[" in raw or "]" in raw:
        raise ValueError(f"Invalid annotation in {marked!r}")
    return raw, hits


def evaluate(rows, calls, mode):
    scores = Counter()
    durations = []
    for row in rows:
        original, expected = unpack(row["expected"])
        marked = row[mode]
        text, got = unpack(marked["marked"])
        if text != original:
            raise ValueError(f"{row['set']} {row['case']} {mode} changed the caption")
        scores.update(
            exact=int(got == expected),
            tp=len(got & expected),
            fp=len(got - expected),
            fn=len(expected - got),
        )
        key = marked["request"]
        if key is not None:
            call = calls[key]
            if mode in ("rules", "local", "scoreLocal") or key != call["id"] or call["input"] <= 0 or call["ms"] < 0:
                raise ValueError("Invalid provider receipt")
            expected_names = {f"c{i}" for i in range(call["questions"])}
            if not expected_names or set(call["answered"]) != expected_names:
                raise ValueError(f"Incomplete answers for {key}")
            scores.update(tokens=call["input"], questions=call["questions"])
            durations.append(call["ms"])
    scores["calls"] = len(durations)
    scores["usd"] = RATE * scores["tokens"]
    if durations:
        scores["median"] = statistics.median(durations)
        scores["p95"] = sorted(durations)[math.ceil(0.95 * len(durations)) - 1]
    return scores


def verify(filename, policies):
    data = read("results/" + filename)
    fixtures = read("data/english_terms.json")
    extras = {"additional": read("data/english_context_terms.json")}
    if policies == RELEASE:
        extras["followup"] = read("data/english_followup_terms.json")
        extras["unseen"] = read("data/english_unseen_terms.json")
        fixtures["pairs"] = read("data/english_pairs.json")
    for name, examples in extras.items():
        fixtures[name] = [c["expected"] for c in examples]
    transcripts = read("results/english-015.json")["lines"]
    rows, calls = data["rows"], data["calls"]
    if [unpack(line)[0] for line in fixtures["clips"]] != [c["text"] for c in transcripts]:
        raise ValueError("Clip text differs from the cached Qwen transcripts")
    cases = {(group, i): case for group, lines in fixtures.items() for i, case in enumerate(lines)}
    observed = {(r["set"], r["case"]): r["expected"] for r in rows}
    if cases != observed or len(rows) != len(cases):
        raise ValueError("Missing, repeated or changed reference data")
    for r in rows:
        extra = extras.get(r["set"])
        context = extra[r["case"]].get("context", []) if extra else []
        if r.get("context", []) != context:
            raise ValueError("Test context differs from fixture")
        for detail in r["points"]:
            if detail is None:
                continue
            total = sum(value for _, value in detail["signals"])
            band = "game" if total >= 3 else "plain" if total <= -3 else "uncertain"
            if detail["total"] != total or detail["band"] != band:
                raise ValueError("Inconsistent weights or threshold")
    def measured(mode, group):
        return not (group == "unseen" and mode == "separate")

    requested = {r[mode]["request"] for r in rows for mode in policies
                 if measured(mode, r["set"])} - {None}
    if set(calls) != requested:
        raise ValueError("Receipts do not match the requests")
    if unpack("[hero:2|Seven] seven")[1] == unpack("Seven [hero:2|seven]")[1]:
        raise ValueError("Position tracking failed")
    print(filename, data["model"], "build", data["gameBuild"], len(calls), "distinct requests")
    print("group policy exact TP FP FN calls questions tokens USD median_ms p95_ms")
    original = ("clips", "development", "evaluation")
    groups = {name: (name,) for name in fixtures}
    groups.update(original=original, first77=(*original, "additional"))
    if policies == RELEASE:
        groups.update(added40=("followup", "pairs"),
                      first117=tuple(key for key in fixtures if key != "unseen"),
                      combined=tuple(fixtures))
    for name, sets in groups.items():
        group = [r for r in rows if r["set"] in sets]
        for mode in policies:
            if not all(measured(mode, category) for category in sets):
                continue
            s = evaluate(group, calls, mode)
            print(name, mode, f"{s['exact']}/{len(group)}", s["tp"], s["fp"], s["fn"],
                  s["calls"], s["questions"], s["tokens"], f"{s['usd']:.8f}",
                  s.get("median", "-"), s.get("p95", "-"))


def verify_demos():
    data = read("results/global-015.json")
    rows, calls = data["rows"], data["calls"]
    samples = read("../crates/core/src/demo-lines.json")
    cases = {(lang, i) for lang, lines in samples.items() for i in range(len(lines))}
    if len(cases) != len(rows) or cases != {(r["set"], r["case"]) for r in rows}:
        raise ValueError("Missing or repeated demo caption")
    if {r["all"]["request"] for r in rows} - {None} != set(calls):
        raise ValueError("Unexpected demo requests")
    print("global-015.json", data["model"], "build", data["gameBuild"], len(calls), "distinct requests")
    for mode in ("local", "all"):
        s = evaluate(rows, calls, mode)
        print("demos", mode, f"{s['exact']}/{len(rows)}", s["tp"], s["fp"], s["fn"],
              s["calls"], s["questions"], s["tokens"], f"{s['usd']:.8f}",
              s.get("median", "-"), s.get("p95", "-"))


if __name__ == "__main__":
    verify("term-decisions-015.json", TRIAL)
    verify("term-context-015.json", RELEASE)
    verify_demos()
