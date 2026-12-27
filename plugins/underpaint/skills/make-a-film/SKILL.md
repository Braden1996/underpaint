---
name: make-a-film
description: Produce approved Underpaint scenes, prepare the library and key frames, pack takes and review returned video.
---

# Make a film

Run `underpaint next <folder> --json`. Follow its action, reason and commands. Within a step parallelise only when `at_once` permits it. Start a new plan with `underpaint init`, inspect `underpaint sdk` and use `underpaint suggest <scene> --json` after edits. Artistic suggestions are optional.

Before painting an action sequence, run `underpaint optimize <scene> <new-folder> --preview`. Inspect both guides and remaining findings. Keep the chosen performance and camera edits together.

For an action beat, inspect `observations[].contacts` in the suggestion report. Compare the largest grip gap with the posed hands in the jointed guide. Use `assist` to check a lift through cutaways. Keep an intentional cutaway if the sound should tell the story.

Show the animatic and record the person's actual approval. Check `underpaint tries` for prior rejections. Use `underpaint prepare` for the free requests. Quote the price for paid steps and wait for explicit agreement. Inspect the pictures and take, then record the person's own verdict. An edit to the plan needs fresh approval.

[Production](../../references/make-a-film.md) · [Library](../../references/fill-the-library.md) · [Painting](../../references/paint-key-frames.md) · [Review](../../references/pack-and-review.md)
