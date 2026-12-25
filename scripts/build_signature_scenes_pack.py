"""Build Wave 3 Pack H — 8 Signature World Scenes (models/scenes/):
1. scene_bamboo_grove.glb      (竹林 — 6 bamboo stalks, rings, leaf tufts, mossy stone & mini stone lantern)
2. scene_wheat_field.glb       (小麥田 — tilled earth plot, fence corner, golden wheat tufts, scarecrow & sheaf)
3. scene_orc_tent.glb          (獸人帳篷 — leather A-frame tent, crossed ridge poles, bone horns, fur flap & campfire)
4. scene_tribal_totem.glb      (圖騰 — stone plinth, 3-tier carved totem pole, wood wings, feathers & glowing rune eyes)
5. scene_forge_furnace.glb     (鍛造爐 — domed brick furnace, glowing coal mouth, bellows, anvil, quench tub & rack)
6. scene_guild_hall_board.glb  (公會建築加任務板 — 2-story guild hall w/ shield porch + standalone pinned quest board)
7. scene_tavern_inn.glb        (酒館 — red-roofed 2-story fantasy tavern, barrels, glowing windows & mug sign)
8. scene_hotspring_ryokan.glb  (溫泉旅館本體 — 2-story Japanese timber ryokan, blue-slate roof, noren & lanterns)
Saves blend/signature_scenes.blend and renders previews/14_signature_scenes_25d.png.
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
OUT_DIR = BASE_DIR / "models" / "scenes"
OUT_BLEND = BASE_DIR / "blend" / "signature_scenes.blend"
OUT_PREV = BASE_DIR / "previews" / "14_signature_scenes_25d.png"
TMP_DIR = BASE_DIR / "previews" / "_tmp_scenes"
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


def add_sph(name, radius, loc, scale=(1, 1, 1), rot=(0, 0, 0), swatch="moss_green", mat=None, seg=8, ring=6):
    bpy.ops.mesh.primitive_uv_sphere_add(segments=seg, ring_count=ring, radius=radius, location=loc, rotation=rot)
    o = bpy.context.active_object
    o.name = name
    o.scale = scale
    bpy.ops.object.transform_apply(location=False, rotation=False, scale=True)
    ru.assign_uv_swatch(o, swatch, PUV)
    ru.set_flat_shading(o, True)
    o.data.materials.append(mat)
    return o


def add_pitched_roof(name, width, depth, height, loc, swatch_roof, swatch_trim, mat, gable_swatch="cloth_cream"):
    parts = []
    half_d = depth * 0.54
    slope_len = math.hypot(half_d, height)
    ang = math.atan2(height, half_d)
    for side in (-1, 1):
        parts.append(add_box(
            f"{name}_Slab_{side}", (width, slope_len + 0.18, 0.22),
            (loc[0], loc[1] + side * (half_d * 0.50), loc[2] + height * 0.50),
            rot=(-side * ang, 0, 0), swatch=swatch_roof, mat=mat, bevel=0.025,
        ))
    parts.append(add_box(f"{name}_Ridge", (width + 0.18, 0.28, 0.26), (loc[0], loc[1], loc[2] + height + 0.06),
                         swatch=swatch_trim, mat=mat, bevel=0.03))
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
    ru.assign_uv_swatch(go, gable_swatch, PUV)
    ru.set_flat_shading(go, True)
    go.data.materials.append(mat)
    parts.append(go)
    return parts


def add_glowing_window(name, loc, rot_z, w, h, wood_mat, glow_mat):
    cx, cy, cz = loc
    return [
        add_box(f"{name}_F", (w + 0.16, 0.14, h + 0.16), (cx, cy, cz), rot=(0, 0, rot_z), swatch="hinoki_dark", mat=wood_mat, bevel=0.015),
        add_box(f"{name}_G", (w, 0.16, h), (cx, cy, cz), rot=(0, 0, rot_z), swatch="lantern_glow", mat=glow_mat, bevel=0.0),
        add_box(f"{name}_V", (0.06, 0.19, h), (cx, cy, cz), rot=(0, 0, rot_z), swatch="hinoki_dark", mat=wood_mat, bevel=0.0),
        add_box(f"{name}_H", (w, 0.19, 0.06), (cx, cy, cz), rot=(0, 0, rot_z), swatch="hinoki_dark", mat=wood_mat, bevel=0.0),
    ]


def make_mats():
    return (
        ru.make_palette_material("scn_matte_mat", PALETTE_PNG, roughness=0.80, specular=0.18),
        ru.make_palette_material("scn_glow_mat", PALETTE_PNG, roughness=0.28, emission_strength=2.6),
        ru.make_palette_material("scn_metal_mat", PALETTE_PNG, roughness=0.34, metallic=0.72),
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


def export_glb(path):
    bpy.ops.file.pack_all()
    bpy.ops.export_scene.gltf(filepath=str(path), export_format='GLB', export_yup=True, export_materials='EXPORT')
    print(f"Exported -> {path}")


def build_bamboo_grove():
    bpy.ops.wm.read_factory_settings(use_empty=True)
    m, mg, _ = make_mats()
    parts = [
        add_box("Ground", (4.0, 3.4, 0.28), (0, 0, 0.14), swatch="moss_dk", mat=m, bevel=0.08),
        add_sph("Rock1", 0.55, (-1.15, -0.75, 0.34), (1.2, 0.9, 0.55), swatch="stone_mid", mat=m),
        add_sph("Rock2", 0.42, (1.25, 0.65, 0.30), (1.1, 1.0, 0.52), swatch="stone_light", mat=m),
    ]
    stalks = [(-1.05, 0.55, 3.8, 0.14), (-0.45, 0.85, 4.4, 0.16), (0.25, 0.65, 4.1, 0.15),
              (0.95, 0.25, 3.6, 0.13), (-0.25, -0.15, 3.5, 0.13), (0.72, -0.65, 3.2, 0.12)]
    for i, (bx, by, h, r) in enumerate(stalks):
        parts.append(add_cyl(f"Bamb_{i}", r, r * 0.82, h, 8, (bx, by, 0.26 + h * 0.5),
                             rot=(0.04 * (i % 3 - 1), 0.03 * (i % 2 - 0.5), 0), swatch="bamboo_green" if i % 2 == 0 else "bamboo_dk", mat=m))
        for k in range(1, 5):
            parts.append(add_cyl(f"Node_{i}_{k}", r * 1.18, r * 1.18, 0.06, 8, (bx, by, 0.26 + h * k / 5.0), swatch="sprout_dk", mat=m))
        parts.append(add_sph(f"TuftA_{i}", 0.52, (bx + 0.22, by - 0.08, 0.26 + h - 0.1), (1.2, 0.9, 0.55), swatch="pine_hi", mat=m))
        parts.append(add_sph(f"TuftB_{i}", 0.44, (bx - 0.28, by + 0.14, 0.26 + h - 0.45), (1.1, 0.85, 0.50), swatch="bamboo_green", mat=m))
    # Mini stone lantern (tōrō)
    lx, ly = 0.28, -0.92
    parts.extend([
        add_box("LanBase", (0.58, 0.58, 0.22), (lx, ly, 0.36), swatch="stone_light", mat=m, bevel=0.03),
        add_cyl("LanPost", 0.14, 0.16, 0.56, 6, (lx, ly, 0.72), swatch="stone_mid", mat=m),
        add_box("LanBox", (0.40, 0.40, 0.34), (lx, ly, 1.14), swatch="lantern_glow", mat=mg, bevel=0.02),
        add_cyl("LanRoof", 0.52, 0.10, 0.30, 4, (lx, ly, 1.44), rot=(0, 0, math.radians(45)), swatch="stone_dark", mat=m),
    ])
    join_and_ground(parts, "SceneBambooGrove")
    out = OUT_DIR / "scene_bamboo_grove.glb"; export_glb(out); return out


def build_wheat_field():
    bpy.ops.wm.read_factory_settings(use_empty=True)
    m, _, _ = make_mats()
    parts = [add_box("Soil", (4.2, 3.6, 0.28), (0, 0, 0.14), swatch="dirt_warm", mat=m, bevel=0.06)]
    for ry in (-1.05, -0.35, 0.35, 1.05):
        parts.append(add_box(f"Furrow_{ry}", (3.6, 0.42, 0.14), (0, ry, 0.30), swatch="wood_bark", mat=m, bevel=0.04))
        for rx in (-1.4, -0.8, -0.2, 0.4, 1.0, 1.45):
            if rx > 0.6 and ry < -0.5:
                continue
            parts.append(add_cyl(f"Wh_{rx}_{ry}", 0.14, 0.05, 0.58, 5, (rx, ry, 0.60), rot=(0.06, -0.05, 0), swatch="yuzu_gold", mat=m))
            parts.append(add_sph(f"Head_{rx}_{ry}", 0.11, (rx + 0.02, ry - 0.02, 0.90), (0.68, 0.68, 1.85), rot=(0.14, -0.10, 0), swatch="pure_gold" if (int((rx+ry)*10) % 2 == 0) else "scarf_trim", mat=m))
    # Wooden fence corner
    for fx in (-1.85, -0.95, 0.0):
        parts.append(add_box(f"FPB_{fx}", (0.14, 0.14, 0.92), (fx, 1.56, 0.68), swatch="hinoki_dark", mat=m))
    parts.append(add_box("FRB1", (2.1, 0.08, 0.12), (-0.92, 1.56, 0.88), swatch="hinoki_mid", mat=m))
    parts.append(add_box("FRB2", (2.1, 0.08, 0.12), (-0.92, 1.56, 0.54), swatch="hinoki_mid", mat=m))
    # Cute scarecrow + wheat sheaf bundle
    sx, sy = 1.15, -0.92
    parts.extend([
        add_cyl("ScPole", 0.06, 0.06, 1.68, 6, (sx, sy, 1.08), swatch="hinoki_dark", mat=m),
        add_box("ScArms", (1.08, 0.08, 0.08), (sx, sy, 1.38), swatch="hinoki_dark", mat=m),
        add_box("ScShirt", (0.56, 0.28, 0.56), (sx, sy, 1.20), swatch="slate_blue", mat=m, bevel=0.04),
        add_sph("ScHead", 0.22, (sx, sy, 1.68), swatch="towel_cream", mat=m),
        add_cyl("ScHatBrim", 0.44, 0.44, 0.06, 10, (sx, sy, 1.88), swatch="rope_tan", mat=m),
        add_cyl("ScHatTop", 0.24, 0.08, 0.34, 8, (sx, sy, 2.06), swatch="scarf_trim", mat=m),
        add_cyl("Sheaf", 0.34, 0.26, 0.68, 8, (-1.28, -1.18, 0.56), rot=(math.radians(82), 0, 0.4), swatch="pure_gold", mat=m),
    ])
    join_and_ground(parts, "SceneWheatField")
    out = OUT_DIR / "scene_wheat_field.glb"; export_glb(out); return out


def build_orc_tent():
    bpy.ops.wm.read_factory_settings(use_empty=True)
    m, mg, _ = make_mats()
    parts = [
        add_box("Pad", (4.4, 3.8, 0.24), (0, 0, 0.12), swatch="dirt_warm", mat=m, bevel=0.06),
        # Big rugged leather A-frame orc tent
        add_cyl("TentBody", 1.85, 0.18, 2.85, 6, (0, 0.28, 1.64), rot=(0, 0, math.radians(30)), swatch="leather_brown", mat=m),
        add_box("DoorCut", (1.12, 0.50, 1.38), (0, -0.96, 0.92), swatch="shadow_charcoal", mat=m, bevel=0.04),
        add_box("FurFlapL", (0.48, 0.18, 1.32), (-0.52, -1.18, 0.96), rot=(0, 0.24, 0.15), swatch="tiger_cream", mat=m, bevel=0.04),
        add_box("FurFlapR", (0.48, 0.18, 1.32), (0.52, -1.18, 0.96), rot=(0, -0.24, -0.15), swatch="tiger_cream", mat=m, bevel=0.04),
        add_cyl("StripeBand", 1.46, 1.24, 0.34, 6, (0, 0.28, 1.06), rot=(0, 0, math.radians(30)), swatch="scarf_burgundy", mat=m),
    ]
    # Crossed timber ridge poles + bone horns atop tent
    for side in (-1, 1):
        parts.append(add_cyl(f"Pole_{side}", 0.08, 0.06, 3.45, 6, (side * 0.42, 0.28, 1.86),
                             rot=(0, math.radians(side * -22), 0), swatch="hinoki_dark", mat=m))
        parts.append(add_cyl(f"Horn_{side}", 0.12, 0.025, 0.78, 6, (side * 0.34, -0.78, 1.72),
                             rot=(math.radians(-42), math.radians(side * 42), 0), swatch="towel_cream", mat=m))
    # Stone-ring campfire in front
    fx, fy = 1.05, -1.35
    for i in range(6):
        a = i * math.pi * 2 / 6
        parts.append(add_sph(f"FStone_{i}", 0.18, (fx + math.cos(a) * 0.38, fy + math.sin(a) * 0.38, 0.28), swatch="stone_mid", mat=m))
    parts.append(add_cyl("FireFlame", 0.26, 0.05, 0.56, 6, (fx, fy, 0.54), swatch="lantern_glow", mat=mg))
    join_and_ground(parts, "SceneOrcTent")
    out = OUT_DIR / "scene_orc_tent.glb"; export_glb(out); return out


def build_tribal_totem():
    bpy.ops.wm.read_factory_settings(use_empty=True)
    m, mg, _ = make_mats()
    parts = [
        add_cyl("Plinth1", 1.35, 1.15, 0.38, 8, (0, 0, 0.19), swatch="stone_dark", mat=m),
        add_cyl("Plinth2", 0.92, 0.82, 0.30, 8, (0, 0, 0.52), swatch="stone_mid", mat=m),
        # 3-tier carved wood totem pole
        add_cyl("Tier1", 0.52, 0.48, 1.15, 8, (0, 0, 1.22), swatch="hinoki_dark", mat=m),
        add_cyl("Tier2", 0.48, 0.44, 1.10, 8, (0, 0, 2.34), swatch="wood_bark", mat=m),
        add_cyl("Tier3", 0.44, 0.38, 1.05, 8, (0, 0, 3.40), swatch="hinoki_mid", mat=m),
        add_cyl("Cap", 0.50, 0.12, 0.42, 6, (0, 0, 4.10), swatch="scarf_burgundy", mat=m),
    ]
    # Carved beast masks & glowing cyan rune eyes on each tier
    for i, (tz, sw) in enumerate(((1.26, "scarf_burgundy"), (2.36, "slate_blue"), (3.42, "pure_gold"))):
        parts.append(add_box(f"Mask_{i}", (0.76, 0.24, 0.52), (0, -0.44, tz), swatch=sw, mat=m, bevel=0.04))
        parts.append(add_sph(f"EyeL_{i}", 0.09, (-0.18, -0.56, tz + 0.08), swatch="mana_cyan", mat=mg))
        parts.append(add_sph(f"EyeR_{i}", 0.09, (0.18, -0.56, tz + 0.08), swatch="mana_cyan", mat=mg))
        parts.append(add_box(f"Beak_{i}", (0.20, 0.30, 0.18), (0, -0.60, tz - 0.10), swatch="towel_cream", mat=m, bevel=0.03))
    # Spread carved wooden wings on Tier 2
    for side in (-1, 1):
        parts.append(add_box(f"WingA_{side}", (1.12, 0.14, 0.42), (side * 0.92, 0.0, 2.48),
                             rot=(0, math.radians(-side * 18), 0), swatch="hinoki_light", mat=m, bevel=0.03))
        parts.append(add_box(f"WingB_{side}", (0.86, 0.12, 0.28), (side * 0.80, 0.0, 2.12),
                             rot=(0, math.radians(-side * 24), 0), swatch="scarf_burgundy", mat=m, bevel=0.02))
        parts.append(add_box(f"Feath_{side}", (0.16, 0.06, 0.62), (side * 0.46, 0.0, 4.18),
                             rot=(0, math.radians(-side * 28), 0), swatch="mana_teal" if side == 1 else "scarf_burgundy", mat=m, bevel=0.02))
    join_and_ground(parts, "SceneTribalTotem")
    out = OUT_DIR / "scene_tribal_totem.glb"; export_glb(out); return out


def build_forge_furnace():
    bpy.ops.wm.read_factory_settings(use_empty=True)
    m, mg, mm = make_mats()
    parts = [
        add_box("Base", (4.4, 3.6, 0.30), (0, 0, 0.15), swatch="stone_dark", mat=m, bevel=0.05),
        # Domed stone brick furnace + thick stack chimney
        add_box("FurnBody", (1.85, 1.55, 1.65), (-0.82, 0.35, 1.12), swatch="stone_mid", mat=m, bevel=0.08),
        add_cyl("FurnDome", 1.05, 0.62, 0.92, 8, (-0.82, 0.35, 2.38), swatch="stone_dark", mat=m),
        add_cyl("FurnStack", 0.48, 0.38, 1.85, 8, (-0.82, 0.35, 3.62), swatch="stone_mid", mat=m),
        add_box("FurnMouth", (0.98, 0.36, 0.72), (-0.82, -0.44, 0.88), swatch="lantern_glow", mat=mg, bevel=0.04),
        add_box("CoalBed", (0.86, 0.50, 0.24), (-0.82, -0.62, 0.56), swatch="yuzu_gold", mat=mg, bevel=0.03),
        # Leather bellows on side
        add_box("Bellows", (0.92, 0.56, 0.38), (-1.92, -0.10, 0.92), rot=(0, math.radians(-18), 0), swatch="leather_brown", mat=m, bevel=0.04),
        # Standalone anvil on timber stump
        add_cyl("Stump", 0.36, 0.32, 0.64, 8, (1.05, -0.35, 0.62), swatch="wood_bark", mat=m),
        add_box("AnvilBase", (0.50, 0.38, 0.18), (1.05, -0.35, 1.02), swatch="shadow_charcoal", mat=mm, bevel=0.02),
        add_box("AnvilTop", (0.84, 0.34, 0.22), (1.05, -0.35, 1.32), swatch="iron_metal", mat=mm, bevel=0.03),
        add_cyl("AnvilHorn", 0.12, 0.02, 0.32, 6, (1.58, -0.35, 1.32), rot=(0, math.radians(90), 0), swatch="iron_metal", mat=mm),
        # Quench barrel + weapon rack
        add_cyl("QuenchTub", 0.36, 0.40, 0.72, 10, (-0.15, -1.05, 0.66), swatch="hinoki_mid", mat=m),
        add_cyl("QuenchW", 0.32, 0.32, 0.06, 10, (-0.15, -1.05, 1.00), swatch="water_hotspring", mat=m),
        add_box("Rack", (1.28, 0.22, 1.12), (1.18, 0.95, 0.86), swatch="hinoki_dark", mat=m, bevel=0.02),
        add_box("Swd1", (0.10, 0.08, 0.92), (0.88, 0.82, 1.24), swatch="iron_metal", mat=mm),
        add_box("Swd2", (0.10, 0.08, 0.92), (1.18, 0.82, 1.24), swatch="iron_metal", mat=mm),
        add_box("Swd3", (0.10, 0.08, 0.92), (1.48, 0.82, 1.24), swatch="pure_gold", mat=mm),
    ]
    join_and_ground(parts, "SceneForgeFurnace")
    out = OUT_DIR / "scene_forge_furnace.glb"; export_glb(out); return out


def build_guild_hall_board():
    bpy.ops.wm.read_factory_settings(use_empty=True)
    m, mg, mm = make_mats()
    parts = [
        add_box("Base", (5.2, 4.4, 0.38), (0, 0, 0.19), swatch="stone_mid", mat=m, bevel=0.05),
        # 2-story guild hall slightly offset left so quest board stands proudly beside front porch!
        add_box("Floor1", (3.8, 3.0, 2.15), (-0.45, 0.25, 1.44), swatch="cloth_cream", mat=m, bevel=0.04),
        add_box("MidTrim", (4.05, 3.25, 0.22), (-0.45, 0.25, 2.55), swatch="hinoki_dark", mat=m, bevel=0.02),
        add_box("Floor2", (3.9, 3.1, 1.65), (-0.45, 0.25, 3.44), swatch="hinoki_light", mat=m, bevel=0.04),
    ]
    parts.extend(add_pitched_roof("Roof", 4.65, 3.85, 1.65, (-0.45, 0.25, 4.22), "slate_blue", "hinoki_dark", m))
    # Double door porch + gold shield emblem above entrance
    parts.extend([
        add_box("PorchRoof", (1.65, 0.95, 0.18), (-0.45, -1.62, 2.18), rot=(math.radians(16), 0, 0), swatch="slate_blue", mat=m, bevel=0.02),
        add_box("Door", (1.12, 0.18, 1.56), (-0.45, -1.26, 1.15), swatch="hinoki_dark", mat=m, bevel=0.02),
        add_cyl("ShieldCrest", 0.36, 0.28, 0.14, 6, (-0.45, -1.36, 2.48), rot=(math.radians(90), 0, 0), swatch="pure_gold", mat=mm),
    ])
    parts.extend(add_glowing_window("WinL", (-1.52, -1.26, 1.56), 0, 0.68, 0.68, m, mg))
    parts.extend(add_glowing_window("WinR", (0.62, -1.26, 1.56), 0, 0.68, 0.68, m, mg))
    parts.extend(add_glowing_window("Win2L", (-1.28, -1.31, 3.46), 0, 0.62, 0.60, m, mg))
    parts.extend(add_glowing_window("Win2R", (0.38, -1.31, 3.46), 0, 0.62, 0.60, m, mg))
    # Standalone roofed wooden Quest Board covered in colorful quest notices!
    bx, by = 1.92, -1.28
    parts.extend([
        add_box("QPostL", (0.16, 0.16, 2.05), (bx - 0.62, by, 1.38), swatch="hinoki_dark", mat=m),
        add_box("QPostR", (0.16, 0.16, 2.05), (bx + 0.62, by, 1.38), swatch="hinoki_dark", mat=m),
        add_box("QBoard", (1.28, 0.12, 0.96), (bx, by, 1.62), swatch="hinoki_mid", mat=m, bevel=0.02),
        add_box("QRoof", (1.68, 0.68, 0.16), (bx, by, 2.38), swatch="slate_blue", mat=m, bevel=0.025),
    ])
    for px, pz, sw in ((-0.38, 1.78, "towel_cream"), (0.0, 1.80, "yuzu_gold"), (0.38, 1.76, "towel_cream"),
                       (-0.22, 1.40, "blossom_pink"), (0.26, 1.42, "towel_cream")):
        parts.append(add_box(f"Note_{px}_{pz}", (0.28, 0.04, 0.30), (bx + px, by - 0.08, pz), swatch=sw, mat=m, bevel=0.005))
    join_and_ground(parts, "SceneGuildHallBoard")
    out = OUT_DIR / "scene_guild_hall_board.glb"; export_glb(out); return out


def build_tavern_inn():
    bpy.ops.wm.read_factory_settings(use_empty=True)
    m, mg, mm = make_mats()
    parts = [
        add_box("Base", (4.8, 3.8, 0.40), (0, 0, 0.20), swatch="stone_mid", mat=m, bevel=0.05),
        add_box("Floor1", (4.2, 3.2, 2.05), (0, 0, 1.42), swatch="cloth_cream", mat=m, bevel=0.04),
        add_box("Beam", (4.48, 3.48, 0.20), (0, 0, 2.48), swatch="hinoki_dark", mat=m, bevel=0.02),
        add_box("Floor2", (4.35, 3.35, 1.65), (0, 0, 3.36), swatch="hinoki_light", mat=m, bevel=0.04),
        add_box("Chim", (0.66, 0.66, 2.15), (-1.45, 0.72, 4.42), swatch="stone_mid", mat=m, bevel=0.04),
    ]
    parts.extend(add_pitched_roof("Roof", 5.05, 4.05, 1.60, (0, 0, 4.14), "scarf_burgundy", "hinoki_dark", m))
    parts.extend([
        add_box("Door", (0.98, 0.20, 1.48), (-0.75, -1.62, 1.14), swatch="hinoki_dark", mat=m, bevel=0.02),
        # Wooden beer barrels stacked outside
        add_cyl("Bar1", 0.32, 0.32, 0.72, 10, (1.45, -1.85, 0.74), swatch="hinoki_mid", mat=m),
        add_cyl("Bar2", 0.32, 0.32, 0.72, 10, (0.78, -1.85, 0.74), swatch="hinoki_dark", mat=m),
        add_cyl("Bar3", 0.28, 0.28, 0.62, 10, (1.12, -1.85, 1.40), swatch="hinoki_mid", mat=m),
        # Hanging golden beer mug tavern sign
        add_box("SignArm", (0.10, 0.85, 0.10), (-1.85, -1.92, 2.28), swatch="hinoki_dark", mat=m),
        add_box("SignBoard", (0.58, 0.10, 0.48), (-1.85, -2.25, 1.92), swatch="hinoki_light", mat=m, bevel=0.02),
        add_cyl("SignMug", 0.14, 0.14, 0.26, 8, (-1.85, -2.33, 1.90), swatch="pure_gold", mat=mm),
        add_sph("SignFoam", 0.14, (-1.85, -2.33, 2.04), (1.0, 0.7, 0.6), swatch="steam_white", mat=m),
    ])
    parts.extend(add_glowing_window("Win1", (0.85, -1.62, 1.56), 0, 1.15, 0.72, m, mg))
    parts.extend(add_glowing_window("Win2L", (-1.02, -1.69, 3.38), 0, 0.72, 0.62, m, mg))
    parts.extend(add_glowing_window("Win2R", (0.98, -1.69, 3.38), 0, 0.72, 0.62, m, mg))
    join_and_ground(parts, "SceneTavernInn")
    out = OUT_DIR / "scene_tavern_inn.glb"; export_glb(out); return out


def build_hotspring_ryokan():
    bpy.ops.wm.read_factory_settings(use_empty=True)
    m, mg, _ = make_mats()
    parts = [
        add_box("Base", (5.4, 4.2, 0.36), (0, 0, 0.18), swatch="stone_mid", mat=m, bevel=0.05),
        add_box("Deck", (5.0, 1.1, 0.18), (0, -1.78, 0.45), swatch="hinoki_mid", mat=m, bevel=0.03),
        add_box("Floor1", (4.8, 3.4, 2.05), (0, 0.12, 1.38), swatch="towel_cream", mat=m, bevel=0.03),
        # Lower Japanese eaves overhang
        add_box("EaveL", (5.45, 1.35, 0.16), (0, -1.68, 2.38), rot=(math.radians(20), 0, 0), swatch="slate_blue", mat=m, bevel=0.03),
        add_box("Floor2", (4.5, 3.1, 1.65), (0, 0.12, 3.24), swatch="hinoki_light", mat=m, bevel=0.03),
    ]
    parts.extend(add_pitched_roof("Roof", 5.65, 4.15, 1.55, (0, 0.12, 4.02), "slate_blue", "hinoki_dark", m, gable_swatch="towel_cream"))
    # Glowing shoji sliding doors + vermilion entrance noren curtains + hanging red-white lanterns!
    parts.extend(add_glowing_window("Shoji1", (-1.38, -1.59, 1.38), 0, 1.25, 1.32, m, mg))
    parts.extend(add_glowing_window("Shoji2", (1.38, -1.59, 1.38), 0, 1.25, 1.32, m, mg))
    parts.extend(add_glowing_window("Shoji2F", (0.0, -1.45, 3.26), 0, 2.65, 0.92, m, mg))
    for i, nx in enumerate((-0.42, -0.14, 0.14, 0.42)):
        parts.append(add_box(f"Noren_{i}", (0.24, 0.06, 0.56), (nx, -1.68, 1.88), swatch="scarf_burgundy", mat=m, bevel=0.01))
    parts.append(add_box("EntranceDoor", (1.12, 0.14, 1.48), (0, -1.58, 1.20), swatch="hinoki_dark", mat=m))
    for side in (-1, 1):
        parts.append(add_sph(f"RyoLan_{side}", 0.24, (side * 0.92, -1.96, 1.86), (0.85, 0.85, 1.15), swatch="lantern_glow", mat=mg))
        parts.append(add_cyl(f"RyoLanCap_{side}", 0.14, 0.14, 0.08, 8, (side * 0.92, -1.96, 2.12), swatch="scarf_burgundy", mat=m))
        parts.append(add_box(f"Post_{side}", (0.20, 0.20, 2.0), (side * 1.96, -1.98, 1.38), swatch="hinoki_dark", mat=m))
    join_and_ground(parts, "SceneHotspringRyokan")
    out = OUT_DIR / "scene_hotspring_ryokan.glb"; export_glb(out); return out


def render_grid_and_save_blend(items):
    # Save combined showcase .blend
    bpy.ops.wm.read_factory_settings(use_empty=True)
    for i, (p, _) in enumerate(items):
        before = set(bpy.data.objects)
        bpy.ops.import_scene.gltf(filepath=str(p))
        for o in bpy.data.objects:
            if o not in before:
                o.location.x += (i % 4 - 1.5) * 6.4
                o.location.y += (1 - i // 4) * 5.8
    ru.save_packed_blend(OUT_BLEND)

    # Render each card individually for crisp 4x2 grid sheet
    tiles = []
    for i, (p, label) in enumerate(items):
        bpy.ops.wm.read_factory_settings(use_empty=True)
        scene = bpy.context.scene
        ru.configure_cycles_cpu(scene, width=420, height=340, samples=32, transparent=False)
        ru.setup_cozy_world_and_lights(scene, bg_color=(0.95, 0.92, 0.86, 1.0), world_strength=0.68,
                                       key_energy=3.0, fill_energy=1.05, rim_energy=1.2)
        ru.add_studio_floor(scene, z=0.0, size=24.0, color=(0.88, 0.85, 0.79, 1.0))
        bpy.ops.import_scene.gltf(filepath=str(p))
        meshes = [o for o in bpy.data.objects if o.type == 'MESH' and o.name != "StudioFloor"]
        ru.setup_25d_camera(scene, meshes, azimuth_deg=34.0, elevation_deg=26.0, padding=1.22, ortho=True)
        fp = TMP_DIR / f"scn_{i}.png"
        scene.render.filepath = str(fp)
        bpy.ops.render.render(write_still=True)
        tiles.append((fp, label))

    cols, rows = 4, 2
    cw, ch = 410, 380
    W, H = cols * cw + 40, rows * ch + 112
    canvas = Image.new("RGB", (W, H), (50, 40, 35))
    draw = ImageDraw.Draw(canvas)
    f_t = ru.load_pil_font(26, bold=True)
    f_l = ru.load_pil_font(16, bold=True)
    draw.text((26, 22), "Wave 3 Pack H — 8 Signature World Scenes (GLB + signature_scenes.blend)", fill=(252, 238, 208), font=f_t)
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
        (build_bamboo_grove(), "Bamboo Grove"),
        (build_wheat_field(), "Wheat Field"),
        (build_orc_tent(), "Orc Tent & Fire"),
        (build_tribal_totem(), "Tribal Totem"),
        (build_forge_furnace(), "Forge Furnace"),
        (build_guild_hall_board(), "Guild Hall & Board"),
        (build_tavern_inn(), "Tavern Inn"),
        (build_hotspring_ryokan(), "Hot Spring Ryokan"),
    ]
    render_grid_and_save_blend(items)
