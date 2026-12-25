"""Build Wave 3 Pack I — 10 Management Facilities (models/facilities/):
1. fac_farm_plot.glb        (農場 — wooden framed crop beds, carrots/cabbages/pumpkins, fence & watering bucket)
2. fac_mine_entrance.glb    (礦場 — rock hill tunnel, timber frame, iron rails, loaded ore cart & lantern)
3. fac_herb_garden.glb      (藥草園 — raised herb planters, pink/gold/blue medicinal blooms, trellis & sign)
4. fac_fishery_dock.glb     (漁場 — aqua water base, timber pier dock, fishing rods, net rack & fish barrel)
5. fac_wind_mill.glb        (磨坊 — round stone-wood mill tower + spinning 4-blade cream sails animation!)
6. fac_smelter.glb          (熔爐 — heavy brick blast furnace, tall chimney, glowing molten channel & ingots)
7. fac_tailor_shop.glb      (裁縫鋪 — timber shop, striped awning, fabric bolt rack, mannequin & scissor sign)
8. fac_apothecary_shop.glb  (藥鋪 — emerald-roof workshop, outdoor potion shelf, hanging herbs & mortar sign)
9. fac_restaurant.glb       (餐廳 — warm-orange awning diner, outdoor table w/ hot stew pot & brick chimney)
10. fac_warehouse.glb       (倉庫 — sturdy double-door storehouse, roof hoist beam, crates, sacks & barrel)
Saves blend/management_facilities.blend and renders previews/15_management_facilities_25d.png.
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
OUT_DIR = BASE_DIR / "models" / "facilities"
OUT_BLEND = BASE_DIR / "blend" / "management_facilities.blend"
OUT_PREV = BASE_DIR / "previews" / "15_management_facilities_25d.png"
TMP_DIR = BASE_DIR / "previews" / "_tmp_facilities"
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
    ru.assign_uv_swatch(o, swatch, PUV)
    ru.set_flat_shading(o, True)
    o.data.materials.append(mat)
    return o


def add_cyl(name, r1, r2, depth, verts, loc, rot=(0, 0, 0), swatch="hinoki_mid", mat=None):
    bpy.ops.mesh.primitive_cone_add(vertices=verts, radius1=r1, radius2=r2, depth=depth, location=loc, rotation=rot)
    o = bpy.context.active_object
    o.name = name
    ru.assign_uv_swatch(o, swatch, PUV)
    ru.set_flat_shading(o, True)
    o.data.materials.append(mat)
    return o


def add_sph(name, radius, loc, scale=(1, 1, 1), swatch="moss_green", mat=None, seg=8, ring=6):
    bpy.ops.mesh.primitive_uv_sphere_add(segments=seg, ring_count=ring, radius=radius, location=loc)
    o = bpy.context.active_object
    o.name = name
    o.scale = scale
    bpy.ops.object.transform_apply(location=False, rotation=False, scale=True)
    ru.assign_uv_swatch(o, swatch, PUV)
    ru.set_flat_shading(o, True)
    o.data.materials.append(mat)
    return o


def add_pitched_roof(name, width, depth, height, loc, swatch_roof, swatch_trim, mat):
    parts = []
    half_d = depth * 0.54
    slope_len = math.hypot(half_d, height)
    ang = math.atan2(height, half_d)
    for side in (-1, 1):
        parts.append(add_box(
            f"{name}_Slab_{side}", (width, slope_len + 0.16, 0.20),
            (loc[0], loc[1] + side * (half_d * 0.50), loc[2] + height * 0.50),
            rot=(-side * ang, 0, 0), swatch=swatch_roof, mat=mat, bevel=0.02,
        ))
    parts.append(add_box(f"{name}_Ridge", (width + 0.16, 0.24, 0.24), (loc[0], loc[1], loc[2] + height + 0.05),
                         swatch=swatch_trim, mat=mat, bevel=0.025))
    bm = bmesh.new()
    gx0, gx1 = loc[0] - width * 0.42, loc[0] + width * 0.42
    yf, yb = loc[1] - depth * 0.45, loc[1] + depth * 0.45
    zb, zt = loc[2] - 0.02, loc[2] + height - 0.04
    l0, l1, l2 = bm.verts.new((gx0, yf, zb)), bm.verts.new((gx0, yb, zb)), bm.verts.new((gx0, loc[1], zt))
    r0, r1, r2 = bm.verts.new((gx1, yf, zb)), bm.verts.new((gx1, yb, zb)), bm.verts.new((gx1, loc[1], zt))
    bm.faces.new([l0, l2, l1]); bm.faces.new([r0, r1, r2])
    bm.faces.new([l0, l1, r1, r0]); bm.faces.new([l1, l2, r2, r1]); bm.faces.new([l2, l0, r0, r2])
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces[:])
    me = bpy.data.meshes.new(f"{name}_Gable")
    bm.to_mesh(me); bm.free()
    go = bpy.data.objects.new(me.name, me)
    bpy.context.scene.collection.objects.link(go)
    ru.assign_uv_swatch(go, "cloth_cream", PUV)
    ru.set_flat_shading(go, True)
    go.data.materials.append(mat)
    parts.append(go)
    return parts


def add_win(name, loc, w, h, m, mg):
    cx, cy, cz = loc
    return [
        add_box(f"{name}_F", (w + 0.14, 0.12, h + 0.14), (cx, cy, cz), swatch="hinoki_dark", mat=m, bevel=0.015),
        add_box(f"{name}_G", (w, 0.14, h), (cx, cy, cz), swatch="lantern_glow", mat=mg, bevel=0.0),
    ]


def make_mats():
    return (
        ru.make_palette_material("fac_matte_mat", PALETTE_PNG, roughness=0.80, specular=0.18),
        ru.make_palette_material("fac_glow_mat", PALETTE_PNG, roughness=0.28, emission_strength=2.2),
        ru.make_palette_material("fac_metal_mat", PALETTE_PNG, roughness=0.35, metallic=0.72),
    )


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


def build_farm_plot():
    bpy.ops.wm.read_factory_settings(use_empty=True)
    m, _, _ = make_mats()
    parts = [
        add_box("Base", (4.0, 3.2, 0.24), (0, 0, 0.12), swatch="grass_warm", mat=m, bevel=0.05),
        add_box("Frame", (3.2, 2.4, 0.30), (-0.1, 0, 0.30), swatch="hinoki_dark", mat=m, bevel=0.03),
        add_box("Dirt", (2.9, 2.1, 0.24), (-0.1, 0, 0.34), swatch="dirt_warm", mat=m, bevel=0.02),
    ]
    for cx in (-1.0, -0.35, 0.30, 0.88):
        parts.append(add_sph(f"Cab_{cx}", 0.22, (cx, 0.58, 0.58), (1.0, 1.0, 0.82), swatch="sprout_green", mat=m))
        parts.append(add_cyl(f"Car_{cx}", 0.10, 0.04, 0.24, 5, (cx, 0.0, 0.54), swatch="tiger_orange", mat=m))
        parts.append(add_cyl(f"CarTop_{cx}", 0.12, 0.02, 0.20, 5, (cx, 0.0, 0.72), swatch="bamboo_green", mat=m))
        parts.append(add_sph(f"Pmp_{cx}", 0.22, (cx, -0.58, 0.60), (1.1, 1.0, 0.78), swatch="leaf_autumn" if cx < 0.2 else "yuzu_gold", mat=m))
    parts.append(add_cyl("Bucket", 0.24, 0.28, 0.44, 8, (1.58, -0.95, 0.44), swatch="hinoki_mid", mat=m))
    parts.append(add_cyl("BWater", 0.22, 0.22, 0.04, 8, (1.58, -0.95, 0.64), swatch="water_hotspring", mat=m))
    join_and_ground(parts, "FacFarmPlot")
    out = OUT_DIR / "fac_farm_plot.glb"; export_glb(out); return out


def build_mine_entrance():
    bpy.ops.wm.read_factory_settings(use_empty=True)
    m, mg, mm = make_mats()
    parts = [
        add_box("Ground", (4.2, 3.8, 0.26), (0, 0, 0.13), swatch="stone_dark", mat=m, bevel=0.05),
        add_sph("HillA", 1.75, (-0.15, 0.75, 1.15), (1.25, 0.85, 1.05), swatch="stone_mid", mat=m, seg=8, ring=6),
        add_sph("HillB", 1.25, (1.05, 0.85, 0.85), (1.05, 0.82, 0.88), swatch="stone_dark", mat=m, seg=7, ring=5),
        add_box("TunnelVoid", (1.42, 0.82, 1.62), (0, -0.22, 0.96), swatch="shadow_charcoal", mat=m),
        add_box("PostL", (0.28, 0.34, 1.88), (-0.82, -0.45, 1.12), swatch="hinoki_dark", mat=m, bevel=0.02),
        add_box("PostR", (0.28, 0.34, 1.88), (0.82, -0.45, 1.12), swatch="hinoki_dark", mat=m, bevel=0.02),
        add_box("Lintel", (2.06, 0.42, 0.30), (0, -0.45, 2.02), swatch="hinoki_mid", mat=m, bevel=0.03),
        add_sph("Lantern", 0.14, (0.82, -0.72, 1.62), swatch="lantern_glow", mat=mg),
        # Rails + ore cart loaded with mana crystals
        add_box("RailL", (0.08, 1.85, 0.08), (-0.34, -0.82, 0.30), swatch="iron_metal", mat=mm),
        add_box("RailR", (0.08, 1.85, 0.08), (0.34, -0.82, 0.30), swatch="iron_metal", mat=mm),
        add_box("Cart", (0.86, 1.02, 0.56), (0, -1.18, 0.64), swatch="iron_metal", mat=mm, bevel=0.04),
        add_cyl("Ore1", 0.22, 0.06, 0.46, 5, (-0.18, -1.12, 1.05), rot=(0.2, -0.2, 0), swatch="mana_cyan", mat=mg),
        add_cyl("Ore2", 0.20, 0.05, 0.42, 5, (0.18, -1.24, 1.02), rot=(-0.2, 0.25, 0), swatch="crystal_magenta", mat=mg),
    ]
    join_and_ground(parts, "FacMineEntrance")
    out = OUT_DIR / "fac_mine_entrance.glb"; export_glb(out); return out


def build_herb_garden():
    bpy.ops.wm.read_factory_settings(use_empty=True)
    m, _, _ = make_mats()
    parts = [add_box("Base", (4.0, 3.2, 0.24), (0, 0, 0.12), swatch="grass_warm", mat=m, bevel=0.05)]
    for bx, sw1, sw2 in ((-0.92, "blossom_pink", "yuzu_gold"), (0.92, "mana_cyan", "sprout_green")):
        parts.append(add_box(f"Bed_{bx}", (1.52, 2.15, 0.46), (bx, 0, 0.44), swatch="hinoki_mid", mat=m, bevel=0.03))
        parts.append(add_box(f"Soil_{bx}", (1.32, 1.95, 0.38), (bx, 0, 0.50), swatch="dirt_warm", mat=m))
        for fy in (-0.55, 0.0, 0.55):
            parts.append(add_sph(f"Leaf_{bx}_{fy}", 0.24, (bx, fy, 0.78), (1.15, 1.0, 0.65), swatch="moss_green", mat=m))
            parts.append(add_sph(f"Blm_{bx}_{fy}", 0.14, (bx, fy, 0.96), swatch=sw1 if fy != 0 else sw2, mat=m))
    # Rear wooden vine trellis + sign post
    for tx in (-1.45, 0.0, 1.45):
        parts.append(add_box(f"TrP_{tx}", (0.12, 0.12, 1.95), (tx, 1.25, 1.18), swatch="hinoki_dark", mat=m))
    parts.append(add_box("TrTop", (3.2, 0.14, 0.14), (0, 1.25, 2.12), swatch="hinoki_dark", mat=m))
    for vx in (-0.9, -0.2, 0.6, 1.2):
        parts.append(add_sph(f"Vine_{vx}", 0.26, (vx, 1.22, 1.98), swatch="pine_hi", mat=m))
    parts.append(add_box("Sign", (0.48, 0.08, 0.32), (0, -1.25, 0.76), swatch="hinoki_light", mat=m))
    parts.append(add_box("SignPost", (0.08, 0.08, 0.76), (0, -1.25, 0.42), swatch="hinoki_dark", mat=m))
    join_and_ground(parts, "FacHerbGarden")
    out = OUT_DIR / "fac_herb_garden.glb"; export_glb(out); return out


def build_fishery_dock():
    bpy.ops.wm.read_factory_settings(use_empty=True)
    m, _, _ = make_mats()
    parts = [
        add_box("Water", (4.2, 3.6, 0.26), (0, 0, 0.13), swatch="water_hotspring", mat=m, bevel=0.05),
        add_box("Shore", (4.2, 1.25, 0.42), (0, 1.25, 0.24), swatch="dirt_warm", mat=m, bevel=0.06),
        add_box("Pier", (1.65, 2.45, 0.18), (-0.25, -0.22, 0.54), swatch="hinoki_mid", mat=m, bevel=0.03),
    ]
    for px in (-0.92, 0.42):
        for py in (-1.28, -0.25, 0.62):
            parts.append(add_cyl(f"Pile_{px}_{py}", 0.12, 0.12, 0.96, 8, (px, py, 0.46), swatch="hinoki_dark", mat=m))
    parts.extend([
        add_cyl("FishBar", 0.32, 0.36, 0.62, 10, (-0.62, 0.18, 0.92), swatch="hinoki_mid", mat=m),
        add_sph("Fish1", 0.12, (-0.62, 0.18, 1.26), (1.4, 0.6, 0.6), swatch="slate_blue", mat=m),
        # Fishing rod rack + net drying frame
        add_cyl("Rod1", 0.03, 0.015, 2.15, 6, (0.38, -0.95, 1.28), rot=(math.radians(-42), 0.12, 0), swatch="hinoki_light", mat=m),
        add_box("NetP1", (0.12, 0.12, 1.65), (0.85, 1.05, 1.22), swatch="hinoki_dark", mat=m),
        add_box("NetP2", (0.12, 0.12, 1.65), (1.85, 1.05, 1.22), swatch="hinoki_dark", mat=m),
        add_box("NetBar", (1.22, 0.10, 0.10), (1.35, 1.05, 2.02), swatch="hinoki_dark", mat=m),
        add_box("NetMesh", (0.92, 0.06, 1.05), (1.35, 1.05, 1.46), swatch="rope_tan", mat=m, bevel=0.01),
    ])
    join_and_ground(parts, "FacFisheryDock")
    out = OUT_DIR / "fac_fishery_dock.glb"; export_glb(out); return out


def build_wind_mill():
    bpy.ops.wm.read_factory_settings(use_empty=True)
    m, mg, _ = make_mats()
    static_parts = [
        add_cyl("Base", 1.55, 1.38, 1.05, 10, (0, 0, 0.52), swatch="stone_mid", mat=m),
        add_cyl("Tower", 1.32, 0.96, 2.65, 10, (0, 0, 2.36), swatch="cloth_cream", mat=m),
        add_cyl("Roof", 1.38, 0.12, 1.45, 10, (0, 0, 4.38), swatch="scarf_burgundy", mat=m),
        add_box("Door", (0.76, 0.24, 1.18), (0, -1.42, 0.62), swatch="hinoki_dark", mat=m, bevel=0.02),
        add_sph("Sack1", 0.28, (-1.22, -1.05, 0.24), (1.0, 0.85, 1.15), swatch="towel_cream", mat=m),
        add_sph("Sack2", 0.25, (-0.78, -1.25, 0.22), (1.0, 0.85, 1.08), swatch="rope_tan", mat=m),
    ]
    static_parts.extend(add_win("Win", (0, -1.16, 2.55), 0.56, 0.56, m, mg))
    body = join_and_ground(static_parts, "FacWindMill_Body")

    # Separate vertical 4-blade windmill sail object rotating cleanly around Y axis!
    s_parts = [add_cyl("Hub", 0.24, 0.20, 0.42, 8, (0, -1.25, 3.32), rot=(math.radians(90), 0, 0), swatch="hinoki_dark", mat=m)]
    for i in range(4):
        a = i * math.pi * 0.5
        s_parts.append(add_box(f"Spar_{i}", (0.12, 0.10, 1.95), (math.sin(a) * 0.95, -1.36, 3.32 + math.cos(a) * 0.95),
                               rot=(0, -a, 0), swatch="hinoki_dark", mat=m))
        s_parts.append(add_box(f"Sail_{i}", (0.56, 0.05, 1.42), (math.sin(a) * 1.12 + math.cos(a) * 0.28, -1.38, 3.32 + math.cos(a) * 1.12 - math.sin(a) * 0.28),
                               rot=(0, -a, 0), swatch="towel_cream", mat=m, bevel=0.015))
    bpy.ops.object.select_all(action='DESELECT')
    for o in s_parts:
        o.select_set(True)
    bpy.context.view_layer.objects.active = s_parts[0]
    bpy.ops.object.join()
    sails = bpy.context.active_object
    sails.name = "WindmillSails"
    bpy.ops.object.origin_set(type='ORIGIN_CURSOR')
    # Place pivot cleanly at hub (0, -1.25, 3.32)
    bpy.context.scene.cursor.location = (0, -1.25, 3.32)
    bpy.ops.object.origin_set(type='ORIGIN_CURSOR')
    bpy.context.scene.cursor.location = (0, 0, 0)
    bpy.ops.object.transform_apply(location=False, rotation=True, scale=True)
    sails.animation_data_create()
    act = bpy.data.actions.new("Windmill_Spin")
    act.use_fake_user = True
    sails.animation_data.action = act
    sails.rotation_mode = 'XYZ'
    sails.rotation_euler = (0, 0, 0)
    sails.keyframe_insert("rotation_euler", frame=1)
    sails.rotation_euler = (0, math.radians(360), 0)
    sails.keyframe_insert("rotation_euler", frame=61)
    bpy.context.scene.frame_set(1)

    out = OUT_DIR / "fac_wind_mill.glb"; export_glb(out, anim=True); return out


def build_smelter():
    bpy.ops.wm.read_factory_settings(use_empty=True)
    m, mg, mm = make_mats()
    parts = [
        add_box("Base", (4.2, 3.4, 0.30), (0, 0, 0.15), swatch="stone_dark", mat=m, bevel=0.05),
        add_box("Block", (2.35, 1.95, 1.85), (-0.45, 0.25, 1.20), swatch="stone_mid", mat=m, bevel=0.06),
        add_cyl("Chim", 0.62, 0.44, 2.55, 8, (-0.45, 0.35, 3.25), swatch="stone_dark", mat=m),
        add_box("FireMouth", (1.12, 0.34, 0.72), (-0.45, -0.74, 0.92), swatch="lantern_glow", mat=mg, bevel=0.03),
        add_box("Spout", (0.46, 0.85, 0.26), (-0.45, -1.06, 0.56), swatch="stone_dark", mat=m),
        add_box("Molten", (0.30, 0.88, 0.10), (-0.45, -1.08, 0.70), swatch="yuzu_gold", mat=mg),
        add_box("Ingot1", (0.52, 0.24, 0.18), (1.15, -0.65, 0.38), swatch="pure_gold", mat=mm, bevel=0.02),
        add_box("Ingot2", (0.52, 0.24, 0.18), (1.15, -0.35, 0.38), swatch="iron_metal", mat=mm, bevel=0.02),
        add_box("Ingot3", (0.52, 0.24, 0.18), (1.15, -0.50, 0.56), swatch="bronze_metal", mat=mm, bevel=0.02),
        add_box("Charcoal", (0.85, 0.78, 0.52), (1.28, 0.68, 0.54), swatch="shadow_charcoal", mat=m, bevel=0.05),
    ]
    join_and_ground(parts, "FacSmelter")
    out = OUT_DIR / "fac_smelter.glb"; export_glb(out); return out


def build_tailor_shop():
    bpy.ops.wm.read_factory_settings(use_empty=True)
    m, mg, _ = make_mats()
    parts = [
        add_box("Base", (4.0, 3.2, 0.32), (0, 0, 0.16), swatch="stone_mid", mat=m, bevel=0.04),
        add_box("Walls", (3.5, 2.7, 2.05), (0, 0.15, 1.34), swatch="towel_cream", mat=m, bevel=0.04),
        add_box("Door", (0.82, 0.18, 1.38), (-0.75, -1.22, 1.02), swatch="hinoki_dark", mat=m),
    ]
    parts.extend(add_pitched_roof("Roof", 4.15, 3.35, 1.42, (0, 0.15, 2.32), "blossom_pink", "hinoki_dark", m))
    for i in range(5):
        parts.append(add_box(f"Aw_{i}", (0.56, 0.92, 0.10), (-1.12 + i * 0.56, -1.62, 1.98),
                             rot=(math.radians(22), 0, 0), swatch="blossom_pink" if i % 2 == 0 else "towel_cream", mat=m, bevel=0.015))
    parts.extend(add_win("Win", (0.72, -1.22, 1.42), 0.96, 0.72, m, mg))
    # Fabric bolt rolls outside + mannequin
    for i, sw in enumerate(("scarf_burgundy", "slate_blue", "pure_gold")):
        parts.append(add_cyl(f"Bolt_{i}", 0.14, 0.14, 0.68, 8, (0.35 + i * 0.38, -1.62, 0.68), swatch=sw, mat=m))
    parts.append(add_cyl("ManPole", 0.05, 0.05, 0.95, 6, (-1.45, -1.55, 0.80), swatch="hinoki_dark", mat=m))
    parts.append(add_sph("ManBody", 0.22, (-1.45, -1.55, 1.12), (0.85, 0.65, 1.35), swatch="blossom_pink", mat=m))
    join_and_ground(parts, "FacTailorShop")
    out = OUT_DIR / "fac_tailor_shop.glb"; export_glb(out); return out


def build_apothecary_shop():
    bpy.ops.wm.read_factory_settings(use_empty=True)
    m, mg, _ = make_mats()
    parts = [
        add_box("Base", (4.0, 3.2, 0.32), (0, 0, 0.16), swatch="stone_mid", mat=m, bevel=0.04),
        add_box("Walls", (3.5, 2.7, 2.05), (0, 0.15, 1.34), swatch="cloth_cream", mat=m, bevel=0.04),
        add_box("Door", (0.82, 0.18, 1.38), (-0.75, -1.22, 1.02), swatch="hinoki_dark", mat=m),
    ]
    parts.extend(add_pitched_roof("Roof", 4.15, 3.35, 1.48, (0, 0.15, 2.32), "cloth_green", "hinoki_dark", m))
    parts.extend(add_win("Win", (0.72, -1.22, 1.42), 0.92, 0.72, m, mg))
    parts.append(add_box("Shelf", (1.42, 0.42, 0.86), (0.78, -1.56, 0.74), swatch="hinoki_mid", mat=m, bevel=0.02))
    for i, sw in enumerate(("cheek_pink", "mana_cyan", "sprout_green")):
        parts.append(add_sph(f"Pot_{i}", 0.14, (0.38 + i * 0.40, -1.58, 1.30), swatch=sw, mat=mg))
    parts.append(add_cyl("HerbHang", 0.16, 0.04, 0.46, 5, (-1.45, -1.45, 1.72), swatch="moss_green", mat=m))
    parts.append(add_sph("MortarSign", 0.22, (-1.52, -1.62, 2.08), (1.0, 0.8, 0.65), swatch="pure_gold", mat=m))
    join_and_ground(parts, "FacApothecaryShop")
    out = OUT_DIR / "fac_apothecary_shop.glb"; export_glb(out); return out


def build_restaurant():
    bpy.ops.wm.read_factory_settings(use_empty=True)
    m, mg, _ = make_mats()
    parts = [
        add_box("Base", (4.4, 3.6, 0.32), (0, 0, 0.16), swatch="stone_mid", mat=m, bevel=0.04),
        add_box("Walls", (3.8, 2.6, 2.05), (0, 0.35, 1.34), swatch="towel_peach", mat=m, bevel=0.04),
        add_box("Chim", (0.58, 0.58, 1.75), (1.15, 0.72, 3.20), swatch="stone_mid", mat=m, bevel=0.04),
        add_box("Door", (0.86, 0.18, 1.42), (-0.82, -0.96, 1.04), swatch="hinoki_dark", mat=m),
    ]
    parts.extend(add_pitched_roof("Roof", 4.35, 3.25, 1.40, (0, 0.35, 2.32), "leaf_autumn", "hinoki_dark", m))
    for i in range(5):
        parts.append(add_box(f"Aw_{i}", (0.64, 1.05, 0.10), (-1.28 + i * 0.64, -1.42, 2.02),
                             rot=(math.radians(24), 0, 0), swatch="leaf_autumn" if i % 2 == 0 else "towel_cream", mat=m, bevel=0.015))
    parts.extend(add_win("Win", (0.76, -0.96, 1.42), 1.15, 0.74, m, mg))
    # Outdoor dining table w/ steaming stew pot & stools
    parts.extend([
        add_cyl("TblTop", 0.58, 0.58, 0.10, 10, (0.75, -1.35, 0.86), swatch="hinoki_light", mat=m),
        add_cyl("TblLeg", 0.12, 0.18, 0.56, 8, (0.75, -1.35, 0.56), swatch="hinoki_dark", mat=m),
        add_cyl("StewPot", 0.24, 0.22, 0.20, 8, (0.75, -1.35, 1.00), swatch="shadow_charcoal", mat=m),
        add_cyl("Stew", 0.20, 0.20, 0.04, 8, (0.75, -1.35, 1.10), swatch="tiger_orange", mat=m),
        add_cyl("Stool1", 0.18, 0.18, 0.42, 8, (0.08, -1.35, 0.50), swatch="hinoki_mid", mat=m),
        add_cyl("Stool2", 0.18, 0.18, 0.42, 8, (1.42, -1.35, 0.50), swatch="hinoki_mid", mat=m),
    ])
    join_and_ground(parts, "FacRestaurant")
    out = OUT_DIR / "fac_restaurant.glb"; export_glb(out); return out


def build_warehouse():
    bpy.ops.wm.read_factory_settings(use_empty=True)
    m, _, _ = make_mats()
    parts = [
        add_box("Base", (4.8, 3.8, 0.34), (0, 0, 0.17), swatch="stone_dark", mat=m, bevel=0.05),
        add_box("Walls", (4.2, 3.2, 2.35), (0, 0.12, 1.50), swatch="hinoki_mid", mat=m, bevel=0.04),
        add_box("DoorFrame", (1.92, 0.24, 1.92), (-0.25, -1.48, 1.28), swatch="hinoki_dark", mat=m, bevel=0.03),
        add_box("DoorL", (0.82, 0.26, 1.76), (-0.68, -1.50, 1.22), swatch="hinoki_light", mat=m, bevel=0.02),
        add_box("DoorR", (0.82, 0.26, 1.76), (0.18, -1.50, 1.22), swatch="hinoki_light", mat=m, bevel=0.02),
        # Hoist pulley beam at gable apex
        add_box("HoistBeam", (0.20, 1.15, 0.20), (-0.25, -1.85, 3.12), swatch="hinoki_dark", mat=m),
        add_box("HoistRope", (0.05, 0.05, 1.15), (-0.25, -2.28, 2.52), swatch="rope_tan", mat=m),
        add_box("CrateHoist", (0.64, 0.64, 0.60), (-0.25, -2.28, 1.88), swatch="hinoki_light", mat=m, bevel=0.03),
        # Stacked crates, sacks & barrel outside
        add_box("Cr1", (0.68, 0.68, 0.64), (1.42, -1.35, 0.66), swatch="hinoki_light", mat=m, bevel=0.03),
        add_box("Cr2", (0.56, 0.56, 0.52), (1.42, -1.35, 1.24), swatch="rope_tan", mat=m, bevel=0.03),
        add_cyl("Bar1", 0.30, 0.30, 0.70, 10, (-1.58, -1.25, 0.68), swatch="hinoki_dark", mat=m),
    ]
    parts.extend(add_pitched_roof("Roof", 4.75, 3.75, 1.48, (0, 0.12, 2.64), "slate_blue", "hinoki_dark", m))
    join_and_ground(parts, "FacWarehouse")
    out = OUT_DIR / "fac_warehouse.glb"; export_glb(out); return out


def render_grid_and_save_blend(items):
    bpy.ops.wm.read_factory_settings(use_empty=True)
    for i, (p, _) in enumerate(items):
        before = set(bpy.data.objects)
        bpy.ops.import_scene.gltf(filepath=str(p))
        for o in bpy.data.objects:
            if o not in before:
                o.location.x += (i % 5 - 2.0) * 6.0
                o.location.y += (0.5 - i // 5) * 5.8
    ru.save_packed_blend(OUT_BLEND)

    tiles = []
    for i, (p, label) in enumerate(items):
        bpy.ops.wm.read_factory_settings(use_empty=True)
        scene = bpy.context.scene
        ru.configure_cycles_cpu(scene, width=360, height=300, samples=28, transparent=False)
        ru.setup_cozy_world_and_lights(scene, bg_color=(0.95, 0.92, 0.86, 1.0), world_strength=0.68,
                                       key_energy=3.0, fill_energy=1.05, rim_energy=1.2)
        ru.add_studio_floor(scene, z=0.0, size=24.0, color=(0.88, 0.85, 0.79, 1.0))
        bpy.ops.import_scene.gltf(filepath=str(p))
        meshes = [o for o in bpy.data.objects if o.type == 'MESH' and o.name != "StudioFloor"]
        ru.setup_25d_camera(scene, meshes, azimuth_deg=32.0, elevation_deg=26.0, padding=1.22, ortho=True)
        fp = TMP_DIR / f"fac_{i}.png"
        scene.render.filepath = str(fp)
        bpy.ops.render.render(write_still=True)
        tiles.append((fp, label))

    cols, rows = 5, 2
    cw, ch = 356, 336
    W, H = cols * cw + 40, rows * ch + 112
    canvas = Image.new("RGB", (W, H), (50, 40, 35))
    draw = ImageDraw.Draw(canvas)
    f_t = ru.load_pil_font(26, bold=True)
    f_l = ru.load_pil_font(15, bold=True)
    draw.text((26, 22), "Wave 3 Pack I — 10 Management Facilities (GLB + management_facilities.blend)", fill=(252, 238, 208), font=f_t)
    for idx, (fp, lbl) in enumerate(tiles):
        r, c = divmod(idx, cols)
        x0, y0 = 20 + c * cw + 5, 86 + r * ch + 5
        im = Image.open(fp).convert("RGB").resize((cw - 12, ch - 44), Image.Resampling.LANCZOS)
        draw.rounded_rectangle([x0 - 2, y0 - 2, x0 + cw - 10, y0 + ch - 10], radius=10, outline=(218, 182, 118), width=2)
        canvas.paste(im, (x0, y0))
        draw.rectangle([x0, y0 + ch - 44, x0 + cw - 12, y0 + ch - 12], fill=(68, 52, 42))
        tw = draw.textlength(lbl, font=f_l)
        draw.text((x0 + (cw - 12 - tw) / 2, y0 + ch - 38), lbl, fill=(250, 234, 198), font=f_l)
    canvas.save(OUT_PREV)
    print(f"Saved preview -> {OUT_PREV}")


if __name__ == "__main__":
    items = [
        (build_farm_plot(), "Farm Plot"),
        (build_mine_entrance(), "Mine Entrance"),
        (build_herb_garden(), "Herb Garden"),
        (build_fishery_dock(), "Fishery Dock"),
        (build_wind_mill(), "Wind Mill (Anim)"),
        (build_smelter(), "Blast Smelter"),
        (build_tailor_shop(), "Tailor Shop"),
        (build_apothecary_shop(), "Apothecary Shop"),
        (build_restaurant(), "Restaurant"),
        (build_warehouse(), "Warehouse"),
    ]
    render_grid_and_save_blend(items)
