# /// script
# requires-python = ">=3.12"
# dependencies = ["httpx"]
# ///
"""文字起こしの測定に使う音声を、ElevenLabs の音声生成で作る（DESIGN.md 3 章）。
台本（data/stt_script.json）の発話を、声ごとに 1 つずつ WAV（16kHz モノラル）にする。
合成音声ははっきり話すので、ふだんの配信の正確さではなく、用語を書けるかを比べるのに使う。
作ったあと、何本か聞いて、読み違いがないか確かめる。

usage: uv run tts_generate.py [--only N] [--script data/tidy_script.json --out data/tts_tidy]
       uv run tts_generate.py --english  # 英語実況。組み込みの声を 1 つだけ使う
  ELEVENLABS_API_KEY を使う。出力は data/tts/声の名前/000.wav …（リポジトリには入れない）。
  `--script` と `--out` で、ほかの台本（数字と句読点の測定の data/tidy_script.json など）を別のフォルダに作る
"""

import json
import os
import sys
import wave
from pathlib import Path

import httpx

MODEL = "eleven_v4"
# 日本語の話者の声（アカウントの声の一覧にある名前の先頭）。くだけた声、落ち着いた低い声、高い声。
# ライブラリの声なので、API から使うには有料プランが要る
VOICES = {"aya": "Aya", "hijiri": "Hijiri", "kano": "Kano"}
RATE = 16000
HERE = Path(__file__).parent


def main() -> None:
    only = int(sys.argv[sys.argv.index("--only") + 1]) if "--only" in sys.argv else None
    arg = lambda name, default: sys.argv[sys.argv.index(name) + 1] if name in sys.argv else default
    english = "--english" in sys.argv
    language = "en" if english else "ja"
    voices = {"en-will": "Will"} if english else VOICES
    default = "data/english_script.json" if english else "data/stt_script.json"
    lines = json.loads((HERE / arg("--script", default)).read_text())[:only]
    root = HERE / arg("--out", "data/tts")
    if all((root / folder / f"{i:03}.wav").is_file() for folder in voices for i in range(len(lines))):
        print("All clips are cached")
        return
    client = httpx.Client(
        base_url="https://api.elevenlabs.io",
        headers={"xi-api-key": os.environ["ELEVENLABS_API_KEY"]},
        timeout=120,
    )
    params = {"page_size": 100}
    if english:
        params["category"] = "premade"
    listed = client.get("/v2/voices", params=params).raise_for_status().json()["voices"]
    chars = 0
    for folder, name in voices.items():
        voice = next(v["voice_id"] for v in listed if v["name"].startswith(name))
        out = root / folder
        out.mkdir(parents=True, exist_ok=True)
        for i, line in enumerate(lines):
            path = out / f"{i:03}.wav"
            if path.exists():
                continue
            res = client.post(
                f"/v1/text-to-speech/{voice}",
                params={"output_format": f"pcm_{RATE}"},
                json={"text": line["text"], "model_id": MODEL, "language_code": language},
            )
            if res.status_code != 200:
                sys.exit(f"{folder} {i}: HTTP {res.status_code}")
            with wave.open(str(path), "wb") as wav:
                wav.setnchannels(1)
                wav.setsampwidth(2)
                wav.setframerate(RATE)
                wav.writeframes(res.content)
            chars += len(line["text"])
        print(f"{folder}: {len(lines)} lines")
    print(f"generated {chars} characters")


if __name__ == "__main__":
    main()
