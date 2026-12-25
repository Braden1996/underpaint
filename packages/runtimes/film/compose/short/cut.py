"""The one minute cut in draft: the grey plans, the clay, the two finished shots, the draft voices and every sound.

cut.py <kit> <out.mp4>. The kit is a folder with lines/, journey/, fail/, clay/, wrong-0/ to wrong-4/, wall-clay/, title/, logo/,
people/, train.mp4, house.mp4, fx/ and score.mp3. The panels go through overlay/overlay.cjs, so it needs Node and Playwright.
"""

import glob
import json
import pathlib
import subprocess
import sys
from functools import lru_cache

import cv2
import numpy as np

HERE = pathlib.Path(__file__).resolve().parent
sys.path[:0] = [str(HERE.parent), str(HERE.parent / "clay")]
from plan import LINES, RUN, SLAM, plan
from tape import SR, fade, high, level, load, low, room
from turn import Turn

KIT, OUT = pathlib.Path(sys.argv[1]), sys.argv[2]
W, H, FPS = 1920, 804, 24
SHOTS, SAYS = plan(KIT / "lines")
AT = {name: (a, b, facts) for name, a, b, facts in SHOTS}
END = SHOTS[-1][2]
FILMED = (KIT / "run.mp4").exists()  # until then the run is the grey plan
IMPACT, TOWER = 3.85, 3.38  # when the wall lands, and when the tower is hit, in the time of their scenes
TRIES = 4
RIDE, JUMP = 1.1, 3.75  # how long the clay ride is before the take begins, and when the jump is in the take
FROM = {"fail": 0.708, "clay": 0.0, "wrong-0": 0.0, **{f"wrong-{n}": 2.917 for n in (1, 2, 3, 4)}}  # where each rehearsal starts
BURST = 6.95  # when the werewolf comes through the door, in the filmed run


def soft(t, a, b):
    k = min(1.0, max(0.0, (t - a) / (b - a)))
    return k * k * (3 - 2 * k)


@lru_cache(None)
def files(name):
    found = sorted(glob.glob(f"{KIT}/{name}/*.png") + glob.glob(f"{KIT}/{name}/*.jpg"))
    assert found, f"no frames in {name}"
    return found


@lru_cache(12)
def frame(name, index):
    img = cv2.imread(files(name)[min(len(files(name)) - 1, max(0, index))])
    img = img[:round(img.shape[1] * H / W)]  # an animatic has its captions under the picture
    return cv2.resize(img, (W, H), interpolation=cv2.INTER_CUBIC) if img.shape[:2] != (H, W) else img


@lru_cache(None)
def film(name):
    cap, out = cv2.VideoCapture(f"{KIT}/{name}.mp4"), []
    while (got := cap.read())[0]:
        out.append(cv2.imencode(".jpg", cv2.resize(got[1], (W, H), interpolation=cv2.INTER_CUBIC), [1, 96])[1])
    return out


def take(name, s):
    return cv2.imdecode(film(name)[min(len(film(name)) - 1, max(0, int(s * FPS + 1e-3)))], 1)


def slow(name, s):
    """As `take`, between two pictures, for a take that plays slower than it was filmed."""
    return mix(take(name, s), take(name, s + 1 / FPS), s * FPS % 1)


def rehearsal(name, s):
    """A clay rehearsal at `s` seconds of its scene. Clay moves twelve times a second."""
    return frame(name, int((s - FROM[name]) * 12 + 1e-3))


def moving(name, bad, good, t, fix):
    """The clay thing that was wrong slides to its new place while the camera waits."""
    k = min(1.0, max(0.0, (t - fix - 0.25) / 0.7))
    return bad if k <= 0 else good if k >= 1 else frame(name, round(k * 9))


def mix(a, b, k):
    return a if k <= 0 else b if k >= 1 else cv2.addWeighted(a, 1 - k, b, k, 0)


def shake(img, s, much=16.0):
    """What a blow does to the camera, `s` seconds after it."""
    if not 0 <= s < 0.7:
        return img
    k = much * np.exp(-s * 7)
    m = np.float32([[1.02, 0, -0.01 * W + k * np.sin(s * 71)], [0, 1.02, -0.01 * H + k * np.cos(s * 57)]])
    return cv2.warpAffine(img, m, (W, H), borderMode=cv2.BORDER_REFLECT)


def dim(img, k):
    """Out of focus and darker, for words to stand on."""
    if k <= 0:
        return img
    far = cv2.resize(cv2.GaussianBlur(cv2.resize(img, (W // 4, H // 4), interpolation=cv2.INTER_AREA), (0, 0), 0.3 + 2.2 * k), (W, H), interpolation=cv2.INTER_LINEAR)
    return cv2.convertScaleAbs(far, alpha=1 - 0.25 * k)


noise = cv2.resize(np.random.default_rng(5).standard_normal((14, 32)).astype(np.float32), (W, H), interpolation=cv2.INTER_CUBIC)
PLACE = np.linspace(0, 1, W, dtype=np.float32)[None] + 0.06 * noise


def paint(a, b, k):
    """One stroke of light takes `a` away and leaves `b`."""
    if k <= 0:
        return a
    if k >= 1:
        return b
    d = PLACE - (-0.2 + 1.4 * k)
    past = np.clip(0.5 - d / 0.02, 0, 1)[..., None]
    line = np.exp(-((d / 0.012) ** 2))[..., None] * np.float32([150, 205, 255]) + np.exp(-np.abs(d) / 0.05)[..., None] * np.float32([40, 90, 150])
    return np.clip(a * (1 - past) + b * past + line, 0, 255).astype(np.uint8)


logo = Turn(str(KIT / "logo"))


def picture(name, t):
    a, b, facts = AT[name]
    s = t - a
    if name == "run":
        return take("run", t) if FILMED else shake(frame("journey", int(t * FPS + 1e-3)), t - SLAM, 20)
    if name == "title":
        return cv2.convertScaleAbs(frame("title", int(s * 12)), alpha=soft(s, 0, 0.12))
    if name in ("blue-1", "red-1", "both"):
        return frame(f"people/{name}", int(s * FPS / STEP + 1e-3))
    if name == "tower":
        return shake(rehearsal("fail", TOWER + min(t - facts["hit"], 1.25)), t - facts["hit"], 26)
    if name == "check-tower":
        return dim(moving("move-tower", frame("move-tower", 0), frame("move-tower", 9), t, facts["fix"]), soft(s, 0, 0.4) * (1 - 0.8 * soft(t, b - 0.35, b)))
    if name == "leap":
        return paint(rehearsal("clay", s), take("train", s - RIDE + RIDE * soft(s, 0, RIDE)) if s < RIDE else take("train", s), soft(s, 0.45, RIDE + 0.15))
    if name == "wrong":
        return shake(rehearsal("wrong-0", IMPACT - facts["hit"] + min(t, facts["hit"] + 0.35)), t - facts["hit"], 30)
    if name == "again":
        each = (b - a) / TRIES
        n = min(TRIES - 1, int(s / each))
        u = s - n * each
        return shake(rehearsal(f"wrong-{n + 1}", IMPACT - 0.45 + u), u - 0.45, 24)
    if name == "check-wall":
        return dim(moving("move-red", frame("move-red", 0), frame("move-red", 9), t, facts["fix"]), soft(s, 0, 0.3) * (1 - 0.8 * soft(t, b - 0.35, b)))
    if name == "house":
        # The take is shorter than the words over it, so the dust settles in slow motion.
        after, rest = t - facts["hit"], b - facts["hit"]
        left = len(film("house")) / FPS - 2.83
        s = after if after < 1 else 1 + (left - 1.05) * (after - 1) / (rest - 1)
        return shake(slow("house", 2.83 + s) if after >= 1 else take("house", 2.83 + s), after, 14)
    if name == "logo":
        return cv2.resize((logo.at(s) * 255).astype(np.uint8)[:, :, ::-1], (W, H), interpolation=cv2.INTER_CUBIC)
    raise KeyError(name)


STEP = json.loads((KIT / "people/step.json").read_text())
PANELS = {"check-tower": ("tower", 960, 560), "check-wall": ("wall", 960, 560)}


def panels(folder):
    """The frames that have a panel on them, made at once."""
    jobs = []
    for name, (panel, x, y) in PANELS.items():
        a, b, facts = AT[name]
        for f in range(int(np.ceil(a * FPS)), int(np.ceil(b * FPS))):
            t = f / FPS
            film_, out = f"{folder}/{f}.jpg", f"{folder}/{f}-done.jpg"
            cv2.imwrite(film_, picture(name, t), [1, 95])
            jobs.append({"film": film_, "out": out, "panel": panel, "t": t - a, "bad": facts["bad"] - a, "fix": facts["fix"] - a, "x": x, "y": y})
    pathlib.Path(folder, "jobs.json").write_text(json.dumps(jobs))
    subprocess.run(["node", str(HERE.parent.parent / "overlay/overlay.cjs"), f"{folder}/jobs.json"], check=True)


# Sound ----------------------------------------------------------------------------------------------------------------

N = int((END + 1) * SR)
talk, hits, music = (np.zeros((N, 2)) for _ in range(3))


def put(bus, x, when):
    i = max(0, int(when * SR))
    x = x[: N - i]
    bus[i:i + len(x)] += x


def fx(name, when, db, start=0.0, seconds=None, a=0.01, b=0.4, wet=0.0):
    x = level(fade(load(f"{KIT}/fx/{name}.mp3", start, seconds), a, b), db)
    put(hits, room(x, 2.2, wet) if wet else x, when)


def chase():
    """The run in grey has no sound of its own."""
    t = 0.0
    while t < 13.4:  # the steps come faster once the wolf is there
        fx("steps", t, -23 + (3 if t > 7.4 else 0), 0, 2.2, 0.03, 0.1)
        t += 2.2 if t < 7 else 1.5
    fx("groan", 0.0, -25, 0.5, 3.8); fx("crash", 0.1, -19, 0, 1.6, 0.002, 0.8); fx("boom", 0.0, -15); fx("crash", 2.3, -24, 2, 1.8, 0.05, 0.5)
    fx("whoosh", 3.7, -20); fx("glass", 5.0, -20, 0, 1.6); fx("glass", 6.0, -19, 0, 1.6)
    fx("door", 7.38, -11, 0, 2.2, 0.002, 1.0); fx("boom", 7.4, -11); fx("roar", 7.55, -11, 0, None, 0.01, 0.5, 0.25)
    fx("growl", 8.9, -20, 4, 4.4, 0.2, 0.5, 0.3); fx("whoosh", 8.6, -20); fx("roar", 11.7, -17, 0, None, 0.02, 0.5, 0.5); fx("land", 9.7, -16, 0, 0.5); fx("land", 11.3, -16, 0, 0.5)
    fx("groan", 12.7, -20, 1, 2.4, 0.1, 0.2); fx("slam", SLAM, -9, 0, 1.6, 0.002, 1.0, 0.4); fx("boom", SLAM, -9); fx("roar", SLAM + 0.25, -24, 0, None, 0.02, 0.5, 0.6)


def filmed():
    """The filmed run brings its own steps, breath and screams. The three blows get more weight."""
    put(hits, level(fade(load(f"{KIT}/run.mp4", 0, RUN), 0.02, 0.15), -17), 0)
    fx("boom", 0.0, -16); fx("groan", 0.0, -28, 0.5, 3.8)
    fx("door", BURST, -15, 0, 2.2, 0.002, 1.0); fx("boom", BURST, -12); fx("roar", BURST + 0.2, -15, 0, None, 0.02, 0.5, 0.25)
    fx("slam", SLAM, -12, 0, 1.6, 0.002, 1.0, 0.4); fx("boom", SLAM, -10); fx("roar", SLAM + 0.3, -26, 0, None, 0.02, 0.5, 0.6)


def score():
    for i, a, _ in SAYS:  # whole files: nothing is trimmed off the end of a word
        x = high(load(f"{KIT}/lines/{i:02d}.wav"), 60)
        put(talk, room(level(x + 0.3 * low(x, 190), -17), 0.5, 0.05, 3800), a)
    filmed() if FILMED else chase()
    a = AT["title"][0]
    for n in range(17):
        fx("land", a + 0.1 + 0.1 * n, -27, 0, 0.4)
    hit = AT["tower"][2]["hit"]
    fx("steps", AT["tower"][0], -27, 0, 2.2, 0.05, 0.05); fx("train", AT["tower"][0], -29, 1, 2.4, 0.2, 0.1); fx("slam", hit, -10, 0, 1.0, 0.002, 0.7); fx("boom", hit, -13)
    fx("creak", hit + 0.45, -25, 3, 0.8, 0.1, 0.1)
    a, b, _ = AT["leap"]
    fx("steps", a, -27, 0, 1.2, 0.05, 0.3); fx("whoosh", a + 0.6, -18); fx("train", a + 0.4, -19, 1, b - a, 0.8, 0.6)
    fx("whoosh", a + JUMP - 0.15, -21); fx("land", a + JUMP + 0.8, -15, 0, 0.6)
    hit = AT["wrong"][2]["hit"]
    fx("creak", hit - 1.5, -22, 3, 1.5, 0.3, 0.02); fx("slam", hit, -8, 0, 1.4, 0.002, 1.0); fx("crash", hit, -13, 0, 1.7, 0.002, 1.0); fx("boom", hit, -9); fx("creak", hit + 0.9, -27, 6, 0.8, 0.2, 0.2)
    a, b, _ = AT["again"]
    for n in range(TRIES):
        fx("slam", a + n * (b - a) / TRIES + 0.45, -21, 0, 0.6, 0.002, 0.3)
    for name in PANELS:
        fx("switch", AT[name][2]["bad"], -27); fx("switch", AT[name][2]["fix"], -24); fx("switch", AT[name][2]["fix"] + 0.5, -26)
    hit = AT["house"][2]["hit"]
    fx("creak", hit - 1.5, -22, 3, 1.5, 0.3, 0.02); fx("crash", hit, -12, 0, 1.3, 0.002, 0.9); fx("boom", hit, -10); fx("dust", hit + 0.2, -25, 0, 1.7)
    howl = AT["both"][2]["howl"]
    fx("howl", howl, -17, 0.6, 4.6, 0.15, 1.6, 0.4)
    a = AT["logo"][0]
    fx("boom", a - 0.02, -16)
    for n in range(12):
        fx("land", a + 0.1 + 0.16 * n, -27, 0, 0.4)
    fx("whoosh", a + 2.85, -20); fx("glass", a + 3.3, -27, 0, 1.6); fx("neon", a + 4.75, -24, 0, 1.5, 0.02, 0.6); fx("boom", a + 4.2, -18)
    # The score runs on from one bed to the next: they overlap, and none of them starts or stops on a cut. From `again` to the end it
    # is one piece, which only grows as the wall comes down and the name comes up.
    beds = [(8.0, 0.0, RUN - 0.2, [(0, -21)]), (32.0, AT["blue-1"][0], AT["leap"][0], [(0, -29)]), (8.0, AT["leap"][0], AT["leap"][1], [(0, -22)]),
            (56.0, AT["wrong"][0], AT["wrong"][2]["hit"], [(0, -28)]),
            (83.4 - AT["logo"][0] + AT["again"][0], AT["again"][0], END, [(AT["again"][0], -28), (AT["check-wall"][1] - 1, -28), (AT["house"][2]["hit"], -23), (AT["both"][0], -26), (AT["logo"][0], -21)])]
    whole = high(load(f"{KIT}/score.mp3"), 20)
    whole = whole * 10 ** (-20 / 20) / np.sqrt(np.mean(whole**2))
    for start, begin, stop, marks in beds:
        lap = 0.0 if begin == 0 else 0.45
        x = whole[int((start - lap) * SR):int((start + stop - begin + 0.6) * SR)]
        when = begin - lap + np.arange(len(x)) / SR
        gain = 10 ** ((np.interp(when, [m[0] for m in marks], [m[1] for m in marks]) + 20) / 20)
        put(music, fade(x * gain[:, None], 0.05 + 1.5 * lap, 0.8 if stop < END else 1.8), begin - lap)
    # Everything makes room for words, and a crash most of all: its tail must not cover the line after it.
    voice = np.convolve(np.abs(talk).max(1)[::100], np.ones(120) / 120, "same")
    words = np.interp(np.arange(N), np.arange(len(voice)) * 100, np.clip(voice / 0.03, 0, 1))[:, None]
    return np.tanh((talk + hits * (1 - 0.72 * words) + music * (1 - 0.45 * words)) * 1.05) * 0.66


def main():
    folder = pathlib.Path(OUT).with_suffix("")
    folder.mkdir(parents=True, exist_ok=True)
    panels(folder)
    wav = f"{folder}/sound.f32"
    score()[: int(END * SR)].astype(np.float32).tofile(wav)
    pipe = subprocess.Popen(["ffmpeg", "-y", "-v", "error", "-f", "rawvideo", "-pix_fmt", "bgr24", "-s", f"{W}x{H}", "-r", str(FPS), "-i", "-", "-f", "f32le", "-ar", str(SR), "-ac", "2", "-i", wav,
                             "-c:v", "libx264", "-preset", "fast", "-crf", "17", "-pix_fmt", "yuv420p", "-c:a", "aac", "-b:a", "224k", "-movflags", "+faststart", "-shortest", OUT], stdin=subprocess.PIPE)
    for f in range(int(END * FPS)):
        t = f / FPS
        name = next(n for n, a, b, _ in SHOTS if a <= t < b)
        img = cv2.imread(f"{folder}/{f}-done.jpg") if name in PANELS else picture(name, t)
        pipe.stdin.write(np.ascontiguousarray(img).tobytes())
    pipe.stdin.close()
    assert pipe.wait() == 0


if __name__ == "__main__":
    main()
