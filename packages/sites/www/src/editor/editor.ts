/** What an editor is showing. It goes with the event `editorchange`, which rises from the editor. */
export interface Shown {
  /** The finding that is open. */
  readonly rule: string | undefined;
  /** The swaps that are made. */
  readonly repaired: ReadonlySet<string>;
}

export interface Editor {
  /** Opens a finding and brings its line into view inside the editor. Nothing closes the one that is open. */
  readonly show: (rule: string | undefined) => void;
  /** Makes a swap, or takes it back. */
  readonly repair: (swap: string, done?: boolean) => void;
}

const all = (root: ParentNode, selector: string): HTMLElement[] => [...root.querySelectorAll<HTMLElement>(selector)];

/** The numbers of the lines stand over the code at the left. */
const GUTTER = 56;

const isWarning = (note: HTMLElement): boolean => note.classList.contains("warning");

const counted = (count: number, what: string): string => `${count} ${what}${count === 1 ? "" : "s"}`;

/** What the check would say about what is left. */
function sum(notes: readonly HTMLElement[]): string {
  const warnings = notes.filter(isWarning).length;
  const errors = notes.length - warnings;
  return `${counted(errors, "error")}, ${counted(warnings, "warning")}`;
}

/** Brings a finding, and the piece of code that it is about, into view without moving the page. */
function reveal(note: HTMLElement): void {
  const file = note.closest<HTMLElement>("[data-file]");
  const piece = file?.querySelector<HTMLElement>(`[data-swap="${note.dataset["repairs"] ?? ""}"]`);
  if (file !== null && piece !== null && piece !== undefined) {
    const still = matchMedia("(prefers-reduced-motion: reduce)").matches;
    const top = note.offsetTop - file.offsetTop - file.clientHeight / 2;
    const [box, at] = [file.getBoundingClientRect(), piece.getBoundingClientRect()];
    const isSeen = at.left > box.left + GUTTER && at.right < box.right;
    const left = isSeen ? file.scrollLeft : Math.max(0, file.scrollLeft + at.right - box.left - box.width * 0.7);
    file.scrollTo({ top, left, behavior: still ? "instant" : "smooth" });
  }
}

/** The tabs of the files. The arrow keys go from one to the next. */
function startTabs(root: HTMLElement): void {
  const tabs = all(root, "[data-tab]");
  const files = all(root, "[data-file]");
  const open = (chosen: number): void => {
    for (const [index, tab] of tabs.entries()) {
      tab.setAttribute("aria-selected", String(index === chosen));
      tab.tabIndex = index === chosen ? 0 : -1;
      files[index]?.toggleAttribute("hidden", index !== chosen);
    }
  };
  for (const [index, tab] of tabs.entries()) {
    tab.addEventListener("click", () => {
      open(index);
    });
    tab.addEventListener("keydown", ({ key }) => {
      const way = { ArrowLeft: -1, ArrowRight: 1 }[key];
      const next = way === undefined ? undefined : (index + way + tabs.length) % tabs.length;
      if (next !== undefined) {
        open(next);
        tabs[next]?.focus();
      }
    });
  }
}

/** Makes an editor work, and gives what drives it. */
export function openEditor(root: HTMLElement): Editor {
  const notes = all(root, "[data-note]");
  const count = root.querySelector<HTMLElement>("[data-count]");
  const every = root.querySelector<HTMLButtonElement>("[data-all]");
  const repaired = new Set<string>();
  let rule: string | undefined;
  const isLeft = (note: HTMLElement): boolean => !repaired.has(note.dataset["repairs"] ?? "");

  const draw = (): void => {
    for (const note of notes) {
      note.hidden = note.dataset["note"] !== rule || !isLeft(note);
    }
    for (const line of all(root, "[data-line]")) {
      delete line.dataset["lit"];
    }
    for (const swap of all(root, "[data-swap]")) {
      const { swap: id = "" } = swap.dataset;
      const about = notes.filter((note) => note.dataset["repairs"] === id);
      swap.dataset["tone"] = about.every(isWarning) ? "warning" : "error";
      swap.querySelector(".was")?.toggleAttribute("hidden", repaired.has(id));
      swap.querySelector(".now")?.toggleAttribute("hidden", !repaired.has(id));
      const lit = about.find((note) => !note.hidden);
      const line = swap.closest<HTMLElement>("[data-line]");
      if (lit !== undefined && line !== null) {
        line.dataset["lit"] = isWarning(lit) ? "warning" : "error";
      }
    }
    const left = notes.filter(isLeft);
    if (count !== null) {
      count.textContent = sum(left);
      count.dataset["count"] = left.length === 0 ? "quiet" : "";
    }
    if (every !== null) {
      every.textContent = left.length === 0 ? "Break it again" : "Repair all";
    }
    const detail: Shown = { rule, repaired };
    root.dispatchEvent(new CustomEvent("editorchange", { bubbles: true, detail }));
  };
  const show = (next: string | undefined): void => {
    rule = next;
    draw();
    const note = notes.find((one) => !one.hidden);
    if (note !== undefined) {
      reveal(note);
    }
  };
  const repair = (swap: string, done = true): void => {
    if (done) {
      repaired.add(swap);
    } else {
      repaired.delete(swap);
    }
    draw();
  };

  /** Opens the finding after this one, or before it, and starts again at the other end. */
  const step = (way: number): void => {
    const left = notes.filter((note) => isLeft(note) || note.dataset["note"] === rule);
    const at = left.findIndex((note) => note.dataset["note"] === rule);
    const next = at === -1 && way < 0 ? -1 : at + way;
    show(left.at(next % left.length)?.dataset["note"]);
  };

  startTabs(root);
  for (const button of all(root, "[data-repair]")) {
    button.addEventListener("click", () => {
      repair(button.dataset["repair"] ?? "");
    });
  }
  for (const button of all(root, "[data-step]")) {
    const way = Number(button.dataset["step"]);
    button.addEventListener("click", () => {
      step(way);
    });
  }
  every?.addEventListener("click", () => {
    const breaks = notes.every((note) => !isLeft(note));
    for (const note of notes) {
      repair(note.dataset["repairs"] ?? "", !breaks);
    }
  });
  draw();
  return { show, repair };
}

const editors = new WeakMap<Element, Editor>();

/** The editor on this part of the page. It is made on the first call. */
export function editorOn(root: HTMLElement): Editor {
  const editor = editors.get(root) ?? openEditor(root);
  editors.set(root, editor);
  return editor;
}

/** Makes every editor of the page work. */
export function startEditors(): void {
  for (const root of all(document, "[data-editor]")) {
    editorOn(root);
  }
}
