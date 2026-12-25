"""Generate shared KayKit-style 512x512 color palette atlas and UV mapping JSON."""
import json
from pathlib import Path
from PIL import Image, ImageDraw

BASE_DIR = Path(__file__).resolve().parent.parent
OUT_DIR = BASE_DIR / "textures"
OUT_DIR.mkdir(parents=True, exist_ok=True)

GRID = 8  # 8x8 swatches = 64 colors (each 64x64 px)
CELL = 64
SIZE = GRID * CELL  # 512x512

SWATCHES = [
    # Row 0: Tiger fur & character tones
    ("tiger_orange",     (224, 128, 46)),
    ("tiger_orange_hi",  (242, 162, 74)),
    ("tiger_orange_dk",  (180, 92, 30)),
    ("tiger_cream",      (246, 228, 194)),
    ("tiger_stripe",     (52, 36, 28)),
    ("tiger_nose",       (214, 108, 108)),
    ("eye_dark",         (38, 28, 24)),
    ("eye_white",        (252, 250, 245)),

    # Row 1: Traveler cloth, scarf & leather
    ("scarf_burgundy",   (168, 56, 62)),
    ("scarf_trim",       (228, 186, 104)),
    ("leather_brown",    (116, 76, 48)),
    ("leather_dk",       (76, 48, 32)),
    ("cloth_green",      (86, 134, 88)),
    ("cloth_cream",      (236, 224, 200)),
    ("bronze_metal",     (154, 120, 74)),
    ("iron_metal",       (122, 130, 140)),

    # Row 2: Slimes & cute cheeks
    ("slime_aqua",       (92, 204, 218)),
    ("slime_aqua_hi",    (168, 238, 246)),
    ("slime_aqua_dk",    (56, 146, 172)),
    ("cheek_pink",       (246, 148, 160)),
    ("sprout_green",     (118, 194, 84)),
    ("sprout_dk",        (72, 138, 56)),
    ("slime_corrupt",    (84, 58, 126)),
    ("slime_corrupt_dk", (52, 34, 84)),

    # Row 3: Crystals (Mana cyan & Black/Corrupted obsidian-magenta)
    ("crystal_obsidian", (46, 34, 62)),
    ("crystal_purple",   (118, 58, 166)),
    ("crystal_magenta",  (228, 76, 196)),
    ("crystal_mag_glow", (255, 136, 232)),
    ("mana_cyan",        (72, 216, 238)),
    ("mana_teal",        (38, 152, 188)),
    ("mana_glow",        (170, 248, 255)),
    ("crystal_base",     (86, 88, 96)),

    # Row 4: Hot spring stones, moss & grass
    ("stone_light",      (162, 158, 150)),
    ("stone_mid",        (124, 122, 118)),
    ("stone_dark",       (86, 86, 84)),
    ("stone_wet",        (74, 84, 88)),
    ("moss_green",       (118, 164, 78)),
    ("moss_dk",          (82, 124, 56)),
    ("grass_warm",       (134, 184, 86)),
    ("grass_shade",      (98, 146, 66)),

    # Row 5: Hot spring wood, bamboo, towel, yuzu & lantern
    ("hinoki_light",     (218, 174, 118)),
    ("hinoki_mid",       (184, 134, 82)),
    ("hinoki_dark",      (132, 92, 54)),
    ("bamboo_green",     (124, 172, 86)),
    ("bamboo_dk",        (86, 128, 58)),
    ("towel_cream",      (248, 240, 224)),
    ("towel_peach",      (240, 182, 142)),
    ("yuzu_gold",        (246, 198, 52)),

    # Row 6: Water, steam, lantern glow & foliage
    ("water_hotspring",  (118, 214, 212)),
    ("water_ripple",     (194, 242, 240)),
    ("steam_white",      (248, 250, 252)),
    ("lantern_glow",     (255, 214, 118)),
    ("lantern_roof",     (96, 68, 52)),
    ("pine_green",       (68, 124, 74)),
    ("pine_hi",          (102, 158, 86)),
    ("dirt_warm",        (162, 124, 88)),

    # Row 7: Extra accents (blossom, amber, slate, rope)
    ("blossom_pink",     (248, 182, 196)),
    ("amber_eye",        (244, 176, 48)),
    ("slate_blue",       (98, 116, 138)),
    ("rope_tan",         (196, 164, 114)),
    ("wood_bark",        (108, 76, 52)),
    ("leaf_autumn",      (226, 134, 64)),
    ("shadow_charcoal",  (42, 42, 48)),
    ("pure_gold",        (244, 198, 66)),
]


def build_palette():
    img = Image.new("RGB", (SIZE, SIZE), (255, 255, 255))
    draw = ImageDraw.Draw(img)
    uv_map = {}

    for idx, (name, rgb) in enumerate(SWATCHES):
        col = idx % GRID
        row = idx // GRID
        x0 = col * CELL
        y0 = row * CELL
        # Slight vertical subtle gradient matching KayKit's stylized feel
        for dy in range(CELL):
            t = dy / (CELL - 1)
            shade = 1.04 - 0.08 * t
            r = max(0, min(255, int(rgb[0] * shade)))
            g = max(0, min(255, int(rgb[1] * shade)))
            b = max(0, min(255, int(rgb[2] * shade)))
            draw.line([(x0, y0 + dy), (x0 + CELL - 1, y0 + dy)], fill=(r, g, b))
        # Blender UV has (0,0) at bottom-left, PIL has (0,0) at top-left
        u = (col + 0.5) / GRID
        v = 1.0 - (row + 0.5) / GRID
        uv_map[name] = [round(u, 5), round(v, 5)]

    png_path = os.path.join(OUT_DIR, "three_realms_palette.png")
    json_path = os.path.join(OUT_DIR, "three_realms_palette_uv.json")
    img.save(png_path)
    with open(json_path, "w", encoding="utf-8") as f:
        json.dump(uv_map, f, indent=2, ensure_ascii=False)
    print(f"Saved palette ({len(SWATCHES)} swatches) -> {png_path}")
    print(f"Saved UV map -> {json_path}")


if __name__ == "__main__":
    build_palette()
