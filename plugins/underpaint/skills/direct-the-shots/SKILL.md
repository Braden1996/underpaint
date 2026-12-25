---
name: direct-the-shots
description: Choose and write the shots of an Underpaint scene - size, side, lens, move and cuts. Use when a scene file has people and actions but needs a shot list, or when its coverage feels flat or confusing.
---

# Direct the shots

Give every shot a job before you give it a camera.

1. **List what the viewer must learn, in order.** One line for each fact. Each line becomes at most one shot. Two to four shots in one clip.
2. **Pick the size by the fact.** Where are we: `establishing` or `wide`. What do they do: `full` or `medium full`. What do they
   say: `medium` or `medium close`. What do they feel: `close`. What matters in the story: `extreme close`.
   Somebody who acts fills at least a tenth of the height of the picture, or the model invents their face.
3. **Two people: use `between`.** It keeps the camera on one side of them, so they never swap places at a cut.

   ```ts
   const talk = between(osric, wren, "right");
   cut(
     talk.both({ id: "meets", until: taken, size: "medium full", lens: 35, operator: "steadicam" }),
     talk.over(osric, { id: "lies", until: whole(osric.now), size: "medium close", lens: 65 }),
   );
   ```

   In JSON, give every shot of the two a `toward`: the name of the other one. `side` then counts from the way to them.

4. **Cut on a moment and not on a number.** `until: taken` moves with the acting. Cut when the hand closes on the letter, when the eyes come up, or just
   before the answer.
5. **Pick the lens.** 28 to 35 shows the place. 50 is neutral. 85 to 100 isolates a face.
6. **Let the camera live in shots with a walk.** `steadicam` or `dolly` goes along. A held camera is for a face that says enough. Use `move` only for a reason: `push in`
   when something becomes clear, `pull out` when somebody is left alone.
   In a chase, `lead` runs ahead of them and `chase` runs behind, round every corner. Turn the way itself: a camera in a straight hall has nothing to find.
7. **A path only where no word fits**: the view of somebody's own eyes, a dive through a gate, a flight down a chain. `path: way(from, to, (time) => ({ eye, at }))`
   with `soft` for every start and stop. Keep `at` near one place of the picture when two scenes join, so that the viewer's eye does not jump. Slow down
   where there is something to see, and go fast between those places. Watch it in moving film: a path that is fine on the sheet can still jerk.
8. **Time it.** At least 2 seconds, or the acting has no room. A wide shot 3 to 5. The clip is a whole number of seconds.
9. **Show a face in every shot with two people**, or models swap their hands and sleeves. A hand-over is better as `medium full` over a shoulder than as a
   close-up of the letter: both faces, both hands, and nobody can be mistaken.
10. **Say what each shot must show.** One or two expectations each: `showsFace`, `sees`, `leftOf`, `cameraHeight`, `goes`.
11. **Check.** `underpaint check <file> --json`. When a finding names a camera, that camera was tried and works. Then
    `underpaint facts <file>`: is the camera as high as you meant, and is everybody where you think?
12. **Look.** `underpaint sheet <file> sheet.png`, then open the picture. Read it from top to bottom as if you had never seen
    the script. If two rows teach the same thing, remove one. If you cannot tell what a frame is about, change its size before anything else.
13. **Show.** `underpaint animatic <file> film.mp4`. **Watch it yourself first**, at 6 frames for each second: does anybody turn
    away, snap round, or lose what they hold? A sheet of three frames hid exactly that in our own demo. Give the person the film and the sheet, and say which shot you trust least.

`underpaint plan` shows where the cameras stand. In a room, take the wall behind the camera away with `without`.

When the person agrees with the film, use `pack-and-review`.
