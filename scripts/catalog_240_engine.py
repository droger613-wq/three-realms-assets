"""Data-driven KayKit-style LITE 3D character generator engine for 角色圖鑑240 (A02–F04).

Produces:
- models/catalog_<sheet>/<id>.glb   (lite 3-anim rigged GLB: Idle_Rig, Walking_A_Rig, 1H_Melee_Attack_Chop_Rig;
                                      or 3 custom looping anims for slime/dragon/quadruped monsters)
- blend/catalog_<sheet>.blend       (compact packed .blend w/ NLA stripped)
- previews/catalog_<sheet>_thumbs.png (5x2 zoomed portrait contact sheet excluding StudioFloor)
"""
import math
from pathlib import Path
import sys

import bpy

BASE_DIR = Path(__file__).resolve().parent.parent
sys.path.insert(0, str(BASE_DIR / "scripts"))
import render_utils as ru
import char_kitbash_utils as ck
import art_char_helpers as ah

PUV = ck.load_palette_uv()


def _darken(rgb, f=0.68):
    return tuple(max(0, min(255, int(c * f))) for c in rgb)


def _lighten(rgb, f=1.18):
    return tuple(max(0, min(255, int(c * f))) for c in rgb)


def _make_action(arm, name, frames):
    act = bpy.data.actions.new(name)
    act.use_fake_user = True
    arm.animation_data.action = act
    for pb in arm.pose.bones:
        pb.rotation_mode = 'XYZ'
        pb.rotation_euler = (0, 0, 0)
        pb.location = (0, 0, 0)
        pb.scale = (1, 1, 1)
    for f, pdict in frames:
        for bn, vals in pdict.items():
            pb = arm.pose.bones[bn]
            pb.rotation_euler = vals.get("r", (0, 0, 0))
            pb.location = vals.get("l", (0, 0, 0))
            pb.scale = vals.get("s", (1, 1, 1))
            pb.keyframe_insert("rotation_euler", frame=f)
            pb.keyframe_insert("location", frame=f)
            pb.keyframe_insert("scale", frame=f)
    return act


def _build_slime(spec, out_glb):
    bpy.ops.wm.read_factory_settings(use_empty=True)
    m_pal = ru.make_palette_material(f"{spec['id']}_pal", ck.PALETTE_PNG, roughness=0.22, specular=0.62)
    m_body = ah.srgb_mat("sl_body", spec["primary"], roughness=0.14)
    m_acc = ah.srgb_mat("sl_acc", spec["accent"], roughness=0.28, metallic=0.65)
    m_gold = ah.srgb_mat("sl_gold", (246, 200, 62), roughness=0.22, metallic=0.88)
    m_eye = ah.srgb_mat("sl_eye", (22, 24, 34), roughness=0.10)
    m_hi = ah.srgb_mat("sl_hi", (252, 252, 255), roughness=0.10, emission_strength=0.6)
    m_chk = ah.srgb_mat("sl_chk", (248, 132, 162), roughness=0.55)
    m_mth = ah.srgb_mat("sl_mth", (226, 78, 98), roughness=0.40)
    m_sec = ah.srgb_mat("sl_sec", spec["secondary"], roughness=0.68)
    sx, sy, sz = spec.get("scale", (1.0, 1.0, 1.0))

    bpy.ops.object.armature_add(location=(0, 0, 0))
    arm = bpy.context.active_object
    arm.name = "SlimeRig"
    bpy.ops.object.mode_set(mode='EDIT')
    ebs = arm.data.edit_bones
    br = ebs[0]; br.name = "Root"; br.head, br.tail = (0, 0, 0), (0, 0, 0.2)
    bb = ebs.new("Body"); bb.head, bb.tail, bb.parent = (0, 0, 0), (0, 0, 0.85), br
    bt = ebs.new("Top"); bt.head, bt.tail, bt.parent = (0, 0, 0.85), (0, 0, 1.25), bb
    bpy.ops.object.mode_set(mode='OBJECT')

    parts = [
        ah.tag_vg(ck.add_sphere("SlBody", 0.54, (0, 0, 0.46), (1.08, 1.04, 0.90), seg=18, ring=12, mat=m_body, flat=False), "Body"),
        ah.tag_vg(ck.add_sphere("SlPad", 0.14, (0, 0, 0.12), (1.0, 1.0, 0.5), seg=8, ring=5, swatch="slime_aqua", puv=PUV, mat=m_pal), "Body"),
        ah.tag_vg(ck.add_sphere("SlMouth", 0.088, (0, -0.52, 0.34), (1.15, 0.38, 0.72), mat=m_mth), "Body"),
    ]
    for side in (-1, 1):
        parts.extend([
            ah.tag_vg(ck.add_sphere(f"SlEye_{side}", 0.068, (side * 0.19, -0.50, 0.47), (0.85, 0.55, 1.1), mat=m_eye), "Body"),
            ah.tag_vg(ck.add_sphere(f"SlHi_{side}", 0.023, (side * 0.175, -0.545, 0.505), mat=m_hi), "Body"),
            ah.tag_vg(ck.add_sphere(f"SlChk_{side}", 0.062, (side * 0.30, -0.44, 0.37), (1.15, 0.38, 0.65), mat=m_chk), "Body"),
        ])
    ha = spec.get("head_acc", ())
    ba = spec.get("body_acc", ())
    if "crown" in ha:
        parts.append(ah.tag_vg(ck.add_torus("SlCrB", 0.22, 0.048, (0, -0.02, 0.92), mat=m_gold), "Top"))
        for i in range(5):
            a = i * (2 * math.pi / 5) - math.pi / 2
            parts.append(ah.tag_vg(ck.add_cone(f"SlCrP_{i}", 0.065, 0.012, 0.25, 5, (math.cos(a) * 0.22, -0.02 + math.sin(a) * 0.22, 1.08), mat=m_gold), "Top"))
        parts.append(ah.tag_vg(ck.add_sphere("SlCrG", 0.058, (0, -0.27, 0.94), mat=m_acc), "Top"))
    if "cape_collar" in ba:
        parts.append(ah.tag_vg(ck.add_cone("SlCape", 0.62, 0.36, 0.48, 12, (0, 0.08, 0.36), mat=m_sec), "Body"))
        parts.append(ah.tag_vg(ck.add_torus("SlCol", 0.44, 0.058, (0, 0.0, 0.56), mat=m_gold), "Body"))
    if "shell" in ba:
        parts.append(ah.tag_vg(ck.add_sphere("SlShell", 0.44, (0, 0.26, 0.46), (1.06, 0.72, 0.92), mat=m_sec), "Body"))

    mesh = ck.join_objects(parts, f"{spec['id']}_Mesh")
    bpy.context.view_layer.update()
    min_z = min((mesh.matrix_world @ v.co).z for v in mesh.data.vertices)
    for v in mesh.data.vertices:
        v.co.z -= min_z
    mesh.data.update()
    mesh.parent = arm
    mesh.matrix_parent_inverse = arm.matrix_world.inverted()
    mesh.modifiers.new(name="Armature", type='ARMATURE').object = arm
    arm.scale = (sx, sy, sz)
    arm.animation_data_create()
    idle = _make_action(arm, "Idle_Rig", [
        (1, {"Body": {"s": (1, 1, 1)}}),
        (12, {"Body": {"s": (1.08, 1.08, 0.88)}, "Top": {"l": (0, 0, -0.07)}}),
        (24, {"Body": {"s": (0.95, 0.95, 1.08)}, "Top": {"l": (0, 0, 0.06)}}),
        (36, {"Body": {"s": (1, 1, 1)}}),
    ])
    _make_action(arm, "Walking_A_Rig", [
        (1, {"Body": {"s": (1.10, 1.10, 0.86)}}),
        (10, {"Body": {"l": (0, 0, 0.30), "s": (0.92, 0.92, 1.10)}}),
        (20, {"Body": {"s": (1, 1, 1)}}),
    ])
    _make_action(arm, "1H_Melee_Attack_Chop_Rig", [
        (1, {"Body": {"l": (0, 0, 0)}}),
        (8, {"Body": {"l": (0, -0.24, 0.18), "r": (0.25, 0, 0)}}),
        (18, {"Body": {"l": (0, 0, 0)}}),
    ])
    arm.animation_data.action = idle
    bpy.context.scene.frame_set(1)
    bpy.ops.file.pack_all()
    bpy.ops.export_scene.gltf(filepath=str(out_glb), export_format='GLB', export_yup=True, export_apply=False,
                              export_skins=True, export_animations=True, export_animation_mode='ACTIONS',
                              export_nla_strips=False, export_materials='EXPORT')
    print(f"Exported LITE SLIME -> {out_glb}")
    return out_glb


def _build_dragon_creature(spec, out_glb):
    bpy.ops.wm.read_factory_settings(use_empty=True)
    m_pal = ru.make_palette_material(f"{spec['id']}_pal", ck.PALETTE_PNG, roughness=0.68, specular=0.30)
    m_body = ah.srgb_mat("dr_body", spec["primary"], roughness=0.58)
    m_belly = ah.srgb_mat("dr_belly", spec["secondary"], roughness=0.72)
    m_wing = ah.srgb_mat("dr_wing", spec["accent"], roughness=0.62)
    m_horn = ah.srgb_mat("dr_horn", (240, 228, 204), roughness=0.54)
    m_eye = ah.srgb_mat("dr_eye", spec.get("eye_rgb", (34, 152, 142)), roughness=0.12)
    m_hi = ah.srgb_mat("dr_hi", (252, 254, 255), roughness=0.10, emission_strength=0.6)
    m_gold = ah.srgb_mat("dr_gold", (244, 198, 66), roughness=0.22, metallic=0.88)
    sx, sy, sz = spec.get("scale", (1.0, 1.0, 1.0))

    bpy.ops.object.armature_add(location=(0, 0, 0))
    arm = bpy.context.active_object
    arm.name = "DragonRig"
    bpy.ops.object.mode_set(mode='EDIT')
    ebs = arm.data.edit_bones
    br = ebs[0]; br.name = "Root"; br.head, br.tail = (0, 0, 0), (0, 0, 0.25)
    def nb(n, h, t, p):
        b = ebs.new(n); b.head, b.tail, b.parent = h, t, p; return b
    bb = nb("Body", (0, 0, 0.2), (0, 0, 0.7), br)
    nb("Head", (0, -0.04, 0.7), (0, -0.08, 1.24), bb)
    nb("WingL", (0.24, 0.16, 0.6), (0.72, 0.26, 0.8), bb)
    nb("WingR", (-0.24, 0.16, 0.6), (-0.72, 0.26, 0.8), bb)
    nb("Tail", (0, 0.24, 0.32), (0, 0.8, 0.44), bb)
    bpy.ops.object.mode_set(mode='OBJECT')

    parts = ah.build_mini_dragon_parts(
        "CDrg", 1.0, (0, 0, 0), m_body, m_belly, m_wing, m_horn, m_eye, m_hi,
        m_collar=m_wing if "scarf" in spec.get("body_acc", ()) else None,
        m_bell=m_gold if "scarf" in spec.get("body_acc", ()) else None,
        m_pal=m_pal, puv=PUV,
    )
    if "shell" in spec.get("body_acc", ()):
        parts.append(ck.add_sphere("DrShell", 0.38, (0, 0.18, 0.46), (1.05, 0.78, 0.96), mat=m_belly))
    for o in parts:
        nm = o.name
        if any(k in nm for k in ("_Head", "_Snout", "_Jaw", "_Eye", "_Horn", "_EarFin")):
            ah.tag_vg(o, "Head")
        elif "_W" in nm and nm.endswith("_1"):
            ah.tag_vg(o, "WingL")
        elif "_W" in nm and nm.endswith("_-1"):
            ah.tag_vg(o, "WingR")
        elif "_Tail" in nm:
            ah.tag_vg(o, "Tail")
        else:
            ah.tag_vg(o, "Body")

    mesh = ck.join_objects(parts, f"{spec['id']}_Mesh")
    bpy.context.view_layer.update()
    min_z = min((mesh.matrix_world @ v.co).z for v in mesh.data.vertices)
    for v in mesh.data.vertices:
        v.co.z -= min_z
    mesh.data.update()
    mesh.parent = arm
    mesh.matrix_parent_inverse = arm.matrix_world.inverted()
    mesh.modifiers.new(name="Armature", type='ARMATURE').object = arm
    arm.scale = (sx, sy, sz)
    arm.animation_data_create()
    idle = _make_action(arm, "Idle_Rig", [
        (1, {"Body": {"l": (0, 0, 0)}, "WingL": {"r": (0, 0.08, 0)}, "WingR": {"r": (0, -0.08, 0)}}),
        (16, {"Body": {"l": (0, 0, 0.06)}, "WingL": {"r": (0, -0.26, 0)}, "WingR": {"r": (0, 0.26, 0)}}),
        (31, {"Body": {"l": (0, 0, 0)}, "WingL": {"r": (0, 0.08, 0)}, "WingR": {"r": (0, -0.08, 0)}}),
    ])
    _make_action(arm, "Walking_A_Rig", [
        (1, {"Body": {"r": (0.06, 0, 0.08)}, "WingL": {"r": (0, -0.18, 0)}, "WingR": {"r": (0, 0.18, 0)}}),
        (10, {"Body": {"r": (0.06, 0, 0), "l": (0, 0, 0.09)}, "WingL": {"r": (0, 0.22, 0)}, "WingR": {"r": (0, -0.22, 0)}}),
        (20, {"Body": {"r": (0.06, 0, -0.08)}, "WingL": {"r": (0, -0.18, 0)}, "WingR": {"r": (0, 0.18, 0)}}),
    ])
    _make_action(arm, "1H_Melee_Attack_Chop_Rig", [
        (1, {"Body": {"l": (0, 0, 0)}}),
        (10, {"Body": {"l": (0, -0.24, 0.18), "r": (0.2, 0, 0)}, "WingL": {"r": (0, -0.4, 0)}, "WingR": {"r": (0, 0.4, 0)}}),
        (20, {"Body": {"l": (0, 0, 0)}}),
    ])
    arm.animation_data.action = idle
    bpy.context.scene.frame_set(1)
    bpy.ops.file.pack_all()
    bpy.ops.export_scene.gltf(filepath=str(out_glb), export_format='GLB', export_yup=True, export_apply=False,
                              export_skins=True, export_animations=True, export_animation_mode='ACTIONS',
                              export_nla_strips=False, export_materials='EXPORT')
    print(f"Exported LITE DRAGON -> {out_glb}")
    return out_glb


def _build_humanoid(spec, out_glb):
    base_glb = spec.get("base", "Rogue.glb")
    preset = spec.get("preset", "slim_female")
    prefix = base_glb.replace("_Hooded", "").replace(".glb", "")
    is_hooded = base_glb == "Rogue_Hooded.glb"
    head_name = "Rogue_Head_Hooded" if is_hooded else f"{prefix}_Head"
    keep_cape = spec.get("keep_cape", False)
    ba = spec.get("body_acc", ())
    ha = spec.get("head_acc", ())
    no_legs = ("spider_legs" in ba) or ("tail_snake" in ba) or ("tail_fish" in ba)

    keep = {head_name, f"{prefix}_Body", f"{prefix}_ArmLeft", f"{prefix}_ArmRight"}
    if not no_legs:
        keep.update({f"{prefix}_LegLeft", f"{prefix}_LegRight"})
    if keep_cape:
        keep.add(f"{prefix}_Cape")

    bpy.ops.wm.read_factory_settings(use_empty=True)
    bpy.ops.import_scene.gltf(filepath=str(ck.KAYKIT_CHARS / base_glb))
    arm = bpy.data.objects["Rig"]
    arm.data.pose_position = 'REST'
    bpy.context.view_layer.update()
    ck.remove_kaykit_extras(keep)
    ck.reshape_body_preset(prefix, preset)
    if is_hooded:
        hd = bpy.data.objects.get("Rogue_Head_Hooded")
        if hd:
            for v in hd.data.vertices:
                v.co.x *= 0.94; v.co.y *= 0.94; v.co.z = 1.241 + (v.co.z - 1.241) * 0.94
            hd.data.update()
    bpy.context.view_layer.update()

    skin = spec.get("skin", (242, 206, 178))
    hair = spec.get("hair", (118, 74, 42))
    prim = spec.get("primary", (76, 118, 86))
    sec = spec.get("secondary", (226, 214, 192))
    acc = spec.get("accent", (232, 186, 68))
    boot = spec.get("boot", (88, 56, 36))
    leather = (112, 72, 42)
    tex_out = ck.CHAR_TEX_DIR / f"{spec['id']}.png"

    if prefix == "Knight":
        ov = {
            (0, 0): (skin, _darken(skin, 0.85)),
            (1, 0): (hair, _darken(hair, 0.72)),
            (3, 0): (prim, _darken(prim, 0.72)),
            (7, 0): (acc, _darken(acc, 0.72)),
            (0, 1): (sec, _darken(sec, 0.72)),
            (6, 0): (leather, _darken(leather, 0.72)),
            (7, 1): (boot, _darken(boot, 0.72)),
            (2, 1): (acc, _darken(acc, 0.72)),
        }
        src_tex = "knight_texture.png"
    elif prefix == "Mage":
        ov = {
            (0, 0): (skin, _darken(skin, 0.85)),
            (1, 0): (hair, _darken(hair, 0.72)),
            (0, 1): (prim, _darken(prim, 0.72)),
            (1, 1): (sec, _darken(sec, 0.72)),
            (2, 1): (sec, _darken(sec, 0.72)),
            (4, 0): (acc, _darken(acc, 0.72)),
            (5, 0): (acc, _darken(acc, 0.72)),
            (3, 0): (acc, _darken(acc, 0.72)),
            (3, 2): (boot, _darken(boot, 0.72)),
        }
        src_tex = "mage_texture.png"
    elif prefix == "Barbarian":
        ov = {
            (0, 0): (skin, _darken(skin, 0.85)),
            (1, 0): (hair, _darken(hair, 0.72)),
            (2, 0): ((36, 26, 20), (18, 12, 10)),
            (3, 0): (acc, _darken(acc, 0.72)),
            (6, 0): (leather, _darken(leather, 0.72)),
            (7, 0): (boot, _darken(boot, 0.72)),
            (0, 1): (prim, _darken(prim, 0.72)),
            (1, 1): (skin, _darken(skin, 0.85)),
            (2, 1): (sec, _darken(sec, 0.72)),
            (7, 2): (skin, _darken(skin, 0.85)),
            (3, 2): (boot, _darken(boot, 0.72)),
        }
        src_tex = "barbarian_texture.png"
    else:  # Rogue
        ov = {
            (0, 0): (skin, _darken(skin, 0.85)),
            (1, 0): (hair, _darken(hair, 0.72)),
            (0, 1): (prim, _darken(prim, 0.72)),
            (1, 1): (sec, _darken(sec, 0.72)),
            (5, 2): (skin, _darken(skin, 0.85)),
            (6, 0): (leather, _darken(leather, 0.72)),
            (3, 2): (boot, _darken(boot, 0.72)),
        }
        src_tex = "rogue_texture.png"

    tex = ck.recolor_kaykit_atlas(ck.KAYKIT_TEXS / src_tex, tex_out, ov)
    ck.swap_character_texture(tex, f"{spec['id']}_mat")

    m_skin = ah.srgb_mat("m_skin", skin, roughness=0.72)
    m_hair = ah.srgb_mat("m_hair", hair, roughness=0.68)
    m_prim = ah.srgb_mat("m_prim", prim, roughness=0.74)
    m_sec = ah.srgb_mat("m_sec", sec, roughness=0.78)
    m_acc = ah.srgb_mat("m_acc", acc, roughness=0.28, metallic=0.72)
    m_boot = ah.srgb_mat("m_boot", boot, roughness=0.80)
    m_leath = ah.srgb_mat("m_leath", leather, roughness=0.82)
    m_steel = ah.srgb_mat("m_steel", (184, 192, 204), roughness=0.26, metallic=0.88)
    m_wood = ah.srgb_mat("m_wood", (132, 84, 44), roughness=0.76)
    m_gold = ah.srgb_mat("m_gold", (242, 196, 66), roughness=0.24, metallic=0.88)
    m_white = ah.srgb_mat("m_white", (248, 246, 242), roughness=0.80)
    m_cream = ah.srgb_mat("m_cream", (244, 234, 214), roughness=0.84)
    m_blk = ah.srgb_mat("m_blk", (30, 26, 30), roughness=0.76)
    m_glow = ah.srgb_mat("m_glow", spec.get("glow_rgb", acc), roughness=0.12, emission_strength=1.25)

    hb = ck.measure_head_rest(bpy.data.objects[head_name])
    h = []
    if not is_hooded and "helm_visor" not in ha and "helm_plume" not in ha and "mushroom_cap" not in ha:
        h.extend(ah.add_hair_cap_and_back("H", hb, m_hair, back_len=0.76 if "long_hair" in ha else 0.44, back_w=1.18, side_locks=("long_hair" in ha or "braids" in ha)))
    if "spiky" in ha:
        for sx, sz, tilt in ((-0.22, 0.14, -0.4), (0.0, 0.18, 0.0), (0.22, 0.14, 0.4)):
            h.append(ck.add_cone(f"Sp_{sx}", 0.12, 0.02, 0.28, 6, (sx, -0.02, hb["zmax"] + sz - 0.05), rot=(math.radians(-16), tilt, 0), mat=m_hair))
    if "bun" in ha:
        h.append(ck.add_sphere("Bun", 0.19, (0, 0.12, hb["zmax"] + 0.10), mat=m_hair))
    if "braids" in ha:
        for s in (-1, 1):
            h.extend(ah.add_chain(f"Br_{s}", [(s * 0.37, -0.02, hb["cz"] - 0.04, 0.09, m_hair), (s * 0.39, -0.06, hb["cz"] - 0.30, 0.08, m_hair), (s * 0.35, -0.08, hb["cz"] - 0.52, 0.05, m_hair)], seg=7))
    if "beard_v" in ha:
        h.extend(ah.add_full_beard("BdV", hb, m_hair, length=0.46, width=1.12))
    if "beard_short" in ha:
        h.append(ck.add_sphere("BdS", 0.24, (0, hb["nose_y"] + 0.14, hb["zmin"] + 0.08), (1.16, 0.54, 0.46), mat=m_hair))
    if "glasses" in ha:
        for gx in (-0.15, 0.15):
            h.append(ck.add_torus(f"Gl_{gx}", 0.090, 0.014, (gx, hb["nose_y"] - 0.01, hb["cz"] + 0.01), rot=(math.radians(90), 0, 0), mat=m_gold))
        h.append(ck.add_box("GlB", (0.12, 0.02, 0.02), (0, hb["nose_y"] - 0.01, hb["cz"] + 0.01), mat=m_gold))
    if "crown" in ha:
        h.append(ck.add_torus("CrB", 0.42, 0.04, (0, 0.0, hb["zmax"] - 0.04), mat=m_gold))
        for i in range(5):
            a = i * (2 * math.pi / 5) - math.pi / 2
            h.append(ck.add_cone(f"CrP_{i}", 0.075, 0.012, 0.24, 5, (math.cos(a) * 0.40, math.sin(a) * 0.40, hb["zmax"] + 0.10), mat=m_gold))
    if "tiara" in ha or "laurel" in ha:
        h.append(ck.add_torus("Ti", 0.43, 0.032, (0, -0.02, hb["zmax"] - 0.23), mat=m_gold))
        h.append(ck.add_sphere("TiG", 0.056, (0, hb["ymin"] - 0.03, hb["zmax"] - 0.23), mat=m_glow))
    if "straw_hat" in ha:
        h.extend([ck.add_cone("StB", 0.76, 0.42, 0.08, 12, (0, 0, hb["zmax"] - 0.08), mat=m_cream),
                  ck.add_cone("StT", 0.42, 0.34, 0.26, 12, (0, 0, hb["zmax"] + 0.08), mat=m_cream),
                  ck.add_torus("StR", 0.42, 0.036, (0, 0, hb["zmax"] - 0.02), mat=m_acc)])
    if "witch_hat" in ha:
        h.extend([ck.add_cone("WtB", 0.74, 0.40, 0.10, 12, (0, 0.02, hb["zmax"] - 0.10), rot=(math.radians(-6), 0.06, 0), mat=m_prim),
                  ck.add_cone("WtT", 0.40, 0.06, 0.66, 10, (0.04, 0.08, hb["zmax"] + 0.24), rot=(math.radians(-16), 0.14, 0), mat=m_prim),
                  ck.add_torus("WtR", 0.40, 0.042, (0, 0.02, hb["zmax"] - 0.02), mat=m_acc)])
    if "chef_hat" in ha:
        h.extend([ck.add_cone("ChB", 0.36, 0.38, 0.28, 12, (0, 0.02, hb["zmax"] + 0.04), mat=m_white),
                  ck.add_sphere("ChP", 0.42, (0, 0.02, hb["zmax"] + 0.30), (1.1, 1.06, 0.72), mat=m_white)])
    if "beanie" in ha:
        h.extend([ck.add_sphere("BnD", 0.48, (0, 0.04, hb["zmax"] - 0.12), (1.04, 1.06, 0.62), mat=m_prim),
                  ck.add_torus("BnC", 0.47, 0.064, (0, 0.02, hb["zmax"] - 0.24), mat=m_prim)])
    if "bandana" in ha or "turban" in ha:
        h.append(ck.add_torus("Bnd", 0.46, 0.065, (0, 0.02, hb["zmax"] - 0.16), mat=m_acc))
        if "turban" in ha:
            h.append(ck.add_sphere("Trb", 0.46, (0, 0.02, hb["zmax"] - 0.04), (1.08, 1.06, 0.66), mat=m_sec))
            h.append(ck.add_sphere("TrbG", 0.072, (0, hb["ymin"] - 0.05, hb["zmax"] - 0.04), mat=m_glow))
    if "pirate_hat" in ha:
        h.extend([ck.add_cone("PirB", 0.68, 0.36, 0.18, 3, (0, 0.0, hb["zmax"] - 0.02), rot=(0, 0, math.radians(-90)), mat=m_boot),
                  ck.add_sphere("PirSk", 0.09, (0, -0.34, hb["zmax"] + 0.02), mat=m_white)])
    if "helm_plume" in ha or "helm_visor" in ha:
        h.extend([ck.add_sphere("HlD", 0.49, (0, 0.02, hb["zmax"] - 0.14), (1.06, 1.08, 0.72), mat=m_steel),
                  ck.add_torus("HlR", 0.48, 0.048, (0, 0.02, hb["zmax"] - 0.28), scale=(1.08, 1.12, 0.65), mat=m_prim)])
        if "helm_plume" in ha:
            h.extend(ah.add_chain("Plm", [(0, 0.02, hb["zmax"] + 0.28, 0.09, m_acc), (0, 0.20, hb["zmax"] + 0.42, 0.10, m_acc), (0, 0.40, hb["zmax"] + 0.26, 0.05, m_acc)], seg=7))
    if "mushroom_cap" in ha:
        h.extend([ck.add_sphere("MshC", 0.66, (0, 0.0, hb["zmax"] - 0.06), (1.12, 1.12, 0.62), mat=m_prim),
                  ck.add_sphere("MshS1", 0.14, (-0.28, -0.38, hb["zmax"] + 0.14), mat=m_white),
                  ck.add_sphere("MshS2", 0.12, (0.30, -0.26, hb["zmax"] + 0.18), mat=m_white)])
    if "leaf_crown" in ha:
        h.append(ck.add_torus("LfCr", 0.44, 0.040, (0, 0, hb["zmax"] - 0.18), mat=m_acc))
        for i in range(4):
            a = math.radians(-50 + i * 33)
            h.append(ck.add_cone(f"Lf_{i}", 0.07, 0.012, 0.20, 5, (math.sin(a) * 0.42, -math.cos(a) * 0.34, hb["zmax"] - 0.08), mat=m_acc))
    if "ribbon_bow" in ha:
        h.append(ck.add_sphere("RwC", 0.08, (0, 0.20, hb["zmax"] + 0.06), mat=m_gold))
        for s in (-1, 1):
            h.append(ck.add_cone(f"Rw_{s}", 0.15, 0.04, 0.28, 6, (s * 0.21, 0.22, hb["zmax"] + 0.08), rot=(0, math.radians(-s * 82), 0), scale=(0.65, 0.45, 1.0), mat=m_acc))
    if "head_skull" in ha:
        h.append(ck.add_sphere("HSk", 0.11, (0, -0.02, hb["zmax"] + 0.08), mat=m_white))
    if "feathers" in ha:
        for fx, tilt, mm in ((0.22, 26, m_acc), (0.0, 0, m_white), (-0.22, -26, m_prim)):
            h.append(ck.add_cone(f"Fea_{fx}", 0.07, 0.012, 0.42, 5, (fx, 0.08, hb["zmax"] + 0.22), rot=(0, math.radians(tilt), 0), scale=(0.4, 1.0, 1.0), mat=mm))
    if "eye_glow" in ha:
        for s in (-1, 1):
            h.append(ck.add_sphere(f"EgS_{s}", 0.095, (s * 0.18, hb["nose_y"] + 0.01, hb["cz"] - 0.11), (1.0, 0.45, 1.05), mat=m_blk))
            h.append(ck.add_sphere(f"EgG_{s}", 0.048, (s * 0.18, hb["nose_y"] - 0.03, hb["cz"] - 0.11), mat=m_glow))
    if "ninja_mask" in ha:
        h.append(ck.add_box("NjM", (0.58, 0.14, 0.22), (0, hb["nose_y"] + 0.04, hb["cz"] - 0.18), mat=m_blk, bevel=0.02))
    if "ears_elf" in ha:
        h.extend(ah.add_elf_ears("El", hb, m_skin, length=0.40))
    if "ears_goblin" in ha:
        h.extend(ah.add_goblin_ears("Gb", hb, m_skin, length=0.46))
    if any(t in ha for t in ("ears_cat", "ears_fox", "ears_wolf", "ears_dog")):
        ear_m = m_hair if "ears_fox" in ha or "ears_wolf" in ha else m_skin
        for s in (-1, 1):
            h.append(ck.add_cone(f"AEar_{s}", 0.14, 0.03, 0.34, 6, (s * 0.27, -0.02, hb["zmax"] + 0.10), rot=(math.radians(-6), math.radians(s * 20), 0), scale=(0.95, 0.50, 1.0), mat=ear_m))
            h.append(ck.add_cone(f"AEarI_{s}", 0.08, 0.014, 0.22, 5, (s * 0.27, -0.06, hb["zmax"] + 0.08), rot=(math.radians(-6), math.radians(s * 20), 0), scale=(0.8, 0.3, 0.9), mat=m_cream))
        if "ears_fox" in ha or "ears_wolf" in ha:
            h.append(ck.add_sphere("Snout", 0.11, (0, hb["nose_y"] - 0.05, hb["cz"] - 0.11), (0.95, 1.22, 0.68), mat=m_cream))
            h.append(ck.add_sphere("Nose", 0.042, (0, hb["nose_y"] - 0.15, hb["cz"] - 0.09), mat=m_blk))
    if "ears_bunny" in ha:
        for s in (-1, 1):
            h.append(ck.add_sphere(f"BunEar_{s}", 0.11, (s * 0.20, 0.0, hb["zmax"] + 0.26), (0.72, 0.42, 2.35), rot=(0, math.radians(s * 10), 0), mat=m_hair))
    if "ears_bear" in ha:
        for s in (-1, 1):
            h.append(ck.add_sphere(f"BrEar_{s}", 0.13, (s * 0.36, 0.0, hb["zmax"] + 0.01), (1.0, 0.58, 1.0), mat=m_hair))
            h.append(ck.add_sphere(f"BrEarI_{s}", 0.075, (s * 0.36, -0.05, hb["zmax"] + 0.01), (0.9, 0.4, 0.9), mat=m_cream))
    if "ears_deer" in ha or "horns_ram" in ha or "horns_bull" in ha or "horns_demon" in ha or "horns_dragon" in ha:
        hm = m_wood if "ears_deer" in ha or "horns_ram" in ha else (m_blk if "horns_demon" in ha else m_cream)
        for s in (-1, 1):
            h.extend(ah.add_chain(f"Hrn_{s}", [
                (s * 0.24, 0.0, hb["zmax"] - 0.02, 0.09, hm),
                (s * 0.44, 0.04, hb["zmax"] + 0.16, 0.075, hm),
                (s * 0.48, 0.14 if "horns_ram" in ha else -0.02, hb["zmax"] + (0.04 if "horns_ram" in ha else 0.44), 0.04, hm),
            ], seg=7))
    if "beak" in ha:
        h.append(ck.add_cone("Beak", 0.11, 0.015, 0.24, 5, (0, hb["nose_y"] - 0.08, hb["cz"] - 0.10), rot=(math.radians(-98), 0, 0), mat=m_gold))
    if "tusks" in ha:
        for s in (-1, 1):
            h.append(ck.add_cone(f"Tusk_{s}", 0.05, 0.012, 0.20, 6, (s * 0.15, hb["nose_y"] - 0.04, hb["cz"] - 0.16), rot=(math.radians(-18), math.radians(-s * 10), 0), mat=m_cream))
    if h:
        ah.bind_hair_back(h, "HeadAcc", arm, "head")

    c = []
    if "apron" in ba:
        c.append(ck.add_box("Apron", (0.56 if preset in ("broad_male", "stout_dwarf") else 0.46, 0.09, 0.58), (0, -0.38 if preset in ("broad_male", "stout_dwarf") else -0.32, 0.65), mat=m_sec, bevel=0.02))
    if "scarf" in ba:
        c.append(ck.add_torus("Scarf", 0.34, 0.085, (0, 0.0, 1.18), mat=m_acc))
    if "fur_collar" in ba:
        c.append(ck.add_torus("FurCol", 0.42, 0.11, (0, 0.02, 1.17), scale=(1.1, 1.0, 0.85), mat=m_cream))
    if "sash" in ba:
        c.append(ck.add_torus("Sash", 0.34, 0.072, (0, 0.0, 0.68), mat=m_acc))
    if "beads" in ba:
        for i in range(7):
            a = math.radians(-60 + i * 20)
            c.append(ck.add_sphere(f"Bd_{i}", 0.048, (math.sin(a) * 0.30, -0.34, 1.02 - math.cos(a) * 0.18), mat=m_acc if i % 2 == 0 else m_cream))
    if "cross_med" in ba:
        c.append(ck.add_box("CrV", (0.06, 0.035, 0.20), (0.16, -0.44, 0.98), mat=m_acc))
        c.append(ck.add_box("CrH", (0.18, 0.035, 0.06), (0.16, -0.44, 0.98), mat=m_acc))
    if "pauldron_iron" in ba or "pauldron_spike" in ba or "pauldron_fur" in ba:
        pm = m_steel if "pauldron_iron" in ba else (m_blk if "pauldron_spike" in ba else m_cream)
        for s in (-1, 1):
            c.append(ck.add_sphere(f"Pld_{s}", 0.28, (s * 0.50, 0.0, 1.12), (1.04, 1.10, 0.78), mat=pm))
            if "pauldron_spike" in ba:
                c.append(ck.add_cone(f"PldSp_{s}", 0.06, 0.012, 0.24, 5, (s * 0.66, 0.0, 1.28), rot=(0, math.radians(s * 34), 0), mat=m_steel))
    if "quiver" in ba:
        c.extend(ah.build_quiver_back((-0.14, 0.36, 0.94), m_leath, m_wood, m_acc))
    if "backpack" in ba:
        c.append(ck.add_box("Pack", (0.56, 0.34, 0.58), (0, 0.42, 0.90), mat=m_leath, bevel=0.05))
    if "coin_bag" in ba:
        c.append(ck.add_sphere("CBag", 0.16, (-0.38, -0.06, 0.50), (0.95, 0.92, 1.12), mat=m_cream))
    if "wings_angel" in ba or "wings_bird" in ba or "wings_bat" in ba or "wings_dragon" in ba:
        wm = m_white if "wings_angel" in ba else (m_prim if "wings_bird" in ba else m_acc)
        for s in (-1, 1):
            for i, (dz, ang, ln) in enumerate(((0.16, 36, 0.58), (0.02, 56, 0.52), (-0.12, 74, 0.42))):
                c.append(ck.add_box(f"Wg_{s}_{i}", (ln, 0.05, 0.16), (s * (0.26 + ln * 0.38), 0.34, 1.00 + dz),
                                    rot=(math.radians(12), math.radians(-s * (90 - ang)), math.radians(-s * 14)), mat=wm, bevel=0.018))
    if "shell" in ba:
        c.append(ck.add_sphere("Shl", 0.46, (0, 0.40, 0.88), (1.0, 0.62, 1.12), mat=m_sec))
    if "pot_side" in ba:
        c.append(ck.add_cone("PotS", 0.22, 0.22, 0.32, 10, (0.44, -0.32, 0.72), mat=m_steel))
    if c:
        ah.bind_hair_back(c, "BodyAcc", arm, "chest")

    hp = []
    if "spider_legs" in ba:
        hp.extend(ah.build_spider_lower_body(m_prim, m_boot, m_acc, m_glow, gothic_lace=False))
    elif "tail_snake" in ba:
        hp.extend(ah.add_chain("Snk", [(0, 0.0, 0.46, 0.30, m_prim), (0, 0.24, 0.24, 0.28, m_prim), (0.22, 0.46, 0.14, 0.22, m_sec), (0.46, 0.30, 0.10, 0.14, m_acc)], seg=9))
    elif "tail_fish" in ba:
        hp.extend(ah.add_chain("FshT", [(0, 0.0, 0.46, 0.28, m_prim), (0, 0.16, 0.20, 0.24, m_prim), (0, 0.42, 0.12, 0.16, m_acc)], seg=9))
        hp.append(ck.add_cone("FshFin", 0.28, 0.08, 0.28, 5, (0, 0.62, 0.16), rot=(math.radians(82), 0, 0), scale=(1.0, 0.3, 1.0), mat=m_acc))
    if any(t in ba for t in ("tail_fox", "tail_wolf", "tail_cat", "tail_dog", "tail_lizard", "tail_dragon")):
        tm = m_hair if any(t in ba for t in ("tail_fox", "tail_wolf", "tail_cat", "tail_dog")) else m_prim
        thick = 0.17 if "tail_fox" in ba or "tail_wolf" in ba else 0.095
        hp.extend(ah.add_chain("Tl", [(0, 0.30, 0.48, thick * 0.65, tm), (0.04, 0.54, 0.42, thick, tm), (0.08, 0.78, 0.58, thick * 1.1, tm), (0.10, 0.90, 0.80, thick * 0.65, m_cream)], seg=8))
    if "tail_bunny" in ba:
        hp.append(ck.add_sphere("BnTl", 0.17, (0, 0.36, 0.46), mat=m_white))
    if "centaur_body" in ba:
        hp.append(ck.add_sphere("CnBody", 0.42, (0, 0.48, 0.58), (0.95, 1.48, 0.82), mat=m_boot))
        for cx in (-0.28, 0.28):
            for cy in (0.16, 0.84):
                hp.append(ck.add_cone(f"CnL_{cx}_{cy}", 0.075, 0.06, 0.56, 7, (cx, cy, 0.28), mat=m_boot))
    if hp:
        ah.bind_hair_back(hp, "HipsAcc", arm, "hips")

    rh = spec.get("r_hand", "none")
    ra = ah.hand_anchor("r", preset)
    r_parts = []
    if rh == "sword":
        r_parts = ah.build_sword_right(ra, m_steel, m_gold, m_leath, length=0.88)
    elif rh == "spear":
        r_parts = ah.build_spear_right(ra, m_wood, m_steel, m_tassel=m_acc)
    elif rh == "axe":
        r_parts = ah.build_battleaxe_right(ra, m_wood, m_steel, m_leath)
    elif rh == "hammer":
        r_parts = ah.build_warhammer_right(ra, m_wood, m_steel, m_gold)
    elif rh == "dagger":
        r_parts = ah.build_dagger(ra, "r", m_steel, m_gold, m_leath, m_gem=m_glow)
    elif rh in ("staff_gem", "staff_heal", "staff_fire", "staff_water", "staff_wind", "staff_earth", "staff_skull"):
        r_parts = ah.build_staff_right(ra, m_wood, lambda p: [ck.add_sphere("StG", 0.12, (p[0] + 0.10, p[1], p[2]), mat=m_white if rh == "staff_skull" else m_glow)], top_len=0.92, bot_len=0.48)
    elif rh == "pickaxe":
        hx, hy, hz = ra
        r_parts = [ck.add_cone("PkS", 0.03, 0.032, 0.98, 7, (hx + 0.18, hy - 0.14, hz), rot=(math.radians(40), math.radians(90), 0), mat=m_wood),
                   ck.add_box("PkH", (0.10, 0.10, 0.52), (hx + 0.44, hy - 0.28, hz), mat=m_steel, bevel=0.015)]
    elif rh == "broom":
        r_parts = ah.build_broom_right(ra, m_wood, m_cream, m_acc)
    elif rh == "spatula" or rh == "ladle":
        r_parts = ah.build_spatula_right(ra, m_wood, m_steel)
    elif rh == "crook":
        r_parts = ah.build_staff_right(ra, m_wood, lambda p: ah.add_chain("Cr", [(p[0], p[1], p[2], 0.035, m_wood), (p[0] + 0.18, p[1] - 0.06, p[2], 0.032, m_wood), (p[0] + 0.18, p[1] - 0.22, p[2], 0.028, m_wood)], seg=6), top_len=0.90, bot_len=0.48)
    elif rh == "banner":
        r_parts = ah.build_staff_right(ra, m_wood, lambda p: [ck.add_box("Bnr", (0.38, 0.04, 0.50), (p[0] + 0.04, p[1] - 0.06, p[2] + 0.24), mat=m_acc)], top_len=1.02, bot_len=0.48)
    elif rh == "lute" or rh == "book" or rh == "scroll" or rh == "lantern" or rh == "potion":
        hx, hy, hz = ra
        r_parts = [ck.add_sphere("RHProp", 0.15 if rh != "scroll" else 0.08, (hx + 0.18, hy - 0.08, hz), (1.0, 0.65, 1.15), mat=m_glow if rh in ("lantern", "potion") else m_wood)]
    if r_parts:
        ah.bind_hair_back(r_parts, "RHandProp", arm, "handslot.r")

    lh = spec.get("l_hand", "none")
    la = ah.hand_anchor("l", preset)
    l_parts = []
    if lh == "bow":
        l_parts = ah.build_bow_left(la, m_wood, m_cream, m_gold, span=0.46)
    elif lh == "shield_cross" or lh == "shield_round":
        l_parts = ah.build_shield_left(la, m_gold, m_prim, m_gold)
    elif lh == "dagger":
        l_parts = ah.build_dagger(la, "l", m_steel, m_gold, m_leath, m_gem=m_glow)
    elif lh == "med_box":
        l_parts = ah.build_firstaid_box_left(la, m_white, m_acc, m_leath)
    elif lh == "abacus":
        l_parts = ah.build_abacus_left(la, m_wood, m_gold, m_boot)
    elif lh in ("basket", "sack", "book", "lantern", "scroll", "potion", "flower", "bread"):
        lx, ly, lz = la
        l_parts = [ck.add_sphere("LHProp", 0.16, (lx + 0.18, ly - 0.04, lz + 0.04), (1.0, 0.9, 1.0), mat=m_glow if lh in ("lantern", "potion", "flower") else m_cream)]
    if l_parts:
        ah.bind_hair_back(l_parts, "LHandProp", arm, "handslot.l")

    ah.finalize_and_export_character_lite(arm, out_glb, spec.get("scale", (1.0, 1.0, 1.0)))
    return out_glb


def build_sheet(sheet_id, title, subtitle, specs):
    """Build 10 lite GLBs, save compact .blend, and render 5x2 zoomed thumbnail grid."""
    out_dir = BASE_DIR / "models" / f"catalog_{sheet_id}"
    out_dir.mkdir(parents=True, exist_ok=True)
    out_blend = BASE_DIR / "blend" / f"catalog_{sheet_id}.blend"
    out_thumbs = BASE_DIR / "previews" / f"catalog_{sheet_id}_thumbs.png"
    entries = []
    lineup_specs = []
    for i, sp in enumerate(specs):
        gp = out_dir / f"{sp['id']}.glb"
        kind = sp.get("base", "Rogue.glb")
        if kind == "slime":
            _build_slime(sp, gp)
        elif kind == "dragon":
            _build_dragon_creature(sp, gp)
        else:
            _build_humanoid(sp, gp)
        entries.append((gp, sp["label"]))
        lineup_specs.append((gp, sp["label"], -9.0 + i * 2.0, "Idle_Rig", ()))

    # Save compact packed .blend (NLA stripped)
    scene, _, used_actions = ah._build_scene_no_nla(lineup_specs, width=1280, height=480, samples=20)
    ck.prune_unused_actions(used_actions)
    ru.save_packed_blend(out_blend)

    # Render crisp zoomed 5x2 thumbnail contact sheet
    ah.render_catalog_grid(entries, out_thumbs, title, subtitle, cols=5, rows=2, tmp_prefix=sheet_id)
    print(f"=== SHEET {sheet_id.upper()} DONE ({len(entries)} GLBs) ===")
    return out_blend, out_thumbs
