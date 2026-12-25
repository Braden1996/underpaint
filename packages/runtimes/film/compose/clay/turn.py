"""Clay turns to glass behind a line of light, and the address comes in under it. turn.py <frames folder> <glass frames a second> <out.mp4> [<seconds>]"""

import glob
import os
import subprocess
import sys

import cv2
import numpy as np
from PIL import Image, ImageDraw, ImageFont

FPS, SWEEP, BLUE, RED = 24, (2.95, 4.15), np.array([0.16, 0.36, 1.0], np.float32), np.array([1.0, 0.22, 0.12], np.float32)


HERE = os.path.dirname(os.path.abspath(__file__))
RISE, LINES = (4.15, 5.35), (("www.underpaint.xyz", 46, 560, 0.705, 4.75, (0.957, 0.945, 0.918)), ("Free and open source", 24, 460, 0.795, 5.35, (0.66, 0.67, 0.70)))


def soft(t: float, a: float, b: float) -> float:
    k = min(1.0, max(0.0, (t - a) / (b - a)))
    return k * k * k * (10 - 15 * k + 6 * k * k)


def load(folder: str) -> list[np.ndarray]:
    return [cv2.imread(p)[:, :, ::-1].copy() for p in sorted(glob.glob(folder + "/*.png"))]


class Turn:
    """The picture of the logo being made, `at` any second."""

    def __init__(self, folder: str, rate: float) -> None:
        self.clay, self.glass, self.rate = load(folder + "/clay"), load(folder + "/glass"), rate
        self.h, self.w = self.clay[0].shape[:2]
        r = np.random.default_rng(3)
        wave = sum(cv2.resize(r.standard_normal((4 * k, 9 * k)).astype(np.float32), (self.w, self.h), interpolation=cv2.INTER_CUBIC) / k for k in (1, 2, 5, 12))
        x, y = np.meshgrid(np.linspace(0, 1, self.w, dtype=np.float32), np.linspace(0, 1, self.h, dtype=np.float32))
        self.place = x + 0.10 * (y - 0.5) + 0.022 * wave
        self.tint = BLUE + (RED - BLUE) * np.clip(x * 1.3 - 0.15, 0, 1)[..., None]
        self.sparks = r.uniform(size=(170, 5)).astype(np.float32)

    def at(self, t: float) -> np.ndarray:
        clay = self.clay[min(len(self.clay) - 1, max(0, int(t * 12 + 1e-3)))].astype(np.float32) / 255
        k = (t - SWEEP[0]) / (SWEEP[1] - SWEEP[0])
        if k <= 0:
            img = clay
        else:
            glass = self.glass[min(len(self.glass) - 1, max(0, int((t - 3) * self.rate + 1e-3)))].astype(np.float32) / 255
            if k >= 1.35:
                img = glass
            else:
                d = self.place - (-0.12 + 1.24 * k)
                past = np.clip(0.5 - d / 0.012, 0, 1)[..., None]
                edge, warm = np.exp(-((d / 0.007) ** 2))[..., None], np.exp(-np.abs(d) / 0.05)[..., None]
                body = np.clip(clay.mean(2, keepdims=True) * 2.6 - 0.35, 0, 1)
                hot = clay + self.tint * warm * body * 1.7
                img = hot * (1 - past) + (glass * (1 + 1.6 * warm) + self.tint * 0.10 * warm) * past
                light = edge * (0.25 + 1.5 * body) * (0.55 * self.tint + 0.6)
                light = light + self.fly(t, k)
                img = img + light + self.glow(light + self.tint * warm * body * 0.5, 0.012) * 1.1 + self.glow(light, 0.05) * 1.3
        z = max(1.0, (1.08 + 0.05 * (1 - np.exp(-t / 3.0)) + 0.005 * t) * (1 - 0.13 * soft(t, *RISE)))  # the camera stands back to make room
        m = np.array([[z, 0, self.w / 2 * (1 - z)], [0, z, self.h * 0.47 * (1 - z)]], np.float32)
        m[1, 2] -= 0.065 * self.h * soft(t, *RISE)
        img = cv2.warpAffine(np.clip(img, 0, 1), m, (self.w, self.h), flags=cv2.INTER_CUBIC, borderMode=cv2.BORDER_REFLECT)
        return np.clip(self.address(img, t), 0, 1)

    def address(self, img: np.ndarray, t: float) -> np.ndarray:
        """Two lines on the same middle as the name. Every letter comes into focus just after the one before it."""
        for n, (text, size, weight, y, when, colour) in enumerate(LINES):
            if t < when:
                continue
            u = self.w / 1920
            font = ImageFont.truetype(HERE + "/../../fonts/sg.ttf", round(size * u))
            font.set_variation_by_axes([weight if a["name"] in (b"Weight", "Weight") else a["default"] for a in font.get_variation_axes()])
            cat, gap = (round(28 * u), round(12 * u)) if n else (0, 0)
            x = (self.w - font.getlength(text) - cat - gap) / 2
            top, tall = int(y * self.h - size * u), int(2 * size * u)
            ink = np.zeros((tall, self.w), np.float32)
            if cat:
                sign = cv2.resize(cv2.imread(HERE + "/../marks/github.png", cv2.IMREAD_UNCHANGED)[:, :, 3], (cat, cat), interpolation=cv2.INTER_AREA)
                ink[(tall - cat) // 2:(tall - cat) // 2 + cat, int(x):int(x) + cat] = sign / 255 * soft(t, when, when + 0.4)
            for i, c in enumerate(text):
                k = soft(t, when + i * 0.028, when + i * 0.028 + 0.45)
                if k <= 0 or c == " ":
                    continue
                one = Image.new("L", (self.w, tall))
                ImageDraw.Draw(one).text((x + cat + gap + font.getlength(text[:i]), tall / 2), c, font=font, fill=255, anchor="lm")
                a = np.asarray(one, np.float32) / 255 * k
                ink = np.maximum(ink, cv2.GaussianBlur(a, (0, 0), 9 * u * (1 - k)) if k < 0.97 else a)
            part = img[top:top + tall]
            img[top:top + tall] = part * (1 - ink[..., None]) + np.float32(colour) * ink[..., None]
        return img

    def glow(self, a: np.ndarray, size: float) -> np.ndarray:
        s = cv2.resize(a.astype(np.float32), (self.w // 4, self.h // 4), interpolation=cv2.INTER_AREA)
        return cv2.resize(cv2.GaussianBlur(s, (0, 0), size * self.w / 4), (self.w, self.h), interpolation=cv2.INTER_LINEAR)

    def fly(self, t: float, k: float) -> np.ndarray:
        """Grains of light thrown off the line."""
        out = np.zeros((self.h, self.w, 3), np.float32)
        for a, b, c, e, f in self.sparks:
            age = t - (SWEEP[0] + (SWEEP[1] - SWEEP[0]) * a)
            if not 0 < age < 0.25 + 0.5 * e:
                continue
            fade = (1 - age / (0.25 + 0.5 * e)) ** 1.5
            x = (-0.12 + 1.24 * a + (0.02 + 0.10 * c) * age) * self.w
            y = (0.30 + 0.42 * b - (0.05 + 0.16 * f) * age + 0.12 * age * age) * self.h
            col = tuple(float(v) for v in (BLUE + (RED - BLUE) * min(1.0, max(0.0, a))) * 0.6 + 0.5)
            cv2.circle(out, (int(x * 8), int(y * 8)), max(4, int(8 * self.w * (0.0004 + 0.0008 * f))), tuple(float(v * fade * 1.6) for v in col), -1, cv2.LINE_AA, 3)
        return out


if __name__ == "__main__":
    turn, end = Turn(sys.argv[1], float(sys.argv[2])), float(sys.argv[4]) if len(sys.argv) > 4 else 7.0
    pipe = subprocess.Popen(["ffmpeg", "-y", "-v", "error", "-f", "rawvideo", "-pix_fmt", "rgb24", "-s", f"{turn.w}x{turn.h}", "-r", str(FPS), "-i", "-", "-c:v", "libx264", "-crf", "15", "-pix_fmt", "yuv420p", "-movflags", "+faststart", sys.argv[3]], stdin=subprocess.PIPE)
    for f in range(int(end * FPS)):
        pipe.stdin.write((turn.at(f / FPS) * 255 + 0.5).astype(np.uint8).tobytes())
    pipe.stdin.close()
    pipe.wait()
