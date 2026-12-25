"""The film. cut.py <layers> <stills> <fonts> <out.mp4 or folder> [<width>] [<from> <to>] | [@ <second>...]

<stills> holds the finished pictures: leap0.png, ship.png, hotel.png, sub.png and house2.png.
"""
import functools
import sys

import cv2
import numpy as np
from PIL import Image, ImageDraw, ImageFont

STILLS = sys.argv[2]
sys.argv[2] = f"{STILLS}/leap0.png"

import leap  # noqa: E402
from fx import BLUE, HOT, RED, bloom, far_of, finish, glow_line, lay, motes, neon, smoke, soft, step, streak, wide, words  # noqa: E402
from leap import EXP, FPS, GX, GY, H, K, MONO, SG, W, light, read, stage, wall_of_light  # noqa: E402

END = 100.2
TITLE = 92.4
WHITE = np.float32([0.95, 0.95, 0.94])
AMBER = np.float32([1.0, 0.78, 0.42])
GREEN = np.float32([0.42, 0.92, 0.60])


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


@functools.lru_cache(None)
def still(name):
    img = cv2.cvtColor(cv2.imread(f"{STILLS}/{name}.png"), cv2.COLOR_BGR2RGB)
    h, w = img.shape[:2]
    cut = min(h, int(w * H / W))
    img = img[(h - cut) // 2:(h - cut) // 2 + cut]
    return cv2.resize(img, (W, H), interpolation=cv2.INTER_AREA).astype(np.float32) / 255


@functools.lru_cache(None)
def nearness(layer, index):
    """How near each point is, 0 to 1. The still was drawn over this frame, so its depth fits."""
    far = np.clip(far_of(read(layer, index)), 1.5, 80)
    near = 1 / far
    near = cv2.resize(near, (W // 4, H // 4), interpolation=cv2.INTER_AREA)
    near = cv2.GaussianBlur(cv2.dilate(near, np.ones((9, 9), np.uint8)), (0, 0), 9)
    return cv2.resize((near - near.min()) / (np.percentile(near, 98) - near.min()), (W, H)).clip(0, 1)


def alive(name, t, u, depth, push=0.10, sun=HOT, blow=0.35, seed=7, wind=(-1.2, -0.3), haze=None, fire=0.0):
    """A still with depth: what is near comes at the camera faster. Fire flickers, dust and sparks fly."""
    img, near = still(name), nearness(*depth)
    img = shift(img, 1 + push * (0.35 * u + 0.9 * u * near))
    if fire:
        hot = step(img[..., 0] - 0.4 * img[..., 2], 0.45, 0.9)[..., None]
        img = img * (1 + fire * hot * (smoke(W, H, t * 14, 5)[..., None] - 0.45 + 0.12 * np.sin(t * 41)))
    if haze is not None:
        img = img + smoke(W, H, t * 4, 8)[..., None] * step(GY, 0.2, 0.85)[..., None] * np.float32(haze)
    img = motes(img, t, 150, sun, seed=seed, speed=0.22, size=2.1, bright=blow, wind=wind)
    return streak(bloom(img, 0.42, 0.72), 0.22, (1.0, 0.7, 0.4))


def shift(img, by):
    x, y = (GX - 0.5) * W, (GY - 0.5) * H
    return cv2.remap(img, (x / by + W / 2).astype(np.float32), (y / by + H / 2).astype(np.float32), cv2.INTER_CUBIC, borderMode=cv2.BORDER_REFLECT)


# Words and panels -----------------------------------------------------------------------------------------------------


@functools.lru_cache(None)
def font(path, size, axes=()):
    f = ImageFont.truetype(path, size)
    if axes:
        f.set_variation_by_axes(list(axes))
    return f


def big(img, t, a, b, first, second="", colour=WHITE):
    """One line of large type, low on the left, that a light runs along."""
    if not a <= t <= b:
        return img
    u, off = t - a, 1 - soft(t, b - 0.25, b)
    ink = np.zeros((H, W, 3), np.float32)
    y = 0.735 * H
    for n, (text, size, axes) in enumerate(((first, 62, (640, 100)), (second, 62, (640, 100)))):
        if not text:
            continue
        mask = words(text, SG, int(size * K), list(axes))
        front = -0.1 + 1.3 * soft(u, 0.18 * n, 0.55 + 0.25 * n)
        x = np.linspace(0, 1, mask.shape[1], dtype=np.float32)[None, :]
        seen = mask * step(front - x, 0, 0.08)
        hot = mask * np.exp(-(((x - front + 0.04) / 0.05) ** 2))
        lay(ink, seen, 82 * K, y + n * 68 * K, WHITE if n == 0 else colour, off)
        lay(ink, hot, 82 * K, y + n * 68 * K, HOT, 1.6 * off)
    shade = np.exp(-(((GX - 0.1) / 0.5) ** 2 + ((GY - 0.9) / 0.32) ** 2))[..., None] * 0.55 * soft(u, 0, 0.3) * off
    return img * (1 - shade) + ink + 0.4 * wide(ink, 10 * K, 2) + 0.35 * wide(ink, 40 * K, 6)


INKS = {"k": (255, 122, 104), "s": (255, 200, 120), "n": (126, 170, 255), "c": (120, 122, 130), "w": (232, 232, 230), "g": (110, 235, 155), "r": (255, 84, 66)}


def typed(lines, upto, size, wide_, tall, caret=True, pad=26, gap=1.62, path=MONO, off=()):
    """Coloured lines of type, up to a number of letters. A line is a list of (ink, words). Returns ink and its place."""
    size, wide_, tall, pad = int(size * K), int(wide_ * K), int(tall * K), int(pad * K)
    pic = Image.new("RGB", (wide_, tall))
    d, f = ImageDraw.Draw(pic), font(path, size)
    left, at = upto, (pad, pad)
    for n, line in enumerate(lines):
        x, y = pad, pad + n * int(size * gap)
        for ink, text in line:
            text = text[:max(0, int(left))]
            left -= len(text)
            d.text((x, y), text, font=f, fill=INKS[ink])
            x += f.getlength(text)
            if text:
                at = (x, y)
        left -= 1
        if n in off and left > 0:
            d.line([(pad, y + size * 0.72), (x, y + size * 0.72)], fill=INKS["r"], width=max(2, int(2.5 * K)))
        if left <= 0:
            break
    if caret:
        d.rectangle([at[0] + 3 * K, at[1], at[0] + 13 * K, at[1] + size * 1.25], fill=INKS["r"])
    return np.asarray(pic, np.float32) / 255


def glass(img, x, y, ink, seen=1.0, edge=(0.5, 0.52, 0.6), glow=0.0):
    """A dark glass panel over the picture, with the picture out of focus behind it."""
    if seen <= 0:
        return img
    h, w = ink.shape[:2]
    x, y = int(x * K), int(y * K)
    x0, y0, x1, y1 = max(0, x), max(0, y), min(W, x + w), min(H, y + h)
    ink = ink[y0 - y:y1 - y, x0 - x:x1 - x]
    mask = Image.new("L", (w * 2, h * 2))
    ImageDraw.Draw(mask).rounded_rectangle([0, 0, w * 2 - 1, h * 2 - 1], radius=int(36 * K), fill=255)
    mask = np.asarray(mask.resize((w, h), Image.LANCZOS), np.float32)[y0 - y:y1 - y, x0 - x:x1 - x, None] / 255
    behind = wide(img, 22 * K, 4)[y0:y1, x0:x1]
    rim = np.clip(mask - cv2.erode(mask, np.ones((3, 3), np.uint8), iterations=max(1, round(1.4 * K)))[..., None], 0, 1)
    slope = (0.35 + 0.9 * (1 - np.linspace(0, 1, y1 - y0, dtype=np.float32)))[:, None, None]
    face = behind * 0.34 + np.float32([0.022, 0.023, 0.030]) + rim * np.float32(edge) * slope + ink
    out = img.copy()
    if glow:
        halo = np.zeros((H, W, 3), np.float32); halo[y0:y1, x0:x1] = mask * np.float32(edge)
        out += wide(halo, 60 * K, 8) * glow * seen * 0.45
    out[y0:y1, x0:x1] = out[y0:y1, x0:x1] * (1 - mask * seen) + face * mask * seen
    ink_all = np.zeros((H, W, 3), np.float32); ink_all[y0:y1, x0:x1] = ink * mask * seen
    return out + 0.30 * wide(ink_all, 12 * K, 3)


PROMPT = "A sheriff leaps from a galloping horse onto a moving train. Dawn."
CODE = [
    [("k", "const "), ("w", "red = "), ("n", "actor"), ("w", "("), ("s", '"red"'), ("w", ", { on: "), ("s", '"horse"'), ("w", " });")],
    [("k", "const "), ("w", "train = "), ("n", "prop"), ("w", "("), ("s", '"train"'), ("w", ", { size: ["), ("n", "11, 2.7, 0.3"), ("w", "] });")],
    [("k", "const "), ("w", "tower = "), ("n", "prop"), ("w", "("), ("s", '"water-tower"'), ("w", ", { at: ["), ("n", "38.6, -2.55"), ("w", "] });")],
    [("w", "")],
    [("w", "red")],
    [("w", "  ."), ("n", "act"), ("w", "("), ("s", '"stands up on the back of the horse"'), ("w", ")")],
    [("w", "  ."), ("n", "act"), ("w", "("), ("s", '"throws everything into the jump"'), ("w", ");")],
]
WRONG = [[("c", "underpaint check")], [("w", "")], [("r", "error "), ("w", "inside-prop  red at 3.5 s")], [("w", 'the body of red is 0.20 m inside')], [("w", '"water-tower"')], [("w", "")], [("c", 'fix: move "water-tower"')]]
RIGHT = [[("c", "underpaint check")], [("w", "")], [("g", "0 errors"), ("w", ", 0 warnings")]]


def prompt_box(img, t, text, begin, rate, seen, note, y=338, size=26):
    ink = typed([[("w", text)]], max(0, (t - begin) * rate), 30, 1400, 100, caret=int(t * 2.4) % 2 == 0 or 0 < (t - begin) * rate < len(text), pad=30)
    img = glass(img, 260, y, ink, seen, edge=(1.0, 0.36, 0.28), glow=0.9)
    label = np.zeros((H, W, 3), np.float32)
    lay(label, words(note, SG, int(size * K), [520, 100]), 282 * K, (y - 22 - size * 1.35) * K, (0.80, 0.81, 0.85), seen)
    return img + label


def room(t):
    """The dark that the panels hang in."""
    img = np.zeros((H, W, 3), np.float32)
    img += np.exp(-(((GX - 0.2) / 0.36) ** 2 + ((GY - 0.7) / 0.6) ** 2))[..., None] * RED * 0.10
    img += np.exp(-(((GX - 0.85) / 0.36) ** 2 + ((GY - 0.3) / 0.6) ** 2))[..., None] * BLUE * 0.10
    return img * (0.35 + 1.1 * smoke(W, H, t))[..., None]


def rim(t, x, y, w, h, colour, much):
    line = np.zeros((H, W, 3), np.float32)
    glow_line(line, np.float32([[x, y], [x + w, y], [x + w, y + h], [x, y + h]]), np.float32(colour) * much, 2 * K, closed=True)
    return line


# The three stunts -----------------------------------------------------------------------------------------------------


def write(t):
    """8.3 to 19.9: words become code, code becomes a run in grey, and the run goes wrong for nothing."""
    f = int((t - 10.94) * FPS + 1e-3)  # the hit is at 14.4
    shot = clay("fail", f - 19) if f >= 19 else clay("clay", max(0, f))
    img = room(t)
    grow = soft(t, 11.2, 12.2)
    seen = soft(t, 10.5, 11.0)
    if seen > 0:
        x, y, w = 1010 + (0 - 1010) * grow, 236 + (0 - 236) * grow, 830 + (1920 - 830) * grow
        x, y, w = x * K, y * K, w * K
        h = w * H / W
        m = np.float32([[w / W, 0, x], [0, w / W, y]])
        small = cv2.warpAffine(shot, m, (W, H), flags=cv2.INTER_AREA)
        mask = cv2.warpAffine(np.ones((H, W), np.float32), m, (W, H))[..., None]
        shown = step(GX, 0, 1)[..., None] * 0 + mask * seen
        img = img * (1 - shown) + small * shown
        img = neon(img, rim(t, x, y, w, h, (0.5, 0.55, 0.75), seen * (1 - grow) * 0.5), 0.8)
    if t < 12.4:
        up = soft(t, 9.75, 10.25)
        away = 1 - soft(t, 11.2, 11.8)
        img = prompt_box(img, t, PROMPT, 8.5, 56, soft(t, 8.3, 8.6) * away, "Tell your agent the shot", 338 - 250 * up)
        if t > 9.95:
            img = glass(img, 80, 236, typed(CODE, (t - 10.05) * 210, 21, 890, 348), soft(t, 9.95, 10.3) * away)
    hit = t - 14.4
    if 0 <= hit < 0.9:
        img = shake(img, hit, 26) * (1 + 0.9 * np.exp(-hit * 16))
        line = np.exp(-(((GY - 0.5) / 0.9) ** 2))[..., None]
        img = img + line * RED * 0.5 * np.exp(-hit * 7)
    if t > 15.5:
        fixed = soft(t, 18.86, 18.98)
        dim = 1 - 0.45 * soft(t, 15.5, 16.0) * (1 - fixed)
        if fixed > 0:
            img = img * (1 - fixed) + clay("clay", int(1.0 * FPS)) * fixed
        img = img * dim * (1 + 0.5 * np.exp(-max(0, t - 18.92) * 9) * (t > 18.92))
        away = 1 - soft(t, 19.55, 19.85)
        if t < 18.2:
            img = glass(img, 1050, 210, typed(WRONG, (t - 15.75) * 130, 25, 780, 340), soft(t, 15.5, 15.8), edge=(1.0, 0.25, 0.18), glow=1.0)
        else:
            img = glass(img, 1050, 210, typed(CODE[:3], 999, 17, 780, 140, caret=False, off=(2,)), soft(t, 18.1, 18.3) * away)
            img = glass(img, 1050, 380, typed(RIGHT, (t - 18.75) * 90, 25, 780, 170), soft(t, 18.6, 18.8) * away, edge=(0.25, 0.9, 0.5), glow=0.8)
        if 17.9 < t < 18.2:
            img = img * (1 - soft(t, 17.9, 18.15)) + shot * dim * soft(t, 17.9, 18.15)
    return bloom(img, 0.35, 0.72)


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
        img = leap.cinema(u)
    return big(img, t, 29.75, 32.2, "Get it wrong for free.", "Then film it once.", AMBER)


WORLDS = [("ship", "A ship.", HOT, 0.7, 0.55), ("hotel", "A hotel.", (1.0, 0.92, 0.7), 0.5, 0.3), ("sub", "A submarine.", (0.8, 0.9, 1.0), 0.8, 0.0)]
RUNNER = (0.372, 0.365, 0.365, 0.36)  # where Blue is in each picture
SLAMS = (38.2, 39.6, 41.1, 42.8)


def world(n, t, u):
    name, _, sun, blow, fire = WORLDS[n]
    return alive(name, t, u, ("run-aov", 62), push=0.15, sun=sun, blow=blow, seed=20 + n, wind=(0.9 if n == 1 else -1.2, 0.5 if n == 2 else -0.4), fire=fire)


def corridor(t):
    """33.4 to 45.4: one run, and every film that it can be."""
    if t < 38.0:
        i = int((t - 33.4) * FPS + 1e-3)
        go = (t - 34.25) / 0.95
        a, b = clay("run-clay", i), detailed("run", i)
        img = a if go <= 0 else b if go >= 1.02 else wall_of_light(t, go, a, b, read("run-aov", i))
        return bloom(shake(img, (t * 1.7) % 0.6 + 0.1, 5), 0.35, 0.72)
    if t < SLAMS[0]:
        return bloom(clay("run-clay", 58 + int((t - 38.0) * FPS)), 0.35, 0.72)
    if t < SLAMS[3]:
        n = sum(t >= s for s in SLAMS) - 1
        since, long = t - SLAMS[n], SLAMS[n + 1] - SLAMS[n]
        if since > long - 0.13:  # back to the same grey run between two films
            return bloom(clay("run-clay", 62), 0.35, 0.72)
        img = world(n, t, 0.15 + 0.85 * since / long)
        img = shake(img, since, 22) * (1 + 1.1 * np.exp(-since * 15))
        return big(img, t, SLAMS[n], SLAMS[n + 1] - 0.1, WORLDS[n][1])
    # All of them at once, side by side: the same step in every one.
    u = t - SLAMS[3]
    pictures = [clay("run-clay", 62)] + [world(n, t, 0.25 + 0.25 * u / 2.6) for n in range(3)]
    pictures[0] = shift(pictures[0], 1 + 0.15 * (0.35 * 0.35 + 0.9 * 0.35 * nearness("run-aov", 62)))
    lean = GX + 0.07 * (GY - 0.5)
    # Every strip is cut round the same runner, so that the same step stands four times in a row.
    place = [np.float32([[1, 0, ((n + 0.5) / 4 - RUNNER[n]) * W], [0, 1, 0]]) for n in range(4)]
    pictures = [cv2.warpAffine(p, m, (W, H), flags=cv2.INTER_LINEAR, borderMode=cv2.BORDER_REFLECT) for p, m in zip(pictures, place)]
    img, lines = pictures[0], np.zeros((H, W, 3), np.float32)
    for n in range(3):
        edge = 0.25 * (n + 1) + (1 - soft(u, 0.06 * n, 0.42 + 0.06 * n)) * (1.1 - 0.25 * n)
        mask = step(lean - edge, -0.0006, 0.0006)[..., None]
        img = img * (1 - mask) + pictures[n + 1] * mask
        x0, x1 = (edge + 0.035) * W, (edge - 0.035) * W
        glow_line(lines, np.float32([[x0, 0], [x1, H]]), HOT if n else RED, 2.4 * K)
    img = neon(img, lines, 0.6)
    return big(img, t, 43.75, 45.4, "One move.", "Any film you like.", AMBER)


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
    ink = np.zeros((H, W, 3), np.float32)
    y = top + 2 * h + gap + 18 * K
    lay(ink, words(f"Tries so far: {hits * 3 + 1}", SG, int(34 * K), [600, 100]), gap + 2 * K, y, WHITE, 1)
    cost = words("Credits spent: 0", SG, int(34 * K), [600, 100])
    lay(ink, cost, W - cost.shape[1] - gap + 10 * K, y, AMBER, 1)
    return bloom(img + ink + 0.3 * wide(ink, 12 * K, 3), 0.35, 0.72)


def right(t):
    """64.6 to 72.6: one number changes, and the wall falls round her."""
    if t < 67.0:
        move = soft(t, 65.85, 66.25)
        a, b = clay("wrong-0", 0), clay("wall-clay", 0)
        img = a * (1 - move) + b * move if 0 < move < 1 else b if move >= 1 else a
        img = zoom(img, 0.92 - 0.05 * (t - 64.6), 0.5, 0.56)
        old = [[("c", "// house.ts")], [("n", "actor"), ("w", "("), ("s", '"red"'), ("w", ", { at: ["), ("r", "1.45"), ("w", ", "), ("n", "-3.9"), ("w", "] });")]]
        new = [[("c", "// house.ts")], [("n", "actor"), ("w", "("), ("s", '"red"'), ("w", ", { at: ["), ("g", "0"), ("w", ", "), ("n", "-3.9"), ("w", "] });")]]
        img = glass(img, 90, 110, typed(new if t > 65.8 else old, 999 if t > 65.8 else (t - 64.6) * 120, 27, 760, 146), soft(t, 64.6, 64.85) * (1 - soft(t, 66.7, 66.95)),
                    edge=(0.25, 0.9, 0.5) if t > 65.8 else (1.0, 0.36, 0.28), glow=0.8)
        return bloom(img, 0.35, 0.72)
    if t < 69.35:
        i = int((t - 65.05 - 1.6) * FPS + 1e-3)
        go = (t - 67.05) / 0.7
        b = detailed("wall", i)
        img = b if go >= 1.02 else wall_of_light(t, go, clay("wall-clay", i), b, read("wall-aov", i))
        since = t - 68.9
        img = shake(img, since, 34)
        if since > 0:  # dust comes at the camera and hides the cut
            cloud = np.clip(smoke(W, H, t * 9, 11) * 1.5 + 0.2, 0, 1)[..., None]
            img = img * (1 - cloud * soft(since, 0, 0.42)) + cloud * np.float32([0.50, 0.52, 0.56]) * soft(since, 0, 0.42)
        return bloom(img, 0.35, 0.72)
    u = (t - 69.35) / 3.3
    img = alive("house2", t, 0.1 + 0.9 * u ** 0.85, ("wall-aov", 62), push=0.10, sun=(0.8, 0.8, 0.85), blow=0.35, seed=31, wind=(1.0, -0.25), haze=(0.10, 0.11, 0.13), fire=0.25)
    veil = (1 - soft(t, 69.35, 70.3)) * np.clip(smoke(W, H, t * 9, 11) * 1.5 + 0.2, 0, 1)[..., None]
    img = img * (1 - veil) + veil * np.float32([0.50, 0.52, 0.56])
    return img


# The way out ----------------------------------------------------------------------------------------------------------


def yours(t):
    """89.2 to 92.4: the same box as at the start, and it is empty."""
    img = room(t) * soft(t, 89.2, 89.8)
    return bloom(prompt_box(img, t, "Your turn.", 90.7, 13, soft(t, 89.35, 89.75) * (1 - soft(t, 92.05, 92.35)), "What will you make them do next?", 372, 56), 0.35, 0.72)


def title(t):
    u = t - TITLE
    img = leap.title(leap.TITLE + min(u, 3.3)) if u < 3.3 else leap.title(leap.TITLE + 3.3 + (u - 3.3) * 0.001)
    ink = np.zeros((H, W, 3), np.float32)
    for text, y, size, axes, colour, a in (("Your agent writes the shot. You fix it for free. Then a video model films it.", 708, 30, [430, 100], (0.70, 0.71, 0.76), 2.3),):
        m = words(text, SG, int(size * K), axes)
        lay(ink, m, (W - m.shape[1]) / 2 + 4 * K, y * K, colour, soft(u, a, a + 0.6))
    away = soft(u, 3.1, 3.6)
    if away > 0:  # what to do now
        img = img * (1 - away)
        ink = ink * (1 - away)
        m = words("underpaint.xyz", EXP, int(118 * K))
        front = -0.1 + 1.35 * soft(u, 3.3, 4.1)
        ramp = np.linspace(0, 1, m.shape[1], dtype=np.float32)[None, :]
        lay(ink, m * step(front - ramp, 0, 0.1), (W - m.shape[1]) / 2 + 10 * K, 268 * K, WHITE)
        lay(ink, m * np.exp(-(((ramp - front + 0.05) / 0.05) ** 2)), (W - m.shape[1]) / 2 + 10 * K, 268 * K, HOT, 1.5)
        for text, y, size, axes, colour, a in (("Make Red and Blue do something stupid.", 196, 34, [520, 100], AMBER, 3.6), ("Free and open source.", 470, 34, [520, 100], WHITE, 4.2)):
            m = words(text, SG, int(size * K), axes)
            lay(ink, m, (W - m.shape[1]) / 2 + 4 * K, y * K, colour, soft(u, a, a + 0.5))
    img = img + ink + 0.45 * wide(ink, 10 * K, 2) + 0.4 * wide(ink, 44 * K, 6)
    return img * (1 - soft(t, END - 0.6, END - 0.05))


# Film second, then the second of the studio scene.
TALKS = [(0.0, 0.0), (2.4, 2.4), (5.05, 4.8), (32.0, 8.3), (35.8, 9.7), (45.4, 11.9), (57.3, 15.1), (60.2, 18.0), (72.6, 19.4), (76.3, 23.1), (82.1, 28.9), (85.4, 32.2)]
CUTS = [(0.0, "talk"), (8.3, write), (19.9, train), (32.0, "talk"), (33.4, corridor), (35.8, "talk"), (38.0, corridor), (45.4, "talk"), (48.6, wrong), (57.3, "talk"),
        (61.6, morning), (64.6, right), (72.6, "talk"), (89.2, yours), (TITLE, title)]


def picture(t):
    begin, what = [c for c in CUTS if c[0] <= t + 1e-6][-1]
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
        if t > 88.9:
            img = img * (1 - soft(t, 88.95, 89.2))
    else:
        img = what(t)
    if begin and 0 <= t - begin < 0.13 and what not in (wrong, yours, title):
        img = img * (1 + 0.5 * (1 - (t - begin) / 0.13))
    return (finish(img, t, W, H) * 255 + 0.5).astype(np.uint8)


if __name__ == "__main__":
    leap.run(picture, END)
