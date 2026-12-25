"""The film. cut.py <layers> <stills> <fonts> <out.mp4 or folder> [<width>] [<from> <to>] | [@ <second>...]

<stills> holds leap0.png, the finished picture of the jump. The takes are layers too: take-train, take-ship, take-hotel,
take-sub and take-house, as numbered frames.
"""
import functools
import sys

import cv2
import numpy as np

STILLS = sys.argv[2]
sys.argv[2] = f"{STILLS}/leap0.png"

import leap  # noqa: E402
from fx import BLUE, HOT, RED, bloom, finish, glow_line, neon, smoke, soft, step, streak, wide  # noqa: E402
from leap import FPS, GX, GY, H, K, W, light, read, stage, wall_of_light  # noqa: E402
from panel import CODE as MONO  # noqa: E402
from panel import SANS, Sheet, caret, editor, glass, lay_ink, line_of_type, logo, mark  # noqa: E402

CHECK, TRAIN = 2.2, 1.3  # the check and the train each stay this much longer than their place in CUTS
MORE = CHECK + TRAIN
END = 101.6 + MORE
TITLE = 92.4
def clay(name, index):
    """The guide in a darker room. Red and Blue give off a little light. Their colour says who they are."""
    count = LONG.get(name)
    img = light(name, min(max(0, index), count - 1) if count else index)
    r, g, b = img[..., 0], img[..., 1], img[..., 2]
    out = img ** 1.75 * np.float32([0.60, 0.63, 0.69])
    glow = np.zeros_like(out)
    for much, colour in ((step(r - 1.5 * np.maximum(g, b), 0.02, 0.10), RED), (step(b - 1.35 * np.maximum(r, g * 0.95), 0.02, 0.10), BLUE)):
        m = much[..., None]
        out = out * (1 - m) + (img ** 1.05) * 1.12 * m
        glow += colour * m
    return out + 0.55 * wide(glow, 16 * K, 3) + 0.5 * wide(glow, 60 * K, 8)


LONG = {"fail": 110, "run-clay": 144, "wall-clay": 72, "wrong-0": 100, "wrong-1": 31, "wrong-2": 31, "wrong-3": 31, "wrong-4": 31, "clay": 96}


def detailed(name, index):
    img = np.clip(light(name, index) * 1.06 - 0.02, 0, 1) ** 1.12
    return img + 0.22 * wide(np.maximum(img - 0.5, 0), 40 * K, 8)


def zoom(img, size, x=0.5, y=0.5, roll=0.0):
    """Looks at a part of the picture. `size` 0.5 is twice as near."""
    c, s = np.cos(roll) / size, np.sin(roll) / size
    m = np.float32([[c, -s, W / 2 - (c * x * W - s * y * H)], [s, c, H / 2 - (s * x * W + c * y * H)]])
    return cv2.warpAffine(img, m, (W, H), flags=cv2.INTER_CUBIC, borderMode=cv2.BORDER_REFLECT)


def shake(img, since, much=14.0):
    """What a blow does to a camera."""
    if since < 0 or since > 0.9:
        return img
    a = much * K * np.exp(-since * 6)
    return zoom(img, 0.975, 0.5 + a * np.sin(since * 71) / W, 0.5 + a * np.sin(since * 53 + 1) / H, 0.004 * np.exp(-since * 5) * np.sin(since * 43))


TAKES = {"train": 96, "ship": 96, "hotel": 96, "sub": 96, "house": 168}


def take(name, seconds):
    """What the video model sent back."""
    return light(f"take-{name}", min(TAKES[name] - 1, max(0, int(seconds * FPS + 1e-3))))


# Words and panels -----------------------------------------------------------------------------------------------------


def big(img, t, a, b, first, second=""):
    """One or two lines of large type, low on the left, that come into focus."""
    if not a <= t <= b + 0.3:
        return img
    shade = np.exp(-(((GX - 0.1) / 0.5) ** 2 + ((GY - 0.9) / 0.32) ** 2))[..., None] * 0.6 * soft(t, a, a + 0.3) * (1 - soft(t, b - 0.1, b + 0.2))
    img = img * (1 - shade)
    img = line_of_type(img, t, 86, 588, [("text", first)], a, 60, 64, b - 0.25, weight=600)
    return line_of_type(img, t, 86, 658, [("amber", second)], a + 0.35, 60, 64, b - 0.25, weight=600) if second else img


@functools.lru_cache(2)
def still_of(clock):
    return stage(8.0 + clock, clock)


def away(clock, u, dark=0.62):
    """The studio with the focus gone to what is near. `u` is how far it has gone."""
    img = still_of(clock)
    far = wide(img, (0.5 + 26 * u) * K, 1 if u < 0.15 else 2 if u < 0.5 else 4)
    return far * (1 - (1 - dark) * u)


PROMPT = "A sheriff leaps from a galloping horse onto a moving train. Dawn."
TOWER = [("keyword", "const "), ("text", "tower = "), ("name", "prop"), ("text", "("), ("string", '"water-tower"'), ("text", ", { at: ["), ("number", "38.6, -2.55"), ("text", "] });")]
SCENE = [
    [("keyword", "const "), ("text", "red = "), ("name", "actor"), ("text", "("), ("string", '"red"'), ("text", ", { on: "), ("string", '"horse"'), ("text", " });")],
    [("keyword", "const "), ("text", "train = "), ("name", "prop"), ("text", "("), ("string", '"train"'), ("text", ", { size: ["), ("number", "11, 2.7, 0.3"), ("text", "] });")],
    TOWER,
    [],
    [("text", "red")],
    [("text", "  ."), ("name", "act"), ("text", "("), ("string", '"stands up on the back of the horse"'), ("text", ")")],
    [("text", "  ."), ("name", "act"), ("text", "("), ("string", '"throws everything into the jump"'), ("text", ");")],
]


def prompt_box(img, t, text, begin, rate, seen, label, y=352, size=30, gone=None):
    """The box that you tell your agent things in."""
    if seen <= 0:
        return img
    s = Sheet(1400, 124)
    s.box(1400 - 92, 26, 72, 72, "text", 0.92, 36)
    s.write(1400 - 73, 34, [("dark", "\u2191")], size=46, face=SANS, weight=600)
    s.write(44, 40, [("text", text)], begin, rate, 32, SANS, weight=450)
    probe = Sheet(1400, 124)
    x, _ = probe.write(44, 40, [("text", text[:max(0, int((t - begin) * rate))])], size=32, face=SANS, weight=450)
    caret(s, x, 40, 34, t, 0 < (t - begin) * rate < len(text))
    img = glass(img, 260, y, 1400, 124, s.ink(t), seen, radius=62, bend=80, sheen=(t - begin + 0.5) / 1.6)
    return line_of_type(img, t, 300, y - 34 - size * 1.35, [("text", label)], begin - 0.55, 60, size, gone, weight=520, middle=size > 40)


def finding(sheet, y, rule, where, message, fix, when, rate=190, gone=None):
    """What a check says, under the line that it is about."""
    sheet.write(74, y, [("red", rule), ("text", "  " + where)], when, rate, 29, SANS, gone, 400, 600)
    sheet.write(74, y + 42, [("text", message)], when + 0.10, rate, 25, SANS, gone, 400, 430)
    sheet.write(74, y + 76, [("soft", fix)], when + 0.25, rate, 25, SANS, gone, 400, 430)


def tally(count, when, done):
    """The foot of the editor: the command, then what it found, then that there is nothing left."""
    return [("soft", "underpaint check", when - 0.35, None, 26, MONO), ("red", count, when, done - 0.1, 300, SANS), ("green", "0 errors", done, None, 300, SANS)]


def room(t):
    """The dark that the small pictures hang in."""
    img = np.zeros((H, W, 3), np.float32)
    img += np.exp(-(((GX - 0.2) / 0.36) ** 2 + ((GY - 0.7) / 0.6) ** 2))[..., None] * RED * 0.10
    img += np.exp(-(((GX - 0.85) / 0.36) ** 2 + ((GY - 0.3) / 0.6) ** 2))[..., None] * BLUE * 0.10
    return img * (0.35 + 1.1 * smoke(W, H, t))[..., None]


def centre(name, index):
    """Where Red is in a guide, from 0 to 1."""
    img = light(name, index)
    ys, xs = np.nonzero(img[..., 0] - 1.5 * np.maximum(img[..., 1], img[..., 2]) > 0.08)
    return float(np.median(xs)) / W, float(np.median(ys)) / H


def ring(img, t, x, y, begin, size=92):
    """Marks a place that a check points at."""
    u = soft(t, begin, begin + 0.35)
    if u <= 0:
        return img
    line = np.zeros((H, W, 3), np.float32)
    a = np.linspace(0, 2 * np.pi, 90)
    r = size * K * (2.2 - 1.2 * u)
    beat = 0.75 + 0.25 * np.cos((t - begin) * 9)
    glow_line(line, np.stack([x * W + r * np.cos(a), y * H + r * np.sin(a)], 1).astype(np.float32), RED * u * beat * 1.2, 3.5 * K, closed=True)
    return neon(img, line, 0.6)


# The three stunts -----------------------------------------------------------------------------------------------------


def write(t):
    """8.3 to 22.1: words become code, code becomes a run in grey, the run goes wrong, and the check says why."""
    f = int((t - 10.94) * FPS + 1e-3)  # the hit is at 14.4
    if t > 15.4:  # back to the moment that the check is about
        f = 19 + round(min(f - 19, 109) + (HITS - min(f - 19, 109)) * soft(t, 15.4, 16.15))
    shot = clay("fail", f - 19) if f >= 19 else clay("clay", max(0, f))
    img = away(8.29, soft(t, 8.3, 8.9)) if t < 12.2 else shot
    grow, seen = soft(t, 11.2, 12.2), soft(t, 10.5, 11.0)
    if 0 < seen and t < 12.2:
        x, y, w = 1060 * (1 - grow), 276 * (1 - grow), 780 + (1920 - 780) * grow
        if grow < 0.9:
            img = glass(img, x - 14, y - 14, w + 28, w * H / W + 28, None, seen, radius=34, bend=50, sheen=(t - 10.5) / 1.1)
        s = w / 1920
        m = np.float32([[s, 0, x * K], [0, s, y * K]])
        small = cv2.warpAffine(shot, m, (W, H), flags=cv2.INTER_AREA)
        px, py, r = np.abs(GX * W - (x * K + s * W / 2)) - s * W / 2, np.abs(GY * H - (y * K + s * H / 2)) - s * H / 2, 20 * K * (1 - grow)
        far = np.hypot(np.maximum(px + r, 0), np.maximum(py + r, 0)) + np.minimum(np.maximum(px, py) + r, 0) - r
        mask = np.clip(0.5 - far, 0, 1)[..., None] * seen
        img = img * (1 - mask) + small * mask
    if t < 12.0:
        up, out = soft(t, 9.75, 10.25), 1 - soft(t, 11.2, 11.7)
        img = prompt_box(img, t, PROMPT, 8.6, 60, soft(t, 8.3, 8.7) * out, "Tell your agent the shot", 352 - 246 * up, gone=11.1)
        if t > 9.95:
            s, _ = editor(t, "train.ts", SCENE, 940, 400, 10.1, 260)
            img = glass(img, 80, 262, 940, 400, s.ink(t), soft(t, 9.95, 10.35) * out, sheen=(t - 9.95) / 1.5)
    hit = t - 14.4
    if 0 <= hit < 0.9:
        img = shake(img, hit, 26) * (1 + 0.9 * np.exp(-hit * 16))
        img = img + np.exp(-(((GY - 0.5) / 0.9) ** 2))[..., None] * RED * 0.5 * np.exp(-hit * 7)
    if t > 15.4:
        img = checked(img, t)
    return bloom(img, 0.35, 0.72)


FIXED = 19.55
HITS = 65  # the picture in which Red is inside the tower


def checked(img, t):
    """15.4 to 22.1: `underpaint check` finds the fault, one line goes, and there is no fault any more."""
    x, y = centre("fail", HITS)
    good = soft(t, FIXED + 0.35, FIXED + 0.75)
    if good > 0:
        img = img * (1 - good) + clay("clay", int(FPS + max(0, t - FIXED - 0.5) * 10)) * good
    img = img * (1 - 0.42 * soft(t, 15.4, 15.8) * (1 - 0.6 * good))
    go = (t - 15.45) / 0.55  # the check goes over the whole picture
    if go < 1.1:
        line = np.exp(-(((GX - go) / 0.012) ** 2)) + 0.35 * np.exp(-np.maximum(go - GX, 0) / 0.09) * (GX < go)
        img = img + line[..., None] * np.float32([1.0, 0.42, 0.34]) * 0.55 * (1 - soft(go, 0.8, 1.1))
    if good < 1:
        img = ring(img, t, x, y, 16.1) * (1 - good) + img * good
    out = 1 - soft(t, 21.7, 22.05)
    going = soft(t, FIXED + 0.05, FIXED + 0.45)  # the line and its note close
    tall = 430 - 186 * going
    s, tops = editor(t, "train.ts", SCENE[:2], 960, tall, 15.0, 400, foot=tally("1 error", 16.55, FIXED + 0.45))
    lit = soft(t, 16.35, 16.6) * (1 - soft(t, FIXED - 0.1, FIXED + 0.1))
    at = tops[1] + 40
    s.box(0, at - 7, 960, 40, "red", 0.20 * lit, 0)
    s.box(0, at - 7, 4, 40, "red", lit, 0)
    s.write(26, at + 2, [("quiet", "3")], 15.2, 90, 20, gone=FIXED)
    s.write(74, at, TOWER, 15.3, 300, 23, gone=FIXED, back=240)
    finding(s, at + 50, "Error.", "Red, at 3.5 seconds", "The body of red is 0.20 m inside \"water-tower\"", "Fix: move \"water-tower\"", 16.6, gone=FIXED - 0.05)
    tone = np.float32([0.95, 0.25, 0.20]) * lit + np.float32([0.25, 0.85, 0.50]) * soft(t, FIXED + 0.4, FIXED + 0.7)
    img = glass(img, 890, 96, 960, tall, s.ink(t), soft(t, 15.6, 15.95) * out, tone=tone, sheen=(t - 15.6) / 1.4 if t < 18 else (t - FIXED - 0.4) / 1.2)
    img = big(img, t, 17.2, 19.4, "Underpaint checks the shot", "before you pay to film it.")
    return big(img, t, FIXED + 0.75, 21.95, "Fix it. Go again.")


def train(t):
    """19.9 to 32: the same jump, right this time, in all three versions."""
    u = t - 13.0
    if u < leap.FREEZE:
        clock = u - leap.TRAIN
        clock = 1.0 + clock if clock < 2.7 else 3.7 + 0.25 * soft(clock, 2.58, 3.2)
        i = min(int(leap.HOLD * FPS), int(clock * FPS + 1e-3))
        go = (u - (leap.TRAIN + 1.25)) / 1.05
        img = leap.grey(i) if go <= 0 else leap.plan(i) if go >= 1.02 else leap.beam(u, i, go)
        img = bloom(img, 0.35, 0.72)
    elif u < leap.FILM:
        img = leap.stack(u)
    else:
        img = take("train", u - leap.FILM)
        first = 1 - soft(u, leap.FILM, leap.FILM + 0.25)
        img = img * (1 - first) + leap.kept()["film"] * first if first else img
        img = streak(bloom(img, 0.30, 0.75), 0.18, (1.0, 0.7, 0.4))
    return big(img, t, 30.7, 32.0 + TRAIN, "Get it wrong for free.", "Then film it once.")


WORLDS = [("ship", "A ship."), ("hotel", "A hotel."), ("sub", "A submarine.")]
SLAMS = (38.2, 39.6, 41.1, 42.8)


RUN = 0.4  # the second of the run at which the takes begin
FROM = 0.5  # the second of a take at which we come in


def world(n, seconds):
    return streak(bloom(take(WORLDS[n][0], seconds), 0.34, 0.75), 0.16, (1.0, 0.7, 0.4))


@functools.lru_cache(None)
def runner(index):
    """Where Blue is across the picture, from 0 to 1."""
    near = []
    for i in range(max(0, index - 5), min(143, index + 5) + 1, 5):
        near.append(float(np.median(np.nonzero(read("run-aov", i)[..., 0] == 251)[1])) / W)
    return sum(near) / len(near)


def corridor(t):
    """33.4 to 45.4: one run, and every film that it can be."""
    if t < 38.0:
        i = int((t - 33.4) * FPS + 1e-3)
        go = (t - 34.25) / 0.95
        a, b = clay("run-clay", i), detailed("run", i)
        img = a if go <= 0 else b if go >= 1.02 else wall_of_light(t, go, a, b, read("run-aov", i))
        return bloom(shake(img, (t * 1.7) % 0.6 + 0.1, 5), 0.35, 0.72)
    if t < SLAMS[0]:
        return bloom(clay("run-clay", int((RUN + FROM - 0.2 + t - 38.0) * FPS + 1e-3)), 0.35, 0.72)
    if t < SLAMS[3]:
        n = sum(t >= s for s in SLAMS) - 1
        since, long = t - SLAMS[n], SLAMS[n + 1] - SLAMS[n]
        if since > long - 0.13:  # back to the same grey run between two films
            return bloom(clay("run-clay", int((RUN + FROM) * FPS)), 0.35, 0.72)
        img = world(n, FROM + since)
        img = shake(img, since, 22) * (1 + 1.1 * np.exp(-since * 15))
        return big(img, t, SLAMS[n], SLAMS[n + 1] - 0.1, WORLDS[n][1])
    # All of them at once, side by side: the same step in every one.
    u = t - SLAMS[3]
    now = 1.15 + u
    index = int((RUN + now) * FPS + 1e-3)
    pictures = [clay("run-clay", index)] + [world(n, now) for n in range(3)]
    lean = GX + 0.07 * (GY - 0.5)
    # Every strip is cut round the same runner, so that the same step stands four times in a row.
    place = [np.float32([[1, 0, ((n + 0.5) / 4 - runner(index)) * W], [0, 1, 0]]) for n in range(4)]
    pictures = [cv2.warpAffine(p, m, (W, H), flags=cv2.INTER_LINEAR, borderMode=cv2.BORDER_REFLECT) for p, m in zip(pictures, place)]
    img, lines = pictures[0], np.zeros((H, W, 3), np.float32)
    for n in range(3):
        edge = 0.25 * (n + 1) + (1 - soft(u, 0.06 * n, 0.42 + 0.06 * n)) * (1.1 - 0.25 * n)
        mask = step(lean - edge, -0.0006, 0.0006)[..., None]
        img = img * (1 - mask) + pictures[n + 1] * mask
        x0, x1 = (edge + 0.035) * W, (edge - 0.035) * W
        glow_line(lines, np.float32([[x0, 0], [x1, H]]), HOT if n else RED, 2.4 * K)
    img = neon(img, lines, 0.6)
    return big(img, t, 43.75, 45.4, "One move.", "Any film you like.")


def wrong(t):
    """48.6 to 57.3: the wall, the window, the wrong mark. Then nothing."""
    if t >= 55.29:
        return np.zeros((H, W, 3), np.float32)
    clock = (t - 48.6) / 5.05 * 2.3 if t < 53.65 else 2.3 + t - 53.65
    img = clay("wrong-0", int(clock * FPS + 1e-3))
    a, b, c = soft(t, 50.55, 51.35), soft(t, 52.35, 53.15), soft(t, 53.85, 54.6)
    size = 1.0 - 0.03 * (t - 48.6) / 2 * (1 - a)
    x, y = 0.5, 0.5
    size, x, y = size + (0.50 - size) * a, x, y + (0.27 - y) * a
    size, x, y = size + (0.46 - size) * b, x + (0.555 - x) * b, y + (0.76 - y) * b
    size, x, y = size + (1.0 - size) * c, x + (0.5 - x) * c, y + (0.5 - y) * c
    img = zoom(img, size, x, y) * (1 - 0.12 * soft(t, 52.35, 54.6))
    return bloom(shake(img, t - 55.2, 40), 0.35, 0.72)


CELLS = [("wrong-0", 92), ("wrong-1", 23), ("fail", 64), ("wrong-2", 23), ("wrong-3", 23), ("wrong-4", 23)]


def morning(t):
    """61.6 to 64.6: every way in which it went wrong."""
    u = t - 61.6
    img = room(t)
    gap, w = 14 * K, (W - 14 * K * 4) / 3
    h = w * H / W
    top = (H - 2 * h - gap) / 2 - 34 * K
    hits = 0
    for n, (name, land) in enumerate(CELLS):
        begin = 0.30 * n
        if u < begin:
            break
        beat = (u - begin) - 0.42
        again = beat % 1.15 if beat > 0 else beat
        hits += int(beat // 1.15) + 1 if beat > 0 else 0
        f = land + int((again if again < 0.55 else again - 1.15) * FPS)
        cell = clay(name, f)
        x, y = gap + (n % 3) * (w + gap), top + (n // 3) * (h + gap)
        pop = soft(u, begin, begin + 0.18)
        s = (0.86 + 0.14 * pop) * w / W
        m = np.float32([[s, 0, x + w / 2 - s * W / 2], [0, s, y + h / 2 - s * H / 2 + (4 * K * np.exp(-again * 9) * np.sin(again * 60) if again > 0 else 0)]])
        flash = 1 + 1.3 * np.exp(-max(0, again) * 12) * (again >= 0)
        seen = cv2.warpAffine(cell * flash, m, (W, H), flags=cv2.INTER_AREA)
        mask = cv2.warpAffine(np.ones((H, W), np.float32), m, (W, H))[..., None] * pop
        img = img * (1 - mask) + seen * mask
    y = (top + 2 * h) / K + 28
    img = line_of_type(img, t, 16, y, [("text", f"Tries so far: {hits * 3 + 1}")], 61.6, 60, 36, weight=600)
    return bloom(line_of_type(img, t, 1610, y, [("amber", "Credits spent: 0")], 61.7, 60, 36, weight=600), 0.35, 0.72)


def right(t):
    """64.6 to 72.6: one number changes, and the wall falls round her."""
    if t < 67.0:
        move = soft(t, 65.85, 66.25)
        a, b = clay("wrong-0", 0), clay("wall-clay", 0)
        img = a * (1 - move) + b * move if 0 < move < 1 else b if move >= 1 else a
        img = zoom(img, 0.92 - 0.05 * (t - 64.6), 0.5, 0.56)
        ends = 1 - soft(t, 66.7, 66.95)
        note = 1 - soft(t, 65.85, 66.15)
        tall = 196 + 140 * note
        head = [("keyword", "const "), ("text", "red = "), ("name", "actor"), ("text", "("), ("string", '"red"'), ("text", ", { at: [")]
        s, tops = editor(t, "house.ts", [head], 860, tall, 64.3, 400, lit=(0, soft(t, 64.75, 64.95) * note), foot=tally("2 errors", 64.8, 66.05), first=47)
        x, _ = s.write(74, tops[0], head, size=23, when=1e9)
        after, _ = s.write(x, tops[0], [("red", "1.45")], 64.4, 400, 23, gone=65.75)
        s.write(x, tops[0], [("green", "0")], 65.85, 90, 23)
        tail = [("number", ", -3.9"), ("text", "] });")]
        s.write(after, tops[0], tail, 64.45, 400, 23, gone=65.75, back=400)
        s.write(x + 15, tops[0], tail, 65.9, 200, 23)
        finding(s, tops[0] + 48, "Error.", "Red, at 3.8 seconds", "The body of red is 0.12 m inside \"front-mid-a\"", "Fix: have red stand farther from it", 64.85, 260, 65.75)
        tone = np.float32([0.95, 0.25, 0.20]) * soft(t, 64.75, 64.95) * note + np.float32([0.25, 0.85, 0.50]) * soft(t, 66.0, 66.2)
        img = glass(img, 80, 84, 860, tall, s.ink(t), soft(t, 64.6, 64.85) * ends, tone=tone, sheen=(t - 64.6) / 1.2 if t < 65.8 else (t - 66.0) / 0.9)
        return bloom(img, 0.35, 0.72)
    clock = t - 65.05
    i = int((clock - 1.6) * FPS + 1e-3)
    over = (t - 68.0) / 0.55  # grey, then what we see, then the film, inside one fall
    if over < 1.02:
        go = (t - 67.05) / 0.62
        b = detailed("wall", i)
        img = b if go >= 1.02 else wall_of_light(t, go, clay("wall-clay", i), b, read("wall-aov", i))
        if over > 0:
            img = wall_of_light(t, over, b, take("house", clock - 1.0), read("wall-aov", i))
    else:
        img = take("house", clock - 1.0)
    img = streak(bloom(shake(img, t - 68.9, 26), 0.32, 0.74), 0.16, (1.0, 0.7, 0.4))
    return big(img, t, 71.0 - 0.6, 72.6, "Rehearse it all morning.", "Pay for one take.")


# The way out ----------------------------------------------------------------------------------------------------------


def yours(t):
    """89.2 to 92.4: the same box as at the start, and it is empty."""
    img = away(36.35, soft(t, 89.2, 89.9))
    return bloom(prompt_box(img, t, "Your turn.", 90.85, 14, soft(t, 89.35, 89.8) * (1 - soft(t, 92.0, 92.35)), "What stunts will you make them do next?", 392, 60, 91.85), 0.35, 0.72)


def title(t):
    """92.4 to the end: the logo and what it stands for, then where to get it."""
    u = t - TITLE
    turn = soft(u, 4.3, 5.1)
    img = away(36.35, 1.0) * (0.55 - 0.15 * turn) * (1 - 0.5 * soft(u, 0, 0.6) * (1 - turn))
    wide_ = 980
    m, edge = logo(u, 0.1, wide_)
    if turn > 0:
        s = 1 - 0.44 * turn
        m = cv2.resize(m, None, fx=s, fy=s, interpolation=cv2.INTER_AREA)
        edge *= s
    ink = np.zeros((H, W, 3), np.float32)
    lay_ink(ink, m[..., None] * np.float32([0.96, 0.945, 0.92]), (1920 - m.shape[1] / K) / 2, 258 - 128 * turn - edge / K)
    img = img + ink + 0.16 * wide(ink, 22 * K, 4) + 0.12 * wide(ink, 80 * K, 10)
    img = line_of_type(img, t, 0, 508, [("text", "Get it right in grey.")], TITLE + 1.05, 45, 50, TITLE + 4.1, weight=560, middle=True)
    img = line_of_type(img, t, 0, 592, [("soft", "Your agent writes the shot. You fix it for free. Then a video model films it.")], TITLE + 1.7, 80, 31, TITLE + 4.0, weight=430, middle=True, glow=0.1)
    if turn > 0:
        where = "underpaint.xyz"
        begin = TITLE + 4.95
        s = Sheet(980, 168)
        probe = Sheet(980, 168)
        long, _ = probe.write(0, 0, [("text", where)], size=86, face=SANS, weight=600)
        s.write((980 - long) / 2, 26, [("text", where)], begin, 26, 86, SANS, weight=600)
        x, _ = probe.write((980 - long) / 2, 26, [("text", where[:max(0, int((t - begin) * 26))])], size=86, face=SANS, weight=600)
        caret(s, x + 4, 34, 84, t, 0 < (t - begin) * 26 < len(where))
        img = glass(img, 470, 330, 980, 168, s.ink(t), soft(u, 4.6, 5.1), radius=84, bend=90, sheen=(u - 5.3) / 1.7)
        s = Sheet(500, 78)
        cat = mark("github", 42)[..., None] * np.float32([0.957, 0.957, 0.95]) * soft(u, 5.6, 6.0)
        s.write(94, 21, [("text", "Free and open source on GitHub")], TITLE + 5.7, 60, 25, SANS, weight=520)
        full = s.ink(t)
        a, b = int(18 * K), int(30 * K)
        full[a:a + cat.shape[0], b:b + cat.shape[1]] += cat
        img = glass(img, 710, 540, 500, 78, full, soft(u, 5.4, 5.8), radius=39, bend=50, sheen=(u - 6.0) / 1.5)
    img = bloom(img, 0.22, 0.85)
    return img * (1 - soft(t, END - MORE - 0.6, END - MORE - 0.05))


# Film second, then the second of the studio scene.
TALKS = [(0.0, 0.0), (2.4, 2.4), (5.05, 4.8), (32.0, 8.3), (35.8, 9.7), (45.4, 11.9), (57.3, 15.1), (60.2, 18.0), (72.6, 19.4), (76.3, 23.1), (82.1, 28.9), (85.4, 32.2)]
CUTS = [(0.0, "talk"), (8.3, write), (19.9, train), (32.0, "talk"), (33.4, corridor), (35.8, "talk"), (38.0, corridor), (45.4, "talk"), (48.6, wrong), (57.3, "talk"),
        (61.6, morning), (64.6, right), (72.6, "talk"), (89.2, yours), (TITLE, title)]


# The second of the film at which each cut begins.
BEGINS = [a + (CHECK if a >= 19.9 else 0) + (TRAIN if a >= 32.0 else 0) for a, _ in CUTS]


def picture(at):
    n = max(i for i, begin in enumerate(BEGINS) if begin <= at + 1e-6)
    begin, what = CUTS[n]
    t = begin + at - BEGINS[n]
    if what == "talk":
        a, clock = [s for s in TALKS if s[0] <= t + 1e-6][-1]
        clock += t - a
        if a == 2.4:
            clock = min(clock, 4.79)
        if a == 5.05:
            clock = min(clock, 8.29)
        img = stage(t, clock)
        img = shake(img, t - 80.85, 30)
        if 80.85 < t < 84:  # the dust of the wall
            s = t - 80.85
            img = img + smoke(W, H, t * 5, 11)[..., None] * step(GY, 0.25, 0.8)[..., None] * np.float32([0.30, 0.31, 0.40]) * soft(s, 0, 0.25) * np.exp(-s * 0.9)
    else:
        img = what(t)
    if begin and 0 <= t - begin < 0.13 and what not in (wrong, write, yours, title):
        img = img * (1 + 0.5 * (1 - (t - begin) / 0.13))
    return (finish(img, at, W, H) * 255 + 0.5).astype(np.uint8)


if __name__ == "__main__":
    leap.run(picture, END)
