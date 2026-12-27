// Printed from the schema. Do not change this file: run `underpaint init` again after an update.
import type { Hand, Spot } from "./schema-cast.ts";
import type { Colour, Glow, Material } from "./schema-look.ts";

/** A real weight. The prop then rests, falls, swings and is pushed as physics says, together with all that is `on` it, and needs no `moves`. The guide film shows it a little soft while it falls, so that the video model finds the detail. */
export interface Body {
  /** The share of its speed that it bounces back with. Keep it low: the video model bounces things in its own way. Without it: `0.05`. */
  bounce?: number;
  /** It breaks when it hits something at this speed, in metres in a second: a vase at 2, a chair at 6. */
  breaks?: number;
  /** How well it holds on to what it lies on: ice is 0.05, wood 0.5, rubber 1. Without it: `0.5`. */
  grip?: number;
  /** What it hangs from, turns on or slides along. */
  joint?: Joint;
  /** How soft the guide film shows it at its fastest, from 0 to 1. Without it: `0.45`. */
  soft?: number;
  /** The cause that sets it free. Until then nothing moves it. */
  until?: string;
  /** Kilograms. Without it, what a thing of this size and material weighs, hollow as furniture is. */
  weight?: number;
}

/** One thing that happens, and that other things answer to: gravity turns, somebody kicks a wedge out, a wolf comes through a wall. What waits for it does nothing before it. */
export interface Cause {
  id: string;
  /** The scene's clock. */
  at: number;
  /** What happens, as a whole sentence: "The floor of the corridor rolls away to the left." */
  does: string;
  /** The cause that this one follows from. It cannot come before it. */
  after?: string;
  /** The people who notice it. Each of them has to do something about it, and only after it. */
  answers?: string[];
  /** The person who does it. They have to be able to reach `of` at that second. */
  by?: string;
  /** Which way everything falls from then on. */
  gravity?: Pull;
  /** The person or the prop that it happens to, or that does it by itself. */
  of?: string;
  /** A push that `of` gets, as metres in a second it goes east, north and up. It needs a `body`. */
  push?: [number, number, number];
}

/** One form of the plain guide. It goes along with its prop, and is measured from the middle of the base of that prop. */
export interface Form {
  /** Width, depth and height. */
  size: [number, number, number];
  /** The middle of its base: right and ahead. Without it: `[0.0,0.0]`. */
  at?: [number, number];
  /** A colour of its own, for something that plays a part: the words then call it by that colour. Without it, it is grey. */
  colour?: Colour;
  /** Without it: `0`. */
  lift?: number;
  /** Without it: `"block"`. */
  shape?: Shape;
  /** How far its top leans, in degrees: forward, and then to its right. */
  tilt?: [number, number];
}

/** What keeps a body from going where it likes. */
export type Joint =
  /** It hangs by the middle of its top: a lamp on a chain, a painting on a wire. */
  | {
      kind: "hang";
      /** Metres from its top to the hook. */
      long: number;
      /** It tears off when it is pulled with this many times its own weight. */
      holds?: number;
    }
  /** It goes only along a line, as a stone door does in its grooves: east, north and up. */
  | {
      kind: "rail";
      along: [number, number, number];
    }
  /** It turns round one of its side edges, as a door does. */
  | {
      kind: "hinge";
      /** The edge that does not move, as seen from the back of the prop. */
      side: Hand;
    };

/** Where a prop is at one second. It goes smoothly from one to the next, and what a key does not say goes on between the keys that say it. */
export interface Key {
  /** The scene's clock. */
  time: number;
  at?: [number, number];
  /** Bearings are not cut at 360: from 0 to 720 it turns round twice. */
  facing?: number;
  lift?: number;
  /** The share of its glow that it gives: 0 is out, and 1 is all of it. */
  shine?: number;
  size?: [number, number, number];
  tilt?: [number, number];
}

/** A plain form that stands in for a wall, a door, a table or a tree. */
export interface Prop {
  id: string;
  /** The middle of its base. */
  at: [number, number];
  /** Width, depth and height. Width is along east and depth along north, until `facing` turns it. */
  size: [number, number, number];
  /** What its other side looks like: "blank paper". */
  back?: string;
  /** Its real weight. Physics then says how it rests, falls, swings and slides. */
  body?: Body;
  /** In place of the usual colour of the material. */
  colour?: Colour;
  /** How it moves in the finished film: "gallops, with its mane in the wind". For the video model, which does not see it in the plain guide. */
  does?: string;
  /** The bearing that its front points along. Without it: `0`. */
  facing?: number;
  /** What only its front has, for a thing with two sides: "the red wax seal". The prompt then says in every shot which side the camera sees. */
  front?: string;
  glow?: Glow;
  /** What stands in the plain guide for it and for every prop on it: one solid with a clear front. A model copies the legs and the wings that it sees. An empty list leaves it out of the guide. */
  guide?: Form[];
  /** A finished picture of it, as a path from the scene file. */
  image?: string;
  /** Who or what this is in the movie's library, and in which version: "ada" or "ada/travelling". The look and the picture then come from there, unless they stand here too. */
  is?: string;
  /** The height of its base above the ground. Without it: `0`. */
  lift?: number;
  /** What it is and how it looks in the finished film. For the video model. */
  look?: string;
  /** Without it: `"plaster"`. */
  material?: Material;
  /** What moves it when its `moves` do: "its engine", "a spell". Whatever has no such thing falls, and needs a `body`. */
  movedBy?: string;
  /** How it moves by itself: a gem that lights, a dial that turns, a ship. In order of `time`. */
  moves?: Key[];
  /** The prop or the person that carries it. `at`, `lift` and `facing` are then measured from the middle of the base of that prop, or from the `spot` on that person: right, ahead and up. */
  on?: string;
  /** Without it: `"block"`. */
  shape?: Shape;
  /** The place on the person that carries it: ears go on the head, a pack goes on the chest. `hand` is the right one. */
  spot?: Spot;
  /** How far its top leans, in degrees round the middle of its base: forward along `facing`, and then to its right. `[90, 0]` lies on its front, and `[180, 0]` hangs down from its base. */
  tilt?: [number, number];
}

/** The way that things fall. */
export interface Pull {
  /** East, north and up. `[0, 0, -1]` is as usual, `[1, 0, 0]` makes a wall in the east the floor, and `[0, 0, 0]` lets everything float. Its length is how strong it is: 1 is that of the earth. */
  down: [number, number, number];
  /** Seconds in which it gets there. Without it: `0`. */
  over?: number;
}

/** The form of a prop inside its size. */
export type Shape =
  | "block"
  | "ball"
  /** Stands on its round end. */
  | "cylinder"
  /** Stands on its round end, with the point up. */
  | "cone"
  /** A round tube that lies flat. Its height is how thick the tube is. */
  | "ring"
  /** Two slopes that meet in a ridge along its width. */
  | "roof";
