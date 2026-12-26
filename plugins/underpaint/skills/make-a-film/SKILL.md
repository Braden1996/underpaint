---
name: make-a-film
description: Take a film from an idea to finished takes with Underpaint, one step at a time, and settle on the free plan what would spoil a paid take. Use when somebody asks for a film, a trailer or a scene as finished video, or asks what to do next with an Underpaint folder.
---

# Make a film

**What is wrong in a take was nearly always there before anybody paid.** The room was bare in the words, nobody had decided how the clothes change, a picture showed another camera than the plan. The plan costs
nothing, a picture costs little, and a take costs a lot. So settle everything as early as it can be settled.

## The loop

```sh
underpaint next <folder>     # one step, why, what to run, which skill says how, and whether it costs money
```

Do that one step, and ask again. Do not skip one because you know how the film goes: you have not seen what the step would show.

- **It says that it costs money**: ask the service for the price of exactly this request, tell the person, and wait for a yes. A yes to a film is not a yes to its price.
- **It asks for a stranger**: start a fresh agent with only the files that it names. You know what was meant, so you see it even where it is not.
- **A command refuses**: change the scene, not the request. A word that you correct in `prompt.txt` is wrong again next time.
- **The person has seen a take**: write down what they said, in their words, with `underpaint record`. Then look for the cause and write that down too. `next` does not go on from a take that somebody turned down, and says what
  was wrong before you pay again. In a folder that is new to you, read `underpaint tries` first.
- **The person says yes to the plan**: write their words down, with `underpaint agree <scene> "..."`. It counts until people, cameras or times change.

## What you settle before the first picture

Answer these for the whole film, in the scene, while it is free. Each one has spoiled a paid take of ours.

| Ask                                                                 | Write it as                                                                                                         | What stops you                   |
| ------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------- | -------------------------------- |
| Does somebody change clothes, or the place turn into another?       | `red.wear({ look }, 1.2, "silk runs down from the collar")`, and `scenery` of the scene. Never a sentence in `look` | `changes-in-words`               |
| Can a viewer follow the change?                                     | One change at a time, each with most of a second and room for the camera to see it                                  | `changes-at-once`                |
| What is in the room, down to what stands on the side table?         | A `look` for every place: walls, floor, ceiling, furniture, what is worn or broken, where light comes from          | `thin-place`                     |
| What does each body do in each key frame, with feet, hands, weight? | An `act` for that second. "Runs" is a tidy jog                                                                      | `frames`, under "before you pay" |
| Which things must be there from shot to shot?                       | A `look` for the prop, so that words and pictures name it every time                                                | An empty box in `things.png`     |
| Is it one take?                                                     | At most one change of place and one hard action in a take. `next` splits a scene that is too full                   | `pack`, which names the takes    |

## What you never do

- Never write about blur, softness or the grey film in a request for a picture.
- Never paint from a painted picture that was painted from another one. Go back to the plan and the approved pictures: every round adds paint.
- Never send a picture that `match` or the stranger turned down. The film leaps to it, and leaps away again.
- Never repair a take by asking for "smoother". Find the second at which it is wrong, and the picture or the words that belong to it.
- Never tell the person that something looks good before you have opened it at its full size.

## The other skills

`find-the-look` and `fill-the-library` come first in a new film: how it is photographed, and who and what is in it. Then `write-a-scene`, `direct-the-acting`, `direct-the-shots` and `fix-findings` for the plan, `paint-key-frames` for the
pictures, `pack-and-review` for the takes, and `finish-the-film` for the film. `next` names the one that you need now.
