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

None of the tools we read has all of these together: made only for agents, a strict type for everything, checks in
milliseconds, movement from real people, and a measured comparison of the finished video with the plan. That is the gap.

The words for sizes, angles, sides, moves and operators match a sister camera library, so a shot means the same in both.
