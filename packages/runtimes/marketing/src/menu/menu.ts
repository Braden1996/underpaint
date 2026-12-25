import { createFlow } from "./flow.ts";
import { createLens } from "./lens.ts";

/** How far the page may scroll before the menu closes, in pixels. */
const SCROLLED = 12;

function need(root: ParentNode, selector: string): HTMLElement {
  const found = root.querySelector<HTMLElement>(selector);
  if (found === null) {
    throw new Error(`The menu has no ${selector}`);
  }
  return found;
}

const itemAt = ({ clientX, clientY }: PointerEvent): HTMLElement | undefined =>
  document.elementFromPoint(clientX, clientY)?.closest<HTMLElement>("[data-item]") ?? undefined;

/**
 * A menu of links that pours out of its button as glass. It opens as soon as the button is pressed, and a finger that is
 * still down can slide to an item and let go there. A press outside, a scroll or Escape closes it.
 */
export function startMenu(trigger: HTMLButtonElement, popover: HTMLElement): void {
  const canvas = popover.querySelector("canvas");
  if (canvas === null) {
    return;
  }
  const [button, sheet, words] = [need(popover, "[data-close]"), need(popover, "[data-sheet]"), need(popover, "ul")];
  const flow = createFlow({ popover, canvas, button, sheet, words });
  const point = createLens(need(popover, "[data-lens]"), need(popover, "[data-copy-of-list]"));
  let open: AbortController | undefined;
  const over = (item: HTMLElement | undefined): void => {
    point(item?.parentElement ?? undefined);
  };

  const close = (): void => {
    if (open === undefined) {
      return;
    }
    open.abort();
    open = undefined;
    trigger.setAttribute("aria-expanded", "false");
    // Whoever came with the keyboard goes back to the button.
    if (popover.contains(document.activeElement)) {
      trigger.style.visibility = "";
      trigger.focus({ preventScroll: true });
    }
    over(undefined);
    popover.toggleAttribute("data-shown", false);
    flow.go(false, () => {
      popover.hidePopover();
      trigger.style.visibility = "";
    });
  };

  const follow = (signal: AbortSignal): void => {
    const options = { signal, passive: true };
    const from = scrollY;
    /** The item that a press began on. The browser sends a click by itself when it also ends there. */
    let began: HTMLElement | undefined;
    addEventListener(
      "pointermove",
      (event) => {
        over(itemAt(event));
      },
      options,
    );
    addEventListener(
      "pointerdown",
      (event) => {
        began = itemAt(event);
        if (event.target instanceof Node && !popover.contains(event.target)) {
          close();
        } else {
          over(began);
        }
      },
      options,
    );
    addEventListener(
      "pointerup",
      (event) => {
        const item = itemAt(event);
        if (item !== undefined && item !== began) {
          item.click();
        }
      },
      options,
    );
    addEventListener(
      "scroll",
      () => {
        if (Math.abs(scrollY - from) > SCROLLED) {
          close();
        }
      },
      options,
    );
    addEventListener(
      "keydown",
      ({ key }) => {
        if (key === "Escape") {
          close();
        }
      },
      options,
    );
  };

  const show = (isByKey: boolean): void => {
    const { top, right } = trigger.getBoundingClientRect();
    popover.style.top = `${top}px`;
    popover.style.right = `${document.documentElement.clientWidth - right}px`;
    popover.showPopover();
    // What was not in the page has nothing to change from. This gives it a first look.
    popover.getBoundingClientRect();
    popover.toggleAttribute("data-shown", true);
    trigger.setAttribute("aria-expanded", "true");
    trigger.style.visibility = "hidden";
    flow.go(true, () => {});
    const now = new AbortController();
    open = now;
    // The press that opened the menu is still on its way up through the page, and must not close it.
    setTimeout(() => {
      if (!now.signal.aborted) {
        follow(now.signal);
      }
    });
    if (isByKey) {
      need(popover, "[data-item]").focus({ preventScroll: true });
    }
  };

  const press = (isByKey: boolean): void => {
    if (open === undefined) {
      show(isByKey);
    } else {
      close();
    }
  };
  for (const one of [trigger, button]) {
    one.addEventListener("pointerdown", (event) => {
      if (event.button === 0) {
        // The finger may go on to an item, so the button does not keep it.
        one.releasePointerCapture(event.pointerId);
        press(false);
      }
    });
    // The keyboard and screen readers send a click without a pointer.
    one.addEventListener("click", ({ detail }) => {
      if (detail === 0) {
        press(true);
      }
    });
    // The page would scroll under a finger that slides.
    one.addEventListener(
      "touchmove",
      (event) => {
        event.preventDefault();
      },
      { passive: false },
    );
  }
  for (const item of popover.querySelectorAll<HTMLElement>("[data-item]")) {
    item.addEventListener("click", close);
    item.addEventListener("focus", () => {
      over(item);
    });
  }
  // Where the button can't be seen, nobody opens the menu.
  if (trigger.checkVisibility()) {
    setTimeout(flow.warm, 1200);
  }
}
