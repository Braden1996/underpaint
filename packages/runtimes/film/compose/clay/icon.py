"""One app icon. icon.py <kind> <out.png> [<size>] [<samples>]"""
import math, re, sys
import bpy
from mathutils import Vector
kind, out = sys.argv[1:3]
size = int(sys.argv[3]) if len(sys.argv) > 3 else 512
samples = int(sys.argv[4]) if len(sys.argv) > 4 else 96
bpy.ops.wm.read_factory_settings(use_empty=True)
S = bpy.context.scene
S.render.engine = "CYCLES"; S.cycles.samples = samples; S.cycles.use_denoising = True; S.cycles.device = "CPU"
S.cycles.max_bounces = 10; S.cycles.transmission_bounces = 10; S.cycles.caustics_reflective = False; S.cycles.caustics_refractive = False
S.render.threads_mode = "FIXED"; S.render.threads = 2
S.render.film_transparent = True; S.render.resolution_x = S.render.resolution_y = size
S.view_settings.view_transform = "AgX"; S.view_settings.look = "AgX - Medium High Contrast"
S.render.image_settings.file_format = "PNG"; S.render.image_settings.color_mode = "RGBA"
W = bpy.data.worlds.new("w"); S.world = W; W.use_nodes = True
W.node_tree.nodes["Background"].inputs[0].default_value = (0.05, 0.055, 0.07, 1); W.node_tree.nodes["Background"].inputs[1].default_value = 0.6
BLUE, RED, INK = (0.02, 0.13, 1.0), (1.0, 0.035, 0.018), (0.93, 0.91, 0.87)

import cv2
import numpy as np
from skimage import measure

m = cv2.imread("/root/icons/mark4k.png", 0) > 127
far = cv2.distanceTransform((~m).astype(np.uint8), cv2.DIST_L2, 5) - cv2.distanceTransform(m.astype(np.uint8), cv2.DIST_L2, 5)
MARK = cv2.GaussianBlur(far.astype(np.float32), (0, 0), 3) / 8  # in units of the drawing, below 0 inside

def mark(half, dy=0.0):
    def at(x, y):
        px, py = (x / half * 210 + 256) * 8, (247 - (y - dy) / half * 210) * 8
        d = cv2.remap(MARK, px.astype(np.float32), py.astype(np.float32), cv2.INTER_LINEAR, borderMode=cv2.BORDER_REPLICATE)
        return d / 210 * half
    return at

def lockup(half):
    """The whole logo: the sign and the name."""
    p = cv2.imread("/root/icons/logo8k.png", 0) > 127
    p = np.pad(p, 300)
    d = cv2.distanceTransform((~p).astype(np.uint8), cv2.DIST_L2, 5) - cv2.distanceTransform(p.astype(np.uint8), cv2.DIST_L2, 5)
    d = cv2.GaussianBlur(d.astype(np.float32), (0, 0), 2.5)
    h, w = d.shape
    k = 2 * half / 7340
    return lambda x, y: cv2.remap(d, (x / k + w / 2).astype(np.float32), (h / 2 + 15 - y / k).astype(np.float32), cv2.INTER_LINEAR, borderMode=cv2.BORDER_REPLICATE) * k

def tile(half, n=5.0):
    def at(x, y):
        a = np.maximum(((np.abs(x) / half) ** n + (np.abs(y) / half) ** n), 1e-9)
        r = a ** (1 / n)
        gx, gy = np.abs(x / half) ** (n - 1), np.abs(y / half) ** (n - 1)
        return (r - 1) * half / np.maximum(np.hypot(gx, gy) / r ** (n - 1), 0.4)
    return at

def solid(name, shape, z, depth, bevel, mat, cut=None, grid=360, half=1.06, tall=None):
    """A flat shape with a thickness and round edges. `cut` is a shape taken out of it."""
    step = 2 * half / grid
    axis = np.arange(-half, half + step, step)
    dz = min(step, max(depth, 0.02) / 14)
    zs = np.arange(-depth / 2 - 3 * dz, depth / 2 + 3 * dz, dz)
    other = np.arange(-(tall or half), (tall or half) + step, step)
    x, y = np.meshgrid(axis, other, indexing="ij")
    d = shape(x, y)
    if cut is not None:
        d = np.maximum(d, -cut(x, y))
    qx = (d + bevel)[..., None]
    qz = (np.abs(zs) - depth / 2 + bevel)[None, None, :]
    f = np.minimum(np.maximum(qx, qz), 0) + np.hypot(np.maximum(qx, 0), np.maximum(qz, 0)) - bevel
    v, t, normal, _ = measure.marching_cubes(f.astype(np.float32), 0, spacing=(step, step, dz))
    v += np.array([-half, other[0], zs[0]])
    me = bpy.data.meshes.new(name); me.from_pydata(v.tolist(), [], t[:, ::-1].tolist()); me.materials.append(mat)
    me.polygons.foreach_set("use_smooth", [True] * len(me.polygons)); me.update()
    o = bpy.data.objects.new(name, me); o.location.z = z + depth / 2; S.collection.objects.link(o)
    return o

def material(name, colour, rough=0.5, metal=0.0, coat=0.0, bump=0.0, scale=300, trans=0.0, ior=1.5, speck=0.0, sss=0.0):
    m = bpy.data.materials.new(name); m.use_nodes = True; t = m.node_tree; b = t.nodes["Principled BSDF"]
    b.inputs["Base Color"].default_value = (*colour, 1); b.inputs["Roughness"].default_value = rough; b.inputs["Metallic"].default_value = metal
    b.inputs["Coat Weight"].default_value = coat; b.inputs["Coat Roughness"].default_value = 0.08; b.inputs["Transmission Weight"].default_value = trans; b.inputs["IOR"].default_value = ior
    b.inputs["Subsurface Weight"].default_value = sss; b.inputs["Subsurface Radius"].default_value = (0.08, 0.06, 0.05)
    if bump or speck:
        co = t.nodes.new("ShaderNodeTexCoord"); n = t.nodes.new("ShaderNodeTexNoise"); n.inputs["Scale"].default_value = scale; n.inputs["Detail"].default_value = 4
        t.links.new(co.outputs["Object"], n.inputs["Vector"])
        if bump:
            bp = t.nodes.new("ShaderNodeBump"); bp.inputs["Strength"].default_value = bump; bp.inputs["Distance"].default_value = 0.01
            t.links.new(n.outputs[0], bp.inputs["Height"]); t.links.new(bp.outputs[0], b.inputs["Normal"])
        if speck:
            r = t.nodes.new("ShaderNodeValToRGB"); r.color_ramp.elements[0].position = 0.66; r.color_ramp.elements[1].position = 0.70
            r.color_ramp.elements[0].color = (*colour, 1); r.color_ramp.elements[1].color = (*[min(1, v + speck) for v in colour], 1)
            t.links.new(n.outputs[0], r.inputs[0]); t.links.new(r.outputs[0], b.inputs["Base Color"])
    return m

def glow(name, strength, mid=None, span=1.0, seen=1.1):
    """Light that is blue on the left and red on the right."""
    m = bpy.data.materials.new(name); m.use_nodes = True; t = m.node_tree; t.nodes.clear()
    co = t.nodes.new("ShaderNodeTexCoord"); x = t.nodes.new("ShaderNodeSeparateXYZ"); a = t.nodes.new("ShaderNodeMapRange"); r = t.nodes.new("ShaderNodeValToRGB"); e = t.nodes.new("ShaderNodeEmission"); o = t.nodes.new("ShaderNodeOutputMaterial")
    a.inputs[1].default_value = -span; a.inputs[2].default_value = span
    el = r.color_ramp.elements; el[0].position = 0.16; el[1].position = 0.84; el[0].color = (*BLUE, 1); el[1].color = (*RED, 1)
    q = el.new(0.5); q.color = (*(mid or (0.42, 0.05, 0.62)), 1)
    t.links.new(co.outputs["Object"], x.inputs[0]); t.links.new(x.outputs[0], a.inputs[0]); t.links.new(a.outputs[0], r.inputs[0]); t.links.new(r.outputs[0], e.inputs[0]); lp = t.nodes.new("ShaderNodeLightPath"); mx = t.nodes.new("ShaderNodeMix"); mx.inputs[2].default_value = strength; mx.inputs[3].default_value = seen
    t.links.new(lp.outputs["Is Camera Ray"], mx.inputs[0]); t.links.new(mx.outputs[0], e.inputs[1]); t.links.new(e.outputs[0], o.inputs[0])
    return m

def area(at, to, w, h, colour, power):
    d = bpy.data.lights.new("l", "AREA"); d.shape = "RECTANGLE"; d.size, d.size_y, d.color, d.energy = w, h, colour, power
    o = bpy.data.objects.new("l", d); o.location = at; o.rotation_euler = (Vector(to) - Vector(at)).to_track_quat("-Z", "Y").to_euler(); S.collection.objects.link(o); o.visible_camera = False

def tube(a, b, r, colour, strength):
    m = bpy.data.materials.new("t"); m.use_nodes = True; t = m.node_tree; t.nodes.clear(); e = t.nodes.new("ShaderNodeEmission"); o = t.nodes.new("ShaderNodeOutputMaterial"); e.inputs[0].default_value = (*colour, 1); e.inputs[1].default_value = strength; t.links.new(e.outputs[0], o.inputs[0])
    a, b = Vector(a), Vector(b); bpy.ops.mesh.primitive_cylinder_add(radius=r, depth=(b - a).length, location=(a + b) / 2, vertices=64); q = bpy.context.object; q.rotation_euler = (b - a).to_track_quat("Z", "Y").to_euler(); q.data.materials.append(m)

cam = bpy.data.cameras.new("c"); cam.lens = 100; co = bpy.data.objects.new("c", cam); co.location = (0, -0.9, 6.55); co.rotation_euler = (Vector((0, -0.035, 0.1)) - co.location).to_track_quat("-Z", "Y").to_euler(); S.collection.objects.link(co); S.camera = co
area((0, 3.4, 3.6), (0, 0.2, 0), 4.5, 1.0, (1, 0.98, 0.95), 80)
FRONT = lambda p: area((0, 1.2, 7.5), (0, 0, 0), 2.5, 2.5, (1, 0.99, 0.97), p)
black = material("black", (0.006, 0.006, 0.007), 0.42, bump=0.05, scale=420)
shell = material("shell", (0.05, 0.051, 0.056), 0.6, bump=0.9, scale=70, speck=0.25)
white = material("white", INK, 0.34, coat=0.3)

if kind == "key":       # a key on a set, with the two tubes shining out from under it
    FRONT(150)
    solid("base", tile(1.0), 0, 0.30, 0.06, shell)
    solid("pool", tile(0.865), 0.285, 0.02, 0.004, glow("g", 22, seen=1.5))
    solid("cap", tile(0.79), 0.37, 0.36, 0.06, black)
    solid("mark", mark(0.50), 0.72, 0.06, 0.016, white)
    area((-3, 1.5, 2), (0, 0, 0.6), 1, 3, (0.35, 0.5, 1), 40); area((3, 1.5, 2), (0, 0, 0.6), 1, 3, (1, 0.4, 0.33), 36)
elif kind == "sign":    # the mark stands off the wall and its light falls behind it
    FRONT(260)
    solid("base", tile(1.0), 0, 0.34, 0.08, material("wall", (0.014, 0.014, 0.017), 0.48, bump=0.12, scale=200))
    solid("lamp", mark(0.62), 0.42, 0.03, 0.004, glow("g", 70, seen=2.0))
    solid("mark", mark(0.66), 0.47, 0.18, 0.04, white)
elif kind == "clay":    # everything in the grey of the guides
    clay = material("clay", (0.31, 0.31, 0.315), 0.75, bump=0.12, scale=80)
    FRONT(210)
    solid("base", tile(1.0), 0, 0.36, 0.12, clay)
    solid("mark", mark(0.66), 0.30, 0.34, 0.075, clay)
    area((-3.2, -1.4, 1.0), (0, 0, 0.35), 1.4, 3, BLUE, 105); area((3.2, -1.4, 1.0), (0, 0, 0.35), 1.4, 3, RED, 100)
elif kind == "window":  # the mark is cut out, and the studio is behind it
    FRONT(60)
    solid("back", tile(0.97), 0, 0.06, 0.01, glow("g", 5, span=0.66, seen=1.0))
    solid("face", tile(1.0), 0.05, 0.42, 0.05, black, cut=mark(0.68))
    area((-3, 0.6, 2.0), (0, 0, 0.4), 0.8, 3, (0.25, 0.42, 1), 60); area((3, 0.6, 2.0), (0, 0, 0.4), 0.8, 3, (1, 0.3, 0.25), 55)
elif kind == "glass":   # the mark is a thick piece of frosted glass in front of the two tubes
    solid("base", tile(1.0), 0, 0.34, 0.08, material("floor", (0.014, 0.014, 0.018), 0.25, bump=0.02, scale=300))
    tube((-0.50, -0.20, 0.58), (-0.515, 0.40, 0.58), 0.05, BLUE, 16); tube((0.50, -0.20, 0.58), (0.52, 0.47, 0.58), 0.05, RED, 16)
    solid("lamp", mark(0.66), 0.42, 0.02, 0.004, glow("g", 3.0, span=0.7, seen=0.30))
    solid("mark", mark(0.70), 0.47, 0.30, 0.12, material("glass", (0.97, 0.98, 1.0), 0.28, trans=1.0, ior=1.45, coat=1.0))
    area((0, -3, 3.4), (0, 0, 0.5), 3, 0.4, (1, 1, 1), 40); area((-2.6, 2.2, 3.4), (0, 0, 0.5), 0.5, 2, (0.8, 0.9, 1), 60)
if kind == "banner":    # the whole logo as a lit sign on the wall of the studio
    S.render.resolution_y = int(size * 804 / 1920); S.render.film_transparent = False
    co.location = (0, -1.4, 9.5); co.rotation_euler = (Vector((0, 0, 0.1)) - co.location).to_track_quat("-Z", "Y").to_euler(); cam.lens = 74
    bpy.ops.mesh.primitive_plane_add(size=30); bpy.context.object.data.materials.append(material("wall", (0.016, 0.016, 0.019), 0.42, bump=0.12, scale=14))
    solid("lamp", lockup(1.93), 0.07, 0.02, 0.003, glow("g", 60, span=2.0, seen=2.0), grid=1200, half=2.1, tall=0.55)
    solid("mark", lockup(1.95), 0.12, 0.13, 0.018, white, grid=1300, half=2.1, tall=0.55)
    area((0, 1.0, 9), (0, 0, 0), 5, 2, (1, 0.99, 0.97), 330)
S.render.filepath = out
bpy.ops.render.render(write_still=True)
