# Measure and improve the grey guide

A runner drops over a ledge. The camera still shows his face, so a sparse visibility test passes. His feet leave the picture precisely when the audience needs to see the drop. The solution might be to tilt down just before the fall, or to change the intended shot size. Underpaint can now try the first option locally and leave the second to the director.

## A rehearsal on your machine

Use new output folders. From the repository root, with the CLI on PATH, run the following.

```sh
underpaint check examples/rescue.ts
underpaint measure examples/rescue.ts target/original
underpaint improve examples/rescue.ts target/choice --preview
underpaint check target/choice/candidate.scene.json
underpaint measure target/choice/candidate.scene.json target/verified
underpaint pulse target/choice/candidate.scene.json --clay target/choice/after.mp4
```

Open `target/choice/index.html` in a local browser. The two silent guides have the same edit. Jump to a flagged frame, then move back to the preparation and watch the reaction. Compare screen direction, contact and acting space. Review the cuts on both sides. The scene and original media stay where they were. The candidate is an editable snapshot with references back to that media. Keep it local. Returning to the TypeScript source preserves its calculations and future edits. Transfer the selected camera changes there and run the checks again if you want that version to become the master.

Both commands write JSON to standard output. A successful run means the inspection completed. Inspect `preflight`, residual risks and the picture before choosing a take. Pack the chosen scene in a fresh folder with the same guide. A new camera can invalidate painted plates, key frames and an existing approval. Nothing here sends a job, calls a model or issues an approval.

## What the renderer knows

`measure` uses the same shape decisions, shot clock, camera, mesh, triangle coverage, depth tie break and ground intersection as the grey renderer. For each pixel centre the first visible surface has one owner. A shadow carries no ownership. Tinted sets, matching costume colours and a cast larger than the palette all work. The measurement is exact **on the chosen raster before blur, resampling and encoding**. A soft edge in a finished frame may combine several surfaces. Use `pulse` separately on the delivered file.

- Use `--guide plain` (default), `--guide jointed` or `--guide empty`. The last intentionally omits people. Their rig positions remain available, and editorial risk flags are disabled.
- Use `--width 320` to explore at a smaller raster. The native camera aspect stays fixed. Recheck at native size before relying on a small or fast-moving feature. The limit is 16 megapixels. For long material measure one shot at a time.
- Use `--shot edge --watch cockerel` to ask that the bird stay visible for that shot. Repeat `--watch` for additional names. It is a strong requirement, including before and after release. Omit it for a deliberate entrance. An explicit `hides` takes priority.
- Add `--maps` only when consuming image-sized arrays. Two raw 32-bit planes require eight bytes per pixel per frame. A 1280 × 536 guide of 649 frames takes about 3.56 GB for the two files. The ordinary JSON reports need much less room.

### File layout

`manifest.json` is written last. It names the raster, source geometry fingerprint, fps, shot offsets and risk intervals. Every interval is half-open in zero-based **shot frames**. Add `first_frame` to reach the film. Use `frame / fps` for playback. Underpaint rounds each shot independently and a scene can show the same action twice. Adding scripted seconds can drift from the delivered frame clock.

`frames.jsonl` contains one object per rendered frame in order. `row` counts stored frames, even when filtering to a single shot. `frame` counts from the beginning of the film. `scene_s` is the instant of the performance and `film_s` is the actual presentation time.

| Field      | Meaning                                                                                                                                                                                                                                                                                                                                               |
| ---------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `camera`   | Row-major world-to-camera, intrinsics and world-to-pixel matrices. Multiply the latter by a column [x,y,z,1] in metres and divide the first two results by the third. Camera axes are right, down and forward. Pixel centres begin at (0.5, 0.5) at top left.                                                                                         |
| `tracks`   | IDs, names and kinds, rig landmarks in world and image coordinates, sampled depth and front owner at each mark, facing, hands, feet, jaw, prop centres, axes and guide overrides. A point behind the near plane has no pixel. An offscreen mark has no surface sample.                                                                                |
| `visible`  | One entry per visible owner. Exact pixel count, centroid, half-open [left,top,right,bottom] bounds and nearest and farthest forward depth in metres. Absent entries have zero visible pixels.                                                                                                                                                         |
| `subjects` | For the main subject, actors, named fixed objects and requested targets, a second count of all pixels their silhouette would cover inside the picture before occlusion. `visible_fraction` is visible divided by that count. Zero denominator gives null. `frame_share` divides by the whole frame. `blocked_by` counts lost pixels by winning owner. |
| `blur`     | Active softness groups in the planned guide. A sharp owner map does not prove a softened hand stays legible.                                                                                                                                                                                                                                          |

`owners.u32le` and `depth.f32le` are optional headerless row-major streams. Sky has owner 0 and infinite depth. Ground is 1. Look up other IDs in that frame's tracks. Depth is forward distance, not Euclidean range. A simple reader for one pixel follows.

```python
import json, pathlib, struct
folder = pathlib.Path("target/maps")
report = json.loads((folder / "manifest.json").read_text())
width, height = report["raster"]
row, x, y = 0, width // 2, height // 2
offset = 4 * (row * width * height + y * width + x)
for file, fmt in [("owners.u32le", "<I"), ("depth.f32le", "<f")]:
    with (folder / file).open("rb") as stream:
        stream.seek(offset)
        print(file, struct.unpack(fmt, stream.read(4))[0])
```

## How a camera earns a place

`improve` takes the complete scene. Use `--shot` to restrict changes while preserving the surrounding edit. Use `--guide plain` or `--guide jointed`. With `--preview` it draws both full guides and a local comparison page using ffmpeg. Without it, the command writes `changes.json`, paired stills at the first improvement and `candidate.scene.json`. It does not require a provider.

1. Measure every film frame at native resolution. Keep shots with no risks, a dedicated shot image or a documented exception. Preserve the set, actors, guide intent, timing, voice files and story.
2. Try lenses, nearby camera sides and elevations or adjustments to explicit path keys. A moving camera may anticipate projected crown and foot overflow with a smoothed aim. Dialogue trials also use the actor's actual three-dimensional face direction. Lens scaling includes key overrides.
3. Rank alternatives on a smaller raster at the boundaries, regular samples and changes in risk count. Consider up to eight finalists in deterministic order. Recompute the automatic guide for a finalist from the proposed scene. Reject new or changed scene errors or warnings, including those at a cut.
4. Verify each surviving finalist against **every frame** of the shot at native size. No new risk may appear for any tracked subject at any frame. A protected subject that occupied at least eight visible pixels and showed at least a quarter of its in-frame silhouette must retain that visibility threshold and 45% of its previous frame area. Incidental secondary subjects smaller than 1.5% are exempt. Named listeners and over-the-shoulder subjects retain protection even at small sizes. A hidden subject cannot gain pixels.
5. Require a strict reduction in flagged subject-frames, counting each distinct risk. Keep the best validated alternative, stopping at zero. If none qualifies the original survives. Check the next shot against the accepted changes so far. This is a bounded sequential search. It can miss an angle or a pair of cuts that would work better together.

### Which evidence needs judgment

Read `lost_visibility` for every changed shot. It lists shot frames where a tracked subject went from at least one pixel to none, even during an allowed partial obstruction. The comparison player links to the first such loss. Use `--watch` or a scene expectation to protect an object that matters to the story.

The risk labels are conservative prompts for inspection. A whole-body shot touching the border is flagged even when exactly tangent. Less than 25% of an in-frame silhouette is treated as obscured. Offscreen and omitted shapes can both have no silhouette. A requested face uses the eye and chin margin, head size, a three-dimensional facing test and foreground samples over the eyes and mouth. A body can obscure its own hand. A simplified box can cover a projected landmark it never draws. These tests cannot certify a grip, lip sync, taste or model adherence. Existing `expect` tests still check their own thresholds. In particular, a deliberate reveal can trigger a per-frame caution even when its time-averaged visibility was planned.

For further experiments, see [the directing guide](directing.md).
