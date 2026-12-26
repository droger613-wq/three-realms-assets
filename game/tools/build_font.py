#!/usr/bin/env python3
"""Rebuild the UI font: Huninn (OFL) reduced to the characters the game shows.

Run after adding text to assets/i18n: pip install fonttools && python3 tools/build_font.py
The font is compiled into the game, and a test fails if any character is missing.
"""
import io, json, pathlib, urllib.request
from fontTools import subset
from fontTools.ttLib import TTFont

ROOT = pathlib.Path(__file__).resolve().parent.parent
ASSETS = ROOT / "crates/game-client/assets"
URL = "https://raw.githubusercontent.com/google/fonts/main/ofl/huninn/Huninn-Regular.ttf"

chars = set("".join(json.loads((ASSETS / "i18n/zh-TW.json").read_text("utf-8")).values()))
chars |= {chr(c) for c in range(32, 127)} | set("，。、！？：；「」（）…—·×＋\u3000")
source = urllib.request.urlopen(URL).read()
full = TTFont(io.BytesIO(source))
missing = sorted(c for c in chars if ord(c) not in full.getBestCmap() and c != "\n")
if missing:
    raise SystemExit(f"Huninn has no glyph for: {''.join(missing)}")
options = subset.Options()
options.layout_features = ["*"]
options.name_IDs = ["*"]
s = subset.Subsetter(options)
s.populate(text="".join(chars))
s.subset(full)
out = ASSETS / "fonts/ui.ttf"
full.save(out)
print(out, out.stat().st_size, "bytes", len(chars), "characters")
