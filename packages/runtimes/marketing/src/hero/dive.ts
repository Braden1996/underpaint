import { clamp, smooth } from "../lib/share.ts";

/** How long the way into a piece of glass takes, in milliseconds. */
const LASTS = 780;
const ARRIVES = 420;

/** Somebody pressed a piece of glass: it grows over the screen, goes dark, and the page goes on at the part that it leads to. */
export class Press {
  #into: number | undefined;
  #since: number | undefined;
  #go: (() => void) | undefined;

  get into(): number | undefined {
    return this.#into;
  }

  start(into: number, to: HTMLElement): void {
    if (this.#into !== undefined) {
      return;
    }
    this.#into = into;
    this.#go = () => {
      arrive(to);
    };
  }

  /** How far somebody is into the glass now. At the end the page goes to the part. */
  step(now: number): number {
    if (this.#into === undefined) {
      return 0;
    }
    this.#since ??= now;
    const share = clamp((now - this.#since) / LASTS);
    if (share === 1) {
      this.#go?.();
      this.#into = undefined;
      this.#since = undefined;
      this.#go = undefined;
    }
    return smooth(share);
  }
}

/** Goes to a part of the page at once, and lets it come out of the dark. The address changes too, so that going back works. */
function arrive(to: HTMLElement): void {
  const root = document.documentElement;
  root.style.scrollBehavior = "auto";
  location.hash = to.id;
  to.scrollIntoView();
  root.style.scrollBehavior = "";
  to.animate({ opacity: [0, 1] }, { duration: ARRIVES, easing: "ease-out" });
}
