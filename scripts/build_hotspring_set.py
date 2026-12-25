"""Build cozy Hot Spring environment set + render full 2.5D Isometric Diorama featuring ALL 3 body types:
1. models/props/hotspring_pool.glb
2. models/props/bath_bucket_towel.glb
3. models/props/wooden_lantern.glb
4. blend/hotspring_diorama.blend (packed, compressed editable Blender scene with all assets & lights)
5. previews/03_hotspring_diorama_25d.png (Slim Female Lika + Standard KayKit Barbarian + Big Broad Baru!)
"""
import json
import math
import os
from pathlib import Path
import random
import sys

import bmesh
import bpy
from PIL import Image, ImageDraw

BASE_DIR = Path(__file__).resolve().parent.parent
KAYKIT_DIR = Path(os.environ.get("KAYKIT_DIR", str(BASE_DIR / "references" / "kaykit_adventures")))
sys.path.insert(0, str(BASE_DIR / "scripts"))
import render_utils as ru

PALETTE_PNG = BASE_DIR / "textures" / "three_realms_palette.png"
PALETTE_UV_JSON = BASE_DIR / "textures" / "three_realms_palette_uv.json"
BARB_GLB = KAYKIT_DIR / "addons/kaykit_character_pack_adventures/Characters/gltf/Barbarian.glb"
BARU_GLB = BASE_DIR / "models" / "characters" / "tiger_beastman_baru.glb"
LIKA_GLB = BASE_DIR / "models" / "characters" / "female_lika_slim.glb"
SLIME_W_GLB = BASE_DIR / "models" / "monsters" / "slime_water.glb"
MANA_GLB = BASE_DIR / "models" / "props" / "mana_crystal_node.glb"
BLACK_GLB = BASE_DIR / "models" / "props" / "black_crystal_node.glb"

OUT_PROPS = BASE_DIR / "models" / "props"
OUT_BLEND = BASE_DIR / "blend" / "hotspring_diorama.blend"
OUT_DIORAMA = BASE_DIR / "previews" / "03_hotspring_diorama_25d.png"
OUT_PROPS.mkdir(parents=True, exist_ok=True)
OUT_BLEND.parent.mkdir(parents=True, exist_ok=True)
OUT_DIORAMA.parent.mkdir(parents=True, exist_ok=True)

with open(PALETTE_UV_JSON, "r", encoding="utf-8") as f:
    PUV = json.load(f)


def join_origin_z0(objs, name):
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
    if abs(min_z) > 1e-5:
        for v in obj.data.vertices:
            v.co.z -= min_z
        obj.data.update()
    obj.location = (0, 0, 0)
    return obj


def add_box(name, size, loc, rot, swatch, mat, bevel=0.02):
    bpy.ops.mesh.primitive_cube_add(size=1.0, location=loc, rotation=rot)
    o = bpy.context.active_object
    o.name = name
    o.scale = size
    bpy.ops.object.transform_apply(location=False, rotation=False, scale=True)
    if bevel > 0:
        bm = bmesh.new()
        bm.from_mesh(o.data)
        bmesh.ops.bevel(bm, geom=bm.edges[:], offset=bevel, segments=2, affect='EDGES', clamp_overlap=True)
        bm.to_mesh(o.data)
        bm.free()
    ru.assign_uv_swatch(o, swatch, PUV)
    ru.set_flat_shading(o, True)
    o.data.materials.append(mat)
    return o


def add_cyl(name, r1, r2, depth, verts, loc, rot, swatch, mat, flat=True):
    bpy.ops.mesh.primitive_cone_add(vertices=verts, radius1=r1, radius2=r2, depth=depth, location=loc, rotation=rot)
    o = bpy.context.active_object
    o.name = name
    ru.assign_uv_swatch(o, swatch, PUV)
    ru.set_flat_shading(o, flat)
    o.data.materials.append(mat)
    return o


def add_rock(name, loc, scale, rot_z, swatch, mat, seed=1):
    rng = random.Random(seed)
    bpy.ops.mesh.primitive_ico_sphere_add(subdivisions=1, radius=1.0, location=loc)
    o = bpy.context.active_object
    o.name = name
    for v in o.data.vertices:
        v.co.x *= scale[0] * rng.uniform(0.86, 1.14)
        v.co.y *= scale[1] * rng.uniform(0.86, 1.14)
        v.co.z *= scale[2] * rng.uniform(0.88, 1.12)
        if v.co.z < -scale[2] * 0.35:
            v.co.z = -scale[2] * 0.35
    o.rotation_euler = (0, 0, rot_z)
    bpy.ops.object.transform_apply(location=False, rotation=True, scale=True)
    ru.assign_uv_swatch(o, swatch, PUV)
    ru.set_flat_shading(o, True)
    o.data.materials.append(mat)
    return o


def build_hotspring_pool():
    bpy.ops.wm.read_factory_settings(use_empty=True)
    stone_mat = ru.make_palette_material("hs_stone_mat", PALETTE_PNG, roughness=0.84, specular=0.20)
    wood_mat = ru.make_palette_material("hs_wood_mat", PALETTE_PNG, roughness=0.72, specular=0.24)
    water_mat = ru.make_palette_material("hs_water_mat", PALETTE_PNG, roughness=0.14, specular=0.82, alpha=0.88, emission_strength=0.28)
    steam_mat = ru.make_palette_material("hs_steam_mat", PALETTE_PNG, roughness=0.95, alpha=0.52, emission_strength=0.18)

    parts = []
    basin = add_cyl("BasinFloor", 1.85, 1.90, 0.24, 16, (0.0, 0.0, 0.12), (0, 0, 0), "stone_wet", stone_mat)
    basin.scale = (1.16, 0.94, 1.0)
    bpy.ops.object.transform_apply(location=False, rotation=False, scale=True)
    parts.append(basin)

    rng = random.Random(42)
    stone_swatches = ["stone_light", "stone_mid", "stone_mid", "stone_dark", "stone_light", "stone_mid"]
    for i in range(16):
        ang = (2 * math.pi * i) / 16.0
        if 4.0 < ang < 5.3:
            continue
        rx = math.cos(ang) * (2.02 + rng.uniform(-0.10, 0.12))
        ry = math.sin(ang) * (1.62 + rng.uniform(-0.08, 0.10))
        sx, sy, sz = rng.uniform(0.42, 0.64), rng.uniform(0.38, 0.56), rng.uniform(0.36, 0.58)
        if ry > 0.5:
            sz *= 1.32
            sx *= 1.18
        sw = stone_swatches[i % len(stone_swatches)]
        parts.append(add_rock(f"RimStone_{i}", (rx, ry, sz * 0.42), (sx, sy, sz), rng.uniform(0, 3.14), sw, stone_mat, seed=100 + i))
        if i % 3 == 0:
            parts.append(add_rock(f"Moss_{i}", (rx, ry, sz * 0.80), (sx * 0.65, sy * 0.58, sz * 0.28), rng.uniform(0, 3.14), "moss_green", stone_mat, seed=200 + i))

    for k in range(5):
        px = -0.78 + k * 0.34
        parts.append(add_box(f"DeckPlank_{k}", (0.30, 0.92, 0.10), (px, -1.68, 0.36), (0, 0, math.radians(-12)),
                             "hinoki_light" if k % 2 == 0 else "hinoki_mid", wood_mat, bevel=0.018))
    for dy in (-1.42, -1.94):
        parts.append(add_box(f"DeckBeam_{dy:.1f}", (1.76, 0.12, 0.24), (-0.10, dy, 0.18), (0, 0, math.radians(-12)),
                             "hinoki_dark", wood_mat, bevel=0.015))

    parts.append(add_cyl("BambooPostA", 0.08, 0.08, 1.05, 8, (-1.12, 1.38, 0.62), (0, 0, 0), "bamboo_dk", wood_mat))
    parts.append(add_cyl("BambooPostB", 0.07, 0.07, 0.88, 8, (-0.68, 1.24, 0.52), (0, 0, 0), "bamboo_dk", wood_mat))
    parts.append(add_cyl("BambooSpout", 0.095, 0.095, 1.18, 8, (-0.84, 1.08, 0.92), (math.radians(72), 0, math.radians(-26)), "bamboo_green", wood_mat))
    parts.append(add_cyl("BambooRope", 0.105, 0.105, 0.12, 8, (-0.88, 1.26, 0.96), (math.radians(72), 0, math.radians(-26)), "rope_tan", wood_mat))

    water = add_cyl("HotSpringWater", 1.92, 1.92, 0.06, 20, (0.0, 0.0, 0.36), (0, 0, 0), "water_hotspring", water_mat, flat=False)
    water.scale = (1.10, 0.88, 1.0)
    bpy.ops.object.transform_apply(location=False, rotation=False, scale=True)
    parts.append(water)

    for r_i, rad in enumerate((0.20, 0.42, 0.68)):
        bpy.ops.mesh.primitive_torus_add(major_radius=rad, minor_radius=0.020, major_segments=16, minor_segments=6, location=(-0.56, 0.58, 0.395))
        rip = bpy.context.active_object
        ru.assign_uv_swatch(rip, "water_ripple", PUV)
        ru.set_flat_shading(rip, False)
        rip.data.materials.append(water_mat)
        parts.append(rip)

    for step in range(6):
        t = step / 5.0
        wx, wy, wz = -0.64 + t * 0.12, 0.72 - t * 0.22, 0.78 - (t ** 1.7) * 0.42
        bpy.ops.mesh.primitive_uv_sphere_add(segments=8, ring_count=6, radius=0.055 * (1.0 - 0.18 * t), location=(wx, wy, wz))
        drop = bpy.context.active_object
        drop.scale = (0.85, 0.85, 1.35)
        bpy.ops.object.transform_apply(location=False, rotation=False, scale=True)
        ru.assign_uv_swatch(drop, "water_ripple", PUV)
        ru.set_flat_shading(drop, False)
        drop.data.materials.append(water_mat)
        parts.append(drop)

    for i, (loc, rad) in enumerate((((-0.42, 0.25, 0.88), 0.18), ((-0.30, 0.32, 1.12), 0.24),
                                    ((0.58, -0.18, 0.96), 0.17), ((0.68, -0.12, 1.24), 0.22), ((0.05, 0.55, 1.05), 0.20))):
        bpy.ops.mesh.primitive_ico_sphere_add(subdivisions=1, radius=rad, location=loc)
        st = bpy.context.active_object
        st.scale = (1.15, 1.0, 0.82)
        bpy.ops.object.transform_apply(location=False, rotation=False, scale=True)
        ru.assign_uv_swatch(st, "steam_white", PUV)
        ru.set_flat_shading(st, False)
        st.data.materials.append(steam_mat)
        parts.append(st)

    for yloc in ((0.45, -0.45, 0.40), (0.68, -0.28, 0.40)):
        bpy.ops.mesh.primitive_uv_sphere_add(segments=8, ring_count=6, radius=0.075, location=yloc)
        yu = bpy.context.active_object
        yu.scale = (1.0, 1.0, 0.88)
        bpy.ops.object.transform_apply(location=False, rotation=False, scale=True)
        ru.assign_uv_swatch(yu, "yuzu_gold", PUV)
        ru.set_flat_shading(yu, False)
        yu.data.materials.append(wood_mat)
        parts.append(yu)

    join_origin_z0(parts, "HotSpringPool")
    bpy.ops.file.pack_all()
    out = OUT_PROPS / "hotspring_pool.glb"
    bpy.ops.export_scene.gltf(filepath=str(out), export_format='GLB', export_yup=True, export_materials='EXPORT')
    print(f"Exported {out}")
    return out


def build_bath_bucket_towel():
    bpy.ops.wm.read_factory_settings(use_empty=True)
    wood_mat = ru.make_palette_material("bb_wood_mat", PALETTE_PNG, roughness=0.68, specular=0.25)
    metal_mat = ru.make_palette_material("bb_metal_mat", PALETTE_PNG, roughness=0.36, metallic=0.65)
    cloth_mat = ru.make_palette_material("bb_cloth_mat", PALETTE_PNG, roughness=0.92, specular=0.10)
    parts = [
        add_cyl("HinokiBucket", 0.24, 0.29, 0.30, 12, (0, 0, 0.15), (0, 0, 0), "hinoki_light", wood_mat),
        add_cyl("BucketInner", 0.21, 0.25, 0.08, 12, (0, 0, 0.28), (0, 0, 0), "hinoki_dark", wood_mat),
    ]
    for z, r in ((0.09, 0.262), (0.22, 0.282)):
        bpy.ops.mesh.primitive_torus_add(major_radius=r, minor_radius=0.015, major_segments=14, minor_segments=6, location=(0, 0, z))
        hoop = bpy.context.active_object
        ru.assign_uv_swatch(hoop, "bronze_metal", PUV)
        ru.set_flat_shading(hoop, True)
        hoop.data.materials.append(metal_mat)
        parts.append(hoop)
    parts.append(add_box("TowelTop", (0.34, 0.24, 0.09), (0.02, -0.02, 0.34), (0, math.radians(6), math.radians(14)), "towel_cream", cloth_mat, bevel=0.028))
    parts.append(add_box("TowelStripe", (0.35, 0.08, 0.095), (0.03, -0.04, 0.342), (0, math.radians(6), math.radians(14)), "towel_peach", cloth_mat, bevel=0.022))
    parts.append(add_box("TowelFold", (0.26, 0.08, 0.20), (0.08, -0.24, 0.25), (math.radians(-18), 0, math.radians(14)), "towel_cream", cloth_mat, bevel=0.024))
    for yx, yy, yr in ((0.34, -0.10, 0.09), (0.24, -0.24, 0.075)):
        bpy.ops.mesh.primitive_uv_sphere_add(segments=8, ring_count=6, radius=yr, location=(yx, yy, yr * 0.85))
        yu = bpy.context.active_object
        yu.scale = (1.0, 1.0, 0.86)
        bpy.ops.object.transform_apply(location=False, rotation=False, scale=True)
        ru.assign_uv_swatch(yu, "yuzu_gold", PUV)
        ru.set_flat_shading(yu, False)
        yu.data.materials.append(wood_mat)
        parts.append(yu)
    join_origin_z0(parts, "BathBucketTowel")
    bpy.ops.file.pack_all()
    out = OUT_PROPS / "bath_bucket_towel.glb"
    bpy.ops.export_scene.gltf(filepath=str(out), export_format='GLB', export_yup=True, export_materials='EXPORT')
    print(f"Exported {out}")
    return out


def build_wooden_lantern():
    bpy.ops.wm.read_factory_settings(use_empty=True)
    stone_mat = ru.make_palette_material("wl_stone_mat", PALETTE_PNG, roughness=0.86)
    wood_mat = ru.make_palette_material("wl_wood_mat", PALETTE_PNG, roughness=0.72)
    glow_mat = ru.make_palette_material("wl_glow_mat", PALETTE_PNG, roughness=0.35, emission_strength=4.5)
    parts = [
        add_box("BaseStone", (0.56, 0.56, 0.22), (0, 0, 0.11), (0, 0, 0), "stone_mid", stone_mat, bevel=0.04),
        add_box("BaseCap", (0.42, 0.42, 0.12), (0, 0, 0.28), (0, 0, 0), "stone_light", stone_mat, bevel=0.025),
        add_box("Post", (0.18, 0.18, 1.15), (0, 0, 0.90), (0, 0, 0), "hinoki_dark", wood_mat, bevel=0.02),
        add_box("Shelf", (0.54, 0.54, 0.09), (0, 0, 1.48), (0, 0, 0), "hinoki_mid", wood_mat, bevel=0.02),
        add_box("GlowCore", (0.36, 0.36, 0.44), (0, 0, 1.74), (0, 0, 0), "lantern_glow", glow_mat, bevel=0.015),
    ]
    for sx in (-1, 1):
        for sy in (-1, 1):
            parts.append(add_box(f"Mullion_{sx}_{sy}", (0.055, 0.055, 0.46), (sx * 0.185, sy * 0.185, 1.74), (0, 0, 0), "lantern_roof", wood_mat, bevel=0.008))
    parts.append(add_cyl("Roof", 0.56, 0.14, 0.30, 4, (0, 0, 2.09), (0, 0, math.radians(45)), "lantern_roof", wood_mat))
    parts.append(add_cyl("Finial", 0.075, 0.02, 0.12, 6, (0, 0, 2.28), (0, 0, 0), "bronze_metal", wood_mat))
    join_origin_z0(parts, "WoodenLantern")
    bpy.ops.file.pack_all()
    out = OUT_PROPS / "wooden_lantern.glb"
    bpy.ops.export_scene.gltf(filepath=str(out), export_format='GLB', export_yup=True, export_materials='EXPORT')
    print(f"Exported {out}")
    return out


def make_cozy_tree(loc, scale, p_mat):
    add_cyl("Trunk", 0.22 * scale, 0.16 * scale, 1.05 * scale, 7, (loc[0], loc[1], loc[2] + 0.52 * scale), (0, 0, 0), "wood_bark", p_mat)
    for i, (r, h, dz, sw) in enumerate(((0.95 * scale, 1.05 * scale, 1.05 * scale, "pine_green"),
                                        (0.75 * scale, 0.88 * scale, 1.58 * scale, "pine_hi"),
                                        (0.48 * scale, 0.72 * scale, 2.06 * scale, "moss_green"))):
        add_cyl(f"Tier_{i}", r, 0.08 * scale, h, 8, (loc[0], loc[1], loc[2] + dz), (0, 0, i * 0.4), sw, p_mat)


def render_diorama(hs_glb, bucket_glb, lantern_glb, blend_only=False):
    bpy.ops.wm.read_factory_settings(use_empty=True)
    scene = bpy.context.scene
    ru.configure_cycles_cpu(scene, width=1440, height=960, samples=56, transparent=True)
    ru.setup_cozy_world_and_lights(scene, bg_color=(0.98, 0.94, 0.88, 1.0), world_strength=0.68,
                                   key_energy=3.2, fill_energy=1.0, rim_energy=1.45)

    p_mat = ru.make_palette_material("diorama_mat", PALETTE_PNG, roughness=0.82, specular=0.18)

    add_box("IslandEarth", (9.6, 8.4, 0.72), (0.0, 0.0, -0.56), (0, 0, 0), "dirt_warm", p_mat, bevel=0.22)
    add_box("IslandGrass", (9.9, 8.7, 0.36), (0.0, 0.0, -0.18), (0, 0, 0), "grass_warm", p_mat, bevel=0.16)

    for i, (sx, sy, sr) in enumerate(((-0.55, -2.55, 0.42), (-1.15, -3.10, 0.36), (0.25, -2.80, 0.36), (1.35, -2.50, 0.36))):
        add_rock(f"StepStone_{i}", (sx, sy, 0.02), (sr, sr * 0.78, 0.08), i * 0.7, "stone_light", p_mat, seed=500 + i)

    make_cozy_tree((-3.75, 2.55, 0.0), 1.35, p_mat)
    make_cozy_tree((-2.95, 3.30, 0.0), 0.95, p_mat)
    make_cozy_tree((3.75, 2.35, 0.0), 1.25, p_mat)
    for i, (bx, by, bs) in enumerate(((-3.35, 0.8, 0.55), (-3.6, 1.3, 0.42), (3.5, 0.6, 0.48), (2.75, 2.85, 0.52))):
        add_rock(f"Bush_{i}", (bx, by, bs * 0.48), (bs * 1.15, bs, bs * 0.82), i * 0.9, "grass_shade" if i % 2 else "moss_green", p_mat, seed=600 + i)

    def place_glb(path, loc, rot_z_deg=0.0, scale=1.0, hide_prefixes=(), act_prefix=None, tag="glb"):
        before = set(bpy.data.objects)
        bpy.ops.import_scene.gltf(filepath=str(path))
        new_objs = [o for o in bpy.data.objects if o not in before]
        holder = bpy.data.objects.new(f"Place_{tag}", None)
        scene.collection.objects.link(holder)
        holder.location = loc
        holder.rotation_euler = (0, 0, math.radians(rot_z_deg))
        holder.scale = (scale, scale, scale)
        for r in [o for o in new_objs if o.parent not in new_objs]:
            r.parent = holder
        for o in new_objs:
            for hp in hide_prefixes:
                if o.name.startswith(hp):
                    o.hide_render = True
        if act_prefix:
            arm = next((o for o in new_objs if o.type == 'ARMATURE'), None)
            if arm and arm.animation_data:
                act = next((a for a in bpy.data.actions if a.name.startswith(act_prefix)), None)
                if act:
                    arm.animation_data.action = act
        return new_objs

    place_glb(hs_glb, (-0.10, 0.48, 0.0), rot_z_deg=0.0, scale=1.0, tag="pool")
    place_glb(bucket_glb, (0.95, -1.78, 0.0), rot_z_deg=-22.0, scale=1.18, tag="bucket")
    place_glb(lantern_glb, (-2.80, -0.72, 0.0), rot_z_deg=18.0, scale=0.95, tag="lanternL")
    place_glb(lantern_glb, (2.55, 1.48, 0.0), rot_z_deg=-35.0, scale=0.88, tag="lanternR")

    for lx, ly, lz, col, en in (
        (-2.80, -0.72, 1.68, (1.0, 0.72, 0.34), 42.0),
        (2.55, 1.48, 1.56, (1.0, 0.72, 0.34), 38.0),
        (-0.10, 0.48, 0.85, (0.35, 0.94, 0.96), 20.0),
    ):
        ld = bpy.data.lights.new(f"Glow_{lx:.1f}", type='POINT')
        ld.energy = en
        ld.color = col
        ld.shadow_soft_size = 0.25
        lo = bpy.data.objects.new(ld.name, ld)
        lo.location = (lx, ly, lz)
        scene.collection.objects.link(lo)

    place_glb(MANA_GLB, (3.00, -0.75, 0.0), rot_z_deg=-38.0, scale=0.92, tag="mana")
    place_glb(BLACK_GLB, (-3.32, -2.12, 0.0), rot_z_deg=26.0, scale=0.84, tag="black")
    place_glb(SLIME_W_GLB, (2.58, -2.02, 0.0), rot_z_deg=-24.0, scale=0.92, tag="slime_shore")
    place_glb(SLIME_W_GLB, (-0.15, 0.28, 0.14), rot_z_deg=18.0, scale=0.82, tag="slime_soak")

    # ALL 3 BODY TYPES together: Big Broad Baru, Standard KayKit Barbarian, Slim Female Lika!
    place_glb(BARU_GLB, (-1.45, -2.55, 0.0), rot_z_deg=-26.0, scale=0.96, act_prefix="Cheer_Rig", tag="baru")
    place_glb(BARB_GLB, (0.20, -2.95, 0.0), rot_z_deg=10.0, scale=0.96,
              hide_prefixes=("Icosphere", "1H_Axe_Offhand", "2H_Axe", "Mug", "Barbarian_Round_Shield"),
              act_prefix="Idle_Rig", tag="barb")
    if LIKA_GLB.exists():
        place_glb(LIKA_GLB, (1.58, -2.65, 0.0), rot_z_deg=28.0, scale=0.96, act_prefix="Cheer_Rig", tag="lika")

    scene.frame_set(12)
    bpy.context.view_layer.update()

    all_meshes = [o for o in bpy.data.objects if o.type == 'MESH' and not o.hide_render]
    ru.setup_25d_camera(scene, all_meshes, azimuth_deg=26.0, elevation_deg=34.0, padding=1.10, ortho=True)

    # Save complete packed editable Blender diorama scene!
    ru.save_packed_blend(OUT_BLEND)
    if blend_only:
        return

    raw_rgba = OUT_DIORAMA.with_name(OUT_DIORAMA.stem + "_rgba.png")
    scene.render.filepath = str(raw_rgba)
    bpy.ops.render.render(write_still=True)

    fg = Image.open(raw_rgba).convert("RGBA")
    W, H = fg.size
    bg = Image.new("RGB", (W, H), (242, 232, 214))
    draw = ImageDraw.Draw(bg)
    top_col, bot_col = (214, 232, 240), (248, 236, 216)
    for y in range(H):
        t = y / max(H - 1, 1)
        draw.line([(0, y), (W - 1, y)], fill=(
            int(top_col[0] * (1 - t) + bot_col[0] * t),
            int(top_col[1] * (1 - t) + bot_col[1] * t),
            int(top_col[2] * (1 - t) + bot_col[2] * t),
        ))
    bg.paste(fg, (0, 0), fg)
    f_title = ru.load_pil_font(28, bold=True)
    f_sub = ru.load_pil_font(19, bold=False)
    draw = ImageDraw.Draw(bg)
    draw.rounded_rectangle([24, 20, 1140, 102], radius=16, fill=(56, 44, 38), outline=(218, 182, 120), width=2)
    draw.text((44, 32), "Three Realms Balance — 2.5D Hot Spring Diorama (3 Body Types)", fill=(252, 238, 208), font=f_title)
    draw.text((44, 68), "Big Broad Baru  +  Standard KayKit Barbarian  +  Slim Female Lika  +  Hot Spring & Crystals", fill=(224, 206, 178), font=f_sub)
    bg.save(OUT_DIORAMA)
    print(f"Saved 2.5D Diorama -> {OUT_DIORAMA}")


if __name__ == "__main__":
    hs = OUT_PROPS / "hotspring_pool.glb"
    bk = OUT_PROPS / "bath_bucket_towel.glb"
    ln = OUT_PROPS / "wooden_lantern.glb"
    if not (hs.exists() and bk.exists() and ln.exists()) or "--rebuild-props" in sys.argv:
        hs = build_hotspring_pool()
        bk = build_bath_bucket_towel()
        ln = build_wooden_lantern()
    render_diorama(hs, bk, ln, blend_only="--blend-only" in sys.argv)
