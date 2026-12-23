---
name: write-a-scene
description: Turn a story moment into an Underpaint scene file with a stage, people and timed actions. Use when someone asks to block, stage, plan or previsualise a scene, or before writing shots for a video model.
---

# Write a scene

The result is one `<name>.scene.json` with no errors from `underpaint check`. If the command is missing, tell the person how
to install it, and stop.

1. **Name the change.** Write one sentence: what is different at the end of the scene? If nothing is, ask what the scene is
   for.
2. **Draw the plan.** Put the most important place at `[0, 0]` or on a straight line from it. Metres, `[east, north]`. Add
   only what a person touches, hides behind, walks round or is framed by. A wall behind the subject is worth more than ten
   small objects.
3. **Place the people.** Real heights. Two people who talk stand 1 to 1.5 m apart. A threat is closer, a stranger is farther.
4. **Time the actions.** A walk takes metres ÷ 1.4 seconds. A stroll takes metres ÷ 0.7. Give somebody a reason to
   move, and let them arrive before they speak. Nobody stands still for longer than about four seconds: add a `look`.
5. **Check.** `underpaint check <file> --json`. Settle every error. Read every warning.

Run `underpaint schema` for the exact fields. Do not guess a field from another tool.

## Good and bad

- Bad: a walk to `[0, 12]` when the gate is at `[0, 12]`. Good: a walk to `[0, 11.5]`.
- Bad: five people who all start at second 0. Good: one starts, and the others answer.
- Bad: twenty props "for detail". The video model paints the detail. The grey layer holds the plan.

Next, use `direct-the-shots`.
