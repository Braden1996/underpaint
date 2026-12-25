# Style skills

The skills of Underpaint never lead on art style. A **style skill** is for somebody who already knows what they want, and asks for it: "make it look like a game cinematic". It is optional, and nothing else needs it.

| Skill                                                                              | Look                                                                           | Proven by                                              |
| ---------------------------------------------------------------------------------- | ------------------------------------------------------------------------------ | ------------------------------------------------------ |
| [`style-photoreal-cgi`](../plugins/underpaint/skills/style-photoreal-cgi/SKILL.md) | Photoreal computer graphics, like the big cinematics of games, with rich light | 26 test frames, one image model. The last six approved |

## How it fits

A style skill ends in data: the `style` of `movie.ts`, the `light` of scenes and the `look` of the library. Every request takes its words from there, so no command and no other skill knows which style it is.
The core skills keep everything that is true for every movie: what a frame is, the camera, continuity, prices, repairs. When a style skill and a core skill say different things, the core skill wins.

## Add one

Make `plugins/underpaint/skills/style-<name>/SKILL.md`, and add a line to the table above.

1. **The description says when not to use it.** It names the words that people use for the look, and ends with "Never propose it".
2. **What makes the look**: five or six facts that somebody can check in a frame. Look at many finished frames first. Say what you see, and not what you feel.
3. **The words for `movie.ts`**, at most 60 together, because they go into every request and an image model reads about 300. Try them on [the key](../examples/the-key/movie.ts) and count. Never blur, focus or how near the camera is: that belongs to the guide film and the shots.
4. **Light**: how a scene says its own lamps in this look.
5. **What goes into the library**: which facts about people, things and sets this look needs.
6. **Judge the look**: questions with yes or no, only about the look, and what to change for each no.
7. **What it is based on.** Say how many frames, and whether a person approved one. Move the skill from "nothing yet" when that happens, with the picture.

No names of living artists or studios in the words for a model, and no frames of other people's films in this repository.
