/** How long to wait for the desk, in milliseconds. */
const PATIENCE = 15_000;

/** Calls once the desk has drawn its stage. A desk that cannot draw says why, so it is shown after a while in any case. */
async function drawn(frame: HTMLIFrameElement): Promise<void> {
  await new Promise((resolve) => {
    frame.addEventListener("load", resolve, { once: true });
  });
  const page = frame.contentDocument;
  if (page === null || page.querySelector("canvas") !== null) {
    return;
  }
  await new Promise<void>((resolve) => {
    const look = new MutationObserver(() => {
      if (page.querySelector("canvas") !== null) {
        resolve();
      }
    });
    look.observe(page, { childList: true, subtree: true });
    setTimeout(resolve, PATIENCE);
  });
}

async function use(desk: HTMLElement, button: HTMLButtonElement, address: string): Promise<void> {
  button.dataset["waits"] = "";
  const word = button.querySelector("span");
  if (word !== null) {
    word.textContent = "Setting the stage";
  }
  const frame = document.createElement("iframe");
  frame.title = "The Underpaint desk, with three example films";
  frame.allow = "autoplay; fullscreen";
  frame.src = address;
  desk.append(frame);
  await drawn(frame);
  frame.dataset["ready"] = "";
  button.remove();
  frame.focus();
}

/** Makes every picture of the desk open the desk itself. */
export function startDesks(): void {
  for (const desk of document.querySelectorAll<HTMLElement>("[data-desk]")) {
    const button = desk.querySelector<HTMLButtonElement>("[data-use]");
    button?.addEventListener(
      "click",
      () => {
        use(desk, button, desk.dataset["desk"] ?? "").catch(reportError);
      },
      { once: true },
    );
  }
}
