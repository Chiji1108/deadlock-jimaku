"""Offline capacity scenarios for term decisions. The assumed QPS is configurable."""
from argparse import ArgumentParser
from collections import Counter
from dataclasses import dataclass
from math import ceil
from statistics import median


@dataclass(frozen=True)
class Scenario:
    streams: int
    utterances: int
    qps: int
    synchronized: bool


def run(s, ok_ms, busy_ms):
    # One request for the whole final sentence, independent of the number of translations.
    # Upper bound on demand, as if every sentence contained a game term.
    buckets = Counter()
    for i in range(s.streams):
        offset = 0 if s.synchronized else i
        for k in range(s.utterances):
            second = (k * s.streams + offset) * 60 // (s.utterances * s.streams)
            buckets[second] += 1
    sent = s.streams * s.utterances
    accepted = sum(min(s.qps, count) for count in buckets.values())
    fallback = sent - accepted
    assert sum(buckets.values()) == sent
    assert accepted <= 60 * s.qps
    latencies = sorted([ok_ms] * accepted + [busy_ms] * fallback)
    return sent, max(buckets.values()), accepted, fallback, median(latencies), latencies[ceil(sent * .95) - 1]


def main():
    parser = ArgumentParser(description=__doc__)
    parser.add_argument("--qps", type=int, default=10)
    parser.add_argument("--utterances", type=int, default=10)
    parser.add_argument("--ok-ms", type=int, default=154)
    parser.add_argument("--busy-ms", type=int, default=100)
    args = parser.parse_args()
    if min(vars(args).values()) <= 0:
        parser.error("All arguments must be positive.")
    print(f"Assumed {args.qps} requests per fixed second, {args.utterances} final sentences/min per stream.")
    print("streams timing sent peak accepted local_fallback median_ms p95_ms")
    for streams in (1, 10, 30, 60, 90, 120):
        for synchronized in (False, True):
            scenario = Scenario(streams, args.utterances, args.qps, synchronized)
            name = "synchronized" if synchronized else "spread"
            print(streams, name, *run(scenario, args.ok_ms, args.busy_ms))
    assert run(Scenario(30, 10, 10, False), 150, 100)[:4] == (300, 5, 300, 0)
    assert run(Scenario(30, 10, 10, True), 150, 100)[:4] == (300, 30, 100, 200)
    assert run(Scenario(90, 10, 10, False), 150, 100)[:4] == (900, 15, 600, 300)


if __name__ == "__main__":
    main()
