"""Build Wave 11 — Old Umbrella (Closed & Open), Stone Bench, and Small Room Furniture (6 GLBs in models/props/):
  1. prop_umbrella_old_closed.glb  (舊雨傘・收起)
  2. prop_umbrella_old_open.glb    (舊雨傘・撐開)
  3. prop_stone_bench.glb          (石椅)
  4. prop_room_bed.glb             (小房間的床)
  5. prop_room_low_table.glb       (小房間的矮桌)
  6. prop_room_bookshelf.glb       (小房間的書架)
Saves blend/wave11_props_room.blend and previews/wave11_props_room.png.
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

OUT_DIR = BASE_DIR / "models" / "props"
OUT_BLEND = BASE_DIR / "blend" / "wave11_props_room.blend"
OUT_PREV = BASE_DIR / "previews" / "wave11_props_room.png"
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


def _j_handle(m_wood, base_z=0.14):
    """Curved J-hook wooden umbrella handle starting at z=base_z going down and curling back."""
    pts = [
        (0.0, 0.0, base_z, 0.026, m_wood),
        (0.0, 0.0, base_z - 0.10, 0.026, m_wood),
        (0.035, 0.0, base_z - 0.155, 0.025, m_wood),
        (0.095, 0.0, base_z - 0.16, 0.024, m_wood),
        (0.135, 0.0, base_z - 0.115, 0.022, m_wood),
    ]
    return ah.add_chain("UmbHdl", pts, seg=7)


def build_umbrella_closed():
    bpy.ops.wm.read_factory_settings(use_empty=True)
    m_wood = ah.srgb_mat("uc_wood", (118, 74, 42), roughness=0.78)
    m_cloth = ah.srgb_mat("uc_cloth", (92, 108, 128), roughness=0.86)     # faded slate blue
    m_cloth2 = ah.srgb_mat("uc_cloth2", (156, 138, 108), roughness=0.88)  # worn patch/stripe
    m_strap = ah.srgb_mat("uc_strap", (96, 62, 38), roughness=0.84)
    m_brass = ah.srgb_mat("uc_brass", (184, 152, 82), roughness=0.38, metallic=0.76)

    parts = _j_handle(m_wood, base_z=0.22)
    parts.extend([
        b1.add_cyl("UcShaft", 0.022, 0.020, 0.24, 7, (0, 0, 0.30), swatch=None, mat=m_wood),
        # Rolled tapered folded canopy (slightly organic 8-sided folds)
        b1.add_cyl("UcFold1", 0.056, 0.094, 0.42, 8, (0, 0, 0.56), swatch=None, mat=m_cloth),
        b1.add_cyl("UcFold2", 0.094, 0.042, 0.48, 8, (0, 0, 0.98), swatch=None, mat=m_cloth),
        b1.add_box("UcPatch", (0.042, 0.088, 0.14), (0.072, 0.01, 0.86), (0, math.radians(-10), 0.2), swatch=None, mat=m_cloth2, bevel=0.008),
        b1.add_cyl("UcStrap", 0.084, 0.084, 0.065, 10, (0, 0, 0.68), swatch=None, mat=m_strap),
        b1.add_sph("UcBtn", 0.022, (0, -0.084, 0.68), swatch=None, mat=m_brass, seg=6, ring=4),
        b1.add_cyl("UcFerrule", 0.032, 0.010, 0.18, 7, (0, 0, 1.30), swatch=None, mat=m_brass),
    ])
    return _export_prop(parts, "Prop_UmbrellaOldClosed", "prop_umbrella_old_closed.glb")


def build_umbrella_open():
    bpy.ops.wm.read_factory_settings(use_empty=True)
    m_wood = ah.srgb_mat("uo_wood", (118, 74, 42), roughness=0.78)
    m_cloth = ah.srgb_mat("uo_cloth", (92, 108, 128), roughness=0.86)
    m_cloth2 = ah.srgb_mat("uo_cloth2", (156, 138, 108), roughness=0.88)
    m_rib = ah.srgb_mat("uo_rib", (92, 84, 74), roughness=0.55, metallic=0.45)
    m_brass = ah.srgb_mat("uo_brass", (184, 152, 82), roughness=0.38, metallic=0.76)

    parts = _j_handle(m_wood, base_z=0.22)
    parts.extend([
        b1.add_cyl("UoShaft", 0.022, 0.020, 1.12, 7, (0, 0, 0.74), swatch=None, mat=m_wood),
        b1.add_cyl("UoRunner", 0.040, 0.040, 0.06, 8, (0, 0, 0.94), swatch=None, mat=m_brass),
        b1.add_cyl("UoFerrule", 0.036, 0.010, 0.18, 7, (0, 0, 1.40), swatch=None, mat=m_brass),
    ])
    # 8-panel faceted dome canopy with slight scallop and 1 worn patched panel
    n = 8
    r_mid = 0.42
    r_rim = 0.68
    z_top = 1.32
    z_mid = 1.18
    z_rim = 0.94
    for i in range(n):
        a0 = i * (2 * math.pi / n)
        a1 = (i + 1) * (2 * math.pi / n)
        am = (a0 + a1) * 0.5
        bm = bmesh.new()
        v_top = bm.verts.new((0, 0, z_top))
        v_m0 = bm.verts.new((math.cos(a0) * r_mid, math.sin(a0) * r_mid, z_mid))
        v_m1 = bm.verts.new((math.cos(a1) * r_mid, math.sin(a1) * r_mid, z_mid))
        v_r0 = bm.verts.new((math.cos(a0) * r_rim, math.sin(a0) * r_rim, z_rim))
        v_r1 = bm.verts.new((math.cos(a1) * r_rim, math.sin(a1) * r_rim, z_rim))
        bm.faces.new([v_top, v_m0, v_m1])
        bm.faces.new([v_m0, v_r0, v_r1, v_m1])
        bmesh.ops.recalc_face_normals(bm, faces=bm.faces[:])
        me = bpy.data.meshes.new(f"UoPan_{i}")
        bm.to_mesh(me)
        bm.free()
        po = bpy.data.objects.new(f"UoPan_{i}", me)
        bpy.context.scene.collection.objects.link(po)
        # Solidify slightly so canopy is double-sided in Bevy
        mod = po.modifiers.new("Solid", 'SOLIDIFY')
        mod.thickness = 0.018
        mod.offset = 0.0
        bpy.context.view_layer.objects.active = po
        bpy.ops.object.modifier_apply(modifier="Solid")
        ru.set_flat_shading(po, True)
        po.data.materials.append(m_cloth2 if i == 2 else (m_cloth if i % 2 == 0 else ah.srgb_mat(f"uo_alt_{i}", (104, 118, 134), roughness=0.86)))
        parts.append(po)
        # Rib strut underneath
        rx, ry = math.cos(a0) * 0.34, math.sin(a0) * 0.34
        parts.extend(ah.add_chain(f"UoRib_{i}", [
            (0.0, 0.0, 0.94, 0.012, m_rib),
            (rx, ry, 1.12, 0.011, m_rib),
        ], seg=5))
        # Subtle worn patch on panel 5
        if i == 5:
            parts.append(b1.add_box("UoPatch", (0.18, 0.14, 0.03),
                                    (math.cos(am) * 0.48, math.sin(am) * 0.48, 1.10),
                                    (math.radians(32), 0, am + math.pi * 0.5), swatch=None, mat=m_cloth2, bevel=0.006))
    return _export_prop(parts, "Prop_UmbrellaOldOpen", "prop_umbrella_old_open.glb")


def build_stone_bench():
    bpy.ops.wm.read_factory_settings(use_empty=True)
    m_st = ah.srgb_mat("sb_st", (158, 162, 170), roughness=0.86)
    m_st_d = ah.srgb_mat("sb_std", (116, 120, 128), roughness=0.90)
    m_moss = ah.srgb_mat("sb_moss", (96, 152, 74), roughness=0.84)
    parts = [
        # Thick carved stone seat slab
        b1.add_box("SbSeat", (1.88, 0.64, 0.18), (0, 0, 0.56), swatch=None, mat=m_st, bevel=0.035),
        b1.add_box("SbLip", (1.94, 0.68, 0.08), (0, 0, 0.46), swatch=None, mat=m_st_d, bevel=0.02),
    ]
    for sx in (-0.64, 0.64):
        parts.extend([
            b1.add_box(f"SbLeg_{sx}", (0.26, 0.46, 0.36), (sx, 0, 0.24), swatch=None, mat=m_st, bevel=0.025),
            b1.add_box(f"SbFoot_{sx}", (0.34, 0.56, 0.10), (sx, 0, 0.05), swatch=None, mat=m_st_d, bevel=0.02),
        ])
    # Cross stretcher & subtle moss touches
    parts.extend([
        b1.add_box("SbStr", (1.12, 0.18, 0.12), (0, 0, 0.20), swatch=None, mat=m_st_d, bevel=0.02),
        b1.add_sph("SbMoss1", 0.14, (-0.72, 0.16, 0.65), (1.2, 0.85, 0.35), swatch=None, mat=m_moss, seg=6, ring=4),
        b1.add_sph("SbMoss2", 0.10, (0.68, -0.22, 0.11), (1.1, 0.9, 0.45), swatch=None, mat=m_moss, seg=6, ring=4),
    ])
    return _export_prop(parts, "Prop_StoneBench", "prop_stone_bench.glb")


def build_room_bed():
    bpy.ops.wm.read_factory_settings(use_empty=True)
    m_wood = ah.srgb_mat("bd_wood", (134, 86, 48), roughness=0.78)
    m_wood_d = ah.srgb_mat("bd_woodd", (92, 56, 32), roughness=0.84)
    m_sheet = ah.srgb_mat("bd_sheet", (246, 240, 226), roughness=0.86)
    m_quilt = ah.srgb_mat("bd_quilt", (196, 108, 76), roughness=0.82)  # cozy terracotta-coral quilt
    m_trim = ah.srgb_mat("bd_trim", (236, 198, 128), roughness=0.80)
    parts = [
        # Bed frame & legs
        b1.add_box("BdFrame", (1.24, 2.04, 0.24), (0, 0, 0.34), swatch=None, mat=m_wood, bevel=0.025),
        # Headboard & footboard
        b1.add_box("BdHead", (1.30, 0.14, 0.96), (0, 0.98, 0.62), swatch=None, mat=m_wood_d, bevel=0.03),
        b1.add_box("BdHeadCap", (1.38, 0.18, 0.10), (0, 0.98, 1.12), swatch=None, mat=m_wood, bevel=0.025),
        b1.add_box("BdFoot", (1.30, 0.12, 0.56), (0, -0.98, 0.42), swatch=None, mat=m_wood_d, bevel=0.025),
        # Mattress
        b1.add_box("BdMat", (1.12, 1.86, 0.26), (0, 0, 0.54), swatch=None, mat=m_sheet, bevel=0.05),
        # Pillow
        b1.add_box("BdPillow", (0.86, 0.44, 0.20), (0, 0.62, 0.74), (math.radians(8), 0, 0), swatch=None, mat=m_sheet, bevel=0.06),
        # Folded cozy quilt covering lower 2/3 of bed
        b1.add_box("BdQuilt", (1.20, 1.24, 0.22), (0, -0.28, 0.63), swatch=None, mat=m_quilt, bevel=0.055),
        b1.add_box("BdFold", (1.22, 0.26, 0.26), (0, 0.26, 0.66), swatch=None, mat=m_trim, bevel=0.055),
    ]
    for lx in (-0.54, 0.54):
        for ly in (-0.94, 0.94):
            parts.append(b1.add_box(f"BdLeg_{lx}_{ly}", (0.14, 0.14, 0.26), (lx, ly, 0.13), swatch=None, mat=m_wood_d, bevel=0.02))
    return _export_prop(parts, "Prop_RoomBed", "prop_room_bed.glb")


def build_room_low_table():
    bpy.ops.wm.read_factory_settings(use_empty=True)
    m_top = ah.srgb_mat("lt_top", (158, 106, 58), roughness=0.72)
    m_leg = ah.srgb_mat("lt_leg", (108, 68, 38), roughness=0.80)
    m_runner = ah.srgb_mat("lt_run", (234, 218, 186), roughness=0.86)
    m_cup = ah.srgb_mat("lt_cup", (246, 242, 232), roughness=0.28)
    m_tea = ah.srgb_mat("lt_tea", (128, 178, 88), roughness=0.18)
    parts = [
        b1.add_box("LtTop", (1.28, 0.84, 0.10), (0, 0, 0.44), swatch=None, mat=m_top, bevel=0.025),
        b1.add_box("LtApron", (1.10, 0.68, 0.10), (0, 0, 0.35), swatch=None, mat=m_leg, bevel=0.015),
        b1.add_box("LtRun", (0.44, 0.86, 0.024), (0, 0, 0.495), swatch=None, mat=m_runner, bevel=0.008),
        # Cute little teacup on top
        b1.add_cyl("LtCup", 0.068, 0.082, 0.10, 8, (0.34, -0.14, 0.54), swatch=None, mat=m_cup),
        b1.add_cyl("LtTea", 0.068, 0.068, 0.02, 8, (0.34, -0.14, 0.585), swatch=None, mat=m_tea),
    ]
    for lx in (-0.50, 0.50):
        for ly in (-0.30, 0.30):
            parts.append(b1.add_box(f"LtLeg_{lx}_{ly}", (0.12, 0.12, 0.40), (lx, ly, 0.20), swatch=None, mat=m_leg, bevel=0.02))
    return _export_prop(parts, "Prop_RoomLowTable", "prop_room_low_table.glb")


def build_room_bookshelf():
    bpy.ops.wm.read_factory_settings(use_empty=True)
    m_wood = ah.srgb_mat("bs_wood", (134, 86, 48), roughness=0.78)
    m_dark = ah.srgb_mat("bs_dark", (92, 56, 32), roughness=0.84)
    book_mats = [
        ah.srgb_mat("bk_red", (184, 62, 56), roughness=0.76),
        ah.srgb_mat("bk_blu", (58, 102, 162), roughness=0.76),
        ah.srgb_mat("bk_grn", (72, 146, 86), roughness=0.76),
        ah.srgb_mat("bk_yel", (222, 178, 68), roughness=0.76),
        ah.srgb_mat("bk_pur", (128, 76, 152), roughness=0.76),
    ]
    m_jar = ah.srgb_mat("bs_jar", (112, 178, 172), roughness=0.32)
    parts = [
        # Back panel, sides, top crown, base
        b1.add_box("BsBack", (1.28, 0.08, 1.92), (0, 0.20, 0.98), swatch=None, mat=m_dark, bevel=0.01),
        b1.add_box("BsSideL", (0.10, 0.46, 1.92), (-0.60, 0.0, 0.98), swatch=None, mat=m_wood, bevel=0.02),
        b1.add_box("BsSideR", (0.10, 0.46, 1.92), (0.60, 0.0, 0.98), swatch=None, mat=m_wood, bevel=0.02),
        b1.add_box("BsTop", (1.42, 0.54, 0.12), (0, -0.02, 1.96), swatch=None, mat=m_wood, bevel=0.025),
        b1.add_box("BsBase", (1.36, 0.50, 0.14), (0, 0.0, 0.07), swatch=None, mat=m_dark, bevel=0.02),
    ]
    # 3 interior shelves + colorful books
    shelf_zs = (0.48, 0.98, 1.48)
    for si, sz in enumerate(shelf_zs):
        parts.append(b1.add_box(f"BsSh_{si}", (1.16, 0.42, 0.07), (0, 0.0, sz), swatch=None, mat=m_wood, bevel=0.012))
    # Populate shelves cleanly with varied height/thickness/tilt books
    layout = [
        (0.515, [(-0.46, 0.08, 0.34, 0, 0), (-0.36, 0.10, 0.38, 0, 1), (-0.25, 0.09, 0.32, 0, 2),
                 (-0.14, 0.10, 0.36, 6, 3), (0.28, 0.09, 0.34, 0, 4), (0.39, 0.10, 0.36, 0, 0)]),
        (1.015, [(-0.44, 0.10, 0.36, 0, 1), (-0.32, 0.08, 0.30, 0, 3), (-0.22, 0.11, 0.38, 0, 2),
                 (0.18, 0.09, 0.34, -8, 0), (0.32, 0.10, 0.36, 0, 4), (0.44, 0.08, 0.32, 0, 1)]),
        (1.515, [(-0.42, 0.09, 0.34, 0, 4), (-0.31, 0.10, 0.36, 0, 2), (-0.20, 0.09, 0.30, 0, 0),
                 (0.24, 0.10, 0.34, 0, 3)]),
    ]
    for z_top, books in layout:
        for bi, (bx, bw, bh, tilt, mi) in enumerate(books):
            parts.append(b1.add_box(f"Bk_{z_top}_{bi}", (bw, 0.28, bh), (bx, -0.02, z_top + bh * 0.5),
                                    (0, math.radians(tilt), 0), swatch=None, mat=book_mats[mi], bevel=0.008))
    # Cute ceramic jar accent on top shelf
    parts.append(b1.add_cyl("BsJar", 0.10, 0.08, 0.22, 8, (0.44, -0.02, 1.625), swatch=None, mat=m_jar))
    return _export_prop(parts, "Prop_RoomBookshelf", "prop_room_bookshelf.glb")


def main():
    entries = [
        (build_umbrella_closed(), "Old Umbrella (Closed)"),
        (build_umbrella_open(), "Old Umbrella (Open)"),
        (build_stone_bench(), "Stone Bench"),
        (build_room_bed(), "Room Bed"),
        (build_room_low_table(), "Room Low Table"),
        (build_room_bookshelf(), "Room Bookshelf"),
    ]
    bpy.ops.wm.read_factory_settings(use_empty=True)
    for i, (gp, _) in enumerate(entries):
        bpy.ops.import_scene.gltf(filepath=str(gp))
        for o in bpy.context.selected_objects:
            if o.type == 'MESH' and o.parent is None:
                o.location = (-5.5 + i * 2.2, 0, 0)
    ru.save_packed_blend(OUT_BLEND)
    ah.render_catalog_grid(
        entries, OUT_PREV,
        "Wave 11 — Old Umbrellas, Stone Bench & Room Furniture (6 GLBs)",
        "models/props/ | Umbrella Closed/Open, Stone Bench, Bed, Low Table, Bookshelf",
        cols=3, rows=2, tmp_prefix="w11pr",
    )
    print("=== WAVE 11 PROPS & ROOM FURNITURE DONE ===")


if __name__ == "__main__":
    main()
