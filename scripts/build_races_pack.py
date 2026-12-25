"""Build Wave 2 Pack D — 4 Rigged Multi-Race Characters (preserving all 76 KayKit animations each!):
1. models/characters/race_human_blacksmith_male.glb (Broad muscular European golden-blonde bearded blacksmith + olive scarf)
2. models/characters/race_dwarf_smith.glb           (Stout broad copper-bearded dwarf smith + brass goggles)
3. models/characters/race_elf_mage_male.glb         (Tall slender silver-haired elf mage + pointed ears & leaf circlet)
4. models/characters/race_goblin_shaman.glb         (Compact green goblin shaman + wide pointed ears, fangs & feather band)
Also saves compact blend/races_lineup.blend and renders previews/08_races_lineup_25d.png.
"""
import math
from pathlib import Path
import sys

import bpy

BASE_DIR = Path(__file__).resolve().parent.parent
sys.path.insert(0, str(BASE_DIR / "scripts"))
import render_utils as ru
import char_kitbash_utils as ck

PUV = ck.load_palette_uv()
OUT_DIR = BASE_DIR / "models" / "characters"
OUT_BLEND = BASE_DIR / "blend" / "races_lineup.blend"
OUT_PREV = BASE_DIR / "previews" / "08_races_lineup_25d.png"


def build_human_blacksmith_male():
    bpy.ops.wm.read_factory_settings(use_empty=True)
    bpy.ops.import_scene.gltf(filepath=str(ck.KAYKIT_CHARS / "Barbarian.glb"))
    arm = bpy.data.objects["Rig"]
    arm.data.pose_position = 'REST'
    bpy.context.view_layer.update()

    keep = {"Barbarian_Head", "Barbarian_Body", "Barbarian_ArmLeft", "Barbarian_ArmRight", "Barbarian_LegLeft", "Barbarian_LegRight"}
    ck.remove_kaykit_extras(keep)
    arm_scale = ck.reshape_body_preset("Barbarian", "broad_male")
    bpy.context.view_layer.update()

    # Matching our thick-painted portrait: fair warm skin, golden blonde hair/beard, cream linen shirt, leather apron, olive scarf!
    tex = ck.recolor_kaykit_atlas(
        ck.KAYKIT_TEXS / "barbarian_texture.png",
        ck.CHAR_TEX_DIR / "human_blacksmith_texture.png",
        {
            (0, 0): ((242, 198, 166), (218, 168, 134)),   # Fair warm skin
            (1, 0): ((236, 196, 108), (194, 148, 66)),    # Golden blonde hair/beard base
            (2, 0): ((42, 30, 22), (24, 18, 14)),         # Warm dark eyes
            (3, 0): ((228, 186, 94), (160, 120, 48)),     # Brass buckle
            (6, 0): ((124, 78, 48), (82, 48, 28)),        # Dark leather blacksmith apron/straps
            (7, 0): ((96, 62, 38), (64, 40, 24)),         # Deep brown apron/boots
            (0, 1): ((236, 226, 206), (206, 192, 168)),   # Cream linen shirt
            (1, 1): ((232, 188, 154), (202, 152, 118)),   # Sun-tanned muscular forearms
            (2, 1): ((232, 218, 194), (206, 188, 160)),   # Tunic trim
            (7, 2): ((234, 190, 156), (206, 156, 122)),   # Muscular hands
            (3, 2): ((102, 74, 52), (68, 48, 32)),        # Sturdy work pants
        },
    )
    ck.swap_character_texture(tex, "human_blacksmith_mat")
    p_mat = ru.make_palette_material("human_acc_mat", ck.PALETTE_PNG, roughness=0.78, specular=0.22)
    m_hair = ru.make_solid_material("human_blonde_mat", (0.86, 0.68, 0.30), roughness=0.76)
    m_olive = ru.make_solid_material("human_olive_scarf_mat", (0.30, 0.42, 0.28), roughness=0.86)

    hb = ck.measure_head_rest(bpy.data.objects["Barbarian_Head"])
    # Fluffy medium-long European golden blonde hair covering crown, sides & back nape!
    hair_parts = [
        ck.add_sphere("HairCap", 0.48, (0, 0.04, hb["zmax"] - 0.14), (1.06, 1.04, 0.68), seg=12, ring=8, mat=m_hair),
        ck.add_sphere("HairBangL", 0.18, (-0.22, hb["ymin"] + 0.06, hb["zmax"] - 0.24), (1.15, 0.62, 0.72), rot=(0, 0.3, 0.2), mat=m_hair),
        ck.add_sphere("HairBangR", 0.18, (0.20, hb["ymin"] + 0.06, hb["zmax"] - 0.24), (1.20, 0.62, 0.72), rot=(0, -0.3, -0.2), mat=m_hair),
        ck.add_sphere("HairBack", 0.38, (0, hb["ymax"] - 0.04, hb["cz"] - 0.02), (1.06, 0.46, 0.86), seg=12, ring=8, mat=m_hair),
    ]
    for side in (-1, 1):
        hair_parts.append(ck.add_sphere(f"HairSide_{side}", 0.18, (side * 0.45, 0.04, hb["cz"] + 0.02), (0.62, 1.15, 1.35), seg=10, ring=7, mat=m_hair))
    # Full thick golden blonde beard & mustache tucked slightly lower so warm eyes & nose peek out clearly!
    hair_parts.append(ck.add_sphere("BeardMain", 0.27, (0, hb["nose_y"] + 0.12, hb["zmin"] + 0.11), (1.16, 0.62, 0.74), seg=10, ring=7, mat=m_hair))
    hair_parts.append(ck.add_sphere("MustacheL", 0.10, (-0.11, hb["nose_y"] + 0.00, hb["cz"] - 0.17), (1.2, 0.58, 0.58), rot=(0, 0.35, 0), mat=m_hair))
    hair_parts.append(ck.add_sphere("MustacheR", 0.10, (0.11, hb["nose_y"] + 0.00, hb["cz"] - 0.17), (1.2, 0.58, 0.58), rot=(0, -0.35, 0), mat=m_hair))
    hair_obj = ck.join_objects(hair_parts, "Human_HairAndBeard")
    ck.bind_object_to_bone(hair_obj, arm, "head")

    # Cozy olive-green draped collar scarf matching portrait
    bpy.ops.mesh.primitive_torus_add(major_radius=0.34, minor_radius=0.10, major_segments=14, minor_segments=8,
                                    location=(0, 0.01, 1.185), rotation=(math.radians(5), 0, 0))
    sc = bpy.context.active_object
    sc.scale = (1.14, 1.05, 0.92)
    bpy.ops.object.transform_apply(location=False, rotation=False, scale=True)
    ru.set_flat_shading(sc, True)
    sc.data.materials.append(m_olive)
    sc_tail = ck.add_box("ScarfTail", (0.16, 0.06, 0.32), (-0.12, -0.37, 1.02), rot=(math.radians(-14), 0.15, -0.1), mat=m_olive, bevel=0.018)
    scarf_obj = ck.join_objects([sc, sc_tail], "Human_OliveScarf")
    ck.bind_object_to_bone(scarf_obj, arm, "chest")

    out = OUT_DIR / "race_human_blacksmith_male.glb"
    ck.finalize_and_export_character(arm, out, arm_scale)
    return out


def build_dwarf_smith():
    bpy.ops.wm.read_factory_settings(use_empty=True)
    bpy.ops.import_scene.gltf(filepath=str(ck.KAYKIT_CHARS / "Knight.glb"))
    arm = bpy.data.objects["Rig"]
    arm.data.pose_position = 'REST'
    bpy.context.view_layer.update()

    keep = {"Knight_Head", "Knight_Body", "Knight_ArmLeft", "Knight_ArmRight", "Knight_LegLeft", "Knight_LegRight"}
    ck.remove_kaykit_extras(keep)
    arm_scale = ck.reshape_body_preset("Knight", "stout_dwarf")
    bpy.context.view_layer.update()

    tex = ck.recolor_kaykit_atlas(
        ck.KAYKIT_TEXS / "knight_texture.png",
        ck.CHAR_TEX_DIR / "dwarf_smith_texture.png",
        {
            (0, 0): ((238, 184, 152), (212, 154, 122)),
            (1, 0): ((192, 86, 40), (140, 56, 24)),
            (3, 0): ((144, 114, 78), (94, 72, 48)),
            (6, 0): ((112, 68, 40), (74, 42, 24)),
            (7, 0): ((88, 92, 102), (58, 60, 68)),
            (7, 1): ((92, 64, 42), (62, 42, 28)),
            (2, 1): ((208, 166, 90), (156, 118, 56)),
        },
    )
    ck.swap_character_texture(tex, "dwarf_smith_mat")
    m_beard = ru.make_solid_material("dwarf_copper_mat", (0.72, 0.28, 0.12), roughness=0.78)
    m_gold = ru.make_solid_material("dwarf_brass_mat", (0.86, 0.64, 0.22), roughness=0.28, metallic=0.82)
    m_leath = ru.make_solid_material("dwarf_leather_mat", (0.34, 0.20, 0.12), roughness=0.80)
    m_lens = ru.make_solid_material("dwarf_lens_mat", (0.36, 0.86, 0.96), roughness=0.14, emission_strength=0.45)

    hb = ck.measure_head_rest(bpy.data.objects["Knight_Head"])
    # Snug ROUND leather smith headband torus hugging head instead of square box!
    bpy.ops.mesh.primitive_torus_add(major_radius=0.44, minor_radius=0.068, major_segments=18, minor_segments=8,
                                    location=(0, -0.02, hb["zmax"] - 0.25))
    band = bpy.context.active_object
    band.scale = (1.06, 1.02, 1.05)
    bpy.ops.object.transform_apply(location=False, rotation=False, scale=True)
    ru.set_flat_shading(band, False)
    band.data.materials.append(m_leath)

    parts = [
        band,
        ck.add_sphere("HairCap", 0.45, (0, 0.02, hb["zmax"] - 0.14), (1.04, 1.02, 0.62), seg=12, ring=8, mat=m_beard),
        ck.add_sphere("BeardCheek", 0.34, (0, hb["nose_y"] + 0.14, hb["zmin"] + 0.14), (1.16, 0.72, 0.78), seg=10, ring=7, mat=m_beard),
        ck.add_sphere("MustacheL", 0.125, (-0.12, hb["nose_y"] - 0.01, hb["cz"] - 0.15), (1.30, 0.62, 0.56), rot=(0, 0.32, 0), mat=m_beard),
        ck.add_sphere("MustacheR", 0.125, (0.12, hb["nose_y"] - 0.01, hb["cz"] - 0.15), (1.30, 0.62, 0.56), rot=(0, -0.32, 0), mat=m_beard),
        ck.add_cone("BraidL", 0.13, 0.065, 0.54, 8, (-0.15, hb["nose_y"] + 0.06, hb["zmin"] - 0.12), rot=(math.radians(8), 0.12, 0), mat=m_beard),
        ck.add_cone("BraidR", 0.13, 0.065, 0.54, 8, (0.15, hb["nose_y"] + 0.06, hb["zmin"] - 0.12), rot=(math.radians(8), -0.12, 0), mat=m_beard),
        ck.add_cone("BraidRingL", 0.115, 0.115, 0.08, 8, (-0.16, hb["nose_y"] + 0.06, hb["zmin"] - 0.14), mat=m_gold),
        ck.add_cone("BraidRingR", 0.115, 0.115, 0.08, 8, (0.16, hb["nose_y"] + 0.06, hb["zmin"] - 0.14), mat=m_gold),
        ck.add_sphere("HairBack", 0.36, (0, hb["ymax"] - 0.05, hb["cz"] + 0.00), (1.12, 0.48, 0.72), seg=10, ring=7, mat=m_beard),
    ]
    for side in (-1, 1):
        parts.append(ck.add_cone(f"GogRim_{side}", 0.135, 0.135, 0.10, 12, (side * 0.18, hb["ymin"] + 0.01, hb["zmax"] - 0.25),
                                 rot=(math.radians(90), 0, 0), mat=m_gold))
        parts.append(ck.add_cone(f"GogLens_{side}", 0.10, 0.10, 0.12, 12, (side * 0.18, hb["ymin"] + 0.00, hb["zmax"] - 0.25),
                                 rot=(math.radians(90), 0, 0), mat=m_lens))

    head_acc = ck.join_objects(parts, "Dwarf_BeardAndGoggles")
    ck.bind_object_to_bone(head_acc, arm, "head")

    out = OUT_DIR / "race_dwarf_smith.glb"
    ck.finalize_and_export_character(arm, out, arm_scale)
    return out


def build_elf_mage_male():
    bpy.ops.wm.read_factory_settings(use_empty=True)
    bpy.ops.import_scene.gltf(filepath=str(ck.KAYKIT_CHARS / "Mage.glb"))
    arm = bpy.data.objects["Rig"]
    arm.data.pose_position = 'REST'
    bpy.context.view_layer.update()

    keep = {"Mage_Head", "Mage_Body", "Mage_ArmLeft", "Mage_ArmRight", "Mage_LegLeft", "Mage_LegRight", "Mage_Cape"}
    ck.remove_kaykit_extras(keep)
    arm_scale = ck.reshape_body_preset("Mage", "tall_elf")
    bpy.context.view_layer.update()

    tex = ck.recolor_kaykit_atlas(
        ck.KAYKIT_TEXS / "mage_texture.png",
        ck.CHAR_TEX_DIR / "elf_mage_texture.png",
        {
            (0, 0): ((246, 214, 188), (224, 186, 158)),
            (1, 0): ((222, 204, 166), (186, 166, 128)),   # Warm champagne-blonde hair (pops cleanly off light bg!)
            (0, 1): ((64, 124, 86), (40, 86, 58)),
            (1, 1): ((216, 198, 156), (180, 160, 122)),
            (2, 1): ((106, 152, 108), (72, 110, 74)),
            (5, 0): ((226, 186, 90), (168, 130, 50)),
            (3, 0): ((236, 198, 104), (174, 138, 56)),
            (4, 0): ((242, 232, 206), (208, 196, 168)),
            (3, 2): ((96, 72, 48), (64, 46, 30)),
        },
    )
    ck.swap_character_texture(tex, "elf_mage_mat")
    m_hair = ru.make_solid_material("elf_champagne_hair_mat", (0.86, 0.78, 0.62), roughness=0.70)
    m_skin = ru.make_solid_material("elf_skin_mat", (0.95, 0.82, 0.72), roughness=0.72)
    m_gold = ru.make_solid_material("elf_gold_mat", (0.92, 0.72, 0.24), roughness=0.26, metallic=0.86)
    m_leaf = ru.make_solid_material("elf_emerald_mat", (0.28, 0.74, 0.42), roughness=0.26, emission_strength=0.22)

    hb = ck.measure_head_rest(bpy.data.objects["Mage_Head"])
    # Curved golden circlet ring hugging elf brow cleanly
    bpy.ops.mesh.primitive_torus_add(major_radius=0.415, minor_radius=0.032, major_segments=18, minor_segments=6,
                                    location=(0, -0.02, hb["zmax"] - 0.28))
    circ = bpy.context.active_object
    circ.scale = (1.06, 1.04, 1.0)
    bpy.ops.object.transform_apply(location=False, rotation=False, scale=True)
    ru.set_flat_shading(circ, False)
    circ.data.materials.append(m_gold)

    parts = [
        circ,
        ck.add_cone("ElfEarL", 0.085, 0.015, 0.42, 6, (hb["xmax"] + 0.12, -0.02, hb["cz"] + 0.02),
                    rot=(math.radians(-12), math.radians(74), math.radians(-18)), scale=(0.65, 1.0, 1.0), mat=m_skin),
        ck.add_cone("ElfEarR", 0.085, 0.015, 0.42, 6, (hb["xmin"] - 0.12, -0.02, hb["cz"] + 0.02),
                    rot=(math.radians(-12), math.radians(-74), math.radians(18)), scale=(0.65, 1.0, 1.0), mat=m_skin),
        ck.add_sphere("HairCap", 0.46, (0, 0.04, hb["zmax"] - 0.14), (1.03, 1.04, 0.65), seg=12, ring=8, mat=m_hair),
        # Graceful tapered rounded hair drape instead of flat white block
        ck.add_cone("HairBackTaper", 0.30, 0.16, 0.72, 10, (0, hb["ymax"] - 0.02, hb["cz"] - 0.18),
                    rot=(math.radians(12), 0, 0), scale=(1.15, 0.42, 1.0), mat=m_hair),
        ck.add_sphere("CircletGem", 0.055, (0, hb["ymin"] + 0.00, hb["zmax"] - 0.28), (0.85, 0.6, 1.2), mat=m_leaf),
    ]
    head_acc = ck.join_objects(parts, "Elf_EarsHairCirclet")
    ck.bind_object_to_bone(head_acc, arm, "head")

    out = OUT_DIR / "race_elf_mage_male.glb"
    ck.finalize_and_export_character(arm, out, arm_scale)
    return out


def build_goblin_shaman():
    bpy.ops.wm.read_factory_settings(use_empty=True)
    bpy.ops.import_scene.gltf(filepath=str(ck.KAYKIT_CHARS / "Rogue.glb"))
    arm = bpy.data.objects["Rig"]
    arm.data.pose_position = 'REST'
    bpy.context.view_layer.update()

    keep = {"Rogue_Head", "Rogue_Body", "Rogue_ArmLeft", "Rogue_ArmRight", "Rogue_LegLeft", "Rogue_LegRight", "Rogue_Cape"}
    ck.remove_kaykit_extras(keep)
    arm_scale = ck.reshape_body_preset("Rogue", "goblin")
    bpy.context.view_layer.update()

    tex = ck.recolor_kaykit_atlas(
        ck.KAYKIT_TEXS / "rogue_texture.png",
        ck.CHAR_TEX_DIR / "goblin_shaman_texture.png",
        {
            (0, 0): ((126, 178, 86), (86, 134, 54)),
            (1, 0): ((66, 54, 46), (42, 34, 28)),
            (0, 1): ((196, 138, 72), (144, 94, 44)),
            (1, 1): ((148, 66, 54), (96, 40, 32)),
            (5, 2): ((122, 172, 82), (82, 128, 52)),
            (6, 0): ((106, 68, 40), (68, 42, 24)),
            (3, 2): ((92, 66, 42), (62, 44, 28)),
        },
    )
    ck.swap_character_texture(tex, "goblin_shaman_mat")
    m_skin = ru.make_solid_material("goblin_green_mat", (0.42, 0.64, 0.28), roughness=0.76)
    m_bone = ru.make_solid_material("goblin_bone_mat", (0.94, 0.90, 0.78), roughness=0.60)
    m_feath1 = ru.make_solid_material("goblin_feather_red_mat", (0.86, 0.30, 0.24), roughness=0.72)
    m_feath2 = ru.make_solid_material("goblin_feather_teal_mat", (0.24, 0.78, 0.76), roughness=0.72)
    m_rope = ru.make_solid_material("goblin_rope_mat", (0.58, 0.40, 0.22), roughness=0.86)

    hb = ck.measure_head_rest(bpy.data.objects["Rogue_Head"])
    # Snug ROUND rope headband torus hugging goblin skull cleanly!
    bpy.ops.mesh.primitive_torus_add(major_radius=0.465, minor_radius=0.056, major_segments=18, minor_segments=8,
                                    location=(0, -0.02, hb["zmax"] - 0.24))
    band = bpy.context.active_object
    band.scale = (1.06, 1.02, 1.0)
    bpy.ops.object.transform_apply(location=False, rotation=False, scale=True)
    ru.set_flat_shading(band, False)
    band.data.materials.append(m_rope)

    parts = [
        band,
        ck.add_cone("GobEarL", 0.14, 0.02, 0.56, 6, (hb["xmax"] + 0.18, -0.02, hb["cz"] - 0.04),
                    rot=(0, math.radians(88), math.radians(-10)), scale=(0.65, 1.0, 1.0), mat=m_skin),
        ck.add_cone("GobEarR", 0.14, 0.02, 0.56, 6, (hb["xmin"] - 0.18, -0.02, hb["cz"] - 0.04),
                    rot=(0, math.radians(-88), math.radians(10)), scale=(0.65, 1.0, 1.0), mat=m_skin),
        ck.add_sphere("GobNose", 0.125, (0, hb["nose_y"] - 0.04, hb["cz"] - 0.06), (0.92, 1.18, 0.85), mat=m_skin),
        ck.add_cone("FangL", 0.036, 0.008, 0.11, 5, (-0.11, hb["nose_y"] + 0.01, hb["cz"] - 0.24), rot=(math.radians(-15), 0, 0), mat=m_bone),
        ck.add_cone("FangR", 0.036, 0.008, 0.11, 5, (0.11, hb["nose_y"] + 0.01, hb["cz"] - 0.24), rot=(math.radians(-15), 0, 0), mat=m_bone),
        ck.add_sphere("BoneCharm", 0.075, (0, hb["ymin"] + 0.00, hb["zmax"] - 0.24), (1.3, 0.6, 0.7), mat=m_bone),
        ck.add_box("Feather1", (0.10, 0.04, 0.42), (-0.36, 0.02, hb["zmax"] + 0.02), rot=(0, -0.35, 0.2), mat=m_feath1, bevel=0.015),
        ck.add_box("Feather2", (0.09, 0.04, 0.36), (-0.45, 0.06, hb["zmax"] - 0.06), rot=(0, -0.62, 0.2), mat=m_feath2, bevel=0.015),
    ]
    head_acc = ck.join_objects(parts, "Goblin_ShamanFeatures")
    ck.bind_object_to_bone(head_acc, arm, "head")

    out = OUT_DIR / "race_goblin_shaman.glb"
    ck.finalize_and_export_character(arm, out, arm_scale)
    return out


if __name__ == "__main__":
    p_hum = build_human_blacksmith_male()
    p_dwf = build_dwarf_smith()
    p_elf = build_elf_mage_male()
    p_gob = build_goblin_shaman()
    specs = [
        (ck.KAYKIT_CHARS / "Barbarian.glb", "KayKit Ref", -4.0, "Idle_Rig", ("Icosphere", "1H_Axe_Offhand", "2H_Axe", "Mug", "Barbarian_Round_Shield")),
        (p_hum, "Human Smith (Broad)", -1.9, "Cheer_Rig", ()),
        (p_dwf, "Dwarf Smith (Stout)", 0.2, "Idle_Rig", ()),
        (p_elf, "Elf Mage (Tall)", 2.1, "Idle_Rig", ()),
        (p_gob, "Goblin Shaman (Small)", 3.8, "Cheer_Rig", ()),
    ]
    ck.render_lineup_and_save_blend(
        specs, OUT_BLEND, OUT_PREV,
        "Wave 2 Pack D — Multi-Race Rigged Characters (All Preserve 76 KayKit Animations)",
        "Standard KayKit Ref  |  Broad Human Blacksmith  |  Stout Dwarf Smith  |  Tall Elf Mage  |  Compact Goblin Shaman",
    )
