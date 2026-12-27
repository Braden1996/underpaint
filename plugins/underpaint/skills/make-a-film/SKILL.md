---
name: make-a-film
description: Take a film from an idea to finished takes with Underpaint: settle on the free plan what would spoil a paid take, and then make pictures and takes side by side. Use when somebody asks for a film, a trailer or a scene as finished video, or asks what to do next with an Underpaint folder.
---

# Make a film

**What is wrong in a take was nearly always there before anybody paid.** The room was bare in the words, nobody had decided how the clothes change, a picture showed another camera than the plan. The plan costs
nothing, a picture costs little, and a take costs a lot. So settle everything as early as it can be settled.

## The loop

Start from the moment that changes the story. Block the whole exchange as cast, props, causes and shots.
Use `direction` to lock scale, handoffs, support and visible speech. Use `expect` to lock what the camera must show.
Try sharp boxes for fast action and heads for dialogue. Direct gaze, contact, effort, release and reaction in the script.
Before painting a view, run `underpaint optimize <scene> <new-folder> --preview` to search performance and camera paths together. Review the original and proposed movement in `index.html`. For individual repairs use `motion` for contacts or `improve` for framing. Review the cuts and remaining risks. Keep the original or check and pack the proposed `candidate.scene.json` with the same guide. Approval does not travel with edits.
Bind approved looks and recordings to their owners. Run `check`, inspect the packed guide with `pulse --clay` after the scene name,
and read the actual request. Repair the scene. With an approved budget, probe the risky transition on the cheaper compatible model.
Compare timing with `pulse`, then use `review` for the frames. Ask about taste and tone. Record only the person's own verdict.

```sh
underpaint next <folder>       # everything that can be done now: why, what to run, which skill says how, and what costs money
underpaint prepare <folder>    # makes all that is free, in one go. `next` says when
```

Do **everything** that `next` lists, at the same time, and ask again. Do not skip a step because you know how the film goes: you have not seen what the step would show.

- **It says that it costs money**: ask the service for the price of exactly this request, tell the person, and wait for a yes. A yes to a film is not a yes to its price.
- **It asks for a stranger**: start a fresh agent with only the files that it names. You know what was meant, so you see it even where it is not.
- **A command refuses**: change the scene, not the request. A word that you correct in `prompt.txt` is wrong again next time.
- **The person has seen a take**: write down what they said, in their words, with `underpaint record`. Then look for the cause and write that down too. `next` does not go on from a take that somebody turned down, and says what
  was wrong before you pay again. In a folder that is new to you, read `underpaint tries` first.
- **The person says yes to the plan**: write their words down, with `underpaint agree <scene> "..."`. It counts until people, cameras or times change.

## Save the time, not the care

A film of 26 seconds once took us 51 minutes. The takes were 19 of them, made one after the other, and another 17 went into reading, thinking and checking between them. Side by side they take about as long as the slowest:

- **You do not work out the order. `next` does.** It reads from the scene who wears what, and where. Two frames with the same new costume need one to go first. Two frames with nothing in common do not. Whatever is on its list waits for nothing else on it.
- **Send all of a step in one call.** Most services take many requests at once. Then ten pictures take about as long as one, and so do five takes.
- **Give places and costumes an approved picture before the key frames.** Then no key frame waits for another, and all are painted in one round.
- **Ask for one price.** `prepare` says how many pictures and how many seconds of film there will be. Add a few of each for repairs, name the sum, and ask once. Ask again only when it would cost more.
- **Upload every file once.** `work/upload.json` lists them. Send them together, then `underpaint uploaded <folder> <file>=<name> ...` writes the names that the service gave into every request. A picture that the service has painted is there
  already: its name there is enough.
- **Send `request.json` as it is.** Do not copy its words by hand, and do not write your own. If the service can read a request from a file, let it. If a word is wrong, change the scene, and `prepare` again: it makes only what has changed.
- **Do not wait where you can look.** While takes are being made, let strangers judge the pictures that came back. While strangers read, prepare the cut.

What has to wait: a yes from the person before money, a key frame that shows a place or a costume for the first time, and a take whose own pictures are not all good. Nothing else.

## What you settle before the first picture

Answer these for the whole film, in the scene, while it is free. Each one has spoiled a paid take of ours.

| Ask                                                                 | Write it as                                                                                                                       | What stops you                    |
| ------------------------------------------------------------------- | --------------------------------------------------------------------------------------------------------------------------------- | --------------------------------- |
| Does somebody change clothes, or the place turn into another?       | `red.wear({ look }, 1.2, "silk runs down from the collar")`, and `scenery` of the scene. Never a sentence in `look`               | `changes-in-words`                |
| Can a viewer follow the change?                                     | One change at a time, each with most of a second and room for the camera to see it                                                | `changes-at-once`                 |
| What is in the room, down to what stands on the side table?         | A `look` for every place: walls, floor, ceiling, furniture, what is worn or broken, where light comes from                        | `thin-place`                      |
| What does each body do in each key frame, with feet, hands, weight? | An `act` for that second. "Runs" is a tidy jog                                                                                    | `frames`, under "before you pay"  |
| Which things must be there from shot to shot?                       | A `look` for the prop, so that words and pictures name it every time                                                              | An empty box in `things.png`      |
| Is it one take?                                                     | Keep connected actions together if the model fits them. Split when an event is lost or the place changes make the action unclear. | `prepare`, then inspect the joins |
| Does "down" turn for somebody?                                      | The camera rolls with their floor, from ahead or behind                                                                           | `seems-to-float`                  |

## What you never do

- Never write about blur, softness or the grey film in a request for a picture.
- Never paint from a painted picture that was painted from another one. Go back to the plan and the approved pictures: every round adds paint.
- Never send a picture that `match` or the stranger turned down. The film leaps to it, and leaps away again.
- Never repair a take by asking for "smoother". Find the second at which it is wrong, and the picture or the words that belong to it.
- Never tell the person that something looks good before you have opened it at its full size.

## The other skills

`find-the-look` and `fill-the-library` come first in a new film: how it is photographed, and who and what is in it. Then `write-a-scene`, `direct-the-acting`, `direct-the-shots` and `fix-findings` for the plan, `paint-key-frames` for the
pictures, `pack-and-review` for the takes, and `finish-the-film` for the film. `next` names the ones that you need now.
