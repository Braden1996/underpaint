"""Sound for the first look. mix.py <voices> <effects> <cast> <out.wav>"""
import json
import subprocess
import sys

import numpy as np

VOICES, FX, CAST, OUT = sys.argv[1:5]
SR, END = 48000, 28.4
TALK, TRAIN, FREEZE, DIVE, FILM, REACT, TITLE = 0.9, 6.9, 10.1, 15.0, 16.4, 19.9, 24.3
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


def stops(x, last):
    """The end of a tape that is stopped by hand."""
    n = int(last * SR); head, tail = x[:-n], x[-n:]
    speed = np.linspace(1, 0, n) ** 1.3
    at = np.minimum(np.cumsum(speed), n - 1)
    slow = np.stack([np.interp(at, np.arange(n), tail[:, c]) for c in (0, 1)], 1)
    return np.vstack([head, slow * np.linspace(1, 0.25, n)[:, None]])


buses = {name: np.zeros((int(END * SR) + SR * 6, 2)) for name in ("talk", "music", "world", "hits")}


def add(bus, x, at, pan=0.0):
    a = int(at * SR)
    x = x * np.sqrt([1 - max(0, pan), 1 + min(0, pan)])
    if a < 0:
        x, a = x[-a:], 0
    x = x[: len(buses[bus]) - a]
    buses[bus][a:a + len(x)] += x


# Lines: which one, when, and from which side.
words = json.load(open(f"{VOICES}/{CAST}.json"))
SAYS = [("stunts", 3, TALK + 0.25, 0.3), ("arms", 4, TALK + 2.4, -0.3), ("harder", 5, TALK + 4.3, 0.3), ("me", 0, TRAIN + 0.25, 0.1),
        ("horse", 6, FILM + 0.45, 0.2), ("good", 21, REACT + 0.25, -0.2), ("fine", 22, REACT + 2.45, 0.2)]
SEGMENTS = json.load(open(f"{VOICES}/segments.json"))[CAST]
for name, index, at, pan in SAYS:
    a, b = SEGMENTS[index]
    one = fade(load(f"{VOICES}/{CAST}.mp3", max(0, a - 0.06), b - a + 0.2), 0.02, 0.1)
    one = level(high(one, 85), -17)
    add("talk", room(one, 0.55, 0.10), at - 0.06, pan)

# The stage: three switches, and tubes that hum.
for at, pan in ((0.10, -0.5), (0.40, 0.5), (0.72, 0)):
    add("hits", level(load(f"{FX}/switch.mp3", 0, 3), -21), at, pan)
for a, b in ((0.12, TRAIN), (REACT, TITLE)):
    add("world", fade(level(load(f"{FX}/neon.mp3", 2, b - a), -41), 0.05, 0.05), a)
add("music", fade(level(load(f"{VOICES}/m_talk.mp3", 0, TRAIN - 1.0), -29), 0.4, 0.08), 1.0)
add("music", fade(level(load(f"{VOICES}/m_talk.mp3", 7, TITLE - REACT), -29), 0.1, 0.1), REACT)

# The train. Everything slows down with the picture and stops.
run = FREEZE - TRAIN + 0.12
for path, start, db in ((f"{FX}/horse.mp3", 1.0, -22), (f"{FX}/train.mp3", TRAIN_LOUD := 13.0, -23)):
    add("world", fade(stops(level(load(path, start, run), db), 0.55), 0.01, 0.02), TRAIN)
add("music", fade(stops(level(load(f"{VOICES}/m_west.mp3", 0, run), -19), 0.6), 0.01, 0.02), TRAIN)
add("hits", level(load(f"{FX}/boom.mp3"), -20), TRAIN)
add("hits", level(load(f"{FX}/laser.mp3", 0, 2.2), -25), TRAIN + 1.2)
add("hits", level(load(f"{FX}/slow.mp3"), -24), FREEZE - 4.55)
add("hits", level(load(f"{FX}/boom.mp3"), -13), FREEZE + 0.03)

# Inside the stopped second: a deep note, glass, and one bell for each sheet.
long = FILM - FREEZE
t = np.arange(int(long * SR)) / SR
swell = np.minimum(1, t / 1.2) * (1 - 0.0 * t)
deep = np.stack([np.sin(2 * np.pi * 55 * t) + 0.5 * np.sin(2 * np.pi * (82.4 + d) * t) + 0.22 * np.sin(2 * np.pi * (110 - d) * t) for d in (0.0, 0.31)], 1)
add("world", fade(level(deep * swell[:, None] * (0.8 + 0.2 * np.sin(2 * np.pi * 0.31 * t))[:, None], -27), 0.6, 0.03), FREEZE + 0.05)
add("hits", level(load(f"{FX}/glass.mp3"), -28), FREEZE + 0.35)
for n, note in enumerate((330.0, 440.0, 659.3)):
    s = np.arange(int(3.2 * SR)) / SR
    bell = sum(g * np.sin(2 * np.pi * note * k * s) * np.exp(-s * d) for k, g, d in ((1, 1, 1.7), (2.01, 0.5, 2.6), (3.02, 0.28, 4.2), (5.4, 0.14, 8)))
    add("hits", room(level(np.stack([bell, bell], 1), -26), 1.8, 0.35), 11.32 + 0.95 * n, (-0.5, 0, 0.5)[n])
    add("hits", level(load(f"{FX}/switch.mp3", 0, 2), -29), 11.30 + 0.95 * n, (-0.5, 0, 0.5)[n])
rise = rng.normal(0, 1, (int(1.75 * SR), 2)); u = np.linspace(0, 1, len(rise))[:, None]
add("hits", fade((high(rise, 300) * (1 - u) + high(rise, 2600) * u) * u ** 2.4 * 0.10, 0.1, 0.02), FILM - 1.75)
for at in (15.62, 15.98):
    add("hits", level(load(f"{FX}/whoosh.mp3"), -19), at - 0.35)

# The finished picture: all of it comes back at once.
rest = REACT - FILM
add("hits", level(load(f"{FX}/boom.mp3"), -12), FILM)
for path, start, db in ((f"{FX}/horse.mp3", 5.0, -21), (f"{FX}/train.mp3", TRAIN_LOUD + 4, -21), (f"{FX}/dust.mp3", 0, -30)):
    add("world", fade(level(load(path, start, rest), db), 0.02, 0.12), FILM)
add("music", fade(level(load(f"{VOICES}/m_west.mp3", 4.5, rest), -17), 0.01, 0.12), FILM)

# The name.
add("hits", room(level(load(f"{FX}/boom.mp3"), -14), 2.5, 0.3), TITLE + 0.05)
add("hits", level(load(f"{FX}/glass.mp3"), -27), TITLE + 0.2)
s = np.arange(int(4.2 * SR)) / SR
pad = np.stack([sum(np.sin(2 * np.pi * f * (1 + d) * s) / (1 + i * 0.5) for i, f in enumerate((110, 164.8, 220, 277.2, 329.6))) for d in (0.0006, -0.0006)], 1)
add("music", room(fade(level(low(pad, 900), -26), 0.5, 1.2), 1.5, 0.3), TITLE + 0.05)

# Everything steps back while somebody talks.
power = np.abs(buses["talk"]).max(1)
n = int(0.02 * SR); env = power[: len(power) // n * n].reshape(-1, n).max(1)
duck = np.ones(len(env)); hold = 0.0
for i, e in enumerate(env):
    hold = max(hold * 0.90, min(1.0, e * 14)); duck[i] = 1 - 0.52 * hold
duck = np.interp(np.arange(len(power)), np.arange(len(env)) * n, duck)[:, None]
mix = buses["talk"] + (buses["music"] + buses["world"]) * duck + buses["hits"] * (0.5 + 0.5 * duck)
mix = mix[: int(END * SR)]
mix[-int(0.4 * SR):] *= np.linspace(1, 0, int(0.4 * SR))[:, None]
mix = np.tanh(mix * 1.6) / 1.6
subprocess.run(["ffmpeg", "-y", "-v", "error", "-f", "f32le", "-ar", str(SR), "-ac", "2", "-i", "-", "-af", "loudnorm=I=-16:TP=-1.5:LRA=14", "-ar", str(SR), OUT],
               input=mix.astype(np.float32).tobytes(), check=True)
print("wrote", OUT, "talk", [round(at, 2) for _, _, at, _ in SAYS])
