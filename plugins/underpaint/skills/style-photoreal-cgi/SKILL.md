---
name: style-photoreal-cgi
description: Optional look for a movie, like the big cinematics of games - photoreal computer graphics, rich light, every surface full of detail. Use only when the person asks for this look by name or picks it (photoreal CGI, game cinematic, hyper-realistic, "like a World of Warcraft trailer"). Never propose it for a movie that has another look or none.
---

# Style: photoreal CGI cinematic

The result is a `style` in `movie.ts` that asks for this look, scenes that are lit for it, and a library whose things have surfaces worth a close look.

**This is a choice and not a default.** If the person did not ask for it, stop and use `find-the-look`. How a frame is made, checked and paid for is the same as for every other look: this skill adds nothing to `paint-key-frames` and `pack-and-review`,
and takes nothing away.

**These words are a third version.** They come from looking at frames of one finished cinematic, and from 26 test frames with Seedream 5.5: a creature, a face, three wide sets and one shot of another story. The person who asked for the look approved the last six. No other image model has
tried them, and no video has been made from them. Prove them on one frame of your movie before you make ten.

## What makes the look

1. **One very large soft light, and small ones of the other temperature.** The large one comes from the front and one side, and falls full on the face. The small ones stand behind and draw an edge on hair, ears and shoulders. The face is brighter than what is behind it, and the shadows are open.
2. **Highlights are held back.** In nine frames that we measured, less than one point in 200 was near white. The deepest folds are almost black, and the rest of the shadow has detail.
3. **Natural colours, never grey.** Warm stands against cool, and one thing may be strong, such as a blue ring in a beard. The median saturation of seven daylight frames was between 0.20 and 0.32. Above 0.5 a picture shouts, and at 0.1 it looks washed out.
4. **One thing to look at.** A close shot has almost nothing behind it: a sky, a dark wall. The detail sits where the eye goes, and nowhere else.
5. **Everything has a past.** Lips are cracked, brass is dented, linen has dust in its weave, single hairs stand away from the head.
6. **Shapes may be larger than life, and materials never are.** An orc has tusks and the pores of a real skin.

## 1. The words for `movie.ts`

Offer these, let the person change them, and write down what they say.

```ts
style: {
  medium: "Feature film, real people and real materials, large-format cinema camera",
  light: "One very large, soft, cool light from the front and one side, full on the faces, brighter than what is behind them; small warm lamps behind edge hair and shoulders; open shadows",
  colour: "Natural colours, warm against cool, one strong colour at most",
  texture: "Worn surfaces with pores, single hairs and threads",
},
```

- **Name what is in the picture, and not how it was made.** "CGI", "render", "Unreal Engine" and "video game" name a tool. We ask for a photograph, because the frames that looked filmed were asked for in that way.
- **Turn the person's praise into facts.** Models learn little from it.

  | They say                      | It becomes                                                                      |
  | ----------------------------- | ------------------------------------------------------------------------------- |
  | "4K", "8K"                    | The size in the settings of the request, or an upscale at the end. Never a word |
  | "Great lighting"              | Where each light stands, how large it is, whether it is warm or cool            |
  | "Super detailed"              | Three things that happened to each surface, in the `look` of the library        |
  | "Hyper-realistic"             | `medium` and `texture` above, and people who are in the middle of something     |
  | "Like" a film, a game, a shot | What you see in that picture. Then ask which part of it they mean               |

- **Frames of somebody else's film are for looking at.** Describe them. Do not upload them to a model, or put them into the movie, unless the person says that they have the right to.
- **Leave `lens` out**, unless the person has a wish of their own. How near the camera is, and how plain the background, belongs to each shot. A style that asks for close-ups pulls a wide shot away from the plan, and the film jumps there.
  One that asks for a plain background empties the set of every wide shot.
- **Name no thing in the style.** It is said in every shot, so "dented metal" put a metal candlestick beside a face.
- **Keep it this short.** It goes into every request, and Seedream 5.5, for one, takes about 300 words. With a first version of 102 words, three of the six key frames of `examples/the-key` were over that.

## 2. Light every scene by its own lamps

The light above is a rule. A scene has a real sun, a window or a lamp, so say which. **A scene's `light` takes the place of the movie's**, so say the whole of it again:

```ts
{ file: "03-the-ridge.ts", style: { light: "One very large, soft, cool light from the front and the left, the open sky, full on the faces, brighter than the clouds; the low orange sun behind on the right edges hair, wool and fur; open shadows with detail" } }
```

- Four facts: where the main light stands, how large it is, what the second one touches, and what the shadow looks like.
- It has to fit the `setting` of the scene: no low sun under a closed sky of snow.
- Put the same lamps into the scene as `lights`. When the plan is lit from the left and the words say right, the model picks one.
- **Say that the face is brighter than what is behind it.** "Faces half in shadow" made them dark.
- **A small light can disappear.** Written as the second light of a station, a red alarm lamp nearly went out. "Pours strong red over the left wall, the nearest ribs and the floor" brought it back.
- **Give a bright sky or a door a tone:** "pale grey, not white", "heavy grey-violet clouds". Without that, a fifth of a snow scene was pure white.
- **An older frame brings its light along.** To change the light, give the model the plan and the faces, and leave the older frame out.
- One light alone, such as magic, fire or an alarm, may colour the whole frame. Keep it for the moment that earns it.
- "Dramatic", "moody" and "dark" give a black picture with a bright face. "Ordinary film lighting" gives a flat one.

## 3. Put the detail where it belongs

`texture` goes into every request, so it stays short and general. Beard hair in the style becomes a beard on everybody. **What belongs to one person or thing goes into its `look` in the library.**

| Material     | Say                                                                                        |
| ------------ | ------------------------------------------------------------------------------------------ |
| Skin         | Age, pores, sunburn, a healed cut and where it is, dirt in the lines, red rims of the eyes |
| Hair and fur | Length on each part, what is loose, what is wet or matted, how light comes through it      |
| Cloth        | The weave, where it is worn thin, what is spilled on it, how heavy it hangs                |
| Metal        | Which metal, where hands have polished it, dents, scratches, rust in the corners           |
| Stone, wood  | Chipped edges, what grows on it, old repairs, where feet have worn it                      |
| A creature   | A real animal for each part: the nose of a wolf, the skin of an elephant                   |

- Say what dirt looks like and where it lies. "Dust on the shoulders" came back as gold embroidery, and "white plaster dust in his hair" as plaster dust. Keep cracks for walls: with cracked plaster and a torn collar in one request, the coat cracked like the wall.
- Three facts for a lead, two for a prop that is held close, one for the rest. More is left out, and you do not choose which.
- **A wide shot needs a rich set, and this does more for the look than any word of style.** Cargo nets, open panels, cables and steam turned a bare corridor into a place. Put these things into the scene itself, near the camera, in the middle and far away, and name them in its words.
  If they are only in the words, each frame invents its own, and the frames do not fit together.
- **The surfaces show in close shots.** Plan the close shots that this look lives from. In a wide shot a face is about a hundred points high at 2k, so make wide key frames at 4k.
- No letters on stone or signs, unless the story needs them: they come back as nonsense.
- A close shot needs the opposite: turn the camera until there is something plain behind the face.

## 4. Judge the look

First everything in `paint-key-frames`. Then open the picture at full size, never small or on a sheet, and answer:

1. Can you say where the large light stands, and where the small one?
2. Cover the brightest spot. Is the face still easy to read?
3. Is there detail in the darkest corner, and in the brightest?
4. Is there a strong colour that nobody asked for?
5. Zoom in on skin, hair and cloth. Do you see pores, single hairs and threads, or strokes and wax?
6. Is anything as sharp and as busy as the thing you should look at?
7. Does each material shine in its own way: wet, oily, dry, polished?

| What is wrong                          | Change                                                                                            |
| -------------------------------------- | ------------------------------------------------------------------------------------------------- |
| Flat, like television                  | `light` of the scene: a side, a size, a second light of the other temperature                     |
| Black corners, one bright face         | Take out "dark" and "dramatic". Say what one sees in the shadow                                   |
| Faces too dark                         | The large light "full on the faces", from the front, and the faces "brighter than" what is behind |
| Like a painting                        | Start again from the plan and the first approved pictures. Never repair a picture by a redraw     |
| Like a game, or wax                    | Take tool words out. Two facts for the skin in the library, and a smaller second light            |
| Colours shout                          | The paint and cloth in the plan first, because the model copies them, then `colour`               |
| Grey, washed out                       | Name the warm light and what it touches. Take out "quiet" and "muted"                             |
| Everything is equally sharp and busy   | A plainer background in the shot. Take facts out of the library, and do not add any               |
| Good alone, and different side by side | Check that no scene has a `light` without its second light and its shadow                         |

When the person approves a frame, keep it as the picture of the style, with the words that made it: `pictures: [chosen("pictures/style.jpg", "frame", { made: { … } })]`. From then on the picture leads, and the words help.
