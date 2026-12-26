# The recordings of people

`people.bank` holds pieces of the **100STYLE** dataset by Ian Mason, Sebastian Starke and Taku Komura:
[zenodo.org/records/8127870](https://zenodo.org/records/8127870). The dataset came with the paper _Real-Time Style Modelling of Human Locomotion
via Feature-Wise Transformations and Local Motion Phases_ (2022).

It is under the [Creative Commons Attribution 4.0 International licence](https://creativecommons.org/licenses/by/4.0/). That licence also
holds for `people.bank`, and not the MIT licence of the rest of this repository. Whoever passes the file on, also inside a program,
has to name the authors and the licence.

## What was changed

- Nine of the hundred styles, and of each only some of standing, walking forward, turning and running.
- Twenty frames in each second in place of sixty.
- Twenty-two places on the body in place of the turns of each joint, as shares of the height of the person.
- The heads were turned up by 20 degrees, because the actor of the dataset looks at the floor.
- The old way of walking is set upright by 32 degrees and the sad one by 10. The actor plays them for the back row.
- The seconds in which the actor stands with the arms out were cut.

| Manner of Underpaint | Style of the dataset |
| -------------------- | -------------------- |
| `plain`              | Neutral              |
| `heavy`              | Heavyset             |
| `hurried`            | Rushed               |
| `old`                | Old                  |
| `proud`              | Proud                |
| `sad`                | Depressed            |
| `angry`              | Angry                |
| `drunk`              | Drunk                |
| `limping`            | LimpLeft             |

To make the file again, download and unpack the dataset, and then:

```console
cargo run --release -p block_in_bank --example cook -- <folder 100STYLE> packages/libraries/rust/pure/block-in-bank/src/people/people.bank
```
