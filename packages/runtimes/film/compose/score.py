"""The sound of the film. score.py <voices> <effects> <out.wav>

<voices> holds Vesper.mp3 (the script), next.mp3 (the last lines) and score.mp3 (the music).
"""
import subprocess
import sys

import numpy as np

from tape import SR, fade, high, level, load, low, room

VOICES, FX, OUT = sys.argv[1:4]
# The check and the train each stay longer than their place in LINES and MUSIC. Everything after them moves.
LATER = [(19.9, 2.2), (32.0, 1.3)]
END, TITLE, N = 101.6 + 3.5, 92.4, int(109 * 48000)

# Film second, file, from, to, who.
LINES = [
    (2.40, "Vesper", 0.00, 2.14, "b"), (5.10, "Vesper", 2.68, 5.38, "r"), (9.00, "Vesper", 6.02, 8.94, "r"), (12.12, "Vesper", 9.50, 11.78, "b"),
    (16.40, "Vesper", 12.32, 15.58, "r"), (32.40, "Vesper", 16.20, 19.30, "b"), (36.00, "Vesper", 19.94, 21.70, "r"), (38.32, "Vesper", 22.20, 23.00, "b"),
    (39.72, "Vesper", 25.15, 26.00, "b"), (41.22, "Vesper", 26.60, 27.55, "b"), (43.00, "Vesper", 28.20, 29.45, "b"), (46.20, "Vesper", 29.66, 31.75, "r"),
    (49.00, "Vesper", 32.00, 37.95, "b"), (57.75, "Vesper", 38.22, 40.40, "r"), (60.45, "Vesper", 41.10, 42.10, "b"), (64.90, "Vesper", 42.70, 44.65, "b"),
    (70.60, "Vesper", 45.15, 46.95, "b"), (72.95, "Vesper", 47.20, 50.20, "r"), (77.15, "next", 0.00, 0.84, "b"), (78.15, "next", 1.50, 2.44, "r"),
    (82.55, "next", 2.90, 3.92, "b"), (83.45, "next", 4.48, 6.40, "b"), (86.75, "next", 8.70, 10.45, "r"),
]
# Where the music comes from, where it goes, how long, how loud.
MUSIC = [(8.0, 8.0, 28.8, 0), (32.0, 32.0, 16.6, 0), (48.0, 48.6, 6.55, 6), (56.0, 61.6, 14.4, -2), (70.0, 75.9, 9.0, -4), (83.4, 91.7, 11.6, 8)]

talk, hits, music = (np.zeros((N, 2)) for _ in range(3))


def film(when):
    return when + sum(more for begin, more in LATER if when >= begin)


def put(bus, x, when, pan=0.0, still=False):
    i = int((when if still else film(when)) * SR)
    x = x[: N - i] * np.array([min(1, 1 - pan), min(1, 1 + pan)])
    bus[i:i + len(x)] += x


for when, name, a, b, who in LINES:
    x = fade(load(f"{VOICES}/{name}.mp3", max(0, a - 0.04), b - a + 0.1), 0.015, 0.09)
    x = high(x, 55)
    x = level(x + 0.35 * low(x, 190), -21)
    put(talk, room(np.tanh(x * 1.5) / 1.5, 0.55, 0.10, 3800), when - 0.04, -0.12 if who == "b" else 0.12)


def fx(name, when, db, start=0.0, seconds=None, a=0.01, b=0.4, pan=0.0, cut=None, wet=0.0, still=False):
    x = level(fade(load(f"{FX}/{name}.mp3", start, seconds), a, b), db)
    x = low(x, cut) if cut else x
    put(hits, room(x, 1.8, wet) if wet else x, when, pan, still)


def ticks(begin, letters, rate, db=-37, every=2, still=False):
    """Keys, one for every other letter."""
    rng = np.random.default_rng(int(begin * 10))
    tick = high(load(f"{FX}/switch.mp3", 0, 0.07), 1800)
    for n in range(0, letters, every):
        put(hits, level(fade(tick, 0.001, 0.05), db + rng.uniform(-4, 2)), begin + n / rate + rng.uniform(0, 0.012), rng.uniform(-0.3, 0.3), still)


# The studio.
fx("switch", 0.12, -25, pan=-0.4); fx("switch", 0.42, -26, pan=0.4); fx("switch", 0.74, -24); fx("neon", 0.15, -40, 0, 7.9, 0.2, 0.3)
# Words become code, code becomes a run.
fx("boom", 8.28, -24); ticks(8.6, 66, 60); ticks(10.05, 230, 210, -39, 7); fx("whoosh", 11.0, -24)
fx("train", 11.2, -28, 2, 3.2, 0.9, 0.04); fx("horse", 11.2, -27, 1, 3.2, 0.7, 0.04, -0.2)
fx("crash", 14.38, -17, 0, 1.2, 0.002, 0.6, wet=0.2); fx("boom", 14.38, -16); fx("slow", 15.1, -29, 0, 1.4, 0.1, 0.5); fx("land", 16.15, -26)
# The check goes over the picture, finds the fault, and the line goes. `still` is a second of the film itself.
fx("whoosh", 15.35, -25, pan=-0.3); fx("laser", 15.45, -25, 0, 0.8); fx("slam", 16.1, -25, 0, 0.8, 0.003, 0.5, cut=2200); fx("switch", 16.55, -25); ticks(16.6, 100, 190, -38, 5)
fx("switch", 19.5, -23); fx("laser", 19.55, -29, 0, 0.6, still=True); fx("glass", 20.0, -24, 0, 1.6, still=True); fx("boom", 20.0, -24, still=True); fx("whoosh", 21.75, -23, still=True)
# The jump, in three layers.
fx("whoosh", 19.7, -21); fx("train", 19.9, -25, 4, 3.3, 0.05, 0.3); fx("horse", 19.9, -25, 3, 3.3, 0.05, 0.3, -0.2); fx("laser", 21.1, -25, pan=-0.2)
fx("slow", 22.55, -23, 0, 1.6, 0.05, 0.5); fx("boom", 23.15, -20)
for n in range(3):
    fx("glass", 24.4 + 0.95 * n, -28, 0, 1.6, pan=-0.4 + 0.4 * n); fx("laser", 24.35 + 0.95 * n, -32, 0, 0.8)
fx("whoosh", 27.75, -18); fx("whoosh", 28.6, -21, pan=0.3); fx("boom", 29.35, -15); fx("train", 29.4, -23, 6, 3.9, 0.02, 0.3); fx("horse", 29.4, -23, 4, 1.4, 0.02, 0.6)
# One run, three films.
fx("groan", 33.3, -27, 1, 2.5, 0.3, 0.2); fx("steps", 33.4, -22, 0, 2.4, 0.05, 0.1); fx("crash", 34.0, -26, 2, 1.8, 0.05, 0.5, cut=2500); fx("laser", 34.25, -26)
for n, when in enumerate((38.2, 39.6, 41.1)):
    fx("slam", when - 0.05, -18 + 0.8 * n, 0, 1.3, 0.003, 0.7, wet=0.15); fx("boom", when - 0.02, -17 + 0.8 * n); fx("steps", when, -29, 0.4 * n, 1.25, 0.02, 0.05)
fx("crash", 38.2, -27, 0, 1.3, 0.02, 0.5, cut=3000); fx("glass", 39.62, -21, 0, 1.4); fx("dust", 41.1, -23, 0, 1.7, 0.02, 0.4)
fx("whoosh", 42.62, -19); fx("boom", 42.85, -16)
# The house, the wrong way.
fx("thunder", 45.6, -29, 0, 8, 0.6, 2); fx("creak", 49.6, -31, 1, 3.8, 0.8, 0.2); fx("creak", 53.6, -23, 3, 1.55, 0.2, 0.02); fx("whoosh", 54.65, -20, b=0.05)
fx("crash", 55.2, -11, 0, 1.7, 0.002, 1.0); fx("boom", 55.2, -11); fx("slam", 55.2, -14)
# All morning.
for n in range(6):
    for again in range(3):
        when = 61.6 + 0.3 * n + 0.42 + 1.15 * again
        if when < 64.5:
            fx(("slam", "crash", "land")[(n + again) % 3], when, -25, 0, 0.5, 0.002, 0.3, pan=(n % 3 - 1) * 0.5, cut=5000)
# The right way.
fx("slam", 64.55, -28, 0, 0.7, 0.003, 0.5, cut=1800); fx("laser", 64.7, -29, 0, 0.6); fx("glass", 66.05, -26, 0, 1.2); fx("switch", 65.8, -23); fx("whoosh", 65.8, -29); fx("laser", 67.05, -27)
fx("creak", 67.2, -24, 4, 1.7, 0.3, 0.02); fx("crash", 68.9, -12, 0, 3.0, 0.002, 2); fx("boom", 68.9, -11); fx("slam", 68.9, -14); fx("dust", 69.5, -29, 0, 3.2, 0.5, 1.6); fx("thunder", 70.0, -31, 2, 5, 0.6, 2)
# One step to the left.
fx("creak", 76.35, -30, 1, 4.4, 0.6, 0.02, 0.2); fx("steps", 79.0, -26, 0, 0.7, 0.02, 0.2, 0.2); fx("whoosh", 80.3, -23, b=0.05)
fx("crash", 80.85, -13, 0, 2.6, 0.002, 1.8); fx("boom", 80.85, -12); fx("slam", 80.85, -15); fx("dust", 81.4, -32, 0, 3, 0.5, 1.6); fx("neon", 81.0, -41, 0, 8, 0.8, 0.3)
# Your turn.
fx("switch", 89.18, -22); ticks(90.85, 10, 14, -30, 1); fx("whoosh", 92.05, -21); fx("boom", TITLE, -13); fx("neon", TITLE, -34, 3, 4, 0.05, 1.2); fx("whoosh", 96.75, -24); fx("glass", 97.0, -29, 0, 2); fx("boom", 97.1, -21); ticks(97.35, 14, 26, -31, 1); fx("glass", 97.95, -31, 0, 1.6, pan=0.2)

for start, when, seconds, gain in MUSIC:
    x = fade(load(f"{VOICES}/score.mp3", start, seconds), 0.12, 0.05 if when == 48.6 else 1.4)
    put(music, x * 10 ** ((gain - 7) / 20), when)

tt = np.arange(N) / SR
drone = sum(np.sin(2 * np.pi * f * tt + p) * g for f, g, p in [(36.7, 0.5, 0), (55.0, 0.28, 1), (73.4, 0.14, 2), (110.0, 0.05, 0.4)]) * (0.7 + 0.3 * np.sin(2 * np.pi * 0.07 * tt))
much = np.interp(tt, [film(x) for x in [0, 1.5, 8, 12, 48, 50, 55.1, 55.3, 57.3, 58.5, 61.6, 76, 80.7, 80.9, 84, 89, 92, 101]], [0, 1, 1, 0.3, 0.3, 1.1, 1.8, 0, 0, 0.7, 0.3, 0.8, 1.2, 0.2, 0.8, 0.6, 0.8, 0])
music += np.stack([drone, np.roll(drone, 900)], 1) * 0.045 * much[:, None]

# Everything steps back a little when somebody speaks, the music most.
said = np.convolve(np.abs(talk).max(1)[::48], np.ones(140) / 140, "same")
said = np.clip(np.interp(np.arange(N), np.arange(len(said)) * 48, said) * 16, 0, 1)[:, None]
mix = talk + hits * (1 - 0.35 * said) + music * (1 - 0.62 * said)
mix = mix[: int(END * SR)]
# After the wall there is nothing at all.
gate = np.interp(tt[: len(mix)], [film(x) for x in (0, 55.9, 56.4, 57.3, 57.31, 200)], [1, 1, 0, 0, 1, 1])
mix *= gate[:, None]
mix[-int(0.6 * SR):] *= np.linspace(1, 0, int(0.6 * SR))[:, None]
subprocess.run(["ffmpeg", "-y", "-v", "error", "-f", "f32le", "-ac", "2", "-ar", str(SR), "-i", "-", "-af", "loudnorm=I=-15:TP=-1.2:LRA=15", "-ar", "48000", OUT],
               input=mix.astype(np.float32).tobytes(), check=True)
