"""The one minute cut, worked out from its spoken lines.

Every line is measured first. The shots then get their lengths from the lines, so no cut can fall on a word: `plan` stops if one
would. Only the lines in SPILL may go on into the next shot.
"""

import json
import pathlib

# Who speaks, the words, and how fast the draft voice says them.
LINES = [
    ("blue", "Dawn. Full gallop. Horse to train.", 0.92),
    ("red", "And how did that go?", 0.95),
    ("blue", "First time? I hit the water tower.", 0.92),
    ("blue", "But the first time is in grey. It costs nothing in grey.", 0.95),
    ("blue", "So you move the tower. And then you jump.", 0.95),
    ("red", "Mine is simple. The wall falls. The window goes over me.", 0.95),
    ("blue", "How many times did you die?", 0.95),
    ("red", "All morning.", 0.85),
    ("blue", "Then you took one step to the left.", 0.92),
    ("blue", "She never even flinched.", 0.9),
    ("red", "Why would she? I'd already died for her.", 0.92),
    ("blue", "So. What will they make us do next?", 0.95),
    ("red", "Something with a werewolf.", 0.9),
]
# The line that may cross a cut, before its last word: "jump" is said on the jump.
SPILL = {4}
RUN, SLAM = 16.4, 15.1


def plan(folder):
    """The shots, [name, from, to, facts], and the lines, [index, from, to]."""
    lines = json.loads(pathlib.Path(folder, "lines.json").read_text())
    long = [x["long"] for x in lines]
    shots, says, now = [], [], 0.0

    def say(i, at):
        says.append((i, at, at + long[i]))
        return at + long[i]

    def shot(name, to, **facts):
        nonlocal now
        shots.append((name, now, to, facts))
        now = to

    shot("run", RUN)
    shot("title", now + 2.7)
    # A line brings its own breath along, so the gaps between them are short.
    end = say(0, now + 0.3)
    shot("blue-1", end + 0.1)
    end = say(1, now + 0.05)
    shot("red-1", end + 0.1)
    end = say(2, now + 0.05)
    shot("tower", end + 1.25, hit=end)
    begin = now
    end = say(3, now + 0.2)
    fix = end + 0.1
    end = say(4, fix)
    shot("check-tower", end - lines[4].get("last", 0.42), bad=begin + 0.9, fix=fix + 0.75)
    shot("leap", now + 1.1 + 5.0)
    end = say(5, now + 0.15)
    shot("wrong", end + 1.8, hit=end + 0.15)
    end = say(6, now + 0.05)
    end = say(7, end + 0.1)
    shot("again", end + 0.3)
    begin = now
    end = say(8, now + 0.75)
    shot("check-wall", end + 1.2, bad=begin + 0.45, fix=end - 0.9)
    hit = now + 2.1
    end = say(9, hit + 0.65)
    end = say(10, end + 0.15)
    shot("house", end + 0.2, hit=hit)
    end = say(11, now + 0.25)
    end = say(12, end + 0.2)
    shot("both", end + 2.1, howl=end + 0.15)
    shot("logo", now + 9.6)

    for (_, a, b), (_, c, _) in zip(says, says[1:]):
        assert c >= b + 0.05, "two lines lie on top of each other"
    for i, a, b in says:
        for _, frm, to, _ in shots:
            assert not (a < to - 1e-6 < b) or i in SPILL, f"a cut at {to:.2f} s falls on line {i}"
    return shots, says


if __name__ == "__main__":
    import sys

    for part in plan(sys.argv[1]):
        for row in part:
            print(*(f"{x:.2f}" if isinstance(x, float) else x for x in row), sep="\t")
