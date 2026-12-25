"""The set, the train stunt in all three versions, and the title. cut.py puts them in the film.

leap.py <layers> <still> <fonts> <out.mp4 or folder> [<width>] [<from> <to>] | [@ <second>...]
"""
import subprocess
import sys

import cv2
import numpy as np

from fx import (BLUE, HOT, RED, Eye, bloom, far_of, finish, glow_line, lay, lens_blur, motes, neon, put, smoke, soft, step,
                streak, wide, words)

LAYERS, STILL, FONTS, OUT = sys.argv[1:5]
REST = sys.argv[5:]
W = int(REST.pop(0)) if REST and REST[0] != "@" else 1920
H = round(W * 804 / 1920 / 2) * 2
K, FPS = W / 1920, 24
TALL = H / W
SG, EXP, MONO = f"{FONTS}/sg.ttf", f"{FONTS}/exp.ttf", f"{FONTS}/mono.ttf"

TALK, TRAIN, FREEZE, OUTWARD, DIVE, FILM, REACT, TITLE, END = 0.9, 6.9, 10.1, 11.6, 15.0, 16.4, 19.9, 24.3, 28.4
APART = 0.97  # between two sheets of glass, which are 1 wide
HOLD = 3.95  # the second of the stunt at which it stops


def read(name, index):
    img = cv2.imread(f"{LAYERS}/{name}/{index + 1:05d}.png")
    if img.shape[1] != W:
        img = cv2.resize(img, (W, H), interpolation=cv2.INTER_NEAREST if "aov" in name else cv2.INTER_AREA)
    return cv2.cvtColor(img, cv2.COLOR_BGR2RGB)


def light(name, index):
    return read(name, index).astype(np.float32) / 255


def talk_frame(clock):
    return int(clock * FPS + 1e-3)


GX, GY = np.meshgrid(np.linspace(0, 1, W, dtype=np.float32), np.linspace(0, 1, H, dtype=np.float32))


def stage(t, clock):
    """Red and Blue on their stage: focus, smoke, and the glow of the tubes."""
    i = talk_frame(clock)
    img, aov = light("int", i), read("int-aov", i)
    far, who = far_of(aov), aov[..., 0] >= 250
    focus = np.median(far[who][::50]) + 0.9 if who.any() else 4.0
    img = lens_blur(img, far, focus, 4.5, 11)
    # Darker darks, so that the lights have something to shine in.
    img = np.clip(img * 1.12 - 0.035, 0, 1) ** 1.13
    # A pure blue has no form on a screen, so some of its light goes to the other colours.
    lum = img @ np.float32([0.3, 0.3, 0.4])
    img = img * 0.84 + (lum[..., None] ** 1.15) * np.float32([0.15, 0.19, 0.13])
    # The lights come on one by one.
    if t < 1.4:
        on = lambda a: 0.0 if t < a else min(1.0, 0.35 + (t - a) * 4) * (1.0 if t > a + 0.22 else (0.25 if int((t - a) * 24) % 3 == 1 else 1.0))
        left, right = 1 - step(GX, 0.34, 0.52), step(GX, 0.5, 0.66)
        mid = 1 - left - right
        gain = left * on(0.12) + right * on(0.42) + mid * on(0.74)
        img = img * (0.02 + 0.98 * np.clip(gain, 0, 1))[..., None]
    air = wide(img, 150 * K, 16)
    img = img + air * smoke(W, H, t)[..., None] * 0.85
    img = motes(img, t, 70, (0.8, 0.85, 1.0), speed=0.008, bright=0.22 * soft(t, 0.5, 1.5))
    return streak(bloom(img, 0.62, 0.5), 0.5)


def grey(index):
    """The guide that the model gets, in a darker room. Red and Blue give off a little light."""
    img, aov = light("clay", index), read("clay-aov", index)
    who = aov[..., 0]
    out = np.clip(img, 0, 1) ** 1.75 * np.float32([0.60, 0.63, 0.69])
    glow = np.zeros_like(out)
    for number, colour in ((250, RED), (251, BLUE)):
        mask = who == number
        out[mask] = (img[mask] ** 1.05) * 1.12
        glow[mask] = colour
    return out + 0.55 * wide(glow, 16 * K, 3) + 0.5 * wide(glow, 60 * K, 8)


def plan(index):
    """What people get to see."""
    img = light("train", index)
    img = np.clip(img * 1.06 - 0.02, 0, 1) ** 1.12
    return img + 0.22 * wide(np.maximum(img - 0.5, 0), 40 * K, 8)


def beam(t, index, go):
    return wall_of_light(t, go, grey(index), plan(index), read("train-aov", index))


def wall_of_light(t, go, a, b, aov):
    """A wall of light goes over the stunt and leaves the detailed version behind it. It bends round what is near."""
    far = np.clip(far_of(aov), 3, 60)
    ripple = smoke(W, H, t * 3, 5)
    place = GX + 0.10 * GY + 0.20 * (1 - np.clip((far - 5) / 40, 0, 1)) ** 2 + 0.03 * ripple
    at = -0.12 + 1.55 * go
    off = place - at
    mask = step(-off, -0.004, 0.012)[..., None]
    # The air in front of it shakes.
    push = (np.exp(-((off / 0.05) ** 2)) * 26 * K).astype(np.float32)
    mx, my = np.meshgrid(np.arange(W, dtype=np.float32), np.arange(H, dtype=np.float32))
    a = cv2.remap(a, mx - push, my, cv2.INTER_LINEAR, borderMode=cv2.BORDER_REFLECT)
    img = a * (1 - mask) + b * mask
    core = np.exp(-((off / 0.0035) ** 2))[..., None]
    trail = (np.exp(-np.maximum(-off, 0) / 0.07) * (off < 0.003))[..., None]
    # Edges of things light up as it passes.
    lum = cv2.cvtColor(b, cv2.COLOR_RGB2GRAY)
    edge = np.clip(np.abs(cv2.Sobel(lum, cv2.CV_32F, 1, 0)) + np.abs(cv2.Sobel(lum, cv2.CV_32F, 0, 1)), 0, 1)[..., None]
    layer = core * np.float32([1.0, 0.72, 0.58]) * 1.1 + trail * edge * RED * 1.7
    img = neon(img * (1 - 0.35 * trail), layer, 0.8) + trail * RED * 0.16
    rng = np.random.default_rng(int(t * FPS))
    sparks = np.zeros((H, W, 3), np.float32)
    for y in rng.random(26):
        x = at - 0.10 * y - 0.05 + rng.normal(0, 0.012)
        length = rng.random() ** 2 * 0.07
        glow_line(sparks, np.float32([[x * W, y * H], [(x - length) * W, (y + (rng.random() - 0.5) * 0.03) * H]]), HOT, 1.6 * K)
    return neon(img, sparks, 0.7)


def outline(who, number):
    """Where the figure is on its sheet: its box, from 0 to 1."""
    ys, xs = np.nonzero(who == number)
    return xs.min() / W, ys.min() / H, xs.max() / W, ys.max() / H


_kept = {}


def kept():
    """The three versions of the second at which everything stops."""
    if not _kept:
        i = int(HOLD * FPS)
        film = cv2.cvtColor(cv2.imread(STILL), cv2.COLOR_BGR2RGB)
        h, w = film.shape[:2]
        cut = int(w * H / W)
        film = film[(h - cut) // 2:(h - cut) // 2 + cut]
        _kept["big"] = film
        film = cv2.resize(film, (W, H), interpolation=cv2.INTER_AREA).astype(np.float32) / 255
        clay, train = read("clay-aov", i)[..., 0], read("train-aov", i)[..., 0]
        # The stunt performer in the still, by eye: the picture was made from the detailed frame.
        _kept.update(grey=grey(i), plan=plan(i), film=film, boxes=[outline(clay, 250), outline(train, 250), (0.315, 0.10, 0.455, 0.49)])
    return _kept


NAMES = [("BLOBS", "What the model gets.", RED), ("DETAILED", "Only you see this one.", np.float32([1.0, 0.78, 0.42])),
         ("CINEMATIC", "What comes back.", np.float32([0.92, 0.94, 1.0]))]


def stack(t):
    """One second of the stunt, on three sheets of glass."""
    have = kept()
    sheets = [have["grey"], have["plan"], have["film"]]
    apart = APART * soft(t, FREEZE - 0.05, OUTWARD + 0.2)
    zs = [apart, 0.0, -apart]
    out, dive = soft(t, FREEZE, OUTWARD + 0.35), soft(t, DIVE - 0.35, FILM + 0.02)
    turn = np.radians(47 - 7 * (t - OUTWARD) / (DIVE - OUTWARD)) * out * (1 - soft(t, DIVE - 0.7, FILM - 0.35))
    reach = 1.2 + 1.68 * out
    middle = np.float64([0.0, -0.045 * out, 0.17 * out])
    eye = middle + reach * np.float64([np.sin(turn) * 1.0, 0.13 * out, np.cos(turn)])
    # While the last sheet is named, the camera leans towards it.
    lean = soft(t, OUTWARD + 1.5, OUTWARD + 2.4) * (1 - soft(t, DIVE - 0.7, FILM - 0.35))
    middle, eye = middle + np.float64([0, 0, -0.42]) * lean, eye + np.float64([0, 0, -0.62]) * lean
    end = np.float64([0, 0, 1.2 - APART])
    eye = eye * (1 - dive) + end * dive
    at = middle * (1 - dive) + np.float64([0, 0, -APART]) * dive
    cam = Eye(W, H, eye, at, roll=np.radians(-1.6) * out * (1 - dive))

    img = np.zeros((H, W, 3), np.float32)
    img += np.exp(-(((GX - 0.24) / 0.34) ** 2 + ((GY - 0.52) / 0.6) ** 2))[..., None] * RED * 0.085 * out
    img += np.exp(-(((GX - 0.84) / 0.34) ** 2 + ((GY - 0.42) / 0.6) ** 2))[..., None] * BLUE * 0.10 * out
    img *= (0.45 + 0.9 * smoke(W, H, t))[..., None]

    lit = [soft(t, OUTWARD - 0.3 + 0.95 * n, OUTWARD + 0.1 + 0.95 * n) for n in range(3)]
    now = max(n for n in range(3) if lit[n] > 0 or n == 0)
    shades = []
    for n in range(3):
        rest = 0.50 if (lit[n] > 0 and n != now) else 0.42
        wake = lit[n] if n == now else 0
        shades.append(1 - (1 - (rest + (1 - rest) * wake)) * out * (1 - soft(t, DIVE - 0.6, DIVE + 0.1)))
    floor = -TALL / 2 - 0.055
    mirror = np.zeros_like(img)
    for n in (2, 1, 0):
        mirror, _ = put(mirror, sheets[n], 1.0, cam, zs[n], TALL, flip=floor, shade=shades[n])
    if out > 0:
        wave = 5 * K * (np.sin(GY * 170 + t * 2.4) + 0.6 * np.sin(GY * 71 - t * 1.7 + GX * 9))
        mx, my = np.meshgrid(np.arange(W, dtype=np.float32), np.arange(H, dtype=np.float32))
        mirror = cv2.remap(wide(mirror, 5 * K, 2), mx + wave, my, cv2.INTER_LINEAR)
        img = img + mirror * 0.34 * step(1 - GY, -0.1, 0.55)[..., None]

    layer = np.zeros_like(img)
    lines = []
    places = []
    for n in (2, 1, 0):
        gap = eye[2] - zs[n]
        near = np.clip((gap - 0.10) / 0.42, 0, 1) if dive > 0 and n != 2 else 1.0
        if gap < 0.06:
            places.append(None); continue
        shown = soft(t, FREEZE + 0.1, FREEZE + 0.95) if n == 0 else 1.0
        img, to = put(img, sheets[n], 0.97 * float(near) * shown, cam, zs[n], TALL, shade=shades[n], gloss=(t * 0.42 + n * 0.5) * out)
        places.append(to)
        if to is not None and out > 0.02:
            edge = NAMES[n][2] * (0.20 + 0.85 * (lit[n] if n == now else 0.0)) * out * float(near)
            glow_line(layer, to, edge, 2.2 * K, closed=True)
    # The same person on all three sheets, held together by light.
    tie = soft(t, OUTWARD - 0.35, OUTWARD + 0.5) * (1 - soft(t, DIVE - 0.4, DIVE + 0.2))
    if tie > 0:
        for u, v in ((0, 0), (1, 0), (0, 1), (1, 1)):
            points = []
            for n, (x0, y0, x1, y1) in enumerate(have["boxes"]):
                x, y = x0 + (x1 - x0) * u, y0 + (y1 - y0) * v
                points.append([x - 0.5, (0.5 - y) * TALL, zs[n]])
            path = np.concatenate([np.linspace(points[0], points[1], 30), np.linspace(points[1], points[2], 30)[1:]])
            to, _ = cam.see(path)
            run = (t * 0.55) % 1.3
            for s in range(len(to) - 1):
                share = s / len(to)
                pulse = 0.34 + 1.5 * np.exp(-(((share - run) / 0.05) ** 2))
                glow_line(layer, to[s:s + 2], (RED * (1 - share) + HOT * share) * pulse * tie, 1.5 * K)
        for n, (x0, y0, x1, y1) in enumerate(have["boxes"]):
            ring = [[x - 0.5, (0.5 - y) * TALL, zs[n]] for x, y in ((x0, y0), (x1, y0), (x1, y1), (x0, y1))]
            glow_line(layer, cam.see(ring)[0], RED * 0.8 * tie, 1.6 * K, closed=True)
    img = neon(img, layer, 0.75)

    # Names stand on the floor side of each sheet.
    ink = np.zeros_like(img)
    for n, (name, says, colour) in enumerate(NAMES):
        seen = lit[n] * (1 - soft(t, DIVE - 0.75, DIVE - 0.3))
        if seen <= 0 or places[2 - n] is None:
            continue
        share = 1.0 if n == now else 0.34
        x, y = 1392 * K, (520 + 82 * n) * K
        rise = (1 - seen) * 14 * K
        lay(ink, words(name, SG, int(34 * K), [640, 100], 1.5 * K), x, y + rise, colour * 0.95, seen * share)
        lay(ink, words(says, SG, int(23 * K), [430, 100]), x + 2 * K, y + 38 * K + rise, (0.80, 0.80, 0.80), seen * share)
        glow_line(ink, np.float32([[x - 14 * K, y + 12 * K], [x - 14 * K, y + (12 + 58 * seen) * K]]), colour * seen * share, 3 * K)
    img = img + ink + 0.35 * wide(ink, 9 * K, 2) + 0.3 * wide(ink, 34 * K, 6)
    # A flash as each sheet is passed.
    if dive > 0:
        for z in zs[:2]:
            img += HOT * 0.2 * np.exp(-(((eye[2] - z) / 0.10) ** 2))
    img = motes(img, t, 110, (1.0, 0.75, 0.6), seed=4, speed=0.012, bright=0.30 * out)
    return bloom(img, 0.35, 0.7)


def cinema(t):
    """The finished picture. Nothing in it moves but the camera, the dust and the sun, until the real take is made."""
    big = kept()["big"]
    h, w = big.shape[:2]
    u = (t - FILM) / (REACT - FILM)
    size = 1.0 / (1.0 + 0.20 * u ** 0.9)
    x = (0.5 - 0.09 * u) * w + 3 * np.sin(t * 5.1)
    y = (0.5 - 0.10 * u) * h + 2.4 * np.sin(t * 6.7 + 1)
    x, y = np.clip(x, size * w / 2, w - size * w / 2), np.clip(y, size * h / 2, h - size * h / 2)
    m = np.float32([[W / (size * w), 0, W / 2 - x * W / (size * w)], [0, H / (size * h), H / 2 - y * H / (size * h)]])
    img = cv2.warpAffine(big, m, (W, H), flags=cv2.INTER_AREA, borderMode=cv2.BORDER_REFLECT).astype(np.float32) / 255
    haze = smoke(W, H, t * 4, 8)[..., None] * step(GY, 0.25, 0.8)[..., None]
    img = img + haze * np.float32([1.0, 0.66, 0.38]) * 0.17
    img = motes(img, t, 130, (1.0, 0.82, 0.6), seed=7, speed=0.16, size=2.0, bright=0.55, wind=(-1.4, -0.12))
    return streak(bloom(img, 0.42, 0.72), 0.22, (1.0, 0.7, 0.4))


def title(t):
    """The name over a floor of still water."""
    u = t - TITLE
    line = 0.60 * H
    layer = np.zeros((H, W, 3), np.float32)
    mask = words("underpaint", EXP, int(196 * K))
    ys, xs = np.nonzero(mask > 0.5)
    base = ys.max() - int(44 * K) if False else ys.max()
    x = (W - (xs.max() + xs.min())) / 2
    y = line - base - 6 * K
    # Light runs along the word, from red to blue.
    ramp = np.linspace(0, 1, mask.shape[1], dtype=np.float32)[None, :, None]
    ink = mask[..., None] * (RED * (1 - ramp) + BLUE * ramp + 0.06)
    front = -0.1 + 1.35 * soft(u, 0.05, 1.0)
    seen = step(front - ramp, 0.0, 0.10)
    hot = np.exp(-(((ramp - front + 0.05) / 0.05) ** 2))
    ink = ink * seen + mask[..., None] * hot * np.float32([1.0, 0.9, 0.85]) * 1.4
    core = ink * 0.55 + mask[..., None] * seen * 0.26
    x0, y0 = int(max(0, x)), int(max(0, y))
    hh, ww = min(ink.shape[0], H - y0), min(ink.shape[1], W - x0)
    layer[y0:y0 + hh, x0:x0 + ww] = ink[:hh, :ww]
    face = np.zeros_like(layer); face[y0:y0 + hh, x0:x0 + ww] = core[:hh, :ww]
    halo = 0.75 * wide(layer, 8 * K, 2) + 0.85 * wide(layer, 34 * K, 6) + 1.1 * wide(layer, 130 * K, 16)
    img = face + halo * 0.8
    img *= (GY * H < line)[..., None]
    # The water: a mirror that waves more the nearer it is.
    down = np.maximum(GY * H - line, 0)
    near = down / (H - line)
    q = 1 / (near * 0.9 + 0.08)
    wave = np.sin(q * 9 + u * 2.6) + 0.7 * np.sin(q * 5.3 - u * 1.9 + (GX - 0.5) * 30 / q) + 0.8 * np.sin((GX - 0.5) * 46 * near + q * 4 + u * 1.3)
    mx = GX * W + wave * near * 30 * K
    my = line - down * 1.02 - np.abs(wave) * near * 34 * K
    full = face + halo * 0.8
    water = cv2.remap(full, mx.astype(np.float32), my.astype(np.float32), cv2.INTER_LINEAR)
    glint = np.clip(wave * 0.5 - 0.62, 0, 1)[..., None] * wide(full, 90 * K, 12)[::-1] * 1.6
    img += (water * (0.62 - 0.36 * near)[..., None] + glint) * (GY * H >= line)[..., None]
    say = soft(u, 1.15, 1.9)
    words_ = words("Get it right in grey.", SG, int(38 * K), [470, 100])
    lay(img, words_, (W - words_.shape[1]) / 2 + 4 * K, line + 176 * K + (1 - say) * 12 * K, (0.95, 0.95, 0.94), say)
    img = motes(img, t, 60, (0.9, 0.8, 0.9), seed=12, speed=0.006, bright=0.25)
    return bloom(img, 0.25, 0.8) * (1 - soft(t, END - 0.55, END - 0.05))


def picture(t):
    if t < TRAIN:
        img = stage(t, max(0.0, t - TALK))
    elif t < FREEZE:
        # Time runs, slows down, and stops.
        u = t - TRAIN
        clock = 1.0 + u if u < 2.7 else 3.7 + 0.25 * soft(u, 2.7 - 0.12, FREEZE - TRAIN)
        i = min(int(HOLD * FPS), int(clock * FPS + 1e-3))
        go = (t - (TRAIN + 1.25)) / 1.05
        img = grey(i) if go <= 0 else plan(i) if go >= 1.02 else beam(t, i, go)
        img = bloom(img, 0.35, 0.72)
    elif t < FILM:
        img = stack(t)
    elif t < REACT:
        img = cinema(t)
    elif t < TITLE:
        img = stage(t, 18.8 + t - REACT)
    else:
        img = title(t)
    # The first frame of a picture is a little too bright, as when a gate opens.
    for cut in (TRAIN, REACT):
        if cut <= t < cut + 0.13:
            img = img * (1 + 0.5 * (1 - (t - cut) / 0.13))
    return (finish(img, t, W, H) * 255 + 0.5).astype(np.uint8)


def run(picture, end):
    """Draws stills at some seconds, or a run of frames into a file."""
    if REST and REST[0] == "@":
        for second in REST[1:]:
            cv2.imwrite(f"{OUT}/{float(second):05.2f}.jpg", cv2.cvtColor(picture(float(second)), cv2.COLOR_RGB2BGR), [cv2.IMWRITE_JPEG_QUALITY, 90])
    else:
        a, b = (float(REST[0]), float(REST[1])) if len(REST) > 1 else (0, end)
        pipe = subprocess.Popen(["ffmpeg", "-y", "-v", "error", "-f", "rawvideo", "-pix_fmt", "rgb24", "-s", f"{W}x{H}", "-r", str(FPS), "-i", "-",
                                 "-c:v", "libx264", "-preset", "medium", "-crf", "15", "-pix_fmt", "yuv420p", OUT], stdin=subprocess.PIPE)
        for f in range(round(a * FPS), round(b * FPS)):
            pipe.stdin.write(picture(f / FPS).tobytes())
        pipe.stdin.close()
        sys.exit(pipe.wait())


if __name__ == "__main__":
    run(picture, END)
