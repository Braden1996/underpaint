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
| **6. Hand it over** | Get a clay film, a prompt and a request, and review the video against its plan  | Built. **Next:** a few paid takes of the tavern scene, answered line by line, plain against blurred clay |
| **7. Bodies**       | Use recorded movement that fits the scene                                       | Done when people who do not know the source prefer it to a computed walk                                 |
| **8. See the take** | Have people found in the finished video and compared with the plan              | Done when it finds swapped people and a wrong camera height in takes that people marked                  |
| **9. Coverage**     | Act once, film from many cameras, compare takes                                 | Works by hand: two shots may film the same seconds. Done when three edits need no change to the acting   |
| **10. Physics**     | Cloth, ropes, and things that knock each other over                             | Done when the same scene gives the same bytes on Linux, macOS and Windows                                |

Step 6 comes before step 7 on purpose. If a video model follows a blurred reference better than a clear one, the bodies
are hidden, and natural movement matters less than it seems. The test costs little and changes what is worth building.

## Known gaps

- Heads and hands may be cut by the edge of the picture without a finding.
- A prop that falls lands as it was held, and does not tip over.
- Faces have eyes and a mouth, and no expressions. What people feel goes into `story`.
- The rich film takes about three seconds for each second with two lamps. The shadows of the lamps cost the most.

## Ideas we want to try

- **Blur each person, not the frame.** Keep the lead sharp where the acting matters, and hide the crowd.
- **Budget by doubt.** Send the shots with the riskiest actions to a cheap draft first, and the safe ones straight to final.
- **A rule from every bad take.** When a video goes wrong, save the scene as a test, so that the fault is caught before the
  next payment.
- **Twins.** Print ten versions of a shot that differ in one thing, on one sheet, so a person can choose with one look.
