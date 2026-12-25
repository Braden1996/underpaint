"""Red or Blue in clay, in the chair. people.py <red|blue|both> <out.png> <width> <samples>, with TURN=<degrees> and LEAN=<degrees>.

With PLAY=<json> and SECONDS=<n> it draws 24 pictures a second into the folder <out.png>; see `play`. STEP=2 leaves out every other one.
With PANE=<ink.png> a sheet of thick glass stands in front of them, with that picture printed on it.
"""

import json
import os
import sys

who, PIC, WIDE, SPP = sys.argv[1], sys.argv[2], int(sys.argv[3]), int(sys.argv[4])
HERE = os.path.dirname(os.path.abspath(__file__))
src = open(HERE + "/form.py").read().split('S.render.resolution_x = width')[0].replace('os.environ.get("HERE", "/root/icons")', "HERE")
sys.argv = ["form.py", "none", "mark", "/tmp/none.png", str(WIDE), str(SPP)]
exec(src)
S.render.resolution_x, S.render.resolution_y = WIDE, int(WIDE * 804 / 1920)
S.render.threads = int(os.environ.get("THREADS", "4"))
W.node_tree.nodes["Background"].inputs[1].default_value = 0.25

turned, lean = float(os.environ.get("TURN", "-24")), float(os.environ.get("LEAN", "3"))
h, press = hands()
relief = cv2.GaussianBlur(h, (0, 0), 4)
fine = h - cv2.GaussianBlur(h, (0, 0), 12)


def clay(name, colour, rough=0.55):
    m = material(name, colour, rough, sss=0.15)
    t = m.node_tree
    b = t.nodes["Principled BSDF"]
    b.inputs["Subsurface Radius"].default_value, b.inputs["Subsurface Scale"].default_value = (0.05, 0.025, 0.02), 0.4
    uv = t.nodes.new("ShaderNodeUVMap")

    def at(image):
        n = t.nodes.new("ShaderNodeTexImage")
        n.image, n.interpolation, n.extension = image, "Cubic", "MIRROR"
        t.links.new(uv.outputs[0], n.inputs[0])
        return n

    bp = t.nodes.new("ShaderNodeBump")
    bp.inputs["Distance"].default_value = 0.75
    t.links.new(at(FINE).outputs[0], bp.inputs["Height"])
    t.links.new(bp.outputs[0], b.inputs["Normal"])
    tone = 1 + 0.20 * np.clip(fine / 0.0024, -1.6, 1) + 0.05 * noise(3, 31, 5)
    t.links.new(at(picture(name + "-tone", np.clip(np.stack([tone * c for c in colour], -1), 0, 1))).outputs[0], b.inputs["Base Color"])
    t.links.new(at(picture(name + "-rough", np.clip(rough - 0.2 * press + 0.05 * noise(8, 33, 3), 0.25, 0.9))).outputs[0], b.inputs["Roughness"])
    return m


FINE = picture("people-fine", fine)


def lathe(name, profile, mat, u=(0, 1.4), v=(0, 1), rough=1.0, parent=None, soft=0.02):
    """A shape thrown on a wheel: heights and radii, dented by hand."""
    n, k = 720, 620
    zs, rs = np.array(profile, float).T
    s = np.concatenate([[0], np.cumsum(np.hypot(np.diff(zs), np.diff(rs)))])
    q = np.linspace(0, s[-1], k)
    z, r = np.interp(q, s, zs), np.interp(q, s, rs)
    wide = int(k * soft) * 2 + 1
    ker = np.exp(-np.linspace(-2.2, 2.2, wide) ** 2)
    pad = lambda a: np.convolve(np.pad(a, wide // 2, mode="edge"), ker / ker.sum(), "valid")
    z, r = pad(z), pad(np.abs(r))
    r = np.maximum(r * np.minimum(1, np.minimum(np.arange(k), k - 1 - np.arange(k)) / 6), 1e-4)
    a = np.linspace(0, 2 * np.pi, n, endpoint=False)
    uu, vv = u[0] + (u[1] - u[0]) * a / (2 * np.pi), v[0] + (v[1] - v[0]) * np.linspace(0, 1, k)
    mx, my = np.meshgrid(np.abs((uu + 1) % 2 - 1), np.abs((vv + 1) % 2 - 1))
    d = cv2.remap(relief, (mx * (len(XS) - 1)).astype(np.float32), ((1 - my) * (len(YS) - 1)).astype(np.float32), cv2.INTER_LINEAR) * 0.62 * rough
    seam = np.minimum(1, np.minimum(np.arange(n), n - np.arange(n)) / 30)
    rr = r[:, None] + d * np.minimum(1, r[:, None] / 0.05) * seam[None]
    co3 = np.stack([rr * np.sin(a)[None], -rr * np.cos(a)[None], np.repeat(z[:, None], n, 1)], -1).reshape(-1, 3)
    i, j = np.meshgrid(np.arange(k - 1), np.arange(n), indexing="ij")
    f = np.stack([i * n + j, i * n + (j + 1) % n, (i + 1) * n + (j + 1) % n, (i + 1) * n + j], -1).reshape(-1, 4)
    me = bpy.data.meshes.new(name)
    me.from_pydata(co3.tolist(), [], f.tolist())
    lay = me.uv_layers.new()
    su = np.stack([j, j + 1, j + 1, j], -1).reshape(-1) / n
    sv = np.stack([i, i, i + 1, i + 1], -1).reshape(-1) / (k - 1)
    lay.data.foreach_set("uv", np.stack([u[0] + (u[1] - u[0]) * su, v[0] + (v[1] - v[0]) * sv], -1).astype(np.float32).ravel())
    me.polygons.foreach_set("use_smooth", np.ones(len(f), bool))
    me.materials.append(mat)
    o = bpy.data.objects.new(name, me)
    o.parent = parent
    S.collection.objects.link(o)
    return o


def person(name, x, mat, turn, tilt, shift):
    root = bpy.data.objects.new(name + "-root", None)
    S.collection.objects.link(root)
    root.location = (x, 0, 0)
    root.rotation_euler = (np.radians(tilt), 0, np.radians(turn * 0.35))
    body = [(0.0, 0.0), (0.0, 0.30), (0.05, 0.37), (0.5, 0.40), (1.15, 0.41), (1.42, 0.37), (1.58, 0.25), (1.655, 0.135), (1.72, 0.115), (1.76, 0.0)]
    lathe(name + "-body", body, mat, u=(shift, shift + 1.5), v=(0, 0.95), parent=root, soft=0.075)
    head = bpy.data.objects.new(name + "-neck", None)
    S.collection.objects.link(head)
    head.parent, head.location, head.rotation_euler = root, (0, 0, 1.70), (np.radians(tilt * 0.6), np.radians(turn * 0.08), np.radians(turn * 0.65))
    lathe(name + "-head", [(-0.06, 0.0), (-0.05, 0.10), (0.02, 0.135), (0.14, 0.185), (0.30, 0.222), (0.39, 0.212), (0.455, 0.175), (0.50, 0.12), (0.523, 0.06), (0.53, 0.0)], mat, u=(shift + 0.6, shift + 1.4), v=(0.3, 0.75), rough=0.7, parent=head, soft=0.07)
    nose = lathe(name + "-nose", [(-0.085, 0.0), (-0.08, 0.03), (-0.03, 0.036), (0.05, 0.024), (0.11, 0.0)], mat, u=(0.1, 0.2), v=(0.1, 0.3), rough=0.25, parent=head, soft=0.06)
    nose.location, nose.rotation_euler = (0, -0.212, 0.235), (np.radians(-16), 0, 0)
    return root


red, blue, grey = clay("red", (0.72, 0.035, 0.022)), clay("blue", (0.022, 0.085, 0.62)), clay("grey", (0.085, 0.083, 0.082))
bpy.ops.mesh.primitive_grid_add(x_subdivisions=2, y_subdivisions=2, size=9, location=(0, 1.5, 0))
bpy.context.object.data.materials.append(grey)
bpy.ops.mesh.primitive_grid_add(x_subdivisions=2, y_subdivisions=2, size=12, location=(0, 4.2, 3), rotation=(np.pi / 2, 0, 0))
bpy.context.object.data.materials.append(grey)


def rod(a, b, r, mat):
    a, b = Vector(a), Vector(b)
    o = lathe("rod", [(0, 0), (0, r), ((b - a).length, r), ((b - a).length, 0)], mat, u=(0, 0.2), v=(0, 0.8), rough=0.2)
    o.location, o.rotation_euler = a, (b - a).to_track_quat("Z", "Y").to_euler()


def lamp(x, y, z0, z1, colour, power):
    """A strip light on a clay stand."""
    tube((x, y, z0), (x, y, z1), 0.035, tuple(0.75 * c + 0.03 for c in colour), power)
    rod((x, y, 0), (x, y, z0), 0.03, grey)


people = {"red": [("red", 0.0, red, turned, lean, 0.0)], "blue": [("blue", 0.0, blue, -turned, lean, 0.45)], "both": [("blue", -1.05, blue, 34, lean, 0.45), ("red", 1.05, red, -34, lean, 0.0)]}[who]
for p in people:
    person(*p)
for x in (-1.9, 1.95) if who != "both" else (-2.6, 2.6):     # flats of the set, leaning
    rod((x, 2.9, 0), (x * 1.04, 2.9, 2.9), 0.05, grey)
    rod((x * 0.6, 2.9, 0), (x * 0.62, 2.9, 2.9), 0.05, grey)
    rod((x * 0.55, 2.9, 2.6), (x * 1.08, 2.9, 2.7), 0.05, grey)
edge = 2.35 if who == "both" else 1.75
lamp(-edge, 2.3, 0.9, 2.75, BLUE, 9) if who != "red" else lamp(1.75, 2.3, 0.9, 2.75, RED, 9)
if who == "both":
    lamp(edge, 2.3, 0.9, 2.75, RED, 9)
elif who == "red":
    lamp(-1.1, 2.4, 0.9, 2.5, (1.0, 0.30, 0.06), 5)
area((-2.6, -1.5, 3.0), (0, 0, 1.6), 0.9, 0.9, (1, 0.93, 0.85), 125)
area((2.8, 0.6, 2.4), (0, 0, 1.6), 0.7, 1.8, RED if who != "blue" else (0.6, 0.7, 1), 60)
area((-2.8, 0.8, 2.4), (0, 0, 1.6), 0.7, 1.8, BLUE, 70)
area((0, 3.6, 4.2), (0, 1.5, 1), 3, 0.6, (0.75, 0.82, 1), 25)
at, to, lens, stop = ((0.0, -6.6, 1.75), (0.0, 0, 1.28), 50, 0.5) if who == "both" else ((0.15 if who == "red" else -0.15, -4.2, 1.85), (0.42 if who == "red" else -0.42, 0, 1.78), 56, 0.45)
co.location = at
co.rotation_euler = (Vector(to) - Vector(at)).to_track_quat("-Z", "Y").to_euler()
cam.lens, cam.dof.use_dof, cam.dof.aperture_fstop = lens, True, stop
cam.dof.focus_distance = (Vector((0, -0.2, 1.8)) - Vector(at)).length



def pane(ink, x, z, wide, y=-1.45, turn=0.0):
    """A thick sheet of glass with round edges. The front is polished, the back is ground, and the ink sits on the front."""
    pic = bpy.data.images.load(ink)
    tall, deep, edge = wide * pic.size[1] / pic.size[0], 0.055, 0.075
    bpy.ops.mesh.primitive_plane_add(size=1)
    o = bpy.context.object
    o.scale = (wide, tall, 1)
    bpy.ops.object.transform_apply(scale=True)
    for name, kind, width, seg in (("corners", "VERTICES", edge, 24), ("edges", "EDGES", 0.018, 6)):
        if kind == "EDGES":
            thick = o.modifiers.new("thick", "SOLIDIFY")
            thick.thickness, thick.offset = deep, 0
        b = o.modifiers.new(name, "BEVEL")
        b.affect, b.width, b.segments, b.limit_method = kind, width, seg, "NONE" if kind == "VERTICES" else "ANGLE"
    bpy.ops.object.shade_smooth_by_angle(angle=np.radians(35))
    m = material("glass", (0.93, 0.96, 0.97), 0.0, trans=1.0, ior=1.47)
    t = m.node_tree
    geo, xyz, side = t.nodes.new("ShaderNodeTexCoord"), t.nodes.new("ShaderNodeSeparateXYZ"), t.nodes.new("ShaderNodeMapRange")
    side.inputs[1].default_value, side.inputs[2].default_value, side.inputs[3].default_value, side.inputs[4].default_value = -deep / 2 + 0.001, -deep / 2 + 0.006, 0.34, 0.015
    t.links.new(geo.outputs["Object"], xyz.inputs[0])
    t.links.new(xyz.outputs[2], side.inputs[0])
    t.links.new(side.outputs[0], t.nodes["Principled BSDF"].inputs["Roughness"])
    o.data.materials.append(m)
    stand = bpy.data.objects.new("pane", None)
    S.collection.objects.link(stand)
    stand.location, stand.rotation_euler = (x, y, z), (np.pi / 2, 0, np.radians(turn))
    o.parent = stand
    bpy.ops.mesh.primitive_plane_add(size=1)
    q = bpy.context.object
    q.scale, q.location, q.parent = (wide, tall, 1), (0, 0, deep / 2 + 0.0015), stand
    m = bpy.data.materials.new("ink")
    m.use_nodes = True
    t = m.node_tree
    t.nodes.clear()
    i, e, c, x2, out = (t.nodes.new("ShaderNode" + n) for n in ("TexImage", "Emission", "BsdfTransparent", "MixShader", "OutputMaterial"))
    i.image, i.interpolation = pic, "Cubic"
    e.inputs[1].default_value = 1.15
    for a, b in ((i.outputs[0], e.inputs[0]), (i.outputs[1], x2.inputs[0]), (c.outputs[0], x2.inputs[1]), (e.outputs[0], x2.inputs[2]), (x2.outputs[0], out.inputs[0])):
        t.links.new(a, b)
    q.data.materials.append(m)
    q.visible_shadow = False
    cam.dof.focus_distance = (Vector((x, y, z)) - Vector(at)).length
    cam.dof.aperture_fstop = 1.4
    area((x - 1.6, y - 1.2, z + 1.5), (x, y, z), 0.25, 1.4, (1, 1, 1), 12)


if os.environ.get("PANE"):
    pane(os.environ["PANE"], *(float(v) for v in os.environ.get("AT", "0.0,1.62,1.75").split(",")), turn=float(os.environ.get("PANETURN", "-7")))


def ease(t, a, b):
    """The way a body gets from one place to another: slow, fast, slow, and a breath too far before it settles."""
    k = np.clip((t - a) / (b - a), 0, 1)
    return k ** 3 * (10 - 15 * k + 6 * k * k) + 0.06 * np.sin(np.pi * np.clip((t - b + 0.1 * (b - a)) / 0.5, 0, 1)) * (t > a)


def play(parts, seconds):
    """`parts` says for everybody where they look, [[second, degrees], ...], and which file they speak from and when.

    The head leads and the shoulders follow late. The voice moves them only a little.
    """
    rate, step = 24, int(os.environ.get("STEP", "1"))

    def sound(file):
        x = np.convolve(np.abs(np.fromfile(file, np.float32)), np.ones(1600) / 1600, "same")
        return x / (x.max() + 1e-6)

    def look(keys, t):
        at = keys[0][1]
        for (_, was), (when, to) in zip(keys, keys[1:]):
            at += (to - was) * ease(t, when, when + 0.45 + abs(to - was) / 90)
        return at

    says = {n: [(when, sound(f)) for when, f in p.get("says", [])] for n, p in parts.items()}

    def loud(n, t):
        return sum(float(x[int((t - w) * 16000)]) for w, x in says[n] if 0 <= (t - w) * 16000 < len(x))

    for f in range(0, int(seconds * rate), step):
        S.render.filepath, t = f"{PIC}/{f:04d}.png", f / rate
        if os.path.exists(S.render.filepath):
            continue
        for n, (name, p) in enumerate(sorted(parts.items())):
            keys, breath = p["look"], np.sin((t + n * 1.3) * 2 * np.pi / 3.4)
            head, body = look(keys, t), look(keys, t - 0.18) * 0.34
            hurry = (look(keys, t + 0.05) - look(keys, t - 0.05)) / 0.1
            bpy.data.objects[name + "-root"].rotation_euler = np.radians((2.4 + 0.45 * breath + 0.6 * loud(name, t - 0.1) + p.get("lean", 0) * ease(t, 0.3, 1.5), 0.012 * hurry, body))
            bpy.data.objects[name + "-neck"].rotation_euler = np.radians((1.0 + 1.8 * loud(name, t) - 0.012 * abs(hurry), 0.03 * (head - body) + 0.6 * breath, head - body))
        bpy.ops.render.render(write_still=True)


if os.environ.get("PLAY"):
    os.makedirs(PIC, exist_ok=True)
    S.render.use_persistent_data = True
    play(json.loads(os.environ["PLAY"]), float(os.environ["SECONDS"]))
else:
    S.render.filepath = PIC
    bpy.ops.render.render(write_still=True)
