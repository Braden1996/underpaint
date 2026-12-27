# Shots and legacy cameras

[All topics](README.md)

The lens and size together determine distance. Legacy orbits sweep 35 degrees and cranes change elevation by 22 degrees. A path supplies eye and aim directly. Steadicam and handheld can still add sway. A rig replaces both move and path.

## Angle

How high the camera stands.

```text
type Angle = "ground level" | "low angle" | "eye level" | "high angle" | "overhead" | "dutch";
```

## Event

Something that happens at one moment of a shot and belongs to nobody in the cast: a door bursts, a wolf hits a wall.

```text
interface Event {
  /** The scene's clock. */
  time: number;
  /** What happens and what causes it, as a whole sentence: "The wolf comes out too fast to turn and takes the far wall with its shoulder." */
  what: string;
}
```

## Move

One camera move. A shot with no move is held still.

```text
type Move =
  | "push in"
  | "pull out"
  | "orbit left"
  | "orbit right"
  | "crane up"
  | "crane down"
  | "zoom in"
  | "zoom out"
  | "dolly zoom"
  /** Goes ahead of the subject and looks back, along the way that the subject takes: also round corners. */
  | "lead"
  /** Goes after the subject, along the same way. */
  | "chase";
```

## Operator

Who holds the camera, and so how it follows a subject that moves.

```text
type Operator =
  /** Nothing moves but the planned move. */
  | "locked"
  /** Stands, and turns after the subject. */
  | "tripod"
  /** Rolls along smoothly. */
  | "dolly"
  /** Walks along and floats a little. */
  | "steadicam"
  /** A person holds it. */
  | "handheld";
```

## Shot

One uninterrupted view, from one cut to the next.

```text
interface Shot {
  id: string;
  /** The scene's clock at the first frame. Two shots of the same seconds give coverage. */
  from: number;
  seconds: number;
  /** The person or prop that the shot is about. */
  of: string;
  size: Size;
  /** Focal length in millimetres, on a 36 mm wide sensor. */
  lens: number;
  /** Rules this shot may break, by name, each with the reason. */
  allow?: Record<string, string>;
  /** Without it: `"eye level"`. */
  angle?: Angle;
  /** What happens at one moment and belongs to nobody in the cast, in order of `time`. The prompt puts each one between what people do then. */
  events?: Event[];
  /** A finished picture of the place as this camera sees it, without people, as a path from the scene file. It keeps the room the same after a cut. `underpaint plates` draws what to paint it from. */
  image?: string;
  /** Without it: `[]`. */
  move?: Move[];
  /** Without it: `"tripod"`. */
  operator?: Operator;
  /** The person whose shoulder the camera looks over. */
  over?: string;
  /** The way of a camera that no word describes: through a tunnel, out of somebody's eyes, after a dive. It takes the place of `side`, `angle`, `over`, `toward` and `move`. Two keys or more, in order of `time`. */
  path?: Stand[];
  /** A base and timed camera movements, exclusive with a nonempty `move` or `path`. */
  rig?: CameraRig;
  /** Where the camera stands. Right is the subject's own right. Without it: `"front"`. */
  side?: Side;
  /** What happens in the shot, in a sentence or two. For the video model, which cannot see feelings, faces or weather in a clay film. */
  story?: string;
  /** Whoever the subject deals with. `side` then counts from the way to them, wherever the subject looks, so that every shot of the two stays on one side of the line between them. */
  toward?: string;
  /** Props that are taken away for this shot, as a film crew takes out a wall to make room for the camera. They still throw their shadow, so the light does not change at the cut. */
  without?: string[];
}
```

## Side

Where the camera stands around the subject, clockwise from the front.

```text
type Side = "front" | "front right" | "right" | "back right" | "behind" | "back left" | "left" | "front left";
```

## Size

How much of a person the frame holds.

```text
type Size =
  /** The place, with small people in it. */
  | "establishing"
  /** The body in its place. */
  | "wide"
  /** The whole body. */
  | "full"
  /** From the thighs up. */
  | "medium full"
  /** From the waist up. */
  | "medium"
  /** From the chest up. */
  | "medium close"
  /** The face. */
  | "close"
  /** The eyes, or a detail. */
  | "extreme close";
```

## Stand

Where a camera is at one second, and what it looks at. Places are `[east, north, up]`, in metres.

```text
interface Stand {
  /** The scene's clock. */
  time: number;
  eye: [number, number, number];
  /** The place in the middle of the picture. */
  at: [number, number, number];
  /** Without it, the lens of the shot. */
  lens?: number;
  /** Degrees that the camera leans clockwise, as it sees the picture. */
  roll?: number;
}
```
