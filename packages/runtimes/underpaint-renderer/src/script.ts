import { useEffect, useMemo, useRef, useState } from "react";

import type { Desk } from "./desk.ts";
import type { Library } from "./library.ts";
import { type Movie, movieOf } from "./movie.ts";
import { type Contents, find, type Source } from "./source.ts";
import { begin } from "./begin.ts";

/** Milliseconds between two looks at the folder. */
const LOOK = 600;

interface Read {
  title: string;
  desks: Desk[];
  /** What is wrong with a script, by its name. */
  faults: ReadonlyMap<string, string>;
}

interface Found {
  movie: Movie | undefined;
  source: Source | undefined;
  /** The scene to begin with. */
  first: string | undefined;
  faults: ReadonlyMap<string, string>;
  /** How many scenes are read, while the movie opens. */
  read: { done: number; of: number };
  /** Why there is no movie at all. */
  fault: string | undefined;
}

const words = (error: unknown): string => (error instanceof Error ? error.message : String(error));

/** Reads every scene at once. One that does not run leaves the others alone, and shows as it was when it last ran. */
const readAll = async (source: Source, contents: Contents, last: Read | undefined, tell: () => void): Promise<Read> => {
  const faults = new Map<string, string>();
  const desks = contents.scenes.map(async (script) => {
    try {
      return await source.desk(script);
    } catch (error) {
      faults.set(script, words(error));
      return last?.desks.find((desk) => desk.script === script);
    } finally {
      tell();
    }
  });
  const all = await Promise.all(desks);
  return { title: contents.title, desks: all.filter((desk) => desk !== undefined), faults };
};

const NONE: ReadonlyMap<string, string> = new Map<string, string>();

/** The movie as its scripts say it now. */
export const useMovie = (): Found => {
  const [source, found] = useState<Source>();
  const [state, turn] = useState("");
  const [now, put] = useState<Read>();
  const [first, startAt] = useState<string>();
  const [read, count] = useState({ done: 0, of: 0 });
  const [fault, fail] = useState<string>();
  const last = useRef<Read>(undefined);
  useEffect(() => {
    begin(find().then(found));
  }, []);
  useEffect(() => {
    const revision = source?.revision;
    if (!revision) return undefined;
    let seen: string | undefined;
    const ask = async (): Promise<void> => {
      try {
        const next = await revision();
        if (seen !== undefined && next !== seen) turn(next);
        seen = next;
      } catch {
        // The command was stopped. What is on the desk stays there.
      }
    };
    const look = setInterval(() => {
      begin(ask());
    }, LOOK);
    begin(ask());
    return () => {
      clearInterval(look);
    };
  }, [source]);
  useEffect(() => {
    if (!source) return undefined;
    let late = false;
    const open = async (): Promise<void> => {
      try {
        const contents = await source.contents();
        let done = 0;
        count({ done, of: contents.scenes.length });
        const all = await readAll(source, contents, last.current, () => {
          done += 1;
          if (!late) count({ done, of: contents.scenes.length });
        });
        if (late) return;
        last.current = all;
        startAt(contents.first);
        put(all);
        fail(undefined);
      } catch (error) {
        if (!late) fail(words(error));
      }
    };
    begin(open());
    return () => {
      late = true;
    };
  }, [source, state]);
  const [library, keep] = useState<Library>();
  useEffect(() => {
    if (!source || !now) return undefined;
    let late = false;
    const fetch = async (): Promise<void> => {
      const next = await source.library();
      if (!late) keep(next);
    };
    // A script that does not run stands under the problems already, and the library stays as it was.
    begin(fetch().catch(() => undefined));
    return () => {
      late = true;
    };
  }, [source, now]);
  const film = useMemo(() => now && movieOf(now.title, now.desks), [now]);
  const movie = useMemo(() => (film && library ? { ...film, library } : film), [film, library]);
  return { movie, source, first, faults: now?.faults ?? NONE, read, fault };
};
