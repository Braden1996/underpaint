"""Red and Blue say their lines in clay: act.py <kit> <python with bpy> <width> <samples> <step>. See `play` in clay/people.py."""

import json
import os
import pathlib
import subprocess
import sys

from plan import plan

HERE = pathlib.Path(__file__).resolve().parent
kit, python, width, samples, step = pathlib.Path(sys.argv[1]), *sys.argv[2:6]
shots, says = plan(kit / "lines")
began = {name: a for name, a, _, _ in shots}
howl = next(facts["howl"] for name, _, _, facts in shots if name == "both") - began["both"]
last = says[12][1] - began["both"]
# Where each looks, in degrees from the camera: [[second, degrees], ...]. One look for one thought, and stillness between them.
ACTS = {
    "blue-1": ("blue", {"blue": [[0, 46], [0.15, 10]]}, {0: "blue"}),
    "red-1": ("red", {"red": [[0, -10], [0.2, -36]]}, {1: "red"}),
    "both": ("both", {"blue": [[0, 8], [0.2, 36], [howl + 0.25, -34]], "red": [[0, -30], [last - 0.35, -4], [howl + 0.95, -52]]}, {11: "blue", 12: "red"}),
}
(kit / "people").mkdir(exist_ok=True)
(kit / "people/step.json").write_text(step)
for name, (who, looks, lines) in ACTS.items():
    begin, end = next((a, b) for n, a, b, _ in shots if n == name)
    parts = {n: {"look": keys, "says": []} for n, keys in looks.items()}
    for i, n in lines.items():
        raw = kit / f"lines/{i:02d}.f32"
        subprocess.run(["ffmpeg", "-y", "-v", "error", "-i", kit / f"lines/{i:02d}.wav", "-ar", "16000", "-ac", "1", "-f", "f32le", raw], check=True)
        parts[n]["says"].append([says[i][1] - begin, str(raw)])
    env = {**os.environ, "PLAY": json.dumps(parts), "SECONDS": str(end - begin + 0.1), "STEP": step}
    subprocess.run([python, HERE.parent / "clay/people.py", who, kit / "people" / name, width, samples], env=env, check=True)
