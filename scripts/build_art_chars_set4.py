"""Build Wave 5 Set 4 — 4 New Art-Matched KayKit-Style 3D Characters (Image 4, Dwarf #1 merged w/ Set 1 #2):
25. char_25_blonde_coat_hero.glb    (金髮長衣勇者 — muscular bare chest, blonde hair/beard, red scarf, white-gold open coat)
26. char_26_bearded_adventurer.glb  (黑鬍冒險家 — muscular smiling black-haired bearded adventurer, green vest, back sword)
27. char_27_elf_female_archer.glb   (精靈女弓手 — silver-mint flowing hair, leaf clip, emerald gold cloak, quiver, longbow)
28. char_28_baru_and_dragon.glb     (巴魯與幼龍 — striped tiger beastman, emerald cape, blade + mini gold dragon on head!)
Exports to models/characters_art/, saves blend/art_chars_set4.blend, renders previews/22_art_chars_set4_25d.png + 1 closeup.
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
BLEND = BASE_DIR / "blend" / "art_chars_set4.blend"
PREV = BASE_DIR / "previews" / "22_art_chars_set4_25d.png"


def _load(glb_name, keep, preset):
    bpy.ops.wm.read_factory_settings(use_empty=True)
    bpy.ops.import_scene.gltf(filepath=str(ck.KAYKIT_CHARS / glb_name))
    arm = bpy.data.objects["Rig"]
    arm.data.pose_position = 'REST'
    bpy.context.view_layer.update()
    ck.remove_kaykit_extras(keep)
    prefix = glb_name.replace("_Hooded", "").replace(".glb", "")
    ck.reshape_body_preset(prefix, preset)
    bpy.context.view_layer.update()
    return arm


def build_25_blonde_coat_hero():
    arm = _load("Barbarian.glb", {"Barbarian_Head", "Barbarian_Body", "Barbarian_ArmLeft", "Barbarian_ArmRight", "Barbarian_LegLeft", "Barbarian_LegRight"}, "broad_male")
    tex = ck.recolor_kaykit_atlas(
        ck.KAYKIT_TEXS / "barbarian_texture.png", ck.CHAR_TEX_DIR / "art25_blonde_coat.png",
        {
            (0, 0): ((238, 186, 148), (204, 150, 114)),
            (1, 0): ((242, 198, 76), (194, 146, 40)),
            (2, 0): ((36, 26, 20), (20, 14, 12)),
            (3, 0): ((238, 192, 68), (180, 134, 38)),
            (6, 0): ((118, 74, 42), (76, 46, 24)),
            (7, 0): ((92, 58, 34), (58, 36, 20)),
            (0, 1): ((234, 182, 144), (198, 146, 110)),
            (1, 1): ((238, 186, 148), (204, 150, 114)),
            (2, 1): ((244, 240, 230), (210, 202, 186)),
            (7, 2): ((238, 186, 148), (204, 150, 114)),
            (3, 2): ((64, 56, 48), (40, 34, 28)),
        },
    )
    ck.swap_character_texture(tex, "art25_bcoat_mat")
    m_hair = ah.srgb_mat("a25_hair", (244, 196, 72), roughness=0.62)
    m_red = ah.srgb_mat("a25_red", (198, 42, 36), roughness=0.80)
    m_white = ah.srgb_mat("a25_white", (248, 244, 234), roughness=0.78)
    m_gold = ah.srgb_mat("a25_gold", (240, 192, 62), roughness=0.26, metallic=0.86)
    m_leath = ah.srgb_mat("a25_leath", (112, 68, 38), roughness=0.82)

    hb = ck.measure_head_rest(bpy.data.objects["Barbarian_Head"])
    h = ah.add_hair_cap_and_back("BlCH", hb, m_hair, back_len=0.52, back_w=1.20, side_locks=False)
    for i, (sx, sz, tilt) in enumerate(((-0.24, 0.14, -0.45), (0.0, 0.18, 0.0), (0.24, 0.14, 0.45))):
        h.append(ck.add_cone(f"BlCSp_{i}", 0.14, 0.02, 0.30, 6, (sx, 0.0, hb["zmax"] + sz), rot=(math.radians(16), tilt, 0), mat=m_hair))
    h.extend(ah.add_full_beard("BlCBeard", hb, m_hair, length=0.38, width=1.18))
    ah.bind_hair_back(h, "BlCoat_Head", arm, "head")

    c = [
        ck.add_torus("BlCScarf", 0.38, 0.092, (0, 0.0, 1.18), scale=(1.12, 1.0, 0.85), mat=m_red),
        ck.add_box("BlCStrap", (0.09, 0.06, 0.72), (0, -0.43, 0.88), rot=(0, math.radians(-32), 0), mat=m_leath, bevel=0.012),
        # Open white-and-gold long coat panels + lapels
        ck.add_box("BlCCoatL", (0.26, 0.64, 0.86), (-0.38, 0.06, 0.76), mat=m_white, bevel=0.04),
        ck.add_box("BlCCoatR", (0.26, 0.64, 0.86), (0.38, 0.06, 0.76), mat=m_white, bevel=0.04),
        ck.add_box("BlCCoatB", (0.78, 0.14, 0.88), (0, 0.36, 0.76), mat=m_white, bevel=0.04),
        ck.add_box("BlCGoldL", (0.08, 0.10, 0.86), (-0.24, -0.26, 0.76), mat=m_gold, bevel=0.015),
        ck.add_box("BlCGoldR", (0.08, 0.10, 0.86), (0.24, -0.26, 0.76), mat=m_gold, bevel=0.015),
    ]
    ah.bind_hair_back(c, "BlCoat_Coat", arm, "chest")
    out = OUT / "char_25_blonde_coat_hero.glb"
    ck.finalize_and_export_character(arm, out, (1.22, 1.22, 1.12))
    return out


def build_26_bearded_adventurer():
    arm = _load("Barbarian.glb", {"Barbarian_Head", "Barbarian_Body", "Barbarian_ArmLeft", "Barbarian_ArmRight", "Barbarian_LegLeft", "Barbarian_LegRight"}, "broad_male")
    tex = ck.recolor_kaykit_atlas(
        ck.KAYKIT_TEXS / "barbarian_texture.png", ck.CHAR_TEX_DIR / "art26_bearded_adv.png",
        {
            (0, 0): ((238, 188, 152), (206, 154, 118)),
            (1, 0): ((42, 36, 36), (22, 18, 20)),
            (2, 0): ((36, 26, 20), (20, 14, 12)),
            (3, 0): ((172, 178, 186), (112, 118, 128)),
            (6, 0): ((118, 72, 42), (78, 46, 24)),
            (7, 0): ((82, 52, 32), (52, 32, 18)),
            (0, 1): ((232, 182, 146), (196, 146, 112)),
            (1, 1): ((238, 188, 152), (206, 154, 118)),
            (2, 1): ((48, 92, 56), (28, 58, 34)),
            (7, 2): ((238, 188, 152), (206, 154, 118)),
            (3, 2): ((54, 82, 52), (32, 52, 30)),
        },
    )
    ck.swap_character_texture(tex, "art26_badv_mat")
    m_hair = ah.srgb_mat("a26_hair", (38, 32, 32), roughness=0.76)
    m_green = ah.srgb_mat("a26_green", (46, 94, 54), roughness=0.82)
    m_leath = ah.srgb_mat("a26_leath", (114, 70, 40), roughness=0.82)
    m_iron = ah.srgb_mat("a26_iron", (166, 172, 184), roughness=0.30, metallic=0.88)

    hb = ck.measure_head_rest(bpy.data.objects["Barbarian_Head"])
    h = ah.add_hair_cap_and_back("BAdvH", hb, m_hair, back_len=0.44, back_w=1.14, side_locks=False)
    for i, (sx, sz, tilt) in enumerate(((-0.20, 0.14, -0.3), (0.0, 0.18, 0.0), (0.20, 0.14, 0.3))):
        h.append(ck.add_cone(f"BAdvSp_{i}", 0.11, 0.02, 0.24, 6, (sx, -0.04, hb["zmax"] + sz - 0.04), rot=(math.radians(-18), tilt, 0), mat=m_hair))
    h.extend(ah.add_full_beard("BAdvBeard", hb, m_hair, length=0.34, width=1.14))
    ah.bind_hair_back(h, "BAdv_Head", arm, "head")

    c = [
        ck.add_box("BAdvVestL", (0.20, 0.62, 0.58), (-0.36, 0.04, 0.88), mat=m_green, bevel=0.03),
        ck.add_box("BAdvVestR", (0.20, 0.62, 0.58), (0.36, 0.04, 0.88), mat=m_green, bevel=0.03),
        ck.add_box("BAdvVestB", (0.76, 0.12, 0.58), (0, 0.36, 0.88), mat=m_green, bevel=0.03),
        ck.add_box("BAdvPouch", (0.20, 0.18, 0.22), (0.40, -0.18, 0.58), mat=m_leath, bevel=0.025),
        # Back sword strapped diagonally
        ck.add_box("BAdvSwB", (0.11, 0.04, 1.04), (0.04, 0.42, 0.96), rot=(0, math.radians(-36), 0), mat=m_iron, bevel=0.012),
        ck.add_box("BAdvSwG", (0.30, 0.07, 0.07), (-0.28, 0.42, 1.40), rot=(0, math.radians(-36), 0), mat=m_leath, bevel=0.012),
        ck.add_cone("BAdvSwH", 0.032, 0.032, 0.26, 8, (-0.38, 0.42, 1.52), rot=(0, math.radians(-36), 0), mat=m_leath),
    ]
    ah.bind_hair_back(c, "BAdv_VestSword", arm, "chest")
    out = OUT / "char_26_bearded_adventurer.glb"
    ck.finalize_and_export_character(arm, out, (1.12, 1.12, 1.06))
    return out


def build_27_elf_female_archer():
    arm = _load("Rogue.glb", {"Rogue_Head", "Rogue_Body", "Rogue_ArmLeft", "Rogue_ArmRight", "Rogue_LegLeft", "Rogue_LegRight", "Rogue_Cape"}, "slim_female")
    tex = ck.recolor_kaykit_atlas(
        ck.KAYKIT_TEXS / "rogue_texture.png", ck.CHAR_TEX_DIR / "art27_elf_archer.png",
        {
            (0, 0): ((250, 224, 206), (226, 194, 174)),
            (1, 0): ((206, 226, 214), (166, 192, 178)),
            (0, 1): ((244, 240, 228), (214, 206, 188)),
            (1, 1): ((32, 128, 92), (18, 82, 58)),
            (5, 2): ((248, 222, 204), (222, 190, 170)),
            (6, 0): ((124, 78, 44), (82, 48, 26)),
            (3, 2): ((98, 64, 38), (62, 38, 22)),
        },
    )
    ck.swap_character_texture(tex, "art27_elfa_mat")
    m_skin = ah.srgb_mat("a27_skin", (248, 222, 204), roughness=0.70)
    m_hair = ah.srgb_mat("a27_hair", (202, 226, 212), roughness=0.58)
    m_green = ah.srgb_mat("a27_green", (30, 128, 92), roughness=0.78)
    m_gold = ah.srgb_mat("a27_gold", (238, 192, 72), roughness=0.26, metallic=0.86)
    m_leath = ah.srgb_mat("a27_leath", (118, 74, 42), roughness=0.82)
    m_wood = ah.srgb_mat("a27_wood", (168, 124, 58), roughness=0.58)
    m_str = ah.srgb_mat("a27_str", (238, 230, 210), roughness=0.74)

    hb = ck.measure_head_rest(bpy.data.objects["Rogue_Head"])
    h = ah.add_hair_cap_and_back("ElfAH", hb, m_hair, back_len=0.92, back_w=1.24)
    h.extend(ah.add_elf_ears("ElfA", hb, m_skin, length=0.44, droop_deg=76))
    h.append(ck.add_cone("ElfALeaf", 0.068, 0.014, 0.20, 5, (0.34, -0.06, hb["zmax"] - 0.10), rot=(0, math.radians(50), 0), scale=(0.45, 1.0, 1.0), mat=m_green))
    ah.bind_hair_back(h, "ElfA_Head", arm, "head")

    c = ah.build_quiver_back((-0.14, 0.36, 0.94), m_leath, m_wood, m_green)
    c.append(ck.add_torus("ElfACloakRim", 0.31, 0.082, (0, 0.02, 1.18), mat=m_green))
    c.append(ck.add_sphere("ElfABrooch", 0.062, (0, -0.34, 1.06), mat=m_gold))
    ah.bind_hair_back(c, "ElfA_CloakQuiver", arm, "chest")
    ah.bind_hair_back(ah.build_bow_left(ah.hand_anchor("l", "slim_female"), m_wood, m_str, m_gold, span=0.50), "ElfA_Bow", arm, "handslot.l")
    out = OUT / "char_27_elf_female_archer.glb"
    ck.finalize_and_export_character(arm, out, (0.94, 0.94, 0.98))
    return out


def build_28_baru_and_dragon():
    arm = _load("Barbarian.glb", {"Barbarian_Head", "Barbarian_Body", "Barbarian_ArmLeft", "Barbarian_ArmRight", "Barbarian_LegLeft", "Barbarian_LegRight", "Barbarian_Cape"}, "broad_male")
    tex = ck.recolor_kaykit_atlas(
        ck.KAYKIT_TEXS / "barbarian_texture.png", ck.CHAR_TEX_DIR / "art28_baru_tiger.png",
        {
            (0, 0): ((238, 152, 52), (196, 112, 30), (28, 22, 18)),
            (1, 0): ((238, 152, 52), (196, 112, 30), (28, 22, 18)),
            (2, 0): ((36, 26, 20), (20, 14, 12)),
            (3, 0): ((242, 198, 68), (186, 142, 38)),
            (6, 0): ((116, 72, 40), (76, 44, 24)),
            (7, 0): ((82, 52, 30), (52, 32, 18)),
            (0, 1): ((36, 124, 78), (22, 82, 50)),
            (1, 1): ((238, 152, 52), (196, 112, 30), (28, 22, 18)),
            (2, 1): ((244, 238, 222), (212, 202, 184)),
            (7, 2): ((238, 152, 52), (196, 112, 30)),
            (3, 2): ((88, 62, 40), (56, 38, 24)),
        },
    )
    ck.swap_character_texture(tex, "art28_baru_mat")
    m_org = ah.srgb_mat("a28_org", (236, 148, 48), roughness=0.78)
    m_blk = ah.srgb_mat("a28_blk", (30, 24, 20), roughness=0.80)
    m_crm = ah.srgb_mat("a28_crm", (248, 240, 222), roughness=0.84)
    m_gold = ah.srgb_mat("a28_gold", (244, 196, 62), roughness=0.22, metallic=0.88)
    m_green = ah.srgb_mat("a28_green", (34, 128, 78), roughness=0.80)
    m_steel = ah.srgb_mat("a28_steel", (184, 190, 202), roughness=0.26, metallic=0.88)
    m_grip = ah.srgb_mat("a28_grip", (92, 58, 36), roughness=0.80)
    # Mini dragon materials
    m_db = ah.srgb_mat("a28_dbody", (248, 194, 126), roughness=0.60)
    m_dc = ah.srgb_mat("a28_dcream", (252, 232, 190), roughness=0.72)
    m_dw = ah.srgb_mat("a28_dwing", (236, 134, 62), roughness=0.62)
    m_dh = ah.srgb_mat("a28_dhorn", (240, 228, 204), roughness=0.54)
    m_de = ah.srgb_mat("a28_deye", (42, 166, 146), roughness=0.12)
    m_dhi = ah.srgb_mat("a28_dhi", (252, 254, 255), roughness=0.10, emission_strength=0.6)

    hb = ck.measure_head_rest(bpy.data.objects["Barbarian_Head"])
    h = [
        ck.add_sphere("BaruCrown", 0.45, (0, 0.03, hb["zmax"] - 0.19), (1.03, 1.02, 0.46), mat=m_org),
        ck.add_sphere("BaruCheeks", 0.24, (0, hb["nose_y"] + 0.06, hb["cz"] - 0.14), (1.36, 0.72, 0.56), mat=m_crm),
        ck.add_sphere("BaruSnout", 0.12, (0, hb["nose_y"] - 0.05, hb["cz"] - 0.11), (1.05, 1.15, 0.72), mat=m_org),
        ck.add_sphere("BaruNose", 0.048, (0, hb["nose_y"] - 0.16, hb["cz"] - 0.09), mat=m_blk),
    ]
    for side in (-1, 1):
        h.append(ck.add_sphere(f"BaruEar_{side}", 0.13, (side * 0.38, 0.0, hb["zmax"] + 0.01), (1.0, 0.58, 1.0), mat=m_org))
        h.append(ck.add_sphere(f"BaruEarIn_{side}", 0.075, (side * 0.38, -0.055, hb["zmax"] + 0.01), (0.9, 0.4, 0.9), mat=m_crm))
        h.append(ck.add_box(f"BaruStr_{side}", (0.14, 0.035, 0.036), (side * 0.22, hb["ymin"] - 0.01, hb["zmax"] - 0.18), mat=m_blk))
    # Iconic miniature golden-peach baby dragon perched cleanly on Baru's head!
    h.extend(ah.build_mini_dragon_parts(
        "BaruDrg", 0.42, (0.0, 0.04, hb["zmax"] + 0.00),
        m_db, m_dc, m_dw, m_dh, m_de, m_dhi,
    ))
    ah.bind_hair_back(h, "Baru_HeadDragon", arm, "head")

    c = [
        ck.add_torus("BaruCapeCollar", 0.42, 0.10, (0, 0.02, 1.18), mat=m_green),
        ck.add_sphere("BaruMedallion", 0.11, (0, -0.46, 0.98), (1.0, 0.45, 1.0), mat=m_gold),
    ]
    ah.bind_hair_back(c, "Baru_Medallion", arm, "chest")

    t_pts = [
        (0, 0.32, 0.48, 0.095, m_org),
        (0, 0.54, 0.42, 0.088, m_blk),
        (0.06, 0.78, 0.56, 0.080, m_org),
        (0.08, 0.90, 0.80, 0.068, m_blk),
        (0.08, 0.92, 0.98, 0.058, m_org),
    ]
    ah.bind_hair_back(ah.add_chain("BaruTail", t_pts, seg=8), "Baru_Tail", arm, "hips")
    ah.bind_hair_back(ah.build_sword_right(ah.hand_anchor("r", "broad_male"), m_steel, m_gold, m_grip, length=0.72), "Baru_Sword", arm, "handslot.r")
    out = OUT / "char_28_baru_and_dragon.glb"
    ck.finalize_and_export_character(arm, out, (1.22, 1.22, 1.16))
    return out


def main():
    g = [
        build_25_blonde_coat_hero(),
        build_26_bearded_adventurer(),
        build_27_elf_female_archer(),
        build_28_baru_and_dragon(),
    ]
    specs = [
        (g[0], "#25 Blonde Coat", -3.8, "Idle_Rig", ()),
        (g[1], "#26 Adventurer", -1.2, "Idle_Rig", ()),
        (g[2], "#27 Elf Archer", 1.2, "Idle_Rig", ()),
        (g[3], "#28 Baru & Dragon", 3.8, "Idle_Rig", ()),
    ]
    closeups = [
        (ah.TMP_DIR / "22a_chars_25_28.png", [
            (g[0], "#25 Blonde Coat Hero", -3.6, "Idle_Rig", ()),
            (g[1], "#26 Bearded Adventurer", -1.2, "Idle_Rig", ()),
            (g[2], "#27 Elf Female Archer", 1.2, "Idle_Rig", ()),
            (g[3], "#28 Baru & Mini Dragon", 3.6, "Idle_Rig", ()),
        ], "Wave 5 Set 4 Closeup: #25-#28"),
    ]
    ah.render_art_char_pack(
        specs, BLEND, PREV, closeups,
        "Wave 5 Set 4 — 4 New Art-Matched KayKit 3D Characters (Image 4)",
        "Dwarf Smith (#1 in Image 4) merged w/ Set 1 #2 | All preserve full 76 KayKit animations",
    )


if __name__ == "__main__":
    main()
