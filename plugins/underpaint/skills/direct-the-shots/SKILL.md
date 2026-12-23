---
name: direct-the-shots
description: Choose and write the shots of an Underpaint scene - size, side, lens, move and cuts. Use when a scene file has people and actions but needs a shot list, or when its coverage feels flat or confusing.
---

# Direct the shots

Give every shot a job before you give it a camera.

1. **List what the viewer must learn, in order.** One line for each fact. Each line becomes at most one shot.
2. **Pick the size by the fact.** Where are we: `establishing` or `wide`. What do they do: `full` or `medium full`. What do they
   say: `medium` or `medium close`. What do they feel: `close`. What matters in the story: `extreme close`.
3. **Pick a side and keep it.** Draw a line between the two people. Stay on one side of it. For reverse shots, `front left`
   on one person means `front right` on the other.
4. **Pick the lens.** 28 to 35 shows the place. 50 is neutral. 85 to 100 isolates a face.
5. **Move the camera only for a reason.** `push in` when something becomes clear. `pull out` when somebody is left alone.
   With no reason, leave `move` empty.
6. **Time it.** Start each shot at the last one's `from` + `seconds`. A face needs 2 seconds to be read, a wide shot 3 to 5.
   Most video models make 5 to 15 seconds in one go, so keep shots inside that.
7. **Say what each shot must show.** Add one or two expectations for each: `showsFace`, `sees`, `leftOf`, `cameraHeight`, `goes`. Then write
   `story`: what happens and what is felt, for the video model.
8. **Check.** `underpaint check <file> --json`. When a finding names a camera, that camera was tried and works. Then
   `underpaint facts <file>`: is the camera as high as you meant, and is everybody where you think?
9. **Look.** `underpaint sheet <file> sheet.png`, then open the picture. Read it from top to bottom as if you had never seen
   the script. If two rows in a row teach the same thing, remove one. If you cannot tell what a frame is about, change its
   size before anything else.
10. **Show.** `underpaint film <file> film.mp4`. Give the person the film and the sheet, and say which shot you trust least.

A camera on a `tripod` does not walk with a person. Use `dolly` or `steadicam` for that, and `underpaint plan` to see where
the cameras stand. In a room, take the wall behind the camera away with `without`.

When the person agrees with the film, use `pack-and-review`.
