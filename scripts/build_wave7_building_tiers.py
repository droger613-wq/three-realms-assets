"""Build Wave 7 Building Upgrade Tiers (Item #6 — Lv1, Lv3, Lv5 visually distinct!):
- House:    house_lv1.glb, house_lv3.glb, house_lv5.glb
- Farm:     farm_lv1.glb, farm_lv3.glb, farm_lv5.glb
- Workshop: workshop_lv1.glb, workshop_lv3.glb, workshop_lv5.glb
Saves in models/buildings_tiers/, blend/wave7_building_tiers.blend, previews/wave7_building_tiers.png.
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

OUT_DIR = BASE_DIR / "models" / "buildings_tiers"
OUT_BLEND = BASE_DIR / "blend" / "wave7_building_tiers.blend"
OUT_PREV = BASE_DIR / "previews" / "wave7_building_tiers.png"
for d in (OUT_DIR, OUT_BLEND.parent, OUT_PREV.parent):
    d.mkdir(parents=True, exist_ok=True)


def _export_bld(parts, name, filename):
    obj = ck.join_objects(parts, name)
    bpy.context.view_layer.update()
    min_z = min((obj.matrix_world @ v.co).z for v in obj.data.vertices)
    for v in obj.data.vertices:
        v.co.z -= min_z
    obj.data.update()
    out = OUT_DIR / filename
    bpy.ops.file.pack_all()
    bpy.ops.export_scene.gltf(filepath=str(out), export_format='GLB', export_yup=True, export_materials='EXPORT')
    print(f"Exported BLD {filename}")
    return out


def _mats():
    return dict(
        plaster=ah.srgb_mat("m_plaster", (242, 232, 212), roughness=0.84),
        stone=ah.srgb_mat("m_stone", (152, 156, 164), roughness=0.88),
        stone_d=ah.srgb_mat("m_stoned", (102, 108, 118), roughness=0.90),
        wood=ah.srgb_mat("m_wood", (134, 86, 48), roughness=0.82),
        wood_d=ah.srgb_mat("m_woodd", (88, 56, 32), roughness=0.86),
        thatch=ah.srgb_mat("m_thatch", (214, 178, 92), roughness=0.88),
        terra=ah.srgb_mat("m_terra", (188, 86, 56), roughness=0.76),
        cobalt=ah.srgb_mat("m_cobalt", (56, 98, 168), roughness=0.70),
        slate=ah.srgb_mat("m_slate", (74, 86, 104), roughness=0.68),
        gold=ah.srgb_mat("m_gold", (242, 196, 68), roughness=0.28, metallic=0.82),
        win=ah.srgb_mat("m_win", (255, 218, 128), roughness=0.22, emission_strength=0.95),
        glow_red=ah.srgb_mat("m_glowred", (255, 118, 42), roughness=0.18, emission_strength=1.45),
        soil=ah.srgb_mat("m_soil", (108, 72, 42), roughness=0.92),
        grass=ah.srgb_mat("m_grass", (96, 164, 72), roughness=0.82),
        wheat=ah.srgb_mat("m_wheat", (236, 196, 68), roughness=0.80),
        pump=ah.srgb_mat("m_pump", (238, 128, 44), roughness=0.62),
        iron=ah.srgb_mat("m_iron", (72, 76, 86), roughness=0.38, metallic=0.80),
        banner=ah.srgb_mat("m_banner", (192, 52, 56), roughness=0.72),
    )


def build_house(lv):
    bpy.ops.wm.read_factory_settings(use_empty=True)
    m = _mats()
    if lv == 1:
        parts = [
            b1.add_box("Base", (2.6, 2.2, 0.24), (0, 0, 0.12), swatch=None, mat=m["stone"]),
            b1.add_box("Wall", (2.3, 1.9, 1.48), (0, 0, 0.96), swatch=None, mat=m["wood"]),
            b1.add_box("Door", (0.58, 0.12, 0.96), (0, -0.98, 0.70), swatch=None, mat=m["wood_d"]),
            b1.add_box("Win", (0.42, 0.10, 0.42), (0.68, -0.97, 1.10), swatch=None, mat=m["win"]),
            b1.add_box("Chim", (0.38, 0.38, 1.1), (0.68, 0.38, 2.1), swatch=None, mat=m["stone_d"]),
        ]
        parts.extend(b1.add_pitched_roof("Roof", 2.86, 2.48, 1.12, (0, 0, 1.66), m["thatch"], m["wood_d"], m["wood"], axis='X', gable_swatch="cloth_cream"))
    elif lv == 3:
        parts = [
            b1.add_box("Base", (3.6, 2.8, 0.32), (0, 0, 0.16), swatch=None, mat=m["stone"]),
            b1.add_box("Wall", (3.2, 2.4, 1.92), (0, 0, 1.24), swatch=None, mat=m["plaster"]),
            b1.add_box("TrimL", (0.18, 2.48, 1.94), (-1.56, 0, 1.24), swatch=None, mat=m["wood_d"]),
            b1.add_box("TrimR", (0.18, 2.48, 1.94), (1.56, 0, 1.24), swatch=None, mat=m["wood_d"]),
            b1.add_box("Door", (0.72, 0.14, 1.18), (-0.42, -1.24, 0.88), swatch=None, mat=m["wood_d"]),
            b1.add_box("Win1", (0.58, 0.12, 0.58), (0.78, -1.22, 1.32), swatch=None, mat=m["win"]),
            b1.add_box("Box1", (0.66, 0.22, 0.20), (0.78, -1.32, 0.96), swatch=None, mat=m["grass"]),
            b1.add_box("Win2", (0.48, 0.12, 0.48), (-1.08, -1.22, 1.32), swatch=None, mat=m["win"]),
            b1.add_box("Chim", (0.48, 0.48, 1.75), (1.02, 0.48, 2.75), swatch=None, mat=m["stone"]),
            b1.add_sph("Lantern", 0.14, (-0.90, -1.34, 1.56), swatch=None, mat=m["win"], seg=7, ring=4),
        ]
        parts.extend(b1.add_pitched_roof("Roof", 3.86, 3.06, 1.48, (0, 0, 2.16), m["terra"], m["wood_d"], m["plaster"], axis='X', gable_swatch="cloth_cream"))
    else:  # lv 5
        parts = [
            b1.add_box("Base", (4.4, 3.4, 0.40), (0, 0, 0.20), swatch=None, mat=m["stone"]),
            b1.add_box("Wall1", (4.0, 3.0, 1.80), (0, 0, 1.26), swatch=None, mat=m["plaster"]),
            b1.add_box("Wall2", (3.8, 2.8, 1.48), (0, 0, 2.86), swatch=None, mat=m["plaster"]),
            b1.add_box("Band", (4.16, 3.16, 0.18), (0, 0, 2.14), swatch=None, mat=m["wood_d"]),
            b1.add_box("Door", (0.94, 0.18, 1.38), (0, -1.52, 1.06), swatch=None, mat=m["wood_d"]),
            b1.add_box("DoorArch", (1.20, 0.26, 0.24), (0, -1.54, 1.80), swatch=None, mat=m["stone_d"]),
            b1.add_box("Balc", (1.68, 0.68, 0.16), (0, -1.68, 2.24), swatch=None, mat=m["wood"]),
            b1.add_box("BalcRail", (1.68, 0.10, 0.46), (0, -1.96, 2.52), swatch=None, mat=m["wood_d"]),
            b1.add_box("Win2C", (0.72, 0.14, 0.72), (0, -1.42, 2.94), swatch=None, mat=m["win"]),
            b1.add_box("WinL", (0.58, 0.12, 0.58), (-1.28, -1.52, 1.32), swatch=None, mat=m["win"]),
            b1.add_box("WinR", (0.58, 0.12, 0.58), (1.28, -1.52, 1.32), swatch=None, mat=m["win"]),
            b1.add_box("Win2L", (0.54, 0.12, 0.54), (-1.22, -1.42, 2.94), swatch=None, mat=m["win"]),
            b1.add_box("Win2R", (0.54, 0.12, 0.54), (1.22, -1.42, 2.94), swatch=None, mat=m["win"]),
            b1.add_box("Chim", (0.56, 0.56, 2.1), (1.42, 0.62, 4.18), swatch=None, mat=m["stone"]),
            b1.add_box("BannerL", (0.36, 0.06, 0.92), (-1.68, -1.62, 1.36), swatch=None, mat=m["cobalt"]),
            b1.add_box("BannerR", (0.36, 0.06, 0.92), (1.68, -1.62, 1.36), swatch=None, mat=m["cobalt"]),
            b1.add_sph("LanL", 0.14, (-0.68, -1.66, 1.68), swatch=None, mat=m["win"], seg=7, ring=4),
            b1.add_sph("LanR", 0.14, (0.68, -1.66, 1.68), swatch=None, mat=m["win"], seg=7, ring=4),
        ]
        parts.extend(b1.add_pitched_roof("Roof", 4.56, 3.62, 1.68, (0, 0, 3.58), m["cobalt"], m["gold"], m["plaster"], axis='X', gable_swatch="cloth_cream"))
        parts.extend(b1.add_pitched_roof("Dormer", 1.72, 1.64, 0.94, (0, -0.96, 3.58), m["cobalt"], m["gold"], m["plaster"], axis='Y', gable_swatch="cloth_cream"))
    return _export_bld(parts, f"House_Lv{lv}", f"house_lv{lv}.glb")


def build_farm(lv):
    bpy.ops.wm.read_factory_settings(use_empty=True)
    m = _mats()
    if lv == 1:
        parts = [
            b1.add_box("Plot", (2.6, 2.2, 0.22), (0, 0, 0.11), swatch=None, mat=m["soil"]),
            b1.add_box("RimF", (2.8, 0.18, 0.28), (0, -1.16, 0.14), swatch=None, mat=m["wood"]),
            b1.add_box("RimB", (2.8, 0.18, 0.28), (0, 1.16, 0.14), swatch=None, mat=m["wood"]),
        ]
        for rx in (-0.75, 0.0, 0.75):
            for ry in (-0.55, 0.0, 0.55):
                parts.append(b1.add_sph(f"Sp_{rx}_{ry}", 0.16, (rx, ry, 0.30), (1.0, 1.0, 0.85), swatch=None, mat=m["grass"], seg=6, ring=4))
        parts.append(b1.add_cyl("Bucket", 0.18, 0.14, 0.28, 8, (1.08, -0.78, 0.36), swatch=None, mat=m["wood_d"]))
    elif lv == 3:
        parts = [
            b1.add_box("Base", (3.8, 3.2, 0.22), (0, 0, 0.11), swatch=None, mat=m["soil"]),
            b1.add_box("PostFL", (0.16, 0.16, 0.76), (-1.82, -1.52, 0.38), swatch=None, mat=m["wood_d"]),
            b1.add_box("PostFR", (0.16, 0.16, 0.76), (1.82, -1.52, 0.38), swatch=None, mat=m["wood_d"]),
            b1.add_box("PostBL", (0.16, 0.16, 0.76), (-1.82, 1.52, 0.38), swatch=None, mat=m["wood_d"]),
            b1.add_box("PostBR", (0.16, 0.16, 0.76), (1.82, 1.52, 0.38), swatch=None, mat=m["wood_d"]),
            b1.add_box("FenceB", (3.6, 0.10, 0.14), (0, 1.52, 0.54), swatch=None, mat=m["wood"]),
            b1.add_box("FenceL", (0.10, 3.0, 0.14), (-1.82, 0, 0.54), swatch=None, mat=m["wood"]),
            b1.add_box("FenceR", (0.10, 3.0, 0.14), (1.82, 0, 0.54), swatch=None, mat=m["wood"]),
            # Scarecrow
            b1.add_box("ScP", (0.12, 0.12, 1.48), (-1.05, 0.65, 0.92), swatch=None, mat=m["wood_d"]),
            b1.add_box("ScA", (0.98, 0.10, 0.12), (-1.05, 0.65, 1.18), swatch=None, mat=m["wood"]),
            b1.add_sph("ScH", 0.22, (-1.05, 0.65, 1.62), swatch=None, mat=m["thatch"], seg=7, ring=4),
        ]
        for wx in (-0.35, 0.35, 1.05):
            parts.append(b1.add_box(f"Wh_{wx}", (0.48, 2.1, 0.62), (wx, -0.22, 0.52), swatch=None, mat=m["wheat"]))
        for py in (-0.82, -0.18, 0.46):
            parts.append(b1.add_sph(f"Pm_{py}", 0.24, (-1.12, py, 0.38), (1.15, 1.15, 0.78), swatch=None, mat=m["pump"], seg=8, ring=5))
    else:  # lv 5
        parts = [
            b1.add_box("Base", (4.6, 3.8, 0.26), (0, 0, 0.13), swatch=None, mat=m["grass"]),
            b1.add_box("Plot", (2.8, 3.1, 0.18), (-0.72, -0.10, 0.30), swatch=None, mat=m["soil"]),
            # Windmill silo
            b1.add_cyl("Silo", 0.96, 0.72, 2.95, 10, (1.36, 0.52, 1.72), swatch=None, mat=m["plaster"]),
            b1.add_cyl("SiloB", 1.04, 0.96, 0.56, 10, (1.36, 0.52, 0.54), swatch=None, mat=m["stone"]),
            b1.add_cyl("SiloRoof", 0.88, 0.08, 0.96, 10, (1.36, 0.52, 3.66), swatch=None, mat=m["terra"]),
            b1.add_box("Hub", (0.28, 0.28, 0.28), (1.36, -0.34, 2.78), swatch=None, mat=m["wood_d"]),
            b1.add_box("Sail1", (0.34, 0.08, 2.55), (1.36, -0.44, 2.78), (0, math.radians(28), 0), swatch=None, mat=m["thatch"]),
            b1.add_box("Sail2", (2.55, 0.08, 0.34), (1.36, -0.44, 2.78), (0, math.radians(28), 0), swatch=None, mat=m["thatch"]),
            b1.add_box("Crate", (0.62, 0.52, 0.48), (1.28, -1.18, 0.50), swatch=None, mat=m["wood"]),
        ]
        for wx in (-1.62, -0.92, -0.22):
            parts.append(b1.add_box(f"Wh5_{wx}", (0.50, 2.55, 0.82), (wx, -0.10, 0.72), swatch=None, mat=m["wheat"]))
        for py in (-1.18, -0.52):
            parts.append(b1.add_sph(f"Pm5_{py}", 0.26, (0.42, py, 0.44), (1.15, 1.15, 0.78), swatch=None, mat=m["pump"], seg=8, ring=5))
    return _export_bld(parts, f"Farm_Lv{lv}", f"farm_lv{lv}.glb")


def build_workshop(lv):
    bpy.ops.wm.read_factory_settings(use_empty=True)
    m = _mats()
    if lv == 1:
        parts = [
            b1.add_box("Base", (2.6, 2.2, 0.20), (0, 0, 0.10), swatch=None, mat=m["stone"]),
            b1.add_box("PostL", (0.18, 0.18, 1.80), (-1.06, -0.82, 1.00), swatch=None, mat=m["wood_d"]),
            b1.add_box("PostR", (0.18, 0.18, 1.80), (1.06, -0.82, 1.00), swatch=None, mat=m["wood_d"]),
            b1.add_box("BackW", (2.36, 0.24, 1.98), (0, 0.84, 1.14), swatch=None, mat=m["wood"]),
            b1.add_box("Awning", (2.68, 2.22, 0.18), (0, 0.0, 2.02), (math.radians(-12), 0, 0), swatch=None, mat=m["thatch"]),
            b1.add_box("Bench", (1.28, 0.62, 0.66), (-0.36, -0.18, 0.52), swatch=None, mat=m["wood"]),
            b1.add_box("Anvil", (0.46, 0.28, 0.34), (0.68, -0.22, 0.38), swatch=None, mat=m["iron"]),
        ]
    elif lv == 3:
        parts = [
            b1.add_box("Base", (3.6, 2.8, 0.30), (0, 0, 0.15), swatch=None, mat=m["stone"]),
            b1.add_box("Wall", (3.2, 2.4, 1.92), (0, 0, 1.24), swatch=None, mat=m["stone"]),
            b1.add_box("Forge", (0.96, 0.24, 0.92), (-0.64, -1.22, 0.78), swatch=None, mat=m["glow_red"]),
            b1.add_box("ForgeArch", (1.22, 0.32, 0.24), (-0.64, -1.26, 1.32), swatch=None, mat=m["stone_d"]),
            b1.add_box("Chim", (0.64, 0.64, 2.1), (-0.98, 0.42, 3.05), swatch=None, mat=m["stone_d"]),
            b1.add_box("Anvil", (0.56, 0.34, 0.42), (0.78, -1.52, 0.36), swatch=None, mat=m["iron"]),
            b1.add_cyl("Barrel", 0.28, 0.26, 0.62, 8, (1.36, -1.04, 0.46), swatch=None, mat=m["wood_d"]),
            b1.add_box("Win", (0.56, 0.14, 0.56), (0.86, -1.22, 1.36), swatch=None, mat=m["win"]),
        ]
        parts.extend(b1.add_pitched_roof("Roof", 3.86, 3.06, 1.44, (0, 0, 2.16), m["terra"], m["wood_d"], m["stone"], axis='X', gable_swatch="cloth_cream"))
    else:  # lv 5
        parts = [
            b1.add_box("Base", (4.6, 3.6, 0.38), (0, 0, 0.19), swatch=None, mat=m["stone_d"]),
            b1.add_box("Wall", (4.0, 3.0, 2.38), (0, 0, 1.56), swatch=None, mat=m["stone"]),
            b1.add_box("Forge", (1.24, 0.28, 1.18), (0, -1.52, 0.96), swatch=None, mat=m["glow_red"]),
            b1.add_box("Arch", (1.56, 0.38, 0.28), (0, -1.56, 1.64), swatch=None, mat=m["iron"]),
            b1.add_box("ChimL", (0.68, 0.68, 2.4), (-1.42, 0.52, 3.72), swatch=None, mat=m["stone_d"]),
            b1.add_box("ChimR", (0.68, 0.68, 2.4), (1.42, 0.52, 3.72), swatch=None, mat=m["stone_d"]),
            b1.add_box("EmberL", (0.48, 0.48, 0.16), (-1.42, 0.52, 4.94), swatch=None, mat=m["glow_red"]),
            b1.add_box("EmberR", (0.48, 0.48, 0.16), (1.42, 0.52, 4.94), swatch=None, mat=m["glow_red"]),
            # Side gear / waterwheel
            b1.add_cyl("Gear", 0.78, 0.78, 0.24, 10, (2.16, 0, 1.48), (0, math.radians(90), 0), swatch=None, mat=m["gold"]),
            b1.add_box("Ingots", (0.68, 0.42, 0.32), (-1.38, -1.86, 0.36), swatch=None, mat=m["gold"]),
            b1.add_box("Anvil5", (0.64, 0.38, 0.48), (1.26, -1.86, 0.42), swatch=None, mat=m["iron"]),
            b1.add_box("Banner", (0.42, 0.08, 0.88), (-1.62, -1.62, 1.92), swatch=None, mat=m["banner"]),
            b1.add_box("BannerR", (0.42, 0.08, 0.88), (1.62, -1.62, 1.92), swatch=None, mat=m["banner"]),
        ]
        parts.extend(b1.add_pitched_roof("Roof", 4.66, 3.66, 1.66, (0, 0, 2.72), m["slate"], m["gold"], m["stone"], axis='X', gable_swatch="cloth_cream"))
    return _export_bld(parts, f"Workshop_Lv{lv}", f"workshop_lv{lv}.glb")


def main():
    entries = [
        (build_house(1), "House Lv1"),
        (build_house(3), "House Lv3"),
        (build_house(5), "House Lv5"),
        (build_farm(1), "Farm Lv1"),
        (build_farm(3), "Farm Lv3"),
        (build_farm(5), "Farm Lv5"),
        (build_workshop(1), "Workshop Lv1"),
        (build_workshop(3), "Workshop Lv3"),
        (build_workshop(5), "Workshop Lv5"),
    ]
    bpy.ops.wm.read_factory_settings(use_empty=True)
    for i, (p, _) in enumerate(entries):
        row, col = divmod(i, 3)
        bpy.ops.import_scene.gltf(filepath=str(p))
        for o in bpy.context.selected_objects:
            if o.type == 'MESH' and o.parent is None:
                o.location = (-5.5 + col * 5.5, -row * 5.0, 0)
    ru.save_packed_blend(OUT_BLEND)
    ah.render_catalog_grid(
        entries, OUT_PREV,
        "Wave 7 — Building Upgrade Tiers (Lv1 / Lv3 / Lv5)",
        "models/buildings_tiers/ | House, Farm & Workshop visual progression",
        cols=3, rows=3, tmp_prefix="w7blds",
    )
    print("=== WAVE 7 BUILDING TIERS DONE ===")


if __name__ == "__main__":
    main()
