"""The one minute cut, rough: grey plans, parts of the last cut and words on the screen, to judge order and pace.

rough.py <last cut> <guide of the run> <voices> <effects> <clay frames> <fonts> <out.mp4>
"""

import pathlib
import subprocess
import sys

import cv2
import numpy as np
from PIL import Image, ImageDraw, ImageFont

sys.path.insert(0, str(pathlib.Path(__file__).parent.parent))
sys.path.insert(0, str(pathlib.Path(__file__).parent.parent / "clay"))
from tape import SR, fade, high, level, load, low
from turn import Turn

OLD, RUN, VOICES, FX, CLAY, FONTS, OUT = sys.argv[1:8]
W, H, FOOT, FPS, END = 1280, 536, 64, 24, 60.0
BLUE, RED, GOLD = (120, 165, 255), (255, 120, 100), (255, 206, 120)
font = {s: ImageFont.truetype(f"{FONTS}/sg.ttf", s) for s in (18, 26, 34, 52)}

# From, to, where the picture comes from, its first second, and what will be there in the end.
SHOTS = [
    (0.0, 13.7, "run", 0.0, "One unbroken shot. To be filmed: hyper-real people and places"),
    (13.7, 15.6, "black", 0, ""),
    (15.6, 18.9, "slow", 35.25, "New Red, Blue and set, in real clay and light"),
    (18.9, 20.8, "old", 39.3, "New Red, Blue and set, in real clay and light"),
    (20.8, 25.8, "worlds", 0, "Grey plan on the left, film on the right"),
    (25.8, 34.0, "check", 0, "The shot being written and checked, in a real glass panel"),
    (34.0, 36.4, "old", 61.2, "New Red, Blue and set, in real clay and light"),
    (36.4, 39.6, "old", 65.4, "Every try, in grey"),
    (39.6, 42.0, "old", 68.6, "The fix: one step to the left"),
    (42.0, 48.4, "old", 73.2, "Already filmed"),
    (48.4, 60.0, "clay", 0, ""),
]
# When, voice, from, to, who says it, the words. A line with no voice is new and still to be recorded.
LINES = [
    (15.8, 16.20, 19.30, "b", "I ran the length of a corridor while it tore itself apart."),
    (19.0, 19.94, 21.70, "r", "What was it? A ship?"),
    (20.9, None, 1.2, "b", "A space station."), (22.1, 26.60, 27.55, "b", "A hotel."), (23.2, 28.20, 28.95, "b", "A submarine."), (24.3, None, 1.3, "b", "It was one run."),
    (26.6, 12.32, 15.58, "r", "First time was in grey. It costs nothing in grey."),
    (34.1, 38.22, 40.40, "r", "How many times did you watch me die?"),
    (36.7, 41.10, 42.10, "b", "All morning."),
    (39.7, 42.70, 44.65, "b", "Then you took one step to the left."),
    (43.6, 45.15, 46.95, "b", "She never even flinched."), (45.4, 47.20, 50.20, "r", "Why would she? We'd already died for her."),
]


class Film:
    def __init__(self, path):
        self.cap, self.next, self.img = cv2.VideoCapture(path), -1, None

    def at(self, t):
        want = int(t * FPS + 1e-3)
        if want != self.next:
            if not 0 <= want - self.next < 48:
                self.cap.set(cv2.CAP_PROP_POS_FRAMES, want)
                self.next = want
            while self.next <= want:
                ok, img = self.cap.read()
                self.img = cv2.resize(img, (W, H), interpolation=cv2.INTER_AREA)[:, :, ::-1] if ok else self.img
                self.next += 1
            self.next = want + 1
        return self.img.copy()


old, run, clay = Film(OLD), Film(RUN), Turn(CLAY, 12)


def words(img, text, at, size=26, colour=(255, 255, 255), anchor="ls", k=1.0):
    p = Image.fromarray(img)
    layer = Image.new("RGBA", p.size, (0, 0, 0, 0))
    ImageDraw.Draw(layer).text(at, text, font=font[size], fill=(*colour, int(255 * min(1, max(0, k)))), anchor=anchor)
    p.paste(layer, (0, 0), layer)
    return np.array(p)


CODE = ["const red = actor(\"red\", { at: [0.35, 74.9] });", "const blue = actor(\"blue\", { at: [-0.95, 72.7] });", "red.at(0).go(\"run\").how(\"glances back once\");", "const door = prop(\"hatch\", { shuts: 13.2 });"]


def check(t):
    img = run.at(12.35 + min(t, 3.0) * 0.16 if t < 4.6 else 12.35 + (t - 4.6) * 0.45)
    x0, y0 = 690, 90
    panel = img[y0:y0 + 300, x0:x0 + 550].astype(np.float32)
    img[y0:y0 + 300, x0:x0 + 550] = (cv2.GaussianBlur(panel, (0, 0), 14) * 0.25 + 14).astype(np.uint8)
    for i, line in enumerate(CODE):
        shown = line[: int(max(0, t * 60 - i * 30))].replace("13.2", "13.6" if t > 4.4 else "13.2")
        img = words(img, shown, (x0 + 24, y0 + 48 + i * 34), 18)
    if 2.6 < t < 4.4:
        img = words(img, "Error.  Red, at 12.9 seconds", (x0 + 24, y0 + 206), 26, RED)
        img = words(img, "The body of red is 0.19 m inside the door", (x0 + 24, y0 + 236), 18)
    elif t >= 4.6:
        img = words(img, "0 errors.  0 credits spent.", (x0 + 24, y0 + 216), 26, (140, 230, 170))
    return img


def picture(t):
    a, b, kind, first, note = next(s for s in SHOTS if s[0] <= t < s[1] or s[1] == END)
    s = t - a
    if kind == "run":
        img = run.at(first + s)
        img = words(img, ["Space station", "Hotel", "Submarine"][0 if t < 4.1 else 1 if t < 8.1 else 2], (W // 2, 60), 34, anchor="ms", k=1.6 - abs((t - (0.8 if t < 4.1 else 5 if t < 8.1 else 9)) / 0.9))
    elif kind == "old":
        img = old.at(first + s)
    elif kind == "slow":
        img = old.at(first + s * 0.5)
    elif kind == "worlds":
        n = min(2, int(s / 1.2))
        img = run.at([1.5, 5.6, 9.6][n] + (s - 1.2 * n))
    elif kind == "check":
        img = check(s)
    elif kind == "clay":
        full = clay.at(min(s + 0.05, 7.0))
        img = cv2.resize((full * 255).astype(np.uint8), (W, H), interpolation=cv2.INTER_AREA)
        img = words(img, "Get it right in grey.", (W // 2, 400), 34, anchor="ms", k=(s - 6.0) / 0.5)
        img = words(img, "www.underpaint.xyz", (W // 2, 446), 26, (190, 200, 215), "ms", (s - 7.0) / 0.5)
    else:
        img = np.zeros((H, W, 3), np.uint8)
        img = words(img, "How did they make it?"[: int(s * 18)], (W // 2, H // 2), 52, anchor="mm")
    img = np.vstack([img, np.zeros((FOOT, W, 3), np.uint8)])
    if note:
        img = words(img, note, (24, H + 40), 18, GOLD)
    for i, (when, frm, to, who, line) in enumerate(LINES):
        last = when + (to if frm is None else to - frm) + 0.25
        if when <= t < min(last, LINES[i + 1][0] if i + 1 < len(LINES) else 99):
            img = words(img, line + ("  (new line)" if frm is None else ""), (W - 24, H + 42), 26, BLUE if who == "b" else RED, "rs")
    return img


N = int((END + 0.5) * SR)
talk, hits, music = (np.zeros((N, 2)) for _ in range(3))


def put(bus, x, when):
    i = int(when * SR)
    x = x[: N - i]
    bus[i:i + len(x)] += x


def fx(name, when, db, start=0.0, seconds=None, a=0.01, b=0.4):
    put(hits, level(fade(load(f"{FX}/{name}.mp3", start, seconds), a, b), db), when)


for when, frm, to, _, _ in LINES:
    if frm is not None:
        x = high(fade(load(f"{VOICES}/Vesper.mp3", frm - 0.04, to - frm + 0.1), 0.015, 0.09), 55)
        put(talk, level(x + 0.35 * low(x, 190), -20), when)
for n in range(6):
    fx("steps", 2.3 * n, -21, 0, 2.4, 0.03, 0.08)
fx("groan", 0.0, -25, 0.5, 3.5); fx("crash", 0.1, -19, 0, 1.6, 0.002, 0.8); fx("boom", 0.0, -15); fx("crash", 2.3, -24, 2, 1.8, 0.05, 0.5)
fx("whoosh", 3.0, -19); fx("glass", 5.4, -19, 0, 1.6); fx("glass", 6.6, -18, 0, 1.6); fx("glass", 7.8, -18, 0, 1.6); fx("whoosh", 7.0, -19); fx("dust", 8.6, -20, 0, 1.7); fx("groan", 9.0, -24, 1, 3.4)
fx("slam", 13.55, -10, 0, 1.4, 0.002, 1.0); fx("boom", 13.55, -10)
fx("laser", 28.3, -25, 0, 0.8); fx("slam", 28.4, -24, 0, 0.8); fx("switch", 30.3, -22); fx("whoosh", 30.4, -22)
fx("creak", 39.8, -24, 3, 1.5, 0.2, 0.02); fx("crash", 42.0, -13, 0, 1.7, 0.002, 1.0); fx("boom", 42.0, -12)
for n in range(5):
    fx("slam", 36.4 + 0.6 * n, -22, 0, 0.7)
for n in range(12):
    fx("land", 48.45 + 0.03 * n, -30, 0, 0.4)
fx("whoosh", 51.2, -20); fx("glass", 51.6, -25, 0, 1.6); fx("boom", 52.6, -17)
for a, b, long, db in [(8.0, 0.0, 13.6, -21), (32.0, 15.6, 18.4, -27), (56.0, 34.0, 14.2, -25), (83.4, 48.3, 11.6, -21)]:
    put(music, level(fade(load(f"{VOICES}/score.mp3", a, long), 0.05, 0.3), db), b)
mix = np.tanh((talk + hits + music) * 1.1)
wav = OUT + ".f32"
mix[: int(END * SR)].astype(np.float32).tofile(wav)
pipe = subprocess.Popen(["ffmpeg", "-y", "-v", "error", "-f", "rawvideo", "-pix_fmt", "rgb24", "-s", f"{W}x{H + FOOT}", "-r", str(FPS), "-i", "-", "-f", "f32le", "-ar", str(SR), "-ac", "2", "-i", wav, "-c:v", "libx264", "-preset", "fast", "-crf", "18", "-pix_fmt", "yuv420p", "-c:a", "aac", "-b:a", "192k", "-movflags", "+faststart", "-shortest", OUT], stdin=subprocess.PIPE)
for f in range(int(END * FPS)):
    pipe.stdin.write(np.ascontiguousarray(picture(f / FPS)).tobytes())
pipe.stdin.close()
pipe.wait()
pathlib.Path(wav).unlink()
