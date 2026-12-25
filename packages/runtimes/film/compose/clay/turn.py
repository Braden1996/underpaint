"""Clay turns to glass behind a line of light, and the address comes in under it. turn.py <frames folder> <glass frames a second> <out.mp4> [<seconds>]

The folder holds clay/ and glass/, and, a quarter taller, clay-tall.png, dark.png and lit.png: the table below the name, without
and with the light in the address.
"""

import glob
import subprocess
import sys

import cv2
import numpy as np

FPS, SWEEP, BLUE, RED = 24, (2.95, 4.15), np.array([0.16, 0.36, 1.0], np.float32), np.array([1.0, 0.22, 0.12], np.float32)


# The camera moves down while the address lights up, from the middle outward.
DOWN, LIGHT = (4.0, 5.5), (4.7, 5.7)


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
        table, dark, self.lit = (cv2.imread(f"{folder}/{n}.png")[:, :, ::-1].copy() for n in ("clay-tall", "dark", "lit"))
        self.view, self.h = self.h, table.shape[0]
        self.clay = [np.vstack([a, table[self.view:]]) for a in self.clay]
        self.glass = [np.vstack([a, dark[self.view:]]) for a in self.glass] or [dark]
        self.gain = np.clip(self.lit.astype(np.float32) - dark, 0, 255) / 255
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
            u = (t - LIGHT[0]) / (LIGHT[1] - LIGHT[0])
            if u > 0:
                far = np.abs(np.linspace(-1, 1, self.w, dtype=np.float32)) / 0.42
                on = np.clip((u * 1.25 - far) / 0.12, 0, 1)
                hot = np.exp(-(((u * 1.25 - far) / 0.10) ** 2)) * (u < 1.6)
                gain = self.gain * (on + 1.6 * hot * on)[None, :, None]
                glass = glass + gain + self.glow(gain, 0.004) * 0.55 + self.glow(gain, 0.02) * 0.9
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
        z = max(1.0, (1.08 + 0.05 * (1 - np.exp(-t / 3.0)) + 0.005 * t) * (1 - 0.13 * soft(t, *DOWN)))  # the camera stands back to make room
        down = (self.h - self.view) * 0.92 * soft(t, *DOWN)
        m = np.array([[z, 0, self.w / 2 * (1 - z)], [0, z, self.view * 0.47 * (1 - z) - down * z]], np.float32)
        return np.clip(cv2.warpAffine(np.clip(img, 0, 1), m, (self.w, self.view), flags=cv2.INTER_CUBIC, borderMode=cv2.BORDER_REFLECT), 0, 1)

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
    pipe = subprocess.Popen(["ffmpeg", "-y", "-v", "error", "-f", "rawvideo", "-pix_fmt", "rgb24", "-s", f"{turn.w}x{turn.view}", "-r", str(FPS), "-i", "-", "-c:v", "libx264", "-crf", "15", "-pix_fmt", "yuv420p", "-movflags", "+faststart", sys.argv[3]], stdin=subprocess.PIPE)
    for f in range(int(end * FPS)):
        pipe.stdin.write((turn.at(f / FPS) * 255 + 0.5).astype(np.uint8).tobytes())
    pipe.stdin.close()
    pipe.wait()
