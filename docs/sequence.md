# Rehearse a sequence

Use this pass while the scene can still change. It runs locally, before plates, approvals or any video request. Start with the production guide.

```sh
underpaint optimize examples/the-turn.ts target/turn-run --preview
underpaint optimize examples/the-turn.ts target/turn-rig --guide jointed --preview
underpaint check target/turn-run/candidate.scene.json
```

Give each run a fresh folder. Keep the original. Without `--preview` the search and verification still run and need no video encoder. The editable result is `candidate.scene.json`. The full evidence is `sequence.json`. With a preview, open `index.html` locally and step through both silent films at the same time. Choose a peak to inspect a fault. Watch a few frames on either side of each landing, hit and cut.

Each guide runs its own search. In a plain preview, switch on **Show jointed bodies** to inspect both performances at the same frame, with the same cameras and edit. These extra views use the saved scenes. The framing checks still refer to the plain guide. The production guide may replace limbs with an envelope or soften an entire figure. A change to a paw can be invisible there. Camera, silhouette, occlusion and editorial intent still need review.

## What the solver changes

- A single stride plan runs on the scene clock through the edit. The gait uses speed in body heights, travel through turns and the positions at landing and toe-off. It fits the recovery between contacts, transfers weight at the hips, banks into turns and counters the pelvis with shoulders and arms. Recorded motion remains available through stops and stunts. The foot lock works in the coordinates of the support.
- The four-legged solver recognizes the articulated beast rig. It plans steps on the carrier, fits the leg solids and measures the bottom of the actual paw against that surface. It keeps the authored trunk path and any rider. Unsupported rigs stay unchanged.
- The local pass can first close a hand gap, fit planted feet or ease propulsion and support keys. The sequence pass also tries the original, shared and individual stride plans, with and without paw fitting. It considers the full group and up to four individual runners. For mixed runs and sprints, one alternative preserves the recorded sprint including its entry and exit. The solver keeps the action clock and shot boundaries.
- A moving camera can travel with the group in the support frame, roll through a change of gravity, or blend back to its original track. Smaller framing alternatives stay in the search. A locked camera, painted plate, timed rig or shot with an authored exception keeps its camera.

To carry the result into an editable scene, copy the selected camera paths and any changed prop keys together with the scene's `motion` object. The optional lists `stride` and `feet` name cast members and `paws` names beast roots. `protect` holds pairs of scene seconds during which the human solver returns to the original stride near simulated impacts. `hands` enables scripted contact fitting. Omitting all settings preserves the original performance. Repeat verification after any change.

## How a sequence wins

Each performance gets its own camera search. The small raster pass samples the shot, its boundaries and named causes. It considers framing risks, subject scale, occlusion, changes in view direction and the projected floor normal. At a cut, the search compares common subjects' screen position, size and direction of travel. A declared axis reversal removes only the direction penalty. Dynamic programming keeps four paths arriving at each camera choice. The shortlist retains up to eight complete paths per performance and a path with the original cameras.

The objective favors fewer and less severe movement errors, readable shots and coherent transitions. Weights are editorial heuristics. Compare costs only within the same run. Up to sixteen better candidates face the final checks, in order. The original is always available. If nothing clears the checks, the export keeps the original.

- Recompute the posed bodies, simulated contacts and camera through the whole film. Keep the ordered simulated interactions involving the cast or self-propelled props. A different hit time, interval or impulse can reject a better-looking run.
- If a new stride creates abrupt changes of pose, excessive flight or support faults, try blending back to the recorded movement around the problem times. This retry runs once on a newly solved performance. The same checks apply to the result.
- Check previously legible beast roots occupying at least 0.1% of the frame. They can enter from behind a door or leave the picture without a permanent requirement to show them.
- Compare each test by subject and shot. Changing cadence can move stances, so keep at least two thirds of the sampled stance frames and check the error rate and peak as well as counts. Trace keys stay fixed for checks independent of cadence. The pole check covers views where floor roll is undefined.
- Recheck scene findings, including explicit promises. A change cannot add a scene error. A few continuous warning measurements can improve without matching the old wording or timestamp.
- Rasterize every frame of a finalist at the requested guide's native resolution. Compare in-frame ownership before blur. Preserve concealment, readable subjects and the set of risks at each frame. A full shot may replace an enlarged silhouette with a readable body if projected standing height is at least 35% of the frame and the visible area meets the smaller of 0.8% of the frame and 45% of the old area. Faces retain their tighter checks.

## Reading the evidence

Read `support.before` and `support.after` in `sequence.json` to see [who takes the weight](motion.md#who-takes-the-weight) through a wrist grip and how the actors respond. These estimates help review the shot and carry no score.

`search` reports the alternatives, sampled scores, the chosen cost components, and frame numbers with residual coverage risks. `trials` lists vetoes. `changes` describes the saved edits. `metrics` includes frame values, sample and flag counts, thresholds and peaks. Sample counts refer to film frames, with the worst simultaneous contact reported. The first frame is zero. A missing sample does not establish a good contact.

Inspect support-relative foot and paw slide, stance clearance, penetration during swing, unsupported travel, changes in whole-body velocity, grasp gaps, drive and floor acceleration, apparent tilt and views down the floor normal. A long unsupported interval counts only during travel outside stunts. These limits help choose takes. They cannot prove balance, weight, performance quality or how a video model will interpret the guide.

Use [motion rehearsal](motion.md) for individual repairs and [guide measurement](measurements.md) to inspect depth, ownership and landmarks. Keep the same guide for the final checks and pack. A candidate carries no approval.
