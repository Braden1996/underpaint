# The brand film

Everything that makes the Underpaint film, apart from what Higgsfield sends back.

| Folder | What it holds |
| --- | --- |
| `scenes/` | The film's scenes, in TypeScript, as any Underpaint scene |
| `renderer/layers.patch` | Extra layers from the renderer: blobs in the light of the set, a wet floor, and depth |
| `render.sh` | Draws every layer as numbered frames |
| `compose/` | Focus, glow, smoke, glass sheets, the wall of light, and the sound mix |
| `film.sh` | Puts the picture and the sound together |

The scenes import the typed helpers that `underpaint init` writes, so copy `scenes/` into a folder made by it.

Takes, voices, music and sound effects are not in git. They are large, and some of their licences do not allow it.
