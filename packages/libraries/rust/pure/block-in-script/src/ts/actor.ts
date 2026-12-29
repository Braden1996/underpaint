import type { Action, Hand, Outfit, Pace, Performer } from "./schema.ts";
import { nameOf, reachable, round } from "./stage.ts";
import type { Named, Place, Spot } from "./stage.ts";

/** Everything about one kind of action that the script does not work out. */
type Of<Kind extends Action["kind"], Known extends string> = Omit<Extract<Action, { kind: Kind }>, "kind" | Known>;

/** Metres in one second. Each is well inside what the check allows. */
const SPEED: Record<Pace, number> = { stroll: 0.8, walk: 1.35, run: 3.4, sprint: 7.2 };

/** Seconds that somebody needs to say a line, with a breath before it. */
export function spoken(line: string): number {
  return round(0.4 + line.trim().split(/\s+/).length / 2.7);
}

/** Seconds that a sentence of acting takes: more for each thing that it holds. */
export function played(does: string): number {
  const things = does.split(/,|;| and | then /).filter((part) => part.trim().length > 0).length;
  return round(Math.max(0.8, things * 0.7));
}

/**
 * One person, whose script is written in order, as a director tells it. Each thing starts when the last one ends, and
 * takes as long as it takes: a walk by its length, a line by its words, an act by how much is in it.
 *
 * The grey film shows where somebody is. `act` and `how` say how they play it, and only the video model reads them.
 */
export class Actor {
  readonly id: string;
  /** The second that the script has got to. */
  now = 0;
  place: Place;
  readonly #person: Performer;
  readonly #actions: Action[] = [];
  readonly #outfits: Outfit[] = [];

  constructor(id: string, person: Omit<Performer, "id" | "actions">) {
    this.id = id;
    this.place = [person.at[0], person.at[1]];
    this.#person = { id, ...person };
  }

  /** Goes on at this second, or when somebody else has got to here: `osric.at(wren)`. */
  at(time: number | Actor): this {
    this.now = round(typeof time === "number" ? time : Math.max(this.now, time.now));
    return this;
  }

  /** Advance this actor's clock by the given number of seconds. */
  wait(seconds: number): this {
    return this.at(this.now + seconds);
  }

  /**
   * Acts: what the grey film cannot show, without the name: `osric.act("wipes both palms on the apron")`. Say what
   * the body does and what causes it. Without `seconds`, it takes as long as it needs.
   */
  act(does: string, seconds: number = played(does)): this {
    return this.#add({ kind: "act", does, start: this.now, end: round(this.now + seconds) }, seconds);
  }

  /** Acts while the next thing goes on. It takes no time in the script. */
  meanwhile(does: string, seconds: number = played(does)): this {
    return this.#add({ kind: "act", does, start: this.now, end: round(this.now + seconds) }, 0);
  }

  /** How the last thing is played: `osric.walk(wren).how("heavy on tired feet, eyes already on the letter")`. */
  how(words: string): this {
    const last = this.#actions.at(-1);
    if (!last) throw new Error(`${this.id} has done nothing yet, so "${words}" has nothing to say how`);
    if (last.kind === "act" || last.kind === "change") throw new Error(`put "${words}" into the act itself`);
    last.how = words;
    return this;
  }

  /** Walks up to somebody or something, or through places. Stops in front of a person and clear of a prop. */
  walk(...to: Spot[]): this {
    return this.go("walk", ...to);
  }

  /** Follow a route at the chosen pace. Stroll, walk, run and sprint cover 0.8, 1.35, 3.4 and 7.2 metres per second. */
  go(pace: Pace, ...to: Spot[]): this {
    for (const spot of to) {
      const place = reachable(this.place, spot);
      const start = this.now;
      const seconds = Math.max(0.4, Math.hypot(place[0] - this.place[0], place[1] - this.place[1]) / SPEED[pace]);
      this.#add({ kind: "walk", to: place, pace, start, end: round(start + seconds) }, seconds);
      this.place = place;
    }
    return this;
  }

  /** Looks at somebody or something from now on. It takes no time, so the next thing starts at once. */
  look(at: Named): this {
    return this.#add({ kind: "look", at: nameOf(at), start: this.now }, 0);
  }

  /**
   * Looks at somebody or something for a moment and then goes on as before: `red.glance(wolf).how("costs half a step")`.
   * It takes no time, so somebody who runs keeps running.
   */
  glance(at: Named, seconds = 0.8): this {
    return this.#add({ kind: "look", at: nameOf(at), start: this.now, end: round(this.now + seconds) }, 0);
  }

  /**
   * Looks right behind for a moment and runs on: `red.lookBack(wolf)`. The whole upper body turns, and it costs half a step. A
   * glance is only the head.
   */
  lookBack(at: Named, seconds = 1): this {
    return this.glance(at, seconds).how("head, shoulders and chest twisted right round, half a step lost");
  }

  /**
   * Notices something that happens and does something about it, and never before it. It takes 0.15 to 0.25 seconds to
   * notice: `red.reacts(crash).go("sprint", door)`. Name her in the `answers` of the cause as well.
   */
  reacts(cause: { readonly at: number }, after = 0.2): this {
    return this.at(round(cause.at + after));
  }

  /** Rolls sideways to a place: under a door that comes down. */
  roll(to: Spot, seconds?: number): this {
    return this.#stunt("roll", to, seconds);
  }

  /** Slides to a place on one hip. */
  slide(to: Spot, seconds?: number): this {
    return this.#stunt("slide", to, seconds);
  }

  /** Dives headlong to a place. */
  dive(to: Spot, seconds?: number): this {
    return this.#stunt("dive", to, seconds);
  }

  /** Trips and saves it on the way to a place. Two metres are enough. */
  stumble(to: Spot, seconds?: number): this {
    return this.#stunt("stumble", to, seconds);
  }

  /** Face a bearing in degrees clockwise from north. Allow 0.6 seconds. */
  turn(to: number): this {
    return this.#add({ kind: "turn", to, start: this.now }, 0.6);
  }

  /**
   * Says a line. Without `seconds`, it takes as long as its words. `to` is who it is said to, and `file` a recording of it, from
   * the scene file: `ben.say("Behind us!", { to: ada, file: "voices/behind.mp3", seconds: 1 })`.
   */
  say(line: string, how: number | { to?: Named; file?: string; seconds?: number } = {}): this {
    const { to, file, seconds = spoken(line) } = typeof how === "number" ? { seconds: how } : how;
    const said: Extract<Action, { kind: "say" }> = {
      kind: "say",
      line,
      start: this.now,
      end: round(this.now + seconds),
    };
    if (to !== undefined) said.to = nameOf(to);
    if (file !== undefined) said.file = file;
    return this.#add(said, seconds);
  }

  /** Hold a prop from now until `end` without advancing the clock. If a free prop has
   * position keys after release, its path starts at the hand. Otherwise it drops. */
  hold(prop: Named, how: Partial<Of<"hold", "prop" | "start">> = {}): this {
    return this.#add({ kind: "hold", prop: nameOf(prop), hand: "right", start: this.now, end: 9999, ...how }, 0);
  }

  /**
   * Does something to a prop in the hand, so that it is different from then on. `look` is how it looks after that, and
   * every later shot says so: `osric.change(letter, "breaks the seal and unfolds it", { look: "open, the seal broken" })`.
   */
  change(
    prop: Named,
    does: string,
    how: Partial<Of<"change", "prop" | "does" | "start" | "end">> = {},
    seconds: number = played(does),
  ): this {
    const end = round(this.now + seconds);
    return this.#add({ kind: "change", prop: nameOf(prop), does, start: this.now, end, ...how }, seconds);
  }

  /**
   * Comes to wear other clothes while the camera runs, and goes on with the script meanwhile:
   * `red.at(4.4).wear({ look: "An engineer in a long red gown" }, 1.2, "from the shoulders down, the white cloth turns to silk")`.
   * The look says all of them again, because it takes the place of the first one.
   */
  wear(clothes: Omit<Outfit, "start" | "end" | "how">, seconds = 1.2, how?: string): this {
    this.#outfits.push({
      ...clothes,
      start: this.now,
      end: round(this.now + seconds),
      ...(how !== undefined && { how }),
    });
    return this;
  }

  /** Lets go of a prop, which falls. */
  drop(prop: Named): this {
    const name = nameOf(prop);
    const held = this.#actions.findLast((action) => action.kind === "hold" && action.prop === name);
    if (held?.kind !== "hold") throw new Error(`${this.id} does not hold "${name}"`);
    held.end = this.now;
    return this;
  }

  /** Hands a prop over. The hands meet 0.7 seconds from now. */
  give(prop: Named, to: Named, hand: Hand = "right"): this {
    const start = round(this.now + 0.7);
    return this.#add({ kind: "give", prop: nameOf(prop), to: nameOf(to), hand, start }, 1.3);
  }

  /** Puts a hand on somebody or something for some seconds. */
  reach(at: Named, seconds = 1, how: Partial<Of<"reach", "at" | "start" | "end">> = {}): this {
    const start = round(this.now + 0.6);
    const end = round(start + seconds);
    return this.#add({ kind: "reach", at: nameOf(at), hand: "right", start, end, ...how }, seconds + 1.2);
  }

  /**
   * Keeps the same wrist from the catch. For a mutual grip each holds the returning arm's wrist.
   * `blue.grip(red, "left", 3); red.grip(blue, "right", 3)`.
   */
  grip(who: Named, hand: Hand, seconds: number, how?: string): this {
    const start = round(this.now + 0.6);
    const what = { kind: "reach", at: nameOf(who), spot: "wrist", hand } as const;
    return this.#add({ ...what, start, end: round(start + seconds), ...(how !== undefined && { how }) }, seconds + 0.6);
  }

  /** Hits somebody or something. It lands 0.6 seconds from now, and `now` is then that moment. */
  strike(at: Named, how: Partial<Of<"strike", "at" | "start">> = {}): this {
    const start = round(this.now + 0.6);
    return this.#add({ kind: "strike", at: nameOf(at), hand: "right", start, ...how }, 0.6);
  }

  /** Reach in 0.6 seconds and swing the door over 1.2 seconds. Defaults to right hand, left hinge and 85 degrees. */
  open(prop: Named, how: Partial<Of<"open", "prop" | "start" | "end">> = {}): this {
    const start = round(this.now + 0.6);
    const usual = { hand: "right", hinge: "left", degrees: 85 } as const;
    return this.#add({ kind: "open", prop: nameOf(prop), ...usual, start, end: round(start + 1.2), ...how }, 1.8);
  }

  /** Takes a pose for some seconds. It takes one more to stand up again. */
  pose(pose: Of<"pose", never>["pose"], seconds: number, on?: Named): this {
    const end = round(this.now + seconds);
    return this.#add(
      { kind: "pose", pose, ...(on !== undefined && { on: nameOf(on) }), start: this.now, end },
      seconds + 1,
    );
  }

  /**
   * Drops, hangs by both hands from the nearest top edge of a prop for some seconds, and comes up over it, on the front, to
   * a place on top. A hand that does something meanwhile lets go. Stand them beside the prop, as high as its top.
   */
  hang(from: Named, seconds: number, up: Spot): this {
    const [start, end] = [this.now, round(this.now + seconds)];
    const place = reachable(this.place, up);
    this.#add({ kind: "pose", pose: "prone", start: round(end + 0.2), end: round(end + 1.8) }, 0);
    this.#add({ kind: "walk", to: place, pace: "walk", start: round(end + 0.2), end: round(end + 1.6) }, 0);
    // The last one, so that a `how` after it is about the drop.
    this.#add({ kind: "pose", pose: "hang", on: nameOf(from), start, end }, seconds + 2.7);
    this.place = place;
    return this;
  }

  /** Is in a pose when the scene starts, and stays in it until `end`: `nora.already("sit", 9, bench)`. */
  already(pose: Of<"pose", never>["pose"], end: number, on?: Named): this {
    return this.#add({ kind: "pose", pose, ...(on !== undefined && { on: nameOf(on) }), start: -3, end }, 0);
  }

  /** What the scene file holds. */
  script(): Performer {
    return { ...this.#person, ...(this.#outfits.length > 0 && { outfits: this.#outfits }), actions: this.#actions };
  }

  #stunt(stunt: Of<"stunt", never>["stunt"], to: Spot, seconds?: number): this {
    const place = reachable(this.place, to);
    const far = Math.hypot(place[0] - this.place[0], place[1] - this.place[1]);
    const takes = seconds ?? Math.max(0.7, far / SPEED.run);
    const start = this.now;
    this.place = place;
    return this.#add({ kind: "stunt", stunt, to: place, start, end: round(start + takes) }, takes);
  }

  #add(action: Action, seconds: number): this {
    this.#actions.push(action);
    return this.wait(seconds);
  }
}

/** A person whose script is written in order. */
export function actor(id: string, person: Omit<Performer, "id" | "actions">): Actor {
  return new Actor(id, person);
}

/** Everybody waits for the last one. The second at which they go on together. */
export function together(...actors: Actor[]): number {
  const time = Math.max(0, ...actors.map((one) => one.now));
  for (const one of actors) one.at(time);
  return time;
}
