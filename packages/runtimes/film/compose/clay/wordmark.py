"""The Underpaint wordmark: the mark is the U, and the other letters are cut by hand.

wordmark.py [out folder] writes logo-dark.svg and logo-light.svg, and logo8k.png for the clay and the glass.
The mark comes from docs/brand/mark-dark.svg and is used as it is. Needs opencv-python-headless, fonttools, skia-pathops and potracer.
"""
import os
import re
import sys

import cv2
import numpy as np
import potrace
from fontTools.ttLib.removeOverlaps import removeOverlaps
from fontTools.ttLib import TTFont
from fontTools.varLib.instancer import instantiateVariableFont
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
    def letters(self, text, size, hand, seed):
        """The outlines of every letter; `hand` turns and stretches each a little, as if it was cut on its own."""
        r, k = np.random.default_rng(seed), size / 1000
        for ch in text:
            g = self.g[self.c[ord(ch)]]
            pen = DecomposingRecordingPen(self.g)
            g.draw(pen)
            a, s = np.radians(r.uniform(-2.2, 2.2) * hand), 1 + r.uniform(-0.03, 0.035) * hand
            m = np.array([[np.cos(a), -np.sin(a)], [np.sin(a), np.cos(a) * s]])
            yield [((c - [g.width / 2, 0]) @ m.T + [g.width / 2, 0]) * k for c in flat(pen.value)]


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


SIZE, SCALE = 640, 1.08                     # of the letters, and of the mark beside them
# The space before each letter: two straight sides need the most, two round ones the least.
GAPS = (50, 42, 40, 43, 40, 33, 50, 52, 36)
# How far the slit is filled where a bowl meets a stem. "e" and "a" need their openings.
FILL = (26, 26, 0, 26, 26, 10, 0, 26, 0)


def word(seed=9, hand=0.75):
    x, out = 398 * SCALE, []
    for i, shapes in enumerate(Face("sg.ttf", wght=700, wdth=112).letters("nderpaint", SIZE, hand, seed)):
        pts = np.concatenate(shapes)
        out.append([c + [x + GAPS[i] - pts[:, 0].min(), 0] for c in shapes])
        x += GAPS[i] + np.ptp(pts[:, 0])
    return out


def cut(shapes):
    """The letters as a picture: knife-soft corners, filled slits, and edges that wander a little."""
    size = ((hi - lo) * K).astype(int)
    a = np.zeros(size[::-1], np.float32)
    for one, fill in zip(shapes, FILL):
        low, high = np.concatenate(one).min(0) - 60, np.concatenate(one).max(0) + 60
        b = ink(one, soft=6.5).astype(np.float32)
        if fill:
            r = int(fill * K)
            b = cv2.morphologyEx(b, cv2.MORPH_CLOSE, cv2.getStructuringElement(cv2.MORPH_ELLIPSE, (2 * r + 1, 2 * r + 1)))
        b = np.clip((cv2.GaussianBlur(b, (0, 0), 5 * K) - 0.5) * 5 * K * 1.6 + 0.5, 0, 1)
        x, y = int((low[0] - lo[0]) * K), int((hi[1] - high[1]) * K)
        h, w = np.minimum(b.shape, (a.shape[0] - y, a.shape[1] - x))
        a[y:y + h, x:x + w] = np.maximum(a[y:y + h, x:x + w], b[:h, :w])
    h, w = a.shape
    g = np.random.default_rng(4)
    X, Y = np.meshgrid(np.arange(w, dtype=np.float32), np.arange(h, dtype=np.float32))
    wander = lambda: sum(cv2.resize(g.standard_normal((int(h / K / s) + 4, int(w / K / s) + 4)).astype(np.float32), (w, h), interpolation=cv2.INTER_CUBIC) * q for s, q in ((170, 1.0), (75, 0.25)))
    return cv2.remap(a, X + wander() * 1.5 * K, Y + wander() * 1.5 * K, cv2.INTER_CUBIC)


letters = word()
every = np.concatenate([c for one in letters for c in one])
lo, hi = every.min(0) - 60, every.max(0) + 60
a = cut(letters)

T = 1 / SCALE                               # back to the units of the mark, which stands on 456 and starts at 58
put = lambda p: f"{(p.x / K + lo[0]) * T + 58:.1f} {456 - (hi[1] - p.y / K) * T:.1f}"
path = ""
for c in potrace.Bitmap(a <= 0.5).trace(turdsize=3000, alphamax=1.15, opttolerance=0.9):
    path += "M" + put(c.start_point)
    for s in c.segments:
        path += f"L{put(s.c)}L{put(s.end_point)}" if s.is_corner else f"C{put(s.c1)} {put(s.c2)} {put(s.end_point)}"
    path += "Z"
right = int(np.ceil(every[:, 0].max() * T + 58 + 58))
out = sys.argv[1] if len(sys.argv) > 1 else ROOT + "/docs/brand"
for name, colour in (("dark", "#F4F1EA"), ("light", "#17181A")):
    with open(f"{out}/logo-{name}.svg", "w") as f:
        f.write(f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {right} 600" role="img" aria-label="Underpaint"><path fill="{colour}" d="{mark}{path}"/></svg>\n')
print(right, len(path))

# The same shapes as one large picture, 7,340 pixels wide with a margin, which form.py makes solid.
wide_ = every[:, 0].max()
s = 7340 / (wide_ * K)
base = cv2.resize(np.pad(a, ((0, 0), (int(lo[0] * K), 0))), None, fx=s, fy=s, interpolation=cv2.INTER_AREA)
sign = (MARK * SCALE * [1, -1] + [0, hi[1]]) * K * s
cv2.fillPoly(base, [np.round(sign * 16).astype(np.int32)], 1.0, cv2.LINE_AA, 4)
ys = np.where(base.max(1) > 0.5)[0]
page = np.zeros((2400, 7940), np.uint8)
y = (2400 - np.ptp(ys)) // 2 - 15
page[y:y + np.ptp(ys) + 1, 300:7640] = (np.clip(base, 0, 1) * 255)[ys[0]:ys[-1] + 1, :7340]
cv2.imwrite(os.path.join(sys.argv[1] if len(sys.argv) > 1 else os.path.dirname(os.path.abspath(__file__)), "logo8k.png"), page)
