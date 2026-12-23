# Architecture

Underpaint is a compiler for shots. A scene goes in, findings and pictures come out, and the same scene always gives
the same bytes.

## Layers

A crate may depend only on layers above it. `sgt check` enforces the list in `sergeant.jsonc`.

| Layer | Crate                | Owns                                                                   | State                |
| ----- | -------------------- | ---------------------------------------------------------------------- | -------------------- |
| 1     | `underpaint_schema`  | Every type an agent can write, JSON and MessagePack, the JSON Schema   | Works                |
| 2     | `underpaint_motion`  | Where everybody is at any second. Recorded clips come here             | Works, computed walk |
| 3     | `underpaint_camera`  | From "medium, over his shoulder" to a camera, and how it follows       | Works                |
| 4     | `underpaint_lint`    | The rules and their findings                                           | Works                |
| 4     | `underpaint_draw`    | Grey frames, contact sheets and overhead plans                         | Works                |
| 5     | `underpaint_cli`     | The command, its reports and its exit codes                            | Works                |
|       | `underpaint_physics` | Doors, dropped props, cloth and falls, on Rapier's deterministic build | Designed             |
|       | `underpaint_export`  | OpenTimelineIO, OpenUSD and one profile for each video model           | Designed             |
|       | `underpaint_code`    | Runs a TypeScript scene in an engine inside the program                | Designed             |

The designed crates are not in the repository. Each is added with its first working part, never as an empty folder.

## One source of truth

The Rust types in `underpaint_schema` are the format. The JSON Schema is printed from them today, and the TypeScript
types will be. An editor, the linter and the renderer therefore cannot disagree about what a field means.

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

## Why agents will write TypeScript

Language models have seen far more ordinary code than tool calls. Cloudflare and Anthropic both report that an agent does
better when it writes a program against a typed library than when it calls many tools one by one
([Cloudflare](https://blog.cloudflare.com/code-mode/), [Anthropic](https://www.anthropic.com/engineering/code-execution-with-mcp)).
A program can also place fifty fence posts in one line. The program runs in a small engine inside Underpaint, without
files or a network, and what it returns is an ordinary scene.

The planned shape:

```ts
import { scene, wall, person } from "underpaint";

export default scene("the-gate", ({ stage, cast, shot }) => {
  stage.add(wall("gate", { at: [0, 12], size: [3, 0.2, 2.4] }));
  const mara = cast.add(person("mara", { at: [0, 0], height: 1.68 }));
  const guard = cast.add(person("guard", { at: [0, 11], facing: mara }));

  const arrives = mara.walk({ to: guard.inFront(1.5), pace: "walk" });
  shot("arrival", { of: mara, size: "wide", during: arrives });
  shot("guard-waits", { of: guard, over: mara, size: "medium", after: arrives, seconds: 3 });
});
```

Times come from the walk and not from arithmetic, so the two commonest faults cannot be written at all.

## Bodies

Limits on joints do not make a walk look natural. They only make it possible. Recorded people make it natural. So:

1. Movement starts from recorded clips under free licences.
2. Underpaint bends a clip to the scene: feet stay planted, hands reach the lantern, eyes find the guard.
3. The linter measures the result on every frame: joint ranges, turning speed, balance, foot slide, reach, and bodies that
   pass through each other. It reports what the bending broke.

## Rules for the whole system

- **Any frame first.** A stage is a function of time. No frame needs the one before it, so every core can draw at once.
- **The same everywhere.** Sines come from one library and not from the system. A test compares the bytes of four frames on
  Linux, macOS and Windows. No clock, no unseeded random numbers, no order from a hash map. Tests compare bytes.
- **Never silent.** What cannot be done is a finding and not a guess.
- **Measured, not claimed.** After the camera is placed, the frame is measured, and the report gives the size it found.
- **Nothing leaves the machine.** No telemetry, and no account.
