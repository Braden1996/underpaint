"""The logo for a page that draws it live. web.py <folder>: wordmark.glb, the maps of the clay, the paint in the glass, and scene.json.

Everything is in the units of form.py: x to the right, y up, z towards the viewer, and one flat projection for all maps:
u = (x + 2.3) / 4.6 and v = (y + 0.95) / 1.9. So the maps fit the meshes, and the pictures of the film.
"""
import json, os, pathlib, sys
HERE = os.environ.setdefault("HERE", os.path.dirname(os.path.abspath(__file__)))
TO = pathlib.Path(sys.argv[1]).resolve(); TO.mkdir(parents=True, exist_ok=True)
os.environ["T"] = "9"
sys.argv = ["form.py", "clay", "logo", "/tmp/none.png", "64", "1"]
exec(open(HERE + "/form.py").read().split("S.render.resolution_x = width;")[0])
from scipy.ndimage import gaussian_filter, map_coordinates

u, WIDE = unit, 4096
TALL = round(WIDE * HY / HX)
depth = 0.24 * u


def solid_(name, d, z, thick, bevel, count, relief=None):
    """As `body`, at the number of triangles that a page can carry. The normals come from the shape, not from the triangles."""
    step = 0.0045
    xs, ys, zs = np.arange(-2.05, 2.05, step), np.arange(-0.6, 0.6, step), np.arange(-thick / 2 - 6 * step, thick / 2 + 8 * step, step)
    x, y = np.meshgrid(xs, ys, indexing="ij"); s = gaussian_filter(d(x, y).astype(np.float32), 1.0)
    r = 0 if relief is None else cv2.remap(relief, ((x + HX) * PX).astype(np.float32), ((HY - y) * PX).astype(np.float32), cv2.INTER_LINEAR)
    f = np.empty((*s.shape, len(zs)), np.float32)
    for i, h in enumerate(zs):
        qz, qx = abs(h) - thick / 2 + bevel - r * np.clip(h / thick + 0.5, 0, 1), s + bevel - 0.6 * r
        f[..., i] = np.minimum(np.maximum(qx, qz), 0) + np.hypot(np.maximum(qx, 0), np.maximum(qz, 0)) - bevel
    v, tri, _, _ = measure.marching_cubes(f, 0, spacing=(step,) * 3); low = np.array([xs[0], ys[0], zs[0]])
    me = bpy.data.meshes.new(name); me.from_pydata((v + low).tolist(), [], tri[:, ::-1].tolist()); me.update()
    o = bpy.data.objects.new(name, me); S.collection.objects.link(o); bpy.context.view_layer.objects.active = o
    # Few triangles where it is flat, many on the round edges.
    q = o.modifiers.new("few", "DECIMATE"); q.ratio = count / len(tri); bpy.ops.object.modifier_apply(modifier="few")
    me = o.data; p = np.empty(len(me.vertices) * 3, np.float32); me.vertices.foreach_get("co", p); p = p.reshape(-1, 3); at = ((p - low) / step).T
    n = np.stack([map_coordinates(np.gradient(f, axis=k), at, order=1, mode="nearest") for k in range(3)], 1); n /= np.maximum(np.linalg.norm(n, axis=1, keepdims=True), 1e-9)
    face = np.empty(len(me.polygons) * 3, np.float32); me.polygons.foreach_get("normal", face); first = np.empty(len(me.polygons), np.int32); me.polygons.foreach_get("loop_start", first)
    loops = np.empty(len(me.loops), np.int32); me.loops.foreach_get("vertex_index", loops)
    if (face.reshape(-1, 3) * n[loops[first]]).sum(1).mean() < 0: me.flip_normals(); me.loops.foreach_get("vertex_index", loops)
    me.polygons.foreach_set("use_smooth", np.ones(len(me.polygons), bool)); me.normals_split_custom_set_from_vertices(n.tolist())
    uv = me.uv_layers.new(name="flat"); uv.data.foreach_set("uv", np.stack([(p[loops, 0] + HX) / (2 * HX), (p[loops, 1] + HY) / (2 * HY)], 1).astype(np.float32).ravel())
    m = bpy.data.materials.new(name); me.materials.append(m); o.location.z = z + thick / 2
    print(name, len(me.polygons), "triangles", flush=True); return o


def save(name, a, wide=WIDE):
    """0 to 1, red first. The first row is the top."""
    a = cv2.resize(a.astype(np.float32), (wide, round(wide * HY / HX)), interpolation=cv2.INTER_AREA)
    a = np.clip(a * 255 + 0.5, 0, 255).astype(np.uint8)
    cv2.imwrite(str(TO / name), a[..., [2, 1, 0, 3][: a.shape[2]]] if a.ndim == 3 else a, [cv2.IMWRITE_JPEG_QUALITY, 92] if name.endswith("jpg") else [])


def srgb(a):
    a = np.clip(a, 0, 1); return np.where(a <= 0.0031308, a * 12.92, 1.055 * a ** (1 / 2.4) - 0.055)


h, press = hands()
clay = solid_("clay", shape, 0.0, depth, 0.048 * u, 70000, cv2.GaussianBlur(h, (0, 0), 5))
solid_("glass", shape, 0.002, depth, 0.045 * u, 70000)
solid_("paint", lambda x, y: shape(x, y) + 0.009, 0.006, 0.12 * u, 0.02 * u, 30000)
bpy.ops.export_scene.gltf(filepath=str(TO / "wordmark.glb"), export_format="GLB", export_yup=False, export_apply=False, export_normals=True, export_texcoords=True, export_materials="PLACEHOLDER", export_animations=False)

# The clay. Its large marks are in the mesh, the fine ones in the normals.
fine = cv2.resize(h - cv2.GaussianBlur(h, (0, 0), 14), (WIDE, TALL), interpolation=cv2.INTER_AREA); px = 2 * HX / WIDE
gx, gy = np.gradient(fine, px, axis=1), -np.gradient(fine, px, axis=0)
n = np.stack([-gx, -gy, np.ones_like(gx)], -1); n /= np.linalg.norm(n, axis=-1, keepdims=True)
save("clay-normal.png", n * 0.5 + 0.5); save("clay-normal-2k.png", n * 0.5 + 0.5, 2048)
low = np.clip((h - cv2.GaussianBlur(h, (0, 0), 6)) / (0.0016 * u), -1.5, 1); tone = 1 + 0.16 * low + 0.07 * noise(5 / u, 31, 5)
save("clay-colour.jpg", srgb(np.clip(np.stack([tone * 0.30, tone * 0.292, tone * 0.282], -1), 0.05, 1)), 2048)
save("clay-rough.jpg", np.clip(0.60 - 0.17 * press + 0.05 * noise(12 / u, 33, 3), 0.3, 0.9), 2048)

# The paint in the glass. It drifts when the page turns the angle w: a = cos(w) a1 + sin(w) a2, and the same for b.
fields = [noise(1.3 / u, seed, 4) for seed in (21, 22, 51, 52)]; streak = noise(3 / u, 23, 5)
span = float(max(np.abs(np.stack(fields)).max(), 1)); long = float(np.abs(streak).max())
# No alpha in any picture: a browser may lose what is under it.
pair = lambda one, two: np.stack([one, two, np.zeros_like(one)], -1)
save("paint-flow-1.png", pair(*fields[:2]) / span * 0.5 + 0.5, 1024); save("paint-flow-2.png", pair(*fields[2:]) / span * 0.5 + 0.5, 1024); save("paint-streak.png", streak / long * 0.5 + 0.5, 2048)
save("paint-still.jpg", srgb(np.clip(swirl(), 0, 1)), 2048)
save("glass-smear.jpg", np.clip(0.012 + 0.10 * np.clip(noise(2.2 / u, 44, 5) - 1.1, 0, 1), 0, 0.2) * 5, 1024)
waves = [noise(2.6 / u, 41, 2), noise(2.6 / u, 61, 2), noise(5 / u, 71), noise(5 / u, 81)]; crest = float(np.abs(np.stack(waves)).max())
save("glass-wave-1.png", pair(*waves[:2]) / crest * 0.5 + 0.5, 1024); save("glass-wave-2.png", pair(*waves[2:]) / crest * 0.5 + 0.5, 1024)

# How much sky each place of the clay sees, on the table, straight from above.
for o in list(S.objects):
    if o.name in ("glass", "paint"): bpy.data.objects.remove(o)
m = bpy.data.materials.new("sky"); m.use_nodes = True; t = m.node_tree; t.nodes.clear()
ao, e, o = t.nodes.new("ShaderNodeAmbientOcclusion"), t.nodes.new("ShaderNodeEmission"), t.nodes.new("ShaderNodeOutputMaterial"); ao.inputs["Distance"].default_value = 0.35; ao.samples = 16
t.links.new(ao.outputs["AO"], e.inputs[0]); t.links.new(e.outputs[0], o.inputs[0])
clay.data.materials.clear(); clay.data.materials.append(m); bpy.ops.mesh.primitive_plane_add(size=8); bpy.context.object.data.materials.append(m)
eye = bpy.data.objects.new("flat", bpy.data.cameras.new("flat")); S.collection.objects.link(eye); eye.location = (0, 0, 5); eye.data.type = "ORTHO"; eye.data.ortho_scale = 2 * HX; S.camera = eye
S.render.resolution_x, S.render.resolution_y = 2048, round(2048 * HY / HX); S.cycles.samples = 24; S.render.film_transparent = False
S.view_settings.view_transform = "Raw"; S.view_settings.look = "None"; S.render.image_settings.color_mode = "BW"; S.render.filepath = str(TO / "clay-ao.png"); bpy.ops.render.render(write_still=True)

light = lambda at, to, wide, tall, colour, watts, note="": {"at": at, "to": to, "width": wide, "height": tall, "colour": list(colour), "watts": watts, "note": note}
json.dump({
    "axes": "x right, y up, z towards the viewer. Lengths are Blender units.", "uv": "u = (x + 2.3) / 4.6, v = (y + 0.95) / 1.9",
    "camera": {"at": [0, 0, 9.37], "to": [0, -0.1, 0.12], "lens_mm": 61, "sensor_mm": 36, "aspect": 1920 / 804, "up": [0, 1, 0], "note": "the end of the film, when the name faces us"},
    "tone": "AgX, medium high contrast", "world": {"colour": [0.05, 0.055, 0.07], "strength": 0.6}, "area_lights": "watts as in Blender: radiance = watts / (pi * width * height)",
    "clay": {"table": {"colour": [0.022, 0.021, 0.021], "rough": 0.55}, "subsurface": {"weight": 0.12, "radius": [0.015, 0.01, 0.0075]}, "lights": [
        light([-1.5, 3.6, 2.2], [0, 0, 0.1], 2.2, 0.7, (1, 0.95, 0.88), 260, "low, so every mark throws a shadow"), light([0.5, 1, 7], [0, 0, 0], 3, 3, (1, 0.98, 0.96), 90),
        light([-4.2, -0.8, 0.9], [0, 0, 0.1], 0.8, 2, BLUE, 95), light([4.2, -0.8, 0.9], [0, 0, 0.1], 0.8, 2, RED, 80)]},
    "glass": {"ior": 1.5, "rough": "glass-smear.jpg / 5", "table": {"colour": [0.0025, 0.0025, 0.0032], "rough": 0.26}, "paint_glow": 1.15, "paint_rough": 0.5, "lights": [
        light([-0.4, 3.4, 3.2], [0, 0, 0.1], 5, 0.35, (1, 0.98, 0.95), 130), *[light([x, 1.9, 6.4], [x * 0.45, 0, 0.2], 0.16, 6, (0.92, 0.96, 1), 16, "a tall window that only the glass sees, turned 0.55 rad about its own axis; x moves by 1.6 sin(0.55 (T - 5.5))") for x in (-2.5, 0.35, 3.1)],
        light([-4.2, -0.5, 1.3], [0, 0, 0.1], 0.5, 3, (0.10, 0.26, 1), 120), light([4.2, -0.5, 1.3], [0, 0, 0.1], 0.5, 3, (1, 0.12, 0.07), 100), light([0, -3.5, 1.4], [0, 0, 0.1], 5, 0.25, (0.8, 0.85, 1), 35)]},
    "paint": {"flow": "red and green of paint-flow-1.png are a1 and b1, of paint-flow-2.png a2 and b2: value = (texel * 2 - 1) * flow_range", "flow_range": span, "streak_range": long, "unit": u, "stops": [[0.004, 0.05, 0.9], [0.03, 0.16, 1.0], [0.38, 0.04, 0.80], [0.95, 0.03, 0.22], [1.0, 0.05, 0.012]],
              "how": ["w = 0.5 * (T - 9)", "a = cos(w) a1 + sin(w) a2; b = cos(w) b1 + sin(w) b2", "s = streak at (x + 0.22 unit a, y + 0.22 unit b)", "t = smoothstep(clamp(0.5 + x / 3.5 + 0.13 a + 0.10 s))", "colour = stops(t), even steps, linear light", "colour * clamp(0.62 + 0.42 s, 0.1, 1.7) + pale * (0.35 + 0.8 colour)", "pale = clamp((abs(sin(4.2 s + 2 a)) - 0.975) * 22, 0, 0.35)"]},
    "wave": {"texture": "red and green of glass-wave-1.png are w1 and w2, of glass-wave-2.png w3 and w4: value = (texel * 2 - 1) * range", "range": crest, "how": "height = 0.0013 unit (cos(r) w1 + sin(r) w2 + 0.5 cos(1.7 r + 1) w3 + 0.5 sin(1.7 r + 1) w4), r = 0.9 T"},
}, open(TO / "scene.json", "w"), indent=1)
