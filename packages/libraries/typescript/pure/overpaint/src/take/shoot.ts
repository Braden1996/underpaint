import type { Finding } from "../check.ts";
import type { Area } from "../film.ts";
import { Camera, type View } from "./camera.ts";
import { along, easing, type Glide, glideTo, pull, type Spring, still } from "./motion.ts";
import { type Action, called, type Look, type Point, type Take, type Target } from "./take.ts";

export type TakeRule = "broken-page" | "covered" | "not-close" | "not-there" | "odd-size" | "restless" | "several";

export type TakeFinding = Finding<TakeRule>;

/** What the page answers about a target. */
export interface Found {
  /** How many there are that somebody can see. */
  readonly count: number;
  readonly area?: Area;
  /** What lies over it, when a press would not reach it. */
  readonly under?: string;
}

/** What has to happen on the page before a picture is taken of it. */
export type Act =
  | { readonly kind: "down" | "up" }
  | { readonly kind: "keys"; readonly keys: string }
  | { readonly kind: "letter"; readonly letter: string }
  | { readonly kind: "scroll"; readonly by: number };

/** Where everything is at one moment while the shutter is open. */
export interface Moment {
  /** One for each format. */
  readonly views: readonly View[];
  /** In pixels of the page. */
  readonly hand: Point;
  /** How far the cursor leans into its movement, in radians. */
  readonly lean: number;
}

/** One picture of a take. */
export interface Picture {
  readonly time: number;
  readonly moments: readonly Moment[];
  readonly acts: readonly Act[];
  /** How far the button is down, how much of the cursor is there, and how far the picture has gone back to the first one: 0 to 1. */
  readonly pressed: number;
  readonly shown: number;
  readonly closes: number;
}

/** The page on which a take plays. */
export interface Stage {
  readonly find: (target: Target) => Found | Promise<Found>;
  readonly tell: (finding: TakeFinding) => void;
}

/** The shutter is open for half of a picture, as in a film camera. */
const MOMENTS = 8;
const LEANS = 0.00009;
const MOST_LEAN = 0.13;
/** Seconds between the arrival of a hand and its press, of the press itself, and until the hand goes on. */
const [REACHES, HOLDS, LETS] = [0.13, 0.1, 0.16];
/** Seconds in which a camera has arrived, so that a look before that breaks one off. */
const ARRIVES = 0.7;
/** A cursor that rests this long goes away, and it takes this long to come or go. */
const [IDLE, FADES] = [2.2, 0.35];
/** Seconds for the way back to the first picture, and of the dissolve at its end. */
const [RETURNS, CLOSES] = [1.7, 0.6];

/** Letters come in the rhythm of a person, and in the same one each time. */
const rhythm = (index: number): number => 0.055 + 0.05 * Math.abs(Math.sin(index * 12.9898));

/** Plays a take from picture to picture. The page has to do what a picture says before it is asked for the next one. */
class Shooting {
  readonly #take: Take;
  readonly #page: Stage;
  readonly #cameras: readonly Camera[];
  #count = 0;
  #hand: Point;
  /** Whether the cameras go along with the hand: from its first movement after a look. */
  #follows = false;
  #lean: Spring = still(0);
  #pressed: Spring = still(0);
  #shown = 0;
  #isDown = false;
  #movedAt = Number.NEGATIVE_INFINITY;
  #lookedAt = Number.NEGATIVE_INFINITY;

  constructor(take: Take, page: Stage) {
    this.#take = take;
    this.#page = page;
    this.#cameras = take.formats.map((format) => new Camera(format, take));
    this.#hand = this.#home;
  }

  get #home(): Point {
    const { home, window } = this.#take;
    return [home[0] * window[0], home[1] * window[1]];
  }

  get #time(): number {
    return this.#count / this.#take.rate;
  }

  async #area(target: Target, isPressed: boolean): Promise<Area | undefined> {
    const { count, area, under } = await this.#page.find(target);
    const about = { at: this.#time, who: called(target) };
    if (area === undefined) {
      const message = "nobody can see it on the page at this moment";
      const fix = "press what opens it first, or look at a still for the name that it has now";
      this.#page.tell({ ...about, rule: "not-there", severity: "error", message, fix });
      return undefined;
    }
    if (count > 1 && target.nth === undefined) {
      const message = `the page has ${count} of them, and this take uses the first`;
      this.#page.tell({ ...about, rule: "several", severity: "warning", message, fix: "say which one: { nth: 0 }" });
    }
    if (isPressed && under !== undefined) {
      const fix = "put away what covers it, or press another spot of it: { spot: [0.2, 0.5] }";
      this.#page.tell({ ...about, rule: "covered", severity: "error", message: `${under} lies over it`, fix });
    }
    return area;
  }

  /** Takes pictures for a time, while the hand is where the function says. */
  *#roll(seconds: number, hand?: (time: number) => Point, first: readonly Act[] = []): Generator<Picture> {
    const { rate } = this.#take;
    const pictures = Math.round(seconds * rate);
    for (let picture = 0; picture < pictures; picture += 1) {
      yield this.#picture((inside) => hand?.((picture + inside) / rate) ?? this.#hand, picture === 0 ? first : [], 0);
    }
    if (hand) {
      this.#hand = hand(seconds);
      this.#movedAt = this.#time;
    }
  }

  /** Takes one picture, and moves everything on to the next one. */
  #picture(hand: (inside: number) => Point, acts: readonly Act[], closes: number): Picture {
    const { rate } = this.#take;
    const step = 1 / rate / (2 * MOMENTS);
    const time = this.#time;
    const isAwake = time - this.#movedAt < IDLE;
    this.#shown = Math.min(1, Math.max(0, this.#shown + (isAwake ? 1 : -1) / rate / FADES));
    this.#pressed = pull(this.#pressed, this.#isDown ? 1 : 0, 38, 1 / rate);
    const moments = Array.from({ length: 2 * MOMENTS }, (_, moment): Moment => {
      const now = hand((moment + 1) / (2 * MOMENTS));
      const speed = (now[0] - this.#hand[0]) / step;
      this.#lean = pull(this.#lean, Math.max(-MOST_LEAN, Math.min(MOST_LEAN, speed * LEANS)), 15, step);
      if (speed !== 0) {
        this.#movedAt = time;
      }
      this.#hand = now;
      const kept = this.#follows ? now : undefined;
      return { views: this.#cameras.map((camera) => camera.step(step, kept)), hand: now, lean: this.#lean.value };
    });
    this.#count += 1;
    const [pressed, shown] = [this.#pressed.value, easing(this.#shown)];
    return { time, moments: moments.slice(0, MOMENTS), acts, pressed, shown, closes };
  }

  *#glide(way: Glide): Generator<Picture> {
    this.#follows = true;
    this.#movedAt = this.#time;
    yield* this.#roll(way.seconds, (time) => along(way, time));
    this.#hand = way.to;
  }

  async *#goTo(target: Target, isPressed: boolean): AsyncGenerator<Picture, boolean> {
    const area = await this.#area(target, isPressed);
    if (area === undefined) {
      return false;
    }
    const [across, down] = target.spot ?? [0.5, 0.5];
    const to: Point = [area.left + area.width * across, area.top + area.height * down];
    yield* this.#glide(glideTo(this.#hand, to, Math.min(area.width, area.height)));
    return true;
  }

  *#down(): Generator<Picture> {
    yield* this.#roll(REACHES);
    this.#isDown = true;
    yield* this.#roll(HOLDS, undefined, [{ kind: "down" }]);
  }

  *#up(): Generator<Picture> {
    this.#isDown = false;
    this.#movedAt = this.#time;
    yield* this.#roll(LETS, undefined, [{ kind: "up" }]);
  }

  /** What each camera has to see, or nothing when what they look at is not there. */
  async #aims(look: Look): Promise<readonly View[] | undefined> {
    const area = await this.#area(look.at, false);
    if (area === undefined) {
      return undefined;
    }
    const aims = this.#cameras.map((camera) => camera.viewOf(area, look.fill));
    if (aims.some(({ isSharp }) => !isSharp)) {
      const message = "the camera stops before it fills that much, because the window has no more pixels";
      const fix = "raise the density of the take, or look at something larger";
      this.#page.tell({
        at: this.#time,
        who: called(look.at),
        rule: "not-close",
        severity: "warning",
        message,
        fix,
      });
    }
    return aims.map(({ view }) => view);
  }

  async #wholes(): Promise<readonly (View | undefined)[]> {
    const wholes = this.#take.formats.map(async ({ whole }, index) => {
      const area = whole && (await this.#area(whole.at, false));
      return area && this.#cameras[index]?.viewOf(area, whole.fill).view;
    });
    return Promise.all(wholes);
  }

  async #look({ look, pace }: Extract<Action, { kind: "look" }>): Promise<void> {
    if (this.#time - this.#lookedAt < ARRIVES) {
      this.#page.tell({
        at: this.#time,
        who: look === "all" ? "the camera" : called(look.at),
        rule: "restless",
        severity: "warning",
        message: "the camera turns away before it has arrived at the look before this one",
        fix: `rest(${ARRIVES}) between them, or leave one of them out`,
      });
    }
    const aims = look === "all" ? await this.#wholes() : await this.#aims(look);
    if (aims === undefined) {
      return;
    }
    this.#follows = false;
    this.#lookedAt = this.#time;
    this.#cameras.forEach((camera, index) => {
      camera.aim(aims[index], pace);
    });
  }

  async *#play(action: Action): AsyncGenerator<Picture> {
    switch (action.kind) {
      case "rest":
        yield* this.#roll(action.seconds);
        break;
      case "look":
        await this.#look(action);
        break;
      case "move":
        yield* this.#goTo(action.to, false);
        break;
      case "press":
        if (yield* this.#goTo(action.to, true)) {
          yield* this.#down();
          yield* this.#up();
        }
        break;
      case "drag":
        if (yield* this.#goTo(action.from, true)) {
          const [x, y] = this.#hand;
          yield* this.#down();
          yield* this.#glide({ from: [x, y], to: [x + action.by[0], y + action.by[1]], seconds: action.seconds });
          yield* this.#roll(REACHES);
          yield* this.#up();
        }
        break;
      case "scroll":
        if (yield* this.#goTo(action.over, false)) {
          const pictures = Math.round(action.seconds * this.#take.rate);
          for (let picture = 0; picture < pictures; picture += 1) {
            const by = action.by * (easing((picture + 1) / pictures) - easing(picture / pictures));
            yield* this.#roll(1 / this.#take.rate, undefined, [{ kind: "scroll", by }]);
          }
        }
        break;
      case "write":
        for (const [index, letter] of Array.from(action.text).entries()) {
          yield* this.#roll(rhythm(index), undefined, [{ kind: "letter", letter }]);
        }
        break;
      case "keys":
        yield* this.#roll(LETS, undefined, [{ kind: "keys", keys: action.keys }]);
        break;
    }
  }

  /** Brings the cameras and the hand back to where they began, and dissolves into the first picture. */
  async *#close(): AsyncGenerator<Picture> {
    const wholes = await this.#wholes();
    this.#cameras.forEach((camera, index) => {
      camera.aim(wholes[index], "calm");
    });
    const way = glideTo(this.#hand, this.#home, 40);
    const { rate } = this.#take;
    const pictures = Math.round(RETURNS * rate);
    for (let picture = 0; picture < pictures; picture += 1) {
      const left = (pictures - picture - 1) / rate;
      this.#follows = false;
      yield this.#picture((inside) => along(way, (picture + inside) / rate), [], easing(1 - left / CLOSES));
    }
  }

  async *shoot(): AsyncGenerator<Picture> {
    const { actions, formats, loops } = this.#take;
    for (const { name, size } of formats) {
      if (size.some((long) => long % 2 !== 0)) {
        const message = `${size.join(" by ")} has an odd side, and an H.264 film can only have even ones`;
        const fix = "make both sides even, such as 1080 by 1350";
        this.#page.tell({ at: 0, who: name, rule: "odd-size", severity: "error", message, fix });
      }
    }
    const wholes = await this.#wholes();
    this.#cameras.forEach((camera, index) => {
      camera.stand(wholes[index]);
    });
    if (loops) {
      // The cursor is there when the take ends, so it has to be there when it begins.
      [this.#shown, this.#movedAt] = [1, 0];
    }
    for (const action of actions) {
      yield* this.#play(action);
    }
    if (loops) {
      yield* this.#close();
    }
  }
}

/** All pictures of a take, one after the other. Do what one says before you ask for the next. */
export const shoot = (take: Take, page: Stage): AsyncGenerator<Picture> => new Shooting(take, page).shoot();
