---
name: pack-and-review
description: Hand a checked Underpaint scene to a video model, and judge the video that comes back against its plan. Use when a previs film is approved, when somebody wants the final video, or when a generated take has to be checked.
---

# Pack and review

## Before you pay

1. `underpaint check <scene>` has no errors, and the person has seen and approved the rich film.
2. **Look at the movement in the moving film**, 8 frames of each second, and not on the sheet. A still cannot show that somebody
   walks like a robot, and the video model copies how the clay moves.
3. `underpaint pack <scene> <folder> --blur`. Read `prompt.txt` from start to end. Every sentence has to be true of the clay film: open
   `clay.mp4` or a few of its frames, and compare.
4. Missing looks make a model invent. Add `look` with the clothes for each person, `look` for the place, `story` for each shot, and `image` where a finished
   picture exists.
5. Pictures keep the room and the faces the same in every shot. For the place, start from an empty `still` of your own scene, so that
   doors and fire stand where the scene has them.
6. Tell the person the price and the settings, and **wait for a yes**. Start with one short, cheap draft of the riskiest shots.

`request.json` holds the settings of the model. Upload `clay.mp4` as the reference video, and the pictures in the order that it lists.

## When the video is back

1. `underpaint review <scene> <video> <folder>`. It measures the length and the cuts.
2. Open `review.png`. The plan is above, the take is below. Answer each line of the printed list with yes or no. **Do not
   answer from memory or from the prompt: look at the frame.**
3. Look twice at what video models get wrong most: how high the camera is, who stands on which side, who holds the thing, whose sleeve is in a close-up without faces, hands that touch,
   and a camera that should turn round somebody.
4. Report the noes first, each with the shot and the second. Say what you did not check.

## Which repair

| What is wrong                         | Repair                                                                   |
| ------------------------------------- | ------------------------------------------------------------------------ |
| One shot, the rest is good            | Pack that shot alone and replace it                                      |
| The same thing in every take          | Change the scene: a simpler action, a closer camera, a longer shot       |
| The film looks like clay              | A stronger `look` and pictures of the people. `--blur` hides the bodies  |
| The people are right, the place wrong | `image` for the scene: words alone did not keep a fireplace in its place |

A fault that a rule could have caught belongs in `expect`, so that it is caught for free next time.
