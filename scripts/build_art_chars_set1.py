"""Build Wave 5 Set 1 — 8 Art-Matched KayKit-Style 3D Characters (Image 1):
1. char_01_wolf_archer.glb          (狼族女弓手 — grey wolf ears/tail, green hooded tunic, quiver, bow)
2. char_02_dwarf_smith.glb          (矮人鐵匠 — fiery red twin braids, headband, leather apron, warhammer)
3. char_03_fio_fox_merchant.glb     (菲歐狐娘商人 — fox ears/tail, bun, round gold glasses, coin sack, abacus)
4. char_04_village_chief_ram.glb    (山羊村長 — curved brown ram horns, white beard, bead necklace, emerald staff)
5. char_05_goblin_spearman.glb      (哥布林槍兵 — iron helmet w/ red plume, crimson cape, red-tassel spear)
6. char_06_sisi_arachne_compact.glb (絲絲小蜘蛛娘 — lavender skin, dark-violet hair, gem, 8-legged spider body)
7. char_07_village_medic.glb        (村莊醫師 — white coat w/ green cross, teal scrubs, first-aid kit)
8. char_08_guru_goblin_elder.glb    (古魯薩滿長老 — teal witch hat w/ skulls & feathers, skull purple-crystal staff)
Exports to models/characters_art/, saves blend/art_chars_set1.blend, renders previews/19_art_chars_set1_25d.png + 2 closeups.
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
BLEND = BASE_DIR / "blend" / "art_chars_set1.blend"
PREV = BASE_DIR / "previews" / "19_art_chars_set1_25d.png"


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


def build_01_wolf_archer():
    arm = _load("Rogue.glb", {"Rogue_Head", "Rogue_Body", "Rogue_ArmLeft", "Rogue_ArmRight", "Rogue_LegLeft", "Rogue_LegRight", "Rogue_Cape"}, "slim_female")
    tex = ck.recolor_kaykit_atlas(
        ck.KAYKIT_TEXS / "rogue_texture.png", ck.CHAR_TEX_DIR / "art01_wolf_archer.png",
        {
            (0, 0): ((182, 180, 178), (138, 134, 132)),
            (1, 0): ((118, 118, 124), (82, 82, 88)),
            (0, 1): ((66, 132, 62), (40, 88, 38)),
            (1, 1): ((54, 116, 52), (32, 76, 32)),
            (5, 2): ((166, 164, 162), (124, 120, 118)),
            (6, 0): ((116, 74, 42), (76, 46, 26)),
            (3, 2): ((88, 56, 34), (56, 34, 20)),
        },
    )
    ck.swap_character_texture(tex, "art01_wolf_mat")
    m_fur = ah.srgb_mat("a01_fur", (152, 150, 154), roughness=0.80)
    m_dk = ah.srgb_mat("a01_dkfur", (86, 84, 90), roughness=0.82)
    m_crm = ah.srgb_mat("a01_crm", (236, 232, 224), roughness=0.84)
    m_nose = ah.srgb_mat("a01_nose", (34, 30, 32), roughness=0.35)
    m_green = ah.srgb_mat("a01_green", (60, 128, 56), roughness=0.82)
    m_wood = ah.srgb_mat("a01_wood", (132, 82, 42), roughness=0.74)
    m_leath = ah.srgb_mat("a01_leath", (102, 64, 36), roughness=0.82)
    m_str = ah.srgb_mat("a01_str", (228, 220, 202), roughness=0.75)

    hb = ck.measure_head_rest(bpy.data.objects["Rogue_Head"])
    h = ah.add_hair_cap_and_back("WolfHair", hb, m_fur, back_len=0.58, back_w=1.10)
    h.append(ck.add_torus("WolfBand", 0.43, 0.032, (0, -0.02, hb["zmax"] - 0.25), mat=m_dk))
    for side in (-1, 1):
        h.append(ck.add_cone(f"WolfEar_{side}", 0.14, 0.035, 0.36, 6, (side * 0.26, -0.02, hb["zmax"] + 0.12),
                             rot=(math.radians(-8), math.radians(side * 20), 0), scale=(0.95, 0.50, 1.0), mat=m_fur))
        h.append(ck.add_cone(f"WolfEarIn_{side}", 0.088, 0.015, 0.25, 5, (side * 0.26, -0.06, hb["zmax"] + 0.10),
                             rot=(math.radians(-8), math.radians(side * 20), 0), scale=(0.82, 0.30, 0.90), mat=m_dk))
        h.append(ck.add_cone(f"WolfCheek_{side}", 0.10, 0.02, 0.22, 6, (side * 0.42, hb["ymin"] + 0.20, hb["cz"] - 0.08),
                             rot=(0, math.radians(side * 78), 0), mat=m_crm))
    h.extend([
        ck.add_sphere("WolfMuzzle", 0.12, (0, hb["nose_y"] - 0.05, hb["cz"] - 0.12), (1.0, 1.25, 0.70), mat=m_crm),
        ck.add_sphere("WolfNose", 0.045, (0, hb["nose_y"] - 0.15, hb["cz"] - 0.10), mat=m_nose),
    ])
    ah.bind_hair_back(h, "Wolf_Head", arm, "head")

    c = ah.build_quiver_back((-0.14, 0.36, 0.94), m_leath, m_wood, m_green)
    c.append(ck.add_torus("WolfHoodCollar", 0.30, 0.088, (0, 0.04, 1.18), scale=(1.08, 1.08, 0.85), mat=m_green))
    ah.bind_hair_back(c, "Wolf_ChestGear", arm, "chest")

    t_pts = [(0, 0.22, 0.48, 0.10, m_fur), (0, 0.44, 0.40, 0.15, m_fur), (0.04, 0.68, 0.50, 0.17, m_fur), (0.06, 0.86, 0.68, 0.12, m_crm)]
    ah.bind_hair_back(ah.add_chain("WolfTail", t_pts, seg=8), "Wolf_Tail", arm, "hips")

    ah.bind_hair_back(ah.build_bow_left(ah.hand_anchor("l", "slim_female"), m_wood, m_str, m_leath, span=0.46), "Wolf_Bow", arm, "handslot.l")
    out = OUT / "char_01_wolf_archer.glb"
    ck.finalize_and_export_character(arm, out, (0.94, 0.94, 0.96))
    return out


def build_02_dwarf_smith():
    arm = _load("Barbarian.glb", {"Barbarian_Head", "Barbarian_Body", "Barbarian_ArmLeft", "Barbarian_ArmRight", "Barbarian_LegLeft", "Barbarian_LegRight"}, "stout_dwarf")
    tex = ck.recolor_kaykit_atlas(
        ck.KAYKIT_TEXS / "barbarian_texture.png", ck.CHAR_TEX_DIR / "art02_dwarf_smith.png",
        {
            (0, 0): ((238, 186, 150), (206, 152, 118)),
            (1, 0): ((206, 78, 28), (154, 48, 16)),
            (2, 0): ((38, 26, 20), (22, 16, 12)),
            (3, 0): ((174, 178, 186), (112, 118, 128)),
            (6, 0): ((124, 72, 38), (82, 46, 22)),
            (7, 0): ((76, 46, 28), (48, 28, 16)),
            (0, 1): ((106, 62, 34), (70, 38, 20)),
            (1, 1): ((236, 182, 146), (204, 148, 114)),
            (2, 1): ((64, 52, 46), (42, 32, 28)),
            (7, 2): ((236, 182, 146), (204, 148, 114)),
            (3, 2): ((64, 72, 54), (40, 46, 34)),
        },
    )
    ck.swap_character_texture(tex, "art02_dwarf_mat")
    m_hair = ah.srgb_mat("a02_hair", (204, 76, 26), roughness=0.72)
    m_bronze = ah.srgb_mat("a02_bronze", (176, 128, 66), roughness=0.35, metallic=0.80)
    m_iron = ah.srgb_mat("a02_iron", (134, 140, 152), roughness=0.32, metallic=0.86)
    m_gold = ah.srgb_mat("a02_gold", (238, 192, 72), roughness=0.26, metallic=0.86)
    m_leath = ah.srgb_mat("a02_leath", (112, 66, 34), roughness=0.82)
    m_wood = ah.srgb_mat("a02_wood", (118, 74, 40), roughness=0.76)

    hb = ck.measure_head_rest(bpy.data.objects["Barbarian_Head"])
    h = ah.add_hair_cap_and_back("DwfHair", hb, m_hair, back_len=0.42, back_w=1.18, side_locks=False)
    for i, (sx, sz, tilt) in enumerate(((-0.24, 0.14, -0.4), (0.0, 0.18, 0.0), (0.24, 0.14, 0.4), (-0.36, 0.04, -0.7), (0.36, 0.04, 0.7))):
        h.append(ck.add_cone(f"DwfSp_{i}", 0.12, 0.02, 0.28, 6, (sx, -0.02, hb["zmax"] + sz - 0.04),
                             rot=(math.radians(-16), tilt, 0), mat=m_hair))
    h.extend([
        ck.add_torus("DwfBand", 0.45, 0.036, (0, -0.01, hb["zmax"] - 0.22), scale=(1.06, 1.04, 1.0), mat=m_bronze),
        ck.add_sphere("DwfStud", 0.068, (0, hb["ymin"] - 0.03, hb["zmax"] - 0.22), (1.0, 0.55, 1.0), mat=m_iron),
        ck.add_sphere("DwfMoust", 0.17, (0, hb["nose_y"] - 0.02, hb["cz"] - 0.15), (1.58, 0.58, 0.50), mat=m_hair),
        ck.add_sphere("DwfBeardMid", 0.22, (0, hb["nose_y"] + 0.04, hb["cz"] - 0.30), (1.16, 0.68, 1.08), mat=m_hair),
    ])
    for side in (-1, 1):
        bx = side * 0.20
        h.extend(ah.add_chain(f"DwfBraid_{side}", [
            (bx, hb["nose_y"] + 0.02, hb["cz"] - 0.24, 0.09, m_hair),
            (bx * 1.08, hb["nose_y"] - 0.04, hb["cz"] - 0.46, 0.08, m_hair),
            (bx * 1.02, hb["nose_y"] - 0.05, hb["cz"] - 0.66, 0.055, m_hair),
        ], seg=7))
        h.append(ck.add_torus(f"DwfRing_{side}", 0.072, 0.020, (bx * 1.05, hb["nose_y"] - 0.05, hb["cz"] - 0.56), mat=m_gold))
    ah.bind_hair_back(h, "Dwarf_HeadBeard", arm, "head")

    c = [
        ck.add_box("DwfApron", (0.64, 0.10, 0.62), (0, -0.42, 0.64), mat=m_leath, bevel=0.025),
        ck.add_box("DwfBuckle", (0.18, 0.06, 0.14), (0, -0.47, 0.58), mat=m_iron, bevel=0.015),
        ck.add_box("DwfPouchL", (0.16, 0.16, 0.20), (-0.42, -0.18, 0.58), mat=m_leath, bevel=0.025),
        ck.add_box("DwfPouchR", (0.16, 0.16, 0.20), (0.42, -0.18, 0.58), mat=m_leath, bevel=0.025),
    ]
    ah.bind_hair_back(c, "Dwarf_Apron", arm, "chest")

    ah.bind_hair_back(ah.build_warhammer_right(ah.hand_anchor("r", "stout_dwarf"), m_wood, m_iron, m_gold), "Dwarf_Hammer", arm, "handslot.r")
    out = OUT / "char_02_dwarf_smith.glb"
    ck.finalize_and_export_character(arm, out, (1.12, 1.12, 0.80))
    return out


def build_03_fio_fox_merchant():
    arm = _load("Mage.glb", {"Mage_Head", "Mage_Body", "Mage_ArmLeft", "Mage_ArmRight", "Mage_LegLeft", "Mage_LegRight"}, "slim_female")
    tex = ck.recolor_kaykit_atlas(
        ck.KAYKIT_TEXS / "mage_texture.png", ck.CHAR_TEX_DIR / "art03_fio_fox.png",
        {
            (0, 0): ((238, 134, 48), (196, 94, 24)),
            (1, 0): ((238, 134, 48), (196, 94, 24)),
            (0, 1): ((36, 132, 118), (22, 86, 78)),
            (1, 1): ((242, 232, 208), (210, 194, 168)),
            (2, 1): ((106, 56, 128), (68, 34, 86)),
            (4, 0): ((234, 188, 72), (178, 136, 42)),
            (5, 0): ((234, 188, 72), (178, 136, 42)),
            (3, 0): ((116, 56, 126), (78, 34, 88)),
            (3, 2): ((96, 58, 38), (62, 36, 22)),
        },
    )
    ck.swap_character_texture(tex, "art03_fio_mat")
    m_org = ah.srgb_mat("a03_org", (236, 128, 42), roughness=0.78)
    m_dk = ah.srgb_mat("a03_dk", (72, 42, 28), roughness=0.80)
    m_crm = ah.srgb_mat("a03_crm", (246, 236, 214), roughness=0.82)
    m_gold = ah.srgb_mat("a03_gold", (240, 192, 68), roughness=0.24, metallic=0.86)
    m_sash = ah.srgb_mat("a03_sash", (118, 54, 128), roughness=0.80)
    m_sack = ah.srgb_mat("a03_sack", (196, 164, 108), roughness=0.86)
    m_wood = ah.srgb_mat("a03_wood", (134, 78, 40), roughness=0.72)
    m_nose = ah.srgb_mat("a03_nose", (32, 24, 22), roughness=0.35)

    hb = ck.measure_head_rest(bpy.data.objects["Mage_Head"])
    h = [
        ck.add_sphere("FioCrown", 0.45, (0, 0.03, hb["zmax"] - 0.19), (1.03, 1.02, 0.46), seg=12, ring=8, mat=m_org),
        ck.add_sphere("FioBun", 0.19, (0, 0.10, hb["zmax"] + 0.10), seg=10, ring=7, mat=m_org),
        ck.add_cone("FioPin", 0.018, 0.018, 0.48, 6, (0.04, 0.10, hb["zmax"] + 0.12), rot=(0, math.radians(78), 0.2), mat=m_gold),
        ck.add_sphere("FioPinGem", 0.045, (0.28, 0.08, hb["zmax"] + 0.17), mat=m_gold),
        ck.add_sphere("FioCheeks", 0.22, (0, hb["nose_y"] + 0.07, hb["cz"] - 0.14), (1.30, 0.72, 0.56), mat=m_crm),
        ck.add_sphere("FioSnout", 0.11, (0, hb["nose_y"] - 0.05, hb["cz"] - 0.11), (0.95, 1.24, 0.68), mat=m_org),
        ck.add_sphere("FioNose", 0.044, (0, hb["nose_y"] - 0.16, hb["cz"] - 0.09), mat=m_nose),
        # Round gold glasses positioned cleanly in front of eyes
        ck.add_torus("FioGlL", 0.092, 0.014, (-0.15, hb["nose_y"] - 0.01, hb["cz"] + 0.01), rot=(math.radians(90), 0, 0), maj_seg=16, min_seg=6, mat=m_gold),
        ck.add_torus("FioGlR", 0.092, 0.014, (0.15, hb["nose_y"] - 0.01, hb["cz"] + 0.01), rot=(math.radians(90), 0, 0), maj_seg=16, min_seg=6, mat=m_gold),
        ck.add_box("FioGlBridge", (0.12, 0.02, 0.02), (0, hb["nose_y"] - 0.01, hb["cz"] + 0.01), mat=m_gold),
    ]
    for side in (-1, 1):
        ex, ey, ez = side * 0.28, -0.02, hb["zmax"] + 0.12
        h.append(ck.add_cone(f"FioEar_{side}", 0.16, 0.04, 0.38, 6, (ex, ey, ez),
                             rot=(math.radians(-6), math.radians(side * 22), 0), scale=(0.95, 0.50, 1.0), mat=m_org))
        h.append(ck.add_cone(f"FioEarTip_{side}", 0.08, 0.015, 0.17, 6, (ex + side * 0.06, ey - 0.01, ez + 0.18),
                             rot=(math.radians(-6), math.radians(side * 22), 0), scale=(0.9, 0.48, 1.0), mat=m_dk))
        h.append(ck.add_cone(f"FioEarIn_{side}", 0.10, 0.015, 0.26, 5, (ex, ey - 0.048, ez - 0.02),
                             rot=(math.radians(-6), math.radians(side * 22), 0), scale=(0.82, 0.28, 0.90), mat=m_crm))
        h.append(ck.add_cone(f"FioTuft_{side}", 0.10, 0.02, 0.24, 6, (side * 0.41, hb["ymin"] + 0.20, hb["cz"] - 0.09),
                             rot=(0, math.radians(side * 78), 0), mat=m_crm))
    ah.bind_hair_back(h, "Fio_HeadGlasses", arm, "head")

    c = [
        ck.add_torus("FioSash", 0.30, 0.072, (0, 0.0, 0.68), scale=(1.08, 1.04, 0.80), mat=m_sash),
        ck.add_sphere("FioSashKnot", 0.075, (0, -0.34, 0.68), mat=m_gold),
        # Plump tied gold coin sack on right hip
        ck.add_sphere("FioCoinBag", 0.18, (-0.36, -0.06, 0.46), (0.95, 0.92, 1.12), mat=m_sack),
        ck.add_torus("FioBagTie", 0.085, 0.020, (-0.36, -0.06, 0.63), mat=m_gold),
        ck.add_cone("FioBagTop", 0.07, 0.12, 0.12, 7, (-0.36, -0.06, 0.69), mat=m_sack),
    ]
    ah.bind_hair_back(c, "Fio_SashCoinBag", arm, "chest")

    t_pts = [
        (0, 0.22, 0.46, 0.12, m_org),
        (0.06, 0.48, 0.42, 0.20, m_org),
        (0.16, 0.72, 0.56, 0.23, m_org),
        (0.22, 0.84, 0.80, 0.17, m_crm),
        (0.22, 0.86, 0.98, 0.09, m_crm),
    ]
    ah.bind_hair_back(ah.add_chain("FioTail", t_pts, seg=9), "Fio_Tail", arm, "hips")
    ah.bind_hair_back(ah.build_abacus_left(ah.hand_anchor("l", "slim_female"), m_wood, m_gold, m_dk), "Fio_Abacus", arm, "handslot.l")
    out = OUT / "char_03_fio_fox_merchant.glb"
    ck.finalize_and_export_character(arm, out, (0.95, 0.95, 0.94))
    return out


def build_04_village_chief_ram():
    arm = _load("Mage.glb", {"Mage_Head", "Mage_Body", "Mage_ArmLeft", "Mage_ArmRight", "Mage_LegLeft", "Mage_LegRight", "Mage_Cape"}, "stout_dwarf")
    tex = ck.recolor_kaykit_atlas(
        ck.KAYKIT_TEXS / "mage_texture.png", ck.CHAR_TEX_DIR / "art04_chief_ram.png",
        {
            (0, 0): ((238, 224, 202), (204, 188, 162)),
            (1, 0): ((244, 240, 234), (210, 204, 194)),
            (0, 1): ((32, 112, 116), (20, 74, 78)),
            (1, 1): ((236, 224, 198), (196, 182, 154)),
            (2, 1): ((36, 98, 102), (20, 62, 66)),
            (4, 0): ((232, 186, 74), (176, 132, 42)),
            (5, 0): ((232, 186, 74), (176, 132, 42)),
            (3, 0): ((232, 186, 74), (176, 132, 42)),
            (3, 2): ((88, 56, 36), (54, 34, 20)),
        },
    )
    ck.swap_character_texture(tex, "art04_chief_mat")
    m_wool = ah.srgb_mat("a04_wool", (240, 236, 228), roughness=0.88)
    m_horn = ah.srgb_mat("a04_horn", (148, 104, 62), roughness=0.64)
    m_wood = ah.srgb_mat("a04_wood", (118, 76, 40), roughness=0.78)
    m_bead = ah.srgb_mat("a04_bead", (196, 132, 54), roughness=0.58)
    m_em = ah.srgb_mat("a04_emerald", (52, 228, 112), roughness=0.14, emission_strength=1.1)
    m_gold = ah.srgb_mat("a04_gold", (234, 186, 68), roughness=0.26, metallic=0.84)

    hb = ck.measure_head_rest(bpy.data.objects["Mage_Head"])
    h = [
        ck.add_sphere("RamWoolCap", 0.46, (0, 0.04, hb["zmax"] - 0.14), (1.06, 1.04, 0.64), mat=m_wool),
        ck.add_sphere("RamMuzzle", 0.14, (0, hb["nose_y"] - 0.02, hb["cz"] - 0.12), (1.10, 1.05, 0.72), mat=m_wool),
    ]
    h.extend(ah.add_full_beard("RamBeard", hb, m_wool, length=0.56, width=0.92))
    for side in (-1, 1):
        h.extend(ah.add_chain(f"RamHorn_{side}", [
            (side * 0.22, -0.02, hb["zmax"] - 0.04, 0.10, m_horn),
            (side * 0.44, 0.06, hb["zmax"] + 0.16, 0.088, m_horn),
            (side * 0.56, 0.26, hb["zmax"] + 0.08, 0.068, m_horn),
            (side * 0.48, 0.34, hb["zmax"] - 0.14, 0.042, m_horn),
        ], seg=8))
        h.append(ck.add_cone(f"RamEar_{side}", 0.075, 0.025, 0.30, 6, (side * 0.46, 0.02, hb["cz"] + 0.02),
                             rot=(math.radians(8), math.radians(side * 116), 0), mat=m_wool))
    ah.bind_hair_back(h, "Chief_RamHead", arm, "head")

    # Wooden prayer bead necklace
    c = []
    for i in range(9):
        ang = math.radians(-70 + i * 17.5)
        c.append(ck.add_sphere(f"Bead_{i}", 0.056, (math.sin(ang) * 0.34, -0.34 - math.cos(ang) * 0.10, 1.04 - math.cos(ang) * 0.22), mat=m_bead))
    ah.bind_hair_back(c, "Chief_Beads", arm, "chest")

    def emerald_head(pos):
        tx, ty, tz = pos
        return [
            ck.add_torus("StClaw", 0.14, 0.032, (tx + 0.06, ty, tz), rot=(0, math.radians(90), 0), mat=m_gold),
            ck.add_cone("StGemT", 0.11, 0.012, 0.20, 6, (tx + 0.16, ty, tz), rot=(0, math.radians(90), 0), mat=m_em),
            ck.add_cone("StGemB", 0.11, 0.012, 0.16, 6, (tx - 0.02, ty, tz), rot=(0, math.radians(-90), 0), mat=m_em),
        ]
    ah.bind_hair_back(ah.build_staff_right(ah.hand_anchor("r", "stout_dwarf"), m_wood, emerald_head, top_len=0.92, bot_len=0.50), "Chief_Staff", arm, "handslot.r")
    out = OUT / "char_04_village_chief_ram.glb"
    ck.finalize_and_export_character(arm, out, (1.02, 1.02, 0.92))
    return out


def build_05_goblin_spearman():
    arm = _load("Knight.glb", {"Knight_Head", "Knight_Body", "Knight_ArmLeft", "Knight_ArmRight", "Knight_LegLeft", "Knight_LegRight", "Knight_Cape"}, "goblin")
    tex = ck.recolor_kaykit_atlas(
        ck.KAYKIT_TEXS / "knight_texture.png", ck.CHAR_TEX_DIR / "art05_goblin_spearman.png",
        {
            (0, 0): ((128, 174, 64), (88, 132, 38)),
            (1, 0): ((96, 140, 44), (66, 102, 28)),
            (3, 0): ((138, 142, 150), (88, 92, 100)),
            (7, 0): ((228, 182, 66), (172, 128, 36)),
            (0, 1): ((186, 44, 38), (124, 24, 22)),
            (6, 0): ((114, 72, 42), (72, 44, 24)),
            (7, 1): ((78, 52, 34), (48, 30, 18)),
            (2, 1): ((228, 182, 66), (172, 128, 36)),
        },
    )
    ck.swap_character_texture(tex, "art05_gobspear_mat")
    m_skin = ah.srgb_mat("a05_skin", (122, 168, 58), roughness=0.78)
    m_iron = ah.srgb_mat("a05_iron", (136, 142, 152), roughness=0.34, metallic=0.86)
    m_red = ah.srgb_mat("a05_red", (196, 38, 34), roughness=0.78)
    m_gold = ah.srgb_mat("a05_gold", (236, 188, 66), roughness=0.26, metallic=0.86)
    m_wood = ah.srgb_mat("a05_wood", (122, 78, 42), roughness=0.76)

    hb = ck.measure_head_rest(bpy.data.objects["Knight_Head"])
    h = ah.add_goblin_ears("GobSp", hb, m_skin, length=0.46)
    h.extend([
        ck.add_sphere("GobHelmDome", 0.49, (0, 0.02, hb["zmax"] - 0.14), (1.06, 1.08, 0.72), seg=12, ring=8, mat=m_iron),
        ck.add_torus("GobHelmBrim", 0.48, 0.050, (0, 0.02, hb["zmax"] - 0.28), scale=(1.08, 1.12, 0.65), mat=m_iron),
        ck.add_cone("GobPlumeBase", 0.08, 0.06, 0.14, 8, (0, 0.04, hb["zmax"] + 0.22), mat=m_gold),
    ])
    h.extend(ah.add_chain("GobPlume", [
        (0, 0.02, hb["zmax"] + 0.30, 0.085, m_red),
        (0, 0.18, hb["zmax"] + 0.44, 0.095, m_red),
        (0, 0.38, hb["zmax"] + 0.34, 0.072, m_red),
        (0, 0.48, hb["zmax"] + 0.14, 0.036, m_red),
    ], seg=7))
    ah.bind_hair_back(h, "GobSp_Head", arm, "head")

    c = [
        ck.add_torus("GobCapeCollar", 0.31, 0.082, (0, 0.02, 1.18), mat=m_red),
        ck.add_sphere("GobClasp", 0.075, (0, -0.34, 1.12), (1.0, 0.50, 1.0), mat=m_gold),
        ck.add_box("GobScabbard", (0.09, 0.58, 0.10), (-0.34, 0.06, 0.54), rot=(math.radians(32), 0, math.radians(-16)), mat=m_iron, bevel=0.015),
    ]
    ah.bind_hair_back(c, "GobSp_Chest", arm, "chest")
    ah.bind_hair_back(ah.build_spear_right(ah.hand_anchor("r", "goblin"), m_wood, m_iron, m_tassel=m_red, top_len=1.08, bot_len=0.50), "GobSp_Spear", arm, "handslot.r")
    out = OUT / "char_05_goblin_spearman.glb"
    ck.finalize_and_export_character(arm, out, (0.78, 0.78, 0.76))
    return out


def build_06_sisi_arachne_compact():
    arm = _load("Mage.glb", {"Mage_Head", "Mage_Body", "Mage_ArmLeft", "Mage_ArmRight"}, "slim_female")
    tex = ck.recolor_kaykit_atlas(
        ck.KAYKIT_TEXS / "mage_texture.png", ck.CHAR_TEX_DIR / "art06_sisi_compact.png",
        {
            (0, 0): ((198, 174, 218), (160, 134, 184)),
            (1, 0): ((92, 48, 132), (56, 26, 86)),
            (0, 1): ((66, 38, 92), (38, 20, 56)),
            (1, 1): ((148, 96, 198), (96, 56, 142)),
            (2, 1): ((58, 32, 82), (34, 16, 50)),
            (4, 0): ((212, 168, 252), (146, 98, 198)),
            (5, 0): ((192, 152, 224), (128, 86, 164)),
            (3, 0): ((182, 74, 248), (118, 34, 188)),
            (3, 2): ((54, 30, 74), (32, 16, 44)),
        },
    )
    ck.swap_character_texture(tex, "art06_sisi_mat")
    m_skin = ah.srgb_mat("a06_skin", (192, 168, 214), roughness=0.68)
    m_hair = ah.srgb_mat("a06_hair", (84, 42, 126), roughness=0.62)
    m_abdo = ah.srgb_mat("a06_abdo", (62, 34, 88), roughness=0.34, metallic=0.18)
    m_leg = ah.srgb_mat("a06_leg", (48, 26, 68), roughness=0.36, metallic=0.16)
    m_trim = ah.srgb_mat("a06_trim", (152, 92, 196), roughness=0.50)
    m_gem = ah.srgb_mat("a06_gem", (204, 84, 255), roughness=0.12, emission_strength=1.4)

    hb = ck.measure_head_rest(bpy.data.objects["Mage_Head"])
    h = ah.add_hair_cap_and_back("SisiC", hb, m_hair, back_len=0.70, back_w=1.18)
    h.extend(ah.add_elf_ears("SisiC", hb, m_skin, length=0.36, droop_deg=80))
    h.extend([
        ck.add_cone("SisiAhoge", 0.062, 0.014, 0.24, 6, (0.04, -0.08, hb["zmax"] + 0.16), rot=(math.radians(-28), 0.35, 0), mat=m_hair),
        ck.add_sphere("SisiForeGem", 0.056, (0, hb["ymin"] - 0.03, hb["zmax"] - 0.24), (0.8, 0.5, 1.25), mat=m_gem),
    ])
    ah.bind_hair_back(h, "SisiC_Head", arm, "head")
    ah.bind_hair_back(ah.build_spider_lower_body(m_abdo, m_leg, m_trim, m_gem, gothic_lace=False), "SisiC_SpiderBody", arm, "hips")
    out = OUT / "char_06_sisi_arachne_compact.glb"
    ck.finalize_and_export_character(arm, out, (0.90, 0.90, 0.90))
    return out


def build_07_village_medic():
    arm = _load("Barbarian.glb", {"Barbarian_Head", "Barbarian_Body", "Barbarian_ArmLeft", "Barbarian_ArmRight", "Barbarian_LegLeft", "Barbarian_LegRight"}, "broad_male")
    tex = ck.recolor_kaykit_atlas(
        ck.KAYKIT_TEXS / "barbarian_texture.png", ck.CHAR_TEX_DIR / "art07_village_medic.png",
        {
            (0, 0): ((238, 194, 162), (206, 158, 128)),
            (1, 0): ((38, 36, 40), (22, 20, 24)),
            (2, 0): ((32, 24, 20), (18, 14, 12)),
            (3, 0): ((206, 212, 218), (154, 162, 170)),
            (6, 0): ((126, 82, 48), (84, 52, 28)),
            (7, 0): ((88, 56, 36), (56, 34, 20)),
            (0, 1): ((244, 246, 248), (214, 220, 224)),
            (1, 1): ((238, 192, 160), (204, 156, 126)),
            (2, 1): ((54, 144, 134), (34, 102, 94)),
            (7, 2): ((238, 192, 160), (204, 156, 126)),
            (3, 2): ((48, 126, 118), (28, 86, 80)),
        },
    )
    ck.swap_character_texture(tex, "art07_medic_mat")
    m_hair = ah.srgb_mat("a07_hair", (36, 34, 38), roughness=0.76)
    m_white = ah.srgb_mat("a07_white", (246, 248, 250), roughness=0.78)
    m_green = ah.srgb_mat("a07_green", (34, 178, 116), roughness=0.58)
    m_leath = ah.srgb_mat("a07_leath", (118, 74, 42), roughness=0.80)
    m_potion = ah.srgb_mat("a07_vial", (76, 232, 134), roughness=0.14, emission_strength=0.7)

    hb = ck.measure_head_rest(bpy.data.objects["Barbarian_Head"])
    h = ah.add_hair_cap_and_back("MedHair", hb, m_hair, back_len=0.40, back_w=1.10, side_locks=False)
    for i, (sx, sz, tilt) in enumerate(((-0.20, 0.14, -0.3), (0.0, 0.18, 0.0), (0.20, 0.14, 0.3))):
        h.append(ck.add_cone(f"MedSp_{i}", 0.11, 0.02, 0.24, 6, (sx, -0.06, hb["zmax"] + sz - 0.06), rot=(math.radians(-22), tilt, 0), mat=m_hair))
    h.append(ck.add_sphere("MedStubble", 0.24, (0, hb["nose_y"] + 0.14, hb["zmin"] + 0.10), (1.16, 0.54, 0.44), mat=m_hair))
    ah.bind_hair_back(h, "Medic_Head", arm, "head")

    c = [
        ck.add_box("MedCoatTail", (0.76, 0.62, 0.42), (0, 0.04, 0.68), mat=m_white, bevel=0.04),
        # Bold green cross (+) proud of chest front (offset >= 0.03m)
        ck.add_box("MedCrossV", (0.062, 0.035, 0.20), (0.18, -0.44, 0.98), mat=m_green),
        ck.add_box("MedCrossH", (0.18, 0.035, 0.062), (0.18, -0.44, 0.98), mat=m_green),
        ck.add_box("MedStrap", (0.09, 0.05, 0.68), (-0.18, -0.41, 0.94), rot=(0, math.radians(-24), 0), mat=m_leath, bevel=0.012),
        ck.add_sphere("MedVial", 0.068, (-0.36, -0.26, 0.62), (0.85, 0.85, 1.35), mat=m_potion),
    ]
    ah.bind_hair_back(c, "Medic_Coat", arm, "chest")
    ah.bind_hair_back(ah.build_firstaid_box_left(ah.hand_anchor("l", "broad_male"), m_white, m_green, m_leath), "Medic_Box", arm, "handslot.l")
    out = OUT / "char_07_village_medic.glb"
    ck.finalize_and_export_character(arm, out, (1.06, 1.06, 1.04))
    return out


def build_08_guru_goblin_elder():
    arm = _load("Mage.glb", {"Mage_Head", "Mage_Body", "Mage_ArmLeft", "Mage_ArmRight", "Mage_LegLeft", "Mage_LegRight", "Mage_Cape"}, "goblin")
    tex = ck.recolor_kaykit_atlas(
        ck.KAYKIT_TEXS / "mage_texture.png", ck.CHAR_TEX_DIR / "art08_guru_elder.png",
        {
            (0, 0): ((126, 174, 68), (86, 128, 42)),
            (1, 0): ((238, 236, 228), (196, 194, 184)),
            (0, 1): ((42, 108, 114), (24, 68, 74)),
            (1, 1): ((186, 98, 58), (132, 62, 34)),
            (2, 1): ((48, 92, 98), (28, 56, 62)),
            (4, 0): ((228, 182, 74), (168, 126, 40)),
            (5, 0): ((188, 94, 52), (128, 58, 28)),
            (3, 0): ((178, 78, 242), (112, 36, 178)),
            (3, 2): ((88, 56, 36), (52, 32, 20)),
        },
    )
    ck.swap_character_texture(tex, "art08_guru_mat")
    m_skin = ah.srgb_mat("a08_skin", (122, 168, 64), roughness=0.78)
    m_white = ah.srgb_mat("a08_white", (242, 240, 234), roughness=0.86)
    m_teal = ah.srgb_mat("a08_teal", (38, 94, 100), roughness=0.82)
    m_terra = ah.srgb_mat("a08_terra", (196, 92, 48), roughness=0.80)
    m_bone = ah.srgb_mat("a08_bone", (236, 228, 208), roughness=0.58)
    m_purp = ah.srgb_mat("a08_purp", (196, 84, 255), roughness=0.14, emission_strength=1.3)
    m_wood = ah.srgb_mat("a08_wood", (112, 74, 42), roughness=0.78)

    hb = ck.measure_head_rest(bpy.data.objects["Mage_Head"])
    h = ah.add_goblin_ears("Guru", hb, m_skin, length=0.48)
    h.extend(ah.add_full_beard("GuruBeard", hb, m_white, length=0.54, width=1.10))
    for side in (-1, 1):
        h.append(ck.add_box(f"GuruBrow_{side}", (0.20, 0.08, 0.07), (side * 0.16, hb["ymin"] - 0.02, hb["cz"] + 0.14),
                            rot=(0, math.radians(-side * 16), 0), mat=m_white, bevel=0.015))
    # Tilted dark-teal shaman witch hat adorned with skulls & colorful feathers
    h.extend([
        ck.add_cone("GuruBrim", 0.72, 0.42, 0.12, 12, (0, 0.02, hb["zmax"] - 0.12), rot=(math.radians(-6), 0.08, 0), mat=m_teal),
        ck.add_cone("GuruHatTop", 0.42, 0.08, 0.68, 10, (0.04, 0.08, hb["zmax"] + 0.24), rot=(math.radians(-16), 0.16, 0), mat=m_teal),
        ck.add_torus("GuruHatBand", 0.41, 0.045, (0.0, 0.03, hb["zmax"] - 0.02), rot=(math.radians(-6), 0.08, 0), mat=m_terra),
        ck.add_sphere("GuruHatSkull", 0.095, (0.0, -0.41, hb["zmax"] - 0.02), mat=m_bone),
        ck.add_cone("GuruFea1", 0.08, 0.015, 0.48, 5, (0.34, 0.08, hb["zmax"] + 0.26), rot=(0, math.radians(32), 0), scale=(0.4, 1.0, 1.0), mat=m_terra),
        ck.add_cone("GuruFea2", 0.07, 0.015, 0.42, 5, (0.22, 0.12, hb["zmax"] + 0.34), rot=(0, math.radians(16), 0), scale=(0.4, 1.0, 1.0), mat=m_white),
        ck.add_cone("GuruFea3", 0.07, 0.015, 0.44, 5, (-0.30, 0.10, hb["zmax"] + 0.24), rot=(0, math.radians(-30), 0), scale=(0.4, 1.0, 1.0), mat=m_teal),
    ])
    ah.bind_hair_back(h, "Guru_HeadHat", arm, "head")

    c = []
    for i in range(9):
        ang = math.radians(-68 + i * 17)
        c.append(ck.add_sphere(f"GBead_{i}", 0.052, (math.sin(ang) * 0.30, -0.32 - math.cos(ang) * 0.08, 1.04 - math.cos(ang) * 0.20), mat=m_terra if i % 2 == 0 else m_bone))
    ah.bind_hair_back(c, "Guru_Beads", arm, "chest")

    def skull_head(pos):
        tx, ty, tz = pos
        return [
            ck.add_sphere("StPurpGem", 0.095, (tx, ty, tz), mat=m_purp),
            ck.add_sphere("StSkull", 0.14, (tx + 0.20, ty, tz), (1.05, 0.96, 1.0), mat=m_bone),
            ck.add_sphere("StEyeL", 0.036, (tx + 0.22, ty - 0.11, tz - 0.05), mat=m_purp),
            ck.add_sphere("StEyeR", 0.036, (tx + 0.22, ty - 0.11, tz + 0.05), mat=m_purp),
        ]
    ah.bind_hair_back(ah.build_staff_right(ah.hand_anchor("r", "goblin"), m_wood, skull_head, top_len=0.98, bot_len=0.50), "Guru_Staff", arm, "handslot.r")
    out = OUT / "char_08_guru_goblin_elder.glb"
    ck.finalize_and_export_character(arm, out, (0.84, 0.84, 0.82))
    return out


def main():
    g = [
        build_01_wolf_archer(),
        build_02_dwarf_smith(),
        build_03_fio_fox_merchant(),
        build_04_village_chief_ram(),
        build_05_goblin_spearman(),
        build_06_sisi_arachne_compact(),
        build_07_village_medic(),
        build_08_guru_goblin_elder(),
    ]
    specs = [
        (g[0], "#1 Wolf Archer", -7.0, "Idle_Rig", ()),
        (g[1], "#2 Dwarf Smith", -5.0, "Idle_Rig", ()),
        (g[2], "#3 Fio Fox", -3.0, "Idle_Rig", ()),
        (g[3], "#4 Chief Ram", -1.0, "Idle_Rig", ()),
        (g[4], "#5 Goblin Spear", 1.0, "Idle_Rig", ()),
        (g[5], "#6 Sisi Compact", 3.1, "Idle_Rig", ()),
        (g[6], "#7 Village Medic", 5.2, "Idle_Rig", ()),
        (g[7], "#8 Guru Elder", 7.2, "Idle_Rig", ()),
    ]
    closeups = [
        (ah.TMP_DIR / "19a_chars_01_04.png", [
            (g[0], "#1 Wolf Archer", -3.3, "Idle_Rig", ()),
            (g[1], "#2 Dwarf Smith", -1.1, "Idle_Rig", ()),
            (g[2], "#3 Fio Fox Merchant", 1.1, "Idle_Rig", ()),
            (g[3], "#4 Village Chief Ram", 3.3, "Idle_Rig", ()),
        ], "Wave 5 Set 1 Closeup: #1-#4"),
        (ah.TMP_DIR / "19b_chars_05_08.png", [
            (g[4], "#5 Goblin Spearman", -3.4, "Idle_Rig", ()),
            (g[5], "#6 Sisi Arachne", -1.1, "Idle_Rig", ()),
            (g[6], "#7 Village Medic", 1.2, "Idle_Rig", ()),
            (g[7], "#8 Guru Goblin Elder", 3.4, "Idle_Rig", ()),
        ], "Wave 5 Set 1 Closeup: #5-#8"),
    ]
    ah.render_art_char_pack(
        specs, BLEND, PREV, closeups,
        "Wave 5 Set 1 — 8 Art-Matched KayKit 3D Characters (Image 1)",
        "All preserve full 76 KayKit animations | Linear-RGB AgX materials | Verified REST->IDLE handslot props",
    )


if __name__ == "__main__":
    main()
