# Light, sets and clothing

[All topics](README.md)

These types describe the stage, appearances and changes of costume or place.

## Build

How somebody is built, for a gnome, a goblin or an ogre.

```text
interface Build {
  /** The size of the head: 1.8 is a gnome. The height stays the same, so a big head stands on a short body. Without it: `1`. */
  head?: number;
  /** The breadth of the body and the limbs. Without it: `1`. */
  wide?: number;
}
```

## Colour

A colour, as `#rrggbb`.

```text
type Colour = string;
```

## Cut

The outline of somebody's clothes.

```text
type Cut =
  /** A shirt and trousers. */
  | "plain"
  /** Open at the front, down to the knee. */
  | "coat"
  /** Closed, down to the ankle. */
  | "robe";
```

## Floor

What the ground is made of.

```text
interface Floor {
  material: Material;
  colour?: Colour;
}
```

## Front

Where the front of a held prop points.

```text
type Front =
  /** Away from whoever holds it, so that others see it. */
  | "away"
  /** To the eyes of whoever holds it. */
  | "holder";
```

## Glow

Light that a prop gives off. It moves with the prop.

```text
interface Glow {
  colour: Colour;
  /** The distance in metres at which it is as bright as a lit room. A candle is 0.5, a lantern 1.5, a bonfire 5. At 0 it shines and lights nothing, which costs no time to draw. */
  reach: number;
}
```

## Head

What is on somebody's head.

```text
type Head = "short" | "long" | "bald" | "hood" | "helmet";
```

## Light

The light on the whole stage.

```text
interface Light {
  /** How thick the air is, from 0 for clear to 1 for fog. Without it: `0`. */
  haze?: number;
  /** Without it: `"day"`. */
  sky?: Sky;
  /** Where the sun or the moon stands: its bearing, and its height in degrees. */
  sun?: [number, number];
}
```

## Material

What a surface is made of. Each has a pattern in its real size, and a colour of its own.

```text
type Material =
  | "brick"
  | "earth"
  | "grass"
  | "snow"
  | "sand"
  | "water"
  | "metal"
  | "cloth"
  /** Smooth and plain. */
  | "plaster"
  /** Rough blocks in rows. */
  | "stone"
  /** Planks that stand up. */
  | "wood"
  /** Round stones in the ground. */
  | "cobbles"
  /** Leaves and needles, seen as a mass. */
  | "leaves"
  /** Rows of tiles on a roof. */
  | "tiles";
```

## Outfit

Other clothes that somebody comes to wear while the scene goes on.

```text
interface Outfit {
  /** When the first thread changes, and when the last one has. A viewer needs most of a second to follow it. */
  start: number;
  end: number;
  /** What a viewer sees of it: where it starts, what moves over what, where it ends. */
  how?: string;
  /** A finished picture of them in these clothes, as a path from the scene file. */
  image?: string;
  /** The person in this version in the movie's library: "ada/gown". The look and the pictures then come from there. */
  is?: string;
  /** Face, hair, build and clothes once the change is done, in the words of `look`. */
  look?: string;
  /** How they look in the film for people from the middle of the change on. */
  wears?: Wears;
}
```

## Scenery

One of several places that a scene goes through without a cut.

```text
interface Scenery {
  /** When the first of it is there, and when nothing is left of the place before. Both are 0 for the first place. */
  start: number;
  end: number;
  /** How the one becomes the other: through a door, round a corner, or before our eyes. */
  how?: string;
  /** A finished picture of the place, as a path from the scene file. */
  image?: string;
  /** The set in the movie's library, and its version: "hotel/night". The look and the pictures then come from there. */
  is?: string;
  /** The place and its light: walls, floor, what stands about, where the light comes from. */
  look?: string;
  sky?: string;
}
```

## Sky

The sky, and the light that comes from it.

```text
type Sky =
  | "day"
  /** A low, warm sun with long shadows. */
  | "golden"
  /** Soft light without shadows. */
  | "overcast"
  /** The blue hour, after the sun is gone. */
  | "dusk"
  /** The moon. */
  | "night";
```

## Wears

How somebody looks in the film for people.

```text
interface Wears {
  /** Without it: `"plain"`. */
  cut?: Cut;
  /** Hair, hood or helmet. */
  hair?: Colour;
  /** Without it: `"short"`. */
  head?: Head;
  legs?: Colour;
  skin?: Colour;
  /** Shirt, coat or robe. */
  top?: Colour;
}
```
