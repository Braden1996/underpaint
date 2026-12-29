# Underpaint, for agents

Write a scene in TypeScript or JSON. Start with `underpaint init film`, then `underpaint suggest film/scene.ts --watch --json`.
Read the [full SDK](docs/sdk/README.md) offline with `underpaint sdk`. See [Film Language](docs/film-language.md) for choices and counterexamples.

Write `say` normally. For `speaker-obscured`, read `try` and compare the clear samples in `alternatives[].evidence`. If you prefer the proposed angle, transfer the changed fields from `operation.after` to the shot. When `between` supplies the side, use a direct shot with the same `of` and `toward` to choose another side. If there is no proposal, inspect `skipped` and the gesture at `evidence.firstTime`.

For a silent reaction, stage the performance normally. In a group shot, `suggest` can infer a cut from a held look, a line addressed to a listener or an event someone answers, followed by a sustained `act`. Compare `reaction-close-up` with holding the group. The `try` field gives a cut time and shot. If you accept it, include any `operation.appendGuide` rules for the new shot and check the joins. See [the rescue](examples/rescue.ts).

Run `suggest` without `--beat` for [ideas from the existing staging](docs/film-language.md#ideas-from-the-existing-staging). Looks, inserts, approaches, contact, dialogue, stops and returning compositions can all motivate a comparison. Read `tradeoff` before `try`. Keep the original when the audience should wait, feel the pressure or notice a pattern. A `listener-hold` moves only the picture cut. Leave both actors' clocks alone.

Use `underpaint sdk camera.orbit` or `underpaint sdk Motion` to see individual options. For a grip, landing or break, give the beat a `subject` and `attention: "action"`. In `suggest --json`, compare `observations[].contacts` with the timing in `impacts`. A visible palm can still miss the wrist. Inspect `maximumGapMetres` at `maximumGapAt` in the jointed guide.
Scene `motion` adjusts the performance. Film Language `motion` describes the intended camera. An `invalid-motion` error needs a cast member for feet or stride, a complete beast's trunk for paws or an increasing pair of nonnegative scene seconds for each protected interval.
Fix errors, weigh creative advice against the brief and watch the result. No skill or paid service is required to direct a scene.
People should read [README.md](README.md) instead. To change this repository's own code, read [AGENTS.md](AGENTS.md).

When contributing to Underpaint, keep TypeScript helpers private if only tests import them. `sgt unused` flags these exports as `unused/test-only`. Test the public operation that uses the helper. This rule adds no steps to writing a scene.

For repository changes, run `mise install` and `sgt install --frozen`. The full check includes `sgt run example-types` for all TypeScript examples. Declare each package where its code uses it and keep runtime imports out of devDependencies.

Underpaint is the whole system. **Block-in** is its 3D engine, which stages, checks and draws a scene: every `underpaint` command below uses it, and your scene imports it from `underpaint.ts`. **The cut** (`underpaint-cut`) makes one film of the
finished takes. **The soundtrack** (`underpaint-soundtrack`) makes one sound for all of it. **Overpaint** (`overpaint`) lays captions, titles and effects over that film. None of the last three needs a scene.

## Loop

`underpaint next <folder>` says everything that can be done now, and what of it costs money. Run independent steps together. Within one step follow the listed order unless `at_once` is true. Wait for explicit price approval before any paid action. `underpaint prepare <folder>` makes everything that is free. These are the steps:

1. `underpaint init <folder>` installs the SDK, `sdk/README.md`, `scene.ts` and `tsconfig.json`. Add `typescript@7.1.2` as a development dependency for compiler feedback.
   Or write `<name>.scene.json` yourself.
2. Write the stage, then the acting: where everybody is, then how they play it. Then write `expect`: what must be true for the story to be understood. Do this before you look at any picture.
3. `underpaint suggest <scene> --types required --json` checks the selected script and its imports before execution. Use `check` for the existing findings array or a whole movie.
   What must the viewer notice, whose experience matters, and what should they discover later? Mark only useful intervals with `beat`.
4. Reserve `allow` for deliberate exceptions to rules that support it. Keep or ignore artistic suggestions freely.
5. `underpaint facts <scene>`. Read where everybody is in the picture, and how high the camera is. Is that what you meant?
6. `underpaint prompt <scene>`. Read it aloud, as an actor who gets it cold. Every sentence has to be true and playable. Then read what it left out: is one of those lines what the film is about? Then write it as an `act`, which always stays.
7. `underpaint sheet <scene> sheet.png` and **open the picture**. Judge every row. Go to 2 when a frame is dull or unclear.
8. `underpaint animatic <scene> film.mp4` for the person: people as they are, with voices, sounds and captions. They judge this film, not the guide.
9. When the person agrees, `underpaint agree <scene> "their words"`. Then `underpaint prepare <scene>`: the request for every key frame and every take, and one list of what to upload. **Ask for one price for all of it, and wait for a yes.**
10. Run `underpaint next <scene> --json`. Only batch work that is ready, independent and authorised. The first key frame of each place and costume comes first, then all others, then all takes. Each take ends on the key frame that the next one begins on, so no take waits for another.
11. `underpaint open <folder>` when the person wants to look round. It prints an address for their browser and runs until you stop it. The page follows every change to the script. Put finished takes in `takes/<scene>-1.mp4` beside it. It costs nothing, so offer it before you pay as well.
12. `underpaint prepare <scene>` again when pictures are back: it measures all of them together, as `underpaint match` does. **A picture that fails is not shown to the person as finished, and does not go to the video model.**
13. `underpaint review <scene> <video> <folder>` on what comes back. Give `film.png` and `questions.md` to an AI that has not read the script. Then open `review.png` and answer every line of the list with yes or no.

| Exit | Meaning                                                           |
| ---- | ----------------------------------------------------------------- |
| 0    | No errors. There may be warnings: read them.                      |
| 1    | At least one error, or a picture or video that is not as planned. |
| 2    | The file or the command could not be read.                        |

## Commands

| Writing and directing                                                      | Effect                                                                                                                     |
| -------------------------------------------------------------------------- | -------------------------------------------------------------------------------------------------------------------------- |
| `underpaint init <folder> --refresh`                                       | Update unchanged bundled files. Preserve edits, compiler settings and scene.                                               |
| `underpaint sdk [topic]`                                                   | Browse a page or symbol. Try `camera.orbit`, `Motion` or `language` for the directing catalogue.                           |
| `underpaint suggest <scene> [--types mode] [--beat id] [--watch] [--json]` | Check the whole source, highlight a beat and stream a result per save. Choose `auto`, `required` or `off`.                 |
| `underpaint suggest <scene> --explore [--preview <new-folder>]`            | Compare coverage. Explicit preview checks frames and renders silent playback with ffmpeg. Leave off `--watch` for preview. |

`filmLanguage` on the movie, sequence, placement or scene supplies optional preferences. Only scenes have `beats`.
Use `beat("news", { from: told, until: answer, subject: nora, purpose: "reaction", rhythm: "hold" })` for a continuous reaction.
Use `rhythm: "fragment"` when interruption is the point. The director's note `why` stays private.
`invalid-beat` flags a malformed interval, reference or blend. `invalid-rig` flags incompatible controls or an invalid camera setup.
See [all fields](docs/sdk/schema-language.md) and [camera options](docs/sdk/schema-rig.md).

`<scene>` is a `.ts`, `.mts`, `.js`, `.mjs`, `.json` or `.msgpack` file. Scripts need Node 22.18 or newer, or Bun.

| Command                                                  | Does                                                                                                                                                                                                                                                                                                                                                                                                                                                                     |
| -------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| `underpaint init <folder>`                               | Types, helpers and a first scene in TypeScript                                                                                                                                                                                                                                                                                                                                                                                                                           |
| `underpaint next <scene or folder>`                      | Everything that can be done now, and nothing on the list waits for anything else on it: why, what to run, whether its lines can run at once, the typed action and phase, and whether a person has to say yes to a price first. A film older than its pack counts for nothing, and a stretch asks for its whole scene. `--json` gives a list of steps                                                                                                                     |
| `underpaint prepare <scene or folder>`                   | Everything that is free, in one go, in `work/<scene>`: which frames get a picture, which wait for another one, their requests, a pack for each take, and `work/upload.json`. It holds painted pictures against the plan. Asked again it makes only what has changed. `--model`, `--image-model`, `--guide` and `--at 3.5` are remembered                                                                                                                                 |
| `underpaint uploaded <scene or folder> <file>=<name>...` | What the service calls a file of `upload.json`. The name goes into every `request.json` that needs the file, as `id`. Give it for painted key frames as well: other requests need them                                                                                                                                                                                                                                                                                   |
| `underpaint agree <scene> <words>`                       | Writes down that a person said yes to the plan, in their words. It counts until people, cameras or times change                                                                                                                                                                                                                                                                                                                                                          |
| `underpaint record <scene> <file> good <words>`          | Writes down a picture or a take that was paid for, and what a person said of it, `good` or `bad`, in `tries.json` beside the scene. `--model`, `--credits`, and `--cause` once somebody knows it                                                                                                                                                                                                                                                                         |
| `underpaint tries <scene or folder>`                     | Everything that was paid for, what was said about it, and the sum. Read it before you pay. `--json`                                                                                                                                                                                                                                                                                                                                                                      |
| `underpaint check <scene>`                               | Findings as text, three warnings of each rule. `--all` for every one, `--json` for data                                                                                                                                                                                                                                                                                                                                                                                  |
| `underpaint check <folder>`                              | Every scene of a movie, and what does not fit between them, `movie.ts` and its library. `--json`                                                                                                                                                                                                                                                                                                                                                                         |
| `underpaint library <folder>`                            | Who and what the cameras see, and which pictures are missing, the most useful first. `--json`                                                                                                                                                                                                                                                                                                                                                                            |
| `underpaint sounds find <words>`                         | Free sounds that the film may use, from every source at once. `--music`, `--shortest 2`, `--longest 10`, `--movie <folder>`                                                                                                                                                                                                                                                                                                                                              |
| `underpaint sounds hear <id>...`                         | Fetches and measures them: loudness, background, hits, how long they ring on, loop, tempo, key, and a picture                                                                                                                                                                                                                                                                                                                                                            |
| `underpaint sounds take <id>... <folder>`                | Copies them into `sounds/` of a movie, and writes source, licence and measurements into `sounds.json`                                                                                                                                                                                                                                                                                                                                                                    |
| `underpaint sounds add <file> <folder>`                  | The same for a file that a person brings. `--licence mine`, `sonniss`, `"by 4.0"` or how it was bought, `--author`, `--title`, `--page`                                                                                                                                                                                                                                                                                                                                  |
| `underpaint sounds shelf <folder>`                       | From now on every search looks in this folder too. `--licence` as above                                                                                                                                                                                                                                                                                                                                                                                                  |
| `underpaint sounds credits <folder>`                     | The lines that the film has to show. Exit 1 when a licence does not fit                                                                                                                                                                                                                                                                                                                                                                                                  |
| `underpaint sounds sources`                              | Where sounds come from, and the limits of each source                                                                                                                                                                                                                                                                                                                                                                                                                    |
| `underpaint mcp`                                         | The same as tools for an agent, over stdio. The plugin starts it by itself                                                                                                                                                                                                                                                                                                                                                                                               |
| `underpaint facts <scene>`                               | Each shot in words: camera height, and who is where, how large and how visible. `--json`                                                                                                                                                                                                                                                                                                                                                                                 |
| `underpaint impacts <scene>`                             | What touches what and when: hits, slides, breaks and footsteps, each with its material, weight, speed and cause. Sounds and cuts belong on these seconds. `--json` for all of them                                                                                                                                                                                                                                                                                       |
| `underpaint sheet <scene> <out.png>`                     | Start, middle and end of every shot on one page. A few seconds                                                                                                                                                                                                                                                                                                                                                                                                           |
| `underpaint plan <scene> <out.png>`                      | The stage from above: walks, and a numbered camera for each shot                                                                                                                                                                                                                                                                                                                                                                                                         |
| `underpaint still <scene> <seconds> <out>`               | One full frame. Seconds of the film, not of the scene. `--guide plain` draws it as the video model gets it                                                                                                                                                                                                                                                                                                                                                               |
| `underpaint animatic <scene> <out>`                      | The film for people as `.mp4` (needs ffmpeg), with voices, sounds and captions, or a folder of PNG frames and `sound.wav`. About 3 s per second                                                                                                                                                                                                                                                                                                                          |
| `underpaint animatic <scene or folder>... <out.mp4>`     | Several scenes, or a whole movie, as one film, joined without a gap. They need the same `picture` and `fps`                                                                                                                                                                                                                                                                                                                                                              |
| `underpaint prompt <scene>`                              | The words for the video model, as many as it plays, and what they had no room for. `--guide` and `--model` as below                                                                                                                                                                                                                                                                                                                                                      |
| `underpaint plates <scene> <folder>`                     | The empty place from the camera of every shot, to make its `image` from                                                                                                                                                                                                                                                                                                                                                                                                  |
| `underpaint fidelity <scene>`                            | The shape and the blur of everybody in the guide, shot by shot, and why. `--json` for programs                                                                                                                                                                                                                                                                                                                                                                           |
| `underpaint look <scene>`                                | How far light, materials, place, depth and their agreement are decided, 0 to 100 for each shot, and what to settle first. `--json` for programs                                                                                                                                                                                                                                                                                                                          |
| `underpaint pack <scene> <folder>`                       | `clay.mp4` (the guide), `prompt.txt` and `request.json` for the video model. `--guide plain`, `empty` or `jointed`. `--blur <pixels>` for a soft guide. `--model seedance_2_6` for another model. `--frames <folder>` takes the finished key frames along, `--accept 5.8` one that is not as planned, and `--after <take>` begins on the last frame of a take. It refuses a scene that is too full, and names the takes it fits in                                       |
| `underpaint words <recording> <script.txt>`              | When each word of a recording is said, to a hundredth of a second. `--cuts 2.5,6.04` names every cut of the film that falls on a word and exits 1. `--json` for programs. English only. The first time it fetches the Montreal Forced Aligner, about 2 GB on disk. Write numbers as they are said                                                                                                                                                                        |
| `underpaint ready <scene> <video> <prompt.txt>`          | Before you pay: which guide the film is, whether it is this scene as it is now, and words that ask for a copy of the solids. Exit 1 when it should not be sent                                                                                                                                                                                                                                                                                                           |
| `underpaint models`                                      | The video and image models, each with its limits and what it is known for, and how often that was seen                                                                                                                                                                                                                                                                                                                                                                   |
| `underpaint frames <scene> <folder>`                     | A folder for each key frame that is worth a picture: `plan.png`, the approved pictures of whoever is in it, `prompt.txt` and `request.json`. `--at 0.3,5` names seconds of the film. `--model` as in `models`. `--plan soft` or `sharp`                                                                                                                                                                                                                                  |
| `underpaint match <scene> <second> <picture> <to>`       | A painted key frame beside the plan at that second of the film: whether people are too large or small, in the wrong place, missing or added, whether the camera is where the plan has it, and whether the picture has the shape of the film. Writes `match.png`, `things.png` with a numbered box where each thing should be, `match.json` and `questions.md`. `--json`. With a folder of key frames in place of the last three it takes all of them, in the time of one |
| `underpaint review <scene> <video> <folder>`             | Measures length, cuts, leaps, frames that repeat, the camera and people. It looks at the start and end of every shot, at every key moment, and at least every 1.5 seconds. Writes `review.png`, `review.json`, a list to tick, and `film.png` and `things.png` with `questions.md` for an AI that has not read the script                                                                                                                                                |
| `underpaint keys <scene>`                                | The key frames: the second, what happens, and what a picture settles there if it is worth one. `--json`. [Why these](docs/key-frames.md)                                                                                                                                                                                                                                                                                                                                 |
| `underpaint brief <scene or folder>`                     | The whole movie in words: look, cast, props, and every shot with its seconds. Worked out every time, so never keep a copy                                                                                                                                                                                                                                                                                                                                                |
| `underpaint open <scene or folder>`                      | The desk in a browser, for this computer only. A folder is one movie: its scenes stand in the order of their names, or as `movie.ts` says. `--app <folder>` for another build of the page                                                                                                                                                                                                                                                                                |
| `underpaint desk <scene or folder> <to> [<take>...]`     | The same as files, for a page without a server                                                                                                                                                                                                                                                                                                                                                                                                                           |
| `underpaint convert <from> <to>`                         | `.json` to `.msgpack`, or back                                                                                                                                                                                                                                                                                                                                                                                                                                           |
| `underpaint schema`                                      | JSON Schema of a scene. The final word on any field                                                                                                                                                                                                                                                                                                                                                                                                                      |

`<scene>@5-10` is the stretch from 5 to 10 seconds of its film, in every command that takes a scene. People, things and the camera are at each moment where they are in the whole.

`frames` and `pack` cost nothing, but what follows them does. So they refuse a scene with an error, with `changes-in-words`, `changes-at-once`, `thin-place`, `no-light` or `seems-to-float`, and `pack` refuses key frames that are not as planned.

To make one film of several takes, write a [cut](packages/libraries/typescript/pure/cut/README.md): it joins them, mends a bad piece, and gives them one light, one look and one sound. The [soundtrack](packages/libraries/typescript/pure/soundtrack/README.md) makes that sound: the takes' own steps and hits, new ones only where a take has none, voices and rooms. Begin with `tension` and not with music: one curve, `danger`, drives a low drone, a drum and rises, and `wrong-tension` says what of it cannot be played. `cries` takes a roar back from the voices of a take, and `tone` keeps the deep and the bright of the takes as they came. A `score` is for when somebody wants a tune. To put captions, titles, notes, letters or a code panel over a finished film, write an overlay. Both are code with a check of their own: for the second see [Overpaint](packages/libraries/typescript/pure/overpaint/README.md). It also films a page that somebody uses, with a cursor and a camera that goes along.

`match` and `review` find people with [YOLOX](https://github.com/Megvii-BaseDetection/YOLOX) on this computer, with Node or Bun. The first time they fetch it from `github.com` and npm, about 400 MB on
disk. Without it, `match` stops, and `review` says that nobody was measured. No picture leaves the computer.

They know how large somebody is and where, and nothing else: not who it is, how large a head is, whose clothes are wrong, or whether a picture looks painted. That is what `questions.md` is for.
Whoever made a picture sees in it what they asked for, so let somebody answer who has not read the script. Somebody who kneels, is hidden or stands behind another is judged mildly or not at all.

Nothing else exists yet. Do not tell a person that a shot looks good before you have opened the sheet.

## Space and time

- Metres and seconds.
- The ground is `[east, north]`. Height is separate.
- A bearing is degrees clockwise from north: 0 north, 90 east, 180 south, 270 west.
- Left and right belong to the person, never to the picture. Only `leftOf` and `goes` count in the picture.
- Unknown fields are refused. Names are kebab-case and unique across `props` and `cast`.

## The movie: `movie.ts`

A folder of scenes is a movie. `movie.ts` beside them (or `movie.json`) says what belongs to all of them. Every part may be left out, and a folder without it works as before. [A whole one](examples/the-key/movie.ts).

```ts
import { character, chosen, extras, movie, sequence, set, thing, tried } from "./underpaint.ts";

export const ada = character("ada", {
  look: "A clockmaker of about sixty, cropped grey hair",
  pictures: [chosen("pictures/ada-face.jpg", "face")],
  versions: { shop: { look: "Leather apron over a blue work shirt" }, travelling: { look: "Long grey wool coat" } },
});
export const shop = set("shop", { look: "A narrow shop, clocks on every wall" });

export default movie({
  title: "The key",
  style: { medium: "Live action on 16 mm film", light: "Windows and lamps that are in the picture" },
  library: [ada, shop],
  sequences: [
    sequence("the-farewell", {
      setting: { hour: "Early on a winter morning", sky: "Low even cloud" },
      scenes: ["01-shop.ts", { file: "02-street.ts", setting: { weather: "The first snow" } }],
    }),
  ],
});
```

In a scene: `actor("ada", { ...ada.as("shop"), height: 1.7, at: [0, 1] })`, `prop("key", { ...key.as(), … })`, and `place: shop.as()`. In JSON: `"is": "ada/shop"` and `"place": "shop"`.

| Part        | Says                                                                                                                                      |
| ----------- | ----------------------------------------------------------------------------------------------------------------------------------------- |
| `style`     | How the movie is photographed: `medium`, `lens`, `light`, `colour`, `texture`, `avoid`, `pictures`. Ask the person. Never suggest a style |
| `library`   | `character`, `extras`, `thing` and `set`, each with a `look`, and if needed `keep`, `avoid`, `pictures` and `versions`                    |
| `sequences` | Scenes that share a `setting`: `place`, `hour`, `weather`, `sky`, `pictures`. They stand in the order of the movie                        |
| `scenes`    | Scenes without a sequence. They come after the sequences                                                                                  |

- The lower level wins, one field at a time: movie, then sequence, then scene. What a scene says itself, such as a `look` or an `image`, always wins.
- A picture has one job, which is its `shows`: `face`, `whole`, `back`, `detail`, `place`, `sky` or `frame`. It is `chosen` or `tried`. Only chosen ones go to a video model, and `prompt` says what each is.
  Sent are `whole` and `face` of a person, `whole` of a prop, `place` and `sky`. The others are for making more pictures.
- `avoid` is for whoever makes a picture. It never goes to a video model, which often films what it is told to leave out.
- Paths start from the folder of the movie, and may lead out of it, so several movies can share a library.

| Rule               | Level   | Means                                                                         |
| ------------------ | ------- | ----------------------------------------------------------------------------- |
| `twice-in-library` | error   | Two entries share a name                                                      |
| `not-in-library`   | error   | A scene takes somebody, or a version, that is not there                       |
| `described-twice`  | warning | A scene has somebody by a name of the library, and does not take them from it |
| `never-used`       | warning | No scene shows this                                                           |
| `no-picture`       | warning | The file of a picture is not there                                            |

## Scene in TypeScript

In [the rescue](examples/rescue.ts), the bridge is twelve metres above the ground. The scene sets `level: 12` once.
Zero is now the bridge deck for people, free props and their movement keys, camera paths and fixed rigs.
Build the real deck below their feet, for example `lift: -1` for a one-metre slab. Ground stays at world zero.
Use a person's `lift` to put them on another level. Positions on a carrier, local guide shapes and camera offsets stay local.

Use `scenery` for repeated set pieces. Give a floor its two end edges, width and thickness. Its top defaults to zero.
`count` divides the run into ordinary props that you can move or drop separately. A `pair` flanks a clear gap.
A `gate` takes the outside size of the wall and the width, top and optional sill of the opening. Use `wall` for several openings.

```ts
const stone = scenery({ material: "stone" });
const bridge = stone.floor("slab", { from: [0, -32], to: [0, 0], width: 1.9, thick: 0.45, count: 16, gap: 0.04 });
const gate = stone.gate("gate", { at: [0, 10], size: [12, 0.8, 9], opening: { width: 3, top: 3.4 } });
const talk = between(jo, lee, "left");
const coverage = cut(
  { id: "run", of: jo, until: 3, size: "full", lens: 24, move: ["lead"] },
  { id: "catch", of: [lee, jo], until: 6, angle: "high angle", lens: 28 },
  talk.single(jo, { id: "reply", until: 8, size: "medium close", lens: 35, rig: camera.slowPush() }),
);
```

Start with subjects, size, side, angle and named moves. A list in `of` fits everyone, with the first two setting screen order at
mid-shot. Use `attention: "action"` in a beat to check a grip or impact. Inspect the sheet for obstructions.
For an exact path between two marks, set `eye` and `at`, then put just the points that change in `to`.
The shot supplies the times. Use `ease: "linear"` to match a runner. The default smooth move eases just outside the cuts.

```ts
const parcel = held("parcel", {
  size: [0.4, 0.3, 0.25],
  movedBy: "a throw",
  moves: [{ time: 2.3, at: [0, 2], lift: 1.6 }, { time: 2.8, at: [0, 4], lift: 0 }],
});
jo.hold(parcel, { grip: "tuck", end: 2 });
const shots = cut({
  id: "pass", of: jo, seconds: 3, size: "wide", lens: 28,
  path: { eye: [4, -3, 2], at: [0, 1, 1], to: { eye: [4, 2, 1.4] } },
});
```

Put `jo` in `cast` and `parcel` in `props`. Keep the carry in a single `hold`. For a directed throw or flight,
write only positions after release. The first segment starts at the posed hand. The optional `direction` entry
`carry` checks the result. For a physical drop give no later position keys. A prop with a `body` keeps its physics.

```ts
import { actor, beside, between, cut, held, prop, room, scene, together, whole } from "./underpaint.ts";

const bench = prop("bench", { at: [0, 1.6], size: [1.6, 0.5, 0.8], facing: 180, material: "wood", look: "A clockmaker's bench" });
const key = held("key", { size: [0.03, 0.01, 0.08], material: "metal", look: "A small brass key" });
const ada = actor("ada", { height: 1.7, ...beside(bench, "front", 0.4), look: "A clockmaker of about sixty" });
const finn = actor("finn", { height: 1.8, at: [2, -0.6], facing: 300, look: "Her son, about thirty, travelling coat" });

ada.hold(key).act("polishes the key on a sleeve, slower and slower", 1.2).look(finn);
finn.look(ada).at(0.4).walk(ada).how("quick, then careful for the last step");
const close = together(ada, finn);
ada.give(key, finn).how("lets go late");
finn.at(ada).say("I will bring it back.").how("without looking up");

const talk = between(ada, finn);
export default scene({
  id: "the-key",
  props: [room("shop", [0, 0], [6, 5]), bench, key],
  cast: [ada, finn],
  shots: cut(
    talk.both({ id: "comes", until: close, size: "medium full", lens: 35 }),
    talk.over(finn, { id: "promises", until: whole(finn.now), size: "medium close", lens: 65 }),
  ),
});
```

An actor's script is written in order. Each call starts when the last one ends, and takes as long as it takes. Pass the thing itself and not its name:
a wrong name is then an error in the editor. A place can be `[east, north]`, a person or a prop. A walk to a person stops 0.85 m in front of
them, and a walk to a prop stops clear of it.

| Script                                                 | Takes                                                                                         |
| ------------------------------------------------------ | --------------------------------------------------------------------------------------------- |
| `.act(does, seconds?)`                                 | As long as the words need. Anything the stage cannot show: breath, hands, a doubt             |
| `.meanwhile(does, seconds?)`                           | No time. The same, during what comes next                                                     |
| `.glance(at, seconds?)`                                | No time. Looks round for 0.8 s and goes on                                                    |
| `.roll(to)`, `.slide(to)`, `.dive(to)`, `.stumble(to)` | The way at the pace of a run                                                                  |
| `.lookBack(at, seconds?)`                              | No time. The whole upper body turns to what is behind, for a second, and it costs half a step |
| `.reacts(cause)`                                       | Waits until 0.2 s after the cause: nobody answers to what has not happened yet                |
| `.how(words)`                                          | No time. How the last thing is played                                                         |
| `.walk(...spots)`, `.go(pace, ...spots)`               | The length of the way at that pace                                                            |
| `.say(line, { to, file, seconds })`                    | As long as its words. `to` is the listener, and `file` a recording that moves the lips        |
| `.look(at)`, `.hold(prop)`, `.drop(prop)`              | No time                                                                                       |
| `.change(prop, does, { front, look })`                 | As long as the words need. Turns, opens or breaks what is in the hand                         |
| `.wear(clothes, seconds?, how?)`                       | No time. Changes clothes while everything goes on: `{ look, wears }`, 1.2 s                   |
| `.give(prop, to)`, `.reach(at)`, `.open(prop)`         | The hand's way there, and back                                                                |
| `.grip(who, hand, seconds)`                            | The hand's way there, and the seconds. Round their wrist                                      |
| `.hang(from, seconds, up)`                             | The seconds, and 2.7 to come up over the edge to the place `up`                               |
| `.strike(at)`                                          | 0.6 s. `now` is then the moment it lands                                                      |
| `.pose(pose, seconds, on)`                             | The seconds, and one to get up                                                                |
| `.already(pose, end, on)`                              | No time. In that pose from the first frame until `end`                                        |
| `.turn(bearing)`, `.wait(seconds)`                     |                                                                                               |
| `.at(second)`, `.at(person)`                           | Goes on at that second, or when that person has got to here. `ada.now` is a second            |

| Helper                                       | Gives                                                                               |
| -------------------------------------------- | ----------------------------------------------------------------------------------- |
| `together(...people)`                        | Everybody waits for the last one. The second at which they go on                    |
| `beside(prop, side, gap)`                    | `at` and `facing` of somebody in front of a prop, at its `right`, `back` or `left`  |
| `prop(id, …)`, `held(id, …)`, `table(id, …)` | A thing, a thing that is in a hand from the start, a top with two legs              |
| `wall(id, from, to, { gaps })`               | A wall with openings. A gap with `door` gets a door that can be opened              |
| `room(id, middle, [wide, deep], { gaps })`   | `<id>-north`, `-east`, `-south`, `-west` and `-ceiling`. `look` for all, or by side |
| `cut(...shots)`                              | Fills in `from`. A shot has `seconds`, or `until`: a second of the story            |
| `between(one, other, side)`                  | `.both`, `.over(who)` and `.single(who)`, all from one side of the line             |
| `sound(caption, { start, of, like, … })`     | One sound for `sounds`. `of` takes the thing and not its name                       |
| `blur(of, start, end, does, { amount })`     | One moment for `blurs`. `of` is a list of people and props, or `"all"`              |
| `shows(of, { shape, blur, shot, why })`      | One entry for `guide`: how much the guide shows of somebody, or of `\"all\"`        |
| `whole(second)`                              | The next whole second, which is where a clip for a video model must end             |
| `bearing`, `toward`, `reachable`             | A bearing, a place some metres on the way, a place in front of something            |

| Helper for what moves                 | Gives                                                                                                                                             |
| ------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------- |
| `soft(time, from, to)`                | 0 to 1 between two seconds, with a soft start and stop. Add and multiply them to make any move                                                    |
| `keys(from, to, (time) => …)`         | `moves` for a prop from a function of the time, twelve keys a second                                                                              |
| `way(from, to, (time) => …)`          | `path` for a camera from a function of the time                                                                                                   |
| `part(on, id, { spot, at, lift, … })` | Something that sticks to a prop or a person: an ear, a sail, a lamp on a cart. Its name is `<on>-<id>`                                            |
| `beast(id, { way, from, to, tall })`  | A wolf, a horse or a wyvern (`wings`) that runs: `props`, its `saddle` to ride, its `trunk` to film. The plain guide shows one solid without legs |

| Helper for what happens               | Gives                                                                                                                                |
| ------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------ |
| `cause(id, { at, does, by, of, … })`  | One entry for `causes`. `{ later: 0.4, after: kick }` in place of `at` follows from another one. `answers` takes people              |
| `asOne(whole, parts, { weight })`     | Several props as one thing with one weight                                                                                           |
| `fallTime(metres)`                    | Seconds that a fall takes: 0.7 for 2.4 metres                                                                                        |
| `tipping(causes, { half, tall, to })` | A floor for people in a passage where gravity turns: `floor` for their `on`, `props`, and `degrees(time)` for the roll of the camera |

Anything with many parts needs a solid of its own in the plain guide, or the model copies its joints. `beast` has one. For what you build yourself, say on its first prop
what stands for all of it, and how it moves: `guide: [{ size: [0.1, 0.1, 0.2], shape: "ball" }], does: "runs in long low bounds"`. `guide: []` leaves it out of the guide, which is right for smoke,
sparks and light at the edge of the picture.

`between` counts sides from the way that leads from one person to the other, wherever they happen to look. So its shots cannot cross the line.

## Scene in JSON

```json
{
  "version": 1,
  "id": "the-gate",
  "fps": 24,
  "props": [{ "id": "gate", "at": [0, 12], "size": [3, 0.2, 2.4] }],
  "cast": [
    {
      "id": "mara",
      "height": 1.68,
      "at": [0, 0],
      "facing": 0,
      "actions": [{ "kind": "walk", "to": [0, 9.5], "pace": "walk", "start": 0.5, "end": 7.5, "how": "tired, one hand on the strap of the bag" }]
    }
  ],
  "shots": [{ "id": "arrival", "from": 0, "seconds": 8, "of": "mara", "size": "wide", "side": "back left", "lens": 28, "operator": "dolly" }]
}
```

**Scene**: `version`, `id`, `fps`, `props`, `cast`, `shots`. Optional: `picture` (`[width, height]` in even pixels, default
`[1280, 536]`), `light`, `ground`, `expect`, `sounds`, `look`, `image` and `scenery`.

- `light`: `sky` (`day`, `golden`, `overcast`, `dusk`, `night`), `sun` (`[bearing, height]` in degrees), `haze` (0 to 1).
- `ground`: `material`, `colour`.
- `look`: place, light and style of the finished film. `image`: a finished picture, as a path from the scene. People and props can have
  both too. They go to the video model. Only props with a `look` or an `image` are named to it.

- `scenery`: the places that a scene goes through without a cut, `{ look, image, sky, start, end, how }`. The first has `start` and `end` 0, and each next one the seconds in which it takes over. `look` then says only what is true
  of all of them.

**Prop**: `id`, `at` (middle of its base), `size` `[width, depth, height]`. Optional: `facing` (the bearing of its front, default 0, so
width is along east), `lift` (base above ground), `shape`, `material`, `colour` (`#rrggbb`), `glow`, `look`, `image`,
`front`, `back`, `tilt`, `on`, `spot` and `moves`.

- `front`, `back`: what only that side has, for a thing with two sides: "the red wax seal", "blank paper". The prompt then says in each shot which side
  the camera sees. Without it, a model turns the thing round at a cut.
- `tilt`: `[forward, right]`, the degrees that its top leans round the middle of its base. `[90, 0]` lies on its front, `[180, 0]` hangs down.
- `on`: the prop or the person that carries it. `at`, `lift` and `facing` then count from the middle of its base, or from the `spot` on that person:
  right, ahead, up. What is on something that moves goes with it and turns with it, also through several things: gem on dial on case in a hand.
- `moves`: keys `{ time, at, lift, facing, tilt, size, shine }`. It goes smoothly between them, and each key says only what it changes. `shine` is
  the share of its `glow`, from 0 to 1. A thing that is not there yet waits far below the ground with `lift`, or has a tiny `size`.
- A prop with `on` and a person can be drawn with `hold` as well: a sword is on the belt until its `start`.
- `shape`: `block`, `cylinder`, `cone`, `ball`, `roof`, `ring` (a round tube that lies flat; its height is how thick the tube is).
- `material`: `plaster`, `stone`, `brick`, `wood`, `cobbles`, `earth`, `grass`, `snow`, `sand`, `water`, `leaves`, `tiles`, `metal`, `cloth`.
- `glow`: `colour` and `reach`, the metres at which it is as bright as a lit room. A candle 0.5, a lantern 1.5, a bonfire 5. With 0 it shines and lights nothing: gems, sparks, stars.
- A table is a top with `lift` and two legs. One solid block hides everybody behind it.

**Person**: `id`, `height`, `at`, `facing` (bearing), `actions`. Optional: `look`, `image`, `voice`, `manner`, `on`, `build`, `wears` (`cut`: `plain`, `coat`, `robe`.
`head`: `short`, `long`, `bald`, `hood`, `helmet`. `top`, `legs`, `hair`, `skin`: colours).

- `on`: the prop that carries them for the whole scene, a ship or a horse. Their places and walks then count from the middle of its base.
- `build`: `{ head, wide }`. A gnome is `{ head: 1.8, wide: 1.5 }`. The `height` stays the same.
- `outfits`: other clothes that they come to wear, `{ look, image, wears, start, end, how }`. `how` says what a viewer sees of it: where it starts, what moves over what, where it ends. The desk shows the first clothes all the time;
  `still`, `sheet` and the animatic change them.
- `manner`: how they stand and walk. `plain`, `heavy`, `hurried`, `old`, `proud`, `sad`, `angry`, `drunk`, `limping` (spares the left leg).
  Each is a recording of a real person. The prompt says it too.

| Action `kind` | Fields                                             | Note                                                                                                                                      |
| ------------- | -------------------------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------- |
| `walk`        | `to`, `pace`, `start`, `end`                       | A straight line. Add walks to go round something                                                                                          |
| `look`        | `at`, `start`, `end`                               | `at` is a name. The body follows when the head cannot turn that far. With an `end` it is a glance, and somebody who runs keeps running    |
| `stunt`       | `stunt`, `to`, `start`, `end`                      | `roll` (sideways, over one shoulder), `slide` (on one hip), `dive`, `stumble`. They are up again at the `end`                             |
| `turn`        | `to`, `start`                                      | `to` is a bearing                                                                                                                         |
| `hold`        | `prop`, `hand`, `grip`, `front`, `start`, `end`    | Choose `hang`, `point`, `upright`, `middle` (a shield) or `tuck` (under the arm). The front faces `away` or toward the `holder`.          |
| `change`      | `prop`, `does`, `front`, `look`, `start`, `end`    | Turn over, open, break. `look` is how it is from then on, in every shot                                                                   |
| `give`        | `prop`, `to`, `hand`, `start`                      | Both hands are on it at `start`. The other person has it from then on                                                                     |
| `reach`       | `at`, `spot`, `hand`, `start`, `end`               | `spot`: `head`, `shoulder`, `chest`, `waist`, `hand`, `wrist`                                                                             |
| `strike`      | `at`, `spot`, `hand`, `start`                      | Lands at `start`, with what the hand holds. Give the other a `pose` of `lie`                                                              |
| `open`        | `prop`, `hand`, `hinge`, `degrees`, `start`, `end` | `degrees` clockwise from above. Negative swings the other way                                                                             |
| `pose`        | `pose`, `on`, `start`, `end`                       | `sit`, `ride`, `kneel`, `crouch`, `bow`, `lie`, `prone`, `hang`. `lie` with no `on` is also a fall. For somebody who runs, take a `stunt` |
| `say`         | `line`, `start`, `end`. Optional: `to`, `file`     | The mouth moves, and the line goes into the prompt                                                                                        |
| `act`         | `does`, `start`, `end`                             | The grey film does not show it. The prompt says it, in its place                                                                          |

A thing is picked up at the `start` of a `hold`. A free prop drops at its `end` unless a later key gives an `at` or `lift` before the next pickup. A gift goes to the receiving hand with the same front.

**Direct the action.** Write who moves, what they touch and when. A single `prone` pose includes going down, bracing and getting up.
Add a `crouch` only when the person should stay low. The animatic and jointed guide work out the legs from the same script.
The engine also fits the arms, shares weight at a wrist catch and reacts to hits from simulated props. Leave joints and forces to it.
For a difficult lift, `motion --check-only` records who takes the weight and when in `motion.json` under `support.before.transfers`.
If somebody loses support, keep a hand on the ledge until the catch or bring the helper closer.
If only the preview twists a limb, keep the blocking and report the scene and time.

**Pull someone clear.** In [the rescue](examples/rescue.ts), the traveller goes from `hang` to `prone` at the same beat.
Only the helper walks back. Keep the wrist reach through the pull and end it to let go. On the same floor, someone lying
on their front or back follows a closed grip and slides briefly to a stop. Give them a walk only for movement of their own.
With `assist`, a long prone walk following a helper who has already let go can trigger `missing-grip`.

**An edge.** `pose` `hang` with `on` puts both hands on the nearest top edge of that prop and the body close to the wall below it, with the feet on the wall if there is one. A hand that reaches, or that holds
something, lets go of the edge, and the prompt then names the hand that is left. At its `end` they come up over the edge. `pose` `prone` lies on the front with the hips on the floor. With `on`, the chest is at
the edge ahead of them, and the back bends down over it only as far as a hand has to reach. `reach` with `spot` `wrist` closes the hand round a wrist. When both do it, each has the wrist of the other. Every
shot then says the same hand and the same wrist. The plain guide goes soft by itself from the drop until they are up again, because a model copies the legs of a solid here. `examples/ledge.scene.json` has all of it: somebody drops, hangs, is gripped and is hauled up.

Every action can have `how`: the way it is played, in a few words. It goes into the prompt beside the action.

| `pace`   | Metres each second |
| -------- | ------------------ |
| `stroll` | 0.4 to 1.0         |
| `walk`   | 0.9 to 1.9         |
| `run`    | 2.0 to 6.5         |
| `sprint` | 5.5 to 9.5         |

A `run` is a steady run, as for a bus. **Whoever is hunted sprints**: long strides, high knees, driving arms, and 1.5 seconds to get up to speed. In our first films people ran for their lives at 4.6 m/s, and
everybody saw a jog.

### What happens, and what has a weight

An event is one entry in `causes`: `id`, `at`, and `does`, a whole sentence. Everything that follows waits for it. So a door does not fall before the kick, and nobody jumps before the floor goes.

| Field of a cause | Means                                                                                                                 |
| ---------------- | --------------------------------------------------------------------------------------------------------------------- |
| `after`          | The cause that this one follows from                                                                                  |
| `by`, `of`       | The person who does it, and what it happens to. The hand or foot has to reach it at that second                       |
| `push`           | Metres a second that `of` gets, east, north and up                                                                    |
| `gravity`        | `{ "down": [1, 0, 0], "over": 1.1 }`: which way everything falls from then on, and the seconds that the change takes. |
| `answers`        | The people who notice. Each of them has to do something about it within 1.5 s, and nothing before it                  |

When gravity turns, the prompt says by itself that what hangs swings over. Give the video model one picture from after the turn too, as a reference and never as an end picture. From the guide alone it left the lamps sticking out sideways.

A prop with a `body` rests, falls, swings and is pushed by physics, with all that is `on` it. It gets no `moves`. `"body": {}` is enough: its weight then comes from its size and material.

| Field of a body  | Means                                                                                                                                                             |
| ---------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `until`          | The cause that sets it free. Without it, the prop is loose from the start                                                                                         |
| `weight`         | Kilograms                                                                                                                                                         |
| `joint`          | `{ "kind": "hang", "long": 0.6, "holds": 4 }` tears off at four times its weight, `{ "kind": "rail", "along": [0, 0, 1] }`, `{ "kind": "hinge", "side": "left" }` |
| `breaks`         | Metres a second at which it goes to pieces: a vase 2, a chair 6                                                                                                   |
| `bounce`, `grip` | 0.05 and 0.5 without them. Leave `bounce` low: the video model bounces things in its own way, and a hard bounce in the guide is a second opinion                  |
| `soft`           | How soft the guide shows it at its fastest, 0.45 without it                                                                                                       |

- What still has `moves` in a scene with causes says what moves it: `movedBy`, a cause or words such as "its own legs".
- The guide draws what falls a little soft, sharp again when it rests. It fixes when, where to and how heavy. The video model finds how it turns and what breaks off.
- People are not thrown by physics. Give them a `stunt`, a `pose` or a `sprint` that answers to the cause.
- A close call is an expectation: `misses`. When a thing hits, or passes too far away, the check tries other seconds for the cause and names the one that works.

### The look score

`underpaint look <scene>` says how far the look of each shot is decided, and never how the plan is painted: textures in the guide would be copied. A picture of the place settles the first three.

| Part      | Points | Full when                                                                                   |
| --------- | ------ | ------------------------------------------------------------------------------------------- |
| Light     | 25     | The words name its source, 15, and its colour or how hard it is, 10                         |
| Materials | 20     | Every surface that fills over 6% of the picture has a `look`                                |
| Place     | 25     | There is a finished picture of it, 15, and 24 words that carry something, 10                |
| Depth     | 15     | Something is nearer than the subject, and something is far behind. A close-up needs neither |
| Agrees    | 15     | The words and the plan name the same time of day and the same materials                     |

It is advice while you work. It cannot see whether a picture is good. Paying stops only at `no-light` and `no-picture`, and `allow` with a reason lets a shot pass.

### Soft moments

A video model copies what is sharp in the guide, and works out what is soft. So the guide shows no more of a body than can be trusted, and Underpaint chooses that by itself, from the scene
alone: the same scene always gets the same shapes. `underpaint fidelity <scene>` lists each choice with its reason.

| Moment                                              | Shape in the guide                                                                                 |
| --------------------------------------------------- | -------------------------------------------------------------------------------------------------- |
| Calm, or a run                                      | The plain solid, sharp. It keeps the places and the camera                                         |
| A fast or violent move: action score of 0.5 or more | A soft block of all the room that the body passes through. It does not tip over with the body      |
| A straight body that leans like a plank             | The same block, about half as high. Nobody holds themselves so: the pose is a guess                |
| A close-up, with a head over 28% of the picture     | A soft body, and a head with a soft edge that still says which way they look. No shoulders to copy |
| A thing that moves too suddenly                     | The thing out of focus                                                                             |

A soft shape hides what happens, so **words have to say it**. `hard-moment` stops `frames`, `pack` and `ready` where somebody has a hard moment and no `act`, `how`, event or blur of those seconds says
what happens. Say which way they face, where their hands and feet are, and what holds their weight. The **action score** goes from 0 to 1. It counts balance, sudden changes of speed, quick turns, fast
things that come close, and a stumble or a duck by its name. An even run, a rider and a flame stay near 0. It cannot read an `act`, so soften what only words tell yourself.

**Shape and blur are two settings**, and each can be left to Underpaint alone. An entry in `guide` of the scene, or of `movie.ts` for the whole film, sets one or both:
`guide: [shows([mara, tom], { shape: "box", shot: "leap" }), shows(mara, { blur: 0.4 })]`.

| `shape` | What the guide shows                                                 | For                                                                 |
| ------- | -------------------------------------------------------------------- | ------------------------------------------------------------------- |
| `box`   | An upright box in their colour: place, size and height, and no front | Fights, falls, rescues. Say in an `act` which way they face         |
| `blob`  | One solid with a head that shows which way they look                 | Talk, looks, calm moves                                             |
| `body`  | Arms and legs                                                        | A pose that has to be exact. The model copies it, stiffness and all |

- By itself, Underpaint takes a `blob` for whoever speaks or is close to the camera, a `box` for whoever is in hard moments for half of a shot or more, and otherwise a `blob`. It never takes a `body`.
- `blur` goes from 0 to 1, works on every shape for the whole shot, and may name a prop. 0 keeps somebody sharp.
- The closest entry counts, for the shape and for the blur alone: somebody in one shot, then somebody, then a shot, then everybody. `why` is for people.
- In the desk, a press on the track "Guide" changes the shape or the blur for a shot, a scene or the film. That is written to `guide.json` beside the scenes, and goes before an equally close entry in a script.
- `record` writes the shapes of a paid take into `tries.json`.

**Blur for a few seconds**, in `blurs` of the scene, takes the place of a choice: `start` and `end` on the scene's clock, `does`, and optional `of`, `amount`, `ease`, `head`, `tall`, `shot`.

- `of`: the people and props that go soft as one group. A prop takes along what is on it. Without `of` it is the whole picture.
- `does`: what really happens there. Only the prompt says it, so say where the feet are and what falls where.
- `amount`: 0 to 1, and 0.8 without it. **0 keeps somebody sharp** where a soft shape would be chosen, and `does` then says why. `ease`: the seconds in which it comes before `start` and goes after `end`, 0.5 without it.
- `head`: `true` keeps the form of the head. `tall`: the most metres that the block reaches up, for somebody who crawls or scrambles. `shot`: only in the shot of this name.

Lay them over each other: the people as one group at 0.9, what falls round them as another at 0.6, and `"all"` at 0.4 for the half second in which the room turns.

`plain` shows all of it, `empty` only props and the whole picture, `jointed` and the animatic none. No paid take has tested the chosen shapes yet.

### Sound

Only the animatic has it: the guide and the prompt never do. So it is for the person who judges the film, and costs nothing.

**Sound**, in `sounds` of the scene: `start` on the scene's clock, and `caption`, `end`, `level`, `of`, `like`, `file`, `how`.

- `caption`: what is heard, in a few words and at most 48 letters: "hammer hits the shield". Without it nobody reads it: for the second layer of one sound.
  `underpaint keys` looks for a picture where a caption starts, so give one to what happens without anybody doing it.
- `like`: what Underpaint makes for it, all at once. Places: `fire`, `crowd`, `rain`, `wind`, `water`, `birds`, `battle`, `rumble`, `grind`, `bubbles`, `drip`, `pulse`.
  What goes on: `steps`, `paws`, `hooves`, `wings`, `cloth`, `gears`, `chain`, `rope`, `scrape`, `whir`, `hum`, `rise`, `rush`, `choir`, `glass`.
  What happens once: `chime`, `bell`, `coins`, `click`, `knock`, `draw`, `clash`, `blow`, `blast`, `shot`, `shatter`, `snap`, `crack`, `roar`, `breath`.
- `file`: a recording, as a path from the scene. It takes the place of `like`. Keep both: `like` is heard where the file is missing.
- `level`: `bed` (the place, under everything), `main` (the default) or `peak` (the loudest moment). There are no decibels to set. Everything steps back under a spoken line.
- `of`: the person or prop that it comes from. It is then heard from that side of the picture, and softer from far away.
- `end`: leave it out for what rings out by itself, or lasts to the end of the scene. `how`: words for whoever makes the finished sound.

Every scene has one `bed`. Take the seconds from the script, `start: osric.now`, so that a sound moves along with its cause. Three to six for a scene are enough.

**Real recordings**: `underpaint sounds` finds free ones, and [the recording guide](plugins/underpaint/references/find-the-sound.md) says how to choose. A search goes to Openverse and Wikimedia Commons with your words, and to nobody else. Openverse
takes ten new searches a day. A movie that has a `sounds.json` is checked: every `file` of its scenes needs an entry there with a licence that the film may use, and the file has to be the one that was taken. `"film": "personal"`
lets non-commercial sounds in, and is for the person to say. A movie without a `sounds.json` is not asked.

**Voice**, in `voice` of a person: `like`, one of 28 readers, `pitch` (0.7 to 1.4, where 1 is the reader's own) and `how`. Without it Underpaint picks one from the `look`. American: `heart`, `bella`,
`nicole`, `aoede`, `kore`, `sarah`, `nova`, `sky`, `alloy`, `jessica`, `river` (women), `michael`, `fenrir`, `puck`, `echo`, `eric`, `liam`, `onyx`, `adam`, `santa` (men).
British: `emma`, `isabella`, `alice`, `lily` (women), `george`, `fable`, `lewis`, `daniel` (men).

The voices are read on this computer by Kokoro, with Node or Bun. The first time it loads the model from `huggingface.co` and what runs it from npm, about 500 MB on disk. When that fails, the animatic is made without voices and the command says why.

### Acting

The grey film fixes places. Only words carry the acting, and a video model plays them to the letter.

- Write what a camera would see: breath, eyes, hands, weight. "Swallows, and folds the paper too small", not "is sad".
- Give a cause and then its effect, and the effect a little late.
- One or two things for each person in a shot. 0.7 seconds for each is the least that can be read.
- Give the listener something as well, with `meanwhile`.
- Do not write "outstretched", "frozen" or "like a statue": see `literal-word`.
- `manner` and `look` hold for the whole scene. `how` holds for one action.

**Shot**: `id`, `from`, `seconds`, `of`, `size`, `lens`. Optional: `over`, `toward`, `angle`, `side`, `move`, `operator`, `path`, `rig`, `without`, `story`,
`events`, `image`, `allow`.

| Field      | Values (first is the default)                                                                                                                        |
| ---------- | ---------------------------------------------------------------------------------------------------------------------------------------------------- |
| `size`     | No default. `establishing`, `wide`, `full`, `medium full`, `medium`, `medium close`, `close`, `extreme close`                                        |
| `angle`    | `eye level`, `ground level`, `low angle`, `high angle`, `overhead`, `dutch`                                                                          |
| `side`     | `front`, `front right`, `right`, `back right`, `behind`, `back left`, `left`, `front left`                                                           |
| `move`     | A list. Empty, or `push in`, `pull out`, `orbit left`, `orbit right`, `crane up`, `crane down`, `zoom in`, `zoom out`, `dolly zoom`, `lead`, `chase` |
| `operator` | `tripod`, `locked`, `dolly`, `steadicam`, `handheld`                                                                                                 |
| `lens`     | Millimetres on a 36 mm wide sensor. Usual: wide 28 to 35, medium 50, close 85, extreme close 100                                                     |
| `path`     | Keys `{ time, eye, at, lens, roll }` for a camera that no word describes: out of somebody's eyes, through a tunnel. `way` writes it                  |
| `without`  | Props taken away for this shot, as a crew takes out a wall to make room for the camera. They still throw their shadow                                |
| `events`   | `{ time, what }`: what happens to the place or to something that is nobody's act, on the scene's clock. "The door hits the floor"                    |
| `image`    | A finished picture of the empty place from this camera. It keeps the room the same after a cut                                                       |
| `story`    | What happens and what people feel, in a sentence or two. The video model cannot see it in clay                                                       |

## How the camera behaves

- `size` and `lens` together fix the distance. A longer lens stands farther away and flattens the background.
- `tripod` and `locked` stand still and are set for the middle of the shot. Use `dolly` or `steadicam` for somebody who walks.
- `lead` runs ahead of the subject and looks back at them, and `chase` runs behind. Both go the way that the subject goes, so they swing round every corner that the subject takes.
- `over` stands behind that person's shoulder. `side` then only says which shoulder: `front left` looks past the right one.
- `toward` names whoever the subject deals with. `side` then counts from the way to them, and not from where the subject happens to look. Use it for
  every shot of two people, so that they never swap places at a cut. `between` does.
- Choose one of legacy moves, a path or a [rig](docs/sdk/schema-rig.md). Use `camera.rig(camera.subject(), camera.orbit({ degrees: 180 }))` for a half circle.
  A rig has one base and optional timed cues. Subject and group bases use `angle`. Only subjects take `side`, `toward` and `over`. See [presets and units](docs/sdk/camera.md).
- `path` replaces `side`, `angle`, `over`, `toward` and `move`. Operator sway still applies. `size` then only says how large the subject was meant to be, and the
  facts measure how large it is. Use it for a few seconds that need it, and words for the rest: the check can suggest another word, and no other path.
- For a prop, `side` counts from the front of the person who holds it.
- In a room, the camera needs space. Take the wall behind it away with `without`.

## How bodies behave

- Walking, running, turning and standing are recordings, chosen and joined to fit your times. Feet stay where they are put down.
- A walk starts and stops inside its `start` and `end`, so leave about a second for that. A turn of 180 degrees takes about 1.7 seconds.
- The head turns first and the body follows. Two walks without a pause between them are one way with a round corner.
- A `roll`, `slide` or `dive` softens the plain solid into a low block with faded edges, and back, half a second each way. The block is the room that the move
  takes: the prompt says that the body is somewhere in it and fills only a part. People see the body itself in the animatic. For any other hard moment, see `blurs`.
- Hands, sitting, kneeling, falling and blows are worked out, and look plainer than the walks.
- Recordings of walking end near 1.5 m/s and of running near 3 m/s. Faster ways are stretched. A `sprint` is worked out, because no recording is that fast.

## Direction

For action and dialogue, use [the rescue](examples/rescue.ts) and the [directing guide](docs/directing.md). Keep people in `cast`, even if the plain guide uses boxes. Add `direction` to the scene as a list. Entries use the following fields. Times are seconds on the scene clock. A nonempty list selects compact direction in the prompt and requires a description or picture for every actor and fixed prop.

| kind         | Fields                            | What is checked                                                                                                                              |
| ------------ | --------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------- |
| `cast`       | `who, height`                     | Real actor with the expected height in metres. Size tolerance is 2%.                                                                         |
| `fixed`      | `what, speed`                     | Prop dimensions at keys against the initial size and world travel at keys and frame times against the limit in m/s.                          |
| `carry`      | `who, what, start, end, distance` | Maximum metres from chest to prop centre through release. A `hold` moves the prop with the hand.                                             |
| `support`    | `who, on, start, end`             | Waist over the top footprint of a named solid within a height band. Use for a flat platform.                                                 |
| `runThrough` | `who, cause`                      | A run reaches the named cause within a frame. A run starting at zero opens in stride and a run ending at the cause does not brake first.     |
| `assist`     | `who, by, edge`                   | Keep a palm within 4 cm of the wrist through the grip spanning the end of the hang. Omit for a self-climb.                                   |
| `onCamera`   | `who`                             | Check speaker angle and apparent head size at three points per intersection of line and shot, even without a recording. Omit for voice-over. |

These commitments fail with `invalid-direction`, `scale-drift`, `position-jump`, `lost-carry`, `unsupported-body`, `early-stop`, `missing-grip`, `missing-look` or `unseen-mouth`. Correct the stage, camera, reference or timing before packing. Partial scans of a person's face or reach are proxies for legibility and contact. Inspect the rendered guide and the real performance.

Run `underpaint pulse <scene> --clay <guide.mp4>` for a guide and `underpaint pulse <scene> <draft.mp4> <final.mp4>` for corresponding takes. The JSON is evidence for review. Successful decoding alone says nothing about approval. Use the matching scene and time range for every input.

## Measure and improve the guide

For a moving group, chase or rotating support, run `underpaint optimize <scene> <new-folder> --preview` before making plates. This includes the local contact and track pass, then searches whole performances and camera combinations. Inspect `sequence.json`, `index.html` and the exported `candidate.scene.json`. Use `--guide jointed` to see limbs and paw placements. Verify the intended guide independently. The scene stores solved runners in `motion.stride`, foot locks in `motion.feet` and supported beast roots in `motion.paws`. Keep the original and review timing, reveals and residual faults before packing. See [sequence optimization](docs/sequence.md).

Before choosing cameras or making plates, run `underpaint motion <scene> <new-folder> --preview` on the whole performance. It tries contact, path and moving-floor repairs locally. Check `motion.json` for residual flags and rejected changes. Inspect the original and candidate in `index.html`. Run `motion` with `--check-only` for diagnostics alone. Use `--guide jointed` to inspect limbs, then verify the chosen production guide. Pass the chosen scene to `improve` and recheck motion after camera changes. See [motion rehearsal](docs/motion.md).

Run `underpaint measure <scene> <new-folder> [--guide plain|jointed|empty] [--width pixels] [--shot id] [--watch name] [--maps]`. The manifest lists exact frame intervals for suspected problems. Read the matching rows of `frames.jsonl` for the visible surface, depth, occluder, camera and marks. Use native width for decisions. Optional raw maps take eight bytes per pixel per frame. All measurements precede blur and encoding.

Run `underpaint improve <scene> <new-folder> [--guide plain|jointed] [--shot id] [--watch name] [--preview]` before painting plates or spending credits. Use the whole scene. Add `--watch` for each subject that must stay visible in the selected shot. Inspect `changes.json`, including remaining preflight findings and unchanged shots. With `--preview`, open `index.html` to step through the two guides. Recheck and pack `candidate.scene.json` with the same guide, or transfer the camera edits back to the source and remeasure. A candidate carries no approval. See [the measurement guide](docs/measurements.md).

## Expectations

Write them from the story, not from what the scene already does. All are errors when they fail.

| `kind`         | Fields                          | True when                                                                           |
| -------------- | ------------------------------- | ----------------------------------------------------------------------------------- |
| `sees`         | `shot`, `what`, `least`         | It can be seen for this share of the shot. Default 0.9                              |
| `hides`        | `shot`, `what`                  | It is never in the picture                                                          |
| `showsFace`    | `shot`, `who`                   | A face, not a profile, for most of the shot                                         |
| `reads`        | `shot`, `what`                  | The front of a letter or a dial is turned to the camera and at least 9% high        |
| `leftOf`       | `shot`, `what`, `of`            | Left of it in the picture, all the time                                             |
| `fills`        | `shot`, `what`, `least`, `most` | Its share of the height of the picture, in the middle of the shot                   |
| `goes`         | `shot`, `what`, `way`           | `left`, `right`, `nearer` or `farther`, from the first frame to the last            |
| `cameraHeight` | `shot`, `least`, `most`         | Metres above the ground, for the whole shot                                         |
| `near`         | `who`, `to`, `within`, `time`   | At most this many metres apart                                                      |
| `faces`        | `who`, `to`, `time`             | The face points at it                                                               |
| `misses`       | `what`, `who`, `least`, `most`  | A thing that falls passes this close and does not touch them. Default 0.03 to 0.4 m |
| `holds`        | `who`, `prop`, `time`           | It is in their hand                                                                 |

Good ones to start with: `showsFace` for each spoken line, `holds` before and after each hand-over, `leftOf` for each
conversation, `cameraHeight` for each low or high angle.

## Rules

| Rule                  | Level            | Means                                                                                                                           | Usual fix                                                            |
| --------------------- | ---------------- | ------------------------------------------------------------------------------------------------------------------------------- | -------------------------------------------------------------------- |
| `duplicate-name`      | error            | Two things share a name                                                                                                         | Rename one                                                           |
| `never-heard`         | warning          | A sound has nothing to be made of, ends before it starts, or no shot films its seconds                                          | Add `like`, or move it                                               |
| `long-caption`        | warning          | A caption has more than 48 letters                                                                                              | Say it shorter, and put the rest into `how`                          |
| `unknown-name`        | error            | Something points at a name that is not there                                                                                    | Take the name in `fix`                                               |
| `walk-through`        | error            | A straight walk goes through a prop higher than 0.2 m                                                                           | Stop 0.3 m short, or add a walk round it                             |
| `inside-prop`         | error            | A body is inside a prop, also when somebody falls, sits or turns                                                                | Move the prop, or the person                                         |
| `out-of-reach`        | error            | A hand stops short of what it goes to                                                                                           | Stand at the place in `fix`                                          |
| `not-held`            | error            | Somebody gives away what they do not hold                                                                                       | Add a `hold` that lasts until the `give`                             |
| `swings-into`         | error            | A door swings through somebody                                                                                                  | Change the sign of `degrees`                                         |
| `misses-seat`         | error            | Somebody sits down beside the seat                                                                                              | Stand at the place in `fix`                                          |
| `unmet`               | error            | An expectation is not true                                                                                                      | Take the camera in `fix`: it was tried                               |
| `carried-in-circles`  | error            | A thing is carried by itself in the end, or a person by a person                                                                | Let the last thing stand on the ground                               |
| `keys-out-of-order`   | error            | Two keys of `moves` or `path` are not in order of `time`                                                                        | Sort them                                                            |
| `walk-pace`           | warning          | The distance and the times do not fit the pace                                                                                  | Move `end`. Then check later actions                                 |
| `forced-step`         | warning          | Nobody starts, turns or stops as fast as this walk asks                                                                         | Give the walk the seconds in `fix`                                   |
| `limp-fall`           | warning          | Somebody runs and then lies flat on their back, so the model films a doll                                                       | `roll`, `slide` or `dive`, then `crouch`                             |
| `even-run`            | warning          | More than 5 s of running in which nothing happens to them                                                                       | A glance back, a stumble, a corner or an `act`, with its cause       |
| `even-chase`          | warning          | Somebody is hunted at less than 5.8 m/s, or the distance stays the same for 3 s                                                 | `sprint`, and let the hunter gain and lose                           |
| `nothing-holds-it`    | error            | A thing hangs in the air and nothing carries it                                                                                 | The place in `fix`, a `body`, or a `joint`                           |
| `nothing-holds-them`  | error or warning | A hang has no support through the edge, body or a closed grip on a supported helper (error), or feet stay in the air            | Keep a hand free or bring the helper within reach before letting go  |
| `moves-without-cause` | error            | In a scene with `causes`, a thing has `moves` and nothing says why                                                              | A `body`, or `movedBy`                                               |
| `stops-in-air`        | error            | Something falls, stops on nothing, and falls on. In a scene without `causes` this is a suggestion, and the line above a warning | A `body`, with one cause                                             |
| `before-its-cause`    | error            | Something moves or somebody acts before what they answer to                                                                     | The second in `fix`                                                  |
| `does-not-react`      | warning          | Somebody in `answers` does nothing within 1.5 s of the cause                                                                    | `.reacts(cause)`, then a `stunt`, a look or a sprint                 |
| `copied-pose`         | warning          | The ground under somebody leans more than 40 degrees, and the guide is sharp                                                    | The entry for `blurs` in `fix`                                       |
| `seems-to-float`      | warning          | The ground under somebody leans more than 40 degrees, and the camera does not turn with it                                      | The `roll` in `fix`, or a camera along the line that all turns round |
| `box-hides-face`      | warning          | Somebody who speaks or is close was set to a `box`, and no `act` says which way they face                                       | An `act`, or `shape: "blob"`                                         |
| `no-light`            | when paying      | Nothing says where the light of a place comes from. Only what costs money refuses it                                            | A source, its side and its colour in `look`, or an `image`           |
| `no-picture`          | when paying      | `ready --no-frames`, and no picture shows the place                                                                             | `image` of the scene, or key frames                                  |
| `hard-moment`         | warning          | The guide goes soft over somebody, and no words say what happens there. For a thing it is a suggestion                          | An `act` or an event of those seconds, or the entry in `fix`         |
| `allowed-for-all`     | warning          | More than two shots allow a rule that guards the money with one and the same reason, or without any                             | Take it out, and allow it only on the shot that `check` names        |
| `rushed-line`         | warning          | More than 3.6 words a second                                                                                                    | Move `end`, or cut words                                             |
| `talk-over`           | warning          | Two people speak at once, and a model gives both voices to one mouth                                                            | Begin the second line at the second in `fix`                         |
| `unseen-mouth`        | warning          | A recorded line from a head below 8 % of the picture, or from behind                                                            | A closer size, or lay the recording under the picture                |
| `camera-blocked`      | error            | The camera is inside a wall, a prop or a person                                                                                 | Take the `side` or `without` in `fix`                                |
| `hidden-subject`      | error            | Something hides the subject for more than a third of the shot                                                                   | Take the `side` or `without` in `fix`                                |
| `out-of-picture`      | error            | The subject is outside the edges for more than a third of the shot                                                              | `operator`: `tripod`, or start the shot later                        |
| `crosses-line`        | warning          | Two people swap sides at a cut. Measured in both pictures                                                                       | Film one of them from the other side, or use `between`               |
| `head-cut-off`        | warning          | The top of the picture cuts off somebody beside the subject                                                                     | Take a wider size, or make them the subject                          |
| `no-acting`           | warning          | People are in a shot, and nothing says how they play it                                                                         | Add `act` or `how`, or a `story`                                     |
| `only-a-feeling`      | warning          | Words that name a feeling and show nothing                                                                                      | What it does to breath, eyes, hands or weight                        |
| `literal-word`        | warning          | A word that a model plays to the letter, such as "outstretched"                                                                 | Take the words in `fix`                                              |
| `crowded-shot`        | warning          | Less than 0.7 s for each thing that happens                                                                                     | Cut a thing, or give the shot more time                              |
| `changes-in-words`    | warning          | Clothes or a place change, and only a sentence says so. The model shows it from the first second on, or as a cut                | `outfits` or `scenery`                                               |
| `changes-at-once`     | warning          | Two changes in the same seconds, or one that is too fast to follow                                                              | One after the other, each with most of a second                      |
| `thin-place`          | warning          | Fewer than 24 words for a place, where each thing with a `look` in the picture counts as 5. It comes back nearly empty          | Walls, floor, what stands about, where the light comes from          |
| `never-filmed`        | warning          | A line or an `act` that no shot shows to its end                                                                                | End the last shot on `whole(ada.now)`                                |
| `changes-unseen`      | warning          | A thing is changed where no shot shows it, and is different later                                                               | Do the `change` inside a shot                                        |
| `unknown-background`  | warning          | A wall fills the background and nothing says how it looks                                                                       | `look` for the wall, or an `image` for the shot                      |
| `jump-cut`            | warning          | Two shots in a row look almost the same                                                                                         | Change the size by two steps, or the side                            |
| `time-jump`           | warning          | The clock moves at a cut                                                                                                        | `from` = previous `from` + `seconds`                                 |

Allow a warning about a shot on the shot that is named: `"allow": { "time-jump": "the walk home is skipped" }`. The reason is for a
person to read, so write one that a director would accept.

## What the rules cannot see

They do not judge the story. Open the sheet and check:

- Does the frame have depth, or does everybody stand flat against one wall?
- Is an over-the-shoulder shot free of the front person's head?
- Does each shot show something that the last one did not?
- Do people move like people? **Judge this in the moving film, never on the sheet.** Look at 8 frames of each second of one walk: do the arms
  swing against the legs, does the trunk turn, does the weight go from foot to foot?
- Does each line have its cause in the picture? Somebody who answers a letter has to open and read it first.
- Does the `image` of the place agree with your plan? The table, the fire and the door have to stand where the scene has them.
- Does anybody stand still for longer than a person would?
- Is a held prop held from the first shot that shows it?
- Does the punch, the hand-over or the fall read at a glance, or does a table hide it?

## The video model

`pack` writes for Seedance 2.5, or with `--model seedance_2_6` for Seedance 2.6, or `seedance_2_6_flash` for its cheap sister: 4 to 30 whole seconds, 24 to 60 frames a second. It refuses a scene that does not fit and says why. The first
has a cheap draft at 480p. The second starts at 720p.

- **Keep the guide plain.** It is the default: one solid or box for each person, without arms or legs. In nine takes it gave the best acting and kept everybody in
  place. `jointed` made one model copy stiff arms. `empty` is for one person alone: two people lost their places. Never add detail to a guide.
  `--blur 6` hides the edges of the solids as well. It is not the default: once it kept people apart better, and once two people swapped. Compare two takes of each before you rely on it.
- **At most 400 words** for Seedance 2.5, better 350, and 600 for Seedance 2.6. Past that, a model leaves things out, and you do not choose which. So `prompt` chooses, and says what it left out: first walks and
  corners, which the guide shows anyway, then lamps and things in the room, then looks. **What you wrote always stays**: lines, acts, every `how`, `look` and `story`. When those alone are too many words, shorten them or film
  fewer shots at once. Two to four shots in one clip. `pack` refuses a scene with a fifth more words than the model plays, and names the takes it fits in.
- A prop with `guide: []` and no `look` is a helper, for eyes to go to or a camera to turn to. The words never name it.
- Write `look` for the scene and for each person. Without them the model invents. In a shot without faces, the prompt repeats who wears what.
- **Show a face whenever two people touch.** In a close-up of hands alone, people swapped in two of five drafts.
- Give the scene an `image` of the place when it matters where things stand, and one for each person. Draw the place from an empty still of your own scene.
- **Key frames are painted from `frames`.** Its words say who is where, how large, which way they face and what they are in the middle of. They never name blur: that belongs in the guide film, and what your `look` says about it is
  left out. Whoever runs, falls or hits is a soft shape in `plan.png`, because an image model copies a stiff body. Clothes and places are those of that second, and in the middle of a change both are there.
- **A take ends on the picture that the next one begins on**, when no cut lies between them. That key frame goes along as `end_image` of the one and as `start_image` of the other, so both can be made at once. It worked for six joins of one run. Where five things
  happened in four seconds, the take missed its last picture. So: one large event for every four seconds, and look whether the last picture was reached.
- **Spoken lines go along as recordings.** Give `say` a `file` and a `to`. The words then say "Ben turns to Ada and says, in the voice of audio 2", and `voice-2.wav` lies in the pack, without its silence and at least two seconds long. One paid take of five seconds had both
  lines on the right lips. A recording that is longer than its line is refused. A finished film keeps the steps and hits of a take, and not its music: see the [soundtrack](packages/libraries/typescript/pure/soundtrack/README.md).
- Ask for two takes or more. One take shows what can happen, and not what usually does.
