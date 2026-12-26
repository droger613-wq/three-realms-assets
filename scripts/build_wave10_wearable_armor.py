"""Build Wave 10 Wearable KayKit-Fit Armor (6 neutral-white tintable GLBs in models/armor_wearable/):
Each piece is centered at its EXACT KayKit bone head origin (0,0,0) so Bevy can parent directly to the bone
and multiply base_color_texture / base_color with Copper / Iron / Mithril / Orichalcum!
  - wear_helm.glb       -> bone 'head'       (0.000, 0.000, 1.241)
  - wear_chest.glb      -> bone 'spine'      (0.000, 0.000, 0.598)
  - wear_pauldron_l.glb -> bone 'upperarm.l' (+0.212, 0.000, 1.107)
  - wear_pauldron_r.glb -> bone 'upperarm.r' (-0.212, 0.000, 1.107)
  - wear_boot_l.glb     -> bone 'foot.l'     (+0.171, +0.019, +0.145)
  - wear_boot_r.glb     -> bone 'foot.r'     (-0.171, +0.019, +0.145)
Saves blend/wave10_wearable_armor.blend and previews/wave10_wearable_armor.png (includes mannequin fit check!).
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
import build_art_buildings_set1 as b1

OUT_DIR = BASE_DIR / "models" / "armor_wearable"
OUT_BLEND = BASE_DIR / "blend" / "wave10_wearable_armor.blend"
OUT_PREV = BASE_DIR / "previews" / "wave10_wearable_armor.png"
for d in (OUT_DIR, OUT_BLEND.parent, OUT_PREV.parent):
    d.mkdir(parents=True, exist_ok=True)


def _armor_mats():
    # Neutral light base colors so Bevy can cleanly tint 4 metal tiers (copper/iron/mithril/orichalcum)
    return (
        ah.srgb_mat("wa_plate", (228, 232, 238), roughness=0.28, metallic=0.82),
        ah.srgb_mat("wa_trim", (186, 192, 202), roughness=0.24, metallic=0.88),
        ah.srgb_mat("wa_leather", (128, 128, 134), roughness=0.72, metallic=0.10),
    )


def _export(parts, name, filename):
    obj = ck.join_objects(parts, name)
    bpy.ops.file.pack_all()
    out = OUT_DIR / filename
    bpy.ops.export_scene.gltf(filepath=str(out), export_format='GLB', export_yup=True, export_materials='EXPORT')
    print(f"Exported WEARABLE -> {out}")
    return out


def build_helm():
    # Origin = head bone (0, 0, 1.241); KayKit head spans z=[-0.075, +0.946], r~0.54
    bpy.ops.wm.read_factory_settings(use_empty=True)
    mp, mt, ml = _armor_mats()
    p = [
        b1.add_sph("HmDome", 0.59, (0, 0.04, 0.56), (1.02, 1.06, 0.78), swatch=None, mat=mp, seg=12, ring=8),
        b1.add_box("HmBand", (1.20, 1.18, 0.14), (0, 0.02, 0.48), swatch=None, mat=mt, bevel=0.025),
        b1.add_box("HmBack", (1.16, 0.24, 0.48), (0, 0.46, 0.26), swatch=None, mat=mp, bevel=0.03),
        b1.add_box("HmCheekL", (0.14, 0.46, 0.36), (0.54, 0.02, 0.24), swatch=None, mat=mp, bevel=0.025),
        b1.add_box("HmCheekR", (0.14, 0.46, 0.36), (-0.54, 0.02, 0.24), swatch=None, mat=mp, bevel=0.025),
        b1.add_box("HmCrest", (0.12, 0.78, 0.22), (0, 0.04, 0.98), swatch=None, mat=mt, bevel=0.02),
    ]
    return _export(p, "Wear_Helm", "wear_helm.glb")


def build_chest():
    # Origin = spine bone (0, 0, 0.598); Body spans x=[-0.385,+0.488], y=[-0.372,+0.327], z=[-0.222,+0.650]
    bpy.ops.wm.read_factory_settings(use_empty=True)
    mp, mt, ml = _armor_mats()
    p = [
        b1.add_box("ChFront", (0.82, 0.26, 0.58), (0.0, -0.26, 0.30), swatch=None, mat=mp, bevel=0.045),
        b1.add_box("ChBack", (0.82, 0.22, 0.58), (0.0, 0.24, 0.30), swatch=None, mat=mp, bevel=0.045),
        b1.add_box("ChSideL", (0.14, 0.68, 0.52), (0.38, -0.01, 0.28), swatch=None, mat=mp, bevel=0.03),
        b1.add_box("ChSideR", (0.14, 0.68, 0.52), (-0.38, -0.01, 0.28), swatch=None, mat=mp, bevel=0.03),
        b1.add_box("ChBelt", (0.88, 0.74, 0.14), (0.0, -0.01, 0.00), swatch=None, mat=ml, bevel=0.025),
        b1.add_box("ChBuckle", (0.22, 0.10, 0.16), (0.0, -0.39, 0.00), swatch=None, mat=mt, bevel=0.02),
        b1.add_box("ChCollar", (0.58, 0.54, 0.12), (0.0, -0.01, 0.60), swatch=None, mat=mt, bevel=0.025),
        b1.add_box("ChStrapL", (0.18, 0.58, 0.10), (0.28, -0.01, 0.58), swatch=None, mat=mt, bevel=0.02),
        b1.add_box("ChStrapR", (0.18, 0.58, 0.10), (-0.28, -0.01, 0.58), swatch=None, mat=mt, bevel=0.02),
    ]
    return _export(p, "Wear_Chest", "wear_chest.glb")


def build_pauldron(side):
    # Origin = upperarm.l (+0.212,0,1.107) or upperarm.r (-0.212,0,1.107)
    s = 1 if side == "l" else -1
    bpy.ops.wm.read_factory_settings(use_empty=True)
    mp, mt, ml = _armor_mats()
    p = [
        b1.add_sph(f"PlMain_{side}", 0.26, (s * 0.22, 0.0, 0.06), (1.12, 1.04, 0.86), swatch=None, mat=mp, seg=10, ring=6),
        b1.add_box(f"PlRim_{side}", (0.44, 0.48, 0.10), (s * 0.22, 0.0, -0.06), (0, math.radians(s * 18), 0), swatch=None, mat=mt, bevel=0.025),
        b1.add_box(f"PlTop_{side}", (0.34, 0.36, 0.08), (s * 0.20, 0.0, 0.22), (0, math.radians(s * 14), 0), swatch=None, mat=mt, bevel=0.02),
    ]
    return _export(p, f"Wear_Pauldron_{side.upper()}", f"wear_pauldron_{side}.glb")


def build_boot(side):
    # Origin = foot.l (+0.171,+0.019,+0.145) or foot.r (-0.171,+0.019,+0.145)
    bpy.ops.wm.read_factory_settings(use_empty=True)
    mp, mt, ml = _armor_mats()
    p = [
        b1.add_box(f"BtShin_{side}", (0.28, 0.28, 0.24), (0.0, -0.05, 0.04), swatch=None, mat=mp, bevel=0.03),
        b1.add_box(f"BtCuff_{side}", (0.32, 0.32, 0.08), (0.0, -0.05, 0.16), swatch=None, mat=mt, bevel=0.02),
        b1.add_box(f"BtFoot_{side}", (0.29, 0.44, 0.16), (0.0, -0.11, -0.07), swatch=None, mat=mp, bevel=0.03),
        b1.add_box(f"BtToe_{side}", (0.27, 0.18, 0.12), (0.0, -0.26, -0.09), swatch=None, mat=mt, bevel=0.025),
    ]
    return _export(p, f"Wear_Boot_{side.upper()}", f"wear_boot_{side}.glb")


def main():
    p_helm = build_helm()
    p_chest = build_chest()
    p_pl = build_pauldron("l")
    p_pr = build_pauldron("r")
    p_bl = build_boot("l")
    p_br = build_boot("r")

    entries = [
        (p_helm, "Helm (head)"),
        (p_chest, "Chest (spine)"),
        (p_pl, "Pauldron L"),
        (p_pr, "Pauldron R"),
        (p_bl, "Boot L"),
        (p_br, "Boot R"),
    ]
    # Assemble a mannequin fit-check scene on KayKit Rogue!
    bpy.ops.wm.read_factory_settings(use_empty=True)
    bpy.ops.import_scene.gltf(filepath=str(ck.KAYKIT_CHARS / "Rogue.glb"))
    arm = bpy.data.objects["Rig"]
    arm.data.pose_position = 'REST'
    bpy.context.view_layer.update()
    anchors = [
        (p_helm,  (0.0, 0.0, 1.241)),
        (p_chest, (0.0, 0.0, 0.598)),
        (p_pl,    (0.212, 0.0, 1.107)),
        (p_pr,    (-0.212, 0.0, 1.107)),
        (p_bl,    (0.171, 0.019, 0.145)),
        (p_br,    (-0.171, 0.019, 0.145)),
    ]
    for gp, loc in anchors:
        bpy.ops.import_scene.gltf(filepath=str(gp))
        for o in bpy.context.selected_objects:
            if o.type == 'MESH' and o.parent is None:
                o.location = loc
    ru.save_packed_blend(OUT_BLEND)

    # Render standalone 3x2 grid of the 6 wearable armor pieces
    ah.render_catalog_grid(
        entries, OUT_PREV,
        "Wave 10 Wearable KayKit-Fit Armor (6 GLBs)",
        "models/armor_wearable/ | Neutral tintable metal base for Copper / Iron / Mithril / Orichalcum",
        cols=3, rows=2, tmp_prefix="w10wa",
    )
    print("=== WAVE 10 WEARABLE ARMOR DONE ===")


if __name__ == "__main__":
    main()
