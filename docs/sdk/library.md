# Movie and library helpers

[All topics](README.md)

Export a movie from movie.ts beside the scenes. Reuse a Kept entry through its as() method. The About type on this page describes one library entry.

## Kept

Somebody or something in the library. A scene takes it with `as`.

```text
type Kept<Versions extends string = string> = Entry & {
  /** In one of its versions, or without one: `actor("ada", { ...ada.as("shop"), height: 1.7, at: [0, 1], facing: 0 })`. */
  as: (version?: Versions) => { is: string };
};
```

## character

Somebody whom the viewer has to know again. The versions are outfits and ages.

```text
character<Versions extends string = never>(id: string, about: About<Versions>): Kept<Versions>
```

## extras

People whom nobody has to know again: a crowd, the guests, the guards. The versions are different faces and clothes.

```text
extras<Versions extends string = never>(id: string, about: About<Versions>): Kept<Versions>
```

## thing

A thing. The versions are its states: sealed, opened, burnt. `prop` puts it on a stage.

```text
thing<Versions extends string = never>(id: string, about: About<Versions>): Kept<Versions>
```

## set

A place with everything in it. The versions are hours and weather. A scene names it as its `place`.

```text
set<Versions extends string = never>(id: string, about: About<Versions>): Kept<Versions>
```

## chosen

A picture that goes to the video model.

```text
chosen(file: string, shows: Shows, more: More = {}): Reference
```

## tried

A picture that nobody has chosen yet.

```text
tried(file: string, shows: Shows, more: More = {}): Reference
```

## sequence

Scenes that share a setting, in the order of the movie.

```text
sequence(id: string, about: Omit<Sequence, "id">): Sequence
```

## movie

The movie, as the file `movie.ts` exports it.

```text
movie(about: Movie): Movie
```

## About (local type)

Everything about an entry but its name and what it is.

```text
type About<Versions extends string> = Omit<Entry, "id" | "kind" | "versions"> & {
  versions?: Record<Versions, NonNullable<Entry["versions"]>[string]>;
};
```

## More (local type)

```text
type More = Pick<Reference, "note" | "made">;
```
