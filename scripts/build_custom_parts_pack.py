"""Build Wave 3 Pack J — 16 Modular Character Custom Parts (models/custom_parts/):
Pivot centered cleanly at (0,0,0) for Bevy bone attachment (-Y forward, +Z up), using shared three_realms_palette.png:
- Ears:       part_ears_fox, part_ears_cat, part_ears_elf
- Tails:      part_tail_fox, part_tail_tiger, part_tail_dragon
- Horns:      part_horns_ram, part_horns_demon, part_horns_dragon
- Wings:      part_wings_angel, part_wings_dragon
- Beards:     part_beard_full, part_beard_long_elder
- Hairstyles: part_hair_fluffy_blonde, part_hair_ponytail, part_hair_twin_braids
Saves blend/custom_parts_pack.blend and renders previews/16_custom_parts_25d.png (4x4 grid).
"""
import json
import math
from pathlib import Path
import sys

import bpy
from mathutils import Vector
from PIL import Image, ImageDraw

BASE_DIR = Path(__file__).resolve().parent.parent
sys.path.insert(0, str(BASE_DIR / "scripts"))
import render_utils as ru

PALETTE_PNG = BASE_DIR / "textures" / "three_realms_palette.png"
PALETTE_UV_JSON = BASE_DIR / "textures" / "three_realms_palette_uv.json"
OUT_DIR = BASE_DIR / "models" / "custom_parts"
OUT_BLEND = BASE_DIR / "blend" / "custom_parts_pack.blend"
OUT_PREV = BASE_DIR / "previews" / "16_custom_parts_25d.png"
TMP_DIR = BASE_DIR / "previews" / "_tmp_parts"
for d in (OUT_DIR, OUT_BLEND.parent, TMP_DIR):
    d.mkdir(parents=True, exist_ok=True)

with open(PALETTE_UV_JSON, "r", encoding="utf-8") as f:
    PUV = json.load(f)


def add_sph(name, r, loc, scale=(1, 1, 1), rot=(0, 0, 0), sw="tiger_orange", mat=None, seg=10, ring=7):
    bpy.ops.mesh.primitive_uv_sphere_add(segments=seg, ring_count=ring, radius=r, location=loc, rotation=rot)
    o = bpy.context.active_object; o.name = name; o.scale = scale
    bpy.ops.object.transform_apply(location=False, rotation=False, scale=True)
    ru.assign_uv_swatch(o, sw, PUV); ru.set_flat_shading(o, True); o.data.materials.append(mat)
    return o


def add_cone(name, r1, r2, depth, verts, loc, rot=(0, 0, 0), scale=(1, 1, 1), sw="tiger_orange", mat=None):
    bpy.ops.mesh.primitive_cone_add(vertices=verts, radius1=r1, radius2=r2, depth=depth, location=loc, rotation=rot)
    o = bpy.context.active_object; o.name = name; o.scale = scale
    bpy.ops.object.transform_apply(location=False, rotation=False, scale=True)
    ru.assign_uv_swatch(o, sw, PUV); ru.set_flat_shading(o, True); o.data.materials.append(mat)
    return o


def add_box(name, size, loc, rot=(0, 0, 0), sw="towel_cream", mat=None):
    bpy.ops.mesh.primitive_cube_add(size=1.0, location=loc, rotation=rot)
    o = bpy.context.active_object; o.name = name; o.scale = size
    bpy.ops.object.transform_apply(location=False, rotation=False, scale=True)
    ru.assign_uv_swatch(o, sw, PUV); ru.set_flat_shading(o, True); o.data.materials.append(mat)
    return o


def chain(prefix, pts, mat, seg=8):
    parts = []
    for i, (tx, ty, tz, rad, sw) in enumerate(pts):
        if i < len(pts) - 1:
            nx, ny, nz = pts[i + 1][:3]
            d = Vector((nx - tx, ny - ty, nz - tz))
            mid = Vector((tx, ty, tz)) + d * 0.5
            q = d.normalized().to_track_quat('Z', 'Y')
            parts.append(add_cone(f"{prefix}_{i}", rad, pts[i + 1][3] * 1.04, d.length * 1.38, seg, mid, rot=q.to_euler(), sw=sw, mat=mat))
        else:
            parts.append(add_sph(f"{prefix}_Tip", rad * 1.08, (tx, ty, tz), sw=sw, mat=mat, seg=seg, ring=5))
    return parts


def finalize(parts, name, out_name):
    bpy.ops.object.select_all(action='DESELECT')
    for o in parts:
        o.select_set(True)
    bpy.context.view_layer.objects.active = parts[0]
    bpy.ops.object.join()
    obj = bpy.context.active_object
    obj.name = name
    obj.location = (0, 0, 0)
    bpy.ops.file.pack_all()
    out = OUT_DIR / f"{out_name}.glb"
    bpy.ops.export_scene.gltf(filepath=str(out), export_format='GLB', export_yup=True, export_materials='EXPORT')
    print(f"Exported -> {out}")
    return out


def make_mat():
    return ru.make_palette_material("part_mat", PALETTE_PNG, roughness=0.72, specular=0.26)


def b_ears_fox():
    bpy.ops.wm.read_factory_settings(use_empty=True); m = make_mat(); ps = []
    for s in (-1, 1):
        ps += [
            add_cone(f"EF_{s}", 0.16, 0.04, 0.36, 6, (s * 0.28, 0, 0.16), rot=(0, math.radians(s * 16), 0), scale=(0.95, 0.5, 1), sw="tiger_orange", mat=m),
            add_cone(f"ET_{s}", 0.08, 0.015, 0.16, 6, (s * 0.33, 0, 0.34), rot=(0, math.radians(s * 16), 0), scale=(0.9, 0.45, 1), sw="leather_dk", mat=m),
            add_cone(f"EI_{s}", 0.10, 0.015, 0.26, 5, (s * 0.28, -0.042, 0.14), rot=(0, math.radians(s * 16), 0), scale=(0.85, 0.3, 0.9), sw="tiger_cream", mat=m),
        ]
    return finalize(ps, "PartEarsFox", "part_ears_fox")


def b_ears_cat():
    bpy.ops.wm.read_factory_settings(use_empty=True); m = make_mat(); ps = []
    for s in (-1, 1):
        ps += [
            add_cone(f"EC_{s}", 0.15, 0.025, 0.28, 5, (s * 0.26, 0, 0.14), rot=(0, math.radians(s * 22), 0), scale=(1.0, 0.52, 1), sw="tiger_orange_hi", mat=m),
            add_cone(f"CI_{s}", 0.095, 0.015, 0.20, 5, (s * 0.26, -0.036, 0.13), rot=(0, math.radians(s * 22), 0), scale=(0.85, 0.32, 0.9), sw="cheek_pink", mat=m),
        ]
    return finalize(ps, "PartEarsCat", "part_ears_cat")


def b_ears_elf():
    bpy.ops.wm.read_factory_settings(use_empty=True); m = make_mat(); ps = []
    for s in (-1, 1):
        ps.append(add_cone(f"EE_{s}", 0.09, 0.015, 0.46, 6, (s * 0.36, 0, 0.06), rot=(math.radians(-10), math.radians(s * 76), math.radians(-s * 18)), scale=(0.6, 1, 1), sw="towel_peach", mat=m))
    return finalize(ps, "PartEarsElf", "part_ears_elf")


def b_tail_fox():
    bpy.ops.wm.read_factory_settings(use_empty=True); m = make_mat()
    pts = [(0, 0, 0, 0.11, "tiger_orange"), (0, 0.22, -0.04, 0.17, "tiger_orange"), (0.04, 0.46, 0.06, 0.20, "tiger_orange"), (0.08, 0.64, 0.22, 0.16, "tiger_cream"), (0.10, 0.72, 0.40, 0.09, "tiger_cream")]
    return finalize(chain("TFox", pts, m, 9), "PartTailFox", "part_tail_fox")


def b_tail_tiger():
    bpy.ops.wm.read_factory_settings(use_empty=True); m = make_mat()
    pts = [(0, 0, 0, 0.08, "tiger_orange"), (0, 0.20, -0.04, 0.075, "tiger_stripe"), (0.04, 0.40, 0.02, 0.072, "tiger_orange"), (0.08, 0.56, 0.18, 0.068, "tiger_stripe"), (0.10, 0.62, 0.38, 0.068, "tiger_orange"), (0.08, 0.58, 0.54, 0.072, "tiger_stripe")]
    return finalize(chain("TTig", pts, m, 8), "PartTailTiger", "part_tail_tiger")


def b_tail_dragon():
    bpy.ops.wm.read_factory_settings(use_empty=True); m = make_mat()
    pts = [(0, 0, 0, 0.16, "pine_green"), (0, 0.28, -0.06, 0.13, "pine_green"), (0, 0.56, 0.0, 0.095, "pine_hi"), (0, 0.78, 0.16, 0.065, "pine_hi"), (0, 0.90, 0.30, 0.032, "pure_gold")]
    ps = chain("TDrg", pts, m, 8)
    for y, z in ((0.22, 0.10), (0.48, 0.12), (0.72, 0.20)):
        ps.append(add_cone(f"Sp_{y}", 0.045, 0.01, 0.16, 4, (0, y, z), rot=(math.radians(22), 0, 0), sw="pure_gold", mat=m))
    return finalize(ps, "PartTailDragon", "part_tail_dragon")


def b_horns_ram():
    bpy.ops.wm.read_factory_settings(use_empty=True); m = make_mat(); ps = []
    for s in (-1, 1):
        pts = [(s * 0.22, 0, 0.0, 0.10, "rope_tan"), (s * 0.42, 0.10, 0.10, 0.084, "rope_tan"), (s * 0.56, 0.26, -0.04, 0.066, "hinoki_light"), (s * 0.52, 0.28, -0.22, 0.046, "hinoki_dark"), (s * 0.40, 0.16, -0.28, 0.024, "hinoki_dark")]
        ps += chain(f"HRam_{s}", pts, m, 8)
    return finalize(ps, "PartHornsRam", "part_horns_ram")


def b_horns_demon():
    bpy.ops.wm.read_factory_settings(use_empty=True); m = make_mat(); ps = []
    for s in (-1, 1):
        pts = [(s * 0.22, 0, 0.0, 0.11, "shadow_charcoal"), (s * 0.48, 0.02, 0.10, 0.092, "shadow_charcoal"), (s * 0.66, 0.04, 0.30, 0.072, "crystal_obsidian"), (s * 0.60, 0.06, 0.56, 0.046, "scarf_burgundy"), (s * 0.44, 0.08, 0.70, 0.018, "scarf_burgundy")]
        ps += chain(f"HDem_{s}", pts, m, 8)
    return finalize(ps, "PartHornsDemon", "part_horns_demon")


def b_horns_dragon():
    bpy.ops.wm.read_factory_settings(use_empty=True); m = make_mat(); ps = []
    for s in (-1, 1):
        ps.append(add_cone(f"HDrg_{s}", 0.085, 0.016, 0.54, 7, (s * 0.22, 0.16, 0.22), rot=(math.radians(48), math.radians(s * 18), 0), sw="towel_cream", mat=m))
    return finalize(ps, "PartHornsDragon", "part_horns_dragon")


def b_wings_angel():
    bpy.ops.wm.read_factory_settings(use_empty=True); m = make_mat(); ps = []
    for s in (-1, 1):
        ps += [
            add_box(f"WA1_{s}", (0.72, 0.08, 0.24), (s * 0.42, 0.05, 0.26), rot=(0, math.radians(-s * 24), 0), sw="steam_white", mat=m),
            add_box(f"WA2_{s}", (0.58, 0.06, 0.20), (s * 0.38, 0.06, 0.06), rot=(0, math.radians(-s * 16), 0), sw="towel_cream", mat=m),
            add_box(f"WA3_{s}", (0.42, 0.05, 0.16), (s * 0.32, 0.07, -0.10), rot=(0, math.radians(-s * 10), 0), sw="steam_white", mat=m),
            add_cone(f"WATip_{s}", 0.18, 0.02, 0.42, 4, (s * 0.88, 0.05, 0.38), rot=(0, math.radians(s * 68), 0), scale=(1, 0.22, 1), sw="pure_gold", mat=m),
        ]
    return finalize(ps, "PartWingsAngel", "part_wings_angel")


def b_wings_dragon():
    bpy.ops.wm.read_factory_settings(use_empty=True); m = make_mat(); ps = []
    for s in (-1, 1):
        ps += [
            add_box(f"WDArm_{s}", (0.88, 0.07, 0.08), (s * 0.48, 0.04, 0.24), rot=(0, math.radians(-s * 26), 0), sw="pine_green", mat=m),
            add_box(f"WDMem_{s}", (0.78, 0.03, 0.52), (s * 0.48, 0.06, -0.02), rot=(0, math.radians(-s * 18), 0), sw="bamboo_green", mat=m),
            add_cone(f"WDTip_{s}", 0.26, 0.02, 0.48, 4, (s * 0.96, 0.08, 0.28), rot=(0, math.radians(s * 62), 0), scale=(1, 0.2, 1), sw="pine_hi", mat=m),
        ]
    return finalize(ps, "PartWingsDragon", "part_wings_dragon")


def b_beard_full():
    bpy.ops.wm.read_factory_settings(use_empty=True); m = make_mat()
    ps = [
        add_sph("BMain", 0.28, (0, -0.08, -0.14), (1.18, 0.64, 0.78), sw="yuzu_gold", mat=m),
        add_sph("BMustL", 0.11, (-0.12, -0.18, 0.04), (1.25, 0.60, 0.56), rot=(0, 0.3, 0), sw="scarf_trim", mat=m),
        add_sph("BMustR", 0.11, (0.12, -0.18, 0.04), (1.25, 0.60, 0.56), rot=(0, -0.3, 0), sw="scarf_trim", mat=m),
    ]
    return finalize(ps, "PartBeardFull", "part_beard_full")


def b_beard_long_elder():
    bpy.ops.wm.read_factory_settings(use_empty=True); m = make_mat()
    ps = [
        add_sph("EMustL", 0.12, (-0.12, -0.12, 0.08), (1.25, 0.60, 0.54), rot=(0, 0.3, 0), sw="steam_white", mat=m),
        add_sph("EMustR", 0.12, (0.12, -0.12, 0.08), (1.25, 0.60, 0.54), rot=(0, -0.3, 0), sw="steam_white", mat=m),
        add_cone("EBeard", 0.29, 0.06, 0.76, 8, (0, -0.06, -0.26), rot=(math.radians(8), 0, 0), scale=(1.1, 0.52, 1.0), sw="towel_cream", mat=m),
    ]
    return finalize(ps, "PartBeardLongElder", "part_beard_long_elder")


def b_hair_fluffy_blonde():
    bpy.ops.wm.read_factory_settings(use_empty=True); m = make_mat()
    ps = [
        add_sph("HCap", 0.48, (0, 0.02, 0.16), (1.06, 1.04, 0.66), sw="yuzu_gold", mat=m, seg=12, ring=8),
        add_sph("HBack", 0.38, (0, 0.36, -0.02), (1.08, 0.48, 0.84), sw="scarf_trim", mat=m),
        add_sph("HSideL", 0.18, (-0.44, 0.02, 0.04), (0.62, 1.12, 1.32), sw="yuzu_gold", mat=m),
        add_sph("HSideR", 0.18, (0.44, 0.02, 0.04), (0.62, 1.12, 1.32), sw="yuzu_gold", mat=m),
    ]
    return finalize(ps, "PartHairFluffyBlonde", "part_hair_fluffy_blonde")


def b_hair_ponytail():
    bpy.ops.wm.read_factory_settings(use_empty=True); m = make_mat()
    ps = [
        add_sph("PCap", 0.46, (0, 0.02, 0.16), (1.04, 1.04, 0.68), sw="leather_brown", mat=m, seg=12, ring=8),
        add_cone("PTie", 0.12, 0.12, 0.10, 8, (0, 0.42, 0.18), rot=(math.radians(38), 0, 0), sw="pure_gold", mat=m),
        add_cone("PTailA", 0.16, 0.10, 0.48, 8, (0, 0.56, -0.02), rot=(math.radians(28), 0, 0), sw="leather_brown", mat=m),
        add_cone("PTailB", 0.11, 0.04, 0.36, 8, (0, 0.64, -0.32), rot=(math.radians(12), 0, 0), sw="hinoki_dark", mat=m),
    ]
    return finalize(ps, "PartHairPonytail", "part_hair_ponytail")


def b_hair_twin_braids():
    bpy.ops.wm.read_factory_settings(use_empty=True); m = make_mat()
    ps = [add_sph("BCap", 0.46, (0, 0.02, 0.16), (1.05, 1.04, 0.66), sw="blossom_pink", mat=m, seg=12, ring=8)]
    for s in (-1, 1):
        ps += [
            add_sph(f"B1_{s}", 0.13, (s * 0.40, -0.02, -0.02), (0.85, 0.85, 1.3), sw="blossom_pink", mat=m),
            add_sph(f"B2_{s}", 0.11, (s * 0.38, -0.10, -0.22), (0.82, 0.82, 1.25), sw="cheek_pink", mat=m),
            add_sph(f"B3_{s}", 0.09, (s * 0.36, -0.14, -0.38), (0.85, 0.85, 1.1), sw="blossom_pink", mat=m),
        ]
    return finalize(ps, "PartHairTwinBraids", "part_hair_twin_braids")


def render_grid_and_save_blend(items):
    bpy.ops.wm.read_factory_settings(use_empty=True)
    for i, (p, _) in enumerate(items):
        before = set(bpy.data.objects)
        bpy.ops.import_scene.gltf(filepath=str(p))
        for o in bpy.data.objects:
            if o not in before:
                o.location.x += (i % 4 - 1.5) * 2.2
                o.location.y += (1.5 - i // 4) * 2.0
    ru.save_packed_blend(OUT_BLEND)

    tiles = []
    for i, (p, label) in enumerate(items):
        bpy.ops.wm.read_factory_settings(use_empty=True)
        scene = bpy.context.scene
        ru.configure_cycles_cpu(scene, width=320, height=280, samples=26, transparent=False)
        ru.setup_cozy_world_and_lights(scene, bg_color=(0.94, 0.91, 0.85, 1.0), world_strength=0.72,
                                       key_energy=3.0, fill_energy=1.1, rim_energy=1.25)
        bpy.ops.import_scene.gltf(filepath=str(p))
        meshes = [o for o in bpy.data.objects if o.type == 'MESH']
        az = 148.0 if "Tail" in label or "Wings" in label or "Ponytail" in label else 24.0
        ru.setup_25d_camera(scene, meshes, azimuth_deg=az, elevation_deg=20.0, padding=1.26, ortho=True)
        fp = TMP_DIR / f"prt_{i}.png"
        scene.render.filepath = str(fp)
        bpy.ops.render.render(write_still=True)
        tiles.append((fp, label))

    cols, rows = 4, 4
    cw, ch = 310, 290
    W, H = cols * cw + 40, rows * ch + 108
    canvas = Image.new("RGB", (W, H), (50, 40, 35))
    draw = ImageDraw.Draw(canvas)
    f_t = ru.load_pil_font(25, bold=True)
    f_l = ru.load_pil_font(15, bold=True)
    draw.text((26, 22), "Wave 3 Pack J — 16 Modular Custom Parts (GLB + custom_parts_pack.blend)", fill=(252, 238, 208), font=f_t)
    for idx, (fp, lbl) in enumerate(tiles):
        r, c = divmod(idx, cols)
        x0, y0 = 20 + c * cw + 5, 82 + r * ch + 5
        im = Image.open(fp).convert("RGB").resize((cw - 12, ch - 42), Image.Resampling.LANCZOS)
        draw.rounded_rectangle([x0 - 2, y0 - 2, x0 + cw - 10, y0 + ch - 10], radius=10, outline=(218, 182, 118), width=2)
        canvas.paste(im, (x0, y0))
        draw.rectangle([x0, y0 + ch - 42, x0 + cw - 12, y0 + ch - 12], fill=(68, 52, 42))
        tw = draw.textlength(lbl, font=f_l)
        draw.text((x0 + (cw - 12 - tw) / 2, y0 + ch - 36), lbl, fill=(250, 234, 198), font=f_l)
    canvas.save(OUT_PREV)
    print(f"Saved preview -> {OUT_PREV}")


if __name__ == "__main__":
    items = [
        (b_ears_fox(), "Fox Ears"),
        (b_ears_cat(), "Cat Ears"),
        (b_ears_elf(), "Elf Ears"),
        (b_tail_fox(), "Fox Tail"),
        (b_tail_tiger(), "Tiger Tail"),
        (b_tail_dragon(), "Dragon Tail"),
        (b_horns_ram(), "Ram Horns"),
        (b_horns_demon(), "Demon Horns"),
        (b_horns_dragon(), "Dragon Horns"),
        (b_wings_angel(), "Angel Wings"),
        (b_wings_dragon(), "Dragon Wings"),
        (b_beard_full(), "Full Beard"),
        (b_beard_long_elder(), "Elder Beard"),
        (b_hair_fluffy_blonde(), "Fluffy Blonde Hair"),
        (b_hair_ponytail(), "High Ponytail"),
        (b_hair_twin_braids(), "Twin Braids"),
    ]
    render_grid_and_save_blend(items)
