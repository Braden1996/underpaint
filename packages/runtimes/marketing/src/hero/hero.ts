import { HalfFloatType, PCFShadowMap, PerspectiveCamera, WebGLRenderer, WebGLRenderTarget } from "three";

import { isStill } from "../lib/films.ts";
import { lookNow, onLook } from "../lib/look.ts";
import { through } from "../lib/motion.ts";
import { clamp, mix, smooth } from "../lib/share.ts";
import { Dressed } from "../stage/dressed.ts";
import { Glass } from "../stage/glass.ts";
import { buildStage } from "../stage/set.ts";
import { between, lensAt, ON_THE_MARK, TRACKS } from "../stage/walk.ts";
import { Press } from "./dive.ts";
import { Films } from "./films.ts";
import { type Layout, layOut } from "./frame.ts";
import { Pool } from "./pool.ts";

/** The second of the walk at which the page opens. */
const ENTERS = 0.9;
/** How far each head follows the pointer, across and up. Red is the curious one. */
const CURIOUS = [
  { yaw: 0.5, rest: -0.02, pitch: 0.2, pace: 4.5 },
  { yaw: 0.22, rest: 0, pitch: 0.08, pace: 2.6 },
] as const;

function need<Kind extends Element>(root: ParentNode, selector: string, kind: new () => Kind): Kind {
  const found = root.querySelector(selector);
  if (!(found instanceof kind)) {
    throw new TypeError(`The opening has no ${selector}`);
  }
  return found;
}

/** Somebody breathes: the upper points of the body move by a few millimetres. */
function breathe(moment: number[], time: number, person: number, share: number): number[] {
  const across = Math.sin(time * 1.3 + person * 2) * 0.004 * share;
  const up = Math.sin(time * 1.9 + person) * 0.0025 * share;
  return moment.map((value, index) => {
    if (index < 6) {
      return value;
    }
    return value + (index % 3 === 0 ? across : 0) + (index % 3 === 2 ? up : 0);
  });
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

/** Draws the opening: Red comes in and stops, and then a pane of glass shows the finished film over the stage. */
export function openHero(hero: HTMLElement): void {
  const canvas = need(hero, "canvas", HTMLCanvasElement);
  const pin = need(hero, "[data-pin]", HTMLElement);
  const words = need(hero, "[data-words]", HTMLElement);
  const renderer = new WebGLRenderer({ canvas, antialias: false, powerPreference: "high-performance" });
  renderer.shadowMap.enabled = true;
  renderer.shadowMap.type = PCFShadowMap;

  const still = isStill();
  const { scene, people, dressed, water, floor, dress } = buildStage();
  const camera = new PerspectiveCamera(30, 1, 0.1, 60);
  camera.up.set(0, 0, 1);
  const blobs = new WebGLRenderTarget(4, 4, { samples: 4, type: HalfFloatType });
  const detailed = blobs.clone();
  let isStale = true;
  const films = new Films([...hero.querySelectorAll<HTMLButtonElement>("[data-film]")], () => {
    isStale = true;
  });
  const glass = new Glass(blobs.texture, detailed.texture, films.first);
  const press = new Press();
  const pool = new Pool(
    [...hero.querySelectorAll<HTMLAnchorElement>("[data-piece]")],
    () => {
      isStale = true;
    },
    (index, event) => {
      const link = event.currentTarget;
      const to = link instanceof HTMLAnchorElement ? document.querySelector<HTMLElement>(link.hash) : null;
      const opensElsewhere = event.metaKey || event.ctrlKey || event.shiftKey;
      if (!still && !opensElsewhere && to !== null) {
        event.preventDefault();
        press.start(index, to);
      }
    },
  );
  onLook(() => {
    isStale = true;
  });

  let layout: Layout;
  const resize = (): Layout => {
    const { clientWidth: width, clientHeight: height } = pin;
    const dense = Math.min(devicePixelRatio, width < 700 ? 2 : 1.5);
    const next = layOut(width, height, words.offsetTop + words.offsetHeight);
    const [left, top, wide, high] = next.frame;
    pool.resize(next);
    renderer.setPixelRatio(dense);
    renderer.setSize(width, height, false);
    blobs.setSize(width * dense, height * dense);
    detailed.setSize(width * dense, height * dense);
    water.resize(width * dense, height * dense);
    glass.resize(width, height, next.frame);
    camera.aspect = wide / high;
    camera.setViewOffset(wide, high, -left, -top, width, height);
    isStale = true;
    return next;
  };
  layout = resize();
  new ResizeObserver(() => {
    layout = resize();
  }).observe(pin);

  const pointer = { x: 0, y: 0 };
  addEventListener("pointermove", ({ clientX, clientY }) => {
    pointer.x = (clientX / innerWidth) * 2 - 1;
    pointer.y = (clientY / innerHeight) * 2 - 1;
  });
  let isSeen = true;
  new IntersectionObserver(([entry]) => {
    isSeen = entry?.isIntersecting ?? true;
  }).observe(hero);

  const heads = CURIOUS.map(() => ({ yaw: 0, pitch: 0 }));
  let begun: number | undefined;
  let last = 0;
  let shown = 0;

  const act = (second: number, time: number, passed: number): void => {
    const { eye, at, long } = lensAt(second);
    camera.fov = (2 * Math.atan(18 / long / camera.aspect) * 180) / Math.PI;
    camera.position.set(...eye);
    camera.lookAt(...at);
    camera.updateProjectionMatrix();
    camera.updateMatrixWorld();
    const free = still ? 0 : smooth(clamp((second - 4.7) / 0.5));
    for (const [index, person] of people.entries()) {
      const { yaw, rest, pitch, pace } = CURIOUS[index === 0 ? 0 : 1];
      const head = heads[index] ?? { yaw: 0, pitch: 0 };
      head.yaw += ((pointer.x * yaw + rest) * free - head.yaw) * Math.min(1, passed * pace);
      head.pitch += (-pointer.y * pitch * free - head.pitch) * Math.min(1, passed * 4);
      person.pose(breathe(between(TRACKS[index]?.moments ?? [], second), time, index, free), head.yaw, head.pitch);
      if (lookNow() > 0) {
        dressed[index]?.pose(between(Dressed.moments(index), second), head.yaw, head.pitch);
      }
    }
  };

  const frame = (now: number): void => {
    requestAnimationFrame(frame);
    begun ??= now;
    const passed = Math.min(0.05, (now - last) / 1000);
    last = now;
    if ((!isSeen || still) && !isStale) {
      return;
    }
    isStale = false;
    const time = still ? 0 : now / 1000;
    const second = still ? ON_THE_MARK : Math.min(ON_THE_MARK, ENTERS + (now - begun) / 1000);
    act(second, time, passed);

    const scrolled = still ? 0 : through(hero);
    const into = press.into ?? 0;
    const pressed = press.step(now);
    const grown = Math.max(pressed, smooth(clamp((scrolled - 0.02) / 0.46)));
    const dim = Math.max(smooth(clamp((pressed - 0.6) / 0.4)), smooth(clamp((scrolled - 0.5) / 0.42)));
    shown = still ? 1 : shown + ((second > ON_THE_MARK - 0.1 ? 1 : 0) - shown) * Math.min(1, passed * 3.2);
    pool.move(passed, still);
    const pieces = pool.show({ into, grown, size: 0.6 + 0.4 * smooth(clamp(shown)), isOn: shown > 0.5 }, layout);
    const near = nearer(layout, grown);
    pin.style.setProperty("--dim", String(dim));
    words.style.opacity = String(1 - clamp(grown * 2.6));
    words.style.transform = `translateY(${-60 * grown}px)`;
    words.toggleAttribute("inert", grown > 0.4);
    if (films.step(glass, passed, shown > 0.9 && grown < 0.5, still)) {
      isStale = true;
    }

    const look = lookNow();
    // Only while the slider stands between its ends is the stage drawn twice.
    for (const [target, isDetailed, isNeeded] of [
      [blobs, false, look < 1],
      [detailed, true, look > 0],
    ] as const) {
      if (isNeeded) {
        dress(isDetailed);
        water.reflect(renderer, scene, camera, [floor], time);
        renderer.setRenderTarget(target);
        renderer.render(scene, camera);
      }
    }
    renderer.setRenderTarget(null);
    glass.draw(renderer, pieces, { shown: smooth(clamp(shown)), grown, dim, near, wipe: look * layout.width, time });
  };
  requestAnimationFrame(frame);
}
