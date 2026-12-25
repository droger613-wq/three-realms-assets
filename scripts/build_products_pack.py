"""Build Wave 2 Pack C — 10 KayKit-style low-poly Shop Products, Dishes & Gathered Materials:
1. models/products/potion_heal.glb        (Round rose-coral healing flask)
2. models/products/potion_mana.glb        (Hex cyan mana elixir bottle)
3. models/products/bread_loaf_basket.glb  (Artisan boule loaf & dinner rolls in basket)
4. models/products/hot_stew_pot.glb       (Cast-iron stew pot with ladle & steam puffs)
5. models/products/cheese_wheel.glb       (Golden cheese wheel with cut slice beside it)
6. models/products/timber_bundle.glb      (Lashed timber logs with end-grain rings)
7. models/products/ore_ingot_stack.glb    (3-2-1 pyramid of bronze & iron ingots)
8. models/products/herb_bundle.glb        (Medicinal leaves & pink blossoms tied with twine)
9. models/products/crop_pumpkin_crate.glb (Wooden harvest crate with golden pumpkins & greens)
10. models/products/dragon_egg_nest.glb   (Woven nest cradling glowing scaled dragon egg!)
Also saves blend/products_pack.blend and renders previews/07_products_pack_25d.png.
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
OUT_DIR = BASE_DIR / "models" / "products"
OUT_BLEND = BASE_DIR / "blend" / "products_pack.blend"
OUT_PREV = BASE_DIR / "previews" / "07_products_pack_25d.png"
TMP_DIR = BASE_DIR / "previews" / "_tmp_products"
for d in (OUT_DIR, OUT_BLEND.parent, TMP_DIR):
    d.mkdir(parents=True, exist_ok=True)

with open(PALETTE_UV_JSON, "r", encoding="utf-8") as f:
    PUV = json.load(f)


def make_mats():
    return (
        ru.make_palette_material("prd_matte_mat", PALETTE_PNG, roughness=0.76, specular=0.22),
        ru.make_palette_material("prd_gloss_mat", PALETTE_PNG, roughness=0.14, specular=0.78),
        ru.make_palette_material("prd_glow_mat", PALETTE_PNG, roughness=0.18, emission_strength=0.55),
        ru.make_palette_material("prd_metal_mat", PALETTE_PNG, roughness=0.28, metallic=0.80, specular=0.65),
    )


def add_box(name, size, loc, rot=(0, 0, 0), sw="hinoki_mid", mat=None, bevel=0.015):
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
    ru.assign_uv_swatch(o, sw, PUV)
    ru.set_flat_shading(o, True)
    o.data.materials.append(mat)
    return o


def add_cyl(name, r1, r2, depth, verts, loc, rot=(0, 0, 0), sw="hinoki_mid", mat=None, flat=True):
    bpy.ops.mesh.primitive_cone_add(vertices=verts, radius1=r1, radius2=r2, depth=depth, location=loc, rotation=rot)
    o = bpy.context.active_object
    o.name = name
    ru.assign_uv_swatch(o, sw, PUV)
    ru.set_flat_shading(o, flat)
    o.data.materials.append(mat)
    return o


def add_sph(name, r, loc, scale=(1, 1, 1), rot=(0, 0, 0), seg=12, ring=8, sw="yuzu_gold", mat=None, flat=False):
    bpy.ops.mesh.primitive_uv_sphere_add(segments=seg, ring_count=ring, radius=r, location=loc, rotation=rot)
    o = bpy.context.active_object
    o.name = name
    o.scale = scale
    bpy.ops.object.transform_apply(location=False, rotation=False, scale=True)
    ru.assign_uv_swatch(o, sw, PUV)
    ru.set_flat_shading(o, flat)
    o.data.materials.append(mat)
    return o


def join_ground_export(parts, name, filename):
    bpy.ops.object.select_all(action='DESELECT')
    for p in parts:
        p.select_set(True)
    bpy.context.view_layer.objects.active = parts[0]
    bpy.ops.object.join()
    obj = bpy.context.active_object
    obj.name = name
    bpy.context.view_layer.update()
    min_z = min((obj.matrix_world @ v.co).z for v in obj.data.vertices)
    for v in obj.data.vertices:
        v.co.z -= min_z
    obj.data.update()
    obj.location = (0, 0, 0)
    out = OUT_DIR / filename
    bpy.ops.file.pack_all()
    bpy.ops.export_scene.gltf(filepath=str(out), export_format='GLB', export_yup=True, export_materials='EXPORT')
    print(f"Exported product -> {out}")
    return out


def build_potion_heal():
    bpy.ops.wm.read_factory_settings(use_empty=True)
    m, mg, mgl, _ = make_mats()
    parts = [
        add_sph("Bulb", 0.25, (0, 0, 0.25), (1.0, 1.0, 0.92), sw="cheek_pink", mat=mgl),
        add_cyl("Neck", 0.11, 0.13, 0.16, 12, (0, 0, 0.50), sw="steam_white", mat=mg, flat=False),
        add_cyl("Lip", 0.15, 0.15, 0.05, 12, (0, 0, 0.58), sw="steam_white", mat=mg, flat=False),
        add_cyl("Cork", 0.095, 0.11, 0.11, 10, (0, 0, 0.64), sw="hinoki_dark", mat=m),
        add_cyl("Cord", 0.125, 0.125, 0.04, 12, (0, 0, 0.46), sw="rope_tan", mat=m),
        add_sph("Shine", 0.08, (-0.11, -0.17, 0.34), (0.85, 0.4, 1.1), sw="eye_white", mat=mgl),
    ]
    return join_ground_export(parts, "PotionHeal", "potion_heal.glb")


def build_potion_mana():
    bpy.ops.wm.read_factory_settings(use_empty=True)
    m, _, mgl, mm = make_mats()
    parts = [
        add_cyl("HexBody", 0.26, 0.18, 0.44, 6, (0, 0, 0.22), sw="mana_cyan", mat=mgl, flat=True),
        add_cyl("Shoulder", 0.18, 0.10, 0.12, 6, (0, 0, 0.49), sw="mana_glow", mat=mgl, flat=True),
        add_cyl("Collar", 0.125, 0.125, 0.07, 8, (0, 0, 0.56), sw="pure_gold", mat=mm),
        add_cyl("Cork", 0.09, 0.105, 0.10, 8, (0, 0, 0.63), sw="hinoki_dark", mat=m),
    ]
    return join_ground_export(parts, "PotionMana", "potion_mana.glb")


def build_bread_basket():
    bpy.ops.wm.read_factory_settings(use_empty=True)
    m, _, _, _ = make_mats()
    parts = [
        add_cyl("Basket", 0.32, 0.38, 0.22, 12, (0, 0, 0.11), sw="rope_tan", mat=m),
        add_cyl("Rim", 0.39, 0.39, 0.06, 12, (0, 0, 0.22), sw="hinoki_mid", mat=m),
        add_sph("Boule", 0.22, (-0.06, 0.04, 0.26), (1.15, 0.98, 0.72), seg=10, ring=7, sw="tiger_orange_hi", mat=m, flat=True),
        add_box("Score1", (0.20, 0.04, 0.04), (-0.06, 0.04, 0.40), rot=(0, 0, 0.4), sw="hinoki_light", mat=m, bevel=0.008),
        add_sph("Roll1", 0.13, (0.16, -0.09, 0.25), (1.1, 0.95, 0.75), seg=8, ring=6, sw="yuzu_gold", mat=m, flat=True),
        add_sph("Roll2", 0.11, (0.13, 0.14, 0.25), (1.0, 1.0, 0.75), seg=8, ring=6, sw="tiger_orange_hi", mat=m, flat=True),
    ]
    return join_ground_export(parts, "BreadLoafBasket", "bread_loaf_basket.glb")


def build_hot_stew_pot():
    bpy.ops.wm.read_factory_settings(use_empty=True)
    m, _, _, mm = make_mats()
    parts = [
        add_cyl("PotBody", 0.24, 0.36, 0.40, 14, (0, 0, 0.20), sw="shadow_charcoal", mat=mm),
        add_cyl("PotRim", 0.37, 0.38, 0.08, 14, (0, 0, 0.41), sw="shadow_charcoal", mat=mm),
        add_cyl("StewTop", 0.31, 0.31, 0.05, 14, (0, 0, 0.435), sw="tiger_orange", mat=m, flat=False),
        add_box("HandleL", (0.12, 0.16, 0.06), (-0.39, 0, 0.36), sw="iron_metal", mat=mm, bevel=0.012),
        add_box("HandleR", (0.12, 0.16, 0.06), (0.39, 0, 0.36), sw="iron_metal", mat=mm, bevel=0.012),
        add_box("Ladle", (0.045, 0.045, 0.50), (0.18, -0.06, 0.58), rot=(0.2, 0.52, 0.2), sw="hinoki_light", mat=m, bevel=0.008),
    ]
    for i, (cx, cy, sw) in enumerate(((-0.10, 0.06, "sprout_green"), (0.08, -0.09, "yuzu_gold"), (-0.12, -0.10, "towel_cream"), (0.06, 0.12, "scarf_burgundy"))):
        parts.append(add_box(f"Chunk_{i}", (0.10, 0.09, 0.07), (cx, cy, 0.47), rot=(0, 0, i * 0.6), sw=sw, mat=m, bevel=0.018))
    for i, (sx, sy, sz, sr) in enumerate(((-0.08, 0.02, 0.72, 0.085), (0.04, 0.06, 0.88, 0.10))):
        parts.append(add_sph(f"Steam_{i}", sr, (sx, sy, sz), (1.1, 1.0, 0.8), seg=7, ring=5, sw="steam_white", mat=m, flat=False))
    return join_ground_export(parts, "HotStewPot", "hot_stew_pot.glb")


def build_cheese_wheel():
    bpy.ops.wm.read_factory_settings(use_empty=True)
    m, _, _, _ = make_mats()
    # 3/4 cylindrical wheel (280° wedge) + cut slice sitting beside it
    bm = bmesh.new()
    segs = 14
    r, h = 0.34, 0.24
    bot = [bm.verts.new((0, 0, 0))]
    top = [bm.verts.new((0, 0, h))]
    for i in range(segs):
        a = math.radians(38 + (284 * i) / (segs - 1))
        bot.append(bm.verts.new((math.cos(a) * r, math.sin(a) * r, 0)))
        top.append(bm.verts.new((math.cos(a) * r, math.sin(a) * r, h)))
    bm.faces.new(list(reversed(bot)))
    bm.faces.new(top)
    for i in range(len(bot)):
        ni = (i + 1) % len(bot)
        bm.faces.new([bot[i], bot[ni], top[ni], top[i]])
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces[:])
    bmesh.ops.bevel(bm, geom=bm.edges[:], offset=0.015, segments=1, affect='EDGES', clamp_overlap=True)
    me = bpy.data.meshes.new("Wheel")
    bm.to_mesh(me)
    bm.free()
    wheel = bpy.data.objects.new("Wheel", me)
    bpy.context.scene.collection.objects.link(wheel)
    ru.assign_uv_swatch(wheel, "yuzu_gold", PUV)
    ru.set_flat_shading(wheel, True)
    wheel.data.materials.append(m)

    # Cut triangular slice
    sl = add_cyl("Slice", 0.24, 0.24, 0.16, 3, (0.34, -0.05, 0.08), rot=(0, 0, math.radians(-18)), sw="pure_gold", mat=m)
    sl.scale = (1.1, 0.72, 1.0)
    bpy.ops.object.transform_apply(location=False, rotation=False, scale=True)
    return join_ground_export([wheel, sl], "CheeseWheel", "cheese_wheel.glb")


def build_timber_bundle():
    bpy.ops.wm.read_factory_settings(use_empty=True)
    m, _, _, _ = make_mats()
    parts = []
    for i, (ly, lz) in enumerate(((-0.15, 0.14), (0.15, 0.14), (0.0, 0.36))):
        parts.append(add_cyl(f"Log_{i}", 0.14, 0.135, 0.92, 8, (0, ly, lz), rot=(0, math.radians(90), 0), sw="wood_bark", mat=m))
        for sx in (-0.465, 0.465):
            parts.append(add_cyl(f"End_{i}_{sx}", 0.115, 0.115, 0.02, 8, (sx, ly, lz), rot=(0, math.radians(90), 0), sw="hinoki_light", mat=m))
    for rx in (-0.24, 0.24):
        bpy.ops.mesh.primitive_torus_add(major_radius=0.28, minor_radius=0.026, major_segments=12, minor_segments=6,
                                        location=(rx, 0, 0.22), rotation=(0, math.radians(90), 0))
        rp = bpy.context.active_object
        ru.assign_uv_swatch(rp, "rope_tan", PUV)
        ru.set_flat_shading(rp, True)
        rp.data.materials.append(m)
        parts.append(rp)
    return join_ground_export(parts, "TimberBundle", "timber_bundle.glb")


def build_ore_ingot_stack():
    bpy.ops.wm.read_factory_settings(use_empty=True)
    _, _, _, mm = make_mats()
    parts = []
    rows = [(0.09, [-0.22, 0.0, 0.22]), (0.24, [-0.11, 0.11]), (0.39, [0.0])]
    idx = 0
    for z, ys in rows:
        for y in ys:
            ing = add_cyl(f"Ingot_{idx}", 0.14, 0.10, 0.16, 4, (0, y, z), rot=(0, 0, math.radians(45)),
                          sw="pure_gold" if idx % 2 == 0 else "bronze_metal", mat=mm)
            ing.scale = (2.1, 0.95, 0.95)
            bpy.ops.object.transform_apply(location=False, rotation=False, scale=True)
            parts.append(ing)
            idx += 1
    return join_ground_export(parts, "OreIngotStack", "ore_ingot_stack.glb")


def build_herb_bundle():
    bpy.ops.wm.read_factory_settings(use_empty=True)
    m, _, _, _ = make_mats()
    parts = [
        add_cyl("Tie", 0.095, 0.095, 0.08, 8, (0, 0, 0.18), sw="rope_tan", mat=m),
    ]
    for i in range(6):
        ang = (2 * math.pi * i) / 6.0
        px, py = math.cos(ang) * 0.11, math.sin(ang) * 0.11
        parts.append(add_cyl(f"Stem_{i}", 0.025, 0.018, 0.48, 6, (px * 0.7, py * 0.7, 0.26), rot=(math.sin(ang) * 0.35, -math.cos(ang) * 0.35, 0), sw="sprout_dk", mat=m))
        parts.append(add_sph(f"Leaf_{i}", 0.11, (px * 1.4, py * 1.4, 0.46), (1.2, 0.7, 0.4), rot=(0, 0, ang), seg=7, ring=5, sw="sprout_green", mat=m, flat=True))
    for bx, by, bz in ((0.0, 0.0, 0.56), (0.12, -0.08, 0.50), (-0.11, 0.07, 0.51)):
        parts.append(add_sph("Flower", 0.075, (bx, by, bz), (1, 1, 0.85), seg=8, ring=6, sw="blossom_pink", mat=m, flat=True))
    return join_ground_export(parts, "HerbBundle", "herb_bundle.glb")


def build_crop_pumpkin_crate():
    bpy.ops.wm.read_factory_settings(use_empty=True)
    m, _, _, _ = make_mats()
    parts = [
        add_box("Base", (0.76, 0.62, 0.10), (0, 0, 0.05), sw="hinoki_dark", mat=m, bevel=0.012),
        add_box("WallF", (0.78, 0.07, 0.36), (0, -0.28, 0.24), sw="hinoki_mid", mat=m, bevel=0.012),
        add_box("WallB", (0.78, 0.07, 0.36), (0, 0.28, 0.24), sw="hinoki_mid", mat=m, bevel=0.012),
        add_box("WallL", (0.07, 0.62, 0.36), (-0.36, 0, 0.24), sw="hinoki_mid", mat=m, bevel=0.012),
        add_box("WallR", (0.07, 0.62, 0.36), (0.36, 0, 0.24), sw="hinoki_mid", mat=m, bevel=0.012),
        add_sph("PumpL", 0.19, (-0.15, -0.02, 0.38), (1.08, 1.0, 0.82), seg=9, ring=6, sw="tiger_orange", mat=m, flat=True),
        add_cyl("StemL", 0.032, 0.02, 0.10, 6, (-0.15, -0.02, 0.54), sw="sprout_dk", mat=m),
        add_sph("PumpR", 0.16, (0.17, 0.06, 0.36), (1.05, 1.02, 0.82), seg=9, ring=6, sw="yuzu_gold", mat=m, flat=True),
        add_sph("Green", 0.12, (0.12, -0.14, 0.34), (1.2, 0.9, 0.65), seg=8, ring=6, sw="moss_green", mat=m, flat=True),
    ]
    return join_ground_export(parts, "CropPumpkinCrate", "crop_pumpkin_crate.glb")


def build_dragon_egg_nest():
    bpy.ops.wm.read_factory_settings(use_empty=True)
    m, _, mgl, _ = make_mats()
    bpy.ops.mesh.primitive_torus_add(major_radius=0.32, minor_radius=0.11, major_segments=14, minor_segments=6, location=(0, 0, 0.10))
    nest = bpy.context.active_object
    nest.scale = (1.08, 1.08, 0.82)
    bpy.ops.object.transform_apply(location=False, rotation=False, scale=True)
    ru.assign_uv_swatch(nest, "rope_tan", PUV)
    ru.set_flat_shading(nest, True)
    nest.data.materials.append(m)
    parts = [
        nest,
        add_cyl("NestBed", 0.28, 0.24, 0.08, 12, (0, 0, 0.05), sw="hinoki_dark", mat=m),
        add_sph("Egg", 0.26, (0, 0, 0.35), (0.86, 0.86, 1.22), seg=12, ring=8, sw="water_hotspring", mat=mgl, flat=True),
    ]
    # Stylized golden scale diamond patches hugging egg sides
    for i in range(6):
        ang = (2 * math.pi * i) / 6.0
        parts.append(add_sph(f"Scale_{i}", 0.075, (math.cos(ang) * 0.20, math.sin(ang) * 0.20, 0.30 + (i % 2) * 0.12),
                             (0.65, 0.65, 0.95), seg=6, ring=5, sw="pure_gold", mat=m, flat=True))
    return join_ground_export(parts, "DragonEggNest", "dragon_egg_nest.glb")


def save_and_render(specs):
    bpy.ops.wm.read_factory_settings(use_empty=True)
    scene = bpy.context.scene
    ru.configure_cycles_cpu(scene, width=1440, height=620, samples=36, transparent=False)
    ru.setup_cozy_world_and_lights(scene, bg_color=(0.94, 0.91, 0.86, 1.0), world_strength=0.66)
    ru.add_studio_floor(scene, z=0.0, size=24.0, color=(0.86, 0.82, 0.74, 1.0))
    all_meshes = []
    for i, (p, _) in enumerate(specs):
        col, row = i % 5, i // 5
        before = set(bpy.data.objects)
        bpy.ops.import_scene.gltf(filepath=str(p))
        new_objs = [o for o in bpy.data.objects if o not in before]
        holder = bpy.data.objects.new(f"Place_{p.stem}", None)
        scene.collection.objects.link(holder)
        holder.location = ((col - 2) * 1.45, (0.5 - row) * 1.65, 0.0)
        for o in new_objs:
            if o.parent not in new_objs:
                o.parent = holder
            if o.type == 'MESH':
                all_meshes.append(o)
    ru.setup_25d_camera(scene, all_meshes, azimuth_deg=26.0, elevation_deg=30.0, padding=1.18, ortho=True)
    ru.save_packed_blend(OUT_BLEND)

    tiles = []
    for idx, (path, label) in enumerate(specs):
        bpy.ops.wm.read_factory_settings(use_empty=True)
        scene = bpy.context.scene
        ru.configure_cycles_cpu(scene, width=360, height=340, samples=36, transparent=False)
        ru.setup_cozy_world_and_lights(scene, bg_color=(0.94, 0.91, 0.86, 1.0), world_strength=0.68)
        ru.add_studio_floor(scene, z=0.0, size=10.0, color=(0.86, 0.82, 0.74, 1.0))
        bpy.ops.import_scene.gltf(filepath=str(path))
        meshes = [o for o in bpy.data.objects if o.type == 'MESH' and o.name != 'StudioFloor']
        bpy.context.view_layer.update()
        ru.setup_25d_camera(scene, meshes, azimuth_deg=28.0, elevation_deg=26.0, padding=1.30, ortho=True)
        fp = TMP_DIR / f"prd_{idx}.png"
        scene.render.filepath = str(fp)
        bpy.ops.render.render(write_still=True)
        tiles.append((fp, label))

    W, H = 1860, 860
    canvas = Image.new("RGB", (W, H), (48, 39, 34))
    draw = ImageDraw.Draw(canvas)
    f_title = ru.load_pil_font(28, bold=True)
    f_lbl = ru.load_pil_font(16, bold=True)
    draw.text((28, 18), "Wave 2 Pack C — 10 Shop Products, Dishes & Gathered Materials (GLB + products_pack.blend)", fill=(252, 238, 208), font=f_title)
    for i, (fp, label) in enumerate(tiles):
        col, row = i % 5, i // 5
        im = Image.open(fp).convert("RGB").resize((348, 330), Image.LANCZOS)
        x0 = 22 + col * 366
        y0 = 70 + row * 384
        draw.rounded_rectangle([x0, y0, x0 + 356, y0 + 368], radius=14, fill=(238, 229, 214), outline=(176, 140, 96), width=3)
        canvas.paste(im, (x0 + 4, y0 + 4))
        draw.rectangle([x0 + 8, y0 + 334, x0 + 348, y0 + 362], fill=(70, 54, 44))
        tw = draw.textlength(label, font=f_lbl)
        draw.text((x0 + 178 - tw / 2, y0 + 339), label, fill=(250, 234, 198), font=f_lbl)
    canvas.save(OUT_PREV)
    print(f"Saved showcase -> {OUT_PREV}")


if __name__ == "__main__":
    specs = [
        (build_potion_heal(), "Heal Potion"),
        (build_potion_mana(), "Mana Elixir"),
        (build_bread_basket(), "Bread Loaf Basket"),
        (build_hot_stew_pot(), "Hot Stew Pot"),
        (build_cheese_wheel(), "Cheese Wheel"),
        (build_timber_bundle(), "Timber Bundle"),
        (build_ore_ingot_stack(), "Ore Ingot Stack"),
        (build_herb_bundle(), "Herb Bundle"),
        (build_crop_pumpkin_crate(), "Pumpkin Harvest Crate"),
        (build_dragon_egg_nest(), "Dragon Egg Nest"),
    ]
    save_and_render(specs)
