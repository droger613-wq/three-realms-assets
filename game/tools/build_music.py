#!/usr/bin/env python3
"""Prepare the background music in ../audio/bgm for the page.

usage: build_music.py            (needs ffmpeg and numpy)

bgm_<scene>.<wav|mp3|ogg|flac|m4a> becomes assets/music/<scene>.mp3. Scenes are
listed in `sound.rs`. Several files for one scene take turns: bgm_battle.wav,
bgm_battle_2.wav, ... Only names in USED are built.

MP3 adds silence at both ends, so the start is repeated after the end and the
end before the start; the page then loops any stretch of exactly the track's
length and the seam cannot be heard. `list.json` holds those lengths.
"""
import json, pathlib, subprocess
import numpy as np

ROOT = pathlib.Path(__file__).resolve().parent.parent
SOURCE = ROOT.parent / "audio/bgm"
OUT = ROOT / "crates/game-client/assets/music"
USED = ["base", "gather", "battle"]
RATE, EDGE, LOUD = 44100, 0.3, 0.12


def main():
    OUT.mkdir(parents=True, exist_ok=True)
    lengths = {}
    for name in USED:
        [source] = [f for f in SOURCE.glob(f"bgm_{name}.*")]
        raw = subprocess.run(["ffmpeg", "-v", "error", "-i", source, "-ac", "2", "-ar", str(RATE),
                              "-f", "f32le", "-"], check=True, capture_output=True).stdout
        x = np.frombuffer(raw, np.float32).reshape(-1, 2)
        x = x * min(LOUD / np.sqrt((x * x).mean()), 0.95 / abs(x).max())
        n = int(EDGE * RATE)
        padded = np.concatenate([x[-n:], x, x[:n]]).astype(np.float32)
        subprocess.run(["ffmpeg", "-v", "error", "-y", "-f", "f32le", "-ar", str(RATE), "-ac", "2", "-i", "-",
                        "-b:a", "96k", OUT / f"{name}.mp3"], input=padded.tobytes(), check=True)
        lengths[name] = round(len(x) / RATE, 5)
        print(f"{name:10} {lengths[name]:.1f}s")
    (OUT / "list.json").write_text(json.dumps(lengths, indent=1) + "\n")


main()
