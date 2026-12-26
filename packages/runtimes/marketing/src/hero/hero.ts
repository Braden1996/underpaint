import still from "../assets/films/opening.webp?url";
import { isStill, play } from "../lib/films.ts";
import { through } from "../lib/motion.ts";
import { loadPicture, Pane } from "../lib/pane.ts";
import { clamp, mix, smooth } from "../lib/share.ts";
import { frontAt, litAt, loadWave } from "../line/line.ts";
import { BEFORE_COPY } from "../menu/picture.ts";
import { actionAt, openFilm } from "./film.ts";
import { type Layout, layOut } from "./frame.ts";
import { drawGlass, GLASS, type Piece } from "./glass.ts";
import { Pool } from "./pool.ts";
import { Slider } from "./slider.ts";

function need<Kind extends Element>(root: ParentNode, selector: string, kind: new () => Kind): Kind {
  const found = root.querySelector(selector);
  if (!(found instanceof kind)) {
    throw new TypeError(`The opening has no ${selector}`);
  }
  return found;
}

/** The frame of the film on the way from its place at the foot of the screen to all of the screen. */
function nearer({ frame, inside }: Layout, grown: number): Layout["frame"] {
  const [left, top, wide, high] = frame;
  return [
    mix(left, inside[0], grown),
    mix(top, inside[1], grown),
    mix(wide, inside[2], grown),
    mix(high, inside[3], grown),
  ];
}

/** Where the action of a second is on the screen, as near as the glass may go. */
function homeIn({ frame, room, glass }: Layout, second: number): readonly [number, number] {
  const [left, top, wide, high] = frame;
  const [across, down] = actionAt(second);
  return [
    clamp(left + wide * across, room[0] + glass, room[2] - glass),
    clamp(top + high * down, room[1] + glass, room[3] - glass),
  ];
}

/** Where the line in the glass stands: it goes over the pieces only, and over all of the screen once they have grown. At rest it is off the screen, wherever the pieces are. */
function sweep(pieces: readonly Piece[], width: number, grown: number, share: number): number {
  if (share <= 0 || share >= 1) {
    return share <= 0 ? -1 : 2;
  }
  const front = frontAt(share);
  const reach = 1.2;
  const from = Math.min(...Array.from(pieces, ({ x, size }) => x - size * reach)) / width;
  const to = Math.max(...Array.from(pieces, ({ x, size }) => x + size * reach)) / width;
  return mix(mix(from, to, front), front, grown);
}

/** Draws the opening: a film plays in one of its looks, and pieces of glass float over it in which the same film has another one. */
export async function openHero(hero: HTMLElement): Promise<void> {
  const pin = need(hero, "[data-pin]", HTMLElement);
  const words = need(hero, "[data-words]", HTMLElement);
  const foot = need(hero, "[data-look]", HTMLElement);
  const pane = Pane.open(need(hero, "canvas", HTMLCanvasElement), GLASS);
  if (pane === undefined) {
    return;
  }
  const [first, wave] = await Promise.all([loadPicture(still), loadWave()]);
  pane.picture("film", first);
  pane.picture("wave", wave);

  const isCalm = isStill();
  const film = isCalm ? undefined : openFilm(pin.clientWidth);
  // A film can say that it has data before there is a picture to draw, and what it draws then is black.
  let hasFrame = false;
  // The screen is faster than the film, so most frames of the page need no new picture.
  let isNew = false;
  const seen = (): void => {
    [hasFrame, isNew] = [true, true];
    film?.requestVideoFrameCallback(seen);
  };
  film?.requestVideoFrameCallback(seen);
  let isStale = true;
  const use = (): void => {
    isStale = true;
  };
  const pool = new Pool(pane.canvas, use);
  const slider = new Slider(foot, use);

  const resize = (): Layout => {
    const { clientWidth: width, clientHeight: height } = pin;
    const dense = Math.min(devicePixelRatio, width < 700 ? 2 : 1.5);
    const next = layOut(width, height, words.offsetTop + words.offsetHeight);
    pool.resize(next, homeIn(next, 0));
    [pane.canvas.width, pane.canvas.height] = [Math.round(width * dense), Math.round(height * dense)];
    pane.set("size", width, height);
    pane.set("frame", ...next.frame);
    isStale = true;
    return next;
  };
  let layout = resize();
  new ResizeObserver(() => {
    layout = resize();
  }).observe(pin);

  let isSeen = true;
  new IntersectionObserver(([entry]) => {
    isSeen = entry?.isIntersecting ?? true;
    if (film !== undefined) {
      if (isSeen) {
        play(film);
      } else {
        film.pause();
      }
    }
  }).observe(hero);

  let last = 0;
  let shown = isCalm ? 1 : 0;
  const frame = (now: number): void => {
    const passed = Math.min(0.05, (now - last) / 1000);
    last = now;
    if ((!isSeen || isCalm) && !isStale) {
      return;
    }
    isStale = false;
    const time = isCalm ? 0 : now / 1000;
    if (film !== undefined && hasFrame) {
      if (isNew) {
        pane.picture("film", film);
        isNew = false;
      }
      pool.follow(...homeIn(layout, film.currentTime));
    }
    const scrolled = isCalm ? 0 : through(hero);
    const grown = smooth(clamp((scrolled - 0.02) / 0.46));
    const dim = smooth(clamp((scrolled - 0.52) / 0.24));
    const { stage, glass } = slider.step(passed);
    shown += (1 - shown) * Math.min(1, passed * 3);
    pool.move(passed, isCalm);
    const pieces = pool.show({ grown, size: 0.6 + 0.4 * smooth(clamp(shown)) }, layout);
    words.style.opacity = String(1 - clamp(grown * 2.6));
    words.style.transform = `translateY(${-60 * grown}px)`;
    words.toggleAttribute("inert", grown > 0.4);
    foot.style.opacity = String(1 - clamp(grown * 4));
    foot.toggleAttribute("inert", grown > 0.25);
    drawGlass(pane, pieces, {
      shown: smooth(clamp(shown)),
      grown,
      dim,
      near: nearer(layout, grown),
      front: frontAt(stage),
      lit: litAt(stage),
      inner: sweep(pieces, pin.clientWidth, grown, glass - 1),
      innerLit: litAt(glass - 1),
      time,
    });
  };
  const run = (now: number): void => {
    requestAnimationFrame(run);
    frame(now);
  };
  requestAnimationFrame(run);
  pane.canvas.addEventListener(BEFORE_COPY, () => {
    isStale = true;
    frame(performance.now());
  });
  hero.dataset["ready"] = "";
}
