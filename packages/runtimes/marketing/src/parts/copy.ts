import { begin } from "../lib/begin.ts";

/** How long a button says what happened, in milliseconds. */
const SAYS = 2400;

async function copy(button: HTMLButtonElement): Promise<void> {
  const label = button.textContent;
  button.disabled = true;
  try {
    await navigator.clipboard.writeText(button.dataset["copy"] ?? "");
    button.textContent = button.dataset["copied"] ?? "Copied";
  } catch {
    button.textContent = "Blocked by your browser";
  }
  setTimeout(() => {
    button.textContent = label;
    button.disabled = false;
  }, SAYS);
}

/** Every button with `data-copy` puts that text on the clipboard, and says `data-copied` for a moment. */
export function startCopying(): void {
  for (const button of document.querySelectorAll<HTMLButtonElement>("[data-copy]:not([aria-live])")) {
    // The label changes, and a screen reader says so.
    button.setAttribute("aria-live", "polite");
    button.addEventListener("click", () => {
      begin(copy(button));
    });
  }
}
