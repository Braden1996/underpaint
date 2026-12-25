"""Clay turns to glass behind a line of light, and the address lights up under it. turn.py <frames folder> <out.mp4> [<seconds>]

The folder holds clay/ and glass/, each picture named by its time in milliseconds, and dark.png and lit.png: the last view without
and with the light in the address. form.py moves the camera, so nothing here does, but for a slow push at the end.
"""

import glob
import pathlib
import subprocess
import sys
from functools import lru_cache

import cv2
import numpy as np

FPS, SWEEP, BLUE, RED = 24, (2.95, 4.15), np.array([0.16, 0.36, 1.0], np.float32), np.array([1.0, 0.22, 0.12], np.float32)


# The camera stands still from LIGHT on, and the address lights up from the middle outward.
LIGHT = (5.75, 6.9)


class Turn:
    """The picture of the logo being made, `at` any second."""

    def __init__(self, folder: str) -> None:
        self.files = {kind: sorted((int(pathlib.Path(p).stem) / 1000, p) for p in glob.glob(f"{folder}/{kind}/*.png")) for kind in ("clay", "glass")}
        dark, lit = (cv2.imread(f"{folder}/{n}.png")[:, :, ::-1].astype(np.float32) / 255 for n in ("dark", "lit"))
        self.h, self.w = dark.shape[:2]
        self.gain = np.clip(lit - dark - 0.015, 0, 1)
        r = np.random.default_rng(3)
        wave = sum(cv2.resize(r.standard_normal((4 * k, 9 * k)).astype(np.float32), (self.w, self.h), interpolation=cv2.INTER_CUBIC) / k for k in (1, 2, 5, 12))
        x, y = np.meshgrid(np.linspace(0, 1, self.w, dtype=np.float32), np.linspace(0, 1, self.h, dtype=np.float32))
        self.place = x + 0.10 * (y - 0.5) + 0.022 * wave
        self.tint = BLUE + (RED - BLUE) * np.clip(x * 1.3 - 0.15, 0, 1)[..., None]
        self.sparks = r.uniform(size=(170, 5)).astype(np.float32)

    @lru_cache(4)
    def file(self, path: str) -> np.ndarray:
        return cv2.imread(path)[:, :, ::-1].astype(np.float32) / 255

    def held(self, kind: str, t: float) -> np.ndarray:
        """The clay stands still between two steps of the hand."""
        return self.file(max(((at, p) for at, p in self.files[kind] if at <= t + 0.002), default=self.files[kind][0])[1])

    def smooth(self, kind: str, t: float) -> np.ndarray:
        """The glass never does."""
        before = max(((at, p) for at, p in self.files[kind] if at <= t + 0.002), default=self.files[kind][0])
        after = min(((at, p) for at, p in self.files[kind] if at > t + 0.002), default=before)
        k = 0.0 if after[0] <= before[0] else min(1.0, max(0.0, (t - before[0]) / (after[0] - before[0])))
        if after[0] - before[0] < 0.05:  # a picture for every frame: two of them on top of each other would only blur the turn
            k = float(round(k))
        return self.file(before[1]) if k < 0.03 else self.file(before[1]) * (1 - k) + self.file(after[1]) * k

    def at(self, t: float) -> np.ndarray:
        k = (t - SWEEP[0]) / (SWEEP[1] - SWEEP[0])
        clay = self.held("clay", t) if k < 1.35 else None
        if k <= 0:
            img = clay
        else:
            glass = self.smooth("glass", t)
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
        push = max(0.0, t - LIGHT[0])
        z = 1 + 0.006 * push * push / (push + 1.5)
        m = np.array([[z, 0, self.w / 2 * (1 - z)], [0, z, self.h / 2 * (1 - z)]], np.float32)
        return np.clip(cv2.warpAffine(np.clip(img, 0, 1), m, (self.w, self.h), flags=cv2.INTER_CUBIC, borderMode=cv2.BORDER_REFLECT), 0, 1)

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
    turn, end = Turn(sys.argv[1]), float(sys.argv[3]) if len(sys.argv) > 3 else 9.6
    pipe = subprocess.Popen(["ffmpeg", "-y", "-v", "error", "-f", "rawvideo", "-pix_fmt", "rgb24", "-s", f"{turn.w}x{turn.h}", "-r", str(FPS), "-i", "-", "-c:v", "libx264", "-crf", "15", "-pix_fmt", "yuv420p", "-movflags", "+faststart", sys.argv[2]], stdin=subprocess.PIPE)
    for f in range(int(end * FPS)):
        pipe.stdin.write((turn.at(f / FPS) * 255 + 0.5).astype(np.uint8).tobytes())
    pipe.stdin.close()
    pipe.wait()
