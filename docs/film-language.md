# Film Language

[Full TypeScript SDK](sdk/README.md) · [Camera calls](sdk/camera.md) · [Rig options](sdk/schema-rig.md) · [Intent types](sdk/schema-language.md) · [Contrasting scenes](../examples/film-language)

## Direct one moment

```sh
underpaint init film
underpaint sdk camera
underpaint sdk camera.orbit
underpaint sdk Motion
underpaint suggest film/scene.ts --json
underpaint suggest film/scene.ts --watch --json
```

The last two commands are alternatives. The first run of `init` writes a working scene, helpers, schema modules and a searchable reference under `film/sdk`. Open `scene.ts` in an editor for completion. For strict compiler feedback, install TypeScript locally with `npm install --save-dev typescript@7.1.2` in the project or set `UNDERPAINT_TSC` to an installed compiler executable. Node or Bun runs the script. Only run code you trust.

In the starter Nora hears that she missed her train. She smiles before she speaks. The audience can recognise her relief, or discover it later through her answer. Decide which moment should carry the information. Record the decision where the acting sets the timing.

```ts
import { beat, camera, type FilmLanguage } from "./underpaint.ts";

// Capture told and answer from the actors' clocks while writing the performance.
const news = beat("news", {
  from: told,
  until: answer,
  subject: nora,
  purpose: "reaction",
  attention: "face",
  rhythm: "hold",
  why: "Let the audience catch her relief before she speaks.",
});

const filmLanguage = {
  styles: [{ name: "observational", weight: 2 }, { name: "intimate" }],
  beats: [news],
} satisfies FilmLanguage;

const rig = camera.rig(camera.subject(), camera.orbit({ degrees: 180 }));
```

Pass `filmLanguage` to `scene`. The rig is a separate choice for one shot. Compare the half circle with a locked view. Who appears behind Nora during the move? Does that change what the audience thinks she wants? An unmarked scene is valid. A single beat without a genre or a blend is enough.

### See the speaker and the reaction

In [the rescue](../examples/rescue.ts) the traveller needs his raised arm to stay alive. A three-quarter view puts it across his mouth. Look down from the bird's side instead. When the bird comes back, cut from the group to his face on the same `STARE` time used for the actor's `look`.

```ts
const line = { id: "line", of: man, toward: bird, until: 12.6, size: "close", lens: 35, angle: "overhead", rig: push } satisfies Take;
const stare = { id: "stare", of: man, toward: bird, until: 27, size: "close", lens: 18, story: "They stare. Silence" } satisfies Take;
```

`toward` sets the camera side relative to the named target. Only the actor's `look` changes their gaze. Both shots can use the same target while he looks at the rescuer during the line.

`suggest` checks each `say` in a shot of the speaker, a group including them or a shot covered by `onCamera`. It needs no recording, rendered frames or marked beat. It projects the jointed guide's eyes and lips and checks sight lines against the speaker's own shoulders, arms and hands. At least two consecutive samples covering 0.4 seconds in one shot must obscure the mouth or both eyes. A beat that directs attention elsewhere for this subject, including `withhold`, sets this advice aside.

The `speaker-obscured` note gives the speaker, shot, first sampled time and film frame, feature and estimated duration. In the absence of a beat, the note uses the shot ID as its label. Keep a deliberate gesture or try another camera side. This advice alone never fails a check. An explicit `showsFace` promise also tests arm clearance and the posed head's angle to the lens. The measurements approximate a stand-in. Inspect the real take for lip sync, expression and other obstructions.

### Try a measured angle

For the first obstructed speaker who is the subject of a shot, `suggest` tries other named angles and sides. It can also match the size and lens of a neighbouring reverse close-up. The operator, timing, subject, `toward` and any subject rig stay in place, including the slow push in the rescue. A plate, path, over-the-shoulder setup, other rig, shot exception or repeated coverage can prevent a proposal.

To reproduce the original problem, try this entry in place of the rescue's `line` shot.

```ts
talk.single(man, { id: "line", until: 12.6, size: "medium close", lens: 25, rig: push });
```

Run `underpaint suggest examples/rescue.ts --json`. Read `advice[].try` for the changed fields. To choose a different side, replace the helper call with an ordinary shot in `cut`. Keep the subject and partner the helper supplied.

```ts
const alternate = { id: "line", of: man, toward: alien, side: "left", angle: "overhead", until: 12.6, size: "medium close", lens: 25, rig: push } satisfies Take;
```

The search tests the middle of the line first. It favours opposing gazes in a dialogue pair, fewer changes and a more frontal face. A finalist must show all five face marks at every sample of the speaker's line in the shot, even with `--beat`. It must also preserve the marked intentions and pass the scene checks without new warnings. In `alternatives[].evidence`, compare `original.clearSamples` and `candidate.clearSamples` against their respective `samples`. `operation` contains the replacement shot data. Nothing edits the source.

Use `--explore --preview <new-folder>` to compare the original with up to two options, including a closer reverse match when it works. Weigh the foreground, eyelines and cut in motion. A visible face may give away too much. If no tested view works, `skipped` explains why the suggestion stayed general.

### Find a silent reaction in a group

In an unmarked group shot, `suggest` can find a quiet response in the existing actions. It uses the timing of a sustained `act` and who is looking at or speaking to whom. It leaves the words of the dialogue, the action and the story to the director.

| Cue in the performance                                                   | Possible cut              | What the audience sees first         |
| ------------------------------------------------------------------------ | ------------------------- | ------------------------------------ |
| A held `look` followed by the same actor's `act`                         | When the look starts      | The subject and what draws their eye |
| A `say` with `to` followed by the listener's `act`                       | When the speaker finishes | The person delivering the line       |
| A `cause` naming `of` and an actor in `answers`, followed by their `act` | When the actor responds   | The source of the event              |

For example, hold the group in [the rescue](../examples/rescue.ts) through the end, replacing its last two shots with this entry and removing `"stare"` from the list of guide shots.

```ts
{ id: "look", of: [alien, bird, man], until: 27, lens: 32, angle: "high angle", story: "The bird struts up and stares. Silence" }
```

Run `underpaint suggest examples/rescue.ts --json`. The traveller looks at the bird at 24.3 s and begins the silent action at 24.5 s. The rescuer also looks, but only the traveller has a sustained response. The proposal keeps the setup and adds a single from the bird's side.

```ts
{ id: "look", of: [alien, bird, man], until: STARE, lens: 32, angle: "high angle", story: "The bird struts up and stares. Silence" },
{ id: "look-reaction", of: man, toward: bird, until: 27, size: "close", lens: 18 }
```

Read `advice[].try` for the edit. The `reaction-close-up` evidence gives the trigger, cut and target. Compare `clearSamples` with `samples` in each view. `headHeightShare` estimates the average crown-to-chin scale at eye depth as a fraction of picture height. A split can change the sample count slightly. The new shot must at least double that scale, reach a quarter of the picture height and show a clear face at every projected sample. A large face alone cannot establish what an expression means.

The search considers one unmarked setup after speech issues and marked comparisons. It needs both subjects visible together before the cut, a response lasting at least 0.8 s that starts within 0.6 s of its cue and at least a second for the single. Brief glances, competing action, holds, shared-view requests, repeated time and protected shots can rule it out. Keep the group when the joke depends on seeing everyone together.

The proposal preserves the group shot's ID and story on the setup and the original operator throughout. The new shot inherits any local guide settings through `operation.appendGuide`. When accepting the suggestion, append those entries to `guide` in order and review the wording of the setup. Optional native preview checks each reaction frame at both resolutions. Only the other members of the original group can leave the picture during this cut.

### Ideas from the existing staging

Use `suggest` on the whole scene as you write it. No extra marks, performance instructions or genre choice are needed. A look at a clock is a good test. With a close insert coming, the question is whether the audience can already see the clock. Without the insert, the question might be whether they can tell what the actor is looking at.

| Opportunity      | Evidence in the scene and a possible edit                                                                                                                        | A reason to keep the shot                                    |
| ---------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------ |
| Eyelines         | `eyeline-match` compares reciprocal looks across a cut and tries the opposite side of the reverse. `eyeline-target` can bring an unseen object into a held look. | The audience should share the uncertainty.                   |
| Reveals          | `reveal-glimpse` tries to keep a small prop out of the setup when a sustained look leads into its first close insert.                                            | Spotting it early builds suspense.                           |
| Physical action  | `contact-coverage` tries a clearer view at the film frame of a handover, catch, strike or impact.                                                                | The sound or the aftermath carries the action.               |
| Geography        | `establish-geography` can show two people together on the approach to a catch, handoff or strike and leave the cut to contact alone.                             | The second person's arrival should surprise us.              |
| Dialogue rhythm  | `listener-hold` can stay with a listener whose silent action spans the first words of a reply addressed to them. Move only the join between the two shots.       | We need to identify the speaker at once.                     |
| Contrast         | `settle-camera` can lock off a moving shot when someone stops after a run or stunt and sustains a silent action.                                                 | The pressure continues even after the stop.                  |
| Shot variety     | `shot-variety` can come closer for a longer silent performance after two similar portraits of different people.                                                  | Equal framing gives everyone equal weight.                   |
| Visual callbacks | `visual-callback` tries an earlier framing when a returning subject, outfit or setting has changed between views.                                                | The new distance expresses how the relationship has changed. |

These comparisons use timed actions, changes of state and projected views. They cannot tell what a character feels. A possible early glimpse is a creative choice. Only an explicit reveal can establish that a discovery came too soon.

Read `advice[].reason`, `evidence`, `try` and `tradeoff` together. The shot ID stands in for a beat. The original always stays available. A marked interval, deliberate repetition, protected view or ambiguous edit can rule out a comparison. The new comparisons need continuous scene time. Selecting `--beat` focuses on explicit direction.

The default offers at most one edit. `--explore` can show two independent alternatives to the original. The search stops after a bounded set of local trials. The fast pass samples the action and checks promising candidates against the scene. Use `--preview` for the separate frame check. For a listener hold, the line stays on its original clock and the listener must remain clear through the delayed cut. For a shared approach, preview checks that both people remain readable as the camera opens up. The usual visibility checks still apply to everyone else.

### Compare the same performance

Run `underpaint suggest examples/film-language/insert.ts --beat news --json`, then compare `held.ts`, `shared.ts` and `fragment.ts` in that folder. Omit `--beat news` for the standalone camera examples.

| Version                                                                                     | What to look for                                                                                                                                                                           |
| ------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| [Held](../examples/film-language/held.ts)                                                   | There is room for Nora to change her mind in the frame. No cut interrupts her pause.                                                                                                       |
| [Shared](../examples/film-language/shared.ts)                                               | The porter can react too. The audience can choose where to look. Less of the screen belongs to Nora.                                                                                       |
| [Insert](../examples/film-language/insert.ts)                                               | The edit leaves Nora at 6.13 s and returns at 6.92 s, inside a requested hold. One note groups both boundaries. A shot-specific exception can protect the insert from automatic recutting. |
| [Fragment](../examples/film-language/fragment.ts)                                           | The same interruption is deliberate. Keep the observation and drop the warning about breaking a hold.                                                                                      |
| [Group](../examples/film-language/group.ts) and [orbit](../examples/film-language/orbit.ts) | Check the other person's hands in the group and the changing background in the arc.                                                                                                        |
| [Camera recipes](../examples/film-language/recipes.ts)                                      | Compare the controls against the generated types. Effects are built out of ordinary rig data.                                                                                              |

A wide, unbroken chase can establish speed by letting actors travel through the picture. An anxious conversation can use quick cuts. A genre alone cannot tell you which serves the brief. Leave `why` as a note to the next reader. The evaluator does not read prose, classify the genre or put these notes in a video prompt.

## Where each decision belongs

| Decision                             | One owner                                       | Examples                                        |
| ------------------------------------ | ----------------------------------------------- | ----------------------------------------------- |
| What the image looks like            | Movie `style`, scene light, material and `look` | A painted world, dawn, long shadows             |
| What the viewer should experience    | `filmLanguage` and intervals from `beat`        | Shared response, space, withheld detail         |
| What the camera and edit actually do | `cut`, the shot, one camera description         | Hold, track beside an actor, insert a detail    |
| What must be true                    | `direction` and `expect`                        | Visible speech, required face, support and grip |
| What reaches the video model         | Existing guide and pack                         | Shape, blur, approved pictures, rendered camera |

### SDK decisions

Use [the entry module](sdk/underpaint.md) for staging, timing, camera and scene construction. Keep [actor clocks](sdk/actor.md), [geometry](sdk/stage.md), [paths](sdk/moving.md), [causes](sdk/causes.md) and [library references](sdk/library.md) as their established concepts. Look up any raw type in the [index](sdk/README.md). These pages are printed from the bundled helpers and schema types. Run `underpaint sdk <topic>` using the file name without `.md`.

- A beat borrows the performance clock. A shot has its own duration and may return to an earlier part of the performance. `camera.span(shot, beat)` turns an interval contained in one shot into cue fractions. A beat needs no corresponding cut.
- Reuse the subject of the shot. A group lists only additional people or props. A host is the person or object carrying a mount. These roles can differ. Helpers take named references and store IDs.
- Shot size, side, angle, lens and operator already have types. A close-up and a low angle are framing choices. A drone is a point of view or flight path. “Dramatic” describes an intended effect. Avoid a separate enumeration of combinations.
- The checked `cut` input rules out combining a rig with a path or named moves. The serialized scene types remain available to authors building data dynamically. Runtime validation protects JSON and computed values, including references, spans and overlaps that a type cannot decide.
- `camera` groups the new controls. A recipe returns a normal rig. There is one camera solver for facts, the picture, preview, desk and pack. Legacy moves keep their original sizes. Path cameras can still inherit operator sway.

### Camera vocabulary

| Wanted shot                                     | How to construct it                                                                                         | When to try something else                                                                   |
| ----------------------------------------------- | ----------------------------------------------------------------------------------------------------------- | -------------------------------------------------------------------------------------------- |
| Establishing, wide, close, low, over a shoulder | Existing `size`, `angle`, `over`, `between` and `lens`                                                      | A wide view can preserve both sides of an exchange. A close-up can hide the cause.           |
| Two-shot or ensemble                            | `camera.group([listener], { margin: 0.08 })` inside `camera.rig`                                            | Check for bodies in front of faces. Fitting a group cannot remove an occluder.               |
| Arc, 180°, 360°, backward orbit                 | `subject` with signed `orbit`, or `backwardOrbit`                                                           | A turn may reveal a secret or cross the line. Check both joins.                              |
| Vertical arc, crane down, overhead spiral       | `verticalArc` rotates around the aim. `pedestal` translates. `spiral` combines rotation, distance and rise. | Use `fixed` if keeping the horizon stationary matters.                                       |
| Side or backward tracking, pursuit              | `route` with local right or forward offset, optional smoothing, look-ahead and delay, or `delayedTracking`  | A lateral `truck` moves along the camera axis independently of the route.                    |
| Rider POV, selfie, bike mount, FPV              | `mount` with eyes, head, chest or prop anchor. Use a local aim to look ahead. `fpvBank` adds roll.          | Keep the eye outside the host. A chasing view shows the rider's movement better.             |
| Dolly, zoom, dolly zoom, slow push              | Change distance by ratio, lens in millimetres, both together or use `slowPush`                              | A zoom preserves the eye position. A dolly changes perspective.                              |
| Pan, tilt, bank, swing, aerial reveal           | `pan`, `tilt`, `roll`, `pendulum`, `whipPan`, `overheadFlight`, `risingReveal`                              | A cut can avoid showing the intervening space. An explicit `way` path gives arbitrary marks. |

World coordinates are metres east, north and up. Local triples are right, forward and up. Time in beats is seconds. Cue spans run from 0 to 1 on the original shot. A completed cue holds its result. Write successive cues on the same channel in order without overlap. Dolly zoom owns both distance and lens. Slices reserve `rig.clock` to retain the source shot's origin and duration. A guide blur is a rendering choice for the model. The camera has no optical focus pull or aperture simulation.

### Film a physical action

Use the subject and the attention setting to ask for a readable action. Compare [the rescue](../examples/film-language/haul.ts) with [the landing](../examples/film-language/stride.ts).

```sh
underpaint suggest examples/film-language/haul.ts --beat over-the-edge --json
underpaint suggest examples/film-language/stride.ts --beat landing --json
underpaint impacts examples/film-language/stride.ts --json
```

With `attention: "action"`, `observations[].contacts` includes posed hand, wrist and ledge reaches, active support and carry marks, and simulated hits, breaks and tears involving the subject. The solver supplies impact time. The estimate samples the nearest available frame in the same shot and beat. Each impact gets its own entry. `firstTime` uses scene seconds and `firstFrame` counts from zero in the edit. Direction and motion checks still apply independently.

- A held wide view can let us see both sides of a rescue. If fewer than half the samples show a landmark, `action-out-of-view` names the participants and first missed time. Changing `attention` to `"face"` asks about the expression. Deliberate fragmentation leaves the contact advice off.
- `inView` counts projected landmarks. It cannot establish that the hands meet. Compare `maximumGapMetres` and `maximumGapAt` with the [motion pass](motion.md). In the rescue, the helper stays low until the traveller starts to rise. Their shared `LIFT` time keeps the wrist in reach. The `assist` direction checks the grip even when the camera cuts away.
- A route on a simulated prop or its rider follows the direction of travel in three dimensions. A vertical trajectory uses world east as local right. Motion within two centimetres is ignored when choosing a heading. At rest the camera retains the last heading. Keyed routes use the ground plane. A stabilised mount on a rotating body smooths its orientation before applying the local camera offset. Use `horizon: "host"` to carry its roll.
- Scene `motion` adjusts the performance. `filmLanguage.motion` expresses a camera preference. Look up `underpaint sdk Motion` for the options. `invalid-motion` flags missing actors, unsupported paw targets and invalid protection intervals.

## Suggestions and evidence

Use `underpaint sdk language` for the machine-readable catalogue of profiles, genre comparisons, techniques, costs and counterexamples. Use `underpaint sdk schema-language` for the exact accepted values.

1. Resolve each preference from movie through sequence, placement, scene and beat. An explicit list replaces an earlier list. `styles: []` clears it. A missing weight means one. Duplicate names, negative weights or an all-zero nonempty blend are errors. Overlapping beats can ask for different things. Disputed preferences are set aside for that comparison.
2. Count only cuts strictly inside the interval. Preserve both film-frame occurrences and performance seconds. The projection pass samples position, travel, turn, lens change, visibility, shared space and subject movement. No measurement establishes that a smile reads.
3. Compare the measured edit with the stated intent. A reason, a concrete option and its cost travel together. Examples include interrupted holds, a lost listener, a reveal that comes early, obscured action, camera escalation during a settling beat and repeated emphasis when contrast was requested. Uncertain evidence and repeated time can prevent comparison.
4. Keep the original available. The fast path tries a small local change when relevant. `--explore` compares up to 32 distinct edits including continuous routes across up to five adjacent views. It can move a cut to a beat boundary, collapse interruptions or change framing. It retains at most two different alternatives. Ambiguous shot-specific state, plates, rigs, paths, repeated time and commitments can rule out a change. Check `skipped` before inferring that a different view is impossible.
5. Compare complete edits in a fixed order. Examine explicit intention first, then lost information, rhythm, profile distance and finally genre. Measure proximity, activity, cuts and shared space on discrete scales. Weight by interval duration in milliseconds. A genre selects broad comparisons for a late tie. The current edit survives a tie. No global quality score or automatic acceptance is exposed.

### Check a proposed edit

Verification compares the guide surface at each previously visible action landmark and checks that the participants remain in view. A hold can retire a static, unprotected prop insert between views of the same actor. The verifier checks for new reveals and keeps the view outside the marked hold intact. A different shot midpoint can move even a locked camera.

```sh
underpaint suggest examples/film-language/push.ts --explore --preview comparison
```

Choose a new directory with an existing parent. Preview requires ffmpeg. Open `comparison/index.html` for synchronized silent guides and contact sheets. Read `manifest.json` for reasons, frame counts, the source fingerprint and shot changes. The verifier checks the original and candidate on the same film frame, allowing half a frame of sampling difference from independent shot rounding. It checks coverage at reduced and native width, including neighbouring shots. A candidate that loses protected visibility is rejected. The original remains visible even when nothing survives.

A surviving option has a standalone `candidate.scene.json` with media paths rebased. Keep it outside the source movie to avoid dressing it twice. Compare the manifest fingerprint with the current `suggest --json` fingerprint before using the edit. Regenerate after changes. Transfer the selected shots and any inherited guide entries into the canonical source, rerun checks, watch the animatic with sound and get approval for the changed plan. A preference edit alone leaves existing plan and drawing fingerprints intact.

## Feedback contract

The SDK accepts page names and exact symbols such as `Actor.say` and `camera.orbit`. The watch loop follows relative literal imports and reexports even with `--types off`. With TypeScript enabled, its resolved files join those inputs. Computed imports, custom loaders and arbitrary file reads may need a restart. A project setting of `noCheck` cannot disable the requested compiler pass.

| Command or field                                                   | Contract                                                                                                                                                                                                                                                  |
| ------------------------------------------------------------------ | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `suggest <scene> --types auto`                                     | Check a TypeScript entry, imports and adjacent typed movie when a compiler is available. A scoped strict no-emit project inherits the nearest config. Project exclusions cannot hide the entry.                                                           |
| `--types required` or `off`                                        | Fail setup if the compiler is missing for TypeScript, or explicitly skip it. JSON and MessagePack use runtime checks.                                                                                                                                     |
| `--beat id`                                                        | Focus the explanation on one interval. The rest of the scene and its commitments remain in scope. Use a whole file. A sliced take can lack expectations.                                                                                                  |
| `--watch --json`                                                   | One line per settled revision with version, revision number, input fingerprint and report. Reuse incremental compiler data, discard stale passes, reload the script after success and keep watching after errors. Preview writes require a separate call. |
| `status`                                                           | 0 completed without blocking errors, 1 type or scene error, 2 invocation, setup, execution or decode failure. One-shot exit code matches. A failed type check prevents script execution.                                                                  |
| `types`                                                            | `passed`, `failed`, `unavailable`, `disabled` or `notApplicable`. Execution alone cannot prove type safety.                                                                                                                                               |
| `diagnostics`, `advice`, `observations`, `alternatives`, `skipped` | Faults, optional interpretations, measurements, candidate changes and reasons to abstain. The existing staging can invite suggestions without a beat. `check --json` keeps its existing shape.                                                            |
| `next --json`                                                      | `phase` and `action` drive planning and production. `why`, `run`, `pays` and `at_once` describe the work. A skill hint is optional. Planning across the folder comes before paid steps.                                                                   |

Use `init <folder> --refresh` for managed SDK updates. Existing scenes and settings are preserved. For an older untracked installation or a modified helper, the installer places a comparison copy in `sdk/updates` and prints a diff command. Merge deliberately. The [field guides](../plugins/underpaint/references/README.md) retain production recipes and review criteria independently of plugin installation.

## Evaluate direction separately

For a new rule, first plant its failure and a deliberate counterexample in tests. Then compare unseen briefs with guidance enabled and disabled. Keep the performance and available cameras fixed in one trial and allow free direction in a second. Alternate the playback order without revealing which cut received advice. Ask what changed, when it became clear and whose perspective the viewer followed. Allow “neither” and “indistinguishable”.

Record first-pass technical success, time to useful feedback, unnecessary suggestions and interventions per accepted minute separately from human preference. Check whether unrelated briefs converge on the same framing. Withhold a rule that repeatedly punishes a deliberate choice. A passing fixture demonstrates the measured behaviour only.
