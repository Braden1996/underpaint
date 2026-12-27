# Scene and movie files

[All topics](README.md)

Export a Scene from a scene file. A Movie in movie.ts can share [library entries and sequences](schema-movie.md) across scenes.
See [directions and promises](schema-scene.md) for constraints and [preferences](schema-language.md) for optional cues.

## Scene

One scene: a stage, the people on it, and the shots that film them.

```text
interface Scene {
  /** The scene format, always 1 for now. */
  version: number;
  /** A short name in kebab-case, used for file names. */
  id: string;
  /** Frames in each second of the finished film. */
  fps: number;
  /** Where the guide film goes soft. Ordinary moments need none. */
  blurs?: Blur[];
  /** The people, and what each one does. Without it: `[]`. */
  cast?: Performer[];
  /** What makes things happen: gravity turns, a wedge is kicked out. A scene that has any is held to it: each thing that moves then needs a `body`, or a `movedBy` that says what moves it. */
  causes?: Cause[];
  /** Physical and performance commitments for a directed scene. */
  direction?: Direction[];
  /** What must be true when the scene is filmed. `check` proves each one. */
  expect?: Expect[];
  /** Optional directing preferences. Dialogue and silent reactions can invite suggestions without a beat. */
  filmLanguage?: FilmLanguage;
  /** Without it: `{"material":"earth"}`. */
  ground?: Floor;
  /** How much the guide film shows of whom, where that is not left to Underpaint. */
  guide?: Detail[];
  /** A finished picture of the place and the light, as a path from the scene file. */
  image?: string;
  /** Without it: `{"haze":0.0,"sky":"day"}`. */
  light?: Light;
  /** How the finished film looks: the place, the light and the style. For the video model. */
  look?: string;
  /** Optional contact corrections measured by the motion rehearsal. */
  motion?: Motion;
  /** The width and height of the film in pixels. Both are even. Without it: `[1280,536]`. */
  picture?: [number, number];
  /** The set of the movie's library that the scene plays in, and its version: "shop" or "shop/night". */
  place?: string;
  /** Walls, doors, tables and everything else that does not act. Without it: `[]`. */
  props?: Prop[];
  /** The places that the scene goes through without a cut, from the first on. `look` then says only what is true of all. */
  scenery?: Scenery[];
  /** The shots in the order they are cut together. Without it: `[]`. */
  shots?: Shot[];
  /** A finished picture of the sky, when `image` does not show it. */
  sky?: string;
  /** What is heard besides the spoken lines. */
  sounds?: Sound[];
}
```

## Movie

A movie: what `movie.ts` or `movie.json` holds, beside the scenes. Everything in it may be left out.

```text
interface Movie {
  /** Optional directing preferences for all the scenes, before local choices. */
  filmLanguage?: Preferences;
  /** How much the guide film shows of whom, in every scene. What a scene says itself goes before what is as close here. */
  guide?: Detail[];
  /** Everybody and everything that the movie shows. Each is described and pictured once. */
  library?: Entry[];
  /** Scenes that belong to no sequence. They stand after the sequences. Without this and without sequences, every scene of the folder is in the movie, in the order of the file names. */
  scenes?: Placed[];
  /** Scenes that share a place and a time, in the order of the movie. */
  sequences?: Sequence[];
  /** How the whole movie is made and photographed. */
  style?: Style;
  title?: string;
}
```
