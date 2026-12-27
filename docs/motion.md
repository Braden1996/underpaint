# Rehearse movement before spending credits

A runner's foot can move metres through the world while it stays planted on a turning floor. Measure the foot in the coordinates of that floor. Then ask a separate question about the camera. Can the audience tell what supports the runner?

## Try it on a chase

Use new folders. The default command tries repairs locally. It leaves the authoring scene and the source media untouched.

```sh
underpaint motion examples/the-turn.ts target/chase --preview
underpaint check target/chase/candidate.scene.json
underpaint motion target/chase/candidate.scene.json target/verification --check-only
underpaint pulse target/chase/candidate.scene.json --clay target/chase/after.mp4
```

Open `target/chase/index.html` locally. Choose a peak in either column, loop through the approach and recovery and step through the contact. The hotel sequence includes the door burst, the pursuit and the change of gravity in one edit. To examine a two-person catch, try the jointed guide.

```sh
underpaint motion examples/ledge.scene.json target/grasp --guide jointed --preview
```

- With `--check-only` the candidate retains the original movement. Use this for a baseline or a regression check.
- `--preview` adds the local player and two silent MP4 files. It needs ffmpeg. Without it the command writes the snapshot and report only.
- `--guide plain` is the production default. Both guides sample the same rig. A plain volume or motion blur can conceal individual feet, fingers or animal limbs. Inspect a jointed preview for those details. Verify the guide you will actually pack.
- A successful command means the measurement ran. It can leave flags or a scene with pre-existing errors. Run `check` and read the unresolved findings before packing. No command here approves or sends a job.

## What counts as evidence

`motion.json` records the edit, raster, accepted changes, rejected trials, final lint findings and per-shot measurements. Each trace gives the sampled values by zero-based film frame, its earliest maximum and all frames strictly above the threshold. For a shot that begins at `first_frame`, its scene time is `from + (frame - first_frame) / fps`. Sample sets can overlap. Adding counts across actors or checks gives observations, not unique bad frames. No trace means the test had no eligible samples.

These thresholds are engineering choices for a review pass. They can miss mistakes or flag a deliberate performance.

| Measurement          | Flag above | Evidence and repair                                                                                                                                                                                                         |
| -------------------- | ---------: | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Foot clearance       |       3 cm | Absolute distance from the bottom of the ball's rig capsule to the walk plane. Correct vertical clearance within leg reach.                                                                                                 |
| Foot slide           |   0.55 m/s | Tangential speed between consecutive samples of the same planted foot and step, in the support's coordinates. Hold the ball near a shared anchor and bend the knee.                                                         |
| Grasp gap            |       4 cm | Distance from a free palm to the requested wrist, hand or ledge grip on the posed rig. Try bounded arm adjustments and remeasure both sides together.                                                                       |
| Chase acceleration   |    38 m/s² | Magnitude of the second difference of a self-propelled body's horizontal position in parent space, divided by the squared frame duration. Try small changes to dense position keys and score the actual interpolated curve. |
| Support acceleration |    20 m/s² | The same test on the height of a keyed support carrying a performer. Spread sharp changes in height across neighbouring keys.                                                                                               |
| Apparent tilt        |        40° | Angle between the projected carrier normal and screen up on a tilted support. Only attempt roll correction when the scene also has a floating warning.                                                                      |

For foot checks each frame uses the worst relevant foot per person. Stance comes from the recording or generated sprint gait, independently of the repair. A single isolated contact beat is insufficient. A new step, a gap in the samples or a cut breaks the speed comparison. No planted-foot requirement is imposed during stunts, seated poses or hanging. The solver compares strengths over a complete step, keeps the hips and limb lengths and lets an unreachable anchor go. Rotating surfaces use the transform of the declared carrier, with its local base as the walk plane.

The hand solver skips occupied hands and strikes. It uses the returning hand for reciprocal contacts and the nearer target for a one-sided reach. It does not model grip strength, fingers, load transfer or friction. The scene's existing interaction and near-miss checks still apply.

The path pass is selective. It recognises the keyed locomotion created by `beast` and vertical keys on actor carriers. It leaves rigid-body simulation, flight height, limb animation, cue times and key times alone. It protects endpoints, flat holds and interpolation keys surrounding named causes. A single pass can shift a planar key by up to 14 cm and a height key by up to 7.5 cm. Acceleration is measured within each shot. This test cannot certify a wolf's paw contacts, a collision with furniture, impact forces or the trajectory of a projectile.

Roll proposals leave the camera on its original side and skip locked cameras, painted shots and documented exceptions. Where the camera looks nearly along the support normal, the projected direction is unreliable. The proposal can bridge a short gap. If the new view crops an actor, the search can try a gentler roll and adjust framing on nearby keys. Always inspect the transition at normal speed.

## What survives a rehearsal

Read `protected_contacts` for interactions between simulated bodies and cast members or self-propelled props. The solver compares the full ordered records, including hits, slides, timings and impulses. It preserves the keys around each contact and can retry with a longer interval if bodies separate differently. A changed interaction vetoes the repair. The comparison applies to contacts recorded by the simulation. It cannot discover a collision the physics model missed, and secondary debris can still move differently.

The original movement is the control. A trial must retain the same measurement keys and sampled frames. For each actor and check within a shot it cannot increase the flagged count, the excess above the threshold or the worst value beyond the prior peak or limit, apart from numerical tolerance. It must reduce a flagged count or cut an excessive peak by at least five percent. Flags may move in time. Review the reported intervals and the motion around them.

The scene linter rejects any new or changed warning or error. The renderer checks the combined candidate at every native frame against the original using the [camera search visibility safeguards](measurements.md). If a combined change fails, it tries independent fixes against the original framing. This bounded search can miss a good combination. A default scene has no extra solves. Accepted foot and hand solves persist in the optional scene field `motion`, while path and camera edits live in the ordinary keys.

Keep the snapshot beside its referenced media. It saves relative paths back to the original files. Transfer selected changes to the TypeScript master when you want to keep editing its calculations. Run the motion check after camera search, then regenerate plates and pack the selected scene with the same guide. Changing the camera, the action or the guide invalidates an earlier visual review.
