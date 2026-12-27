# Camera data

[All topics](README.md)

Use world points with fixed and local offsets with route and mount. Every cue lasts for the full shot unless span is given. Overlapping writers of the same channel conflict. A dolly zoom owns distance and lens.

## CameraAnchor

The local origin of a mounted camera.

```text
type CameraAnchor = "eyes" | "head" | "chest" | "prop";
```

## CameraBase

A local point is in metres [right, forward, up]. The camera always starts with the lens of the shot.

```text
type CameraBase =
  /** Frame the subject with the usual size, side, angle, lens and operator. */
  | {
      kind: "subject";
    }
  /** Start at an explicit position, looking at another point. Both are [east, north, up] in metres. */
  | {
      kind: "fixed";
      eye: [number, number, number];
      at: [number, number, number];
    }
  /** Keep an offset in the moving frame of the subject's route. */
  | {
      kind: "route";
      /** Local offset from the subject's framing centre. Positive forward puts the camera in front. */
      offset: [number, number, number];
      /** Follow this many seconds late. Without it: `0`. */
      delay?: number;
      /** Aim this many seconds farther along the route. Without it: `0`. */
      lookAhead?: number;
      /** Seconds either side over which to average the route. Without it: `0`. */
      smoothing?: number;
    }
  /** Ride on a person or prop. Keep the eye outside the host and clear of other geometry. */
  | {
      kind: "mount";
      host: string;
      anchor: CameraAnchor;
      /** Local camera position from the anchor. */
      offset: [number, number, number];
      /** Local point to look at from the same anchor. Without it, aim at the shot's subject. */
      aim?: [number, number, number];
      /** Without it: `"level"`. */
      horizon?: CameraHorizon;
      /** Seconds either side over which to stabilise the camera. Without it: `0`. */
      smoothing?: number;
    }
  /** Include the primary subject plus these people or props. Keep a single focal length. */
  | {
      kind: "group";
      /** Other people or props. Do not list the primary subject again. */
      targets: string[];
      /** Additional fraction to leave at the top. Without it: `0`. */
      headroom?: number;
      /** Fraction of the width and height to leave at each edge. Without it: `0.08`. */
      margin?: number;
      /** Where to place the group's centre, from left and top as fractions of the frame. Without it: `[0.5,0.5]`. */
      screen?: [number, number];
    };
```

## CameraCue

Spans are fractions of the original shot. Angles are signed, in degrees.

```text
type CameraCue =
  /** Clockwise around the aim from above. Angles are unwrapped, so 720 makes two turns. */
  | {
      kind: "orbit";
      degrees: number;
      /** Without it: `"smooth"`. */
      ease?: CameraEase;
      /** Without it: `[0.0,1.0]`. */
      span?: [number, number];
    }
  /** Swing the eye above the aim at a constant distance, keeping the horizon continuous over the pole. */
  | {
      kind: "verticalArc";
      degrees: number;
      /** Without it: `"smooth"`. */
      ease?: CameraEase;
      /** Without it: `[0.0,1.0]`. */
      span?: [number, number];
    }
  /** Multiply the distance from the aim. A ratio of 0.75 moves a quarter of the way in. */
  | {
      kind: "dolly";
      distanceRatio: number;
      /** Without it: `"smooth"`. */
      ease?: CameraEase;
      /** Without it: `[0.0,1.0]`. */
      span?: [number, number];
    }
  /** Move across the picture, positive to camera right. */
  | {
      kind: "truck";
      metres: number;
      /** Without it: `"smooth"`. */
      ease?: CameraEase;
      /** Keep looking at the target. Otherwise the orientation stays fixed. Without it: `false`. */
      holdAim?: boolean;
      /** Without it: `[0.0,1.0]`. */
      span?: [number, number];
    }
  /** Move vertically in the picture, positive up. */
  | {
      kind: "pedestal";
      metres: number;
      /** Without it: `"smooth"`. */
      ease?: CameraEase;
      /** Keep looking at the target. Otherwise the orientation stays fixed. Without it: `false`. */
      holdAim?: boolean;
      /** Without it: `[0.0,1.0]`. */
      span?: [number, number];
    }
  /** Turn the aim to camera right without moving the eye. */
  | {
      kind: "pan";
      degrees: number;
      /** Without it: `"smooth"`. */
      ease?: CameraEase;
      /** Without it: `[0.0,1.0]`. */
      span?: [number, number];
    }
  /** Turn the aim up without moving the eye. */
  | {
      kind: "tilt";
      degrees: number;
      /** Without it: `"smooth"`. */
      ease?: CameraEase;
      /** Without it: `[0.0,1.0]`. */
      span?: [number, number];
    }
  /** Lean clockwise around the viewing direction. */
  | {
      kind: "roll";
      degrees: number;
      /** Without it: `"smooth"`. */
      ease?: CameraEase;
      /** Without it: `[0.0,1.0]`. */
      span?: [number, number];
    }
  /** Finish on this lens in millimetres, without moving the camera. */
  | {
      kind: "zoom";
      lens: number;
      /** Without it: `"smooth"`. */
      ease?: CameraEase;
      /** Without it: `[0.0,1.0]`. */
      span?: [number, number];
    }
  /** Multiply both distance and focal length by the same positive ratio. */
  | {
      kind: "dollyZoom";
      distanceRatio: number;
      /** Without it: `"smooth"`. */
      ease?: CameraEase;
      /** Without it: `[0.0,1.0]`. */
      span?: [number, number];
    };
```

## CameraEase

Start and finish softly or move at constant speed.

```text
type CameraEase = "smooth" | "linear";
```

## CameraHorizon

Stay level relative to the world, or lean with the host.

```text
type CameraHorizon = "level" | "host";
```

## CameraRig

A starting camera and changes over the original shot. Subject and group bases use angle. Only a subject uses side, over and toward.

```text
interface CameraRig {
  base: CameraBase;
  /** Original [from, seconds] in scene time. Set by Underpaint when a take contains only part of a shot. */
  clock?: [number, number];
  /** A finished cue holds its result. Two cues writing the same channel must not overlap. */
  cues?: CameraCue[];
}
```
