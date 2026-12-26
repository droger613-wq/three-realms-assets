#!/usr/bin/env python3
"""Build the game's sound effects from Kenney's CC0 packs (kenney.nl).

usage: build_sounds.py <folder holding the unpacked packs>

Every source is searched by file name, levelled to the same loudness and saved
as a small mono MP3 (Safari on older iPhones cannot play the original OGG).
Needs ffmpeg and numpy.
"""
import pathlib, subprocess, sys
import numpy as np

OUT = pathlib.Path(__file__).resolve().parent.parent / "crates/game-client/assets/sounds"
RATE = 44100
# our name -> file in the packs
SOUNDS = {
    # interface: Interface Sounds, RPG Audio
    "click": "select_002", "error": "error_004", "ok": "confirmation_001",
    "open": "book_open", "close": "book_close", "page": "book_flip_2",
    "coins": "handle_coins", "door": "door_open_1", "pot": "metal_pot_1",
    "build": "impactPlank_medium_000", "step": "footstep_concrete_000",
    # tunes: Music Jingles
    "win": "jingles_STEEL02", "lose": "jingles_PIZZA14", "level": "jingles_PIZZA10",
    # orb board
    "swap": "drop_002", "pop": "glass_001",
    # fights and harvest: Impact Sounds, RPG Audio
    "draw": "draw_knife_1", "swing": "knife_slice", "hit": "impactGeneric_light_000",
    "hurt": "impactPunch_medium_001", "calm": "drop_leather", "pickup": "drop_004",
    "grass": "footstep_grass_001", "chop": "chop", "mine": "impactMining_000",
    # skills: Digital Audio, Impact Sounds, RPG Audio
    "fire": "impactPunch_heavy_000", "wood": "phaseJump2", "water": "pepSound3",
    "earth": "impactSoft_heavy_000", "light": "impactGlass_medium_000",
    "dark": "lowDown", "wind": "cloth_3",
}


def main():
    packs = pathlib.Path(sys.argv[1])
    files = {f.stem: f for f in sorted(packs.rglob("*")) if f.suffix in (".ogg", ".wav")}
    OUT.mkdir(parents=True, exist_ok=True)
    for name, source in SOUNDS.items():
        raw = subprocess.run(["ffmpeg", "-v", "error", "-i", files[source], "-ac", "1", "-ar", str(RATE),
                              "-f", "f32le", "-"], check=True, capture_output=True).stdout
        x = np.frombuffer(raw, np.float32).copy()
        # Cut silence off both ends so a sound starts with the action.
        loud = np.where(abs(x) > abs(x).max() * 0.01)[0]
        x = x[max(0, loud[0] - 64):loud[-1] + 64]
        # Loudest 50 ms at the same level, peaks kept below clipping.
        n = min(RATE // 20, len(x))
        power = np.convolve(x * x, np.ones(n) / n, "valid").max() ** 0.5
        x *= min(0.2 / power, 0.9 / abs(x).max())
        fade = min(400, len(x) // 4)
        x[-fade:] *= np.linspace(1, 0, fade)
        subprocess.run(["ffmpeg", "-v", "error", "-y", "-f", "f32le", "-ar", str(RATE), "-ac", "1", "-i", "-",
                        "-b:a", "80k", OUT / f"{name}.mp3"], input=x.astype(np.float32).tobytes(), check=True)
        print(f"{name:7} {source:24} {len(x) / RATE:.2f}s rms {power:.2f}")


main()
