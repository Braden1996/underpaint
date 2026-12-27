---
name: write-a-scene
description: Turn a story moment into an Underpaint scene with a stage, people, timed actions and a list of what must be true. Use when someone asks to block, stage, plan or previsualise a scene, or before writing shots for a video model.
---

# Write a scene

The result is one TypeScript file with no errors from `underpaint check`, that a director could read aloud. If the command is missing, tell
the person how to install it, and stop.

A scene has two halves. The **stage** says where everybody is and when. The grey film shows it, so it has to be exact. The **acting** says
how they play it. Only words carry it, so it has to be vivid. Never use one to do the work of the other.

## 1. Find the change

Write three lines before any code, and put the first one at the top of the file as a comment.

- **The change.** What is different at the end? "A man who said he was nobody's brother is found out, and lies." No change means no scene: ask
  what it is for.
- **What each person wants**, as a verb: to be left alone, to get rid of the letter. Two people who want the same thing have no scene.
- **The moment.** The one second in which it turns. That second gets the closest shot and the most acting.

## 2. Cut it down

Give each shot a job. One connected chain of actions can share a take. Check the chosen model's limits and split at a clean join if an event gets lost. Keep people in `cast`. In `direction` use `cast` with who and height, `fixed` with what and speed, `carry` with who, what, start, end and distance, `runThrough` with who and cause, `support` with who, on, start and end, `assist` with who, by and edge, and `onCamera` with who. Use only commitments the film needs. Describe every actor and fixed prop.

Write `expect` entries for planned reveals and required faces. Run `underpaint motion <scene> <new-folder> --preview` to test scripted contacts, locomotion and turning floors before choosing a camera. Inspect the candidate and run `underpaint improve <chosen-scene> <new-folder> --preview` on the whole scene before splitting it. Compare the proposed cameras with the original and preserve the authored performance.

## 3. Build the stage

`underpaint init <folder>` writes a finished example, `scene.ts`. Read it once, then replace it. Without Node or Bun, write JSON.

- Keep each thing in a `const`, and pass the thing and not its name. A wrong name is then an error in the editor.
- Say **relations and not numbers**: `beside(hearth, "front", 0.5)`, `walk(wren)`, `walk(table)`. They stop where a body would.
- The most important place is `[0, 0]`. Metres, `[east, north]`.
- Add only what somebody touches, hides behind, walks round, is lit by or is framed by. Five to ten things. Give each a `look`.
- **Few solids are no reason for a bare room.** Everything else stands in the `look` of the place: at least five things that one could touch, what is on the walls, the floor and the ceiling, what is worn, and where the light
  comes from. "A hotel corridor" gives an empty corridor. "Green damask over dark panelling, brass lamps, numbered doors, side tables with wilting flowers, a worn red runner" gives a hotel. `thin-place` counts. `underpaint look <scene>` scores light, materials, place and depth, and names what to settle first.
- Walls have a `look` too, by side: `room("tavern", …, { look: { north: "Ochre plaster", east: "Rough stone" } })`. Every shot is told what is behind it.
- When there is a finished picture of the place already, build the stage from it: the fire, the table and the door where the picture has them.
- In a movie with a `movie.ts`, take people, things and the place from its library: `actor("ada", { ...ada.as("shop"), … })`. Never describe them again.
- A fire needs its hearth and a door its wall, or the video model puts them where it likes.
- Real heights. People talk 1 to 1.5 m apart. A threat is closer and a stranger is farther. To touch or hand over: 0.6 to 0.9 m.

### Things that move by themselves

Read `moving.ts`. `keys` moves a thing, `part` puts one thing on another, and `beast` makes a wolf, a horse or a wyvern that runs.

- **Build a machine from the parts that move.** A compass is a case in a hand, a dial `on` the case, and gems `on` the dial. Turn the dial and the gems go round.
- **Name each cause.** `const press = cause("press", { at: ada.now, by: ada, of: dial, does: "Ada presses the dial" })`. The light, the camera and everybody who sees it take their seconds from `press.at`, and each comes a little later. A number that
  everything shares makes everything happen at once, and then people seem to know what is coming.
- Light comes after its cause. `shine: soft(time, TURN + 0.6, TURN + 0.9)` lights a gem when the turn has ended, and not before.
- Give a thing that comes in later a place far below the ground until then, and look at the frame before it comes.
- A film of several scenes: one file each, what they share (people, a room, a compass) in files beside them, and `underpaint animatic a.ts b.ts film.mp4`.

### What falls, swings, breaks or is pushed

Never animate a fall by hand. In our own film a stone door came down in two moves, because two keys stood where one weight belonged.

1. Write the event: `const kick = cause("kick", { at: blue.now, by: blue, of: wedge, push: [2, 1, 0.5], does: "Blue kicks the wedge out", answers: [red] })`.
2. Give a `body` to what answers: `body: { until: kick.id, joint: { kind: "rail", along: [0, 0, 1] } }`. No `moves`. Things of several parts: `asOne`.
3. Let people notice, and never before: `red.reacts(kick).dive(gap)`. First the thing moves, 0.2 s later the person, then the camera.
4. A close call goes into `expect`: `{ kind: "misses", what: "slab", who: "red" }`. The check finds the second for it.
5. `underpaint impacts scene.ts` tells what hit what, and when. Put sounds and cuts on those seconds.

Leave `bounce` alone. How a thing tumbles is for the video model. When it falls, where it lands and how heavy it is, is for you.

**Somebody who is hunted sprints**: `.go("sprint", door)`. `run` looks like a jog. Say what they do about the hunter: `.lookBack(wolf)`, a stumble, a turn to each other. The hunter comes nearer and falls back.

### What changes while the camera runs

A sentence such as "later she wears a gown" puts the gown on her in the first second, or from one frame to the next.

- Clothes: `red.at(4.2).wear({ look: "The same engineer in a long dark red gown", wears: { top: "#8c1424" } }, 1.2, "red silk runs down from the collar over the white suit, the hem last")`. Say where it starts, what
  moves over what, and where it ends. In JSON it is an entry in `outfits` of the person.
- The place: `scenery` of the scene, a list. The first has `start: 0, end: 0`. Each next one has the seconds in which it takes over, and `how`: through a door, round a corner, or before our eyes. The scene's own `look` then says
  only what is true of all of them.
- `keys` asks for a picture of the middle of each change. That one shows the model how it goes.
- One change at a time, with nobody in front of it.

## 4. Write each script

One chain for each person, in the order in which it happens. Use `direct-the-acting` for the words.

- Somebody starts, and the others answer. `wren.at(osric)` waits for Osric. `together(osric, wren)` waits for the last one, and returns the second.
- `.at(osric.now - 0.6)` overlaps. People do not take turns like chess players.
- `meanwhile` is for what goes on during something else: the listener, too.
- Somebody who sits from the start: `nora.already("sit", 9, bench)`. A scene does not have to begin with people who walk in.
- A thing that somebody reads or shows is held up: `hold(letter, { grip: "upright" })`. It stays up when it is given to somebody else. Without it, the
  thing hangs beside the leg, outside every close shot.
- A thing with two sides has a `front`: `held("letter", { front: "the red wax seal", back: "blank paper" })`. What hands do to it is a `change`, in the
  picture: `osric.change(letter, "breaks the seal and unfolds it", { look: "open, the seal broken" })`. Otherwise it turns round or opens by itself at a cut.
- **Show the cause of every line.** Point at what the speaker has seen or heard, in the picture, that makes them say it. In our own demo a man
  denied a letter that he had not opened, and the first viewer noticed.
- Do what bodies do at that height. A fire at the knee is warmed at in a crouch, within reach of the hands.
- Arrive first, then speak. A line is said to somebody: `look` at them before it, or away, and mean it.

## 5. Film it

Use `direct-the-shots`. End each shot on a moment of the story, `until: taken`, and the last one on `whole(osric.now)`.

## 6. Say what is heard

The person who judges the animatic hears it, with captions. The video model never does.

- One `bed` for the place, then only what the story needs: three to six sounds, each from its cause. `sound("coins land on the table", { start: osric.now, of: oak, like: ["coins"] })`.
- One `peak` in a scene at most. Two of them are none.
- Give a person who speaks a `voice` when the default one is wrong for them: `voice: { like: "george", pitch: 0.9 }`.
- You cannot hear it. Say so to the person, and ask them about the voices and the loudness.

## 7. Say what must be true

Write `expect` from the change in step 1 and not from what the scene already does: who holds the thing before and after, whose face is seen on
the line, who stands on the left. Three to six of them.

## 8. Check, read, look

1. `underpaint check scene.ts --json`. Settle every error, read every warning. `fix-findings` helps.
2. `underpaint prompt scene.ts`. **Read it aloud as an actor who gets it cold.** Do you know what to do with your hands? If not, neither does the model.
3. `underpaint sheet scene.ts sheet.png`, and open the picture.

## Good and bad

| Bad                                                    | Good                                                                            |
| ------------------------------------------------------ | ------------------------------------------------------------------------------- |
| `walk([0.1, 1.15])`, worked out by hand                | `walk(wren)`                                                                    |
| Five people who all start at second 0                  | One starts, and the others answer                                               |
| A lamp with keys for its fall                          | A lamp with a `body`, and a cause that sets it free                             |
| `story: "Osric is shocked by the letter"`              | `.act("turns the letter to the light and sees the seal, and the breath stops")` |
| Twenty props "for detail"                              | Eight that matter, and the detail in the `look` of the place                    |
| `look: "First a station, then a hotel"`                | `scenery`, with the seconds and the way from one to the other                   |
| An expectation copied from what the scene already does | One that would catch a broken story                                             |
