"""Type that comes into focus letter by letter, liquid glass, and the code editor.

Places and sizes are in pixels of a picture that is 1920 wide. Times are in seconds.
"""
import functools
import os

import cv2
import numpy as np
from PIL import Image, ImageDraw, ImageFont

from fx import soft, wide
from leap import FONTS, GX, GY, H, K, W

SANS, CODE = (f"{FONTS}/sg.ttf", (500, 100)), (f"{FONTS}/mono.ttf", (400, 87.5))
MARKS = os.path.join(os.path.dirname(os.path.abspath(__file__)), "marks")

# The colours of the brand, as the site has them.
INKS = {
    "text": (244, 244, 242), "soft": (163, 164, 166), "quiet": (112, 114, 120), "red": (242, 100, 91), "green": (95, 205, 140), "amber": (240, 178, 74),
    "keyword": (244, 122, 112), "name": (124, 164, 255), "string": (236, 184, 100), "number": (150, 182, 255), "dark": (14, 15, 17),
}

COME, GO, STEPS = 0.34, 0.20, 8  # a letter comes and goes, in this many steps of focus


@functools.lru_cache(None)
def font(face, size, weight=None):
    path, axes = face
    f = ImageFont.truetype(path, size)
    f.set_variation_by_axes([weight or axes[0], axes[1]])
    return f


class Sheet:
    """What is written on one piece of glass. Every letter has a time at which it comes, and perhaps one at which it goes."""

    def __init__(self, wide_, tall):
        self.w, self.h = int(wide_ * K), int(tall * K)
        self.letters, self.shapes, self.end = [], [], (0, 0)

    def write(self, x, y, runs, when=-9.0, rate=1e6, size=24, face=CODE, gone=None, back=1e6, weight=None):
        """One line. A run is (ink, words). Returns where it ends and when its last letter comes."""
        f, x, n = font(face, max(4, round(size * K)), weight), x * K, 0
        for ink, text in runs:
            for i, c in enumerate(text):
                # Two letters can stand closer than they are wide, so a letter is placed from where it ends.
                self.letters.append((x + f.getlength(text[: i + 1]) - f.getlength(c), y * K, c, f, INKS[ink], when + n / rate, None if gone is None else gone + n / back))
                n += 1
            x += f.getlength(text)
        return x / K, when + n / rate

    def box(self, x, y, w, h, colour, much=1.0, radius=10, line=0.0):
        """A shape under the letters, or only its edge."""
        self.shapes.append(([x * K, y * K, (x + w) * K, (y + h) * K], tuple(int(c * much) for c in INKS[colour]), radius * K, line * K))

    def ink(self, t):
        base = Image.new("RGB", (self.w, self.h))
        d = ImageDraw.Draw(base)
        for at, colour, radius, line in self.shapes:
            if min(at[2] - at[0], at[3] - at[1]) < 1:
                continue
            d.rounded_rectangle(at, radius=radius, fill=None if line else colour, outline=colour if line else None, width=max(1, round(line)))
        layers, draws = [base] + [None] * STEPS, [d] + [None] * STEPS
        for x, y, c, f, colour, when, gone in self.letters:
            u = (t - when) / COME
            if gone is not None and t > gone:
                u = 1 - (t - gone) / GO
            if u <= 0 or c == " ":
                continue
            n = 0 if u >= 1 else STEPS - min(STEPS - 1, int(u * STEPS))
            if layers[n] is None:
                layers[n] = Image.new("RGB", (self.w, self.h))
                draws[n] = ImageDraw.Draw(layers[n])
            draws[n].text((x, y), c, font=f, fill=colour)
        out = np.asarray(layers[0], np.float32) / 255
        for n in range(1, STEPS + 1):
            if layers[n] is not None:
                far = (n - 0.5) / STEPS
                out = out + cv2.GaussianBlur(np.asarray(layers[n], np.float32), (0, 0), 0.3 + 9 * K * far ** 1.4) * ((1 - far) ** 0.8 / 255)
        return out


def line_of_type(img, t, x, y, runs, when, rate, size, gone=None, face=SANS, weight=None, middle=False, glow=0.35):
    """Large type straight on the picture."""
    f = font(face, max(4, round(size * K)), weight)
    long = sum(f.getlength(text) for _, text in runs) / K
    x = (1920 - long) / 2 if middle else x
    edge = 40
    s = Sheet(long + 2 * edge, size * 1.6 + 2 * edge)
    s.write(edge, edge, runs, when, rate, size, face, gone, 90, weight)
    ink = s.ink(t)
    full = np.zeros((H, W, 3), np.float32)
    lay_ink(full, ink, x - edge, y - edge)
    return img + full + glow * wide(full, 14 * K, 3) + 0.6 * glow * wide(full, 50 * K, 8)


def lay_ink(layer, ink, x, y):
    x, y = int(round(x * K)), int(round(y * K))
    h, w = ink.shape[:2]
    x0, y0, x1, y1 = max(0, x), max(0, y), min(W, x + w), min(H, y + h)
    if x1 > x0 and y1 > y0:
        layer[y0:y1, x0:x1] += ink[y0 - y:y1 - y, x0 - x:x1 - x]


# Liquid glass ---------------------------------------------------------------------------------------------------------

COOL, WARM = np.float32([0.30, 0.49, 1.0]), np.float32([1.0, 0.30, 0.25])


def glass(img, x, y, w, h, ink=None, seen=1.0, radius=30, bend=62, dark=0.52, tone=None, sheen=None, frost=9):
    """A thick piece of glass. Its edge bends what is behind it, and the tubes of the studio light its rim, blue on the left, red on the right.

    `tone` is a light of its own round the edge. `sheen`, 0 to 1, is how far a reflection has gone across it.
    """
    if seen <= 0:
        return img
    cx, cy, bw, bh = (x + w / 2) * K, (y + h / 2 + 16 * (1 - seen)) * K, w * K / 2, h * K / 2
    r = min(radius * K, bw, bh)
    px, py = GX * (W - 1) - cx, GY * (H - 1) - cy
    qx, qy = np.abs(px) - bw + r, np.abs(py) - bh + r
    ox, oy = np.maximum(qx, 0), np.maximum(qy, 0)
    out = np.hypot(ox, oy)
    far = out + np.minimum(np.maximum(qx, qy), 0) - r  # below 0 inside the glass
    corner = out > 1e-3
    nx = np.where(corner, ox / np.maximum(out, 1e-3), qx > qy) * np.sign(px)
    ny = np.where(corner, oy / np.maximum(out, 1e-3), qx <= qy) * np.sign(py)
    mask = np.clip(0.5 - far, 0, 1)[..., None]
    rim = np.clip(1 + far / (30 * K), 0, 1) * (far < 1)  # 1 at the edge, 0 where the glass is flat
    push = (rim ** 2.4 * bend * K * (0.4 + 0.6 * seen)).astype(np.float32)
    behind = cv2.GaussianBlur(img, (0, 0), max(0.5, frost * K))
    deep = wide(img, 40 * K, 8)
    seen_through = []
    for n, much in enumerate((0.88, 1.0, 1.12)):  # each colour bends a little differently
        mx, my = GX * (W - 1) - nx * push * much, GY * (H - 1) - ny * push * much
        seen_through.append(cv2.remap(behind[..., n], mx.astype(np.float32), my.astype(np.float32), cv2.INTER_LINEAR, borderMode=cv2.BORDER_REFLECT))
    lens = np.dstack(seen_through)
    flat = (1 - rim)[..., None]
    face = lens * (1 - dark * flat) * (1 - 0.30 * flat) + deep * 0.12 + np.float32([0.020, 0.021, 0.026])
    top = np.clip(1 - (py + bh) / (2 * bh), 0, 1)[..., None]
    face = face + 0.020 * top ** 2
    # Light on the edge: a thin hard line, and a soft band inside it.
    lit = np.clip(-(nx * 0.45 + ny * 0.9), 0, 1) ** 1.5 + 0.45 * np.clip(nx * 0.45 + ny * 0.9, 0, 1) ** 2.5
    thin = np.exp(-(((far + 1.1 * K) / (1.0 * K + 0.25)) ** 2))
    band = rim ** 3
    side = np.clip(px / bw * 0.5 + 0.5, 0, 1)[..., None]
    tube = COOL * np.clip(1 - 2.1 * side, 0, 1) + WARM * np.clip(2.1 * side - 1.1, 0, 1)
    face = face + (thin * (0.16 + 0.95 * lit))[..., None] + (thin * 0.75 + band * 0.20)[..., None] * tube
    if tone is not None:
        face = face + (thin * 0.75 + band * 0.22)[..., None] * np.float32(tone)
    if sheen is not None and 0 < sheen < 1:
        across = (px / bw + 0.55 * py / bh) / 1.55
        at = -1.5 + 3.0 * sheen
        face = face + (np.exp(-(((across - at) / 0.10) ** 2)) + 0.5 * np.exp(-(((across - at + 0.24) / 0.035) ** 2)))[..., None] * 0.075 * (0.4 + rim[..., None] * 2)
    shade = wide(np.roll(mask, int(16 * K), 0), 34 * K, 6)
    shade = (shade[..., None] if shade.ndim == 2 else shade) * 0.55 * seen
    base = img * (1 - shade * (1 - mask))
    if tone is not None:
        halo = wide(mask * np.float32(tone), 60 * K, 8)
        base = base + halo * 0.22 * seen * (1 - mask)
    if ink is not None:
        full = np.zeros((H, W, 3), np.float32)
        lay_ink(full, ink, x, y + 16 * (1 - seen))
        face = face + (full + 0.22 * wide(full, 10 * K, 3)) * mask
    a = mask * seen
    return base * (1 - a) + face * a


def caret(sheet, x, y, size, t, busy=False):
    if busy or int(t * 2.2) % 2 == 0:
        sheet.box(x + 4, y + size * 0.10, max(2.5, size * 0.09), size * 1.1, "red", 1.0, 2)


# The editor -----------------------------------------------------------------------------------------------------------

BAR, FOOT, SIZE, GAP = 62, 66, 23, 40


def editor(t, name, lines, wide_, tall, when, rate=230, lit=None, foot=None, first=1):
    """An editor with one file. Returns its sheet, and the height of each line in it.

    A line is a list of (ink, words). `lit` is the number of a line that has a fault, and how strongly it is lit.
    `foot` is a list of (ink, words, when, gone), the answers of `underpaint check` one after the other.
    """
    s = Sheet(wide_, tall)
    f = font(SANS, round(20 * K))
    s.box(14, 12, f.getlength(name) / K + 40, 38, "text", 0.10, 19)
    s.write(34, 19, [("text", name)], when - 0.1, 90, 20, SANS)
    s.box(0, BAR, wide_, 1.5, "text", 0.10, 0)
    tops = []
    for n, line in enumerate(lines):
        y = BAR + 20 + n * GAP
        tops.append(y)
        if lit and lit[0] == n:
            s.box(0, y - 7, wide_, GAP, "red", 0.17 * lit[1], 0)
            s.box(0, y - 7, 4, GAP, "red", lit[1], 0)
        s.write(26, y + 2, [("quiet", str(first + n))], when + 0.03 * n, 90, SIZE - 3)
        _, when = s.write(74, y, line, when, rate, SIZE)
    if foot is not None:
        y = tall - FOOT
        s.box(0, y, wide_, 1.5, "text", 0.10, 0)
        for ink, text, begin, gone, x, face in foot:
            s.write(x, y + 18, [(ink, text)], begin, 70, 24 if face is SANS else 22, face, gone, 200, 600 if face is SANS else None)
    return s, tops


# Marks ----------------------------------------------------------------------------------------------------------------


@functools.lru_cache(None)
def mark(name, wide_):
    pic = Image.open(f"{MARKS}/{name}.png").convert("RGBA").getchannel("A")
    size = (int(wide_ * K), int(wide_ * K * pic.height / pic.width))
    return np.asarray(pic.resize(size, Image.LANCZOS), np.float32) / 255


@functools.lru_cache(None)
def pieces(name, wide_):
    """The parts of a logo that stand apart: the sign, and then every letter."""
    m = mark(name, wide_)
    full = m.max(0) > 0.02
    edges = np.flatnonzero(np.diff(np.concatenate([[0], full.astype(np.int8), [0]])))
    return m, list(zip(edges[::2], edges[1::2]))


def logo(t, when, wide_, name="logo"):
    """The logo, one part after the other coming into focus. Returns a mask with room round it, and that room."""
    m, parts = pieces(name, wide_)
    room = int(40 * K)
    out = np.zeros((m.shape[0] + 2 * room, m.shape[1] + 2 * room), np.float32)
    for n, (a, b) in enumerate(parts):
        u = soft(t, when + (0.35 + 0.055 * n if n else 0), when + (0.35 + 0.055 * n if n else 0) + 0.7)
        if u <= 0:
            continue
        part = np.zeros((out.shape[0], b - a + 2 * room), np.float32)
        part[room:-room, room:-room] = m[:, a:b]
        if u < 1:
            part = cv2.GaussianBlur(part, (0, 0), 0.2 + 16 * K * (1 - u)) * u
        out[:, a:b + 2 * room] += part
    return np.minimum(out, 1), room
