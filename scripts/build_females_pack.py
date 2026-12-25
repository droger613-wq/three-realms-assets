"""Build Wave 2 Pack E — 4 Slim Female Rigged Characters (preset 'slim_female', preserving all 76 KayKit animations!):
1. models/characters/female_elf_archer.glb     (Pointed elf ears, honey hair, teal tunic, back arrow quiver)
2. models/characters/female_mage_healer.glb    (Sky-blue witch hat w/ gold star pin, side braids, ivory/coral robe)
3. models/characters/female_knight_paladin.glb (Pearl-silver & gold armor, crimson cape, flowing ponytail & tiara)
4. models/characters/female_cat_beastwoman.glb (Perky cat ears, cream-caramel fur, shopkeeper apron & curved cat tail)
Also saves compact blend/females_lineup.blend and renders previews/09_females_lineup_25d.png (comparing against Lika & Big Baru!).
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
OUT_BLEND = BASE_DIR / "blend" / "females_lineup.blend"
OUT_PREV = BASE_DIR / "previews" / "09_females_lineup_25d.png"


def build_female_elf_archer():
    bpy.ops.wm.read_factory_settings(use_empty=True)
    bpy.ops.import_scene.gltf(filepath=str(ck.KAYKIT_CHARS / "Rogue.glb"))
    arm = bpy.data.objects["Rig"]
    arm.data.pose_position = 'REST'
    bpy.context.view_layer.update()

    keep = {"Rogue_Head", "Rogue_Body", "Rogue_ArmLeft", "Rogue_ArmRight", "Rogue_LegLeft", "Rogue_LegRight", "Rogue_Cape"}
    ck.remove_kaykit_extras(keep)
    arm_scale = ck.reshape_body_preset("Rogue", "slim_female")
    bpy.context.view_layer.update()

    tex = ck.recolor_kaykit_atlas(
        ck.KAYKIT_TEXS / "rogue_texture.png",
        ck.CHAR_TEX_DIR / "female_elf_archer_texture.png",
        {
            (0, 0): ((246, 212, 186), (226, 186, 158)),   # Fair warm skin
            (1, 0): ((228, 182, 104), (186, 138, 68)),    # Honey-blonde hair
            (0, 1): ((64, 148, 132), (38, 104, 92)),      # Forest-teal archer tunic
            (1, 1): ((92, 168, 118), (58, 118, 78)),      # Emerald cloak
            (5, 2): ((126, 86, 56), (86, 56, 36)),        # Leather archer gloves
            (6, 0): ((122, 78, 48), (82, 50, 30)),        # Belt
            (3, 2): ((102, 72, 48), (70, 48, 30)),        # Boots
        },
    )
    ck.swap_character_texture(tex, "female_elf_archer_mat")
    m_skin = ru.make_solid_material("f_elf_skin", (0.95, 0.82, 0.72), roughness=0.72)
    m_gold = ru.make_solid_material("f_elf_gold", (0.92, 0.74, 0.28), roughness=0.28, metallic=0.84)
    m_wood = ru.make_solid_material("f_quiver_wood", (0.48, 0.30, 0.18), roughness=0.78)
    m_fletch = ru.make_solid_material("f_arrow_fletch", (0.96, 0.92, 0.80), roughness=0.82)

    hb = ck.measure_head_rest(bpy.data.objects["Rogue_Head"])
    h_parts = [
        ck.add_cone("EarL", 0.08, 0.015, 0.38, 6, (hb["xmax"] + 0.10, -0.02, hb["cz"] + 0.02),
                    rot=(math.radians(-10), math.radians(74), math.radians(-16)), scale=(0.62, 1.0, 1.0), mat=m_skin),
        ck.add_cone("EarR", 0.08, 0.015, 0.38, 6, (hb["xmin"] - 0.10, -0.02, hb["cz"] + 0.02),
                    rot=(math.radians(-10), math.radians(-74), math.radians(16)), scale=(0.62, 1.0, 1.0), mat=m_skin),
        ck.add_box("Headband", (0.72, 0.14, 0.055), (0, hb["ymin"] + 0.04, hb["zmax"] - 0.30), mat=m_gold, bevel=0.012),
    ]
    ck.bind_object_to_bone(ck.join_objects(h_parts, "ElfArcher_HeadAcc"), arm, "head")

    # Compact wooden quiver with 3 fletched arrows slung diagonally on back (outside cape)
    q_parts = [
        ck.add_cone("Quiver", 0.11, 0.13, 0.56, 8, (0.14, 0.32, 0.92), rot=(math.radians(8), math.radians(24), 0), mat=m_wood),
    ]
    for ox in (-0.04, 0.0, 0.04):
        q_parts.append(ck.add_cone(f"Arrow_{ox}", 0.022, 0.022, 0.24, 6, (0.24 + ox, 0.34, 1.24), rot=(math.radians(8), math.radians(24), 0), mat=m_wood))
        q_parts.append(ck.add_box(f"Fletch_{ox}", (0.06, 0.015, 0.09), (0.27 + ox, 0.35, 1.32), rot=(math.radians(8), math.radians(24), 0), mat=m_fletch))
    ck.bind_object_to_bone(ck.join_objects(q_parts, "ElfArcher_Quiver"), arm, "chest")

    out = OUT_DIR / "female_elf_archer.glb"
    ck.finalize_and_export_character(arm, out, arm_scale)
    return out


def build_female_mage_healer():
    bpy.ops.wm.read_factory_settings(use_empty=True)
    bpy.ops.import_scene.gltf(filepath=str(ck.KAYKIT_CHARS / "Mage.glb"))
    arm = bpy.data.objects["Rig"]
    arm.data.pose_position = 'REST'
    bpy.context.view_layer.update()

    keep = {"Mage_Head", "Mage_Body", "Mage_ArmLeft", "Mage_ArmRight", "Mage_LegLeft", "Mage_LegRight", "Mage_Cape", "Mage_Hat"}
    ck.remove_kaykit_extras(keep)
    arm_scale = ck.reshape_body_preset("Mage", "slim_female")
    # Gently adjust Mage_Hat scale to match slimmed head (neck pivot Z=1.241)
    hat = bpy.data.objects.get("Mage_Hat")
    if hat:
        # Mage_Hat is bone-parented to 'head'; adjust vertex scale in place
        hat.scale = (0.92, 0.92, 0.92)
    bpy.context.view_layer.update()

    tex = ck.recolor_kaykit_atlas(
        ck.KAYKIT_TEXS / "mage_texture.png",
        ck.CHAR_TEX_DIR / "female_mage_healer_texture.png",
        {
            (0, 0): ((248, 214, 190), (226, 188, 162)),   # Fair warm skin
            (1, 0): ((238, 192, 134), (196, 148, 92)),    # Soft honey-peach blonde hair
            (0, 1): ((244, 238, 224), (212, 204, 188)),   # Ivory healer robe
            (1, 1): ((124, 186, 228), (78, 134, 182)),    # Sky-blue mage hat
            (2, 1): ((238, 152, 156), (196, 108, 114)),   # Pastel coral healer cloak
            (4, 0): ((124, 186, 228), (78, 134, 182)),    # Sky-blue sleeve cuffs
            (5, 0): ((242, 200, 96), (192, 148, 52)),     # Warm gold hat band
            (3, 0): ((242, 200, 96), (192, 148, 52)),     # Gold buttons/buckle
            (3, 2): ((132, 92, 62), (92, 62, 40)),        # Warm brown boots
        },
    )
    ck.swap_character_texture(tex, "female_healer_mat")
    m_hair = ru.make_solid_material("f_healer_hair", (0.90, 0.72, 0.46), roughness=0.72)
    m_gold = ru.make_solid_material("f_healer_gold", (0.98, 0.82, 0.28), roughness=0.22, metallic=0.65, emission_strength=0.45)

    hb = ck.measure_head_rest(bpy.data.objects["Mage_Head"])
    parts = []
    # Two cute braided blonde side locks draping gently over chest
    for side in (-1, 1):
        parts.append(ck.add_sphere(f"BraidTop_{side}", 0.12, (side * 0.36, -0.06, hb["cz"] - 0.16), (0.85, 0.85, 1.35), mat=m_hair))
        parts.append(ck.add_sphere(f"BraidMid_{side}", 0.10, (side * 0.34, -0.14, hb["cz"] - 0.34), (0.82, 0.82, 1.25), mat=m_hair))
        parts.append(ck.add_sphere(f"BraidTip_{side}", 0.08, (side * 0.32, -0.18, hb["cz"] - 0.48), (0.85, 0.85, 1.05), mat=m_hair))
    # Glowing gold star charm on front hat rim
    parts.append(ck.add_sphere("StarPin", 0.085, (0.0, hb["ymin"] - 0.02, hb["zmax"] - 0.14), (1.0, 0.55, 1.0), mat=m_gold))
    ck.bind_object_to_bone(ck.join_objects(parts, "Healer_BraidsAndPin"), arm, "head")

    out = OUT_DIR / "female_mage_healer.glb"
    ck.finalize_and_export_character(arm, out, arm_scale)
    return out


def build_female_knight_paladin():
    bpy.ops.wm.read_factory_settings(use_empty=True)
    bpy.ops.import_scene.gltf(filepath=str(ck.KAYKIT_CHARS / "Knight.glb"))
    arm = bpy.data.objects["Rig"]
    arm.data.pose_position = 'REST'
    bpy.context.view_layer.update()

    keep = {"Knight_Head", "Knight_Body", "Knight_ArmLeft", "Knight_ArmRight", "Knight_LegLeft", "Knight_LegRight", "Knight_Cape"}
    ck.remove_kaykit_extras(keep)
    arm_scale = ck.reshape_body_preset("Knight", "slim_female")
    bpy.context.view_layer.update()

    tex = ck.recolor_kaykit_atlas(
        ck.KAYKIT_TEXS / "knight_texture.png",
        ck.CHAR_TEX_DIR / "female_paladin_texture.png",
        {
            (0, 0): ((248, 214, 190), (226, 188, 162)),   # Fair warm skin
            (1, 0): ((186, 118, 66), (138, 82, 42)),      # Chestnut-gold hair
            (3, 0): ((228, 232, 238), (186, 192, 202)),   # Gleaming pearl-silver armor
            (7, 0): ((234, 194, 96), (176, 138, 52)),     # Gold paladin trim
            (0, 1): ((192, 68, 78), (134, 42, 50)),       # Crimson-rose paladin cape
            (6, 0): ((126, 80, 52), (86, 52, 32)),        # Leather straps
            (7, 1): ((112, 76, 52), (76, 48, 32)),        # Boots
        },
    )
    ck.swap_character_texture(tex, "female_paladin_mat")
    m_hair = ru.make_solid_material("f_pal_hair", (0.68, 0.42, 0.22), roughness=0.68)
    m_gold = ru.make_solid_material("f_pal_gold", (0.94, 0.76, 0.28), roughness=0.22, metallic=0.88)
    m_gem = ru.make_solid_material("f_pal_gem", (0.96, 0.36, 0.48), roughness=0.14, emission_strength=0.4)

    hb = ck.measure_head_rest(bpy.data.objects["Knight_Head"])
    parts = [
        ck.add_sphere("HairCap", 0.46, (0, 0.04, hb["zmax"] - 0.14), (1.03, 1.03, 0.68), seg=12, ring=8, mat=m_hair),
        # Flowing high ponytail sweeping cleanly back
        ck.add_cone("PonyTie", 0.11, 0.11, 0.09, 8, (0, hb["ymax"] - 0.02, hb["cz"] + 0.14), rot=(math.radians(38), 0, 0), mat=m_gold),
        ck.add_cone("PonytailA", 0.16, 0.10, 0.48, 8, (0, hb["ymax"] + 0.12, hb["cz"] - 0.04), rot=(math.radians(28), 0, 0), mat=m_hair),
        ck.add_cone("PonytailB", 0.11, 0.04, 0.36, 8, (0, hb["ymax"] + 0.20, hb["cz"] - 0.36), rot=(math.radians(12), 0, 0), mat=m_hair),
        # Slender golden paladin tiara / circlet
        ck.add_box("TiaraBand", (0.76, 0.12, 0.055), (0, hb["ymin"] + 0.05, hb["zmax"] - 0.28), mat=m_gold, bevel=0.012),
        ck.add_cone("TiaraPeak", 0.08, 0.015, 0.15, 4, (0, hb["ymin"] + 0.02, hb["zmax"] - 0.19), rot=(0, 0, math.radians(45)), mat=m_gold),
        ck.add_sphere("TiaraGem", 0.042, (0, hb["ymin"] - 0.01, hb["zmax"] - 0.25), (0.9, 0.6, 1.2), mat=m_gem),
    ]
    ck.bind_object_to_bone(ck.join_objects(parts, "Paladin_PonytailTiara"), arm, "head")

    out = OUT_DIR / "female_knight_paladin.glb"
    ck.finalize_and_export_character(arm, out, arm_scale)
    return out


def build_female_cat_beastwoman():
    bpy.ops.wm.read_factory_settings(use_empty=True)
    bpy.ops.import_scene.gltf(filepath=str(ck.KAYKIT_CHARS / "Rogue.glb"))
    arm = bpy.data.objects["Rig"]
    arm.data.pose_position = 'REST'
    bpy.context.view_layer.update()

    keep = {"Rogue_Head", "Rogue_Body", "Rogue_ArmLeft", "Rogue_ArmRight", "Rogue_LegLeft", "Rogue_LegRight"}
    ck.remove_kaykit_extras(keep)
    arm_scale = ck.reshape_body_preset("Rogue", "slim_female")
    bpy.context.view_layer.update()

    tex = ck.recolor_kaykit_atlas(
        ck.KAYKIT_TEXS / "rogue_texture.png",
        ck.CHAR_TEX_DIR / "female_cat_beastwoman_texture.png",
        {
            (0, 0): ((244, 212, 172), (222, 182, 138)),   # Warm cream-caramel cat fur
            (1, 0): ((156, 98, 60), (112, 68, 40)),       # Cinnamon-brown hair
            (0, 1): ((238, 162, 118), (196, 124, 84)),    # Cozy apricot shopkeeper dress
            (1, 1): ((248, 238, 222), (224, 210, 188)),   # Cream apron/collar
            (5, 2): ((240, 206, 164), (214, 176, 132)),   # Soft cream cat paws
            (6, 0): ((134, 86, 54), (92, 56, 34)),        # Leather waist belt
            (3, 2): ((124, 82, 54), (86, 54, 34)),        # Warm boots
        },
    )
    ck.swap_character_texture(tex, "female_cat_mat")
    m_fur = ru.make_solid_material("f_cat_fur", (0.64, 0.40, 0.24), roughness=0.78)
    m_cream = ru.make_solid_material("f_cat_cream", (0.96, 0.88, 0.76), roughness=0.80)
    m_nose = ru.make_solid_material("f_cat_nose", (0.92, 0.56, 0.60), roughness=0.58)

    hb = ck.measure_head_rest(bpy.data.objects["Rogue_Head"])
    h_parts = []
    for side in (-1, 1):
        ex = side * 0.27
        ey = -0.02
        ez = hb["zmax"] - 0.04
        h_parts.append(ck.add_cone(f"CatEar_{side}", 0.145, 0.025, 0.28, 5, (ex, ey, ez),
                                   rot=(math.radians(-6), math.radians(side * 22), 0), scale=(1.0, 0.55, 1.0), mat=m_fur))
        h_parts.append(ck.add_cone(f"CatInner_{side}", 0.095, 0.015, 0.20, 5, (ex, ey - 0.036, ez - 0.01),
                                   rot=(math.radians(-6), math.radians(side * 22), 0), scale=(0.9, 0.35, 0.9), mat=m_cream))
    h_parts.append(ck.add_sphere("CatNose", 0.044, (0, hb["nose_y"] - 0.03, hb["cz"] - 0.08), (1.2, 0.8, 0.8), mat=m_nose))
    ck.bind_object_to_bone(ck.join_objects(h_parts, "Cat_EarsAndNose"), arm, "head")

    # Graceful slender curved cat tail weighted to 'hips'
    t_pts = [
        (0.0, 0.20, 0.54, 0.056, m_fur),
        (0.0, 0.36, 0.52, 0.052, m_fur),
        (0.04, 0.50, 0.59, 0.048, m_fur),
        (0.08, 0.60, 0.72, 0.045, m_fur),
        (0.10, 0.64, 0.88, 0.043, m_cream),
        (0.08, 0.60, 1.02, 0.046, m_cream),
    ]
    t_parts = []
    for i, (tx, ty, tz, rad, mm) in enumerate(t_pts):
        if i < len(t_pts) - 1:
            nx, ny, nz = t_pts[i + 1][:3]
            d = Vector((nx - tx, ny - ty, nz - tz))
            mid = Vector((tx, ty, tz)) + d * 0.5
            q = d.normalized().to_track_quat('Z', 'Y')
            t_parts.append(ck.add_cone(f"CTail_{i}", rad, t_pts[i + 1][3] * 1.04, d.length * 1.38, 8, mid, rot=q.to_euler(), mat=mm))
        else:
            t_parts.append(ck.add_sphere("CTailTip", rad * 1.1, (tx, ty, tz), mat=mm))
    ck.bind_object_to_bone(ck.join_objects(t_parts, "Cat_Tail"), arm, "hips")

    out = OUT_DIR / "female_cat_beastwoman.glb"
    ck.finalize_and_export_character(arm, out, arm_scale)
    return out


if __name__ == "__main__":
    p_elf = build_female_elf_archer()
    p_mag = build_female_mage_healer()
    p_pal = build_female_knight_paladin()
    p_cat = build_female_cat_beastwoman()
    specs = [
        (BASE_DIR / "models/characters/female_lika_slim.glb", "Lika (Slim)", -4.3, "Idle_Rig", ()),
        (p_elf, "Elf Archer", -2.5, "Idle_Rig", ()),
        (p_mag, "Healer Mage", -0.8, "Idle_Rig", ()),
        (p_pal, "Paladin Knight", 0.9, "Cheer_Rig", ()),
        (p_cat, "Cat Beastwoman", 2.6, "Cheer_Rig", ()),
        (BASE_DIR / "models/characters/tiger_beastman_baru.glb", "Baru (Size Ref)", 4.6, "Idle_Rig", ()),
    ]
    ck.render_lineup_and_save_blend(
        specs, OUT_BLEND, OUT_PREV,
        "Wave 2 Pack E — 4 New Slim Female Rigged Characters (All Preserve 76 KayKit Animations)",
        "Lika  |  Elf Archer (Quiver)  |  Healer Mage (Braids)  |  Paladin Knight (Ponytail)  |  Cat Beastwoman  |  Baru Size Ref",
    )
