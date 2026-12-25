"""Build Wave 2 Pack B — 8 KayKit-style stylized low-poly Weapons (grip origin at (0,0,0) for clean Bevy hand-bone attachment):
1. models/weapons/bow_hunter.glb
2. models/weapons/bow_mana_evolved.glb
3. models/weapons/spear_guard.glb
4. models/weapons/warhammer_forge.glb
5. models/weapons/staff_nature_heal.glb
6. models/weapons/sword_black_crystal.glb
7. models/weapons/shield_oak_crest.glb
8. models/weapons/axe_woodcutter.glb
Also saves blend/weapons_pack.blend and renders previews/06_weapons_pack_25d.png.
"""
import json
import math
from pathlib import Path
import sys

import bmesh
import bpy
from mathutils import Vector
from PIL import Image, ImageDraw

BASE_DIR = Path(__file__).resolve().parent.parent
sys.path.insert(0, str(BASE_DIR / "scripts"))
import render_utils as ru

PALETTE_PNG = BASE_DIR / "textures" / "three_realms_palette.png"
PALETTE_UV_JSON = BASE_DIR / "textures" / "three_realms_palette_uv.json"
OUT_DIR = BASE_DIR / "models" / "weapons"
OUT_BLEND = BASE_DIR / "blend" / "weapons_pack.blend"
OUT_PREV = BASE_DIR / "previews" / "06_weapons_pack_25d.png"
TMP_DIR = BASE_DIR / "previews" / "_tmp_weapons"
for d in (OUT_DIR, OUT_BLEND.parent, TMP_DIR):
    d.mkdir(parents=True, exist_ok=True)

with open(PALETTE_UV_JSON, "r", encoding="utf-8") as f:
    PUV = json.load(f)


def make_mats():
    return (
        ru.make_palette_material("wpn_wood_mat", PALETTE_PNG, roughness=0.72, specular=0.24),
        ru.make_palette_material("wpn_metal_mat", PALETTE_PNG, roughness=0.28, metallic=0.80, specular=0.68),
        ru.make_palette_material("wpn_glow_mat", PALETTE_PNG, roughness=0.16, emission_strength=2.4),
    )


def add_box(name, size, loc, rot=(0, 0, 0), sw="iron_metal", mat=None, bevel=0.012):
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


def add_cyl(name, r1, r2, depth, verts, loc, rot=(0, 0, 0), sw="hinoki_dark", mat=None):
    bpy.ops.mesh.primitive_cone_add(vertices=verts, radius1=r1, radius2=r2, depth=depth, location=loc, rotation=rot)
    o = bpy.context.active_object
    o.name = name
    ru.assign_uv_swatch(o, sw, PUV)
    ru.set_flat_shading(o, True)
    o.data.materials.append(mat)
    return o


def add_crystal(name, r, h, loc, rot, sw, mat):
    bm = bmesh.new()
    bh = h * 0.68
    bot = [bm.verts.new((math.cos(2 * math.pi * i / 6) * r, math.sin(2 * math.pi * i / 6) * r, -h * 0.25)) for i in range(6)]
    mid = [bm.verts.new((math.cos(2 * math.pi * i / 6) * r * 1.15, math.sin(2 * math.pi * i / 6) * r * 1.15, bh * 0.45)) for i in range(6)]
    tip = bm.verts.new((0, 0, h * 0.75))
    bm.faces.new(list(reversed(bot)))
    for i in range(6):
        ni = (i + 1) % 6
        bm.faces.new([bot[i], bot[ni], mid[ni], mid[i]])
        bm.faces.new([mid[i], mid[ni], tip])
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces[:])
    me = bpy.data.meshes.new(name)
    bm.to_mesh(me)
    bm.free()
    o = bpy.data.objects.new(name, me)
    bpy.context.scene.collection.objects.link(o)
    o.location = loc
    o.rotation_euler = rot
    ru.assign_uv_swatch(o, sw, PUV)
    ru.set_flat_shading(o, True)
    o.data.materials.append(mat)
    return o


def join_and_export(parts, name, out_file):
    bpy.ops.object.select_all(action='DESELECT')
    for p in parts:
        p.select_set(True)
    bpy.context.view_layer.objects.active = parts[0]
    bpy.ops.object.join()
    obj = bpy.context.active_object
    obj.name = name
    bpy.ops.file.pack_all()
    bpy.ops.export_scene.gltf(filepath=str(out_file), export_format='GLB', export_yup=True, export_materials='EXPORT')
    print(f"Exported weapon -> {out_file}")
    return out_file


def build_bow(evolved=False):
    bpy.ops.wm.read_factory_settings(use_empty=True)
    mw, mm, mg = make_mats()
    wood_sw = "cloth_cream" if evolved else "hinoki_mid"
    tip_sw = "pure_gold" if evolved else "leather_brown"
    # Curved laminated bow limbs built from angled segments around grip at (0,0,0)
    parts = [
        add_box("Grip", (0.09, 0.08, 0.28), (0.0, 0.0, 0.0), sw="leather_brown", mat=mw, bevel=0.015),
    ]
    pts = [(0.0, 0.0, 0.0), (-0.06, 0.0, 0.24), (-0.18, 0.0, 0.48), (-0.34, 0.0, 0.68), (-0.28, 0.0, 0.84)]
    for side in (-1, 1):
        for i in range(len(pts) - 1):
            p0 = Vector((pts[i][0], 0.0, pts[i][2] * side))
            p1 = Vector((pts[i + 1][0], 0.0, pts[i + 1][2] * side))
            d = p1 - p0
            mid = (p0 + p1) * 0.5
            q = d.normalized().to_track_quat('Z', 'Y')
            t = i / (len(pts) - 2)
            rad_x = 0.048 * (1 - 0.35 * t)
            sw = tip_sw if i == len(pts) - 2 else wood_sw
            mat = mm if (evolved and i == len(pts) - 2) else mw
            parts.append(add_box(f"Limb_{side}_{i}", (rad_x * 2, 0.065 * (1 - 0.25 * t), d.length * 1.15), mid, rot=q.to_euler(), sw=sw, mat=mat, bevel=0.01))
    # Bowstring connecting upper & lower tips
    parts.append(add_cyl("String", 0.010, 0.010, 1.66, 6, (-0.28, 0.0, 0.0), sw="mana_glow" if evolved else "towel_cream", mat=mg if evolved else mw))
    if evolved:
        # Glowing cyan mana crystal centerpiece & golden riser guard
        parts.append(add_box("GuardF", (0.14, 0.12, 0.12), (0.08, 0.0, 0.0), sw="pure_gold", mat=mm, bevel=0.015))
        parts.append(add_crystal("CoreCrystal", 0.065, 0.28, (0.16, 0.0, 0.0), (0, math.radians(90), 0), "mana_glow", mg))
    out = OUT_DIR / ("bow_mana_evolved.glb" if evolved else "bow_hunter.glb")
    return join_and_export(parts, "BowManaEvolved" if evolved else "BowHunter", out)


def build_spear_guard():
    bpy.ops.wm.read_factory_settings(use_empty=True)
    mw, mm, _ = make_mats()
    parts = [
        add_cyl("Shaft", 0.036, 0.036, 2.05, 8, (0, 0, 0.42), sw="hinoki_dark", mat=mw),
        add_cyl("ButtCap", 0.042, 0.018, 0.14, 8, (0, 0, -0.62), sw="bronze_metal", mat=mm),
        add_cyl("Collar", 0.056, 0.046, 0.16, 8, (0, 0, 1.44), sw="bronze_metal", mat=mm),
        add_box("CrossGuard", (0.24, 0.075, 0.065), (0, 0, 1.48), sw="bronze_metal", mat=mm, bevel=0.012),
        add_cone("Blade", 0.11, 0.012, 0.56, 4, (0, 0, 1.79), rot=(0, 0, math.radians(45)), sw="iron_metal", mat=mm),
        add_cyl("Tassel", 0.065, 0.095, 0.22, 8, (0, 0, 1.28), sw="scarf_burgundy", mat=mw),
    ]
    bpy.context.view_layer.objects.active = parts[-2]
    return join_and_export(parts, "SpearGuard", OUT_DIR / "spear_guard.glb")


def add_cone(name, r1, r2, depth, verts, loc, rot=(0, 0, 0), sw="iron_metal", mat=None):
    return add_cyl(name, r1, r2, depth, verts, loc, rot, sw, mat)


def build_warhammer_forge():
    bpy.ops.wm.read_factory_settings(use_empty=True)
    mw, mm, _ = make_mats()
    parts = [
        add_cyl("Haft", 0.045, 0.040, 1.55, 8, (0, 0, 0.42), sw="hinoki_dark", mat=mw),
        add_cyl("GripWrap", 0.052, 0.052, 0.34, 8, (0, 0, 0.0), sw="leather_brown", mat=mw),
        add_cyl("Pommel", 0.068, 0.048, 0.12, 8, (0, 0, -0.38), sw="bronze_metal", mat=mm),
        add_box("HeadBlock", (0.58, 0.32, 0.32), (0.04, 0, 1.06), sw="iron_metal", mat=mm, bevel=0.032),
        add_box("CapF", (0.09, 0.37, 0.37), (0.34, 0, 1.06), sw="bronze_metal", mat=mm, bevel=0.025),
        add_box("CapB", (0.09, 0.34, 0.34), (-0.25, 0, 1.06), sw="bronze_metal", mat=mm, bevel=0.02),
        add_cyl("SpikeBack", 0.09, 0.015, 0.24, 4, (-0.38, 0, 1.06), rot=(0, math.radians(-90), math.radians(45)), sw="iron_metal", mat=mm),
        add_box("CollarTop", (0.14, 0.14, 0.10), (0, 0, 1.25), sw="bronze_metal", mat=mm, bevel=0.015),
    ]
    return join_and_export(parts, "WarhammerForge", OUT_DIR / "warhammer_forge.glb")


def build_staff_nature_heal():
    bpy.ops.wm.read_factory_settings(use_empty=True)
    mw, mm, mg = make_mats()
    parts = [
        add_cyl("ShaftLow", 0.040, 0.038, 1.15, 8, (0, 0, 0.12), sw="wood_bark", mat=mw),
        add_cyl("ShaftHigh", 0.038, 0.046, 0.72, 8, (0.03, 0, 0.98), rot=(0, math.radians(6), 0), sw="wood_bark", mat=mw),
        add_cyl("Wrap", 0.050, 0.050, 0.28, 8, (0, 0, 0.0), sw="cloth_green", mat=mw),
        # Gnarled cradle prongs holding glowing emerald-aqua mana orb
        add_box("ProngL", (0.06, 0.06, 0.38), (-0.11, 0, 1.44), rot=(0, math.radians(-28), 0), sw="wood_bark", mat=mw, bevel=0.014),
        add_box("ProngR", (0.06, 0.06, 0.42), (0.15, 0, 1.46), rot=(0, math.radians(24), 0), sw="wood_bark", mat=mw, bevel=0.014),
        add_box("GoldBand", (0.12, 0.12, 0.08), (0.05, 0, 1.30), sw="pure_gold", mat=mm, bevel=0.014),
    ]
    bpy.ops.mesh.primitive_ico_sphere_add(subdivisions=2, radius=0.145, location=(0.03, 0, 1.54))
    orb = bpy.context.active_object
    ru.assign_uv_swatch(orb, "mana_glow", PUV)
    ru.set_flat_shading(orb, False)
    orb.data.materials.append(mg)
    parts.append(orb)
    # Two cute sprout leaves on staff neck
    for sx, rx, rz in ((-0.12, 0.5, 0.4), (0.14, -0.5, -0.3)):
        bpy.ops.mesh.primitive_uv_sphere_add(segments=8, ring_count=6, radius=0.085, location=(sx, 0, 1.24))
        lf = bpy.context.active_object
        lf.scale = (1.3, 0.65, 0.32)
        lf.rotation_euler = (0, rx, rz)
        bpy.ops.object.transform_apply(location=False, rotation=True, scale=True)
        ru.assign_uv_swatch(lf, "sprout_green", PUV)
        ru.set_flat_shading(lf, True)
        lf.data.materials.append(mw)
        parts.append(lf)
    return join_and_export(parts, "StaffNatureHeal", OUT_DIR / "staff_nature_heal.glb")


def build_sword_black_crystal():
    bpy.ops.wm.read_factory_settings(use_empty=True)
    mw, mm, mg = make_mats()
    parts = [
        add_cyl("Grip", 0.042, 0.042, 0.38, 8, (0, 0, 0.0), sw="shadow_charcoal", mat=mw),
        add_cyl("Pommel", 0.072, 0.072, 0.12, 6, (0, 0, -0.22), sw="crystal_purple", mat=mm),
        add_box("CrossGuard", (0.50, 0.13, 0.11), (0, 0, 0.22), sw="crystal_obsidian", mat=mm, bevel=0.018),
        add_box("BladeMain", (0.22, 0.065, 1.12), (0, 0, 0.80), sw="crystal_obsidian", mat=mm, bevel=0.018),
        add_box("BladeFuller", (0.09, 0.082, 0.84), (0, 0, 0.72), sw="crystal_magenta", mat=mg, bevel=0.012),
        add_cone("BladeTip", 0.14, 0.012, 0.36, 4, (0, 0, 1.50), rot=(0, 0, math.radians(45)), sw="crystal_obsidian", mat=mm),
        add_crystal("GuardShardL", 0.055, 0.24, (-0.24, 0, 0.28), (0, math.radians(-52), 0), "crystal_magenta", mg),
        add_crystal("GuardShardR", 0.055, 0.24, (0.24, 0, 0.28), (0, math.radians(52), 0), "crystal_magenta", mg),
    ]
    return join_and_export(parts, "SwordBlackCrystal", OUT_DIR / "sword_black_crystal.glb")


def build_shield_oak_crest():
    bpy.ops.wm.read_factory_settings(use_empty=True)
    mw, mm, _ = make_mats()
    # Chunky heater-shaped shield standing facing -Y
    bm = bmesh.new()
    outline = [(-0.38, 0.42), (0.38, 0.42), (0.38, 0.02), (0.28, -0.26), (0.0, -0.48), (-0.28, -0.26), (-0.38, 0.02)]
    back = [bm.verts.new((x, 0.06, z)) for x, z in outline]
    front = [bm.verts.new((x, -0.06, z)) for x, z in outline]
    bm.faces.new(front)
    bm.faces.new(list(reversed(back)))
    n = len(outline)
    for i in range(n):
        ni = (i + 1) % n
        bm.faces.new([back[i], back[ni], front[ni], front[i]])
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces[:])
    bmesh.ops.bevel(bm, geom=bm.edges[:], offset=0.022, segments=1, affect='EDGES', clamp_overlap=True)
    me = bpy.data.meshes.new("ShieldBody")
    bm.to_mesh(me)
    bm.free()
    body = bpy.data.objects.new("ShieldBody", me)
    bpy.context.scene.collection.objects.link(body)
    ru.assign_uv_swatch(body, "hinoki_mid", PUV)
    ru.set_flat_shading(body, True)
    body.data.materials.append(mw)
    parts = [
        body,
        add_box("RimTop", (0.80, 0.145, 0.09), (0, 0, 0.40), sw="bronze_metal", mat=mm, bevel=0.015),
        add_box("CrestCrossV", (0.10, 0.16, 0.62), (0, -0.01, 0.04), sw="pure_gold", mat=mm, bevel=0.012),
        add_box("CrestCrossH", (0.50, 0.16, 0.10), (0, -0.01, 0.12), sw="pure_gold", mat=mm, bevel=0.012),
        add_cyl("Boss", 0.13, 0.08, 0.10, 8, (0, -0.09, 0.12), rot=(math.radians(90), 0, 0), sw="pure_gold", mat=mm),
        add_box("Handle", (0.06, 0.14, 0.24), (0, 0.13, 0.04), sw="leather_brown", mat=mw, bevel=0.01),
    ]
    return join_and_export(parts, "ShieldOakCrest", OUT_DIR / "shield_oak_crest.glb")


def build_axe_woodcutter():
    bpy.ops.wm.read_factory_settings(use_empty=True)
    mw, mm, _ = make_mats()
    parts = [
        add_cyl("Handle", 0.040, 0.036, 1.38, 8, (0, 0, 0.34), sw="hinoki_mid", mat=mw),
        add_cyl("Grip", 0.046, 0.046, 0.28, 8, (0, 0, 0.0), sw="leather_brown", mat=mw),
        add_box("HeadEye", (0.16, 0.12, 0.18), (0, 0, 0.88), sw="iron_metal", mat=mm, bevel=0.018),
        # Broad chopping axe blade (+X)
        add_box("AxeBlade", (0.32, 0.065, 0.28), (0.20, 0, 0.88), sw="iron_metal", mat=mm, bevel=0.016),
        add_box("AxeEdge", (0.06, 0.035, 0.34), (0.36, 0, 0.88), sw="stone_light", mat=mm, bevel=0.008),
        # Mining pick reverse spike (-X)
        add_cyl("PickSpike", 0.075, 0.012, 0.34, 4, (-0.23, 0, 0.88), rot=(0, math.radians(-98), math.radians(45)), sw="iron_metal", mat=mm),
    ]
    return join_and_export(parts, "AxeWoodcutter", OUT_DIR / "axe_woodcutter.glb")


def save_and_render(specs):
    bpy.ops.wm.read_factory_settings(use_empty=True)
    scene = bpy.context.scene
    ru.configure_cycles_cpu(scene, width=1440, height=580, samples=36, transparent=False)
    ru.setup_cozy_world_and_lights(scene, bg_color=(0.94, 0.91, 0.86, 1.0), world_strength=0.66)
    ru.add_studio_floor(scene, z=-0.75, size=24.0, color=(0.86, 0.82, 0.74, 1.0))
    all_meshes = []
    for i, (p, _) in enumerate(specs):
        before = set(bpy.data.objects)
        bpy.ops.import_scene.gltf(filepath=str(p))
        new_objs = [o for o in bpy.data.objects if o not in before]
        holder = bpy.data.objects.new(f"Place_{p.stem}", None)
        scene.collection.objects.link(holder)
        holder.location = ((i - 3.5) * 1.15, 0.0, 0.25)
        for o in new_objs:
            if o.parent not in new_objs:
                o.parent = holder
            if o.type == 'MESH':
                all_meshes.append(o)
    ru.setup_25d_camera(scene, all_meshes, azimuth_deg=14.0, elevation_deg=16.0, padding=1.18, ortho=True)
    ru.save_packed_blend(OUT_BLEND)

    tiles = []
    for idx, (path, label) in enumerate(specs):
        bpy.ops.wm.read_factory_settings(use_empty=True)
        scene = bpy.context.scene
        ru.configure_cycles_cpu(scene, width=400, height=400, samples=36, transparent=False)
        ru.setup_cozy_world_and_lights(scene, bg_color=(0.94, 0.91, 0.86, 1.0), world_strength=0.68)
        bpy.ops.import_scene.gltf(filepath=str(path))
        meshes = [o for o in bpy.data.objects if o.type == 'MESH']
        for m in meshes:
            m.rotation_euler = (0, math.radians(-18), math.radians(15))
        bpy.context.view_layer.update()
        ru.setup_25d_camera(scene, meshes, azimuth_deg=20.0, elevation_deg=16.0, padding=1.28, ortho=True)
        fp = TMP_DIR / f"wpn_{idx}.png"
        scene.render.filepath = str(fp)
        bpy.ops.render.render(write_still=True)
        tiles.append((fp, label))

    W, H = 1680, 960
    canvas = Image.new("RGB", (W, H), (48, 39, 34))
    draw = ImageDraw.Draw(canvas)
    f_title = ru.load_pil_font(28, bold=True)
    f_lbl = ru.load_pil_font(17, bold=True)
    draw.text((28, 18), "Wave 2 Pack B — 8 KayKit-Style Low-Poly Weapons (GLB + weapons_pack.blend)", fill=(252, 238, 208), font=f_title)
    for i, (fp, label) in enumerate(tiles):
        col, row = i % 4, i // 4
        im = Image.open(fp).convert("RGB").resize((392, 392), Image.LANCZOS)
        x0 = 24 + col * 412
        y0 = 70 + row * 438
        draw.rounded_rectangle([x0, y0, x0 + 400, y0 + 428], radius=14, fill=(238, 229, 214), outline=(176, 140, 96), width=3)
        canvas.paste(im, (x0 + 4, y0 + 4))
        draw.rectangle([x0 + 8, y0 + 392, x0 + 392, y0 + 422], fill=(70, 54, 44))
        tw = draw.textlength(label, font=f_lbl)
        draw.text((x0 + 200 - tw / 2, y0 + 398), label, fill=(250, 234, 198), font=f_lbl)
    canvas.save(OUT_PREV)
    print(f"Saved showcase -> {OUT_PREV}")


if __name__ == "__main__":
    specs = [
        (build_bow(False), "Hunter Bow (Base)"),
        (build_bow(True), "Mana Bow (Evolved)"),
        (build_spear_guard(), "Guard Spear"),
        (build_warhammer_forge(), "Forge Warhammer"),
        (build_staff_nature_heal(), "Nature Heal Staff"),
        (build_sword_black_crystal(), "Black Crystal Sword"),
        (build_shield_oak_crest(), "Oak Crest Shield"),
        (build_axe_woodcutter(), "Axe / Pick Multi-Tool"),
    ]
    save_and_render(specs)
