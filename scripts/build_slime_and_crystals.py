"""Build cozy KayKit-style low-poly monsters & gathering crystal nodes:
1. models/monsters/slime_water.glb (with looping squish-bounce animation)
2. models/monsters/slime_black_crystal.glb (Chapter 1 corrupted crystal slime + bounce anim)
3. models/props/black_crystal_node.glb (mining node)
4. models/props/mana_crystal_node.glb (cyan mana gathering node)
5. blend/slimes_and_crystals.blend (all 4 assets arranged side-by-side, packed & compressed)
6. previews/02_slimes_and_crystals_25d.png (4-up studio showcase)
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

OUT_DIR_MON = BASE_DIR / "models" / "monsters"
OUT_DIR_PROPS = BASE_DIR / "models" / "props"
OUT_BLEND = BASE_DIR / "blend" / "slimes_and_crystals.blend"
TMP_DIR = BASE_DIR / "previews" / "_tmp_slimes"
OUT_PREV = BASE_DIR / "previews" / "02_slimes_and_crystals_25d.png"
for d in (OUT_DIR_MON, OUT_DIR_PROPS, OUT_BLEND.parent, TMP_DIR):
    d.mkdir(parents=True, exist_ok=True)

with open(PALETTE_UV_JSON, "r", encoding="utf-8") as f:
    PUV = json.load(f)


def join_and_origin_bottom(objs, name):
    bpy.ops.object.select_all(action='DESELECT')
    for o in objs:
        o.select_set(True)
    bpy.context.view_layer.objects.active = objs[0]
    bpy.ops.object.join()
    joined = bpy.context.active_object
    joined.name = name
    bpy.context.view_layer.update()
    pts = [joined.matrix_world @ v.co for v in joined.data.vertices]
    min_z = min(p.z for p in pts)
    if abs(min_z) > 1e-5:
        for v in joined.data.vertices:
            v.co.z -= min_z
        joined.data.update()
    joined.location = (0, 0, 0)
    return joined


def make_slime_body(name, body_swatch, mat, radius=0.46, height_scale=0.88):
    bpy.ops.mesh.primitive_uv_sphere_add(segments=14, ring_count=10, radius=radius, location=(0, 0, radius * 0.68))
    o = bpy.context.active_object
    o.name = name
    bm = bmesh.new()
    bm.from_mesh(o.data)
    for v in bm.verts:
        z_norm = v.co.z / radius
        if z_norm < -0.25:
            t = (-z_norm - 0.25) / 0.75
            v.co.z = -radius * (0.25 + t * 0.36)
            v.co.x *= 1.0 + 0.14 * (1 - t * 0.5)
            v.co.y *= 1.0 + 0.14 * (1 - t * 0.5)
        else:
            t = (z_norm + 0.25) / 1.25
            squash = 1.12 - 0.22 * (t ** 1.35)
            v.co.x *= squash
            v.co.y *= squash
            v.co.z *= height_scale
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces[:])
    bm.to_mesh(o.data)
    bm.free()
    min_z = min(v.co.z for v in o.data.vertices)
    for v in o.data.vertices:
        v.co.z -= min_z
    o.location = (0, 0, 0)
    o.data.update()
    ru.assign_uv_swatch(o, body_swatch, PUV)
    ru.set_flat_shading(o, False)
    o.data.materials.append(mat)
    return o


def add_sphere_part(name, r, loc, scale, rot, swatch, mat, seg=10, ring=7, flat=True):
    bpy.ops.mesh.primitive_uv_sphere_add(segments=seg, ring_count=ring, radius=r, location=loc, rotation=rot)
    o = bpy.context.active_object
    o.name = name
    o.scale = scale
    bpy.ops.object.transform_apply(location=False, rotation=False, scale=True)
    ru.assign_uv_swatch(o, swatch, PUV)
    ru.set_flat_shading(o, flat)
    o.data.materials.append(mat)
    return o


def add_crystal_prism(name, radius, height, loc, rot, swatch, mat, sides=6, taper=0.22, tip_ratio=0.28):
    bm = bmesh.new()
    base_h = height * (1.0 - tip_ratio)
    r_bot = radius
    r_mid = radius * (1.0 + taper * 0.6)
    ring_bot, ring_mid = [], []
    for i in range(sides):
        ang = (2 * math.pi * i) / sides
        ring_bot.append(bm.verts.new((math.cos(ang) * r_bot, math.sin(ang) * r_bot, 0.0)))
        ring_mid.append(bm.verts.new((math.cos(ang) * r_mid, math.sin(ang) * r_mid, base_h)))
    tip = bm.verts.new((0.0, 0.0, height))
    bm.faces.new(list(reversed(ring_bot)))
    for i in range(sides):
        ni = (i + 1) % sides
        bm.faces.new([ring_bot[i], ring_bot[ni], ring_mid[ni], ring_mid[i]])
        bm.faces.new([ring_mid[i], ring_mid[ni], tip])
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces[:])
    mesh = bpy.data.meshes.new(name)
    bm.to_mesh(mesh)
    bm.free()
    o = bpy.data.objects.new(name, mesh)
    bpy.context.scene.collection.objects.link(o)
    o.location = loc
    o.rotation_euler = rot
    ru.assign_uv_swatch(o, swatch, PUV)
    ru.set_flat_shading(o, True)
    o.data.materials.append(mat)
    return o


def add_squish_bounce_animation(obj, act_name="Idle_Bounce"):
    scene = bpy.context.scene
    scene.render.fps = 24
    scene.frame_start = 0
    scene.frame_end = 24
    if obj.animation_data is None:
        obj.animation_data_create()
    act = bpy.data.actions.new(act_name)
    obj.animation_data.action = act
    keys = [
        (0,  (0, 0, 0.0),  (1.00, 1.00, 1.00)),
        (6,  (0, 0, 0.0),  (1.10, 1.10, 0.84)),
        (12, (0, 0, 0.14), (0.90, 0.90, 1.16)),
        (18, (0, 0, 0.0),  (1.08, 1.08, 0.88)),
        (24, (0, 0, 0.0),  (1.00, 1.00, 1.00)),
    ]
    for f, loc, sc in keys:
        scene.frame_set(f)
        obj.location = loc
        obj.scale = sc
        obj.keyframe_insert(data_path="location", frame=f)
        obj.keyframe_insert(data_path="scale", frame=f)
    scene.frame_set(0)


def build_slime_water():
    bpy.ops.wm.read_factory_settings(use_empty=True)
    slime_mat = ru.make_palette_material("slime_water_mat", PALETTE_PNG, roughness=0.22, specular=0.65, alpha=0.95)
    acc_mat = ru.make_palette_material("slime_acc_mat", PALETTE_PNG, roughness=0.62, specular=0.25)
    body = make_slime_body("SlimeWaterBody", "slime_aqua", slime_mat, radius=0.45, height_scale=0.86)
    parts = [body]
    for side in (-1, 1):
        parts.append(add_sphere_part(f"Eye_{side}", 0.064, (side * 0.16, -0.43, 0.34), (0.95, 0.55, 1.15), (0, 0, 0), "eye_dark", acc_mat, flat=False))
        parts.append(add_sphere_part(f"Spec_{side}", 0.025, (side * 0.142, -0.465, 0.378), (1.0, 0.6, 1.0), (0, 0, 0), "eye_white", acc_mat, flat=False))
        parts.append(add_sphere_part(f"Cheek_{side}", 0.052, (side * 0.255, -0.39, 0.27), (1.3, 0.45, 0.72), (0, 0, math.radians(side * 25)), "cheek_pink", acc_mat, flat=False))
    for ix, iz in ((-0.05, 0.275), (0.0, 0.258), (0.05, 0.275)):
        parts.append(add_sphere_part(f"Smile_{ix}", 0.018, (ix, -0.445, iz), (1.2, 0.5, 0.8), (0, 0, 0), "eye_dark", acc_mat, flat=False))
    bpy.ops.mesh.primitive_cylinder_add(vertices=6, radius=0.022, depth=0.14, location=(0.0, 0.02, 0.72), rotation=(math.radians(8), 0, 0))
    stem = bpy.context.active_object
    ru.assign_uv_swatch(stem, "sprout_dk", PUV)
    ru.set_flat_shading(stem, True)
    stem.data.materials.append(acc_mat)
    parts.append(stem)
    parts.append(add_sphere_part("Leaf1", 0.085, (-0.085, 0.02, 0.79), (1.35, 0.72, 0.32), (0, math.radians(-28), 0), "sprout_green", acc_mat, seg=8, ring=6))
    parts.append(add_sphere_part("Leaf2", 0.075, (0.08, 0.03, 0.78), (1.25, 0.68, 0.30), (0, math.radians(26), math.radians(15)), "sprout_green", acc_mat, seg=8, ring=6))
    slime = join_and_origin_bottom(parts, "Slime_Water")
    add_squish_bounce_animation(slime, "Slime_Water_Idle")
    bpy.ops.file.pack_all()
    out = OUT_DIR_MON / "slime_water.glb"
    bpy.ops.export_scene.gltf(filepath=str(out), export_format='GLB', export_yup=True, export_animations=True, export_materials='EXPORT')
    print(f"Exported {out}")
    return out


def build_slime_black_crystal():
    bpy.ops.wm.read_factory_settings(use_empty=True)
    slime_mat = ru.make_palette_material("slime_corrupt_mat", PALETTE_PNG, roughness=0.30, specular=0.58)
    crys_mat = ru.make_palette_material("corrupt_crys_mat", PALETTE_PNG, roughness=0.18, metallic=0.18, specular=0.75)
    glow_mat = ru.make_palette_material("corrupt_glow_mat", PALETTE_PNG, roughness=0.15, emission_strength=2.2)
    acc_mat = ru.make_palette_material("slime_c_acc_mat", PALETTE_PNG, roughness=0.65)
    body = make_slime_body("SlimeCorruptBody", "slime_corrupt", slime_mat, radius=0.47, height_scale=0.90)
    parts = [body]
    for side in (-1, 1):
        parts.append(add_sphere_part(f"Eye_{side}", 0.068, (side * 0.165, -0.44, 0.35), (1.0, 0.55, 1.0), (0, 0, 0), "crystal_mag_glow", glow_mat, flat=False))
        parts.append(add_sphere_part(f"Brow_{side}", 0.042, (side * 0.16, -0.448, 0.425), (1.9, 0.45, 0.45), (0, math.radians(-side * 24), 0), "crystal_obsidian", acc_mat, flat=True))
    crystal_specs = [
        ((0.0, 0.12, 0.62), (math.radians(-22), math.radians(10), 0.1), 0.11, 0.48, "crystal_obsidian", crys_mat),
        ((-0.24, 0.18, 0.44), (math.radians(-30), math.radians(-38), 0.3), 0.09, 0.38, "crystal_purple", crys_mat),
        ((0.25, 0.16, 0.45), (math.radians(-26), math.radians(34), -0.2), 0.085, 0.36, "crystal_magenta", glow_mat),
        ((0.06, 0.31, 0.28), (math.radians(-52), math.radians(14), 0.4), 0.075, 0.30, "crystal_obsidian", crys_mat),
    ]
    for idx, (loc, rot, r, h, sw, m) in enumerate(crystal_specs):
        parts.append(add_crystal_prism(f"Shard_{idx}", r, h, loc, rot, sw, m, sides=6, taper=0.18))
    slime = join_and_origin_bottom(parts, "Slime_BlackCrystal")
    add_squish_bounce_animation(slime, "Slime_BlackCrystal_Idle")
    bpy.ops.file.pack_all()
    out = OUT_DIR_MON / "slime_black_crystal.glb"
    bpy.ops.export_scene.gltf(filepath=str(out), export_format='GLB', export_yup=True, export_animations=True, export_materials='EXPORT')
    print(f"Exported {out}")
    return out


def build_crystal_node(filename, obj_name, stone_sw, main_sw, sec_sw, glow_sw, glow_strength=1.8):
    bpy.ops.wm.read_factory_settings(use_empty=True)
    stone_mat = ru.make_palette_material("node_stone_mat", PALETTE_PNG, roughness=0.86, specular=0.18)
    crys_mat = ru.make_palette_material("node_crys_mat", PALETTE_PNG, roughness=0.20, metallic=0.15, specular=0.78)
    glow_mat = ru.make_palette_material("node_glow_mat", PALETTE_PNG, roughness=0.15, emission_strength=glow_strength)
    parts = []
    rocks = [
        ((0.0, 0.0, 0.14), (0.68, 0.62, 0.28), 0.5, stone_sw),
        ((-0.34, 0.18, 0.11), (0.36, 0.32, 0.22), 0.2, "stone_dark"),
        ((0.36, -0.16, 0.10), (0.32, 0.30, 0.20), -0.4, "moss_green"),
        ((-0.14, -0.34, 0.09), (0.28, 0.24, 0.17), 0.9, "moss_green"),
    ]
    for idx, (loc, sc, rz, sw) in enumerate(rocks):
        bpy.ops.mesh.primitive_ico_sphere_add(subdivisions=1, radius=1.0, location=loc)
        r = bpy.context.active_object
        r.scale = sc
        r.rotation_euler = (0, 0, rz)
        bpy.ops.object.transform_apply(location=False, rotation=True, scale=True)
        for v in r.data.vertices:
            if v.co.z < -0.02:
                v.co.z *= 0.25
        r.data.update()
        ru.assign_uv_swatch(r, sw, PUV)
        ru.set_flat_shading(r, True)
        r.data.materials.append(stone_mat)
        parts.append(r)
    spires = [
        ((0.0, 0.02, 0.22),   (math.radians(6), math.radians(-8), 0.2),    0.20, 1.18, main_sw, crys_mat),
        ((-0.24, -0.08, 0.19),(math.radians(18), math.radians(-28), 0.6),  0.15, 0.84, glow_sw, glow_mat),
        ((0.26, 0.08, 0.18),  (math.radians(-14), math.radians(30), -0.4), 0.14, 0.78, sec_sw,  crys_mat),
        ((0.08, -0.24, 0.17), (math.radians(32), math.radians(14), 0.1),   0.12, 0.62, glow_sw, glow_mat),
        ((-0.14, 0.24, 0.18), (math.radians(-26), math.radians(-18), 0.8), 0.13, 0.70, sec_sw,  crys_mat),
    ]
    for idx, (loc, rot, rad, h, sw, m) in enumerate(spires):
        parts.append(add_crystal_prism(f"Spire_{idx}", rad, h, loc, rot, sw, m, sides=6, taper=0.16, tip_ratio=0.30))
    node = join_and_origin_bottom(parts, obj_name)
    bpy.ops.file.pack_all()
    out = OUT_DIR_PROPS / filename
    bpy.ops.export_scene.gltf(filepath=str(out), export_format='GLB', export_yup=True, export_materials='EXPORT')
    print(f"Exported {out}")
    return out


def save_combined_blend(paths):
    bpy.ops.wm.read_factory_settings(use_empty=True)
    scene = bpy.context.scene
    ru.configure_cycles_cpu(scene, width=1280, height=640, samples=44, transparent=False)
    ru.setup_cozy_world_and_lights(scene, bg_color=(0.94, 0.91, 0.86, 1.0), world_strength=0.62)
    ru.add_studio_floor(scene, z=0.0, size=18.0, color=(0.86, 0.82, 0.76, 1.0))
    xs = [-2.4, -0.8, 0.8, 2.4]
    all_meshes = []
    for x, p in zip(xs, paths):
        before = set(bpy.data.objects)
        bpy.ops.import_scene.gltf(filepath=str(p))
        new_objs = [o for o in bpy.data.objects if o not in before]
        holder = bpy.data.objects.new(f"Place_{Path(p).stem}", None)
        scene.collection.objects.link(holder)
        holder.location = (x, 0.0, 0.0)
        for o in new_objs:
            if o.parent not in new_objs:
                o.parent = holder
            if o.type == 'MESH':
                all_meshes.append(o)
    ru.setup_25d_camera(scene, all_meshes, azimuth_deg=24.0, elevation_deg=26.0, padding=1.22, ortho=True)
    ru.save_packed_blend(OUT_BLEND)


def render_showcase(glb_specs):
    tiles = []
    for idx, (path, label, az, el) in enumerate(glb_specs):
        bpy.ops.wm.read_factory_settings(use_empty=True)
        scene = bpy.context.scene
        ru.configure_cycles_cpu(scene, width=540, height=480, samples=44, transparent=False)
        ru.setup_cozy_world_and_lights(scene, bg_color=(0.94, 0.91, 0.86, 1.0), world_strength=0.62,
                                       key_energy=3.0, fill_energy=1.05, rim_energy=1.35)
        ru.add_studio_floor(scene, z=0.0, size=14.0, color=(0.86, 0.82, 0.76, 1.0))
        bpy.ops.import_scene.gltf(filepath=str(path))
        meshes = [o for o in bpy.data.objects if o.type == 'MESH' and o.name != 'StudioFloor']
        scene.frame_set(0)
        bpy.context.view_layer.update()
        ru.setup_25d_camera(scene, meshes, azimuth_deg=az, elevation_deg=el, padding=1.32, ortho=True)
        fp = TMP_DIR / f"item_{idx}.png"
        scene.render.filepath = str(fp)
        bpy.ops.render.render(write_still=True)
        tiles.append((fp, label))

    header_h = 68
    final = Image.new("RGB", (2160, 1188), (48, 39, 34))
    draw = ImageDraw.Draw(final)
    f_title = ru.load_pil_font(32, bold=True)
    f_lbl = ru.load_pil_font(22, bold=True)
    draw.text((34, 18), "2.5D Low-Poly Monsters & Gathering Crystal Nodes (Self-Contained GLB + Palette Atlas)", fill=(250, 236, 206), font=f_title)
    for idx, (fp, label) in enumerate(tiles):
        col = idx % 2
        row = idx // 2
        src = Image.open(fp).convert("RGB")
        sc = 480 / src.height
        nw = int(src.width * sc)
        src_r = src.resize((nw, 480), Image.LANCZOS)
        x0 = col * 1080 + 20
        y0 = header_h + row * 560 + 10
        draw.rounded_rectangle([x0, y0, x0 + 1040, y0 + 536], radius=16, fill=(238, 229, 214), outline=(176, 140, 96), width=3)
        final.paste(src_r, (x0 + (1040 - nw) // 2, y0 + 8))
        draw.rectangle([x0 + 10, y0 + 490, x0 + 1030, y0 + 528], fill=(70, 54, 44))
        tw = draw.textlength(label, font=f_lbl)
        draw.text((x0 + 520 - tw / 2, y0 + 497), label, fill=(248, 232, 198), font=f_lbl)
    final.save(OUT_PREV)
    print(f"Saved showcase -> {OUT_PREV}")


if __name__ == "__main__":
    p1 = OUT_DIR_MON / "slime_water.glb"
    p2 = OUT_DIR_MON / "slime_black_crystal.glb"
    p3 = OUT_DIR_PROPS / "black_crystal_node.glb"
    p4 = OUT_DIR_PROPS / "mana_crystal_node.glb"
    blend_only = "--blend-only" in sys.argv
    if not blend_only or not all(p.exists() for p in (p1, p2, p3, p4)):
        p1 = build_slime_water()
        p2 = build_slime_black_crystal()
        p3 = build_crystal_node("black_crystal_node.glb", "BlackCrystalNode", "stone_dark", "crystal_obsidian", "crystal_purple", "crystal_magenta", glow_strength=2.2)
        p4 = build_crystal_node("mana_crystal_node.glb", "ManaCrystalNode", "stone_mid", "mana_cyan", "mana_teal", "mana_glow", glow_strength=1.6)
    save_combined_blend([p1, p2, p3, p4])
    if not blend_only:
        render_showcase([
            (p1, "Slime (Water / Cozy) — Idle Bounce Anim", 26.0, 26.0),
            (p2, "Slime (Black Crystal / Ch.1 Corrupted) — Idle Bounce Anim", 32.0, 28.0),
            (p3, "Black Crystal Gathering Node (Mining / Story)", 34.0, 28.0),
            (p4, "Mana Crystal Gathering Node (Strategy Resource)", 38.0, 28.0),
        ])
