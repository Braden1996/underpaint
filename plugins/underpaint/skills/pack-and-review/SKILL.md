---
name: pack-and-review
description: Hand a checked Underpaint scene to a video model, and judge the video that comes back against its plan. Use when a previs film is approved, when somebody wants the final video, or when a generated take has to be checked.
---

# Pack and review

## Before you pay

1. `underpaint next <scene>` says "pack". Then the check is quiet, the person has said yes to the plan, and every key frame is as planned.
2. **Pick the guide.** It is the grey film that the model sees.

   | Guide     | Shows                                      | Use it                                                                                  |
   | --------- | ------------------------------------------ | --------------------------------------------------------------------------------------- |
   | `plain`   | One solid for each person, no arms or legs | Nearly always. Places and camera hold, and people act by themselves                     |
   | `empty`   | The place and the camera, nobody in it     | One person alone, or when a take still looks stiff. With two people the places get lost |
   | `jointed` | Bodies with arms and legs                  | A gesture that has to be exact. One model copied the stiff arms                         |

3. **Pick the model.** `underpaint models` says what each one takes and what it is known for, and how often we saw that. Then `underpaint pack <scene> <folder>`, with `--model` for another than Seedance 2.5, and with `--guide empty` or `--guide jointed` if you must. Read `prompt.txt` from start to end. Open `clay.mp4`, or a
   few of its frames, and compare: every sentence has to be true. `pack` also lists what the words had no room for. When one of those lines matters, write it in
   the scene as an `act`: those are never left out.
4. Give the scene and each person an `image`, or take them from the library of `movie.ts` with `fill-the-library`: its chosen pictures then go along by themselves. Pictures keep the room and the faces the same in every shot. For the place, start from an
   empty `still` of your own scene, so that doors and fire stand where the scene has them.
   For a second angle on the same room, `underpaint plates` draws the empty place from every camera. Have each one painted with the picture of the place as its
   model, and give it to the shot as its `image`.
5. `underpaint keys <scene>` names the moments that tell the story, and says which few are worth a painted picture. Paint those with `underpaint frames` and `paint-key-frames`, one file each, and never a grid: models copy a
   grid as a collage. Three to six for one clip.
   Then `underpaint match <scene> <seconds> <picture> <folder>` for each, with the second that `keys` names. A picture that fails does not go along: a wrong picture makes a wrong film.
   `pack --frames <folder>` takes the good ones along, tells the model the second of each, and refuses the others.
   **A scene that is too full for one take is refused**, with the takes that it fits in: `underpaint pack night.ts@0-5 <to>`, then `night.ts@5-11 <to> --after <the first take>`, which begins on the last frame of the first. Settle a
   take before you order the next one, because every fault in it goes on. No paid film has been made in this way yet.
   Offer the desk: `underpaint open <folder>` prints an address. The person plays the movie, a scene or one shot, looks round the stage and reads the storyboard. It costs nothing.
   `underpaint brief <folder>` is the whole movie in words, for a person or as context for a model. Do not keep a copy: it is worked out from the scripts.
6. `underpaint ready <scene> <video> <prompt.txt>` on the very files that you will upload. It says which guide the film is, and stops you when it is the animatic or an older
   version, or when words that you added ask for a copy. We once sent the jointed film with the words of the plain one: the people came back as dolls.
7. Tell the person the price and the settings, and **wait for a yes**. Ask for at least two takes of a short clip: one take shows what can happen, and
   not what usually does. Draft in the cheapest model that reads a guide film.

`request.json` holds the settings for the model. Upload `clay.mp4` as the reference video, and the pictures in the order that it lists. The same three things
work with any model that takes a reference video.

## When the takes are back

1. `underpaint review <scene> <video> <folder>` for each. It measures the length, the cuts, and the camera, and the size and place of the people at every key moment.
   **A leap** is one frame that jumps, mostly onto a key frame that does not fit the plan. **Frames that repeat** are what a viewer calls choppy.
   Give `film.png`, `things.png` and `questions.md` to a fresh agent that has not read the script, before you form a view of your own.
2. **Watch the movement**, at least 8 frames of each second. A still cannot show that somebody moves like a puppet. Ask four things of each
   person: does the weight go from foot to foot, do the hands have something to do, does the reaction come after its cause, is somebody still for longer than a person would be?
3. Open `review.png`. The plan is above, the take is below. Answer each line of the list with yes or no. **Do not answer from memory: look at
   the frame.**
4. Look twice at what video models get wrong most: who stands on which side, how high the camera is, whose sleeve is in a close-up without faces, an arm
   held out for too long, which side of a letter is up, what is on the wall behind them after a cut, and a camera that moves when it should not.
5. Put every take in `takes/` beside the scene, as `<scene>-1.mp4`, and run `underpaint open <folder>`: the person sees each one in step with the plan.
   A note from the desk names the picture, the second and the place: "Take 1 at 8.01 s, 40% across, 30% down". Open that frame of the take before you answer.
6. Write down what the person says with `underpaint record <scene> <take> bad "their words" --model ... --credits ...`, and the cause once you know it. A take that nobody wrote down is paid for twice.
7. Report the noes first, each with the shot and the second. Say what you did not check, sound included.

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
