# /// script
# requires-python = ">=3.12"
# dependencies = ["httpx", "websockets"]
# ///
"""ElevenLabs の音声認識（Scribe v3 と v2。確定と Realtime）の日本語精度を、stt_eval_openai.py と同じ指標で測る。
用語は keyterms で渡す（バッチは 1000 件・50 文字まで、Realtime は v2 が 50 件・20 文字までなのでヒーロー名だけ）。
Realtime は発話の区切りをサーバーの VAD に任せ、確定した文（committed_transcript）をつなげる。
文字誤り率は、句読点などのほか『』の記号も誤りに数える（v3 は固有名詞に付けることがある）。

usage: uv run stt_eval_elevenlabs.py data/sample01.m4a data/sample01.txt [--repeat N]
"""

import asyncio
import base64
import json
import os
import sys
import time
from pathlib import Path
from urllib.parse import urlencode

import httpx
import websockets

from stt_eval_openai import CHUNK_MS, SAMPLE_RATE, cer, load_glossary, load_keywords, load_pcm

REALTIME_MODELS = ["scribe_v3_live", "scribe_v2_realtime"]
BATCH_MODELS = ["scribe_v3", "scribe_v2"]


def keyterms(words: list[str], limit: int = 1000, max_len: int = 50) -> list[str]:
    """keyterms の制限: 文字数、5 語まで、<>{}[]\\ を含まない、件数"""
    ok = [w for w in words if len(w) <= max_len and len(w.split()) <= 5 and not set(w) & set("<>{}[]\\")]
    return ok[:limit]


def hero_names() -> list[str]:
    entities = load_glossary()
    return [e["names"]["ja"] for e in entities.values() if e["kind"] == "hero" and e["names"].get("ja")]


async def realtime(model: str, pcm: bytes, key: str, terms: list[str]) -> dict:
    query = [("model_id", model), ("audio_format", f"pcm_{SAMPLE_RATE}"), ("language_code", "ja"),
             ("commit_strategy", "vad"), ("vad_silence_threshold_secs", "0.75")] + [("keyterms", t) for t in terms]
    url = "wss://api.elevenlabs.io/v1/speech-to-text/realtime?" + urlencode(query)
    t0 = time.monotonic()
    first_partial = None
    committed: list[str] = []
    async with websockets.connect(url, additional_headers={"xi-api-key": key}, max_size=None) as ws:
        chunk = SAMPLE_RATE * 2 * CHUNK_MS // 1000
        done = asyncio.Event()

        async def send():
            for i in range(0, len(pcm), chunk):
                last = i + chunk >= len(pcm)
                await ws.send(json.dumps({"message_type": "input_audio_chunk", "sample_rate": SAMPLE_RATE,
                                          "audio_base_64": base64.b64encode(pcm[i : i + chunk]).decode(),
                                          "commit": last}))
                await asyncio.sleep(CHUNK_MS / 1000)
            done.set()

        sender = asyncio.create_task(send())
        try:
            # 最後の音声を送ったあとの確定（最後の chunk で commit する）で終わり。来なければ 10 秒で諦める
            while True:
                try:
                    raw = await asyncio.wait_for(ws.recv(), timeout=10)
                except (TimeoutError, websockets.ConnectionClosed):
                    break
                e = json.loads(raw)
                kind = e.get("message_type")
                if kind == "partial_transcript" and e.get("text"):
                    first_partial = first_partial or round(time.monotonic() - t0, 2)
                elif kind == "committed_transcript":
                    if e.get("text"):
                        committed.append(e["text"])
                    if done.is_set():
                        break
                elif "error" in e:
                    raise RuntimeError(e)
        finally:
            sender.cancel()
    return {"text": "".join(committed), "segments": len(committed), "first_partial_s": first_partial,
            "total_s": round(time.monotonic() - t0, 2)}


def batch(model: str, audio: Path, key: str, terms: list[str]) -> dict:
    data: dict = {"model_id": model, "language_code": "ja", "tag_audio_events": "false"}
    if terms:
        data["keyterms"] = terms
    t0 = time.monotonic()
    with open(audio, "rb") as f:
        r = httpx.post("https://api.elevenlabs.io/v1/speech-to-text", headers={"xi-api-key": key},
                       data=data, files={"file": (audio.name, f)}, timeout=120)
    if r.is_error:
        raise RuntimeError(f"{r.status_code} {r.text[:300]}")
    return {"text": r.json()["text"], "latency_s": round(time.monotonic() - t0, 2)}


async def main() -> None:
    args = sys.argv[1:]
    repeat = 3
    if "--repeat" in args:
        i = args.index("--repeat")
        repeat = int(args[i + 1])
        del args[i : i + 2]
    audio, ref = Path(args[0]), Path(args[1]).read_text().strip()
    key = os.environ["ELEVENLABS_API_KEY"]
    pcm = load_pcm(audio)
    terms = {"none": [], "heroes": keyterms(hero_names(), limit=50, max_len=20), "all": keyterms(load_keywords())}
    jobs = [(batch, model, kind) for model in BATCH_MODELS for kind in terms]
    jobs += [(realtime, model, kind) for model in REALTIME_MODELS for kind in ("none", "heroes")]
    results: dict[str, list] = {}
    for run, model, kind in jobs:
        runs = results.setdefault(model + ("" if kind == "none" else f"+{kind}"), [])
        for _ in range(repeat):
            try:
                if run is batch:
                    r = await asyncio.to_thread(batch, model, audio, key, terms[kind])
                else:
                    r = await realtime(model, pcm, key, terms[kind])
                r["cer"] = round(cer(ref, r["text"]), 4)
            except Exception as e:
                r = {"text": "", "error": str(e)[:300]}
            runs.append(r)
    out = Path(__file__).parent / "results" / f"{audio.stem}.elevenlabs.json"
    out.write_text(json.dumps(results, ensure_ascii=False, indent=2) + "\n")
    for name, runs in results.items():
        print(f"## {name}")
        for r in runs:
            extra = r.get("error") or {k: v for k, v in r.items() if k != "text"}
            print(f"  {extra}\n  {r['text']}")


if __name__ == "__main__":
    asyncio.run(main())
