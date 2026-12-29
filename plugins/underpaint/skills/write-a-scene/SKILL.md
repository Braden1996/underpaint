---
name: write-a-scene
description: Stage, act, direct and check a scene in Underpaint. Use when writing a script, choosing coverage or resolving a scene finding.
---

# Write a scene

Run `underpaint init film` for a new project. Read `underpaint sdk` for the API and `underpaint sdk camera` for the controls. Keep the scene in ordinary TypeScript or JSON.

- What must the viewer notice, whose experience matters and what should stay hidden? Stage the action first. Use `direction` and `expect` for promises.
- Set `scene({ level: 12, ... })` once for a raised stage. Add a visible deck below zero in stage coordinates. Use `lift` for a person's own height above the stage. Children on a carrier stay local.
- Use `scenery({ material: "stone" })` to share a finish. Use `floor` between two edges, `count` for a row of slabs, `pair` across a gap and `gate` for a centred opening.
- Start `cut` with a named shot. Try `move: ["lead"]` ahead of a runner, `between` for dialogue and `of: [jo, lee]` with `angle: "high angle"` to frame both. Inspect the sheet for obstructions. Use `path.eye`, `path.at` and `path.to` for exact marks.
- `say` supplies the timing for `speaker-obscured`. Check the proposed angle in `try` and the measured alternative in `alternatives`. If there is no proposal, inspect the arm at `evidence.firstTime`.
- A sustained `act` after a held look, an addressed line or an event someone answers can invite `reaction-close-up` in a shared shot. Compare the suggested cut with staying wide. When accepting it, carry over any `operation.appendGuide` entries and preview the joins. No marked beat is required.
- Run `suggest` without `--beat` to compare eyelines, reveals, contact, geography, dialogue timing, movement and repeated framing. Use the performance you already wrote. Weigh `tradeoff` against what the audience should know now. For `listener-hold`, move the picture cut alone.
- Use `held` and a `hold` through release. Choose `grip: "tuck"` for something pinned under an arm. Give a free prop only the later positions of a flight, or omit them to let it drop.
- Write poses, contacts and timing once. The engine handles limb limits, the brace from `prone`, weight through a wrist grip and reactions to prop hits. If `nothing-holds-them` fires during a hang, keep one hand free until a supported helper reaches the wrist. For a difficult lift, inspect `support.before` in `motion.json`. Report a preview-only twist with the scene and time. Keep the intended blocking.
- For a lift from a hang, set `direction` to include `assist`. Keep the helper low until the other actor rises. Check `missing-grip` at the reported time.
- To pull someone clear, leave them `prone` or lying on their back on the same floor. Walk the helper back with the wrist grip held. End the reach to let go. If `missing-grip` flags a walk after release, remove the passenger's walk and hold through the pull.
- When timing or point of view matters, mark that interval with `beat` in `filmLanguage`. Try one held view and a contrasting reading. An action scene can stay wide. A serious scene can fracture on purpose.
- For physical action, name the subject and use `attention: "action"` to check the framing of grips and impacts. Look up `underpaint sdk Motion` for performance controls and `underpaint sdk camera.route` for tracking. Fix an `invalid-motion` target or interval before comparing edits.
- Run `underpaint suggest film/scene.ts --watch --json` while writing. Fix errors. Weigh each reason and tradeoff against the brief. Advice needs no waiver. Compare choices with `--explore --preview <new-folder>` in a separate one-shot call.
- For running or moving floors, try `underpaint optimize <scene> <new-folder> --preview`. Check strides and paw plants with `--guide jointed`. Review the selected production guide separately.
- Open the sheet and animatic before requesting approval. Run `underpaint next film --json` for the next actions. Ask before spending money.

[Staging](../../references/write-a-scene.md) · [Performance](../../references/direct-the-acting.md) · [Coverage](../../references/direct-the-shots.md) · [Findings](../../references/fix-findings.md) · [Look](../../references/find-the-look.md)

When changing Underpaint itself, `sgt unused` flags TypeScript exports used only by tests. Keep such helpers private and test the public operation that calls them.

For repository changes, run `mise install` and `sgt install --frozen`. The full check includes `sgt run example-types` for all TypeScript examples. Declare each package where its code uses it and keep runtime imports out of devDependencies.
