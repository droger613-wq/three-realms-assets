"""Build Wave 4 Set 1 — 8 Art-Matched KayKit-Style Buildings (models/buildings_art/bld_01..08):
Faithfully modeled after Google Drive reference art (建築1–建築8):
1. bld_01_guild_hall.glb       (建築1 — 公會: cobalt-blue cross-gable roof, dormer, quest board, twin blue banners)
2. bld_02_tavern.glb           (建築2 — 酒館: indigo roof, 2F vine balcony w/ fairy lights, beer mug sign, barrels)
3. bld_03_hotspring_ryokan.glb (建築3 — 溫泉旅館: charcoal-blue tiered roofs, shoji, steaming pool, bamboo, stone lantern)
4. bld_04_shrine_torii.glb     (建築4 — 神社鳥居: stone stairs, twin lanterns, pink sakura trees, vivid vermilion Torii)
5. bld_05_orc_tent.glb         (建築5 — 獸人帳篷: fur-hide long-tent, crossed ridge poles, bone horns, totem, campfire)
6. bld_06_smithy_workshop.glb  (建築6 — 鍛造工坊: terracotta roof, tall chimney, open arched glowing forge, anvil)
7. bld_07_farm_cottage.glb     (建築7 — 農場小屋: L-shaped terracotta cross-gable, wheat field, stone path, shade tree)
8. bld_08_mine_entrance.glb    (建築8 — 礦場入口: mossy rock hill, A-frame truss, rails, pink crystal cart & clusters)
Saves blend/art_buildings_set1.blend and renders previews/17_art_buildings_set1_25d.png.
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
OUT_BLEND = BASE_DIR / "blend" / "art_buildings_set1.blend"
OUT_PREV = BASE_DIR / "previews" / "17_art_buildings_set1_25d.png"
TMP_DIR = BASE_DIR / "previews" / "_tmp_art_bld1"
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
    """Solid closed pitched A-frame roof supporting both X-ridge (front/back slopes) and Y-ridge (cross-gables)."""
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


def add_window_box(name, loc, rot_z, w, h, m_pal, m_glow, flowers=True):
    cx, cy, cz = loc
    ps = [
        add_box(f"{name}_F", (w + 0.16, 0.14, h + 0.16), (cx, cy, cz), rot=(0, 0, rot_z), swatch="hinoki_dark", mat=m_pal, bevel=0.015),
        add_box(f"{name}_G", (w, 0.16, h), (cx, cy, cz), rot=(0, 0, rot_z), swatch="lantern_glow", mat=m_glow, bevel=0.0),
        add_box(f"{name}_V", (0.06, 0.19, h), (cx, cy, cz), rot=(0, 0, rot_z), swatch="hinoki_dark", mat=m_pal, bevel=0.0),
        add_box(f"{name}_H", (w, 0.19, 0.06), (cx, cy, cz), rot=(0, 0, rot_z), swatch="hinoki_dark", mat=m_pal, bevel=0.0),
    ]
    if flowers:
        dx, dy = math.sin(rot_z) * 0.14, -math.cos(rot_z) * 0.14
        ps.append(add_box(f"{name}_Box", (w + 0.18, 0.24, 0.18), (cx + dx, cy + dy, cz - h * 0.5 - 0.14), rot=(0, 0, rot_z), swatch="hinoki_mid", mat=m_pal, bevel=0.02))
        for i, off in enumerate((-w * 0.30, 0.0, w * 0.30)):
            fx = cx + dx + math.cos(rot_z) * off
            fy = cy + dy + math.sin(rot_z) * off
            ps.append(add_sph(f"{name}_Fl_{i}", 0.11, (fx, fy, cz - h * 0.5 + 0.02),
                              swatch="blossom_pink" if i == 1 else "moss_green", mat=m_pal))
    return ps


def add_arch_door(name, loc, w, h, m_pal):
    cx, cy, cz = loc
    return [
        add_box(f"{name}_Frame", (w + 0.22, 0.22, h), (cx, cy, cz), swatch="stone_mid", mat=m_pal, bevel=0.03),
        add_cyl(f"{name}_Arch", (w + 0.22) * 0.5, (w + 0.22) * 0.5, 0.18, 10, (cx, cy, cz + h * 0.5),
                rot=(math.radians(90), 0, 0), swatch="stone_mid", mat=m_pal),
        add_box(f"{name}_Panel", (w, 0.24, h * 0.94), (cx, cy - 0.02, cz - 0.02), swatch="hinoki_dark", mat=m_pal, bevel=0.02),
        add_cyl(f"{name}_Top", w * 0.5, w * 0.5, 0.20, 10, (cx, cy - 0.02, cz + h * 0.45),
                rot=(math.radians(90), 0, 0), swatch="hinoki_mid", mat=m_pal),
        add_sph(f"{name}_Knob", 0.055, (cx + w * 0.28, cy - 0.16, cz - 0.04), swatch="pure_gold", mat=m_pal),
    ]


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
        "glow": ru.make_palette_material("bld_glow_mat", PALETTE_PNG, roughness=0.28, emission_strength=2.6),
        "metal": ru.make_palette_material("bld_metal_mat", PALETTE_PNG, roughness=0.32, metallic=0.76),
        "cobalt": ru.make_solid_material("art_royal_blue", (0.04, 0.14, 0.44), roughness=0.70),
        "indigo": ru.make_solid_material("art_indigo_roof", (0.08, 0.09, 0.22), roughness=0.72),
        "ryokan": ru.make_solid_material("art_ryokan_tile", (0.05, 0.08, 0.13), roughness=0.66),
        "terra": ru.make_solid_material("art_terracotta", (0.48, 0.13, 0.04), roughness=0.72),
        "verm": ru.make_solid_material("art_vermilion", (0.62, 0.03, 0.02), roughness=0.58),
        "sakura": ru.make_solid_material("art_sakura", (0.86, 0.38, 0.52), roughness=0.76),
        "pink_cry": ru.make_solid_material("art_crystal_pink", (0.82, 0.24, 0.72), roughness=0.18, emission_strength=1.3),
        "molten": ru.make_solid_material("art_molten", (1.0, 0.26, 0.02), roughness=0.22, emission_strength=3.0),
        "water": ru.make_solid_material("art_water_gl", (0.05, 0.42, 0.48), roughness=0.22),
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


def export_glb(path):
    bpy.ops.file.pack_all()
    bpy.ops.export_scene.gltf(filepath=str(path), export_format='GLB', export_yup=True, export_materials='EXPORT')
    print(f"Exported -> {path}")


def build_01_guild_hall():
    bpy.ops.wm.read_factory_settings(use_empty=True)
    ms = make_palette_and_accents()
    m, mg = ms["pal"], ms["glow"]
    parts = [
        add_box("Base", (5.0, 4.4, 0.42), (0, 0, 0.21), swatch="stone_mid", mat=m, bevel=0.05),
        add_box("Floor1", (4.2, 3.2, 2.15), (0, 0.15, 1.48), swatch="cloth_cream", mat=m, bevel=0.04),
        add_box("BeamMid", (4.48, 3.48, 0.22), (0, 0.15, 2.58), swatch="hinoki_dark", mat=m, bevel=0.02),
        add_box("Floor2", (4.36, 3.36, 1.75), (0, 0.15, 3.52), swatch="towel_cream", mat=m, bevel=0.04),
        # Projecting front-left cross-gable bay
        add_box("FrontBay", (1.92, 1.15, 3.72), (-0.82, -1.25, 2.26), swatch="cloth_cream", mat=m, bevel=0.04),
        # Stone chimney
        add_box("Chim", (0.64, 0.64, 2.4), (1.65, 0.85, 4.72), swatch="stone_mid", mat=m, bevel=0.04),
        add_box("Step1", (1.65, 0.72, 0.20), (-0.82, -2.02, 0.10), swatch="stone_light", mat=m, bevel=0.03),
    ]
    # Timber corner posts
    for sx in (-2.06, 2.06):
        parts.append(add_box(f"Post_{sx}", (0.24, 3.32, 3.92), (sx, 0.15, 2.38), swatch="hinoki_dark", mat=m, bevel=0.02))
    # Steep royal cobalt-blue main roof + projecting cross-gable + upper dormer!
    parts.extend(add_pitched_roof("MainRoof", 5.15, 4.25, 2.10, (0, 0.15, 4.34), ms["cobalt"], m, m, axis='X'))
    parts.extend(add_pitched_roof("FrontGable", 2.38, 1.92, 1.48, (-0.82, -1.28, 4.28), ms["cobalt"], m, m, axis='Y'))
    parts.extend(add_pitched_roof("Dormer", 1.28, 1.35, 0.88, (1.05, -1.16, 4.92), ms["cobalt"], m, m, axis='Y'))
    parts.append(add_box("EntryHood", (1.58, 0.92, 0.18), (-0.82, -1.96, 2.18), rot=(math.radians(22), 0, 0), mat=ms["cobalt"], swatch=None, bevel=0.025))
    parts.extend(add_arch_door("GuildDoor", (-0.82, -1.80, 1.16), 0.92, 1.42, m))
    parts.extend(add_window_box("Win2L", (-0.82, -1.84, 3.34), 0, 0.78, 0.72, m, mg, flowers=True))
    parts.extend(add_window_box("Win1R", (1.18, -1.46, 1.72), 0, 0.78, 0.64, m, mg, flowers=False))
    parts.extend(add_window_box("Win2R", (1.05, -1.54, 3.42), 0, 0.76, 0.68, m, mg, flowers=True))
    # Wall-mounted Quest Board tucked cleanly below Win1R / beside door
    parts.append(add_box("QFrame", (1.18, 0.14, 0.86), (0.34, -1.56, 1.22), swatch="hinoki_dark", mat=m, bevel=0.02))
    for px, pz, sw in ((-0.32, 0.15, "towel_cream"), (0.04, 0.16, "yuzu_gold"), (0.34, 0.13, "towel_cream"), (-0.18, -0.17, "blossom_pink"), (0.22, -0.15, "towel_cream")):
        parts.append(add_box(f"Paper_{px}_{pz}", (0.26, 0.04, 0.26), (0.34 + px, -1.64, 1.22 + pz), swatch=sw, mat=m, bevel=0.005))
    for bx in (-1.92, 1.92):
        parts.append(add_box(f"Banner_{bx}", (0.42, 0.06, 0.96), (bx, -1.56, 3.05), mat=ms["cobalt"], swatch=None, bevel=0.015))
    # Corner moss bushes & flowers
    parts.append(add_sph("BushL", 0.38, (-2.05, -1.68, 0.56), (1.1, 0.9, 0.75), swatch="moss_green", mat=m))
    parts.append(add_sph("BushR", 0.34, (2.05, -1.62, 0.54), (1.1, 0.9, 0.72), swatch="pine_hi", mat=m))

    join_and_ground(parts, "Bld01GuildHall")
    out = OUT_DIR / "bld_01_guild_hall.glb"; export_glb(out); return out


def build_02_tavern():
    bpy.ops.wm.read_factory_settings(use_empty=True)
    ms = make_palette_and_accents()
    m, mg = ms["pal"], ms["glow"]
    parts = [
        add_box("Base", (4.8, 4.2, 0.40), (0, 0, 0.20), swatch="stone_mid", mat=m, bevel=0.05),
        add_box("Floor1", (4.1, 3.2, 2.08), (0.15, 0.12, 1.44), swatch="stone_light", mat=m, bevel=0.04),
        add_box("BeamMid", (4.4, 3.5, 0.22), (0.15, 0.12, 2.52), swatch="hinoki_dark", mat=m, bevel=0.02),
        add_box("Floor2", (4.25, 3.35, 1.72), (0.15, 0.12, 3.44), swatch="cloth_cream", mat=m, bevel=0.04),
        # Projecting right gable bay
        add_box("RightBay", (1.88, 1.05, 3.68), (1.12, -1.25, 2.24), swatch="cloth_cream", mat=m, bevel=0.04),
        # Tall left stone chimney
        add_box("Chim", (0.72, 0.72, 4.95), (-1.92, 0.22, 2.86), swatch="stone_mid", mat=m, bevel=0.05),
        add_box("ChimCap", (0.90, 0.90, 0.22), (-1.92, 0.22, 5.40), swatch="stone_dark", mat=m, bevel=0.03),
    ]
    # Indigo-slate cross-gable roof
    parts.extend(add_pitched_roof("MainRoof", 5.05, 4.05, 1.98, (0.15, 0.12, 4.26), ms["indigo"], m, m, axis='X'))
    parts.extend(add_pitched_roof("RightGable", 2.32, 1.56, 1.42, (1.12, -1.22, 4.02), ms["indigo"], m, m, axis='Y'))
    # Cantilevered 2F left wooden balcony w/ green vines & glowing fairy-light dots!
    parts.append(add_box("BalcDeck", (2.05, 0.92, 0.16), (-0.86, -1.86, 2.58), swatch="hinoki_dark", mat=m, bevel=0.02))
    parts.append(add_box("BalcRail", (2.05, 0.12, 0.56), (-0.86, -2.26, 2.94), swatch="hinoki_mid", mat=m, bevel=0.02))
    for i, vx in enumerate((-1.55, -1.05, -0.55, -0.10)):
        parts.append(add_sph(f"Vine_{i}", 0.22, (vx, -2.32, 2.74), (1.0, 0.65, 1.35), swatch="moss_green", mat=m))
        parts.append(add_sph(f"Fairy_{i}", 0.068, (vx + 0.12, -2.36, 2.50), swatch="lantern_glow", mat=mg))
    parts.extend(add_arch_door("TavDoor", (1.12, -1.78, 1.15), 0.92, 1.42, m))
    parts.extend(add_window_box("TavWin1", (-0.88, -1.49, 1.52), 0, 1.36, 0.78, m, mg, flowers=True))
    parts.extend(add_window_box("TavWin2", (1.12, -1.78, 3.32), 0, 0.80, 0.72, m, mg, flowers=True))
    parts.extend(add_window_box("TavWin2L", (-0.88, -1.56, 3.38), 0, 0.76, 0.68, m, mg, flowers=False))
    # Hanging beer-mug tavern sign on right gable + stacked ale barrels
    parts.append(add_box("SignArm", (0.10, 0.88, 0.10), (1.92, -1.96, 2.65), swatch="hinoki_dark", mat=m))
    parts.append(add_box("SignDisc", (0.58, 0.10, 0.56), (1.92, -2.28, 2.26), swatch="hinoki_light", mat=m, bevel=0.03))
    parts.append(add_cyl("Mug", 0.14, 0.14, 0.26, 8, (1.92, -2.36, 2.24), swatch="pure_gold", mat=ms["metal"]))
    parts.append(add_sph("Foam", 0.15, (1.92, -2.36, 2.38), (1.0, 0.6, 0.55), swatch="steam_white", mat=m))
    for bx, by, bz in ((-1.45, -1.95, 0.68), (-0.80, -1.95, 0.68), (-1.12, -1.95, 1.30)):
        parts.append(add_cyl(f"Bar_{bx}_{bz}", 0.30, 0.30, 0.66, 10, (bx, by, bz), swatch="hinoki_mid", mat=m))

    join_and_ground(parts, "Bld02Tavern")
    out = OUT_DIR / "bld_02_tavern.glb"; export_glb(out); return out


def build_03_hotspring_ryokan():
    bpy.ops.wm.read_factory_settings(use_empty=True)
    ms = make_palette_and_accents()
    m, mg = ms["pal"], ms["glow"]
    parts = [
        add_box("Ground", (6.0, 5.4, 0.30), (0, 0, 0.15), swatch="moss_dk", mat=m, bevel=0.06),
        # Main 2-story dark-cedar Japanese ryokan
        add_box("RyokanBase", (4.6, 3.0, 0.34), (0, 0.85, 0.44), swatch="stone_mid", mat=m, bevel=0.04),
        add_box("Deck", (4.8, 1.15, 0.18), (0, -0.78, 0.56), swatch="hinoki_mid", mat=m, bevel=0.025),
        add_box("Floor1", (4.4, 2.7, 1.98), (0, 0.85, 1.56), swatch="hinoki_dark", mat=m, bevel=0.03),
        add_box("LowerEave", (5.35, 1.55, 0.16), (0, -0.72, 2.52), rot=(math.radians(18), 0, 0), mat=ms["ryokan"], swatch=None, bevel=0.03),
        add_box("Floor2", (4.1, 2.4, 1.56), (0, 0.85, 3.38), swatch="towel_cream", mat=m, bevel=0.03),
        add_box("Balc2F", (4.3, 0.42, 0.46), (0, -0.42, 2.98), swatch="hinoki_dark", mat=m, bevel=0.02),
    ]
    parts.extend(add_pitched_roof("RoofTop", 5.25, 3.45, 1.48, (0, 0.85, 4.10), ms["ryokan"], m, m, axis='X', gable_swatch="hinoki_dark"))
    parts.extend(add_window_box("Shoji1L", (-1.15, -0.52, 1.52), 0, 1.52, 1.36, m, mg, flowers=False))
    parts.extend(add_window_box("Shoji1R", (1.15, -0.52, 1.52), 0, 1.52, 1.36, m, mg, flowers=False))
    parts.extend(add_window_box("Shoji2F", (0.0, -0.36, 3.44), 0, 2.76, 0.96, m, mg, flowers=False))
    # Hanging paper lanterns
    for lx in (-1.75, 0.0, 1.75):
        parts.append(add_sph(f"Lan_{lx}", 0.22, (lx, -1.25, 2.02), (0.86, 0.86, 1.15), swatch="lantern_glow", mat=mg))
    # Steaming turquoise rocky hot spring pool right in front of the porch!
    parts.append(add_sph("PoolWater", 1.52, (0.35, -1.68, 0.34), (1.35, 0.82, 0.14), mat=ms["water"], swatch=None, seg=14, ring=8))
    for i in range(11):
        a = i * math.pi * 2 / 11
        rx = 0.35 + math.cos(a) * 1.98
        ry = -1.68 + math.sin(a) * 1.18
        if ry < -0.65:
            parts.append(add_sph(f"PRock_{i}", 0.38, (rx, ry, 0.42), (1.15, 0.95, 0.65), swatch="stone_mid" if i % 2 == 0 else "stone_dark", mat=m))
    # Steam wisps
    for sx, sy, sz, sr in ((-0.2, -1.6, 0.88, 0.24), (0.4, -1.5, 1.18, 0.30), (0.8, -1.7, 1.52, 0.22)):
        parts.append(add_sph(f"Steam_{sx}", sr, (sx, sy, sz), swatch="steam_white", mat=m))
    # Towering emerald bamboo stalks behind left + stylized pine right + stone lantern
    for i, (bx, by, h) in enumerate(((-2.55, 1.35, 4.4), (-2.15, 1.75, 4.9), (-2.68, 0.55, 3.8))):
        parts.append(add_cyl(f"Bamb_{i}", 0.12, 0.09, h, 8, (bx, by, 0.25 + h * 0.5), swatch="bamboo_green", mat=m))
        parts.append(add_sph(f"BTuft_{i}", 0.48, (bx + 0.12, by, 0.25 + h), (1.2, 0.9, 0.55), swatch="pine_hi", mat=m))
    parts.append(add_cyl("PineTr", 0.16, 0.10, 1.85, 7, (2.55, -0.65, 1.12), swatch="wood_bark", mat=m))
    parts.append(add_sph("PineC1", 0.72, (2.55, -0.65, 2.02), (1.2, 1.0, 0.45), swatch="pine_green", mat=m))
    parts.append(add_sph("PineC2", 0.54, (2.55, -0.65, 2.48), (1.1, 0.95, 0.42), swatch="pine_hi", mat=m))
    parts.extend(add_toro_lantern("RyoToro", (-1.95, -1.65, 0.28), m, mg))

    join_and_ground(parts, "Bld03HotspringRyokan")
    out = OUT_DIR / "bld_03_hotspring_ryokan.glb"; export_glb(out); return out


def build_04_shrine_torii():
    bpy.ops.wm.read_factory_settings(use_empty=True)
    ms = make_palette_and_accents()
    m, mg = ms["pal"], ms["glow"]
    parts = [
        add_box("LowerPad", (5.4, 5.2, 0.26), (0, 0, 0.13), swatch="moss_dk", mat=m, bevel=0.05),
        # Upper shrine terrace & wide mossy stone stairs!
        add_box("Terrace", (4.6, 2.4, 1.12), (0, 1.25, 0.72), swatch="stone_mid", mat=m, bevel=0.05),
    ]
    for i in range(5):
        parts.append(add_box(f"Step_{i}", (2.45, 0.52, 0.24), (0, -1.92 + i * 0.48, 0.28 + i * 0.22), swatch="stone_light", mat=m, bevel=0.03))
    # Vivid vermilion-red Torii gate astride the stairs
    for side in (-1, 1):
        parts.append(add_cyl(f"TorBase_{side}", 0.22, 0.20, 0.36, 10, (side * 1.28, -0.62, 0.42), swatch="shadow_charcoal", mat=m))
        parts.append(add_cyl(f"TorPillar_{side}", 0.17, 0.15, 3.45, 10, (side * 1.28, -0.62, 2.28), mat=ms["verm"], swatch=None))
    parts.append(add_box("TorNuki", (3.55, 0.18, 0.24), (0, -0.62, 3.28), mat=ms["verm"], swatch=None, bevel=0.02))
    parts.append(add_box("TorKasagi", (4.15, 0.38, 0.28), (0, -0.62, 3.92), mat=ms["verm"], swatch=None, bevel=0.03))
    parts.append(add_box("TorCap", (4.35, 0.44, 0.18), (0, -0.62, 4.10), swatch="shadow_charcoal", mat=m, bevel=0.02))
    parts.append(add_box("TorPlaque", (0.36, 0.14, 0.54), (0, -0.62, 3.60), swatch="shadow_charcoal", mat=m, bevel=0.02))
    parts.append(add_box("TorGold", (0.20, 0.18, 0.36), (0, -0.62, 3.60), swatch="pure_gold", mat=m, bevel=0.01))
    # Glowing Shinto shrine pavilion atop terrace
    parts.append(add_box("ShrineBody", (2.45, 1.85, 1.65), (0, 1.35, 2.02), swatch="hinoki_dark", mat=m, bevel=0.04))
    parts.extend(add_pitched_roof("ShrineRoof", 3.15, 2.45, 1.18, (0, 1.35, 2.82), ms["ryokan"], m, m, axis='X', gable_swatch="hinoki_dark"))
    parts.append(add_box("ShrineGlow", (1.28, 0.14, 0.88), (0, 0.42, 1.98), swatch="lantern_glow", mat=mg, bevel=0.02))
    parts.append(add_box("OfferBox", (1.05, 0.46, 0.48), (0, 0.16, 1.48), swatch="hinoki_mid", mat=m, bevel=0.03))
    # Twin stone lanterns + lush blooming pink sakura cherry blossom trees!
    parts.extend(add_toro_lantern("LanL", (-1.52, -1.78, 0.24), m, mg))
    parts.extend(add_toro_lantern("LanR", (1.52, -1.78, 0.24), m, mg))
    for side in (-1, 1):
        tx, ty = side * 2.25, 0.65
        parts.append(add_cyl(f"SakTr_{side}", 0.20, 0.12, 2.25, 7, (tx, ty, 1.38), rot=(0.08, math.radians(-side * 12), 0), swatch="wood_bark", mat=m))
        parts.append(add_sph(f"SakC1_{side}", 1.05, (tx - side * 0.25, ty - 0.15, 2.85), (1.15, 1.0, 0.72), mat=ms["sakura"], swatch=None, seg=10, ring=7))
        parts.append(add_sph(f"SakC2_{side}", 0.82, (tx + side * 0.25, ty + 0.12, 3.25), (1.05, 0.95, 0.68), swatch="blossom_pink", mat=m, seg=10, ring=7))
    # Scattered sakura petal chips on steps
    for px, py in ((-0.6, -1.8), (0.5, -1.3), (-0.4, -0.8), (0.7, -0.4)):
        parts.append(add_box(f"Pet_{px}", (0.20, 0.14, 0.04), (px, py, 0.42 + max(0, (py + 1.8) * 0.35)), mat=ms["sakura"], swatch=None, bevel=0.01))

    join_and_ground(parts, "Bld04ShrineTorii")
    out = OUT_DIR / "bld_04_shrine_torii.glb"; export_glb(out); return out


def build_05_orc_tent():
    bpy.ops.wm.read_factory_settings(use_empty=True)
    ms = make_palette_and_accents()
    m, mg = ms["pal"], ms["glow"]
    parts = [
        add_box("Ground", (5.2, 4.4, 0.26), (0, 0, 0.13), swatch="dirt_warm", mat=m, bevel=0.06),
        # Tall peaked fur-and-hide orc long-tent
        add_cyl("Tent", 1.98, 0.22, 3.15, 6, (0.45, 0.35, 1.78), rot=(0, 0, math.radians(30)), swatch="leather_brown", mat=m),
        add_cyl("BandRed", 1.62, 1.32, 0.42, 6, (0.45, 0.35, 1.25), rot=(0, 0, math.radians(30)), mat=ms["verm"], swatch=None),
        add_cyl("BandCream", 1.34, 1.18, 0.18, 6, (0.45, 0.35, 1.54), rot=(0, 0, math.radians(30)), swatch="towel_cream", mat=m),
        # Glowing warm firelit entrance + fur side drapes + woven red rug
        add_box("DoorGlow", (1.02, 0.48, 1.38), (0.45, -1.04, 0.94), swatch="lantern_glow", mat=mg, bevel=0.04),
        add_box("FurL", (0.50, 0.20, 1.44), (-0.08, -1.24, 1.00), rot=(0, 0.22, 0.16), swatch="tiger_cream", mat=m, bevel=0.04),
        add_box("FurR", (0.50, 0.20, 1.44), (0.98, -1.24, 1.00), rot=(0, -0.22, -0.16), swatch="tiger_cream", mat=m, bevel=0.04),
        add_box("Rug", (1.05, 1.15, 0.06), (0.45, -1.68, 0.28), mat=ms["verm"], swatch=None, bevel=0.01),
    ]
    for side in (-1, 1):
        parts.append(add_cyl(f"Pole_{side}", 0.09, 0.06, 3.85, 6, (0.45 + side * 0.48, 0.35, 2.02),
                             rot=(0, math.radians(-side * 24), 0), swatch="hinoki_dark", mat=m))
        parts.append(add_cyl(f"Horn_{side}", 0.12, 0.025, 0.85, 6, (0.45 + side * 0.38, -0.78, 1.88),
                             rot=(math.radians(-42), math.radians(side * 42), 0), swatch="towel_cream", mat=m))
    # Carved wooden tribal totem pole on left!
    tx, ty = -1.78, -0.35
    parts.extend([
        add_cyl("TotemBase", 0.56, 0.48, 0.30, 8, (tx, ty, 0.38), swatch="stone_dark", mat=m),
        add_cyl("TotemPole", 0.28, 0.24, 2.75, 8, (tx, ty, 1.82), swatch="wood_bark", mat=m),
        add_box("TotMask", (0.52, 0.20, 0.46), (tx, ty - 0.24, 2.25), swatch="scarf_burgundy", mat=m, bevel=0.03),
        add_box("TotWing", (1.28, 0.12, 0.26), (tx, ty, 2.68), swatch="hinoki_light", mat=m, bevel=0.02),
        add_sph("TotEyeL", 0.06, (tx - 0.12, ty - 0.35, 2.30), swatch="mana_cyan", mat=mg),
        add_sph("TotEyeR", 0.06, (tx + 0.12, ty - 0.35, 2.30), swatch="mana_cyan", mat=mg),
    ])
    # Stone-ring campfire + timber bench log in front
    fx, fy = -0.32, -1.52
    for i in range(6):
        a = i * math.pi * 2 / 6
        parts.append(add_sph(f"FStone_{i}", 0.16, (fx + math.cos(a) * 0.36, fy + math.sin(a) * 0.36, 0.30), swatch="stone_mid", mat=m))
    parts.append(add_cyl("Flame", 0.24, 0.05, 0.56, 6, (fx, fy, 0.56), mat=ms["molten"], swatch=None))

    join_and_ground(parts, "Bld05OrcTent")
    out = OUT_DIR / "bld_05_orc_tent.glb"; export_glb(out); return out


def build_06_smithy_workshop():
    bpy.ops.wm.read_factory_settings(use_empty=True)
    ms = make_palette_and_accents()
    m, mg, mm = ms["pal"], ms["glow"], ms["metal"]
    parts = [
        add_box("Base", (4.8, 4.0, 0.34), (0, 0, 0.17), swatch="stone_dark", mat=m, bevel=0.05),
        add_box("WallBack", (4.0, 0.42, 2.25), (-0.1, 1.32, 1.44), swatch="stone_mid", mat=m, bevel=0.04),
        add_box("WallLeft", (0.42, 3.0, 2.25), (-1.92, 0.0, 1.44), swatch="cloth_cream", mat=m, bevel=0.04),
        add_box("WallRight", (0.42, 3.0, 2.25), (1.72, 0.0, 1.44), swatch="stone_mid", mat=m, bevel=0.04),
        add_box("ArchL", (0.72, 0.46, 2.15), (-1.56, -1.28, 1.40), swatch="stone_light", mat=m, bevel=0.03),
        add_box("ArchR", (0.72, 0.46, 2.15), (1.36, -1.28, 1.40), swatch="stone_light", mat=m, bevel=0.03),
        add_box("ArchTop", (3.64, 0.48, 0.42), (-0.1, -1.28, 2.42), swatch="stone_light", mat=m, bevel=0.04),
        # Tall right stone chimney
        add_box("Chim", (0.78, 0.78, 2.35), (1.28, 0.75, 4.05), swatch="stone_mid", mat=m, bevel=0.05),
        add_box("ChimCap", (0.96, 0.96, 0.22), (1.28, 0.75, 5.26), swatch="stone_dark", mat=m, bevel=0.03),
        # Blazing open arched forge hearth inside!
        add_box("Hearth", (1.68, 1.15, 1.25), (-0.25, 0.62, 0.94), swatch="stone_dark", mat=m, bevel=0.04),
        add_box("FireBed", (1.08, 0.56, 0.58), (-0.25, 0.08, 1.05), mat=ms["molten"], swatch=None, bevel=0.04),
        add_box("FireCore", (0.76, 0.42, 0.36), (-0.25, 0.02, 1.02), swatch="lantern_glow", mat=mg, bevel=0.03),
        # Chunky anvil on oak stump out front + quench barrel + sword rack
        add_cyl("Stump", 0.36, 0.32, 0.62, 8, (0.35, -1.05, 0.62), swatch="wood_bark", mat=m),
        add_box("AnvilBase", (0.48, 0.36, 0.16), (0.35, -1.05, 1.00), swatch="shadow_charcoal", mat=mm, bevel=0.02),
        add_box("AnvilTop", (0.82, 0.32, 0.22), (0.35, -1.05, 1.26), swatch="iron_metal", mat=mm, bevel=0.03),
        add_cyl("AnvilHorn", 0.12, 0.02, 0.30, 6, (0.86, -1.05, 1.26), rot=(0, math.radians(90), 0), swatch="iron_metal", mat=mm),
        add_cyl("Tub", 0.34, 0.38, 0.68, 10, (-1.12, -1.25, 0.66), swatch="hinoki_mid", mat=m),
        add_cyl("TubW", 0.30, 0.30, 0.06, 10, (-1.12, -1.25, 0.99), mat=ms["water"], swatch=None),
        add_box("Bench", (1.18, 0.46, 0.66), (1.35, -1.48, 0.65), swatch="hinoki_dark", mat=m, bevel=0.025),
    ]
    parts.extend(add_pitched_roof("Roof", 4.78, 3.85, 1.62, (-0.1, 0.0, 2.56), ms["terra"], m, m, axis='X'))
    # Mossy vine edge
    for vx in (-1.9, -0.8, 0.6):
        parts.append(add_sph(f"Moss_{vx}", 0.26, (vx, -1.78, 2.54), (1.2, 0.6, 0.7), swatch="moss_green", mat=m))

    join_and_ground(parts, "Bld06SmithyWorkshop")
    out = OUT_DIR / "bld_06_smithy_workshop.glb"; export_glb(out); return out


def build_07_farm_cottage():
    bpy.ops.wm.read_factory_settings(use_empty=True)
    ms = make_palette_and_accents()
    m, mg = ms["pal"], ms["glow"]
    parts = [
        add_box("GrassPad", (5.4, 4.8, 0.24), (0, 0, 0.12), swatch="grass_warm", mat=m, bevel=0.06),
        add_box("Found", (3.7, 3.0, 0.42), (-0.15, 0.45, 0.40), swatch="stone_mid", mat=m, bevel=0.04),
        add_box("MainWalls", (3.4, 2.7, 2.02), (-0.15, 0.45, 1.56), swatch="cloth_cream", mat=m, bevel=0.04),
        add_box("LBay", (1.68, 1.25, 2.02), (0.68, -0.85, 1.56), swatch="cloth_cream", mat=m, bevel=0.04),
        add_box("Chim", (0.62, 0.62, 2.15), (-1.45, 0.68, 3.65), swatch="stone_mid", mat=m, bevel=0.04),
    ]
    parts.extend(add_pitched_roof("MainRoof", 4.15, 3.45, 1.62, (-0.15, 0.45, 2.54), ms["terra"], m, m, axis='X'))
    parts.extend(add_pitched_roof("CrossRoof", 2.12, 1.72, 1.28, (0.68, -0.85, 2.54), ms["terra"], m, m, axis='Y'))
    parts.extend(add_arch_door("FarmDoor", (-0.82, -0.92, 1.18), 0.78, 1.28, m))
    parts.extend(add_window_box("FWin", (0.68, -1.48, 1.56), 0, 0.72, 0.66, m, mg, flowers=True))
    # Climbing vines
    for vx, vz in ((-1.55, 1.8), (-1.32, 2.15), (0.18, 2.05)):
        parts.append(add_sph(f"Ivy_{vx}", 0.24, (vx, -0.92, vz), swatch="moss_green", mat=m))
    # Golden wheat field patch + stone footpath + lush shade tree behind cottage!
    for wy in (-1.92, -1.42):
        for wx in (-2.05, -1.45, 1.75, 2.15):
            parts.append(add_cyl(f"Wh_{wx}_{wy}", 0.14, 0.05, 0.56, 5, (wx, wy, 0.52), swatch="yuzu_gold", mat=m))
            parts.append(add_sph(f"WhE_{wx}_{wy}", 0.10, (wx, wy, 0.80), (0.65, 0.65, 1.7), swatch="pure_gold", mat=m))
    for i, py in enumerate((-1.42, -1.85, -2.18)):
        parts.append(add_box(f"Path_{i}", (0.72, 0.36, 0.08), (-0.82 + i * 0.08, py, 0.26), swatch="stone_light", mat=m, bevel=0.02))
    parts.append(add_cyl("TreeTr", 0.24, 0.14, 2.15, 7, (1.85, 1.55, 1.25), swatch="wood_bark", mat=m))
    parts.append(add_sph("TreeC1", 1.15, (1.85, 1.55, 2.75), (1.1, 1.0, 0.82), swatch="pine_hi", mat=m, seg=10, ring=7))
    parts.append(add_sph("TreeC2", 0.82, (1.35, 1.45, 3.15), swatch="moss_green", mat=m))

    join_and_ground(parts, "Bld07FarmCottage")
    out = OUT_DIR / "bld_07_farm_cottage.glb"; export_glb(out); return out


def build_08_mine_entrance():
    bpy.ops.wm.read_factory_settings(use_empty=True)
    ms = make_palette_and_accents()
    m, mg, mm = ms["pal"], ms["glow"], ms["metal"]
    parts = [
        add_box("Base", (5.0, 4.6, 0.28), (0, 0, 0.14), swatch="dirt_warm", mat=m, bevel=0.06),
        add_sph("HillMain", 2.05, (0, 0.85, 1.38), (1.32, 0.92, 1.08), swatch="stone_mid", mat=m, seg=9, ring=7),
        add_sph("HillTop", 1.25, (-0.35, 0.92, 2.65), (1.2, 0.85, 0.65), swatch="moss_green", mat=m, seg=8, ring=6),
        add_sph("HillR", 1.35, (1.35, 0.75, 0.98), (1.05, 0.82, 0.88), swatch="stone_dark", mat=m, seg=8, ring=6),
        # Dark arched mine tunnel + heavy A-frame timber portal + pitched mossy roof
        add_box("TunnelVoid", (1.68, 0.92, 1.85), (0, -0.35, 1.12), swatch="shadow_charcoal", mat=m),
        add_box("PostL", (0.30, 0.36, 2.15), (-0.98, -0.58, 1.28), swatch="hinoki_dark", mat=m, bevel=0.02),
        add_box("PostR", (0.30, 0.36, 2.15), (0.98, -0.58, 1.28), swatch="hinoki_dark", mat=m, bevel=0.02),
        add_box("Beam", (2.42, 0.42, 0.30), (0, -0.58, 2.32), swatch="hinoki_mid", mat=m, bevel=0.03),
    ]
    parts.extend(add_pitched_roof("PortalRoof", 2.75, 1.45, 0.96, (0, -0.52, 2.38), ms["terra"], m, m, axis='Y', gable_swatch="hinoki_dark"))
    for side in (-1, 1):
        parts.append(add_sph(f"MineLan_{side}", 0.16, (side * 0.98, -0.86, 1.82), swatch="lantern_glow", mat=mg))
    # Iron rails + minecart brimming with glowing pink-amethyst crystals!
    parts.extend([
        add_box("RailL", (0.09, 2.35, 0.08), (-0.36, -0.95, 0.32), swatch="iron_metal", mat=mm),
        add_box("RailR", (0.09, 2.35, 0.08), (0.36, -0.95, 0.32), swatch="iron_metal", mat=mm),
        add_box("CartBody", (0.96, 1.15, 0.62), (0, -1.28, 0.72), swatch="hinoki_dark", mat=m, bevel=0.04),
        add_box("CartRim", (1.02, 1.22, 0.10), (0, -1.28, 1.00), swatch="iron_metal", mat=mm, bevel=0.02),
    ])
    for cx, cy, ch, rx, ry in ((-0.22, -1.20, 0.62, 0.2, -0.2), (0.18, -1.32, 0.72, -0.18, 0.22), (0.0, -1.16, 0.56, 0.1, 0.05)):
        parts.append(add_cyl(f"CartCry_{cx}", 0.24, 0.04, ch, 5, (cx, cy, 1.22), rot=(rx, ry, 0), mat=ms["pink_cry"], swatch=None))
    # Dramatic glowing pink crystal clusters flanking both rocky sides!
    for cx, cy, cz, h, rot in ((-1.72, -0.82, 0.85, 1.25, (0.2, -0.35, 0)), (-1.45, -1.05, 0.65, 0.85, (-0.1, -0.25, 0)),
                               (1.75, -0.78, 0.88, 1.32, (0.18, 0.38, 0)), (1.42, -1.12, 0.62, 0.82, (-0.15, 0.22, 0))):
        parts.append(add_cyl(f"Cry_{cx}_{cy}", 0.26, 0.04, h, 5, (cx, cy, cz), rot=rot, mat=ms["pink_cry"], swatch=None))

    join_and_ground(parts, "Bld08MineEntrance")
    out = OUT_DIR / "bld_08_mine_entrance.glb"; export_glb(out); return out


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
        ru.setup_25d_camera(scene, meshes, azimuth_deg=30.0, elevation_deg=24.0, padding=1.20, ortho=True)
        fp = TMP_DIR / f"art1_{i}.png"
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
    draw.text((26, 22), "Wave 4 Set 1 — Art-Matched KayKit Buildings #1–#8 (GLB + art_buildings_set1.blend)", fill=(252, 238, 208), font=f_t)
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
        (build_01_guild_hall(), "#1 Guild Hall (Cobalt Roof)"),
        (build_02_tavern(), "#2 Tavern (Balcony & Sign)"),
        (build_03_hotspring_ryokan(), "#3 Hot Spring Ryokan"),
        (build_04_shrine_torii(), "#4 Shrine & Sakura Torii"),
        (build_05_orc_tent(), "#5 Orc Tent & Totem"),
        (build_06_smithy_workshop(), "#6 Smithy Workshop"),
        (build_07_farm_cottage(), "#7 Farm Cottage & Wheat"),
        (build_08_mine_entrance(), "#8 Crystal Mine Entrance"),
    ]
    render_grid_and_save_blend(items)
