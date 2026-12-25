import os
from pathlib import Path
import bpy
from mathutils import Vector

bpy.ops.wm.read_factory_settings(use_empty=True)

BASE_DIR = Path(__file__).resolve().parent.parent
KAYKIT_DIR = Path(os.environ.get("KAYKIT_DIR", str(BASE_DIR / "references" / "kaykit_adventures")))
GLB_PATH = str(KAYKIT_DIR / "addons/kaykit_character_pack_adventures/Characters/gltf/Barbarian.glb")
print(f"Importing: {GLB_PATH}")
bpy.ops.import_scene.gltf(filepath=GLB_PATH)

print("\n=== OBJECTS ===")
depsgraph = bpy.context.evaluated_depsgraph_get()
for obj in bpy.data.objects:
    parent_name = obj.parent.name if obj.parent else "None"
    info = f"Object: {obj.name} | Type: {obj.type} | Parent: {parent_name} | Loc: {tuple(round(x, 3) for x in obj.location)} | Scale: {tuple(round(x, 3) for x in obj.scale)}"
    if obj.type == 'MESH':
        eval_obj = obj.evaluated_get(depsgraph)
        mesh = eval_obj.to_mesh()
        mesh.calc_loop_triangles()
        tris = len(mesh.loop_triangles)
        eval_obj.to_mesh_clear()
        world_corners = [obj.matrix_world @ Vector(c) for c in obj.bound_box]
        mn = Vector((min(v.x for v in world_corners), min(v.y for v in world_corners), min(v.z for v in world_corners)))
        mx = Vector((max(v.x for v in world_corners), max(v.y for v in world_corners), max(v.z for v in world_corners)))
        vgroups = [vg.name for vg in obj.vertex_groups]
        mats = [m.name if m else "None" for m in obj.data.materials]
        info += f" | Tris: {tris} | Verts: {len(obj.data.vertices)} | BBoxMin: {tuple(round(x,3) for x in mn)} | BBoxMax: {tuple(round(x,3) for x in mx)}"
        info += f" | Mats: {mats}"
        print(info)
        print(f"  VertexGroups ({len(vgroups)}): {vgroups[:30]}{'...' if len(vgroups)>30 else ''}")
        uvs = [uv.name for uv in obj.data.uv_layers]
        print(f"  UVLayers: {uvs}")
        # Check modifiers
        mods = [(m.name, m.type, getattr(m, 'object', None).name if getattr(m, 'object', None) else None) for m in obj.modifiers]
        print(f"  Modifiers: {mods}")
    else:
        print(info)

print("\n=== ARMATURES & BONES ===")
for arm in bpy.data.armatures:
    arm_obj = next((o for o in bpy.data.objects if o.type == 'ARMATURE' and o.data == arm), None)
    mw = arm_obj.matrix_world if arm_obj else None
    print(f"Armature: {arm.name} (obj: {arm_obj.name if arm_obj else None}) | Bone count: {len(arm.bones)}")
    for bone in arm.bones:
        pname = bone.parent.name if bone.parent else "None"
        h = mw @ bone.head_local if mw else bone.head_local
        t = mw @ bone.tail_local if mw else bone.tail_local
        print(f"  Bone: {bone.name:20s} | Parent: {pname:18s} | HeadW: ({h.x:6.3f}, {h.y:6.3f}, {h.z:6.3f}) | TailW: ({t.x:6.3f}, {t.y:6.3f}, {t.z:6.3f})")

print("\n=== ACTIONS ===")
print(f"Total actions: {len(bpy.data.actions)}")
for act in bpy.data.actions:
    fr = act.frame_range
    print(f"  Action: {act.name:35s} | Frames: {fr[0]:.1f} .. {fr[1]:.1f}")

print("\n=== MATERIALS & IMAGES ===")
for mat in bpy.data.materials:
    print(f"Material: {mat.name} | use_nodes: {mat.use_nodes}")
    if mat.use_nodes and mat.node_tree:
        for node in mat.node_tree.nodes:
            extra = ""
            if node.type == 'TEX_IMAGE' and node.image:
                extra = f" | img: {node.image.name} | size: {list(node.image.size)} | filepath: {node.image.filepath}"
            print(f"  Node: {node.name} ({node.type}){extra}")
        for link in mat.node_tree.links:
            print(f"  Link: {link.from_node.name}.{link.from_socket.name} -> {link.to_node.name}.{link.to_socket.name}")
print("\n=== IMAGES ===")
for img in bpy.data.images:
    print(f"Image: {img.name} | size: {list(img.size)} | packed: {img.packed_file is not None} | filepath: {img.filepath}")
