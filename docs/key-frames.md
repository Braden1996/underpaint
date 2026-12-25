# Which frames are worth a picture

A video model that gets the grey film knows the camera, the places and the cuts. It can also get still pictures. This page says which
moments `underpaint keys` chooses for them, and why. The code is `packages/libraries/rust/pure/desk/src/keys.rs`, `chance.rs` and
`happening.rs`.

There are two kinds of reader, and they need different numbers of frames. A video model follows a few pictures better than many, so it gets the fewest that say
what the guide cannot: these have `paint: true`, and the desk shows them as filled diamonds. A person who reads the storyboard wants every moment that carries the story. So
the search goes on after the model has enough, until the next frame adds less than a tenth, and the desk shows those as hollow diamonds. The rules below hold for both, and the second one
only for the pictures that a model gets.

## The rules

1. **A picture is for what the guide cannot say.** The guide has no hands, no faces and no opened letters. So a changed thing counts most, then
   hands that meet, something that happens, another place, the first look from a new camera, an answer, somebody new, a line, a gesture, and last
   an arrival, which the guide shows as well.
2. **Few.** About one picture for each two seconds, at least one for each shot, and none that adds little to the ones that are there.
3. **Apart.** At least 0.8 s between two pictures of one shot.
4. **Not beside a cut.** Nothing within a quarter of a second.
5. **Clear.** Near each moment, the frame where the people and things that it is about are largest and least hidden.
6. **After the change, not before it.** A letter that has been opened needs a picture of the open letter. What stood before can no longer speak for it.
7. **What is heard is seen.** Often nobody in the cast does what matters: ice splits, a needle turns by itself. A sound with
   a caption stands at its second, so it is a candidate. The loudest sound of a scene counts more, and the sound of the place itself is none.
8. **Where the guide goes soft, a picture says most.** A blur takes away the only thing that the model had. Blurs that overlap are one moment.
9. **Another place needs its own picture, also without a cut.** The picture is new when 40 percent of it is filled with stuff and colours that did not
   fill it a second before, or earlier. A flash, or a robe against the lens, is no place.

Every candidate gets `worth of its kind x how much is new x how clear it is`. The best one is taken, the others are weighed again against it, and it
stops when the next one adds too little.

## Where the rules come from

| What we read                                                                                                                                                                                                                                                                     | What it means here                                                 |
| -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------ |
| [KeyFrame-Compass](https://arxiv.org/abs/2607.14202): models follow 3 key frames better (0.849) than 6 (0.818) or 9 to 12 (0.756), and copy a grid of panels as a collage                                                                                                        | Few pictures, each as its own file                                 |
| [K2V](https://arxiv.org/abs/2611.17324): keys at the borders of a movement, where it lands, stops, lets go or turns back, score 56.0. The two ends alone score 48.6                                                                                                              | Keys at contacts and ends of acts, not at even steps               |
| [OSCBench](https://arxiv.org/abs/2603.11698): a thing that changes its state is the weakest skill of all six models that were tried                                                                                                                                              | A change counts most                                               |
| [GenHOI](https://arxiv.org/abs/2606.12995): hands on things go right far more often when the moment of contact is given                                                                                                                                                          | A contact counts almost as much                                    |
| [Generative Inbetweening](https://arxiv.org/abs/2408.15239): works with keys a second or more apart                                                                                                                                                                              | 0.8 s apart at least                                               |
| [STAGE](https://arxiv.org/abs/2512.12372): each shot is held by its own pictures                                                                                                                                                                                                 | One for each shot at least                                         |
| [KeyVID](https://arxiv.org/abs/2504.09656), [KeyWorld](https://arxiv.org/abs/2509.21027), [Less is More](https://arxiv.org/abs/2503.13859): frames chosen by movement or shape beat evenly spaced ones                                                                           | Never evenly spaced                                                |
| [Event segmentation](https://www.ncbi.nlm.nih.gov/pmc/articles/PMC6614232/): people see a new event where a goal or a body changes                                                                                                                                               | The moments come from what the scene says is done                  |
| [AdaRD-Key](https://arxiv.org/abs/2510.02778), [CSES](https://arxiv.org/abs/2608.00714): weigh what matters against what is already covered, and stop when little is left                                                                                                        | How the keys are picked one by one                                 |
| [Occlusion-aware keys](https://arxiv.org/abs/2605.23192), [KeyID](https://arxiv.org/abs/2608.16154), [TGI](https://arxiv.org/abs/2603.17651): a whole, unhidden subject beats the middle frame, a search a few frames each way finds a better face, and hidden parts are hardest | The clearest frame near the moment                                 |
| [KeyFrame-Compass](https://arxiv.org/abs/2607.14202) again: more pictures cost a model its obedience to the picture (0.861 to 0.682), and not to the sound (0.837 to 0.830)                                                                                                      | Sounds compete for the pictures there are. The limit on them stays |
| [KeyVID](https://arxiv.org/abs/2504.09656): keys found from sound help most where the motion is strong, and hardly where it is slight                                                                                                                                            | Hits and bursts count, and the sound of a place does not           |
| [Q-Gate](https://arxiv.org/abs/2604.17422): choosing frames without the subtitles loses 2 to 5 points on long films                                                                                                                                                              | The words that a scene has for its sounds are used                 |
| [Zacks, Speer and Reynolds](https://pmc.ncbi.nlm.nih.gov/articles/PMC2955413): people see a new event at every change of the situation, most of all when a character comes                                                                                                       | Another place and somebody new are candidates                      |
| [FORTE](https://arxiv.org/abs/2610.00573): the best set of frames, worked out exactly, beats one by one by 0.3 to 0.4 points                                                                                                                                                     | We still pick one by one                                           |

## What we saw ourselves

- An act at a cut was played on both sides of it, in both takes of our letter scene. So nothing is placed there.
- The seal of a letter changed sides, and a letter was denied that nobody had opened. Both were states of a thing that no picture had shown.
- A painted picture of the empty room for each camera kept the room the same over a cut. That is why a new camera is a kind of its own.

## What we measured

The makers of a film of 18 scenes and two and a half minutes wrote down what each scene must show: 64 moments. On 2026-12-25 we counted how many of them
have a key inside their seconds.

| Picks                    | Paid pictures | Moments that they show | The same number, evenly spaced |
| ------------------------ | ------------- | ---------------------- | ------------------------------ |
| Before                   | 70            | 42                     | 40                             |
| Now, with the sounds off | 71            | 42                     | 39                             |
| Now                      | 75            | 46                     | 42                             |

So the sounds make the difference in that film. In a run of 17 seconds in one shot, which has no such sounds, the other new rules make it: 6 of 8 wanted
moments, and 3 before. That run was used to make the rules, so it proves less. The table is a coarse measure: many moments last for seconds, and
evenly spaced frames come close. It says nothing about the films that a model makes from the pictures.

## What is not proved

The order of the kinds follows the papers. The numbers for the lines and gestures, and one picture for each 1.9 s, are ours: they were set on four
scenes, by looking. The papers with fewer pictures had one unbroken shot and nothing that changed. Nobody has yet filmed the same scene with
these keys and with other ones. That test is the next step, and it costs credits.
