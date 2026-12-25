---
name: finish-the-film
description: Make one finished film out of generated takes with Overpaint - joins, light, sound, one look, captions - and mend a bad piece instead of paying for a whole take. Use when the takes are there and somebody wants the film, or when takes put together look or sound like pieces.
---

# Finish the film

Takes come from a model one by one. Each has a light, a loudness and a grain of its own, and a viewer feels every change of them as a cheap film, even when no picture is bad. All of this is free: no model is asked.

## Steps

1. `underpaint next <scene>` says that every take was looked at. Do not finish a film around a take that a person has turned down.
2. Write a cut, `night.cut.ts`, as the [guide of Overpaint](https://github.com/Braden1996/underpaint/blob/main/packages/libraries/typescript/pure/overpaint/README.md#a-film-made-of-takes) shows. The takes in the order of the scenes, `goesOn: true` for each that was packed with `--after`, one recording as `sound` when somebody speaks, and no `look` yet.
3. `overpaint check night.cut.ts`. Settle it from the top: files, leaps, light, sound, words. It names the numbers for `light` and `louder`.
4. `overpaint joins night.cut.ts joins.png`, and look at it. Each row is one join, two pictures before it and two after. Ask of each row: is it the same person in the same clothes, are the same things in the room, does the movement go the same way? The check does not see any of these.
5. Now one `look` for the whole film. Little is enough: contrast up to 1.1, warmth up to 0.3, grain 0.15 to 0.3. Ask the person, because it is their taste.
6. `overpaint render night.cut.ts night.mp4`, and watch it from start to end with sound.
7. Captions, titles and letters are an overlay over that film. Take `cuts` and the seconds from the last line of the check.

## When a piece is bad

| What is wrong                                       | What to do                                                                                                                          |
| --------------------------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------- |
| The last or first pictures of a take                | Take less of it with `from` and `until`. This is free. A take that goes on from it has to be made again                             |
| One or two seconds in the middle                    | Have only that piece made again, from the picture before it to the picture after it, and put it in with `mend`. Say the price first |
| `leap` where a take goes on                         | It was not made from the last picture. Cut to another shot there, or make it again with `--after`                                   |
| `other-light` with numbers beyond about 0.8 to 1.25 | Numbers do not save it: bright places are lost already. Make the take again with the key frame of the place                         |
| Voices differ from take to take                     | One recording for the whole film as `sound`, with the takes softly `under` it                                                       |

Nobody has mended a paid take in this way yet. Say so when you offer it, and write down what came of it with `underpaint record`.
