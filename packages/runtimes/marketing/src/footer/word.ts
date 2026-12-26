import { isStill } from "../lib/films.ts";
import { onScroll, through } from "../lib/motion.ts";
import { clamp, smooth } from "../lib/share.ts";
import { frontAt, litAt } from "../line/line.ts";
import { MADE } from "../word/pieces.ts";
import { Word } from "../word/scene.ts";

/** No canvas gets wider than this, in dots. */
const WIDEST = 2400;
/** A frame that takes longer than this, in seconds, is a slow one. After a few of them the canvas gets coarser. */
const SLOW = 0.03;
const FEW = 14;
/** How long a frame may take, in seconds, once the canvas is coarser. */
const FAST = 0.02;
/** The clay is thrown when the end of the page is this near to the top of the screen, and taken away when it is that far. */
const NEAR = 0.35;
const AWAY = 0.95;
/** How far the page may take the word before it is made. */
const UNMADE = 0.25;

/**
 * Draws the word at the end of the page. Lumps of clay land on a table and become its letters, by the clock. Then the line of
 * light turns them into glass as somebody scrolls on.
 */
export async function openWord(section: HTMLElement, canvas: HTMLCanvasElement): Promise<void> {
  const word = await Word.open(canvas);
  let goal = 0;
  let now = 0;
  let made = isStill() ? MADE : 0;
  let isThrown = false;
  let last = 0;
  let next = 0;
  let isNear = false;
  let slow = 0;
  let lost = 0;
  let fine = 1;
  const look: [number, number] = [0, 0];
  const aim: [number, number] = [0, 0];

  const resize = (): void => {
    const dots = Math.min(2, devicePixelRatio, WIDEST / canvas.clientWidth) * fine;
    word.resize(Math.round(canvas.clientWidth * dots), Math.round(canvas.clientHeight * dots));
  };
  const draw = (time: number): void => {
    const passed = Math.min(0.05, (time - last) / 1000);
    if (passed > SLOW) {
      slow += 1;
      lost += passed;
    } else if (slow > 0) {
      lost -= lost / slow;
      slow -= 1;
    }
    if (slow > FEW && fine > 0.5) {
      // Another size costs a frame of its own, so this goes to the right one at once.
      fine = Math.max(0.5, fine * clamp(Math.sqrt((FAST * slow) / lost), 0.6, 0.85));
      [slow, lost] = [0, 0];
      resize();
    }
    last = time;
    // The line runs after the page, so that a short turn of the wheel does not tear it.
    made = isThrown ? Math.min(MADE, made + passed) : made;
    const most = made < MADE ? Math.min(goal, UNMADE) : goal;
    now = isStill() ? goal : now + (most - now) * Math.min(1, passed * 5);
    for (const side of [0, 1] as const) {
      look[side] += (aim[side] - look[side]) * Math.min(1, passed * 3);
    }
    const share = clamp((now - 0.3) / 0.45);
    word.draw({
      time: isStill() ? 4 : (time / 1000) % 3600,
      risen: smooth(clamp(now / 0.62)),
      front: frontAt(share),
      lit: litAt(share),
      turned: share,
      made,
      here: isStill() ? 1 : smooth(clamp(made / 0.3)),
      look,
    });
    next = isNear && !isStill() ? requestAnimationFrame(draw) : 0;
  };
  const wake = (): void => {
    if (next === 0) {
      last = performance.now();
      next = requestAnimationFrame(draw);
    }
  };
  new ResizeObserver(() => {
    resize();
    wake();
  }).observe(canvas);
  onScroll(section, () => {
    // A page without the long way down shows the glass at once.
    goal = section.offsetHeight > innerHeight * 1.2 ? through(section) : 1;
    const top = section.getBoundingClientRect().top / innerHeight;
    isThrown = top < NEAR || (isThrown && top < AWAY);
    made = isThrown || isStill() ? made : 0;
    section.style.setProperty("--through", String(smooth(clamp((goal - 0.5) / 0.35))));
    wake();
  });
  new IntersectionObserver(([entry]) => {
    isNear = entry?.isIntersecting ?? false;
    wake();
  }).observe(section);
  addEventListener("pointermove", ({ clientX, clientY, pointerType }) => {
    if (pointerType === "mouse") {
      const box = canvas.getBoundingClientRect();
      aim[0] = clamp((clientX - box.left) / box.width) * 2 - 1;
      aim[1] = 1 - clamp((clientY - box.top) / innerHeight) * 2;
    }
  });
  section.dataset["ready"] = "";
}
