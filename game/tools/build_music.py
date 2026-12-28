#!/usr/bin/env python3
"""Prepare the background music in ../audio/bgm for the page.

usage: build_music.py            (needs ffmpeg and numpy)

TRACKS maps our name to the source file. Names are the scenes in `sound.rs`;
several tunes for one scene take turns: battle, battle_2, battle_3, ...

Loops run on as they are. Songs with an ending start again while their last
notes still ring: the file holds the song up to there, then once more its start
with the ringing mixed in. `list.json` tells the page where to jump back to and
how long one round is; the jump lands on identical sound, so it is not heard.
"""
import json, pathlib, subprocess
import numpy as np

ROOT = pathlib.Path(__file__).resolve().parent.parent
SOURCE = ROOT.parent / "audio/bgm"
OUT = ROOT / "crates/game-client/assets/music"
TRACKS = {
    "village": "bgm_village.ogg", "night": "bgm_night.ogg",
    "base": "bgm_base.wav", "gather": "bgm_gather.wav",
    "battle": "bgm_battle.wav", "battle_2": "bgm_battle_2.ogg", "battle_3": "bgm_battle_3.ogg",
    "battle_4": "bgm_battle_4.ogg", "battle_5": "bgm_battle_5.ogg", "boss": "bgm_boss.ogg",
    "ending_a": "bgm_ending_a.mp3", "ending_b": "bgm_ending_b.mp3", "ending_c": "bgm_ending_c.mp3",
    "goodbye": "bgm_goodbye.mp3", "letter": "bgm_letter.mp3", "morning": "bgm_morning.mp3",
}
RATE, LOUD = 44100, 0.12
SPARE = 0.3  # MP3 shifts everything by a few hundredths of a second
FADED = 0.2  # quieter than this share of the song counts as ringing out


def loudness(x, step):
    return np.array([np.sqrt((x[i:i + step] ** 2).mean()) for i in range(0, len(x) - step, step)])


def main():
    OUT.mkdir(parents=True, exist_ok=True)
    rounds = {}
    for name, file in TRACKS.items():
        raw = subprocess.run(["ffmpeg", "-v", "error", "-i", SOURCE / file, "-ac", "2", "-ar", str(RATE),
                              "-f", "f32le", "-"], check=True, capture_output=True).stdout
        x = np.frombuffer(raw, np.float32).reshape(-1, 2)
        level = np.sqrt((x * x).mean())
        x = x * min(LOUD / level, 0.95 / abs(x).max())
        step, tail = RATE // 20, x[:0]
        now = loudness(x, step) / np.sqrt((x * x).mean())
        if now[-6:].max() < 0.02:  # silent at the end: a song, not a loop
            first = max(0, np.where(now > 0.02)[0][0] - 1) * step
            end = (np.where(now > FADED)[0][-1] + 1) * step
            x, tail = x[first:end], x[end:]
        again = x[:len(tail) + int(SPARE * RATE)].copy()
        again[:len(tail)] += tail
        whole = np.concatenate([x, again]).astype(np.float32)
        subprocess.run(["ffmpeg", "-v", "error", "-y", "-f", "f32le", "-ar", str(RATE), "-ac", "2", "-i", "-",
                        "-b:a", "96k", OUT / f"{name}.mp3"], input=whole.tobytes(), check=True)
        back = (len(again) / RATE) - SPARE / 2
        rounds[name] = [round(back, 5), round(len(x) / RATE, 5)]
        print(f"{name:10} {len(x) / RATE:6.1f}s, rings {len(tail) / RATE:.1f}s, "
              f"peak {abs(whole).max():.2f} rms {np.sqrt((whole * whole).mean()):.3f}")
    (OUT / "list.json").write_text(json.dumps(rounds, indent=1) + "\n")


main()
