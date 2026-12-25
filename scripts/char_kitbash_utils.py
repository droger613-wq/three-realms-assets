"""Shared KayKit CC0 character kitbashing helpers for Wave 2:
- 8x4 KayKit gradient atlas recoloring (unique texture per character)
- REST-pose body-type presets: broad_male, stout_dwarf, tall_elf, goblin, slim_female
- Bone-weighted low-poly attachment primitives (ears, hair, beards, quivers, tails, circlets)
- Clean GLB export preserving all 76 KayKit animations (NEVER applies scale to animated Armature!)
- Compact multi-character lineup .blend saver (strips unused duplicate actions so .blend stays light!)
  and Front 3/4 + Back 3/4 studio preview sheet renderer.
"""
import json
import math
import os
from pathlib import Path

import bmesh
import bpy
from mathutils import Vector
from PIL import Image, ImageDraw

import render_utils as ru

BASE_DIR = ru.BASE_DIR
KAYKIT_DIR = ru.KAYKIT_DIR
CHAR_TEX_DIR = BASE_DIR / "textures" / "chars"
PALETTE_PNG = BASE_DIR / "textures" / "three_realms_palette.png"
PALETTE_UV_JSON = BASE_DIR / "textures" / "three_realms_palette_uv.json"
KAYKIT_CHARS = KAYKIT_DIR / "addons/kaykit_character_pack_adventures/Characters/gltf"
KAYKIT_TEXS = KAYKIT_DIR / "addons/kaykit_character_pack_adventures/Textures"
CHAR_TEX_DIR.mkdir(parents=True, exist_ok=True)


def load_palette_uv():
    with open(PALETTE_UV_JSON, "r", encoding="utf-8") as f:
        return json.load(f)


def smooth_step(edge0, edge1, x):
    t = max(0.0, min(1.0, (x - edge0) / max(edge1 - edge0, 1e-6)))
    return t * t * (3.0 - 2.0 * t)


def recolor_kaykit_atlas(src_tex_path, out_tex_path, cell_overrides):
    """Repaint cells in KayKit's 8x4 gradient atlas.
    cell_overrides: dict[(col, row)] = (top_rgb, bot_rgb) or (top_rgb, bot_rgb, stripe_rgb)
    """
    src = Image.open(src_tex_path).convert("RGB")
    w, h = src.size
    cw, ch = w // 8, h // 4
    out = src.copy()
    draw = ImageDraw.Draw(out)
    for (col, row), val in cell_overrides.items():
        top_rgb, bot_rgb = val[0], val[1]
        stripe_rgb = val[2] if len(val) > 2 else None
        x0, y0 = col * cw, row * ch
        for dy in range(ch):
            t = dy / max(ch - 1, 1)
            r = int(top_rgb[0] * (1 - t) + bot_rgb[0] * t)
            g = int(top_rgb[1] * (1 - t) + bot_rgb[1] * t)
            b = int(top_rgb[2] * (1 - t) + bot_rgb[2] * t)
            draw.line([(x0, y0 + dy), (x0 + cw - 1, y0 + dy)], fill=(r, g, b))
        if stripe_rgb is not None:
            for sy in (0.20, 0.48, 0.76):
                yy = y0 + int(sy * ch)
                draw.rectangle([x0 + 6, yy, x0 + cw - 18, yy + max(4, ch // 18)], fill=stripe_rgb)
    out_p = Path(out_tex_path)
    out_p.parent.mkdir(parents=True, exist_ok=True)
    out.save(out_p)
    return out_p


def swap_character_texture(new_tex_path, mat_name="char_body_mat"):
    img = bpy.data.images.load(str(new_tex_path), check_existing=True)
    for mat in bpy.data.materials:
        if mat.use_nodes and mat.node_tree:
            if mat.name.endswith("_texture") or mat.name == mat_name or any(
                n.type == 'TEX_IMAGE' for n in mat.node_tree.nodes
            ):
                mat.name = mat_name
                for node in mat.node_tree.nodes:
                    if node.type == 'TEX_IMAGE':
                        node.image = img
                        node.interpolation = 'Closest'
                    elif node.type == 'BSDF_PRINCIPLED':
                        node.inputs["Roughness"].default_value = 0.78
                        if "Specular IOR Level" in node.inputs:
                            node.inputs["Specular IOR Level"].default_value = 0.22
                return mat
    return None


def remove_kaykit_extras(keep_names):
    """Remove Icosphere and any non-body KayKit prop/weapon/hat/helmet not listed in keep_names."""
    for obj in list(bpy.data.objects):
        if obj.type == 'MESH' and obj.name not in keep_names:
            bpy.data.objects.remove(obj, do_unlink=True)


def reshape_body_preset(prefix, preset):
    """Reshape KayKit character meshes cleanly in REST space and return recommended Armature scale tuple."""
    body = bpy.data.objects.get(f"{prefix}_Body")
    arm_l = bpy.data.objects.get(f"{prefix}_ArmLeft")
    arm_r = bpy.data.objects.get(f"{prefix}_ArmRight")
    leg_l = bpy.data.objects.get(f"{prefix}_LegLeft")
    leg_r = bpy.data.objects.get(f"{prefix}_LegRight")
    cape = bpy.data.objects.get(f"{prefix}_Cape")
    head = bpy.data.objects.get(f"{prefix}_Head")
    pivot_z = 1.241

    if preset == "broad_male":
        if body:
            for v in body.data.vertices:
                t = max(0.0, min(1.0, (v.co.z - 0.42) / 0.90))
                v.co.x *= (1.08 + 0.22 * (t ** 1.05))
                v.co.y *= (1.08 + 0.14 * (t ** 1.05))
            body.data.update()
        for am, sign in ((arm_l, 1.0), (arm_r, -1.0)):
            if am:
                for v in am.data.vertices:
                    v.co.y *= 1.20
                    v.co.z = 1.107 + (v.co.z - 1.107) * 1.20
                    blend = smooth_step(0.12, 0.34, abs(v.co.x))
                    v.co.x += sign * (0.042 + 0.033 * blend)
                am.data.update()
        for lm, cx, sign in ((leg_l, 0.171, 1.0), (leg_r, -0.171, -1.0)):
            if lm:
                for v in lm.data.vertices:
                    v.co.x = cx + (v.co.x - cx) * 1.12 + sign * 0.022
                    v.co.y *= 1.10
                lm.data.update()
        if head:
            s = 0.94
            for v in head.data.vertices:
                v.co.x *= s
                v.co.y *= s
                v.co.z = pivot_z + (v.co.z - pivot_z) * s
            head.data.update()
        return (1.14, 1.14, 1.16)

    if preset == "stout_dwarf":
        if body:
            for v in body.data.vertices:
                v.co.x *= 1.24
                v.co.y *= 1.20
            body.data.update()
        for am, sign in ((arm_l, 1.0), (arm_r, -1.0)):
            if am:
                for v in am.data.vertices:
                    v.co.y *= 1.16
                    v.co.z = 1.107 + (v.co.z - 1.107) * 1.16
                    blend = smooth_step(0.12, 0.34, abs(v.co.x))
                    v.co.x += sign * (0.036 + 0.026 * blend)
                am.data.update()
        for lm, cx, sign in ((leg_l, 0.171, 1.0), (leg_r, -0.171, -1.0)):
            if lm:
                for v in lm.data.vertices:
                    v.co.x = cx + (v.co.x - cx) * 1.16 + sign * 0.026
                    v.co.y *= 1.16
                lm.data.update()
        if head:
            s = 0.98
            for v in head.data.vertices:
                v.co.x *= s
                v.co.y *= s
                v.co.z = pivot_z + (v.co.z - pivot_z) * s
            head.data.update()
        return (1.12, 1.12, 0.80)

    if preset == "tall_elf":
        if body:
            for v in body.data.vertices:
                v.co.x *= 0.86
                v.co.y *= 0.88
            body.data.update()
        for am, sign in ((arm_l, 1.0), (arm_r, -1.0)):
            if am:
                for v in am.data.vertices:
                    v.co.y *= 0.84
                    v.co.z = 1.107 + (v.co.z - 1.107) * 0.84
                    blend = smooth_step(0.10, 0.32, abs(v.co.x))
                    v.co.x -= sign * (0.020 + 0.016 * blend)
                am.data.update()
        for lm, cx, sign in ((leg_l, 0.171, 1.0), (leg_r, -0.171, -1.0)):
            if lm:
                for v in lm.data.vertices:
                    v.co.x = cx + (v.co.x - cx) * 0.88 - sign * 0.014
                    v.co.y *= 0.88
                lm.data.update()
        if cape:
            for v in cape.data.vertices:
                v.co.x *= 0.86
                v.co.y -= 0.022
            cape.data.update()
        if head:
            s = 0.92
            for v in head.data.vertices:
                v.co.x *= s
                v.co.y *= s
                v.co.z = pivot_z + (v.co.z - pivot_z) * s
            head.data.update()
        return (0.95, 0.95, 1.07)

    if preset == "goblin":
        if body:
            for v in body.data.vertices:
                v.co.x *= 0.88
                v.co.y *= 0.88
            body.data.update()
        for am, sign in ((arm_l, 1.0), (arm_r, -1.0)):
            if am:
                for v in am.data.vertices:
                    v.co.y *= 0.84
                    v.co.z = 1.107 + (v.co.z - 1.107) * 0.84
                    v.co.x -= sign * 0.020
                am.data.update()
        for lm, cx, sign in ((leg_l, 0.171, 1.0), (leg_r, -0.171, -1.0)):
            if lm:
                for v in lm.data.vertices:
                    v.co.x = cx + (v.co.x - cx) * 0.86 - sign * 0.012
                    v.co.y *= 0.86
                lm.data.update()
        if cape:
            for v in cape.data.vertices:
                v.co.x *= 0.88
            cape.data.update()
        if head:
            s = 1.06
            for v in head.data.vertices:
                v.co.x *= s
                v.co.y *= s
                v.co.z = pivot_z + (v.co.z - pivot_z) * s
            head.data.update()
        return (0.76, 0.76, 0.72)

    if preset == "slim_female":
        if body:
            for v in body.data.vertices:
                waist_dip = math.exp(-((v.co.z - 0.78) / 0.24) ** 2)
                v.co.x *= (0.81 - 0.11 * waist_dip)
                v.co.y *= (0.83 - 0.08 * waist_dip)
            body.data.update()
        for am, sign in ((arm_l, 1.0), (arm_r, -1.0)):
            if am:
                for v in am.data.vertices:
                    v.co.y *= 0.77
                    v.co.z = 1.107 + (v.co.z - 1.107) * 0.77
                    blend = smooth_step(0.10, 0.32, abs(v.co.x))
                    v.co.x -= sign * (0.022 + 0.026 * blend)
                am.data.update()
        for lm, cx, sign in ((leg_l, 0.171, 1.0), (leg_r, -0.171, -1.0)):
            if lm:
                for v in lm.data.vertices:
                    v.co.x = cx + (v.co.x - cx) * 0.80 - sign * 0.022
                    v.co.y *= 0.82
                lm.data.update()
        if cape:
            for v in cape.data.vertices:
                v.co.x *= 0.80
                v.co.y -= 0.030
            cape.data.update()
        if head:
            s = 0.92
            for v in head.data.vertices:
                v.co.x *= s
                v.co.y *= s
                v.co.z = pivot_z + (v.co.z - pivot_z) * s
            head.data.update()
        return (0.93, 0.93, 0.95)

    return (1.0, 1.0, 1.0)


def measure_head_rest(head_obj):
    pts = [head_obj.matrix_world @ v.co for v in head_obj.data.vertices]
    hx_min, hx_max = min(p.x for p in pts), max(p.x for p in pts)
    hy_min, hy_max = min(p.y for p in pts), max(p.y for p in pts)
    hz_min, hz_max = min(p.z for p in pts), max(p.z for p in pts)
    front_pts = [p for p in pts if abs(p.x) < (hx_max - hx_min) * 0.25 and hz_min + 0.18 < p.z < hz_max - 0.14]
    nose_y = min(p.y for p in front_pts) if front_pts else hy_min
    return {
        "xmin": hx_min, "xmax": hx_max, "ymin": hy_min, "ymax": hy_max,
        "zmin": hz_min, "zmax": hz_max, "cz": (hz_min + hz_max) * 0.5,
        "nose_y": nose_y, "w": hx_max - hx_min, "d": hy_max - hy_min, "h": hz_max - hz_min,
    }


def bind_object_to_bone(obj, arm_obj, bone_name):
    obj.parent = arm_obj
    obj.parent_type = 'OBJECT'
    obj.matrix_parent_inverse = arm_obj.matrix_world.inverted()
    vg = obj.vertex_groups.new(name=bone_name)
    vg.add(list(range(len(obj.data.vertices))), 1.0, 'REPLACE')
    mod = obj.modifiers.new(name="Armature", type='ARMATURE')
    mod.object = arm_obj


def add_box(name, size, loc, rot=(0, 0, 0), swatch="cloth_cream", puv=None, mat=None, bevel=0.0):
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
    if puv is not None:
        ru.assign_uv_swatch(o, swatch, puv)
    ru.set_flat_shading(o, True)
    if mat:
        o.data.materials.append(mat)
    return o


def add_sphere(name, radius, loc, scale=(1, 1, 1), rot=(0, 0, 0), seg=10, ring=7, swatch="cloth_cream", puv=None, mat=None, flat=True):
    bpy.ops.mesh.primitive_uv_sphere_add(segments=seg, ring_count=ring, radius=radius, location=loc, rotation=rot)
    o = bpy.context.active_object
    o.name = name
    o.scale = scale
    bpy.ops.object.transform_apply(location=False, rotation=False, scale=True)
    if puv is not None:
        ru.assign_uv_swatch(o, swatch, puv)
    ru.set_flat_shading(o, flat)
    if mat:
        o.data.materials.append(mat)
    return o


def add_cone(name, r1, r2, depth, verts, loc, rot=(0, 0, 0), scale=(1, 1, 1), swatch="cloth_cream", puv=None, mat=None, flat=True):
    bpy.ops.mesh.primitive_cone_add(vertices=verts, radius1=r1, radius2=r2, depth=depth, location=loc, rotation=rot)
    o = bpy.context.active_object
    o.name = name
    o.scale = scale
    bpy.ops.object.transform_apply(location=False, rotation=False, scale=True)
    if puv is not None:
        ru.assign_uv_swatch(o, swatch, puv)
    ru.set_flat_shading(o, flat)
    if mat:
        o.data.materials.append(mat)
    return o


def add_torus(name, major_r, minor_r, loc, rot=(0, 0, 0), scale=(1, 1, 1), maj_seg=18, min_seg=8, mat=None, flat=False):
    bpy.ops.mesh.primitive_torus_add(
        major_radius=major_r, minor_radius=minor_r,
        major_segments=maj_seg, minor_segments=min_seg,
        location=loc, rotation=rot,
    )
    o = bpy.context.active_object
    o.name = name
    o.scale = scale
    bpy.ops.object.transform_apply(location=False, rotation=False, scale=True)
    ru.set_flat_shading(o, flat)
    if mat:
        o.data.materials.append(mat)
    return o


def add_solid_part(obj, color, roughness=0.72, metallic=0.0, emission_strength=0.0):
    m = ru.make_solid_material(f"{obj.name}_Mat", color, roughness=roughness, metallic=metallic, emission_strength=emission_strength)
    obj.data.materials.clear()
    obj.data.materials.append(m)
    return obj


def join_objects(objs, name):
    bpy.ops.object.select_all(action='DESELECT')
    for o in objs:
        o.select_set(True)
    bpy.context.view_layer.objects.active = objs[0]
    bpy.ops.object.join()
    joined = bpy.context.active_object
    joined.name = name
    return joined


def finalize_and_export_character(arm, out_glb, arm_scale):
    """Apply un-applied stature scale, restore Idle_Rig POSE, pack textures, and export full 76-anim GLB."""
    arm.scale = arm_scale
    arm.data.pose_position = 'POSE'
    if arm.animation_data is None:
        arm.animation_data_create()
    idle_act = bpy.data.actions.get("Idle_Rig")
    if idle_act:
        arm.animation_data.action = idle_act
    bpy.context.scene.frame_set(1)
    bpy.context.view_layer.update()
    bpy.ops.file.pack_all()
    out_p = Path(out_glb)
    out_p.parent.mkdir(parents=True, exist_ok=True)
    bpy.ops.export_scene.gltf(
        filepath=str(out_p),
        export_format='GLB',
        export_yup=True,
        export_apply=False,
        export_skins=True,
        export_animations=True,
        export_animation_mode='ACTIONS',
        export_nla_strips=False,
        export_materials='EXPORT',
    )
    print(f"Exported rigged character ({arm_scale}) -> {out_p}")


def build_lineup_scene(char_specs, hide_map=None):
    """Import multiple character GLBs side-by-side in a fresh cozy scene.
    char_specs: list of (glb_path, label, x_pos, act_prefix, hide_prefixes)
    """
    bpy.ops.wm.read_factory_settings(use_empty=True)
    scene = bpy.context.scene
    ru.configure_cycles_cpu(scene, width=1440, height=560, samples=38, transparent=False)
    ru.setup_cozy_world_and_lights(scene, bg_color=(0.95, 0.92, 0.86, 1.0), world_strength=0.68,
                                   key_energy=3.0, fill_energy=1.1, rim_energy=1.25)
    ru.add_studio_floor(scene, z=0.0, size=32.0, color=(0.86, 0.82, 0.74, 1.0))

    used_actions = set()
    all_meshes = []
    for path, label, x_pos, act_prefix, hide_prefixes in char_specs:
        before = set(bpy.data.objects)
        before_acts = set(bpy.data.actions)
        bpy.ops.import_scene.gltf(filepath=str(path))
        objs = [o for o in bpy.data.objects if o not in before]
        new_acts = [a for a in bpy.data.actions if a not in before_acts]
        arm = next((o for o in objs if o.type == 'ARMATURE'), None)
        if arm:
            arm.location.x = x_pos
            if arm.animation_data is None:
                arm.animation_data_create()
            act = next((a for a in new_acts if a.name.startswith(act_prefix)), None)
            if act is None:
                act = next((a for a in new_acts if a.name.startswith("Idle_Rig")), None)
            if act is None and arm.animation_data.action in new_acts:
                act = arm.animation_data.action
            if act is None and new_acts:
                act = new_acts[0]
            if act:
                arm.animation_data.action = act
                used_actions.add(act)
        for hp in hide_prefixes:
            for o in objs:
                if o.name.startswith(hp):
                    o.hide_render = True
                    o.hide_viewport = True
        all_meshes.extend([o for o in objs if o.type == 'MESH' and not o.hide_render])

    scene.frame_set(8)
    bpy.context.view_layer.update()
    return scene, all_meshes, used_actions


def prune_unused_actions(keep_actions):
    """Keep lineup .blend compact by removing duplicate unreferenced actions (individual .glb keeps all 76!)."""
    for act in list(bpy.data.actions):
        if act not in keep_actions:
            act.use_fake_user = False
            if act.users == 0:
                bpy.data.actions.remove(act)


def render_lineup_and_save_blend(char_specs, out_blend, out_preview, title_text, subtitle_text):
    tmp_dir = BASE_DIR / "previews" / "_tmp_lineup"
    tmp_dir.mkdir(parents=True, exist_ok=True)
    renders = []
    for tag, az, el, row_lbl in (
        ("front34", 18.0, 20.0, "Front 3/4 Lineup (2.5D)"),
        ("back34", 162.0, 20.0, "Back 3/4 Lineup (Hair, Capes, Quivers & Tails)"),
    ):
        scene, all_meshes, used_actions = build_lineup_scene(char_specs)
        ru.setup_25d_camera(scene, all_meshes, azimuth_deg=az, elevation_deg=el, padding=1.14, ortho=True)
        if tag == "front34":
            prune_unused_actions(used_actions)
            ru.save_packed_blend(out_blend)
        fp = tmp_dir / f"{Path(out_preview).stem}_{tag}.png"
        scene.render.filepath = str(fp)
        bpy.ops.render.render(write_still=True)
        renders.append((fp, row_lbl))

    # Compose 2-row lineup sheet with character name tags neatly positioned under front view
    W, H = 1480, 1270
    canvas = Image.new("RGB", (W, H), (50, 40, 35))
    draw = ImageDraw.Draw(canvas)
    f_title = ru.load_pil_font(26, bold=True)
    f_sub = ru.load_pil_font(17, bold=False)
    f_lbl = ru.load_pil_font(17, bold=True)

    draw.rounded_rectangle([20, 14, W - 20, 88], radius=14, fill=(72, 56, 46), outline=(218, 182, 118), width=2)
    draw.text((40, 24), title_text, fill=(252, 238, 208), font=f_title)
    draw.text((40, 58), subtitle_text, fill=(224, 206, 178), font=f_sub)

    for i, (fp, row_lbl) in enumerate(renders):
        im = Image.open(fp).convert("RGB")
        y0 = 102 + i * 580
        canvas.paste(im, (20, y0))
        draw.rectangle([20, y0 + 530, W - 20, y0 + 564], fill=(70, 54, 44))
        if i == 0:
            # Show left-to-right name chips aligned with character order
            n = len(char_specs)
            span = (W - 260) / max(n - 1, 1) if n > 1 else 0
            for j, (_, lbl, _, _, _) in enumerate(char_specs):
                cx = 130 + j * span if n > 1 else W / 2
                tw = draw.textlength(lbl, font=f_lbl)
                draw.text((cx - tw / 2, y0 + 537), lbl, fill=(250, 234, 198), font=f_lbl)
        else:
            tw = draw.textlength(row_lbl, font=f_lbl)
            draw.text((W / 2 - tw / 2, y0 + 537), row_lbl, fill=(250, 234, 198), font=f_lbl)

    Path(out_preview).parent.mkdir(parents=True, exist_ok=True)
    canvas.save(out_preview)
    print(f"Saved lineup showcase -> {out_preview}")
