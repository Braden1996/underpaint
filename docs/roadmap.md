# Roadmap

Each step ends in something an agent can use, and in a test that says whether to go on.

| Step                | An agent can                                                                    | State, and the test that ends it                                                                         |
| ------------------- | ------------------------------------------------------------------------------- | -------------------------------------------------------------------------------------------------------- |
| **0. First slice**  | Write a scene and have it checked                                               | Done                                                                                                     |
| **1. See it**       | Draw a film, a contact sheet and an overhead plan                               | Done                                                                                                     |
| **2. Two films**    | Show people a rich film, and give the model a plain one                         | Done                                                                                                     |
| **3. Acting**       | Hand over, strike, sit, fall, open doors and speak, with every contact measured | Done, with computed movement                                                                             |
| **4. Proof**        | Say what must be true, and get a camera that makes it true                      | Done                                                                                                     |
| **5. Code mode**    | Write scenes in TypeScript that time themselves                                 | Done. Open: does an agent need fewer turns than with JSON?                                               |
| **6. Hand it over** | Get a clay film, a prompt and a request, and review the video against its plan  | Works. Three paid drafts, below. **Next:** the same scene with a picture of the place and of each person |
| **7. Bodies**       | Use recorded movement that fits the scene                                       | Done when people who do not know the source prefer it to a computed walk                                 |
| **8. See the take** | Have people found in the finished video and compared with the plan              | Done when it finds swapped people and a wrong camera height in takes that people marked                  |
| **9. Coverage**     | Act once, film from many cameras, compare takes                                 | Works by hand: two shots may film the same seconds. Done when three edits need no change to the acting   |
| **10. Physics**     | Cloth, ropes, and things that knock each other over                             | Done when the same scene gives the same bytes on Linux, macOS and Windows                                |

Step 6 came before step 7 on purpose. The blurred reference, which hides the bodies, was followed at least as well as the clear one, and the
model gave computed movement weight of its own. So pictures for the people and the place come before recorded movement.

## What the first paid drafts showed

On 23 December 2026, 8 seconds with 4 shots of the tavern scene went to Seedance 2.5, three times, at 480p. Each draft cost 24 credits.
One draft of each kind shows what can happen, and not how often.

| Draft                           | Cuts within 3 frames | Lines of the review that were true | What went wrong                                                                      |
| ------------------------------- | -------------------- | ---------------------------------- | ------------------------------------------------------------------------------------ |
| Plain clay                      | 3 of 3               | 20 of 25                           | The two people swapped arms in the close-up of the letter. A door that no shot shows |
| Blurred clay, same words        | 3 of 3               | 25 of 25                           | A door that no shot shows. The cone that stood for a fire was drawn as a cone        |
| Blurred clay, words as of today | 3 of 3               | 25 of 25                           | The fireplace is not where the scene has it. This is true of all three               |

The review has one more line, about what is said. Nobody has listened to it yet.

What changed because of it: the prompt names each person's colour in every shot, says the shape of each grey thing and where it is in the
picture, and leaves out what no shot shows. `check` finds a subject that is outside the picture. A locked camera keeps somebody who falls.

## Known gaps

- Hands, and the heads of people who are not the subject, may be cut by the edge of the picture without a finding.
- A prop that falls lands as it was held, and does not tip over.
- Faces have eyes and a mouth, and no expressions. What people feel goes into `story`.
- The rich film takes about three seconds for each second with two lamps. The shadows of the lamps cost the most.

## Ideas we want to try

- **Blur each person, not the frame.** Keep the lead sharp where the acting matters, and hide the crowd.
- **Budget by doubt.** Send the shots with the riskiest actions to a cheap draft first, and the safe ones straight to final.
- **A rule from every bad take.** When a video goes wrong, save the scene as a test, so that the fault is caught before the
  next payment.
- **Twins.** Print ten versions of a shot that differ in one thing, on one sheet, so a person can choose with one look.
