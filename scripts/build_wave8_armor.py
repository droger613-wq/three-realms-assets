"""Build Wave 8 Elemental Armor Pack (models/armor/):
- 4 armor slots: helm, chest, pauldron, boots
- 7 elements: wind, fire, water, wood, earth, light, dark
= 28 armor GLBs with distinct elemental colors, emissive accents & silhouettes!
Saves blend/wave8_armor_elem.blend and previews/wave8_armor_7elem.png.
"""
import math
from pathlib import Path
import sys

import bpy

BASE_DIR = Path(__file__).resolve().parent.parent
sys.path.insert(0, str(BASE_DIR / "scripts"))
import render_utils as ru
import char_kitbash_utils as ck
import art_char_helpers as ah
import build_art_buildings_set1 as b1
import build_wave8_weapons as w8

OUT_DIR = BASE_DIR / "models" / "armor"
OUT_BLEND = BASE_DIR / "blend" / "wave8_armor_elem.blend"
OUT_PREV = BASE_DIR / "previews" / "wave8_armor_7elem.png"
for d in (OUT_DIR, OUT_BLEND.parent, OUT_PREV.parent):
    d.mkdir(parents=True, exist_ok=True)


def _build_armor(slot, elem_key):
    bpy.ops.wm.read_factory_settings(use_empty=True)
    m = w8._mats(elem_key)
    p = []
    if slot == "helm":
        p = [
            b1.add_sph("HDome", 0.44, (0, 0, 0.44), (1.02, 1.06, 0.96), swatch=None, mat=m["prim"], seg=10, ring=6),
            b1.add_box("HVisor", (0.64, 0.34, 0.14), (0, -0.34, 0.42), swatch=None, mat=m["metal"], bevel=0.02),
            b1.add_box("HTrim", (0.14, 0.88, 0.18), (0, 0.0, 0.84), swatch=None, mat=m["sec"], bevel=0.015),
        ]
        p.extend(w8._elem_crest(elem_key, (0, 0.0, 0.90), 1.05, m))
    elif slot == "chest":
        p = [
            b1.add_box("CTorso", (0.76, 0.46, 0.78), (0, 0, 0.48), swatch=None, mat=m["prim"], bevel=0.04),
            b1.add_box("CBelt", (0.80, 0.50, 0.14), (0, 0, 0.14), swatch=None, mat=m["metal"], bevel=0.02),
            b1.add_box("CBuckle", (0.20, 0.12, 0.16), (0, -0.26, 0.14), swatch=None, mat=m["sec"], bevel=0.015),
            b1.add_sph("CCore", 0.14, (0, -0.24, 0.58), (1.0, 0.55, 1.0), swatch=None, mat=m["glow"], seg=7, ring=4),
        ]
        p.extend(w8._elem_crest(elem_key, (0, 0.24, 0.68), 1.0, m))
    elif slot == "pauldron":
        for s in (-1, 1):
            p.extend([
                b1.add_sph(f"PSh_{s}", 0.32, (s * 0.42, 0, 0.32), (1.05, 1.12, 0.82), swatch=None, mat=m["prim"], seg=9, ring=5),
                b1.add_box(f"PRim_{s}", (0.14, 0.62, 0.14), (s * 0.64, 0, 0.20), (0, math.radians(s * 24), 0), swatch=None, mat=m["metal"], bevel=0.02),
            ])
        p.extend(w8._elem_crest(elem_key, (0.48, 0, 0.56), 0.78, m))
        p.extend(w8._elem_crest(elem_key, (-0.48, 0, 0.56), 0.78, m))
    elif slot == "boots":
        for s in (-1, 1):
            p.extend([
                b1.add_box(f"BCuff_{s}", (0.28, 0.28, 0.42), (s * 0.22, 0, 0.32), swatch=None, mat=m["prim"], bevel=0.025),
                b1.add_box(f"BFoot_{s}", (0.28, 0.44, 0.18), (s * 0.22, -0.10, 0.09), swatch=None, mat=m["metal"], bevel=0.02),
                b1.add_box(f"BTrim_{s}", (0.31, 0.31, 0.10), (s * 0.22, 0, 0.50), swatch=None, mat=m["sec"], bevel=0.015),
            ])
        p.extend(w8._elem_crest(elem_key, (0.22, 0.16, 0.40), 0.56, m))
        p.extend(w8._elem_crest(elem_key, (-0.22, 0.16, 0.40), 0.56, m))
    obj = ck.join_objects(p, f"{slot}_{elem_key}")
    bpy.context.view_layer.update()
    min_z = min((obj.matrix_world @ v.co).z for v in obj.data.vertices)
    for v in obj.data.vertices:
        v.co.z -= min_z
    obj.data.update()
    out = OUT_DIR / f"{slot}_{elem_key}.glb"
    bpy.ops.file.pack_all()
    bpy.ops.export_scene.gltf(filepath=str(out), export_format='GLB', export_yup=True, export_materials='EXPORT')
    return out


def main():
    slots = ("helm", "chest", "pauldron", "boots")
    elem_keys = ("wind", "fire", "water", "wood", "earth", "light", "dark")
    entries = []
    for sl in slots:
        for ek in elem_keys:
            gp = _build_armor(sl, ek)
            entries.append((gp, f"{sl.title()} {ek.title()}"))

    bpy.ops.wm.read_factory_settings(use_empty=True)
    for i, (gp, _) in enumerate(entries):
        r, c = divmod(i, 7)
        bpy.ops.import_scene.gltf(filepath=str(gp))
        for o in bpy.context.selected_objects:
            if o.type == 'MESH' and o.parent is None:
                o.location = (-6.0 + c * 2.0, -r * 2.2, 0)
    ru.save_packed_blend(OUT_BLEND)

    ah.render_catalog_grid(
        entries, OUT_PREV,
        "Wave 8 Elemental Armor — 4 Slots x 7 Elements (28 GLBs)",
        "models/armor/ | Helm, Chest, Pauldron, Boots x Wind / Fire / Water / Wood / Earth / Light / Dark",
        cols=7, rows=4, tmp_prefix="w8arm",
    )
    print(f"=== WAVE 8 ARMOR DONE ({len(entries)} GLBs) ===")


if __name__ == "__main__":
    main()
