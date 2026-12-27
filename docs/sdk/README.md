# Underpaint scene SDK

Start with `scene.ts`. It imports functions from `./underpaint.ts` and exports a scene.
Use `import type { Shot } from './schema.ts'` for the raw data types.
A question mark marks an optional field. The index lists public names first.
Local types explain helper signatures. A caller supplies the fields shown and lets TypeScript infer those types.

1. Decide what to see, whose experience matters and what to discover later.
2. Stage one performance. Keep references to the actors and props. Take times from the script as you go.
3. Use `beat` for a preference, `cut` for the chosen shots and `expect` or `direction` for commitments.
4. Run `underpaint suggest scene.ts`. For changes on save, use `underpaint suggest scene.ts --watch --json`.
5. Inspect `underpaint sheet scene.ts sheet.png` and `underpaint animatic scene.ts film.mp4` before judging motion.

For [foot, paw and hand contact](moving.md) use `underpaint sdk moving`. For [gravity and impacts](causes.md) use `underpaint sdk causes`.
The [motion settings](schema-scene.md) control physical movement. [Camera motion](schema-language.md) describes a filming preference.

Run `underpaint sdk camera` for a page in the terminal. Each page also lives beside the script in `sdk/`.
Look up a single name with `underpaint sdk Motion`, `underpaint sdk Actor.say` or `underpaint sdk camera.orbit`.
Run `underpaint sdk language` for the directing catalogue, or read [the exact preference fields](schema-language.md).
Write the reason in a comment or `why`. Neither is read as a rule. Leave unknown preferences out.
Run `underpaint suggest scene.ts --types required` to insist on a compiler. Install TypeScript in the project
with `npm install --save-dev typescript@7.1.2` or point `UNDERPAINT_TSC` at its executable.
TypeScript checks shapes and spelling. Underpaint checks names, timing and the staged result.
Only execute scripts you trust. A script runs with your own account's permissions.

Distances are metres. Story times are seconds. Bearings turn clockwise from north.
World coordinates are east, north and up. Local offsets are right, forward and up.
Set `scene({ level: 12, ... })` for an elevated stage. A person's `lift` adds height there or on a carrier.
Use [scenery](stage.md) for floors, repeated slabs, pairs and openings. Each piece remains an ordinary prop.
In `cut`, start with `move: ["lead"]` for a runner, `between` for dialogue or `of: [jo, lee]` to fit both in shot.
Set `angle` to see over them. For exact marks, set [CameraPath](moving.md) with `eye` and `at`. Put only changes in `to`.
Run `suggest` without `--beat` to compare cameras and cuts from the existing performance.
Looks, inserts, contact, approaches, dialogue, stops and repeated views can invite an edit.
Read `tradeoff` before `try`. Keep the group if the shared response matters more than a `reaction-close-up`.
For `speaker-obscured`, compare angles. For `listener-hold`, move the picture cut and leave speech in place.
Use [held](stage.md) with a hold action. A free prop follows the hand into any later position keys.
A shot can repeat earlier performance time. Its place in the edit still advances.

## [Scenes, beats and cuts](underpaint.md)

`Take`, `beat`, `cut`, `whole`, `between`, `sound`, `blur`, `shows`, `Script`, `scene`

Local types · `Length`, `Framing`, `Legacy`, `Controlled`, `SubjectRig`, `Oriented`, `GroupRig`, `Positioned`, `Shared`, `Moment`, `Rest`, `Dialogue`, `MotionOptions`

## [Camera controls and recipes](camera.md)

`camera.rig`, `camera.span`, `camera.subject`, `camera.fixed`, `camera.route`, `camera.mount`, `camera.group`, `camera.orbit`, `camera.verticalArc`, `camera.dolly`, `camera.truck`, `camera.pedestal`, `camera.pan`, `camera.tilt`, `camera.roll`, `camera.zoom`, `camera.dollyZoom`, `camera.spiral`, `camera.backwardOrbit`, `camera.pendulum`, `camera.risingReveal`, `camera.slowPush`, `camera.whipPan`, `camera.overheadFlight`, `camera.delayedTracking`, `camera.fpvBank`

Local types · `Base`, `BaseOptions`, `Cue`, `Options`, `Rig`, `Timing`, `Mount`, `Framed`, `Sweep`, `Flight`

## [Places, props and rooms](stage.md)

`Place`, `Named`, `Spot`, `bearing`, `toward`, `reachable`, `Beside`, `beside`, `prop`, `held`, `table`, `Gap`, `SetPieces`, `scenery`, `Wall`, `wall`, `room`

From `./stage.ts` only · `TALKING`, `round`, `nameOf`, `placeOf`

Local types · `Structure`, `FloorOptions`

## [Movement and animals](moving.md)

`soft`, `keys`, `CameraPath`, `way`, `part`, `Beast`, `beast`

Local types · `Point`

## [Causes and physical events](causes.md)

`cause`, `fallTime`, `asOne`, `Passage`, `Tipping`, `tipping`

Local types · `When`, `About`

## [Actors and their clocks](actor.md)

`spoken`, `played`, `Actor`, `Actor.id`, `Actor.now`, `Actor.place`, `Actor.constructor`, `Actor.at`, `Actor.wait`, `Actor.act`, `Actor.meanwhile`, `Actor.how`, `Actor.walk`, `Actor.go`, `Actor.look`, `Actor.glance`, `Actor.lookBack`, `Actor.reacts`, `Actor.roll`, `Actor.slide`, `Actor.dive`, `Actor.stumble`, `Actor.turn`, `Actor.say`, `Actor.hold`, `Actor.change`, `Actor.wear`, `Actor.drop`, `Actor.give`, `Actor.reach`, `Actor.grip`, `Actor.strike`, `Actor.open`, `Actor.pose`, `Actor.hang`, `Actor.already`, `Actor.script`, `actor`, `together`

Local types · `Of`

## [Movie and library helpers](library.md)

`Kept`, `character`, `extras`, `thing`, `set`, `chosen`, `tried`, `sequence`, `movie`

Local types · `About`, `More`

## [Scene and movie files](schema.md)

`Scene`, `Movie`

## [Actors and action data](schema-cast.md)

`Action`, `Grip`, `Hand`, `Manner`, `Pace`, `Performer`, `Pose`, `Spot`, `Stunt`

## [Intent and pacing](schema-language.md)

`Attention`, `Beat`, `Blend`, `CameraMotion`, `FilmLanguage`, `Genre`, `Profile`, `Purpose`, `Rhythm`, `Variation`, `Viewpoint`, `Preferences`

## [Light, sets and clothing](schema-look.md)

`Build`, `Colour`, `Cut`, `Floor`, `Front`, `Glow`, `Head`, `Light`, `Material`, `Outfit`, `Scenery`, `Sky`, `Wears`

## [Sequences and library data](schema-movie.md)

`Entry`, `Kind`, `Made`, `Own`, `Placed`, `Reference`, `Sequence`, `Setting`, `Shows`, `Style`, `Version`

## [Camera data](schema-rig.md)

`CameraAnchor`, `CameraBase`, `CameraCue`, `CameraEase`, `CameraHorizon`, `CameraRig`

## [Guide, motion and commitments](schema-scene.md)

`Blur`, `Detail`, `Direction`, `Expect`, `Likeness`, `Motion`, `Way`

## [Shots and legacy cameras](schema-shots.md)

`Angle`, `Event`, `Move`, `Operator`, `Shot`, `Side`, `Size`, `Stand`

## [Voices and sounds](schema-sound.md)

`Level`, `Noise`, `Reader`, `Sound`, `Voice`

## [Objects and physics](schema-stage.md)

`Body`, `Cause`, `Form`, `Joint`, `Key`, `Prop`, `Pull`, `Shape`
