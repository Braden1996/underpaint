---
name: fix-findings
description: Settle the errors, warnings and suggestions that underpaint check reports, without breaking the story. Use when a scene fails its check, or when asked to clean up, repair or validate a scene file.
---

# Fix findings

Check a slide, missed grasp or floating runner with `underpaint motion <scene> <new-folder> --preview`. Compare peak frames, the approach and the release. Check what still failed in `motion.json`. A moving camera can change apparent tilt while contact stays the same. Preserve deliberate jumps and impacts.

For a chase or moving support, run `underpaint optimize <scene> <new-folder> --preview`. Inspect `sequence.json` for stance sample counts, peak changes and camera rejections. Check all cuts in `index.html`. A floor seen end-on can make an upright runner look suspended even with perfect contact.

For a suspect crop or obstruction, run `underpaint measure <scene> <new-folder> --shot <id> --watch <name>`. Use the owner's visible fraction and `blocked_by` in `frames.jsonl`. A null fraction means no isolated silhouette. Try `underpaint improve <scene> <another-new-folder> --shot <id> --preview` before changing the performance. Check unresolved risks and deliberate reveals.

For directed scenes fix `invalid-direction` and `missing-look` first. Then fix `scale-drift` and `position-jump` in dimensions and keys,
`lost-carry` at the release, `unsupported-body` over the supporting surface, `early-stop` at the cause and `missing-grip` at the hang's end.
An `onCamera` speaker must pass `unseen-mouth` in every speaking shot even without audio. Inspect both sides of each cut.

1. `underpaint check <file> --json`.
2. Settle them in this order, because the first ones cause the later ones: `duplicate-name`, `unknown-name`, `carried-in-circles`, `keys-out-of-order`,
   `moves-without-cause`, `before-its-cause`, `nothing-holds-it`, `nothing-holds-them`, `stops-in-air`, `does-not-react`, `even-chase`,
   `walk-through`, `walk-pace`, `forced-step`, `limp-fall`, `even-run`, `copied-pose`, `seems-to-float`, `inside-prop`, `not-held`, `out-of-reach`, `misses-seat`, `swings-into`, `rushed-line`, `talk-over`, `unseen-mouth`, `never-filmed`, `time-jump`, `camera-blocked`,
   `hidden-subject`, `out-of-picture`, `unmet`, `head-cut-off`, `crosses-line`, `jump-cut`, `no-acting`, `only-a-feeling`, `literal-word`, `crowded-shot`.
   Before anybody pays: `changes-in-words`, `changes-at-once`, `thin-place`, `seems-to-float`, `copied-pose`, `hard-moment`, `box-hides-face`, `allowed-for-all`. They are warnings for a plan, and `frames` and `pack` refuse the scene until they are settled.
3. After a changed walk, move the actions and shots that follow it by the same number of seconds. In TypeScript this happens by itself.
4. `hard-moment` names a second in which the guide goes soft and no words say what happens. Write the `act`: which way they face, where hands and feet are, what holds their weight. `underpaint fidelity <scene>` lists every shape and blur with its reason, and `still --guide plain` shows it.
5. Check again after each group. Stop when it is quiet, or when only faults that you allowed on purpose are left.

| Finding               | Better than the plain fix                                                                                                         |
| --------------------- | --------------------------------------------------------------------------------------------------------------------------------- |
| `walk-pace`           | If the shot is already long, start the person closer. Do not make a calm person run                                               |
| `changes-in-words`    | `wear` for clothes and `scenery` for places. Taking the word out only hides the change                                            |
| `changes-at-once`     | Let the clothes change where the camera sees all of them, and the place before or after                                           |
| `thin-place`          | Things one could touch, and not adjectives. Ask the person who uses this place                                                    |
| `forced-step`         | Start the walk earlier. The body needs about a second to get going and one to stop                                                |
| `limp-fall`           | Ask why they go down. A door that falls gives a `roll`, a gap a `slide`, a shot a `dive`                                          |
| `even-run`            | Bend the way first: a corner gives the camera something too. Then one glance back                                                 |
| `before-its-cause`    | Take the second from the cause, `kick.at + 0.2`, and not a number of your own                                                     |
| `moves-without-cause` | A `body` if its weight moves it. `movedBy` only for legs, engines and hands                                                       |
| `stops-in-air`        | Delete the keys. One cause and a `body` give one fall                                                                             |
| `nothing-holds-it`    | Ask what carries it. A lamp needs a hook (`joint`), a painting a wire                                                             |
| `nothing-holds-them`  | Ask what each hand and each foot is on. Beside a wall: `hang` with `on`, both hands on the edge, and one lets go only for a wrist |
| `does-not-react`      | What would you do? A step for balance, an arm up, a look. Not a word such as "scared"                                             |
| `even-chase`          | `sprint` from the moment they see the hunter. Before it they may hurry                                                            |
| `copied-pose`         | One `blur` for everybody on that ground, one for what falls, and a little of `"all"`                                              |
| `seems-to-float`      | The camera rolls with the floor, a little later than the people, and stands ahead or behind them. A blur does not settle it       |
| `box-hides-face`      | An `act` that says which way they face, or `shape: "blob"` in `guide`                                                             |
| `no-light`            | What gives the light, from which side, its colour, how hard it is. `underpaint look <scene>` shows what else is open              |
| `no-picture`          | A picture of the empty place from `underpaint plates`, as `image` of the scene                                                    |
| `hard-moment`         | Words for these seconds, and not another blur. Where the exact shape is the story, a blur with `amount` 0 keeps it sharp          |
| `allowed-for-all`     | Take the rule out of every shot, run `check`, and read what it finds. It found our floating people, and nobody saw it             |
| `inside-prop`         | For a fall: turn the person, so that they fall where there is room                                                                |
| `walk-through`        | Two walks round a corner need a point at least 0.3 m clear of the prop                                                            |
| `out-of-reach`        | Move the end of the walk before it, not the time of the reach                                                                     |
| `talk-over`           | Wait for the other to end. If they must cut each other off, leave `file` out for both and mix the voices                          |
| `unseen-mouth`        | A closer size, or a camera on the other side. A line that nobody sees spoken belongs in the soundtrack, without `file`            |
| `rushed-line`         | Cut words first. A shorter line is nearly always the better line                                                                  |
| `unmet`               | Ask which is wrong, the camera or the acting. Never change the expectation to fit the scene                                       |
| `hidden-subject`      | If a person is in the way, moving that person half a metre often gives a better picture                                           |
| `out-of-picture`      | If the camera must stay locked, cut the shot in two, one for each place                                                           |
| `crosses-line`        | A front view of one person between the two shots lets the camera change sides                                                     |
| `jump-cut`            | Cut to what the person looks at                                                                                                   |
| `crosses-line`        | In TypeScript, write both shots with `between`. It cannot cross the line                                                          |
| `head-cut-off`        | A tall person beside a seated one: film over the tall one's shoulder, or go one size wider                                        |
| `no-acting`           | Use `direct-the-acting`. One true small thing is better than a filled-in sentence                                                 |
| `only-a-feeling`      | Ask what somebody would see through a window. Write that                                                                          |
| `literal-word`        | Rename the thing you want to see. Do not add "not" in front of the word                                                           |
| `crowded-shot`        | Cut the thing that the story does not need. A longer shot is the second choice                                                    |
| `never-filmed`        | End the last shot with `whole(ada.now)`, so that it waits for the script                                                          |
| `time-jump`           | If the jump is meant, allow it, and end the shot before it on something that comes to rest                                        |

Never use `allow` only to make the report quiet, and never set it in a helper for every shot. In our worst film one line allowed "they lie on the ledge" for all 15 shots, and hid the ten warnings that were right. Write the reason that you would give the director. Tell the person which
faults you allowed.
