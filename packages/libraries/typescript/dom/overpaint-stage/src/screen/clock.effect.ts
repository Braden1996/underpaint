/**
 * The clock of a page that is being filmed. A picture takes longer to draw than it lasts, so the page must not see the
 * time of the computer. It runs as always until `hold`, and from then on only `step` moves it.
 */
export interface Clock {
  readonly hold: () => void;
  readonly step: (milliseconds: number) => Promise<void>;
}

interface Timer {
  readonly at: number;
  readonly every: number | undefined;
  readonly run: () => void;
}

/** Real milliseconds after which the page is filmed although it still waits for a file. */
const PATIENCE = 4000;
/** Handles that no timer of the browser reaches. */
const FIRST_HANDLE = 1_000_000_000;

const real = {
  now: performance.now.bind(performance),
  date: Date.now.bind(Date),
  frame: globalThis.requestAnimationFrame.bind(globalThis),
  unframe: globalThis.cancelAnimationFrame.bind(globalThis),
  timeout: globalThis.setTimeout.bind(globalThis),
  untimeout: globalThis.clearTimeout.bind(globalThis),
  interval: globalThis.setInterval.bind(globalThis),
  fetch: globalThis.fetch.bind(globalThis),
};

let isHeld = false;
let now = 0;
/** What `Date.now` is ahead of `performance.now`. */
const since = real.date() - real.now();
let handle = FIRST_HANDLE;
let loading = 0;
let frames = new Map<number, FrameRequestCallback>();
const timers = new Map<number, Timer>();
const films = new Set<HTMLMediaElement>();
const moving = new WeakSet<Animation>();

const time = (): number => (isHeld ? now : real.now());

const later = (wait: number, repeats: boolean, run: () => void): number => {
  handle += 1;
  const long = Math.max(1, Number.isNaN(wait) ? 0 : wait);
  timers.set(handle, { at: now + long, every: repeats ? long : undefined, run });
  return handle;
};

/** Runs every timer that has come, in the order in which they were due. */
function ring(until: number): void {
  for (;;) {
    let next: readonly [number, Timer] | undefined;
    for (const entry of timers) {
      if (entry[1].at <= until && (next === undefined || entry[1].at < next[1].at)) {
        next = entry;
      }
    }
    if (next === undefined) {
      return;
    }
    const [key, timer] = next;
    now = Math.max(now, timer.at);
    if (timer.every === undefined) {
      timers.delete(key);
    } else {
      timers.set(key, { ...timer, at: timer.at + timer.every });
    }
    timer.run();
  }
}

/** Moves what CSS animates. The browser would play it at the speed of the computer. */
function animate(by: number): void {
  for (const animation of document.getAnimations()) {
    if (animation.timeline !== document.timeline) {
      continue;
    }
    if (!moving.has(animation)) {
      if (animation.playState !== "running") {
        continue;
      }
      moving.add(animation);
      animation.pause();
      animation.currentTime = 0;
    }
    if (animation.playState === "paused") {
      const next = Number(animation.currentTime ?? 0) + by * animation.playbackRate;
      const end = Number(animation.effect?.getComputedTiming().endTime ?? Infinity);
      if (next >= end) {
        animation.finish();
      } else {
        animation.currentTime = next;
      }
    }
  }
}

/** Films in the page stand still, and go to the second at which they would be. */
async function wind(by: number): Promise<void> {
  const sought = [...films].map(async (film) => {
    const next = film.currentTime + (by / 1000) * film.playbackRate;
    const isOver = next >= film.duration;
    if (isOver && !film.loop) {
      films.delete(film);
    }
    const { promise, resolve } = Promise.withResolvers<undefined>();
    film.addEventListener(
      "seeked",
      () => {
        resolve(undefined);
      },
      { once: true },
    );
    film.currentTime = isOver && film.loop ? next % film.duration : Math.min(next, film.duration);
    await Promise.race([promise, patience()]);
    film.dispatchEvent(new Event(isOver && !film.loop ? "ended" : "timeupdate"));
  });
  await Promise.all(sought);
}

const patience = async (): Promise<void> => {
  const { promise, resolve } = Promise.withResolvers<undefined>();
  real.timeout(() => {
    resolve(undefined);
  }, PATIENCE);
  await promise;
};

/** Waits until the browser has laid the page out again. */
const laid = async (): Promise<void> => {
  const { promise, resolve } = Promise.withResolvers<undefined>();
  real.frame(() => {
    resolve(undefined);
  });
  await promise;
};

/** Waits for the files that the page has asked for: on a film they are there at once. */
async function loaded(): Promise<void> {
  const from = real.now();
  const look = async (): Promise<void> => {
    await laid();
    return loading > 0 && real.now() - from < PATIENCE ? look() : undefined;
  };
  await look();
}

/** Goes to a place in a time of the page, where the browser would go there in a time of its own. */
function glide(element: Element, to: { readonly left: number; readonly top: number }): void {
  const [left, top] = [element.scrollLeft, element.scrollTop];
  const from = now;
  const long = Math.min(520, 180 + Math.hypot(to.left - left, to.top - top) * 0.35);
  const go = (): void => {
    const share = Math.min(1, (now - from) / long);
    const done = share * share * (3 - 2 * share);
    element.scrollLeft = left + (to.left - left) * done;
    element.scrollTop = top + (to.top - top) * done;
    if (share < 1) {
      globalThis.requestAnimationFrame(go);
    }
  };
  globalThis.requestAnimationFrame(go);
}

/** Lets a smooth scroll jump, and then goes back and walks there. */
function smoothly(scroll: () => void, from: Element): void {
  const boxes: Element[] = [];
  for (let box: Element | null = from; box !== null; box = box.parentElement) {
    boxes.push(box);
  }
  const before = boxes.map((box) => ({ box, left: box.scrollLeft, top: box.scrollTop }));
  scroll();
  for (const { box, left, top } of before) {
    const to = { left: box.scrollLeft, top: box.scrollTop };
    if (to.left !== left || to.top !== top) {
      box.scrollTo({ left, top, behavior: "instant" });
      glide(box, to);
    }
  }
}

const isSmooth = (how: boolean | ScrollIntoViewOptions | ScrollToOptions | undefined): how is ScrollOptions =>
  isHeld && typeof how === "object" && how.behavior === "smooth";

/** A method of the browser as it was before this script put its own in that place. It is called with `call`. */
const unbound = <Owner, Name extends keyof Owner>(owner: Owner, name: Name): Owner[Name] => owner[name];

function install(): void {
  performance.now = time;
  Date.now = (): number => Math.floor(since + time());
  globalThis.requestAnimationFrame = (run): number => {
    if (!isHeld) {
      return real.frame((at) => {
        // It was asked for before the clock was held, and must not run in the time of the computer.
        if (isHeld) {
          frames.set(FIRST_HANDLE - frames.size, run);
        } else {
          run(at);
        }
      });
    }
    handle += 1;
    frames.set(handle, run);
    return handle;
  };
  globalThis.cancelAnimationFrame = (key): void => {
    if (!frames.delete(key)) {
      real.unframe(key);
    }
  };
  const start = { timeout: real.timeout, interval: real.interval };
  const timed =
    (kind: "interval" | "timeout") =>
    (run: string | ((...rest: readonly unknown[]) => void), wait = 0, ...rest: readonly unknown[]): number => {
      if (typeof run !== "function") {
        throw new TypeError("A page that is filmed can't give a timer code as text");
      }
      const call = (): void => {
        run(...rest);
      };
      return isHeld ? later(wait, kind === "interval", call) : start[kind](call, wait);
    };
  const stop = (key: number | undefined): void => {
    if (key !== undefined && !timers.delete(key)) {
      real.untimeout(key);
    }
  };
  Object.assign(globalThis, {
    setTimeout: timed("timeout"),
    setInterval: timed("interval"),
    clearTimeout: stop,
    clearInterval: stop,
    fetch: async (...asked: Parameters<typeof fetch>): Promise<Response> => {
      loading += 1;
      try {
        return await real.fetch(...asked);
      } finally {
        loading -= 1;
      }
    },
  });
  const media = HTMLMediaElement.prototype;
  const playing = Object.getOwnPropertyDescriptor(media, "paused");
  const [play, pause] = [unbound(media, "play"), unbound(media, "pause")];
  media.play = async function begin(): Promise<void> {
    if (!isHeld) {
      await play.call(this);
      return;
    }
    films.add(this);
    this.dispatchEvent(new Event("play"));
    this.dispatchEvent(new Event("playing"));
  };
  media.pause = function halt(): void {
    pause.call(this);
    if (films.delete(this)) {
      this.dispatchEvent(new Event("pause"));
    }
  };
  Object.defineProperty(media, "paused", {
    get(this: HTMLMediaElement) {
      return !films.has(this) && playing?.get?.call(this) !== false;
    },
  });
  const [scrollIntoView, scrollTo] = [
    unbound(Element.prototype, "scrollIntoView"),
    unbound(Element.prototype, "scrollTo"),
  ];
  Element.prototype.scrollIntoView = function show(how): void {
    if (isSmooth(how)) {
      smoothly(() => {
        scrollIntoView.call(this, { ...how, behavior: "instant" });
      }, this);
    } else {
      scrollIntoView.call(this, how);
    }
  };
  Object.assign(Element.prototype, {
    scrollTo(this: Element, how?: ScrollToOptions | number, top?: number): void {
      if (typeof how === "number") {
        scrollTo.call(this, how, top ?? this.scrollTop);
      } else {
        const to = { left: how?.left ?? this.scrollLeft, top: how?.top ?? this.scrollTop };
        if (isSmooth(how)) {
          glide(this, to);
        } else {
          scrollTo.call(this, to.left, to.top);
        }
      }
    },
  });
}

install();

const clock: Clock = {
  hold: () => {
    now = real.now();
    isHeld = true;
  },
  step: async (milliseconds) => {
    const until = now + milliseconds;
    ring(until);
    now = until;
    animate(milliseconds);
    await wind(milliseconds);
    const due = frames;
    frames = new Map();
    for (const run of due.values()) {
      run(now);
    }
    await loaded();
  },
};
globalThis.overpaintClock = clock;
