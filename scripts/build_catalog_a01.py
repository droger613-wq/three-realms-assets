"""Build Catalog A01 — 10 Villager Occupation KayKit-Style 3D Characters (LITE: 3 core anims!):
Matched to 角色圖鑑240.zip -> A01_村民職業1.webp (left to right):
01. a01_01_farmer_f.glb      (農夫 — straw sunhat w/ wheat & blue ribbon, olive overalls, hoe, wheat sheaf)
02. a01_02_fisherman_m.glb   (漁夫 — navy beanie, teal hair, striped shirt, yellow boots, net & fish basket)
03. a01_03_hunter_m.glb      (獵人 — auburn spiky hair, fur-collar green cloak, quiver, recurve bow)
04. a01_04_lumberjack_m.glb  (樵夫 — ginger hair & V-beard, red flannel shirt, leather apron, axe & log bundle)
05. a01_05_miner_m.glb       (礦工 — miner helmet w/ glowing headlamp, overalls, pickaxe, purple-crystal sack)
06. a01_06_shepherd_f.glb    (牧羊人 — blonde wavy hair, cream hooded cloak, shepherd's crook & tiny lamb!)
07. a01_07_beekeeper_f.glb   (養蜂人 — wide straw hat w/ mesh veil, yellow jacket, beehive, honey jar & bees!)
08. a01_08_gardener_f.glb    (園丁 — leafy vine hair crown, green apron, watering can, shears & flower pot)
09. a01_09_baker_m.glb       (麵包師 — puffy white toque hat, red scarf, white apron, golden bread basket)
10. a01_10_chef_m.glb        (廚師 — black hair, tall chef hat, double-breasted coat, ladle & silver soup pot)
Exports lite GLBs (Idle_Rig / Walking_A_Rig / 1H_Melee_Attack_Chop_Rig) to models/catalog_a01/.
Saves compact blend/catalog_a01.blend, previews/25_catalog_a01_all_10_25d.png, and previews/26_catalog_a01_thumbnails.png.
"""
import math
from pathlib import Path
import sys

import bpy

BASE_DIR = Path(__file__).resolve().parent.parent
sys.path.insert(0, str(BASE_DIR / "scripts"))
import char_kitbash_utils as ck
import art_char_helpers as ah

OUT = BASE_DIR / "models" / "catalog_a01"
BLEND = BASE_DIR / "blend" / "catalog_a01.blend"
PREV_LINEUP = BASE_DIR / "previews" / "25_catalog_a01_all_10_25d.png"
PREV_THUMBS = BASE_DIR / "previews" / "26_catalog_a01_thumbnails.png"
OUT.mkdir(parents=True, exist_ok=True)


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


def _export(arm, fname, arm_scale):
    out = OUT / fname
    ah.finalize_and_export_character_lite(arm, out, arm_scale)
    return out


def build_01_farmer():
    arm = _load("Rogue.glb", {"Rogue_Head", "Rogue_Body", "Rogue_ArmLeft", "Rogue_ArmRight", "Rogue_LegLeft", "Rogue_LegRight"}, "slim_female")
    tex = ck.recolor_kaykit_atlas(
        ck.KAYKIT_TEXS / "rogue_texture.png", ck.CHAR_TEX_DIR / "a01_01_farmer.png",
        {
            (0, 0): ((248, 214, 186), (218, 178, 148)),
            (1, 0): ((156, 98, 52), (112, 66, 32)),
            (0, 1): ((92, 134, 66), (58, 92, 38)),
            (1, 1): ((246, 240, 224), (214, 204, 184)),
            (5, 2): ((246, 212, 184), (216, 176, 146)),
            (6, 0): ((124, 82, 46), (82, 50, 26)),
            (3, 2): ((96, 62, 36), (62, 38, 22)),
        },
    )
    ck.swap_character_texture(tex, "a01_01_mat")
    m_hair = ah.srgb_mat("a01_01_hair", (152, 94, 48), roughness=0.68)
    m_straw = ah.srgb_mat("a01_01_straw", (234, 196, 102), roughness=0.84)
    m_blue = ah.srgb_mat("a01_01_blue", (68, 128, 196), roughness=0.76)
    m_green = ah.srgb_mat("a01_01_green", (86, 132, 62), roughness=0.82)
    m_wood = ah.srgb_mat("a01_01_wood", (134, 86, 44), roughness=0.76)
    m_iron = ah.srgb_mat("a01_01_iron", (138, 144, 156), roughness=0.34, metallic=0.84)
    m_wheat = ah.srgb_mat("a01_01_wheat", (242, 202, 78), roughness=0.80)

    hb = ck.measure_head_rest(bpy.data.objects["Rogue_Head"])
    h = ah.add_hair_cap_and_back("FrmH", hb, m_hair, back_len=0.44, back_w=1.08, side_locks=False)
    for side in (-1, 1):
        h.append(ck.add_sphere(f"FrmPig_{side}", 0.14, (side * 0.42, 0.04, hb["cz"] - 0.12), (0.85, 0.85, 1.45), mat=m_hair))
    h.extend([
        ck.add_cone("FrmHatBrim", 0.78, 0.44, 0.09, 14, (0, 0.0, hb["zmax"] - 0.08), mat=m_straw),
        ck.add_cone("FrmHatTop", 0.42, 0.34, 0.28, 12, (0, 0.0, hb["zmax"] + 0.08), mat=m_straw),
        ck.add_torus("FrmBand", 0.42, 0.036, (0, 0.0, hb["zmax"] - 0.02), mat=m_blue),
        ck.add_cone("FrmWheat1", 0.045, 0.015, 0.34, 5, (0.36, -0.14, hb["zmax"] + 0.12), rot=(0, math.radians(38), 0), mat=m_wheat),
    ])
    ah.bind_hair_back(h, "Farmer_HeadHat", arm, "head")
    ah.bind_hair_back([ck.add_box("FrmApron", (0.48, 0.08, 0.56), (0, -0.32, 0.66), mat=m_green, bevel=0.02)], "Farmer_Apron", arm, "chest")

    hx, hy, hz = ah.hand_anchor("r", "slim_female")
    hoe = [
        ck.add_cone("HoeShaft", 0.026, 0.028, 1.24, 7, (hx + 0.28, hy - 0.08, hz), rot=(math.radians(8), math.radians(90), 0), mat=m_wood),
        ck.add_box("HoeBlade", (0.08, 0.24, 0.20), (hx + 0.88, hy - 0.22, hz), mat=m_iron, bevel=0.012),
    ]
    ah.bind_hair_back(hoe, "Farmer_Hoe", arm, "handslot.r")

    lx, ly, lz = ah.hand_anchor("l", "slim_female")
    sheaf = [
        ck.add_cone("SheafTop", 0.16, 0.07, 0.36, 8, (lx - 0.16, ly - 0.08, lz + 0.08), rot=(0, math.radians(-78), 0), mat=m_wheat),
        ck.add_cone("SheafBot", 0.07, 0.14, 0.28, 8, (lx + 0.14, ly - 0.08, lz + 0.08), rot=(0, math.radians(-78), 0), mat=m_wheat),
        ck.add_torus("SheafTie", 0.078, 0.018, (lx, ly - 0.08, lz + 0.08), rot=(0, math.radians(90), 0), mat=m_wood),
    ]
    ah.bind_hair_back(sheaf, "Farmer_Wheat", arm, "handslot.l")
    return _export(arm, "a01_01_farmer_f.glb", (0.93, 0.93, 0.94))


def build_02_fisherman():
    arm = _load("Rogue.glb", {"Rogue_Head", "Rogue_Body", "Rogue_ArmLeft", "Rogue_ArmRight", "Rogue_LegLeft", "Rogue_LegRight"}, "broad_male")
    tex = ck.recolor_kaykit_atlas(
        ck.KAYKIT_TEXS / "rogue_texture.png", ck.CHAR_TEX_DIR / "a01_02_fisherman.png",
        {
            (0, 0): ((238, 192, 156), (206, 158, 124)),
            (1, 0): ((42, 128, 146), (24, 82, 98)),
            (0, 1): ((48, 82, 108), (28, 52, 72)),
            (1, 1): ((232, 234, 228), (192, 196, 188)),
            (5, 2): ((236, 190, 154), (204, 156, 122)),
            (6, 0): ((116, 76, 44), (78, 48, 26)),
            (3, 2): ((232, 188, 52), (186, 142, 28)),
        },
    )
    ck.swap_character_texture(tex, "a01_02_mat")
    m_hair = ah.srgb_mat("a01_02_hair", (40, 134, 152), roughness=0.68)
    m_navy = ah.srgb_mat("a01_02_navy", (38, 58, 86), roughness=0.84)
    m_net = ah.srgb_mat("a01_02_net", (196, 174, 132), roughness=0.88)
    m_bask = ah.srgb_mat("a01_02_bask", (166, 114, 62), roughness=0.82)
    m_fish = ah.srgb_mat("a01_02_fish", (112, 168, 212), roughness=0.35, metallic=0.35)

    hb = ck.measure_head_rest(bpy.data.objects["Rogue_Head"])
    h = ah.add_hair_cap_and_back("FshH", hb, m_hair, back_len=0.38, back_w=1.08, side_locks=False)
    h.extend([
        ck.add_sphere("FshBeanie", 0.49, (0, 0.04, hb["zmax"] - 0.12), (1.04, 1.06, 0.62), mat=m_navy),
        ck.add_torus("FshCuff", 0.47, 0.068, (0, 0.02, hb["zmax"] - 0.24), mat=m_navy),
    ])
    ah.bind_hair_back(h, "Fisher_Beanie", arm, "head")
    ah.bind_hair_back([ck.add_torus("FshNet", 0.34, 0.075, (-0.18, 0.34, 0.92), rot=(math.radians(82), math.radians(24), 0), mat=m_net)], "Fisher_Net", arm, "chest")

    lx, ly, lz = ah.hand_anchor("l", "broad_male")
    bask = [
        ck.add_torus("BaskHdl", 0.15, 0.022, (lx + 0.06, ly, lz + 0.04), rot=(math.radians(90), 0, 0), mat=m_bask),
        ck.add_cone("BaskBody", 0.18, 0.22, 0.28, 10, (lx + 0.26, ly, lz + 0.04), rot=(0, math.radians(90), 0), mat=m_bask),
        ck.add_sphere("Fish1", 0.08, (lx + 0.14, ly - 0.06, lz + 0.08), (1.4, 0.65, 0.7), mat=m_fish),
        ck.add_sphere("Fish2", 0.08, (lx + 0.14, ly + 0.06, lz + 0.04), (1.4, 0.65, 0.7), mat=m_fish),
    ]
    ah.bind_hair_back(bask, "Fisher_Basket", arm, "handslot.l")
    return _export(arm, "a01_02_fisherman_m.glb", (0.96, 0.96, 0.92))


def build_03_hunter():
    arm = _load("Rogue.glb", {"Rogue_Head", "Rogue_Body", "Rogue_ArmLeft", "Rogue_ArmRight", "Rogue_LegLeft", "Rogue_LegRight", "Rogue_Cape"}, "broad_male")
    tex = ck.recolor_kaykit_atlas(
        ck.KAYKIT_TEXS / "rogue_texture.png", ck.CHAR_TEX_DIR / "a01_03_hunter.png",
        {
            (0, 0): ((242, 198, 166), (212, 166, 134)),
            (1, 0): ((134, 66, 36), (92, 42, 22)),
            (0, 1): ((64, 96, 52), (38, 62, 32)),
            (1, 1): ((54, 84, 44), (32, 54, 26)),
            (5, 2): ((112, 74, 44), (74, 46, 26)),
            (6, 0): ((112, 72, 40), (74, 46, 24)),
            (3, 2): ((86, 56, 34), (54, 34, 20)),
        },
    )
    ck.swap_character_texture(tex, "a01_03_mat")
    m_hair = ah.srgb_mat("a01_03_hair", (134, 64, 34), roughness=0.68)
    m_fur = ah.srgb_mat("a01_03_fur", (196, 168, 128), roughness=0.88)
    m_wood = ah.srgb_mat("a01_03_wood", (128, 78, 38), roughness=0.74)
    m_leath = ah.srgb_mat("a01_03_leath", (104, 64, 36), roughness=0.82)
    m_str = ah.srgb_mat("a01_03_str", (232, 224, 206), roughness=0.76)

    hb = ck.measure_head_rest(bpy.data.objects["Rogue_Head"])
    h = ah.add_hair_cap_and_back("HntH", hb, m_hair, back_len=0.46, back_w=1.12, side_locks=False)
    for i, (sx, sz, tilt) in enumerate(((-0.22, 0.14, -0.4), (0.0, 0.18, 0.0), (0.22, 0.14, 0.4))):
        h.append(ck.add_cone(f"HntSp_{i}", 0.13, 0.02, 0.28, 6, (sx, -0.04, hb["zmax"] + sz - 0.06), rot=(math.radians(-18), tilt, 0), mat=m_hair))
    ah.bind_hair_back(h, "Hunter_Hair", arm, "head")

    c = ah.build_quiver_back((-0.14, 0.36, 0.94), m_leath, m_wood, m_fur)
    c.append(ck.add_torus("HntFur", 0.36, 0.095, (0, 0.02, 1.18), scale=(1.12, 1.04, 0.85), mat=m_fur))
    ah.bind_hair_back(c, "Hunter_Gear", arm, "chest")
    ah.bind_hair_back(ah.build_bow_left(ah.hand_anchor("l", "broad_male"), m_wood, m_str, m_leath, span=0.48), "Hunter_Bow", arm, "handslot.l")
    return _export(arm, "a01_03_hunter_m.glb", (1.00, 1.00, 1.00))


def build_04_lumberjack():
    arm = _load("Barbarian.glb", {"Barbarian_Head", "Barbarian_Body", "Barbarian_ArmLeft", "Barbarian_ArmRight", "Barbarian_LegLeft", "Barbarian_LegRight"}, "stout_dwarf")
    tex = ck.recolor_kaykit_atlas(
        ck.KAYKIT_TEXS / "barbarian_texture.png", ck.CHAR_TEX_DIR / "a01_04_lumberjack.png",
        {
            (0, 0): ((238, 186, 152), (206, 152, 118)),
            (1, 0): ((202, 82, 30), (150, 50, 18)),
            (2, 0): ((36, 26, 20), (20, 14, 12)),
            (3, 0): ((166, 170, 178), (112, 116, 124)),
            (6, 0): ((118, 72, 38), (78, 46, 22)),
            (7, 0): ((76, 46, 28), (48, 28, 16)),
            (0, 1): ((182, 46, 38), (124, 24, 20)),
            (1, 1): ((236, 184, 150), (204, 150, 116)),
            (2, 1): ((106, 62, 34), (68, 38, 20)),
            (7, 2): ((236, 184, 150), (204, 150, 116)),
            (3, 2): ((58, 66, 52), (36, 42, 32)),
        },
    )
    ck.swap_character_texture(tex, "a01_04_mat")
    m_hair = ah.srgb_mat("a01_04_hair", (202, 80, 28), roughness=0.72)
    m_leath = ah.srgb_mat("a01_04_leath", (104, 62, 34), roughness=0.82)
    m_wood = ah.srgb_mat("a01_04_wood", (128, 82, 44), roughness=0.78)
    m_iron = ah.srgb_mat("a01_04_iron", (152, 158, 168), roughness=0.30, metallic=0.86)
    m_bark = ah.srgb_mat("a01_04_bark", (96, 62, 36), roughness=0.86)
    m_cut = ah.srgb_mat("a01_04_cut", (218, 184, 128), roughness=0.80)

    hb = ck.measure_head_rest(bpy.data.objects["Barbarian_Head"])
    h = ah.add_hair_cap_and_back("LmbH", hb, m_hair, back_len=0.44, back_w=1.18, side_locks=False)
    h.extend(ah.add_full_beard("LmbBeard", hb, m_hair, length=0.46, width=1.18))
    ah.bind_hair_back(h, "Lumber_Head", arm, "head")

    c = [
        ck.add_box("LmbApron", (0.64, 0.10, 0.62), (0, -0.42, 0.64), mat=m_leath, bevel=0.025),
        # Log bundle tucked neatly on left hip
        ck.add_cone("Log1", 0.085, 0.085, 0.44, 8, (0.44, -0.10, 0.66), rot=(math.radians(90), 0, 0), mat=m_bark),
        ck.add_cone("Log2", 0.085, 0.085, 0.44, 8, (0.34, -0.10, 0.78), rot=(math.radians(90), 0, 0), mat=m_bark),
        ck.add_sphere("LogEnd1", 0.080, (0.44, -0.32, 0.66), (1.0, 0.25, 1.0), mat=m_cut),
        ck.add_sphere("LogEnd2", 0.080, (0.34, -0.32, 0.78), (1.0, 0.25, 1.0), mat=m_cut),
    ]
    ah.bind_hair_back(c, "Lumber_ApronLogs", arm, "chest")
    ah.bind_hair_back(ah.build_battleaxe_right(ah.hand_anchor("r", "stout_dwarf"), m_wood, m_iron, m_leath), "Lumber_Axe", arm, "handslot.r")
    return _export(arm, "a01_04_lumberjack_m.glb", (1.12, 1.12, 0.88))


def build_05_miner():
    arm = _load("Barbarian.glb", {"Barbarian_Head", "Barbarian_Body", "Barbarian_ArmLeft", "Barbarian_ArmRight", "Barbarian_LegLeft", "Barbarian_LegRight"}, "broad_male")
    tex = ck.recolor_kaykit_atlas(
        ck.KAYKIT_TEXS / "barbarian_texture.png", ck.CHAR_TEX_DIR / "a01_05_miner.png",
        {
            (0, 0): ((238, 190, 154), (206, 156, 120)),
            (1, 0): ((124, 72, 38), (82, 46, 24)),
            (2, 0): ((36, 26, 20), (20, 14, 12)),
            (3, 0): ((166, 170, 178), (108, 114, 124)),
            (6, 0): ((116, 74, 42), (76, 46, 24)),
            (7, 0): ((76, 52, 34), (48, 32, 20)),
            (0, 1): ((88, 96, 108), (56, 62, 72)),
            (1, 1): ((236, 188, 152), (204, 154, 118)),
            (2, 1): ((116, 76, 44), (78, 48, 26)),
            (7, 2): ((236, 188, 152), (204, 154, 118)),
            (3, 2): ((72, 62, 54), (46, 38, 32)),
        },
    )
    ck.swap_character_texture(tex, "a01_05_mat")
    m_helm = ah.srgb_mat("a01_05_helm", (142, 92, 48), roughness=0.48)
    m_lamp = ah.srgb_mat("a01_05_lamp", (255, 232, 96), roughness=0.10, emission_strength=2.2)
    m_iron = ah.srgb_mat("a01_05_iron", (144, 152, 166), roughness=0.30, metallic=0.88)
    m_wood = ah.srgb_mat("a01_05_wood", (124, 78, 42), roughness=0.76)
    m_sack = ah.srgb_mat("a01_05_sack", (154, 134, 102), roughness=0.86)
    m_cry = ah.srgb_mat("a01_05_cry", (184, 96, 242), roughness=0.14, emission_strength=1.2)

    hb = ck.measure_head_rest(bpy.data.objects["Barbarian_Head"])
    h = [
        ck.add_sphere("MinDome", 0.50, (0, 0.02, hb["zmax"] - 0.14), (1.06, 1.08, 0.68), mat=m_helm),
        ck.add_torus("MinBrim", 0.49, 0.048, (0, 0.02, hb["zmax"] - 0.25), scale=(1.08, 1.12, 0.65), mat=m_helm),
        ck.add_cone("MinLampRim", 0.11, 0.11, 0.10, 10, (0, hb["ymin"] - 0.05, hb["zmax"] - 0.08), rot=(math.radians(90), 0, 0), mat=m_iron),
        ck.add_sphere("MinLamp", 0.082, (0, hb["ymin"] - 0.10, hb["zmax"] - 0.08), mat=m_lamp),
    ]
    ah.bind_hair_back(h, "Miner_Helmet", arm, "head")

    hx, hy, hz = ah.hand_anchor("r", "broad_male")
    pick = [
        ck.add_cone("PickShaft", 0.032, 0.034, 1.02, 7, (hx + 0.18, hy - 0.18, hz), rot=(math.radians(48), math.radians(90), 0), mat=m_wood),
        ck.add_cone("PickL", 0.068, 0.010, 0.34, 5, (hx + 0.44, hy - 0.36, hz - 0.16), rot=(math.radians(90), 0, math.radians(-20)), mat=m_iron),
        ck.add_cone("PickR", 0.068, 0.010, 0.34, 5, (hx + 0.44, hy - 0.36, hz + 0.16), rot=(math.radians(-90), 0, math.radians(20)), mat=m_iron),
    ]
    ah.bind_hair_back(pick, "Miner_Pickaxe", arm, "handslot.r")

    lx, ly, lz = ah.hand_anchor("l", "broad_male")
    sack = [
        ck.add_sphere("OreSack", 0.24, (lx + 0.18, ly, lz + 0.04), (1.15, 0.92, 0.95), mat=m_sack),
        ck.add_cone("OreCry1", 0.07, 0.012, 0.20, 5, (lx + 0.02, ly - 0.06, lz + 0.10), rot=(0, math.radians(-68), 0), mat=m_cry),
        ck.add_cone("OreCry2", 0.065, 0.012, 0.18, 5, (lx + 0.04, ly + 0.08, lz + 0.06), rot=(0, math.radians(-78), 0.2), mat=m_cry),
    ]
    ah.bind_hair_back(sack, "Miner_OreSack", arm, "handslot.l")
    return _export(arm, "a01_05_miner_m.glb", (0.98, 0.98, 0.96))


def build_06_shepherd():
    arm = _load("Mage.glb", {"Mage_Head", "Mage_Body", "Mage_ArmLeft", "Mage_ArmRight", "Mage_LegLeft", "Mage_LegRight", "Mage_Cape"}, "slim_female")
    tex = ck.recolor_kaykit_atlas(
        ck.KAYKIT_TEXS / "mage_texture.png", ck.CHAR_TEX_DIR / "a01_06_shepherd.png",
        {
            (0, 0): ((250, 222, 198), (224, 192, 166)),
            (1, 0): ((228, 178, 96), (186, 134, 58)),
            (0, 1): ((242, 236, 222), (212, 202, 184)),
            (1, 1): ((66, 118, 68), (38, 76, 40)),
            (2, 1): ((236, 228, 210), (204, 194, 172)),
            (4, 0): ((186, 146, 86), (138, 102, 52)),
            (5, 0): ((216, 182, 112), (166, 132, 72)),
            (3, 0): ((66, 118, 68), (38, 76, 40)),
            (3, 2): ((106, 72, 44), (68, 44, 26)),
        },
    )
    ck.swap_character_texture(tex, "a01_06_mat")
    m_hair = ah.srgb_mat("a01_06_hair", (226, 174, 88), roughness=0.62)
    m_crm = ah.srgb_mat("a01_06_crm", (242, 234, 218), roughness=0.84)
    m_green = ah.srgb_mat("a01_06_green", (66, 122, 64), roughness=0.80)
    m_wood = ah.srgb_mat("a01_06_wood", (128, 78, 40), roughness=0.76)
    m_lamb = ah.srgb_mat("a01_06_lamb", (248, 244, 236), roughness=0.90)
    m_face = ah.srgb_mat("a01_06_lface", (166, 148, 136), roughness=0.78)
    m_gold = ah.srgb_mat("a01_06_gold", (236, 194, 72), roughness=0.26, metallic=0.84)

    hb = ck.measure_head_rest(bpy.data.objects["Mage_Head"])
    h = ah.add_hair_cap_and_back("ShpH", hb, m_hair, back_len=0.82, back_w=1.20)
    h.extend([
        ck.add_sphere("ShpHood", 0.50, (0, 0.08, hb["zmax"] - 0.14), (1.08, 1.12, 0.66), mat=m_crm),
        ck.add_cone("ShpLeaf", 0.068, 0.012, 0.18, 5, (0.36, -0.06, hb["zmax"] - 0.12), rot=(0, math.radians(48), 0), scale=(0.45, 1.0, 1.0), mat=m_green),
    ])
    ah.bind_hair_back(h, "Shepherd_Hood", arm, "head")

    c = [
        ck.add_torus("ShpScarf", 0.30, 0.075, (0, 0.0, 1.16), mat=m_green),
        # Cute mini lamb sitting right beside Shepherd's feet (bound to root/hips for compactness)
        ck.add_sphere("LambBody", 0.24, (0.72, -0.10, 0.28), (0.95, 1.25, 0.90), mat=m_lamb),
        ck.add_sphere("LambHead", 0.16, (0.72, -0.34, 0.42), mat=m_face),
        ck.add_sphere("LambWool", 0.14, (0.72, -0.30, 0.52), mat=m_lamb),
        ck.add_sphere("LambBell", 0.042, (0.72, -0.44, 0.28), mat=m_gold),
    ]
    for lx in (0.62, 0.82):
        for ly in (-0.22, 0.02):
            c.append(ck.add_cone(f"LambLeg_{lx}_{ly}", 0.042, 0.036, 0.20, 6, (lx, ly, 0.10), mat=m_face))
    ah.bind_hair_back(c, "Shepherd_ScarfLamb", arm, "chest")

    def crook_head(pos):
        tx, ty, tz = pos
        return ah.add_chain("Crook", [
            (tx, ty, tz, 0.036, m_wood),
            (tx + 0.18, ty - 0.04, tz, 0.034, m_wood),
            (tx + 0.24, ty - 0.18, tz, 0.032, m_wood),
            (tx + 0.10, ty - 0.26, tz, 0.028, m_wood),
        ], seg=7)
    ah.bind_hair_back(ah.build_staff_right(ah.hand_anchor("r", "slim_female"), m_wood, crook_head, top_len=0.92, bot_len=0.48), "Shepherd_Crook", arm, "handslot.r")
    return _export(arm, "a01_06_shepherd_f.glb", (0.94, 0.94, 0.96))


def build_07_beekeeper():
    arm = _load("Mage.glb", {"Mage_Head", "Mage_Body", "Mage_ArmLeft", "Mage_ArmRight", "Mage_LegLeft", "Mage_LegRight"}, "slim_female")
    tex = ck.recolor_kaykit_atlas(
        ck.KAYKIT_TEXS / "mage_texture.png", ck.CHAR_TEX_DIR / "a01_07_beekeeper.png",
        {
            (0, 0): ((222, 166, 128), (186, 132, 96)),
            (1, 0): ((166, 86, 38), (118, 56, 22)),
            (0, 1): ((238, 212, 122), (198, 168, 78)),
            (1, 1): ((182, 138, 86), (134, 96, 54)),
            (2, 1): ((234, 204, 112), (192, 158, 72)),
            (4, 0): ((138, 92, 48), (94, 60, 28)),
            (5, 0): ((242, 198, 72), (188, 146, 42)),
            (3, 0): ((242, 198, 72), (188, 146, 42)),
            (3, 2): ((98, 66, 38), (62, 40, 22)),
        },
    )
    ck.swap_character_texture(tex, "a01_07_mat")
    m_hair = ah.srgb_mat("a01_07_hair", (166, 84, 34), roughness=0.72)
    m_straw = ah.srgb_mat("a01_07_straw", (236, 202, 112), roughness=0.84)
    m_honey = ah.srgb_mat("a01_07_honey", (246, 182, 34), roughness=0.16, emission_strength=0.45)
    m_wood = ah.srgb_mat("a01_07_wood", (164, 114, 54), roughness=0.78)
    m_bee = ah.srgb_mat("a01_07_bee", (250, 208, 46), roughness=0.55)
    m_blk = ah.srgb_mat("a01_07_blk", (34, 28, 22), roughness=0.70)

    hb = ck.measure_head_rest(bpy.data.objects["Mage_Head"])
    h = ah.add_hair_cap_and_back("BeeH", hb, m_hair, back_len=0.50, back_w=1.18)
    h.extend([
        ck.add_cone("BeeBrim", 0.80, 0.44, 0.09, 14, (0, 0.0, hb["zmax"] - 0.06), mat=m_straw),
        ck.add_cone("BeeTop", 0.44, 0.34, 0.34, 12, (0, 0.0, hb["zmax"] + 0.14), mat=m_straw),
        # Cute hovering mini bees around brim!
        ck.add_sphere("Bee1", 0.06, (0.58, -0.22, hb["zmax"] + 0.24), (1.2, 0.8, 0.8), mat=m_bee),
        ck.add_sphere("Bee1S", 0.045, (0.58, -0.22, hb["zmax"] + 0.24), (0.5, 0.85, 0.85), mat=m_blk),
        ck.add_sphere("Bee2", 0.055, (-0.54, -0.18, hb["zmax"] + 0.18), (1.2, 0.8, 0.8), mat=m_bee),
    ])
    ah.bind_hair_back(h, "Bee_HeadHat", arm, "head")

    hx, hy, hz = ah.hand_anchor("r", "slim_female")
    ah.bind_hair_back([ck.add_box("HiveBox", (0.26, 0.26, 0.22), (hx + 0.18, hy - 0.06, hz), mat=m_wood, bevel=0.025)], "Bee_Hive", arm, "handslot.r")

    lx, ly, lz = ah.hand_anchor("l", "slim_female")
    jar = [
        ck.add_sphere("HoneyJar", 0.14, (lx + 0.16, ly - 0.04, lz + 0.04), (1.0, 1.0, 1.12), mat=m_honey),
        ck.add_cone("HoneyLid", 0.10, 0.10, 0.06, 10, (lx + 0.02, ly - 0.04, lz + 0.04), rot=(0, math.radians(90), 0), mat=m_wood),
    ]
    ah.bind_hair_back(jar, "Bee_HoneyJar", arm, "handslot.l")
    return _export(arm, "a01_07_beekeeper_f.glb", (0.94, 0.94, 0.94))


def build_08_gardener():
    arm = _load("Rogue.glb", {"Rogue_Head", "Rogue_Body", "Rogue_ArmLeft", "Rogue_ArmRight", "Rogue_LegLeft", "Rogue_LegRight"}, "slim_female")
    tex = ck.recolor_kaykit_atlas(
        ck.KAYKIT_TEXS / "rogue_texture.png", ck.CHAR_TEX_DIR / "a01_08_gardener.png",
        {
            (0, 0): ((248, 214, 186), (218, 178, 148)),
            (1, 0): ((108, 72, 46), (72, 46, 28)),
            (0, 1): ((88, 132, 62), (54, 88, 36)),
            (1, 1): ((246, 240, 224), (214, 204, 184)),
            (5, 2): ((246, 212, 184), (216, 176, 146)),
            (6, 0): ((118, 78, 44), (78, 48, 26)),
            (3, 2): ((94, 62, 36), (60, 38, 22)),
        },
    )
    ck.swap_character_texture(tex, "a01_08_mat")
    m_hair = ah.srgb_mat("a01_08_hair", (104, 68, 42), roughness=0.70)
    m_green = ah.srgb_mat("a01_08_green", (78, 134, 58), roughness=0.78)
    m_can = ah.srgb_mat("a01_08_can", (92, 148, 86), roughness=0.42, metallic=0.35)
    m_red = ah.srgb_mat("a01_08_red", (206, 62, 56), roughness=0.58)
    m_pot = ah.srgb_mat("a01_08_pot", (192, 102, 58), roughness=0.80)
    m_pink = ah.srgb_mat("a01_08_pink", (246, 118, 158), roughness=0.62)

    hb = ck.measure_head_rest(bpy.data.objects["Rogue_Head"])
    h = ah.add_hair_cap_and_back("GrdH", hb, m_hair, back_len=0.48, back_w=1.18)
    h.append(ck.add_torus("GrdVine", 0.45, 0.045, (0, -0.02, hb["zmax"] - 0.18), mat=m_green))
    for i in range(4):
        ang = math.radians(-54 + i * 36)
        h.append(ck.add_cone(f"GrdLeaf_{i}", 0.072, 0.012, 0.20, 5, (math.sin(ang) * 0.44, -math.cos(ang) * 0.36, hb["zmax"] - 0.08),
                             rot=(math.radians(-18), ang, 0), scale=(0.45, 1.0, 1.0), mat=m_green))
    ah.bind_hair_back(h, "Gardener_VineHair", arm, "head")

    c = [
        ck.add_box("GrdApron", (0.48, 0.08, 0.56), (0, -0.32, 0.66), mat=m_green, bevel=0.02),
        # Terracotta flower pot at feet
        ck.add_cone("Pot", 0.14, 0.18, 0.28, 9, (-0.64, -0.10, 0.14), mat=m_pot),
        ck.add_cone("Stem", 0.022, 0.018, 0.28, 6, (-0.64, -0.10, 0.40), mat=m_green),
        ck.add_sphere("Flower", 0.11, (-0.64, -0.10, 0.56), (1.0, 0.65, 1.0), mat=m_pink),
    ]
    ah.bind_hair_back(c, "Gardener_ApronPot", arm, "chest")

    hx, hy, hz = ah.hand_anchor("r", "slim_female")
    can = [
        ck.add_cone("CanBody", 0.14, 0.14, 0.26, 10, (hx + 0.16, hy - 0.06, hz), rot=(0, math.radians(90), 0), mat=m_can),
        ck.add_cone("CanSpout", 0.036, 0.055, 0.24, 7, (hx + 0.16, hy - 0.24, hz), rot=(math.radians(-68), 0, 0), mat=m_can),
    ]
    ah.bind_hair_back(can, "Gardener_Can", arm, "handslot.r")

    lx, ly, lz = ah.hand_anchor("l", "slim_female")
    ah.bind_hair_back([ck.add_box("Shears", (0.28, 0.08, 0.04), (lx - 0.08, ly - 0.08, lz), mat=m_red, bevel=0.01)], "Gardener_Shears", arm, "handslot.l")
    return _export(arm, "a01_08_gardener_f.glb", (0.92, 0.92, 0.92))


def build_09_baker():
    arm = _load("Barbarian.glb", {"Barbarian_Head", "Barbarian_Body", "Barbarian_ArmLeft", "Barbarian_ArmRight", "Barbarian_LegLeft", "Barbarian_LegRight"}, "stout_dwarf")
    tex = ck.recolor_kaykit_atlas(
        ck.KAYKIT_TEXS / "barbarian_texture.png", ck.CHAR_TEX_DIR / "a01_09_baker.png",
        {
            (0, 0): ((246, 206, 178), (218, 174, 146)),
            (1, 0): ((128, 74, 42), (86, 48, 24)),
            (2, 0): ((36, 26, 20), (20, 14, 12)),
            (3, 0): ((232, 224, 210), (186, 176, 160)),
            (6, 0): ((166, 114, 62), (118, 76, 38)),
            (7, 0): ((88, 56, 36), (56, 34, 20)),
            (0, 1): ((248, 244, 236), (218, 212, 202)),
            (1, 1): ((246, 204, 176), (216, 172, 144)),
            (2, 1): ((244, 240, 232), (212, 206, 196)),
            (7, 2): ((246, 204, 176), (216, 172, 144)),
            (3, 2): ((88, 66, 48), (56, 40, 28)),
        },
    )
    ck.swap_character_texture(tex, "a01_09_mat")
    m_hair = ah.srgb_mat("a01_09_hair", (128, 74, 40), roughness=0.72)
    m_white = ah.srgb_mat("a01_09_white", (250, 248, 242), roughness=0.80)
    m_red = ah.srgb_mat("a01_09_red", (202, 54, 46), roughness=0.80)
    m_bask = ah.srgb_mat("a01_09_bask", (174, 122, 66), roughness=0.82)
    m_bread = ah.srgb_mat("a01_09_bread", (214, 142, 54), roughness=0.74)

    hb = ck.measure_head_rest(bpy.data.objects["Barbarian_Head"])
    h = ah.add_hair_cap_and_back("BakH", hb, m_hair, back_len=0.40, back_w=1.18, side_locks=False)
    h.extend([
        ck.add_cone("BakBand", 0.38, 0.40, 0.24, 12, (0, 0.02, hb["zmax"] + 0.02), mat=m_white),
        ck.add_sphere("BakPuff", 0.44, (0, 0.02, hb["zmax"] + 0.26), (1.12, 1.08, 0.72), seg=12, ring=8, mat=m_white),
    ])
    ah.bind_hair_back(h, "Baker_Toque", arm, "head")

    c = [
        ck.add_torus("BakScarf", 0.36, 0.088, (0, 0.0, 1.18), mat=m_red),
        ck.add_box("BakApron", (0.62, 0.10, 0.62), (0, -0.42, 0.64), mat=m_white, bevel=0.02),
        # Woven bread basket overflowing w/ golden loaves held in front
        ck.add_cone("BrdBask", 0.28, 0.34, 0.22, 10, (0, -0.58, 0.72), mat=m_bask),
        ck.add_sphere("Loaf1", 0.15, (-0.12, -0.58, 0.86), (1.3, 0.88, 0.72), mat=m_bread),
        ck.add_sphere("Loaf2", 0.15, (0.12, -0.58, 0.88), (1.2, 0.92, 0.76), mat=m_bread),
    ]
    ah.bind_hair_back(c, "Baker_BreadBasket", arm, "chest")
    return _export(arm, "a01_09_baker_m.glb", (1.12, 1.12, 0.94))


def build_10_chef():
    arm = _load("Barbarian.glb", {"Barbarian_Head", "Barbarian_Body", "Barbarian_ArmLeft", "Barbarian_ArmRight", "Barbarian_LegLeft", "Barbarian_LegRight"}, "broad_male")
    tex = ck.recolor_kaykit_atlas(
        ck.KAYKIT_TEXS / "barbarian_texture.png", ck.CHAR_TEX_DIR / "a01_10_chef.png",
        {
            (0, 0): ((242, 198, 166), (212, 166, 134)),
            (1, 0): ((36, 34, 38), (18, 16, 20)),
            (2, 0): ((32, 24, 20), (18, 14, 12)),
            (3, 0): ((212, 218, 226), (160, 168, 178)),
            (6, 0): ((112, 74, 42), (74, 46, 24)),
            (7, 0): ((66, 48, 36), (40, 28, 20)),
            (0, 1): ((248, 248, 248), (218, 220, 224)),
            (1, 1): ((242, 196, 164), (210, 164, 132)),
            (2, 1): ((246, 246, 246), (214, 216, 220)),
            (7, 2): ((242, 196, 164), (210, 164, 132)),
            (3, 2): ((54, 52, 58), (34, 32, 36)),
        },
    )
    ck.swap_character_texture(tex, "a01_10_mat")
    m_hair = ah.srgb_mat("a01_10_hair", (34, 32, 36), roughness=0.72)
    m_white = ah.srgb_mat("a01_10_white", (250, 250, 252), roughness=0.78)
    m_red = ah.srgb_mat("a01_10_red", (198, 44, 38), roughness=0.80)
    m_steel = ah.srgb_mat("a01_10_steel", (198, 204, 214), roughness=0.26, metallic=0.88)
    m_wood = ah.srgb_mat("a01_10_wood", (134, 86, 44), roughness=0.74)

    hb = ck.measure_head_rest(bpy.data.objects["Barbarian_Head"])
    h = ah.add_hair_cap_and_back("ChfH", hb, m_hair, back_len=0.40, back_w=1.12, side_locks=False)
    h.extend([
        ck.add_cone("ChfBand", 0.36, 0.38, 0.32, 12, (0, 0.02, hb["zmax"] + 0.06), mat=m_white),
        ck.add_sphere("ChfPuff", 0.42, (0, 0.02, hb["zmax"] + 0.34), (1.12, 1.08, 0.72), seg=12, ring=8, mat=m_white),
    ])
    ah.bind_hair_back(h, "Chef_Hat", arm, "head")

    c = [
        ck.add_torus("ChfScarf", 0.38, 0.088, (0, 0.0, 1.18), mat=m_red),
        ck.add_box("ChfApron", (0.66, 0.10, 0.64), (0, -0.42, 0.64), mat=m_white, bevel=0.02),
        # Big silver soup pot carried cleanly on right-front side
        ck.add_cone("PotBody", 0.24, 0.24, 0.34, 12, (0.44, -0.34, 0.72), mat=m_steel),
        ck.add_torus("PotRim", 0.25, 0.024, (0.44, -0.34, 0.89), mat=m_steel),
    ]
    ah.bind_hair_back(c, "Chef_PotApron", arm, "chest")

    hx, hy, hz = ah.hand_anchor("r", "broad_male")
    ladle = [
        ck.add_cone("LadShaft", 0.024, 0.024, 0.84, 7, (hx + 0.22, hy - 0.06, hz), rot=(math.radians(10), math.radians(90), 0), mat=m_wood),
        ck.add_sphere("LadCup", 0.095, (hx + 0.64, hy - 0.12, hz), (0.8, 1.0, 1.0), mat=m_steel),
    ]
    ah.bind_hair_back(ladle, "Chef_Ladle", arm, "handslot.r")
    return _export(arm, "a01_10_chef_m.glb", (1.06, 1.06, 1.06))


def main():
    g = [
        build_01_farmer(),
        build_02_fisherman(),
        build_03_hunter(),
        build_04_lumberjack(),
        build_05_miner(),
        build_06_shepherd(),
        build_07_beekeeper(),
        build_08_gardener(),
        build_09_baker(),
        build_10_chef(),
    ]
    labels = [
        "#01 Farmer", "#02 Fisherman", "#03 Hunter", "#04 Lumberjack", "#05 Miner",
        "#06 Shepherd", "#07 Beekeeper", "#08 Gardener", "#09 Baker", "#10 Chef",
    ]
    specs = [(g[i], labels[i], -9.0 + i * 2.0, "Idle_Rig", ()) for i in range(10)]
    ah.render_art_char_pack(
        specs, BLEND, PREV_LINEUP, (),
        "Catalog A01 — 10 Villager Occupation KayKit 3D Characters (LITE: 3 Anims)",
        "Idle / Walk / Attack preserved | ~8x smaller GLBs (4.5 MB total) | Matched to Catalog240 -> A01_Villagers_1.webp",
    )
    ah.render_catalog_grid(
        [(g[i], labels[i]) for i in range(10)],
        PREV_THUMBS,
        "Catalog A01 — Villager Occupations #01–#10 (Thumbnails)",
        "models/catalog_a01/ | Lite 3-anim rigged KayKit GLBs (Idle_Rig / Walking_A_Rig / 1H_Melee_Attack_Chop_Rig)",
        cols=5, rows=2, tmp_prefix="a01",
    )


if __name__ == "__main__":
    main()
