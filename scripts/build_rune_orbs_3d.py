"""Build 5 sculpted, glossy, bevel-rimmed 3D volumetric puzzle Rune Orbs in Blender 4.0:
- rune_fire_3d       (Octagonal antique-gold bezel + ruby-orange dome + 3D layered flame)
- rune_water_3d      (Circular silver bezel + rivets + sapphire dome + 3D water droplet & wave)
- rune_nature_3d     (Rounded-square brass bezel + emerald dome + 3D curved stem & cupped leaves)
- rune_light_heal_3d (8-point starburst gold bezel + honey-gold dome + 3D star rays & coral heart)
- rune_dark_mana_3d  (Faceted diamond silver-amethyst bezel + royal violet dome + 3D moon & star)

Outputs:
- models/props/rune_orbs/<name>.glb (5 self-contained pure-PBR GLBs)
- icons/rune_3d_256/<name>.png, icons/rune_3d_128/<name>.png, icons/rune_3d_64/<name>.png
- blend/rune_orbs_3d.blend (all 5 orbs side-by-side with gem studio lighting & camera)
- previews/04b_rune_orbs_3d.png (showcase with 3/4 depth views, 2D vs 3D compare, 6x4 board mockup)
"""
import math
import os
from pathlib import Path
import sys

import bmesh
import bpy
from mathutils import Euler, Matrix, Vector
from PIL import Image, ImageDraw

BASE_DIR = Path(__file__).resolve().parent.parent
sys.path.insert(0, str(BASE_DIR / "scripts"))
import render_utils as ru

OUT_GLB_DIR = BASE_DIR / "models" / "props" / "rune_orbs"
OUT_256 = BASE_DIR / "icons" / "rune_3d_256"
OUT_128 = BASE_DIR / "icons" / "rune_3d_128"
OUT_64 = BASE_DIR / "icons" / "rune_3d_64"
OUT_2D_128 = BASE_DIR / "icons" / "png_128"
OUT_BLEND = BASE_DIR / "blend" / "rune_orbs_3d.blend"
OUT_PREV = BASE_DIR / "previews" / "04b_rune_orbs_3d.png"
TMP_DIR = BASE_DIR / "previews" / "_tmp_runes_3d"

for d in (OUT_GLB_DIR, OUT_256, OUT_128, OUT_64, OUT_BLEND.parent, OUT_PREV.parent, TMP_DIR):
    d.mkdir(parents=True, exist_ok=True)


def make_beveled_polygon_prism(name, pts_2d, z0, z1, bevel=0.04, bevel_segs=2, mat=None, flat=False):
    """Extrude a 2D XY polygon from z0 to z1 with clean beveled edges."""
    bm = bmesh.new()
    bot = [bm.verts.new((x, y, z0)) for (x, y) in pts_2d]
    top = [bm.verts.new((x, y, z1)) for (x, y) in pts_2d]
    bm.faces.new(list(reversed(bot)))
    bm.faces.new(top)
    n = len(pts_2d)
    for i in range(n):
        ni = (i + 1) % n
        bm.faces.new([bot[i], bot[ni], top[ni], top[i]])
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces[:])
    if bevel > 0.0:
        bmesh.ops.bevel(bm, geom=bm.edges[:], offset=bevel, segments=bevel_segs, affect='EDGES', clamp_overlap=True)
    mesh = bpy.data.meshes.new(name)
    bm.to_mesh(mesh)
    bm.free()
    obj = bpy.data.objects.new(name, mesh)
    bpy.context.scene.collection.objects.link(obj)
    ru.set_flat_shading(obj, flat)
    if mat:
        obj.data.materials.append(mat)
    return obj


def make_frame_ring(name, outer_pts, inner_pts, z0=0.0, z1=0.26, bevel=0.020, mat=None, flat=False):
    """Build a chunky hollowed-out beveled metallic bezel ring from matching outer & inner XY loops."""
    assert len(outer_pts) == len(inner_pts), f"{name}: outer ({len(outer_pts)}) != inner ({len(inner_pts)})"
    bm = bmesh.new()
    n = len(outer_pts)
    ob = [bm.verts.new((x, y, z0)) for (x, y) in outer_pts]
    ot = [bm.verts.new((x, y, z1)) for (x, y) in outer_pts]
    ib = [bm.verts.new((x, y, z0)) for (x, y) in inner_pts]
    it = [bm.verts.new((x, y, z1)) for (x, y) in inner_pts]
    for i in range(n):
        ni = (i + 1) % n
        bm.faces.new([ob[i], ob[ni], ot[ni], ot[i]])     # outer wall
        bm.faces.new([ib[ni], ib[i], it[i], it[ni]])     # inner wall
        bm.faces.new([ot[i], ot[ni], it[ni], it[i]])     # top lip
        bm.faces.new([ib[i], ib[ni], ob[ni], ob[i]])     # bottom lip
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces[:])
    if bevel > 0.0:
        bmesh.ops.bevel(bm, geom=bm.edges[:], offset=bevel, segments=2, affect='EDGES', clamp_overlap=True)
    mesh = bpy.data.meshes.new(name)
    bm.to_mesh(mesh)
    bm.free()
    obj = bpy.data.objects.new(name, mesh)
    bpy.context.scene.collection.objects.link(obj)
    ru.set_flat_shading(obj, flat)
    if mat:
        obj.data.materials.append(mat)
    return obj


def make_cabochon_dome(name, radius_x, radius_y, z_base=0.05, height=0.28, segs=32, rings=12, mat=None, flat=False):
    """Glossy plump domed jewel cabochon sitting securely inside the bezel frame."""
    bm = bmesh.new()
    verts_rings = []
    for r_i in range(rings):
        phi = (math.pi * 0.5) * (r_i / rings)
        rr = math.cos(phi)
        zz = z_base + height * (math.sin(phi) ** 0.85)
        ring = []
        for s_i in range(segs):
            th = (2 * math.pi * s_i) / segs
            ring.append(bm.verts.new((math.cos(th) * radius_x * rr, math.sin(th) * radius_y * rr, zz)))
        verts_rings.append(ring)
    apex = bm.verts.new((0.0, 0.0, z_base + height))
    bm.faces.new(list(reversed(verts_rings[0])))
    for r_i in range(rings - 1):
        r0, r1 = verts_rings[r_i], verts_rings[r_i + 1]
        for s_i in range(segs):
            ns = (s_i + 1) % segs
            bm.faces.new([r0[s_i], r0[ns], r1[ns], r1[s_i]])
    top_r = verts_rings[-1]
    for s_i in range(segs):
        ns = (s_i + 1) % segs
        bm.faces.new([top_r[s_i], top_r[ns], apex])
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces[:])
    mesh = bpy.data.meshes.new(name)
    bm.to_mesh(mesh)
    bm.free()
    obj = bpy.data.objects.new(name, mesh)
    bpy.context.scene.collection.objects.link(obj)
    ru.set_flat_shading(obj, flat)
    if mat:
        obj.data.materials.append(mat)
    return obj


def make_regular_poly(sides, radius, rot_deg=0.0):
    pts = []
    for i in range(sides):
        a = math.radians(rot_deg) + (2 * math.pi * i) / sides
        pts.append((math.cos(a) * radius, math.sin(a) * radius))
    return pts


def make_rounded_square(half, corner_r, segs_per_corner=5):
    pts = []
    centers = [
        (half - corner_r, half - corner_r, 0),
        (-half + corner_r, half - corner_r, 90),
        (-half + corner_r, -half + corner_r, 180),
        (half - corner_r, -half + corner_r, 270),
    ]
    for cx, cy, start_deg in centers:
        for i in range(segs_per_corner + 1):
            a = math.radians(start_deg + 90.0 * (i / segs_per_corner))
            pts.append((cx + math.cos(a) * corner_r, cy + math.sin(a) * corner_r))
    return pts


def make_starburst_poly(points_count, r_outer, r_inner, rot_deg=90.0):
    pts = []
    for i in range(points_count * 2):
        a = math.radians(rot_deg) + (math.pi * i) / points_count
        r = r_outer if i % 2 == 0 else r_inner
        pts.append((math.cos(a) * r, math.sin(a) * r))
    return pts


def make_teardrop_pts(scale_x=0.22, scale_y=0.30, y_shift=-0.02, segs=24):
    """Smooth plump teardrop pointing toward +Y."""
    pts = []
    for i in range(segs):
        t = (2 * math.pi * i) / segs
        x = math.sin(t) * (1.0 - 0.36 * math.cos(t)) * scale_x
        y_raw = math.cos(t)
        if y_raw > 0:
            y = (y_raw ** 1.05) * scale_y * 1.18
        else:
            y = -((-y_raw) ** 0.90) * scale_y * 0.85
        pts.append((x, y + y_shift))
    return pts


def make_flame_pts(scale=1.0, segs=26):
    """Stylized rising flame silhouette pointing +Y with gentle S lick."""
    raw = [
        (0.00, 0.34), (0.06, 0.24), (0.14, 0.14), (0.21, 0.04),
        (0.24, -0.07), (0.21, -0.18), (0.13, -0.25), (0.0, -0.28),
        (-0.13, -0.25), (-0.22, -0.17), (-0.24, -0.05), (-0.19, 0.07),
        (-0.13, 0.13), (-0.10, 0.06), (-0.07, 0.16), (-0.03, 0.26),
    ]
    return [(x * scale, y * scale) for x, y in reversed(raw)]


def make_heart_pts(scale=0.0155, y_shift=-0.02, segs=28):
    pts = []
    for i in range(segs):
        t = (2 * math.pi * i) / segs
        x = 16.0 * (math.sin(t) ** 3)
        y = 13.0 * math.cos(t) - 5.0 * math.cos(2 * t) - 2.0 * math.cos(3 * t) - math.cos(4 * t)
        pts.append((x * scale, y * scale + y_shift))
    return pts


def make_crescent_pts(r_out=0.25, r_in=0.19, offset_x=0.10, offset_y=0.04, segs=18):
    """CCW crescent moon opening toward upper-right (+X, +Y)."""
    outer = []
    inner = []
    a_start, a_end = math.radians(52), math.radians(318)
    for i in range(segs):
        a = a_start + (a_end - a_start) * (i / (segs - 1))
        outer.append((math.cos(a) * r_out, math.sin(a) * r_out))
    p_end = outer[-1]
    p_start = outer[0]
    in_start = math.atan2(p_end[1] - offset_y, p_end[0] - offset_x)
    in_end = math.atan2(p_start[1] - offset_y, p_start[0] - offset_x)
    if in_end > in_start:
        in_end -= 2 * math.pi
    for i in range(1, segs - 1):
        a = in_start + (in_end - in_start) * (i / (segs - 1))
        inner.append((offset_x + math.cos(a) * r_in, offset_y + math.sin(a) * r_in))
    return outer + inner


def make_sphere_blob(name, radius, loc, scale=(1, 1, 1), rot=(0, 0, 0), mat=None, seg=18, ring=12):
    bpy.ops.mesh.primitive_uv_sphere_add(segments=seg, ring_count=ring, radius=radius, location=loc, rotation=rot)
    o = bpy.context.active_object
    o.name = name
    o.scale = scale
    bpy.ops.object.transform_apply(location=False, rotation=False, scale=True)
    ru.set_flat_shading(o, False)
    if mat:
        o.data.materials.append(mat)
    return o


def join_parts(parts, name):
    bpy.ops.object.select_all(action='DESELECT')
    for p in parts:
        p.select_set(True)
    bpy.context.view_layer.objects.active = parts[0]
    bpy.ops.object.join()
    obj = bpy.context.active_object
    obj.name = name
    bpy.context.view_layer.update()
    pts = [obj.matrix_world @ v.co for v in obj.data.vertices]
    min_z = min(p.z for p in pts)
    for v in obj.data.vertices:
        v.co.z -= min_z
    obj.data.update()
    obj.location = (0, 0, 0)
    return obj


def build_fire_orb():
    m_rim = ru.make_solid_material("Fire_RimGold", (0.76, 0.42, 0.14), roughness=0.26, metallic=0.88, specular=0.72)
    m_gem = ru.make_solid_material("Fire_GemRuby", (0.68, 0.08, 0.04), roughness=0.05, metallic=0.04, specular=0.95, coat_weight=1.0, coat_roughness=0.02, emission_color=(0.90, 0.14, 0.04), emission_strength=0.12)
    m_flm = ru.make_solid_material("Fire_FlameOuter", (1.0, 0.44, 0.04), roughness=0.18, specular=0.65, coat_weight=0.6, emission_color=(1.0, 0.38, 0.02), emission_strength=0.35)
    m_cor = ru.make_solid_material("Fire_FlameCore", (1.0, 0.88, 0.28), roughness=0.18, emission_color=(1.0, 0.84, 0.22), emission_strength=0.55)
    m_back = ru.make_solid_material("Fire_Back", (0.20, 0.05, 0.04), roughness=0.45, metallic=0.5)

    parts = [
        make_beveled_polygon_prism("Base", make_regular_poly(8, 0.49, 22.5), 0.0, 0.10, bevel=0.022, mat=m_back),
        make_frame_ring("Rim", make_regular_poly(8, 0.52, 22.5), make_regular_poly(8, 0.39, 22.5), 0.03, 0.26, bevel=0.022, mat=m_rim, flat=True),
        make_cabochon_dome("Gem", 0.425, 0.425, z_base=0.05, height=0.27, segs=32, rings=12, mat=m_gem),
        make_beveled_polygon_prism("FlameOuter", make_flame_pts(1.06), 0.24, 0.385, bevel=0.022, mat=m_flm),
        make_beveled_polygon_prism("FlameCore", make_teardrop_pts(0.095, 0.14, -0.09), 0.29, 0.435, bevel=0.016, mat=m_cor),
        make_sphere_blob("Ember1", 0.040, (0.21, 0.19, 0.30), (1, 1, 0.8), mat=m_cor),
        make_sphere_blob("Ember2", 0.028, (-0.21, 0.20, 0.29), (1, 1, 0.8), mat=m_flm),
    ]
    return join_parts(parts, "Rune_Fire_3D")


def build_water_orb():
    m_rim = ru.make_solid_material("Water_RimSilver", (0.58, 0.72, 0.86), roughness=0.22, metallic=0.90, specular=0.78)
    m_gem = ru.make_solid_material("Water_GemSapphire", (0.03, 0.28, 0.68), roughness=0.04, metallic=0.05, specular=0.98, coat_weight=1.0, coat_roughness=0.02, emission_color=(0.06, 0.44, 0.92), emission_strength=0.14)
    m_drop = ru.make_solid_material("Water_Droplet", (0.72, 0.94, 1.0), roughness=0.06, coat_weight=1.0, coat_roughness=0.02, emission_color=(0.42, 0.86, 1.0), emission_strength=0.18)
    m_wave = ru.make_solid_material("Water_Wave", (0.06, 0.56, 0.86), roughness=0.12, coat_weight=0.8, emission_color=(0.08, 0.66, 0.96), emission_strength=0.22)
    m_back = ru.make_solid_material("Water_Back", (0.04, 0.12, 0.24), roughness=0.45, metallic=0.55)

    parts = [
        make_beveled_polygon_prism("Base", make_regular_poly(32, 0.48), 0.0, 0.10, bevel=0.022, mat=m_back),
        make_frame_ring("Rim", make_regular_poly(32, 0.51), make_regular_poly(32, 0.39), 0.03, 0.26, bevel=0.024, mat=m_rim),
        make_cabochon_dome("Gem", 0.415, 0.415, z_base=0.05, height=0.27, segs=32, rings=12, mat=m_gem),
        make_beveled_polygon_prism("Drop", make_teardrop_pts(0.22, 0.28, 0.01), 0.24, 0.405, bevel=0.036, bevel_segs=3, mat=m_drop),
        make_sphere_blob("DropBelly", 0.16, (0.0, -0.070, 0.34), (1.12, 1.00, 0.58), mat=m_drop),
    ]
    for i in range(8):
        a = (2 * math.pi * i) / 8.0 + math.pi / 8.0
        parts.append(make_sphere_blob(f"Rivet_{i}", 0.032, (math.cos(a) * 0.45, math.sin(a) * 0.45, 0.262), (1, 1, 0.72), mat=m_rim))
    # Smooth sculpted curved wave ribbon across droplet lower belly
    wave_ribbon = [
        (-0.18, -0.07), (-0.11, -0.11), (-0.03, -0.085), (0.05, -0.065), (0.13, -0.095), (0.18, -0.075),
        (0.17, -0.13), (0.09, -0.145), (0.01, -0.13), (-0.08, -0.16), (-0.17, -0.12),
    ]
    parts.append(make_beveled_polygon_prism("WaveRibbon", list(reversed(wave_ribbon)), 0.34, 0.432, bevel=0.012, mat=m_wave))
    return join_parts(parts, "Rune_Water_3D")


def build_nature_orb():
    m_rim = ru.make_solid_material("Nature_RimBrass", (0.64, 0.52, 0.20), roughness=0.28, metallic=0.84, specular=0.68)
    m_gem = ru.make_solid_material("Nature_GemEmerald", (0.05, 0.42, 0.12), roughness=0.06, metallic=0.04, specular=0.92, coat_weight=1.0, coat_roughness=0.02, emission_color=(0.10, 0.58, 0.16), emission_strength=0.12)
    m_leaf = ru.make_solid_material("Nature_LeafBright", (0.36, 0.78, 0.14), roughness=0.20, coat_weight=0.55, emission_color=(0.34, 0.76, 0.12), emission_strength=0.20)
    m_stem = ru.make_solid_material("Nature_StemCream", (0.86, 0.76, 0.44), roughness=0.34, emission_color=(0.76, 0.66, 0.32), emission_strength=0.10)
    m_back = ru.make_solid_material("Nature_Back", (0.06, 0.18, 0.06), roughness=0.48, metallic=0.45)

    def leaf_pts(length=0.30, width=0.15, segs=18):
        pts = []
        for i in range(segs):
            a = (2 * math.pi * i) / segs
            x = math.cos(a) * length * 0.5
            y = math.sin(a) * width * (0.85 - 0.32 * math.cos(a))
            pts.append((x, y))
        return pts

    parts = [
        make_beveled_polygon_prism("Base", make_rounded_square(0.45, 0.14), 0.0, 0.10, bevel=0.022, mat=m_back),
        make_frame_ring("Rim", make_rounded_square(0.48, 0.16), make_rounded_square(0.36, 0.11), 0.03, 0.26, bevel=0.022, mat=m_rim),
        # Extruded rounded-square glossy emerald fill so corners fit tightly with zero gaps
        make_beveled_polygon_prism("GemBed", make_rounded_square(0.39, 0.12), 0.06, 0.24, bevel=0.045, bevel_segs=3, mat=m_gem),
        make_cabochon_dome("Gem", 0.38, 0.38, z_base=0.08, height=0.24, segs=32, rings=10, mat=m_gem),
    ]
    bpy.ops.mesh.primitive_cylinder_add(vertices=12, radius=0.034, depth=0.36, location=(0.0, -0.05, 0.34), rotation=(math.radians(90), 0, 0))
    stem = bpy.context.active_object
    stem.scale = (1.0, 0.82, 1.0)
    bpy.ops.object.transform_apply(location=False, rotation=False, scale=True)
    ru.set_flat_shading(stem, False)
    stem.data.materials.append(m_stem)
    parts.append(stem)

    parts.append(make_sphere_blob("GroundArc", 0.12, (0.0, -0.22, 0.305), (1.35, 0.38, 0.42), mat=m_stem))

    l1 = make_beveled_polygon_prism("LeafL", leaf_pts(0.34, 0.19), 0.0, 0.080, bevel=0.022, mat=m_leaf)
    l1.location = (-0.135, 0.05, 0.315)
    l1.rotation_euler = (math.radians(-10), math.radians(-16), math.radians(-38))
    l2 = make_beveled_polygon_prism("LeafR", leaf_pts(0.36, 0.20), 0.0, 0.085, bevel=0.024, mat=m_leaf)
    l2.location = (0.14, 0.12, 0.325)
    l2.rotation_euler = (math.radians(-10), math.radians(16), math.radians(36))
    parts.extend([l1, l2])
    return join_parts(parts, "Rune_Nature_3D")


def build_light_heal_orb():
    m_rim = ru.make_solid_material("Heal_RimGold", (0.86, 0.58, 0.14), roughness=0.22, metallic=0.90, specular=0.76)
    m_gem = ru.make_solid_material("Heal_GemHoney", (0.86, 0.48, 0.06), roughness=0.05, metallic=0.06, specular=0.95, coat_weight=1.0, coat_roughness=0.02, emission_color=(0.98, 0.62, 0.08), emission_strength=0.16)
    m_star = ru.make_solid_material("Heal_StarCream", (1.0, 0.94, 0.62), roughness=0.16, coat_weight=0.5, emission_color=(1.0, 0.90, 0.44), emission_strength=0.35)
    m_heart = ru.make_solid_material("Heal_HeartCoral", (0.92, 0.20, 0.28), roughness=0.12, coat_weight=0.95, coat_roughness=0.03, emission_color=(0.98, 0.28, 0.32), emission_strength=0.22)
    m_back = ru.make_solid_material("Heal_Back", (0.28, 0.16, 0.04), roughness=0.45, metallic=0.5)

    # Matching 16-vertex outer AND 16-vertex inner ring -> ZERO twisting or black artifacts!
    outer_16 = make_starburst_poly(8, 0.53, 0.43, 22.5)
    inner_16 = make_regular_poly(16, 0.365, 22.5)

    parts = [
        make_beveled_polygon_prism("Base", make_starburst_poly(8, 0.50, 0.40, 22.5), 0.0, 0.10, bevel=0.018, mat=m_back, flat=True),
        make_frame_ring("Rim", outer_16, inner_16, 0.03, 0.26, bevel=0.016, mat=m_rim, flat=True),
        make_cabochon_dome("Gem", 0.395, 0.395, z_base=0.05, height=0.27, segs=32, rings=12, mat=m_gem),
        make_beveled_polygon_prism("StarFlare", make_starburst_poly(4, 0.32, 0.095, 90.0), 0.24, 0.365, bevel=0.016, mat=m_star, flat=True),
        make_beveled_polygon_prism("Heart", make_heart_pts(0.0110, 0.004), 0.31, 0.44, bevel=0.022, bevel_segs=3, mat=m_heart),
    ]
    return join_parts(parts, "Rune_LightHeal_3D")


def build_dark_mana_orb():
    m_rim = ru.make_solid_material("Mana_RimSilver", (0.64, 0.52, 0.80), roughness=0.22, metallic=0.88, specular=0.76)
    m_gem = ru.make_solid_material("Mana_GemViolet", (0.24, 0.06, 0.48), roughness=0.05, metallic=0.08, specular=0.96, coat_weight=1.0, coat_roughness=0.02, emission_color=(0.42, 0.12, 0.82), emission_strength=0.18)
    m_moon = ru.make_solid_material("Mana_MoonLilac", (0.86, 0.70, 1.0), roughness=0.14, coat_weight=0.7, emission_color=(0.76, 0.52, 1.0), emission_strength=0.28)
    m_star = ru.make_solid_material("Mana_StarGold", (1.0, 0.78, 0.20), roughness=0.16, metallic=0.70, emission_color=(1.0, 0.74, 0.18), emission_strength=0.45)
    m_back = ru.make_solid_material("Mana_Back", (0.12, 0.04, 0.20), roughness=0.45, metallic=0.52)

    parts = [
        make_beveled_polygon_prism("Base", make_regular_poly(4, 0.53, 0.0), 0.0, 0.10, bevel=0.022, mat=m_back, flat=True),
        make_frame_ring("Rim", make_regular_poly(4, 0.56, 0.0), make_regular_poly(4, 0.40, 0.0), 0.03, 0.26, bevel=0.022, mat=m_rim, flat=True),
        make_beveled_polygon_prism("GemBed", make_regular_poly(4, 0.42, 0.0), 0.06, 0.24, bevel=0.042, bevel_segs=3, mat=m_gem),
        make_cabochon_dome("Gem", 0.37, 0.37, z_base=0.08, height=0.24, segs=24, rings=10, mat=m_gem),
        make_beveled_polygon_prism("Moon", make_crescent_pts(0.22, 0.175, 0.085, 0.04), 0.26, 0.395, bevel=0.018, mat=m_moon),
    ]
    star = make_beveled_polygon_prism("Star", make_starburst_poly(4, 0.108, 0.036, 90.0), 0.29, 0.43, bevel=0.012, mat=m_star, flat=True)
    star.location = (0.095, 0.085, 0.0)
    parts.append(star)
    return join_parts(parts, "Rune_DarkMana_3D")


def setup_gem_studio_lights(scene):
    for obj in list(bpy.data.objects):
        if obj.type == 'LIGHT':
            bpy.data.objects.remove(obj, do_unlink=True)
    world = scene.world or bpy.data.worlds.new("GemWorld")
    scene.world = world
    world.use_nodes = True
    nt = world.node_tree
    nt.nodes.clear()
    out = nt.nodes.new('ShaderNodeOutputWorld')
    bg = nt.nodes.new('ShaderNodeBackground')
    bg.inputs['Color'].default_value = (0.76, 0.72, 0.80, 1.0)
    bg.inputs['Strength'].default_value = 0.24
    nt.links.new(bg.outputs['Background'], out.inputs['Surface'])

    # Crisp overhead-left softbox for juicy curved specular highlight across dark jewel domes
    key = bpy.data.lights.new("GemKey", type='AREA')
    key.energy = 36.0
    key.shape = 'DISK'
    key.size = 1.6
    key.color = (1.0, 0.97, 0.90)
    ko = bpy.data.objects.new("GemKey", key)
    ko.location = (-2.1, -1.9, 3.2)
    ko.rotation_euler = (Vector((0, 0, 0.2)) - ko.location).to_track_quat('-Z', 'Y').to_euler()
    scene.collection.objects.link(ko)

    # Cool lower-right rim fill for beveled edges
    fill = bpy.data.lights.new("GemFill", type='AREA')
    fill.energy = 12.0
    fill.shape = 'RECTANGLE'
    fill.size = 2.4
    fill.size_y = 1.6
    fill.color = (0.78, 0.88, 1.0)
    fo = bpy.data.objects.new("GemFill", fill)
    fo.location = (2.6, -1.5, 1.9)
    fo.rotation_euler = (Vector((0, 0, 0.2)) - fo.location).to_track_quat('-Z', 'Y').to_euler()
    scene.collection.objects.link(fo)

    # Warm back rim light to define metallic silhouettes
    rim = bpy.data.lights.new("GemRim", type='AREA')
    rim.energy = 26.0
    rim.shape = 'DISK'
    rim.size = 1.8
    rim.color = (1.0, 0.88, 0.68)
    ro = bpy.data.objects.new("GemRim", rim)
    ro.location = (0.4, 2.5, 2.3)
    ro.rotation_euler = (Vector((0, 0, 0.2)) - ro.location).to_track_quat('-Z', 'Y').to_euler()
    scene.collection.objects.link(ro)


def point_camera(scene, pos, target, lens=72.0):
    cam = scene.camera
    if cam is None:
        cd = bpy.data.cameras.new("GemCam")
        cam = bpy.data.objects.new("GemCam", cd)
        scene.collection.objects.link(cam)
        scene.camera = cam
    cam.data.type = 'PERSP'
    cam.data.lens = lens
    cam.location = Vector(pos)
    cam.rotation_euler = (Vector(target) - Vector(pos)).to_track_quat('-Z', 'Y').to_euler()
    return cam


ORBS = [
    ("rune_fire", "rune_fire_3d", "Fire Rune", build_fire_orb),
    ("rune_water", "rune_water_3d", "Water Rune", build_water_orb),
    ("rune_nature", "rune_nature_3d", "Nature Rune", build_nature_orb),
    ("rune_light_heal", "rune_light_heal_3d", "Heal Rune", build_light_heal_orb),
    ("rune_dark_mana", "rune_dark_mana_3d", "Mana Rune", build_dark_mana_orb),
]


def main():
    front_paths = {}
    angle_paths = {}

    for svg_name, out_name, label, builder in ORBS:
        bpy.ops.wm.read_factory_settings(use_empty=True)
        scene = bpy.context.scene
        ru.configure_cycles_cpu(scene, width=256, height=256, samples=48, transparent=True)
        scene.view_settings.exposure = -0.15
        setup_gem_studio_lights(scene)
        orb = builder()

        glb_path = OUT_GLB_DIR / f"{out_name}.glb"
        bpy.ops.export_scene.gltf(
            filepath=str(glb_path),
            export_format='GLB',
            export_yup=True,
            export_materials='EXPORT',
        )
        print(f"Exported 3D rune -> {glb_path}")

        tilt = math.radians(15.0)
        dist = 2.65
        point_camera(scene, (0.0, -dist * math.sin(tilt), dist * math.cos(tilt) + 0.16), (0.0, -0.02, 0.18), lens=72.0)
        p256 = OUT_256 / f"{out_name}.png"
        scene.render.filepath = str(p256)
        bpy.ops.render.render(write_still=True)

        im256 = Image.open(p256).convert("RGBA")
        im256.resize((128, 128), Image.LANCZOS).save(OUT_128 / f"{out_name}.png")
        im256.resize((64, 64), Image.LANCZOS).save(OUT_64 / f"{out_name}.png")
        front_paths[svg_name] = p256

        scene.render.resolution_x = 240
        scene.render.resolution_y = 180
        az = math.radians(32.0)
        el = math.radians(34.0)
        d2 = 2.45
        point_camera(scene, (math.sin(az) * math.cos(el) * d2, -math.cos(az) * math.cos(el) * d2, math.sin(el) * d2 + 0.12), (0.0, 0.0, 0.16), lens=65.0)
        pa = TMP_DIR / f"{out_name}_34.png"
        scene.render.filepath = str(pa)
        bpy.ops.render.render(write_still=True)
        angle_paths[svg_name] = pa

    bpy.ops.wm.read_factory_settings(use_empty=True)
    scene = bpy.context.scene
    ru.configure_cycles_cpu(scene, width=1280, height=540, samples=48, transparent=False)
    scene.view_settings.exposure = -0.15
    setup_gem_studio_lights(scene)
    ru.add_studio_floor(scene, z=0.0, size=18.0, color=(0.18, 0.15, 0.14, 1.0))
    for i, (_, out_name, _, builder) in enumerate(ORBS):
        orb = builder()
        orb.location = ((i - 2) * 1.32, 0.0, 0.0)
    point_camera(scene, (0.0, -3.6, 5.2), (0.0, -0.05, 0.18), lens=50.0)
    ru.save_packed_blend(OUT_BLEND)

    W, H = 1440, 940
    canvas = Image.new("RGB", (W, H), (44, 35, 32))
    draw = ImageDraw.Draw(canvas)
    f_title = ru.load_pil_font(26, bold=True)
    f_sub = ru.load_pil_font(20, bold=True)
    f_lbl = ru.load_pil_font(16, bold=True)
    f_sm = ru.load_pil_font(14, bold=False)

    draw.rounded_rectangle([24, 18, W - 24, 82], radius=16, fill=(72, 54, 44), outline=(218, 182, 118), width=2)
    draw.text((46, 35), "Three Realms Balance — 3D Sculpted Puzzle Rune Orbs (GLB + 256/128/64px PNG)", fill=(252, 238, 208), font=f_title)

    # Top card: all 5 orbs large + 3/4 depth thumbnail
    draw.rounded_rectangle([24, 102, W - 24, 526], radius=16, fill=(58, 46, 42), outline=(182, 146, 100), width=3)
    draw.text((46, 116), "5 Sculpted 3D Cabochon Medallions (15° UI Token View + 3/4 Depth Angle Below)", fill=(246, 228, 194), font=f_sub)
    for i, (svg_name, out_name, label, _) in enumerate(ORBS):
        cx = 166 + i * 276
        # Soft radial backing disc card
        draw.rounded_rectangle([cx - 118, 156, cx + 118, 476], radius=14, fill=(76, 60, 54), outline=(138, 108, 82), width=2)
        im_f = Image.open(front_paths[svg_name]).convert("RGBA").resize((206, 206), Image.LANCZOS)
        canvas.paste(im_f, (cx - 103, 162), im_f)
        tw = draw.textlength(label, font=f_lbl)
        draw.text((cx - tw / 2, 366), label, fill=(250, 236, 204), font=f_lbl)
        # 3/4 depth angle inset
        im_a = Image.open(angle_paths[svg_name]).convert("RGBA").resize((120, 90), Image.LANCZOS)
        draw.rounded_rectangle([cx - 64, 392, cx + 64, 468], radius=8, fill=(44, 34, 32), outline=(120, 94, 72), width=1)
        canvas.paste(im_a, (cx - 60, 386), im_a)
    draw.text((46, 488), "Saved as pure-PBR .glb under models/props/rune_orbs/  +  editable blend/rune_orbs_3d.blend", fill=(214, 196, 172), font=f_sm)

    # Bottom-left card: 2D Flat SVG vs 3D Sculpted Gem comparison
    draw.rounded_rectangle([24, 546, 820, 916], radius=16, fill=(242, 232, 214), outline=(172, 134, 90), width=3)
    draw.text((46, 562), "Before vs. After: 2D Flat SVG  vs.  New 3D Sculpted Gem", fill=(70, 48, 34), font=f_sub)
    for row_i, (svg_name, out_name, label, _) in enumerate(ORBS[:3]):
        cx = 160 + row_i * 260
        p2d = OUT_2D_128 / f"{svg_name}.png"
        if p2d.exists():
            im2 = Image.open(p2d).convert("RGBA").resize((104, 104), Image.LANCZOS)
            canvas.paste(im2, (cx - 108, 632), im2)
        draw.text((cx - 86, 748), "2D SVG", fill=(104, 76, 54), font=f_sm)
        draw.text((cx + 0, 668), "->", fill=(140, 94, 48), font=f_title)
        im3 = Image.open(front_paths[svg_name]).convert("RGBA").resize((126, 126), Image.LANCZOS)
        canvas.paste(im3, (cx + 12, 622), im3)
        draw.text((cx + 38, 748), "3D Gem", fill=(140, 74, 34), font=f_lbl)
        # Name pill
        tw = draw.textlength(label, font=f_lbl)
        draw.rounded_rectangle([cx - 64, 790, cx + 64, 822], radius=8, fill=(76, 56, 44))
        draw.text((cx - tw / 2, 796), label, fill=(250, 236, 204), font=f_lbl)
    draw.text((46, 862), "Note: 3D orbs keep colorblind-friendly outer shapes (Octagon / Circle / Square / Star / Diamond)", fill=(92, 68, 48), font=f_sm)

    # Bottom-right card: Live 6x4 Puzzle Board Mockup with 3D orbs!
    draw.rounded_rectangle([840, 546, W - 24, 916], radius=16, fill=(40, 32, 28), outline=(212, 174, 110), width=3)
    draw.text((864, 562), "6x4 Puzzle Board Mockup (3D @ 68px)", fill=(250, 232, 194), font=f_sub)
    pattern = [
        [0, 1, 2, 0, 3, 4],
        [1, 3, 0, 2, 4, 2],
        [2, 0, 4, 1, 1, 3],
        [4, 2, 1, 3, 0, 0],
    ]
    r64s = [Image.open(front_paths[o[0]]).convert("RGBA").resize((68, 68), Image.LANCZOS) for o in ORBS]
    gx0, gy0 = 882, 608
    cell = 74
    for r in range(4):
        for c in range(6):
            tx, ty = gx0 + c * cell, gy0 + r * cell
            bg_c = (68, 54, 48) if (r + c) % 2 == 0 else (56, 44, 40)
            draw.rounded_rectangle([tx, ty, tx + 70, ty + 70], radius=10, fill=bg_c, outline=(96, 76, 62), width=1)
            canvas.paste(r64s[pattern[r][c]], (tx + 1, ty + 1), r64s[pattern[r][c]])

    canvas.save(OUT_PREV)
    print(f"Saved showcase -> {OUT_PREV}")


if __name__ == "__main__":
    main()
