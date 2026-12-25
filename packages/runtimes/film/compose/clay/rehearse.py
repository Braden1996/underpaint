"""A rehearsal as a set of clay on a table, with Red and Blue in it. rehearse.py <dumps> <out> <width> <samples> [<scene>]

A dump is one file for every frame, with where the camera, the props and the people are. Every second one is drawn, as people who
move clay by hand do it, and each time the clay is a little different. <scene> is `train` or `wall`: who wears which colour.
"""

import glob
import json
import os
import sys

FROM, TO, WIDE, SPP, PLACE = sys.argv[1], sys.argv[2], int(sys.argv[3]), int(sys.argv[4]), (sys.argv[5:] or ["wall"])[0]
HERE = os.path.dirname(os.path.abspath(__file__))
src = open(HERE + "/people.py").read().split("def person(")[0]
sys.argv = ["people.py", "red", "/tmp/none.png", str(WIDE), str(SPP)]
exec(src.replace("os.path.abspath(__file__)", "HERE + '/people.py'"))
from mathutils import Matrix

os.makedirs(TO, exist_ok=True)
S.render.resolution_x, S.render.resolution_y = WIDE, round(WIDE * 804 / 1920)
S.render.use_persistent_data = True
rng = np.random.default_rng(3)
FILES = sorted(glob.glob(FROM + "/*.json"))[:: int(os.environ.get("EACH", "2"))]
frames = [json.load(open(f)) for f in FILES]


def grey(name, tone, tint=(1, 0.985, 0.96)):
    """Clay for the set. Its prints are laid on from six sides, in metres, so that every piece has them in one size."""
    m = material(name, tuple(tone * c for c in tint), 0.6)
    t = m.node_tree
    b = t.nodes["Principled BSDF"]
    co, mp, tex, bump = (t.nodes.new("ShaderNode" + n) for n in ("TexCoord", "Mapping", "TexImage", "Bump"))
    tex.image, tex.projection, tex.projection_blend, tex.interpolation = PRINTS, "BOX", 0.25, "Cubic"
    mp.inputs["Scale"].default_value = (0.42, 0.42, 0.42)
    bump.inputs["Distance"].default_value, bump.inputs["Strength"].default_value = 0.055, 0.9
    ramp = t.nodes.new("ShaderNodeMapRange")
    ramp.inputs[3].default_value, ramp.inputs[4].default_value = 0.62, 1.28
    mix = t.nodes.new("ShaderNodeVectorMath")
    mix.operation = "SCALE"
    mix.inputs[0].default_value = tuple(tone * c for c in tint)
    for a, c in ((co.outputs["Object"], mp.inputs[0]), (mp.outputs[0], tex.inputs[0]), (tex.outputs[0], bump.inputs["Height"]), (bump.outputs[0], b.inputs["Normal"]),
                 (tex.outputs[0], ramp.inputs[0]), (ramp.outputs[0], mix.inputs["Scale"]), (mix.outputs[0], b.inputs["Base Color"])):
        t.links.new(a, c)
    m["map"] = mp.name
    return m


# The prints are wide and soft here: a set is pressed with whole hands.
deep = h - h.mean()
PRINTS = picture("prints", np.clip(0.5 + deep / (7 * deep.std()), 0, 1))
TONES = [grey(f"grey-{i}", v) for i, v in enumerate((0.07, 0.12, 0.19, 0.28, 0.42))]
TAPE = clay("tape", (0.62, 0.03, 0.02))


def tone(prop):
    colour = prop["colour"] or {"sand": "#a8683c", "wood": "#8a6a4a", "metal": "#8a8f94"}.get(prop["material"], "#777777")
    v = np.array([int(colour[i:i + 2], 16) for i in (1, 3, 5)]) @ [0.3, 0.59, 0.11] / 255
    return TONES[int(np.clip(v * 6.2 - 0.6, 0, 4))]


def lump(me, seed, much):
    """No edge that a hand has cut is straight."""
    co = np.empty(len(me.vertices) * 3, np.float32)
    me.vertices.foreach_get("co", co)
    co = co.reshape(-1, 3)
    r = np.random.default_rng(seed)
    push = np.zeros_like(co)
    for size, share in ((1.3, 0.6), (0.45, 0.4)):
        for k in range(3):
            way, at = r.normal(size=(2, 3)) / size * 2, r.uniform(0, 6.28, 2)
            push[:, k] += share * np.sin(co @ way[0] + at[0]) * np.cos(co @ way[1] + at[1])
    me.vertices.foreach_set("co", (co + push * much).ravel())
    me.update()


def make(prop, seed):
    x, y, z = prop["size"]
    small = min(x, y, z)
    shape = prop["shape"]
    if shape == "ball":
        bpy.ops.mesh.primitive_uv_sphere_add(segments=40, ring_count=24, radius=0.5)
    elif shape == "cylinder":
        bpy.ops.mesh.primitive_cylinder_add(vertices=40, radius=0.5, depth=1)
    elif shape == "cone":
        bpy.ops.mesh.primitive_cone_add(vertices=40, radius1=0.5, depth=1)
    else:
        bpy.ops.mesh.primitive_cube_add(size=1)
    o = bpy.context.object
    o.data.transform(Matrix.Diagonal((x, y, z, 1)))
    if shape != "ball" and small > 0.03:
        b = o.modifiers.new("round", "BEVEL")
        b.width, b.segments, b.limit_method = min(0.05, small * 0.3), 3, "ANGLE"
        bpy.ops.object.modifier_apply(modifier="round")
    if max(x, y, z) < 14:
        long = max(x, y, z)
        bpy.ops.object.mode_set(mode="EDIT")
        bpy.ops.mesh.select_all(action="SELECT")
        bpy.ops.mesh.subdivide(number_cuts=int(np.clip(long / 0.4, 1, 7)))
        bpy.ops.object.mode_set(mode="OBJECT")
        lump(o.data, seed, min(0.022, small * 0.09))
    bpy.ops.object.shade_smooth_by_angle(angle=np.radians(40))
    o.data.materials.clear()
    o.data.materials.append(TAPE if prop["id"].startswith("mark") else tone(prop))
    o.name = prop["id"]
    return o


SKIP = ("-brim", "-hat", "seat", "roof-spot", "spot", "asks", "hearth", "lamp-up", "lantern")


def wanted(prop):
    return not any(prop["id"].endswith(s) for s in SKIP) and max(prop["size"]) > 0.05


class Doll:
    """Red or Blue. One piece of clay from the ground to the neck, which bends along the middle of the body, and a head."""

    def __init__(self, who, mat, shift, hat):
        profile = [(0.0, 0.0), (0.0, 0.30), (0.05, 0.37), (0.5, 0.40), (1.15, 0.41), (1.42, 0.37), (1.58, 0.25), (1.655, 0.135), (1.72, 0.115), (1.76, 0.0)]
        self.body = lathe(who + "-body", profile, mat, u=(shift, shift + 1.5), v=(0, 0.95), soft=0.075)
        self.rest = np.empty(len(self.body.data.vertices) * 3, np.float32)
        self.body.data.vertices.foreach_get("co", self.rest)
        self.rest = self.rest.reshape(-1, 3)
        self.head = bpy.data.objects.new(who + "-neck", None)
        S.collection.objects.link(self.head)
        lathe(who + "-head", [(-0.06, 0.0), (-0.05, 0.10), (0.02, 0.135), (0.14, 0.185), (0.30, 0.222), (0.39, 0.212), (0.455, 0.175), (0.50, 0.12), (0.523, 0.06), (0.53, 0.0)], mat, u=(shift + 0.6, shift + 1.4), v=(0.3, 0.75), rough=0.7, parent=self.head, soft=0.07)
        nose = lathe(who + "-nose", [(-0.085, 0.0), (-0.08, 0.03), (-0.03, 0.036), (0.05, 0.024), (0.11, 0.0)], mat, u=(0.1, 0.2), v=(0.1, 0.3), rough=0.25, parent=self.head, soft=0.06)
        nose.location, nose.rotation_euler = (0, -0.212, 0.235), (np.radians(-16), 0, 0)
        if hat:
            felt = TONES[1 if who == "red" else 3]
            brim = lathe(who + "-felt", [(0.0, 0.0), (0.0, 0.42), (0.035, 0.44), (0.05, 0.40), (0.05, 0.22), (0.28, 0.18), (0.31, 0.12), (0.30, 0.0)], felt, rough=0.5, parent=self.head, soft=0.02)
            brim.location, brim.rotation_euler = (0, 0, 0.40), (np.radians(-5), np.radians(4), 0)

    def pose(self, one, saddle=None):
        at = {k: np.array(one[k]) for k in ("crown", "chin", "shoulders", "waist", "thighs", "feet", "chest", "face")}
        if saddle:  # the clay has no legs to bend, so its foot goes down to what it stands on
            top = saddle["centre"][2] + saddle["size"][2] * 0.3
            if 0 < at["feet"][2] - top < 0.5 and np.hypot(*(at["feet"][:2] - saddle["centre"][:2])) < 0.6:
                at["feet"][2] = top
        s = one["height"] / 2.23
        ups = np.array([0.0, 0.85, 1.05, 1.58, 1.76]) * s      # feet, thighs, waist, shoulders, chin
        line = np.stack([at["feet"], at["thighs"], at["waist"], at["shoulders"], at["chin"]])
        front = np.array([at["chest"][0], at["chest"][1], 0.0])
        front /= np.linalg.norm(front) + 1e-6
        z = np.linspace(0, ups[-1], 60)
        mid = np.stack([np.interp(z, ups, line[:, k]) for k in range(3)], -1)
        ker = np.ones(17) / 17
        mid = np.stack([np.convolve(np.pad(mid[:, k], 8, mode="reflect", reflect_type="odd"), ker, "valid") for k in range(3)], -1)
        up = np.gradient(mid, axis=0)
        up /= np.linalg.norm(up, axis=1, keepdims=True) + 1e-9
        side = np.cross(up, front)
        side /= np.linalg.norm(side, axis=1, keepdims=True) + 1e-9
        ahead = np.cross(side, up)
        v = self.rest * s
        on = lambda a: np.stack([np.interp(v[:, 2], z, a[:, k]) for k in range(3)], -1)
        # In the clay the nose is at -y, so the front of the body is there too.
        co_ = on(mid) - on(side) * v[:, :1] - on(ahead) * v[:, 1:2]
        self.body.data.vertices.foreach_set("co", co_.astype(np.float32).ravel())
        self.body.data.update()
        up, face = at["crown"] - at["chin"], at["face"]
        up /= np.linalg.norm(up) + 1e-9
        back = -(face - up * (face @ up))
        back /= np.linalg.norm(back) + 1e-9
        right = np.cross(back, up)
        m = np.eye(4)
        m[:3, 0], m[:3, 1], m[:3, 2], m[:3, 3] = right * s, back * s, up * s, mid[-1] - up * 0.06 * s
        self.head.matrix_world = Matrix(m)


red, blue = clay("red", (0.72, 0.035, 0.022)), clay("blue", (0.022, 0.085, 0.62))
hats = SADDLE = PLACE == "train"
dolls = {"red": Doll("red", blue if hats else red, 0.45 if hats else 0.0, hats), "blue": Doll("blue", red if hats else blue, 0.0 if hats else 0.45, hats)}
things = {p["id"]: make(p, i) for i, p in enumerate(frames[0]["props"]) if wanted(p)}

# The ground, and light: a warm lamp low on one side, and the red and blue tubes of the studio far behind.
bpy.ops.mesh.primitive_plane_add(size=400)
floor = bpy.context.object
floor.data.materials.append(TONES[2])
W.node_tree.nodes["Background"].inputs[0].default_value = (0.052, 0.054, 0.062, 1)
W.node_tree.nodes["Background"].inputs[1].default_value = 1.0


def sun(name, turn, colour, power, soft):
    lamp = bpy.data.lights.new(name, "SUN")
    lamp.energy, lamp.color, lamp.angle = power, colour, np.radians(soft)
    o = bpy.data.objects.new(name, lamp)
    o.rotation_euler = [np.radians(v) for v in turn]
    S.collection.objects.link(o)


key = {"train": (60, 0, -40), "wall": (52, 0, -42)}[PLACE]
sun("key", key, (1.0, 0.91, 0.80), 6.0, 4)
sun("red", (74, 0, key[2] + 150), (1.0, 0.16, 0.10), 1.5, 12)
sun("blue", (72, 0, key[2] - 120), (0.12, 0.28, 1.0), 2.0, 12)
cam.dof.use_dof = True

for n, (file, now) in enumerate(zip(FILES, frames)):
    S.render.filepath = f"{TO}/{os.path.basename(file)[:-5]}.png"
    if os.path.exists(S.render.filepath):
        continue
    for p in now["props"]:
        if p["id"] in things:
            m = np.eye(4)
            m[:3, :3], m[:3, 3] = np.array(p["axes"]).T, p["centre"]
            things[p["id"]].matrix_world = Matrix(m)
    for one in now["people"]:
        dolls[one["id"]].pose(one, SADDLE and one["id"] == "red" and next(p for p in now["props"] if p["id"] == "horse-saddle"))
        t = (red if (one["id"] == "red") != hats else blue).node_tree
    for m in TONES:     # a hand has been on it since the last picture
        m.node_tree.nodes[m["map"]].inputs["Location"].default_value = tuple(0.012 * np.random.default_rng(n % 5).normal(size=3))
    m = np.eye(4)
    m[:3, 0], m[:3, 1], m[:3, 2], m[:3, 3] = now["right"], now["up"], -np.array(now["ahead"]), now["eye"]
    co.matrix_world = Matrix(m)
    cam.lens, cam.sensor_width = now["lens"], 36
    who = {"train": "red"}.get(PLACE, "red")
    to = np.array(next(o for o in now["people"] if o["id"] == who)["shoulders"]) - now["eye"]
    cam.dof.focus_distance, cam.dof.aperture_fstop = float(to @ now["ahead"]), 0.16
    bpy.ops.render.render(write_still=True)
