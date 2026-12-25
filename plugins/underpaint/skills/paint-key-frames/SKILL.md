---
name: paint-key-frames
description: Turn the key frames of an Underpaint scene into finished pictures that pass as frames of the movie and not as concept art. Use when a scene needs start frames or reference frames for a video model, or when pictures look posed, painted or too perfect.
---

# Paint key frames

The result is a few pictures that somebody could have cut out of the finished movie. **Concept art explains a world. A frame of a movie is already in it.** It is 1/24 of a second out of something that goes on, and
that is what most generated pictures miss.

This is true for every medium. A frame of a puppet movie or a drawn one is still a frame. This skill says nothing about style: that is in `movie.ts`, and `find-the-look` asks for it.

## 1. Before you begin

- `underpaint check` has no errors, and the person has approved the animatic.
- Everybody in the shot has an approved `face` and `whole`, and the place its `place`. Use `fill-the-library` for what is missing.
- `underpaint keys <scene>` says which frames are worth a picture, and why. Three to six for one clip, and none that it marks as only for the reader.
- Tell the person the price and **wait for a yes**.

## 2. What goes into the request

1. **The grey frame**: `underpaint still <scene> <second> frame.png`. It gives the camera, and where everybody stands. Say that it gives nothing else.
2. **The approved pictures** of whoever is in the frame, and of the place. Say what each one is for: "image 2 is the face of Ada".
3. **The moment, in words.** What was half a second ago, what is under way now, and what each body does with its weight. Take it from `act` and `how`. Read `underpaint facts` for who is where.
4. **The style**, pasted unchanged from `movie.ts`, and then the setting of this scene. Do not improve the words.

Then read your request once more and take out everything that asks for a poster: "epic", "stunning", "masterpiece", "highly detailed", "concept art", "character design", "dramatic pose".

**Never write about blur**: no "motion blur", no "shutter", nothing from `blurs`. Blur belongs in the guide video, where it leaves the video model room to move. In a picture it comes out as brush strokes. Show
movement by the moment you choose, by weight, and by cloth, hair and dust on their way.

## 3. Is it a frame of a movie?

**First measure it**: `underpaint match <scene> <second> <picture> <folder>`. It says who is too large, too small, in the wrong place, missing or added. Open `match.png`: the plan above, the picture below.

**Then let somebody judge it who has not read the script.** Start a fresh agent with nothing but the picture and `questions.md`. You know what was meant, and see it even where it is not. Compare its answers with the plan: who is on
which side, what they do, how many heads tall they are, and whether a film camera could have taken it.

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

## 4. Repair the cause

| What is wrong                                | Repair                                                                                             |
| -------------------------------------------- | -------------------------------------------------------------------------------------------------- |
| Everybody poses for the camera               | Say what they are in the middle of, and where they look. Nobody looks into the lens                |
| It looks like a painting or an advertisement | Take adjectives out. Check that `medium` is in the request, word for word                          |
| Everything is sharp, lit and in the picture  | Say which one thing the lens is on, and what is in the dark or cut off by the edge                 |
| Everything is clean and new                  | Say who used it, and for how long. This belongs in the `look` of the library                       |
| A face has changed                           | Go back to the approved `face`. Never repair from the wrong picture                                |
| People stand elsewhere than in the grey      | The grey frame goes first. Take out words that say another place                                   |
| `match` says that people are too large       | The grey frame goes first, no picture of a face alone, and each one's share of the height in words |
| Two frames do not cut together               | Make the second one from the first, for the light and the clothes, and from the library for faces  |

After three tries with the same fault, stop paying. Say what is wrong, and ask.

## 5. Hand it over

A picture of the empty place from the camera of a shot goes to that shot as its `image`. Keep a finished frame of the scene in the `pictures` of its `setting`, as `"frame"`: the Library shows it there.
Upload it beside the pictures that `request.json` lists. The library says who people are, and the frame says how the place, the light and the clothes look together. Then go on with `pack-and-review`.
