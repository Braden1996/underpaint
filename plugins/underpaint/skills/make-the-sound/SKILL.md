---
name: make-the-sound
description: Give a film one coherent sound - steps and hits from what really touches, one piece of music laid on the picture, voices that are recorded and spoken to somebody, one room - instead of the sounds that each take brings. Use when a film sounds cheap, muddled or like pieces, when people speak, or before takes with spoken lines are paid for.
---

# Make the sound

A video model gives every take a sound of its own: other music, another room, steps that belong to nobody. Seven takes of one film had about five keys in them, although every prompt said "No music", and no step was heard at any moment
at which a foot came down. **So a take is a picture.** The sound of the film is one plan, made for the whole of it.

**You cannot hear.** Say so. Measure what can be measured, and let the person judge the rest. Say the price of every voice and every piece of music, and wait for a yes.

## Before the takes: the lines

1. Write each line with who it is said to: `ben.say("Behind us!", { to: ada })`. The two then turn to each other. Short lines, one at a time. Nobody pants, sighs or gasps in words: a model makes heavy breath of it, and people leave the film.
2. Have the lines spoken by a good voice model, in a list with its price. One voice for each person in the whole film. A shout of one word often fails: "Run!" came out as a long vowel. Take three words.
3. Give each its recording: `{ to: ada, file: "voices/behind.mp3", seconds: 1 }`. `pack` takes the silence away, makes it as long as the model wants it, sends it along, and tells the model whose lips speak it. It refuses a line that is shorter than
   its recording.
4. `underpaint check`. `talk-over`: two at once, and one mouth gets both. `unseen-mouth`: too small, or turned away. Then leave `file` out, and lay the recording under the picture in the plan below.

One paid take was made like this, five seconds with two lines: every word was on the right lips and in its second.

## After the takes: the plan

Write `night.sound.ts` as the [guide of the soundtrack](https://github.com/Braden1996/underpaint/blob/main/packages/libraries/typescript/pure/soundtrack/README.md) shows, in this order:

1. **`idea`**: one sentence. "Everything is far away until the door falls." Every sound that does not serve it goes out.
2. **`places`**: each room with its size and walls. Everything in it gets that echo, and nothing brings its own.
3. **`contacts`**: what touches what, how fast and how heavy. From the impact log of the scene, or from steps and hits that you find in the takes. **Never place a hit by feeling.** The times of the finished take count, not those of the plan.
4. **`recordings`**: dry ones, near the microphone, with one hit after the other. For each pair of materials four hits or more, because three sound like a machine. Say what they were made of and how heavy it was: the mix then makes the vase
   lighter and the door heavier.
5. **`score`**: one piece for the whole film, with its tempo and its first beat measured. `lands` names two to four large moments on which a beat falls. Never one piece for each take.
6. **`silences`**: something quiet, 0.3 to 1 second, before the largest hit. It makes the hit loud, not the fader.
7. **`cues`** last, for what touches nothing: steam, a roar. Each says in `why` what is seen.

`underpaint-soundtrack check night.sound.ts`, and settle it from the top. Then `render night.sound.ts night.wav --tracks tracks`, and give the file to the [cut](../finish-the-film/SKILL.md) as `sound`, without `under`.

## Look at the numbers

- `flat`: the film has one loudness from start to end. Films move by 8 LU and more. Do not turn hits up: make what is before them quieter.
- `hidden-voice`: the words drown. Take something away while somebody speaks.
- Render the tracks and look at one alone when something seems missing. In our first mix all 170 steps were there and nobody could have heard one, because their track was 15 dB too soft.
- Play the finished film to the person with their question first: does it sound like one room, do the steps carry weight, does the music know what happens? Write down what they say with `underpaint record`.
