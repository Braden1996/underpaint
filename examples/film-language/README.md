# One pause, four readings

Run these commands from the repository root. [The source](station.ts) takes the end of the porter's line
and the start of Nora's answer from [Last Train](../last-train.ts). All four versions use that performance.
The question is when we should realise that Nora wanted to stay.

| Scene                      | What to look for                                                                          |
| -------------------------- | ----------------------------------------------------------------------------------------- |
| [held.ts](held.ts)         | The original cut stays with Nora through the pause. Watch her reaction before she speaks. |
| [shared.ts](shared.ts)     | The wider framing includes the porter. Can you see him trying to understand her?          |
| [insert.ts](insert.ts)     | The ticket interrupts a requested hold. Both cut points belong to one piece of advice.    |
| [fragment.ts](fragment.ts) | The very same insert is intentional. The advice about breaking a hold disappears.         |

```console
underpaint suggest examples/film-language/insert.ts --beat news
underpaint suggest examples/film-language/fragment.ts --beat news
underpaint sheet examples/film-language/shared.ts shared.png
```

The shot exceptions explain that Nora remains seated even when only the ticket is visible.
The advice reports the interruption and leaves the exceptions attached to the original shots.

## When does the camera give it away?

[push.ts](push.ts) asks for stillness while the camera moves towards Jo. Compare the authored push with
a static view. Choose a fresh output folder for each preview and open its `index.html`.

```console
underpaint suggest examples/film-language/push.ts --explore --preview jo-comparison
```

## See the controls in motion

- [orbit.ts](orbit.ts) reveals the sea behind a traveller. The arc takes the whole shot and the pull back starts halfway through.
- [group.ts](group.ts) frames two people with room for the listener's hands. The scene also requires the listener to be visible.
- [recipes.ts](recipes.ts) films one walk repeatedly. Compare the background in a dolly and a zoom, or watch the horizon during a bank.
- [stride.ts](stride.ts) keeps a runner and a hound together. [Rehearse the movement](../../docs/motion.md) with the jointed guide to check foot and paw contact. The ball falls under gravity after its named release.

```console
underpaint animatic examples/film-language/orbit.ts orbit.mp4
underpaint impacts examples/film-language/stride.ts --json
underpaint motion examples/film-language/stride.ts stride-check --guide jointed --check-only
underpaint sdk camera
```

Find the [exact options and defaults](../../docs/sdk/README.md) for each helper.
