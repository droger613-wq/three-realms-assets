"""Build Wave 3 Pack G — 4 Grey-Race Characters & Monsters:
1. models/characters/race_dark_elf.glb      (黑精靈 — dusky violet skin, silver-white hair, obsidian-silver armor, 76 anims)
2. models/characters/race_orc_warrior.glb   (Orc 獸人戰士 — broad olive orc, tusks, black topknot, spiked bone pauldrons, 76 anims)
3. models/monsters/monster_giant_spider.glb (巨型蜘蛛 — custom rigged 8-legged indigo-gold spider w/ ruby eyes & Idle_Creep)
4. models/monsters/monster_adult_dragon.glb (成年龍 — custom rigged emerald-teal winged dragon w/ Idle_Flap)
Saves compact blend/grey_races_pack.blend and renders previews/13_grey_races_25d.png.
"""
import math
from pathlib import Path
import sys

import bpy
from mathutils import Vector

BASE_DIR = Path(__file__).resolve().parent.parent
sys.path.insert(0, str(BASE_DIR / "scripts"))
import render_utils as ru
import char_kitbash_utils as ck

PUV = ck.load_palette_uv()
OUT_CHARS = BASE_DIR / "models" / "characters"
OUT_MONS = BASE_DIR / "models" / "monsters"
OUT_BLEND = BASE_DIR / "blend" / "grey_races_pack.blend"
OUT_PREV = BASE_DIR / "previews" / "13_grey_races_25d.png"
for d in (OUT_CHARS, OUT_MONS):
    d.mkdir(parents=True, exist_ok=True)


def add_chain(name_prefix, pts, seg=7):
    parts = []
    for i, (tx, ty, tz, rad, mm) in enumerate(pts):
        if i < len(pts) - 1:
            nx, ny, nz = pts[i + 1][:3]
            d = Vector((nx - tx, ny - ty, nz - tz))
            mid = Vector((tx, ty, tz)) + d * 0.5
            q = d.normalized().to_track_quat('Z', 'Y')
            parts.append(ck.add_cone(f"{name_prefix}_{i}", rad, pts[i + 1][3] * 1.04, d.length * 1.35, seg, mid, rot=q.to_euler(), mat=mm))
        else:
            parts.append(ck.add_sphere(f"{name_prefix}_Tip", rad * 1.06, (tx, ty, tz), seg=seg, ring=5, mat=mm))
    return parts


def tag_vg(obj, bone_name):
    vg = obj.vertex_groups.get(bone_name) or obj.vertex_groups.new(name=bone_name)
    vg.add(list(range(len(obj.data.vertices))), 1.0, 'REPLACE')
    return obj


def build_dark_elf():
    bpy.ops.wm.read_factory_settings(use_empty=True)
    bpy.ops.import_scene.gltf(filepath=str(ck.KAYKIT_CHARS / "Rogue.glb"))
    arm = bpy.data.objects["Rig"]
    arm.data.pose_position = 'REST'
    bpy.context.view_layer.update()

    keep = {"Rogue_Head", "Rogue_Body", "Rogue_ArmLeft", "Rogue_ArmRight", "Rogue_LegLeft", "Rogue_LegRight", "Rogue_Cape"}
    ck.remove_kaykit_extras(keep)
    ck.reshape_body_preset("Rogue", "tall_elf")
    arm_scale = (0.96, 0.96, 1.07)
    bpy.context.view_layer.update()

    tex = ck.recolor_kaykit_atlas(
        ck.KAYKIT_TEXS / "rogue_texture.png",
        ck.CHAR_TEX_DIR / "dark_elf_texture.png",
        {
            (0, 0): ((118, 108, 134), (86, 78, 102)),    # Dusky charcoal-violet skin
            (1, 0): ((228, 232, 240), (186, 192, 206)),  # Silver-white hair
            (0, 1): ((54, 42, 74), (32, 24, 48)),        # Obsidian-violet armor tunic
            (1, 1): ((42, 34, 58), (24, 18, 36)),        # Deep shadow cape
            (5, 2): ((112, 102, 128), (82, 72, 98)),     # Dusky hands
            (6, 0): ((164, 170, 182), (108, 114, 126)),  # Silver belt trim
            (3, 2): ((48, 42, 56), (28, 24, 34)),        # Dark boots
        },
    )
    ck.swap_character_texture(tex, "dark_elf_mat")

    m_skin = ru.make_solid_material("delf_skin", (0.44, 0.40, 0.52), roughness=0.72)
    m_hair = ru.make_solid_material("delf_silver_hair", (0.88, 0.90, 0.94), roughness=0.58)
    m_silv = ru.make_solid_material("delf_silver", (0.78, 0.82, 0.88), roughness=0.26, metallic=0.88)
    m_gem = ru.make_solid_material("delf_amethyst", (0.72, 0.28, 0.96), roughness=0.14, emission_strength=0.80)

    hb = ck.measure_head_rest(bpy.data.objects["Rogue_Head"])
    h_parts = [
        ck.add_sphere("DElfHairCap", 0.46, (0, 0.04, hb["zmax"] - 0.14), (1.04, 1.04, 0.66), seg=12, ring=8, mat=m_hair),
        ck.add_cone("DElfHairBack", 0.34, 0.18, 0.82, 10, (0, hb["ymax"] + 0.01, hb["cz"] - 0.22),
                    rot=(math.radians(12), 0, 0), scale=(1.16, 0.40, 1.0), mat=m_hair),
        ck.add_torus("DElfCirclet", 0.42, 0.030, (0, -0.02, hb["zmax"] - 0.27), scale=(1.06, 1.04, 1.0), mat=m_silv),
        ck.add_sphere("DElfGem", 0.052, (0, hb["ymin"] - 0.01, hb["zmax"] - 0.27), (0.85, 0.55, 1.2), mat=m_gem),
    ]
    for side in (-1, 1):
        h_parts.append(ck.add_cone(f"DElfEar_{side}", 0.088, 0.015, 0.46, 6, (side * (hb["xmax"] + 0.13), -0.02, hb["cz"] + 0.02),
                                   rot=(math.radians(-12), math.radians(side * 76), math.radians(-side * 18)), scale=(0.62, 1.0, 1.0), mat=m_skin))
    ck.bind_object_to_bone(ck.join_objects(h_parts, "DarkElf_HeadAcc"), arm, "head")

    out = OUT_CHARS / "race_dark_elf.glb"
    ck.finalize_and_export_character(arm, out, arm_scale)
    return out


def build_orc_warrior():
    bpy.ops.wm.read_factory_settings(use_empty=True)
    bpy.ops.import_scene.gltf(filepath=str(ck.KAYKIT_CHARS / "Barbarian.glb"))
    arm = bpy.data.objects["Rig"]
    arm.data.pose_position = 'REST'
    bpy.context.view_layer.update()

    keep = {"Barbarian_Head", "Barbarian_Body", "Barbarian_ArmLeft", "Barbarian_ArmRight", "Barbarian_LegLeft", "Barbarian_LegRight"}
    ck.remove_kaykit_extras(keep)
    ck.reshape_body_preset("Barbarian", "broad_male")
    arm_scale = (1.20, 1.20, 1.20)
    bpy.context.view_layer.update()

    tex = ck.recolor_kaykit_atlas(
        ck.KAYKIT_TEXS / "barbarian_texture.png",
        ck.CHAR_TEX_DIR / "orc_warrior_texture.png",
        {
            (0, 0): ((106, 146, 74), (74, 108, 48)),     # Rugged olive-green orc skin
            (1, 0): ((36, 32, 34), (20, 18, 20)),        # Jet-black hair
            (2, 0): ((238, 132, 48), (186, 86, 22)),     # Fierce amber eyes
            (3, 0): ((138, 144, 152), (86, 92, 100)),    # Iron studs
            (6, 0): ((112, 48, 38), (72, 28, 22)),       # Crimson-brown tribal leather
            (7, 0): ((64, 42, 34), (40, 26, 20)),        # Heavy boots
            (0, 1): ((124, 54, 42), (82, 32, 24)),       # Tribal harness
            (1, 1): ((106, 146, 74), (74, 108, 48)),     # Green muscular arms
            (2, 1): ((112, 118, 126), (74, 78, 86)),     # Iron plates
            (7, 2): ((106, 146, 74), (74, 108, 48)),     # Green hands
            (3, 2): ((72, 54, 42), (46, 34, 26)),        # Leather pants
        },
    )
    ck.swap_character_texture(tex, "orc_warrior_mat")

    m_skin = ru.make_solid_material("orc_skin", (0.38, 0.54, 0.26), roughness=0.76)
    m_hair = ru.make_solid_material("orc_hair", (0.10, 0.09, 0.10), roughness=0.78)
    m_bone = ru.make_solid_material("orc_bone", (0.94, 0.90, 0.76), roughness=0.58)
    m_iron = ru.make_solid_material("orc_iron", (0.42, 0.44, 0.48), roughness=0.36, metallic=0.84)

    hb = ck.measure_head_rest(bpy.data.objects["Barbarian_Head"])
    h_parts = [
        # Heavy brow ridge + black topknot with bone ring + pointed orc ears + prominent lower tusks!
        ck.add_box("OrcBrow", (0.58, 0.14, 0.09), (0, hb["ymin"] + 0.01, hb["cz"] + 0.12), mat=m_skin, bevel=0.025),
        ck.add_cone("OrcTopknotRing", 0.12, 0.12, 0.09, 8, (0, 0.06, hb["zmax"] + 0.02), mat=m_bone),
        ck.add_cone("OrcTopknot", 0.13, 0.05, 0.42, 7, (0, 0.18, hb["zmax"] + 0.16), rot=(math.radians(42), 0, 0), mat=m_hair),
    ]
    for side in (-1, 1):
        h_parts.append(ck.add_cone(f"OrcEar_{side}", 0.095, 0.015, 0.34, 6, (side * (hb["xmax"] + 0.08), 0.0, hb["cz"] + 0.00),
                                   rot=(0, math.radians(side * 82), math.radians(-side * 12)), scale=(0.6, 1.0, 1.0), mat=m_skin))
        h_parts.append(ck.add_cone(f"OrcTusk_{side}", 0.055, 0.012, 0.22, 6, (side * 0.15, hb["nose_y"] - 0.02, hb["cz"] - 0.17),
                                   rot=(math.radians(-18), math.radians(-side * 10), 0), mat=m_bone))
    ck.bind_object_to_bone(ck.join_objects(h_parts, "Orc_HeadFeatures"), arm, "head")

    c_parts = []
    for side in (-1, 1):
        c_parts.append(ck.add_sphere(f"OrcPauld_{side}", 0.30, (side * 0.56, 0.0, 1.12), (1.08, 1.14, 0.80),
                                     rot=(0, math.radians(side * 22), 0), seg=10, ring=7, mat=m_iron))
        c_parts.append(ck.add_cone(f"OrcBoneSpike_{side}", 0.08, 0.016, 0.30, 6, (side * 0.72, 0.0, 1.28),
                                   rot=(0, math.radians(side * 42), 0), mat=m_bone))
    ck.bind_object_to_bone(ck.join_objects(c_parts, "Orc_Pauldrons"), arm, "chest")

    out = OUT_CHARS / "race_orc_warrior.glb"
    ck.finalize_and_export_character(arm, out, arm_scale)
    return out


def build_giant_spider():
    bpy.ops.wm.read_factory_settings(use_empty=True)
    scene = bpy.context.scene

    m_pal = ru.make_palette_material("spider_pal_mat", ck.PALETTE_PNG, roughness=0.45, specular=0.42)
    m_chitin = ru.make_solid_material("gsp_chitin", (0.14, 0.11, 0.20), roughness=0.34, metallic=0.22)
    m_abdo = ru.make_solid_material("gsp_abdo", (0.24, 0.14, 0.36), roughness=0.38)
    m_gold = ru.make_solid_material("gsp_gold", (0.86, 0.66, 0.20), roughness=0.30, metallic=0.80)
    m_eye = ru.make_solid_material("gsp_ruby_eye", (0.98, 0.16, 0.20), roughness=0.14, emission_strength=1.2)

    bpy.ops.object.armature_add(location=(0, 0, 0))
    arm = bpy.context.active_object
    arm.name = "SpiderRig"
    bpy.ops.object.mode_set(mode='EDIT')
    ebs = arm.data.edit_bones
    b_root = ebs[0]
    b_root.name = "Root"
    b_root.head, b_root.tail = (0, 0, 0), (0, 0, 0.25)

    def nb(name, head, tail, parent):
        b = ebs.new(name)
        b.head, b.tail = head, tail
        b.parent = parent
        return b

    b_body = nb("Body", (0, 0, 0.42), (0, 0.72, 0.56), b_root)
    leg_defs = [
        ("L1", 1, -0.34, 0.88), ("L2", 1, -0.06, 1.00), ("L3", 1, 0.22, 0.98), ("L4", 1, 0.48, 0.86),
        ("R1", -1, -0.34, 0.88), ("R2", -1, -0.06, 1.00), ("R3", -1, 0.22, 0.98), ("R4", -1, 0.48, 0.86),
    ]
    for ln, side, y_off, reach in leg_defs:
        nb(f"Leg{ln}", (side * 0.26, y_off * 0.5, 0.42), (side * (0.26 + reach), y_off * 1.15, 0.04), b_body)
    bpy.ops.object.mode_set(mode='OBJECT')

    parts = [
        tag_vg(ck.add_sphere("Ceph", 0.36, (0, -0.10, 0.44), (1.06, 1.12, 0.74), seg=12, ring=8, mat=m_chitin), "Body"),
        tag_vg(ck.add_sphere("Abdo", 0.54, (0, 0.62, 0.56), (1.00, 1.24, 0.88), seg=14, ring=10, swatch="crystal_purple", puv=PUV, mat=m_pal), "Body"),
        tag_vg(ck.add_torus("AbdoMark1", 0.48, 0.036, (0, 0.62, 0.58), rot=(math.radians(90), 0, 0), scale=(1.0, 0.86, 1.0), mat=m_gold), "Body"),
        tag_vg(ck.add_torus("AbdoMark2", 0.38, 0.030, (0, 0.92, 0.56), rot=(math.radians(90), 0, 0), scale=(0.95, 0.80, 1.0), mat=m_gold), "Body"),
    ]
    # 6 glowing ruby eyes + fangs
    for ex, ez, er in ((-0.12, 0.52, 0.056), (0.12, 0.52, 0.056), (-0.23, 0.49, 0.040), (0.23, 0.49, 0.040), (-0.06, 0.42, 0.034), (0.06, 0.42, 0.034)):
        parts.append(tag_vg(ck.add_sphere(f"SpEye_{ex}_{ez}", er, (ex, -0.46, ez), mat=m_eye), "Body"))
    for side in (-1, 1):
        parts.append(tag_vg(ck.add_cone(f"SpFang_{side}", 0.065, 0.015, 0.24, 6, (side * 0.12, -0.48, 0.26), rot=(math.radians(-165), 0, 0), mat=m_chitin), "Body"))

    for ln, side, y_off, reach in leg_defs:
        pts = [
            (side * 0.26, y_off * 0.42, 0.42, 0.080, m_chitin),
            (side * (0.26 + reach * 0.56), y_off * 0.88, 0.88, 0.064, m_abdo),
            (side * (0.26 + reach * 0.92), y_off * 1.15, 0.42, 0.046, m_chitin),
            (side * (0.26 + reach * 1.08), y_off * 1.28, 0.02, 0.024, m_gold),
        ]
        for p in add_chain(f"GSpLeg_{ln}", pts, seg=6):
            parts.append(tag_vg(p, f"Leg{ln}"))

    mesh_obj = ck.join_objects(parts, "GiantSpider_Mesh")
    bpy.context.view_layer.update()
    pts = [mesh_obj.matrix_world @ v.co for v in mesh_obj.data.vertices]
    min_z = min(p.z for p in pts)
    for v in mesh_obj.data.vertices:
        v.co.z -= min_z
    mesh_obj.data.update()

    mesh_obj.parent = arm
    mesh_obj.parent_type = 'OBJECT'
    mesh_obj.matrix_parent_inverse = arm.matrix_world.inverted()
    mod = mesh_obj.modifiers.new(name="Armature", type='ARMATURE')
    mod.object = arm

    arm.animation_data_create()
    act = bpy.data.actions.new("Idle_Creep")
    act.use_fake_user = True
    arm.animation_data.action = act
    for pb in arm.pose.bones:
        pb.rotation_mode = 'XYZ'
    for f, dz, tilt in ((1, 0.0, 0.0), (14, 0.06, 0.06), (28, 0.0, 0.0)):
        pb_b = arm.pose.bones["Body"]
        pb_b.location = (0, 0, dz)
        pb_b.keyframe_insert("location", frame=f)
        for i, (ln, side, _, _) in enumerate(leg_defs):
            sign = 1.0 if i % 2 == 0 else -1.0
            pb_l = arm.pose.bones[f"Leg{ln}"]
            pb_l.rotation_euler = (0, side * sign * tilt, 0)
            pb_l.keyframe_insert("rotation_euler", frame=f)
    scene.frame_set(1)
    bpy.ops.file.pack_all()
    out = OUT_MONS / "monster_giant_spider.glb"
    bpy.ops.export_scene.gltf(
        filepath=str(out), export_format='GLB', export_yup=True,
        export_skins=True, export_animations=True, export_animation_mode='ACTIONS',
        export_nla_strips=False, export_materials='EXPORT',
    )
    print(f"Exported Giant Spider (Idle_Creep) -> {out}")
    return out


def build_adult_dragon():
    bpy.ops.wm.read_factory_settings(use_empty=True)
    scene = bpy.context.scene

    m_pal = ru.make_palette_material("adrg_pal_mat", ck.PALETTE_PNG, roughness=0.62, specular=0.32)
    m_scale = ru.make_solid_material("adrg_emerald", (0.14, 0.48, 0.40), roughness=0.52)
    m_belly = ru.make_solid_material("adrg_belly", (0.90, 0.80, 0.56), roughness=0.68)
    m_horn = ru.make_solid_material("adrg_horn", (0.86, 0.78, 0.62), roughness=0.48)
    m_wing = ru.make_solid_material("adrg_wing_mem", (0.28, 0.62, 0.50), roughness=0.64)
    m_eye = ru.make_solid_material("adrg_amber_eye", (1.0, 0.72, 0.14), roughness=0.14, emission_strength=1.2)
    m_spine = ru.make_solid_material("adrg_spine", (0.78, 0.62, 0.24), roughness=0.44, metallic=0.35)

    bpy.ops.object.armature_add(location=(0, 0, 0))
    arm = bpy.context.active_object
    arm.name = "AdultDragonRig"
    bpy.ops.object.mode_set(mode='EDIT')
    ebs = arm.data.edit_bones
    b_root = ebs[0]
    b_root.name = "Root"
    b_root.head, b_root.tail = (0, 0, 0), (0, 0, 0.3)

    def nb(name, head, tail, parent):
        b = ebs.new(name)
        b.head, b.tail = head, tail
        b.parent = parent
        return b

    b_body = nb("Body", (0, 0, 0.78), (0, 0, 1.38), b_root)
    b_neck = nb("Neck", (0, -0.44, 1.12), (0, -0.82, 1.72), b_body)
    b_head = nb("Head", (0, -0.82, 1.72), (0, -1.32, 1.78), b_neck)
    nb("WingL", (0.34, -0.10, 1.24), (1.68, 0.20, 1.98), b_body)
    nb("WingR", (-0.34, -0.10, 1.24), (-1.68, 0.20, 1.98), b_body)
    nb("Tail", (0, 0.64, 0.88), (0, 2.02, 0.56), b_body)
    bpy.ops.object.mode_set(mode='OBJECT')

    parts = [
        # Torso + palette belly plate + 4 sturdy clawed legs
        tag_vg(ck.add_sphere("AdTorso", 0.56, (0, 0.06, 0.96), (0.94, 1.36, 0.88), seg=12, ring=9, mat=m_scale), "Body"),
        tag_vg(ck.add_sphere("AdBelly", 0.44, (0, -0.02, 0.76), (0.86, 1.28, 0.56), seg=10, ring=7, swatch="towel_cream", puv=PUV, mat=m_pal), "Body"),
    ]
    for side in (-1, 1):
        for fb, ly in (("F", -0.38), ("B", 0.48)):
            parts.append(tag_vg(ck.add_cone(f"Leg_{fb}_{side}", 0.19, 0.14, 0.78, 8, (side * 0.44, ly, 0.46), mat=m_scale), "Body"))
            parts.append(tag_vg(ck.add_sphere(f"Paw_{fb}_{side}", 0.18, (side * 0.44, ly - 0.10, 0.10), (1.0, 1.35, 0.68), mat=m_scale), "Body"))
            for toe in (-0.08, 0.0, 0.08):
                parts.append(tag_vg(ck.add_cone(f"Claw_{fb}_{side}_{toe}", 0.036, 0.008, 0.14, 5, (side * 0.44 + toe, ly - 0.30, 0.06),
                                                rot=(math.radians(-82), 0, 0), mat=m_horn), "Body"))

    # Curved armored neck + horned dragon head + dorsal spines
    for p in add_chain("AdNeck", [(0, -0.44, 1.12, 0.34, m_scale), (0, -0.66, 1.46, 0.28, m_scale), (0, -0.82, 1.72, 0.24, m_scale)], seg=9):
        parts.append(tag_vg(p, "Neck"))
    for i, (ny, nz) in enumerate(((-0.36, 1.38), (-0.54, 1.60), (-0.70, 1.82))):
        parts.append(tag_vg(ck.add_cone(f"NeckSpine_{i}", 0.06, 0.012, 0.20, 4, (0, ny, nz), rot=(math.radians(38), 0, 0), mat=m_spine), "Neck"))

    parts.append(tag_vg(ck.add_box("AdSkull", (0.44, 0.56, 0.36), (0, -0.96, 1.80), mat=m_scale, bevel=0.07), "Head"))
    parts.append(tag_vg(ck.add_box("AdSnout", (0.30, 0.48, 0.24), (0, -1.36, 1.74), mat=m_scale, bevel=0.05), "Head"))
    parts.append(tag_vg(ck.add_box("AdJaw", (0.26, 0.44, 0.11), (0, -1.32, 1.59), mat=m_belly, bevel=0.03), "Head"))
    for side in (-1, 1):
        parts.append(tag_vg(ck.add_sphere(f"AdEye_{side}", 0.056, (side * 0.20, -1.10, 1.86), mat=m_eye), "Head"))
        parts.append(tag_vg(ck.add_cone(f"AdHorn_{side}", 0.08, 0.015, 0.54, 7, (side * 0.16, -0.68, 2.08),
                                        rot=(math.radians(52), math.radians(side * 16), 0), mat=m_horn), "Head"))

    # Broad bat-like spread wings (~3.2m span!)
    for side, bn in ((1, "WingL"), (-1, "WingR")):
        parts.append(tag_vg(ck.add_box(f"{bn}_Arm", (1.28, 0.09, 0.10), (side * 0.94, 0.06, 1.58),
                                       rot=(math.radians(10), math.radians(-side * 28), math.radians(-side * 12)), mat=m_scale, bevel=0.02), bn))
        parts.append(tag_vg(ck.add_box(f"{bn}_Mem1", (1.16, 0.04, 0.72), (side * 0.92, 0.14, 1.24),
                                       rot=(math.radians(10), math.radians(-side * 22), math.radians(-side * 12)), mat=m_wing, bevel=0.015), bn))
        parts.append(tag_vg(ck.add_cone(f"{bn}_Tip", 0.34, 0.02, 0.68, 4, (side * 1.62, 0.24, 1.64),
                                        rot=(0, math.radians(side * 64), math.radians(-side * 12)), scale=(1.0, 0.18, 1.0), mat=m_wing), bn))

    # Sweeping spiked tail
    t_pts = [
        (0, 0.62, 0.88, 0.30, m_scale),
        (0, 1.12, 0.72, 0.22, m_scale),
        (0, 1.58, 0.60, 0.15, m_scale),
        (0, 2.02, 0.56, 0.08, m_scale),
        (0, 2.26, 0.64, 0.03, m_spine),
    ]
    for p in add_chain("AdTail", t_pts, seg=8):
        parts.append(tag_vg(p, "Tail"))
    for i, (ty, tz) in enumerate(((0.95, 0.96), (1.36, 0.80), (1.76, 0.70))):
        parts.append(tag_vg(ck.add_cone(f"TailSpine_{i}", 0.055, 0.012, 0.18, 4, (0, ty, tz), rot=(math.radians(26), 0, 0), mat=m_spine), "Tail"))

    mesh_obj = ck.join_objects(parts, "AdultDragon_Mesh")
    bpy.context.view_layer.update()
    pts = [mesh_obj.matrix_world @ v.co for v in mesh_obj.data.vertices]
    min_z = min(p.z for p in pts)
    for v in mesh_obj.data.vertices:
        v.co.z -= min_z
    mesh_obj.data.update()

    mesh_obj.parent = arm
    mesh_obj.parent_type = 'OBJECT'
    mesh_obj.matrix_parent_inverse = arm.matrix_world.inverted()
    mod = mesh_obj.modifiers.new(name="Armature", type='ARMATURE')
    mod.object = arm

    arm.animation_data_create()
    act = bpy.data.actions.new("Idle_Flap")
    act.use_fake_user = True
    arm.animation_data.action = act
    for pb in arm.pose.bones:
        pb.rotation_mode = 'XYZ'
    for f, dz, w_ang, n_ang in ((1, 0.0, 0.12, 0.05), (16, 0.12, -0.28, -0.06), (31, 0.0, 0.12, 0.05)):
        arm.pose.bones["Body"].location = (0, 0, dz)
        arm.pose.bones["Body"].keyframe_insert("location", frame=f)
        arm.pose.bones["WingL"].rotation_euler = (0, w_ang, 0)
        arm.pose.bones["WingL"].keyframe_insert("rotation_euler", frame=f)
        arm.pose.bones["WingR"].rotation_euler = (0, -w_ang, 0)
        arm.pose.bones["WingR"].keyframe_insert("rotation_euler", frame=f)
        arm.pose.bones["Neck"].rotation_euler = (n_ang, 0, 0)
        arm.pose.bones["Neck"].keyframe_insert("rotation_euler", frame=f)
    scene.frame_set(1)
    bpy.ops.file.pack_all()
    out = OUT_MONS / "monster_adult_dragon.glb"
    bpy.ops.export_scene.gltf(
        filepath=str(out), export_format='GLB', export_yup=True,
        export_skins=True, export_animations=True, export_animation_mode='ACTIONS',
        export_nla_strips=False, export_materials='EXPORT',
    )
    print(f"Exported Adult Dragon (Idle_Flap) -> {out}")
    return out


if __name__ == "__main__":
    p_delf = build_dark_elf()
    p_orc = build_orc_warrior()
    p_sp = build_giant_spider()
    p_drg = build_adult_dragon()
    specs = [
        (p_delf, "Dark Elf", -4.6, "Idle_Rig", ()),
        (p_orc, "Orc Warrior", -2.2, "Cheer_Rig", ()),
        (p_sp, "Giant Spider", 0.4, "Idle_Creep", ()),
        (p_drg, "Adult Dragon", 3.6, "Idle_Flap", ()),
    ]
    ck.render_lineup_and_save_blend(
        specs, OUT_BLEND, OUT_PREV,
        "Wave 3 Pack G — Grey Races (Dark Elf, Orc, Giant Spider, Adult Dragon)",
        "Dark Elf (76 Anims)  |  Orc Warrior (76 Anims)  |  Giant Spider (Idle_Creep)  |  Adult Dragon (Idle_Flap)",
    )
