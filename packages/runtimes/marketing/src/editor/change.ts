import { isStill } from "../lib/films.ts";

/** How long a word takes to go and to come, and how much later the next line and the next letter start, in milliseconds. */
const GOES = 170;
const COMES = 320;
const NEXT_LINE = 28;
const NEXT_LETTER = 4;
const MOST = 420;

const SHARP: Keyframe = { opacity: 1, filter: "blur(0)" };
const BLURRED: Keyframe = { opacity: 0, filter: "blur(5px)" };

/** Lets every word of the lines go or come, line by line from the top. */
function play(lines: readonly Element[], frames: readonly Keyframe[], duration: number, wait: number): Animation[] {
  return lines.flatMap((line, index) => {
    let letters = 0;
    return [...line.children].map((word) => {
      const delay = wait + Math.min(MOST, index * NEXT_LINE + letters * NEXT_LETTER);
      letters += word.textContent.length;
      return word.animate([...frames], { delay, duration, easing: "ease-out", fill: "both" });
    });
  });
}

/** Changes the code in a block for that of another file. The old words blur away, and the new ones come in their place. */
export function changeCode(from: HTMLElement, to: HTMLElement): void {
  for (const block of [from, to]) {
    for (const animation of block.getAnimations({ subtree: true })) {
      animation.cancel();
    }
  }
  to.hidden = false;
  if (isStill()) {
    from.hidden = true;
    return;
  }
  play([...from.children], [SHARP, BLURRED], GOES, 0);
  play([...to.children], [BLURRED, SHARP], COMES, GOES / 2);
  setTimeout(() => {
    // Somebody may have gone back to it in the meantime.
    if (from.dataset["open"] === undefined) {
      from.hidden = true;
    }
  }, MOST + GOES);
}

/** Moves the light behind the open tab from the one that was open before. */
export function movePill(pill: HTMLElement, tab: HTMLElement): void {
  const [left, wide] = [pill.offsetLeft, pill.offsetWidth];
  tab.prepend(pill);
  if (!isStill()) {
    const start = left - tab.offsetLeft;
    pill.animate(
      [
        { left: `${start}px`, right: `${tab.offsetWidth - start - wide}px` },
        { left: "0px", right: "0px" },
      ],
      { duration: 380, easing: "cubic-bezier(0.22, 1, 0.36, 1)", fill: "backwards" },
    );
  }
}
