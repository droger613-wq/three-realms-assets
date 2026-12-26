"""Shared helpers for Wave 5 art-matched KayKit-style 3D characters (models/characters_art/).

Verified technical conventions:
- Solid materials use linear RGB = (sRGB / 255.0) ** 2.2 so colors stay rich under AgX.
- Verified KayKit REST -> Idle_Rig (frame 8) handslot axes:
    handslot.r REST (-0.883, 0.0, 1.049) -> Idle (-0.491, -0.108, 0.633):
      REST +X -> Idle UP (0,0,+1) | REST -X -> Idle DOWN (0,0,-1) (keep <= 0.56m)
      REST -Y -> Idle FORWARD (-0.16,-0.99,0) | REST +Z -> Idle OUTWARD RIGHT (-0.99,+0.16,0)
    handslot.l REST (+0.883, 0.0, 1.049) -> Idle (+0.507, +0.017, 0.629):
      REST -X -> Idle UP (0,0,+1) | REST +X -> Idle DOWN (0,0,-1) (keep <= 0.52m)
      REST -Y -> Idle FORWARD (+0.26,-0.96,0) | REST +Z -> Idle OUTWARD LEFT (+0.96,+0.26,0)
- Clears NLA tracks before pruning unused actions so lineup .blend files stay compact (< 8 MB).
"""
import math
from pathlib import Path

import bpy
from mathutils import Vector
from PIL import Image, ImageDraw

import render_utils as ru
import char_kitbash_utils as ck

BASE_DIR = ck.BASE_DIR
OUT_DIR = BASE_DIR / "models" / "characters_art"
TMP_DIR = BASE_DIR / "previews" / "_tmp_art_chars"
OUT_DIR.mkdir(parents=True, exist_ok=True)
TMP_DIR.mkdir(parents=True, exist_ok=True)


def srgb_to_lin(rgb255):
    return tuple((max(0, min(255, c)) / 255.0) ** 2.2 for c in rgb255)


def srgb_mat(name, rgb255, roughness=0.72, metallic=0.0, emission_strength=0.0):
    return ru.make_solid_material(
        name, srgb_to_lin(rgb255),
        roughness=roughness, metallic=metallic,
        emission_strength=emission_strength,
    )


def hand_anchor(side, preset="default"):
    """Return REST-pose grip anchor (hx, hy, hz) for side='r' or 'l'."""
    dx = {
        "broad_male": 0.055,
        "stout_dwarf": 0.055,
        "slim_female": -0.035,
        "goblin": -0.020,
        "tall_elf": -0.025,
    }.get(preset, 0.0)
    if side == "r":
        return (-0.883 - dx, 0.0, 1.049)
    return (0.883 + dx, 0.0, 1.049)


def add_chain(prefix, pts, seg=8):
    """Create tapered segments along 3D polyline pts=[(x,y,z,rad,mat), ...]."""
    parts = []
    for i, (tx, ty, tz, rad, mm) in enumerate(pts):
        if i < len(pts) - 1:
            nx, ny, nz = pts[i + 1][:3]
            d = Vector((nx - tx, ny - ty, nz - tz))
            if d.length < 1e-5:
                continue
            mid = Vector((tx, ty, tz)) + d * 0.5
            q = d.normalized().to_track_quat('Z', 'Y')
            parts.append(ck.add_cone(
                f"{prefix}_{i}", rad, pts[i + 1][3] * 1.04,
                d.length * 1.32, seg, mid, rot=q.to_euler(), mat=mm
            ))
        else:
            parts.append(ck.add_sphere(
                f"{prefix}_Tip", rad * 1.06, (tx, ty, tz),
                seg=seg, ring=max(5, seg - 2), mat=mm
            ))
    return parts


def tag_vg(obj, bone_name):
    vg = obj.vertex_groups.get(bone_name) or obj.vertex_groups.new(name=bone_name)
    vg.add(list(range(len(obj.data.vertices))), 1.0, 'REPLACE')
    return obj


def bind_hair_back(parts, name, arm, bone="head"):
    return ck.bind_object_to_bone(ck.join_objects(parts, name), arm, bone)


def add_hair_cap_and_back(prefix, hb, m_hair, back_len=0.72, back_w=1.18, seg=12, side_locks=True):
    parts = [
        ck.add_sphere(f"{prefix}_Cap", 0.47, (0, 0.04, hb["zmax"] - 0.16), (1.03, 1.02, 0.48), seg=seg, ring=8, mat=m_hair),
        ck.add_cone(f"{prefix}_Back", 0.36, 0.22, back_len, 10,
                    (0, hb["ymax"] + 0.01, hb["cz"] - back_len * 0.28),
                    rot=(math.radians(10), 0, 0), scale=(back_w, 0.40, 1.0), mat=m_hair),
    ]
    if side_locks:
        for side in (-1, 1):
            parts.append(ck.add_sphere(f"{prefix}_Side_{side}", 0.14,
                                       (side * 0.38, -0.02, hb["cz"] - 0.06),
                                       (0.64, 0.85, 1.55), seg=9, ring=6, mat=m_hair))
    return parts


def add_elf_ears(prefix, hb, m_skin, length=0.40, droop_deg=76):
    parts = []
    for side in (-1, 1):
        parts.append(ck.add_cone(
            f"{prefix}_Ear_{side}", 0.085, 0.014, length, 6,
            (side * (hb["xmax"] + length * 0.26), -0.02, hb["cz"] + 0.02),
            rot=(math.radians(-10), math.radians(side * droop_deg), math.radians(-side * 16)),
            scale=(0.62, 1.0, 1.0), mat=m_skin,
        ))
    return parts


def add_goblin_ears(prefix, hb, m_skin, length=0.44):
    parts = []
    for side in (-1, 1):
        parts.append(ck.add_cone(
            f"{prefix}_GEar_{side}", 0.10, 0.014, length, 6,
            (side * (hb["xmax"] + length * 0.28), 0.0, hb["cz"] + 0.01),
            rot=(math.radians(-6), math.radians(side * 86), math.radians(-side * 10)),
            scale=(0.56, 1.0, 1.0), mat=m_skin,
        ))
    return parts


def add_full_beard(prefix, hb, m_hair, length=0.44, width=1.18):
    return [
        ck.add_sphere(f"{prefix}_Moust", 0.16, (0, hb["nose_y"] - 0.01, hb["cz"] - 0.15),
                      (1.52, 0.56, 0.52), seg=10, ring=6, mat=m_hair),
        ck.add_cone(f"{prefix}_Beard", 0.085, 0.23 * width, length, 8,
                    (0, hb["nose_y"] + 0.03, hb["cz"] - 0.22 - length * 0.42),
                    rot=(math.radians(-10), 0, 0), scale=(width, 0.62, 1.0), mat=m_hair),
        ck.add_sphere(f"{prefix}_ChinL", 0.13, (-0.18, hb["nose_y"] + 0.08, hb["cz"] - 0.17),
                      (0.95, 0.65, 1.0), seg=8, ring=6, mat=m_hair),
        ck.add_sphere(f"{prefix}_ChinR", 0.13, (0.18, hb["nose_y"] + 0.08, hb["cz"] - 0.17),
                      (0.95, 0.65, 1.0), seg=8, ring=6, mat=m_hair),
    ]


def build_quiver_back(loc, m_leath, m_shaft, m_fletch):
    cx, cy, cz = loc
    parts = [
        ck.add_cone("QuiverBody", 0.115, 0.095, 0.54, 8, (cx, cy, cz),
                    rot=(math.radians(8), math.radians(-26), 0), mat=m_leath),
        ck.add_torus("QuiverRim", 0.118, 0.020, (cx + 0.11, cy + 0.03, cz + 0.24),
                     rot=(math.radians(8), math.radians(-26), 0), mat=m_fletch),
    ]
    for i, off in enumerate((-0.04, 0.0, 0.04)):
        parts.append(ck.add_cone(f"ArrShaft_{i}", 0.015, 0.015, 0.28, 6,
                                 (cx + 0.17 + off, cy + 0.04 + off * 0.4, cz + 0.36),
                                 rot=(math.radians(8), math.radians(-26), 0), mat=m_shaft))
        parts.append(ck.add_box(f"ArrFletch_{i}", (0.06, 0.018, 0.09),
                                (cx + 0.22 + off, cy + 0.05 + off * 0.4, cz + 0.46),
                                rot=(math.radians(8), math.radians(-26), 0.3 * i), mat=m_fletch))
    return parts


def build_bow_left(anchor, m_wood, m_str, m_trim=None, span=0.46):
    """handslot.l: REST -X -> Idle UP, REST +X -> Idle DOWN, REST -Y -> Idle FORWARD."""
    hx, hy, hz = anchor
    pts = [
        (hx - span, hy + 0.10, hz, 0.020, m_wood),
        (hx - span * 0.68, hy - 0.10, hz, 0.030, m_trim or m_wood),
        (hx - span * 0.30, hy - 0.20, hz, 0.034, m_wood),
        (hx, hy - 0.04, hz, 0.038, m_trim or m_wood),
        (hx + span * 0.30, hy - 0.20, hz, 0.034, m_wood),
        (hx + span * 0.68, hy - 0.10, hz, 0.030, m_trim or m_wood),
        (hx + span, hy + 0.10, hz, 0.020, m_wood),
    ]
    parts = add_chain("BowLimb", pts, seg=7)
    parts.append(ck.add_cone("BowString", 0.008, 0.008, span * 2.0, 5,
                             (hx, hy + 0.095, hz), rot=(0, math.radians(90), 0), mat=m_str))
    return parts


def build_warhammer_right(anchor, m_wood, m_iron, m_gold):
    """handslot.r: haft along REST -Y (forward) with slight +X tilt, big forged head."""
    hx, hy, hz = anchor
    parts = [
        ck.add_cone("HamShaft", 0.034, 0.038, 0.92, 8, (hx + 0.08, hy - 0.28, hz),
                    rot=(math.radians(82), 0, math.radians(-12)), mat=m_wood),
        ck.add_sphere("HamPommel", 0.052, (hx - 0.02, hy + 0.16, hz), mat=m_gold),
        ck.add_box("HamHead", (0.24, 0.22, 0.44), (hx + 0.16, hy - 0.68, hz),
                   rot=(0, 0, math.radians(-12)), mat=m_iron, bevel=0.035),
        ck.add_box("HamBand", (0.14, 0.24, 0.14), (hx + 0.16, hy - 0.68, hz),
                   rot=(0, 0, math.radians(-12)), mat=m_gold, bevel=0.02),
    ]
    return parts


def build_abacus_left(anchor, m_wood, m_bead_a, m_bead_b):
    """handslot.l: outer face on +Z, up = -X, down = +X, forward = -Y."""
    hx, hy, hz = anchor
    cx, cy, cz = hx - 0.04, hy - 0.08, hz + 0.13
    parts = [
        ck.add_box("AbaBack", (0.36, 0.28, 0.04), (cx, cy, cz), mat=m_wood, bevel=0.008),
        ck.add_box("AbaTop", (0.045, 0.30, 0.068), (cx - 0.16, cy, cz), mat=m_wood, bevel=0.008),
        ck.add_box("AbaBot", (0.045, 0.30, 0.068), (cx + 0.16, cy, cz), mat=m_wood, bevel=0.008),
        ck.add_box("AbaLeft", (0.36, 0.045, 0.068), (cx, cy - 0.13, cz), mat=m_wood, bevel=0.008),
        ck.add_box("AbaRight", (0.36, 0.045, 0.068), (cx, cy + 0.13, cz), mat=m_wood, bevel=0.008),
        ck.add_box("AbaBar", (0.025, 0.26, 0.065), (cx - 0.04, cy, cz + 0.005), mat=m_wood),
    ]
    for r_idx, dy in enumerate((-0.075, -0.025, 0.025, 0.075)):
        parts.append(ck.add_cone(f"AbaRod_{r_idx}", 0.007, 0.007, 0.28, 6,
                                 (cx, cy + dy, cz + 0.026), rot=(0, math.radians(90), 0), mat=m_bead_b))
        for b_idx, bx in enumerate((-0.10, 0.03, 0.09)):
            mm = m_bead_b if b_idx == 0 else m_bead_a
            parts.append(ck.add_sphere(f"AbaB_{r_idx}_{b_idx}", 0.024, (cx + bx, cy + dy, cz + 0.032),
                                       (0.75, 1.0, 0.85), seg=8, ring=6, mat=mm))
    return parts


def build_staff_right(anchor, m_wood, head_fn=None, top_len=0.95, bot_len=0.50, tilt_deg=8):
    """handslot.r: REST +X -> Idle UP, REST -X -> Idle DOWN (bot_len <= 0.54 keeps foot off floor)."""
    hx, hy, hz = anchor
    total = top_len + bot_len
    mid_x = hx + (top_len - bot_len) * 0.5
    tilt = math.radians(tilt_deg)
    parts = [
        ck.add_cone("StaffShaft", 0.030, 0.038, total, 8,
                    (mid_x, hy - math.sin(tilt) * (top_len - bot_len) * 0.35, hz),
                    rot=(math.radians(tilt_deg), math.radians(90), 0), mat=m_wood),
    ]
    top_pos = (hx + top_len, hy - math.sin(tilt) * top_len * 0.55, hz)
    if head_fn is not None:
        parts.extend(head_fn(top_pos))
    return parts


def build_spear_right(anchor, m_wood, m_iron, m_tassel=None, top_len=1.08, bot_len=0.50):
    def head(pos):
        tx, ty, tz = pos
        ps = [
            ck.add_cone("SpearSocket", 0.046, 0.038, 0.14, 8, (tx - 0.02, ty, tz),
                        rot=(0, math.radians(90), 0), mat=m_iron),
            ck.add_cone("SpearBlade", 0.095, 0.008, 0.38, 4, (tx + 0.22, ty, tz),
                        rot=(0, math.radians(90), 0), scale=(0.45, 1.0, 1.0), mat=m_iron),
        ]
        if m_tassel is not None:
            ps.append(ck.add_cone("SpearTassel", 0.075, 0.035, 0.22, 7, (tx - 0.15, ty, tz),
                                  rot=(0, math.radians(-90), 0), mat=m_tassel))
        return ps
    return build_staff_right(anchor, m_wood, head_fn=head, top_len=top_len, bot_len=bot_len, tilt_deg=4)


def build_sword_right(anchor, m_blade, m_guard, m_grip, m_gem=None, length=0.92):
    """handslot.r: sword extends forward along REST -Y."""
    hx, hy, hz = anchor
    parts = [
        ck.add_cone("SwGrip", 0.030, 0.028, 0.22, 8, (hx, hy + 0.02, hz), rot=(math.radians(90), 0, 0), mat=m_grip),
        ck.add_sphere("SwPommel", 0.048, (hx, hy + 0.14, hz), mat=m_guard),
        ck.add_box("SwGuard", (0.06, 0.07, 0.28), (hx, hy - 0.10, hz), mat=m_guard, bevel=0.015),
        ck.add_box("SwBlade", (0.036, length * 0.78, 0.12), (hx, hy - 0.12 - length * 0.39, hz), mat=m_blade, bevel=0.010),
        ck.add_cone("SwTip", 0.068, 0.008, length * 0.26, 4, (hx, hy - 0.12 - length * 0.90, hz),
                    rot=(math.radians(-90), 0, 0), scale=(0.45, 1.0, 1.0), mat=m_blade),
    ]
    if m_gem is not None:
        parts.append(ck.add_sphere("SwGem", 0.038, (hx, hy - 0.10, hz), (1.3, 0.9, 0.9), mat=m_gem))
    return parts


def build_dagger(anchor, side, m_blade, m_guard, m_grip, m_gem=None, length=0.52):
    hx, hy, hz = anchor
    p = f"Dag_{side}"
    parts = [
        ck.add_cone(f"{p}_Grip", 0.024, 0.024, 0.18, 8, (hx, hy + 0.02, hz), rot=(math.radians(90), 0, 0), mat=m_grip),
        ck.add_box(f"{p}_Guard", (0.05, 0.06, 0.19), (hx, hy - 0.08, hz), mat=m_guard, bevel=0.012),
        ck.add_box(f"{p}_Blade", (0.026, length * 0.65, 0.085), (hx, hy - 0.08 - length * 0.32, hz), mat=m_blade, bevel=0.006),
        ck.add_cone(f"{p}_Tip", 0.050, 0.006, length * 0.35, 4, (hx, hy - 0.08 - length * 0.80, hz),
                    rot=(math.radians(-90), 0, 0), scale=(0.45, 1.0, 1.0), mat=m_blade),
    ]
    if m_gem is not None:
        parts.append(ck.add_sphere(f"{p}_Gem", 0.032, (hx, hy - 0.08, hz), mat=m_gem))
    return parts


def build_battleaxe_right(anchor, m_wood, m_iron, m_wrap):
    hx, hy, hz = anchor
    parts = [
        ck.add_cone("AxeShaft", 0.034, 0.038, 1.06, 8, (hx, hy - 0.28, hz), rot=(math.radians(90), 0, 0), mat=m_wood),
        ck.add_cone("AxeWrap", 0.044, 0.044, 0.18, 8, (hx, hy - 0.66, hz), rot=(math.radians(90), 0, 0), mat=m_wrap),
        ck.add_box("AxeNeck", (0.14, 0.18, 0.10), (hx + 0.06, hy - 0.72, hz), mat=m_iron, bevel=0.015),
        ck.add_box("AxeBlade", (0.38, 0.30, 0.055), (hx + 0.20, hy - 0.73, hz), mat=m_iron, bevel=0.016),
        ck.add_cone("AxeBackSpike", 0.075, 0.01, 0.20, 4, (hx - 0.12, hy - 0.72, hz),
                    rot=(0, math.radians(-90), 0), mat=m_iron),
    ]
    return parts


def build_shield_left(anchor, m_rim, m_face, m_cross):
    """handslot.l: outer face points along +Z, top = -X, bottom = +X."""
    hx, hy, hz = anchor
    cz = hz + 0.12
    parts = [
        ck.add_box("ShFaceTop", (0.40, 0.44, 0.055), (hx - 0.06, hy - 0.04, cz), mat=m_face, bevel=0.015),
        ck.add_box("ShFaceBot", (0.30, 0.30, 0.052), (hx + 0.14, hy - 0.04, cz),
                   rot=(0, 0, math.radians(45)), mat=m_face, bevel=0.012),
        ck.add_box("ShRimT", (0.05, 0.48, 0.072), (hx - 0.26, hy - 0.04, cz + 0.008), mat=m_rim, bevel=0.012),
        ck.add_box("ShRimL", (0.42, 0.05, 0.072), (hx - 0.06, hy - 0.26, cz + 0.008), mat=m_rim, bevel=0.012),
        ck.add_box("ShRimR", (0.42, 0.05, 0.072), (hx - 0.06, hy + 0.18, cz + 0.008), mat=m_rim, bevel=0.012),
        # Bold golden cross offset +0.040m proud of face (zero Z-fighting!)
        ck.add_box("ShCrossV", (0.40, 0.075, 0.030), (hx + 0.02, hy - 0.04, cz + 0.040), mat=m_cross, bevel=0.008),
        ck.add_box("ShCrossH", (0.075, 0.28, 0.030), (hx - 0.06, hy - 0.04, cz + 0.040), mat=m_cross, bevel=0.008),
    ]
    return parts


def build_firstaid_box_left(anchor, m_white, m_green, m_handle):
    """handslot.l: hangs downward along REST +X (drop <= 0.40m so well above floor)."""
    hx, hy, hz = anchor
    cx, cy, cz = hx + 0.24, hy - 0.02, hz + 0.06
    return [
        ck.add_box("MedHandleL", (0.08, 0.03, 0.03), (hx + 0.06, cy - 0.08, cz), mat=m_handle),
        ck.add_box("MedHandleR", (0.08, 0.03, 0.03), (hx + 0.06, cy + 0.08, cz), mat=m_handle),
        ck.add_box("MedHandleBar", (0.03, 0.19, 0.036), (hx + 0.03, cy, cz), mat=m_handle, bevel=0.008),
        ck.add_box("MedBody", (0.30, 0.40, 0.22), (cx, cy, cz), mat=m_white, bevel=0.025),
        # Proud green crosses on both outer (+Z) and forward (-Y) sides
        ck.add_box("MedCrOV", (0.16, 0.055, 0.026), (cx, cy, cz + 0.125), mat=m_green),
        ck.add_box("MedCrOH", (0.055, 0.16, 0.026), (cx, cy, cz + 0.125), mat=m_green),
        ck.add_box("MedCrFV", (0.16, 0.026, 0.055), (cx, cy - 0.215, cz), mat=m_green),
        ck.add_box("MedCrFH", (0.055, 0.026, 0.14), (cx, cy - 0.215, cz), mat=m_green),
    ]


def build_spatula_right(anchor, m_wood, m_metal):
    hx, hy, hz = anchor
    return [
        ck.add_cone("SpatGrip", 0.028, 0.025, 0.24, 8, (hx + 0.06, hy - 0.04, hz),
                    rot=(math.radians(18), math.radians(90), 0), mat=m_wood),
        ck.add_box("SpatNeck", (0.28, 0.03, 0.025), (hx + 0.30, hy - 0.08, hz), mat=m_metal),
        ck.add_box("SpatHead", (0.24, 0.18, 0.020), (hx + 0.54, hy - 0.10, hz), mat=m_metal, bevel=0.008),
    ]


def build_broom_right(anchor, m_wood, m_straw, m_tie):
    hx, hy, hz = anchor
    return [
        ck.add_cone("BroomStick", 0.026, 0.028, 1.30, 8, (hx + 0.22, hy - 0.05, hz),
                    rot=(math.radians(12), math.radians(90), 0), mat=m_wood),
        ck.add_cone("BroomTie", 0.058, 0.052, 0.09, 8, (hx - 0.34, hy + 0.06, hz),
                    rot=(math.radians(12), math.radians(90), 0), mat=m_tie),
        ck.add_cone("BroomBristle", 0.18, 0.060, 0.32, 10, (hx - 0.50, hy + 0.09, hz),
                    rot=(math.radians(12), math.radians(90), 0), scale=(1.0, 0.65, 1.0), mat=m_straw),
    ]


def build_spider_lower_body(m_abdo, m_leg, m_trim, m_gem, gothic_lace=False):
    """Build 8-legged spider abdomen touching z=0.0 (bind to hips after removing LegLeft/LegRight)."""
    parts = [
        ck.add_sphere("SpAbdomen", 0.44, (0, 0.42, 0.46), (1.06, 1.32, 0.92), seg=14, ring=10, mat=m_abdo),
        ck.add_sphere("SpCollar", 0.30, (0, 0.04, 0.58), (1.18, 1.12, 0.68), seg=12, ring=8, mat=m_trim),
        ck.add_sphere("SpGem", 0.062, (0, -0.28, 0.58), (0.85, 0.55, 1.15), mat=m_gem),
    ]
    if gothic_lace:
        parts.append(ck.add_cone("SpLaceUpper", 0.56, 0.28, 0.30, 12, (0, 0.12, 0.56), mat=m_trim))
        parts.append(ck.add_cone("SpLaceLower", 0.64, 0.38, 0.26, 14, (0, 0.22, 0.42), mat=m_abdo))
        for i in range(10):
            ang = i * (math.pi * 2 / 10)
            parts.append(ck.add_sphere(f"SpRuffle_{i}", 0.11,
                                       (math.cos(ang) * 0.52, 0.18 + math.sin(ang) * 0.44, 0.34),
                                       (1.0, 1.0, 0.55), seg=7, ring=5, mat=m_trim))
    leg_angles = (-56, -24, 14, 52)
    for side in (-1, 1):
        for idx, deg in enumerate(leg_angles):
            a = math.radians(deg)
            bx, by = side * 0.24, 0.16 + math.sin(a) * 0.22
            kx, ky, kz = side * (0.64 + 0.08 * math.cos(a)), 0.16 + math.sin(a) * 0.68, 0.68 - idx * 0.03
            fx, fy, fz = side * (0.86 + 0.08 * math.cos(a)), 0.18 + math.sin(a) * 0.90, 0.04
            pts = [
                (bx, by, 0.44, 0.058, m_leg),
                (kx, ky, kz, 0.052, m_leg),
                (fx, fy, fz, 0.022, m_trim if idx == 0 else m_leg),
            ]
            parts.extend(add_chain(f"SpLeg_{side}_{idx}", pts, seg=7))
    return parts


def build_mini_dragon_parts(prefix, scale, offset, m_body, m_belly, m_wing, m_horn, m_eye, m_hi,
                            m_collar=None, m_bell=None, m_pal=None, puv=None):
    """Build golden-peach baby dragon geometry (used both standalone and perched on Baru's head)."""
    ox, oy, oz = offset
    s = scale

    def pt(x, y, z):
        return (ox + x * s, oy + y * s, oz + z * s)

    parts = [
        ck.add_sphere(f"{prefix}_Torso", 0.34 * s, pt(0, 0.02, 0.42), (1.02, 0.98, 1.04), seg=12, ring=9, mat=m_body),
    ]
    if m_pal is not None and puv is not None:
        parts.append(ck.add_sphere(f"{prefix}_Belly", 0.25 * s, pt(0, -0.20, 0.38), (0.98, 0.56, 1.0),
                                   seg=10, ring=8, swatch="towel_cream", puv=puv, mat=m_pal))
    else:
        parts.append(ck.add_sphere(f"{prefix}_Belly", 0.25 * s, pt(0, -0.20, 0.38), (0.98, 0.56, 1.0),
                                   seg=10, ring=8, mat=m_belly))
    if m_collar is not None:
        parts.append(ck.add_torus(f"{prefix}_Collar", 0.24 * s, 0.055 * s, pt(0, -0.02, 0.70), mat=m_collar))
    if m_bell is not None:
        parts.append(ck.add_sphere(f"{prefix}_Bell", 0.072 * s, pt(0, -0.28, 0.62), mat=m_bell))
    for side in (-1, 1):
        parts.append(ck.add_sphere(f"{prefix}_Foot_{side}", 0.13 * s, pt(side * 0.20, -0.08, 0.10), (1.0, 1.3, 0.72), seg=9, ring=6, mat=m_body))
        parts.append(ck.add_sphere(f"{prefix}_Arm_{side}", 0.10 * s, pt(side * 0.34, -0.14, 0.48), (1.1, 0.78, 0.78), seg=8, ring=6, mat=m_body))
        parts.append(ck.add_sphere(f"{prefix}_Eye_{side}", 0.078 * s, pt(side * 0.17, -0.30, 1.02), (0.92, 0.62, 1.1), mat=m_eye))
        parts.append(ck.add_sphere(f"{prefix}_EyeHi_{side}", 0.026 * s, pt(side * 0.155, -0.348, 1.055), mat=m_hi))
        parts.append(ck.add_cone(f"{prefix}_Horn_{side}", 0.064 * s, 0.014 * s, 0.24 * s, 7, pt(side * 0.16, 0.12, 1.30),
                                 rot=(math.radians(34), math.radians(side * 24), 0), mat=m_horn))
        parts.append(ck.add_cone(f"{prefix}_EarFin_{side}", 0.075 * s, 0.014 * s, 0.20 * s, 5, pt(side * 0.32, 0.08, 0.98),
                                 rot=(math.radians(18), math.radians(side * 82), math.radians(-side * 16)), scale=(0.45, 1.0, 1.0), mat=m_wing))
        parts.append(ck.add_box(f"{prefix}_WSpar_{side}", (0.50 * s, 0.045 * s, 0.055 * s), pt(side * 0.46, 0.22, 0.70),
                                rot=(math.radians(10), math.radians(-side * 26), math.radians(-side * 18)), mat=m_body, bevel=0.01 * s))
        parts.append(ck.add_box(f"{prefix}_WMem_{side}", (0.44 * s, 0.03 * s, 0.32 * s), pt(side * 0.45, 0.25, 0.56),
                                rot=(math.radians(10), math.radians(-side * 18), math.radians(-side * 18)), mat=m_wing, bevel=0.01 * s))
        parts.append(ck.add_cone(f"{prefix}_WTip_{side}", 0.14 * s, 0.018 * s, 0.26 * s, 4, pt(side * 0.72, 0.28, 0.74),
                                 rot=(0, math.radians(side * 58), math.radians(-side * 18)), scale=(1.0, 0.25, 1.0), mat=m_wing))
    parts.append(ck.add_sphere(f"{prefix}_Head", 0.32 * s, pt(0, -0.04, 0.98), (1.06, 1.04, 0.94), seg=14, ring=10, mat=m_body))
    parts.append(ck.add_sphere(f"{prefix}_Snout", 0.19 * s, pt(0, -0.28, 0.91), (1.08, 0.92, 0.74), seg=10, ring=8, mat=m_body))
    parts.append(ck.add_sphere(f"{prefix}_Jaw", 0.15 * s, pt(0, -0.25, 0.82), (0.98, 0.82, 0.54), seg=9, ring=6, mat=m_belly))
    for i, spz in enumerate((1.22, 1.08, 0.88)):
        parts.append(ck.add_cone(f"{prefix}_Spine_{i}", 0.048 * s, 0.01 * s, 0.14 * s, 5, pt(0, 0.28 - i * 0.02, spz),
                                 rot=(math.radians(60), 0, 0), mat=m_wing))
    t_pts = [
        (*pt(0, 0.22, 0.32), 0.16 * s, m_body),
        (*pt(0, 0.44, 0.26), 0.12 * s, m_body),
        (*pt(0, 0.66, 0.30), 0.088 * s, m_body),
        (*pt(0, 0.80, 0.44), 0.056 * s, m_wing),
    ]
    parts.extend(add_chain(f"{prefix}_Tail", t_pts, seg=7))
    return parts


def _build_scene_no_nla(char_specs, width=1600, height=580, samples=34):
    scene, all_meshes, used_actions = ck.build_lineup_scene(char_specs)
    ru.configure_cycles_cpu(scene, width=width, height=height, samples=samples, transparent=False)
    # Remove imported NLA strips so unused actions have 0 users and prune cleanly!
    for obj in bpy.data.objects:
        if obj.type == 'ARMATURE' and obj.animation_data:
            for tr in list(obj.animation_data.nla_tracks):
                obj.animation_data.nla_tracks.remove(tr)
    return scene, all_meshes, used_actions


def _compose_strip(img_path, title, labels, out_path):
    im = Image.open(img_path).convert("RGB")
    iw, ih = im.size
    W, H = iw + 40, ih + 124
    canvas = Image.new("RGB", (W, H), (46, 36, 30))
    draw = ImageDraw.Draw(canvas)
    f_title = ru.load_pil_font(22, bold=True)
    f_lbl = ru.load_pil_font(17, bold=True)
    draw.rounded_rectangle([18, 12, W - 18, 60], radius=10, fill=(70, 54, 44), outline=(214, 178, 112), width=2)
    draw.text((34, 22), title, fill=(252, 238, 208), font=f_title)
    canvas.paste(im, (20, 70))
    draw.rectangle([20, 70 + ih, 20 + iw, 70 + ih + 38], fill=(68, 53, 43))
    n = len(labels)
    if n > 0:
        span = iw / n
        for j, lbl in enumerate(labels):
            cx = 20 + (j + 0.5) * span
            tw = draw.textlength(lbl, font=f_lbl)
            draw.text((cx - tw / 2, 70 + ih + 9), lbl, fill=(250, 234, 198), font=f_lbl)
    Path(out_path).parent.mkdir(parents=True, exist_ok=True)
    canvas.save(out_path)
    print(f"Saved closeup -> {out_path}")


def render_art_char_pack(char_specs, out_blend, out_preview, closeup_groups, title_text, subtitle_text):
    """Save compact packed .blend (NLA stripped), render full Front+Back sheet, and render zoomed closeup strips."""
    renders = []
    for tag, az, el, row_lbl in (
        ("front34", 14.0, 14.0, "Front 3/4 Lineup (2.5D)"),
        ("back34", 166.0, 14.0, "Back 3/4 Lineup (Hair, Wings, Capes, Quivers & Tails)"),
    ):
        scene, all_meshes, used_actions = _build_scene_no_nla(char_specs, width=1600, height=580, samples=34)
        ru.setup_25d_camera(scene, all_meshes, azimuth_deg=az, elevation_deg=el, padding=1.12, ortho=True)
        if tag == "front34":
            ck.prune_unused_actions(used_actions)
            ru.save_packed_blend(out_blend)
        fp = TMP_DIR / f"{Path(out_preview).stem}_{tag}.png"
        scene.render.filepath = str(fp)
        bpy.ops.render.render(write_still=True)
        renders.append((fp, row_lbl))

    W, H = 1640, 1300
    canvas = Image.new("RGB", (W, H), (46, 36, 30))
    draw = ImageDraw.Draw(canvas)
    f_title = ru.load_pil_font(25, bold=True)
    f_sub = ru.load_pil_font(16, bold=False)
    f_lbl = ru.load_pil_font(15, bold=True)
    draw.rounded_rectangle([20, 12, W - 20, 84], radius=12, fill=(70, 54, 44), outline=(218, 182, 118), width=2)
    draw.text((38, 21), title_text, fill=(252, 238, 208), font=f_title)
    draw.text((38, 54), subtitle_text, fill=(224, 206, 178), font=f_sub)

    for i, (fp, row_lbl) in enumerate(renders):
        im = Image.open(fp).convert("RGB")
        y0 = 96 + i * 600
        canvas.paste(im, (20, y0))
        draw.rectangle([20, y0 + 558, W - 20, y0 + 590], fill=(68, 53, 43))
        if i == 0:
            n = len(char_specs)
            span = (W - 100) / max(n, 1)
            for j, (_, lbl, _, _, _) in enumerate(char_specs):
                cx = 50 + (j + 0.5) * span
                tw = draw.textlength(lbl, font=f_lbl)
                draw.text((cx - tw / 2, y0 + 566), lbl, fill=(250, 234, 198), font=f_lbl)
        else:
            tw = draw.textlength(row_lbl, font=f_lbl)
            draw.text((W / 2 - tw / 2, y0 + 566), row_lbl, fill=(250, 234, 198), font=f_lbl)
    Path(out_preview).parent.mkdir(parents=True, exist_ok=True)
    canvas.save(out_preview)
    print(f"Saved lineup showcase -> {out_preview}")

    for out_png, sub_specs, sub_title in closeup_groups:
        scene, all_meshes, _ = _build_scene_no_nla(sub_specs, width=1440, height=580, samples=34)
        ru.setup_25d_camera(scene, all_meshes, azimuth_deg=12.0, elevation_deg=12.0, padding=1.10, ortho=True)
        raw_fp = TMP_DIR / f"{Path(out_png).stem}_raw.png"
        scene.render.filepath = str(raw_fp)
        bpy.ops.render.render(write_still=True)
        _compose_strip(raw_fp, sub_title, [s[1] for s in sub_specs], out_png)


def finalize_and_export_character_lite(
    arm, out_glb, arm_scale,
    keep_actions=("Idle_Rig", "Walking_A_Rig", "1H_Melee_Attack_Chop_Rig"),
):
    """Lightweight export: strip NLA tracks & keep only core Idle/Walk/Attack actions (~10x smaller & faster)."""
    arm.scale = arm_scale
    arm.data.pose_position = 'POSE'
    if arm.animation_data is None:
        arm.animation_data_create()
    for tr in list(arm.animation_data.nla_tracks):
        arm.animation_data.nla_tracks.remove(tr)
    keep_set = set(keep_actions)
    idle_act = bpy.data.actions.get("Idle_Rig")
    arm.animation_data.action = idle_act
    for act in list(bpy.data.actions):
        if act.name not in keep_set:
            act.use_fake_user = False
            bpy.data.actions.remove(act)
        else:
            act.use_fake_user = True
    bpy.context.scene.frame_set(1)
    bpy.context.view_layer.update()
    bpy.ops.file.pack_all()
    out_p = Path(out_glb)
    out_p.parent.mkdir(parents=True, exist_ok=True)
    bpy.ops.export_scene.gltf(
        filepath=str(out_p),
        export_format='GLB',
        export_yup=True,
        export_apply=False,
        export_skins=True,
        export_animations=True,
        export_animation_mode='ACTIONS',
        export_nla_strips=False,
        export_materials='EXPORT',
    )
    print(f"Exported LITE ({len(bpy.data.actions)} anims, {arm_scale}) -> {out_p}")


def render_catalog_grid(char_entries, out_png, title, subtitle, cols=5, rows=2, tmp_prefix="cat"):
    """Render tight individual Front 3/4 portrait tiles (excluding StudioFloor!) and compose a numbered grid."""
    tdir = BASE_DIR / "previews" / "_tmp_thumbs"
    tdir.mkdir(parents=True, exist_ok=True)
    tile_paths = []
    for glb_path, lbl in char_entries:
        bpy.ops.wm.read_factory_settings(use_empty=True)
        scene = bpy.context.scene
        ru.configure_cycles_cpu(scene, width=360, height=380, samples=22, transparent=False)
        ru.setup_cozy_world_and_lights(
            scene, bg_color=(0.95, 0.92, 0.86, 1.0), world_strength=0.74,
            key_energy=3.1, fill_energy=1.25, rim_energy=1.25,
        )
        ru.add_studio_floor(scene, z=0.0, size=14.0, color=(0.87, 0.83, 0.76, 1.0))
        bpy.ops.import_scene.gltf(filepath=str(glb_path))
        arms = [o for o in bpy.data.objects if o.type == 'ARMATURE']
        if arms:
            arm = arms[0]
            if arm.animation_data is None:
                arm.animation_data_create()
            act = next((a for a in bpy.data.actions if a.name.startswith("Idle_Rig")), None)
            if act is None and bpy.data.actions:
                act = list(bpy.data.actions)[0]
            if act is not None:
                arm.animation_data.action = act
        scene.frame_set(8)
        bpy.context.view_layer.update()
        meshes = [o for o in bpy.data.objects if o.type == 'MESH' and not o.hide_render and o.name != 'StudioFloor']
        ru.setup_25d_camera(scene, meshes, azimuth_deg=15.0, elevation_deg=12.0, padding=1.18, ortho=True)
        tp = tdir / f"{tmp_prefix}_{Path(glb_path).stem}.png"
        scene.render.filepath = str(tp)
        bpy.ops.render.render(write_still=True)
        tile_paths.append((tp, lbl))

    tw, th, cap_h, pad, top_h = 280, 296, 38, 12, 86
    W = pad + cols * (tw + pad)
    H = top_h + pad + rows * (th + cap_h + pad)
    canvas = Image.new("RGB", (W, H), (44, 34, 28))
    dr = ImageDraw.Draw(canvas)
    ft = ru.load_pil_font(25, bold=True)
    fs = ru.load_pil_font(16, bold=False)
    fc = ru.load_pil_font(15, bold=True)
    dr.rounded_rectangle([pad, 12, W - pad, 78], radius=12, fill=(70, 54, 44), outline=(218, 182, 118), width=2)
    dr.text((pad + 18, 20), title, fill=(252, 238, 208), font=ft)
    dr.text((pad + 18, 52), subtitle, fill=(224, 206, 178), font=fs)
    for i, (fp, lbl) in enumerate(tile_paths[: cols * rows]):
        r, c = divmod(i, cols)
        x = pad + c * (tw + pad)
        y = top_h + pad + r * (th + cap_h + pad)
        dr.rounded_rectangle([x - 1, y - 1, x + tw + 1, y + th + cap_h + 1], radius=8, fill=(68, 53, 43), outline=(196, 156, 86), width=2)
        im = Image.open(fp).convert("RGB").resize((tw, th), Image.Resampling.LANCZOS)
        canvas.paste(im, (x, y))
        dr.rectangle([x, y + th, x + tw, y + th + cap_h], fill=(66, 51, 41))
        lw = dr.textlength(lbl, font=fc)
        dr.text((x + (tw - lw) / 2, y + th + 9), lbl, fill=(252, 238, 208), font=fc)
    Path(out_png).parent.mkdir(parents=True, exist_ok=True)
    canvas.save(out_png)
    print(f"Saved catalog thumbnail grid -> {out_png} ({canvas.size})")

