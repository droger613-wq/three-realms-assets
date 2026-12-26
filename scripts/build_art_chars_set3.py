"""Build Wave 5 Set 3 — 7 Art-Matched KayKit-Style 3D Characters (Image 3):
18. char_18_dark_elf_assassin.glb  (黑精靈刺客 — purple hood, silver braids, flower, twin purple-gem daggers)
19. char_19_orc_warrior.glb        (Orc 獸人戰士 — olive orc, black topknot/beard, tusks, fur pauldron, battleaxe)
20. char_20_king_slime.glb         (皇冠史萊姆王 — custom 3-bone rig, 3 bounce anims, glossy blue dome, gold crown)
21. char_21_goblin_adventurer.glb  (哥布林冒險者 — mint leafy hair, backpack w/ green vial, cream scarf, spear)
22. char_22_baby_dragon.glb        (金色幼龍 — custom 6-bone rig, 3 anims, golden-peach dragon, green collar + bell)
23. char_23_skeleton_knight.glb    (骷髏騎士 — visor helm w/ purple plume, neon-purple eyes, sword, cross shield)
24. char_24_sisi_arachne_gothic.glb(絲絲哥德蜘蛛娘 — wavy dark hair, spider hairpin, lace bustle, 8-legged body)
Exports to models/characters_art/, saves blend/art_chars_set3.blend, renders previews/21_art_chars_set3_25d.png + 2 closeups.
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
OUT = ah.OUT_DIR
BLEND = BASE_DIR / "blend" / "art_chars_set3.blend"
PREV = BASE_DIR / "previews" / "21_art_chars_set3_25d.png"


def _load(glb_name, keep, preset):
    bpy.ops.wm.read_factory_settings(use_empty=True)
    bpy.ops.import_scene.gltf(filepath=str(ck.KAYKIT_CHARS / glb_name))
    arm = bpy.data.objects["Rig"]
    arm.data.pose_position = 'REST'
    bpy.context.view_layer.update()
    ck.remove_kaykit_extras(keep)
    prefix = glb_name.replace("_Hooded", "").replace(".glb", "")
    ck.reshape_body_preset(prefix, preset)
    if glb_name == "Rogue_Hooded.glb":
        head = bpy.data.objects.get("Rogue_Head_Hooded")
        if head:
            for v in head.data.vertices:
                v.co.x *= 0.94
                v.co.y *= 0.94
                v.co.z = 1.241 + (v.co.z - 1.241) * 0.94
            head.data.update()
    bpy.context.view_layer.update()
    return arm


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


def build_18_dark_elf_assassin():
    arm = _load("Rogue_Hooded.glb", {"Rogue_Head_Hooded", "Rogue_Body", "Rogue_ArmLeft", "Rogue_ArmRight", "Rogue_LegLeft", "Rogue_LegRight", "Rogue_Cape"}, "slim_female")
    tex = ck.recolor_kaykit_atlas(
        ck.KAYKIT_TEXS / "rogue_texture.png", ck.CHAR_TEX_DIR / "art18_dark_elf.png",
        {
            (0, 0): ((198, 178, 212), (160, 138, 176)),
            (1, 0): ((72, 42, 92), (42, 22, 58)),
            (0, 1): ((58, 42, 68), (34, 22, 42)),
            (1, 1): ((78, 44, 96), (44, 22, 58)),
            (5, 2): ((186, 166, 200), (146, 126, 162)),
            (6, 0): ((106, 68, 44), (66, 40, 26)),
            (3, 2): ((48, 34, 54), (28, 18, 34)),
        },
    )
    ck.swap_character_texture(tex, "art18_delf_mat")
    m_skin = ah.srgb_mat("a18_skin", (196, 176, 210), roughness=0.68)
    m_hair = ah.srgb_mat("a18_hair", (226, 226, 238), roughness=0.58)
    m_purp = ah.srgb_mat("a18_purp", (166, 62, 228), roughness=0.14, emission_strength=1.2)
    m_steel = ah.srgb_mat("a18_steel", (176, 184, 198), roughness=0.22, metallic=0.90)
    m_dark = ah.srgb_mat("a18_dark", (54, 38, 64), roughness=0.72)

    hb = ck.measure_head_rest(bpy.data.objects["Rogue_Head_Hooded"])
    h = ah.add_elf_ears("DElfA", hb, m_skin, length=0.44, droop_deg=76)
    h.append(ck.add_sphere("DElfFl", 0.088, (0.30, -0.14, hb["zmax"] - 0.16), mat=m_purp))
    for side in (-1, 1):
        h.extend(ah.add_chain(f"DElfBraid_{side}", [
            (side * 0.34, -0.06, hb["cz"] - 0.04, 0.082, m_hair),
            (side * 0.36, -0.10, hb["cz"] - 0.32, 0.072, m_hair),
            (side * 0.32, -0.12, hb["cz"] - 0.56, 0.046, m_hair),
        ], seg=7))
    ah.bind_hair_back(h, "DElfA_Head", arm, "head")

    c = [
        ck.add_sphere("DElfClasp", 0.068, (0, -0.34, 1.04), (0.85, 0.5, 1.25), mat=m_purp),
        ck.add_sphere("DElfBeltGem", 0.060, (0, -0.33, 0.66), (0.85, 0.5, 1.15), mat=m_purp),
    ]
    ah.bind_hair_back(c, "DElfA_Clasp", arm, "chest")
    ah.bind_hair_back(ah.build_dagger(ah.hand_anchor("r", "slim_female"), "r", m_steel, m_dark, m_dark, m_gem=m_purp, length=0.52), "DElfA_DagR", arm, "handslot.r")
    ah.bind_hair_back(ah.build_dagger(ah.hand_anchor("l", "slim_female"), "l", m_steel, m_dark, m_dark, m_gem=m_purp, length=0.52), "DElfA_DagL", arm, "handslot.l")
    out = OUT / "char_18_dark_elf_assassin.glb"
    ck.finalize_and_export_character(arm, out, (0.93, 0.93, 0.96))
    return out


def build_19_orc_warrior():
    arm = _load("Barbarian.glb", {"Barbarian_Head", "Barbarian_Body", "Barbarian_ArmLeft", "Barbarian_ArmRight", "Barbarian_LegLeft", "Barbarian_LegRight"}, "broad_male")
    tex = ck.recolor_kaykit_atlas(
        ck.KAYKIT_TEXS / "barbarian_texture.png", ck.CHAR_TEX_DIR / "art19_orc_warrior.png",
        {
            (0, 0): ((124, 162, 66), (86, 118, 42)),
            (1, 0): ((38, 32, 30), (20, 18, 16)),
            (2, 0): ((42, 28, 22), (24, 16, 12)),
            (3, 0): ((186, 150, 76), (124, 96, 44)),
            (6, 0): ((116, 70, 42), (76, 44, 24)),
            (7, 0): ((78, 48, 30), (48, 28, 18)),
            (0, 1): ((122, 160, 64), (84, 116, 40)),
            (1, 1): ((124, 162, 66), (86, 118, 42)),
            (2, 1): ((106, 62, 38), (66, 38, 22)),
            (7, 2): ((124, 162, 66), (86, 118, 42)),
            (3, 2): ((54, 72, 46), (34, 46, 28)),
        },
    )
    ck.swap_character_texture(tex, "art19_orc_mat")
    m_skin = ah.srgb_mat("a19_skin", (120, 158, 62), roughness=0.76)
    m_hair = ah.srgb_mat("a19_hair", (36, 30, 28), roughness=0.78)
    m_bone = ah.srgb_mat("a19_bone", (242, 234, 212), roughness=0.52)
    m_fur = ah.srgb_mat("a19_fur", (134, 96, 62), roughness=0.88)
    m_leath = ah.srgb_mat("a19_leath", (108, 64, 38), roughness=0.82)
    m_iron = ah.srgb_mat("a19_iron", (134, 140, 148), roughness=0.34, metallic=0.86)
    m_gold = ah.srgb_mat("a19_gold", (236, 188, 68), roughness=0.26, metallic=0.86)
    m_potion = ah.srgb_mat("a19_vial", (82, 228, 108), roughness=0.14, emission_strength=0.75)

    hb = ck.measure_head_rest(bpy.data.objects["Barbarian_Head"])
    h = [
        ck.add_sphere("OrcCap", 0.45, (0, 0.04, hb["zmax"] - 0.14), (1.06, 1.06, 0.60), mat=m_hair),
        ck.add_cone("OrcKnot", 0.16, 0.06, 0.40, 7, (0, 0.16, hb["zmax"] + 0.18), rot=(math.radians(38), 0, 0), mat=m_hair),
        ck.add_torus("OrcTie", 0.12, 0.025, (0, 0.08, hb["zmax"] + 0.04), mat=m_gold),
        ck.add_sphere("OrcBeard", 0.25, (0, hb["nose_y"] + 0.14, hb["zmin"] + 0.08), (1.18, 0.56, 0.58), mat=m_hair),
    ]
    for side in (-1, 1):
        h.append(ck.add_cone(f"OrcEar_{side}", 0.095, 0.015, 0.34, 6, (side * (hb["xmax"] + 0.08), 0.0, hb["cz"]),
                             rot=(0, math.radians(side * 82), 0), scale=(0.6, 1.0, 1.0), mat=m_skin))
        h.append(ck.add_cone(f"OrcTusk_{side}", 0.058, 0.012, 0.22, 6, (side * 0.15, hb["nose_y"] - 0.04, hb["cz"] - 0.16),
                             rot=(math.radians(-18), math.radians(-side * 10), 0), mat=m_bone))
    h.append(ck.add_torus("OrcEarring", 0.058, 0.014, (-hb["xmax"] - 0.08, 0.0, hb["cz"] - 0.09), rot=(math.radians(90), 0, 0), mat=m_gold))
    ah.bind_hair_back(h, "OrcW_Head", arm, "head")

    c = [
        ck.add_sphere("OrcPauld", 0.30, (-0.49, 0.0, 1.12), (1.04, 1.12, 0.78), rot=(0, math.radians(-22), 0), mat=m_leath),
        ck.add_torus("OrcPauldFur", 0.25, 0.072, (-0.49, 0.0, 1.00), rot=(0, math.radians(-22), 0), mat=m_fur),
        ck.add_box("OrcXStrap1", (0.11, 0.06, 0.80), (0, -0.43, 0.90), rot=(0, math.radians(38), 0), mat=m_leath, bevel=0.015),
        ck.add_box("OrcXStrap2", (0.11, 0.06, 0.80), (0, -0.43, 0.90), rot=(0, math.radians(-38), 0), mat=m_leath, bevel=0.015),
        ck.add_sphere("OrcVial", 0.088, (0.38, -0.28, 0.56), (0.9, 0.9, 1.25), mat=m_potion),
    ]
    ah.bind_hair_back(c, "OrcW_Gear", arm, "chest")
    ah.bind_hair_back(ah.build_battleaxe_right(ah.hand_anchor("r", "broad_male"), m_leath, m_iron, m_gold), "OrcW_Axe", arm, "handslot.r")
    out = OUT / "char_19_orc_warrior.glb"
    ck.finalize_and_export_character(arm, out, (1.24, 1.24, 1.20))
    return out


def build_20_king_slime():
    """Custom 3-bone rigged glossy blue King Slime with 5-point golden crown & purple gem."""
    bpy.ops.wm.read_factory_settings(use_empty=True)
    m_pal = ru.make_palette_material("kslime_pal_mat", ck.PALETTE_PNG, roughness=0.22, specular=0.65)
    m_body = ah.srgb_mat("a20_slime", (58, 152, 250), roughness=0.14)
    m_gold = ah.srgb_mat("a20_gold", (246, 200, 62), roughness=0.22, metallic=0.88)
    m_gem = ah.srgb_mat("a20_gem", (184, 62, 248), roughness=0.10, emission_strength=1.2)
    m_eye = ah.srgb_mat("a20_eye", (22, 24, 34), roughness=0.10)
    m_hi = ah.srgb_mat("a20_hi", (252, 252, 255), roughness=0.10, emission_strength=0.6)
    m_cheek = ah.srgb_mat("a20_cheek", (248, 132, 162), roughness=0.55)
    m_mouth = ah.srgb_mat("a20_mouth", (228, 76, 98), roughness=0.40)

    bpy.ops.object.armature_add(location=(0, 0, 0))
    arm = bpy.context.active_object
    arm.name = "SlimeKingRig"
    bpy.ops.object.mode_set(mode='EDIT')
    ebs = arm.data.edit_bones
    b_root = ebs[0]
    b_root.name = "Root"
    b_root.head, b_root.tail = (0, 0, 0), (0, 0, 0.20)
    b_body = ebs.new("Body")
    b_body.head, b_body.tail, b_body.parent = (0, 0, 0.0), (0, 0, 0.90), b_root
    b_crown = ebs.new("Crown")
    b_crown.head, b_crown.tail, b_crown.parent = (0, 0, 0.90), (0, 0, 1.32), b_body
    bpy.ops.object.mode_set(mode='OBJECT')

    parts = [
        ah.tag_vg(ck.add_sphere("SlBody", 0.56, (0, 0, 0.48), (1.08, 1.04, 0.88), seg=20, ring=14, mat=m_body, flat=False), "Body"),
        ah.tag_vg(ck.add_sphere("SlBasePad", 0.16, (0, 0, 0.12), (1.0, 1.0, 0.5), seg=10, ring=6, swatch="slime_aqua", puv=PUV, mat=m_pal), "Body"),
        ah.tag_vg(ck.add_sphere("SlMouth", 0.095, (0, -0.53, 0.34), (1.15, 0.38, 0.78), mat=m_mouth), "Body"),
    ]
    for side in (-1, 1):
        parts.extend([
            ah.tag_vg(ck.add_sphere(f"SlEye_{side}", 0.072, (side * 0.20, -0.51, 0.48), (0.85, 0.55, 1.10), mat=m_eye), "Body"),
            ah.tag_vg(ck.add_sphere(f"SlHi_{side}", 0.025, (side * 0.185, -0.555, 0.515), mat=m_hi), "Body"),
            ah.tag_vg(ck.add_sphere(f"SlChk_{side}", 0.068, (side * 0.31, -0.45, 0.38), (1.15, 0.38, 0.65), mat=m_cheek), "Body"),
        ])
    # 5-point golden crown + purple central gem
    parts.append(ah.tag_vg(ck.add_torus("CrBand", 0.24, 0.052, (0, -0.02, 0.94), scale=(1.04, 1.04, 0.92), mat=m_gold), "Crown"))
    for i in range(5):
        ang = i * (math.pi * 2 / 5) - math.pi / 2
        px, py = math.cos(ang) * 0.24, -0.02 + math.sin(ang) * 0.24
        parts.append(ah.tag_vg(ck.add_cone(f"CrPt_{i}", 0.075, 0.012, 0.28, 5, (px, py, 1.10), mat=m_gold), "Crown"))
        parts.append(ah.tag_vg(ck.add_sphere(f"CrTip_{i}", 0.036, (px, py, 1.24), mat=m_gold), "Crown"))
    parts.append(ah.tag_vg(ck.add_sphere("CrGem", 0.068, (0, -0.30, 0.96), (0.85, 0.55, 1.15), mat=m_gem), "Crown"))

    mesh = ck.join_objects(parts, "KingSlime_Mesh")
    bpy.context.view_layer.update()
    min_z = min((mesh.matrix_world @ v.co).z for v in mesh.data.vertices)
    for v in mesh.data.vertices:
        v.co.z -= min_z
    mesh.data.update()
    mesh.parent = arm
    mesh.matrix_parent_inverse = arm.matrix_world.inverted()
    mesh.modifiers.new(name="Armature", type='ARMATURE').object = arm

    arm.animation_data_create()
    idle = _make_action(arm, "Idle_Bounce", [
        (1, {"Body": {"s": (1.0, 1.0, 1.0)}}),
        (12, {"Body": {"s": (1.08, 1.08, 0.88)}, "Crown": {"l": (0, 0, -0.08)}}),
        (24, {"Body": {"s": (0.95, 0.95, 1.08)}, "Crown": {"l": (0, 0, 0.06)}}),
        (36, {"Body": {"s": (1.0, 1.0, 1.0)}}),
    ])
    _make_action(arm, "Hop_Move", [
        (1, {"Body": {"s": (1.10, 1.10, 0.86)}}),
        (10, {"Body": {"l": (0, 0, 0.34), "s": (0.92, 0.92, 1.12)}, "Crown": {"l": (0, 0, 0.05)}}),
        (20, {"Body": {"s": (1.0, 1.0, 1.0)}}),
    ])
    _make_action(arm, "Cheer_Squish", [
        (1, {"Body": {"s": (1.0, 1.0, 1.0)}}),
        (8, {"Body": {"l": (0, 0, 0.24), "r": (0, 0, 0.14)}, "Crown": {"r": (0, 0, -0.20)}}),
        (16, {"Body": {"l": (0, 0, 0.24), "r": (0, 0, -0.14)}, "Crown": {"r": (0, 0, 0.20)}}),
        (24, {"Body": {"s": (1.0, 1.0, 1.0)}}),
    ])
    arm.animation_data.action = idle
    bpy.context.scene.frame_set(1)
    bpy.ops.file.pack_all()
    out = OUT / "char_20_king_slime.glb"
    bpy.ops.export_scene.gltf(filepath=str(out), export_format='GLB', export_yup=True, export_apply=False,
                              export_skins=True, export_animations=True, export_animation_mode='ACTIONS',
                              export_nla_strips=False, export_materials='EXPORT')
    print(f"Exported custom rigged slime king -> {out}")
    return out


def build_21_goblin_adventurer():
    arm = _load("Rogue.glb", {"Rogue_Head", "Rogue_Body", "Rogue_ArmLeft", "Rogue_ArmRight", "Rogue_LegLeft", "Rogue_LegRight"}, "goblin")
    tex = ck.recolor_kaykit_atlas(
        ck.KAYKIT_TEXS / "rogue_texture.png", ck.CHAR_TEX_DIR / "art21_goblin_adv.png",
        {
            (0, 0): ((136, 184, 68), (96, 138, 42)),
            (1, 0): ((134, 194, 108), (86, 140, 68)),
            (0, 1): ((124, 82, 48), (82, 50, 26)),
            (1, 1): ((112, 72, 40), (74, 46, 24)),
            (5, 2): ((136, 184, 68), (96, 138, 42)),
            (6, 0): ((134, 84, 44), (88, 52, 26)),
            (3, 2): ((92, 58, 34), (58, 34, 20)),
        },
    )
    ck.swap_character_texture(tex, "art21_gobadv_mat")
    m_skin = ah.srgb_mat("a21_skin", (132, 180, 66), roughness=0.78)
    m_hair = ah.srgb_mat("a21_hair", (132, 196, 104), roughness=0.68)
    m_leaf = ah.srgb_mat("a21_leaf", (76, 166, 58), roughness=0.74)
    m_scarf = ah.srgb_mat("a21_scarf", (236, 224, 192), roughness=0.84)
    m_pack = ah.srgb_mat("a21_pack", (128, 82, 44), roughness=0.82)
    m_iron = ah.srgb_mat("a21_iron", (152, 158, 168), roughness=0.34, metallic=0.84)
    m_vial = ah.srgb_mat("a21_vial", (84, 242, 118), roughness=0.14, emission_strength=0.95)

    hb = ck.measure_head_rest(bpy.data.objects["Rogue_Head"])
    h = ah.add_goblin_ears("GobA", hb, m_skin, length=0.46)
    h.extend(ah.add_hair_cap_and_back("GobAH", hb, m_hair, back_len=0.42, back_w=1.14, side_locks=False))
    h.extend([
        ck.add_cone("GobALeaf1", 0.085, 0.015, 0.28, 5, (0.08, 0.0, hb["zmax"] + 0.18), rot=(math.radians(16), 0.36, 0), scale=(0.45, 1.0, 1.0), mat=m_leaf),
        ck.add_cone("GobALeaf2", 0.085, 0.015, 0.26, 5, (-0.10, 0.0, hb["zmax"] + 0.16), rot=(math.radians(12), -0.44, 0), scale=(0.45, 1.0, 1.0), mat=m_leaf),
    ])
    ah.bind_hair_back(h, "GobAdv_Head", arm, "head")

    c = [
        ck.add_torus("GobAScarf", 0.30, 0.082, (0, 0.0, 1.18), mat=m_scarf),
        ck.add_box("GobAPack", (0.58, 0.36, 0.62), (0, 0.42, 0.90), mat=m_pack, bevel=0.05),
        ck.add_sphere("GobAVial", 0.095, (0.34, 0.36, 0.80), (0.85, 0.85, 1.3), mat=m_vial),
    ]
    ah.bind_hair_back(c, "GobAdv_Pack", arm, "chest")
    ah.bind_hair_back(ah.build_spear_right(ah.hand_anchor("r", "goblin"), m_pack, m_iron, top_len=1.02, bot_len=0.50), "GobAdv_Spear", arm, "handslot.r")
    out = OUT / "char_21_goblin_adventurer.glb"
    ck.finalize_and_export_character(arm, out, (0.76, 0.76, 0.74))
    return out


def build_22_baby_dragon():
    """Custom 6-bone rigged golden-peach baby dragon w/ teal eyes, green collar + golden bell."""
    bpy.ops.wm.read_factory_settings(use_empty=True)
    m_pal = ru.make_palette_material("gdragon_pal_mat", ck.PALETTE_PNG, roughness=0.68, specular=0.30)
    m_body = ah.srgb_mat("a22_peach", (248, 194, 126), roughness=0.60)
    m_belly = ah.srgb_mat("a22_cream", (252, 232, 190), roughness=0.72)
    m_wing = ah.srgb_mat("a22_orange", (236, 134, 62), roughness=0.62)
    m_horn = ah.srgb_mat("a22_horn", (240, 228, 204), roughness=0.54)
    m_eye = ah.srgb_mat("a22_eye", (42, 166, 146), roughness=0.12)
    m_hi = ah.srgb_mat("a22_hi", (252, 254, 255), roughness=0.10, emission_strength=0.6)
    m_collar = ah.srgb_mat("a22_collar", (54, 148, 86), roughness=0.74)
    m_bell = ah.srgb_mat("a22_bell", (246, 202, 66), roughness=0.20, metallic=0.90)

    bpy.ops.object.armature_add(location=(0, 0, 0))
    arm = bpy.context.active_object
    arm.name = "BabyDragonRig"
    bpy.ops.object.mode_set(mode='EDIT')
    ebs = arm.data.edit_bones
    b_root = ebs[0]
    b_root.name = "Root"
    b_root.head, b_root.tail = (0, 0, 0), (0, 0, 0.25)

    def nb(name, h, t, p):
        b = ebs.new(name)
        b.head, b.tail, b.parent = h, t, p
        return b

    b_body = nb("Body", (0, 0, 0.20), (0, 0, 0.70), b_root)
    nb("Head", (0, -0.04, 0.70), (0, -0.08, 1.24), b_body)
    nb("WingL", (0.24, 0.16, 0.60), (0.72, 0.26, 0.80), b_body)
    nb("WingR", (-0.24, 0.16, 0.60), (-0.72, 0.26, 0.80), b_body)
    nb("Tail", (0, 0.24, 0.32), (0, 0.80, 0.44), b_body)
    bpy.ops.object.mode_set(mode='OBJECT')

    parts = ah.build_mini_dragon_parts("BDrg", 1.0, (0, 0, 0), m_body, m_belly, m_wing, m_horn, m_eye, m_hi,
                                       m_collar=m_collar, m_bell=m_bell, m_pal=m_pal, puv=PUV)
    for o in parts:
        nm = o.name
        if "_Head" in nm or "_Snout" in nm or "_Jaw" in nm or "_Eye" in nm or "_Horn" in nm or "_EarFin" in nm:
            ah.tag_vg(o, "Head")
        elif "_W" in nm and nm.endswith("_1"):
            ah.tag_vg(o, "WingL")
        elif "_W" in nm and nm.endswith("_-1"):
            ah.tag_vg(o, "WingR")
        elif "_Tail" in nm:
            ah.tag_vg(o, "Tail")
        else:
            ah.tag_vg(o, "Body")

    mesh = ck.join_objects(parts, "GoldBabyDragon_Mesh")
    bpy.context.view_layer.update()
    min_z = min((mesh.matrix_world @ v.co).z for v in mesh.data.vertices)
    for v in mesh.data.vertices:
        v.co.z -= min_z
    mesh.data.update()
    mesh.parent = arm
    mesh.matrix_parent_inverse = arm.matrix_world.inverted()
    mesh.modifiers.new(name="Armature", type='ARMATURE').object = arm

    arm.animation_data_create()
    idle = _make_action(arm, "Idle_Dragon", [
        (1, {"Body": {"l": (0, 0, 0.0)}, "WingL": {"r": (0, 0.08, 0)}, "WingR": {"r": (0, -0.08, 0)}, "Tail": {"r": (0, 0, 0.14)}}),
        (16, {"Body": {"l": (0, 0, 0.05)}, "WingL": {"r": (0, -0.26, 0)}, "WingR": {"r": (0, 0.26, 0)}, "Tail": {"r": (0, 0, -0.14)}}),
        (31, {"Body": {"l": (0, 0, 0.0)}, "WingL": {"r": (0, 0.08, 0)}, "WingR": {"r": (0, -0.08, 0)}, "Tail": {"r": (0, 0, 0.14)}}),
    ])
    _make_action(arm, "Walk_Dragon", [
        (1, {"Body": {"r": (0.06, 0, 0.08)}, "WingL": {"r": (0, -0.18, 0)}, "WingR": {"r": (0, 0.18, 0)}}),
        (10, {"Body": {"r": (0.06, 0, 0.0), "l": (0, 0, 0.09)}, "WingL": {"r": (0, 0.22, 0)}, "WingR": {"r": (0, -0.22, 0)}}),
        (20, {"Body": {"r": (0.06, 0, -0.08)}, "WingL": {"r": (0, -0.18, 0)}, "WingR": {"r": (0, 0.18, 0)}}),
    ])
    _make_action(arm, "Cheer_Dragon", [
        (1, {"Body": {"l": (0, 0, 0.0)}, "WingL": {"r": (0, 0.35, 0)}, "WingR": {"r": (0, -0.35, 0)}}),
        (12, {"Body": {"l": (0, 0, 0.18)}, "WingL": {"r": (0, -0.42, 0)}, "WingR": {"r": (0, 0.42, 0)}}),
        (24, {"Body": {"l": (0, 0, 0.0)}, "WingL": {"r": (0, 0.35, 0)}, "WingR": {"r": (0, -0.35, 0)}}),
    ])
    arm.animation_data.action = idle
    bpy.context.scene.frame_set(1)
    bpy.ops.file.pack_all()
    out = OUT / "char_22_baby_dragon.glb"
    bpy.ops.export_scene.gltf(filepath=str(out), export_format='GLB', export_yup=True, export_apply=False,
                              export_skins=True, export_animations=True, export_animation_mode='ACTIONS',
                              export_nla_strips=False, export_materials='EXPORT')
    print(f"Exported custom rigged gold baby dragon -> {out}")
    return out


def build_23_skeleton_knight():
    arm = _load("Knight.glb", {"Knight_Head", "Knight_Body", "Knight_ArmLeft", "Knight_ArmRight", "Knight_LegLeft", "Knight_LegRight", "Knight_Cape"}, "stout_dwarf")
    tex = ck.recolor_kaykit_atlas(
        ck.KAYKIT_TEXS / "knight_texture.png", ck.CHAR_TEX_DIR / "art23_skel_knight.png",
        {
            (0, 0): ((238, 234, 222), (202, 196, 182)),
            (1, 0): ((88, 92, 102), (52, 56, 64)),
            (3, 0): ((92, 96, 108), (54, 58, 68)),
            (7, 0): ((238, 192, 66), (182, 136, 36)),
            (0, 1): ((98, 46, 152), (58, 24, 98)),
            (6, 0): ((72, 68, 76), (42, 38, 46)),
            (7, 1): ((88, 44, 136), (52, 22, 86)),
            (2, 1): ((238, 192, 66), (182, 136, 36)),
        },
    )
    ck.swap_character_texture(tex, "art23_skelk_mat")
    m_steel = ah.srgb_mat("a23_steel", (152, 158, 172), roughness=0.28, metallic=0.88)
    m_dark = ah.srgb_mat("a23_dark", (68, 72, 84), roughness=0.34, metallic=0.84)
    m_gold = ah.srgb_mat("a23_gold", (242, 196, 66), roughness=0.22, metallic=0.90)
    m_purp = ah.srgb_mat("a23_purp", (142, 46, 212), roughness=0.72)
    m_glow = ah.srgb_mat("a23_glow", (202, 82, 255), roughness=0.10, emission_strength=1.8)
    m_socket = ah.srgb_mat("a23_sock", (22, 18, 28), roughness=0.85)
    m_grip = ah.srgb_mat("a23_grip", (72, 52, 36), roughness=0.80)

    hb = ck.measure_head_rest(bpy.data.objects["Knight_Head"])
    h = [
        ck.add_sphere("SkHelmDome", 0.49, (0, 0.02, hb["zmax"] - 0.14), (1.06, 1.08, 0.72), seg=12, ring=8, mat=m_steel),
        ck.add_torus("SkHelmRim", 0.48, 0.048, (0, 0.02, hb["zmax"] - 0.28), scale=(1.08, 1.12, 0.65), mat=m_dark),
    ]
    for side in (-1, 1):
        h.append(ck.add_sphere(f"SkSocket_{side}", 0.10, (side * 0.18, hb["nose_y"] + 0.01, hb["cz"] - 0.11), (1.0, 0.45, 1.08), mat=m_socket))
        h.append(ck.add_sphere(f"SkGlow_{side}", 0.052, (side * 0.18, hb["nose_y"] - 0.03, hb["cz"] - 0.11), mat=m_glow))
    h.extend(ah.add_chain("SkPlume", [
        (0, 0.02, hb["zmax"] + 0.28, 0.10, m_purp),
        (0, 0.22, hb["zmax"] + 0.44, 0.11, m_purp),
        (0, 0.44, hb["zmax"] + 0.30, 0.08, m_purp),
        (0, 0.50, hb["zmax"] + 0.08, 0.04, m_purp),
    ], seg=7))
    ah.bind_hair_back(h, "SkelK_Head", arm, "head")

    c = [ck.add_sphere(f"SkP_{s}", 0.26, (s * 0.52, 0.0, 1.12), (1.04, 1.08, 0.76), mat=m_dark) for s in (-1, 1)]
    ah.bind_hair_back(c, "SkelK_Pauld", arm, "chest")
    ah.bind_hair_back(ah.build_sword_right(ah.hand_anchor("r", "stout_dwarf"), m_steel, m_gold, m_grip, length=0.78), "SkelK_Sword", arm, "handslot.r")
    ah.bind_hair_back(ah.build_shield_left(ah.hand_anchor("l", "stout_dwarf"), m_gold, m_dark, m_gold), "SkelK_Shield", arm, "handslot.l")
    out = OUT / "char_23_skeleton_knight.glb"
    ck.finalize_and_export_character(arm, out, (0.90, 0.90, 0.88))
    return out


def build_24_sisi_arachne_gothic():
    arm = _load("Mage.glb", {"Mage_Head", "Mage_Body", "Mage_ArmLeft", "Mage_ArmRight"}, "slim_female")
    tex = ck.recolor_kaykit_atlas(
        ck.KAYKIT_TEXS / "mage_texture.png", ck.CHAR_TEX_DIR / "art24_sisi_gothic.png",
        {
            (0, 0): ((238, 222, 246), (204, 184, 214)),
            (1, 0): ((54, 34, 72), (28, 16, 42)),
            (0, 1): ((52, 30, 74), (28, 14, 42)),
            (1, 1): ((124, 62, 168), (76, 34, 108)),
            (2, 1): ((48, 26, 68), (24, 12, 38)),
            (4, 0): ((238, 192, 78), (182, 138, 42)),
            (5, 0): ((238, 192, 78), (182, 138, 42)),
            (3, 0): ((192, 72, 250), (124, 34, 188)),
            (3, 2): ((48, 26, 68), (24, 12, 38)),
        },
    )
    ck.swap_character_texture(tex, "art24_sisi_goth_mat")
    m_hair = ah.srgb_mat("a24_hair", (52, 32, 70), roughness=0.58)
    m_abdo = ah.srgb_mat("a24_abdo", (46, 26, 68), roughness=0.32, metallic=0.20)
    m_leg = ah.srgb_mat("a24_leg", (36, 20, 52), roughness=0.36, metallic=0.18)
    m_lace = ah.srgb_mat("a24_lace", (128, 66, 174), roughness=0.74)
    m_gem = ah.srgb_mat("a24_gem", (212, 88, 255), roughness=0.10, emission_strength=1.4)

    hb = ck.measure_head_rest(bpy.data.objects["Mage_Head"])
    h = ah.add_hair_cap_and_back("SisiG", hb, m_hair, back_len=0.92, back_w=1.28)
    # Tiny cute spider hairpin on side
    h.append(ck.add_sphere("SisiPinBody", 0.068, (0.36, -0.06, hb["zmax"] - 0.14), mat=m_abdo))
    h.append(ck.add_sphere("SisiPinGem", 0.036, (0.39, -0.10, hb["zmax"] - 0.14), mat=m_gem))
    ah.bind_hair_back(h, "SisiG_Head", arm, "head")
    ah.bind_hair_back(ah.build_spider_lower_body(m_abdo, m_leg, m_lace, m_gem, gothic_lace=True), "SisiG_SpiderBody", arm, "hips")
    out = OUT / "char_24_sisi_arachne_gothic.glb"
    ck.finalize_and_export_character(arm, out, (0.94, 0.94, 0.94))
    return out


def main():
    g = [
        build_18_dark_elf_assassin(),
        build_19_orc_warrior(),
        build_20_king_slime(),
        build_21_goblin_adventurer(),
        build_22_baby_dragon(),
        build_23_skeleton_knight(),
        build_24_sisi_arachne_gothic(),
    ]
    specs = [
        (g[0], "#18 Dark Elf", -7.0, "Idle_Rig", ()),
        (g[1], "#19 Orc", -4.7, "Idle_Rig", ()),
        (g[2], "#20 King Slime", -2.5, "Idle_Bounce", ()),
        (g[3], "#21 G.Adventurer", -0.5, "Idle_Rig", ()),
        (g[4], "#22 Baby Dragon", 1.7, "Idle_Dragon", ()),
        (g[5], "#23 Skel Knight", 4.0, "Idle_Rig", ()),
        (g[6], "#24 Sisi Gothic", 6.6, "Idle_Rig", ()),
    ]
    closeups = [
        (ah.TMP_DIR / "21a_chars_18_21.png", [
            (g[0], "#18 Dark Elf Assassin", -3.3, "Idle_Rig", ()),
            (g[1], "#19 Orc Warrior", -1.0, "Idle_Rig", ()),
            (g[2], "#20 King Slime (3 Anims)", 1.3, "Idle_Bounce", ()),
            (g[3], "#21 Goblin Adventurer", 3.3, "Idle_Rig", ()),
        ], "Wave 5 Set 3 Closeup: #18-#21"),
        (ah.TMP_DIR / "21b_chars_22_24.png", [
            (g[4], "#22 Gold Baby Dragon (3 Anims)", -2.6, "Idle_Dragon", ()),
            (g[5], "#23 Skeleton Knight", -0.1, "Idle_Rig", ()),
            (g[6], "#24 Sisi Gothic Arachne", 2.6, "Idle_Rig", ()),
        ], "Wave 5 Set 3 Closeup: #22-#24"),
    ]
    ah.render_art_char_pack(
        specs, BLEND, PREV, closeups,
        "Wave 5 Set 3 — 7 Art-Matched KayKit 3D Characters (Image 3)",
        "5 preserve 76 KayKit anims + 2 custom rigged animated creatures (King Slime & Gold Baby Dragon)",
    )


if __name__ == "__main__":
    main()
