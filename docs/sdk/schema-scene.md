# Guide, motion and commitments

[All topics](README.md)

These fields belong to [Scene](schema.md). Guide blur changes the rehearsal sent to a model. Expect and Direction express requirements. See [worked motion settings](moving.md) for runner, hand and animal contacts.

## Blur

Seconds in which some things, or the whole picture, are out of focus in the guide film. A video model copies what is sharp and works out what is soft, so this is for the moments with the most action. The animatic stays sharp. Several can overlap: two people as one group, the things that fall round them as another, and a little of the whole picture over both.

```text
interface Blur {
  /** The scene's clock. It is at its softest from `start` to `end`. */
  start: number;
  end: number;
  /** What really happens there. The prompt says it, because the film no longer shows it: "the corridor turns on its side, and they run on along the wall, feet on the wallpaper". */
  does: string;
  /** How soft, from 0 to 1. At 1 a person is a block of room without a pose. 0 keeps them sharp where Underpaint would choose a soft shape by itself, and `does` then says why. Without it: `0.8`. */
  amount?: number;
  /** Seconds in which it comes before `start`, and goes after `end`. Without it: `0.5`. */
  ease?: number;
  /** Whether the head keeps its form, with a soft edge, and only the body melts. For a close-up, where a sharp body is filmed with the outline of the solid. Underpaint chooses it there by itself. */
  head?: boolean;
  /** The people and props that go soft together, as one group. A prop takes along what is on it. Without any name it is the whole picture. */
  of?: string[];
  /** The one shot that it is for, by its name. Without it, every shot that films these seconds is soft. */
  shot?: string;
  /** The most metres that a body reaches up from its lowest place, for somebody who scrambles, crawls or goes down on their knees where the solid stands upright. */
  tall?: number;
}
```

## Detail

How much the guide film shows of some people. Whatever nobody says, Underpaint chooses by itself. The closest one counts, for the shape and for the blur alone: somebody in one shot, then somebody, then a shot, then the whole scene. Of two that are as close, the later one counts.

```text
interface Detail {
  /** How soft the edges are, from 0 to 1, all the time. It does not change the shape. 0 keeps them sharp also where Underpaint would blur them. For a few seconds of a shot, use `blurs`. */
  blur?: number;
  /** The people that it is about. Without any name it is everybody. A prop may stand here for its blur. */
  of?: string[];
  shape?: Likeness;
  /** The one shot that it is for, by its name. Without it, every shot. */
  shot?: string;
  /** Why it is so. For people, and not for the video model. */
  why?: string;
}
```

## Direction

The camera and the model must see the same performance. Times are on the scene clock.

```text
type Direction =
  /** Keep the dimensions fixed, and bound travel in metres per second, including through a cut. */
  | {
      kind: "fixed";
      what: string;
      speed: number;
    }
  /** A person must keep running right up to this cause. */
  | {
      kind: "runThrough";
      who: string;
      cause: string;
    }
  /** The helper keeps a palm within 4 cm of a wrist throughout the grip spanning the end of this hang. */
  | {
      kind: "assist";
      who: string;
      by: string;
      edge: string;
    }
  /** The waist stays above this surface throughout the interval. */
  | {
      kind: "support";
      who: string;
      on: string;
      start: number;
      end: number;
    }
  /** The centre of a prop follows the carrier until release. Distance in metres from the chest. */
  | {
      kind: "carry";
      who: string;
      what: string;
      start: number;
      end: number;
      distance: number;
    }
  /** The speaker must be visible even for a line with no recording. */
  | {
      kind: "onCamera";
      who: string;
    }
  /** Require a named person at a particular standing height in metres. */
  | {
      kind: "cast";
      who: string;
      height: number;
    };
```

## Expect

One thing that has to be true. Shots are named by their id.

```text
type Expect =
  /** Somebody or something can be seen for at least this share of the shot. */
  | {
      kind: "sees";
      shot: string;
      what: string;
      /** Without it: `0.9`. */
      least?: number;
    }
  /** Somebody or something is never in the picture. */
  | {
      kind: "hides";
      shot: string;
      what: string;
    }
  /** The camera sees a face, and not a profile or the back of a head, for most of the shot. */
  | {
      kind: "showsFace";
      shot: string;
      who: string;
    }
  /** The front of a prop can be read: it is turned to the camera and large enough. For a letter, a dial or a sign. */
  | {
      kind: "reads";
      shot: string;
      what: string;
    }
  /** In the picture, one is left of the other for the whole shot. */
  | {
      kind: "leftOf";
      shot: string;
      what: string;
      of: string;
    }
  /** How tall it is in the picture, as a share of the picture's height, in the middle of the shot. */
  | {
      kind: "fills";
      shot: string;
      what: string;
      least: number;
      most: number;
    }
  /** Which way it goes in the picture, from the first frame to the last. */
  | {
      kind: "goes";
      shot: string;
      what: string;
      way: Way;
    }
  /** How high the camera is, in metres above the ground, for the whole shot. */
  | {
      kind: "cameraHeight";
      shot: string;
      least: number;
      most: number;
    }
  /** Two people or props are at most this many metres apart. */
  | {
      kind: "near";
      who: string;
      to: string;
      within: number;
      time: number;
    }
  /** The face of somebody points at somebody or something. */
  | {
      kind: "faces";
      who: string;
      to: string;
      time: number;
    }
  /** A prop is in somebody's hand. */
  | {
      kind: "holds";
      who: string;
      prop: string;
      time: number;
    }
  /** A close call: something with a `body` falls or slides past somebody, and the nearest that it comes to their skin is between these metres. When it is not, `check` works out the second at which its cause has to come. */
  | {
      kind: "misses";
      what: string;
      who: string;
      /** Without it: `0.03`. */
      least?: number;
      /** Without it: `0.4`. */
      most?: number;
    };
```

## Likeness

The shape that stands for somebody in the guide film. A video model copies what it sees, so each shape shows only what has to come out exactly.

```text
type Likeness =
  /** An upright box in their colour: where they are, how big and how high. For a fight, a fall or a rescue. It has no front, so the words have to say which way they face. */
  | "box"
  /** One solid with a head on it, which shows which way they look. For talk, looks and calm moves. */
  | "blob"
  /** A body with arms and legs. The model copies its pose, stiffness and all, so it is for a pose that has to be exact. */
  | "body";
```

## Motion

Optional contact solves. Empty settings leave every original pose untouched.

```text
interface Motion {
  /** Keep the balls of the named runners' feet planted during recorded stance. */
  feet?: string[];
  /** Close small reachable gaps in scripted hand contacts. Without it: `false`. */
  hands?: boolean;
  /** Fit the four legs of these named beasts to their moving supports. */
  paws?: string[];
  /** Preserve the original human stride in each interval of scene seconds around impacts. */
  protect?: [number, number][];
  /** Coordinate the running gait, pelvis and arm swing of these performers. */
  stride?: string[];
}
```

## Way

A way in the picture.

```text
type Way = "left" | "right" | "nearer" | "farther";
```
