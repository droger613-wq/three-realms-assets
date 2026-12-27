#!/usr/bin/env python3
"""Makes the grown dragon in the three colours the young one can have.

Reads models/monsters/monster_adult_dragon.glb and writes dragon_grown_red,
_blue and _violet beside it: greens take the new hue, all else stays.
Run: python3 tools/recolor_dragon.py   (needs Pillow)
"""
import colorsys, io, json, struct
from pathlib import Path
from PIL import Image

MODELS = Path(__file__).resolve().parents[2] / "models" / "monsters"
# Hue, saturation and brightness compared with the green one.
COLORS = {"red": (0.012, 1.55, 1.25), "blue": (0.55, 1.05, 1.45), "violet": (0.70, 1.05, 1.15)}


def turn(rgb, hue, more, light):
    h, s, v = colorsys.rgb_to_hsv(*rgb)
    if not (0.28 < h < 0.56 and s > 0.15):
        return rgb
    return colorsys.hsv_to_rgb(hue, min(1.0, s * more), min(1.0, v * light))


def main():
    raw = (MODELS / "monster_adult_dragon.glb").read_bytes()
    size = struct.unpack("<I", raw[12:16])[0]
    body = raw[20 + size + 8:]
    for name, color in COLORS.items():
        doc = json.loads(raw[20:20 + size])
        for m in doc["materials"]:
            pbr = m.get("pbrMetallicRoughness", {})
            if "baseColorFactor" in pbr:
                f = pbr["baseColorFactor"]
                pbr["baseColorFactor"] = [round(c, 4) for c in turn(f[:3], *color)] + f[3:]
        views = doc["bufferViews"]
        chunks = [body[v.get("byteOffset", 0):][:v["byteLength"]] for v in views]
        for image in doc["images"]:
            i = image["bufferView"]
            picture = Image.open(io.BytesIO(chunks[i])).convert("RGB")
            known = {}
            for _, c in picture.getcolors(1 << 20):
                known[c] = tuple(round(x * 255) for x in turn([x / 255 for x in c], *color))
            picture.putdata([known[c] for c in picture.getdata()])
            out = io.BytesIO()
            picture.save(out, "PNG", optimize=True)
            chunks[i] = out.getvalue()
        data = b""
        for v, c in zip(views, chunks):
            v["byteOffset"], v["byteLength"] = len(data), len(c)
            data += c + b"\0" * (-len(c) % 4)
        doc["buffers"][0]["byteLength"] = len(data)
        text = json.dumps(doc, separators=(",", ":")).encode()
        text += b" " * (-len(text) % 4)
        total = 12 + 8 + len(text) + 8 + len(data)
        glb = struct.pack("<4sII", b"glTF", 2, total)
        glb += struct.pack("<I4s", len(text), b"JSON") + text
        glb += struct.pack("<I4s", len(data), b"BIN\0") + data
        (MODELS / f"dragon_grown_{name}.glb").write_bytes(glb)


main()
