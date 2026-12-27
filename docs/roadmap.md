# Roadmap

Each step ends in something an agent can use, and in a test that says whether to go on.

| Step                | An agent can                                                                    | State, and the test that ends it                                                                                                                                                                                                                                  |
| ------------------- | ------------------------------------------------------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| **0. First slice**  | Write a scene and have it checked                                               | Done                                                                                                                                                                                                                                                              |
| **1. See it**       | Draw a film, a contact sheet and an overhead plan                               | Done                                                                                                                                                                                                                                                              |
| **2. Two films**    | Show people an animatic, and give the model a plain one                         | Done                                                                                                                                                                                                                                                              |
| **3. Acting**       | Hand over, strike, sit, fall, open doors and speak, with every contact measured | Done. Sitting, falling and blows are still computed                                                                                                                                                                                                               |
| **4. Proof**        | Say what must be true, and get a camera that makes it true                      | Done                                                                                                                                                                                                                                                              |
| **5. Code mode**    | Write scenes in TypeScript that time themselves, with acting and coverage       | Done. Open: does an agent need fewer turns than with JSON?                                                                                                                                                                                                        |
| **6. Hand it over** | Get a guide, a prompt and a request, and review the video against its plan      | Works. Sixteen paid takes, below. **Next:** the same scene in a stronger model, and ten takes of one shot, to give a rate and not a hint                                                                                                                          |
| **7. Bodies**       | Use recorded movement that fits the scene                                       | Walking, running, turning and standing are done, in nine manners. **Next:** recorded sitting, falling and blows. Done when people who do not know the source prefer it to a computed walk                                                                         |
| **8. See the take** | Have people found in finished pictures and videos and compared with the plan    | Works for sizes, places and numbers of people: `match` and `review`. **Next:** who is who, and how large a head is. Done when it finds swapped people and a wrong camera height in takes that people marked                                                       |
| **9. Coverage**     | Act once, film from many cameras, compare takes                                 | Works by hand: two shots may film the same seconds. Done when three edits need no change to the acting                                                                                                                                                            |
| **10. Film desk**   | Show a person the stage, the key frames, the people and the takes on one page   | Works, for looking: `underpaint open` shows a folder of scripts as one movie and follows every change. **Next:** painted key frames beside the grey ones, and notes on a page that runs locally. Done when a person finds a fault there before a take is paid for |
| **11. Physics**     | Stage an impact and show what holds somebody up                                 | Props fall, swing, slide, break and knock each other over from named causes. People can push props. [Further physics](#how-far-to-take-physics) depends on the shot. Test for identical bytes on Linux, macOS and Windows.                                        |

Step 6 came before step 7, and that was wrong. This page used to say that the video model gives computed movement weight of its own. It does not. It
copies how the clay moves, so a walk like a robot stays a walk like a robot. We had judged stills and timings, and a still does not
show it. Movement is now measured against a real person, in `packages/libraries/rust/pure/block-in-motion/src/alive.rs`, and looked at in moving film.

That was true of jointed guides. A guide without limbs has nothing to copy, and the next section shows what that changed. Recorded movement still matters,
because people judge the animatic.

## What two takes of seventeen seconds showed

On 25 December 2026 one run through three places, with two changes of clothes, a wolf, a floor that turns into a wall and a slide, went to Seedance 2.6 twice, each time with nine key frames that another image model had painted. The person who asked for
it turned down both. Each cause was there before anybody paid:

| What was wrong                             | The cause                                                                                                                               | What stops it now, before a credit is spent                                               |
| ------------------------------------------ | --------------------------------------------------------------------------------------------------------------------------------------- | ----------------------------------------------------------------------------------------- |
| Clothes and places changed like a cut      | The change stood in a sentence, without a second and without a picture                                                                  | `changes-in-words`, `outfits`, `scenery`, and a key frame of the middle of each change    |
| Four leaps                                 | For three of them, key frames whose camera was not the one of the plan. The model lands on each. The fourth, at 4.8 s, is not explained | `match` measures the camera, and `pack --frames` refuses such a picture                   |
| A trolley came and went                    | The words of the key frame never named it                                                                                               | The words name each thing with a `look`, and `things.png` has a numbered box for it       |
| Bare corridors                             | The scene said "a hotel corridor"                                                                                                       | `thin-place`                                                                              |
| A tidy jog where they should have stumbled | Nothing said what the bodies do at that second                                                                                          | `frames` names each such body, and exits 1                                                |
| Painted pictures                           | Blur in the words, and pictures painted from painted ones                                                                               | The words never name blur. That nobody repaints a repainted picture is only in the skills |
| Everything at once, and nothing well       | 1,022 words for a model that plays 600                                                                                                  | `pack` refuses, and names the takes the scene fits in                                     |

The check of the camera flags four of nine pictures of the take with the leaps, and one of nine of the other, whose horizon really is another one. The limits were set on these same pictures, so they need other films. **No paid film has been made with
any of this yet.** The first one says whether it helps.

## What nine takes showed

On 23 December 2026 one scene of 8 seconds went to two models with the same 320 words and the same pictures. Only the guide was different: a jointed
body, one plain solid for each person, or nobody at all. All planned cuts landed within two frames in every take.

| Guide   | Seedance 2.5, one take                            | Muse Video 2, two takes                                                   |
| ------- | ------------------------------------------------- | ------------------------------------------------------------------------- |
| Jointed | Copied the stiff arms, and a body jumped at 6.0 s | Mostly ignored the joints                                                 |
| Plain   | Places and camera held, and people acted          | The best of the nine: weight, breath and small movements nobody asked for |
| Empty   | People acted, and stood in other places           | The two people swapped sides in one of two                                |

- **The plain guide is now the default.** One or two takes of each is a hint and not a proof.
- **Words are played to the letter.** "An outstretched hand" gave an arm like a plank in take after take. The check now finds such words.
- **A held camera drifts** unless the prompt forbids it, so it says "without a tilt or a pan".
- **We crossed the line ourselves.** The close-up in which models swapped the two people was planned from the other side of them. The rule only compared
  the names of sides, and missed it. It now measures both pictures of a cut. We do not know how many of the swaps that explains.
- The review tool found the jumping body, as a cut that nobody planned. Nobody has listened to the sound of these takes.

## What the next two takes showed

The same day, the scene as `act` and `how` write it went to Muse Video 2 twice, 10 seconds for 10 credits each. Movement, faces, sides and cuts held, and the person who asked for it
was impressed. That person then found what our review had missed:

- **The letter turned round at the cut**, and its seal was on the other side. Our own stage did the same at every hand-over. Now a thing has a `front`, a gift does not turn it, and the prompt says
  what the camera sees.
- **The wall changed.** The second shot was never told what was behind it. Now every shot is, and it can have a picture of its own.
- **He denied a letter that he had not opened.** `change` opens it, and `changes-unseen` finds a change that no shot shows. That a line needs a cause is in the skill: no rule can know it.
- **He warmed his hands far from a fire at his knees.** The room of the picture and the room of the plan were not the same.

Two more takes on Muse Video 2, 13 seconds for 13 credits each, tried all four repairs, with a painted picture of the room from each camera (2 credits each):

| What went wrong before      | Take 1                                                        | Take 2                                                            |
| --------------------------- | ------------------------------------------------------------- | ----------------------------------------------------------------- |
| The room changes at the cut | Held. The camera came too close, so the fire left shot 1      | Held: the same corner, fire, beam, table and candle on both sides |
| The seal changes sides      | Held: it is in sight as the letter is given, then he opens it | No seal in sight until the letter is open                         |
| He never opens the letter   | Opens it, reads, answers, folds it                            | The same, but he starts before the cut and starts again after it  |
| He warms his hands far off  | Crouched, with both hands at the flames                       | Bent beside the fire, with his back half turned to it             |

The picture of the room for each shot is what we would keep first. What is still open: the paper turns orange in the last third of a second before the cut in take 1, and an act at a cut can
be played on both sides of it. Two takes are a hint and no proof.

## What the first paid drafts showed

On 23 December 2026, 8 seconds with 4 shots of the tavern scene went to Seedance 2.5, five times, at 480p. Each draft cost 24 credits.
One draft of each kind shows what can happen, and not how often.

| Draft                                                                          | Cuts within 3 frames | Lines of the review that were true | What went wrong                                                                      |
| ------------------------------------------------------------------------------ | -------------------- | ---------------------------------- | ------------------------------------------------------------------------------------ |
| Plain clay                                                                     | 3 of 3               | 20 of 25                           | The two people swapped arms in the close-up of the letter. A door that no shot shows |
| Blurred clay, same words                                                       | 3 of 3               | 25 of 25                           | A door that no shot shows. The cone that stood for a fire was drawn as a cone        |
| Blurred clay, clearer words                                                    | 3 of 3               | 25 of 25                           | The fireplace is not where the scene has it. This is true of all three               |
| The same, with pictures of the place and the people, and a hearth in the scene | 3 of 3               | 27 of 27                           | Behind the close-up of the letter is another, larger room                            |
| The same, with recorded movement                                               | 3 of 3               | 22 of 27                           | The two people swapped arms in the close-up of the letter                            |

The review has one more line, about what is said. Nobody has listened to it yet.

What changed because of it: the prompt names each person's colour in every shot, says the shape of each grey thing and where it is in the
picture, and leaves out what no shot shows. `check` finds a subject that is outside the picture. A locked camera keeps somebody who falls.

What the last two showed: pictures hold the room. The hearth stands in its corner in both wide shots, and faces and clothes stay the same. They do
not hold a close-up in which no face is seen: there people swapped in two of five drafts, once without blur and once with it. An earlier version of this
page took the blur for the cure, from one draft of each. The prompt now says who wears what in such a shot. That has not been
tried on a paid draft yet.

## What measuring the people showed

On 25 December 2026 a painted key frame of a leap was sent back by the person who asked for it: like a painting, and with bodies of the wrong size. The first version of
`match` was built on that frame, and on two takes of the same run of 17 seconds, which the next section is about.

| Picture                             | Blue, share of the height | Red, share of the height | Verdict of the check                      |
| ----------------------------------- | ------------------------- | ------------------------ | ----------------------------------------- |
| The still that was sent back, 7.2 s | 96%, planned 64%          | 63%, planned 42%         | Sent back: the camera is too near         |
| Second take of the run, 7.2 s       | 63%, planned 64%          | 38%, planned 42%         | As planned                                |
| Second take, 0.1 s                  | 97%, planned 58%          | 65%, planned 41%         | Sent back. Nobody had noticed this before |

- In the first take nothing was flagged in 14 frames, and in the second 2 of 15 were, both in its first two seconds. People were up to 1.32 times too large elsewhere, and nobody minded, so the limit is 1.4.
- **The limits were set on these same pictures.** They need takes of other films before anybody trusts them.
- Two people who are close together came back as one, a woman in the dark at 0.57 of 1, and a shadow on a wall at 0.42. The check allows for all three.
- It says nothing about the painted look. In the second take the woman also wears her hotel gown in the space station, and no measurement of sizes finds that. The questions for a stranger ask about both.

## What shorter words are, and are not, known to do

On 25 December 2026 the prompt got a limit for each model. The run of 17 seconds went from 964 words to 598, and what went was "Red runs." twenty times, looks at helpers that no viewer can see, and corners that the guide shows.
The limit of 600 for Seedance 2.6 comes from the two takes of that run, whose words were written by hand at that length. **Nobody has filmed the shorter prompt that Underpaint writes, or painted from a request of `frames`.** The soft plan
was tried by hand, in one frame with two models.

## What a run of 17 seconds showed

On 25 December 2026, one unbroken run through four places went to Seedance 2.6, once, for our own film. The person who judged it said that the two
runners were too even, and that the slide at the end looked like a doll on its back. Frame by frame, the take did what it was told:

- **The film was the detailed view and not the plain guide**, beside words that said "without arms or legs". The take copied the bent arms and the stride.
- **The words asked for a copy**: "the size and place of both people at every moment", and "never lose a step".
- **The scene had no other way down.** `lie` was the only low pose, so the solid lay with its feet to the camera, and the take did too.
- A run of 13 seconds had one line of acting.

An earlier take from the plain guide, with words that left the movement to the model, did not have these faults. That is one take of each: a hint and no proof.

What changed because of it: `roll`, `slide`, `dive`, `stumble` and a glance back; `lead` and `chase` cameras that turn corners; long shots told second by second, with
`events`; the rules `limp-fall` and `even-run`; and `underpaint ready`, which stops the wrong film before anybody pays. Only the soft slide has been filmed since: see below.

**Why a slide is a soft block.** A solid that lies down has a pose, and a model copies it. Two studies of 2026 point the same way: [PrevisWorld](https://arxiv.org/abs/2612.02018) measured that
the more detailed the previs, the better the camera is kept and the less real the film looks (3.95 to 2.96 of 5), and asks for the coarsest one that settles place and camera.
[LooseControlVideo](https://arxiv.org/abs/2606.19495) steers moving things with plain oriented boxes and leaves the pose in them to the model; people preferred it to a depth film in 78% of pairs. That model
was trained for boxes, and Seedance was not. We found no study of faded edges or of a solid that turns into a block and back: that part is our own idea.

**The first take of a soft slide**, in a second run of 17 seconds the same evening, was half right. Place, time and the way under the slab came out as planned, she was a person and no doll, and
nothing of the block showed. But she went under on one knee and one hand, and hardly travelled. The block was as high as a crouch, the camera went along with her so that she stayed in one place of the
picture, and the words named a folded leg, a hand on the floor and a raised chest. The block of a slide is now lower and longer, with a low end for the feet, and the words begin
with the speed and the boots. That version has not been filmed yet.

**Blur in layers.** In the same run a corridor turned on its side, and for a second the two people floated level in the air, as their solids did. So `blurs` can soften people, props, groups of both and the
whole picture, each for its own seconds, and `copied-pose` asks for one where the ground under somebody turns over. `seems-to-float` finds what the blur does not settle: a camera that stays level while "down" turns for the people. It follows the same idea as the slide. The desk
shows it with the blobs, by the film camera and from anywhere else. Its light is still that of the scene, and not the even light of the guide film.

**An action score.** `hard-moment` scores how much happens to each person, each thing and the whole picture, and suggests a blur from 0.5 on. Its limits were set on that run of 17 seconds, where it finds
the gravity turn, the falling beam, the wolf and a duck, much as they had been blurred by hand. In the 18 scenes of another film it is quiet in 11, and speaks up in the charge, the flight and the fights.
Whether a video model does better with these amounts has not been measured: no take has been paid for with them.

**Shapes that are chosen.** On 26 December 2026 a film of 24 seconds was made twice from the same key frames and words, with and without the guide. With it, people and places held together over the cuts. But
people were stiff where the solid was: all four takes copied a body that tips over like a post, and one had shoulders without arms in a close-up. `hard-moment` had suggested a blur, and nobody wrote it.
So the guide now chooses: a soft block that fills the room of a hard move and does not turn, the same for a body that leans like a plank, and a soft body under a head in a close-up. A scene has the last word.
What is not tested: whether a model does better with it, and the limits of 0.5, of 28% for a head and of 30 degrees for a plank. They were set on that one film.

**Gates for the money.** The same film was paid for with requests that were written by hand beside the tool. `match` refuses two of its key frames. `allow` had switched off two rules for all shots, and they would have warned ten
times. Its takes were praised from stills. So `ready` now asks for the key frames, one reason cannot serve more than two shots, and a stranger looks for faults in four frames of each second and gives a verdict.

## How far to take physics

**First test for every movement change.** Run an existing scene unchanged. Its poses, actions and timing should give a useful rehearsal.
If the director asks for more detail, derive it automatically. If the writer has to tune joints, forces or friction to get that preview,
the experiment has failed.

The [rescue](../examples/rescue.ts) and [ledge](../examples/ledge.scene.json) exercise these automatic parts of the rehearsal.

- **Anatomy.** Keep the same bone lengths when a hand catches, a foot plants or somebody gets up. Respect the direction of the bend. Leave an impossible contact visibly short.
- **Support and weight transfer.** [Trace the weight](motion.md#who-takes-the-weight) from the traveller to the edge and the helper. Let go early and the edge takes the load again. With both hands occupied and no catch, the check reports the unsupported hang.
- **Pull and release.** Walk only the helper. Without the catch the traveller must stay at the rim. Moving the release earlier should shorten the pull and leave a short stop. Judge that difference in the plain guide before refining the pose.
- **Active physical animation.** A heavier traveller changes the helper's brace. A prop hit can move the torso and the actor recovers. Keep the action clock and preserve random access to every frame.

The [rescue tests](../packages/runtimes/underpaint-cli/src/rescue.rs) compare the same lift under different loads. A measurable change in pose still needs a viewing test before we claim an audience reads it better.

Cloth and ropes have the same test. If a line going taut explains why a fall stops, a full rope simulation can wait.

Compare each change with the simplest staging of the same shot. Time the edit and check loop, try another scene and replay frames out of order.
Ask viewers who saw neither script to identify when the helper takes the weight. If the claim is about the video model,
[compare repeated takes](directing.md#how-to-learn-whether-a-cheap-trial-transfers) with only the guide changed.
Keep extra detail where viewers read the action more reliably or the model follows it more often.

## Known gaps

- Sitting down, kneeling, falling and blows are computed, and look plainer than the walks. A fall is the weakest.
- All recordings are of one person. Walks above 1.5 m/s and runs above 3 m/s are stretched.
- Somebody who stops may stay with one foot far behind the other.
- A leg can come through a long coat for a moment.
- Hands may be cut by the edge of the picture without a finding.
- What people do in `act` is not drawn in the animatic. It stands in the prompt only.
- The rules for acting know English words. They cannot tell good acting from bad: a person can.
- A prop hit can move the pose within a small range. A knockdown or a fall still needs a directed action.
- Faces have eyes and a mouth, and no expressions. What people feel goes into `story`.
- The animatic takes a little more than three seconds for each second with two lamps. The shadows of the lamps cost the most.

- Animals from `beast` are solids that swing their legs by a formula. They read well when they run, and poorly when they stand near the camera.
- On the desk only four lamps throw shadows: those that light most of what the film camera sees. In the films every lamp does.
- The check can repair a camera in words and not a `path`.

## Ideas we want to try

- **Budget by doubt.** Send the shots with the riskiest actions to a cheap draft first, and the safe ones straight to final.
- **A rule from every bad take.** When a video goes wrong, save the scene as a test, so that the fault is caught before the
  next payment.
- **Twins.** Print ten versions of a shot that differ in one thing, on one sheet, so a person can choose with one look.
