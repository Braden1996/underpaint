# Roadmap

Each step ends in something an agent can use, and in a test that says whether to go on.

| Step                | An agent can                                                    | It is done when                                                                            |
| ------------------- | --------------------------------------------------------------- | ------------------------------------------------------------------------------------------ |
| **0. First slice**  | Write a scene and have it checked                               | Done                                                                                       |
| **1. See it**       | Draw the grey film, a contact sheet and an overhead plan        | Done: 14 seconds with 2 people take 9.7 s on 4 cores without a graphics card               |
| **2. Hand it over** | Export a reference pack for one video model                     | Six paid takes show which kind of reference the model follows best                         |
| **3. Bodies**       | Use recorded movement that fits the scene                       | A person who does not know the source picks it over a CozyClay walk                        |
| **4. Camera**       | Ask for a picture in film words and get a camera that is proved | The first part works. Done when twenty shots from known films are matched in size and side |
| **5. Code mode**    | Write scenes as TypeScript, with variants and repeats           | An agent makes the same scene in fewer turns than with JSON                                |
| **6. Coverage**     | Act once, film from many cameras, compare takes                 | One scene gives three different edits with no change to the acting                         |
| **7. Physics**      | Open doors, drop things, fall                                   | The same scene gives the same bytes on Linux, macOS and Windows                            |
| **8. Review**       | Compare a finished video with its plan                          | It finds swapped people and a wrong camera move in takes that people marked                |

Step 2 comes before step 3 on purpose. If a video model follows a blurred reference better than a clear one, the bodies
are hidden, and natural movement matters less than it seems. The test costs little and changes what is worth building.

## Ideas we want to try

- **Blur each person, not the frame.** Keep the lead sharp where the acting matters, and hide the crowd.
- **Budget by doubt.** Send the shots with the riskiest findings to a cheap draft first, and the safe ones straight to final.
- **A rule from every bad take.** When a video goes wrong, save the scene as a test, so that the fault is caught before the
  next payment.
- **Twins.** Print ten versions of a shot that differ in one thing, on one sheet, so a person can choose with one look.
- **Sound first.** Place the lines of a conversation, and let the walks and cuts fit them.
