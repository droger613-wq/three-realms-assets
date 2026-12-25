"""Build slimmer female character (Lika / 莉卡) reshaped onto KayKit Rogue.glb CC0 skeleton.
Applies smooth REST-pose waist/shoulder/limb/head slimming + petite Armature scale (0.94, 0.94, 0.96)
without applying scale to the animated Armature, preserving all 76 KayKit animations intact!

Outputs:
- blend/female_lika_slim.blend (packed, compressed editable Blender source)
- models/characters/female_lika_slim.glb (self-contained GLB with 76 animations)
"""
import math
import os
from pathlib import Path
import sys

import bpy

BASE_DIR = Path(__file__).resolve().parent.parent
KAYKIT_DIR = Path(os.environ.get("KAYKIT_DIR", str(BASE_DIR / "references" / "kaykit_adventures")))
sys.path.insert(0, str(BASE_DIR / "scripts"))
import render_utils as ru

ROGUE_GLB = KAYKIT_DIR / "addons/kaykit_character_pack_adventures/Characters/gltf/Rogue.glb"
OUT_BLEND = BASE_DIR / "blend" / "female_lika_slim.blend"
OUT_GLB = BASE_DIR / "models" / "characters" / "female_lika_slim.glb"


def smooth_step(edge0, edge1, x):
    t = max(0.0, min(1.0, (x - edge0) / max(edge1 - edge0, 1e-6)))
    return t * t * (3.0 - 2.0 * t)


def reshape_slim_female_meshes():
    """Slim shoulders, taper waist, slenderize arms/legs/cape & keep neck joint tight in REST space."""
    body = bpy.data.objects.get("Rogue_Body")
    if body:
        for v in body.data.vertices:
            waist_dip = math.exp(-((v.co.z - 0.78) / 0.24) ** 2)
            v.co.x *= (0.82 - 0.11 * waist_dip)
            v.co.y *= (0.84 - 0.08 * waist_dip)
        body.data.update()

    for side_name, sign in (("Rogue_ArmLeft", 1.0), ("Rogue_ArmRight", -1.0)):
        arm_m = bpy.data.objects.get(side_name)
        if arm_m:
            for v in arm_m.data.vertices:
                # Slenderize cross-section around KayKit shoulder-arm line (Y=0, Z=1.107)
                v.co.y *= 0.78
                v.co.z = 1.107 + (v.co.z - 1.107) * 0.78
                # Tuck arm inward toward slimmed torso (gentler near shoulder seam so zero gap!)
                blend = smooth_step(0.10, 0.32, abs(v.co.x))
                v.co.x -= sign * (0.022 + 0.026 * blend)
            arm_m.data.update()

    for side_name, leg_cx, sign in (("Rogue_LegLeft", 0.171, 1.0), ("Rogue_LegRight", -0.171, -1.0)):
        leg_m = bpy.data.objects.get(side_name)
        if leg_m:
            for v in leg_m.data.vertices:
                v.co.x = leg_cx + (v.co.x - leg_cx) * 0.80 - sign * 0.022
                v.co.y *= 0.82
            leg_m.data.update()

    cape = bpy.data.objects.get("Rogue_Cape")
    if cape:
        for v in cape.data.vertices:
            v.co.x *= 0.80
            v.co.y -= 0.030
        cape.data.update()

    head = bpy.data.objects.get("Rogue_Head")
    if head:
        # Scale delicately around KayKit neck bone pivot (0, 0, 1.241)
        pivot_z = 1.241
        s = 0.92
        for v in head.data.vertices:
            v.co.x *= s
            v.co.y *= s
            v.co.z = pivot_z + (v.co.z - pivot_z) * s
        head.data.update()


def build_female_slim(blend_only=False):
    bpy.ops.wm.read_factory_settings(use_empty=True)
    bpy.ops.import_scene.gltf(filepath=str(ROGUE_GLB))

    arm = bpy.data.objects["Rig"]
    saved_action = arm.animation_data.action if arm.animation_data else None
    arm.data.pose_position = 'REST'
    bpy.context.view_layer.update()

    # Remove unequipped weapons & junk Icosphere
    remove_names = {"1H_Crossbow", "2H_Crossbow", "Knife", "Knife_Offhand", "Throwable", "Icosphere"}
    for nm in list(remove_names):
        o = bpy.data.objects.get(nm)
        if o is not None:
            bpy.data.objects.remove(o, do_unlink=True)

    # Reshape meshes cleanly in REST pose
    reshape_slim_female_meshes()

    # Soften material sheen for cozy low-poly look
    for mat in bpy.data.materials:
        if mat.use_nodes and mat.node_tree:
            bsdf = mat.node_tree.nodes.get("Principled BSDF")
            if bsdf:
                bsdf.inputs["Roughness"].default_value = 0.78
                if "Specular IOR Level" in bsdf.inputs:
                    bsdf.inputs["Specular IOR Level"].default_value = 0.22

    # Keep animated Armature un-applied so all 76 KayKit F-curves stay intact!
    arm.scale = (0.94, 0.94, 0.96)
    arm.data.pose_position = 'POSE'
    if arm.animation_data is None:
        arm.animation_data_create()
    idle_act = bpy.data.actions.get("Idle_Rig") or saved_action
    if idle_act:
        arm.animation_data.action = idle_act
    bpy.context.scene.frame_set(1)
    bpy.context.view_layer.update()

    # Save clean editable .blend with textures packed
    ru.save_packed_blend(OUT_BLEND)

    if not blend_only:
        OUT_GLB.parent.mkdir(parents=True, exist_ok=True)
        bpy.ops.export_scene.gltf(
            filepath=str(OUT_GLB),
            export_format='GLB',
            export_yup=True,
            export_apply=False,
            export_skins=True,
            export_animations=True,
            export_animation_mode='ACTIONS',
            export_nla_strips=False,
            export_materials='EXPORT',
        )
        print(f"Exported Slim Female Lika -> {OUT_GLB}")


if __name__ == "__main__":
    build_female_slim(blend_only="--blend-only" in sys.argv)
