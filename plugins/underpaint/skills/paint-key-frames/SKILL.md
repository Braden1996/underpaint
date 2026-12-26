---
name: paint-key-frames
description: Turn the key frames of an Underpaint scene into finished pictures that pass as frames of the movie and not as concept art. Use when a scene needs start frames or reference frames for a video model, or when pictures look posed, painted or too perfect.
---

# Paint key frames

The result is a few pictures that somebody could have cut out of the finished movie. **Concept art explains a world. A frame of a movie is already in it.** It is 1/24 of a second out of something that goes on, and
that is what most generated pictures miss.

This is true for every medium. A frame of a puppet movie or a drawn one is still a frame. This skill says nothing about style: that is in `movie.ts`, and `find-the-look` asks for it.

## 1. Before you begin

- `underpaint check` has no errors, and the person has approved the animatic. `frames` refuses a scene with a change that is only words, or a place that is nearly empty.
- Everybody in the shot has an approved `face` and `whole`, and the place its `place`. Use `fill-the-library` for what is missing.
- `underpaint keys <scene>` says which frames are worth a picture, and why. Three to six for one clip, and none that it marks as only for the reader.
- A change of clothes or place has a picture of its middle among them. Without it the model invents the change, and it comes as a cut.
- Tell the person the price of all of them, and of the takes after them, and **wait for one yes**.

## 2. Paint them side by side

`underpaint next <scene>` lists every key frame that can be painted now. **Send all of them in one call, and do not paint one to see how it goes.** There are at most a few rounds:

1. **The frames that show something first**: a place, or somebody in new clothes, that has no approved picture. An image model that gets none makes one up, and two frames would make up two.
2. **All others**, as soon as those are good. The request of each names the frame that it needs, and says what to take from it: the place, or the clothes of Red. You add nothing.

With an approved picture of every place and costume there is one round. That is worth a few pictures in the library, and they serve the next scene as well.

When pictures are back, save each as `painted.png` in its folder and run `underpaint prepare <scene>` once: it measures all of them together. Then `next` lists, in one go, what to paint again, what a stranger has to see, and what can go on.
Give each stranger one picture, and ask all strangers at the same time.

## 3. What goes into the request

`underpaint prepare <scene>` writes it, in `work/<scene>/frames`: one folder for each frame that `keys` finds worth a picture, for each second at which two takes join, and for those you name with `--at 0.3,5`. `--image-model` takes one of the image models of `underpaint models`. In each folder:

- **`plan.png`**: the camera, and where everybody stands. Whoever runs, falls or hits is a soft shape in a sharp room, because an image model copies a stiff body. In one frame, tried with two models, that gave a real struggle for balance.
  For a gesture that has to be exact, take `--plan sharp`.
- **The approved pictures** of whoever is in the frame, and of the place, and the finished frame of a place or a costume that has none. The words say what each one is for.
- **`prompt.txt`**: the style of `movie.ts` unchanged, the place, and for each person where they are, how large, which way they face and what they are in the middle of.
- **`request.json`**: the settings, and the pictures in their order.

**Read `prompt.txt` as somebody who sees only this one frame**, and correct what is wrong **in the scene**, so that it stays right:

1. What was half a second ago, and what does each body do with its weight? `prepare` says "before you pay" where nothing tells it. Write an `act` for that second in the
   scene, and run it again. The words then go into the video request as well.
2. Which lamp is the main light, on which side is it, and where do the shadows fall? Some models light a place evenly when nobody says.

A picture that was painted from a painted one, twice over, looks painted. So a repair always goes back to the plan, the approved pictures and the one frame that the request names.

Then read your request once more and take out everything that asks for a poster: "epic", "stunning", "masterpiece", "highly detailed", "concept art", "character design", "dramatic pose".

**Never write about blur**: no "motion blur", no "shutter", nothing from `blurs`. Blur belongs in the guide video, where it leaves the video model room to move. In a picture it comes out as brush strokes. Show
movement by the moment you choose, by weight, and by cloth, hair and dust on their way.

## 4. Is it a frame of a movie?

**First measure it.** `underpaint prepare` does it for all of them, and `underpaint match <scene> <second> <picture> <folder>` for one. It says who is too large, too small, in the wrong place, missing or added, and whether **the camera** is where the plan has it. A video model lands on every key frame and holds it: a picture with
another camera, however beautiful, becomes a leap in the film. Four leaps in one take of ours came from such pictures. Open `match.png`: the plan above, the picture below.

**Then let somebody judge it who has not read the script.** Start a fresh agent with nothing but `things.png` and `questions.md`, and save what it says as `answers.md` in the folder. You know what was meant, and see it even where it is not. Compare its answers with the plan: who is on
which side, what they do, how many heads tall they are, whether a film camera could have taken it, and what is in each numbered box. In an empty box a thing of the plan is missing.

Then open the picture yourself and answer each with yes or no. **One no is enough to throw it away**, and so is a picture that `match` or the stranger sends back. Never show the person such a picture as if it were finished.

1. Could the next frame be 1/24 of a second later, or is everybody posing?
2. Is something under way, and can you tell what came just before?
3. Is there one thing to look at, while the rest may be dark, plain, out of focus or cut off?
4. Can you point to where the light comes from, and is there a side that it does not reach?
5. Is the camera where a camera would stand for this shot, and not where one sees the most?
6. Do feet, hands and things have weight, and do they touch what they touch?
7. Would it cut with the frame before it: the same face, the same clothes, the same light?

Then look at `match.png` once more: `match` does not know who is who. The right person on each side, and the same door behind them?

These questions find what is wrong. They do not say that the picture is good. The person does, so show it.

## 5. Repair the cause

| What is wrong                                | Repair                                                                                                              |
| -------------------------------------------- | ------------------------------------------------------------------------------------------------------------------- |
| Everybody poses for the camera               | Say what they are in the middle of, and where they look. Nobody looks into the lens                                 |
| It looks like a painting or an advertisement | Take adjectives out. Check that `medium` is in the request, word for word                                           |
| Everything is sharp, lit and in the picture  | Say which one thing the lens is on, and what is in the dark or cut off by the edge                                  |
| Everything is clean and new                  | Say who used it, and for how long. This belongs in the `look` of the library                                        |
| A face has changed                           | Go back to the approved `face`. Never repair from the wrong picture                                                 |
| People stand elsewhere than in the grey      | The grey frame goes first. Take out words that say another place                                                    |
| `match` says that people are too large       | The plan goes first, no picture of a face alone, and each one's share of the height in words                        |
| `match` says that the camera is elsewhere    | The plan goes first, and "the camera, the lens and the horizon of image 1" in the words. If it stays, another model |
| A box is empty                               | A `look` for that prop, so that the words name it, or its picture beside the plan                                   |
| Two frames do not cut together               | Make the second one from the first, for the light and the clothes, and from the library for faces                   |

After three tries with the same fault, stop paying. Say what is wrong, and ask.

## 6. Hand it over

A picture of the empty place from the camera of a shot goes to that shot as its `image`. Keep a finished frame of the scene in the `pictures` of its `setting`, as `"frame"`: the Library shows it there.
The takes get every finished one, each with its second, and a take is on the list of `next` as soon as its own pictures are good. A picture that does not match, or that no stranger has seen, holds it back. When a person
takes one as it is, save their words in its folder as `accepted.md`. The library says who people are, and the frame says how the place, the light and the clothes look together. Then go on with `pack-and-review`.
