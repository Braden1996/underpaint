"""Changes to the Underpaint logo that keep the wobble: marks.py <out folder>"""
import sys, re
import cv2, numpy as np, os, shutil
from fontTools.ttLib.removeOverlaps import removeOverlaps
from fontTools.ttLib import TTFont
from fontTools.varLib.instancer import instantiateVariableFont
from fontTools.pens.svgPathPen import SVGPathPen
from fontTools.pens.recordingPen import DecomposingRecordingPen
ROOT = os.path.abspath(os.path.dirname(os.path.abspath(__file__)) + "/../../../../..")
F = ROOT + "/packages/runtimes/film/fonts/"
K = 3.0                                     # pixels for one unit, drawn at 1000 units an em
mark = re.search(r'd="([^"]+)"', open(ROOT + "/docs/brand/mark-dark.svg").read()).group(1)

def flat(ops, step=24):
    out, cur, pt = [], [], (0, 0)
    for op, a in ops:
        if op == "moveTo": cur = [a[0]]; pt = a[0]
        elif op == "lineTo": cur.append(a[0]); pt = a[0]
        elif op == "curveTo":
            p = [pt, *a]; t = np.linspace(0, 1, step)[1:, None]; p = np.array(p, float)
            cur += list(map(tuple, (1 - t) ** 3 * p[0] + 3 * (1 - t) ** 2 * t * p[1] + 3 * (1 - t) * t * t * p[2] + t ** 3 * p[3])); pt = a[-1]
        elif op == "qCurveTo":
            q = list(a); on = [pt]
            for i in range(len(q) - 1):
                c = q[i]; e = q[i + 1] if i == len(q) - 2 else ((q[i][0] + q[i + 1][0]) / 2, (q[i][1] + q[i + 1][1]) / 2)
                t = np.linspace(0, 1, step)[1:, None]; A, B, C = map(lambda v: np.array(v, float), (pt, c, e))
                cur += list(map(tuple, (1 - t) ** 2 * A + 2 * (1 - t) * t * B + t * t * C)); pt = e
        elif op in ("closePath", "endPath"): out.append(np.array(cur, float))
    return out

def svg_ops(d):
    ops, n = [], None
    for c, args in re.findall(r"([MCZL])([^MCZL]*)", d):
        v = list(map(float, args.split())); p = list(zip(v[::2], v[1::2]))
        if c == "M": ops.append(("moveTo", p[:1]))
        elif c == "C": ops += [("curveTo", p[i:i + 3]) for i in range(0, len(p), 3)]
        elif c == "Z": ops.append(("closePath", ()))
    return ops
MARK = flat(svg_ops(mark))[0]; MARK = (MARK - [58, 456]) * [1, -1]       # stands on the line, 398 wide, 419 high

class Face:
    def __init__(self, file, **axes):
        self.f = TTFont(F + file); self.f = instantiateVariableFont(self.f, axes) if axes else self.f
        if axes: removeOverlaps(self.f, [self.f.getBestCmap()[ord(c)] for c in set("Underpaint")])
        self.g, self.c = self.f.getGlyphSet(), self.f.getBestCmap()
    def word(self, text, size, track=0, hand=0.0, seed=1):
        """Shapes of `text`; `hand` turns and stretches every letter a little, as if each was cut on its own."""
        r, x, out, k = np.random.default_rng(seed), 0, [], size / 1000
        for ch in text:
            g = self.g[self.c[ord(ch)]]; pen = DecomposingRecordingPen(self.g); g.draw(pen); a = np.radians(r.uniform(-2.2, 2.2) * hand); s = 1 + r.uniform(-0.03, 0.035) * hand
            m = np.array([[np.cos(a), -np.sin(a)], [np.sin(a), np.cos(a) * s]])
            for c in flat(pen.value): out.append(((c - [g.width / 2, 0]) @ m.T + [g.width / 2, 0]) * k + [x, 0])
            x += (g.width + track) * k
        return out, x - track * k

def ink(shapes, pad=60, soft=0.0, wob=0.0, seed=4):
    pts = np.concatenate(shapes); lo, hi = pts.min(0) - pad, pts.max(0) + pad; w, h = ((hi - lo) * K).astype(int)
    img = np.zeros((h, w), np.uint8); px = [np.round(((s - lo) * [1, -1] * K + [0, h]) * 16).astype(np.int32) for s in shapes]
    turns = np.zeros((h, w), np.float32)
    for s, p in zip(shapes, px):
        img[:] = 0; cv2.fillPoly(img, [p], 255, cv2.LINE_AA, 4); x, y = s.T
        turns += np.sign(np.sum(x * np.roll(y, -1) - y * np.roll(x, -1))) * (img.astype(np.float32) / 255)
    a = np.clip(np.abs(turns), 0, 1)
    if soft: b = cv2.GaussianBlur(a, (0, 0), soft * K); a = np.clip((b - 0.5) * soft * K * 1.6 + 0.5, 0, 1)
    if wob:
        r = np.random.default_rng(seed); X, Y = np.meshgrid(np.arange(w, dtype=np.float32), np.arange(h, dtype=np.float32))
        n = lambda: sum(cv2.resize(r.standard_normal((max(4, int(h / K / s) + 3), int(w / K / s) + 3)).astype(np.float32), (w, h), interpolation=cv2.INTER_CUBIC) * q for s, q in ((170, 1.0), (75, 0.5)))
        a = cv2.remap(a, X + n() * wob * K, Y + n() * wob * K, cv2.INTER_CUBIC)
    return np.clip(a, 0, 1)

def at(shapes, x=0, y=0, s=1.0): return [c * s + [x, y] for c in shapes]

regular, bold, wide = Face("sg.ttf", wght=520, wdth=112), Face("sg.ttf", wght=700, wdth=112), Face("exp.ttf")
def mark_then(face, text, size, gap, m, track=0, hand=0.0, drop=0, soft=0, wob=0, seed=1):
    w, _ = face.word(text, size, track, hand, seed); left = min(c[:, 0].min() for c in w)
    letters = ink(at([MARK], 0, 0, m) + at(w, 398 * m + gap - left, drop), soft=0) if not (soft or wob) else None
    if letters is not None: return letters
    word = ink(at(w, 398 * m + gap - left, drop) + [np.array([[0, -200], [0.4, -200], [0.4, -199.6]]), np.array([[0, 520], [0.4, 520], [0.4, 520.4]])], soft=soft, wob=wob)
    only = ink(at([MARK], 0, 0, m) + at(w, 398 * m + gap - left, drop) + [np.array([[0, -200], [0.4, -200], [0.4, -199.6]]), np.array([[0, 520], [0.4, 520], [0.4, 520.4]])])
    cut = int((60 + 398 * m + gap / 2) * K); word[:, :cut] = only[:, :cut]; ys, xs = np.where(word > 0.5); p = int(60 * K)
    y0, y1 = max(0, ys[ys > 0].min() - p), ys.max() + p
    return word
A = {
    "a-same-hand": mark_then(regular, "Underpaint", 520, 92, 1.0, hand=0.7, soft=5.0, wob=1.3, seed=5),
    "b-mark-is-the-u": mark_then(bold, "nderpaint", 640, 34, 1.08, track=-6, soft=3.0, wob=0.0),
    "c-mark-is-the-u-by-hand": mark_then(bold, "nderpaint", 640, 34, 1.08, track=-2, hand=0.75, soft=6.5, wob=1.5, seed=9),
    "d-wide-and-heavy": mark_then(wide, "nderpaint", 640, 34, 1.08, track=-4, hand=0.55, soft=6.0, wob=1.2, seed=3),
}
out = sys.argv[1]; rows = []
for name, a in A.items():
    ys, xs = np.where(a > 0.5); ok = (ys > 5) & (ys < a.shape[0] - 5); 
    solid = a.copy(); n, lab, st, _ = cv2.connectedComponentsWithStats((a > 0.5).astype(np.uint8)); 
    for i in range(1, n):
        if st[i, 4] < 60: solid[lab == i] = 0
    n, lab, st, _ = cv2.connectedComponentsWithStats((solid <= 0.5).astype(np.uint8))      # specks where a letter crosses itself
    for i in range(1, n):
        if st[i, 4] < 3000: solid[cv2.dilate((lab == i).astype(np.uint8), np.ones((5, 5))) > 0] = 1
    ys, xs = np.where(solid > 0.3); a = solid[ys.min():ys.max() + 1, xs.min():xs.max() + 1]; cv2.imwrite(f"{out}/{name}.png", (a * 255).astype(np.uint8)); s = 1300 / a.shape[1]
    big = cv2.resize(a, None, fx=s, fy=s, interpolation=cv2.INTER_AREA); small = cv2.resize(a, None, fx=s / 7, fy=s / 7, interpolation=cv2.INTER_AREA)
    row = np.zeros((big.shape[0] + 90, 1700), np.float32); row[45:45 + big.shape[0], 40:1340] = big; row[45:45 + small.shape[0], 1420:1420 + small.shape[1]] = small; rows.append(row)
here = out + "/glass-"
for key in ("c", "d"):
    name = next(n for n in A if n[0] == key); g = cv2.imread(f"{out}/{name}.png", 0); g = cv2.resize(g, (7340, int(g.shape[0] * 7340 / g.shape[1])), interpolation=cv2.INTER_CUBIC)
    os.makedirs(here + key, exist_ok=True); h = 2400; page = np.zeros((h, 7940), np.uint8); y = (h - g.shape[0]) // 2 - 15; page[y:y + g.shape[0], 300:7640] = g; cv2.imwrite(f"{here}{key}/logo8k.png", page)
    D = ROOT + "/packages/runtimes/film/compose/clay/"; [shutil.copy(D + f, here + key) for f in ("icon.py", "form.py", "mark4k.png")]
sheet = np.vstack(rows); cv2.imwrite(f"{out}/sheet.jpg", (14 + sheet * 230).astype(np.uint8))
