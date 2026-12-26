"""Build Wave 9 — 7 Elemental Ores + 4 Metal Ores (11 GLBs in models/ores/):
Elemental:
  ore_wind.glb, ore_fire.glb, ore_water.glb, ore_wood.glb, ore_earth.glb, ore_light.glb, ore_dark.glb
Metal:
  ore_copper.glb, ore_iron.glb, ore_mithril.glb, ore_orichalcum.glb
Saves blend/wave9_ores.blend and previews/wave9_ores_11.png.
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

OUT_DIR = BASE_DIR / "models" / "ores"
OUT_BLEND = BASE_DIR / "blend" / "wave9_ores.blend"
OUT_PREV = BASE_DIR / "previews" / "wave9_ores_11.png"
for d in (OUT_DIR, OUT_BLEND.parent, OUT_PREV.parent):
    d.mkdir(parents=True, exist_ok=True)


def _export_ore(parts, name, filename):
    obj = ck.join_objects(parts, name)
    bpy.context.view_layer.update()
    min_z = min((obj.matrix_world @ v.co).z for v in obj.data.vertices)
    for v in obj.data.vertices:
        v.co.z -= min_z
    obj.data.update()
    out = OUT_DIR / filename
    bpy.ops.file.pack_all()
    bpy.ops.export_scene.gltf(filepath=str(out), export_format='GLB', export_yup=True, export_materials='EXPORT')
    print(f"Exported ORE -> {out}")
    return out


def _base_rock(m_rock, m_rock2):
    return [
        b1.add_sph("RkMain", 0.56, (0, 0, 0.34), (1.16, 1.04, 0.72), (0.08, 0.14, 0.25), swatch=None, mat=m_rock, seg=7, ring=4),
        b1.add_sph("RkSide", 0.36, (0.42, -0.22, 0.22), (1.08, 0.94, 0.68), (-0.1, 0.25, -0.4), swatch=None, mat=m_rock2, seg=6, ring=4),
        b1.add_sph("RkBack", 0.32, (-0.42, 0.20, 0.20), (1.05, 0.96, 0.66), (0.12, -0.2, 0.5), swatch=None, mat=m_rock2, seg=6, ring=4),
    ]


def build_elem_ore(key, label, rock_rgb, rock2_rgb, crys_rgb, glow_rgb, style="spire"):
    bpy.ops.wm.read_factory_settings(use_empty=True)
    m_rock = ah.srgb_mat(f"ok_{key}_r", rock_rgb, roughness=0.88)
    m_rock2 = ah.srgb_mat(f"ok_{key}_r2", rock2_rgb, roughness=0.90)
    m_crys = ah.srgb_mat(f"ok_{key}_c", crys_rgb, roughness=0.22, metallic=0.25, emission_strength=0.45)
    m_glow = ah.srgb_mat(f"ok_{key}_g", glow_rgb, roughness=0.14, emission_strength=1.55)
    p = _base_rock(m_rock, m_rock2)
    if style == "wind":
        for loc, rot, h in (
            ((0.0, 0.0, 0.84), (0.18, 0.42, 0.1), 0.92),
            ((-0.28, -0.10, 0.66), (0.12, 0.58, 0.2), 0.68),
            ((0.30, 0.12, 0.62), (0.20, 0.36, -0.2), 0.62),
        ):
            p.append(b1.add_cyl(f"WC_{loc[0]}", 0.16, 0.02, h, 5, loc, rot, swatch=None, mat=m_glow))
        p.append(ck.add_torus("WOrb", 0.44, 0.032, (0, 0, 0.86), (math.radians(74), math.radians(18), 0), mat=m_crys))
    elif style == "fire":
        for loc, rot, r, h, mm in (
            ((0.0, 0.0, 0.82), (0.05, -0.06, 0.0), 0.20, 0.96, m_glow),
            ((-0.26, -0.14, 0.62), (-0.28, -0.34, 0.2), 0.15, 0.70, m_crys),
            ((0.28, -0.10, 0.64), (-0.22, 0.38, -0.1), 0.14, 0.72, m_glow),
            ((0.06, 0.24, 0.66), (0.34, 0.16, 0.0), 0.14, 0.66, m_crys),
        ):
            p.append(b1.add_cyl(f"FC_{loc[0]}", r, 0.015, h, 4, loc, rot, swatch=None, mat=mm))
    elif style == "water":
        for loc, rot, r, h, mm in (
            ((-0.08, 0.0, 0.90), (0.08, -0.14, 0.2), 0.18, 1.12, m_crys),
            ((0.22, -0.12, 0.68), (-0.18, 0.28, 0.0), 0.14, 0.78, m_glow),
            ((-0.30, 0.10, 0.60), (0.14, -0.38, 0.0), 0.12, 0.62, m_glow),
            ((0.08, 0.22, 0.62), (0.28, 0.12, 0.0), 0.12, 0.68, m_crys),
        ):
            p.append(b1.add_cyl(f"WtC_{loc[0]}", r, 0.05, h, 6, loc, rot, swatch=None, mat=mm))
    elif style == "wood":
        m_moss = ah.srgb_mat("wd_moss", (92, 168, 68), roughness=0.80)
        p.append(b1.add_sph("WdMoss", 0.42, (0, 0, 0.56), (1.15, 1.05, 0.42), swatch=None, mat=m_moss, seg=7, ring=4))
        for loc, rot, r, h in (
            ((0.0, -0.04, 0.84), (0.10, 0.08, 0.0), 0.18, 0.86),
            ((-0.24, 0.08, 0.66), (-0.22, -0.42, 0.0), 0.13, 0.64),
            ((0.26, -0.08, 0.64), (0.18, 0.44, 0.0), 0.13, 0.60),
        ):
            p.append(b1.add_cyl(f"WdC_{loc[0]}", r, 0.025, h, 6, loc, rot, swatch=None, mat=m_glow))
        p.append(b1.add_sph("WdLeaf", 0.16, (0.36, -0.18, 0.72), (1.4, 0.45, 0.7), (0, -0.4, 0.3), swatch=None, mat=m_crys, seg=6, ring=4))
    elif style == "earth":
        for loc, rot, sz, mm in (
            ((0.0, 0.0, 0.66), (0.2, 0.3, 0.4), (0.48, 0.42, 0.62), m_crys),
            ((-0.30, -0.16, 0.48), (-0.2, 0.4, 0.2), (0.36, 0.34, 0.46), m_glow),
            ((0.30, 0.08, 0.48), (0.3, -0.3, -0.2), (0.34, 0.32, 0.42), m_glow),
        ):
            p.append(b1.add_box(f"ErB_{loc[0]}", sz, loc, rot, swatch=None, mat=mm, bevel=0.025))
    elif style == "light":
        for loc, rot, r, h in (
            ((0.0, 0.0, 0.88), (0, 0, 0), 0.18, 1.02),
            ((-0.26, -0.08, 0.66), (0, -0.46, 0), 0.12, 0.68),
            ((0.26, -0.08, 0.66), (0, 0.46, 0), 0.12, 0.68),
        ):
            p.append(b1.add_cyl(f"LtC_{loc[0]}", r, 0.015, h, 6, loc, rot, swatch=None, mat=m_glow))
        p.append(ck.add_torus("LtHalo", 0.34, 0.036, (0, 0, 0.96), (math.radians(90), 0, 0), mat=m_crys))
    elif style == "dark":
        for loc, rot, r, h, mm in (
            ((0.0, 0.0, 0.86), (-0.1, 0.0, 0.0), 0.18, 1.04, m_crys),
            ((-0.28, -0.08, 0.68), (0.0, -0.52, 0.1), 0.13, 0.80, m_glow),
            ((0.28, -0.08, 0.68), (0.0, 0.52, -0.1), 0.13, 0.80, m_glow),
            ((0.0, 0.24, 0.66), (0.44, 0.0, 0.0), 0.12, 0.72, m_crys),
        ):
            p.append(b1.add_cyl(f"DkC_{loc[0]}", r, 0.012, h, 4, loc, rot, swatch=None, mat=mm))
    return _export_ore(p, f"Ore_{key.title()}", f"ore_{key}.glb")


def build_metal_ore(key, label, rock_rgb, rock2_rgb, metal_rgb, vein_rgb, metallic=0.88, emit=0.0):
    bpy.ops.wm.read_factory_settings(use_empty=True)
    m_rock = ah.srgb_mat(f"mo_{key}_r", rock_rgb, roughness=0.88)
    m_rock2 = ah.srgb_mat(f"mo_{key}_r2", rock2_rgb, roughness=0.90)
    m_met = ah.srgb_mat(f"mo_{key}_m", metal_rgb, roughness=0.24, metallic=metallic, emission_strength=emit)
    m_vein = ah.srgb_mat(f"mo_{key}_v", vein_rgb, roughness=0.20, metallic=metallic, emission_strength=emit * 1.4)
    p = _base_rock(m_rock, m_rock2)
    # Chunky faceted metallic ore veins protruding cleanly from all sides of the boulder
    for i, (loc, rot, sz, mm) in enumerate((
        ((-0.14, -0.28, 0.44), (0.3, 0.4, 0.2), (0.30, 0.24, 0.26), m_met),
        ((0.22, -0.24, 0.34), (-0.2, 0.6, 0.4), (0.28, 0.22, 0.24), m_vein),
        ((0.02, 0.06, 0.68), (0.4, -0.2, 0.5), (0.36, 0.28, 0.24), m_met),
        ((-0.34, 0.08, 0.42), (0.2, -0.5, 0.3), (0.24, 0.26, 0.22), m_vein),
        ((0.36, 0.14, 0.38), (-0.3, 0.3, -0.4), (0.24, 0.22, 0.22), m_met),
    )):
        p.append(b1.add_box(f"OV_{i}", sz, loc, rot, swatch=None, mat=mm, bevel=0.02))
    if key in ("mithril", "orichalcum"):
        for s in (-1, 1):
            p.append(b1.add_cyl(f"OSp_{s}", 0.10, 0.02, 0.44, 5, (s * 0.20, -0.02, 0.80), (0, math.radians(s * 24), 0), swatch=None, mat=m_vein))
    return _export_ore(p, f"Ore_{key.title()}", f"ore_{key}.glb")


def main():
    entries = [
        # 7 Elemental Ores
        (build_elem_ore("wind", "Wind Ore", (92, 108, 114), (68, 82, 88), (64, 212, 186), (128, 255, 224), "wind"), "Wind Ore"),
        (build_elem_ore("fire", "Fire Ore", (68, 52, 48), (48, 36, 34), (218, 56, 46), (255, 134, 42), "fire"), "Fire Ore"),
        (build_elem_ore("water", "Water Ore", (86, 98, 116), (62, 74, 92), (48, 138, 228), (108, 222, 255), "water"), "Water Ore"),
        (build_elem_ore("wood", "Wood Ore", (98, 82, 62), (72, 58, 44), (68, 168, 72), (156, 248, 112), "wood"), "Wood Ore"),
        (build_elem_ore("earth", "Earth Ore", (124, 98, 68), (94, 72, 48), (214, 164, 48), (252, 214, 78), "earth"), "Earth Ore"),
        (build_elem_ore("light", "Light Ore", (168, 164, 152), (132, 128, 118), (246, 216, 96), (255, 248, 186), "light"), "Light Ore"),
        (build_elem_ore("dark", "Dark Ore", (48, 40, 58), (34, 28, 42), (112, 46, 168), (228, 76, 248), "dark"), "Dark Ore"),
        # 4 Metal Ores
        (build_metal_ore("copper", "Copper Ore", (118, 102, 92), (88, 74, 66), (212, 114, 62), (238, 148, 86), metallic=0.86, emit=0.0), "Copper Ore"),
        (build_metal_ore("iron", "Iron Ore", (112, 116, 124), (82, 86, 94), (168, 176, 188), (206, 214, 226), metallic=0.90, emit=0.0), "Iron Ore"),
        (build_metal_ore("mithril", "Mithril Ore", (138, 148, 164), (104, 116, 134), (186, 224, 246), (224, 246, 255), metallic=0.92, emit=0.45), "Mithril Ore"),
        (build_metal_ore("orichalcum", "Orichalcum Ore", (62, 52, 56), (44, 36, 40), (242, 178, 62), (255, 216, 92), metallic=0.92, emit=0.85), "Orichalcum Ore"),
    ]
    bpy.ops.wm.read_factory_settings(use_empty=True)
    for i, (gp, _) in enumerate(entries):
        r, c = divmod(i, 4)
        bpy.ops.import_scene.gltf(filepath=str(gp))
        for o in bpy.context.selected_objects:
            if o.type == 'MESH' and o.parent is None:
                o.location = (-3.6 + c * 2.4, -r * 2.4, 0)
    ru.save_packed_blend(OUT_BLEND)

    ah.render_catalog_grid(
        entries, OUT_PREV,
        "Wave 9 — 7 Elemental Ores & 4 Metal Ores (11 GLBs)",
        "models/ores/ | Wind, Fire, Water, Wood, Earth, Light, Dark + Copper, Iron, Mithril, Orichalcum",
        cols=4, rows=3, tmp_prefix="w9ores",
    )
    print(f"=== WAVE 9 ORES DONE ({len(entries)} GLBs) ===")


if __name__ == "__main__":
    main()
