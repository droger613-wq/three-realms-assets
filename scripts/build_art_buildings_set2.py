"""Build Wave 4 Set 2 — 8 Art-Matched KayKit-Style Buildings (models/buildings_art/bld_09..16):
Faithfully modeled after Google Drive reference art (建築9–建築16):
9.  bld_09_apothecary.glb       (建築9 — 藥鋪: bay display window w/ potions, herb wreath, flowerbeds)
10. bld_10_fishery_dock.glb     (建築10 — 漁場碼頭: waterfront cabin, pile pier dock, moored rowboat, fishing net)
11. bld_11_watermill.glb        (建築11 — 磨坊水車: round turret spire tower + vertical spinning waterwheel anim!)
12. bld_12_smelter_foundry.glb  (建築12 — 熔爐廠房: tall smokestack, blazing molten stream, quench tank, woodshed)
13. bld_13_tailor_shop.glb      (建築13 — 裁縫鋪: striped awning, glowing arched window w/ colorful garments & bolts)
14. bld_14_restaurant.glb       (建築14 — 餐廳: slate-blue bistro, balcony fairy lights, patio awning & umbrella)
15. bld_15_warehouse_market.glb (建築15 — 倉庫市場: loft hoist beam, orange & sage striped awnings, produce crates)
16. bld_16_bamboo_path.glb      (建築16 — 竹林小徑: towering bamboo corridor, stepping stones, twin stone lanterns)
Saves blend/art_buildings_set2.blend and renders previews/18_art_buildings_set2_25d.png.
"""
import json
import math
from pathlib import Path
import sys

import bmesh
import bpy
from PIL import Image, ImageDraw

BASE_DIR = Path(__file__).resolve().parent.parent
sys.path.insert(0, str(BASE_DIR / "scripts"))
import render_utils as ru

PALETTE_PNG = BASE_DIR / "textures" / "three_realms_palette.png"
PALETTE_UV_JSON = BASE_DIR / "textures" / "three_realms_palette_uv.json"
OUT_DIR = BASE_DIR / "models" / "buildings_art"
OUT_BLEND = BASE_DIR / "blend" / "art_buildings_set2.blend"
OUT_PREV = BASE_DIR / "previews" / "18_art_buildings_set2_25d.png"
TMP_DIR = BASE_DIR / "previews" / "_tmp_art_bld2"
for d in (OUT_DIR, OUT_BLEND.parent, TMP_DIR):
    d.mkdir(parents=True, exist_ok=True)

with open(PALETTE_UV_JSON, "r", encoding="utf-8") as f:
    PUV = json.load(f)


def add_box(name, size, loc, rot=(0, 0, 0), swatch="cloth_cream", mat=None, bevel=0.025):
    bpy.ops.mesh.primitive_cube_add(size=1.0, location=loc, rotation=rot)
    o = bpy.context.active_object
    o.name = name
    o.scale = size
    bpy.ops.object.transform_apply(location=False, rotation=False, scale=True)
    if bevel > 0:
        bm = bmesh.new()
        bm.from_mesh(o.data)
        bmesh.ops.bevel(bm, geom=bm.edges[:], offset=bevel, segments=1, affect='EDGES', clamp_overlap=True)
        bm.to_mesh(o.data)
        bm.free()
    if swatch is not None:
        ru.assign_uv_swatch(o, swatch, PUV)
    ru.set_flat_shading(o, True)
    o.data.materials.append(mat)
    return o


def add_cyl(name, r1, r2, depth, verts, loc, rot=(0, 0, 0), swatch="hinoki_mid", mat=None):
    bpy.ops.mesh.primitive_cone_add(vertices=verts, radius1=r1, radius2=r2, depth=depth, location=loc, rotation=rot)
    o = bpy.context.active_object
    o.name = name
    if swatch is not None:
        ru.assign_uv_swatch(o, swatch, PUV)
    ru.set_flat_shading(o, True)
    o.data.materials.append(mat)
    return o


def add_sph(name, radius, loc, scale=(1, 1, 1), rot=(0, 0, 0), swatch="moss_green", mat=None, seg=8, ring=6):
    bpy.ops.mesh.primitive_uv_sphere_add(segments=seg, ring_count=ring, radius=radius, location=loc, rotation=rot)
    o = bpy.context.active_object
    o.name = name
    o.scale = scale
    bpy.ops.object.transform_apply(location=False, rotation=False, scale=True)
    if swatch is not None:
        ru.assign_uv_swatch(o, swatch, PUV)
    ru.set_flat_shading(o, True)
    o.data.materials.append(mat)
    return o


def add_pitched_roof(name, width, depth, height, loc, mat_roof, mat_trim, mat_gable, axis='X', gable_swatch="cloth_cream"):
    parts = []
    if axis == 'X':
        half_d = depth * 0.54
        slope_len = math.hypot(half_d, height)
        ang = math.atan2(height, half_d)
        for side in (-1, 1):
            parts.append(add_box(
                f"{name}_Slab_{side}", (width, slope_len + 0.18, 0.22),
                (loc[0], loc[1] + side * half_d * 0.50, loc[2] + height * 0.50),
                rot=(-side * ang, 0, 0), swatch="slate_blue", mat=mat_roof, bevel=0.025,
            ))
        parts.append(add_box(f"{name}_Ridge", (width + 0.18, 0.26, 0.26), (loc[0], loc[1], loc[2] + height + 0.06),
                             swatch="hinoki_dark", mat=mat_trim, bevel=0.03))
        bm = bmesh.new()
        gx0, gx1 = loc[0] - width * 0.42, loc[0] + width * 0.42
        yf, yb = loc[1] - depth * 0.45, loc[1] + depth * 0.45
        zb, zt = loc[2] - 0.02, loc[2] + height - 0.04
        l0, l1, l2 = bm.verts.new((gx0, yf, zb)), bm.verts.new((gx0, yb, zb)), bm.verts.new((gx0, loc[1], zt))
        r0, r1, r2 = bm.verts.new((gx1, yf, zb)), bm.verts.new((gx1, yb, zb)), bm.verts.new((gx1, loc[1], zt))
    else:
        half_w = width * 0.54
        slope_len = math.hypot(half_w, height)
        ang = math.atan2(height, half_w)
        for side in (-1, 1):
            parts.append(add_box(
                f"{name}_Slab_{side}", (slope_len + 0.18, depth, 0.22),
                (loc[0] + side * half_w * 0.50, loc[1], loc[2] + height * 0.50),
                rot=(0, side * ang, 0), swatch="slate_blue", mat=mat_roof, bevel=0.025,
            ))
        parts.append(add_box(f"{name}_Ridge", (0.26, depth + 0.18, 0.26), (loc[0], loc[1], loc[2] + height + 0.06),
                             swatch="hinoki_dark", mat=mat_trim, bevel=0.03))
        bm = bmesh.new()
        gy0, gy1 = loc[1] - depth * 0.42, loc[1] + depth * 0.42
        xl, xr = loc[0] - width * 0.45, loc[0] + width * 0.45
        zb, zt = loc[2] - 0.02, loc[2] + height - 0.04
        l0, l1, l2 = bm.verts.new((xl, gy0, zb)), bm.verts.new((xr, gy0, zb)), bm.verts.new((loc[0], gy0, zt))
        r0, r1, r2 = bm.verts.new((xl, gy1, zb)), bm.verts.new((xr, gy1, zb)), bm.verts.new((loc[0], gy1, zt))
    bm.faces.new([l0, l2, l1]); bm.faces.new([r0, r1, r2])
    bm.faces.new([l0, l1, r1, r0]); bm.faces.new([l1, l2, r2, r1]); bm.faces.new([l2, l0, r0, r2])
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces[:])
    me = bpy.data.meshes.new(f"{name}_Gable")
    bm.to_mesh(me); bm.free()
    go = bpy.data.objects.new(me.name, me)
    bpy.context.scene.collection.objects.link(go)
    ru.assign_uv_swatch(go, gable_swatch, PUV)
    ru.set_flat_shading(go, True)
    go.data.materials.append(mat_gable)
    parts.append(go)
    return parts


def add_window_box(name, loc, w, h, m_pal, m_glow, flowers=True):
    cx, cy, cz = loc
    ps = [
        add_box(f"{name}_F", (w + 0.16, 0.14, h + 0.16), (cx, cy, cz), swatch="hinoki_dark", mat=m_pal, bevel=0.015),
        add_box(f"{name}_G", (w, 0.16, h), (cx, cy, cz), swatch="lantern_glow", mat=m_glow, bevel=0.0),
        add_box(f"{name}_V", (0.06, 0.19, h), (cx, cy, cz), swatch="hinoki_dark", mat=m_pal, bevel=0.0),
        add_box(f"{name}_H", (w, 0.19, 0.06), (cx, cy, cz), swatch="hinoki_dark", mat=m_pal, bevel=0.0),
    ]
    if flowers:
        ps.append(add_box(f"{name}_Box", (w + 0.18, 0.24, 0.18), (cx, cy - 0.14, cz - h * 0.5 - 0.14), swatch="hinoki_mid", mat=m_pal, bevel=0.02))
        for i, off in enumerate((-w * 0.30, 0.0, w * 0.30)):
            ps.append(add_sph(f"{name}_Fl_{i}", 0.11, (cx + off, cy - 0.14, cz - h * 0.5 + 0.02),
                              swatch="blossom_pink" if i == 1 else "moss_green", mat=m_pal))
    return ps


def add_toro_lantern(name, loc, m_pal, m_glow):
    lx, ly, lz = loc
    return [
        add_box(f"{name}_B", (0.52, 0.52, 0.20), (lx, ly, lz + 0.10), swatch="stone_light", mat=m_pal, bevel=0.03),
        add_cyl(f"{name}_P", 0.13, 0.15, 0.58, 6, (lx, ly, lz + 0.48), swatch="stone_mid", mat=m_pal),
        add_box(f"{name}_G", (0.36, 0.36, 0.32), (lx, ly, lz + 0.92), swatch="lantern_glow", mat=m_glow, bevel=0.02),
        add_cyl(f"{name}_R", 0.48, 0.08, 0.28, 4, (lx, ly, lz + 1.22), rot=(0, 0, math.radians(45)), swatch="stone_dark", mat=m_pal),
    ]


def make_palette_and_accents():
    return {
        "pal": ru.make_palette_material("bld_matte_mat", PALETTE_PNG, roughness=0.80, specular=0.18),
        "glow": ru.make_palette_material("bld_glow_mat", PALETTE_PNG, roughness=0.28, emission_strength=2.5),
        "metal": ru.make_palette_material("bld_metal_mat", PALETTE_PNG, roughness=0.32, metallic=0.76),
        "terra": ru.make_solid_material("art_terracotta", (0.48, 0.13, 0.04), roughness=0.72),
        "indigo": ru.make_solid_material("art_indigo_roof", (0.08, 0.09, 0.22), roughness=0.72),
        "sage": ru.make_solid_material("art_sage", (0.14, 0.28, 0.14), roughness=0.76),
        "water": ru.make_solid_material("art_water_gl", (0.05, 0.42, 0.48), roughness=0.22),
        "molten": ru.make_solid_material("art_molten", (1.0, 0.26, 0.02), roughness=0.22, emission_strength=3.0),
        "cobalt": ru.make_solid_material("art_royal_blue", (0.04, 0.14, 0.44), roughness=0.70),
        "crimson": ru.make_solid_material("art_crimson", (0.56, 0.04, 0.05), roughness=0.70),
    }


def join_and_ground(objs, name):
    bpy.ops.object.select_all(action='DESELECT')
    for o in objs:
        o.select_set(True)
    bpy.context.view_layer.objects.active = objs[0]
    bpy.ops.object.join()
    obj = bpy.context.active_object
    obj.name = name
    bpy.context.view_layer.update()
    min_z = min((obj.matrix_world @ v.co).z for v in obj.data.vertices)
    for v in obj.data.vertices:
        v.co.z -= min_z
    obj.data.update()
    obj.location = (0, 0, 0)
    return obj


def export_glb(path, anim=False):
    bpy.ops.file.pack_all()
    bpy.ops.export_scene.gltf(filepath=str(path), export_format='GLB', export_yup=True, export_animations=anim, export_materials='EXPORT')
    print(f"Exported -> {path}")


def build_09_apothecary():
    bpy.ops.wm.read_factory_settings(use_empty=True)
    ms = make_palette_and_accents()
    m, mg = ms["pal"], ms["glow"]
    parts = [
        add_box("Base", (4.6, 3.8, 0.34), (0, 0, 0.17), swatch="grass_warm", mat=m, bevel=0.05),
        add_box("Found", (3.8, 3.0, 0.36), (0, 0.22, 0.44), swatch="stone_mid", mat=m, bevel=0.04),
        add_box("Walls", (3.5, 2.7, 2.15), (0, 0.22, 1.66), swatch="cloth_cream", mat=m, bevel=0.04),
        add_box("Chim", (0.62, 0.62, 2.15), (-1.45, 0.48, 3.72), swatch="stone_mid", mat=m, bevel=0.04),
        add_box("Door", (0.86, 0.20, 1.48), (0.86, -1.16, 1.32), swatch="hinoki_dark", mat=m, bevel=0.02),
        # Green herb wreath on door!
        add_sph("Wreath", 0.24, (0.86, -1.28, 1.68), (1.0, 0.35, 1.0), swatch="moss_green", mat=m),
        # Projecting curved glowing bay display window lined w/ colorful potion bottles!
        add_box("BayBase", (1.58, 0.56, 0.58), (-0.65, -1.36, 0.90), swatch="hinoki_mid", mat=m, bevel=0.04),
        add_box("BayGlass", (1.42, 0.48, 0.92), (-0.65, -1.36, 1.64), swatch="lantern_glow", mat=mg, bevel=0.04),
        add_box("BayRoof", (1.76, 0.72, 0.18), (-0.65, -1.36, 2.18), rot=(math.radians(18), 0, 0), mat=ms["terra"], swatch=None, bevel=0.025),
    ]
    for i, sw in enumerate(("cheek_pink", "mana_cyan", "sprout_green", "yuzu_gold")):
        parts.append(add_sph(f"Pot_{i}", 0.10, (-1.12 + i * 0.32, -1.60, 1.28), swatch=sw, mat=mg))
    parts.extend(add_pitched_roof("Roof", 4.35, 3.55, 1.68, (0, 0.22, 2.70), ms["terra"], m, m, axis='X'))
    parts.extend(add_pitched_roof("Dormer", 1.18, 1.05, 0.85, (0.25, -0.78, 3.35), ms["terra"], m, m, axis='Y'))
    # Mortar sign + colorful front herb flowerbeds!
    parts.append(add_sph("Mortar", 0.22, (1.62, -1.38, 2.12), (1.0, 0.8, 0.68), swatch="pure_gold", mat=ms["metal"]))
    for i, (fx, fy, sw) in enumerate(((-1.55, -1.68, "crystal_magenta"), (-1.12, -1.78, "blossom_pink"), (-0.52, -1.80, "yuzu_gold"), (0.12, -1.76, "mana_cyan"), (1.58, -1.55, "blossom_pink"))):
        parts.append(add_sph(f"Leaf_{i}", 0.24, (fx, fy, 0.42), swatch="moss_green", mat=m))
        parts.append(add_sph(f"Flw_{i}", 0.15, (fx, fy, 0.62), swatch=sw, mat=m))

    join_and_ground(parts, "Bld09Apothecary")
    out = OUT_DIR / "bld_09_apothecary.glb"; export_glb(out); return out


def build_10_fishery_dock():
    bpy.ops.wm.read_factory_settings(use_empty=True)
    ms = make_palette_and_accents()
    m, mg = ms["pal"], ms["glow"]
    parts = [
        add_box("Water", (5.8, 4.8, 0.26), (0, 0, 0.13), mat=ms["water"], swatch=None, bevel=0.05),
        add_box("Shore", (5.8, 2.0, 0.42), (0, 1.40, 0.24), swatch="dirt_warm", mat=m, bevel=0.06),
        # Rustic waterfront cabin + porch + dormer + chimney
        add_box("Cabin", (3.2, 2.3, 2.02), (-0.45, 1.05, 1.42), swatch="hinoki_mid", mat=m, bevel=0.04),
        add_box("Chim", (0.58, 0.58, 2.15), (-1.75, 1.35, 3.35), swatch="stone_mid", mat=m, bevel=0.04),
        add_box("PorchDeck", (3.5, 0.95, 0.18), (-0.45, -0.45, 0.54), swatch="hinoki_dark", mat=m, bevel=0.03),
        add_box("Door", (0.82, 0.18, 1.38), (-0.15, -0.10, 1.24), swatch="hinoki_dark", mat=m),
    ]
    parts.extend(add_pitched_roof("Roof", 3.95, 3.05, 1.52, (-0.45, 1.05, 2.40), ms["terra"], m, m, axis='X', gable_swatch="hinoki_light"))
    parts.extend(add_pitched_roof("Dormer", 1.12, 1.05, 0.78, (-0.45, 0.05, 3.02), ms["terra"], m, m, axis='Y', gable_swatch="hinoki_light"))
    parts.extend(add_window_box("CabWin", (-1.18, -0.10, 1.48), 0.78, 0.72, m, mg, flowers=False))
    parts.append(add_sph("DockLan", 0.16, (0.95, -0.78, 1.85), swatch="lantern_glow", mat=mg))
    # Timber pile pier dock!
    parts.append(add_box("Pier", (2.8, 1.85, 0.18), (0.35, -1.25, 0.52), swatch="hinoki_mid", mat=m, bevel=0.03))
    for px in (-0.92, 0.35, 1.58):
        for py in (-2.05, -0.45):
            parts.append(add_cyl(f"Pile_{px}_{py}", 0.12, 0.12, 0.92, 8, (px, py, 0.44), swatch="hinoki_dark", mat=m))
    # Draped drying fishing net on left timber poles + fish barrels
    parts.extend([
        add_box("NetP1", (0.12, 0.12, 1.85), (-2.35, 0.15, 1.26), swatch="hinoki_dark", mat=m),
        add_box("NetP2", (0.12, 0.12, 1.85), (-1.55, -0.42, 1.26), swatch="hinoki_dark", mat=m),
        add_box("NetBar", (1.15, 0.10, 0.10), (-1.95, -0.12, 2.15), rot=(0, 0, -0.62), swatch="hinoki_dark", mat=m),
        add_box("NetDrape", (0.95, 0.06, 1.05), (-1.95, -0.12, 1.56), rot=(0, 0, -0.62), swatch="rope_tan", mat=m, bevel=0.01),
        add_cyl("FBar", 0.30, 0.34, 0.62, 10, (-0.52, -1.18, 0.90), swatch="hinoki_mid", mat=m),
    ])
    # Cute moored wooden rowboat alongside right pier!
    parts.extend([
        add_box("BoatHull", (1.85, 0.78, 0.36), (1.85, -1.72, 0.38), rot=(0, 0, 0.25), swatch="hinoki_dark", mat=m, bevel=0.08),
        add_box("BoatIn", (1.45, 0.56, 0.20), (1.85, -1.72, 0.50), rot=(0, 0, 0.25), swatch="hinoki_mid", mat=m, bevel=0.03),
        add_box("BoatSeat", (0.24, 0.64, 0.08), (1.85, -1.72, 0.58), rot=(0, 0, 0.25), swatch="hinoki_light", mat=m),
    ])

    join_and_ground(parts, "Bld10FisheryDock")
    out = OUT_DIR / "bld_10_fishery_dock.glb"; export_glb(out); return out


def build_11_watermill():
    bpy.ops.wm.read_factory_settings(use_empty=True)
    ms = make_palette_and_accents()
    m, mg = ms["pal"], ms["glow"]
    static_parts = [
        add_box("Ground", (5.4, 4.4, 0.26), (0, 0, 0.13), swatch="grass_warm", mat=m, bevel=0.05),
        # Turquoise millstream channel on right!
        add_box("Stream", (1.55, 4.4, 0.28), (2.05, 0, 0.14), mat=ms["water"], swatch=None, bevel=0.04),
        # Main 2F stone-timber mill house
        add_box("Mill1F", (3.2, 2.8, 1.85), (0.05, 0.25, 1.18), swatch="stone_mid", mat=m, bevel=0.04),
        add_box("Mill2F", (3.35, 2.95, 1.55), (0.05, 0.25, 2.88), swatch="cloth_cream", mat=m, bevel=0.04),
        # Fairytale round stone turret tower + conical terracotta spire on left!
        add_cyl("Turret", 1.12, 1.04, 4.25, 12, (-1.65, 0.35, 2.38), swatch="stone_light", mat=m),
        add_cyl("TurretSpire", 1.38, 0.10, 1.88, 12, (-1.65, 0.35, 5.42), mat=ms["terra"], swatch=None),
        add_box("Door", (0.82, 0.22, 1.32), (0.18, -1.16, 0.92), swatch="hinoki_dark", mat=m, bevel=0.02),
        add_sph("Sack1", 0.28, (-0.52, -1.32, 0.44), (1.0, 0.85, 1.12), swatch="towel_cream", mat=m),
        add_sph("Sack2", 0.24, (-0.12, -1.42, 0.40), (1.0, 0.85, 1.05), swatch="rope_tan", mat=m),
        add_box("Foam", (1.15, 0.85, 0.12), (2.05, -0.35, 0.30), swatch="steam_white", mat=m, bevel=0.04),
    ]
    static_parts.extend(add_pitched_roof("MillRoof", 3.95, 3.55, 1.55, (0.05, 0.25, 3.62), ms["terra"], m, m, axis='X'))
    static_parts.extend(add_window_box("MWin1", (0.55, -1.24, 2.92), 0.78, 0.68, m, mg, flowers=True))
    static_parts.extend(add_window_box("TWin", (-1.65, -0.68, 3.62), 0.56, 0.56, m, mg, flowers=False))
    body = join_and_ground(static_parts, "Bld11Watermill_Body")

    # Separate vertical wooden waterwheel rotating around X axis above right millstream!
    wx, wy, wz = 2.02, 0.25, 1.34
    w_parts = [add_cyl("Hub", 0.26, 0.26, 0.72, 10, (wx, wy, wz), rot=(0, math.radians(90), 0), swatch="hinoki_dark", mat=m)]
    bpy.ops.mesh.primitive_torus_add(major_radius=1.18, minor_radius=0.10, major_segments=16, minor_segments=6,
                                    location=(wx, wy, wz), rotation=(0, math.radians(90), 0))
    rim = bpy.context.active_object; rim.name = "WheelRim"
    ru.assign_uv_swatch(rim, "hinoki_mid", PUV); ru.set_flat_shading(rim, True); rim.data.materials.append(m)
    w_parts.append(rim)
    for i in range(8):
        a = i * math.pi * 2 / 8
        w_parts.append(add_box(f"Spoke_{i}", (0.14, 0.12, 2.30), (wx, wy, wz), rot=(a, 0, 0), swatch="hinoki_dark", mat=m, bevel=0.01))
        w_parts.append(add_box(f"Pad_{i}", (0.54, 0.10, 0.34), (wx, wy + math.sin(a) * 1.18, wz + math.cos(a) * 1.18),
                               rot=(-a, 0, 0), swatch="hinoki_light", mat=m, bevel=0.01))
    bpy.ops.object.select_all(action='DESELECT')
    for o in w_parts:
        o.select_set(True)
    bpy.context.view_layer.objects.active = w_parts[0]
    bpy.ops.object.join()
    wheel = bpy.context.active_object
    wheel.name = "WatermillWheel"
    bpy.context.scene.cursor.location = (wx, wy, wz)
    bpy.ops.object.origin_set(type='ORIGIN_CURSOR')
    bpy.context.scene.cursor.location = (0, 0, 0)
    bpy.ops.object.transform_apply(location=False, rotation=True, scale=True)
    wheel.animation_data_create()
    act = bpy.data.actions.new("Watermill_Spin")
    act.use_fake_user = True
    wheel.animation_data.action = act
    wheel.rotation_mode = 'XYZ'
    wheel.rotation_euler = (0, 0, 0)
    wheel.keyframe_insert("rotation_euler", frame=1)
    wheel.rotation_euler = (math.radians(360), 0, 0)
    wheel.keyframe_insert("rotation_euler", frame=61)
    bpy.context.scene.frame_set(1)

    out = OUT_DIR / "bld_11_watermill.glb"; export_glb(out, anim=True); return out


def build_12_smelter_foundry():
    bpy.ops.wm.read_factory_settings(use_empty=True)
    ms = make_palette_and_accents()
    m, mg, mm = ms["pal"], ms["glow"], ms["metal"]
    parts = [
        add_box("Base", (5.8, 4.4, 0.30), (0, 0, 0.15), swatch="stone_dark", mat=m, bevel=0.05),
        # Industrial stone hall + massive tall tapered stone smokestack on left!
        add_box("Hall", (4.0, 2.8, 2.25), (0.15, 0.35, 1.42), swatch="stone_mid", mat=m, bevel=0.05),
        add_cyl("Stack", 0.72, 0.46, 4.85, 8, (-1.85, 0.45, 2.68), swatch="stone_light", mat=m),
        add_cyl("StackRim", 0.62, 0.56, 0.28, 8, (-1.85, 0.45, 5.15), swatch="stone_dark", mat=m),
        # Covered log woodshed left
        add_box("WoodRoof", (1.35, 1.45, 0.14), (-2.15, -0.82, 1.52), rot=(math.radians(18), 0, 0), mat=ms["terra"], swatch=None),
        add_cyl("Log1", 0.16, 0.16, 0.92, 6, (-2.15, -0.85, 0.52), rot=(0, math.radians(90), 0), swatch="wood_bark", mat=m),
        add_cyl("Log2", 0.16, 0.16, 0.92, 6, (-2.15, -0.58, 0.52), rot=(0, math.radians(90), 0), swatch="wood_bark", mat=m),
        add_cyl("Log3", 0.16, 0.16, 0.92, 6, (-2.15, -0.72, 0.80), rot=(0, math.radians(90), 0), swatch="hinoki_dark", mat=m),
        # Huge central arched glowing blast furnace pouring molten stream into quench tank!
        add_box("ArchFrame", (2.05, 0.55, 1.95), (0.05, -1.06, 1.24), swatch="stone_dark", mat=m, bevel=0.05),
        add_box("FurnaceGlow", (1.42, 0.42, 1.38), (0.05, -1.16, 1.05), mat=ms["molten"], swatch=None, bevel=0.04),
        add_box("Trough", (0.58, 1.15, 0.28), (0.05, -1.52, 0.56), swatch="stone_dark", mat=m),
        add_box("MoltenStream", (0.36, 1.18, 0.12), (0.05, -1.52, 0.72), mat=ms["molten"], swatch=None),
        add_box("QuenchTank", (1.18, 0.86, 0.62), (0.98, -1.55, 0.60), swatch="hinoki_dark", mat=m, bevel=0.03),
        add_box("QuenchWater", (1.00, 0.68, 0.10), (0.98, -1.55, 0.88), mat=ms["water"], swatch=None),
        # Right ingots + ore cart
        add_box("Ing1", (0.50, 0.24, 0.18), (2.25, -0.75, 0.38), swatch="pure_gold", mat=mm),
        add_box("Ing2", (0.50, 0.24, 0.18), (2.25, -0.45, 0.38), swatch="iron_metal", mat=mm),
        add_box("Ing3", (0.50, 0.24, 0.18), (2.25, -0.60, 0.56), swatch="bronze_metal", mat=mm),
    ]
    parts.extend(add_pitched_roof("Roof", 4.65, 3.45, 1.56, (0.15, 0.35, 2.52), ms["terra"], m, m, axis='X'))
    parts.extend(add_pitched_roof("Cupola", 1.38, 1.12, 0.72, (0.95, 0.25, 3.92), ms["terra"], m, m, axis='Y'))

    join_and_ground(parts, "Bld12SmelterFoundry")
    out = OUT_DIR / "bld_12_smelter_foundry.glb"; export_glb(out); return out


def build_13_tailor_shop():
    bpy.ops.wm.read_factory_settings(use_empty=True)
    ms = make_palette_and_accents()
    m, mg = ms["pal"], ms["glow"]
    parts = [
        add_box("Base", (4.4, 3.8, 0.34), (0, 0, 0.17), swatch="stone_mid", mat=m, bevel=0.05),
        add_box("Walls", (3.7, 2.8, 2.38), (0, 0.18, 1.52), swatch="cloth_cream", mat=m, bevel=0.04),
        add_box("DoorTrim", (1.02, 0.20, 1.58), (1.05, -1.24, 1.12), mat=ms["cobalt"], swatch=None, bevel=0.02),
        add_box("Door", (0.82, 0.22, 1.44), (1.05, -1.26, 1.06), swatch="hinoki_dark", mat=m, bevel=0.02),
        # Large glowing arched showcase window displaying colorful garments & fabric bolts!
        add_box("ShowFrame", (1.76, 0.24, 1.65), (-0.65, -1.24, 1.24), swatch="hinoki_dark", mat=m, bevel=0.03),
        add_box("ShowGlow", (1.56, 0.26, 1.45), (-0.65, -1.26, 1.24), swatch="lantern_glow", mat=mg),
    ]
    for i, mm_c in enumerate((ms["crimson"], ms["cobalt"], ms["terra"], ms["sage"])):
        parts.append(add_box(f"Cloth_{i}", (0.28, 0.12, 0.92), (-1.14 + i * 0.34, -1.36, 1.20), mat=mm_c, swatch=None, bevel=0.02))
    parts.extend(add_pitched_roof("Roof", 4.35, 3.55, 1.82, (0, 0.18, 2.66), ms["terra"], m, m, axis='X'))
    parts.extend(add_pitched_roof("Dormer", 1.18, 1.08, 0.86, (0.35, -0.78, 3.38), ms["terra"], m, m, axis='Y'))
    # Cream-and-terracotta striped awning
    for i in range(6):
        parts.append(add_box(f"Aw_{i}", (0.58, 0.98, 0.12), (-1.45 + i * 0.58, -1.68, 2.18),
                             rot=(math.radians(24), 0, 0),
                             mat=ms["terra"] if i % 2 == 0 else m, swatch=None if i % 2 == 0 else "towel_cream", bevel=0.02))
    for i, mm_c in enumerate((ms["crimson"], ms["cobalt"], ms["sage"])):
        parts.append(add_cyl(f"Bolt_{i}", 0.12, 0.12, 0.65, 8, (1.65, -1.55 + i * 0.24, 0.66), mat=mm_c, swatch=None))

    join_and_ground(parts, "Bld13TailorShop")
    out = OUT_DIR / "bld_13_tailor_shop.glb"; export_glb(out); return out


def build_14_restaurant():
    bpy.ops.wm.read_factory_settings(use_empty=True)
    ms = make_palette_and_accents()
    m, mg = ms["pal"], ms["glow"]
    parts = [
        add_box("Base", (5.0, 4.2, 0.34), (0, 0, 0.17), swatch="stone_mid", mat=m, bevel=0.05),
        add_box("Floor1", (3.9, 2.9, 2.08), (-0.28, 0.25, 1.38), swatch="towel_peach", mat=m, bevel=0.04),
        add_box("Floor2", (4.05, 3.05, 1.65), (-0.28, 0.25, 3.24), swatch="cloth_cream", mat=m, bevel=0.04),
        add_box("Chim", (0.64, 0.64, 2.25), (-1.68, 0.72, 4.48), swatch="stone_mid", mat=m, bevel=0.04),
        add_box("Balc", (2.65, 0.78, 0.16), (-0.28, -1.48, 2.42), swatch="hinoki_dark", mat=m),
        add_box("BalcRail", (2.65, 0.10, 0.48), (-0.28, -1.82, 2.74), swatch="hinoki_mid", mat=m),
    ]
    for i, lx in enumerate((-1.2, -0.6, 0.0, 0.6)):
        parts.append(add_sph(f"Light_{i}", 0.07, (lx, -1.88, 2.38), swatch="lantern_glow", mat=mg))
        parts.append(add_sph(f"Vine_{i}", 0.22, (lx, -1.82, 2.66), swatch="moss_green", mat=m))
    parts.extend(add_pitched_roof("Roof", 4.68, 3.72, 1.85, (-0.28, 0.25, 4.02), ms["indigo"], m, m, axis='X'))
    parts.extend(add_pitched_roof("Cross", 2.05, 1.55, 1.25, (-0.75, -0.95, 3.92), ms["terra"], m, m, axis='Y'))
    parts.extend(add_window_box("RWin1", (-0.98, -1.22, 1.48), 1.32, 0.82, m, mg, flowers=True))
    parts.extend(add_window_box("RWin2", (-0.28, -1.28, 3.26), 1.52, 0.74, m, mg, flowers=False))
    parts.append(add_box("Door", (0.82, 0.18, 1.42), (0.65, -1.22, 1.06), swatch="hinoki_dark", mat=m))
    # Right striped patio awning + round patio sun umbrella over outdoor table!
    for i in range(5):
        parts.append(add_box(f"Aw_{i}", (0.58, 1.05, 0.10), (-1.45 + i * 0.58, -1.62, 2.05),
                             rot=(math.radians(24), 0, 0),
                             mat=ms["terra"] if i % 2 == 0 else m, swatch=None if i % 2 == 0 else "towel_cream"))
    ux, uy = 1.65, -1.22
    parts.extend([
        add_cyl("UmbPole", 0.055, 0.055, 2.15, 6, (ux, uy, 1.38), swatch="hinoki_dark", mat=m),
        add_cyl("UmbTop", 1.02, 0.08, 0.42, 10, (ux, uy, 2.48), swatch="towel_cream", mat=m),
        add_cyl("TblTop", 0.62, 0.62, 0.10, 10, (ux, uy, 0.88), swatch="hinoki_light", mat=m),
        add_cyl("TblLeg", 0.12, 0.18, 0.52, 8, (ux, uy, 0.58), swatch="hinoki_dark", mat=m),
        add_cyl("Dish", 0.20, 0.18, 0.12, 8, (ux, uy, 1.00), mat=ms["terra"], swatch=None),
        add_cyl("Ch1", 0.18, 0.18, 0.42, 8, (ux - 0.56, uy, 0.52), swatch="hinoki_mid", mat=m),
        add_cyl("Ch2", 0.18, 0.18, 0.42, 8, (ux + 0.56, uy, 0.52), swatch="hinoki_mid", mat=m),
    ])

    join_and_ground(parts, "Bld14Restaurant")
    out = OUT_DIR / "bld_14_restaurant.glb"; export_glb(out); return out


def build_15_warehouse_market():
    bpy.ops.wm.read_factory_settings(use_empty=True)
    ms = make_palette_and_accents()
    m = ms["pal"]
    parts = [
        add_box("Base", (5.8, 4.4, 0.34), (0, 0, 0.17), swatch="stone_mid", mat=m, bevel=0.05),
        add_box("Walls", (4.8, 3.2, 2.45), (0, 0.28, 1.54), swatch="cloth_cream", mat=m, bevel=0.04),
        add_box("DoorWide", (1.68, 0.22, 1.78), (-0.42, -1.32, 1.24), swatch="hinoki_dark", mat=m, bevel=0.03),
        # Iconic 2F loft loading door w/ projecting timber hoist gable & beam!
        add_box("LoftBay", (1.36, 0.85, 1.25), (-0.42, -1.36, 3.18), swatch="cloth_cream", mat=m, bevel=0.03),
        add_box("LoftDoor", (0.96, 0.22, 1.05), (-0.42, -1.78, 3.10), swatch="hinoki_mid", mat=m, bevel=0.02),
        add_box("HoistBeam", (0.20, 1.38, 0.20), (-0.42, -2.02, 3.88), swatch="hinoki_dark", mat=m),
        add_box("Rope", (0.05, 0.05, 1.18), (-0.42, -2.56, 3.26), swatch="rope_tan", mat=m),
    ]
    parts.extend(add_pitched_roof("Roof", 5.55, 4.05, 1.75, (0, 0.28, 2.74), ms["terra"], m, m, axis='X'))
    parts.extend(add_pitched_roof("LoftGable", 1.72, 1.36, 0.96, (-0.42, -1.36, 3.74), ms["terra"], m, m, axis='Y'))
    # Orange-cream striped awning (left) + sage-green-cream striped awning (right)!
    for i in range(6):
        parts.append(add_box(f"AwL_{i}", (0.56, 1.18, 0.12), (-2.05 + i * 0.56, -1.82, 2.15),
                             rot=(math.radians(22), 0, 0),
                             mat=ms["terra"] if i % 2 == 0 else m, swatch=None if i % 2 == 0 else "towel_cream", bevel=0.015))
    for i in range(4):
        parts.append(add_box(f"AwR_{i}", (0.54, 1.18, 0.12), (1.05 + i * 0.54, -1.82, 2.15),
                             rot=(math.radians(22), 0, 0),
                             mat=ms["sage"] if i % 2 == 0 else m, swatch=None if i % 2 == 0 else "towel_cream", bevel=0.015))
    # Abundant colorful produce crates, barrels & sacks!
    produce = [(-1.95, -1.85, "tiger_orange"), (-1.22, -1.85, "yuzu_gold"), (1.18, -1.85, "sprout_green"),
               (1.88, -1.85, "leaf_autumn"), (2.42, -1.62, "blossom_pink")]
    for i, (cx, cy, sw) in enumerate(produce):
        parts.append(add_box(f"Crate_{i}", (0.64, 0.58, 0.44), (cx, cy, 0.56), swatch="hinoki_light", mat=m, bevel=0.02))
        parts.append(add_sph(f"FruitA_{i}", 0.16, (cx - 0.12, cy, 0.82), swatch=sw, mat=m))
        parts.append(add_sph(f"FruitB_{i}", 0.15, (cx + 0.14, cy + 0.04, 0.80), swatch=sw, mat=m))
    parts.append(add_cyl("Bar1", 0.30, 0.32, 0.72, 10, (-2.55, -1.52, 0.68), swatch="hinoki_dark", mat=m))
    parts.append(add_sph("Sack", 0.28, (0.55, -1.78, 0.54), (1.0, 0.85, 1.1), swatch="rope_tan", mat=m))

    join_and_ground(parts, "Bld15WarehouseMarket")
    out = OUT_DIR / "bld_15_warehouse_market.glb"; export_glb(out); return out


def build_16_bamboo_path():
    bpy.ops.wm.read_factory_settings(use_empty=True)
    ms = make_palette_and_accents()
    m, mg = ms["pal"], ms["glow"]
    parts = [
        add_box("Ground", (5.2, 5.2, 0.26), (0, 0, 0.13), swatch="moss_dk", mat=m, bevel=0.06),
    ]
    # Winding mossy flagstone stepping-stone path down the center!
    for i in range(7):
        py = -2.05 + i * 0.68
        px = math.sin(i * 0.72) * 0.32
        parts.append(add_cyl(f"Stone_{i}", 0.44 + (i % 2) * 0.08, 0.40 + (i % 2) * 0.08, 0.14, 7,
                             (px, py, 0.28), swatch="stone_light" if i % 2 == 0 else "stone_mid", mat=m))
    # 14 towering emerald bamboo stalks arcing left & right with layered sunlit canopies!
    left_stalks = [(-1.35, -1.8, 4.4), (-1.78, -1.1, 5.0), (-1.18, -0.4, 4.6), (-1.92, 0.3, 5.2),
                   (-1.28, 0.9, 4.9), (-1.82, 1.6, 5.4), (-1.12, 2.0, 4.7)]
    right_stalks = [(1.32, -1.7, 4.5), (1.85, -1.0, 5.1), (1.22, -0.3, 4.8), (1.92, 0.4, 5.3),
                    (1.30, 1.0, 4.7), (1.85, 1.6, 5.5), (1.18, 2.0, 4.8)]
    for side_idx, group in enumerate((left_stalks, right_stalks)):
        sign = -1 if side_idx == 0 else 1
        for i, (bx, by, h) in enumerate(group):
            parts.append(add_cyl(f"Bmb_{side_idx}_{i}", 0.14, 0.10, h, 8, (bx, by, 0.24 + h * 0.5),
                                 rot=(0.03 * (i % 3 - 1), math.radians(-sign * (3 + (i % 3) * 2)), 0),
                                 swatch="bamboo_green" if i % 2 == 0 else "bamboo_dk", mat=m))
            for k in range(1, 5):
                parts.append(add_cyl(f"Nd_{side_idx}_{i}_{k}", 0.16, 0.16, 0.06, 8, (bx, by, 0.24 + h * k / 5.0), swatch="sprout_dk", mat=m))
            parts.append(add_sph(f"Can_{side_idx}_{i}", 0.68, (bx - sign * 0.28, by, 0.24 + h - 0.12),
                                 (1.25, 0.95, 0.46), swatch="pine_hi" if i % 2 == 0 else "bamboo_green", mat=m))
    # Twin mossy stone lanterns + mossy boulders
    parts.extend(add_toro_lantern("LanL", (-0.98, -1.15, 0.24), m, mg))
    parts.extend(add_toro_lantern("LanR", (0.98, 0.35, 0.24), m, mg))
    parts.append(add_sph("BRock1", 0.42, (1.12, -1.55, 0.36), (1.2, 0.9, 0.58), swatch="stone_mid", mat=m))
    parts.append(add_sph("BRock2", 0.38, (-1.12, 1.45, 0.34), (1.1, 1.0, 0.55), swatch="moss_green", mat=m))

    join_and_ground(parts, "Bld16BambooPath")
    out = OUT_DIR / "bld_16_bamboo_path.glb"; export_glb(out); return out


def render_grid_and_save_blend(items):
    bpy.ops.wm.read_factory_settings(use_empty=True)
    for i, (p, _) in enumerate(items):
        before = set(bpy.data.objects)
        bpy.ops.import_scene.gltf(filepath=str(p))
        for o in bpy.data.objects:
            if o not in before:
                o.location.x += (i % 4 - 1.5) * 7.2
                o.location.y += (0.5 - i // 4) * 6.8
    ru.save_packed_blend(OUT_BLEND)

    tiles = []
    for i, (p, label) in enumerate(items):
        bpy.ops.wm.read_factory_settings(use_empty=True)
        scene = bpy.context.scene
        ru.configure_cycles_cpu(scene, width=520, height=420, samples=34, transparent=False)
        ru.setup_cozy_world_and_lights(scene, bg_color=(0.95, 0.92, 0.86, 1.0), world_strength=0.68,
                                       key_energy=3.0, fill_energy=1.05, rim_energy=1.2)
        ru.add_studio_floor(scene, z=0.0, size=26.0, color=(0.88, 0.85, 0.79, 1.0))
        bpy.ops.import_scene.gltf(filepath=str(p))
        meshes = [o for o in bpy.data.objects if o.type == 'MESH' and o.name != "StudioFloor"]
        ru.setup_25d_camera(scene, meshes, azimuth_deg=28.0 if i == 10 else 30.0, elevation_deg=24.0, padding=1.20, ortho=True)
        fp = TMP_DIR / f"art2_{i}.png"
        scene.render.filepath = str(fp)
        bpy.ops.render.render(write_still=True)
        tiles.append((fp, label))

    cols, rows = 4, 2
    cw, ch = 430, 396
    W, H = cols * cw + 40, rows * ch + 114
    canvas = Image.new("RGB", (W, H), (50, 40, 35))
    draw = ImageDraw.Draw(canvas)
    f_t = ru.load_pil_font(26, bold=True)
    f_l = ru.load_pil_font(16, bold=True)
    draw.text((26, 22), "Wave 4 Set 2 — Art-Matched KayKit Buildings #9–#16 (GLB + art_buildings_set2.blend)", fill=(252, 238, 208), font=f_t)
    for idx, (fp, lbl) in enumerate(tiles):
        r, c = divmod(idx, cols)
        x0, y0 = 20 + c * cw + 6, 86 + r * ch + 6
        im = Image.open(fp).convert("RGB").resize((cw - 14, ch - 46), Image.Resampling.LANCZOS)
        draw.rounded_rectangle([x0 - 2, y0 - 2, x0 + cw - 12, y0 + ch - 12], radius=10, outline=(218, 182, 118), width=2)
        canvas.paste(im, (x0, y0))
        draw.rectangle([x0, y0 + ch - 46, x0 + cw - 14, y0 + ch - 14], fill=(68, 52, 42))
        tw = draw.textlength(lbl, font=f_l)
        draw.text((x0 + (cw - 14 - tw) / 2, y0 + ch - 40), lbl, fill=(250, 234, 198), font=f_l)
    canvas.save(OUT_PREV)
    print(f"Saved preview -> {OUT_PREV}")


if __name__ == "__main__":
    items = [
        (build_09_apothecary(), "#9 Apothecary (Potions)"),
        (build_10_fishery_dock(), "#10 Fishery Dock & Boat"),
        (build_11_watermill(), "#11 Watermill (Spin Anim)"),
        (build_12_smelter_foundry(), "#12 Smelter Foundry"),
        (build_13_tailor_shop(), "#13 Tailor Shop"),
        (build_14_restaurant(), "#14 Restaurant & Patio"),
        (build_15_warehouse_market(), "#15 Warehouse Market"),
        (build_16_bamboo_path(), "#16 Bamboo Path"),
    ]
    render_grid_and_save_blend(items)
