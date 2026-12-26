"""Automated verification: re-import every exported .glb under models/ and print summary table.
Supports both texture-atlas GLBs (requires packed textures) and pure-PBR procedural GLBs (requires materials)."""
import os
from pathlib import Path
import sys
import bpy
from mathutils import Vector

BASE_DIR = Path(__file__).resolve().parent.parent
MODELS_DIR = BASE_DIR / "models"

glb_files = sorted(MODELS_DIR.rglob("*.glb"))

print(f"\n=== VERIFYING {len(glb_files)} EXPORTED GLB FILES ===")
all_ok = True
for path in glb_files:
    rel = path.relative_to(MODELS_DIR).as_posix()
    size_kb = path.stat().st_size / 1024.0
    bpy.ops.wm.read_factory_settings(use_empty=True)
    bpy.ops.import_scene.gltf(filepath=str(path))
    deps = bpy.context.evaluated_depsgraph_get()
    meshes = [o for o in bpy.data.objects if o.type == 'MESH']
    arms = [o for o in bpy.data.objects if o.type == 'ARMATURE']
    mats = len(bpy.data.materials)
    tris = 0
    pts = []
    for o in meshes:
        ev = o.evaluated_get(deps)
        me = ev.to_mesh()
        me.calc_loop_triangles()
        tris += len(me.loop_triangles)
        ev.to_mesh_clear()
        for c in o.bound_box:
            pts.append(o.matrix_world @ Vector(c))
    if pts:
        mn = Vector((min(p.x for p in pts), min(p.y for p in pts), min(p.z for p in pts)))
        mx = Vector((max(p.x for p in pts), max(p.y for p in pts), max(p.z for p in pts)))
        sz = mx - mn
        dim_str = f"{sz.x:.2f} x {sz.y:.2f} x {sz.z:.2f}m"
    else:
        dim_str = "EMPTY"
    imgs = len(bpy.data.images)
    packed = sum(1 for im in bpy.data.images if im.packed_file is not None)
    acts = len(bpy.data.actions)
    is_pure_pbr = "rune_orbs/" in rel
    mat_ok = mats > 0 if is_pure_pbr else (imgs > 0 and packed == imgs)
    ok = len(meshes) > 0 and tris > 0 and mat_ok
    if rel.startswith("characters/") or rel.startswith("characters_art/"):
        if any(k in rel for k in ("hero_baby_dragon", "char_20_king_slime", "char_22_baby_dragon")):
            ok = ok and len(arms) >= 1 and acts >= 1
        else:
            ok = ok and len(arms) >= 1 and acts >= 10
    elif rel.startswith("catalog_"):
        ok = ok and len(arms) >= 1 and acts >= 3
    elif rel.startswith("monsters/"):
        ok = ok and acts >= 1
    status = "OK" if ok else "FAIL"
    if not ok:
        all_ok = False
    print(f"[{status}] {rel:44s} | {size_kb:7.1f} KB | Meshes:{len(meshes):2d} | Tris:{tris:5d} | Size:{dim_str:19s} | Arms:{len(arms)} | Acts:{acts:2d} | Mats:{mats:2d} | Imgs:{imgs} (packed:{packed})")

print(f"\nALL_OK={all_ok}")
sys.exit(0 if all_ok else 1)
