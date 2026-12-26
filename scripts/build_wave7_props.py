"""Build Wave 7 Scene Props (Item #5 — distinct props so forest & ore hills look different):
- prop_flower_patch.glb   (花叢)
- prop_dead_tree.glb      (枯木)
- prop_rock_cluster.glb   (岩石)
- prop_wooden_fence.glb   (柵欄)
- prop_village_well.glb   (水井)
- prop_signpost.glb       (路牌)
Saves blend/wave7_props.blend and previews/wave7_props.png.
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

OUT_DIR = BASE_DIR / "models" / "props"
OUT_BLEND = BASE_DIR / "blend" / "wave7_props.blend"
OUT_PREV = BASE_DIR / "previews" / "wave7_props.png"
for d in (OUT_DIR, OUT_BLEND.parent, OUT_PREV.parent):
    d.mkdir(parents=True, exist_ok=True)


def _export_prop(parts, name, filename):
    obj = ck.join_objects(parts, name)
    bpy.context.view_layer.update()
    min_z = min((obj.matrix_world @ v.co).z for v in obj.data.vertices)
    for v in obj.data.vertices:
        v.co.z -= min_z
    obj.data.update()
    out = OUT_DIR / filename
    bpy.ops.file.pack_all()
    bpy.ops.export_scene.gltf(filepath=str(out), export_format='GLB', export_yup=True, export_materials='EXPORT')
    print(f"Exported PROP -> {out}")
    return out


def build_flower_patch():
    bpy.ops.wm.read_factory_settings(use_empty=True)
    m_grass = ah.srgb_mat("fl_grass", (92, 168, 72), roughness=0.78)
    m_leaf = ah.srgb_mat("fl_leaf", (64, 134, 58), roughness=0.80)
    m_center = ah.srgb_mat("fl_center", (248, 206, 62), roughness=0.55)
    cols = [
        ah.srgb_mat("fl_pink", (246, 128, 168), roughness=0.52),
        ah.srgb_mat("fl_yel", (250, 218, 74), roughness=0.52),
        ah.srgb_mat("fl_wht", (250, 248, 242), roughness=0.52),
        ah.srgb_mat("fl_sky", (118, 198, 248), roughness=0.52),
    ]
    parts = [
        b1.add_sph("FlBase", 0.56, (0, 0, 0.10), (1.28, 1.08, 0.24), swatch=None, mat=m_grass, seg=9, ring=5),
    ]
    # Grass blades
    for i, (gx, gy, h, rx, ry) in enumerate((
        (-0.36, 0.14, 0.42, 14, -18), (0.38, -0.10, 0.38, -16, 20),
        (0.06, 0.28, 0.44, 20, 6), (-0.18, -0.26, 0.36, -18, -12), (0.22, 0.22, 0.40, 10, 16),
    )):
        parts.append(b1.add_cyl(f"Blade_{i}", 0.06, 0.01, h, 4, (gx, gy, h * 0.5 + 0.08), (math.radians(rx), math.radians(ry), 0), swatch=None, mat=m_leaf))
    # Flowers
    for i, (fx, fy, fz, mm) in enumerate((
        (-0.28, -0.06, 0.38, cols[0]), (0.20, 0.16, 0.44, cols[1]),
        (0.0, -0.22, 0.36, cols[2]), (0.34, -0.20, 0.34, cols[3]),
        (-0.08, 0.20, 0.42, cols[0]), (-0.42, 0.18, 0.32, cols[2]),
        (0.08, 0.02, 0.46, cols[1]),
    )):
        parts.append(b1.add_cyl(f"Stem_{i}", 0.02, 0.02, fz - 0.08, 5, (fx, fy, (fz - 0.08) * 0.5 + 0.08), swatch=None, mat=m_leaf))
        parts.append(b1.add_sph(f"Pet_{i}", 0.11, (fx, fy, fz), (1.05, 1.05, 0.48), swatch=None, mat=mm, seg=7, ring=4))
        parts.append(b1.add_sph(f"Ctr_{i}", 0.048, (fx, fy, fz + 0.04), swatch=None, mat=m_center, seg=6, ring=4))
    return _export_prop(parts, "Prop_FlowerPatch", "prop_flower_patch.glb")


def build_dead_tree():
    bpy.ops.wm.read_factory_settings(use_empty=True)
    m_bark = ah.srgb_mat("dt_bark", (104, 78, 58), roughness=0.90)
    m_dark = ah.srgb_mat("dt_dark", (72, 54, 42), roughness=0.92)
    m_moss = ah.srgb_mat("dt_moss", (92, 134, 68), roughness=0.84)
    parts = [
        b1.add_cyl("DtRoot", 0.42, 0.26, 0.46, 7, (0, 0, 0.23), swatch=None, mat=m_dark),
        b1.add_cyl("DtTrunk1", 0.26, 0.19, 1.24, 7, (0.04, 0.02, 1.00), (math.radians(6), math.radians(-8), 0), swatch=None, mat=m_bark),
        b1.add_cyl("DtTrunk2", 0.19, 0.10, 1.18, 6, (-0.08, 0.12, 2.02), (math.radians(-10), math.radians(14), 0), swatch=None, mat=m_bark),
        b1.add_cyl("DtBr1", 0.11, 0.03, 0.96, 5, (0.34, -0.06, 1.82), (math.radians(-18), math.radians(52), 0), swatch=None, mat=m_bark),
        b1.add_cyl("DtBr2", 0.09, 0.025, 0.84, 5, (-0.36, 0.14, 2.20), (math.radians(16), math.radians(-58), 0), swatch=None, mat=m_bark),
        b1.add_cyl("DtBr3", 0.08, 0.02, 0.68, 5, (0.04, 0.18, 2.46), (math.radians(32), math.radians(24), 0), swatch=None, mat=m_bark),
        b1.add_cyl("DtLog", 0.14, 0.12, 0.92, 6, (0.46, -0.26, 0.13), (math.radians(82), 0, math.radians(38)), swatch=None, mat=m_dark),
        b1.add_sph("DtMoss", 0.24, (-0.24, -0.18, 0.10), (1.1, 0.9, 0.55), swatch=None, mat=m_moss, seg=7, ring=4),
    ]
    return _export_prop(parts, "Prop_DeadTree", "prop_dead_tree.glb")


def build_rock_cluster():
    bpy.ops.wm.read_factory_settings(use_empty=True)
    m_st1 = ah.srgb_mat("rk_st1", (134, 140, 150), roughness=0.88)
    m_st2 = ah.srgb_mat("rk_st2", (98, 104, 114), roughness=0.90)
    m_moss = ah.srgb_mat("rk_moss", (96, 154, 74), roughness=0.84)
    parts = [
        b1.add_sph("RkBig", 0.56, (-0.08, 0.08, 0.44), (1.08, 0.94, 0.96), (0.12, 0.2, 0.4), swatch=None, mat=m_st1, seg=6, ring=4),
        b1.add_sph("RkMed", 0.38, (0.46, -0.14, 0.28), (1.12, 0.92, 0.86), (-0.1, 0.3, -0.5), swatch=None, mat=m_st2, seg=6, ring=4),
        b1.add_sph("RkSm1", 0.24, (-0.52, -0.24, 0.16), (1.15, 0.90, 0.72), (0, 0.2, 0.6), swatch=None, mat=m_st2, seg=6, ring=4),
        b1.add_sph("RkSm2", 0.18, (0.14, -0.44, 0.12), (1.2, 0.88, 0.66), swatch=None, mat=m_st1, seg=5, ring=3),
        b1.add_sph("RkMoss", 0.28, (-0.12, 0.16, 0.86), (1.15, 0.95, 0.32), swatch=None, mat=m_moss, seg=6, ring=3),
    ]
    return _export_prop(parts, "Prop_RockCluster", "prop_rock_cluster.glb")


def build_wooden_fence():
    bpy.ops.wm.read_factory_settings(use_empty=True)
    m_wood = ah.srgb_mat("fn_wood", (152, 102, 58), roughness=0.82)
    m_dark = ah.srgb_mat("fn_dark", (108, 68, 38), roughness=0.86)
    parts = []
    for px in (-1.05, 0.0, 1.05):
        parts.append(b1.add_box(f"Post_{px}", (0.18, 0.18, 1.12), (px, 0, 0.56), swatch=None, mat=m_dark, bevel=0.025))
        parts.append(b1.add_cyl(f"Cap_{px}", 0.14, 0.04, 0.16, 4, (px, 0, 1.18), (0, 0, math.radians(45)), swatch=None, mat=m_wood))
    for rz in (0.38, 0.78):
        parts.append(b1.add_box(f"Rail_{rz}", (2.28, 0.10, 0.16), (0, -0.02, rz), swatch=None, mat=m_wood, bevel=0.02))
    return _export_prop(parts, "Prop_WoodenFence", "prop_wooden_fence.glb")


def build_village_well():
    bpy.ops.wm.read_factory_settings(use_empty=True)
    m_stone = ah.srgb_mat("wl_stone", (152, 156, 166), roughness=0.86)
    m_stone_d = ah.srgb_mat("wl_stoned", (112, 118, 128), roughness=0.88)
    m_wood = ah.srgb_mat("wl_wood", (134, 86, 48), roughness=0.82)
    m_roof = ah.srgb_mat("wl_roof", (72, 108, 162), roughness=0.72)
    m_water = ah.srgb_mat("wl_water", (62, 178, 224), roughness=0.12)
    m_rope = ah.srgb_mat("wl_rope", (214, 188, 134), roughness=0.88)
    parts = [
        b1.add_cyl("WlWall", 0.76, 0.76, 0.78, 12, (0, 0, 0.39), swatch=None, mat=m_stone),
        b1.add_cyl("WlRim", 0.84, 0.84, 0.16, 12, (0, 0, 0.82), swatch=None, mat=m_stone_d),
        b1.add_cyl("WlWater", 0.62, 0.62, 0.08, 10, (0, 0, 0.74), swatch=None, mat=m_water),
        b1.add_box("WlPostL", (0.16, 0.16, 1.48), (-0.72, 0, 1.48), swatch=None, mat=m_wood, bevel=0.02),
        b1.add_box("WlPostR", (0.16, 0.16, 1.48), (0.72, 0, 1.48), swatch=None, mat=m_wood, bevel=0.02),
        b1.add_cyl("WlAxle", 0.06, 0.06, 1.56, 8, (0, 0, 1.48), (0, math.radians(90), 0), swatch=None, mat=m_wood),
        b1.add_cyl("WlRope", 0.025, 0.025, 0.56, 6, (0, 0, 1.20), swatch=None, mat=m_rope),
        b1.add_cyl("WlBucket", 0.16, 0.13, 0.24, 8, (0, 0, 0.94), swatch=None, mat=m_wood),
    ]
    parts.extend(b1.add_pitched_roof("WlRoof", 1.98, 1.38, 0.64, (0, 0, 2.08), m_roof, m_wood, m_wood, axis='X', gable_swatch="cloth_cream"))
    return _export_prop(parts, "Prop_VillageWell", "prop_village_well.glb")


def build_signpost():
    bpy.ops.wm.read_factory_settings(use_empty=True)
    m_wood = ah.srgb_mat("sp_wood", (142, 92, 52), roughness=0.82)
    m_board = ah.srgb_mat("sp_board", (198, 152, 94), roughness=0.78)
    m_stone = ah.srgb_mat("sp_stone", (138, 142, 150), roughness=0.88)
    m_iron = ah.srgb_mat("sp_iron", (74, 78, 86), roughness=0.42, metallic=0.72)
    parts = [
        b1.add_sph("SpBase1", 0.26, (-0.12, 0.04, 0.10), (1.1, 0.9, 0.52), swatch=None, mat=m_stone, seg=6, ring=3),
        b1.add_sph("SpBase2", 0.20, (0.16, -0.06, 0.08), (1.0, 0.9, 0.48), swatch=None, mat=m_stone, seg=6, ring=3),
        b1.add_box("SpPost", (0.18, 0.18, 2.06), (0, 0, 1.03), swatch=None, mat=m_wood, bevel=0.025),
        b1.add_box("SpBrd1", (0.98, 0.08, 0.28), (0.34, -0.10, 1.62), (0, 0, math.radians(-8)), swatch=None, mat=m_board, bevel=0.015),
        b1.add_cyl("SpArr1", 0.18, 0.02, 0.24, 4, (0.88, -0.18, 1.62), (0, math.radians(90), math.radians(-8)), swatch=None, mat=m_board),
        b1.add_box("SpBrd2", (0.88, 0.08, 0.26), (-0.30, -0.10, 1.24), (0, 0, math.radians(10)), swatch=None, mat=m_board, bevel=0.015),
        b1.add_cyl("SpArr2", 0.17, 0.02, 0.22, 4, (-0.78, -0.18, 1.24), (0, math.radians(-90), math.radians(10)), swatch=None, mat=m_board),
        b1.add_box("SpCap", (0.24, 0.24, 0.08), (0, 0, 2.08), swatch=None, mat=m_iron, bevel=0.015),
    ]
    return _export_prop(parts, "Prop_Signpost", "prop_signpost.glb")


def main():
    entries = [
        (build_flower_patch(), "Flower Patch"),
        (build_dead_tree(), "Dead Tree"),
        (build_rock_cluster(), "Rock Cluster"),
        (build_wooden_fence(), "Wooden Fence"),
        (build_village_well(), "Village Well"),
        (build_signpost(), "Signpost"),
    ]
    bpy.ops.wm.read_factory_settings(use_empty=True)
    for i, (p, _) in enumerate(entries):
        bpy.ops.import_scene.gltf(filepath=str(p))
        for o in bpy.context.selected_objects:
            if o.type == 'MESH' and o.parent is None:
                o.location = (-5.5 + i * 2.2, 0, 0)
    ru.save_packed_blend(OUT_BLEND)
    ah.render_catalog_grid(
        entries, OUT_PREV,
        "Wave 7 — Scene Props (Forest & Ore Hill Distinction)",
        "models/props/ | Flower Patch, Dead Tree, Rock Cluster, Fence, Well, Signpost",
        cols=3, rows=2, tmp_prefix="w7props",
    )
    print("=== WAVE 7 PROPS DONE ===")


if __name__ == "__main__":
    main()
