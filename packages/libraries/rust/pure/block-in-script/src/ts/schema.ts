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

/** How high the camera stands. */
export type Angle = "ground level" | "low angle" | "eye level" | "high angle" | "overhead" | "dutch";

/** Seconds in which some things, or the whole picture, are out of focus in the guide film. A video model copies what is sharp and works out what is soft, so this is for the moments with the most action. The animatic stays sharp.  Several can overlap: two people as one group, the things that fall round them as another, and a little of the whole picture over both. */
export interface Blur {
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

/** How somebody is built, for a gnome, a goblin or an ogre. */
export interface Build {
  /** The size of the head: 1.8 is a gnome. The height stays the same, so a big head stands on a short body. Without it: `1`. */
  head?: number;
  /** The breadth of the body and the limbs. Without it: `1`. */
  wide?: number;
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

/** How much the guide film shows of some people. Whatever nobody says, Underpaint chooses by itself. The closest one counts, for the shape and for the blur alone: somebody in one shot, then somebody, then a shot, then the whole scene. Of two that are as close, the later one counts. */
export interface Detail {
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

/** The camera and the model must see the same performance. Times are on the scene clock. */
export type Direction =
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
  /** A helper bears the weight at the end of a hang on this edge. */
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

/** Something that happens at one moment of a shot and belongs to nobody in the cast: a door bursts, a wolf hits a wall. */
export interface Event {
  /** The scene's clock. */
  time: number;
  /** What happens and what causes it, as a whole sentence: "The wolf comes out too fast to turn and takes the far wall with its shoulder." */
  what: string;
}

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

/** What the ground is made of. */
export interface Floor {
  material: Material;
  colour?: Colour;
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

/** Where the front of a held prop points. */
export type Front =
  /** Away from whoever holds it, so that others see it. */
  | "away"
  /** To the eyes of whoever holds it. */
  | "holder";

/** Light that a prop gives off. It moves with the prop. */
export interface Glow {
  colour: Colour;
  /** The distance in metres at which it is as bright as a lit room. A candle is 0.5, a lantern 1.5, a bonfire 5. At 0 it shines and lights nothing, which costs no time to draw. */
  reach: number;
}

/** How a hand keeps a prop. */
export type Grip =
  /** It hangs under the hand: a lantern, a bucket, a bag. */
  | "hang"
  /** It points away from the hand by its base: a sword, a gun, a wand. */
  | "point"
  /** It stands upright: a staff, a torch, a cup. */
  | "upright"
  /** By its middle, in front of the hand: a shield, a book. */
  | "middle";

/** A hand, from the point of view of its owner. */
export type Hand = "left" | "right";

/** What is on somebody's head. */
export type Head = "short" | "long" | "bald" | "hood" | "helmet";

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

/** How much a sound matters. Every sound of one level is equally loud. */
export type Level =
  /** The place itself, under everything else. */
  | "bed"
  /** Something that happens. */
  | "main"
  /** The loudest moment of the scene. */
  | "peak";

/** The light on the whole stage. */
export interface Light {
  /** How thick the air is, from 0 for clear to 1 for fog. Without it: `0`. */
  haze?: number;
  /** Without it: `"day"`. */
  sky?: Sky;
  /** Where the sun or the moon stands: its bearing, and its height in degrees. */
  sun?: [number, number];
}

/** The shape that stands for somebody in the guide film. A video model copies what it sees, so each shape shows only what has to come out exactly. */
export type Likeness =
  /** An upright box in their colour: where they are, how big and how high. For a fight, a fall or a rescue. It has no front, so the words have to say which way they face. */
  | "box"
  /** One solid with a head on it, which shows which way they look. For talk, looks and calm moves. */
  | "blob"
  /** A body with arms and legs. The model copies its pose, stiffness and all, so it is for a pose that has to be exact. */
  | "body";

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

/** Optional contact solves. Empty settings leave every original pose untouched. */
export interface Motion {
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
  | "dolly zoom"
  /** Goes ahead of the subject and looks back, along the way that the subject takes: also round corners. */
  | "lead"
  /** Goes after the subject, along the same way. */
  | "chase";

/** The sounds that Underpaint makes by itself. */
export type Noise =
  | "rain"
  | "wind"
  | "birds"
  | "bubbles"
  /** A wood fire that crackles. */
  | "fire"
  /** Many people who talk in a room. */
  | "crowd"
  /** Waves, or water in a harbour. */
  | "water"
  /** A fight of many, some way off. */
  | "battle"
  /** Lava, thunder far away, the ground itself. */
  | "rumble"
  /** The turning of a millstone or a pestle. */
  | "grind"
  /** Drops that fall in a wet place. */
  | "drip"
  /** A slow heartbeat. */
  | "pulse"
  /** Somebody walks. */
  | "steps"
  /** A small animal runs. */
  | "paws"
  /** A horse gallops. */
  | "hooves"
  /** Large wings that beat. */
  | "wings"
  /** Cloth or a banner in the wind. */
  | "cloth"
  /** Small wheels of a clockwork. */
  | "gears"
  /** An iron chain that moves. */
  | "chain"
  /** Rope or wood under load. */
  | "rope"
  /** Stone drags over stone. */
  | "scrape"
  /** Something turns slowly through the air. */
  | "whir"
  /** A low steady tone. */
  | "hum"
  /** A tone that climbs until the sound ends. */
  | "rise"
  /** A wide warm stream of air, as in a flight. */
  | "rush"
  /** Voices that hold a chord. */
  | "choir"
  /** A slow tone of glass. */
  | "glass"
  /** One soft clear note. */
  | "chime"
  /** A church bell. */
  | "bell"
  /** Coins that land. */
  | "coins"
  /** A latch, a button, a lock. */
  | "click"
  /** A fist on wood, or something heavy that is put down. */
  | "knock"
  /** A blade that leaves its sheath. */
  | "draw"
  /** Steel on steel. */
  | "clash"
  /** A heavy hit. */
  | "blow"
  /** A burst that rolls away. */
  | "blast"
  /** A gun. */
  | "shot"
  /** Glass or pottery that breaks. */
  | "shatter"
  /** A twig or a stem. */
  | "snap"
  /** Ice or stone that splits. */
  | "crack"
  /** A great beast. */
  | "roar"
  /** Somebody breathes out. */
  | "breath";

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

/** Other clothes that somebody comes to wear while the scene goes on. */
export interface Outfit {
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
  /** Face, hair, build and clothes in the finished film. For the video model. */
  look?: string;
  /** Without it: `"plain"`. */
  manner?: Manner;
  /** How they carry themselves when they stand and walk. The prop that carries them for the whole scene: a horse, a ship. `at`, `facing` and every walk are then measured from the middle of its base, and their feet are level with that base. To ride, sit on a saddle that has the same `on`. */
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

/** The voices of the reading model. The names are the model's own. */
export type Reader =
  /** British man. */
  | "george"
  /** British man. */
  | "fable"
  /** British man. */
  | "lewis"
  /** British man. */
  | "daniel"
  /** American man. */
  | "michael"
  /** American man. */
  | "fenrir"
  /** American man. */
  | "puck"
  /** American man. */
  | "onyx"
  /** American man. */
  | "echo"
  /** American man. */
  | "eric"
  /** American man. */
  | "liam"
  /** American man. */
  | "adam"
  /** American man, old. */
  | "santa"
  /** British woman. */
  | "emma"
  /** British woman. */
  | "isabella"
  /** British woman. */
  | "alice"
  /** British woman. */
  | "lily"
  /** American woman. */
  | "heart"
  /** American woman. */
  | "bella"
  /** American woman. */
  | "nicole"
  /** American woman. */
  | "aoede"
  /** American woman. */
  | "kore"
  /** American woman. */
  | "sarah"
  /** American woman. */
  | "nova"
  /** American woman. */
  | "sky"
  /** American woman. */
  | "alloy"
  /** American woman. */
  | "jessica"
  /** American woman. */
  | "river";

/** One of several places that a scene goes through without a cut. */
export interface Scenery {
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

/** One sound of the scene. The animatic plays it and writes its caption. */
export interface Sound {
  /** The scene's clock when it starts. Below 0 it goes on from the scene before. */
  start: number;
  /** What a reader is told, in a few words and without brackets: "hammer hits the shield". Without it the sound is only heard, as the second layer of one that has a caption. */
  caption?: string;
  /** When it ends. Without it a hit rings out, and a sound that goes on lasts to the end of the scene. */
  end?: number;
  /** A recording, as a path from the scene file. When it is there, it takes the place of `like`. */
  file?: string;
  /** How the finished sound has to be, for whoever makes or looks for it. */
  how?: string;
  /** Without it: `"main"`. */
  level?: Level;
  /** What Underpaint makes for it, all at once: `["steps", "wind"]`. */
  like?: Noise[];
  /** The person or prop that it comes from. It is then heard from their side of the picture, and softer from far away. */
  of?: string;
}

/** The place on somebody that a hand goes to. A thing is touched at its nearest place. */
export type Spot =
  | "head"
  | "chest"
  | "waist"
  /** The nearer shoulder. */
  | "shoulder"
  /** The nearer hand. */
  | "hand"
  /** Closes the hand round the nearer wrist. When two people do this to each other, each holds the wrist of the other. */
  | "wrist";

/** Where a camera is at one second, and what it looks at. Places are `[east, north, up]`, in metres. */
export interface Stand {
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

/** The voice of a person in the animatic. A model on this computer reads their lines with it. */
export interface Voice {
  /** The reader that comes closest. */
  like: Reader;
  /** How the voice of the finished film has to be: "an old man, warm, sure of himself". */
  how?: string;
  /** Below 1 the voice is deeper and comes from a larger body, above 1 it is higher and from a smaller one. From 0.7 to 1.4. Without it: `1`. */
  pitch?: number;
}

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

/** Somebody or something in the library. */
export interface Entry {
  id: string;
  kind: Kind;
  /** What is the same in every version. It goes into every request, word for word. */
  look: string;
  /** What went wrong before, or would be wrong. */
  avoid?: string[];
  /** What must be true in every picture: "the scar is on her left hand". */
  keep?: string[];
  /** Pictures that hold for every version, such as a face. */
  pictures?: Reference[];
  /** Outfits and ages of a person, states of a prop, hours and weather of a set, by their names. */
  versions?: Record<string, Version>;
}

/** What something in the library is. */
export type Kind =
  | "prop"
  /** Somebody whom the viewer has to know again. */
  | "character"
  /** A group of people whom nobody has to know again. Its versions are different faces and clothes. */
  | "extras"
  /** A place with everything that stands in it. */
  | "set";

/** How a picture was made, so that somebody can make the next one. */
export interface Made {
  /** What it cost, with the unit: "2 credits". */
  cost?: string;
  /** The pictures that it was made from. */
  from?: string[];
  prompt?: string;
  /** The model and its settings, or the camera. */
  with?: string;
}

/** A scene with a setting or a style of its own. It says only what differs from its sequence. */
export interface Own {
  file: string;
  setting?: Setting;
  style?: Style;
}

/** A scene in its place in the movie: the name of its file, or the name with what only this scene has. */
export type Placed = string | Own;

/** One picture, with one job. It shows one view: a model copies a page of several views as a grid. */
export interface Reference {
  /** Its path from the movie file. */
  file: string;
  shows: Shows;
  /** Whether it goes to a video model. Without it, the picture is only a try. */
  chosen?: boolean;
  made?: Made;
  note?: string;
}

/** Scenes that follow each other and share a setting. */
export interface Sequence {
  id: string;
  scenes: Placed[];
  setting?: Setting;
  /** Only what differs from the style of the movie. */
  style?: Style;
}

/** Where and when something happens. */
export interface Setting {
  /** The time of the day and of the year. */
  hour?: string;
  pictures?: Reference[];
  place?: string;
  sky?: string;
  weather?: string;
}

/** The one job of a picture. */
export type Shows =
  | "back"
  | "place"
  | "sky"
  /** Who it is. */
  | "face"
  /** All of it, from the front: the build and the clothes. */
  | "whole"
  /** One part from close by. */
  | "detail"
  /** A finished frame of the film, in the shape of the film. */
  | "frame";

/** How a movie is made and photographed, whatever it shows. Underpaint suggests none of it. Say what a camera crew would have to know, and leave out what does not matter. */
export interface Style {
  /** What must never be in it. For whoever makes a picture. It does not go to a video model, which often films what it is told to leave out. */
  avoid?: string;
  /** The few colours, and how strong they are. */
  colour?: string;
  /** The lenses and how the camera is held. */
  lens?: string;
  /** Where the light comes from, and how hard it is. */
  light?: string;
  /** What the film is made of: "live action on 16 mm film", "stop motion with felt puppets". */
  medium?: string;
  /** Frames that show the style. */
  pictures?: Reference[];
  /** Grain, skin, cloth, dust: what surfaces look like up close. */
  texture?: string;
}

/** One way that somebody or something looks. */
export interface Version {
  /** Only what this version adds: the clothes, the broken seal, the snow. */
  look: string;
  pictures?: Reference[];
}

/** One scene: a stage, the people on it, and the shots that film them. */
export interface Scene {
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

/** A movie: what `movie.ts` or `movie.json` holds, beside the scenes. Everything in it may be left out. */
export interface Movie {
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
