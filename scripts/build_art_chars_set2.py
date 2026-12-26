"""Build Wave 5 Set 2 — 9 Art-Matched KayKit-Style 3D Characters (Image 2):
9.  char_09_goddess_sephia.glb   (女神賽菲亞 — golden hair/braids, laurel+gem, white-gold gown, angel wings)
10. char_10_hero_ryan.glb        (勇者萊恩 — spiky blonde hair, silver armor, blue cape, golden-hilted broadsword)
11. char_11_saintess_alicia.glb  (聖女艾莉西亞 — lavender hair, wing hairclip, blue-white robe, sky-blue halo staff)
12. char_12_demon_king_grum.glb  (老魔王格魯姆 — dusky demon, huge curved horns, spiked pauldrons, skull buckle, purple cape)
13. char_13_nameless.glb         (無名者 — tattered dark hood, white porcelain mask w/ violet diamond eye, chest rune)
14. char_14_noah_berserker.glb   (諾亞狂戰士 — bare chest, blonde hair/beard, fur-trim vest, back greatsword)
15. char_15_goblin_shaman.glb    (哥布林薩滿 — skull-feather headdress, patched tribal tunic, skull staff)
16. char_16_mira_elf_chef.glb    (米菈精靈廚娘 — chestnut twin braids, leaf clip, green apron, spatula)
17. char_17_koyuki_miko.glb      (小雪巫女 — black hime hair, big red ribbon bow, white-red hakama, bamboo broom)
Exports to models/characters_art/, saves blend/art_chars_set2.blend, renders previews/20_art_chars_set2_25d.png + 3 closeups.
"""
import math
from pathlib import Path
import sys

import bpy

BASE_DIR = Path(__file__).resolve().parent.parent
sys.path.insert(0, str(BASE_DIR / "scripts"))
import char_kitbash_utils as ck
import art_char_helpers as ah

OUT = ah.OUT_DIR
BLEND = BASE_DIR / "blend" / "art_chars_set2.blend"
PREV = BASE_DIR / "previews" / "20_art_chars_set2_25d.png"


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


def build_09_goddess_sephia():
    arm = _load("Mage.glb", {"Mage_Head", "Mage_Body", "Mage_ArmLeft", "Mage_ArmRight", "Mage_LegLeft", "Mage_LegRight", "Mage_Cape"}, "slim_female")
    tex = ck.recolor_kaykit_atlas(
        ck.KAYKIT_TEXS / "mage_texture.png", ck.CHAR_TEX_DIR / "art09_goddess_sephia.png",
        {
            (0, 0): ((250, 222, 198), (226, 192, 166)),
            (1, 0): ((248, 206, 98), (210, 158, 56)),
            (0, 1): ((250, 246, 238), (224, 214, 196)),
            (1, 1): ((250, 246, 238), (224, 214, 196)),
            (2, 1): ((248, 242, 226), (216, 204, 180)),
            (4, 0): ((242, 198, 76), (190, 144, 42)),
            (5, 0): ((242, 198, 76), (190, 144, 42)),
            (3, 0): ((64, 164, 246), (34, 108, 198)),
            (3, 2): ((234, 198, 108), (182, 144, 62)),
        },
    )
    ck.swap_character_texture(tex, "art09_sephia_mat")
    m_skin = ah.srgb_mat("a09_skin", (248, 220, 196), roughness=0.70)
    m_hair = ah.srgb_mat("a09_hair", (246, 198, 86), roughness=0.58)
    m_gold = ah.srgb_mat("a09_gold", (248, 202, 74), roughness=0.22, metallic=0.88)
    m_blue = ah.srgb_mat("a09_blue", (64, 178, 255), roughness=0.14, emission_strength=1.1)
    m_wing = ah.srgb_mat("a09_wing", (250, 248, 244), roughness=0.74)

    hb = ck.measure_head_rest(bpy.data.objects["Mage_Head"])
    h = ah.add_hair_cap_and_back("SephH", hb, m_hair, back_len=0.96, back_w=1.24)
    h.extend(ah.add_elf_ears("Seph", hb, m_skin, length=0.34, droop_deg=78))
    h.extend([
        ck.add_torus("SephCrown", 0.43, 0.032, (0, -0.02, hb["zmax"] - 0.25), mat=m_gold),
        ck.add_sphere("SephForeGem", 0.056, (0, hb["ymin"] - 0.03, hb["zmax"] - 0.25), (0.82, 0.50, 1.2), mat=m_blue),
    ])
    for side in (-1, 1):
        h.extend(ah.add_chain(f"SephBraid_{side}", [
            (side * 0.36, -0.06, hb["cz"] - 0.04, 0.08, m_hair),
            (side * 0.38, -0.10, hb["cz"] - 0.30, 0.072, m_hair),
            (side * 0.34, -0.12, hb["cz"] - 0.52, 0.048, m_hair),
        ], seg=7))
        h.append(ck.add_cone(f"SephLaurel_{side}", 0.07, 0.015, 0.22, 5, (side * 0.40, -0.02, hb["zmax"] - 0.14),
                             rot=(math.radians(18), math.radians(side * 42), 0), scale=(0.45, 1.0, 1.0), mat=m_gold))
    ah.bind_hair_back(h, "Sephia_Head", arm, "head")

    # White feathered angel wings on back + gold collar & blue gem
    c = [
        ck.add_torus("SephCollar", 0.30, 0.038, (0, 0.0, 1.16), mat=m_gold),
        ck.add_sphere("SephBrooch", 0.064, (0, -0.32, 1.04), (0.85, 0.50, 1.15), mat=m_blue),
    ]
    for side in (-1, 1):
        for i, (dz, dy, ang, ln) in enumerate(((0.18, 0.32, 34, 0.62), (0.04, 0.34, 52, 0.56), (-0.12, 0.34, 72, 0.46))):
            c.append(ck.add_box(f"AWing_{side}_{i}", (ln, 0.055, 0.18), (side * (0.26 + ln * 0.38), dy, 1.02 + dz),
                                rot=(math.radians(12), math.radians(-side * (90 - ang)), math.radians(-side * 16)), mat=m_wing, bevel=0.02))
    ah.bind_hair_back(c, "Sephia_Wings", arm, "chest")
    out = OUT / "char_09_goddess_sephia.glb"
    ck.finalize_and_export_character(arm, out, (0.95, 0.95, 1.02))
    return out


def build_10_hero_ryan():
    arm = _load("Knight.glb", {"Knight_Head", "Knight_Body", "Knight_ArmLeft", "Knight_ArmRight", "Knight_LegLeft", "Knight_LegRight", "Knight_Cape"}, "broad_male")
    tex = ck.recolor_kaykit_atlas(
        ck.KAYKIT_TEXS / "knight_texture.png", ck.CHAR_TEX_DIR / "art10_hero_ryan.png",
        {
            (0, 0): ((244, 200, 166), (214, 166, 132)),
            (1, 0): ((242, 194, 72), (196, 146, 40)),
            (3, 0): ((222, 230, 240), (174, 184, 198)),
            (7, 0): ((242, 198, 72), (186, 142, 38)),
            (0, 1): ((42, 92, 188), (24, 56, 128)),
            (6, 0): ((116, 74, 42), (76, 46, 24)),
            (7, 1): ((42, 92, 188), (24, 56, 128)),
            (2, 1): ((242, 198, 72), (186, 142, 38)),
        },
    )
    ck.swap_character_texture(tex, "art10_ryan_mat")
    m_hair = ah.srgb_mat("a10_hair", (242, 190, 62), roughness=0.60)
    m_silver = ah.srgb_mat("a10_silver", (222, 230, 242), roughness=0.22, metallic=0.90)
    m_gold = ah.srgb_mat("a10_gold", (242, 196, 66), roughness=0.24, metallic=0.88)
    m_blue = ah.srgb_mat("a10_blue", (42, 96, 198), roughness=0.76)
    m_grip = ah.srgb_mat("a10_grip", (72, 46, 30), roughness=0.80)
    m_gem = ah.srgb_mat("a10_gem", (68, 178, 255), roughness=0.14, emission_strength=0.95)

    hb = ck.measure_head_rest(bpy.data.objects["Knight_Head"])
    h = ah.add_hair_cap_and_back("RyanH", hb, m_hair, back_len=0.46, back_w=1.14, side_locks=False)
    for i, (sx, sz, tilt, pitch) in enumerate((
        (0.0, 0.16, 0.0, -34), (-0.22, 0.10, -0.45, -24), (0.22, 0.10, 0.45, -24),
        (-0.34, -0.02, -0.78, -10), (0.34, -0.02, 0.78, -10), (0.0, 0.08, 0.1, 22),
    )):
        h.append(ck.add_cone(f"RyanSp_{i}", 0.13, 0.02, 0.30, 6, (sx, -0.08 if pitch < 0 else 0.24, hb["zmax"] + sz),
                             rot=(math.radians(pitch), tilt, 0), mat=m_hair))
    ah.bind_hair_back(h, "Ryan_Hair", arm, "head")

    c = [
        ck.add_box("RyanTabard", (0.34, 0.06, 0.48), (0, -0.44, 0.62), mat=m_blue, bevel=0.015),
        ck.add_box("RyanTabTrim", (0.38, 0.04, 0.08), (0, -0.46, 0.42), mat=m_gold),
        ck.add_sphere("RyanChestGem", 0.068, (0, -0.45, 0.98), (0.95, 0.5, 1.15), mat=m_gem),
    ]
    for side in (-1, 1):
        c.append(ck.add_sphere(f"RyanP_{side}", 0.28, (side * 0.54, 0.0, 1.12), (1.06, 1.10, 0.78),
                               rot=(0, math.radians(side * 22), 0), seg=10, ring=7, mat=m_silver))
        c.append(ck.add_torus(f"RyanPG_{side}", 0.24, 0.028, (side * 0.56, 0.0, 1.03), rot=(0, math.radians(side * 22), 0), mat=m_gold))
    ah.bind_hair_back(c, "Ryan_Armor", arm, "chest")
    ah.bind_hair_back(ah.build_sword_right(ah.hand_anchor("r", "broad_male"), m_silver, m_gold, m_grip, m_gem=m_gem, length=0.96), "Ryan_Sword", arm, "handslot.r")
    out = OUT / "char_10_hero_ryan.glb"
    ck.finalize_and_export_character(arm, out, (1.06, 1.06, 1.08))
    return out


def build_11_saintess_alicia():
    arm = _load("Mage.glb", {"Mage_Head", "Mage_Body", "Mage_ArmLeft", "Mage_ArmRight", "Mage_LegLeft", "Mage_LegRight", "Mage_Cape"}, "slim_female")
    tex = ck.recolor_kaykit_atlas(
        ck.KAYKIT_TEXS / "mage_texture.png", ck.CHAR_TEX_DIR / "art11_saintess_alicia.png",
        {
            (0, 0): ((250, 224, 206), (226, 194, 174)),
            (1, 0): ((206, 186, 238), (166, 144, 204)),
            (0, 1): ((246, 246, 250), (218, 222, 234)),
            (1, 1): ((48, 108, 202), (28, 68, 146)),
            (2, 1): ((244, 246, 250), (214, 220, 232)),
            (4, 0): ((238, 196, 82), (186, 144, 46)),
            (5, 0): ((238, 196, 82), (186, 144, 46)),
            (3, 0): ((78, 188, 252), (42, 126, 212)),
            (3, 2): ((228, 232, 242), (184, 190, 206)),
        },
    )
    ck.swap_character_texture(tex, "art11_alicia_mat")
    m_hair = ah.srgb_mat("a11_hair", (202, 182, 238), roughness=0.58)
    m_white = ah.srgb_mat("a11_white", (248, 248, 252), roughness=0.72)
    m_gold = ah.srgb_mat("a11_gold", (242, 198, 72), roughness=0.22, metallic=0.88)
    m_blue = ah.srgb_mat("a11_blue", (48, 112, 208), roughness=0.74)
    m_cry = ah.srgb_mat("a11_sky", (78, 208, 255), roughness=0.10, emission_strength=1.4)

    hb = ck.measure_head_rest(bpy.data.objects["Mage_Head"])
    h = ah.add_hair_cap_and_back("AliH", hb, m_hair, back_len=0.92, back_w=1.22)
    for i in range(3):
        h.append(ck.add_cone(f"AliClip_{i}", 0.068, 0.014, 0.20, 5, (-0.34, -0.06, hb["zmax"] - 0.14 + i * 0.06),
                             rot=(math.radians(-12), math.radians(-42 - i * 16), 0), scale=(0.45, 1.0, 1.0), mat=m_white if i != 1 else m_gold))
    ah.bind_hair_back(h, "Alicia_Hair", arm, "head")

    c = [
        ck.add_box("AliStole", (0.18, 0.05, 0.60), (0, -0.32, 0.80), mat=m_blue, bevel=0.012),
        ck.add_box("AliStoleG", (0.06, 0.06, 0.56), (0, -0.33, 0.80), mat=m_gold),
        ck.add_sphere("AliBrooch", 0.062, (0, -0.36, 1.04), (0.85, 0.5, 1.2), mat=m_cry),
    ]
    ah.bind_hair_back(c, "Alicia_Stole", arm, "chest")

    def halo_head(pos):
        tx, ty, tz = pos
        return [
            ck.add_torus("AliRing", 0.20, 0.032, (tx + 0.18, ty, tz), rot=(0, math.radians(90), 0), mat=m_gold),
            ck.add_cone("AliCrT", 0.095, 0.01, 0.16, 4, (tx + 0.24, ty, tz), rot=(0, math.radians(90), 0), mat=m_cry),
            ck.add_cone("AliCrB", 0.095, 0.01, 0.16, 4, (tx + 0.12, ty, tz), rot=(0, math.radians(-90), 0), mat=m_cry),
            ck.add_cone("AliW1", 0.06, 0.012, 0.22, 4, (tx + 0.20, ty, tz - 0.22), rot=(math.radians(90), 0, 0), mat=m_white),
            ck.add_cone("AliW2", 0.06, 0.012, 0.22, 4, (tx + 0.20, ty, tz + 0.22), rot=(math.radians(-90), 0, 0), mat=m_white),
        ]
    ah.bind_hair_back(ah.build_staff_right(ah.hand_anchor("r", "slim_female"), m_white, halo_head, top_len=0.96, bot_len=0.48), "Alicia_Staff", arm, "handslot.r")
    out = OUT / "char_11_saintess_alicia.glb"
    ck.finalize_and_export_character(arm, out, (0.93, 0.93, 0.98))
    return out


def build_12_demon_king_grum():
    arm = _load("Knight.glb", {"Knight_Head", "Knight_Body", "Knight_ArmLeft", "Knight_ArmRight", "Knight_LegLeft", "Knight_LegRight", "Knight_Cape"}, "broad_male")
    tex = ck.recolor_kaykit_atlas(
        ck.KAYKIT_TEXS / "knight_texture.png", ck.CHAR_TEX_DIR / "art12_demon_king.png",
        {
            (0, 0): ((126, 114, 134), (92, 82, 102)),
            (1, 0): ((68, 64, 72), (38, 34, 42)),
            (3, 0): ((62, 58, 70), (36, 32, 42)),
            (7, 0): ((228, 178, 62), (168, 122, 34)),
            (0, 1): ((92, 34, 112), (52, 16, 68)),
            (6, 0): ((72, 56, 52), (42, 32, 30)),
            (7, 1): ((48, 42, 56), (26, 22, 32)),
            (2, 1): ((118, 42, 138), (74, 22, 92)),
        },
    )
    ck.swap_character_texture(tex, "art12_grum_mat")
    m_hair = ah.srgb_mat("a12_hair", (84, 78, 90), roughness=0.76)
    m_horn = ah.srgb_mat("a12_horn", (58, 52, 62), roughness=0.46)
    m_arm = ah.srgb_mat("a12_armor", (58, 54, 68), roughness=0.30, metallic=0.86)
    m_gold = ah.srgb_mat("a12_gold", (236, 184, 58), roughness=0.24, metallic=0.88)
    m_purp = ah.srgb_mat("a12_purp", (98, 36, 118), roughness=0.78)

    hb = ck.measure_head_rest(bpy.data.objects["Knight_Head"])
    h = ah.add_hair_cap_and_back("GrumH", hb, m_hair, back_len=0.48, back_w=1.18, side_locks=False)
    h.extend(ah.add_full_beard("GrumBeard", hb, m_hair, length=0.34, width=1.14))
    for side in (-1, 1):
        h.extend(ah.add_chain(f"GrumHorn_{side}", [
            (side * 0.24, 0.0, hb["zmax"] - 0.04, 0.12, m_horn),
            (side * 0.46, 0.04, hb["zmax"] + 0.18, 0.10, m_horn),
            (side * 0.56, 0.02, hb["zmax"] + 0.44, 0.072, m_horn),
            (side * 0.46, -0.06, hb["zmax"] + 0.68, 0.032, m_horn),
        ], seg=8))
    ah.bind_hair_back(h, "Grum_HeadHorns", arm, "head")

    c = [
        ck.add_box("GrumLoin", (0.36, 0.06, 0.46), (0, -0.44, 0.52), mat=m_purp, bevel=0.02),
        ck.add_sphere("GrumSkullBuckle", 0.12, (0, -0.48, 0.68), (1.1, 0.55, 1.0), mat=m_gold),
    ]
    for side in (-1, 1):
        c.append(ck.add_sphere(f"GrumP_{side}", 0.34, (side * 0.58, 0.0, 1.14), (1.10, 1.14, 0.84),
                               rot=(0, math.radians(side * 20), 0), seg=10, ring=7, mat=m_arm))
        for si, (sx, sz, tilt) in enumerate(((0.16, 0.24, 24), (0.32, 0.12, 54), (0.12, 0.18, -10))):
            c.append(ck.add_cone(f"GrumSp_{side}_{si}", 0.068, 0.012, 0.24, 6, (side * (0.58 + sx), 0.0, 1.18 + sz),
                                 rot=(0, math.radians(side * tilt), 0), mat=m_arm))
    ah.bind_hair_back(c, "Grum_Armor", arm, "chest")
    out = OUT / "char_12_demon_king_grum.glb"
    ck.finalize_and_export_character(arm, out, (1.26, 1.26, 1.24))
    return out


def build_13_nameless():
    arm = _load("Rogue_Hooded.glb", {"Rogue_Head_Hooded", "Rogue_Body", "Rogue_ArmLeft", "Rogue_ArmRight", "Rogue_LegLeft", "Rogue_LegRight", "Rogue_Cape"}, "tall_elf")
    tex = ck.recolor_kaykit_atlas(
        ck.KAYKIT_TEXS / "rogue_texture.png", ck.CHAR_TEX_DIR / "art13_nameless.png",
        {
            (0, 0): ((12, 12, 18), (6, 6, 10)),
            (1, 0): ((34, 30, 52), (18, 16, 30)),
            (0, 1): ((32, 28, 48), (16, 14, 28)),
            (1, 1): ((38, 32, 58), (18, 14, 32)),
            (5, 2): ((38, 34, 52), (20, 18, 30)),
            (6, 0): ((72, 42, 108), (40, 22, 64)),
            (3, 2): ((36, 32, 46), (18, 16, 26)),
        },
    )
    ck.swap_character_texture(tex, "art13_nameless_mat")
    m_cloak = ah.srgb_mat("a13_cloak", (32, 28, 48), roughness=0.88)
    m_void = ah.srgb_mat("a13_void", (10, 8, 14), roughness=0.95)
    m_mask = ah.srgb_mat("a13_mask", (240, 236, 246), roughness=0.32)
    m_glow = ah.srgb_mat("a13_glow", (192, 74, 255), roughness=0.10, emission_strength=1.9)

    head = bpy.data.objects["Rogue_Head_Hooded"]
    hb = ck.measure_head_rest(head)
    h = [
        ck.add_sphere("NmVoid", 0.34, (0, hb["ymin"] + 0.14, hb["cz"] - 0.02), (0.95, 0.42, 0.98), mat=m_void),
        # Smooth white porcelain mask proud of void + glowing violet diamond eye
        ck.add_sphere("NmMask", 0.25, (0, hb["ymin"] + 0.04, hb["cz"] - 0.02), (0.82, 0.32, 1.12), seg=12, ring=9, mat=m_mask),
        ck.add_cone("NmEyeT", 0.068, 0.01, 0.11, 4, (0, hb["ymin"] - 0.06, hb["cz"] + 0.04), rot=(0, 0, math.radians(45)), scale=(0.8, 0.4, 1.0), mat=m_glow),
        ck.add_cone("NmEyeB", 0.068, 0.01, 0.11, 4, (0, hb["ymin"] - 0.06, hb["cz"] - 0.04), rot=(math.radians(180), 0, math.radians(45)), scale=(0.8, 0.4, 1.0), mat=m_glow),
    ]
    ah.bind_hair_back(h, "Nameless_Mask", arm, "head")

    c = [
        ck.add_torus("NmCollar", 0.34, 0.11, (0, 0.01, 1.18), scale=(1.12, 1.08, 0.90), mat=m_cloak),
        ck.add_cone("NmRuneT", 0.11, 0.012, 0.16, 4, (0, -0.37, 0.96), rot=(0, 0, math.radians(45)), scale=(1.0, 0.42, 1.0), mat=m_glow),
        ck.add_cone("NmRuneB", 0.11, 0.012, 0.16, 4, (0, -0.37, 0.80), rot=(math.radians(180), 0, math.radians(45)), scale=(1.0, 0.42, 1.0), mat=m_glow),
    ]
    for i in range(8):
        ang = i * (math.pi * 2 / 8)
        c.append(ck.add_cone(f"NmTatter_{i}", 0.16, 0.02, 0.46, 4,
                             (math.cos(ang) * 0.38, math.sin(ang) * 0.30, 0.42),
                             rot=(math.radians(180), 0, ang), mat=m_cloak))
    for side in (-1, 1):
        c.append(ck.add_sphere(f"NmSpark_{side}", 0.045, (side * 0.34, -0.18, 0.46), mat=m_glow))
    ah.bind_hair_back(c, "Nameless_Cloak", arm, "chest")
    out = OUT / "char_13_nameless.glb"
    ck.finalize_and_export_character(arm, out, (0.96, 0.96, 1.02))
    return out


def build_14_noah_berserker():
    arm = _load("Barbarian.glb", {"Barbarian_Head", "Barbarian_Body", "Barbarian_ArmLeft", "Barbarian_ArmRight", "Barbarian_LegLeft", "Barbarian_LegRight"}, "broad_male")
    tex = ck.recolor_kaykit_atlas(
        ck.KAYKIT_TEXS / "barbarian_texture.png", ck.CHAR_TEX_DIR / "art14_noah_berserker.png",
        {
            (0, 0): ((238, 190, 152), (206, 154, 118)),
            (1, 0): ((242, 198, 86), (192, 144, 46)),
            (2, 0): ((36, 26, 20), (20, 14, 12)),
            (3, 0): ((192, 166, 108), (134, 110, 62)),
            (6, 0): ((116, 74, 42), (76, 46, 24)),
            (7, 0): ((82, 52, 32), (52, 32, 18)),
            (0, 1): ((232, 182, 144), (196, 146, 110)),
            (1, 1): ((238, 188, 150), (204, 152, 116)),
            (2, 1): ((112, 72, 42), (74, 46, 26)),
            (7, 2): ((238, 188, 150), (204, 152, 116)),
            (3, 2): ((48, 82, 58), (28, 52, 36)),
        },
    )
    ck.swap_character_texture(tex, "art14_noah_mat")
    m_hair = ah.srgb_mat("a14_hair", (242, 196, 78), roughness=0.64)
    m_fur = ah.srgb_mat("a14_fur", (226, 212, 186), roughness=0.88)
    m_leath = ah.srgb_mat("a14_leath", (112, 70, 38), roughness=0.82)
    m_steel = ah.srgb_mat("a14_steel", (174, 182, 196), roughness=0.28, metallic=0.88)
    m_gold = ah.srgb_mat("a14_gold", (228, 182, 66), roughness=0.28, metallic=0.86)

    hb = ck.measure_head_rest(bpy.data.objects["Barbarian_Head"])
    h = ah.add_hair_cap_and_back("NoahH", hb, m_hair, back_len=0.52, back_w=1.18, side_locks=False)
    for i, (sx, sz, tilt) in enumerate(((-0.24, 0.14, -0.45), (0.0, 0.18, 0.0), (0.24, 0.14, 0.45))):
        h.append(ck.add_cone(f"NoahSp_{i}", 0.14, 0.02, 0.30, 6, (sx, 0.0, hb["zmax"] + sz), rot=(math.radians(18), tilt, 0), mat=m_hair))
    h.extend(ah.add_full_beard("NoahBeard", hb, m_hair, length=0.38, width=1.18))
    ah.bind_hair_back(h, "Noah_Head", arm, "head")

    c = [
        ck.add_torus("NoahFurCollar", 0.46, 0.12, (0, 0.04, 1.16), scale=(1.12, 1.0, 0.85), mat=m_fur),
        ck.add_box("NoahVestL", (0.22, 0.62, 0.62), (-0.36, 0.04, 0.88), mat=m_leath, bevel=0.04),
        ck.add_box("NoahVestR", (0.22, 0.62, 0.62), (0.36, 0.04, 0.88), mat=m_leath, bevel=0.04),
        ck.add_box("NoahFurL", (0.08, 0.14, 0.62), (-0.24, -0.26, 0.88), mat=m_fur, bevel=0.02),
        ck.add_box("NoahFurR", (0.08, 0.14, 0.62), (0.24, -0.26, 0.88), mat=m_fur, bevel=0.02),
        # Greatsword strapped diagonally across back
        ck.add_box("GSBlade", (0.14, 0.05, 1.24), (0.06, 0.40, 0.94), rot=(0, math.radians(-34), 0), mat=m_steel, bevel=0.015),
        ck.add_box("GSGuard", (0.38, 0.08, 0.08), (-0.32, 0.40, 1.48), rot=(0, math.radians(-34), 0), mat=m_gold, bevel=0.015),
        ck.add_cone("GSGrip", 0.036, 0.036, 0.30, 8, (-0.42, 0.40, 1.62), rot=(0, math.radians(-34), 0), mat=m_leath),
    ]
    ah.bind_hair_back(c, "Noah_VestSword", arm, "chest")
    out = OUT / "char_14_noah_berserker.glb"
    ck.finalize_and_export_character(arm, out, (1.20, 1.20, 1.16))
    return out


def build_15_goblin_shaman():
    arm = _load("Rogue.glb", {"Rogue_Head", "Rogue_Body", "Rogue_ArmLeft", "Rogue_ArmRight", "Rogue_LegLeft", "Rogue_LegRight"}, "goblin")
    tex = ck.recolor_kaykit_atlas(
        ck.KAYKIT_TEXS / "rogue_texture.png", ck.CHAR_TEX_DIR / "art15_goblin_shaman.png",
        {
            (0, 0): ((132, 180, 64), (92, 136, 38)),
            (1, 0): ((156, 152, 146), (110, 106, 100)),
            (0, 1): ((48, 122, 114), (28, 78, 72)),
            (1, 1): ((178, 96, 52), (124, 58, 28)),
            (5, 2): ((132, 180, 64), (92, 136, 38)),
            (6, 0): ((124, 78, 42), (82, 48, 24)),
            (3, 2): ((86, 58, 36), (54, 34, 20)),
        },
    )
    ck.swap_character_texture(tex, "art15_gsham_mat")
    m_skin = ah.srgb_mat("a15_skin", (128, 176, 62), roughness=0.78)
    m_grey = ah.srgb_mat("a15_grey", (152, 148, 142), roughness=0.84)
    m_bone = ah.srgb_mat("a15_bone", (236, 228, 208), roughness=0.58)
    m_terra = ah.srgb_mat("a15_terra", (192, 92, 48), roughness=0.80)
    m_teal = ah.srgb_mat("a15_teal", (46, 128, 118), roughness=0.80)
    m_wood = ah.srgb_mat("a15_wood", (116, 74, 40), roughness=0.78)

    hb = ck.measure_head_rest(bpy.data.objects["Rogue_Head"])
    h = ah.add_goblin_ears("GSham", hb, m_skin, length=0.50)
    h.extend(ah.add_hair_cap_and_back("GShamH", hb, m_grey, back_len=0.42, back_w=1.12, side_locks=False))
    h.extend([
        ck.add_sphere("GShamSkull", 0.11, (0, 0.0, hb["zmax"] + 0.10), mat=m_bone),
        ck.add_cone("GShamFea1", 0.08, 0.014, 0.44, 5, (0.20, 0.06, hb["zmax"] + 0.24), rot=(0, math.radians(26), 0), scale=(0.42, 1.0, 1.0), mat=m_terra),
        ck.add_cone("GShamFea2", 0.075, 0.014, 0.48, 5, (0.0, 0.10, hb["zmax"] + 0.28), rot=(math.radians(14), 0, 0), scale=(0.42, 1.0, 1.0), mat=m_bone),
        ck.add_cone("GShamFea3", 0.075, 0.014, 0.42, 5, (-0.20, 0.06, hb["zmax"] + 0.22), rot=(0, math.radians(-26), 0), scale=(0.42, 1.0, 1.0), mat=m_teal),
    ])
    ah.bind_hair_back(h, "GSham_Head", arm, "head")

    c = [ck.add_sphere(f"GSBead_{i}", 0.05, (math.sin(math.radians(-60 + i * 20)) * 0.28, -0.32, 1.02 - math.cos(math.radians(-60 + i * 20)) * 0.18), mat=m_terra if i % 2 == 0 else m_bone) for i in range(7)]
    ah.bind_hair_back(c, "GSham_Beads", arm, "chest")

    def skull_top(pos):
        tx, ty, tz = pos
        return [
            ck.add_sphere("GShStSkull", 0.13, (tx + 0.12, ty, tz), mat=m_bone),
            ck.add_cone("GShStFea", 0.06, 0.01, 0.26, 4, (tx + 0.16, ty + 0.08, tz + 0.12), rot=(math.radians(60), 0, 0), mat=m_terra),
        ]
    ah.bind_hair_back(ah.build_staff_right(ah.hand_anchor("r", "goblin"), m_wood, skull_top, top_len=0.92, bot_len=0.48), "GSham_Staff", arm, "handslot.r")
    out = OUT / "char_15_goblin_shaman.glb"
    ck.finalize_and_export_character(arm, out, (0.74, 0.74, 0.72))
    return out


def build_16_mira_elf_chef():
    arm = _load("Rogue.glb", {"Rogue_Head", "Rogue_Body", "Rogue_ArmLeft", "Rogue_ArmRight", "Rogue_LegLeft", "Rogue_LegRight"}, "slim_female")
    tex = ck.recolor_kaykit_atlas(
        ck.KAYKIT_TEXS / "rogue_texture.png", ck.CHAR_TEX_DIR / "art16_mira_chef.png",
        {
            (0, 0): ((246, 212, 184), (218, 178, 148)),
            (1, 0): ((166, 94, 46), (118, 62, 28)),
            (0, 1): ((84, 128, 64), (54, 88, 38)),
            (1, 1): ((246, 240, 226), (216, 206, 188)),
            (5, 2): ((246, 212, 184), (218, 178, 148)),
            (6, 0): ((124, 80, 44), (82, 50, 26)),
            (3, 2): ((94, 62, 38), (60, 38, 22)),
        },
    )
    ck.swap_character_texture(tex, "art16_mira_mat")
    m_skin = ah.srgb_mat("a16_skin", (244, 210, 182), roughness=0.72)
    m_hair = ah.srgb_mat("a16_hair", (166, 92, 42), roughness=0.68)
    m_green = ah.srgb_mat("a16_green", (78, 126, 58), roughness=0.82)
    m_red = ah.srgb_mat("a16_red", (198, 62, 54), roughness=0.80)
    m_wood = ah.srgb_mat("a16_wood", (134, 86, 46), roughness=0.74)
    m_metal = ah.srgb_mat("a16_metal", (202, 208, 216), roughness=0.28, metallic=0.88)

    hb = ck.measure_head_rest(bpy.data.objects["Rogue_Head"])
    h = ah.add_hair_cap_and_back("MiraH", hb, m_hair, back_len=0.46, back_w=1.10, side_locks=False)
    h.extend(ah.add_elf_ears("Mira", hb, m_skin, length=0.38, droop_deg=78))
    h.append(ck.add_cone("MiraLeaf", 0.068, 0.012, 0.20, 5, (0.34, -0.06, hb["zmax"] - 0.10), rot=(0, math.radians(52), 0), scale=(0.45, 1.0, 1.0), mat=m_green))
    for side in (-1, 1):
        h.extend(ah.add_chain(f"MiraBraid_{side}", [
            (side * 0.38, -0.02, hb["cz"] - 0.02, 0.11, m_hair),
            (side * 0.40, -0.06, hb["cz"] - 0.28, 0.095, m_hair),
            (side * 0.36, -0.08, hb["cz"] - 0.52, 0.062, m_hair),
        ], seg=8))
    ah.bind_hair_back(h, "Mira_Head", arm, "head")

    c = [
        ck.add_box("MiraApron", (0.48, 0.08, 0.58), (0, -0.32, 0.66), mat=m_green, bevel=0.02),
        ck.add_box("MiraCloth", (0.18, 0.05, 0.22), (0.12, -0.37, 0.54), rot=(0, 0.14, 0), mat=m_red, bevel=0.01),
    ]
    ah.bind_hair_back(c, "Mira_Apron", arm, "chest")
    ah.bind_hair_back(ah.build_spatula_right(ah.hand_anchor("r", "slim_female"), m_wood, m_metal), "Mira_Spatula", arm, "handslot.r")
    out = OUT / "char_16_mira_elf_chef.glb"
    ck.finalize_and_export_character(arm, out, (0.93, 0.93, 0.95))
    return out


def build_17_koyuki_miko():
    arm = _load("Mage.glb", {"Mage_Head", "Mage_Body", "Mage_ArmLeft", "Mage_ArmRight", "Mage_LegLeft", "Mage_LegRight"}, "slim_female")
    tex = ck.recolor_kaykit_atlas(
        ck.KAYKIT_TEXS / "mage_texture.png", ck.CHAR_TEX_DIR / "art17_koyuki_miko.png",
        {
            (0, 0): ((250, 224, 206), (226, 194, 174)),
            (1, 0): ((34, 30, 38), (18, 16, 22)),
            (0, 1): ((206, 42, 38), (150, 24, 22)),
            (1, 1): ((248, 246, 242), (218, 214, 206)),
            (2, 1): ((206, 42, 38), (150, 24, 22)),
            (4, 0): ((248, 246, 242), (218, 214, 206)),
            (5, 0): ((242, 198, 72), (188, 144, 42)),
            (3, 0): ((206, 42, 38), (150, 24, 22)),
            (3, 2): ((248, 246, 242), (216, 210, 202)),
        },
    )
    ck.swap_character_texture(tex, "art17_koyuki_mat")
    m_hair = ah.srgb_mat("a17_hair", (30, 26, 36), roughness=0.58)
    m_red = ah.srgb_mat("a17_red", (206, 38, 34), roughness=0.72)
    m_gold = ah.srgb_mat("a17_gold", (242, 198, 72), roughness=0.26, metallic=0.84)
    m_white = ah.srgb_mat("a17_white", (250, 248, 244), roughness=0.78)
    m_wood = ah.srgb_mat("a17_wood", (142, 96, 52), roughness=0.76)
    m_straw = ah.srgb_mat("a17_straw", (218, 184, 96), roughness=0.86)

    hb = ck.measure_head_rest(bpy.data.objects["Mage_Head"])
    h = ah.add_hair_cap_and_back("KoyH", hb, m_hair, back_len=0.84, back_w=1.22)
    h.extend([
        # Iconic big red-and-gold hair ribbon bow + blossom clip
        ck.add_sphere("KoyBowCenter", 0.085, (0, 0.22, hb["zmax"] + 0.06), mat=m_gold),
        ck.add_cone("KoyBowL", 0.16, 0.05, 0.30, 6, (-0.22, 0.24, hb["zmax"] + 0.08), rot=(0, math.radians(82), 0.12), scale=(0.65, 0.45, 1.0), mat=m_red),
        ck.add_cone("KoyBowR", 0.16, 0.05, 0.30, 6, (0.22, 0.24, hb["zmax"] + 0.08), rot=(0, math.radians(-82), -0.12), scale=(0.65, 0.45, 1.0), mat=m_red),
        ck.add_sphere("KoyBlossom", 0.082, (0.34, -0.02, hb["zmax"] - 0.10), mat=m_white),
        ck.add_sphere("KoyBlosCore", 0.036, (0.38, -0.06, hb["zmax"] - 0.10), mat=m_gold),
    ])
    ah.bind_hair_back(h, "Koyuki_HairBow", arm, "head")

    c = [
        ck.add_box("KoyTop", (0.58, 0.38, 0.34), (0, -0.02, 0.98), mat=m_white, bevel=0.04),
        ck.add_box("KoyHakamaF", (0.54, 0.10, 0.42), (0, -0.28, 0.56), mat=m_red, bevel=0.02),
        ck.add_box("KoyCord", (0.14, 0.06, 0.14), (0, -0.34, 0.90), mat=m_red, bevel=0.015),
    ]
    ah.bind_hair_back(c, "Koyuki_Hakama", arm, "chest")
    ah.bind_hair_back(ah.build_broom_right(ah.hand_anchor("r", "slim_female"), m_wood, m_straw, m_red), "Koyuki_Broom", arm, "handslot.r")
    out = OUT / "char_17_koyuki_miko.glb"
    ck.finalize_and_export_character(arm, out, (0.90, 0.90, 0.92))
    return out


def main():
    g = [
        build_09_goddess_sephia(),
        build_10_hero_ryan(),
        build_11_saintess_alicia(),
        build_12_demon_king_grum(),
        build_13_nameless(),
        build_14_noah_berserker(),
        build_15_goblin_shaman(),
        build_16_mira_elf_chef(),
        build_17_koyuki_miko(),
    ]
    specs = [
        (g[0], "#9 Sephia", -8.0, "Idle_Rig", ()),
        (g[1], "#10 Ryan", -6.0, "Idle_Rig", ()),
        (g[2], "#11 Alicia", -4.0, "Idle_Rig", ()),
        (g[3], "#12 Grum", -1.9, "Idle_Rig", ()),
        (g[4], "#13 Nameless", 0.2, "Idle_Rig", ()),
        (g[5], "#14 Noah", 2.3, "Idle_Rig", ()),
        (g[6], "#15 G.Shaman", 4.3, "Idle_Rig", ()),
        (g[7], "#16 Mira", 6.1, "Idle_Rig", ()),
        (g[8], "#17 Koyuki", 7.9, "Idle_Rig", ()),
    ]
    closeups = [
        (ah.TMP_DIR / "20a_chars_09_11.png", [
            (g[0], "#9 Goddess Sephia", -2.3, "Idle_Rig", ()),
            (g[1], "#10 Hero Ryan", 0.0, "Idle_Rig", ()),
            (g[2], "#11 Saintess Alicia", 2.3, "Idle_Rig", ()),
        ], "Wave 5 Set 2 Closeup: #9-#11"),
        (ah.TMP_DIR / "20b_chars_12_14.png", [
            (g[3], "#12 Demon King Grum", -2.5, "Idle_Rig", ()),
            (g[4], "#13 Nameless", 0.0, "Idle_Rig", ()),
            (g[5], "#14 Noah Berserker", 2.5, "Idle_Rig", ()),
        ], "Wave 5 Set 2 Closeup: #12-#14"),
        (ah.TMP_DIR / "20c_chars_15_17.png", [
            (g[6], "#15 Goblin Shaman", -2.2, "Idle_Rig", ()),
            (g[7], "#16 Mira Elf Chef", 0.0, "Idle_Rig", ()),
            (g[8], "#17 Koyuki Miko", 2.2, "Idle_Rig", ()),
        ], "Wave 5 Set 2 Closeup: #15-#17"),
    ]
    ah.render_art_char_pack(
        specs, BLEND, PREV, closeups,
        "Wave 5 Set 2 — 9 Art-Matched KayKit 3D Characters (Image 2)",
        "All preserve full 76 KayKit animations | Linear-RGB AgX materials | Verified REST->IDLE handslot props",
    )


if __name__ == "__main__":
    main()
