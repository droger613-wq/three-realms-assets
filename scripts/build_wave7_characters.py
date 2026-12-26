"""Build Wave 7 Characters & Monsters:
- Item #2: Lika (char_29_lika.glb) & Old Jack (char_30_old_jack.glb) in models/characters_art/
- Item #4: Black Crystal Beast Boss (boss_black_crystal_beast.glb) in models/monsters/
- Item #3: 4 Low-Poly Mobs (<= 1,500 tris STRICTLY, rigged with Idle_Rig, Walking_A_Rig, 1H_Melee_Attack_Chop_Rig):
    - mob_boar_lp.glb
    - mob_wolf_lp.glb
    - mob_bat_lp.glb
    - mob_goblin_lp.glb
Saves blend/wave7_chars_and_mobs.blend and previews/wave7_chars_and_mobs.png.
"""
import math
from pathlib import Path
import sys

import bmesh
import bpy

BASE_DIR = Path(__file__).resolve().parent.parent
sys.path.insert(0, str(BASE_DIR / "scripts"))
import render_utils as ru
import char_kitbash_utils as ck
import art_char_helpers as ah
import catalog_240_engine as ce

OUT_CHAR = BASE_DIR / "models" / "characters_art"
OUT_MON = BASE_DIR / "models" / "monsters"
OUT_BLEND = BASE_DIR / "blend" / "wave7_chars_and_mobs.blend"
OUT_PREV = BASE_DIR / "previews" / "wave7_chars_and_mobs.png"
for d in (OUT_CHAR, OUT_MON, OUT_BLEND.parent, OUT_PREV.parent):
    d.mkdir(parents=True, exist_ok=True)


def _lp_box(name, size, loc, rot=(0, 0, 0), mat=None):
    bpy.ops.mesh.primitive_cube_add(size=1.0, location=loc, rotation=rot)
    o = bpy.context.active_object
    o.name = name
    o.scale = size
    bpy.ops.object.transform_apply(location=False, rotation=False, scale=True)
    ru.set_flat_shading(o, True)
    o.data.materials.append(mat)
    return o


def _lp_cone(name, r1, r2, depth, verts, loc, rot=(0, 0, 0), mat=None):
    bpy.ops.mesh.primitive_cone_add(vertices=verts, radius1=r1, radius2=r2, depth=depth, location=loc, rotation=rot)
    o = bpy.context.active_object
    o.name = name
    ru.set_flat_shading(o, True)
    o.data.materials.append(mat)
    return o


def _lp_ico(name, radius, loc, scale=(1, 1, 1), rot=(0, 0, 0), subdiv=1, mat=None):
    bpy.ops.mesh.primitive_ico_sphere_add(subdivisions=subdiv, radius=radius, location=loc, rotation=rot)
    o = bpy.context.active_object
    o.name = name
    o.scale = scale
    bpy.ops.object.transform_apply(location=False, rotation=False, scale=True)
    ru.set_flat_shading(o, True)
    o.data.materials.append(mat)
    return o


def _count_tris(obj):
    bm = bmesh.new()
    bm.from_mesh(obj.data)
    bmesh.ops.triangulate(bm, faces=bm.faces[:])
    n = len(bm.faces)
    bm.free()
    return n


def _export_rigged_mob(arm, parts, mesh_name, out_glb, scale=(1.0, 1.0, 1.0), actions_fn=None):
    mesh = ck.join_objects(parts, mesh_name)
    bpy.context.view_layer.update()
    min_z = min((mesh.matrix_world @ v.co).z for v in mesh.data.vertices)
    for v in mesh.data.vertices:
        v.co.z -= min_z
    mesh.data.update()
    tris = _count_tris(mesh)
    mesh.parent = arm
    mesh.matrix_parent_inverse = arm.matrix_world.inverted()
    mesh.modifiers.new(name="Armature", type='ARMATURE').object = arm
    arm.scale = scale
    arm.animation_data_create()
    idle = actions_fn(arm)
    arm.animation_data.action = idle
    bpy.context.scene.frame_set(1)
    bpy.ops.file.pack_all()
    bpy.ops.export_scene.gltf(
        filepath=str(out_glb), export_format='GLB', export_yup=True, export_apply=False,
        export_skins=True, export_animations=True, export_animation_mode='ACTIONS',
        export_nla_strips=False, export_materials='EXPORT',
    )
    print(f"Exported MOB {out_glb.name} | tris={tris} | scale={scale}")
    return out_glb, tris


def _quadruped_armature(name="QuadRig"):
    bpy.ops.object.armature_add(location=(0, 0, 0))
    arm = bpy.context.active_object
    arm.name = name
    bpy.ops.object.mode_set(mode='EDIT')
    ebs = arm.data.edit_bones
    br = ebs[0]; br.name = "Root"; br.head, br.tail = (0, 0, 0), (0, 0, 0.2)
    def nb(n, h, t, p):
        b = ebs.new(n); b.head, b.tail, b.parent = h, t, p; return b
    bb = nb("Body", (0, 0.15, 0.55), (0, -0.35, 0.62), br)
    nb("Head", (0, -0.35, 0.62), (0, -0.72, 0.68), bb)
    nb("Tail", (0, 0.38, 0.58), (0, 0.72, 0.68), bb)
    nb("LegFL", (0.18, -0.22, 0.42), (0.18, -0.22, 0.05), bb)
    nb("LegFR", (-0.18, -0.22, 0.42), (-0.18, -0.22, 0.05), bb)
    nb("LegBL", (0.18, 0.24, 0.42), (0.18, 0.24, 0.05), bb)
    nb("LegBR", (-0.18, 0.24, 0.42), (-0.18, 0.24, 0.05), bb)
    bpy.ops.object.mode_set(mode='OBJECT')
    return arm


def _quadruped_actions(arm):
    idle = ce._make_action(arm, "Idle_Rig", [
        (1, {"Body": {"l": (0, 0, 0)}, "Head": {"r": (0, 0, 0)}, "Tail": {"r": (0, 0, 0.12)}}),
        (16, {"Body": {"l": (0, 0, -0.03)}, "Head": {"r": (0.06, 0, 0)}, "Tail": {"r": (0, 0, -0.12)}}),
        (31, {"Body": {"l": (0, 0, 0)}, "Head": {"r": (0, 0, 0)}, "Tail": {"r": (0, 0, 0.12)}}),
    ])
    ce._make_action(arm, "Walking_A_Rig", [
        (1, {"Body": {"l": (0, 0, 0.03)}, "LegFL": {"r": (0.45, 0, 0)}, "LegBR": {"r": (0.45, 0, 0)}, "LegFR": {"r": (-0.45, 0, 0)}, "LegBL": {"r": (-0.45, 0, 0)}, "Tail": {"r": (0, 0, 0.18)}}),
        (10, {"Body": {"l": (0, 0, -0.02)}, "LegFL": {"r": (-0.45, 0, 0)}, "LegBR": {"r": (-0.45, 0, 0)}, "LegFR": {"r": (0.45, 0, 0)}, "LegBL": {"r": (0.45, 0, 0)}, "Tail": {"r": (0, 0, -0.18)}}),
        (20, {"Body": {"l": (0, 0, 0.03)}, "LegFL": {"r": (0.45, 0, 0)}, "LegBR": {"r": (0.45, 0, 0)}, "LegFR": {"r": (-0.45, 0, 0)}, "LegBL": {"r": (-0.45, 0, 0)}, "Tail": {"r": (0, 0, 0.18)}}),
    ])
    ce._make_action(arm, "1H_Melee_Attack_Chop_Rig", [
        (1, {"Body": {"l": (0, 0, 0)}, "Head": {"r": (0, 0, 0)}}),
        (7, {"Body": {"l": (0, -0.22, 0.14), "r": (-0.18, 0, 0)}, "Head": {"r": (0.32, 0, 0)}}),
        (16, {"Body": {"l": (0, 0, 0)}, "Head": {"r": (0, 0, 0)}}),
    ])
    return idle


def build_mob_boar():
    bpy.ops.wm.read_factory_settings(use_empty=True)
    m_fur = ah.srgb_mat("boar_fur", (118, 76, 48), roughness=0.84)
    m_dark = ah.srgb_mat("boar_dark", (68, 44, 30), roughness=0.86)
    m_snout = ah.srgb_mat("boar_snout", (212, 138, 128), roughness=0.68)
    m_tusk = ah.srgb_mat("boar_tusk", (246, 238, 212), roughness=0.45)
    m_eye = ah.srgb_mat("boar_eye", (28, 22, 22), roughness=0.20)
    arm = _quadruped_armature("BoarRig")
    parts = [
        ah.tag_vg(_lp_ico("BBody", 0.36, (0, 0.04, 0.48), (0.86, 1.28, 0.88), subdiv=1, mat=m_fur), "Body"),
        ah.tag_vg(_lp_box("BMane", (0.14, 0.56, 0.14), (0, -0.04, 0.80), mat=m_dark), "Body"),
        ah.tag_vg(_lp_box("BHead", (0.42, 0.38, 0.36), (0, -0.44, 0.52), mat=m_fur), "Head"),
        ah.tag_vg(_lp_cone("BSnout", 0.13, 0.10, 0.16, 6, (0, -0.68, 0.44), rot=(math.radians(90), 0, 0), mat=m_snout), "Head"),
        ah.tag_vg(_lp_cone("BTail", 0.05, 0.02, 0.24, 5, (0, 0.54, 0.56), rot=(math.radians(-62), 0, 0), mat=m_dark), "Tail"),
    ]
    for s in (-1, 1):
        parts.extend([
            ah.tag_vg(_lp_cone(f"BEar_{s}", 0.07, 0.02, 0.16, 4, (s * 0.16, -0.34, 0.76), rot=(0, math.radians(s * 24), 0), mat=m_dark), "Head"),
            ah.tag_vg(_lp_cone(f"BTusk_{s}", 0.042, 0.01, 0.22, 5, (s * 0.15, -0.66, 0.42), rot=(math.radians(-42), math.radians(-s * 18), 0), mat=m_tusk), "Head"),
            ah.tag_vg(_lp_box(f"BEye_{s}", (0.05, 0.04, 0.05), (s * 0.16, -0.61, 0.58), mat=m_eye), "Head"),
            ah.tag_vg(_lp_box(f"BLegF_{s}", (0.12, 0.12, 0.34), (s * 0.18, -0.20, 0.17), mat=m_dark), "LegFL" if s > 0 else "LegFR"),
            ah.tag_vg(_lp_box(f"BLegB_{s}", (0.13, 0.14, 0.34), (s * 0.18, 0.26, 0.17), mat=m_dark), "LegBL" if s > 0 else "LegBR"),
        ])
    return _export_rigged_mob(arm, parts, "MobBoar_Mesh", OUT_MON / "mob_boar_lp.glb", (1.0, 1.0, 1.0), _quadruped_actions)


def build_mob_wolf():
    bpy.ops.wm.read_factory_settings(use_empty=True)
    m_fur = ah.srgb_mat("wolf_fur", (134, 142, 156), roughness=0.80)
    m_dark = ah.srgb_mat("wolf_dark", (76, 82, 94), roughness=0.84)
    m_chest = ah.srgb_mat("wolf_chest", (226, 228, 232), roughness=0.82)
    m_eye = ah.srgb_mat("wolf_eye", (252, 204, 62), roughness=0.18, emission_strength=0.8)
    m_nose = ah.srgb_mat("wolf_nose", (32, 30, 34), roughness=0.35)
    arm = _quadruped_armature("WolfRig")
    parts = [
        ah.tag_vg(_lp_box("WBody", (0.36, 0.78, 0.34), (0, 0.04, 0.54), mat=m_fur), "Body"),
        ah.tag_vg(_lp_box("WChest", (0.38, 0.28, 0.30), (0, -0.28, 0.56), mat=m_chest), "Body"),
        ah.tag_vg(_lp_box("WHead", (0.34, 0.34, 0.30), (0, -0.46, 0.68), mat=m_fur), "Head"),
        ah.tag_vg(_lp_cone("WSnout", 0.12, 0.06, 0.26, 5, (0, -0.72, 0.63), rot=(math.radians(90), 0, 0), mat=m_chest), "Head"),
        ah.tag_vg(_lp_box("WNose", (0.06, 0.05, 0.05), (0, -0.84, 0.65), mat=m_nose), "Head"),
        ah.tag_vg(_lp_cone("WTail", 0.09, 0.03, 0.44, 5, (0, 0.60, 0.66), rot=(math.radians(-52), 0, 0), mat=m_dark), "Tail"),
    ]
    for s in (-1, 1):
        parts.extend([
            ah.tag_vg(_lp_cone(f"WEar_{s}", 0.07, 0.015, 0.20, 4, (s * 0.12, -0.42, 0.90), rot=(0, math.radians(s * 12), 0), mat=m_dark), "Head"),
            ah.tag_vg(_lp_box(f"WEye_{s}", (0.05, 0.03, 0.05), (s * 0.11, -0.63, 0.72), mat=m_eye), "Head"),
            ah.tag_vg(_lp_box(f"WLegF_{s}", (0.10, 0.10, 0.44), (s * 0.14, -0.24, 0.22), mat=m_dark), "LegFL" if s > 0 else "LegFR"),
            ah.tag_vg(_lp_box(f"WLegB_{s}", (0.10, 0.11, 0.44), (s * 0.14, 0.28, 0.22), mat=m_dark), "LegBL" if s > 0 else "LegBR"),
        ])
    return _export_rigged_mob(arm, parts, "MobWolf_Mesh", OUT_MON / "mob_wolf_lp.glb", (1.05, 1.05, 1.05), _quadruped_actions)


def build_mob_bat():
    bpy.ops.wm.read_factory_settings(use_empty=True)
    m_body = ah.srgb_mat("bat_body", (88, 62, 118), roughness=0.72)
    m_wing = ah.srgb_mat("bat_wing", (56, 40, 78), roughness=0.68)
    m_eye = ah.srgb_mat("bat_eye", (255, 212, 68), roughness=0.15, emission_strength=1.4)
    m_fang = ah.srgb_mat("bat_fang", (250, 248, 242), roughness=0.35)
    bpy.ops.object.armature_add(location=(0, 0, 0))
    arm = bpy.context.active_object
    arm.name = "BatRig"
    bpy.ops.object.mode_set(mode='EDIT')
    ebs = arm.data.edit_bones
    br = ebs[0]; br.name = "Root"; br.head, br.tail = (0, 0, 0), (0, 0, 0.2)
    bb = ebs.new("Body"); bb.head, bb.tail, bb.parent = (0, 0, 0.75), (0, 0, 1.15), br
    wl = ebs.new("WingL"); wl.head, wl.tail, wl.parent = (0.16, 0, 0.98), (0.82, 0, 1.12), bb
    wr = ebs.new("WingR"); wr.head, wr.tail, wr.parent = (-0.16, 0, 0.98), (-0.82, 0, 1.12), bb
    bpy.ops.object.mode_set(mode='OBJECT')
    parts = [
        ah.tag_vg(_lp_ico("BtBody", 0.24, (0, 0, 0.92), (0.95, 0.85, 1.08), subdiv=1, mat=m_body), "Body"),
    ]
    for s in (-1, 1):
        parts.extend([
            ah.tag_vg(_lp_cone(f"BtEar_{s}", 0.08, 0.015, 0.24, 4, (s * 0.14, 0.0, 1.24), rot=(0, math.radians(s * 18), 0), mat=m_body), "Body"),
            ah.tag_vg(_lp_box(f"BtEye_{s}", (0.05, 0.04, 0.05), (s * 0.09, -0.20, 0.98), mat=m_eye), "Body"),
            ah.tag_vg(_lp_cone(f"BtFang_{s}", 0.025, 0.005, 0.08, 4, (s * 0.06, -0.21, 0.86), rot=(math.radians(180), 0, 0), mat=m_fang), "Body"),
            ah.tag_vg(_lp_box(f"BtWing1_{s}", (0.48, 0.04, 0.26), (s * 0.40, 0.02, 1.00), rot=(0, math.radians(-s * 14), 0), mat=m_wing), "WingL" if s > 0 else "WingR"),
            ah.tag_vg(_lp_cone(f"BtWing2_{s}", 0.16, 0.02, 0.42, 4, (s * 0.72, 0.02, 0.98), rot=(0, math.radians(s * 96), 0), mat=m_wing), "WingL" if s > 0 else "WingR"),
        ])

    def _bat_acts(a):
        idle = ce._make_action(a, "Idle_Rig", [
            (1, {"Body": {"l": (0, 0, 0)}, "WingL": {"r": (0, -0.35, 0)}, "WingR": {"r": (0, 0.35, 0)}}),
            (10, {"Body": {"l": (0, 0, 0.12)}, "WingL": {"r": (0, 0.42, 0)}, "WingR": {"r": (0, -0.42, 0)}}),
            (20, {"Body": {"l": (0, 0, 0)}, "WingL": {"r": (0, -0.35, 0)}, "WingR": {"r": (0, 0.35, 0)}}),
        ])
        ce._make_action(a, "Walking_A_Rig", [
            (1, {"Body": {"l": (0, 0, 0.06), "r": (0.12, 0, 0)}, "WingL": {"r": (0, -0.48, 0)}, "WingR": {"r": (0, 0.48, 0)}}),
            (8, {"Body": {"l": (0, 0, 0.20), "r": (0.12, 0, 0)}, "WingL": {"r": (0, 0.50, 0)}, "WingR": {"r": (0, -0.50, 0)}}),
            (16, {"Body": {"l": (0, 0, 0.06), "r": (0.12, 0, 0)}, "WingL": {"r": (0, -0.48, 0)}, "WingR": {"r": (0, 0.48, 0)}}),
        ])
        ce._make_action(a, "1H_Melee_Attack_Chop_Rig", [
            (1, {"Body": {"l": (0, 0, 0)}}),
            (6, {"Body": {"l": (0, -0.26, -0.10), "r": (0.35, 0, 0)}, "WingL": {"r": (0, -0.60, 0)}, "WingR": {"r": (0, 0.60, 0)}}),
            (14, {"Body": {"l": (0, 0, 0)}}),
        ])
        return idle

    return _export_rigged_mob(arm, parts, "MobBat_Mesh", OUT_MON / "mob_bat_lp.glb", (1.0, 1.0, 1.0), _bat_acts)


def build_mob_goblin():
    bpy.ops.wm.read_factory_settings(use_empty=True)
    m_skin = ah.srgb_mat("gob_skin", (112, 174, 68), roughness=0.72)
    m_cloth = ah.srgb_mat("gob_cloth", (128, 84, 46), roughness=0.84)
    m_wood = ah.srgb_mat("gob_wood", (112, 72, 38), roughness=0.80)
    m_eye = ah.srgb_mat("gob_eye", (248, 212, 68), roughness=0.18, emission_strength=0.6)
    m_dark = ah.srgb_mat("gob_dark", (52, 42, 32), roughness=0.86)
    bpy.ops.object.armature_add(location=(0, 0, 0))
    arm = bpy.context.active_object
    arm.name = "GoblinRig"
    bpy.ops.object.mode_set(mode='EDIT')
    ebs = arm.data.edit_bones
    br = ebs[0]; br.name = "Root"; br.head, br.tail = (0, 0, 0), (0, 0, 0.2)
    def nb(n, h, t, p):
        b = ebs.new(n); b.head, b.tail, b.parent = h, t, p; return b
    bb = nb("Body", (0, 0, 0.34), (0, 0, 0.78), br)
    nb("Head", (0, 0, 0.78), (0, 0, 1.18), bb)
    al = nb("ArmL", (0.26, 0, 0.74), (0.38, 0, 0.42), bb)
    ar = nb("ArmR", (-0.26, 0, 0.74), (-0.38, 0, 0.42), bb)
    nb("LegL", (0.12, 0, 0.36), (0.12, 0, 0.04), bb)
    nb("LegR", (-0.12, 0, 0.36), (-0.12, 0, 0.04), bb)
    bpy.ops.object.mode_set(mode='OBJECT')
    parts = [
        ah.tag_vg(_lp_box("GBody", (0.42, 0.28, 0.42), (0, 0, 0.56), mat=m_cloth), "Body"),
        ah.tag_vg(_lp_ico("GHead", 0.26, (0, 0, 0.98), (1.06, 0.96, 0.94), subdiv=1, mat=m_skin), "Head"),
        ah.tag_vg(_lp_cone("GNose", 0.06, 0.02, 0.16, 4, (0, -0.28, 0.96), rot=(math.radians(-90), 0, 0), mat=m_skin), "Head"),
        ah.tag_vg(_lp_cone("GClub", 0.08, 0.04, 0.56, 6, (-0.34, -0.18, 0.54), rot=(math.radians(-62), 0, 0), mat=m_wood), "ArmR"),
    ]
    for s in (-1, 1):
        parts.extend([
            ah.tag_vg(_lp_cone(f"GEar_{s}", 0.07, 0.015, 0.32, 4, (s * 0.34, 0.0, 1.02), rot=(0, math.radians(s * 78), 0), mat=m_skin), "Head"),
            ah.tag_vg(_lp_box(f"GEye_{s}", (0.06, 0.04, 0.06), (s * 0.10, -0.22, 1.02), mat=m_eye), "Head"),
            ah.tag_vg(_lp_box(f"GArm_{s}", (0.14, 0.14, 0.34), (s * 0.30, 0, 0.58), mat=m_skin), "ArmL" if s > 0 else "ArmR"),
            ah.tag_vg(_lp_box(f"GLeg_{s}", (0.14, 0.14, 0.34), (s * 0.12, 0, 0.17), mat=m_dark), "LegL" if s > 0 else "LegR"),
        ])

    def _gob_acts(a):
        idle = ce._make_action(a, "Idle_Rig", [
            (1, {"Body": {"l": (0, 0, 0)}, "ArmR": {"r": (0.1, 0, 0)}}),
            (16, {"Body": {"l": (0, 0, -0.04)}, "ArmR": {"r": (-0.15, 0, 0)}}),
            (31, {"Body": {"l": (0, 0, 0)}, "ArmR": {"r": (0.1, 0, 0)}}),
        ])
        ce._make_action(a, "Walking_A_Rig", [
            (1, {"Body": {"l": (0, 0, 0.04)}, "LegL": {"r": (0.48, 0, 0)}, "LegR": {"r": (-0.48, 0, 0)}, "ArmL": {"r": (-0.35, 0, 0)}, "ArmR": {"r": (0.35, 0, 0)}}),
            (10, {"Body": {"l": (0, 0, -0.02)}, "LegL": {"r": (-0.48, 0, 0)}, "LegR": {"r": (0.48, 0, 0)}, "ArmL": {"r": (0.35, 0, 0)}, "ArmR": {"r": (-0.35, 0, 0)}}),
            (20, {"Body": {"l": (0, 0, 0.04)}, "LegL": {"r": (0.48, 0, 0)}, "LegR": {"r": (-0.48, 0, 0)}, "ArmL": {"r": (-0.35, 0, 0)}, "ArmR": {"r": (0.35, 0, 0)}}),
        ])
        ce._make_action(a, "1H_Melee_Attack_Chop_Rig", [
            (1, {"ArmR": {"r": (0, 0, 0)}}),
            (7, {"ArmR": {"r": (-1.35, 0, 0)}, "Body": {"r": (-0.12, 0, 0)}}),
            (12, {"ArmR": {"r": (0.65, 0, 0)}, "Body": {"r": (0.18, 0, 0)}}),
            (20, {"ArmR": {"r": (0, 0, 0)}, "Body": {"r": (0, 0, 0)}}),
        ])
        return idle

    return _export_rigged_mob(arm, parts, "MobGoblin_Mesh", OUT_MON / "mob_goblin_lp.glb", (0.95, 0.95, 0.92), _gob_acts)


def build_boss_black_crystal_beast():
    bpy.ops.wm.read_factory_settings(use_empty=True)
    m_obs = ah.srgb_mat("boss_obs", (38, 32, 48), roughness=0.38, metallic=0.35)
    m_pur = ah.srgb_mat("boss_pur", (118, 46, 178), roughness=0.18, emission_strength=0.95)
    m_mag = ah.srgb_mat("boss_mag", (242, 68, 214), roughness=0.12, emission_strength=1.9)
    m_horn = ah.srgb_mat("boss_horn", (62, 48, 78), roughness=0.28, metallic=0.45)
    bpy.ops.object.armature_add(location=(0, 0, 0))
    arm = bpy.context.active_object
    arm.name = "BossCrystalBeastRig"
    bpy.ops.object.mode_set(mode='EDIT')
    ebs = arm.data.edit_bones
    br = ebs[0]; br.name = "Root"; br.head, br.tail = (0, 0, 0), (0, 0, 0.3)
    def nb(n, h, t, p):
        b = ebs.new(n); b.head, b.tail, b.parent = h, t, p; return b
    bb = nb("Body", (0, 0, 0.65), (0, 0, 1.55), br)
    nb("Head", (0, -0.25, 1.55), (0, -0.55, 2.05), bb)
    nb("ArmL", (0.68, 0, 1.48), (1.05, -0.15, 0.68), bb)
    nb("ArmR", (-0.68, 0, 1.48), (-1.05, -0.15, 0.68), bb)
    nb("LegL", (0.36, 0.05, 0.72), (0.38, 0.05, 0.08), bb)
    nb("LegR", (-0.36, 0.05, 0.72), (-0.38, 0.05, 0.08), bb)
    nb("Tail", (0, 0.45, 0.78), (0, 1.35, 0.52), bb)
    bpy.ops.object.mode_set(mode='OBJECT')

    parts = [
        ah.tag_vg(_lp_ico("BsTorso", 0.76, (0, 0.0, 1.24), (1.08, 0.88, 0.92), subdiv=1, mat=m_obs), "Body"),
        ah.tag_vg(_lp_ico("BsCore", 0.24, (0, -0.62, 1.28), (0.9, 0.55, 1.15), subdiv=1, mat=m_mag), "Body"),
        ah.tag_vg(_lp_box("BsHead", (0.68, 0.64, 0.54), (0, -0.44, 1.78), mat=m_obs), "Head"),
        ah.tag_vg(_lp_box("BsJaw", (0.56, 0.42, 0.22), (0, -0.56, 1.48), mat=m_obs), "Head"),
        ah.tag_vg(_lp_cone("BsTail1", 0.26, 0.14, 0.78, 6, (0, 0.78, 0.72), rot=(math.radians(-105), 0, 0), mat=m_obs), "Tail"),
        ah.tag_vg(_lp_cone("BsTailTip", 0.16, 0.02, 0.58, 5, (0, 1.24, 0.64), rot=(math.radians(-68), 0, 0), mat=m_pur), "Tail"),
    ]
    # Dorsal glowing crystal spikes
    for cx, cy, cz, h, rx, ry, mm in (
        (0.0, 0.28, 1.88, 0.96, -24, 0, m_pur),
        (0.28, 0.34, 1.74, 0.74, -30, 22, m_mag),
        (-0.28, 0.34, 1.74, 0.74, -30, -22, m_mag),
        (0.0, 0.52, 1.48, 0.68, -48, 0, m_pur),
    ):
        parts.append(ah.tag_vg(_lp_cone(f"BsSpk_{cx}_{cy}", 0.15, 0.02, h, 5, (cx, cy, cz), rot=(math.radians(rx), math.radians(ry), 0), mat=mm), "Body"))

    for s in (-1, 1):
        al = "ArmL" if s > 0 else "ArmR"
        ll = "LegL" if s > 0 else "LegR"
        parts.extend([
            ah.tag_vg(_lp_cone(f"BsHorn_{s}", 0.12, 0.015, 0.64, 5, (s * 0.32, -0.34, 2.22), rot=(math.radians(-22), math.radians(s * 28), 0), mat=m_horn), "Head"),
            ah.tag_vg(_lp_box(f"BsEye_{s}", (0.14, 0.06, 0.09), (s * 0.18, -0.77, 1.84), mat=m_mag), "Head"),
            ah.tag_vg(_lp_ico(f"BsShld_{s}", 0.38, (s * 0.78, 0.0, 1.48), (1.0, 1.0, 0.85), subdiv=1, mat=m_obs), al),
            ah.tag_vg(_lp_cone(f"BsShSp_{s}", 0.11, 0.02, 0.58, 5, (s * 0.96, 0.06, 1.82), rot=(0, math.radians(s * 34), 0), mat=m_pur), al),
            ah.tag_vg(_lp_box(f"BsArm_{s}", (0.34, 0.36, 0.76), (s * 0.92, -0.10, 0.96), mat=m_obs), al),
            ah.tag_vg(_lp_cone(f"BsClaw_{s}", 0.10, 0.015, 0.34, 4, (s * 0.92, -0.32, 0.60), rot=(math.radians(-70), 0, 0), mat=m_mag), al),
            ah.tag_vg(_lp_box(f"BsLeg_{s}", (0.36, 0.38, 0.68), (s * 0.38, 0.06, 0.34), mat=m_obs), ll),
        ])

    def _boss_acts(a):
        idle = ce._make_action(a, "Idle_Rig", [
            (1, {"Body": {"l": (0, 0, 0)}, "Head": {"r": (0, 0, 0)}, "ArmL": {"r": (0, 0, 0)}, "ArmR": {"r": (0, 0, 0)}}),
            (18, {"Body": {"l": (0, 0, -0.09)}, "Head": {"r": (0.10, 0, 0)}, "ArmL": {"r": (0.12, 0, -0.08)}, "ArmR": {"r": (0.12, 0, 0.08)}}),
            (36, {"Body": {"l": (0, 0, 0)}, "Head": {"r": (0, 0, 0)}, "ArmL": {"r": (0, 0, 0)}, "ArmR": {"r": (0, 0, 0)}}),
        ])
        ce._make_action(a, "Walking_A_Rig", [
            (1, {"Body": {"l": (0, 0, 0.08)}, "LegL": {"r": (0.38, 0, 0)}, "LegR": {"r": (-0.38, 0, 0)}, "ArmL": {"r": (-0.32, 0, 0)}, "ArmR": {"r": (0.32, 0, 0)}}),
            (12, {"Body": {"l": (0, 0, -0.04)}, "LegL": {"r": (-0.38, 0, 0)}, "LegR": {"r": (0.38, 0, 0)}, "ArmL": {"r": (0.32, 0, 0)}, "ArmR": {"r": (-0.32, 0, 0)}}),
            (24, {"Body": {"l": (0, 0, 0.08)}, "LegL": {"r": (0.38, 0, 0)}, "LegR": {"r": (-0.38, 0, 0)}, "ArmL": {"r": (-0.32, 0, 0)}, "ArmR": {"r": (0.32, 0, 0)}}),
        ])
        ce._make_action(a, "1H_Melee_Attack_Chop_Rig", [
            (1, {"Body": {"r": (0, 0, 0)}, "ArmR": {"r": (0, 0, 0)}, "ArmL": {"r": (0, 0, 0)}}),
            (10, {"Body": {"r": (-0.22, 0, 0), "l": (0, 0, 0.16)}, "ArmR": {"r": (-1.25, 0, 0)}, "ArmL": {"r": (-1.25, 0, 0)}}),
            (18, {"Body": {"r": (0.28, 0, 0), "l": (0, -0.25, -0.08)}, "ArmR": {"r": (0.55, 0, 0)}, "ArmL": {"r": (0.55, 0, 0)}}),
            (28, {"Body": {"r": (0, 0, 0)}, "ArmR": {"r": (0, 0, 0)}, "ArmL": {"r": (0, 0, 0)}}),
        ])
        return idle

    return _export_rigged_mob(arm, parts, "BossBlackCrystalBeast_Mesh", OUT_MON / "boss_black_crystal_beast.glb", (1.28, 1.28, 1.28), _boss_acts)


def main():
    # Lika & Old Jack (Wave 5 art-matched lite 3-anim)
    sp_lika = dict(
        id="char_29_lika", label="Lika (莉卡)", base="Rogue.glb", preset="slim_female", scale=(0.94, 0.94, 0.96),
        skin=(250, 222, 198), hair=(146, 86, 48), primary=(48, 134, 128), secondary=(248, 242, 228),
        accent=(242, 192, 68), boot=(86, 54, 36), head_acc=("braids", "ribbon_bow"), body_acc=("apron", "scarf"),
        r_hand="scroll", l_hand="lantern", keep_cape=False, glow_rgb=(255, 214, 108),
    )
    sp_jack = dict(
        id="char_30_old_jack", label="Old Jack (老傑)", base="Barbarian.glb", preset="stout_dwarf", scale=(1.04, 1.04, 0.92),
        skin=(238, 196, 166), hair=(218, 216, 212), primary=(108, 86, 58), secondary=(236, 226, 206),
        accent=(224, 178, 68), boot=(74, 48, 32), head_acc=("beard_v", "glasses", "beanie"), body_acc=("scarf",),
        r_hand="crook", l_hand="lantern", keep_cape=False, glow_rgb=(255, 204, 96),
    )
    p_lika = OUT_CHAR / "char_29_lika.glb"
    p_jack = OUT_CHAR / "char_30_old_jack.glb"
    ce._build_humanoid(sp_lika, p_lika)
    ce._build_humanoid(sp_jack, p_jack)

    p_boss, t_boss = build_boss_black_crystal_beast()
    p_boar, t_boar = build_mob_boar()
    p_wolf, t_wolf = build_mob_wolf()
    p_bat, t_bat = build_mob_bat()
    p_gob, t_gob = build_mob_goblin()

    assert max(t_boar, t_wolf, t_bat, t_gob) <= 1500, f"Low-poly mob exceeded 1500 tris: {(t_boar, t_wolf, t_bat, t_gob)}"
    print(f"MOB TRIS CHECK OK: boar={t_boar} wolf={t_wolf} bat={t_bat} goblin={t_gob} boss={t_boss}")

    entries = [
        (p_lika, "Lika (Wave 7)"),
        (p_jack, "Old Jack (Wave 7)"),
        (p_boss, "Black Crystal Boss"),
        (p_boar, f"Boar ({t_boar} tris)"),
        (p_wolf, f"Wolf ({t_wolf} tris)"),
        (p_bat, f"Bat ({t_bat} tris)"),
        (p_gob, f"Goblin ({t_gob} tris)"),
    ]
    lineup = [(p, lbl, -6.0 + i * 2.0, "Idle_Rig", ()) for i, (p, lbl) in enumerate(entries)]
    _, _, used = ah._build_scene_no_nla(lineup, width=1280, height=480, samples=20)
    ck.prune_unused_actions(used)
    ru.save_packed_blend(OUT_BLEND)

    ah.render_catalog_grid(
        entries, OUT_PREV,
        "Wave 7 — Lika, Old Jack, Ch.1 Boss & Low-Poly Mobs",
        "All 4 mobs <= 1,500 tris w/ Idle, Walk & Attack animations | Black Crystal Beast Boss",
        cols=4, rows=2, tmp_prefix="w7chars",
    )
    print("=== WAVE 7 CHARS & MOBS DONE ===")


if __name__ == "__main__":
    main()
