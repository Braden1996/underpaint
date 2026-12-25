import { editorOn } from "../editor/editor.ts";

function start(box: HTMLElement): void {
  const editor = box.querySelector<HTMLElement>("[data-editor]");
  const shots = [...box.querySelectorAll<HTMLElement>("[data-shot]")];
  if (editor === null) {
    return;
  }
  let shown = shots[0]?.dataset["shot"];
  editor.addEventListener("editorchange", ({ detail: { rule, repaired } }) => {
    shown = rule ?? shown;
    for (const shot of shots) {
      shot.hidden = shot.dataset["shot"] !== shown;
      shot.toggleAttribute("data-repaired", repaired.has(shot.dataset["swapOf"] ?? ""));
    }
  });
  editorOn(editor).show(shown);
}

/** Joins every broken scene of the page to its pictures. */
export function startChecks(): void {
  for (const box of document.querySelectorAll<HTMLElement>("[data-check]")) {
    start(box);
  }
}
