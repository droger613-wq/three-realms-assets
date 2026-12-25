"""Build Wave 2 Pack A — 6 KayKit-style stylized low-poly Village Buildings & Houses:
1. models/buildings/cottage_house.glb       (Timber & plaster village cottage with chimney & flowers)
2. models/buildings/smithy_workshop.glb     (Half-open blacksmith forge with anvil, fire & quench barrel)
3. models/buildings/general_shop_house.glb  (2-tier shopfront house with striped awning & hanging coin sign)
4. models/buildings/old_shrine_torii.glb    (God-route weathered vermilion Torii gate & mossy shrine)
5. models/buildings/watermill_house.glb     (Mill cottage + spinning wooden waterwheel animation!)
6. models/buildings/market_stall.glb        (Striped canopy market booth with crates & pennant trim)
Also saves blend/village_buildings.blend and renders previews/05_buildings_and_houses_25d.png.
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
OUT_DIR = BASE_DIR / "models" / "buildings"
OUT_BLEND = BASE_DIR / "blend" / "village_buildings.blend"
OUT_PREV = BASE_DIR / "previews" / "05_buildings_and_houses_25d.png"
TMP_DIR = BASE_DIR / "previews" / "_tmp_buildings"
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


def add_pitched_roof(name, width, depth, height, loc, swatch_roof, swatch_trim, mat):
    """Chunky overhanging pitched A-frame gable roof with ridge beam along X axis."""
    parts = []
    half_d = depth * 0.54
    slope_len = math.hypot(half_d, height)
    ang = math.atan2(height, half_d)
    for side in (-1, 1):
        slab = add_box(
            f"{name}_Slab_{side}",
            (width, slope_len + 0.16, 0.22),
            (loc[0], loc[1] + side * (half_d * 0.50), loc[2] + height * 0.50),
            rot=(-side * ang, 0, 0),
            swatch=swatch_roof, mat=mat, bevel=0.025,
        )
        parts.append(slab)
    parts.append(add_box(f"{name}_Ridge", (width + 0.16, 0.28, 0.26), (loc[0], loc[1], loc[2] + height + 0.06),
                         swatch=swatch_trim, mat=mat, bevel=0.03))
    # Clean closed triangular prism gable infill (flush inside eaves)
    bm = bmesh.new()
    gx0 = loc[0] - width * 0.42
    gx1 = loc[0] + width * 0.42
    y_f = loc[1] - depth * 0.45
    y_b = loc[1] + depth * 0.45
    z_bot = loc[2] - 0.02
    z_top = loc[2] + height - 0.04
    l0 = bm.verts.new((gx0, y_f, z_bot))
    l1 = bm.verts.new((gx0, y_b, z_bot))
    l2 = bm.verts.new((gx0, loc[1], z_top))
    r0 = bm.verts.new((gx1, y_f, z_bot))
    r1 = bm.verts.new((gx1, y_b, z_bot))
    r2 = bm.verts.new((gx1, loc[1], z_top))
    bm.faces.new([l0, l2, l1])
    bm.faces.new([r0, r1, r2])
    bm.faces.new([l0, l1, r1, r0])
    bm.faces.new([l1, l2, r2, r1])
    bm.faces.new([l2, l0, r0, r2])
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces[:])
    me = bpy.data.meshes.new(f"{name}_GableInfill")
    bm.to_mesh(me)
    bm.free()
    go = bpy.data.objects.new(me.name, me)
    bpy.context.scene.collection.objects.link(go)
    ru.assign_uv_swatch(go, "cloth_cream", PUV)
    ru.set_flat_shading(go, True)
    go.data.materials.append(mat)
    parts.append(go)
    return parts


def add_glowing_window(name, loc, rot_z, w, h, wood_mat, glow_mat):
    cx, cy, cz = loc
    parts = [
        add_box(f"{name}_Frame", (w + 0.16, 0.14, h + 0.16), (cx, cy, cz), rot=(0, 0, rot_z), swatch="hinoki_dark", mat=wood_mat, bevel=0.015),
        add_box(f"{name}_Glass", (w, 0.16, h), (cx, cy, cz), rot=(0, 0, rot_z), swatch="lantern_glow", mat=glow_mat, bevel=0.0),
        add_box(f"{name}_BarV", (0.06, 0.19, h), (cx, cy, cz), rot=(0, 0, rot_z), swatch="hinoki_dark", mat=wood_mat, bevel=0.0),
        add_box(f"{name}_BarH", (w, 0.19, 0.06), (cx, cy, cz), rot=(0, 0, rot_z), swatch="hinoki_dark", mat=wood_mat, bevel=0.0),
    ]
    return parts


def join_and_ground(objs, name):
    bpy.ops.object.select_all(action='DESELECT')
    for o in objs:
        o.select_set(True)
    bpy.context.view_layer.objects.active = objs[0]
    bpy.ops.object.join()
    obj = bpy.context.active_object
    obj.name = name
    bpy.context.view_layer.update()
    pts = [obj.matrix_world @ v.co for v in obj.data.vertices]
    min_z = min(p.z for p in pts)
    for v in obj.data.vertices:
        v.co.z -= min_z
    obj.data.update()
    obj.location = (0, 0, 0)
    return obj


def make_mats():
    return (
        ru.make_palette_material("bld_matte_mat", PALETTE_PNG, roughness=0.80, specular=0.18),
        ru.make_palette_material("bld_glow_mat", PALETTE_PNG, roughness=0.30, emission_strength=3.2),
        ru.make_palette_material("bld_metal_mat", PALETTE_PNG, roughness=0.35, metallic=0.68),
    )


def export_glb(path):
    bpy.ops.file.pack_all()
    bpy.ops.export_scene.gltf(filepath=str(path), export_format='GLB', export_yup=True, export_animations=True, export_materials='EXPORT')
    print(f"Exported -> {path}")


def build_cottage_house():
    bpy.ops.wm.read_factory_settings(use_empty=True)
    m, mg, _ = make_mats()
    parts = [
        add_box("Found", (3.6, 3.0, 0.45), (0, 0, 0.225), swatch="stone_mid", mat=m, bevel=0.04),
        add_box("Walls", (3.3, 2.7, 1.95), (0, 0, 1.425), swatch="cloth_cream", mat=m, bevel=0.04),
    ]
    # Timber corner & mid beams
    for sx in (-1.62, 1.62):
        for sy in (-1.32, 1.32):
            parts.append(add_box(f"Post_{sx}_{sy}", (0.24, 0.24, 2.02), (sx, sy, 1.44), swatch="hinoki_dark", mat=m, bevel=0.02))
    parts.append(add_box("BeltBeamF", (3.42, 0.14, 0.18), (0, -1.35, 1.35), swatch="hinoki_dark", mat=m, bevel=0.015))
    parts.append(add_box("BeltBeamB", (3.42, 0.14, 0.18), (0, 1.35, 1.35), swatch="hinoki_dark", mat=m, bevel=0.015))
    # Roof
    parts.extend(add_pitched_roof("Roof", 4.15, 3.55, 1.55, (0, 0, 2.34), "scarf_burgundy", "hinoki_dark", m))
    # Stone chimney
    parts.append(add_box("Chimney", (0.62, 0.62, 1.85), (1.05, 0.55, 3.25), swatch="stone_mid", mat=m, bevel=0.04))
    parts.append(add_box("ChimCap", (0.78, 0.78, 0.20), (1.05, 0.55, 4.22), swatch="stone_light", mat=m, bevel=0.03))
    # Front wooden door + porch steps
    parts.append(add_box("DoorFrame", (0.98, 0.20, 1.48), (-0.65, -1.34, 1.18), swatch="hinoki_dark", mat=m, bevel=0.02))
    parts.append(add_box("Door", (0.78, 0.22, 1.34), (-0.65, -1.36, 1.12), swatch="hinoki_mid", mat=m, bevel=0.02))
    parts.append(add_box("Step", (1.28, 0.62, 0.24), (-0.65, -1.68, 0.12), swatch="stone_light", mat=m, bevel=0.03))
    # Glowing windows + flower box
    parts.extend(add_glowing_window("WinF", (0.72, -1.35, 1.46), 0.0, 0.72, 0.68, m, mg))
    parts.extend(add_glowing_window("WinSide", (1.65, 0.0, 1.46), math.radians(90), 0.68, 0.62, m, mg))
    parts.append(add_box("FlowerBox", (0.90, 0.26, 0.20), (0.72, -1.48, 1.00), swatch="hinoki_mid", mat=m, bevel=0.02))
    for i, fx in enumerate((0.46, 0.72, 0.96)):
        parts.append(add_box(f"Plant_{i}", (0.20, 0.18, 0.18), (fx, -1.48, 1.16), swatch="blossom_pink" if i == 1 else "moss_green", mat=m, bevel=0.04))

    join_and_ground(parts, "CottageHouse")
    out = OUT_DIR / "cottage_house.glb"
    export_glb(out)
    return out


def build_smithy_workshop():
    bpy.ops.wm.read_factory_settings(use_empty=True)
    m, mg, mm = make_mats()
    parts = [
        add_box("Floor", (4.2, 3.2, 0.34), (0, 0, 0.17), swatch="stone_dark", mat=m, bevel=0.04),
        # Back & left masonry walls (front-right open workshop!)
        add_box("WallBack", (3.9, 0.36, 2.05), (0, 1.32, 1.34), swatch="stone_mid", mat=m, bevel=0.04),
        add_box("WallLeft", (0.36, 2.9, 2.05), (-1.78, 0.0, 1.34), swatch="stone_mid", mat=m, bevel=0.04),
        # Sturdy timber posts for open workshop bay
        add_box("PostFR", (0.26, 0.26, 2.15), (1.76, -1.26, 1.38), swatch="hinoki_dark", mat=m, bevel=0.02),
        add_box("PostFL", (0.26, 0.26, 2.15), (-1.76, -1.26, 1.38), swatch="hinoki_dark", mat=m, bevel=0.02),
        add_box("PostMid", (0.24, 0.24, 2.15), (0.0, -1.26, 1.38), swatch="hinoki_dark", mat=m, bevel=0.02),
    ]
    parts.extend(add_pitched_roof("Roof", 4.65, 3.75, 1.35, (0, 0, 2.38), "slate_blue", "hinoki_dark", m))
    # Big stone forge hearth + roaring amber glowing coal bed + thick chimney
    parts.append(add_box("Hearth", (1.45, 1.05, 1.25), (-0.98, 0.72, 0.94), swatch="stone_dark", mat=m, bevel=0.04))
    parts.append(add_box("ForgeHood", (1.28, 0.90, 2.65), (-0.98, 0.85, 2.65), swatch="stone_mid", mat=m, bevel=0.05))
    parts.append(add_box("ForgeFire", (0.86, 0.42, 0.46), (-0.98, 0.28, 0.96), swatch="lantern_glow", mat=mg, bevel=0.03))
    parts.append(add_box("ForgeEmber", (0.72, 0.34, 0.20), (-0.98, 0.20, 0.84), swatch="yuzu_gold", mat=mg, bevel=0.02))
    # Chunky anvil on wood stump in front bay
    parts.append(add_cyl("Stump", 0.34, 0.30, 0.62, 8, (0.92, -0.35, 0.65), swatch="wood_bark", mat=m))
    parts.append(add_box("AnvilBase", (0.48, 0.36, 0.16), (0.92, -0.35, 1.02), swatch="shadow_charcoal", mat=mm, bevel=0.02))
    parts.append(add_box("AnvilWaist", (0.30, 0.24, 0.22), (0.92, -0.35, 1.18), swatch="iron_metal", mat=mm, bevel=0.02))
    parts.append(add_box("AnvilTop", (0.78, 0.32, 0.20), (0.92, -0.35, 1.36), swatch="iron_metal", mat=mm, bevel=0.03))
    parts.append(add_cyl("AnvilHorn", 0.12, 0.02, 0.30, 6, (1.42, -0.35, 1.36), rot=(0, math.radians(90), 0), swatch="iron_metal", mat=mm))
    # Water quench barrel
    parts.append(add_cyl("Barrel", 0.34, 0.38, 0.72, 10, (-0.95, -0.58, 0.70), swatch="hinoki_mid", mat=m))
    parts.append(add_cyl("BarrelWater", 0.30, 0.30, 0.06, 10, (-0.95, -0.58, 1.05), swatch="water_hotspring", mat=m))
    # Hanging hammer sign
    parts.append(add_box("SignArm", (0.10, 0.72, 0.10), (1.76, -1.62, 2.02), swatch="hinoki_dark", mat=m, bevel=0.01))
    parts.append(add_box("SignBoard", (0.58, 0.10, 0.44), (1.76, -1.86, 1.72), swatch="hinoki_light", mat=m, bevel=0.02))
    parts.append(add_box("SignHammer", (0.34, 0.14, 0.14), (1.76, -1.86, 1.78), swatch="iron_metal", mat=mm, bevel=0.01))

    join_and_ground(parts, "SmithyWorkshop")
    out = OUT_DIR / "smithy_workshop.glb"
    export_glb(out)
    return out


def build_general_shop_house():
    bpy.ops.wm.read_factory_settings(use_empty=True)
    m, mg, _ = make_mats()
    parts = [
        add_box("Base", (4.1, 3.3, 0.42), (0, 0, 0.21), swatch="stone_mid", mat=m, bevel=0.04),
        add_box("Floor1", (3.8, 3.0, 2.05), (0, 0, 1.42), swatch="cloth_cream", mat=m, bevel=0.04),
        # Slightly cantilevered cozy 2nd story
        add_box("TrimMid", (4.18, 3.38, 0.20), (0, 0, 2.48), swatch="hinoki_dark", mat=m, bevel=0.02),
        add_box("Floor2", (3.95, 3.15, 1.55), (0, 0, 3.32), swatch="hinoki_light", mat=m, bevel=0.04),
    ]
    parts.extend(add_pitched_roof("Roof", 4.65, 3.85, 1.50, (0, 0, 4.02), "cloth_green", "hinoki_dark", m))
    # Shopfront striped awning across front (-Y)
    for i in range(6):
        ax = -1.45 + i * 0.58
        parts.append(add_box(f"Awning_{i}", (0.56, 1.12, 0.12), (ax, -1.92, 2.15), rot=(math.radians(24), 0, 0),
                             swatch="scarf_burgundy" if i % 2 == 0 else "towel_cream", mat=m, bevel=0.02))
    # Outdoor wooden display counter + crates
    parts.append(add_box("Counter", (2.6, 0.62, 0.78), (0.25, -1.85, 0.65), swatch="hinoki_mid", mat=m, bevel=0.025))
    parts.append(add_box("Goods1", (0.48, 0.40, 0.28), (-0.45, -1.85, 1.18), swatch="yuzu_gold", mat=m, bevel=0.04))
    parts.append(add_box("Goods2", (0.48, 0.40, 0.30), (0.32, -1.85, 1.19), swatch="blossom_pink", mat=m, bevel=0.04))
    parts.append(add_box("Goods3", (0.44, 0.40, 0.26), (1.02, -1.85, 1.17), swatch="sprout_green", mat=m, bevel=0.04))
    # Door & warm shop windows
    parts.append(add_box("Door", (0.82, 0.20, 1.48), (-1.28, -1.50, 1.15), swatch="hinoki_dark", mat=m, bevel=0.02))
    parts.extend(add_glowing_window("Win1", (0.42, -1.50, 1.54), 0.0, 1.65, 0.74, m, mg))
    parts.extend(add_glowing_window("Win2L", (-0.95, -1.58, 3.32), 0.0, 0.72, 0.68, m, mg))
    parts.extend(add_glowing_window("Win2R", (0.95, -1.58, 3.32), 0.0, 0.72, 0.68, m, mg))
    # Hanging gold coin emblem sign
    parts.append(add_cyl("CoinSign", 0.30, 0.30, 0.12, 12, (-1.92, -1.82, 2.25), rot=(math.radians(90), 0, 0), swatch="pure_gold", mat=m))
    parts.append(add_box("CoinArm", (0.58, 0.10, 0.10), (-1.95, -1.82, 2.58), swatch="hinoki_dark", mat=m, bevel=0.01))

    join_and_ground(parts, "GeneralShopHouse")
    out = OUT_DIR / "general_shop_house.glb"
    export_glb(out)
    return out


def build_old_shrine_torii():
    bpy.ops.wm.read_factory_settings(use_empty=True)
    m, mg, _ = make_mats()
    parts = [
        # Stepped mossy stone plinth
        add_box("StepBase", (3.8, 4.4, 0.34), (0, 0.2, 0.17), swatch="stone_mid", mat=m, bevel=0.04),
        add_box("StepTop", (2.8, 2.4, 0.32), (0, 1.0, 0.48), swatch="stone_light", mat=m, bevel=0.04),
        # Moss patches on shrine steps
        add_box("MossL", (0.72, 0.64, 0.14), (-1.42, -1.35, 0.36), swatch="moss_green", mat=m, bevel=0.04),
        add_box("MossR", (0.64, 0.56, 0.12), (1.38, -0.85, 0.35), swatch="moss_green", mat=m, bevel=0.04),
        # Vermilion-burgundy Torii Gate at front (-Y)
        add_cyl("ToriiPostL", 0.18, 0.15, 2.65, 10, (-1.18, -1.35, 1.62), swatch="scarf_burgundy", mat=m),
        add_cyl("ToriiPostR", 0.18, 0.15, 2.65, 10, (1.18, -1.35, 1.62), swatch="scarf_burgundy", mat=m),
        add_cyl("ToriiFootL", 0.23, 0.21, 0.42, 10, (-1.18, -1.35, 0.50), swatch="shadow_charcoal", mat=m),
        add_cyl("ToriiFootR", 0.23, 0.21, 0.42, 10, (1.18, -1.35, 0.50), swatch="shadow_charcoal", mat=m),
        add_box("Nuki", (3.15, 0.18, 0.20), (0, -1.35, 2.38), swatch="scarf_burgundy", mat=m, bevel=0.02),
        add_box("Kasagi", (3.85, 0.44, 0.26), (0, -1.35, 2.96), swatch="scarf_burgundy", mat=m, bevel=0.03),
        add_box("KasagiCap", (4.05, 0.54, 0.14), (0, -1.35, 3.16), swatch="shadow_charcoal", mat=m, bevel=0.025),
        add_box("ToriiPlaque", (0.36, 0.16, 0.50), (0, -1.35, 2.66), swatch="pure_gold", mat=m, bevel=0.02),
        # Compact weathered shrine hall behind Torii (+Y)
        add_box("ShrineBody", (2.15, 1.75, 1.65), (0, 1.0, 1.44), swatch="hinoki_dark", mat=m, bevel=0.03),
        add_box("ShrineDoor", (0.86, 0.16, 1.15), (0, 0.12, 1.22), swatch="hinoki_mid", mat=m, bevel=0.02),
        add_box("ShrineGlow", (0.48, 0.18, 0.36), (0, 0.10, 1.48), swatch="lantern_glow", mat=mg, bevel=0.01),
    ]
    parts.extend(add_pitched_roof("ShrineRoof", 2.95, 2.65, 1.25, (0, 1.0, 2.18), "moss_dk", "hinoki_dark", m))
    # Thick rope shimenawa across shrine front
    for i in range(5):
        t = (i - 2) / 2.0
        parts.append(add_box(f"Rope_{i}", (0.36, 0.18, 0.18 - 0.03 * abs(t)), (t * 0.62, 0.02, 2.04 - 0.06 * (1 - t * t)), swatch="rope_tan", mat=m, bevel=0.05))
    # Offering box
    parts.append(add_box("OfferingBox", (0.95, 0.48, 0.48), (0, -0.25, 0.88), swatch="hinoki_mid", mat=m, bevel=0.02))

    join_and_ground(parts, "OldShrineTorii")
    out = OUT_DIR / "old_shrine_torii.glb"
    export_glb(out)
    return out


def build_watermill_house():
    bpy.ops.wm.read_factory_settings(use_empty=True)
    m, mg, _ = make_mats()
    parts = [
        add_box("Base", (3.2, 3.0, 0.46), (-0.45, 0, 0.23), swatch="stone_mid", mat=m, bevel=0.04),
        add_box("Walls", (3.0, 2.7, 2.15), (-0.45, 0, 1.50), swatch="cloth_cream", mat=m, bevel=0.04),
        add_box("StoneTrim", (3.08, 2.78, 0.72), (-0.45, 0, 0.78), swatch="stone_light", mat=m, bevel=0.03),
        add_box("Door", (0.80, 0.20, 1.38), (-0.95, -1.35, 1.15), swatch="hinoki_mid", mat=m, bevel=0.02),
    ]
    parts.extend(add_pitched_roof("Roof", 3.75, 3.55, 1.55, (-0.45, 0, 2.52), "slate_blue", "hinoki_dark", m))
    parts.extend(add_glowing_window("WinF", (0.28, -1.35, 1.68), 0.0, 0.68, 0.64, m, mg))
    # Wooden trough / chute pouring water onto side wheel
    parts.append(add_box("Chute", (1.25, 0.44, 0.22), (1.35, 0.0, 2.55), rot=(0, math.radians(10), 0), swatch="hinoki_dark", mat=m, bevel=0.02))
    parts.append(add_box("ChuteWater", (1.15, 0.28, 0.14), (1.35, 0.0, 2.62), rot=(0, math.radians(10), 0), swatch="water_hotspring", mat=m, bevel=0.02))
    # Flour sacks stacked beside front door
    for i, (sx, sy, sz) in enumerate(((-1.62, -1.68, 0.42), (-1.22, -1.82, 0.36))):
        bpy.ops.mesh.primitive_uv_sphere_add(segments=8, ring_count=6, radius=sz * 0.65, location=(sx, sy, sz * 0.62))
        sk = bpy.context.active_object
        sk.scale = (0.95, 0.85, 1.25)
        bpy.ops.object.transform_apply(location=False, rotation=False, scale=True)
        ru.assign_uv_swatch(sk, "towel_cream", PUV)
        ru.set_flat_shading(sk, True)
        sk.data.materials.append(m)
        parts.append(sk)
    house = join_and_ground(parts, "WatermillHouse_Body")

    # Separate rotating wooden Waterwheel with smooth 48-frame looping spin!
    wparts = [
        add_cyl("Axle", 0.16, 0.16, 0.95, 8, (0, 0, 0), rot=(0, math.radians(90), 0), swatch="hinoki_dark", mat=m),
    ]
    for side in (-0.24, 0.24):
        bpy.ops.mesh.primitive_torus_add(major_radius=1.08, minor_radius=0.085, major_segments=16, minor_segments=6,
                                        location=(side, 0, 0), rotation=(0, math.radians(90), 0))
        rim = bpy.context.active_object
        ru.assign_uv_swatch(rim, "hinoki_mid", PUV)
        ru.set_flat_shading(rim, True)
        rim.data.materials.append(m)
        wparts.append(rim)
    for k in range(8):
        ang = (2 * math.pi * k) / 8.0
        wy, wz = math.cos(ang) * 1.12, math.sin(ang) * 1.12
        wparts.append(add_box(f"Paddle_{k}", (0.58, 0.26, 0.08), (0, wy, wz), rot=(ang + math.pi * 0.5, 0, 0), swatch="hinoki_light", mat=m, bevel=0.015))
        wparts.append(add_box(f"Spoke_{k}", (0.10, 2.08, 0.10), (0, 0, 0), rot=(ang, 0, 0), swatch="hinoki_dark", mat=m, bevel=0.01))
    bpy.ops.object.select_all(action='DESELECT')
    for wp in wparts:
        wp.select_set(True)
    bpy.context.view_layer.objects.active = wparts[0]
    bpy.ops.object.join()
    wheel = bpy.context.active_object
    wheel.name = "WatermillWheel"
    bpy.ops.object.transform_apply(location=False, rotation=True, scale=True)
    wheel.location = (1.42, 0.0, 1.32)

    # Animate continuous looping spin
    scene = bpy.context.scene
    scene.render.fps = 24
    scene.frame_start = 0
    scene.frame_end = 48
    wheel.animation_data_create()
    act = bpy.data.actions.new("Watermill_Spin")
    wheel.animation_data.action = act
    for f, rx in ((0, 0.0), (48, math.pi * 2.0)):
        wheel.rotation_euler = (rx, 0, 0)
        wheel.keyframe_insert(data_path="rotation_euler", frame=f)
    for fc in act.fcurves:
        for kp in fc.keyframe_points:
            kp.interpolation = 'LINEAR'
    scene.frame_set(0)

    out = OUT_DIR / "watermill_house.glb"
    export_glb(out)
    return out


def build_market_stall():
    bpy.ops.wm.read_factory_settings(use_empty=True)
    m, _, _ = make_mats()
    parts = [
        # 4 corner posts
        add_box("PostFL", (0.16, 0.16, 2.10), (-1.28, -0.78, 1.05), swatch="hinoki_dark", mat=m, bevel=0.02),
        add_box("PostFR", (0.16, 0.16, 2.10), (1.28, -0.78, 1.05), swatch="hinoki_dark", mat=m, bevel=0.02),
        add_box("PostBL", (0.16, 0.16, 2.48), (-1.28, 0.78, 1.24), swatch="hinoki_dark", mat=m, bevel=0.02),
        add_box("PostBR", (0.16, 0.16, 2.48), (1.28, 0.78, 1.24), swatch="hinoki_dark", mat=m, bevel=0.02),
        # Lower counter & wooden skirt
        add_box("CounterBase", (2.68, 1.02, 0.88), (0, -0.25, 0.44), swatch="hinoki_mid", mat=m, bevel=0.03),
        add_box("CounterTop", (2.92, 1.22, 0.14), (0, -0.32, 0.94), swatch="hinoki_light", mat=m, bevel=0.025),
        # Display crates with cozy produce color blocks
        add_box("Crate1", (0.68, 0.56, 0.24), (-0.82, -0.32, 1.12), swatch="hinoki_dark", mat=m, bevel=0.02),
        add_box("Crate2", (0.68, 0.56, 0.24), (0.0, -0.32, 1.12), swatch="hinoki_dark", mat=m, bevel=0.02),
        add_box("Crate3", (0.68, 0.56, 0.24), (0.82, -0.32, 1.12), swatch="hinoki_dark", mat=m, bevel=0.02),
        add_box("Prod1", (0.54, 0.44, 0.22), (-0.82, -0.32, 1.28), swatch="tiger_orange_hi", mat=m, bevel=0.06),
        add_box("Prod2", (0.54, 0.44, 0.22), (0.0, -0.32, 1.28), swatch="sprout_green", mat=m, bevel=0.06),
        add_box("Prod3", (0.54, 0.44, 0.22), (0.82, -0.32, 1.28), swatch="yuzu_gold", mat=m, bevel=0.06),
    ]
    # Slanted warm-striped fabric canopy + hanging front valance triangles
    for i in range(6):
        cx = -1.25 + i * 0.50
        sw = "scarf_burgundy" if i % 2 == 0 else "towel_cream"
        parts.append(add_box(f"Canopy_{i}", (0.50, 2.15, 0.12), (cx, 0.0, 2.32), rot=(math.radians(13), 0, 0), swatch=sw, mat=m, bevel=0.02))
        parts.append(add_box(f"Valance_{i}", (0.48, 0.10, 0.26), (cx, -1.04, 1.98), swatch=sw, mat=m, bevel=0.02))

    join_and_ground(parts, "MarketStall")
    out = OUT_DIR / "market_stall.glb"
    export_glb(out)
    return out


def save_and_render(specs):
    # 1) Save combined village_buildings.blend
    bpy.ops.wm.read_factory_settings(use_empty=True)
    scene = bpy.context.scene
    ru.configure_cycles_cpu(scene, width=1440, height=720, samples=36, transparent=False)
    ru.setup_cozy_world_and_lights(scene, bg_color=(0.94, 0.91, 0.86, 1.0), world_strength=0.65)
    ru.add_studio_floor(scene, z=0.0, size=48.0, color=(0.86, 0.82, 0.74, 1.0))
    all_meshes = []
    positions = [(-7.5, 2.2), (-2.2, 2.2), (3.4, 2.2), (-7.5, -3.2), (-1.8, -3.2), (3.6, -3.2)]
    for (p, _), (px, py) in zip(specs, positions):
        before = set(bpy.data.objects)
        bpy.ops.import_scene.gltf(filepath=str(p))
        new_objs = [o for o in bpy.data.objects if o not in before]
        holder = bpy.data.objects.new(f"Place_{p.stem}", None)
        scene.collection.objects.link(holder)
        holder.location = (px, py, 0.0)
        for o in new_objs:
            if o.parent not in new_objs:
                o.parent = holder
            if o.type == 'MESH':
                all_meshes.append(o)
    ru.setup_25d_camera(scene, all_meshes, azimuth_deg=28.0, elevation_deg=30.0, padding=1.12, ortho=True)
    ru.save_packed_blend(OUT_BLEND)

    # 2) Render individual 6-up studio showcase sheet
    tiles = []
    for idx, (path, label) in enumerate(specs):
        bpy.ops.wm.read_factory_settings(use_empty=True)
        scene = bpy.context.scene
        ru.configure_cycles_cpu(scene, width=540, height=440, samples=36, transparent=False)
        ru.setup_cozy_world_and_lights(scene, bg_color=(0.94, 0.91, 0.86, 1.0), world_strength=0.66)
        ru.add_studio_floor(scene, z=0.0, size=22.0, color=(0.86, 0.82, 0.74, 1.0))
        bpy.ops.import_scene.gltf(filepath=str(path))
        meshes = [o for o in bpy.data.objects if o.type == 'MESH' and o.name != 'StudioFloor']
        scene.frame_set(0)
        bpy.context.view_layer.update()
        ru.setup_25d_camera(scene, meshes, azimuth_deg=32.0, elevation_deg=26.0, padding=1.24, ortho=True)
        fp = TMP_DIR / f"bld_{idx}.png"
        scene.render.filepath = str(fp)
        bpy.ops.render.render(write_still=True)
        tiles.append((fp, label))

    W, H = 1680, 1060
    canvas = Image.new("RGB", (W, H), (48, 39, 34))
    draw = ImageDraw.Draw(canvas)
    f_title = ru.load_pil_font(28, bold=True)
    f_lbl = ru.load_pil_font(18, bold=True)
    draw.text((28, 18), "Wave 2 Pack A — 6 KayKit-Style Village Buildings & Houses (GLB + village_buildings.blend)", fill=(252, 238, 208), font=f_title)
    for i, (fp, label) in enumerate(tiles):
        col, row = i % 3, i // 3
        im = Image.open(fp).convert("RGB").resize((528, 430), Image.LANCZOS)
        x0 = 24 + col * 548
        y0 = 70 + row * 488
        draw.rounded_rectangle([x0, y0, x0 + 536, y0 + 474], radius=14, fill=(238, 229, 214), outline=(176, 140, 96), width=3)
        canvas.paste(im, (x0 + 4, y0 + 4))
        draw.rectangle([x0 + 8, y0 + 436, x0 + 528, y0 + 468], fill=(70, 54, 44))
        tw = draw.textlength(label, font=f_lbl)
        draw.text((x0 + 268 - tw / 2, y0 + 442), label, fill=(250, 234, 198), font=f_lbl)
    canvas.save(OUT_PREV)
    print(f"Saved showcase -> {OUT_PREV}")


if __name__ == "__main__":
    specs = [
        (build_cottage_house(), "Cottage House (Village Home)"),
        (build_smithy_workshop(), "Smithy Workshop (Forge + Anvil)"),
        (build_general_shop_house(), "General Shop House (2-Story)"),
        (build_old_shrine_torii(), "Old Shrine & Torii (God Route)"),
        (build_watermill_house(), "Watermill House (Spin Anim)"),
        (build_market_stall(), "Market Stall (Canopy Booth)"),
    ]
    save_and_render(specs)
