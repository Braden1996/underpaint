/** A program that runs, as `ps` tells of it. */
export interface Process {
  id: number;
  parent: number;
  args: string;
}

/** Those of `ps -A -o pid=,ppid=,args=` that serve a movie from this place. */
export const serving = (listed: string, place: string): Process[] =>
  listed.split(/\r?\n/u).flatMap((line) => {
    const { id, parent, args } = /^\s*(?<id>\d+)\s+(?<parent>\d+)\s+(?<args>.+)$/u.exec(line)?.groups ?? {};
    if (args === undefined || !args.includes(" --leashed") || !args.includes(place)) return [];
    return [{ id: Number(id), parent: Number(parent), args }];
  });
