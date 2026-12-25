---
name: find-the-look
description: Help somebody say how their movie is photographed, and where and when its scenes happen, in movie.ts. Use when a movie has no style yet, when pictures of one movie do not look like one movie, or before the first picture is made.
---

# Find the look

The result is a `style` and the `setting` of each sequence in `movie.ts`, in the words of the person whose movie it is.

**You ask. They decide.** Underpaint serves every kind of movie: live action, puppets, drawings, a silent comedy, a war. Never propose a style, never lean towards one,
and never fill an empty field with your taste. A question may not carry its answer: "Where does the light come from?" and not "Moody light from the side?"

## 1. Collect what they have already said

Read the script, the brief and the messages. Look at every picture that they gave you, and say what you see in it: where the light comes from, how near the camera is,
which colours there are. Ask whether that is what they like about it. A picture is liked for one thing and has twenty.

**When they name a look themselves**, such as "photoreal, like a game cinematic", see whether one of the optional `style-` skills is about it. It has starting words for the fields below, and the person still decides on each. When they name none,
do not mention these skills.

## 2. Ask what is missing

One question at a time, and only about what changes the pictures.

| Field     | Ask                                                                                      |
| --------- | ---------------------------------------------------------------------------------------- |
| `medium`  | What is this movie made of? Which camera and film, which puppets, which kind of drawing? |
| `lens`    | How close does the camera come to people, and does it stand, glide or shake?             |
| `light`   | Where does the light come from in this world, and how dark may it get?                   |
| `colour`  | Which few colours are there, and where do they sit?                                      |
| `texture` | What do skin, cloth and walls look like from close by? Is there grain?                   |
| `avoid`   | What must never be seen?                                                                 |

"I do not know" is an answer. Leave the field out, and ask again when the first picture is there: it is easier to say what is wrong than what is right.

## 3. Write it once

```ts
export default movie({
  title: "The key",
  style: { medium: "…", light: "…" },
  library: [ada, finn, shop],
  sequences: [sequence("the-farewell", { setting: { hour: "…", weather: "…", sky: "…" }, scenes: ["01-shop.ts"] })],
});
```

- **Facts that a crew could work from.** "One window at the left, nothing else" can be built. "Beautiful", "cinematic", "epic" and "highly detailed" cannot, and they pull a model
  towards posters.
- No names of living artists and no names of other movies, unless the person asks for them. Say what is in the picture that they mean.
- The words go into every request exactly as they stand. So change them here, and never in one request: other words are another look.
- **`setting`** is where and when: place, hour, weather, sky. A sequence says it for its scenes. A scene says only what is different: `{ file: "02-street.ts", setting: { weather: "…" } }`.
- A scene may break the style on purpose, such as a dream or a memory. Then it says only the fields that it breaks, as `style`. Ask whether it is on purpose.

## 4. Prove it

Say the price and wait for a yes. Then make one frame of one real shot, with `paint-key-frames`, and no mood board. Ask what is wrong with it. Change the words in `movie.ts`,
and make the same frame again. When they say yes, keep it: `pictures: [chosen("pictures/style.jpg", "frame")]`.

`underpaint open <folder>` shows the style and every setting at the top of the Library.
