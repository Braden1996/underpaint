# Intent and pacing

[All topics](README.md)

A movie, sequence and scene placement can each set Preferences. A scene uses FilmLanguage. Local fields win. An empty list clears inherited styles. An omitted preference stays open. A beat can override the scene for its interval.

## Attention

What should draw the eye. Withhold keeps the subject back until the end of the interval.

```text
type Attention = "face" | "detail" | "action" | "space" | "withhold";
```

## Beat

Seconds on the performance clock. A cut exactly at either end leaves a hold intact.

```text
interface Beat {
  id: string;
  /** First second of the performance to consider. */
  from: number;
  /** First second outside this beat. Use an actor's clock so it follows the performance. */
  until: number;
  attention?: Attention;
  genre?: Genre;
  /** The person responding in an exchange or sharing the view. */
  listener?: string;
  motion?: CameraMotion;
  purpose?: Purpose;
  rhythm?: Rhythm;
  /** Pass [] to clear an inherited blend. No genre or profile is required. */
  styles?: Blend[];
  /** The person or prop whose part of the story matters here. */
  subject?: string;
  variation?: Variation;
  viewpoint?: Viewpoint;
  /** A private note for the director. Never parsed or sent to a video model. */
  why?: string;
}
```

## Blend

Relative influence within a blend. A missing weight counts as one.

```text
interface Blend {
  name: Profile;
  weight?: number;
}
```

## CameraMotion

The desired movement of the camera, independent of the actors.

```text
type CameraMotion = "still" | "drift" | "follow" | "surge";
```

## FilmLanguage

What a viewer should experience. Beats may overlap and need no corresponding cut.

```text
interface FilmLanguage {
  attention?: Attention;
  beats?: Beat[];
  genre?: Genre;
  motion?: CameraMotion;
  rhythm?: Rhythm;
  /** Pass [] to clear an inherited blend. No genre or profile is required. */
  styles?: Blend[];
  variation?: Variation;
  viewpoint?: Viewpoint;
}
```

## Genre

Break a tie between otherwise equal treatments. Omit when unknown.

```text
type Genre =
  | "drama"
  | "comedy"
  | "thriller"
  | "horror"
  | "action"
  | "adventure"
  | "romance"
  | "fantasy"
  | "documentary"
  | "western"
  | "mystery"
  | "scifi";
```

## Profile

A broad directing preference. A local intention takes priority.

```text
type Profile =
  | "intimate"
  | "observational"
  | "contemplative"
  | "melancholic"
  | "classical"
  | "theatrical"
  | "naturalistic"
  | "documentary"
  | "formalistic"
  | "expressionistic"
  | "dreamlike"
  | "surreal"
  | "kinetic"
  | "immersive"
  | "epic"
  | "heroic"
  | "suspenseful"
  | "paranoid"
  | "claustrophobic"
  | "visceral"
  | "deadpan"
  | "playful"
  | "romantic"
  | "frenetic";
```

## Purpose

What the viewer should have time to understand.

```text
type Purpose = "reaction" | "reveal" | "exchange" | "pursuit" | "action" | "settling";
```

## Rhythm

Hold asks for one continuous view. Fragment welcomes an interruption.

```text
type Rhythm = "hold" | "fragment" | "accelerate" | "settle" | "steady";
```

## Variation

Ask for contrast with the previous beat or preserve a repeated motif.

```text
type Variation = "vary" | "repeat";
```

## Viewpoint

Whose experience should shape the shot. For a shared view name the listener too.

```text
type Viewpoint = "single" | "shared" | "subjective" | "observer";
```

## Preferences

A local value replaces the same field inherited from the movie, sequence or placement.

```text
interface Preferences {
  attention?: Attention;
  genre?: Genre;
  motion?: CameraMotion;
  rhythm?: Rhythm;
  /** Pass [] to clear an inherited blend. No genre or profile is required. */
  styles?: Blend[];
  variation?: Variation;
  viewpoint?: Viewpoint;
}
```
