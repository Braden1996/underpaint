"""One continuous recording becomes the lines of the cut: take.py <take.wav> <words.json> <out folder>

words.json is [[word, from, to], ...], as heard in the take. A line starts and ends inside the silence round it, never on a word, and
nothing is trimmed: the breath before and after a line stays with it. `last` in lines.json is how long the last word lasts,
from the middle of the silence before it, so that a cut can fall there.
"""

import json
import pathlib
import re
import sys

import numpy as np
from plan import LINES
from scipy.io import wavfile

rate, sound = wavfile.read(sys.argv[1])
sound = sound.astype(np.float32) / 32768
heard = json.loads(pathlib.Path(sys.argv[2]).read_text())
out = pathlib.Path(sys.argv[3])
out.mkdir(parents=True, exist_ok=True)

STEP = rate // 200
loud = np.sqrt(np.convolve(sound**2, np.ones(rate // 50) / (rate // 50), "same"))[::STEP]
quiet = loud < max(0.004, loud.max() * 0.02)


def silences():
    """[from, to] of every silence of 0.12 s or more."""
    found, start = [], None
    for i, still in enumerate([*quiet, False]):
        if still and start is None:
            start = i
        elif not still and start is not None:
            if i - start >= 24:
                found.append((start / 200, i / 200))
            start = None
    return found


def plain(text):
    return re.sub(r"[^a-z']", "", text.lower().replace("gray", "grey"))


STILL = [(0.0, 0.0), *silences(), (len(sound) / rate,) * 2]
at, lines = 0, []
for who, words, _ in LINES:
    said = [plain(w) for w in words.split()]
    assert [plain(w) for w, *_ in heard[at:at + len(said)]] == said, f"the take does not say: {words}"
    first, last = heard[at], heard[at + len(said) - 1]
    at += len(said)
    near = lambda t: min(STILL, key=lambda s: max(s[0] - t, t - s[1], 0) + 0.01 * abs(sum(s) / 2 - t))
    before, after, pause = near(first[1]), near(last[2]), near(last[1])
    a, b = max((before[0] + before[1]) / 2, before[1] - 0.12), min((after[0] + after[1]) / 2, after[0] + 0.3)
    assert a < b, words
    piece = sound[int(a * rate):int(b * rate)].copy()
    edge = int(0.012 * rate)
    piece[:edge] *= np.linspace(0, 1, edge)
    piece[-edge:] *= np.linspace(1, 0, edge)
    n = len(lines)
    wavfile.write(out / f"{n:02d}.wav", rate, (piece * 32767).astype(np.int16))
    lines.append({"who": who, "words": words, "long": round(b - a, 3), "last": round(b - sum(pause) / 2, 3), "from": round(a, 3)})
    print(f"{n:2d} {a:6.2f} {b:6.2f} last {lines[-1]['last']:.2f}  {words}")
(out / "lines.json").write_text(json.dumps(lines))
