---
name: pack-and-review
description: Hand a checked Underpaint scene to a video model, and judge the video that comes back against its plan. Use when a previs film is approved, when somebody wants the final video, or when a generated take has to be checked.
---

# Pack and review

## Before you pay

1. `underpaint check <scene>` has no errors, and the person has seen and approved the animatic.
2. **Pick the guide.** It is the grey film that the model sees.

   | Guide     | Shows                                      | Use it                                                                                  |
   | --------- | ------------------------------------------ | --------------------------------------------------------------------------------------- |
   | `plain`   | One solid for each person, no arms or legs | Nearly always. Places and camera hold, and people act by themselves                     |
   | `empty`   | The place and the camera, nobody in it     | One person alone, or when a take still looks stiff. With two people the places get lost |
   | `jointed` | Bodies with arms and legs                  | A gesture that has to be exact. One model copied the stiff arms                         |

3. `underpaint pack <scene> <folder>`, with `--guide empty` or `--guide jointed` if you must. Read `prompt.txt` from start to end. Open `clay.mp4`, or a
   few of its frames, and compare: every sentence has to be true.
4. Give the scene and each person an `image`. Pictures keep the room and the faces the same in every shot. For the place, start from an
   empty `still` of your own scene, so that doors and fire stand where the scene has them.
   For a second angle on the same room, `underpaint plates` draws the empty place from every camera. Have each one painted with the picture of the place as its
   model, and give it to the shot as its `image`.
5. `underpaint keys <scene>` names the moments that tell the story, and says which few are worth a painted picture. Paint those, one file each, and never a grid: models copy a
   grid as a collage. Three to six for one clip.
   Then `underpaint match <scene> <seconds> <picture> <folder>` for each, with the second that `keys` names. See "When a picture is back" below.
   Offer the desk: `underpaint open <folder>` prints an address. The person plays the movie, a scene or one shot, looks round the stage and reads the storyboard. It costs nothing.
   `underpaint brief <folder>` is the whole movie in words, for a person or as context for a model. Do not keep a copy: it is worked out from the scripts.
6. `underpaint ready <scene> <video> <prompt.txt>` on the very files that you will upload. It says which guide the film is, and stops you when it is the animatic or an older
   version, or when words that you added ask for a copy. We once sent the jointed film with the words of the plain one: the people came back as dolls.
7. Tell the person the price and the settings, and **wait for a yes**. Ask for at least two takes of a short clip: one take shows what can happen, and
   not what usually does. Draft in the cheapest model that reads a guide film.

`request.json` holds the settings for Seedance 2.5. Upload `clay.mp4` as the reference video, and the pictures in the order that it lists. The same three things
work with any model that takes a reference video.

## When a picture is back

A picture that is wrong makes a film that is wrong, so it is judged like a take.

1. `underpaint match <scene> <seconds> <picture> <folder>`. It says who is too large, too small, in the wrong place, missing or added. Open `match.png`: the plan above, the picture below.
2. **Let somebody judge it who has not read the script.** Start a fresh agent with nothing but the picture and `questions.md`. You know what was meant, and see it even where it is not. Compare its answers with the plan: who stands on which side,
   what they do, how many heads tall they are, and whether a film camera could have taken it.
3. When either fails, make it again. Repair one thing at a time, from the plan and not from the failed picture: a picture of a picture loses its texture each time.
4. **Never show the person a picture that failed as if it were finished.** After two tries that fail in the same way, stop, and say what fails and what you would change.

## When the takes are back

1. `underpaint review <scene> <video> <folder>` for each. It measures the length, the cuts, and the size and place of the people at every key moment. A cut that nobody planned may also be a body that jumps.
   Give `film.png` and `questions.md` to a fresh agent that has not read the script, before you form a view of your own.
2. **Watch the movement**, at least 8 frames of each second. A still cannot show that somebody moves like a puppet. Ask four things of each
   person: does the weight go from foot to foot, do the hands have something to do, does the reaction come after its cause, is somebody still for longer than a person would be?
3. Open `review.png`. The plan is above, the take is below. Answer each line of the list with yes or no. **Do not answer from memory: look at
   the frame.**
4. Look twice at what video models get wrong most: who stands on which side, how high the camera is, whose sleeve is in a close-up without faces, an arm
   held out for too long, which side of a letter is up, what is on the wall behind them after a cut, and a camera that moves when it should not.
5. Put every take in `takes/` beside the scene, as `<scene>-1.mp4`, and run `underpaint open <folder>`: the person sees each one in step with the plan.
   A note from the desk names the picture, the second and the place: "Take 1 at 8.01 s, 40% across, 30% down". Open that frame of the take before you answer.
6. Report the noes first, each with the shot and the second. Say what you did not check, sound included.

## Which repair

| What is wrong                                       | Repair                                                                                                  |
| --------------------------------------------------- | ------------------------------------------------------------------------------------------------------- |
| Good places, dull acting                            | The words, not the stage. Use `direct-the-acting`                                                       |
| Somebody is stiff, or jumps                         | `plain` in place of `jointed`. Then look for a word that is played to the letter                        |
| A run that looks like a loop, or a fall like a doll | `even-run` and `limp-fall` say where. A `glance`, a `stumble`, a corner, and a `roll` in place of `lie` |
| Somebody floats, or holds the pose of the solid     | A `blur` over them for those seconds, with where their feet are in `does`                               |
| People in the wrong places                          | `plain` in place of `empty`                                                                             |
| Something is left out                               | The clip is too full. Fewer things in the shot, or two clips                                            |
| One shot, the rest is good                          | Pack that shot alone and replace it                                                                     |
| People larger or smaller than planned               | `match` on every picture that went with the request, then `plain`, and a frame size in the words        |
| The same thing in every take                        | Change the scene: a simpler action, a closer camera, a longer shot                                      |
| The room changes at a cut                           | A `look` for the walls behind that shot, and an `image` of the place from its camera                    |
| A thing turns round or changes in a hand            | `front` and `back` for the thing, and a `change` in the picture                                         |
| The people are right, the place wrong               | `image` for the scene: words alone did not keep a fireplace in its place                                |

A fault that a rule could have caught belongs in `expect`, so that it is caught for free next time.
