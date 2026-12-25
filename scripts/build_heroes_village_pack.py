"""Build Wave 3 Pack F1 — 4 Exclusive Village Hero Rigged Characters (preserving all 76 KayKit animations each!):
Matched to reference sheet 4 (photo-20261225-132508-n2gx9a.jpg):
1. models/characters/hero_fio_fox_merchant.glb  (菲歐 — orange fox merchant w/ teal gold-trim coat, scroll pack & fluffy tail)
2. models/characters/hero_village_chief_ram.glb (村長 — stout ram-horned elder w/ white beard, fur collar & teal-red robe)
3. models/characters/hero_noah_warrior.glb      (諾亞 — big broad golden-blonde bearded warrior w/ red scarf & silver pauldrons)
4. models/characters/hero_koyuki_miko.glb       (小雪 — slim shrine maiden w/ jet-black hair, kanzashi, white kimono & red hakama)
Saves compact blend/heroes_village_lineup.blend and renders previews/10_heroes_village_25d.png.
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

OUT_DIR = BASE_DIR / "models" / "characters"
OUT_BLEND = BASE_DIR / "blend" / "heroes_village_lineup.blend"
OUT_PREV = BASE_DIR / "previews" / "10_heroes_village_25d.png"
OUT_DIR.mkdir(parents=True, exist_ok=True)


def build_chain_tail(name_prefix, pts, seg=8):
    parts = []
    for i, (tx, ty, tz, rad, mm) in enumerate(pts):
        if i < len(pts) - 1:
            nx, ny, nz = pts[i + 1][:3]
            d = Vector((nx - tx, ny - ty, nz - tz))
            mid = Vector((tx, ty, tz)) + d * 0.5
            q = d.normalized().to_track_quat('Z', 'Y')
            parts.append(ck.add_cone(f"{name_prefix}_{i}", rad, pts[i + 1][3] * 1.04, d.length * 1.38, seg, mid, rot=q.to_euler(), mat=mm))
        else:
            parts.append(ck.add_sphere(f"{name_prefix}_Tip", rad * 1.12, (tx, ty, tz), seg=seg, ring=6, mat=mm))
    return parts


def build_fio_fox_merchant():
    bpy.ops.wm.read_factory_settings(use_empty=True)
    bpy.ops.import_scene.gltf(filepath=str(ck.KAYKIT_CHARS / "Barbarian.glb"))
    arm = bpy.data.objects["Rig"]
    arm.data.pose_position = 'REST'
    bpy.context.view_layer.update()

    keep = {"Barbarian_Head", "Barbarian_Body", "Barbarian_ArmLeft", "Barbarian_ArmRight", "Barbarian_LegLeft", "Barbarian_LegRight"}
    ck.remove_kaykit_extras(keep)
    ck.reshape_body_preset("Barbarian", "broad_male")
    arm_scale = (1.06, 1.06, 1.08)
    bpy.context.view_layer.update()

    tex = ck.recolor_kaykit_atlas(
        ck.KAYKIT_TEXS / "barbarian_texture.png",
        ck.CHAR_TEX_DIR / "fio_fox_texture.png",
        {
            (0, 0): ((236, 134, 48), (196, 98, 28)),     # Fox orange fur face
            (1, 0): ((236, 134, 48), (196, 98, 28)),     # Fur base
            (2, 0): ((38, 26, 20), (22, 16, 12)),        # Dark expressive eyes
            (3, 0): ((232, 188, 86), (174, 132, 48)),    # Gold clasp/buckle
            (6, 0): ((106, 68, 42), (72, 44, 26)),       # Brown merchant leather straps/pouches
            (7, 0): ((86, 54, 34), (56, 36, 22)),        # Dark brown boots
            (0, 1): ((42, 108, 104), (26, 76, 74)),      # Deep teal merchant coat
            (1, 1): ((236, 134, 48), (198, 102, 30)),    # Orange fur forearms
            (2, 1): ((242, 232, 208), (212, 198, 172)),  # Cream shirt trim
            (7, 2): ((236, 134, 48), (198, 102, 30)),    # Orange fox hands
            (3, 2): ((108, 74, 48), (76, 50, 32)),       # Brown trousers
        },
    )
    ck.swap_character_texture(tex, "fio_fox_mat")

    m_org = ru.make_solid_material("fio_orange", (0.90, 0.44, 0.14), roughness=0.78)
    m_dk = ru.make_solid_material("fio_dkbrown", (0.28, 0.16, 0.10), roughness=0.80)
    m_crm = ru.make_solid_material("fio_cream", (0.96, 0.90, 0.78), roughness=0.82)
    m_nose = ru.make_solid_material("fio_nose", (0.14, 0.10, 0.09), roughness=0.40)
    m_scarf = ru.make_solid_material("fio_scarf", (0.68, 0.20, 0.18), roughness=0.86)
    m_gold = ru.make_solid_material("fio_gold", (0.92, 0.72, 0.24), roughness=0.28, metallic=0.84)
    m_pack = ru.make_solid_material("fio_pack", (0.44, 0.26, 0.14), roughness=0.82)
    m_scroll = ru.make_solid_material("fio_scroll", (0.92, 0.85, 0.68), roughness=0.76)
    m_potion = ru.make_solid_material("fio_potion", (0.28, 0.90, 0.46), roughness=0.18, emission_strength=0.65)
    m_teal = ru.make_solid_material("fio_teal", (0.15, 0.42, 0.40), roughness=0.78)

    hb = ck.measure_head_rest(bpy.data.objects["Barbarian_Head"])
    h_parts = []
    # Tall pointed fox ears (orange + dark tips + cream inner)
    for side in (-1, 1):
        ex, ey, ez = side * 0.27, -0.02, hb["zmax"] - 0.01
        h_parts.append(ck.add_cone(f"FoxEar_{side}", 0.15, 0.04, 0.34, 6, (ex, ey, ez),
                                   rot=(math.radians(-6), math.radians(side * 18), 0), scale=(0.95, 0.52, 1.0), mat=m_org))
        h_parts.append(ck.add_cone(f"FoxEarTip_{side}", 0.075, 0.015, 0.16, 6, (ex + side * 0.045, ey - 0.01, ez + 0.17),
                                   rot=(math.radians(-6), math.radians(side * 18), 0), scale=(0.9, 0.5, 1.0), mat=m_dk))
        h_parts.append(ck.add_cone(f"FoxEarIn_{side}", 0.095, 0.015, 0.24, 5, (ex, ey - 0.042, ez - 0.02),
                                   rot=(math.radians(-6), math.radians(side * 18), 0), scale=(0.85, 0.32, 0.92), mat=m_crm))
        # Fluffy side cheek tufts
        h_parts.append(ck.add_cone(f"FoxTuft_{side}", 0.11, 0.02, 0.24, 6, (side * 0.43, hb["ymin"] + 0.18, hb["cz"] - 0.08),
                                   rot=(0, math.radians(side * 78), math.radians(side * 14)), mat=m_crm))
    # Fluffy fox crown tuft
    h_parts.append(ck.add_sphere("FoxCrown", 0.44, (0, 0.02, hb["zmax"] - 0.18), (1.04, 1.02, 0.56), seg=12, ring=8, mat=m_org))
    # Cute fox muzzle kept below eyes!
    h_parts.append(ck.add_sphere("FoxCheeks", 0.22, (0, hb["nose_y"] + 0.07, hb["cz"] - 0.15), (1.28, 0.72, 0.58), seg=10, ring=7, mat=m_crm))
    h_parts.append(ck.add_sphere("FoxSnout", 0.11, (0, hb["nose_y"] - 0.06, hb["cz"] - 0.12), (0.95, 1.25, 0.72), seg=8, ring=6, mat=m_org))
    h_parts.append(ck.add_sphere("FoxNose", 0.048, (0, hb["nose_y"] - 0.17, hb["cz"] - 0.10), (1.15, 0.85, 0.82), seg=8, ring=6, mat=m_nose))
    ck.bind_object_to_bone(ck.join_objects(h_parts, "Fio_FoxHead"), arm, "head")

    # Chest: crimson neckerchief torus + gold clasp + teal coat flaps + big brown merchant backpack w/ scroll & green potion
    c_parts = [
        ck.add_torus("FioScarf", 0.33, 0.095, (0, 0.01, 1.19), rot=(math.radians(5), 0, 0), scale=(1.12, 1.04, 0.88), mat=m_scarf),
        ck.add_box("FioScarfTail", (0.15, 0.06, 0.28), (0.08, -0.35, 1.03), rot=(math.radians(-14), -0.14, 0.08), mat=m_scarf, bevel=0.015),
        ck.add_sphere("FioClasp", 0.075, (0, -0.40, 1.02), (1.0, 0.45, 1.0), mat=m_gold),
        ck.add_box("FioPack", (0.64, 0.38, 0.66), (0, 0.44, 0.94), mat=m_pack, bevel=0.06),
        ck.add_box("FioPackFlap", (0.66, 0.40, 0.14), (0, 0.44, 1.24), mat=m_dk, bevel=0.03),
        ck.add_cone("FioScroll", 0.105, 0.105, 0.68, 10, (0.0, 0.46, 1.38), rot=(0, math.radians(90), 0), mat=m_scroll),
        ck.add_cone("FioScrollBandL", 0.112, 0.112, 0.06, 10, (-0.18, 0.46, 1.38), rot=(0, math.radians(90), 0), mat=m_scarf),
        ck.add_cone("FioScrollBandR", 0.112, 0.112, 0.06, 10, (0.18, 0.46, 1.38), rot=(0, math.radians(90), 0), mat=m_scarf),
        ck.add_sphere("FioPotion", 0.095, (0.36, 0.42, 0.88), mat=m_potion),
        ck.add_cone("FioPotionCork", 0.04, 0.05, 0.08, 8, (0.36, 0.42, 0.99), mat=m_gold),
        ck.add_box("FioCoatBack", (0.66, 0.12, 0.46), (0, 0.30, 0.66), mat=m_teal, bevel=0.025),
    ]
    ck.bind_object_to_bone(ck.join_objects(c_parts, "Fio_MerchantGear"), arm, "chest")

    # Fluffy big fox tail weighted to hips
    t_pts = [
        (0.0, 0.24, 0.50, 0.11, m_org),
        (0.0, 0.44, 0.44, 0.16, m_org),
        (0.04, 0.66, 0.52, 0.19, m_org),
        (0.08, 0.82, 0.68, 0.16, m_crm),
        (0.10, 0.90, 0.86, 0.09, m_crm),
    ]
    ck.bind_object_to_bone(ck.join_objects(build_chain_tail("FioTail", t_pts, seg=9), "Fio_FoxTail"), arm, "hips")

    out = OUT_DIR / "hero_fio_fox_merchant.glb"
    ck.finalize_and_export_character(arm, out, arm_scale)
    return out


def build_village_chief_ram():
    bpy.ops.wm.read_factory_settings(use_empty=True)
    bpy.ops.import_scene.gltf(filepath=str(ck.KAYKIT_CHARS / "Mage.glb"))
    arm = bpy.data.objects["Rig"]
    arm.data.pose_position = 'REST'
    bpy.context.view_layer.update()

    keep = {"Mage_Head", "Mage_Body", "Mage_ArmLeft", "Mage_ArmRight", "Mage_LegLeft", "Mage_LegRight", "Mage_Cape"}
    ck.remove_kaykit_extras(keep)
    ck.reshape_body_preset("Mage", "stout_dwarf")
    arm_scale = (1.04, 1.04, 0.94)
    bpy.context.view_layer.update()

    tex = ck.recolor_kaykit_atlas(
        ck.KAYKIT_TEXS / "mage_texture.png",
        ck.CHAR_TEX_DIR / "village_chief_texture.png",
        {
            (0, 0): ((242, 228, 206), (214, 198, 174)),  # Warm cream-wool face
            (1, 0): ((244, 240, 232), (210, 206, 198)),  # Snowy white wool/hair
            (0, 1): ((62, 102, 118), (38, 70, 84)),      # Slate-teal elder robe
            (1, 1): ((236, 226, 208), (202, 190, 170)),  # Fur trim
            (2, 1): ((54, 88, 104), (34, 58, 72)),       # Deep slate-teal cape
            (4, 0): ((232, 222, 202), (198, 186, 166)),  # Cream cuff fur
            (5, 0): ((228, 182, 82), (168, 128, 46)),    # Gold elder trim
            (3, 0): ((184, 58, 52), (128, 36, 32)),      # Red sash accent
            (3, 2): ((64, 48, 38), (42, 30, 24)),        # Dark hoof boots
        },
    )
    ck.swap_character_texture(tex, "village_chief_mat")

    m_white = ru.make_solid_material("chief_white", (0.94, 0.91, 0.85), roughness=0.84)
    m_horn = ru.make_solid_material("chief_horn", (0.72, 0.58, 0.42), roughness=0.68)
    m_red = ru.make_solid_material("chief_red", (0.68, 0.20, 0.18), roughness=0.82)
    m_gold = ru.make_solid_material("chief_gold", (0.90, 0.70, 0.24), roughness=0.28, metallic=0.84)
    m_fur = ru.make_solid_material("chief_fur", (0.90, 0.85, 0.76), roughness=0.88)

    hb = ck.measure_head_rest(bpy.data.objects["Mage_Head"])
    h_parts = [
        ck.add_sphere("ChiefHair", 0.47, (0, 0.04, hb["zmax"] - 0.15), (1.06, 1.04, 0.62), seg=12, ring=8, mat=m_white),
        ck.add_sphere("ChiefHairBack", 0.36, (0, hb["ymax"] - 0.04, hb["cz"] - 0.02), (1.10, 0.46, 0.74), seg=10, ring=7, mat=m_white),
        # Long pointed white elder beard positioned cleanly below eyes!
        ck.add_sphere("ChiefMustacheL", 0.11, (-0.11, hb["nose_y"] + 0.01, hb["cz"] - 0.16), (1.25, 0.62, 0.55), rot=(0, 0.3, 0), mat=m_white),
        ck.add_sphere("ChiefMustacheR", 0.11, (0.11, hb["nose_y"] + 0.01, hb["cz"] - 0.16), (1.25, 0.62, 0.55), rot=(0, -0.3, 0), mat=m_white),
        ck.add_cone("ChiefBeard", 0.27, 0.07, 0.68, 8, (0, hb["nose_y"] + 0.06, hb["zmin"] - 0.14),
                    rot=(math.radians(8), 0, 0), scale=(1.08, 0.58, 1.0), mat=m_white),
    ]
    for side in (-1, 1):
        # Fluffy white brows
        h_parts.append(ck.add_box(f"Brow_{side}", (0.16, 0.08, 0.06), (side * 0.15, hb["ymin"] + 0.01, hb["cz"] + 0.10),
                                  rot=(0, math.radians(-side * 12), 0), mat=m_white, bevel=0.018))
        # Droopy horizontal goat ears
        h_parts.append(ck.add_cone(f"GoatEar_{side}", 0.085, 0.03, 0.34, 6, (side * 0.52, -0.02, hb["cz"] + 0.02),
                                   rot=(0, math.radians(side * 98), math.radians(-side * 12)), scale=(0.55, 1.0, 1.0), mat=m_white))
        # Segmented curved bone-tan ram horns sweeping out, back & curling downward!
        pts = [
            (side * 0.24, -0.02, hb["zmax"] - 0.06, 0.105, m_horn),
            (side * 0.44, 0.08, hb["zmax"] + 0.04, 0.088, m_horn),
            (side * 0.58, 0.24, hb["cz"] + 0.18, 0.070, m_horn),
            (side * 0.56, 0.28, hb["cz"] - 0.02, 0.052, m_horn),
            (side * 0.46, 0.16, hb["cz"] - 0.10, 0.032, m_horn),
        ]
        h_parts.extend(build_chain_tail(f"RamHorn_{side}", pts, seg=8))
    ck.bind_object_to_bone(ck.join_objects(h_parts, "Chief_RamHead"), arm, "head")

    c_parts = [
        ck.add_torus("ChiefCollar", 0.38, 0.115, (0, 0.01, 1.16), scale=(1.18, 1.06, 0.85), mat=m_fur),
        ck.add_box("ChiefSash", (0.14, 0.08, 0.62), (0.04, -0.41, 0.90), rot=(0, math.radians(32), 0), mat=m_red, bevel=0.015),
        ck.add_sphere("ChiefMedallion", 0.105, (0, -0.45, 0.66), (1.0, 0.42, 1.0), mat=m_gold),
    ]
    ck.bind_object_to_bone(ck.join_objects(c_parts, "Chief_ElderGear"), arm, "chest")

    out = OUT_DIR / "hero_village_chief_ram.glb"
    ck.finalize_and_export_character(arm, out, arm_scale)
    return out


def build_noah_warrior():
    bpy.ops.wm.read_factory_settings(use_empty=True)
    bpy.ops.import_scene.gltf(filepath=str(ck.KAYKIT_CHARS / "Barbarian.glb"))
    arm = bpy.data.objects["Rig"]
    arm.data.pose_position = 'REST'
    bpy.context.view_layer.update()

    keep = {"Barbarian_Head", "Barbarian_Body", "Barbarian_ArmLeft", "Barbarian_ArmRight", "Barbarian_LegLeft", "Barbarian_LegRight"}
    ck.remove_kaykit_extras(keep)
    ck.reshape_body_preset("Barbarian", "broad_male")
    arm_scale = (1.18, 1.18, 1.20)
    bpy.context.view_layer.update()

    tex = ck.recolor_kaykit_atlas(
        ck.KAYKIT_TEXS / "barbarian_texture.png",
        ck.CHAR_TEX_DIR / "noah_warrior_texture.png",
        {
            (0, 0): ((238, 184, 146), (208, 150, 114)),  # Sun-tanned heroic skin
            (1, 0): ((246, 204, 92), (202, 156, 54)),    # Bright golden-blonde hair
            (2, 0): ((38, 28, 22), (20, 14, 12)),        # Dark warm eyes
            (3, 0): ((242, 198, 76), (182, 138, 42)),    # Sun-gold buckle
            (6, 0): ((116, 72, 44), (78, 46, 28)),       # Cross-belt leather
            (7, 0): ((92, 62, 42), (62, 40, 26)),        # Leather boots
            (0, 1): ((246, 240, 226), (218, 208, 188)),  # Ivory-white open surcoat
            (1, 1): ((234, 180, 142), (202, 146, 110)),  # Muscular tanned arms
            (2, 1): ((238, 198, 92), (188, 148, 52)),    # Gold trim
            (7, 2): ((234, 180, 142), (202, 146, 110)),  # Hands
            (3, 2): ((92, 68, 50), (62, 46, 32)),        # Dark trousers
        },
    )
    ck.swap_character_texture(tex, "noah_warrior_mat")

    m_hair = ru.make_solid_material("noah_gold_hair", (0.94, 0.76, 0.28), roughness=0.72)
    m_scarf = ru.make_solid_material("noah_red_scarf", (0.76, 0.18, 0.18), roughness=0.84)
    m_steel = ru.make_solid_material("noah_silver_steel", (0.82, 0.85, 0.90), roughness=0.26, metallic=0.88)
    m_gold = ru.make_solid_material("noah_sun_gold", (0.96, 0.78, 0.24), roughness=0.24, metallic=0.90)
    m_leath = ru.make_solid_material("noah_leather", (0.38, 0.22, 0.12), roughness=0.78)
    m_white = ru.make_solid_material("noah_ivory_coat", (0.95, 0.92, 0.85), roughness=0.76)

    hb = ck.measure_head_rest(bpy.data.objects["Barbarian_Head"])
    h_parts = [
        ck.add_sphere("NoahHairCap", 0.48, (0, 0.04, hb["zmax"] - 0.13), (1.08, 1.06, 0.66), seg=12, ring=8, mat=m_hair),
        ck.add_sphere("NoahHairBack", 0.38, (0, hb["ymax"] - 0.02, hb["cz"] - 0.02), (1.10, 0.48, 0.82), seg=10, ring=7, mat=m_hair),
        # Windswept golden spikes
        ck.add_cone("SpikeC", 0.16, 0.02, 0.34, 6, (0.0, -0.06, hb["zmax"] + 0.16), rot=(math.radians(-22), 0.15, 0), mat=m_hair),
        ck.add_cone("SpikeL", 0.14, 0.02, 0.30, 6, (-0.24, -0.02, hb["zmax"] + 0.10), rot=(math.radians(-16), math.radians(-32), 0), mat=m_hair),
        ck.add_cone("SpikeR", 0.14, 0.02, 0.30, 6, (0.24, -0.02, hb["zmax"] + 0.10), rot=(math.radians(-16), math.radians(32), 0), mat=m_hair),
        ck.add_cone("SpikeBL", 0.13, 0.02, 0.28, 6, (-0.30, 0.22, hb["zmax"] + 0.02), rot=(math.radians(32), math.radians(-38), 0), mat=m_hair),
        ck.add_cone("SpikeBR", 0.13, 0.02, 0.28, 6, (0.30, 0.22, hb["zmax"] + 0.02), rot=(math.radians(32), math.radians(38), 0), mat=m_hair),
        # Full golden beard kept clear below eyes!
        ck.add_sphere("NoahBeard", 0.26, (0, hb["nose_y"] + 0.13, hb["zmin"] + 0.08), (1.18, 0.62, 0.72), seg=10, ring=7, mat=m_hair),
        ck.add_sphere("NoahMustL", 0.10, (-0.11, hb["nose_y"] + 0.01, hb["cz"] - 0.17), (1.22, 0.58, 0.52), rot=(0, 0.32, 0), mat=m_hair),
        ck.add_sphere("NoahMustR", 0.10, (0.11, hb["nose_y"] + 0.01, hb["cz"] - 0.17), (1.22, 0.58, 0.52), rot=(0, -0.32, 0), mat=m_hair),
    ]
    ck.bind_object_to_bone(ck.join_objects(h_parts, "Noah_HairBeard"), arm, "head")

    c_parts = [
        ck.add_torus("NoahScarf", 0.34, 0.10, (0, 0.01, 1.185), rot=(math.radians(5), 0, 0), scale=(1.15, 1.05, 0.90), mat=m_scarf),
        ck.add_box("NoahCrossStrap", (0.12, 0.06, 0.78), (0.0, -0.39, 0.86), rot=(0, math.radians(-38), 0), mat=m_leath, bevel=0.015),
        ck.add_sphere("NoahSunCrest", 0.095, (0.0, -0.43, 0.72), (1.0, 0.42, 1.0), mat=m_gold),
    ]
    for side in (-1, 1):
        c_parts.append(ck.add_sphere(f"NoahPauld_{side}", 0.27, (side * 0.56, 0.0, 1.10), (1.05, 1.12, 0.82),
                                     rot=(0, math.radians(side * 22), 0), seg=10, ring=7, mat=m_steel))
        c_parts.append(ck.add_torus(f"NoahPauldTrim_{side}", 0.22, 0.032, (side * 0.56, 0.0, 1.01),
                                    rot=(0, math.radians(side * 22), 0), scale=(1.0, 1.1, 0.8), mat=m_gold))
    ck.bind_object_to_bone(ck.join_objects(c_parts, "Noah_ArmorChest"), arm, "chest")

    hip_parts = []
    for side in (-1, 1):
        hip_parts.append(ck.add_box(f"NoahCoatFlap_{side}", (0.30, 0.44, 0.48), (side * 0.38, 0.04, 0.46),
                                    rot=(0, math.radians(side * -12), 0), mat=m_white, bevel=0.02))
        hip_parts.append(ck.add_box(f"NoahCoatTrim_{side}", (0.32, 0.46, 0.06), (side * 0.40, 0.04, 0.26),
                                    rot=(0, math.radians(side * -12), 0), mat=m_gold, bevel=0.01))
    ck.bind_object_to_bone(ck.join_objects(hip_parts, "Noah_CoatSkirt"), arm, "hips")

    out = OUT_DIR / "hero_noah_warrior.glb"
    ck.finalize_and_export_character(arm, out, arm_scale)
    return out


def build_koyuki_miko():
    bpy.ops.wm.read_factory_settings(use_empty=True)
    bpy.ops.import_scene.gltf(filepath=str(ck.KAYKIT_CHARS / "Mage.glb"))
    arm = bpy.data.objects["Rig"]
    arm.data.pose_position = 'REST'
    bpy.context.view_layer.update()

    keep = {"Mage_Head", "Mage_Body", "Mage_ArmLeft", "Mage_ArmRight", "Mage_LegLeft", "Mage_LegRight"}
    ck.remove_kaykit_extras(keep)
    ck.reshape_body_preset("Mage", "slim_female")
    arm_scale = (0.92, 0.92, 0.94)
    bpy.context.view_layer.update()

    tex = ck.recolor_kaykit_atlas(
        ck.KAYKIT_TEXS / "mage_texture.png",
        ck.CHAR_TEX_DIR / "koyuki_miko_texture.png",
        {
            (0, 0): ((250, 222, 202), (228, 194, 170)),  # Porcelain fair skin
            (1, 0): ((36, 34, 42), (20, 18, 24)),        # Glossy jet-black hair
            (0, 1): ((196, 48, 44), (144, 28, 26)),      # Vermilion-red hakama skirt
            (1, 1): ((248, 246, 242), (224, 220, 214)),  # Crisp white top
            (4, 0): ((248, 246, 242), (224, 220, 214)),  # Crisp white sleeves
            (5, 0): ((196, 48, 44), (144, 28, 26)),      # Red trim
            (3, 0): ((196, 48, 44), (144, 28, 26)),      # Red cord accents
            (3, 2): ((242, 238, 230), (208, 196, 178)),  # White tabi & wooden geta
        },
    )
    ck.swap_character_texture(tex, "koyuki_miko_mat")

    m_blk = ru.make_solid_material("koyuki_black_hair", (0.09, 0.08, 0.11), roughness=0.45)
    m_wht = ru.make_solid_material("koyuki_white", (0.97, 0.96, 0.93), roughness=0.78)
    m_red = ru.make_solid_material("koyuki_red", (0.78, 0.16, 0.15), roughness=0.76)
    m_gold = ru.make_solid_material("koyuki_gold", (0.95, 0.78, 0.28), roughness=0.25, metallic=0.88)

    hb = ck.measure_head_rest(bpy.data.objects["Mage_Head"])
    h_parts = [
        ck.add_sphere("MikoHairCap", 0.46, (0, 0.04, hb["zmax"] - 0.14), (1.05, 1.04, 0.68), seg=12, ring=8, mat=m_blk),
        ck.add_box("MikoBangs", (0.64, 0.14, 0.16), (0, hb["ymin"] + 0.05, hb["zmax"] - 0.26), mat=m_blk, bevel=0.04),
        # Long sleek jet-black back hair drape
        ck.add_cone("MikoHairBack", 0.36, 0.28, 0.98, 10, (0, hb["ymax"] - 0.01, hb["cz"] - 0.28),
                    rot=(math.radians(8), 0, 0), scale=(1.18, 0.38, 1.0), mat=m_blk),
        # Kanzashi floral hair ornament (right side)
        ck.add_sphere("KanzWhite", 0.11, (0.37, -0.02, hb["zmax"] - 0.16), (0.65, 1.0, 1.0), mat=m_wht),
        ck.add_sphere("KanzRed", 0.075, (0.40, -0.06, hb["zmax"] - 0.19), (0.65, 1.0, 1.0), mat=m_red),
        ck.add_sphere("KanzGold", 0.042, (0.42, -0.06, hb["zmax"] - 0.19), (0.8, 0.8, 0.8), mat=m_gold),
        ck.add_cone("KanzTassel", 0.032, 0.014, 0.26, 6, (0.42, -0.08, hb["cz"] + 0.02), rot=(0, math.radians(-12), 0), mat=m_red),
    ]
    for side in (-1, 1):
        h_parts.append(ck.add_cone(f"MikoLock_{side}", 0.11, 0.045, 0.62, 7, (side * 0.38, -0.10, hb["cz"] - 0.16),
                                   rot=(0, math.radians(side * 6), 0), scale=(0.8, 0.7, 1.0), mat=m_blk))
    ck.bind_object_to_bone(ck.join_objects(h_parts, "Koyuki_HairKanzashi"), arm, "head")

    # White kimono upper overlay + puffy white upper kimono sleeves + red obi bow knot
    c_parts = [
        ck.add_box("MikoTop", (0.58, 0.44, 0.42), (0, 0.0, 0.98), mat=m_wht, bevel=0.05),
        ck.add_box("MikoCollarL", (0.06, 0.12, 0.26), (-0.09, -0.22, 1.08), rot=(0, math.radians(-24), 0), mat=m_red, bevel=0.01),
        ck.add_box("MikoCollarR", (0.06, 0.12, 0.26), (0.09, -0.22, 1.08), rot=(0, math.radians(24), 0), mat=m_red, bevel=0.01),
        ck.add_torus("MikoObi", 0.27, 0.058, (0, 0.0, 0.76), scale=(1.12, 0.88, 1.2), mat=m_red),
        ck.add_sphere("MikoBowL", 0.09, (-0.11, -0.26, 0.78), (1.1, 0.55, 0.78), mat=m_wht),
        ck.add_sphere("MikoBowR", 0.09, (0.11, -0.26, 0.78), (1.1, 0.55, 0.78), mat=m_wht),
        ck.add_sphere("MikoBowC", 0.045, (0.0, -0.29, 0.78), mat=m_red),
    ]
    ck.bind_object_to_bone(ck.join_objects(c_parts, "Koyuki_KimonoTop"), arm, "chest")

    for arm_side, bone_name in ((-1, "upperarm.r"), (1, "upperarm.l")):
        sl = ck.add_box(f"MikoSleeve_{arm_side}", (0.24, 0.24, 0.34), (arm_side * 0.42, 0.0, 0.96),
                        rot=(0, math.radians(arm_side * 20), 0), mat=m_wht, bevel=0.03)
        trim = ck.add_box(f"MikoSleeveTrim_{arm_side}", (0.26, 0.26, 0.05), (arm_side * 0.46, 0.0, 0.84),
                          rot=(0, math.radians(arm_side * 20), 0), mat=m_red, bevel=0.01)
        ck.bind_object_to_bone(ck.join_objects([sl, trim], f"Koyuki_Sleeve_{bone_name}"), arm, bone_name)

    out = OUT_DIR / "hero_koyuki_miko.glb"
    ck.finalize_and_export_character(arm, out, arm_scale)
    return out


if __name__ == "__main__":
    p_fio = build_fio_fox_merchant()
    p_chief = build_village_chief_ram()
    p_noah = build_noah_warrior()
    p_koyuki = build_koyuki_miko()
    specs = [
        (p_fio, "Fio (Fox Merchant)", -3.4, "Cheer_Rig", ()),
        (p_chief, "Village Chief (Ram)", -1.1, "Idle_Rig", ()),
        (p_noah, "Noah (Warrior)", 1.2, "Cheer_Rig", ()),
        (p_koyuki, "Koyuki (Miko)", 3.4, "Idle_Rig", ()),
    ]
    ck.render_lineup_and_save_blend(
        specs, OUT_BLEND, OUT_PREV,
        "Wave 3 Pack F1 — Village Heroes (All Preserve 76 KayKit Animations)",
        "Fio (Fox Merchant)  |  Village Chief (Ram Elder)  |  Noah (Sun Warrior)  |  Koyuki (Shrine Maiden)",
    )
