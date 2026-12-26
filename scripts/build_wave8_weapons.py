"""Build Wave 8 Weapons — 3 Missing Base Weapons + 7 Elemental Variants for ALL 10 Weapon Types:
- Base (in models/weapons/):
    gauntlet_iron.glb, whip_leather.glb, dagger_scout.glb
- Elemental (in models/weapons_elem/, 10 types x 7 elements = 70 GLBs):
    sword, axe, spear, warhammer, bow, staff, shield, gauntlet, whip, dagger
    x (wind, fire, water, wood, earth, light, dark)
Each element uses BOTH distinct colors/glow AND distinct silhouette geometry (wing-fins, flame spikes,
wave-fins, leaf blades, boulder crystal slabs, halo rays, obsidian crescent thorns).
Saves blend/wave8_weapons_elem.blend and 2 crisp preview contact sheets.
"""
import math
from pathlib import Path
import sys

import bmesh
import bpy

BASE_DIR = Path(__file__).resolve().parent.parent
sys.path.insert(0, str(BASE_DIR / "scripts"))
import render_utils as ru
import char_kitbash_utils as ck
import art_char_helpers as ah
import build_art_buildings_set1 as b1

OUT_BASE = BASE_DIR / "models" / "weapons"
OUT_ELEM = BASE_DIR / "models" / "weapons_elem"
OUT_BLEND = BASE_DIR / "blend" / "wave8_weapons_elem.blend"
OUT_P1 = BASE_DIR / "previews" / "wave8_weapons_set1.png"
OUT_P2 = BASE_DIR / "previews" / "wave8_weapons_set2.png"
for d in (OUT_BASE, OUT_ELEM, OUT_BLEND.parent, OUT_P1.parent):
    d.mkdir(parents=True, exist_ok=True)

ELEMENTS = {
    "wind":  dict(prim=(64, 212, 186), sec=(214, 248, 240), metal=(142, 198, 196), glow=(128, 255, 224)),
    "fire":  dict(prim=(218, 56, 46),  sec=(248, 148, 48),  metal=(96, 52, 46),    glow=(255, 118, 38)),
    "water": dict(prim=(48, 128, 224), sec=(184, 228, 252), metal=(118, 168, 218), glow=(86, 208, 255)),
    "wood":  dict(prim=(68, 162, 68),  sec=(168, 112, 58),  metal=(116, 152, 92),  glow=(148, 246, 108)),
    "earth": dict(prim=(214, 164, 48), sec=(146, 104, 52),  metal=(148, 124, 78),  glow=(252, 212, 72)),
    "light": dict(prim=(246, 244, 236),sec=(246, 208, 86),  metal=(234, 214, 152), glow=(255, 248, 178)),
    "dark":  dict(prim=(44, 34, 58),   sec=(138, 54, 188),  metal=(72, 58, 92),    glow=(224, 72, 246)),
}
BASE_PAL = dict(prim=(152, 158, 168), sec=(136, 92, 52), metal=(112, 118, 128), glow=(232, 186, 68))


def _mats(elem_key):
    pal = BASE_PAL if elem_key is None else ELEMENTS[elem_key]
    is_base = elem_key is None
    return dict(
        prim=ah.srgb_mat("wp_prim", pal["prim"], roughness=0.34 if not is_base else 0.42, metallic=0.35),
        sec=ah.srgb_mat("wp_sec", pal["sec"], roughness=0.62 if is_base else 0.42, metallic=0.18),
        metal=ah.srgb_mat("wp_met", pal["metal"], roughness=0.26, metallic=0.82),
        glow=ah.srgb_mat("wp_glow", pal["glow"], roughness=0.16, emission_strength=0.0 if is_base else 1.65),
        grip=ah.srgb_mat("wp_grip", (102, 64, 38), roughness=0.82),
    )


def _elem_crest(elem_key, loc, scale, m):
    """Distinct silhouette motif per element attached to weapon guard/head/center."""
    if elem_key is None:
        return []
    x, y, z = loc
    s = scale
    out = []
    if elem_key == "wind":
        for side in (-1, 1):
            out.append(b1.add_box(f"ElWf_{side}", (0.34 * s, 0.04 * s, 0.12 * s), (x + side * 0.24 * s, y, z + 0.06 * s),
                                  (0, math.radians(-side * 28), 0), swatch=None, mat=m["glow"], bevel=0.01))
    elif elem_key == "fire":
        for dx, dz, h, tilt in ((0.0, 0.18, 0.30, 0), (-0.14, 0.10, 0.22, -26), (0.14, 0.10, 0.22, 26)):
            out.append(b1.add_cyl(f"ElFr_{dx}", 0.065 * s, 0.01 * s, h * s, 4, (x + dx * s, y, z + dz * s),
                                  (0, math.radians(tilt), 0), swatch=None, mat=m["glow"]))
    elif elem_key == "water":
        for side in (-1, 1):
            out.append(b1.add_sph(f"ElWt_{side}", 0.11 * s, (x + side * 0.18 * s, y, z), (0.85, 0.45, 1.45),
                                  (0, math.radians(-side * 34), 0), swatch=None, mat=m["glow"], seg=6, ring=4))
    elif elem_key == "wood":
        for side in (-1, 1):
            out.append(b1.add_sph(f"ElWd_{side}", 0.12 * s, (x + side * 0.18 * s, y, z + 0.08 * s), (1.35, 0.35, 0.72),
                                  (0, math.radians(side * 36), 0), swatch=None, mat=m["glow"], seg=6, ring=4))
    elif elem_key == "earth":
        out.append(b1.add_box("ElEr0", (0.28 * s, 0.18 * s, 0.24 * s), (x, y, z), (0.2, 0.35, 0.4), swatch=None, mat=m["sec"], bevel=0.012))
        out.append(b1.add_cyl("ElEr1", 0.09 * s, 0.02 * s, 0.26 * s, 6, (x, y, z + 0.16 * s), swatch=None, mat=m["glow"]))
    elif elem_key == "light":
        out.append(ck.add_torus("ElLtR", 0.20 * s, 0.032 * s, (x, y, z + 0.04 * s), (math.radians(90), 0, 0), mat=m["glow"]))
        for i in range(4):
            a = i * (math.pi / 2)
            out.append(b1.add_cyl(f"ElLtS_{i}", 0.04 * s, 0.008 * s, 0.18 * s, 4,
                                  (x + math.cos(a) * 0.24 * s, y, z + 0.04 * s + math.sin(a) * 0.24 * s),
                                  (0, math.radians(90) - a, 0), swatch=None, mat=m["sec"]))
    elif elem_key == "dark":
        for side in (-1, 1):
            out.append(b1.add_cyl(f"ElDk_{side}", 0.055 * s, 0.01 * s, 0.34 * s, 4, (x + side * 0.18 * s, y, z + 0.10 * s),
                                  (0, math.radians(side * 42), 0), swatch=None, mat=m["glow"]))
    return out


def _build_shape(wtype, elem_key):
    bpy.ops.wm.read_factory_settings(use_empty=True)
    m = _mats(elem_key)
    p = []
    if wtype == "gauntlet":
        # Chunky armored knuckle gauntlet (拳套) centered at wrist/grip
        p = [
            b1.add_box("GCuff", (0.34, 0.32, 0.26), (0, 0, -0.14), swatch=None, mat=m["metal"], bevel=0.025),
            b1.add_box("GHand", (0.38, 0.34, 0.36), (0, -0.02, 0.14), swatch=None, mat=m["prim"], bevel=0.03),
            b1.add_box("GGuard", (0.42, 0.14, 0.22), (0, -0.18, 0.20), swatch=None, mat=m["sec"], bevel=0.02),
            b1.add_box("GThumb", (0.14, 0.18, 0.24), (0.22, -0.08, 0.08), (0, math.radians(-22), 0), swatch=None, mat=m["metal"], bevel=0.018),
        ]
        for kx in (-0.14, -0.045, 0.045, 0.14):
            p.append(b1.add_cyl(f"GSpk_{kx}", 0.042, 0.01, 0.14, 4, (kx, -0.24, 0.22), (math.radians(-90), 0, 0), swatch=None, mat=m["glow"]))
        p.extend(_elem_crest(elem_key, (0, 0.06, 0.24), 0.95, m))
    elif wtype == "whip":
        # Wrapped handle + arching braided whip cord + spiked tip (鞭子)
        p = [
            b1.add_cyl("WPom", 0.068, 0.052, 0.10, 8, (0, 0, -0.18), swatch=None, mat=m["metal"]),
            b1.add_cyl("WGrip", 0.048, 0.054, 0.38, 8, (0, 0, 0.05), swatch=None, mat=m["grip"]),
            b1.add_cyl("WCol", 0.072, 0.058, 0.10, 8, (0, 0, 0.28), swatch=None, mat=m["metal"]),
        ]
        pts = [(0, 0, 0.34, 0.044), (0.12, 0, 0.56, 0.040), (0.36, 0, 0.72, 0.036),
               (0.64, 0, 0.68, 0.032), (0.86, 0, 0.50, 0.028), (0.98, 0, 0.28, 0.024)]
        for i in range(len(pts) - 1):
            x0, y0, z0, r0 = pts[i]
            x1, y1, z1, r1 = pts[i + 1]
            cx, cy, cz = (x0 + x1) * 0.5, (y0 + y1) * 0.5, (z0 + z1) * 0.5
            dx, dz = x1 - x0, z1 - z0
            ln = math.hypot(dx, dz) + 0.03
            ang = math.atan2(dx, dz)
            p.append(b1.add_cyl(f"WC_{i}", r0, r1, ln, 7, (cx, cy, cz), (0, ang, 0), swatch=None, mat=m["prim"] if i % 2 == 0 else m["sec"]))
        p.append(b1.add_cyl("WTip", 0.055, 0.008, 0.24, 5, (1.06, 0, 0.16), (0, math.radians(150), 0), swatch=None, mat=m["glow"]))
        p.extend(_elem_crest(elem_key, (0.0, 0, 0.32), 0.78, m))
    elif wtype == "dagger":
        # Stylized short faceted dagger (匕首)
        p = [
            b1.add_sph("DPom", 0.068, (0, 0, -0.22), swatch=None, mat=m["glow"], seg=7, ring=4),
            b1.add_cyl("DGrip", 0.042, 0.046, 0.32, 8, (0, 0, -0.04), swatch=None, mat=m["grip"]),
            b1.add_box("DGuard", (0.34, 0.09, 0.08), (0, 0, 0.14), swatch=None, mat=m["metal"], bevel=0.015),
            b1.add_box("DBlade", (0.14, 0.042, 0.56), (0, 0, 0.44), swatch=None, mat=m["prim"], bevel=0.01),
            b1.add_cyl("DTip", 0.095, 0.008, 0.26, 4, (0, 0, 0.84), (0, 0, math.radians(45)), swatch=None, mat=m["prim"]),
        ]
        p.extend(_elem_crest(elem_key, (0, 0, 0.18), 0.82, m))
    elif wtype == "sword":
        p = [
            b1.add_sph("SPom", 0.08, (0, 0, -0.26), swatch=None, mat=m["glow"], seg=7, ring=4),
            b1.add_cyl("SGrip", 0.048, 0.052, 0.38, 8, (0, 0, -0.04), swatch=None, mat=m["grip"]),
            b1.add_box("SGuard", (0.52, 0.12, 0.10), (0, 0, 0.18), swatch=None, mat=m["metal"], bevel=0.018),
            b1.add_box("SBlade", (0.18, 0.05, 1.06), (0, 0, 0.74), swatch=None, mat=m["prim"], bevel=0.012),
            b1.add_box("SFull", (0.06, 0.068, 0.86), (0, 0, 0.70), swatch=None, mat=m["glow"], bevel=0.008),
            b1.add_cyl("STip", 0.12, 0.01, 0.34, 4, (0, 0, 1.42), (0, 0, math.radians(45)), swatch=None, mat=m["prim"]),
        ]
        p.extend(_elem_crest(elem_key, (0, 0, 0.24), 1.0, m))
    elif wtype == "axe":
        p = [
            b1.add_cyl("AShaft", 0.048, 0.055, 1.38, 8, (0, 0, 0.42), swatch=None, mat=m["grip"]),
            b1.add_box("ACollar", (0.16, 0.16, 0.24), (0, 0, 0.94), swatch=None, mat=m["metal"], bevel=0.02),
            b1.add_box("ABlade", (0.58, 0.07, 0.46), (0.30, 0, 0.96), swatch=None, mat=m["prim"], bevel=0.02),
            b1.add_box("AEdge", (0.14, 0.045, 0.56), (0.56, 0, 0.96), swatch=None, mat=m["glow"], bevel=0.012),
        ]
        p.extend(_elem_crest(elem_key, (-0.12, 0, 0.96), 0.95, m))
    elif wtype == "spear":
        p = [
            b1.add_cyl("SpShaft", 0.042, 0.042, 1.88, 8, (0, 0, 0.56), swatch=None, mat=m["grip"]),
            b1.add_cyl("SpCol", 0.076, 0.062, 0.16, 8, (0, 0, 1.48), swatch=None, mat=m["metal"]),
            b1.add_cyl("SpHead", 0.14, 0.012, 0.54, 4, (0, 0, 1.80), (0, 0, math.radians(45)), swatch=None, mat=m["prim"]),
        ]
        p.extend(_elem_crest(elem_key, (0, 0, 1.48), 0.92, m))
    elif wtype == "warhammer":
        p = [
            b1.add_cyl("HmShaft", 0.052, 0.058, 1.46, 8, (0, 0, 0.46), swatch=None, mat=m["grip"]),
            b1.add_box("HmHead", (0.76, 0.36, 0.42), (0, 0, 1.12), swatch=None, mat=m["prim"], bevel=0.03),
            b1.add_box("HmFaceL", (0.12, 0.42, 0.48), (-0.38, 0, 1.12), swatch=None, mat=m["metal"], bevel=0.02),
            b1.add_box("HmFaceR", (0.12, 0.42, 0.48), (0.38, 0, 1.12), swatch=None, mat=m["metal"], bevel=0.02),
        ]
        p.extend(_elem_crest(elem_key, (0, 0, 1.38), 1.0, m))
    elif wtype == "bow":
        p = [
            b1.add_cyl("BwGrip", 0.052, 0.052, 0.36, 8, (0, 0, 0.0), swatch=None, mat=m["grip"]),
            b1.add_box("BwUp1", (0.09, 0.08, 0.52), (0.10, 0, 0.40), (0, math.radians(22), 0), swatch=None, mat=m["prim"], bevel=0.015),
            b1.add_box("BwUp2", (0.08, 0.07, 0.48), (0.28, 0, 0.80), (0, math.radians(40), 0), swatch=None, mat=m["sec"], bevel=0.012),
            b1.add_box("BwDn1", (0.09, 0.08, 0.52), (0.10, 0, -0.40), (0, math.radians(-22), 0), swatch=None, mat=m["prim"], bevel=0.015),
            b1.add_box("BwDn2", (0.08, 0.07, 0.48), (0.28, 0, -0.80), (0, math.radians(-40), 0), swatch=None, mat=m["sec"], bevel=0.012),
            b1.add_cyl("BwStr", 0.014, 0.014, 1.92, 6, (0.42, 0, 0.0), swatch=None, mat=m["glow"]),
        ]
        p.extend(_elem_crest(elem_key, (-0.12, 0, 0.0), 0.90, m))
    elif wtype == "staff":
        p = [
            b1.add_cyl("StShaft", 0.046, 0.052, 1.62, 8, (0, 0, 0.44), swatch=None, mat=m["grip"]),
            b1.add_cyl("StCup", 0.08, 0.16, 0.22, 8, (0, 0, 1.28), swatch=None, mat=m["metal"]),
            b1.add_sph("StOrb", 0.18, (0, 0, 1.54), swatch=None, mat=m["glow"], seg=8, ring=5),
        ]
        p.extend(_elem_crest(elem_key, (0, 0, 1.54), 1.05, m))
    elif wtype == "shield":
        p = [
            b1.add_box("ShBody", (0.76, 0.12, 0.92), (0, 0, 0.0), swatch=None, mat=m["prim"], bevel=0.03),
            b1.add_box("ShRim", (0.86, 0.09, 1.02), (0, 0.03, 0.0), swatch=None, mat=m["metal"], bevel=0.025),
            b1.add_sph("ShBoss", 0.18, (0, -0.09, 0.06), (1.0, 0.55, 1.0), swatch=None, mat=m["glow"], seg=8, ring=5),
        ]
        p.extend(_elem_crest(elem_key, (0, -0.08, 0.06), 1.0, m))
    return p


def _export_weapon(wtype, elem_key, out_glb):
    parts = _build_shape(wtype, elem_key)
    obj = ck.join_objects(parts, out_glb.stem)
    bpy.ops.file.pack_all()
    bpy.ops.export_scene.gltf(filepath=str(out_glb), export_format='GLB', export_yup=True, export_materials='EXPORT')
    return out_glb


def main():
    base_entries = []
    for wtype, fname, lbl in (
        ("gauntlet", "gauntlet_iron.glb", "Base Gauntlet"),
        ("whip", "whip_leather.glb", "Base Whip"),
        ("dagger", "dagger_scout.glb", "Base Dagger"),
    ):
        gp = _export_weapon(wtype, None, OUT_BASE / fname)
        base_entries.append((gp, lbl))

    all_types = ("sword", "axe", "spear", "warhammer", "bow", "staff", "shield", "gauntlet", "whip", "dagger")
    elem_keys = ("wind", "fire", "water", "wood", "earth", "light", "dark")
    elem_entries = []
    for wt in all_types:
        for ek in elem_keys:
            gp = _export_weapon(wt, ek, OUT_ELEM / f"{wt}_{ek}.glb")
            elem_entries.append((gp, f"{wt.title()} {ek.title()}"))

    # Save compact blend with a showcase row of the 3 new base + 7 elemental swords/gauntlets/whips/daggers
    bpy.ops.wm.read_factory_settings(use_empty=True)
    for i, (gp, _) in enumerate(base_entries + elem_entries[:28]):
        r, c = divmod(i, 7)
        bpy.ops.import_scene.gltf(filepath=str(gp))
        for o in bpy.context.selected_objects:
            if o.type == 'MESH' and o.parent is None:
                o.location = (-6.0 + c * 2.0, -r * 2.5, 0.5)
    ru.save_packed_blend(OUT_BLEND)

    # Render 2 crisp preview sheets (Set 1: first 5 types x 7 = 35; Set 2: next 5 types x 7 = 35)
    ah.render_catalog_grid(
        elem_entries[:35], OUT_P1,
        "Wave 8 Elemental Weapons (1/2) — Sword, Axe, Spear, Hammer, Bow",
        "7 Elements: Wind / Fire / Water / Wood / Earth / Light / Dark | Distinct silhouettes",
        cols=7, rows=5, tmp_prefix="w8wp1",
    )
    ah.render_catalog_grid(
        elem_entries[35:], OUT_P2,
        "Wave 8 Elemental Weapons (2/2) — Staff, Shield, Gauntlet, Whip, Dagger",
        "7 Elements: Wind / Fire / Water / Wood / Earth / Light / Dark | Includes 3 new weapon types",
        cols=7, rows=5, tmp_prefix="w8wp2",
    )
    print(f"=== WAVE 8 WEAPONS DONE ({len(base_entries)} base + {len(elem_entries)} elem = {len(base_entries)+len(elem_entries)} GLBs) ===")


if __name__ == "__main__":
    main()
