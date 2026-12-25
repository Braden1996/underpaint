/**
 * The first script of every window, and the only one that `index.html` names. It loads everything else inside a net: whatever
 * a file of the page does while it loads, somebody reads what went wrong and can go on. When not even this script runs, the
 * desktop app notices that nobody said `up`.
 */
import { hello, page } from "@underpaint/bridge";

const isMissing = (fault: unknown): boolean => fault instanceof TypeError && /import|module/iu.test(fault.message);

/** What a person reads. A file that is not there says nothing that helps them. */
const told = (fault: unknown): string =>
  isMissing(fault) ? "A part of Underpaint is missing." : `Something in Underpaint broke. ${String(fault)}`;

let stands = false;

/** Shows the fault in place of the page, and tells the app. */
const broke = (fault: unknown): void => {
  console.error(fault);
  page.broke(fault instanceof Error ? `${String(fault)}\n${fault.stack ?? ""}` : String(fault)).catch(() => undefined);
  const notice = document.querySelector<HTMLElement>("#broken");
  if (!notice) return;
  const [words] = notice.getElementsByTagName("p");
  if (words) words.textContent = told(fault);
  // Nobody but the desktop app has a version of its own to replace.
  notice.querySelector("[name=update]")?.toggleAttribute("hidden", hello() === undefined);
  notice.hidden = false;
};

document.querySelector("#broken [name=update]")?.addEventListener("click", () => {
  page.update().catch(() => undefined);
});
document.querySelector("#broken [name=again]")?.addEventListener("click", () => {
  page.again().catch(() => undefined);
});

/** A fault outside of React. Once the page stands it goes on, and the app only writes the fault down. */
const heard = (fault: unknown): void => {
  if (stands) page.broke(String(fault)).catch(() => undefined);
  else broke(fault);
};
addEventListener("error", (event) => {
  heard(event.error ?? event.message);
});
addEventListener("unhandledrejection", (event) => {
  heard(event.reason);
});

try {
  const { start } = await import("./main.tsx");
  await start({
    broke,
    stands: () => {
      stands = true;
      page.up().catch(() => undefined);
    },
  });
} catch (fault) {
  broke(fault);
}
