"""One frame of the logo being made. form.py <clay|glass> logo <out.png> <width> <samples>, with T=<seconds> in the environment.

SIGN=<0 to 1> adds the address under the name, and says how much it shines.
"""
import os, sys, re
T = float(os.environ.get("T", "9"))
HERE = os.environ.get("HERE", "/root/icons")
import cv2, numpy as np
kind, what, out, width, samples = sys.argv[1], sys.argv[2], sys.argv[3], int(sys.argv[4]), int(sys.argv[5])
crop = [float(v) for v in sys.argv[6:10]]
KIND, OUT, SAMPLES = kind, out, samples
src = open(HERE + "/icon.py").read().replace("/root/icons", HERE)
sys.argv = ["icon.py", "none", "/tmp/none.png", "64", "1"]
exec(src.split('area((0, 3.4, 3.6)')[0])   # the scene, the shapes and the camera
kind, out, samples = KIND, OUT, SAMPLES
S.render.threads = int(os.environ.get("THREADS", "4")); S.cycles.samples = samples; S.render.film_transparent = False
S.cycles.sample_clamp_indirect = 6; S.cycles.adaptive_threshold = 0.01; S.cycles.max_bounces = 16; S.cycles.transmission_bounces = 16
rng = np.random.default_rng(7)

HX, HY = (2.3, 0.95) if what == "logo" else (1.1, 1.1)
PX = 1250
XS = np.linspace(-HX, HX, int(2 * HX * PX), dtype=np.float32); YS = np.linspace(HY, -HY, int(2 * HY * PX), dtype=np.float32)
X, Y = np.meshgrid(XS, YS)
unit = 0.62 if what == "logo" else 1.7      # how big a finger is here

def noise(scale, seed, octaves=1):
    r, total, amp = np.random.default_rng(seed), 0, 1.0
    for _ in range(octaves):
        g = r.standard_normal((max(4, int(2 * HY * scale) + 3), max(4, int(2 * HX * scale) + 3))).astype(np.float32)
        total = total + amp * cv2.resize(g, (len(XS), len(YS)), interpolation=cv2.INTER_CUBIC); scale *= 2; amp *= 0.5
    return total

NOISE = noise
shape = lockup(1.95) if what == "logo" else mark(0.86)
inside = shape(X, Y)

def hands(turn=0):
    """The height left by thumbs, prints, a tool and grit, and how pressed each place is."""
    rng = np.random.default_rng(7 + turn); noise = lambda scale, seed, octaves=1: NOISE(scale, seed + 1000 * turn, octaves)
    h = 0.0040 * unit * noise(3.5 / unit, 1, 2) + 0.0008 * unit * noise(16 / unit, 2, 3)
    press = np.zeros_like(h)
    spots = np.argwhere(inside[::20, ::20] < -0.02 * unit) * 20
    wx, wy = noise(7 / unit, 11) * 0.012 * unit, noise(7 / unit, 12) * 0.012 * unit
    breaks = noise(60 / unit, 13, 2)
    for i in range(120 if what == "logo" else 60):
        cy, cx = spots[rng.integers(len(spots))]; a = rng.uniform(0, 6.28); size = rng.uniform(0.055, 0.10) * unit
        k = int(size * 2.1 * PX); sl = np.s_[max(0, cy - k):cy + k, max(0, cx - k):cx + k]
        x, y = X[sl] - XS[cx], Y[sl] - YS[cy]; u, v = x * np.cos(a) + y * np.sin(a), -x * np.sin(a) + y * np.cos(a)
        r = np.hypot(u / size, v / size / 1.35); q = np.clip(1 - r, 0, 1); soft = q * q * (3 - 2 * q)
        h[sl] -= rng.uniform(0.3, 1) * 0.010 * unit * soft - 0.0035 * unit * np.exp(-((r - 1.0) / 0.16) ** 2) * rng.uniform(0.0, 0.45)
        if rng.random() < 0.42:    # the ridges of the finger: loops round a core, broken where it slid
            uu, vv = u + wx[sl], v + wy[sl] + rng.uniform(0.0, 0.55) * size
            f = np.hypot(uu, np.where(vv > 0, vv * 0.62, vv * 1.05)) + 0.10 * uu * uu / size
            ridge = np.sin(f * 2 * np.pi / (0.0066 * unit)); ridge = np.tanh(1.6 * ridge)
            hold = np.clip(1.25 - r * 1.25, 0, 1) ** 0.6 * np.clip(0.75 + 0.5 * breaks[sl], 0.05, 1)
            h[sl] += 0.00075 * unit * ridge * hold * rng.uniform(0.6, 1.1)
        press[sl] = np.maximum(press[sl], soft)
    for i in range(34 if what == "logo" else 16):            # a wooden tool dragged across it
        cy, cx = spots[rng.integers(len(spots))]; a = rng.uniform(-0.7, 0.7) + 1.4 * (i % 2); w, n = rng.uniform(0.015, 0.035) * unit, rng.uniform(0.08, 0.2) * unit
        k = int(n * 1.5 * PX); sl = np.s_[max(0, cy - k):cy + k, max(0, cx - k):cx + k]
        x, y = X[sl] - XS[cx], Y[sl] - YS[cy]; u, v = x * np.cos(a) + y * np.sin(a), -x * np.sin(a) + y * np.cos(a) + 0.8 * x * x
        m = np.clip(1 - np.abs(v / w) ** 4, 0, 1) * np.clip(1 - np.abs(u / n) ** 6, 0, 1)
        lines = np.interp(v.ravel(), np.linspace(-w, w, 40), rng.standard_normal(40)).reshape(v.shape)
        h[sl] += m * (0.0011 * unit * lines - 0.004 * unit)
    fine = cv2.resize(rng.standard_normal((len(YS) // 3, len(XS) // 3)).astype(np.float32), (len(XS), len(YS)), interpolation=cv2.INTER_CUBIC)
    h += 0.00016 * unit * fine + 0.00022 * unit * noise(120 / unit, 5, 2)
    pits = noise(70 / unit, 6); h -= 0.0022 * unit * np.clip(pits - 2.1, 0, 1)      # air and grit
    crack = np.abs(noise(9 / unit, 8, 4)); where = np.clip(noise(3 / unit, 9) - 0.9, 0, 1) * np.clip(1 + inside / (0.05 * unit), 0, 1)
    h -= 0.0028 * unit * np.exp(-(crack / 0.03) ** 2) * where
    return h, press

def swirl():
    """Blue and red paint pulled through each other."""
    w = 0.5 * (T - 9); a = np.cos(w) * noise(1.3 / unit, 21, 4) + np.sin(w) * noise(1.3 / unit, 51, 4); b = np.cos(w) * noise(1.3 / unit, 22, 4) + np.sin(w) * noise(1.3 / unit, 52, 4)
    x2 = (X + 0.22 * unit * a) * PX + len(XS) / 2; y2 = len(YS) / 2 - (Y + 0.22 * unit * b) * PX
    streak = cv2.remap(noise(3 / unit, 23, 5), x2.astype(np.float32), y2.astype(np.float32), cv2.INTER_LINEAR, borderMode=cv2.BORDER_REFLECT)
    span = 1.75 if what == "logo" else 0.72
    t = np.clip(0.5 + X / span * 0.5 + 0.13 * a + 0.10 * streak, 0, 1); t = t * t * (3 - 2 * t)
    stops = np.array([[0.004, 0.05, 0.9], [0.03, 0.16, 1.0], [0.38, 0.04, 0.80], [0.95, 0.03, 0.22], [1.0, 0.05, 0.012]], np.float32)
    rgb = np.stack([np.interp(t, np.linspace(0, 1, 5), stops[:, c]) for c in range(3)], -1).astype(np.float32)
    light = np.clip(0.62 + 0.42 * streak, 0.10, 1.7)[..., None]
    pale = np.clip((np.abs(np.sin(streak * 4.2 + a * 2)) - 0.975) * 22, 0, 0.35)[..., None]
    return rgb * light + pale * (0.35 + rgb * 0.8)

def picture(name, a, colour=False):
    a = a.astype(np.float32) if a.ndim == 3 else np.repeat(a.astype(np.float32)[..., None], 3, -1)
    h, w = a.shape[:2]; i = bpy.data.images.new(name, w, h, alpha=False, float_buffer=True); i.colorspace_settings.name = "Non-Color"
    i.pixels.foreach_set(np.concatenate([a[::-1], np.ones((h, w, 1), np.float32)], -1).ravel()); i.update(); return i

def mapped(t, image):
    co, mp, n = t.nodes.new("ShaderNodeTexCoord"), t.nodes.new("ShaderNodeMapping"), t.nodes.new("ShaderNodeTexImage")
    mp.inputs["Scale"].default_value = (0.5 / HX, 0.5 / HY, 1); mp.inputs["Location"].default_value = (0.5, 0.5, 0)
    n.image = image; n.interpolation = "Cubic"; n.extension = "EXTEND"
    t.links.new(co.outputs["Object"], mp.inputs[0]); t.links.new(mp.outputs[0], n.inputs[0]); return n

def bumped(m, image, more=0.0, scale=60):
    t = m.node_tree; b = t.nodes["Principled BSDF"]; bp = t.nodes.new("ShaderNodeBump"); bp.inputs["Distance"].default_value = 1.0; bp.inputs["Strength"].default_value = 1.0
    t.links.new(mapped(t, image).outputs[0], bp.inputs["Height"])
    if more:     # the sides, where the picture is stretched
        co, n, b2 = t.nodes.new("ShaderNodeTexCoord"), t.nodes.new("ShaderNodeTexNoise"), t.nodes.new("ShaderNodeBump")
        n.inputs["Scale"].default_value = scale; n.inputs["Detail"].default_value = 8; b2.inputs["Distance"].default_value = more
        t.links.new(co.outputs["Object"], n.inputs[0]); t.links.new(n.outputs[0], b2.inputs["Height"]); t.links.new(b2.outputs[0], bp.inputs["Normal"])
    t.links.new(bp.outputs[0], b.inputs["Normal"])

def body(name, d, z, depth, bevel, mat, relief=None, grid=None):
    """A thick shape whose front face carries `relief`."""
    step = (2 * HX) / (grid or int(os.environ.get("GRID", "1500" if what == "logo" else "760"))); dz = step   # GRID=1000 is enough for a draft
    xs, ys = np.arange(-HX + 0.1, HX - 0.1, step), np.arange(-HY + 0.1, HY - 0.1, step); zs = np.arange(-depth / 2 - 6 * dz, depth / 2 + 10 * dz, dz)
    x, y = np.meshgrid(xs, ys, indexing="ij"); s = d(x, y).astype(np.float32)
    r = 0 if relief is None else cv2.remap(relief, ((x + HX) * PX).astype(np.float32), ((HY - y) * PX).astype(np.float32), cv2.INTER_LINEAR)
    keep = np.where((s < 0.06).any(1))[0]; f = np.empty((*s.shape, len(zs)), np.float32)
    for i, h in enumerate(zs):
        top = np.clip(h / depth + 0.5, 0, 1); qz = abs(h) - depth / 2 + bevel - r * top; qx = s + bevel - (0.6 * r if relief is not None else 0)
        f[..., i] = np.minimum(np.maximum(qx, qz), 0) + np.hypot(np.maximum(qx, 0), np.maximum(qz, 0)) - bevel
    v, tri, _, _ = measure.marching_cubes(f, 0, spacing=(step, step, dz)); v += np.array([xs[0], ys[0], zs[0]])
    me = bpy.data.meshes.new(name); me.vertices.add(len(v)); me.vertices.foreach_set("co", v.astype(np.float32).ravel())
    tri = tri[:, ::-1]; me.loops.add(tri.size); me.loops.foreach_set("vertex_index", tri.astype(np.int32).ravel()); me.polygons.add(len(tri)); me.polygons.foreach_set("loop_start", np.arange(0, tri.size, 3, dtype=np.int32))
    me.update(calc_edges=True); me.polygons.foreach_set("use_smooth", np.ones(len(tri), bool)); me.materials.append(mat); me.validate()
    o = bpy.data.objects.new(name, me); o.location.z = z + depth / 2; S.collection.objects.link(o); return o

def parts():
    """Every separate piece of the logo: its own distance, its middle and how much clay it takes."""
    n, label, stats, mid = cv2.connectedComponentsWithStats((inside < 0).astype(np.uint8), connectivity=8); found = []
    for k in range(1, n):
        if stats[k, 4] < 200: continue
        own = label == k; d = (cv2.distanceTransform((~own).astype(np.uint8), cv2.DIST_L2, 5) - cv2.distanceTransform(own.astype(np.uint8), cv2.DIST_L2, 5)) / PX
        found.append((d.astype(np.float32), mid[k][0] / PX - HX, HY - mid[k][1] / PX, own.sum() / PX ** 2))
    return sorted(found, key=lambda p: p[1])

def pressed(x):      # how far the piece at `x` is from ball (0) to letter (1)
    e = np.clip((T - 0.35 - (x + 1.95) / 3.9 * 1.1) / 1.0, 0, 1); e = np.floor(e * 9 + 0.5) / 9
    return 1 - (1 - e) ** 2.2

def forming(mat, relief, depth, bevel):
    step = 0.0036; lumps = NOISE(6, 500 + int(T * 12), 2)
    for d, cx, cy, size in parts():
        e = pressed(cx); rad = (size * depth * 3 / 4 / np.pi) ** (1 / 3); drop = 1 - (T + 0.25 - (cx + 1.95) / 3.9 * 0.35) / 0.25
        fall = max(0.0, drop) ** 1.6 * 2.2
        if drop > 1.0: continue
        cols, rows = np.where((d < 0).any(0))[0], np.where((d < 0).any(1))[0]; m = 0.09
        x0, x1 = min(XS[cols[0]], cx - rad) - m, max(XS[cols[-1]], cx + rad) + m; y0, y1 = min(YS[rows[-1]], cy - rad) - m, max(YS[rows[0]], cy + rad) + m
        xs, ys, zs = np.arange(x0, x1, step), np.arange(y0, y1, step), np.arange(-2 * step, max(depth, 2 * rad * (1 - e) + depth) + 0.05, step)
        x, y = np.meshgrid(xs, ys, indexing="ij"); gx, gy = ((x + HX) * PX).astype(np.float32), ((HY - y) * PX).astype(np.float32); at = lambda a: cv2.remap(a, gx, gy, cv2.INTER_LINEAR)
        s2, rr, lu, q = at(d), at(relief), at(lumps), np.hypot(x - cx, y - cy); f = np.empty((*x.shape, len(zs)), np.float32); qx = s2 + bevel - 0.6 * rr
        for i, h in enumerate(zs):
            qz = abs(h - depth / 2) - depth / 2 + bevel - rr * np.clip(h / depth, 0, 1)
            here = np.minimum(np.maximum(qx, qz), 0) + np.hypot(np.maximum(qx, 0), np.maximum(qz, 0)) - bevel
            if e < 1: here = (1 - e) * (np.sqrt(q * q + (h - rad * 0.94) ** 2) - rad - 0.7 * rr) + e * here - 0.012 * lu * np.sin(np.pi * max(e, 0.12))
            f[..., i] = here if i else np.maximum(here, step)
        v, tri, _, _ = measure.marching_cubes(f, 0, spacing=(step, step, step)); v += np.array([x0, y0, zs[0]]); tri = tri[:, ::-1]
        me = bpy.data.meshes.new("logo"); me.vertices.add(len(v)); me.vertices.foreach_set("co", v.astype(np.float32).ravel()); me.loops.add(tri.size); me.loops.foreach_set("vertex_index", tri.astype(np.int32).ravel())
        me.polygons.add(len(tri)); me.polygons.foreach_set("loop_start", np.arange(0, tri.size, 3, dtype=np.int32)); me.update(calc_edges=True); me.polygons.foreach_set("use_smooth", np.ones(len(tri), bool)); me.materials.append(mat); me.validate()
        o = bpy.data.objects.new("logo", me); o.location.z = fall; S.collection.objects.link(o)

def table(colour, rough):
    m = material("table", colour, rough); t = m.node_tree; b = t.nodes["Principled BSDF"]
    co, n, n2, bp, r, mr = (t.nodes.new(k) for k in ("ShaderNodeTexCoord", "ShaderNodeTexNoise", "ShaderNodeTexNoise", "ShaderNodeBump", "ShaderNodeValToRGB", "ShaderNodeMapRange"))
    n.inputs["Scale"].default_value = 3; n.inputs["Detail"].default_value = 12; n.inputs["Roughness"].default_value = 0.7; n2.inputs["Scale"].default_value = 130; n2.inputs["Detail"].default_value = 6
    bp.inputs["Distance"].default_value = 0.004
    r.color_ramp.elements[0].position = 0.3; r.color_ramp.elements[0].color = (*[c * 0.8 for c in colour], 1); r.color_ramp.elements[1].position = 0.75; r.color_ramp.elements[1].color = (*[c * 1.25 for c in colour], 1)
    mr.inputs[1].default_value, mr.inputs[2].default_value, mr.inputs[3].default_value, mr.inputs[4].default_value = 0.3, 0.7, rough - 0.03, rough + 0.05
    for q in (n, n2): t.links.new(co.outputs["Object"], q.inputs[0])
    t.links.new(n.outputs[0], r.inputs[0]); t.links.new(r.outputs[0], b.inputs["Base Color"]); t.links.new(n.outputs[0], mr.inputs[0]); t.links.new(mr.outputs[0], b.inputs["Roughness"]); t.links.new(n2.outputs[0], bp.inputs["Height"]); t.links.new(bp.outputs[0], b.inputs["Normal"])
    bpy.ops.mesh.primitive_plane_add(size=40); bpy.context.object.data.materials.append(m)

S.render.resolution_x = width; S.render.resolution_y = int(width * (804 / 1920 if what == "logo" else 1))
def look(at, to, lens, stop):
    co.location = at; back = (Vector(at) - Vector(to)).normalized(); right = Vector((0, 1, 0)).cross(back).normalized(); up = back.cross(right)
    from mathutils import Matrix
    co.rotation_euler = Matrix((right, up, back)).transposed().to_euler(); cam.lens = lens
    cam.dof.use_dof = True; cam.dof.focus_distance = (Vector(to) - Vector(at)).length; cam.dof.aperture_fstop = stop
def eased(a, b):
    k = min(1.0, max(0.0, (T - a) / (b - a))); return k * k * k * (10 - 15 * k + 6 * k * k)
if what == "logo":     # low over the table while it is made, and then up and round until the name faces us
    turn, near = eased(3.7, 5.7), 1 - math.exp(-min(T, 5.7) / 2.5)
    tip, away, side = math.radians(50 * (1 - turn)), 7.6 - 0.5 * near + 2.1 * turn, math.radians((-12 + 6 * near) * (1 - turn))
    look((away * math.sin(tip) * math.sin(side), -away * math.sin(tip) * math.cos(side), 0.12 + away * math.cos(tip)), (0, 0.0 - 0.10 * turn, 0.12), 58 + 3 * turn, 0.22 + 0.3 * turn)
else: look((-0.3, -1.7, 6.35), (0, -0.02, 0.25), 86, 0.4)
if crop:
    S.render.use_border = S.render.use_crop_to_border = True; S.render.border_min_x, S.render.border_max_x, S.render.border_min_y, S.render.border_max_y = crop
u = unit
if kind == "clay":
    h, press = hands()
    if T < 2.6:        # a piece still in the hand gets new prints at every step
        h2, press2 = hands(1 + int(T * 12) % 5); done = np.zeros_like(h); best = np.full_like(h, 9)
        for d, cx, cy, size in parts():
            near = d < best; best[near] = d[near]; done[near] = pressed(cx) >= 1
        h, press = h * done + h2 * (1 - done), press * done + press2 * (1 - done)
    hi = picture("clay", h - cv2.GaussianBlur(h, (0, 0), 14))
    clay = material("clay", (0.30, 0.295, 0.285), 0.55, sss=0.12); t = clay.node_tree; b = t.nodes["Principled BSDF"]; b.inputs["Subsurface Radius"].default_value = (0.03, 0.02, 0.015); b.inputs["Subsurface Scale"].default_value = 0.5
    bumped(clay, hi, 0.006 * u, 45 / u)
    low = np.clip((h - cv2.GaussianBlur(h, (0, 0), 6)) / (0.0016 * u), -1.5, 1); tone = 1 + 0.16 * low + 0.07 * noise(5 / u, 31, 5)
    t.links.new(mapped(t, picture("tone", np.clip(np.stack([tone * 0.30, tone * 0.292, tone * 0.282], -1), 0.05, 1))).outputs[0], b.inputs["Base Color"])
    t.links.new(mapped(t, picture("rough", np.clip(0.60 - 0.17 * press + 0.05 * noise(12 / u, 33, 3), 0.3, 0.9))).outputs[0], b.inputs["Roughness"])
    forming(clay, cv2.GaussianBlur(h, (0, 0), 5), 0.24 * u, 0.048 * u)
    table((0.022, 0.021, 0.021), 0.55)
    for i in range(170):           # crumbs
        x, y = rng.uniform(-HX, HX), rng.uniform(-0.8, 0.8) * (0.8 if what == "logo" else 1.2)
        if shape(np.array([[x]]), np.array([[y]]))[0, 0] < 0.02: continue
        r = 0.003 * u * (1 + rng.pareto(2.2)); r = min(r, 0.022 * u)
        bpy.ops.mesh.primitive_ico_sphere_add(subdivisions=3, radius=r, location=(x, y, r * 0.6)); o = bpy.context.object
        for q in o.data.vertices: q.co *= 1 + 0.35 * np.sin(q.co.x / r * 2.3 + i) * np.cos(q.co.y / r * 2.9 + i * 2)
        o.data.materials.append(clay); bpy.ops.object.shade_smooth()
    area((-1.5, 3.6, 2.2), (0, 0, 0.1), 2.2, 0.7, (1, 0.95, 0.88), 260)      # low, so every mark throws a shadow
    area((0.5, 1.0, 7), (0, 0, 0), 3, 3, (1, 0.98, 0.96), 90)
    area((-4.2, -0.8, 0.9), (0, 0, 0.1), 0.8, 2, BLUE, 95); area((4.2, -0.8, 0.9), (0, 0, 0.1), 0.8, 2, RED, 80)
else:
    paint = bpy.data.materials.new("paint"); paint.use_nodes = True; t = paint.node_tree; b = t.nodes["Principled BSDF"]; img = mapped(t, picture("swirl", swirl()))
    t.links.new(img.outputs[0], b.inputs["Base Color"]); t.links.new(img.outputs[0], b.inputs["Emission Color"]); b.inputs["Emission Strength"].default_value = 1.15; b.inputs["Roughness"].default_value = 0.5
    # The face of the glass rolls like water that nobody touches.
    roll = 0.9 * T; wave = 0.0013 * u * (np.cos(roll) * noise(2.6 / u, 41, 2) + np.sin(roll) * noise(2.6 / u, 61, 2) + 0.5 * np.cos(1.7 * roll + 1) * noise(5 / u, 71) + 0.5 * np.sin(1.7 * roll + 1) * noise(5 / u, 81))
    fine = np.clip(np.abs(noise(40 / u, 43, 3)), 0, 9)
    glass = material("glass", (1, 1, 1), 0.015, trans=1.0, ior=1.5); bumped(glass, picture("wave", wave))
    t = glass.node_tree; smear = np.clip(0.012 + 0.10 * np.clip(noise(2.2 / u, 44, 5) - 1.1, 0, 1), 0, 0.2)
    t.links.new(mapped(t, picture("smear", smear)).outputs[0], t.nodes["Principled BSDF"].inputs["Roughness"])
    depth = 0.24 * u; thin = 0.009 if what == "logo" else 0.016 * u
    body("paint", lambda x, y: shape(x, y) + thin, 0.006, 0.12 * u, 0.02 * u, paint, grid=900 if what == "logo" else 520)
    body("logo", shape, 0.002, depth, (0.045 if what == "logo" else 0.062) * u, glass, relief=wave)
    bpy.data.objects["logo"].data.flip_normals()     # they pointed inward, and at a low angle no light came through
    spots = np.argwhere(inside[::10, ::10] < -0.03 * u) * 10
    for i in range(260 if what == "logo" else 150):       # bubbles, which are holes in the glass
        cy, cx = spots[rng.integers(len(spots))]; r = min(0.0022 * u * (1 + rng.pareto(2.0)), 0.014 * u)
        bpy.ops.mesh.primitive_uv_sphere_add(segments=32, ring_count=16, radius=r, location=(XS[cx], YS[cy], rng.uniform(0.14, 0.205) * u)); o = bpy.context.object
        o.data.flip_normals(); o.data.materials.append(bpy.data.materials.get("air") or material("air", (1, 1, 1), 0.0, trans=1.0, ior=1.5)); bpy.ops.object.shade_smooth()
    table((0.0025, 0.0025, 0.0032), 0.26)
    area((-0.4, 3.4, 3.2), (0, 0, 0.1), 5.0, 0.35, (1, 0.98, 0.95), 45 + 85 * turn)
    only = bpy.data.collections.new("only the glass"); only.objects.link(bpy.data.objects["logo"])
    for x in ((-2.5, 0.35, 3.1) if what == "logo" else (0.75,)):        # tall windows, seen in the face of the glass
        x += 1.6 * math.sin(0.55 * (T - 5.5)); area((x, 1.9, 6.4), (x * 0.45, 0, 0.2), 0.16 if what == "logo" else 0.26, 6, (0.92, 0.96, 1), 16 if what == "logo" else 26); pane = S.collection.objects[-1]; pane.rotation_euler.rotate_axis("Z", 0.55); pane.light_linking.receiver_collection = only
    area((-4.2, -0.5, 1.3), (0, 0, 0.1), 0.5, 3, (0.10, 0.26, 1), 120); area((4.2, -0.5, 1.3), (0, 0, 0.1), 0.5, 3, (1, 0.12, 0.07), 100)
    area((0, -3.5, 1.4), (0, 0, 0.1), 5, 0.25, (0.8, 0.85, 1), 35)


def sign(k):
    """The address and the source under the name: letters of clear acrylic set into the table, lit from below."""
    def lit(colour, power):
        m = bpy.data.materials.new("lit"); m.use_nodes = True; t = m.node_tree; t.nodes.clear()
        e, o = t.nodes.new("ShaderNodeEmission"), t.nodes.new("ShaderNodeOutputMaterial")
        e.inputs[0].default_value, e.inputs[1].default_value = (*colour, 1), power
        t.links.new(e.outputs[0], o.inputs[0]); return m

    def words(text, size, x, y, colour, power):
        c = bpy.data.curves.new(text, "FONT"); c.body, c.size, c.align_x, c.align_y = text, size, "LEFT", "CENTER"
        c.font = bpy.data.fonts.load(os.environ.get("FONT", HERE + "/../../fonts/sg.ttf")); c.extrude, c.bevel_depth, c.offset = 0.008, 0.0, 0.0
        o = bpy.data.objects.new(text, c); S.collection.objects.link(o); c.materials.append(lit(colour, power * k)); o.location = (x, y, 0.004)
        bpy.context.view_layer.update(); return o

    # One row: the address, a gap, and the mark of GitHub with the name of the repository.
    size, y, gap, mark_ = 0.128, -0.93, 0.42, 0.15
    main = words("https://underpaint.xyz", size, 0, y, (1.0, 0.66, 0.36), 2.1); more = words("Braden1996/underpaint", size, 0, y, (0.45, 0.62, 1.0), 1.7)
    left = -(main.dimensions.x + gap + mark_ + 0.05 + more.dimensions.x) / 2; at = left + main.dimensions.x + gap
    main.location.x, more.location.x = left, at + mark_ + 0.05
    pic = bpy.data.images.load(HERE + "/../marks/github.png"); m = lit((0.45, 0.62, 1.0), 1.7 * k); t = m.node_tree
    i, c, x = t.nodes.new("ShaderNodeTexImage"), t.nodes.new("ShaderNodeBsdfTransparent"), t.nodes.new("ShaderNodeMixShader"); i.image = pic
    e, o = t.nodes["Emission"], t.nodes["Material Output"]
    t.links.new(i.outputs[1], x.inputs[0]); t.links.new(c.outputs[0], x.inputs[1]); t.links.new(e.outputs[0], x.inputs[2]); t.links.new(x.outputs[0], o.inputs[0])
    bpy.ops.mesh.primitive_plane_add(size=mark_, location=(at + mark_ / 2, y, 0.012)); bpy.context.object.data.materials.append(m)


if os.environ.get("SIGN"):
    sign(float(os.environ["SIGN"]))
S.render.filepath = out
bpy.ops.render.render(write_still=True)
