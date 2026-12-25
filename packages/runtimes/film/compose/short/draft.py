"""Reads the lines aloud with Kokoro, an open voice model that runs on this computer. draft.py <model folder> <out folder>

It writes 00.wav to 12.wav and lines.json, with how long each is. Drafts only: they are there to judge timing before a real voice is made.
"""

import json
import sys

import numpy as np
import soundfile
from kokoro_onnx import Kokoro
from plan import LINES

VOICE = {"blue": "am_michael", "red": "af_heart"}
model, out = Kokoro(f"{sys.argv[1]}/kokoro-v1.0.onnx", f"{sys.argv[1]}/voices-v1.0.bin"), sys.argv[2]
facts = []
for i, (who, words, speed) in enumerate(LINES):
    x, rate = model.create(words, voice=VOICE[who], speed=speed, lang="en-us")
    loud = np.convolve(np.abs(x), np.ones(240) / 240, "same")
    on = np.where(loud > loud.max() * 0.02)[0]
    x = x[max(0, on[0] - 240):on[-1] + 1680]  # keeps the breath at the end of the last sound
    soundfile.write(f"{out}/{i:02d}.wav", x, rate)
    facts.append({"who": who, "words": words, "long": round(len(x) / rate, 3)})
json.dump(facts, open(f"{out}/lines.json", "w"), indent=1)
