"""Build Wave 3 Pack F3 — 6 Frontier Heroes & Companions:
Matched to reference sheet 2 (photo-20261225-132508-mm1psz.jpg) & sheet 1 #1-2 (photo-20261225-132508-b260o7.jpg):
1. models/characters/hero_nameless_hooded.glb    (無名者 — hooded shadowy traveler w/ dark crystal pendant, 76 anims)
2. models/characters/hero_baby_dragon.glb        (幼龍 — adorable custom-rigged turquoise dragon w/ red scarf, 3 anims)
3. models/characters/hero_sisi_arachne.glb       (絲絲蜘蛛娘 — lavender-haired arachne w/ 8-legged violet-gold body, 76 anims)
4. models/characters/hero_hill_herbalist.glb     (希爾 — burly brown-bearded herbalist w/ herb pack & belt vials, 76 anims)
5. models/characters/hero_guru_goblin_elder.glb  (古魯 — wise goblin elder w/ long white beard, shawl & beads, 76 anims)
6. models/characters/hero_mira_elf_chef.glb      (米菈 — cheerful elf chef w/ wavy chestnut hair, red scarf & apron, 76 anims)
Saves compact blend/heroes_frontier_lineup.blend and renders previews/12_heroes_frontier_25d.png.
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
OUT_DIR = BASE_DIR / "models" / "characters"
OUT_BLEND = BASE_DIR / "blend" / "heroes_frontier_lineup.blend"
OUT_PREV = BASE_DIR / "previews" / "12_heroes_frontier_25d.png"
OUT_DIR.mkdir(parents=True, exist_ok=True)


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
            parts.append(ck.add_sphere(f"{name_prefix}_Tip", rad * 1.05, (tx, ty, tz), seg=seg, ring=5, mat=mm))
    return parts


def tag_vg(obj, bone_name):
    vg = obj.vertex_groups.get(bone_name) or obj.vertex_groups.new(name=bone_name)
    vg.add(list(range(len(obj.data.vertices))), 1.0, 'REPLACE')
    return obj


def build_nameless_hooded():
    bpy.ops.wm.read_factory_settings(use_empty=True)
    bpy.ops.import_scene.gltf(filepath=str(ck.KAYKIT_CHARS / "Rogue_Hooded.glb"))
    arm = bpy.data.objects["Rig"]
    arm.data.pose_position = 'REST'
    bpy.context.view_layer.update()

    keep = {"Rogue_Head_Hooded", "Rogue_Body", "Rogue_ArmLeft", "Rogue_ArmRight", "Rogue_LegLeft", "Rogue_LegRight", "Rogue_Cape"}
    ck.remove_kaykit_extras(keep)
    ck.reshape_body_preset("Rogue", "tall_elf")
    # Also gently scale Rogue_Head_Hooded around neck pivot Z=1.241
    head = bpy.data.objects.get("Rogue_Head_Hooded")
    if head:
        s = 0.94
        for v in head.data.vertices:
            v.co.x *= s
            v.co.y *= s
            v.co.z = 1.241 + (v.co.z - 1.241) * s
        head.data.update()
    arm_scale = (0.98, 0.98, 1.06)
    bpy.context.view_layer.update()

    tex = ck.recolor_kaykit_atlas(
        ck.KAYKIT_TEXS / "rogue_texture.png",
        ck.CHAR_TEX_DIR / "nameless_hooded_texture.png",
        {
            (0, 0): ((14, 14, 20), (8, 8, 12)),          # Pitch-black shadowed void face!
            (1, 0): ((26, 30, 44), (16, 18, 28)),        # Midnight cloak hood
            (0, 1): ((30, 34, 48), (18, 20, 30)),        # Deep navy-black cloak body
            (1, 1): ((34, 38, 54), (20, 22, 34)),        # Flowing dark cape
            (5, 2): ((38, 40, 50), (24, 24, 32)),        # Dark gloved hands
            (6, 0): ((112, 76, 46), (72, 48, 28)),       # Weathered brown leather belt/pouches
            (3, 2): ((54, 42, 34), (32, 24, 20)),        # Dark traveler boots
        },
    )
    ck.swap_character_texture(tex, "nameless_hooded_mat")

    m_dark = ru.make_solid_material("name_dark_cloth", (0.10, 0.12, 0.18), roughness=0.86)
    m_void = ru.make_solid_material("name_void_face", (0.02, 0.02, 0.03), roughness=0.95)
    m_silver = ru.make_solid_material("name_silver", (0.72, 0.76, 0.84), roughness=0.28, metallic=0.88)
    m_gem = ru.make_solid_material("name_dark_crystal", (0.28, 0.36, 0.92), roughness=0.14, emission_strength=0.95)
    m_leath = ru.make_solid_material("name_leather", (0.40, 0.25, 0.14), roughness=0.80)

    hb = ck.measure_head_rest(head)
    h_parts = [
        # Deep shadowy face void plate tucked cleanly inside natural pointed KayKit hood
        ck.add_sphere("VoidMask", 0.34, (0, hb["ymin"] + 0.08, hb["cz"] - 0.02), (0.95, 0.45, 0.98), mat=m_void),
    ]
    ck.bind_object_to_bone(ck.join_objects(h_parts, "Nameless_HoodVoid"), arm, "head")

    c_parts = [
        ck.add_torus("NamelessWrap", 0.33, 0.105, (0, 0.01, 1.18), scale=(1.10, 1.06, 0.92), mat=m_dark),
        ck.add_box("ChainL", (0.024, 0.024, 0.28), (-0.08, -0.34, 1.00), rot=(0, math.radians(-26), 0), mat=m_silver),
        ck.add_box("ChainR", (0.024, 0.024, 0.28), (0.08, -0.34, 1.00), rot=(0, math.radians(26), 0), mat=m_silver),
        ck.add_cone("PendantTop", 0.068, 0.01, 0.11, 6, (0, -0.37, 0.89), mat=m_gem),
        ck.add_cone("PendantBot", 0.068, 0.01, 0.14, 6, (0, -0.37, 0.78), rot=(math.radians(180), 0, 0), mat=m_gem),
        ck.add_box("Satchel", (0.16, 0.28, 0.24), (-0.36, -0.02, 0.58), rot=(0, 0.1, 0.12), mat=m_leath, bevel=0.03),
    ]
    ck.bind_object_to_bone(ck.join_objects(c_parts, "Nameless_PendantGear"), arm, "chest")

    out = OUT_DIR / "hero_nameless_hooded.glb"
    ck.finalize_and_export_character(arm, out, arm_scale)
    return out


def build_baby_dragon():
    """Adorable custom-rigged Q-version baby dragon (turquoise-mint, cream belly, red knit scarf, 3 looping anims)."""
    bpy.ops.wm.read_factory_settings(use_empty=True)
    scene = bpy.context.scene

    # Include PALETTE_PNG mat on at least one belly/scale element so packed img count == 1!
    m_pal = ru.make_palette_material("dragon_pal_mat", ck.PALETTE_PNG, roughness=0.72, specular=0.26)
    m_teal = ru.make_solid_material("bdr_teal", (0.28, 0.72, 0.64), roughness=0.62)
    m_crm = ru.make_solid_material("bdr_cream", (0.94, 0.88, 0.70), roughness=0.72)
    m_scarf = ru.make_solid_material("bdr_scarf", (0.80, 0.16, 0.16), roughness=0.84)
    m_horn = ru.make_solid_material("bdr_horn", (0.86, 0.84, 0.74), roughness=0.58)
    m_eye = ru.make_solid_material("bdr_eye", (0.06, 0.08, 0.12), roughness=0.12)
    m_hi = ru.make_solid_material("bdr_eye_hi", (0.98, 0.99, 1.0), roughness=0.10, emission_strength=0.4)
    m_wing = ru.make_solid_material("bdr_wing_mem", (0.46, 0.82, 0.74), roughness=0.68)

    # Build 6-bone Armature
    bpy.ops.object.armature_add(location=(0, 0, 0))
    arm = bpy.context.active_object
    arm.name = "DragonRig"
    bpy.ops.object.mode_set(mode='EDIT')
    ebs = arm.data.edit_bones
    b_root = ebs[0]
    b_root.name = "Root"
    b_root.head, b_root.tail = (0, 0, 0), (0, 0, 0.25)

    def new_bone(name, head, tail, parent):
        b = ebs.new(name)
        b.head, b.tail = head, tail
        b.parent = parent
        return b

    b_body = new_bone("Body", (0, 0, 0.22), (0, 0, 0.72), b_root)
    b_head = new_bone("Head", (0, -0.04, 0.72), (0, -0.08, 1.24), b_body)
    b_wl = new_bone("WingL", (0.26, 0.16, 0.62), (0.72, 0.26, 0.82), b_body)
    b_wr = new_bone("WingR", (-0.26, 0.16, 0.62), (-0.72, 0.26, 0.82), b_body)
    b_tail = new_bone("Tail", (0, 0.24, 0.34), (0, 0.82, 0.42), b_body)
    bpy.ops.object.mode_set(mode='OBJECT')

    parts = []
    # Body + palette-textured belly plate + cute feet & stubby arms
    parts.append(tag_vg(ck.add_sphere("Torso", 0.36, (0, 0.02, 0.44), (1.02, 0.96, 1.08), seg=12, ring=9, mat=m_teal), "Body"))
    parts.append(tag_vg(ck.add_sphere("Belly", 0.26, (0, -0.22, 0.40), (0.98, 0.56, 1.02), seg=10, ring=8, swatch="towel_cream", puv=PUV, mat=m_pal), "Body"))
    # Cozy chunky crimson knit scarf around neck
    parts.append(tag_vg(ck.add_torus("ScarfNeck", 0.26, 0.095, (0, -0.02, 0.72), scale=(1.08, 1.04, 0.92), mat=m_scarf), "Body"))
    parts.append(tag_vg(ck.add_box("ScarfEnd1", (0.14, 0.07, 0.30), (0.10, -0.34, 0.56), rot=(math.radians(-18), -0.18, 0.08), mat=m_scarf, bevel=0.02), "Body"))
    parts.append(tag_vg(ck.add_box("ScarfEnd2", (0.12, 0.06, 0.22), (0.20, -0.31, 0.60), rot=(math.radians(-14), -0.35, 0.14), mat=m_scarf, bevel=0.02), "Body"))
    for side in (-1, 1):
        parts.append(tag_vg(ck.add_sphere(f"Foot_{side}", 0.14, (side * 0.22, -0.08, 0.10), (1.0, 1.32, 0.72), seg=10, ring=7, mat=m_teal), "Body"))
        parts.append(tag_vg(ck.add_sphere(f"Arm_{side}", 0.11, (side * 0.38, -0.14, 0.50), (1.15, 0.78, 0.78), rot=(0, 0, side * 0.4), seg=8, ring=6, mat=m_teal), "Body"))
        for toe in (-0.055, 0.0, 0.055):
            parts.append(tag_vg(ck.add_sphere(f"Toe_{side}_{toe}", 0.036, (side * 0.22 + toe, -0.25, 0.055), mat=m_horn), "Body"))

    # Big cute smiling dragon head + snout + shiny eyes + horns + cheek fins
    parts.append(tag_vg(ck.add_sphere("HeadBall", 0.33, (0, -0.04, 1.00), (1.06, 1.04, 0.94), seg=14, ring=10, mat=m_teal), "Head"))
    parts.append(tag_vg(ck.add_sphere("Snout", 0.20, (0, -0.30, 0.93), (1.08, 0.92, 0.76), seg=10, ring=8, mat=m_teal), "Head"))
    parts.append(tag_vg(ck.add_sphere("Jaw", 0.16, (0, -0.26, 0.84), (0.98, 0.82, 0.56), seg=10, ring=6, mat=m_crm), "Head"))
    for side in (-1, 1):
        parts.append(tag_vg(ck.add_sphere(f"Eye_{side}", 0.072, (side * 0.17, -0.31, 1.04), (0.9, 0.65, 1.1), mat=m_eye), "Head"))
        parts.append(tag_vg(ck.add_sphere(f"EyeHi_{side}", 0.025, (side * 0.155, -0.355, 1.075), mat=m_hi), "Head"))
        parts.append(tag_vg(ck.add_sphere(f"Nostril_{side}", 0.022, (side * 0.07, -0.45, 0.96), mat=m_eye), "Head"))
        parts.append(tag_vg(ck.add_cone(f"Horn_{side}", 0.068, 0.015, 0.24, 7, (side * 0.16, 0.12, 1.32),
                                        rot=(math.radians(32), math.radians(side * 22), 0), mat=m_horn), "Head"))
        parts.append(tag_vg(ck.add_cone(f"CheekFin_{side}", 0.085, 0.015, 0.22, 5, (side * 0.34, 0.06, 0.98),
                                        rot=(math.radians(16), math.radians(side * 82), math.radians(-side * 16)), scale=(0.45, 1.0, 1.0), mat=m_wing), "Head"))

    # Spread cute bat-wings (weighted to WingL / WingR)
    for side, bn in ((1, "WingL"), (-1, "WingR")):
        parts.append(tag_vg(ck.add_box(f"{bn}_Spar", (0.56, 0.05, 0.06), (side * 0.50, 0.22, 0.72),
                                       rot=(math.radians(10), math.radians(-side * 26), math.radians(-side * 18)), mat=m_teal, bevel=0.015), bn))
        parts.append(tag_vg(ck.add_box(f"{bn}_MemA", (0.48, 0.03, 0.34), (side * 0.48, 0.25, 0.56),
                                       rot=(math.radians(10), math.radians(-side * 18), math.radians(-side * 18)), mat=m_wing, bevel=0.012), bn))
        parts.append(tag_vg(ck.add_cone(f"{bn}_Tip", 0.16, 0.02, 0.28, 4, (side * 0.78, 0.30, 0.76),
                                        rot=(0, math.radians(side * 58), math.radians(-side * 18)), scale=(1.0, 0.25, 1.0), mat=m_wing), bn))

    # Curled spiked tail
    t_pts = [
        (0, 0.22, 0.34, 0.17, m_teal),
        (0, 0.46, 0.26, 0.13, m_teal),
        (0, 0.68, 0.30, 0.095, m_teal),
        (0, 0.84, 0.44, 0.065, m_teal),
        (0, 0.88, 0.58, 0.032, m_horn),
    ]
    for p in add_chain("DrgTail", t_pts, seg=7):
        parts.append(tag_vg(p, "Tail"))

    mesh_obj = ck.join_objects(parts, "BabyDragon_Mesh")
    # Ground mesh cleanly at z=0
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

    # 3 charming looping actions
    arm.animation_data_create()
    def make_act(name, frames):
        act = bpy.data.actions.new(name)
        act.use_fake_user = True
        arm.animation_data.action = act
        for pb in arm.pose.bones:
            pb.rotation_mode = 'XYZ'
            pb.rotation_euler = (0, 0, 0)
            pb.location = (0, 0, 0)
        for f, pose_dict in frames:
            for bn, (rx, ry, rz, lz) in pose_dict.items():
                pb = arm.pose.bones[bn]
                pb.rotation_euler = (rx, ry, rz)
                pb.location = (0, 0, lz)
                pb.keyframe_insert("rotation_euler", frame=f)
                pb.keyframe_insert("location", frame=f)
        return act

    act_idle = make_act("Idle_Dragon", [
        (1,  {"Body": (0, 0, 0, 0.0),    "Head": (0.04, 0, 0, 0),  "WingL": (0, 0.08, 0, 0),  "WingR": (0, -0.08, 0, 0),  "Tail": (0, 0, 0.14, 0)}),
        (16, {"Body": (0, 0, 0, 0.05),   "Head": (-0.06, 0, 0, 0), "WingL": (0, -0.26, 0, 0), "WingR": (0, 0.26, 0, 0),   "Tail": (0, 0, -0.14, 0)}),
        (31, {"Body": (0, 0, 0, 0.0),    "Head": (0.04, 0, 0, 0),  "WingL": (0, 0.08, 0, 0),  "WingR": (0, -0.08, 0, 0),  "Tail": (0, 0, 0.14, 0)}),
    ])
    make_act("Walk_Dragon", [
        (1,  {"Body": (0.08, 0, 0.08, 0.0),  "WingL": (0, -0.18, 0, 0), "WingR": (0, 0.18, 0, 0),  "Tail": (0, 0, 0.22, 0)}),
        (9,  {"Body": (0.08, 0, 0.0, 0.09),  "WingL": (0, 0.22, 0, 0),  "WingR": (0, -0.22, 0, 0), "Tail": (0, 0, 0.0, 0)}),
        (17, {"Body": (0.08, 0, -0.08, 0.0), "WingL": (0, -0.18, 0, 0), "WingR": (0, 0.18, 0, 0),  "Tail": (0, 0, -0.22, 0)}),
        (25, {"Body": (0.08, 0, 0.08, 0.0),  "WingL": (0, -0.18, 0, 0), "WingR": (0, 0.18, 0, 0),  "Tail": (0, 0, 0.22, 0)}),
    ])
    make_act("Cheer_Dragon", [
        (1,  {"Body": (0, 0, 0, 0.0),  "Head": (-0.1, 0, 0, 0), "WingL": (0, 0.35, 0, 0),  "WingR": (0, -0.35, 0, 0), "Tail": (0.2, 0, 0, 0)}),
        (12, {"Body": (0, 0, 0, 0.18), "Head": (-0.2, 0, 0, 0), "WingL": (0, -0.45, 0, 0), "WingR": (0, 0.45, 0, 0),  "Tail": (-0.2, 0, 0, 0)}),
        (24, {"Body": (0, 0, 0, 0.0),  "Head": (-0.1, 0, 0, 0), "WingL": (0, 0.35, 0, 0),  "WingR": (0, -0.35, 0, 0), "Tail": (0.2, 0, 0, 0)}),
    ])
    arm.animation_data.action = act_idle
    scene.frame_set(1)
    bpy.ops.file.pack_all()
    out = OUT_DIR / "hero_baby_dragon.glb"
    bpy.ops.export_scene.gltf(
        filepath=str(out), export_format='GLB', export_yup=True,
        export_skins=True, export_animations=True, export_animation_mode='ACTIONS',
        export_nla_strips=False, export_materials='EXPORT',
    )
    print(f"Exported Baby Dragon (6 bones, 3 anims) -> {out}")
    return out


def build_sisi_arachne():
    bpy.ops.wm.read_factory_settings(use_empty=True)
    bpy.ops.import_scene.gltf(filepath=str(ck.KAYKIT_CHARS / "Mage.glb"))
    arm = bpy.data.objects["Rig"]
    arm.data.pose_position = 'REST'
    bpy.context.view_layer.update()

    keep = {"Mage_Head", "Mage_Body", "Mage_ArmLeft", "Mage_ArmRight"}
    ck.remove_kaykit_extras(keep)
    ck.reshape_body_preset("Mage", "slim_female")
    # Smoothly tuck waist/skirt below Z=0.56 so torso meets spider thorax cleanly!
    body = bpy.data.objects.get("Mage_Body")
    if body:
        for v in body.data.vertices:
            if v.co.z < 0.62:
                v.co.x *= 0.66
                v.co.y *= 0.66
                v.co.z = max(v.co.z, 0.56)
        body.data.update()
    arm_scale = (0.94, 0.94, 0.96)
    bpy.context.view_layer.update()

    tex = ck.recolor_kaykit_atlas(
        ck.KAYKIT_TEXS / "mage_texture.png",
        ck.CHAR_TEX_DIR / "sisi_arachne_texture.png",
        {
            (0, 0): ((248, 218, 194), (226, 188, 164)),  # Warm fair skin
            (1, 0): ((168, 122, 214), (124, 82, 172)),   # Lush lavender-purple hair
            (0, 1): ((92, 48, 128), (58, 28, 86)),       # Deep violet laced bodice
            (1, 1): ((242, 232, 246), (210, 196, 220)),  # Soft cream-lavender trim
            (4, 0): ((238, 226, 242), (204, 190, 214)),  # Pale sleeves
            (5, 0): ((228, 186, 86), (174, 134, 46)),    # Gold embroidery
            (3, 0): ((228, 186, 86), (174, 134, 46)),    # Gold buttons
        },
    )
    ck.swap_character_texture(tex, "sisi_arachne_mat")

    m_hair = ru.make_solid_material("sisi_lavender", (0.68, 0.48, 0.86), roughness=0.64)
    m_chitin = ru.make_solid_material("sisi_violet_chitin", (0.20, 0.12, 0.30), roughness=0.32, metallic=0.25)
    m_abdo = ru.make_solid_material("sisi_plum_abdo", (0.28, 0.16, 0.42), roughness=0.38)
    m_gold = ru.make_solid_material("sisi_gold", (0.94, 0.74, 0.24), roughness=0.24, metallic=0.88)
    m_yarn = ru.make_solid_material("sisi_yarn", (0.58, 0.34, 0.78), roughness=0.86)

    hb = ck.measure_head_rest(bpy.data.objects["Mage_Head"])
    h_parts = [
        ck.add_sphere("SisiHairCap", 0.47, (0, 0.04, hb["zmax"] - 0.14), (1.06, 1.04, 0.68), seg=12, ring=8, mat=m_hair),
        ck.add_cone("SisiHairBack", 0.38, 0.26, 0.96, 10, (0, hb["ymax"] + 0.02, hb["cz"] - 0.24),
                    rot=(math.radians(12), 0, 0), scale=(1.2, 0.42, 1.0), mat=m_hair),
        ck.add_sphere("SisiPin", 0.085, (0.37, -0.02, hb["zmax"] - 0.18), (0.6, 1.0, 1.0), mat=m_gold),
        ck.add_sphere("SisiPinGem", 0.055, (0.41, -0.04, hb["zmax"] - 0.18), (0.6, 0.9, 0.9), mat=m_yarn),
    ]
    for side in (-1, 1):
        h_parts.append(ck.add_sphere(f"SisiWave_{side}", 0.17, (side * 0.40, -0.02, hb["cz"] - 0.08),
                                     (0.66, 0.88, 1.65), seg=10, ring=7, mat=m_hair))
    ck.bind_object_to_bone(ck.join_objects(h_parts, "Sisi_LavenderHair"), arm, "head")

    # Glossy violet-gold spider lower body + 8 graceful 3-segment legs touching z=0.0!
    sp_parts = [
        ck.add_sphere("Cephalothorax", 0.38, (0, 0.06, 0.48), (1.05, 1.18, 0.72), seg=12, ring=8, mat=m_chitin),
        ck.add_torus("WaistBand", 0.28, 0.045, (0, -0.01, 0.61), scale=(1.05, 0.96, 0.8), mat=m_gold),
        ck.add_sphere("Abdomen", 0.56, (0, 0.78, 0.56), (0.98, 1.24, 0.88), seg=14, ring=10, mat=m_abdo),
        ck.add_torus("AbdoGold1", 0.52, 0.032, (0, 0.78, 0.58), rot=(math.radians(90), 0, 0), scale=(1.0, 0.86, 1.0), mat=m_gold),
        ck.add_torus("AbdoGold2", 0.44, 0.028, (0, 1.05, 0.58), rot=(math.radians(90), 0, 0), scale=(0.95, 0.80, 1.0), mat=m_gold),
        # Cute purple yarn ball charm at hip
        ck.add_sphere("YarnBall", 0.11, (0.34, -0.18, 0.58), mat=m_yarn),
    ]
    # 4 legs per side (front-most forward, rear-most back), all tips planted at z=0.02!
    leg_angles = [(-0.42, 0.84, 0.92), (-0.12, 0.96, 0.82), (0.20, 0.98, 0.82), (0.52, 0.88, 0.92)]
    for side in (-1, 1):
        for i, (y_off, reach, knee_z) in enumerate(leg_angles):
            pts = [
                (side * 0.24, 0.10 + y_off * 0.35, 0.46, 0.072, m_chitin),
                (side * (0.24 + reach * 0.56), 0.10 + y_off * 0.85, knee_z, 0.056, m_abdo),
                (side * (0.24 + reach * 0.92), 0.10 + y_off * 1.15, 0.44, 0.042, m_chitin),
                (side * (0.24 + reach * 1.08), 0.10 + y_off * 1.28, 0.02, 0.022, m_gold),
            ]
            sp_parts.extend(add_chain(f"SpLeg_{side}_{i}", pts, seg=6))
    ck.bind_object_to_bone(ck.join_objects(sp_parts, "Sisi_SpiderBody"), arm, "hips")

    out = OUT_DIR / "hero_sisi_arachne.glb"
    ck.finalize_and_export_character(arm, out, arm_scale)
    return out


def build_hill_herbalist():
    bpy.ops.wm.read_factory_settings(use_empty=True)
    bpy.ops.import_scene.gltf(filepath=str(ck.KAYKIT_CHARS / "Barbarian.glb"))
    arm = bpy.data.objects["Rig"]
    arm.data.pose_position = 'REST'
    bpy.context.view_layer.update()

    keep = {"Barbarian_Head", "Barbarian_Body", "Barbarian_ArmLeft", "Barbarian_ArmRight", "Barbarian_LegLeft", "Barbarian_LegRight"}
    ck.remove_kaykit_extras(keep)
    ck.reshape_body_preset("Barbarian", "broad_male")
    arm_scale = (1.12, 1.12, 1.10)
    bpy.context.view_layer.update()

    tex = ck.recolor_kaykit_atlas(
        ck.KAYKIT_TEXS / "barbarian_texture.png",
        ck.CHAR_TEX_DIR / "hill_herbalist_texture.png",
        {
            (0, 0): ((242, 194, 162), (216, 164, 130)),  # Rosy warm skin
            (1, 0): ((98, 62, 38), (64, 38, 22)),        # Thick warm brown hair/beard
            (2, 0): ((38, 28, 22), (22, 16, 12)),        # Warm dark eyes
            (3, 0): ((178, 166, 92), (126, 114, 54)),    # Brass buckle
            (6, 0): ((106, 68, 42), (72, 44, 26)),       # Brown cross-straps/belt
            (7, 0): ((82, 54, 36), (52, 34, 22)),        # Sturdy boots
            (0, 1): ((242, 236, 224), (210, 202, 186)),  # Off-white apothecary coat
            (1, 1): ((234, 186, 152), (206, 154, 120)),  # Arms
            (2, 1): ((108, 152, 82), (72, 108, 52)),     # Green herb leaf trim
            (7, 2): ((234, 186, 152), (206, 154, 120)),  # Hands
            (3, 2): ((88, 66, 48), (58, 42, 30)),        # Brown trousers
        },
    )
    ck.swap_character_texture(tex, "hill_herbalist_mat")

    m_hair = ru.make_solid_material("hill_brown_hair", (0.34, 0.20, 0.11), roughness=0.80)
    m_pack = ru.make_solid_material("hill_pack", (0.42, 0.26, 0.14), roughness=0.82)
    m_roll = ru.make_solid_material("hill_linen_roll", (0.88, 0.82, 0.68), roughness=0.84)
    m_herb = ru.make_solid_material("hill_herb", (0.36, 0.64, 0.26), roughness=0.76)
    m_v1 = ru.make_solid_material("hill_vial_green", (0.28, 0.88, 0.44), roughness=0.18, emission_strength=0.65)
    m_v2 = ru.make_solid_material("hill_vial_amber", (0.98, 0.68, 0.22), roughness=0.18, emission_strength=0.65)
    m_v3 = ru.make_solid_material("hill_vial_aqua", (0.28, 0.82, 0.98), roughness=0.18, emission_strength=0.65)
    m_cork = ru.make_solid_material("hill_cork", (0.64, 0.44, 0.26), roughness=0.82)

    hb = ck.measure_head_rest(bpy.data.objects["Barbarian_Head"])
    h_parts = [
        ck.add_sphere("HillHair", 0.48, (0, 0.04, hb["zmax"] - 0.14), (1.06, 1.05, 0.66), seg=12, ring=8, mat=m_hair),
        ck.add_sphere("HillHairBack", 0.36, (0, hb["ymax"] - 0.03, hb["cz"] - 0.02), (1.08, 0.46, 0.78), seg=10, ring=7, mat=m_hair),
        # Warm full round brown beard kept clearly below eyes!
        ck.add_sphere("HillBeard", 0.28, (0, hb["nose_y"] + 0.13, hb["zmin"] + 0.10), (1.18, 0.66, 0.74), seg=10, ring=7, mat=m_hair),
        ck.add_sphere("HillMustL", 0.105, (-0.11, hb["nose_y"] + 0.00, hb["cz"] - 0.16), (1.22, 0.60, 0.56), rot=(0, 0.3, 0), mat=m_hair),
        ck.add_sphere("HillMustR", 0.105, (0.11, hb["nose_y"] + 0.00, hb["cz"] - 0.16), (1.22, 0.60, 0.56), rot=(0, -0.3, 0), mat=m_hair),
    ]
    for side in (-1, 1):
        h_parts.append(ck.add_box(f"HillBrow_{side}", (0.15, 0.07, 0.055), (side * 0.15, hb["ymin"] + 0.01, hb["cz"] + 0.10), mat=m_hair, bevel=0.015))
    ck.bind_object_to_bone(ck.join_objects(h_parts, "Hill_HairBeard"), arm, "head")

    c_parts = [
        # Huge loaded herbalist backpack
        ck.add_box("HillPack", (0.72, 0.44, 0.70), (0, 0.46, 0.96), mat=m_pack, bevel=0.06),
        ck.add_cone("HillRoll1", 0.12, 0.12, 0.74, 10, (0, 0.48, 1.38), rot=(0, math.radians(90), 0), mat=m_roll),
        ck.add_cone("HillHerb1", 0.09, 0.02, 0.34, 5, (-0.22, 0.50, 1.54), rot=(0.2, -0.25, 0), mat=m_herb),
        ck.add_cone("HillHerb2", 0.09, 0.02, 0.38, 5, (0.18, 0.52, 1.56), rot=(0.15, 0.28, 0), mat=m_herb),
        ck.add_cone("HillHerb3", 0.08, 0.02, 0.32, 5, (0.02, 0.54, 1.52), rot=(0.28, 0.05, 0), mat=m_herb),
        # 3 colorful glowing potion vials lined on front belt!
        ck.add_sphere("Vial1", 0.078, (-0.22, -0.40, 0.62), mat=m_v1),
        ck.add_cone("Cork1", 0.032, 0.04, 0.07, 7, (-0.22, -0.40, 0.71), mat=m_cork),
        ck.add_sphere("Vial2", 0.078, (0.0, -0.42, 0.62), mat=m_v2),
        ck.add_cone("Cork2", 0.032, 0.04, 0.07, 7, (0.0, -0.42, 0.71), mat=m_cork),
        ck.add_sphere("Vial3", 0.078, (0.22, -0.40, 0.62), mat=m_v3),
        ck.add_cone("Cork3", 0.032, 0.04, 0.07, 7, (0.22, -0.40, 0.71), mat=m_cork),
    ]
    ck.bind_object_to_bone(ck.join_objects(c_parts, "Hill_HerbalistPack"), arm, "chest")

    out = OUT_DIR / "hero_hill_herbalist.glb"
    ck.finalize_and_export_character(arm, out, arm_scale)
    return out


def build_guru_goblin_elder():
    bpy.ops.wm.read_factory_settings(use_empty=True)
    bpy.ops.import_scene.gltf(filepath=str(ck.KAYKIT_CHARS / "Rogue.glb"))
    arm = bpy.data.objects["Rig"]
    arm.data.pose_position = 'REST'
    bpy.context.view_layer.update()

    keep = {"Rogue_Head", "Rogue_Body", "Rogue_ArmLeft", "Rogue_ArmRight", "Rogue_LegLeft", "Rogue_LegRight", "Rogue_Cape"}
    ck.remove_kaykit_extras(keep)
    ck.reshape_body_preset("Rogue", "goblin")
    arm_scale = (0.84, 0.84, 0.78)
    bpy.context.view_layer.update()

    tex = ck.recolor_kaykit_atlas(
        ck.KAYKIT_TEXS / "rogue_texture.png",
        ck.CHAR_TEX_DIR / "guru_goblin_elder_texture.png",
        {
            (0, 0): ((132, 168, 76), (92, 124, 48)),     # Olive-green goblin skin
            (1, 0): ((238, 236, 228), (196, 192, 182)),  # White elder topknot/beard
            (0, 1): ((58, 114, 78), (36, 76, 52)),       # Deep emerald tribal tunic
            (1, 1): ((148, 86, 56), (102, 54, 34)),      # Woven terracotta cape
            (5, 2): ((126, 162, 72), (88, 118, 46)),     # Green hands
            (6, 0): ((116, 74, 44), (76, 48, 28)),       # Belt
            (3, 2): ((98, 66, 42), (66, 44, 28)),        # Boots
        },
    )
    ck.swap_character_texture(tex, "guru_goblin_mat")

    m_skin = ru.make_solid_material("guru_skin", (0.46, 0.62, 0.26), roughness=0.76)
    m_wht = ru.make_solid_material("guru_white_beard", (0.94, 0.92, 0.86), roughness=0.84)
    m_shawl = ru.make_solid_material("guru_shawl", (0.62, 0.34, 0.20), roughness=0.88)
    m_turq = ru.make_solid_material("guru_turquoise", (0.20, 0.78, 0.74), roughness=0.45)
    m_terra = ru.make_solid_material("guru_terracotta", (0.86, 0.38, 0.22), roughness=0.55)
    m_fth = ru.make_solid_material("guru_feather", (0.94, 0.78, 0.34), roughness=0.72)

    hb = ck.measure_head_rest(bpy.data.objects["Rogue_Head"])
    h_parts = [
        # Wide pointed horizontal goblin ears + round nose + snowy white topknot tuft
        ck.add_cone("GuruEarL", 0.14, 0.02, 0.56, 6, (hb["xmax"] + 0.18, -0.02, hb["cz"] - 0.04),
                    rot=(0, math.radians(88), math.radians(-10)), scale=(0.65, 1.0, 1.0), mat=m_skin),
        ck.add_cone("GuruEarR", 0.14, 0.02, 0.56, 6, (hb["xmin"] - 0.18, -0.02, hb["cz"] - 0.04),
                    rot=(0, math.radians(-88), math.radians(10)), scale=(0.65, 1.0, 1.0), mat=m_skin),
        ck.add_sphere("GuruNose", 0.13, (0, hb["nose_y"] - 0.04, hb["cz"] - 0.05), (0.94, 1.18, 0.84), mat=m_skin),
        ck.add_cone("GuruTopknot", 0.16, 0.05, 0.28, 7, (0, 0.04, hb["zmax"] + 0.04), rot=(math.radians(24), 0, 0), mat=m_wht),
        # Iconic long flowing triangular white elder beard below nose/eyes!
        ck.add_cone("GuruBeard", 0.29, 0.06, 0.78, 8, (0, hb["nose_y"] + 0.06, hb["zmin"] - 0.18),
                    rot=(math.radians(6), 0, 0), scale=(1.10, 0.52, 1.0), mat=m_wht),
    ]
    ck.bind_object_to_bone(ck.join_objects(h_parts, "Guru_GoblinElderHead"), arm, "head")

    c_parts = [
        ck.add_torus("GuruShawl", 0.34, 0.105, (0, 0.02, 1.14), scale=(1.12, 1.04, 0.85), mat=m_shawl),
    ]
    for i, bx in enumerate((-0.18, -0.09, 0.0, 0.09, 0.18)):
        c_parts.append(ck.add_sphere(f"GuruBead_{i}", 0.052, (bx, -0.35 + abs(bx) * 0.32, 0.94 - abs(bx) * 0.18),
                                     mat=m_turq if i % 2 == 0 else m_terra))
    c_parts.append(ck.add_box("GuruFeather1", (0.06, 0.03, 0.22), (-0.28, -0.22, 0.98), rot=(0, -0.3, 0), mat=m_fth, bevel=0.01))
    c_parts.append(ck.add_box("GuruFeather2", (0.06, 0.03, 0.20), (0.28, -0.22, 0.98), rot=(0, 0.3, 0), mat=m_turq, bevel=0.01))
    ck.bind_object_to_bone(ck.join_objects(c_parts, "Guru_ShawlBeads"), arm, "chest")

    out = OUT_DIR / "hero_guru_goblin_elder.glb"
    ck.finalize_and_export_character(arm, out, arm_scale)
    return out


def build_mira_elf_chef():
    bpy.ops.wm.read_factory_settings(use_empty=True)
    bpy.ops.import_scene.gltf(filepath=str(ck.KAYKIT_CHARS / "Rogue.glb"))
    arm = bpy.data.objects["Rig"]
    arm.data.pose_position = 'REST'
    bpy.context.view_layer.update()

    keep = {"Rogue_Head", "Rogue_Body", "Rogue_ArmLeft", "Rogue_ArmRight", "Rogue_LegLeft", "Rogue_LegRight"}
    ck.remove_kaykit_extras(keep)
    ck.reshape_body_preset("Rogue", "slim_female")
    arm_scale = (0.92, 0.92, 0.95)
    bpy.context.view_layer.update()

    tex = ck.recolor_kaykit_atlas(
        ck.KAYKIT_TEXS / "rogue_texture.png",
        ck.CHAR_TEX_DIR / "mira_elf_chef_texture.png",
        {
            (0, 0): ((248, 214, 188), (226, 186, 158)),  # Warm fair skin
            (1, 0): ((138, 88, 52), (96, 58, 32)),       # Wavy chestnut-brown hair
            (0, 1): ((246, 240, 228), (218, 210, 194)),  # Crisp white puffy blouse
            (1, 1): ((242, 234, 214), (214, 202, 178)),  # Cream apron
            (5, 2): ((246, 212, 186), (224, 184, 156)),  # Skin hands
            (6, 0): ((124, 78, 48), (82, 50, 30)),       # Belt
            (3, 2): ((98, 66, 44), (66, 44, 28)),        # Chocolate-brown boots/pants
        },
    )
    ck.swap_character_texture(tex, "mira_elf_chef_mat")

    m_hair = ru.make_solid_material("mira_chestnut", (0.50, 0.30, 0.16), roughness=0.72)
    m_skin = ru.make_solid_material("mira_skin", (0.96, 0.83, 0.72), roughness=0.72)
    m_red = ru.make_solid_material("mira_red_scarf", (0.78, 0.22, 0.20), roughness=0.82)
    m_apron = ru.make_solid_material("mira_apron", (0.96, 0.92, 0.82), roughness=0.84)
    m_leaf = ru.make_solid_material("mira_leaf", (0.36, 0.66, 0.30), roughness=0.76)
    m_pouch = ru.make_solid_material("mira_pouch", (0.44, 0.28, 0.16), roughness=0.82)

    hb = ck.measure_head_rest(bpy.data.objects["Rogue_Head"])
    h_parts = [
        ck.add_sphere("MiraHairCap", 0.46, (0, 0.04, hb["zmax"] - 0.14), (1.06, 1.04, 0.68), seg=12, ring=8, mat=m_hair),
        ck.add_cone("MiraHairBack", 0.36, 0.26, 0.84, 10, (0, hb["ymax"] + 0.02, hb["cz"] - 0.22),
                    rot=(math.radians(12), 0, 0), scale=(1.18, 0.44, 1.0), mat=m_hair),
    ]
    for side in (-1, 1):
        h_parts.append(ck.add_sphere(f"MiraCurl_{side}", 0.16, (side * 0.38, -0.02, hb["cz"] - 0.08),
                                     (0.68, 0.88, 1.55), seg=10, ring=7, mat=m_hair))
        h_parts.append(ck.add_cone(f"MiraEar_{side}", 0.085, 0.015, 0.40, 6, (side * (hb["xmax"] + 0.12), -0.02, hb["cz"] + 0.02),
                                   rot=(math.radians(-10), math.radians(side * 76), math.radians(-side * 16)), scale=(0.62, 1.0, 1.0), mat=m_skin))
    ck.bind_object_to_bone(ck.join_objects(h_parts, "Mira_HairEars"), arm, "head")

    c_parts = [
        ck.add_torus("MiraScarf", 0.28, 0.068, (0, 0.0, 1.15), scale=(1.10, 1.02, 0.85), mat=m_red),
        ck.add_box("MiraScarfKnot", (0.12, 0.06, 0.22), (0.04, -0.30, 1.02), rot=(math.radians(-16), -0.1, 0), mat=m_red, bevel=0.015),
        ck.add_box("MiraApronTop", (0.36, 0.05, 0.34), (0, -0.27, 0.90), mat=m_apron, bevel=0.012),
        ck.add_box("MiraApronSkirt", (0.48, 0.06, 0.32), (0, -0.29, 0.60), mat=m_apron, bevel=0.015),
        ck.add_sphere("MiraLeaf", 0.065, (0, -0.33, 0.62), (0.75, 0.35, 1.25), rot=(0, 0.28, 0), mat=m_leaf),
        ck.add_box("MiraPouch", (0.15, 0.20, 0.18), (0.32, 0.0, 0.60), mat=m_pouch, bevel=0.03),
    ]
    ck.bind_object_to_bone(ck.join_objects(c_parts, "Mira_ChefApron"), arm, "chest")

    out = OUT_DIR / "hero_mira_elf_chef.glb"
    ck.finalize_and_export_character(arm, out, arm_scale)
    return out


if __name__ == "__main__":
    p_name = build_nameless_hooded()
    p_bdr = build_baby_dragon()
    p_sisi = build_sisi_arachne()
    p_hill = build_hill_herbalist()
    p_guru = build_guru_goblin_elder()
    p_mira = build_mira_elf_chef()
    specs = [
        (p_name, "Nameless", -5.4, "Idle_Rig", ()),
        (p_bdr, "Baby Dragon", -3.4, "Idle_Dragon", ()),
        (p_sisi, "Sisi (Arachne)", -1.2, "Idle_Rig", ()),
        (p_hill, "Hill (Herbalist)", 1.3, "Cheer_Rig", ()),
        (p_guru, "Guru (Elder)", 3.3, "Idle_Rig", ()),
        (p_mira, "Mira (Chef)", 5.1, "Cheer_Rig", ()),
    ]
    ck.render_lineup_and_save_blend(
        specs, OUT_BLEND, OUT_PREV,
        "Wave 3 Pack F3 — Frontier Heroes & Companions (Nameless, Baby Dragon, Sisi, Hill, Guru, Mira)",
        "Nameless  |  Baby Dragon (3 Anims)  |  Sisi Arachne (8 Legs)  |  Hill  |  Guru  |  Mira",
    )
