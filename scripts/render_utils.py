"""Shared Cycles CPU render helper, 2.5D ortho camera framer, Blender 4.0-safe material/UV utilities,
cross-platform PIL font loader, and packed .blend saver."""
import math
import os
from pathlib import Path
import bpy
from mathutils import Vector

BASE_DIR = Path(__file__).resolve().parent.parent
KAYKIT_DIR = Path(os.environ.get("KAYKIT_DIR", str(BASE_DIR / "references" / "kaykit_adventures")))


def configure_cycles_cpu(scene, width=960, height=720, samples=48, transparent=False):
    scene.render.engine = 'CYCLES'
    scene.cycles.device = 'CPU'
    scene.cycles.samples = samples
    scene.cycles.use_adaptive_sampling = True
    scene.cycles.adaptive_threshold = 0.02
    scene.cycles.max_bounces = 6
    scene.cycles.diffuse_bounces = 3
    scene.cycles.glossy_bounces = 3
    scene.cycles.transmission_bounces = 4
    scene.cycles.transparent_max_bounces = 6
    scene.cycles.use_denoising = False
    scene.render.resolution_x = width
    scene.render.resolution_y = height
    scene.render.resolution_percentage = 100
    scene.render.image_settings.file_format = 'PNG'
    scene.render.image_settings.color_mode = 'RGBA' if transparent else 'RGB'
    scene.render.film_transparent = transparent
    try:
        scene.view_settings.view_transform = 'AgX'
        try:
            scene.view_settings.look = 'AgX - Medium High Contrast'
        except Exception:
            pass
    except Exception:
        scene.view_settings.view_transform = 'Filmic'
    scene.view_settings.exposure = 0.05


def setup_cozy_world_and_lights(scene, bg_color=(0.94, 0.91, 0.85, 1.0), world_strength=0.65,
                                key_energy=3.0, fill_energy=1.0, rim_energy=1.2,
                                clear_existing_lights=True):
    if clear_existing_lights:
        for obj in list(bpy.data.objects):
            if obj.type == 'LIGHT':
                bpy.data.objects.remove(obj, do_unlink=True)

    world = scene.world
    if world is None:
        world = bpy.data.worlds.new("CozyWorld")
        scene.world = world
    world.use_nodes = True
    nt = world.node_tree
    nt.nodes.clear()
    out = nt.nodes.new('ShaderNodeOutputWorld')
    bg = nt.nodes.new('ShaderNodeBackground')
    bg.inputs['Color'].default_value = bg_color
    bg.inputs['Strength'].default_value = world_strength
    nt.links.new(bg.outputs['Background'], out.inputs['Surface'])

    # Warm golden key sun light from front-left-above
    key_data = bpy.data.lights.new("KeySun", type='SUN')
    key_data.energy = key_energy
    key_data.color = (1.0, 0.94, 0.84)
    key_data.angle = math.radians(12.0)
    key_obj = bpy.data.objects.new("KeySun", key_data)
    scene.collection.objects.link(key_obj)
    key_obj.rotation_euler = (math.radians(48), math.radians(10), math.radians(-38))

    # Cool sky fill sun light from opposite front-right
    fill_data = bpy.data.lights.new("FillSun", type='SUN')
    fill_data.energy = fill_energy
    fill_data.color = (0.76, 0.87, 1.0)
    fill_data.angle = math.radians(35.0)
    fill_obj = bpy.data.objects.new("FillSun", fill_data)
    scene.collection.objects.link(fill_obj)
    fill_obj.rotation_euler = (math.radians(60), math.radians(0), math.radians(110))

    # Warm subtle rim light from back to pop low-poly silhouettes
    rim_data = bpy.data.lights.new("RimSun", type='SUN')
    rim_data.energy = rim_energy
    rim_data.color = (1.0, 0.90, 0.72)
    rim_data.angle = math.radians(22.0)
    rim_obj = bpy.data.objects.new("RimSun", rim_data)
    scene.collection.objects.link(rim_obj)
    rim_obj.rotation_euler = (math.radians(55), math.radians(0), math.radians(160))

    return key_obj, fill_obj, rim_obj


def compute_world_bbox(objs):
    bpy.context.view_layer.update()
    depsgraph = bpy.context.evaluated_depsgraph_get()
    pts = []
    for obj in objs:
        if obj.type != 'MESH' or obj.hide_render:
            continue
        eval_obj = obj.evaluated_get(depsgraph)
        for c in eval_obj.bound_box:
            pts.append(eval_obj.matrix_world @ Vector(c))
    if not pts:
        return Vector((-1, -1, 0)), Vector((1, 1, 2))
    mn = Vector((min(p.x for p in pts), min(p.y for p in pts), min(p.z for p in pts)))
    mx = Vector((max(p.x for p in pts), max(p.y for p in pts), max(p.z for p in pts)))
    return mn, mx


def setup_25d_camera(scene, targets, azimuth_deg=35.0, elevation_deg=30.0,
                     padding=1.22, ortho=True, focal_length=50.0, target_override=None,
                     ortho_scale_override=None):
    mn, mx = compute_world_bbox(targets)
    center = target_override if target_override is not None else (mn + mx) * 0.5
    size = mx - mn

    az = math.radians(azimuth_deg)
    el = math.radians(elevation_deg)
    dist = max(size.length * 3.0, 8.0)
    offset = Vector((
        math.sin(az) * math.cos(el) * dist,
        -math.cos(az) * math.cos(el) * dist,
        math.sin(el) * dist,
    ))
    cam_pos = center + offset

    cam_obj = scene.camera
    if cam_obj is None:
        cam_data = bpy.data.cameras.new("Cam25D")
        cam_obj = bpy.data.objects.new("Cam25D", cam_data)
        scene.collection.objects.link(cam_obj)
        scene.camera = cam_obj
    else:
        cam_data = cam_obj.data

    cam_obj.location = cam_pos
    direction = center - cam_pos
    cam_obj.rotation_euler = direction.to_track_quat('-Z', 'Y').to_euler()

    bpy.context.view_layer.update()

    if ortho:
        cam_data.type = 'ORTHO'
        if ortho_scale_override is not None:
            cam_data.ortho_scale = ortho_scale_override
        else:
            cam_inv = cam_obj.matrix_world.inverted()
            xs, ys = [], []
            for x in (mn.x, mx.x):
                for y in (mn.y, mx.y):
                    for z in (mn.z, mx.z):
                        p_cam = cam_inv @ Vector((x, y, z))
                        xs.append(p_cam.x)
                        ys.append(p_cam.y)
            span_x = max(xs) - min(xs)
            span_y = max(ys) - min(ys)
            aspect = scene.render.resolution_x / max(scene.render.resolution_y, 1)
            if aspect >= 1.0:
                cam_data.ortho_scale = max(span_x, span_y * aspect) * padding
            else:
                cam_data.ortho_scale = max(span_y, span_x / aspect) * padding
    else:
        cam_data.type = 'PERSP'
        cam_data.lens = focal_length

    cam_data.clip_start = 0.05
    cam_data.clip_end = 200.0
    return cam_obj


def add_studio_floor(scene, z=0.0, size=20.0, color=(0.88, 0.85, 0.79, 1.0)):
    bpy.ops.mesh.primitive_plane_add(size=size, location=(0, 0, z))
    floor = bpy.context.active_object
    floor.name = "StudioFloor"
    mat = bpy.data.materials.new("StudioFloorMat")
    mat.use_nodes = True
    bsdf = mat.node_tree.nodes.get("Principled BSDF")
    bsdf.inputs["Base Color"].default_value = color
    bsdf.inputs["Roughness"].default_value = 0.92
    if "Specular IOR Level" in bsdf.inputs:
        bsdf.inputs["Specular IOR Level"].default_value = 0.15
    floor.data.materials.append(mat)
    return floor


def make_palette_material(name, image_path, roughness=0.72, metallic=0.0,
                          emission_strength=0.0, alpha=1.0, specular=0.25):
    mat = bpy.data.materials.new(name)
    mat.use_nodes = True
    nt = mat.node_tree
    bsdf = nt.nodes.get("Principled BSDF")
    img = bpy.data.images.load(str(image_path), check_existing=True)
    tex = nt.nodes.new('ShaderNodeTexImage')
    tex.image = img
    tex.interpolation = 'Closest'
    nt.links.new(tex.outputs['Color'], bsdf.inputs['Base Color'])
    bsdf.inputs['Roughness'].default_value = roughness
    bsdf.inputs['Metallic'].default_value = metallic
    if 'Specular IOR Level' in bsdf.inputs:
        bsdf.inputs['Specular IOR Level'].default_value = specular
    bsdf.inputs['Alpha'].default_value = alpha
    if emission_strength > 0.0:
        nt.links.new(tex.outputs['Color'], bsdf.inputs['Emission Color'])
        bsdf.inputs['Emission Strength'].default_value = emission_strength
    if alpha < 1.0 and hasattr(mat, 'blend_method'):
        mat.blend_method = 'BLEND'
    return mat


def make_solid_material(name, color, roughness=0.72, metallic=0.0,
                        emission_color=None, emission_strength=0.0,
                        alpha=1.0, specular=0.25, coat_weight=0.0, coat_roughness=0.05):
    mat = bpy.data.materials.new(name)
    mat.use_nodes = True
    bsdf = mat.node_tree.nodes.get("Principled BSDF")
    bsdf.inputs["Base Color"].default_value = (*color[:3], 1.0)
    bsdf.inputs["Roughness"].default_value = roughness
    bsdf.inputs["Metallic"].default_value = metallic
    if "Specular IOR Level" in bsdf.inputs:
        bsdf.inputs["Specular IOR Level"].default_value = specular
    if "Coat Weight" in bsdf.inputs and coat_weight > 0.0:
        bsdf.inputs["Coat Weight"].default_value = coat_weight
        if "Coat Roughness" in bsdf.inputs:
            bsdf.inputs["Coat Roughness"].default_value = coat_roughness
    bsdf.inputs["Alpha"].default_value = alpha
    if emission_strength > 0.0:
        ec = emission_color if emission_color is not None else color
        bsdf.inputs["Emission Color"].default_value = (*ec[:3], 1.0)
        bsdf.inputs["Emission Strength"].default_value = emission_strength
    return mat


def assign_uv_swatch(mesh_obj, swatch_name, palette_uv_map):
    u, v = palette_uv_map[swatch_name]
    mesh = mesh_obj.data
    if not mesh.uv_layers:
        mesh.uv_layers.new(name="UVMap")
    uv_layer = mesh.uv_layers.active.data
    for loop in uv_layer:
        loop.uv = (u, v)


def assign_face_swatch(mesh_obj, face_indices, swatch_name, palette_uv_map):
    u, v = palette_uv_map[swatch_name]
    mesh = mesh_obj.data
    if not mesh.uv_layers:
        mesh.uv_layers.new(name="UVMap")
    uv_layer = mesh.uv_layers.active.data
    for fi in face_indices:
        poly = mesh.polygons[fi]
        for li in poly.loop_indices:
            uv_layer[li].uv = (u, v)


def set_flat_shading(mesh_obj, flat=True):
    mesh = mesh_obj.data
    vals = [not flat] * len(mesh.polygons)
    mesh.polygons.foreach_set("use_smooth", vals)
    mesh.update()


def save_packed_blend(filepath):
    """Pack all external images and save a compressed, portable .blend file."""
    fp = Path(filepath)
    fp.parent.mkdir(parents=True, exist_ok=True)
    bpy.ops.file.pack_all()
    bpy.ops.wm.save_as_mainfile(filepath=str(fp), compress=True)
    print(f"Saved packed .blend -> {fp}")


def load_pil_font(size, bold=True):
    """Cross-platform Pillow font lookup (Linux / macOS / Windows)."""
    from PIL import ImageFont
    if bold:
        candidates = [
            "/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf",
            "/usr/share/fonts/opentype/noto/NotoSansCJK-Bold.ttc",
            "/System/Library/Fonts/Supplemental/Arial Bold.ttf",
            "/System/Library/Fonts/Helvetica.ttc",
            "C:/Windows/Fonts/arialbd.ttf",
            "C:/Windows/Fonts/segoeuib.ttf",
        ]
    else:
        candidates = [
            "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",
            "/usr/share/fonts/opentype/noto/NotoSansCJK-Regular.ttc",
            "/System/Library/Fonts/Supplemental/Arial.ttf",
            "/System/Library/Fonts/Helvetica.ttc",
            "C:/Windows/Fonts/arial.ttf",
            "C:/Windows/Fonts/segoeui.ttf",
        ]
    for p in candidates:
        if os.path.exists(p):
            try:
                return ImageFont.truetype(p, size)
            except Exception:
                pass
    return ImageFont.load_default()
