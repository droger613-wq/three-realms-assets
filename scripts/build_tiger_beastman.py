"""Build larger, broader-shouldered rigged Tiger Beastman (Baru / 巴魯) kitbashed onto KayKit Barbarian.glb CC0 skeleton.
Applies smooth REST-pose V-taper muscular reshaping + heroic Armature scale (1.16, 1.16, 1.18)
without applying scale to the animated Armature, preserving all 76 KayKit animations intact!

Outputs:
- blend/baru_tiger_beastman.blend (packed, compressed editable Blender source)
- models/characters/tiger_beastman_baru.glb (self-contained GLB with 76 animations)
- previews/01_tiger_beastman_comparison_25d.png (3-Body-Type comparison: Slim Lika vs Standard KayKit vs Big Broad Baru)
- sprites/tiger_beastman_walk_strip_25d.png (transparent RGBA 6-frame pose strip)
- previews/01b_tiger_beastman_anim_strip.png (labeled preview verifying rig lock across 6 animations)
"""
import json
import math
import os
from pathlib import Path
import sys

import bmesh
import bpy
from mathutils import Vector
from PIL import Image, ImageDraw

BASE_DIR = Path(__file__).resolve().parent.parent
KAYKIT_DIR = Path(os.environ.get("KAYKIT_DIR", str(BASE_DIR / "references" / "kaykit_adventures")))
sys.path.insert(0, str(BASE_DIR / "scripts"))
import render_utils as ru

BARB_GLB = KAYKIT_DIR / "addons/kaykit_character_pack_adventures/Characters/gltf/Barbarian.glb"
BARB_TEX = KAYKIT_DIR / "addons/kaykit_character_pack_adventures/Textures/barbarian_texture.png"
LIKA_GLB = BASE_DIR / "models" / "characters" / "female_lika_slim.glb"
TIGER_TEX = BASE_DIR / "textures" / "tiger_beastman_texture.png"
PALETTE_PNG = BASE_DIR / "textures" / "three_realms_palette.png"
PALETTE_UV_JSON = BASE_DIR / "textures" / "three_realms_palette_uv.json"

OUT_BLEND = BASE_DIR / "blend" / "baru_tiger_beastman.blend"
OUT_GLB = BASE_DIR / "models" / "characters" / "tiger_beastman_baru.glb"
OUT_CMP = BASE_DIR / "previews" / "01_tiger_beastman_comparison_25d.png"
OUT_STRIP_RGBA = BASE_DIR / "sprites" / "tiger_beastman_walk_strip_25d.png"
OUT_STRIP_PREV = BASE_DIR / "previews" / "01b_tiger_beastman_anim_strip.png"
TMP_DIR = BASE_DIR / "previews" / "_tmp_baru"
TMP_DIR.mkdir(parents=True, exist_ok=True)
OUT_GLB.parent.mkdir(parents=True, exist_ok=True)
OUT_STRIP_RGBA.parent.mkdir(parents=True, exist_ok=True)


def smooth_step(edge0, edge1, x):
    t = max(0.0, min(1.0, (x - edge0) / max(edge1 - edge0, 1e-6)))
    return t * t * (3.0 - 2.0 * t)


def make_tiger_texture():
    """Recolor KayKit's 8x4 block-gradient barbarian_texture.png into Baru's warm tiger/linen palette."""
    src = Image.open(BARB_TEX).convert("RGB")
    w, h = src.size
    cw, ch = w // 8, h // 4
    out = src.copy()
    draw = ImageDraw.Draw(out)

    def paint_cell(col, row, top_rgb, bot_rgb, stripes=False):
        x0, y0 = col * cw, row * ch
        for dy in range(ch):
            t = dy / max(ch - 1, 1)
            r = int(top_rgb[0] * (1 - t) + bot_rgb[0] * t)
            g = int(top_rgb[1] * (1 - t) + bot_rgb[1] * t)
            b = int(top_rgb[2] * (1 - t) + bot_rgb[2] * t)
            draw.line([(x0, y0 + dy), (x0 + cw - 1, y0 + dy)], fill=(r, g, b))
        if stripes:
            stripe_rgb = (54, 34, 24)
            for sy in (0.20, 0.48, 0.76):
                yy = y0 + int(sy * ch)
                draw.rectangle([x0 + 6, yy, x0 + cw - 18, yy + max(4, ch // 18)], fill=stripe_rgb)

    # Row 0
    paint_cell(0, 0, (242, 152, 62), (206, 108, 34), stripes=False)   # Skin -> warm orange tiger fur
    paint_cell(1, 0, (242, 188, 120), (222, 158, 92), stripes=False)  # Beard/brows -> warm golden-cream fur blend
    paint_cell(2, 0, (36, 24, 20), (20, 14, 12))                      # Eyes -> crisp dark espresso
    paint_cell(3, 0, (226, 184, 98), (156, 114, 52))                  # Buckle/metal -> warm brass gold
    paint_cell(6, 0, (128, 76, 44), (86, 48, 28))                     # Belt/bracers -> rich dark leather
    paint_cell(7, 0, (104, 66, 42), (68, 42, 26))                     # Dark trim/boots -> warm leather umber

    # Row 1
    paint_cell(0, 1, (228, 212, 184), (192, 174, 144))                # Tunic main -> rustic cream linen
    paint_cell(1, 1, (224, 134, 48), (186, 94, 28), stripes=True)     # Sleeves -> striped tiger arms
    paint_cell(2, 1, (246, 232, 204), (218, 198, 162))                # Trim fur -> warm cream fur
    paint_cell(7, 1, (132, 92, 58), (88, 58, 36))                     # Pants/boots mid -> earthy brown

    # Row 2
    paint_cell(3, 2, (118, 86, 58), (78, 54, 34))                     # Pants/legs -> sturdy adventurer brown
    paint_cell(7, 2, (238, 146, 58), (198, 102, 32))                  # Hands -> warm tiger paws

    TIGER_TEX.parent.mkdir(parents=True, exist_ok=True)
    out.save(TIGER_TEX)
    print(f"Saved recolored tiger texture -> {TIGER_TEX}")


def reshape_broad_muscular_meshes():
    """Broaden shoulders/chest/arms/legs in REST pose for a heroic broad-shouldered beastman silhouette."""
    body = bpy.data.objects.get("Barbarian_Body")
    if body:
        for v in body.data.vertices:
            t = max(0.0, min(1.0, (v.co.z - 0.42) / 0.90))
            v.co.x *= (1.08 + 0.24 * (t ** 1.05))  # hips 1.08x -> shoulders 1.32x!
            v.co.y *= (1.08 + 0.16 * (t ** 1.05))  # thick chest 1.24x!
        body.data.update()

    for side_name, sign in (("Barbarian_ArmLeft", 1.0), ("Barbarian_ArmRight", -1.0)):
        arm_m = bpy.data.objects.get(side_name)
        if arm_m:
            for v in arm_m.data.vertices:
                # Beefier arm cross-section around shoulder-arm axis (Y=0, Z=1.107)
                v.co.y *= 1.22
                v.co.z = 1.107 + (v.co.z - 1.107) * 1.22
                # Shift smoothly outward outside broadened chest (tight shoulder seam!)
                blend = smooth_step(0.12, 0.34, abs(v.co.x))
                v.co.x += sign * (0.044 + 0.036 * blend)
            arm_m.data.update()

    for side_name, leg_cx, sign in (("Barbarian_LegLeft", 0.171, 1.0), ("Barbarian_LegRight", -0.171, -1.0)):
        leg_m = bpy.data.objects.get(side_name)
        if leg_m:
            for v in leg_m.data.vertices:
                v.co.x = leg_cx + (v.co.x - leg_cx) * 1.13 + sign * 0.024
                v.co.y *= 1.11
            leg_m.data.update()

    head = bpy.data.objects.get("Barbarian_Head")
    if head:
        # Slightly smaller head ratio around neck bone pivot (0, 0, 1.241) makes broad shoulders pop!
        pivot_z = 1.241
        s = 0.94
        for v in head.data.vertices:
            v.co.x *= s
            v.co.y *= s
            v.co.z = pivot_z + (v.co.z - pivot_z) * s
        head.data.update()


def bind_object_to_bone(obj, arm_obj, bone_name):
    """Attach obj cleanly to armature via ARMATURE modifier with 100% weight on bone_name."""
    obj.parent = arm_obj
    obj.parent_type = 'OBJECT'
    obj.matrix_parent_inverse = arm_obj.matrix_world.inverted()
    vg = obj.vertex_groups.new(name=bone_name)
    vg.add(list(range(len(obj.data.vertices))), 1.0, 'REPLACE')
    mod = obj.modifiers.new(name="Armature", type='ARMATURE')
    mod.object = arm_obj


def add_uv_box(name, size, loc, rot=(0, 0, 0), swatch="tiger_orange", palette_uv=None, mat=None, bevel=0.0):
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
    ru.assign_uv_swatch(o, swatch, palette_uv)
    ru.set_flat_shading(o, True)
    o.data.materials.append(mat)
    return o


def add_uv_sphere(name, radius, loc, scale=(1, 1, 1), rot=(0, 0, 0), segments=12, ring_count=8,
                  swatch="tiger_orange", palette_uv=None, mat=None, flat=True):
    bpy.ops.mesh.primitive_uv_sphere_add(segments=segments, ring_count=ring_count, radius=radius, location=loc, rotation=rot)
    o = bpy.context.active_object
    o.name = name
    o.scale = scale
    bpy.ops.object.transform_apply(location=False, rotation=False, scale=True)
    ru.assign_uv_swatch(o, swatch, palette_uv)
    ru.set_flat_shading(o, flat)
    o.data.materials.append(mat)
    return o


def add_uv_cone(name, r1, r2, depth, vertices, loc, rot=(0, 0, 0), scale=(1, 1, 1),
                swatch="tiger_orange", palette_uv=None, mat=None):
    bpy.ops.mesh.primitive_cone_add(vertices=vertices, radius1=r1, radius2=r2, depth=depth, location=loc, rotation=rot)
    o = bpy.context.active_object
    o.name = name
    o.scale = scale
    bpy.ops.object.transform_apply(location=False, rotation=False, scale=True)
    ru.assign_uv_swatch(o, swatch, palette_uv)
    ru.set_flat_shading(o, True)
    o.data.materials.append(mat)
    return o


def join_objects(objs, new_name):
    bpy.ops.object.select_all(action='DESELECT')
    for o in objs:
        o.select_set(True)
    bpy.context.view_layer.objects.active = objs[0]
    bpy.ops.object.join()
    joined = bpy.context.active_object
    joined.name = new_name
    return joined


def build_tiger_beastman(blend_only=False):
    make_tiger_texture()
    with open(PALETTE_UV_JSON, "r", encoding="utf-8") as f:
        puv = json.load(f)

    bpy.ops.wm.read_factory_settings(use_empty=True)
    bpy.ops.import_scene.gltf(filepath=str(BARB_GLB))

    arm = bpy.data.objects["Rig"]
    saved_action = arm.animation_data.action if arm.animation_data else None
    arm.data.pose_position = 'REST'
    bpy.context.view_layer.update()

    # Remove unneeded Barbarian props/helmet/cape/weapons/junk Icosphere
    remove_names = {
        "Barbarian_Hat", "Barbarian_Cape", "1H_Axe", "1H_Axe_Offhand",
        "2H_Axe", "Barbarian_Round_Shield", "Mug", "Icosphere",
    }
    for name in list(remove_names):
        obj = bpy.data.objects.get(name)
        if obj is not None:
            bpy.data.objects.remove(obj, do_unlink=True)

    # Apply broad muscular V-taper reshaping in REST pose BEFORE measuring head bounds or attaching features
    reshape_broad_muscular_meshes()
    bpy.context.view_layer.update()

    # Swap Barbarian material texture image to tiger_beastman_texture.png
    tiger_img = bpy.data.images.load(str(TIGER_TEX), check_existing=True)
    barb_mat = bpy.data.materials.get("barbarian_texture")
    if barb_mat and barb_mat.use_nodes:
        barb_mat.name = "tiger_beastman_body_mat"
        for node in barb_mat.node_tree.nodes:
            if node.type == 'TEX_IMAGE':
                node.image = tiger_img
                node.interpolation = 'Closest'
            elif node.type == 'BSDF_PRINCIPLED':
                node.inputs["Roughness"].default_value = 0.78
                if "Specular IOR Level" in node.inputs:
                    node.inputs["Specular IOR Level"].default_value = 0.22

    # Palette material for sculpted tiger features (ears, muzzle, stripes, scarf, tail)
    p_mat = ru.make_palette_material("tiger_features_mat", PALETTE_PNG, roughness=0.76, specular=0.22)

    # Measure reshaped Barbarian_Head in REST pose so ears/muzzle/stripes/cheeks fit tightly
    head_obj = bpy.data.objects["Barbarian_Head"]
    head_pts = [head_obj.matrix_world @ v.co for v in head_obj.data.vertices]
    hx_min, hx_max = min(p.x for p in head_pts), max(p.x for p in head_pts)
    hy_min, hy_max = min(p.y for p in head_pts), max(p.y for p in head_pts)
    hz_min, hz_max = min(p.z for p in head_pts), max(p.z for p in head_pts)
    h_cz = (hz_min + hz_max) * 0.5
    hs = 0.94  # matches head reshape scale

    front_pts = [p for p in head_pts if abs(p.x) < 0.24 and p.z > hz_min + 0.20 and p.z < hz_max - 0.14]
    nose_y = min(p.y for p in front_pts)

    # --- 1) HEAD FEATURES (100% weighted to bone 'head') ---
    head_parts = []
    for side in (-1, 1):
        ex = side * 0.34 * hs
        ey = -0.02 * hs
        ez = hz_max - 0.095
        tilt_y = math.radians(side * 24)
        tilt_x = math.radians(-8)
        outer = add_uv_sphere(f"EarOuter_{side}", 0.16 * hs, (ex, ey, ez), scale=(0.95, 0.52, 1.08),
                              rot=(tilt_x, tilt_y, 0), segments=10, ring_count=7,
                              swatch="tiger_orange", palette_uv=puv, mat=p_mat)
        inner = add_uv_sphere(f"EarInner_{side}", 0.106 * hs, (ex - side * 0.012, ey - 0.046, ez - 0.012),
                              scale=(0.82, 0.36, 0.90), rot=(tilt_x, tilt_y, 0), segments=8, ring_count=6,
                              swatch="tiger_cream", palette_uv=puv, mat=p_mat)
        tip = add_uv_cone(f"EarBack_{side}", 0.115 * hs, 0.048 * hs, 0.15 * hs, 7,
                          (ex + side * 0.018, ey + 0.030, ez + 0.048),
                          rot=(tilt_x, tilt_y, 0), scale=(1.0, 0.5, 0.9),
                          swatch="tiger_stripe", palette_uv=puv, mat=p_mat)
        head_parts.extend([outer, inner, tip])

    muzzle_z = h_cz - 0.10
    muzzle_y = nose_y + 0.02
    head_parts.append(add_uv_box("SnoutBridge", (0.23 * hs, 0.22 * hs, 0.17 * hs), (0.0, muzzle_y + 0.055, muzzle_z + 0.075),
                                 rot=(math.radians(12), 0, 0), swatch="tiger_orange_hi", palette_uv=puv, mat=p_mat, bevel=0.042))
    for side in (-1, 1):
        head_parts.append(add_uv_sphere(f"MuzzlePad_{side}", 0.11 * hs, (side * 0.09, muzzle_y - 0.014, muzzle_z - 0.01),
                                        scale=(1.05, 0.92, 0.84), segments=10, ring_count=6,
                                        swatch="tiger_cream", palette_uv=puv, mat=p_mat))
    head_parts.append(add_uv_sphere("TigerNose", 0.058 * hs, (0.0, muzzle_y - 0.088, muzzle_z + 0.052),
                                    scale=(1.25, 0.82, 0.85), segments=8, ring_count=6,
                                    swatch="tiger_nose", palette_uv=puv, mat=p_mat))
    head_parts.append(add_uv_sphere("TigerChin", 0.12 * hs, (0.0, muzzle_y + 0.01, muzzle_z - 0.095),
                                    scale=(1.15, 0.78, 0.72), segments=8, ring_count=6,
                                    swatch="tiger_cream", palette_uv=puv, mat=p_mat))

    for side in (-1, 1):
        head_parts.append(add_uv_cone(f"CheekTuftA_{side}", 0.135 * hs, 0.02, 0.225 * hs, 6,
                                      (side * 0.425, -0.13, h_cz - 0.095),
                                      rot=(0, math.radians(side * 78), math.radians(-side * 12)),
                                      scale=(1.0, 0.65, 1.0), swatch="tiger_cream", palette_uv=puv, mat=p_mat))
        head_parts.append(add_uv_cone(f"CheekTuftB_{side}", 0.115 * hs, 0.02, 0.19 * hs, 6,
                                      (side * 0.398, -0.11, h_cz - 0.215),
                                      rot=(0, math.radians(side * 102), math.radians(-side * 15)),
                                      scale=(1.0, 0.65, 1.0), swatch="tiger_cream", palette_uv=puv, mat=p_mat))

    # Flush forehead, temple, brow & back stripes matching reshaped head
    fore_z = hz_max - 0.19
    fore_y = hy_min + 0.128
    head_parts.append(add_uv_box("StripeForeC", (0.045, 0.030, 0.145), (0.0, fore_y - 0.030, fore_z),
                                 rot=(math.radians(-26), 0, 0), swatch="tiger_stripe", palette_uv=puv, mat=p_mat, bevel=0.007))
    for side in (-1, 1):
        head_parts.append(add_uv_box(f"StripeFore_{side}", (0.040, 0.030, 0.128), (side * 0.118, fore_y - 0.014, fore_z - 0.018),
                                     rot=(math.radians(-26), math.radians(side * 16), 0), swatch="tiger_stripe", palette_uv=puv, mat=p_mat, bevel=0.007))
        head_parts.append(add_uv_box(f"StripeSideA_{side}", (0.030, 0.135, 0.040), (side * 0.398, -0.085, h_cz + 0.045),
                                     rot=(0, math.radians(side * 8), math.radians(-side * 18)), swatch="tiger_stripe", palette_uv=puv, mat=p_mat, bevel=0.006))
        head_parts.append(add_uv_box(f"StripeSideB_{side}", (0.030, 0.128, 0.036), (side * 0.408, -0.068, h_cz - 0.038),
                                     rot=(0, math.radians(side * 8), math.radians(-side * 14)), swatch="tiger_stripe", palette_uv=puv, mat=p_mat, bevel=0.006))
        head_parts.append(add_uv_box(f"Brow_{side}", (0.135, 0.044, 0.032), (side * 0.165, hy_min + 0.055, h_cz + 0.138),
                                     rot=(0, math.radians(-side * 7), math.radians(-side * 10)), swatch="tiger_stripe", palette_uv=puv, mat=p_mat, bevel=0.007))
    for idx, (sz, dy) in enumerate(((h_cz + 0.215, -0.052), (h_cz + 0.075, -0.020), (h_cz - 0.068, -0.026))):
        w_s = (0.24 - idx * 0.035) * hs
        head_parts.append(add_uv_box(f"StripeBack_{idx}", (w_s, 0.026, 0.043), (0.0, hy_max + dy, sz),
                                     rot=(0, 0, 0), swatch="tiger_stripe", palette_uv=puv, mat=p_mat, bevel=0.006))
    head_parts.append(add_uv_sphere("CrownTuft", 0.085 * hs, (0.0, -0.02, hz_max - 0.038),
                                    scale=(1.1, 1.0, 0.55), segments=8, ring_count=6,
                                    swatch="tiger_orange_hi", palette_uv=puv, mat=p_mat))

    # --- 2) SNUG COZY BURGUNDY TRAVELER SCARF (weighted to bone 'chest') ---
    scarf_parts = []
    bpy.ops.mesh.primitive_torus_add(
        major_radius=0.335, minor_radius=0.105, major_segments=14, minor_segments=8,
        location=(0.0, 0.005, 1.185), rotation=(math.radians(5), 0, 0)
    )
    scarf_ring = bpy.context.active_object
    scarf_ring.name = "ScarfRing"
    scarf_ring.scale = (1.12, 1.04, 0.94)
    bpy.ops.object.transform_apply(location=False, rotation=False, scale=True)
    ru.assign_uv_swatch(scarf_ring, "scarf_burgundy", puv)
    ru.set_flat_shading(scarf_ring, True)
    scarf_ring.data.materials.append(p_mat)
    scarf_parts.append(scarf_ring)

    scarf_parts.append(add_uv_box("ScarfTailA", (0.175, 0.068, 0.36), (0.14, -0.365, 1.005),
                                  rot=(math.radians(-14), math.radians(-10), math.radians(8)),
                                  swatch="scarf_burgundy", palette_uv=puv, mat=p_mat, bevel=0.018))
    scarf_parts.append(add_uv_box("ScarfTailB", (0.13, 0.058, 0.25), (0.03, -0.385, 1.055),
                                  rot=(math.radians(-18), math.radians(10), math.radians(-8)),
                                  swatch="scarf_burgundy", palette_uv=puv, mat=p_mat, bevel=0.014))
    scarf_parts.append(add_uv_box("ScarfTrimA", (0.182, 0.074, 0.044), (0.165, -0.402, 0.865),
                                  rot=(math.radians(-14), math.radians(-10), math.radians(8)),
                                  swatch="scarf_trim", palette_uv=puv, mat=p_mat, bevel=0.008))

    # --- 3) FLUFFY STRIPED TIGER TAIL (shifted +0.04 Y back for broader hips; weighted to 'hips') ---
    tail_parts = []
    pts = [
        (0.0, 0.30, 0.56, 0.102, "tiger_orange"),
        (0.0, 0.47, 0.54, 0.098, "tiger_stripe"),
        (0.02, 0.63, 0.59, 0.094, "tiger_orange"),
        (0.05, 0.76, 0.69, 0.089, "tiger_stripe"),
        (0.07, 0.85, 0.83, 0.082, "tiger_orange"),
        (0.08, 0.89, 0.96, 0.076, "tiger_stripe"),
        (0.08, 0.87, 1.08, 0.072, "tiger_cream"),
    ]
    for i, (tx, ty, tz, rad, sw) in enumerate(pts):
        if i < len(pts) - 1:
            nx, ny, nz = pts[i + 1][:3]
            d = Vector((nx - tx, ny - ty, nz - tz))
            mid = Vector((tx, ty, tz)) + d * 0.5
            q = d.normalized().to_track_quat('Z', 'Y')
            seg = add_uv_cone(f"TailSeg_{i}", rad, pts[i + 1][3] * 1.04, d.length * 1.38, 8,
                              mid, rot=q.to_euler(), swatch=sw, palette_uv=puv, mat=p_mat)
        else:
            seg = add_uv_sphere("TailTip", rad * 1.05, (tx, ty, tz), segments=8, ring_count=6,
                                swatch=sw, palette_uv=puv, mat=p_mat)
        tail_parts.append(seg)

    head_gear = join_objects(head_parts, "Baru_TigerHeadFeatures")
    bind_object_to_bone(head_gear, arm, "head")
    scarf_obj = join_objects(scarf_parts, "Baru_TravelerScarf")
    bind_object_to_bone(scarf_obj, arm, "chest")
    tail_obj = join_objects(tail_parts, "Baru_TigerTail")
    bind_object_to_bone(tail_obj, arm, "hips")

    # Heroic taller & bigger overall stature (DO NOT apply scale to animated armature!)
    arm.scale = (1.16, 1.16, 1.18)

    arm.data.pose_position = 'POSE'
    if arm.animation_data is None:
        arm.animation_data_create()
    idle_act = bpy.data.actions.get("Idle_Rig") or saved_action
    if idle_act:
        arm.animation_data.action = idle_act
    bpy.context.scene.frame_set(1)
    bpy.context.view_layer.update()

    # Save packed editable .blend sample
    ru.save_packed_blend(OUT_BLEND)

    if not blend_only:
        bpy.ops.export_scene.gltf(
            filepath=str(OUT_GLB),
            export_format='GLB',
            export_yup=True,
            export_apply=False,
            export_skins=True,
            export_animations=True,
            export_animation_mode='ACTIONS',
            export_nla_strips=False,
            export_materials='EXPORT',
        )
        print(f"Exported Big Broad-Shouldered Baru -> {OUT_GLB}")


def render_comparison_25d():
    """Render 3-Body-Type Silhouette Comparison: Slim Female Lika vs Original KayKit vs Big Broad Baru."""
    views = [
        ("front34", 22.0, 22.0, "Front 3/4: Slim Lika | Standard KayKit | Big Broad Baru"),
        ("side",    90.0, 18.0, "Baru Side Profile (Broad Chest & Tail)"),
        ("back34", 154.0, 22.0, "Back 3/4: Slim Lika | Standard KayKit | Big Broad Baru"),
    ]
    tiles = []
    for tag, az, el, label in views:
        bpy.ops.wm.read_factory_settings(use_empty=True)
        scene = bpy.context.scene
        ru.configure_cycles_cpu(scene, width=680, height=560, samples=44, transparent=False)
        ru.setup_cozy_world_and_lights(scene, bg_color=(0.95, 0.92, 0.86, 1.0), world_strength=0.68,
                                       key_energy=3.0, fill_energy=1.1, rim_energy=1.25)
        ru.add_studio_floor(scene, z=0.0, size=26.0, color=(0.86, 0.82, 0.74, 1.0))

        all_targets = []
        used_actions = set()

        def place_char(path, x_pos, hide_prefixes=()):
            before = set(bpy.data.objects)
            bpy.ops.import_scene.gltf(filepath=str(path))
            objs = [o for o in bpy.data.objects if o not in before]
            arm = next(o for o in objs if o.type == 'ARMATURE')
            arm.location.x = x_pos
            for hp in hide_prefixes:
                for o in objs:
                    if o.name.startswith(hp):
                        o.hide_render = True
            if arm.animation_data:
                idle_a = next((a for a in bpy.data.actions if a.name.startswith("Idle_Rig") and a not in used_actions), None)
                if idle_a is None:
                    idle_a = bpy.data.actions.get("Idle_Rig")
                if idle_a:
                    arm.animation_data.action = idle_a
                    used_actions.add(idle_a)
            all_targets.extend([o for o in objs if o.type == 'MESH' and not o.hide_render])

        if tag != "side":
            if LIKA_GLB.exists():
                place_char(LIKA_GLB, -1.60)
            place_char(BARB_GLB, 0.0, hide_prefixes=("Icosphere", "1H_Axe_Offhand", "2H_Axe", "Mug", "Barbarian_Round_Shield"))
            place_char(OUT_GLB, 1.65)
        else:
            place_char(OUT_GLB, 0.0)

        scene.frame_set(6)
        bpy.context.view_layer.update()
        ru.setup_25d_camera(scene, all_targets, azimuth_deg=az, elevation_deg=el, padding=1.18 if tag != "side" else 1.24, ortho=True)

        out_path = TMP_DIR / f"cmp_{tag}.png"
        scene.render.filepath = str(out_path)
        bpy.ops.render.render(write_still=True)
        tiles.append((out_path, label))

    W, H = 2040, 668
    canvas = Image.new("RGB", (W, H), (52, 42, 36))
    draw = ImageDraw.Draw(canvas)
    f_title = ru.load_pil_font(26, bold=True)
    f_sub = ru.load_pil_font(17, bold=True)

    draw.text((28, 18), "2.5D Body-Type Lineup: Slim Female Lika  vs.  Standard KayKit Barbarian  vs.  Big Broad Beastman Baru", fill=(250, 236, 206), font=f_title)
    for i, (path, label) in enumerate(tiles):
        im = Image.open(path).convert("RGB")
        x = i * 680
        canvas.paste(im, (x, 62))
        draw.rectangle([x + 12, 626, x + 668, 656], fill=(72, 56, 46))
        tw = draw.textlength(label, font=f_sub)
        draw.text((x + 340 - tw / 2, 631), label, fill=(246, 228, 194), font=f_sub)
    canvas.save(OUT_CMP)
    print(f"Saved 3-body-type comparison -> {OUT_CMP}")


def render_anim_strip():
    """Render transparent 6-frame RGBA strip across Idle, Walk, Cheer, Attack & Sit verifying broadened rig."""
    bpy.ops.wm.read_factory_settings(use_empty=True)
    scene = bpy.context.scene
    ru.configure_cycles_cpu(scene, width=320, height=340, samples=32, transparent=True)
    ru.setup_cozy_world_and_lights(scene, bg_color=(1, 1, 1, 1), world_strength=0.7,
                                   key_energy=3.0, fill_energy=1.1, rim_energy=1.2)

    bpy.ops.import_scene.gltf(filepath=str(OUT_GLB))
    arm = next(o for o in bpy.data.objects if o.type == 'ARMATURE')
    meshes = [o for o in bpy.data.objects if o.type == 'MESH' and not o.hide_render]
    if arm.animation_data is None:
        arm.animation_data_create()

    def find_act(prefix):
        return next((a for a in bpy.data.actions if a.name == prefix or a.name.startswith(prefix)), None)

    shots = [
        ("Idle_Rig", 2, "Idle f2"),
        ("Walking_A_Rig", 4, "Walk f4"),
        ("Walking_A_Rig", 14, "Walk f14"),
        ("Cheer_Rig", 14, "Cheer f14"),
        ("1H_Melee_Attack_Chop_Rig", 12, "Attack f12"),
        ("Sit_Floor_Idle_Rig", 10, "Sit f10"),
    ]

    arm.animation_data.action = find_act("Idle_Rig")
    scene.frame_set(1)
    bpy.context.view_layer.update()
    ru.setup_25d_camera(scene, meshes, azimuth_deg=32.0, elevation_deg=24.0, padding=1.35, ortho=True)

    strip = Image.new("RGBA", (320 * len(shots), 340), (0, 0, 0, 0))
    prev = Image.new("RGB", (320 * len(shots), 430), (236, 228, 214))
    draw = ImageDraw.Draw(prev)
    f_title = ru.load_pil_font(23, bold=True)
    f_lbl = ru.load_pil_font(17, bold=True)

    draw.rectangle([0, 0, prev.width, 52], fill=(56, 44, 38))
    draw.text((20, 13), "Broad-Shouldered Baru — Rig Lock Verification Across 6 KayKit Animations (Transparent 2.5D Strip)", fill=(250, 236, 206), font=f_title)

    for i, (act_name, frame, label) in enumerate(shots):
        act = find_act(act_name)
        if act:
            arm.animation_data.action = act
        scene.frame_set(frame)
        bpy.context.view_layer.update()
        fp = TMP_DIR / f"anim_{i}.png"
        scene.render.filepath = str(fp)
        bpy.ops.render.render(write_still=True)

        im = Image.open(fp).convert("RGBA")
        strip.paste(im, (i * 320, 0))

        bx, by = i * 320, 56
        tile = 20
        for ty in range(0, 340, tile):
            for tx in range(0, 320, tile):
                col = (242, 238, 230) if ((tx // tile) + (ty // tile)) % 2 == 0 else (222, 216, 206)
                draw.rectangle([bx + tx, by + ty, bx + tx + tile - 1, by + ty + tile - 1], fill=col)
        prev.paste(im, (bx, by), im)
        draw.rectangle([bx, by, bx + 319, by + 339], outline=(168, 138, 102), width=2)
        tw = draw.textlength(label, font=f_lbl)
        draw.text((bx + 160 - tw / 2, 400), label, fill=(64, 46, 36), font=f_lbl)

    strip.save(OUT_STRIP_RGBA)
    prev.save(OUT_STRIP_PREV)
    print(f"Saved transparent sprite strip -> {OUT_STRIP_RGBA}")
    print(f"Saved anim preview -> {OUT_STRIP_PREV}")


if __name__ == "__main__":
    blend_only = "--blend-only" in sys.argv
    build_tiger_beastman(blend_only=blend_only)
    if not blend_only:
        render_comparison_25d()
        render_anim_strip()
