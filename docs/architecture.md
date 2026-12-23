# Architecture

Underpaint is a compiler for shots. A scene goes in, findings and pictures come out, and the same scene always gives
the same bytes.

## Layers

A crate may depend only on layers above it. `sgt check` enforces the list in `sergeant.jsonc`.

| Layer | Crate               | Owns                                                                                        |
| ----- | ------------------- | ------------------------------------------------------------------------------------------- |
| 1     | `underpaint_schema` | Every type an agent can write, JSON and MessagePack, the JSON Schema                        |
| 2     | `underpaint_motion` | Where everybody and everything is at any second: walks, poses, hands, doors, falling things |
| 2     | `underpaint_script` | The TypeScript types, printed from the schema, and the helpers beside them                  |
| 3     | `underpaint_camera` | From "medium, over his shoulder" to a camera, and how it follows                            |
| 4     | `underpaint_facts`  | What a shot shows, in numbers and words: place, size, distance, how much is hidden          |
| 4     | `underpaint_draw`   | The rich film, the clay film, contact sheets and overhead plans                             |
| 5     | `underpaint_lint`   | The rules, the expectations, and the search for a camera that works                         |
| 6     | `underpaint_pack`   | Prompt and request for one video model, its limits, and the review of what comes back       |
| 7     | `underpaint_cli`    | The command, its reports and its exit codes                                                 |

Physics and exports to OpenTimelineIO and OpenUSD are designed and not in the repository. Each is added with its first working part, never
as an empty folder.

## One set of facts

The check, the prompt and the review all ask `underpaint_facts` where somebody is in the picture. So the prompt cannot say "Osric on the left"
when the check proved that he is on the right, and the list for the finished video asks for exactly what was planned.

## Two pictures of one moment

`underpaint_motion` gives one moment. `underpaint_draw` paints it in two ways.

- **Rich**, for people. Triangles, one sun or moon with a shadow picture, six shadow pictures for each lamp, materials worked out from the
  place on the surface in metres. A pattern finer than a pixel is left out, so that nothing flickers.
- **Clay**, for the model. One flat colour for each person. Walls are dark, furniture lighter, small things pale, so that a room can be read without
  any texture. Eyes and a mouth appear only when a head fills more than 16% of the picture, because only then does the way somebody
  looks matter.

## One source of truth

The Rust types in `underpaint_schema` are the format. The JSON Schema and the TypeScript types are printed from them. An editor, the linter and the renderer therefore cannot disagree about what a field means.

## Two ways to store a scene, one for movement

A prototype read each format many times on a machine with four processor cores.

| What                                  | JSON           | MessagePack     | Plain numbers   |
| ------------------------------------- | -------------- | --------------- | --------------- |
| A scene: 3 people, 200 props, 6 shots | 23 kB, 0.13 ms | 20 kB, 0.08 ms  |                 |
| Its movement: 3 people for 240 frames | 659 kB, 2.7 ms | 299 kB, 0.47 ms | 239 kB, 0.08 ms |

- **JSON** is what agents and people read, and what Git compares.
- **MessagePack** is what programs exchange. It keeps the names of fields, which costs a third more bytes than leaving
  them out, so that a newer program can still read an older scene.
- **Plain numbers** (32-bit, one column for each joint) hold movement, because a program can use them straight from the
  disk with nothing to read first.

## Why agents write TypeScript

Language models have seen far more ordinary code than tool calls. Cloudflare and Anthropic both report that an agent does
better when it writes a program against a typed library than when it calls many tools one by one
([Cloudflare](https://blog.cloudflare.com/code-mode/), [Anthropic](https://www.anthropic.com/engineering/code-execution-with-mcp)).
A program can also place fifty fence posts in one line, and an actor's script can work out its own times.

`underpaint init` writes one file with all types and helpers beside the scene, so there is nothing to install. The command runs a scene with the
person's own Node or Bun and reads the scene that it exports. **A script is a program with the rights of the person who starts it.** Run only
scripts that you would run anyway. A `.json` scene cannot do anything but be a scene.

## Bodies

A walk is worked out from its length, its pace and the height of the person, so that a planted foot never slides. Hands are solved backwards: the
scene says that a fist lands on a head at 10.8 seconds, and arm, shoulder and back follow. Then the check measures how far the palm is
from its goal, and reports a gap above 4 centimetres.

Limits on joints do not make a walk look natural. They only make it possible. Recorded people make it natural. So the next step is
recorded clips under free licences, bent to the same goals and measured by the same rules.

## Rules for the whole system

- **Any frame first.** A stage is a function of time. No frame needs the one before it, so every core can draw at once.
- **The same everywhere.** Sines come from one library and not from the system. A test compares the bytes of a rich and a clay
  frame of every shot in the tavern on Linux, macOS and Windows. No clock, no unseeded random numbers, no order from a hash map. Tests compare bytes.
- **Never silent.** What cannot be done is a finding and not a guess.
- **Measured, not claimed.** After the camera is placed, the frame is measured, and the report gives the size it found.
- **Nothing leaves the machine.** No telemetry, and no account.
