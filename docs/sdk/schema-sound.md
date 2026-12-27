# Voices and sounds

[All topics](README.md)

Use the scene clock for sound cues, including those that accompany an action.

## Level

How much a sound matters. Every sound of one level is equally loud.

```text
type Level =
  /** The place itself, under everything else. */
  | "bed"
  /** Something that happens. */
  | "main"
  /** The loudest moment of the scene. */
  | "peak";
```

## Noise

The sounds that Underpaint makes by itself.

```text
type Noise =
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
```

## Reader

The voices of the reading model. The names are the model's own.

```text
type Reader =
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
```

## Sound

One sound of the scene. The animatic plays it and writes its caption.

```text
interface Sound {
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
```

## Voice

The voice of a person in the animatic. A model on this computer reads their lines with it.

```text
interface Voice {
  /** The reader that comes closest. */
  like: Reader;
  /** How the voice of the finished film has to be: "an old man, warm, sure of himself". */
  how?: string;
  /** Below 1 the voice is deeper and comes from a larger body, above 1 it is higher and from a smaller one. From 0.7 to 1.4. Without it: `1`. */
  pitch?: number;
}
```
