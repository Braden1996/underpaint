---
name: pack-and-review
description: Hand a checked Underpaint scene to a video model, and judge the video that comes back against its plan. Use when a previs film is approved, when somebody wants the final video, or when a generated take has to be checked.
---

# Pack and review

## Before you pay

Run `underpaint motion <chosen-scene> <new-folder> --check-only` with the intended guide. Inspect the remaining flags. If a fix is needed, rerun without `--check-only` and add `--preview`. Check the candidate before making fresh plates or packing a new take.

1. `underpaint prepare <scene>` has packed every take, in `work/<scene>/pack`, or in a folder for each stretch of a scene that is too full for one: `work/<scene>/0-6/pack`. `underpaint next <scene>` lists each take as soon as its own pictures are good. **Send all that it lists in one call.** No take waits for another: each ends on the
   key frame that the next one begins on.
2. **Pick the guide.** It is the grey film that the model sees. Within `plain`, use `shows("all", { shape: "box", blur: 0 })` for sharp action, then override individual talking shots with `shape: "blob"` for a head. Keep all performers in the cast. Before packing, run `underpaint measure <scene> <new-folder>` for exact guide geometry. Try `improve` before the plates are painted. Use the same guide and scene for the chosen camera, preflight, prompts and pack. Check the real render with `underpaint pulse <scene> --clay <guide.mp4>`. A crop flag needs inspection. The colour estimate cannot distinguish a matching prop.

   | Guide     | Shows                                      | Use it                                                                                  |
   | --------- | ------------------------------------------ | --------------------------------------------------------------------------------------- |
   | `plain`   | One solid for each person, no arms or legs | Nearly always. Places and camera hold, and people act by themselves                     |
   | `empty`   | The place and the camera, nobody in it     | One person alone, or when a take still looks stiff. With two people the places get lost |
   | `jointed` | Bodies with arms and legs                  | A gesture that has to be exact. One model copied the stiff arms                         |

3. **Pick the model.** `underpaint models` says what each one takes and what it is known for, and how often we saw that. Name it once, `underpaint prepare <scene> --model seedance_2_6`, with `--guide empty` or `--guide jointed` if you must. Read `prompt.txt` from start to end. Open `clay.mp4`, or a
   few of its frames, and compare: every sentence has to be true. `prepare` also lists what the words had no room for. When one of those lines matters, write it in
   the scene as an `act`: those are never left out.

   Before comparing model tiers, hold duration, reference roles and shot plan constant. Run `underpaint pulse <scene> <draft.mp4> <final.mp4>` on matched files. Look at cuts, leaps and still intervals. Use `review` for uncertain frames. A different plan needs its own timing check. A cheap failure is evidence to investigate, never an automatic veto.

4. Give the scene and each person an `image`, or take them from the library of `movie.ts` with `fill-the-library`: its chosen pictures then go along by themselves. Pictures keep the room and the faces the same in every shot. For the place, start from an
   empty `still` of your own scene, so that doors and fire stand where the scene has them.
   For a second angle on the same room, `underpaint plates` draws the empty place from every camera. Have each one painted with the picture of the place as its
   model, and give it to the shot as its `image`.
5. `underpaint keys <scene>` names the moments that tell the story, and says which few are worth a painted picture. Paint those with `paint-key-frames`, one file each, and never a grid: models copy a
   grid as a collage. Three to six for one clip. A picture that fails holds its take back: a wrong picture makes a wrong film.
   **One large event for every four seconds.** A take with five of them in four seconds leapt to its key frames and missed its last picture. Look at the last frame of each take beside the key frame that it should end on: a take that did not get there does not join.
   Then make that take again, or a piece of four seconds between two good frames, with `underpaint pack night.ts@11-15 <pack> --after <the take before>`, which begins on the last frame that is really there. Never send the take before as a second reference film: the model plays it again.
   Offer the desk: `underpaint open <folder>` prints an address. The person plays the movie, a scene or one shot, looks round the stage and reads the storyboard. It costs nothing.
   `underpaint brief <folder>` is the whole movie in words, for a person or as context for a model. Do not keep a copy: it is worked out from the scripts.
6. `request.json`, `clay.mp4` and `prompt.txt` belong together, so send them as they are. When you changed one of them, or send files from elsewhere, run `underpaint ready <scene> <video> <prompt.txt> --frames <folder>` on them first, or `--no-frames` when no key frame goes along. **Never write a request beside the tool without it**: that is how our worst film was paid for, with two key pictures that `match` refuses. It says which guide the film is, and stops you when it is the animatic or an older
   version, or when words that you added ask for a copy. We once sent the jointed film with the words of the plain one: the people came back as dolls.
7. Tell the person one price for the pictures and all takes, and the settings, and **wait for a yes**. Two takes of a hard moment are worth their price, and are made at the same time: one take shows what can happen, and
   not what usually does. Draft in the cheapest model that reads a guide film.

`request.json` holds the settings for the model, and each file with its role: `video_references` for the guide, `image_references` for pictures, `start_image` and `end_image` for the frames that takes share. Keep their order. The same three things
work with any model that takes a reference video.

## When the takes are back

1. `underpaint review <scene> <video> <folder>` for each. It measures the length, the cuts, and the camera, and the size and place of the people at every key moment.
   **A leap** is one frame that jumps, mostly onto a key frame that does not fit the plan. **Frames that repeat** are what a viewer calls choppy.
   Give `film.png`, `things.png`, every `every-*.png`, `cuts.png` and `questions.md` to a fresh agent that has not read the script, before you form a view of your own. Save what it says as `answers.md`. Its last line is a verdict, and `next` reads it.
   `every-*.png` has four frames of each second, and `cuts.png` both sides of every cut.
2. **Watch the movement**, at least 8 frames of each second. A still cannot show that somebody moves like a puppet. Ask four things of each
   person: does the weight go from foot to foot, do the hands have something to do, does the reaction come after its cause, is somebody still for longer than a person would be?
3. Open `review.png`. The plan is above, the take is below. Answer each line of the list with yes or no. **Do not answer from memory: look at
   the frame.**
4. Look twice at what video models get wrong most: who stands on which side, how high the camera is, whose sleeve is in a close-up without faces, an arm
   held out for too long, which side of a letter is up, what is on the wall behind them after a cut, and a camera that moves when it should not.
5. Put every take in `takes/` beside the scene, as `<scene>-1.mp4`, and run `underpaint open <folder>`: the person sees each one in step with the plan.
   A note from the desk names the picture, the second and the place: "Take 1 at 8.01 s, 40% across, 30% down". Open that frame of the take before you answer.
6. Write down what the person says with `underpaint record <scene> <take> bad "their words" --model ... --credits ...`, and the cause once you know it. A take that nobody wrote down is paid for twice.
7. **Faults first, and no praise from stills.** For each person, say what carries the weight in every second: which hands hold, what the feet stand on, whether the body touches what it leans on. For each cut, say what
   changed in hands, grips and things. When you choose between takes, "none of these is good enough" is a normal answer. We once called a film with a floating man our best, after looking at a few good frames.
8. Report the noes first, each with the shot and the second. Say what you did not check, sound included.

## Which repair

| What is wrong                                       | Repair                                                                                                       |
| --------------------------------------------------- | ------------------------------------------------------------------------------------------------------------ |
| Good places, dull acting                            | The words, not the stage. Use `direct-the-acting`                                                            |
| Somebody is stiff, or jumps                         | `plain` in place of `jointed`. Then look for a word that is played to the letter                             |
| A run that looks like a loop, or a fall like a doll | `even-run` and `limp-fall` say where. A `glance`, a `stumble`, a corner, and a `roll` in place of `lie`      |
| The film leaps for one frame                        | `match` the key frame of that second: its camera is not the one of the plan. Paint it again, or leave it out |
| Frames repeat, and it looks choppy                  | Another take. Fewer key frames, and none closer together than a second                                       |
| Clothes change from one frame to the next           | `wear`, with `how`, and a key frame of the middle of the change                                              |
| A thing is gone and comes back                      | A `look` for the prop, so that every picture and every request names it                                      |
| Corridors and rooms are bare                        | The `look` of the place, and a picture of it with everything in it                                           |
| Somebody floats, or holds the pose of the solid     | A `blur` over them for those seconds, with where their feet are in `does`                                    |
| People in the wrong places                          | `plain` in place of `empty`                                                                                  |
| Something is left out                               | The clip is too full. Fewer things in the shot, or two clips                                                 |
| One shot, the rest is good                          | Pack that shot alone and replace it                                                                          |
| People larger or smaller than planned               | `match` on every picture that went with the request, then `plain`, and a frame size in the words             |
| The same thing in every take                        | Change the scene: a simpler action, a closer camera, a longer shot                                           |
| The room changes at a cut                           | A `look` for the walls behind that shot, and an `image` of the place from its camera                         |
| A thing turns round or changes in a hand            | `front` and `back` for the thing, and a `change` in the picture                                              |
| The people are right, the place wrong               | `image` for the scene: words alone did not keep a fireplace in its place                                     |

A fault that a rule could have caught belongs in `expect`, so that it is caught for free next time.
