---
name: finish-the-film
description: Make one finished film out of generated takes - joins, light, sound, one look, captions - and mend a bad piece instead of paying for a whole take. Use when the takes are there and somebody wants the film, or when takes put together look or sound like pieces.
---

# Finish the film

Takes come from a model one by one. Each has a light, a loudness and a grain of its own, and a viewer feels every change of them as a cheap film, even when no picture is bad. All of this is free: no model is asked.

## Steps

1. `underpaint next <scene>` says that every take was looked at. Do not finish a film around a take that a person has turned down.
2. Write a cut, `night.cut.ts`, as the [guide of the cut](https://github.com/Braden1996/underpaint/blob/main/packages/libraries/typescript/pure/cut/README.md) shows. The takes in the order of the scenes, `goesOn: true` for each that begins on the picture that the one before ends on, the [sound of the whole film](../make-the-sound/SKILL.md) as `sound`, and no `look` yet.
3. `underpaint-cut check night.cut.ts`. Settle it from the top: files, leaps, light, sound, words. It names the numbers for `light` and `louder`.
4. `underpaint-cut joins night.cut.ts joins.png`, and look at it. Each row is one join, two pictures before it and two after. Ask of each row: is it the same person in the same clothes, are the same things in the room, does the movement go the same way? The check does not see any of these.
5. Now one `look` for the whole film. Little is enough: contrast up to 1.1, warmth up to 0.3, grain 0.15 to 0.3. Ask the person, because it is their taste.
6. Real sounds and music, if the film still has none: the skill find-the-sound. The credits that it prints belong in the film or under it.
7. `underpaint-cut render night.cut.ts night.mp4`, and watch it from start to end with sound.
8. Captions, titles and letters are an overlay of Overpaint over that film. Take `cuts` and the seconds from the last line of the check.

## When a piece is bad

| What is wrong                                       | What to do                                                                                                                                                                                                                                                                                                             |
| --------------------------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| The last or first pictures of a take                | Take less of it with `from` and `until`. This is free. A take that goes on from it has to be made again                                                                                                                                                                                                                |
| One or two seconds in the middle                    | Have only that piece made again, from the picture before it to the picture after it, and put it in with `mend`. Say the price first                                                                                                                                                                                    |
| `leap` where a take goes on                         | One of the two missed the picture that they share. `underpaint pack ... --after <the take before>` begins on the frame that is there, or cut to another shot                                                                                                                                                           |
| A small bump where a take goes on                   | Seedance 2.6 gives its first picture back a little stretched, about 1.5% wider and 3% taller, and a little lighter or darker. Fit the first frame to the shared picture, for example with OpenCV's `findTransformECC`, and let that and the light fade out over 30 frames. It is free, and it settled six joins of six |
| Doubled frames, often the 13th                      | Leave them out: end the clip before the frame, and begin another one of the same take after it                                                                                                                                                                                                                         |
| `other-light` with numbers beyond about 0.8 to 1.25 | Numbers do not save it: bright places are lost already. Make the take again with the key frame of the place                                                                                                                                                                                                            |
| Voices differ from take to take                     | One [soundtrack](../make-the-sound/SKILL.md) for the whole film as `sound`, without `under`: takes bring music with them                                                                                                                                                                                               |

Nobody has mended a paid take in this way yet. Say so when you offer it, and write down what came of it with `underpaint record`.
