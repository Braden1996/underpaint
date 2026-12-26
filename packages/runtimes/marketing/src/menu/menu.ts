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
 * A menu of links that pours out of the bar of glass that its button is in. It opens as soon as the button is pressed, and a finger that is
 * still down can slide to an item and let go there. A press outside, a scroll or Escape closes it.
 */
export function startMenu(trigger: HTMLButtonElement, menu: HTMLElement, bar: HTMLElement): void {
  const canvas = menu.querySelector("canvas");
  if (canvas === null) {
    return;
  }
  const [sheet, words] = [need(menu, "[data-sheet]"), need(menu, "ul")];
  const flow = createFlow({ menu, canvas, bar, sheet, words });
  const point = createLens(need(menu, "[data-lens]"), need(menu, "[data-copy-of-list]"));
  const items = [...menu.querySelectorAll<HTMLElement>("[data-item]")];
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
    if (menu.contains(document.activeElement)) {
      trigger.focus({ preventScroll: true });
    }
    over(undefined);
    menu.toggleAttribute("data-shown", false);
    flow.go(false, () => {
      menu.hidden = true;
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
        if (event.target instanceof Node && !menu.contains(event.target)) {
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
    menu.hidden = false;
    // What was not in the page has nothing to change from. This gives it a first look.
    menu.getBoundingClientRect();
    menu.toggleAttribute("data-shown", true);
    trigger.setAttribute("aria-expanded", "true");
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
      items.find((item) => item.checkVisibility())?.focus({ preventScroll: true });
    }
  };

  const press = (isByKey: boolean): void => {
    if (open === undefined) {
      show(isByKey);
    } else {
      close();
    }
  };
  trigger.addEventListener("pointerdown", (event) => {
    if (event.button === 0) {
      // The finger may go on to an item, so the button does not keep it.
      trigger.releasePointerCapture(event.pointerId);
      press(false);
    }
  });
  // The keyboard and screen readers send a click without a pointer.
  trigger.addEventListener("click", ({ detail }) => {
    if (detail === 0) {
      press(true);
    }
  });
  // The page would scroll under a finger that slides.
  trigger.addEventListener(
    "touchmove",
    (event) => {
      event.preventDefault();
    },
    { passive: false },
  );
  for (const item of items) {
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
