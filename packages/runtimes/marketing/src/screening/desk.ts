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

/** Opens the desk itself in a box, over whatever it shows. */
export async function openDesk(box: HTMLElement, address: string): Promise<void> {
  const frame = document.createElement("iframe");
  frame.title = "The Underpaint desk, with three example films";
  frame.allow = "autoplay; fullscreen";
  frame.src = address;
  box.append(frame);
  await drawn(frame);
  frame.dataset["ready"] = "";
  frame.focus();
}
