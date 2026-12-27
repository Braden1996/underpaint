// Printed from the schema. Do not change this file: run `underpaint init` again after an update.
import type { Build, Front, Outfit, Wears } from "./schema-look.ts";
import type { Voice } from "./schema-sound.ts";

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
  /** Go to a place with the whole body: roll, slide, dive or stumble. It starts from the run or the walk before it. */
  | {
      kind: "stunt";
      stunt: Stunt;
      to: [number, number];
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
      /** When the eyes go back to where they were: a glance. Without it, they stay until the next look. */
      end?: number;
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
  /** Hold a prop until `end`. A free prop drops or follows later position keys from the hand. */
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
      /** The prop to sit, ride or lie on. */
      on?: string;
    }
  /** Speak a line. */
  | {
      kind: "say";
      line: string;
      start: number;
      end: number;
      /** A recording of the line, by its path from the scene. It goes with the request, so that the lips and the voice in the film are those of the recording. */
      file?: string;
      /** How the actor plays it: body, breath, weight and cause. Only the video model reads it. */
      how?: string;
      /** The person that it is said to. They are turned to while it is said. */
      to?: string;
    }
  /** Act: what an actor does that the grey stage does not show, as a sentence without the name. "wipes both palms on the apron". Only the video model and the review read it. */
  | {
      kind: "act";
      does: string;
      start: number;
      end: number;
    };

/** How a hand keeps a prop. */
export type Grip =
  /** It hangs under the hand: a lantern, a bucket, a bag. */
  | "hang"
  /** It points away from the hand by its base: a sword, a gun, a wand. */
  | "point"
  /** It stands upright: a staff, a torch, a cup. */
  | "upright"
  /** By its middle, in front of the hand: a shield, a book. */
  | "middle"
  /** Tucked under the arm, with the hand around the front of the prop. */
  | "tuck";

/** A hand, from the point of view of its owner. */
export type Hand = "left" | "right";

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

/** How a person goes from place to place. */
export type Pace =
  | "stroll"
  | "walk"
  /** A steady run, as for a bus: 2 to 6.5 metres in a second. From somebody who is hunted it looks like a jog. */
  | "run"
  /** Flat out, for their life: 5.5 to 9.5 metres in a second. */
  | "sprint";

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
  build?: Build;
  /** A finished picture of the face from close by, when `image` shows all of them. */
  face?: string;
  /** A finished picture of them, as a path from the scene file. */
  image?: string;
  /** Who or what this is in the movie's library, and in which version: "ada" or "ada/travelling". The look and the picture then come from there, unless they stand here too. */
  is?: string;
  /** Foot height in metres above ground or along the carrier's local up. Put a surface under their feet. */
  lift?: number;
  /** Face, hair, build and clothes in the finished film. For the video model. */
  look?: string;
  /** How they carry themselves when they stand and walk. Without it: `"plain"`. */
  manner?: Manner;
  /** The prop that carries them for the whole scene. Measure `at`, `lift`, `facing` and every walk from the middle of its base. To ride, sit on a saddle that has the same `on`. */
  on?: string;
  /** Other clothes that they come to wear while the camera runs, in order. */
  outfits?: Outfit[];
  /** How they speak in the animatic. Without it they get a voice that no other person of the scene has. */
  voice?: Voice;
  /** Without it: `{"cut":"plain","head":"short"}`. */
  wears?: Wears;
}

/** How a body is held. */
export type Pose =
  | "bow"
  | "crouch"
  | "kneel"
  | "sit"
  /** Astride a saddle or a back, right above the place where they stand, with a leg on each side. */
  | "ride"
  /** On the back. With nothing to lie on, this is also a fall. */
  | "lie"
  /** On the front, with the hips on the floor and the chest up. With `on`, the chest is at the edge ahead of them, and bends down over it as far as a hand has to reach: to haul somebody up. */
  | "prone"
  /** By both hands from the nearest top edge of `on`, with the body below it and the feet against the wall, if there is one. A hand that does something else lets go. After it they come up over the edge. */
  | "hang";

/** The place on somebody that a hand goes to. A thing is touched at its nearest place. */
export type Spot =
  | "head"
  | "chest"
  | "waist"
  /** The nearer shoulder. */
  | "shoulder"
  /** The nearer hand. */
  | "hand"
  /** Keeps the wrist nearest at the catch. If both reach back, each holds the returning arm's wrist. */
  | "wrist";

/** A move with the whole body, from one place to another. The plain guide shows how low and how far it goes, and the words say how a person does it. */
export type Stunt =
  /** Sideways over one shoulder and along the ground, and up again: under a door that comes down. */
  | "roll"
  /** On one hip, with a leg ahead and a hand behind. */
  | "slide"
  /** Headlong, through the air and onto both hands. */
  | "dive"
  /** A foot catches, the body pitches forward, and the next steps save it. */
  | "stumble";
