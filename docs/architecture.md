# Architecture

Underpaint is a compiler for shots. An agent writes the previs as code, checks it and revises it. The same scene always gives the same bytes.

The shot sets the limits of the engine. A director writes who catches whom at the ledge and when. Block-in owns the joints and contacts.
A detailed preview should get its motion from the same actions. Keep costly work optional so the agent can check edits quickly.
Reuse the result for checks, cameras and both films, in any frame order.
Detail that helps a person judge the catch can stay in the animatic. Give the model the simplest guide that carries the action.

## Parts

Underpaint is the whole system. It is made of parts, and each could stand without those that come after it.

| Part               | Does                                                                                                                           | Its packages begin with |
| ------------------ | ------------------------------------------------------------------------------------------------------------------------------ | ----------------------- |
| **Block-in**       | The 3D engine. It takes a scene written as code, moves its people and its camera, checks it, and draws and sounds it           | `block-in`              |
| **Overpaint**      | What lies on top of a film: captions, titles, notes, letters, code panels and effects. It knows nothing about scenes           | `overpaint`             |
| **The soundtrack** | The sound of a film as one plan: steps and hits from their causes, one music, voices, rooms, and the mix                       | `soundtrack`            |
| **The cut**        | Where takes become one film: their order, joins and repairs, one light, one look and one sound                                 | `cut`                   |
| **Underpaint**     | Everything round them: the command, the desktop app, what a movie keeps, and what goes to a video model and comes back from it | `underpaint`, or none   |

A painter blocks in the large simple shapes first, and a film crew calls the same step blocking. Block-in uses no other part. Overpaint, the soundtrack and the cut know nothing of Block-in, because a finished
film can come from anywhere, and the cut may use Overpaint but not the other way round. `sgt check` holds them to it. Films do not see these names: they import `underpaint.ts`, and people type `underpaint`.

The authored SDK and its [offline reference](sdk/README.md) come from `block_in_script` and the schema. The camera solver serves
every drawing and measurement. `block_in_facts` owns frame schedules and projected samples. `block_in_language` uses them to
compare edits against optional intentions. Only the CLI knows about the compiler process, watch sessions and comparison files.

## Folders

| Folder                               | Holds                                                                                                                           |
| ------------------------------------ | ------------------------------------------------------------------------------------------------------------------------------- |
| `packages/runtimes`                  | What runs: the command, the desk, the desktop app and the public site. Nothing depends on a runtime                             |
| `packages/libraries/rust/pure`       | Block-in, and the crates of Underpaint over it. None of them prints, ends the process or knows of a page                        |
| `packages/libraries/typescript/dom`  | What pages are made of: the design system of the desk, the brand, the stage, Overpaint, and the bridge to the app               |
| `packages/libraries/typescript/pure` | What is written as code and checked without a page or a file: Overpaint, the soundtrack, the cut, and the recordings of our app |
| `packages/libraries/typescript/bun`  | What programs share that need files and other programs                                                                          |
| `scripts`                            | What `sgt ci run` starts and Sergeant has no plugin for                                                                         |

A folder has the name of its package. So `packages/libraries/rust/pure/block-in-camera` holds the crate `block_in_camera`. The crates of Underpaint itself keep `underpaint_` before the name of their folder: `pack` holds `underpaint_pack`.

## Layers

A crate may depend only on layers above it. `sgt check` enforces the list in `sergeant.jsonc`.

| Layer | Part           | Package               | Owns                                                                                                                                                              |
| ----- | -------------- | --------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| 1     | Block-in       | `block_in_schema`     | Every type an agent can write, JSON and MessagePack, the JSON Schema                                                                                              |
| 2     | Block-in       | `block_in_bank`       | Recordings of a real person who stands, walks, turns and runs, and how they are stored                                                                            |
| 2     | Block-in       | `block_in_physics`    | Weights: what falls, swings, slides, is pushed and breaks, 240 steps a second, and a record of every contact. It knows boxes and forces, and nothing about scenes |
| 3     | Block-in       | `block_in_motion`     | Where everybody and everything is at any second: walks, poses, hands, doors, falling things                                                                       |
| 3     | Block-in       | `block_in_script`     | The TypeScript types, printed from the schema, and the helpers beside them                                                                                        |
| 4     | Block-in       | `block_in_camera`     | From "medium, over his shoulder" to a camera, and how it follows                                                                                                  |
| 5     | Block-in       | `block_in_facts`      | What a shot shows, in numbers and words: place, size, distance, how much is hidden                                                                                |
| 5     | Block-in       | `block_in_draw`       | The animatic, the three guides, contact sheets and overhead plans                                                                                                 |
| 5     | Block-in       | `block_in_sound`      | The sounds of a scene, made in code, mixed with the voices, and when each one is heard                                                                            |
| 6     | Block-in       | `block_in_lint`       | The rules, the expectations, and the search for a camera that works                                                                                               |
| 6     | Block-in       | `block_in_stage`      | A scene in three dimensions: its people, things, light and blobs, in three.js. The desk and the site draw with it                                                 |
| 7     | Block-in       | `block_in_language`   | Film Language, beat validation, evidence, suggestions and alternative coverage                                                                                    |
| 8     | Overpaint      | `overpaint`           | What lies over a finished film, written as code, and the check of it. It draws nothing and depends on nothing here                                                |
| 9     | Overpaint      | `overpaint-stage`     | Draws it: glass that bends the film, code that comes into focus, lettering that lights up, letters that burn                                                      |
| 9     | The soundtrack | `soundtrack`          | The sound of a film, written as code, the check of it, and the mix: samples in, samples out                                                                       |
| 10    | The cut        | `cut`                 | A film made of takes, written as code, and the check of it: joins, repairs, light, look and sound                                                                 |
| 11    | Underpaint     | `underpaint_pack`     | Prompt and request for a video model or a key frame, one file for each model, and the review of what comes back: cuts, and people against the plan                |
| 11    | Underpaint     | `underpaint_bridge`   | Every message between the desktop app and its pages, and their TypeScript, printed into `@underpaint/bridge`                                                      |
| 11    | Underpaint     | `film-files`          | What the programs that make films share: reading a film that is written as code, ffmpeg, and the print of a check                                                 |
| 12    | Underpaint     | `underpaint_desk`     | What the film desk shows: the key frames and their reasons, who is seen when, where everybody is, and the brief                                                   |
| 12    | Underpaint     | `underpaint_library`  | What a movie keeps: gives each scene its style, setting, words and pictures, and works out which pictures are missing                                             |
| 12    | Underpaint     | `underpaint_sounds`   | Free sounds: what each source is asked and answers, which licences a film may use, and what a recording measures. It reads no file and asks no server             |
| 13    | Underpaint     | `underpaint_design`   | How the desk looks: palette, themes, icons and components, in StyleX. It knows nothing about films                                                                |
| 13    | Underpaint     | `underpaint_brand`    | How the public site looks: colours, typefaces and the logo, in CSS                                                                                                |
| 13    | Underpaint     | `takes`               | The recordings of our own app for the site, each one a file                                                                                                       |
| 14    | Underpaint     | `overlays`            | The overlays of our own films, in the look of the brand                                                                                                           |
| 14    | Underpaint     | `underpaint_cli`      | The command, its reports and its exit codes, and the small server behind `underpaint open`                                                                        |
| 14    | Underpaint     | `underpaint-renderer` | Every window, a page in React and three.js: the desk, and the first window of the app. It draws what the command answers and works nothing out                    |
| 14    | Underpaint     | `marketing`           | The public site, underpaint.xyz. It shows the real desk                                                                                                           |
| 14    | Underpaint     | `overpaint-render`    | The program `overpaint`: check an overlay, draw one picture or the whole film, and film a page that somebody uses                                                 |
| 14    | Underpaint     | `soundtrack-render`   | The program `underpaint-soundtrack`: check a plan, and mix it with ffmpeg reading the files                                                                       |
| 14    | Underpaint     | `cut-render`          | The program `underpaint-cut`: check a cut, look at its joins, and make the film                                                                                   |
| 15    | Underpaint     | `underpaint-main`     | The native side of the desktop app, in Tauri: windows, menus, what was opened, and one command for each movie                                                     |

Cloth, ropes and exports to OpenTimelineIO and OpenUSD are designed and not in the repository. Each is added with its first working part, never
as an empty folder.

## How the desk looks

`underpaint_design` has three steps, and each uses only the one before it.

1. `palette.stylex.ts`: raw colours by hue and step.
2. `tokens.stylex.ts` and `light.ts`: what each colour is for, dark and light, and the only sizes, gaps and corners there are.
3. `parts/`: components. They take no class and no style from outside, so a page cannot bend one.

Whatever stands before words is an **adornment**: an icon, a status, a face, a small picture. The part that it stands in says how large it is, once, with
`Adornment room`. `Icon`, `Status` and `Avatar` read that size and need none of their own, so a row, a chip or a tab takes any of them.

A component with parts is a family, such as `Row.Root`, `Row.Lead`, `Row.Title` and `Row.End`, or `Tree.Root`, `Tree.Item` and `Tree.Children`. A page puts the
parts together, and they line up by themselves. So a tree draws its own lines, which end in the middle of whatever row they lead to.

### One movie

The command answers with one scene at a time, each on a clock that starts at zero. `movie.ts` puts them one after the other and is the only place that does so: every time
that a component reads is a second of the movie. The cast and the props are collected there too, by their `id` over all scenes. So a person who is `fizzwick` in two scenes is one person with one page.

What the desk says about the movie is worked out and never stored. `underpaint_desk::sights` looks through the film camera six times a second and says who is in the picture, and
`underpaint_desk::brief` writes the movie in words from the same facts. Nothing on the desk can be edited, so nothing on it can disagree with the scripts.

What belongs to no single scene stands in `movie.ts`: the style, the library and the settings. `underpaint_library::dress` writes them into each scene right after it is read, so the check, the prompt and the pack
read one whole scene and know nothing of a movie. A scene without a movie file is left as it is. `wants` looks through every camera, twice a second, and works out which pictures the movie asks for. Nobody keeps that list, so it cannot go stale.

What people do has the name that a film crew uses. The whole of it is the **action**. **Blocking** is where people go and stand, **business** is what they do with things,
**performance** is how they look and feel, and **dialogue** is what they say. `underpaint_pack::Craft` decides which one a deed is.

### Where the free view stands

`about.ts` says what a shot is about: whoever is large in its picture, or else whom or what the script names, and only without that whatever the camera points at. `framing.ts` is arithmetic and knows nothing of three.js. It is given the film camera, the people that this camera films and how much the shot is about each. It tries views round and above the
camera, each as near as it can be with everything in the picture, and keeps the one with large people, nobody hidden, and the camera in sight. `theatre.ts` asks it at each cut, and stays where it is
when that is nearly as good, so the view does not jump about in a conversation.

### How it runs

The desk is one program and one page. `underpaint open` serves both, at an address that only this computer can reach. While somebody works on it, `sgt dev underpaint-renderer` lets Vite serve the page and starts the
command beside it: `needs` in the page's `sergeant.jsonc` says so, and `source.ts` is the only file that knows where the answers come from.

### The desktop app

The app is a window round the command, and knows nothing about scenes. For each movie it starts `underpaint open --leashed` and shows the address that the command prints. So a movie looks the same in the app and in a
browser, and a film that works with the command works in the app. `underpaint-main` is the native side, and every window shows `underpaint-renderer`. It links neither the command nor the renderer. `parts.rs` finds them inside a packed app, or where `sgt build` left them.

- **A command lives as long as its window.** `--leashed` means that it ends when its standard input closes, which happens too when the app dies. `scripts/app.sh` kills a real app and looks.
- **No window is ever empty.** A window opens hidden and shows with its first frame, which is the outline in the renderer's `index.html`: the ground, the title, and a small picture of the film out of focus. The page then calls
  `begin`, and the native side starts the command and sends the window to it. The desk has the same outline, and `curtain.tsx` lifts it when the stage has its first scene. A movie that does not open says so there.
- **On a Mac the buttons of the window stand in the row of the tabs.** `windows.rs` puts them there and `frame.tsx` leaves the room. The two numbers belong together, and so does the size of the row in `index.html`.
- **There is one interface between the two halves.** `underpaint_bridge` says in Rust what every message is, and prints the TypeScript types and a check for whatever a page receives. `@underpaint/bridge` is the only
  code of a page that knows about the app: a page calls `home.open(folder)`, and never Tauri. Both sides refuse what they do not know. A test fails when the printed types are old. The messages are JSON: they are
  few and small, and what is large comes from the command.
- **A page can do little.** There is one command for each kind of page (`home`, `opening`, `desk`), with asks of its own, and `page` for all. A desk may only move its window, say which theme is worn and say how it is. Every
  other address opens in the browser. `tauri.conf.json` lists who may call what.
- **No fault of a page reaches the app.** `entry.effect.ts` is the first script, and loads the rest inside a net, so a file that throws while it loads ends in words and a button. `Safe` keeps a fault in one part of the
  desk from the others. A page says `up` when it stands. When one stays silent, or its process dies on a Mac, `pulse.rs` asks with a window of the system. `scripts/broken.effect.ts` breaks a real app in both ways.
- **Updates need no page.** `update.rs` begins to look before any window opens, even when parts of the app are missing. It asks with a window of the system and installs by itself. A page that breaks makes it look at once.
- **Scripts are asked about once.** A movie with TypeScript scenes is a program, so its window asks before a folder is opened for the first time. A folder of `.json` scenes opens at once.
- **It keeps one file**, `desk.json`, with the movies, the theme and the folders that were allowed, and one picture for each movie.
- **A page knows where it is** from `hello()` in the bridge. In a browser it is `undefined`. The desk leaves room for the buttons of a Mac window and remembers its theme in the app.

### Every kind of thing has one look

| Thing       | Where it is decided     | How it shows                                                                                                  |
| ----------- | ----------------------- | ------------------------------------------------------------------------------------------------------------- |
| Place       | `places.ts`, `kinds.ts` | One icon and one name in the sidebar, the windows, the search and the menus                                   |
| Scene, shot | `states.ts`             | A circle that fills: staged, pictures under way, ready to film, filmed, or a problem. Read from what is there |
| Key frame   | `kinds.ts`, `KeyMark`   | A diamond in ochre: filled when it is worth a picture for a video model, hollow when only a reader needs it   |
| Person      | `Avatar`, `Speaking`    | A face in a circle, in one hue for the whole movie, and small bars that move while the person speaks          |
| Part played | `badges` in `kinds.ts`  | A badge on the avatar: a star for cast, a group for extras, a box for props, a house for set dressing         |
| Prop        | `looks.ts`              | A picture in a square, and the same properties as a person: words, form and colours                           |
| Action      | `crafts` in `kinds.ts`  | An icon for each craft: blocking, business, performance, dialogue                                             |
| Camera      | `lenses` in `kinds.ts`  | Size, lens, angle, side and who holds it, each with an icon                                                   |

Every face is drawn by `underpaint_desk::portrait` from the script, with the renderer that draws the film, on a clear ground. So somebody who changes their clothes in a
script has a new face at once. A finished picture that the script names comes first.

### What is open

`machine.ts` is a state machine, and the only thing that decides what is open: which of the views (stage, storyboard, brief, library, problems), which windows over it and in what order, whether the film is on the whole screen, how much
plays, how the stage is seen, and whether the search is there. Components send it events such as `go`, `open` and `out`, and never set any of this themselves. It says what the player has to do
as a cue. It knows nothing of React or three.js, so `machine.test.ts` goes through it as a person would.

These rules keep people from getting lost:

- **One press goes there, and never opens a page.** A scene or a shot is shown on the stage, and it is what plays (`twice.ts`).
- **A double click opens a window**, and so do people and props. `Window.Pile` stacks them: the last one is on top, the edges of those below show behind it, and each step back closes one.
- **Tabs are at the top**, in the head of the window. The face and the name of somebody stand in the first card at the right. `Window.Root`, `Window.Head` and `Window.Tabs` leave no other place for them.
- **The same tools are wherever a film is**, on the stage and in a window (`pages/tools.tsx`): orbit, ride, camera, and animatic or blobs.
- **Facts under a film lie on a `Shelf`.** It keeps its height and scrolls sideways. Its cards are as wide as leaves a part of the next one in sight.
- **Watch shows the film and nothing else** (`cinema.tsx`): the film camera and detailed people, whatever is hidden or chosen on the desk. It closes every window, plays the movie from its first second, and
  leaves the clock where somebody stopped.
- **The eye of a row** hides it on the stage and greys its track. It says nothing about the film. Scenes, shots and key frames have none, because without them there is no film.

The free view can ride along behind the film camera. `ride.ts` works out that seat, and like `framing.ts` it is only arithmetic.

Ochre means a key frame, and in a badge the cast. Indigo means finished, chosen or switched on. The rest is grey, so that the pictures have the colour. Icons are
Iconic's, and ours on the same grid where it has none.

What scrolls ends in one of two ways. Where a divider line cuts it, it runs straight into the line, with no fade and no gap: the line says that there is more. Only where there is
no line does it fade and blur away. `Scroll` is told at which ends a line stands, and `Page.Body` works that out for every page.

## One set of facts

The check, the prompt and the review all ask `block_in_facts` where somebody is in the picture. So the prompt cannot say "Osric on the left"
when the check proved that he is on the right, and the list for the finished video asks for exactly what was planned.

## Two pictures of one moment

`block_in_motion` gives one moment. `block_in_draw` paints it in two ways.

- **The animatic**, for people. Triangles, one sun or moon with a shadow picture, six shadow pictures for each lamp, materials worked out from the
  place on the surface in metres. A pattern finer than a pixel is left out, so that nothing flickers. Where two surfaces lie closer than numbers of 32 bits can tell apart, a long
  lane shows stripes of the grass under it. So `raster.rs` and `surface.rs` use 64 bits, and of two things in exactly one plane the first in the scene shows everywhere.
- **The guide**, for the model. One flat colour for each person, and no limbs: a model copies the limbs that it sees. `plain` draws a solid for each
  person and for each animal, `empty` draws nobody, and `jointed` draws the whole body. Walls are dark, furniture lighter, small things pale, so that a room can be read without
  any texture. Eyes and a mouth appear only when a head fills more than 16% of the picture, because only then does the way somebody
  looks matter. A prop with a `guide` is drawn as those forms, and everything on it is left out: `beast` gives a mount one body without legs, and wings as one still form. What it does
  is said in words (`does`).

The desk shows the animatic with a graphics card. `underpaint_desk` gives it the numbers that the film is made of: every bone, every piece of the face and the
clothes from `block_in_draw`, the rings of a skirt, and the light of the sky. So the desk keeps no copy of how a person is dressed or how bright a
sky is.

It draws them by the same formulas, a second time, for the graphics card. `surface.ts` is `material.rs` and `frame.rs`: the patterns, the shine, and the ground that is darker beside a wall.
`around.ts` is `sky.rs` and `lamp.rs`: the sky, the haze and the glow round lamps. `lens.ts` is what happens to the light after that: bright things glow, the corners get
darker, and the curve of the film. **Whoever changes one of them changes the other**, and compares a frame of the desk with `underpaint still` at the same second. Only the four lamps that light most of what the
film camera sees throw shadows here, because each of them draws the stage six times more. If a new three.js moves a line that `surface.ts` puts something in, the stage says so and does not start.

## What is heard

Only the animatic has sound and captions. The guide stays silent: a model that is shown words paints words.

- **`block_in_sound` makes 42 sounds from numbers**, with filters, rings and grains of noise, and one seed for each sound. So there is no library to load or to license, and
  the same scene sounds the same each time. A `file` of the scene takes the place of a made one.
- **A sound has a level and no volume.** `bed`, `main` and `peak` are measured loudnesses, so that forty sounds of thirty scenes need nobody at a mixing desk. The camera of the shot
  says from which side a sound comes and how far off it is. Everything goes down while somebody speaks, and a limiter stands at the end.
- **The voices come from `voice.rs` in `underpaint_cli`**: Kokoro, in Node or Bun, on this computer. It is installed once into the user's cache, and each line is kept there under a hash of its words, its reader and its
- **People are found by `people.rs` in `underpaint_cli`**: YOLOX-m, in Node or Bun, on this computer, started by `local.rs` as the voices are. It answers with rectangles. What is wrong with them is decided in `fit.rs` of `underpaint_pack`, which needs no model and is tested with the numbers of real pictures. `block_in_facts::bodies` says where the plan has everybody.
- **The camera of a picture is measured without a model.** `stand.rs` compares the lines of the empty room in the plan with those of the picture, and looks for the shift and the size at which they agree best. `flow.rs` finds leaps and repeated frames in a take
  from how much each frame differs from the one before.
  length. A line fits the seconds that the script gives it, because the mouth and the cut follow the script.
- **No word is broken off.** Where two shots do not follow each other, a voice finishes its word over the next picture, at most 0.4 s, and a word that began before that shot is left out.
- **The words of a real recording come from `words.rs`** in the same crate. It starts the Montreal Forced Aligner, which Pixi installs once into the user's cache. `block_in_sound::broken` then finds the
  cuts that fall on a word.
- **Nothing waits for a voice.** `underpaint open` shows the desk at once, reads the lines one scene after the other, and tells the page when they are there. When it cannot, everything else works and the
  desk says why.
- **On the desk the pictures follow the sound.** `speakers.tsx` plays one file for each scene, and `player.ts` takes its time from it. On a slow computer pictures are left out, and the sound has no gaps.

### Where real recordings come from

- **`underpaint_sounds` decides, `sounds` in `underpaint_cli` fetches.** The crate turns a search into an address and an answer into a list, judges licences and measures samples. So all of it is tested with real answers of
  each source and without a network. The command asks the servers, keeps their answers in the user's cache and runs ffmpeg.
- **A licence that we do not know is no licence.** Share-alike and no-derivatives are refused, because laying a sound under pictures may count as changing it.
- **`sounds.json` belongs to the movie.** It says where every recording is from, under which licence, and its hash, so credits and proof do not depend on a page that may be gone.
- **What a server sends is not trusted.** Each source has its own list of hosts, only over https. ffmpeg may open that one file and nothing else. Titles are cut short and lose their control characters, because an agent reads them.
- **`underpaint mcp` is the command and not the app.** The tools of an agent must not vanish when somebody closes a window. They run the same code as the verbs, so there is one behaviour to test.

## One film of several takes

The cut is the part in which a film comes together. `cut` is a description and its check, and opens no file. The program `underpaint-cut` watches the takes for it and makes the film with ffmpeg. Overpaint never knows of a cut.

- **It counts pictures, not seconds.** `place.ts` gives every clip its first picture and its number, and the check and ffmpeg use the same list. So a join is where the check looked, and
  a take that goes on from the one before shares exactly one picture with it.

## The sound of a film

A soundtrack starts from what touches what. `contact.ts` reads the impact log of a scene, `choose.ts` finds the nearest recording, and `strike.ts` changes it by weight and speed. `own.ts` lets the takes' own effects lead, and makes no contact anew while one plays. Then `echo.ts` puts it in its room, `score.ts` lays beats on
moments, `tension.ts` lets one curve of danger drive a drone, a drum and rises, and `mix.ts` brings the tracks together. `bend.ts` measures the deep and the bright of the takes as they came, and bends the mix back towards them. It invents no event: a sound that no contact makes needs a `why`. The mix is code and not a chain of ffmpeg filters, so the same plan gives the same bytes and each step has a test.

A line of a scene that has a recording takes the other way as well. `voices.rs` numbers the recordings and tells the model whose lips speak which, and the command makes each of them as long as the model wants it.

## What lies over a film

Overpaint puts captions, titles, notes, letters and code panels over a finished film. It is a system of its own: it knows nothing about scenes, and it can move to a repository of
its own without a change to its code. The [README of the package](../packages/libraries/typescript/pure/overpaint/README.md) shows how to write one.

It has the same halves as the rest of the repository. `overpaint` is a description and its check, which run anywhere in a few milliseconds. `overpaint-stage` draws the description, and only a browser
can do that. So an overlay can be checked on each change, and nobody waits for pictures to learn that a caption is too long.

- **An overlay follows the voice.** `underpaint words` says when each word is spoken, captions take their times from it, and `said(voice, "the wall falls").start` starts anything else on a word. The
  check refuses a cut that falls on one.
- **The second decides everything.** Every letter, colour and edge follows from the second alone. Nothing runs on a clock of its own, so a slow computer makes the same film as a fast one, and one picture
  can be drawn without those before it. Fire is the one thing that has a past: the stage works out the frames before by itself.
- **An overlay is a page.** Chrome draws the elements of a panel into a WebGL canvas, and a shader puts them behind glass that bends, blurs and mirrors the picture of the film below. That needs Chrome 157
  or later, and no other browser can do it yet.
- **A line of code turns into another.** `change.ts` keeps the letters that both lines have, and a wave of focus runs over those that come and go.
- **Colour starts where the answer is.** An error is a wave that leaves the wrong letters and runs through the edge of the glass, red ahead of blue, as light in a prism.
- **A project brings what is only its own.** `own(name, { at, until, open })` is a layer with a canvas, and anything that a canvas can do. A look, a game or a client stays out of Overpaint this way.

```sh
cd packages/runtimes/overpaint
bun src/main.effect.ts check ../../libraries/typescript/dom/overlays/src/first-light.ts
bun src/main.effect.ts still ../../libraries/typescript/dom/overlays/src/first-light.ts film.mp4 5.2 still.png
bun src/main.effect.ts render ../../libraries/typescript/dom/overlays/src/first-light.ts film.mp4 out.mp4
```

`render` refuses an overlay with an error. `--from` says at which second of the overlay the film starts, and `OVERPAINT_CHROME` names a Chrome other than the installed one. It needs `ffmpeg`.

Lettering and letters come from Fizzwick Studios, where they were made for vertical films. What belongs to its game stayed there: tooltips, quest signs, maps and the fonts of the client.

## The stage and the acting

A scene has two halves, and they reach the video model by two ways. The **stage** is geometry: who is where at which second, the camera, the cuts. It is checked
to the centimetre and goes into the guide. The **acting** is words: `act`, and the `how` of every action. The guide cannot show it, so it goes into the prompt, in the shot
and the order in which it happens. The two share one clock, so the check knows when a line has no shot, or when a shot holds more than anybody can play.

Two things have to live through a cut: the room and what is in people's hands. `block_in_facts::behind` sends lines of sight through the picture and names the walls,
the things and the light behind the people. `Stage::state` knows who has a thing, where its front points and what was done to it. The prompt says both in every shot.

The prompt is short on purpose. It says each thing once, also when it goes on over a cut, and leaves out what the guide already fixes. Every sentence has a weight (`deed.rs`), and `trim.rs` takes the lightest out until the words fit the
model. What a person wrote weighs too much to go. So does whatever keeps two people apart over a cut.

**A model is one file** in `models/` of `underpaint_pack`: its limits, how many words it plays, and its habits, each with the number of paid tries that showed it. A new model is a new file and a line in `models.rs`.

**What changes in a scene is data** (`change.rs` of the schema): the outfits of a person and the places of a scene, each with its start, its end and how it goes. So `keys` can ask for a picture of the middle, a key frame is told both halves,
and the prompt says the second. `changes-in-words` finds a change that only a sentence knows of.

**A scene that is too full becomes several takes** (`part.rs`). `part` cuts a stretch out of a scene: everybody and the camera stay where they are at each second, and what is over before it is how things are. `takes` looks for the
joins that cost least. A cut is free, a join in a calm moment costs a little, and one inside a change a lot. On the command line a stretch is `night.ts@5-10`, and every command takes it.

**The guide's shapes and softness are chosen in one place** (`fidelity.rs` of `block_in_lint`). `guided(scene)` gives back the scene with the chosen shapes and blurs among its own, and everything that films, words or shows the guide starts from that. `check` reads the scene as it was written.

**A choice of the desk is a file of its own** (`chosen.rs` of `underpaint_cli`). `POST /api/guide` is the only request that changes anything, it has to come from the desk itself, and it writes `guide.json` beside the scenes. A script stays as its author wrote it.

**The look has a score and two stops** (`look.rs` and `light.rs` of `block_in_lint`). `look` counts what is said or shown of each shot. `unlit` and `unpictured` are asked only by the gate, so `check` stays quiet about a plan of moves.

**Money has a gate** (`gate.rs` and `next.rs` of `underpaint_cli`). `frames` and `pack` refuse what would be money lost. `next` works out from the files in `work/<scene>` which step is open. What people said about paid tries lies in `tries.json` (`tries.rs`), and `next` does not go on from one that was turned down. It keeps no other state: a changed plan has another
number, and then the yes to it, the pack and the takes of the old one no longer count.

**A key frame has a request of its own** (`paint.rs`). `block_in_draw::hint` draws its plan with everybody as a soft shape in a sharp room, when the moment is lively. The words never name blur: `crisp` takes it out and says so.

## One source of truth

The Rust types in `block_in_schema` are the format. The JSON Schema and the TypeScript types are printed from them. An editor, the linter and the renderer therefore cannot disagree about what a field means.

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

`underpaint init` writes the types and the helpers beside the scene, so there is nothing to install. The command runs a scene with the
person's own Node or Bun and reads the scene that it exports. **A script is a program with the rights of the person who starts it.** Run only
scripts that you would run anyway. A `.json` scene cannot do anything but be a scene.

## Bodies

People stand, walk, turn and run as a real person did. `block_in_bank` holds about twelve minutes of the 100STYLE recordings in nine manners.

Games join such recordings with _motion matching_: a few times each second they take the recorded moment that fits best to where the player
is going. A game does not know what the player does next. A scene does. So Underpaint looks at the whole way first, and finds the row of
moments that costs least from the first second to the last: near to the way, near to the bearing, and with few and smooth changes. The same scene always gives
the same row.

Then the row is bent to the scene, in this order:

1. Directed walks take priority. A closed wrist can pull a resting body across a shared floor until release and a short stop.
2. A foot that is down in the recording stays where it came down, first the heel and then the ball. The rest of the leg follows.
3. The head turns first to what somebody looks at, and the body follows when the neck cannot.
4. Hands go to what they touch.

`strain` is how far the best recordings are from the way that the scene asks for. A high strain means that nobody moves like this, and the check says so.

Movement has its own tests, because a body can pass every rule on a still and move like a robot. They hold a walk to what was measured on the
real person: how far the elbow opens, how much the hips turn and drop, how far the body sways and bounces, and that the shoulders turn against the hips. No
foot slides, no joint jumps, and nobody stands frozen.

Hands are solved backwards: the
scene says that a fist lands on a head at 10.8 seconds, and arm, shoulder and back follow. Then the check measures how far the palm is
from its goal, and reports a gap above 4 centimetres.

The arm and leg solver preserves both bone lengths, limits the shoulder and hip and keeps the knees bending toward the feet. Contact fitting respects the same limits.
The recorded movement still leads. Support and reactions follow from the poses and timing, without another set of instructions for the cast.

## Things that move and things that carry

A prop has a place, keys of its own, or something that carries it. `block_in_motion::ride` works out one `Base` (a place and a turn) for whatever carries, and
the carried thing is measured from it. The base of a prop, of a hand and of a head are the same type, so a gem can be on a dial, on a case, in a hand, on a rider, on a wolf.
People stand on props and never on people: otherwise the place of a person would depend on a body that is not worked out yet. `carried-in-circles` holds a scene to that.

A prop with a `body` is moved by `block_in_physics`, which wraps [Rapier](https://rapier.rs) (Apache 2.0). Any frame needs all the steps before it, so the whole scene is simulated once, when a `Stage` is made, and
every 24th of a second or finer is kept. In `block_in_motion::falls` the authored cast drives the props. In `active` the recorded impulses and hand loads from `support` drive a damped motor per actor.
Sample the motor in the local support frame, refit limbs and measure the actual contacts. This never feeds back into Rapier. Use `libm` for deterministic turns and damping.

Our physics and that of a video model do not agree on how a chair tumbles. So we fix what the story needs, when, where to and how heavy, and draw the rest soft. Bounces are low, and what somebody runs into goes aside and not up. A
`cause` is one second with a name. Whatever answers to it keeps that name, so the check can prove the order, the prompt can tell it, and the sound can come from the contact itself.

A `path` is the same idea for a camera. The words come first, because a camera in words can be checked, repaired and told to a video model. A path is for the few
seconds that no word describes. The prompt then says what can be seen from it: nearer, farther, higher, and how fast.

The brightest lamps get large shadow pictures and the faint ones small ones, and a lamp lights only what it can reach.

## Rules for the whole system

- **Any frame first.** A stage is a function of time. No frame needs the one before it, so every core can draw at once.
- **The same everywhere.** Sines come from one library and not from the system. A test compares the bytes of a rich and a clay
  frame of every shot in the tavern on Linux, macOS and Windows. No clock, no unseeded random numbers, no order from a hash map. Tests compare bytes.
- **Never silent.** What cannot be done is a finding and not a guess.
- **Measured, not claimed.** After the camera is placed, the frame is measured, and the report gives the size it found.
- **Nothing leaves the machine.** No telemetry, and no account.
