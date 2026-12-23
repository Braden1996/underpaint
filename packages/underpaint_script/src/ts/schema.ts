// Printed from the schema. Do not change this file: run `underpaint init` again after an update.

/** One thing a person does. */
export type Action =
  /** Go to a place in a straight line. */
  | {
      kind: "walk";
      to: [number, number];
      pace: Pace;
      start: number;
      end: number;
      /** How the actor plays it: body, breath, weight and cause. Only the video model reads it. */
      how?: string;
    }
  /** Turn the head, and then the body, to a person or a prop. */
  | {
      kind: "look";
      at: string;
      start: number;
      /** How the actor plays it: body, breath, weight and cause. Only the video model reads it. */
      how?: string;
    }
  /** Face a bearing, while standing. */
  | {
      kind: "turn";
      to: number;
      start: number;
      /** How the actor plays it: body, breath, weight and cause. Only the video model reads it. */
      how?: string;
    }
  /** Keep a prop in one hand. A prop that lies somewhere is picked up at `start`, and falls at `end`. */
  | {
      kind: "hold";
      prop: string;
      hand: Hand;
      start: number;
      end: number;
      /** Where its front points. A gift keeps its place in the air: what faced the giver faces away from the taker. Without it: `"away"`. */
      front?: Front;
      /** Without it: `"hang"`. */
      grip?: Grip;
      /** How the actor plays it: body, breath, weight and cause. Only the video model reads it. */
      how?: string;
    }
  /** Put a hand on somebody or something. The hand is there from `start` to `end`. */
  | {
      kind: "reach";
      at: string;
      hand: Hand;
      start: number;
      end: number;
      /** How the actor plays it: body, breath, weight and cause. Only the video model reads it. */
      how?: string;
      /** Without it: `"chest"`. */
      spot?: Spot;
    }
  /** Hand over a prop that this person holds. Both hands are on it at `start`. */
  | {
      kind: "give";
      prop: string;
      to: string;
      start: number;
      /** The hand that takes it. Without it: `"right"`. */
      hand?: Hand;
      /** How the actor plays it: body, breath, weight and cause. Only the video model reads it. */
      how?: string;
    }
  /** Do something to a prop that this person holds, so that it is different from then on: turn it over, open it, light it, break it. Every later shot is told how it looks now. */
  | {
      kind: "change";
      prop: string;
      /** What the hands do, as a sentence without the name: "breaks the seal with a thumb and unfolds the letter". */
      does: string;
      start: number;
      end: number;
      /** Where its front points when it is done. Without it, nothing turns. */
      front?: Front;
      /** How it looks from then on: "open, creased in three, the broken seal at its edge". It takes the place of `front` and `back` of the prop. */
      look?: string;
    }
  /** Hit somebody or something, with the hand or with what it holds. It lands at `start`. */
  | {
      kind: "strike";
      at: string;
      hand: Hand;
      start: number;
      /** How the actor plays it: body, breath, weight and cause. Only the video model reads it. */
      how?: string;
      /** Without it: `"chest"`. */
      spot?: Spot;
    }
  /** Swing a door or a lid round its side edge. The hand is on it at `start`. */
  | {
      kind: "open";
      prop: string;
      hand: Hand;
      /** The edge that does not move, as seen from the back of the prop. */
      hinge: Hand;
      /** How far it turns, clockwise from above. */
      degrees: number;
      start: number;
      end: number;
      /** How the actor plays it: body, breath, weight and cause. Only the video model reads it. */
      how?: string;
    }
  /** Take a pose at `start`, and leave it at `end`. */
  | {
      kind: "pose";
      pose: Pose;
      start: number;
      end: number;
      /** How the actor plays it: body, breath, weight and cause. Only the video model reads it. */
      how?: string;
      /** The prop to sit on. */
      on?: string;
    }
  /** Speak a line. */
  | {
      kind: "say";
      line: string;
      start: number;
      end: number;
      /** How the actor plays it: body, breath, weight and cause. Only the video model reads it. */
      how?: string;
    }
  /** Act: what an actor does that the grey stage does not show, as a sentence without the name. "wipes both palms on the apron". Only the video model and the review read it. */
  | {
      kind: "act";
      does: string;
      start: number;
      end: number;
    };

/** How high the camera stands. */
export type Angle = "ground level" | "low angle" | "eye level" | "high angle" | "overhead" | "dutch";

/** A colour, as `#rrggbb`. */
export type Colour = string;

/** The outline of somebody's clothes. */
export type Cut =
  /** A shirt and trousers. */
  | "plain"
  /** Open at the front, down to the knee. */
  | "coat"
  /** Closed, down to the ankle. */
  | "robe";

/** One thing that has to be true. Shots are named by their id. */
export type Expect =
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
    };

/** What the ground is made of. */
export interface Floor {
  material: Material;
  colour?: Colour;
}

/** Where the front of a held prop points. */
export type Front =
  /** Away from whoever holds it, so that others see it. */
  | "away"
  /** To the eyes of whoever holds it. */
  | "holder";

/** Light that a prop gives off. It moves with the prop. */
export interface Glow {
  colour: Colour;
  /** The distance in metres at which it is as bright as a lit room. A candle is 0.5, a lantern 1.5, a bonfire 5. */
  reach: number;
}

/** How a hand keeps a prop. */
export type Grip =
  /** It hangs under the hand: a lantern, a bucket, a bag. */
  | "hang"
  /** It points away from the hand by its base: a sword, a gun, a wand. */
  | "point"
  /** It stands upright: a staff, a torch, a cup. */
  | "upright";

/** A hand, from the point of view of its owner. */
export type Hand = "left" | "right";

/** What is on somebody's head. */
export type Head = "short" | "long" | "bald" | "hood" | "helmet";

/** The light on the whole stage. */
export interface Light {
  /** How thick the air is, from 0 for clear to 1 for fog. Without it: `0`. */
  haze?: number;
  /** Without it: `"day"`. */
  sky?: Sky;
  /** Where the sun or the moon stands: its bearing, and its height in degrees. */
  sun?: [number, number];
}

/** How somebody stands and walks. Each one is a recording of a real person. */
export type Manner =
  | "plain"
  | "angry"
  /** Broad and slow, with the arms held off a big body. */
  | "heavy"
  /** Bent forward, with quick steps. */
  | "hurried"
  /** Bent, with short and careful steps. */
  | "old"
  /** The chest out and the head high. */
  | "proud"
  /** The head down and the arms loose. */
  | "sad"
  /** Unsteady, also when standing. */
  | "drunk"
  /** Spares the left leg. */
  | "limping";

/** What a surface is made of. Each has a pattern in its real size, and a colour of its own. */
export type Material =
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

/** One camera move. A shot with no move is held still. */
export type Move =
  | "push in"
  | "pull out"
  | "orbit left"
  | "orbit right"
  | "crane up"
  | "crane down"
  | "zoom in"
  | "zoom out"
  | "dolly zoom";

/** Who holds the camera, and so how it follows a subject that moves. */
export type Operator =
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

/** How a person goes from place to place. */
export type Pace = "stroll" | "walk" | "run";

/** One person on the stage. */
export interface Performer {
  id: string;
  /** Standing height. */
  height: number;
  /** Where they stand when the scene starts. */
  at: [number, number];
  /** The bearing they face when the scene starts. */
  facing: number;
  /** What they do, in order of `start`. Without it: `[]`. */
  actions?: Action[];
  /** A finished picture of them, as a path from the scene file. */
  image?: string;
  /** Face, hair, build and clothes in the finished film. For the video model. */
  look?: string;
  /** How they carry themselves when they stand and walk. Without it: `"plain"`. */
  manner?: Manner;
  /** Without it: `{"cut":"plain","head":"short"}`. */
  wears?: Wears;
}

/** How a body is held. */
export type Pose =
  | "bow"
  | "crouch"
  | "kneel"
  | "sit"
  /** On the back. With nothing to lie on, this is also a fall. */
  | "lie";

/** A plain form that stands in for a wall, a door, a table or a tree. */
export interface Prop {
  id: string;
  /** The middle of its base. */
  at: [number, number];
  /** Width, depth and height. Width is along east and depth along north, until `facing` turns it. */
  size: [number, number, number];
  /** What its other side looks like: "blank paper". */
  back?: string;
  /** In place of the usual colour of the material. */
  colour?: Colour;
  /** The bearing that its front points along. Without it: `0`. */
  facing?: number;
  /** What only its front has, for a thing with two sides: "the red wax seal". The prompt then says in every shot which side the camera sees. */
  front?: string;
  glow?: Glow;
  /** A finished picture of it, as a path from the scene file. */
  image?: string;
  /** The height of its base above the ground. Without it: `0`. */
  lift?: number;
  /** What it is and how it looks in the finished film. For the video model. */
  look?: string;
  /** Without it: `"plaster"`. */
  material?: Material;
  /** Without it: `"block"`. */
  shape?: Shape;
}

/** The form of a prop inside its size. */
export type Shape =
  | "block"
  | "ball"
  /** Stands on its round end. */
  | "cylinder"
  /** Stands on its round end, with the point up. */
  | "cone"
  /** Two slopes that meet in a ridge along its width. */
  | "roof";

/** One uninterrupted view, from one cut to the next. */
export interface Shot {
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
  /** A finished picture of the place as this camera sees it, without people, as a path from the scene file. It keeps the room the same after a cut. `underpaint plates` draws what to paint it from. */
  image?: string;
  /** Without it: `[]`. */
  move?: Move[];
  /** Without it: `"tripod"`. */
  operator?: Operator;
  /** The person whose shoulder the camera looks over. */
  over?: string;
  /** Where the camera stands. Right is the subject's own right. Without it: `"front"`. */
  side?: Side;
  /** What happens in the shot, in a sentence or two. For the video model, which cannot see feelings, faces or weather in a clay film. */
  story?: string;
  /** Whoever the subject deals with. `side` then counts from the way to them, wherever the subject looks, so that every shot of the two stays on one side of the line between them. */
  toward?: string;
  /** Props that are taken away for this shot, as a film crew takes out a wall to make room for the camera. They still throw their shadow, so the light does not change at the cut. */
  without?: string[];
}

/** Where the camera stands around the subject, clockwise from the front. */
export type Side = "front" | "front right" | "right" | "back right" | "behind" | "back left" | "left" | "front left";

/** How much of a person the frame holds. */
export type Size =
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

/** The sky, and the light that comes from it. */
export type Sky =
  | "day"
  /** A low, warm sun with long shadows. */
  | "golden"
  /** Soft light without shadows. */
  | "overcast"
  /** The blue hour, after the sun is gone. */
  | "dusk"
  /** The moon. */
  | "night";

/** The place on somebody that a hand goes to. A thing is touched at its nearest place. */
export type Spot =
  | "head"
  | "chest"
  | "waist"
  /** The nearer shoulder. */
  | "shoulder"
  /** The nearer hand. */
  | "hand";

/** A way in the picture. */
export type Way = "left" | "right" | "nearer" | "farther";

/** How somebody looks in the film for people. */
export interface Wears {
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

/** One scene: a stage, the people on it, and the shots that film them. */
export interface Scene {
  /** The scene format, always 1 for now. */
  version: number;
  /** A short name in kebab-case, used for file names. */
  id: string;
  /** Frames in each second of the finished film. */
  fps: number;
  /** The people, and what each one does. Without it: `[]`. */
  cast?: Performer[];
  /** What must be true when the scene is filmed. `check` proves each one. */
  expect?: Expect[];
  /** Without it: `{"material":"earth"}`. */
  ground?: Floor;
  /** A finished picture of the place and the light, as a path from the scene file. */
  image?: string;
  /** Without it: `{"haze":0.0,"sky":"day"}`. */
  light?: Light;
  /** How the finished film looks: the place, the light and the style. For the video model. */
  look?: string;
  /** The width and height of the film in pixels. Both are even. Without it: `[1280,536]`. */
  picture?: [number, number];
  /** Walls, doors, tables and everything else that does not act. Without it: `[]`. */
  props?: Prop[];
  /** The shots in the order they are cut together. Without it: `[]`. */
  shots?: Shot[];
}
