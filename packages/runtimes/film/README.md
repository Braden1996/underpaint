# The brand film

Everything that makes the Underpaint film, apart from what Higgsfield sends back.

| Folder | What it holds |
| --- | --- |
| `scenes/` | The film's scenes, in TypeScript, as any Underpaint scene |
| `renderer/layers.patch` | Extra layers from the renderer: blobs in the light of the set, a wet floor, and depth |
| `render.sh` | Draws every layer as numbered frames. The takes that come back go beside them, as `take-train` and so on |
| `compose/cut.py` | The film, second by second: which picture, which words on it, and when |
| `compose/panel.py` | Type that comes into focus, liquid glass, the code editor, and the logo |
| `compose/leap.py`, `compose/fx.py` | The studio, the train in three layers, and the light, glass and smoke under them |
| `compose/score.py` | Every line, sound effect and piece of music, and when |
| `film.sh` | Puts the picture and the sound together |

`render.sh` reads two switches from the scenes. `FAIL=1` puts a water tower in the way of the jump. `WRONG=1` stands Red on the wrong mark, and `VIEW=1` to `4` watches the wall fall from somewhere else.

The scenes import the typed helpers that `underpaint init` writes, so copy `scenes/` into a folder made by it.

Takes, voices, music and sound effects are not in git. They are large, and some of their licences do not allow it.
