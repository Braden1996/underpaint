---
name: fix-findings
description: Settle the errors and warnings that underpaint check reports, without breaking the story. Use when a scene fails its check, or when asked to clean up, repair or validate a scene file.
---

# Fix findings

1. `underpaint check <file> --json`.
2. Settle them in this order, because the first ones cause the later ones: `duplicate-name`, `unknown-name`,
   `walk-through`, `walk-pace`, `time-jump`, `camera-blocked`, `hidden-subject`, `crosses-line`, `jump-cut`.
3. After a changed walk, move the actions and shots that follow it by the same number of seconds.
4. Check again after each group. Stop when it is quiet, or when only faults that you allowed on purpose are left.

| Finding          | Better than the plain fix                                                                  |
| ---------------- | ------------------------------------------------------------------------------------------ |
| `walk-pace`      | If the shot is already long, start the person closer. Do not make a calm person run        |
| `walk-through`   | Two walks round a corner need a point at least 0.3 m clear of the prop                     |
| `hidden-subject` | If a person is in the way, moving that person half a metre often gives a better picture    |
| `crosses-line`   | A front view of one person between the two shots lets the camera change sides              |
| `jump-cut`       | Cut to what the person looks at                                                            |
| `time-jump`      | If the jump is meant, allow it, and end the shot before it on something that comes to rest |

Never use `allow` only to make the report quiet. Write the reason that you would give the director. Tell the person which
faults you allowed.
