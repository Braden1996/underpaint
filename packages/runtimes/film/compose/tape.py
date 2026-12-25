"""Reading, levelling and placing sound."""
import subprocess

import numpy as np

SR = 48000
rng = np.random.default_rng(1)


def load(path, start=0.0, seconds=None):
    cut = ["-ss", str(start)] + (["-t", str(seconds)] if seconds else [])
    raw = subprocess.run(["ffmpeg", "-v", "error", *cut, "-i", path, "-f", "f32le", "-ac", "2", "-ar", str(SR), "-"], capture_output=True, check=True).stdout
    return np.frombuffer(raw, np.float32).reshape(-1, 2).copy()


def level(x, db):
    """Sets the loudness of the parts that are not silent."""
    power = (x ** 2).mean(1)
    loud = power > power.max() * 1e-3
    return x * (10 ** (db / 20) / np.sqrt(power[loud].mean() + 1e-12))


def fade(x, a=0.01, b=0.05):
    n, m = min(len(x), int(a * SR) + 1), min(len(x), int(b * SR) + 1)
    x = x.copy(); x[:n] *= np.linspace(0, 1, n)[:, None]; x[-m:] *= np.linspace(1, 0, m)[:, None] ** 1.5
    return x


def spectrum(x, shape):
    """A filter: `shape` gives the share that stays of each frequency."""
    f = np.fft.rfftfreq(len(x), 1 / SR)
    return np.fft.irfft(np.fft.rfft(x, axis=0) * shape(f)[:, None], len(x), axis=0)


low = lambda x, cut: spectrum(x, lambda f: 1 / (1 + (f / cut) ** 4))
high = lambda x, cut: spectrum(x, lambda f: 1 - 1 / (1 + (f / cut) ** 4))


def room(x, seconds, much, dark=5000):
    n = int(seconds * SR)
    tail = rng.normal(0, 1, (n, 2)) * np.exp(-np.linspace(0, 6.9, n))[:, None]
    tail = low(tail, dark); tail[: int(0.012 * SR)] = 0; tail /= np.sqrt((tail ** 2).sum(0))
    size = len(x) + n
    wet = np.fft.irfft(np.fft.rfft(x, size, axis=0) * np.fft.rfft(tail, size, axis=0), size, axis=0)
    return np.vstack([x, np.zeros((n, 2))]) + wet * much
