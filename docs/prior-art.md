# Prior art

We read these tools before we designed Underpaint. Ideas are free to learn from. Code is not: where a licence is
copyleft, nothing was copied and nothing may be.

| Tool                                                                      | What it does well                                                                                        | What we took                                                | Licence          |
| ------------------------------------------------------------------------- | -------------------------------------------------------------------------------------------------------- | ----------------------------------------------------------- | ---------------- |
| [CozyClay](https://github.com/HaD0Yun/CozyClay)                           | Agents write scenes, a compiler lists faults with fixes, and it packs references for video models        | Findings that carry a fix. Ask for a frame, then measure it | AGPL: ideas only |
| [Blockout](https://github.com/wassermanproductions/blockout)              | One performance with many camera setups. Depth, normals and prompts. The same input gives the same bytes | Coverage. Byte-for-byte tests                               | Apache 2.0       |
| [Cinemachine](https://unity.com/features/cinemachine)                     | A camera with a dead zone, damping and look-ahead feels like a person holds it                           | Camera operators as a named choice                          | Proprietary      |
| Unreal Engine                                                             | Real sensors and lenses, rails and cranes, takes with a slate and notes                                  | Lenses on a 36 mm sensor. Takes that are kept and named     | Proprietary      |
| Shot Designer                                                             | An overhead plan that stays tied to the shot list                                                        | The overhead plan beside the contact sheet                  | Proprietary      |
| FrameForge, Previs Pro, Cine Tracer                                       | Exact lenses and lights from real equipment                                                              | Film words with exact meanings                              | Proprietary      |
| Storyboarder's Shot Generator                                             | Type a shot in words and get a frame                                                                     | Shot size, angle and side as the way in                     | Open source      |
| Intangible, Spark Story, LTX Studio                                       | One 3D scene that several video models can use                                                           | One scene, one profile for each video model                 | Proprietary      |
| [OpenTimelineIO](https://opentimeline.io), [OpenUSD](https://openusd.org) | The film industry's shared formats for edits and scenes                                                  | Both, as exports                                            | Open source      |

We also looked at Twinmotion, Runway, Higgsfield, Krea, BudgetPixel Previs, Storyflow and Blender with a clay plugin. Many of them make a
previs faster for a person with a mouse. In none of them did we find these together: made only for agents, contact that is solved and
measured, and a scene that states what must be true and is proved before and after the video is made. That is the gap.

## What research says

| Paper                                             | What it found                                                                                                                       | What we did                                                               |
| ------------------------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------- |
| [PrevisWorld](https://arxiv.org/abs/2612.02018)   | More detail in a previs makes a model obey more and look worse. Agents get contact between people right only about half of the time | Two films from one scene. Contact is solved by the tool, not by the agent |
| [ProxyGenBench](https://arxiv.org/abs/2611.34457) | Plain proxies are a strong way to steer a video model                                                                               | The clay film                                                             |
| VibePrevisBench                                   | Agents get the height of the camera wrong in a third of shots or more. Exact facts in words help them more than their own pictures  | `facts`, `cameraHeight`, and a review item by item                        |

The words for sizes, angles, sides, moves and operators match a sister camera library, so a shot means the same in both.
