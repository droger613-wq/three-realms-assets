#!/usr/bin/env python3
"""Rebuild the UI font: Huninn (OFL) reduced to the characters the game shows
plus everyday characters for player names.

Run after adding text to assets/i18n: pip install fonttools && python3 tools/build_font.py
The font is compiled into the game, and a test fails if any character is missing.
"""
import io, json, pathlib, urllib.request
from fontTools import subset
from fontTools.ttLib import TTFont

ROOT = pathlib.Path(__file__).resolve().parent.parent
ASSETS = ROOT / "crates/game-client/assets"
URL = "https://raw.githubusercontent.com/google/fonts/main/ofl/huninn/Huninn-Regular.ttf"

chars = set()
for texts in sorted((ASSETS / "i18n").glob("*.json")):
    chars |= set("".join(json.loads(texts.read_text("utf-8")).values()))
chars |= {chr(c) for c in range(32, 127)} | set("，。、！？：；「」（）…—·×＋\u3000")
# Players type their own name: cover the 5401 everyday characters (Big5 level 1).
typed = {bytes([hi, lo]) for hi in range(0xA4, 0xC7) for lo in [*range(0x40, 0x7F), *range(0xA1, 0xFF)]}
common = {b.decode("big5", "ignore") for b in typed if b <= b"\xc6\x7e"}
source = urllib.request.urlopen(URL).read()
full = TTFont(io.BytesIO(source))
missing = sorted(c for c in chars if ord(c) not in full.getBestCmap() and c != "\n")
if missing:
    raise SystemExit(f"Huninn has no glyph for: {''.join(missing)}")
chars |= {c for c in common if c and ord(c) in full.getBestCmap()}
options = subset.Options()
options.layout_features = ["*"]
options.name_IDs = ["*"]
s = subset.Subsetter(options)
s.populate(text="".join(chars))
s.subset(full)
out = ASSETS / "fonts/ui.ttf"
full.save(out)
print(out, out.stat().st_size, "bytes", len(chars), "characters")
