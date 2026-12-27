# Directing a film with Underpaint

The goal is a first cut the director would keep, with fewer interventions per finished minute. Start by specifying what the viewer must understand. A moment of bad leverage can spoil a rescue even with perfect faces and beautiful lighting.

The [reference scene](../examples/rescue.ts) is editable. Its reconstructed 27 seconds use the original seven shot boundaries. Its people are real cast members. It changes the staging and cameras to accommodate their reach, visible speech and the final three-way composition. The example contains descriptions for the cast and set. It includes no personal photos, recordings or generated video. Supply approved references in a private project before production.

## The shortest useful loop

1. Write the irreversible change, the reaction and the last image. Give each shot a job. Keep dependent actions together when the model can fit them. Cut between independent problems when the evidence calls for it.
2. Stage the scene once. Use actors for people, named props for carried objects, and causes for events. Write physical commitments in [direction](../README.agents.md#direction) and composition requirements in `expect`.
3. Choose the least detail that disambiguates each movement. Start with sharp boxes for large movement. Try a head when a face or reaction matters. Use articulated poses for precise gestures only after checking that the pose looks right. Blur is a separate choice. Keep an unblurred diagnostic copy.
4. Run the free checks, [measure the guide and try alternative cameras](measurements.md), inspect the real guide at the handoff and the cut, and read the generated prompt. Alter the scene to fix a mistake. Keep a single source of truth for each line, picture index, colour and time.
5. Prepare a cheap probe only for an unresolved question. Inspect disagreements around the event. Repeat the relevant shot with the lead-in that causes it. Promote only after the production inputs and cost are understood and authorised.
6. Compare the delivery to the guide and to the story. Keep technical results and the director's actual verdict separately. An unreviewed trial is unjudged. Do not record a guessed approval.

Run from the repository root with the CLI on PATH. The first block is entirely local.

```sh
underpaint check examples/rescue.ts --json
underpaint fidelity examples/rescue.ts --json
underpaint facts examples/rescue.ts
underpaint pack examples/rescue.ts target/rehearsal --model seedance_2_6_flash --guide plain
underpaint pulse examples/rescue.ts --clay target/rehearsal/clay.mp4
underpaint pack examples/rescue.ts target/production --model seedance_2_6 --guide plain
```

Both packs contain a silent rehearsal, words and a request. No command above submits a job. The adapters are examples. Recheck limits with `underpaint models` and the provider. Add each approved picture to the person, prop, shot or place it represents. Attach each approved recording to that person's `say.file`. Check the exact words and the untrimmed speech against the available time. Review the resulting media order, especially when changing tiers.

For existing files made against **the same plan**, run the following.

```sh
underpaint pulse examples/rescue.ts draft.mp4 final.mp4
underpaint review examples/rescue.ts draft.mp4 target/review
```

The first pass uses ffmpeg and writes JSON. A successful exit means the files were measured. Look at each duration, planned and detected cut, extra cut, repeated frame, jump and shot. The per-shot change is the median sampled RGB difference on a 0–1 scale over planned time. Near-static intervals last at least 0.3 s with average change at most 1/255. A listening shot can be still on purpose. Flashes can resemble cuts. A later shot can be mislabelled if an earlier edit slipped. Recheck the time mapping before assigning blame.

With `--clay`, measure only ordinary guides using Underpaint's cast palette. The median share of sampled pixels close to the subject colour flags values below 0.1% or above 65% for inspection. Wide shots, close-ups, similar prop colours and occlusion can explain either result. Missing measurements are unknown. The deeper review adds sheets and optionally person detections. Neither command proves acting, grip, identity or humour. Do not run the palette test on realistic footage.

### What the rescue taught us

| Time in the plan | Question the shot answers                     | Evidence to inspect                                                                             |
| ---------------- | --------------------------------------------- | ----------------------------------------------------------------------------------------------- |
| 0–2.4            | What is he risking his life for?              | The bird stays against his body. Near stones should move faster than distant rock.              |
| 2.4–4.2          | How far can he fall?                          | A wide view makes the pursuit by the collapsing floor legible.                                  |
| 4.2–7.4          | Why does the bird survive, and who saves him? | Full stride to the last slab, release, landing, hang, wrist contact in that order.              |
| 7.4–12.6         | Is he serious?                                | Read his eyes and lips, keep the listener's gaze on him, retain the grip.                       |
| 12.6–17.6        | What does she care about?                     | A separate view gives the reply space. Her blink and delivery carry the joke.                   |
| 17.6–23          | Who supplies the force?                       | Her support changes before his height. Check planted feet, load and movement clear of the edge. |
| 23–27            | What is the punchline?                        | Keep three readable silhouettes. Let the eyelines land before the cut.                          |

During local reconstruction the first box-only dialogue shot passed the stage tests but the alien occupied about 76% of the decoded picture by median colour coverage. Changing the lens, framing and guide to include a head brought that to about 24%. Both guides gave six detected cuts. This is a useful example of a problem found after rendering. A smaller share alone says nothing about performance. The public test covers the eight planted failures from the earlier review plus lost carry and missing cast. These test the rebuilt scene and its explicit commitments. They cannot infer a missing contract from the old empty cast.

The earlier finished film and Flash drafts changed several things at once, including duration, choreography, speech references and wording. The successful guide used sharp moving props. Today's cast guides use the engine palette and have different motion. Neither the original film nor the new tests establish a universal advantage for boxes. The rebuilt scene still needs a blind generated comparison.

### A first comparison on existing films

I used `pulse` with a separate timing plan for each saved video, transcribing the shot boundaries from its submitted prompt at 24 fps. No new generations. The timing-only plans have no usable geometry, so these figures test the edit alone. An on-time cut falls within 0.13 s of the plan under the current detector. An isolated leap is a candidate for inspection, including a flash or a fast turn.

| Earlier take                                  | Nominal seconds | On-time cuts / intended | Isolated leaps | Repeated frames flagged |
| --------------------------------------------- | --------------- | ----------------------- | -------------- | ----------------------- |
| Unguided rescue, Flash                        | 24              | 1 / 3                   | 0              | 0                       |
| First sharp box rescue, Flash                 | 24              | 3 / 3                   | 0              | 0                       |
| First alien, Flash                            | 24              | 3 / 4                   | 2              | 1                       |
| Longer rehearsal, Flash                       | 30              | 6 / 6                   | 0              | 1                       |
| Voice rehearsal, Flash                        | 13              | 2 / 2                   | 0              | 0                       |
| Delivered rescue, standard with wardrobe edit | 27              | 3 / 6                   | 0              | 3                       |
| Chase, standard                               | 4               | No planned edits        | 1              | 1                       |
| Gravity change, standard                      | 4               | No planned edits        | 0              | 1                       |

The longer rehearsal hit every cut yet failed the spoken lines. The preferred finished take cut near 16.63 s where the plan expected 17.6 s. It would fail a strict timing gate. The gravity shot registered no leap despite its unconvincing physics. Keep timing, performance and physics separate. Use these outcomes to choose what to test next. They do not establish relative model quality or isolate the effect of guidance.

## A benchmark that can disagree with us

Start with the first four rows, then hold out locations, characters and camera choices. Keep the rescue as a regression test. Using it for all design decisions would teach us how to make one film.

| Probe           | Variation                                   | Previs evidence                                        | Take evidence and failure to plant                                                  |
| --------------- | ------------------------------------------- | ------------------------------------------------------ | ----------------------------------------------------------------------------------- |
| Pursuit         | side tracking vs retreating camera          | separation curve, continuity of stride, visible threat | background flow and foot contact. Freeze the background during a sprint.            |
| Catch           | hanging weight vs a self-climb              | wrist acquisition, support before lift, loaded side    | watch five frames around contact. Remove the grip or reverse the order.             |
| Dialogue        | close-up vs two-shot with a silent listener | face size and angle, gaze target, time available       | compare words, lips and response. Turn away or move the wrong mouth.                |
| Carried object  | held, thrown, reacquired                    | scale, travel bound, attachment until release          | compare visible size relative to actor at similar depth. Shrink or jump at the cut. |
| Gravity change  | fixed lens vs camera roll                   | floor normal, gravity vector, collision clocks         | one shared acceleration for lamps, bodies and debris. Keep a lamp on the old axis.  |
| Quiet emotion   | lock-off vs small push-in                   | composition and focus target                           | blind preference for the reaction. A still frame is a valid control.                |
| Occlusion       | crossing people of similar build            | before/after ordering and duration hidden              | verify identity on re-entry. Swap coat or handedness behind a pillar.               |
| Reveal          | dolly vs zoom ending on the same frame      | lens, camera translation, near/far depth               | test differential parallax. Keep the subject size correct while removing travel.    |
| Fast edit       | cut on movement vs a held reaction          | motion direction, phase and time of cut                | check the frames on either side. Duplicate the last step.                           |
| Ensemble        | speaker changes during a moving master      | per-person screen area, speaking order, axis           | check who responds to whom. Give one line to a bystander.                           |
| Night exterior  | practical light vs backlit silhouette       | motivated source and exposure intent                   | look for direction flips on a reverse. Preserve deliberate silhouettes.             |
| Stylised action | animal or machine instead of a person       | attachment graph and collision envelope                | check recognisable behaviour without applying a human skeleton.                     |

### How to learn whether a cheap trial transfers

1. Pick one mechanism per experiment. For example, hold the camera, scene, references, wording and cuts fixed while changing only the guide from boxes to heads. Use the intersection of supported settings for a matched experiment. A service that drops the motion reference is a different experiment.
2. Save a record for every attempt, including rejects. Include scene and guide digests, shot family, prompt, ordered media digests, endpoint revision and date, tier, duration, aspect, requested and delivered FPS, seed if available, cost and latency. Keep private media out of Git.
3. Randomise A and B, blind the reviewer, and repeat across independent draws. Pair by scene and configuration. Same seed across models need not mean the same sample. Two attempts catch some instability but are a pilot. Never infer a tier ranking from two draws.
4. Obtain a production sample for a random subset of both draft passes and draft failures. Otherwise the false-reject rate stays unknowable. Keep the sampling probabilities. Report each stratum separately or weight by inverse inclusion probability.
5. For each failure and shot family, count paired outcomes. Of draft passes, how many fail in production? Of draft failures, how many would have succeeded? Show denominators, uncertainty intervals and unknowns. Resample by whole scene for aggregate comparisons. A hundred adjacent frames are one performance.
6. Use a draft to veto an expensive run only when held-out evidence makes that decision cheaper at the agreed false-reject cost. Otherwise it is advisory. Reset the evidence after an endpoint or conditioning change and rerun the small fixed suite. Track cost per accepted second including discarded attempts.
7. For the ambitious target, establish a baseline of human interventions per accepted minute, usable first submissions, spend, turnaround and blind preference on unseen scenes. Aim for ten times fewer interventions at equal or better preference and fixed spend. Report the actual ratios. A tenfold gain has not been measured.

## What an agent should eventually write

Here is a design sketch for gravity changing in a lift. The proposed calls below do not exist yet. Today the [rescue](../examples/rescue.ts) shows the underlying cast, props, timing and camera paths that an agent has to supply by hand.

```ts
const flip = world.turnGravity({ from: "floor", to: "rightWall", over: 0.45 });
const slip = porter.loseFooting({ during: flip });
const catchRail = porter.catch(rail, { hand: "left", after: slip });
const settle = luggage.hit("rightWall", { after: flip });
sequence.cover([
  { reveal: flip, show: [floor, rightWall, looseKeys], camera: "fixed wide" },
  { reveal: catchRail, show: [wrist, rail], preserve: "screen direction" },
  { reveal: porter.reactTo(settle), holdFor: "one breath" },
]);
```

The agent chooses the story, the visual proof and which surprises to withhold. The engine solves timing and reach, simulates free objects, and returns ordinary editable scene code. The keys can reveal the change before the man moves. If he cannot reach the rail in time, give the agent the earliest reachable frame and the smallest set changes that would make the catch possible. Keep the impossible version available for comparison.

### How to choose an angle

For each beat, sample both sides of the action, three heights, three focal lengths and either a fixed camera or a tracking path. That gives 36 starting choices per beat. Start with low-resolution projections at the event, just before it and during the reaction. Reject collisions, an unreadable required contact and an early reveal. Render the survivors across the full interval. Minimise time spent covering one face with another, accidental crops and camera acceleration. A director may deliberately ask for any of these.

Join shots with a shortest-path search. A node is a possible shot and an edge is a cut with costs for a broken eyeline, reversal, repeated composition or mismatch of motion phase. Allow crossing the line when the audience sees the crossing. Keep three materially different solutions, such as a held master, an impact insert and a reaction-led cut. Show a strip and the reason for each choice. Test whether a blind director prefers one to the original hand-authored coverage. A geometric win alone earns no promotion.

### Route each failure to the cheapest useful repair

| Observation                                                                      | First intervention                                                                                              | What stays fixed                        |
| -------------------------------------------------------------------------------- | --------------------------------------------------------------------------------------------------------------- | --------------------------------------- |
| The wrist never reaches the rail in the simulated world                          | Adjust the approach or rail placement within the director's allowed bounds.                                     | Gravity change and story order          |
| The wrist touches in 3D but the torso hides contact in the guide                 | Search the cameras again with contact visibility required.                                                      | Performance, voices and timings         |
| The guide reads clearly but a draft rolls the camera instead of changing gravity | Compare a fixed horizon, a stationary set landmark and an independently falling prop. Change one cue per trial. | Gravity vector and cast                 |
| A draft ruins the listener while the speaker looks good                          | Try a separate reaction using the same recording and preserved incoming gaze.                                   | Accepted line and intended response     |
| A take succeeds except for a wardrobe discontinuity                              | Attempt a local repair with handles on both sides, then check face, silhouette and motion at the joins.         | Every accepted frame outside the repair |

Cache work by the inputs it depends on. Changing a line can change duration, lip visibility, cut timing and the prompt. Changing a costume reference can leave the physics and cameras intact. Each retry should list its hypothesis, the evidence that would refute it, the budget left and which accepted material it risks. Stop automatic retries when the same failure survives the permitted changes.

### What to build next

| Order | Deliverable                                                                                                                                                                                                           | Acceptance test                                                                                                                                            |
| ----- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------- |
| 1     | Extend the [working guide measurements and automatic camera search](measurements.md) to identify individual fingers and contact surfaces.                                                                             | Find a wrist behind a torso even when both belong to the same actor. Preserve the previous view when the intended contact cannot be seen.                  |
| 2     | Turn blocking into an editable event graph. Derive support transitions, handovers and gaze from higher-level actions. Search camera paths around each beat using existing composition rules and continuity penalties. | From a short intent, return three distinct feasible coverages with a reason for each. Never move a story event to make a camera pass.                      |
| 3     | Export a provider-neutral shot package with tracks, masks, clean plates, depth, reference roles, start/end frames, dialogue stems and per-shot text. Route only supported channels.                                   | Swap two adapters without changing the scene. Report every dropped constraint and every reference renumbering. Reject a required input that cannot travel. |
| 4     | Align takes to planned events with monotone time matching. Combine camera-compensated tracks, subject masks, speech timestamps and confidence.                                                                        | Find a seeded missed catch after a shifted cut. Abstain while the wrist is occluded. Provide timecodes and a short comparison strip.                       |
| 5     | Suggest minimal scene edits and re-render locally. Compare only the affected region and its joins, and retain the previous candidate.                                                                                 | Correct an early stop without moving the dialogue. Reject a fix that breaks continuity elsewhere. Require a budget before paid retries.                    |
| 6     | Preserve exact request provenance. Add an optional sender that verifies the packed media and reports changes before submission.                                                                                       | A changed image, voice, prompt or guide invalidates approval. A manual job stays clearly labelled as unverified.                                           |

There are three different sorts of evidence here. Geometry can prove a planned relationship under its assumptions. A decoded measurement can be reproducible and still ambiguous. A critic can judge clarity, tone or taste. Keep all three visible. Avoid a universal quality number that lets beautiful light pay for an impossible rescue.

See the [research notes and primary sources](directing-research.md) for the reasoning behind these choices.
