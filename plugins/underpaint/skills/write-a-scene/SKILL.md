---
name: write-a-scene
description: Turn a story moment into an Underpaint scene with a stage, people, timed actions and a list of what must be true. Use when someone asks to block, stage, plan or previsualise a scene, or before writing shots for a video model.
---

# Write a scene

The result is one scene with no errors from `underpaint check`. If the command is missing, tell the person how to install it, and stop.

1. **Name the change.** Write one sentence: what is different at the end of the scene? If nothing is, ask what the scene is
   for.
2. **Start.** `underpaint init <folder>`, then change `scene.ts`. Its types say what every field takes. Without Node or Bun, write
   JSON.
3. **Draw the plan.** Put the most important place at `[0, 0]`. Metres, `[east, north]`. Add only what a person touches, hides behind,
   walks round, is lit by or is framed by. A fire needs its hearth, or the video model puts one where it likes. Use `room` and `wall` for buildings.
4. **Place the people.** Real heights. Give each a `manner` that tells who they are, such as `heavy` or `hurried`. Two people who talk stand 1 to 1.5 m apart. A threat is closer, a stranger is farther. To touch,
   strike or hand something over, 0.6 to 0.9 m.
5. **Write each script in order.** Let people arrive before they speak. Use `.at(other.now)` so that one waits for the other. Nobody
   stands still for longer than about four seconds: add a `look`. Leave a second for each start and stop, and 1.7 for turning round.
6. **Say what must be true.** Write `expect` from the sentence of step 1, before you look at a picture: who holds the thing, whose face is seen on
   which line, who stands on the left.
7. **Light and dress it.** A `sky`, a `glow` for each lamp, a `material` for each surface, `wears` for each person. This is for the person
   who judges the film. Write `look` for the scene and each person, because the video model reads it.
8. **Check.** `underpaint check <file> --json`. Settle every error. Read every warning.

Run `underpaint schema` for the exact fields. Do not guess a field from another tool.

## Good and bad

- Bad: a walk to `[0, 12]` when the gate is at `[0, 12]`. Good: a walk to `[0, 11.5]`.
- Bad: five people who all start at second 0. Good: one starts, and the others answer.
- Bad: twenty props "for detail". The video model paints the detail. Underpaint holds the plan.
- Bad: an expectation copied from what the scene already does. Good: one that would catch a broken story.

Next, use `direct-the-shots`.
