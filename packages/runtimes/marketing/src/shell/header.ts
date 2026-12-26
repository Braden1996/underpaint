import { jumpTo, startJumps } from "../lib/jump.ts";
import { startSettling } from "../lib/settle.ts";
import { startMenu } from "../menu/menu.ts";

/** Marks the part that somebody is at, and runs the drop of light to it. A part that only the menu holds lights the dots. */
function startParts(nav: HTMLElement): void {
  const mark = nav.querySelector<HTMLElement>("[data-mark]");
  const more = nav.querySelector<HTMLElement>("[data-more]");
  const links = [...nav.querySelectorAll<HTMLAnchorElement>(":scope > a")];
  const begun = new Set<string>();
  let at: HTMLAnchorElement | undefined;
  const show = (): void => {
    for (const link of links) {
      if (link === at) {
        link.setAttribute("aria-current", "true");
      } else {
        link.removeAttribute("aria-current");
      }
    }
    const isInMenu = at !== undefined && !at.checkVisibility();
    more?.toggleAttribute("data-on", isInMenu);
    const under = isInMenu ? more : at;
    if (mark !== null) {
      mark.style.opacity = under == null ? "0" : "1";
      if (under != null) {
        mark.style.width = `${under.offsetWidth}px`;
        mark.style.translate = `${under.offsetLeft}px 0`;
      }
    }
  };
  const watch = new IntersectionObserver(
    (parts) => {
      for (const { target, isIntersecting } of parts) {
        begun[isIntersecting ? "add" : "delete"](`#${target.id}`);
      }
      at = links.findLast(({ hash }) => begun.has(hash));
      show();
    },
    // A part counts from when it reaches the middle and for as long as it is above, so a jump to the foot of the page counts too.
    { rootMargin: "1000000px 0px -45%" },
  );
  for (const { hash } of links) {
    const part = hash === "" ? null : document.querySelector(hash);
    if (part !== null) {
      watch.observe(part);
    }
  }
  addEventListener("resize", show);
  document.fonts.addEventListener("loadingdone", show);
}

/** Joins the header to the page. */
export function startHeader(): void {
  startJumps();
  startSettling();
  addEventListener("popstate", () => {
    if (location.hash.length > 1) {
      jumpTo(location.hash.slice(1));
    }
  });
  const nav = document.querySelector<HTMLElement>("[data-parts]");
  const trigger = document.querySelector<HTMLButtonElement>("[data-more]");
  const menu = document.querySelector<HTMLElement>("[data-menu]");
  if (nav !== null) {
    startParts(nav);
    if (trigger !== null && menu !== null) {
      startMenu(trigger, menu, nav);
    }
  }
}
