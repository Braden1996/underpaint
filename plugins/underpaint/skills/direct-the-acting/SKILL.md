---
name: direct-the-acting
description: Write how people act in an Underpaint scene, so that a video model films living people and not stiff ones. Use when writing act, how or story, when people in a take look stiff, fake or like the grey film, or when underpaint check reports no-acting, only-a-feeling, literal-word or crowded-shot.
---

# Direct the acting

The grey film holds people in their places as plain solids. It shows no arms on purpose: a model that sees a stiff arm films a stiff arm. So
**everything a body does comes from your words.** What you do not write, nobody plays.

## The four parts of a good line

Take one thing that happens. Write what the **body** does, what **causes** it, how much **weight** it has, and what is **late**. Not all four each time. Two are
usually enough.

| Flat                | Directed                                                                    | What it uses            |
| ------------------- | --------------------------------------------------------------------------- | ----------------------- |
| looks at the letter | turns the letter to the firelight and sees the seal, and the breath stops   | cause, body             |
| walks to Wren       | `walk(wren).how("heavy on tired feet, wiping both palms on the apron")`     | weight, body            |
| turns round         | `look(wren).how("over one shoulder first, the rest of the body late")`      | late                    |
| says it nervously   | `say("I have no brother.").how("quietly, a little too fast")`               | sound of it             |
| says it to somebody | `say("Behind us!", { to: ada })`, and with a recording `file: "behind.mp3"` | both turn, the lips fit |
| is sad              | lets both shoulders sink a little, and folds the paper too small            | body                    |

## How to find the line

1. **Ask what they want, and what they hide.** Acting is what leaks out. A man who lies calmly has one thing that is not calm: a thumb, a
   swallow, a look held too long. Write that one thing.
2. **Give the hands a job.** Wiping, folding, holding a cup that is cold by now. Idle hands are what looks fake first.
3. **Let the cause come first.** Hears, then stops, then turns. A reaction before its cause looks like a puppet.
4. **Go small when the camera is close.** In a close-up: eyes, breath, jaw, throat, one finger. In a wide shot: where the weight is, and
   which way the body leans.
5. **Direct the listener.** `wren.meanwhile("lets both shoulders sink a little")`. A person who only waits looks like furniture.
6. **Leave something open.** "a moment too long" invites an actor. "for 0.8 seconds at 15 degrees" stops one.

## `act`, `how` or `story`

- `act("…")` for a thing that the stage does not know: wipes, swallows, stops chewing.
- `.how("…")` for how a thing on the stage is done. It belongs to the last thing in the chain.
- `story` on a shot for what belongs to nobody: rain on the window, the room goes quiet.

Do not write the same thing twice. A model that reads it twice plays it twice.

## How much

One main thing in each shot, with at most two small ones round it, and about a second for each. Three small true things are better than eight. The whole
prompt stays under 400 words, or 600 for Seedance 2.6. `underpaint prompt` counts them, and leaves out walks, lamps and looks when there are too many. It never leaves out what you wrote, so
what you write has to be worth its words.

## Somebody who runs for their life

A run that is told in one line comes back as a loop. Give every two to four seconds one thing that happens, with its cause:

- A look back: `mara.glance(wolf.trunk).how("because of the breath behind them; it costs half a step")`.
- A corner: a palm off the wall, a foot that slides out. Build the way with corners, and not as one straight hall.
- Something in the way: `stumble(...)`, a shoulder that clips a door frame.
- A way down that is a choice: `roll(...)`, `slide(...)`, `dive(...)`. **Never `lie` after a run**: it is a body that is let go, and a model films it flat on the back.
- An edge: `red.hang(ledge, 5, [0, 1])` and not somebody who is carried through the air beside it. Both hands hold, and one lets go only to take a hand. Whoever helps lies down for it, `blue.pose("prone", 5, ledge)`,
  with the hips on the floor, and `blue.grip(red, "left", 3)` holds one wrist from the catch to the top. Film the drop, the hold and the haul as three shots, and let nobody change hands at a cut.
- The block in the guide only says where a slide is, so the words carry all of it. Say the speed first, then the feet, then how far back they lean, then how they get up:
  `slide(...).how("still at full speed, grit and water spraying off the boots, the coat dragging behind")`. Our first paid slide said "drops onto one hip, lower leg folded under, one hand on the
  floor, chest and head up", and came back as exactly that: a crouch on one knee. Leave out what a crouch has too.
  Give it at least 1.3 seconds and 5 metres, and let the camera stand still, so that they cross the picture. A camera that goes along hides the speed.
- A moment that no solid can show, such as a room that turns over or a wall that bursts: `blur([mara, tom], 4.8, 6.8, "they run upright along the wall, boots on the panelling")` in `blurs`. Then one
  for the things that fall, and `blur("all", …, { amount: 0.4 })` for its worst half second. Leave the moments before and after sharp, because they keep the place.
  Shape and blur are two settings: `guide: [shows(mara, { shape: "box", blur: 0.3, shot: "leap" })]`, with `box`, `blob` or `body`. Leave both to Underpaint unless a person asks, or a take went wrong there.
  Underpaint softens fast moves, tipped bodies and close-ups by itself, and `hard-moment` asks for the words that are missing there. It cannot read an `act`, so a trip that only the words tell needs a `stumble`, or a blur of your own.
- What happens to the place is an event of the shot: `events: [{ time: 10.2, what: "The door hits the floor, and dust bursts out from under it" }]`.

**A key frame needs an `act` for its own second.** A picture shows one instant, and "runs" gives it a tidy jog. `frames` names each body that nobody has told what to do. Say which foot has hold, what the arms do, and what pulls
or pushes: `red.at(5).meanwhile("loses the floor, stumbles onto the wall with both hands, finds hold with one boot on a door frame", 1.4)`.

Two runners never do the same thing in the same second. [`examples/under-the-door.ts`](../../../../examples/under-the-door.ts) has all of it.

## Words that go wrong

A video model takes a word at its word. In our own takes, "outstretched hand" gave an arm like a plank for two seconds.

- Not a feeling alone: "sad", "nervous", "shocked". Write what it does to the body.
- Not "frozen", "motionless" or "outstretched". Write what stops, and what still moves.
- Not what you fear: "not robotic", "no stiff arms". A model reads "robotic" and "stiff".
- Not a comparison that can be filmed: "drops like a sack" may bring a sack.
- No camera words in an `act`. The shot has them.

## Check it on your own body

Do it, now, in your head, in the time that you gave it. Where did you run out of time? Which hand held the letter while you wiped your palms? The
model has the same two hands.

Then `underpaint prompt scene.ts`, and read only the sentences about one person, from the first shot to the last. That is the part that you
wrote for the actor. Would somebody want to play it?
