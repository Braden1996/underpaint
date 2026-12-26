---
name: make-the-sound
description: Give a film one coherent sound - the takes' own steps and hits without their music, new ones only where a take has none, a drone and a drum that follow the danger or one piece of music, voices that are recorded and spoken to somebody, one room - instead of the sounds that each take brings. Use when a film sounds cheap, muddled or like pieces, when people speak, or before takes with spoken lines are paid for.
---

# Make the sound

A video model gives every take a sound of its own: other music, another room, somebody who pants. Seven takes of one film had about five keys in them, although every prompt said "No music". **But its steps, hits and rooms are good, and belong to
its picture.** We once threw all of it away and built every step anew from recordings. That was in time and clean, and the person who paid for it called it cheap: it lost what made the takes sound like cinema. So keep the effects, and make only the music and the
voices yourself. Lay no booms or heavy hits under them: we did that at five large moments, and the person heard loud noises that spoiled the film. The first film made in this order was called "really, really good": its own effects, no words, no tune, and a drone and a drum that follow the danger. Begin there.

**You cannot hear.** Say so. Measure what can be measured, and let the person judge the rest. Say the price of every voice and every piece of music, and wait for a yes.

## Before the takes: the lines

**First ask whether anybody would speak at all.** People who run for their lives hardly do, and a film without words is a good film. A line never says what the picture shows: "It's catching up!" over a wolf that catches up is noise. It has the tone of
its scene as well: we once gave two hunted people dry jokes, and the person who ordered the film found them weird and out of place. Write what this person would say with that much breath and that much fear, one to three lines in half a minute, or none. Show
the script to the person, with one version that has no words, before a voice is paid for.

1. Write each line with who it is said to: `ben.say("Behind us!", { to: ada })`. The two then turn to each other. Short lines, one at a time. Nobody pants, sighs or gasps in words: a model makes heavy breath of it, and people leave the film.
2. Have the lines spoken by a good voice model, in a list with its price. One voice for each person in the whole film. A shout of one word often fails: "Run!" came out as a long vowel. Take three words.
3. Give each its recording: `{ to: ada, file: "voices/behind.mp3", seconds: 1 }`. `pack` takes the silence away, makes it as long as the model wants it, sends it along, and tells the model whose lips speak it. It refuses a line that is shorter than
   its recording.
4. `underpaint check`. `talk-over`: two at once, and one mouth gets both. `unseen-mouth`: too small, or turned away. Then leave `file` out, and lay the recording under the picture in the plan below.

One paid take was made like this, five seconds with two lines: every word was on the right lips and in its second.

## After the takes: the plan

Write `night.sound.ts` as the [guide of the soundtrack](https://github.com/Braden1996/underpaint/blob/main/packages/libraries/typescript/pure/soundtrack/README.md) shows, in this order:

1. **`takes`**: the sound of each take without its music and voices. Part it with a separator: one made for films gives speech, effects and music. One made for songs works too, and then steps and hits are in `drums`, the music in `other` and `bass`,
   voices, breath and roars in `vocals`. Take a roar back with `cries`, for its seconds only. Give the untouched sound of the takes as `tone`, and the mix gets its brightness back. Look at what each part holds before you use it.
2. **`idea`**: one sentence. "Everything is far away until the door falls." Every sound that does not serve it goes out.
3. **`places`**: each room with its size and walls. Everything in it gets that echo, and nothing brings its own.
4. **`contacts`**: what touches what, how fast and how heavy. From the impact log of the scene, or from steps and hits that you find in the takes. **Never place a hit by feeling.** The times of the finished take count, not those of the plan.
5. **`recordings`**: for the seconds without a take. `find-the-sound` finds them, with their licences. Dry ones, near the microphone, with one hit after the other. For each pair of materials four hits or more, because three sound like a machine. Say what they were made of and how heavy it was: the mix then makes the vase lighter and the door heavier.
6. **`tension`**, before you think of music: a low `drone`, a `drum` of one or two blows and a `riser`. `danger` is one curve for all of them. Let it grow for some seconds, and let it fall to 0 right before the largest hit. Beats only while somebody is
   hunted. It costs nothing where `find-the-sound` has the recordings.
7. **`score`**, only when the person wants a tune: one piece for the whole film, with its tempo and its first beat measured. `lands` names two to four large moments on which a beat falls. Never one piece for each take. Ask for a film or a trailer whose sound the person likes before you pay for music: two scores that were right in every number were both turned down.
8. **`silences`**: something quiet, 0.3 to 1 second, before the largest hit. It makes the hit loud, not the fader.
9. **`cues`** last, for what touches nothing: steam, a roar. Each says in `why` what is seen.

`underpaint-soundtrack check night.sound.ts`, and settle it from the top. Then `render night.sound.ts night.wav --tracks tracks`, and give the file to the [cut](../finish-the-film/SKILL.md) as `sound`, without `under`, and with `loudness: -16`: louder than that, every hit is pressed flat.

## Look at the numbers

- `deep-music` and `thin`: people hear films on phones, and a phone plays little below 300 Hz. One score that we paid for was all bass, and nobody could have heard it. Measure a score as soon as you have it.
- `flat`: the film has one loudness from start to end. Do not turn hits up: make what is before them quieter.
- `hidden-voice`: the words drown. Take something away while somebody speaks.
- Render the tracks and look at one alone when something seems missing. In our first mix all 170 steps were there and nobody could have heard one, because their track was 15 dB too soft.
- Play the finished film to the person with their question first: does it sound like one room, do the steps carry weight, does the music know what happens? Write down what they say with `underpaint record`.
