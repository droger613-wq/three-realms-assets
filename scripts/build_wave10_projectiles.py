"""Build Wave 10 Elemental Skill Projectiles (7 GLBs in models/projectiles/):
Replaces plain spheres in combat! Forward axis = -Y (Blender) / +Z (glTF) with origin at projectile center.
  - proj_wind_blade.glb  (風刃)
  - proj_fire_ball.glb   (火球)
  - proj_water_bolt.glb  (水彈)
  - proj_wood_leaf.glb   (木葉鏢)
  - proj_earth_spike.glb (土岩刺)
  - proj_light_ray.glb   (光聖彈)
  - proj_dark_orb.glb    (暗影球)
Saves blend/wave10_projectiles.blend and previews/wave10_projectiles_7.png.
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

OUT_DIR = BASE_DIR / "models" / "projectiles"
OUT_BLEND = BASE_DIR / "blend" / "wave10_projectiles.blend"
OUT_PREV = BASE_DIR / "previews" / "wave10_projectiles_7.png"
for d in (OUT_DIR, OUT_BLEND.parent, OUT_PREV.parent):
    d.mkdir(parents=True, exist_ok=True)


def _export(parts, name, filename):
    obj = ck.join_objects(parts, name)
    bpy.ops.file.pack_all()
    out = OUT_DIR / filename
    bpy.ops.export_scene.gltf(filepath=str(out), export_format='GLB', export_yup=True, export_materials='EXPORT')
    print(f"Exported PROJ -> {out}")
    return out


def build_wind_blade():
    bpy.ops.wm.read_factory_settings(use_empty=True)
    mc = ah.srgb_mat("pr_w_c", (128, 255, 224), roughness=0.14, emission_strength=1.7)
    ms = ah.srgb_mat("pr_w_s", (64, 212, 186), roughness=0.22, emission_strength=0.9)
    p = [
        b1.add_box("WbL", (0.48, 0.14, 0.06), (-0.20, -0.06, 0.0), (0, 0, math.radians(-26)), swatch=None, mat=mc, bevel=0.015),
        b1.add_box("WbR", (0.48, 0.14, 0.06), (0.20, -0.06, 0.0), (0, 0, math.radians(26)), swatch=None, mat=mc, bevel=0.015),
        b1.add_box("WbC", (0.26, 0.22, 0.08), (0.0, -0.18, 0.0), swatch=None, mat=mc, bevel=0.02),
        ck.add_torus("WbArc1", 0.34, 0.028, (0, 0.12, 0), (0, 0, 0), mat=ms),
        ck.add_torus("WbArc2", 0.22, 0.022, (0, 0.32, 0), (0, 0, 0), mat=mc),
    ]
    return _export(p, "Proj_WindBlade", "proj_wind_blade.glb")


def build_fire_ball():
    bpy.ops.wm.read_factory_settings(use_empty=True)
    mc = ah.srgb_mat("pr_f_c", (255, 228, 102), roughness=0.10, emission_strength=2.2)
    mo = ah.srgb_mat("pr_f_o", (255, 118, 38), roughness=0.16, emission_strength=1.5)
    mr = ah.srgb_mat("pr_f_r", (212, 46, 38), roughness=0.28, emission_strength=0.9)
    p = [
        b1.add_sph("FbCore", 0.28, (0, -0.10, 0), (1.0, 1.12, 1.0), swatch=None, mat=mc, seg=8, ring=5),
        b1.add_cyl("FbTail1", 0.28, 0.02, 0.72, 6, (0, 0.28, 0), (math.radians(-90), 0, 0), swatch=None, mat=mo),
        b1.add_cyl("FbTail2", 0.14, 0.015, 0.56, 5, (0.16, 0.24, 0.12), (math.radians(-82), 0, math.radians(-16)), swatch=None, mat=mr),
        b1.add_cyl("FbTail3", 0.14, 0.015, 0.52, 5, (-0.16, 0.22, -0.10), (math.radians(-98), 0, math.radians(16)), swatch=None, mat=mr),
        b1.add_sph("FbSp1", 0.08, (0.24, 0.42, 0.04), swatch=None, mat=mc, seg=6, ring=4),
        b1.add_sph("FbSp2", 0.07, (-0.22, 0.48, 0.10), swatch=None, mat=mo, seg=6, ring=4),
    ]
    return _export(p, "Proj_FireBall", "proj_fire_ball.glb")


def build_water_bolt():
    bpy.ops.wm.read_factory_settings(use_empty=True)
    mc = ah.srgb_mat("pr_wt_c", (128, 224, 255), roughness=0.10, emission_strength=1.5)
    mb = ah.srgb_mat("pr_wt_b", (48, 128, 224), roughness=0.14, emission_strength=0.8)
    p = [
        b1.add_sph("WbHead", 0.24, (0, -0.18, 0), (0.95, 1.38, 0.95), swatch=None, mat=mc, seg=9, ring=6),
        b1.add_cyl("WbTail", 0.22, 0.03, 0.68, 8, (0, 0.22, 0), (math.radians(-90), 0, 0), swatch=None, mat=mb),
        ck.add_torus("WbRing", 0.28, 0.034, (0, 0.04, 0), (math.radians(90), 0, 0), mat=mc),
        b1.add_sph("WbDr1", 0.075, (0.26, 0.34, 0.06), swatch=None, mat=mc, seg=6, ring=4),
        b1.add_sph("WbDr2", 0.065, (-0.24, 0.42, -0.08), swatch=None, mat=mb, seg=6, ring=4),
    ]
    return _export(p, "Proj_WaterBolt", "proj_water_bolt.glb")


def build_wood_leaf():
    bpy.ops.wm.read_factory_settings(use_empty=True)
    mg = ah.srgb_mat("pr_wd_g", (148, 246, 108), roughness=0.18, emission_strength=1.4)
    md = ah.srgb_mat("pr_wd_d", (68, 162, 68), roughness=0.35, emission_strength=0.5)
    p = [
        b1.add_sph("WlCore", 0.16, (0, 0, 0), swatch=None, mat=mg, seg=7, ring=4),
    ]
    for i in range(3):
        a = i * (2 * math.pi / 3)
        p.append(b1.add_sph(f"WlLeaf_{i}", 0.20, (math.cos(a) * 0.24, 0, math.sin(a) * 0.24),
                            (1.45, 0.55, 0.24), (0, -a, math.radians(22)), swatch=None, mat=md if i % 2 else mg, seg=6, ring=4))
    return _export(p, "Proj_WoodLeaf", "proj_wood_leaf.glb")


def build_earth_spike():
    bpy.ops.wm.read_factory_settings(use_empty=True)
    mg = ah.srgb_mat("pr_e_g", (252, 212, 72), roughness=0.22, emission_strength=1.3)
    mr = ah.srgb_mat("pr_e_r", (148, 104, 52), roughness=0.72)
    p = [
        b1.add_cyl("EsHead", 0.24, 0.02, 0.72, 6, (0, -0.22, 0), (math.radians(90), 0, 0), swatch=None, mat=mg),
        b1.add_box("EsBase", (0.34, 0.34, 0.34), (0, 0.14, 0), (0.3, 0.4, 0.2), swatch=None, mat=mr, bevel=0.02),
        b1.add_box("EsSh1", (0.14, 0.14, 0.14), (0.30, 0.28, 0.10), (0.4, 0.2, 0.5), swatch=None, mat=mg, bevel=0.015),
        b1.add_box("EsSh2", (0.12, 0.12, 0.12), (-0.28, 0.34, -0.08), (0.2, 0.5, 0.3), swatch=None, mat=mr, bevel=0.015),
    ]
    return _export(p, "Proj_EarthSpike", "proj_earth_spike.glb")


def build_light_ray():
    bpy.ops.wm.read_factory_settings(use_empty=True)
    mw = ah.srgb_mat("pr_l_w", (255, 250, 206), roughness=0.10, emission_strength=2.2)
    mg = ah.srgb_mat("pr_l_g", (246, 204, 72), roughness=0.16, emission_strength=1.3)
    p = [
        b1.add_cyl("LrHead", 0.20, 0.015, 0.68, 4, (0, -0.18, 0), (math.radians(90), 0, math.radians(45)), swatch=None, mat=mw),
        b1.add_cyl("LrTail", 0.18, 0.015, 0.58, 4, (0, 0.28, 0), (math.radians(-90), 0, math.radians(45)), swatch=None, mat=mg),
        ck.add_torus("LrH1", 0.32, 0.030, (0, 0.0, 0), (math.radians(90), 0, 0), mat=mg),
        ck.add_torus("LrH2", 0.28, 0.024, (0, 0.0, 0), (0, math.radians(90), 0), mat=mw),
    ]
    return _export(p, "Proj_LightRay", "proj_light_ray.glb")


def build_dark_orb():
    bpy.ops.wm.read_factory_settings(use_empty=True)
    mo = ah.srgb_mat("pr_d_o", (38, 26, 54), roughness=0.22, metallic=0.4)
    mm = ah.srgb_mat("pr_d_m", (228, 72, 248), roughness=0.14, emission_strength=2.0)
    p = [
        b1.add_sph("DoCore", 0.26, (0, 0, 0), swatch=None, mat=mo, seg=9, ring=6),
        ck.add_torus("DoRing", 0.38, 0.034, (0, 0, 0), (math.radians(64), math.radians(24), 0), mat=mm),
    ]
    for i in range(4):
        a = i * (math.pi / 2)
        p.append(b1.add_cyl(f"DoSp_{i}", 0.07, 0.01, 0.36, 4, (math.cos(a) * 0.34, 0.08, math.sin(a) * 0.34),
                            (math.radians(-30), math.radians(90) - a, 0), swatch=None, mat=mm))
    return _export(p, "Proj_DarkOrb", "proj_dark_orb.glb")


def main():
    entries = [
        (build_wind_blade(), "Wind Blade"),
        (build_fire_ball(), "Fire Ball"),
        (build_water_bolt(), "Water Bolt"),
        (build_wood_leaf(), "Wood Leaf"),
        (build_earth_spike(), "Earth Spike"),
        (build_light_ray(), "Light Ray"),
        (build_dark_orb(), "Dark Orb"),
    ]
    bpy.ops.wm.read_factory_settings(use_empty=True)
    for i, (gp, _) in enumerate(entries):
        bpy.ops.import_scene.gltf(filepath=str(gp))
        for o in bpy.context.selected_objects:
            if o.type == 'MESH' and o.parent is None:
                o.location = (-4.8 + i * 1.6, 0, 0.6)
    ru.save_packed_blend(OUT_BLEND)
    ah.render_catalog_grid(
        entries, OUT_PREV,
        "Wave 10 Elemental Skill Projectiles (7 GLBs)",
        "models/projectiles/ | Wind, Fire, Water, Wood, Earth, Light, Dark",
        cols=4, rows=2, tmp_prefix="w10pr",
    )
    print("=== WAVE 10 PROJECTILES DONE (7 GLBs) ===")


if __name__ == "__main__":
    main()
