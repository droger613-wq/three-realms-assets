"""Build Wave 3 Pack F2 — 4 Three Realms Key Story Rigged Characters (preserving all 76 KayKit animations each!):
Matched to reference sheet 3 (photo-20261225-132508-8dfxkf.jpg):
1. models/characters/hero_goddess_sephia.glb   (女神賽菲亞 — golden flowing hair, sunburst halo ring, pearl-white & gold gown)
2. models/characters/hero_ryan_paladin.glb     (勇者萊恩 — chestnut spiky hair, neat stubble, gleaming silver-gold armor & white cape)
3. models/characters/hero_saintess_alicia.glb  (聖女艾莉西亞 — silver hair, golden tiara, flowing white veil & sky-blue crystal brooch)
4. models/characters/hero_demon_king_grum.glb  (老魔王格魯姆 — towering horned demon king, dusky skin, fur mantle, crimson cape & ruby)
Saves compact blend/heroes_three_realms_lineup.blend and renders previews/11_heroes_three_realms_25d.png.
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
OUT_BLEND = BASE_DIR / "blend" / "heroes_three_realms_lineup.blend"
OUT_PREV = BASE_DIR / "previews" / "11_heroes_three_realms_25d.png"
OUT_DIR.mkdir(parents=True, exist_ok=True)


def build_chain(name_prefix, pts, seg=8):
    parts = []
    for i, (tx, ty, tz, rad, mm) in enumerate(pts):
        if i < len(pts) - 1:
            nx, ny, nz = pts[i + 1][:3]
            d = Vector((nx - tx, ny - ty, nz - tz))
            mid = Vector((tx, ty, tz)) + d * 0.5
            q = d.normalized().to_track_quat('Z', 'Y')
            parts.append(ck.add_cone(f"{name_prefix}_{i}", rad, pts[i + 1][3] * 1.04, d.length * 1.38, seg, mid, rot=q.to_euler(), mat=mm))
        else:
            parts.append(ck.add_sphere(f"{name_prefix}_Tip", rad * 1.1, (tx, ty, tz), seg=seg, ring=6, mat=mm))
    return parts


def build_goddess_sephia():
    bpy.ops.wm.read_factory_settings(use_empty=True)
    bpy.ops.import_scene.gltf(filepath=str(ck.KAYKIT_CHARS / "Mage.glb"))
    arm = bpy.data.objects["Rig"]
    arm.data.pose_position = 'REST'
    bpy.context.view_layer.update()

    keep = {"Mage_Head", "Mage_Body", "Mage_ArmLeft", "Mage_ArmRight", "Mage_LegLeft", "Mage_LegRight", "Mage_Cape"}
    ck.remove_kaykit_extras(keep)
    ck.reshape_body_preset("Mage", "slim_female")
    arm_scale = (0.95, 0.95, 1.04)
    bpy.context.view_layer.update()

    tex = ck.recolor_kaykit_atlas(
        ck.KAYKIT_TEXS / "mage_texture.png",
        ck.CHAR_TEX_DIR / "sephia_goddess_texture.png",
        {
            (0, 0): ((250, 222, 198), (228, 194, 168)),  # Luminous fair skin
            (1, 0): ((248, 214, 118), (210, 170, 74)),   # Golden-blonde hair
            (0, 1): ((250, 246, 238), (222, 214, 198)),  # Pearl-white goddess gown
            (1, 1): ((250, 246, 238), (224, 216, 200)),  # Ivory trim
            (2, 1): ((250, 244, 230), (220, 208, 184)),  # Pearl-gold draped cape
            (4, 0): ((242, 204, 96), (196, 152, 52)),    # Gold cuffs
            (5, 0): ((244, 202, 86), (188, 146, 48)),    # Gold filigree trim
            (3, 0): ((68, 148, 242), (42, 102, 194)),    # Sapphire jewel accent
            (3, 2): ((228, 194, 112), (176, 142, 68)),   # Golden sandals
        },
    )
    ck.swap_character_texture(tex, "sephia_goddess_mat")

    m_hair = ru.make_solid_material("sephia_hair", (0.97, 0.82, 0.42), roughness=0.58)
    m_gold = ru.make_solid_material("sephia_gold", (0.98, 0.80, 0.28), roughness=0.22, metallic=0.88, emission_strength=0.45)
    m_sapph = ru.make_solid_material("sephia_sapph", (0.24, 0.58, 0.98), roughness=0.14, emission_strength=0.75)

    hb = ck.measure_head_rest(bpy.data.objects["Mage_Head"])
    h_parts = [
        ck.add_sphere("SephHairCap", 0.47, (0, 0.04, hb["zmax"] - 0.13), (1.06, 1.05, 0.68), seg=12, ring=8, mat=m_hair),
        ck.add_cone("SephHairBack", 0.38, 0.24, 1.08, 10, (0, hb["ymax"] + 0.01, hb["cz"] - 0.30),
                    rot=(math.radians(10), 0, 0), scale=(1.22, 0.40, 1.0), mat=m_hair),
        ck.add_torus("SephLaurel", 0.42, 0.032, (0, -0.02, hb["zmax"] - 0.26), scale=(1.06, 1.04, 1.0), mat=m_gold),
        # Iconic floating golden sunburst halo ring behind crown!
        ck.add_torus("SephHalo", 0.56, 0.034, (0, hb["ymax"] + 0.14, hb["zmax"] + 0.10),
                     rot=(math.radians(90), 0, 0), maj_seg=24, min_seg=8, mat=m_gold),
    ]
    for side in (-1, 1):
        h_parts.append(ck.add_sphere(f"SephWave_{side}", 0.16, (side * 0.40, -0.02, hb["cz"] - 0.08),
                                     (0.62, 0.85, 1.75), seg=10, ring=7, mat=m_hair))
    for i in range(8):
        ang = i * (math.pi * 2 / 8)
        rx = math.cos(ang) * 0.72
        rz = math.sin(ang) * 0.72
        h_parts.append(ck.add_cone(f"HaloRay_{i}", 0.042, 0.008, 0.32, 4,
                                   (rx, hb["ymax"] + 0.14, hb["zmax"] + 0.10 + rz),
                                   rot=(0, math.pi / 2 - ang, 0), mat=m_gold))
    ck.bind_object_to_bone(ck.join_objects(h_parts, "Sephia_HairHalo"), arm, "head")

    # Golden filigree collar + sapphire brooch + miniature twin-pan balance emblem at waist
    c_parts = [
        ck.add_torus("SephCollar", 0.30, 0.035, (0, 0.0, 1.16), scale=(1.12, 1.0, 0.8), mat=m_gold),
        ck.add_sphere("SephBrooch", 0.068, (0, -0.32, 1.04), (0.85, 0.5, 1.15), mat=m_sapph),
        ck.add_box("ScaleBar", (0.28, 0.03, 0.025), (0, -0.31, 0.74), mat=m_gold),
        ck.add_sphere("ScalePanL", 0.048, (-0.13, -0.31, 0.67), (1.0, 0.6, 0.45), mat=m_gold),
        ck.add_sphere("ScalePanR", 0.048, (0.13, -0.31, 0.67), (1.0, 0.6, 0.45), mat=m_gold),
    ]
    ck.bind_object_to_bone(ck.join_objects(c_parts, "Sephia_Filigree"), arm, "chest")

    out = OUT_DIR / "hero_goddess_sephia.glb"
    ck.finalize_and_export_character(arm, out, arm_scale)
    return out


def build_ryan_paladin():
    bpy.ops.wm.read_factory_settings(use_empty=True)
    bpy.ops.import_scene.gltf(filepath=str(ck.KAYKIT_CHARS / "Knight.glb"))
    arm = bpy.data.objects["Rig"]
    arm.data.pose_position = 'REST'
    bpy.context.view_layer.update()

    keep = {"Knight_Head", "Knight_Body", "Knight_ArmLeft", "Knight_ArmRight", "Knight_LegLeft", "Knight_LegRight", "Knight_Cape"}
    ck.remove_kaykit_extras(keep)
    ck.reshape_body_preset("Knight", "broad_male")
    arm_scale = (1.12, 1.12, 1.14)
    bpy.context.view_layer.update()

    tex = ck.recolor_kaykit_atlas(
        ck.KAYKIT_TEXS / "knight_texture.png",
        ck.CHAR_TEX_DIR / "ryan_paladin_texture.png",
        {
            (0, 0): ((240, 194, 160), (212, 162, 128)),  # Warm skin
            (1, 0): ((138, 84, 48), (94, 54, 28)),       # Chestnut-brown hair
            (3, 0): ((232, 238, 246), (190, 198, 212)),  # Bright silver-white plate armor
            (7, 0): ((242, 198, 86), (186, 144, 46)),    # Bright gold trim
            (0, 1): ((246, 244, 238), (214, 208, 196)),  # Heroic white cape
            (6, 0): ((116, 74, 44), (78, 48, 28)),       # Brown leather gauntlets/straps
            (7, 1): ((42, 56, 92), (26, 36, 64)),        # Navy trousers/boots trim
            (2, 1): ((242, 198, 86), (186, 144, 46)),    # Gold accents
        },
    )
    ck.swap_character_texture(tex, "ryan_paladin_mat")

    m_hair = ru.make_solid_material("ryan_chestnut", (0.48, 0.27, 0.14), roughness=0.72)
    m_silver = ru.make_solid_material("ryan_silver", (0.88, 0.91, 0.96), roughness=0.22, metallic=0.90)
    m_gold = ru.make_solid_material("ryan_gold", (0.95, 0.76, 0.26), roughness=0.24, metallic=0.88)
    m_sapph = ru.make_solid_material("ryan_sapph", (0.20, 0.54, 0.98), roughness=0.14, emission_strength=0.65)
    m_navy = ru.make_solid_material("ryan_navy", (0.16, 0.24, 0.44), roughness=0.78)

    hb = ck.measure_head_rest(bpy.data.objects["Knight_Head"])
    h_parts = [
        ck.add_sphere("RyanHairCap", 0.47, (0, 0.04, hb["zmax"] - 0.13), (1.06, 1.04, 0.66), seg=12, ring=8, mat=m_hair),
        ck.add_sphere("RyanHairBack", 0.36, (0, hb["ymax"] - 0.04, hb["cz"] + 0.02), (1.08, 0.46, 0.72), seg=10, ring=7, mat=m_hair),
        # Messy spiky hero hair
        ck.add_cone("RyanSp1", 0.14, 0.02, 0.28, 6, (0.0, -0.14, hb["zmax"] + 0.12), rot=(math.radians(-38), 0.1, 0), mat=m_hair),
        ck.add_cone("RyanSp2", 0.13, 0.02, 0.26, 6, (-0.22, -0.06, hb["zmax"] + 0.09), rot=(math.radians(-24), -0.35, 0), mat=m_hair),
        ck.add_cone("RyanSp3", 0.13, 0.02, 0.26, 6, (0.22, -0.06, hb["zmax"] + 0.09), rot=(math.radians(-24), 0.35, 0), mat=m_hair),
        # Short neat chin stubble beard (eyes/smile completely clear!)
        ck.add_sphere("RyanStubble", 0.22, (0, hb["nose_y"] + 0.16, hb["zmin"] + 0.10), (1.16, 0.56, 0.42), seg=10, ring=6, mat=m_hair),
    ]
    ck.bind_object_to_bone(ck.join_objects(h_parts, "Ryan_HairStubble"), arm, "head")

    c_parts = [
        ck.add_sphere("RyanChestGem", 0.078, (0, -0.44, 0.96), (0.95, 0.50, 1.12), mat=m_sapph),
        ck.add_torus("RyanGemRim", 0.095, 0.022, (0, -0.43, 0.96), rot=(math.radians(90), 0, 0), mat=m_gold),
    ]
    for side in (-1, 1):
        c_parts.append(ck.add_sphere(f"RyanPauldA_{side}", 0.29, (side * 0.54, 0.0, 1.12), (1.06, 1.12, 0.78),
                                     rot=(0, math.radians(side * 24), 0), seg=10, ring=7, mat=m_silver))
        c_parts.append(ck.add_torus(f"RyanPauldGold_{side}", 0.24, 0.032, (side * 0.56, 0.0, 1.02),
                                    rot=(0, math.radians(side * 24), 0), scale=(1.0, 1.1, 0.8), mat=m_gold))
        c_parts.append(ck.add_box(f"RyanTassel_{side}", (0.07, 0.05, 0.26), (side * 0.18, -0.39, 0.56), mat=m_navy, bevel=0.012))
        c_parts.append(ck.add_sphere(f"RyanTasselTip_{side}", 0.048, (side * 0.18, -0.39, 0.43), mat=m_gold))
    ck.bind_object_to_bone(ck.join_objects(c_parts, "Ryan_PaladinArmor"), arm, "chest")

    out = OUT_DIR / "hero_ryan_paladin.glb"
    ck.finalize_and_export_character(arm, out, arm_scale)
    return out


def build_saintess_alicia():
    bpy.ops.wm.read_factory_settings(use_empty=True)
    bpy.ops.import_scene.gltf(filepath=str(ck.KAYKIT_CHARS / "Mage.glb"))
    arm = bpy.data.objects["Rig"]
    arm.data.pose_position = 'REST'
    bpy.context.view_layer.update()

    keep = {"Mage_Head", "Mage_Body", "Mage_ArmLeft", "Mage_ArmRight", "Mage_LegLeft", "Mage_LegRight", "Mage_Cape"}
    ck.remove_kaykit_extras(keep)
    ck.reshape_body_preset("Mage", "slim_female")
    arm_scale = (0.93, 0.93, 0.97)
    bpy.context.view_layer.update()

    tex = ck.recolor_kaykit_atlas(
        ck.KAYKIT_TEXS / "mage_texture.png",
        ck.CHAR_TEX_DIR / "alicia_saintess_texture.png",
        {
            (0, 0): ((250, 224, 204), (228, 196, 172)),  # Soft fair skin
            (1, 0): ((226, 232, 242), (188, 196, 212)),  # Silver-white hair
            (0, 1): ((248, 248, 250), (218, 220, 228)),  # Pure white vestments
            (1, 1): ((248, 248, 250), (220, 222, 230)),  # Pure white capelet
            (2, 1): ((242, 244, 248), (210, 214, 224)),  # White cape
            (4, 0): ((238, 198, 92), (186, 146, 48)),    # Gold cuffs
            (5, 0): ((238, 198, 92), (186, 146, 48)),    # Gold hem trim
            (3, 0): ((92, 174, 248), (54, 126, 206)),    # Sky-blue crystal accents
            (3, 2): ((186, 192, 206), (144, 150, 168)),  # Pearl-silver shoes
        },
    )
    ck.swap_character_texture(tex, "alicia_saintess_mat")

    m_hair = ru.make_solid_material("alicia_silver_hair", (0.86, 0.89, 0.94), roughness=0.58)
    m_veil = ru.make_solid_material("alicia_veil", (0.96, 0.96, 0.98), roughness=0.80)
    m_gold = ru.make_solid_material("alicia_gold", (0.95, 0.78, 0.28), roughness=0.22, metallic=0.88)
    m_sky = ru.make_solid_material("alicia_sky_gem", (0.34, 0.68, 0.98), roughness=0.14, emission_strength=0.70)

    hb = ck.measure_head_rest(bpy.data.objects["Mage_Head"])
    h_parts = [
        ck.add_sphere("AliHairCap", 0.46, (0, 0.04, hb["zmax"] - 0.14), (1.05, 1.04, 0.66), seg=12, ring=8, mat=m_hair),
        # Golden saintess tiara with sky-blue gem
        ck.add_torus("AliTiara", 0.425, 0.032, (0, -0.02, hb["zmax"] - 0.25), scale=(1.06, 1.04, 1.0), mat=m_gold),
        ck.add_cone("AliTiaraPeak", 0.09, 0.015, 0.18, 4, (0, hb["ymin"] + 0.02, hb["zmax"] - 0.14), rot=(0, 0, math.radians(45)), mat=m_gold),
        ck.add_sphere("AliTiaraGem", 0.048, (0, hb["ymin"] - 0.01, hb["zmax"] - 0.22), (0.85, 0.5, 1.2), mat=m_sky),
        # Graceful flowing white head veil draped over back & shoulders
        ck.add_sphere("AliVeilTop", 0.49, (0, 0.08, hb["zmax"] - 0.10), (1.08, 1.06, 0.62), seg=12, ring=8, mat=m_veil),
        ck.add_cone("AliVeilBack", 0.44, 0.34, 1.06, 10, (0, hb["ymax"] + 0.04, hb["cz"] - 0.30),
                    rot=(math.radians(10), 0, 0), scale=(1.22, 0.36, 1.0), mat=m_veil),
    ]
    for side in (-1, 1):
        h_parts.append(ck.add_cone(f"AliLock_{side}", 0.11, 0.05, 0.54, 7, (side * 0.38, -0.08, hb["cz"] - 0.12), mat=m_hair))
    ck.bind_object_to_bone(ck.join_objects(h_parts, "Alicia_VeilTiara"), arm, "head")

    c_parts = [
        ck.add_torus("AliCapeletTrim", 0.34, 0.032, (0, 0.0, 1.12), scale=(1.15, 1.02, 0.72), mat=m_gold),
        ck.add_sphere("AliBrooch", 0.078, (0, -0.34, 1.00), (0.85, 0.48, 1.2), mat=m_sky),
        ck.add_box("AliCrossV", (0.04, 0.03, 0.22), (0, -0.31, 0.66), mat=m_gold),
        ck.add_box("AliCrossH", (0.14, 0.03, 0.04), (0, -0.31, 0.70), mat=m_gold),
    ]
    ck.bind_object_to_bone(ck.join_objects(c_parts, "Alicia_Vestments"), arm, "chest")

    out = OUT_DIR / "hero_saintess_alicia.glb"
    ck.finalize_and_export_character(arm, out, arm_scale)
    return out


def build_demon_king_grum():
    bpy.ops.wm.read_factory_settings(use_empty=True)
    bpy.ops.import_scene.gltf(filepath=str(ck.KAYKIT_CHARS / "Barbarian.glb"))
    arm = bpy.data.objects["Rig"]
    arm.data.pose_position = 'REST'
    bpy.context.view_layer.update()

    keep = {"Barbarian_Head", "Barbarian_Body", "Barbarian_ArmLeft", "Barbarian_ArmRight", "Barbarian_LegLeft", "Barbarian_LegRight"}
    ck.remove_kaykit_extras(keep)
    ck.reshape_body_preset("Barbarian", "broad_male")
    arm_scale = (1.26, 1.26, 1.28)
    bpy.context.view_layer.update()

    tex = ck.recolor_kaykit_atlas(
        ck.KAYKIT_TEXS / "barbarian_texture.png",
        ck.CHAR_TEX_DIR / "grum_demon_king_texture.png",
        {
            (0, 0): ((116, 102, 124), (84, 72, 92)),     # Dusky charcoal-purple demon skin
            (1, 0): ((196, 194, 200), (144, 142, 150)),  # Silver-grey hair & beard
            (2, 0): ((255, 204, 112), (218, 134, 42)),   # Warm amber eyes
            (3, 0): ((206, 162, 68), (138, 104, 38)),    # Antique gold
            (6, 0): ((54, 48, 60), (34, 30, 40)),        # Obsidian armor straps
            (7, 0): ((42, 36, 48), (24, 20, 28)),        # Dark boots
            (0, 1): ((58, 46, 62), (36, 28, 40)),        # Dark royal armor
            (1, 1): ((116, 102, 124), (84, 72, 92)),     # Muscular demon arms
            (2, 1): ((148, 38, 44), (96, 22, 26)),       # Crimson royal trim
            (7, 2): ((116, 102, 124), (84, 72, 92)),     # Hands
            (3, 2): ((48, 38, 48), (28, 22, 30)),        # Dark trousers
        },
    )
    ck.swap_character_texture(tex, "grum_demon_king_mat")

    m_horn = ru.make_solid_material("grum_horn", (0.18, 0.14, 0.19), roughness=0.42, metallic=0.22)
    m_grey = ru.make_solid_material("grum_silver_beard", (0.76, 0.74, 0.78), roughness=0.80)
    m_skin = ru.make_solid_material("grum_skin", (0.42, 0.36, 0.46), roughness=0.72)
    m_fur = ru.make_solid_material("grum_fur", (0.28, 0.18, 0.14), roughness=0.90)
    m_cape = ru.make_solid_material("grum_cape", (0.50, 0.12, 0.14), roughness=0.82)
    m_obs = ru.make_solid_material("grum_obsidian", (0.16, 0.14, 0.20), roughness=0.34, metallic=0.78)
    m_gold = ru.make_solid_material("grum_gold", (0.82, 0.62, 0.22), roughness=0.28, metallic=0.86)
    m_ruby = ru.make_solid_material("grum_ruby", (0.94, 0.16, 0.22), roughness=0.14, emission_strength=0.85)

    hb = ck.measure_head_rest(bpy.data.objects["Barbarian_Head"])
    h_parts = [
        ck.add_sphere("GrumHair", 0.47, (0, 0.06, hb["zmax"] - 0.14), (1.06, 1.04, 0.64), seg=12, ring=8, mat=m_grey),
        ck.add_cone("GrumHairBack", 0.36, 0.20, 0.62, 8, (0, hb["ymax"] + 0.02, hb["cz"] - 0.06),
                    rot=(math.radians(18), 0, 0), scale=(1.1, 0.5, 1.0), mat=m_grey),
        # Long thick majestic silver-grey beard below eyes!
        ck.add_sphere("GrumMustL", 0.11, (-0.11, hb["nose_y"] + 0.00, hb["cz"] - 0.16), (1.2, 0.6, 0.55), rot=(0, 0.3, 0), mat=m_grey),
        ck.add_sphere("GrumMustR", 0.11, (0.11, hb["nose_y"] + 0.00, hb["cz"] - 0.16), (1.2, 0.6, 0.55), rot=(0, -0.3, 0), mat=m_grey),
        ck.add_cone("GrumBeard", 0.30, 0.08, 0.72, 8, (0, hb["nose_y"] + 0.08, hb["zmin"] - 0.16),
                    rot=(math.radians(6), 0, 0), scale=(1.12, 0.58, 1.0), mat=m_grey),
    ]
    for side in (-1, 1):
        # Pointed demon ears
        h_parts.append(ck.add_cone(f"DemonEar_{side}", 0.09, 0.015, 0.36, 6, (side * 0.48, 0.02, hb["cz"] + 0.02),
                                   rot=(0, math.radians(side * 78), math.radians(-side * 16)), scale=(0.6, 1.0, 1.0), mat=m_skin))
        # Massive sweeping bull/demon horns outward then soaring upward!
        pts = [
            (side * 0.25, -0.02, hb["zmax"] - 0.06, 0.125, m_horn),
            (side * 0.50, -0.02, hb["zmax"] + 0.04, 0.105, m_horn),
            (side * 0.70, 0.02, hb["zmax"] + 0.24, 0.082, m_horn),
            (side * 0.66, 0.06, hb["zmax"] + 0.52, 0.056, m_horn),
            (side * 0.48, 0.08, hb["zmax"] + 0.68, 0.022, m_horn),
        ]
        h_parts.extend(build_chain(f"GrumHorn_{side}", pts, seg=8))
    ck.bind_object_to_bone(ck.join_objects(h_parts, "Grum_HornsAndBeard"), arm, "head")

    c_parts = [
        ck.add_torus("GrumFurMantle", 0.44, 0.145, (0, 0.02, 1.15), scale=(1.22, 1.08, 0.85), mat=m_fur),
        ck.add_sphere("GrumRuby", 0.088, (0, -0.45, 0.96), (0.95, 0.5, 1.15), mat=m_ruby),
        ck.add_torus("GrumRubyRim", 0.105, 0.024, (0, -0.44, 0.96), rot=(math.radians(90), 0, 0), mat=m_gold),
        # Sweeping crimson-burgundy royal cape weighted to chest
        ck.add_box("GrumCape", (1.06, 0.10, 1.12), (0, 0.40, 0.66), rot=(math.radians(-10), 0, 0), mat=m_cape, bevel=0.03),
    ]
    for side in (-1, 1):
        c_parts.append(ck.add_sphere(f"GrumPauld_{side}", 0.31, (side * 0.58, 0.0, 1.12), (1.08, 1.14, 0.82),
                                     rot=(0, math.radians(side * 24), 0), seg=10, ring=7, mat=m_obs))
        c_parts.append(ck.add_cone(f"GrumSpike_{side}", 0.075, 0.015, 0.28, 5, (side * 0.72, 0.0, 1.28),
                                   rot=(0, math.radians(side * 38), 0), mat=m_gold))
    ck.bind_object_to_bone(ck.join_objects(c_parts, "Grum_RoyalArmorCape"), arm, "chest")

    out = OUT_DIR / "hero_demon_king_grum.glb"
    ck.finalize_and_export_character(arm, out, arm_scale)
    return out


if __name__ == "__main__":
    p_seph = build_goddess_sephia()
    p_ryan = build_ryan_paladin()
    p_ali = build_saintess_alicia()
    p_grum = build_demon_king_grum()
    specs = [
        (p_seph, "Goddess Sephia", -3.6, "Idle_Rig", ()),
        (p_ryan, "Hero Ryan", -1.2, "Cheer_Rig", ()),
        (p_ali, "Saintess Alicia", 1.2, "Idle_Rig", ()),
        (p_grum, "Demon King Grum", 3.8, "Idle_Rig", ()),
    ]
    ck.render_lineup_and_save_blend(
        specs, OUT_BLEND, OUT_PREV,
        "Wave 3 Pack F2 — Three Realms Key Heroes (All Preserve 76 KayKit Animations)",
        "Goddess Sephia  |  Hero Ryan  |  Saintess Alicia  |  Old Demon King Grum",
    )
