import "./look.css";
import { captions, type Film, letter, type Overlay, overlay, panel, said, title } from "@underpaint/overpaint";

import voice from "./voice/first-light.json";

const { words } = voice;
/** The first shot ends in the pause before the letter. */
const CUT = 11;
const film: Film = { size: [1920, 804], seconds: 21.7, cuts: [CUT] };

const close = said(words, "one step too close");
const change = said(words, "change one number");
const safe = said(words, "he walks away");
const spoken = words.filter(({ start }) => start < CUT);

/** One of everything, each on the word that calls for it. */
const firstLight: Overlay = overlay(
  film,
  title("Nevada", { under: "First light", at: 0.5, until: 2.5 }),
  panel("barn.ts", {
    first: 12,
    width: 940,
    place: [500, 330],
    code: [
      {
        at: close.start - 0.4,
        lines: ['const wall = prop("wall", { falls: 7.9 });', 'red.at(0).stand("mark", { right: 1.4 });'],
      },
      {
        at: change.end - 0.3,
        lines: ['const wall = prop("wall", { falls: 7.9 });', 'red.at(0).stand("mark", { right: 0 });'],
      },
    ],
    foot: [
      { at: close.start, tone: "quiet", says: "underpaint check" },
      {
        at: close.end - 0.3,
        tone: "error",
        says: "✕ The wall hits Red",
        count: "1 error",
        more: "At 7.9 seconds. Stand him on the mark.",
        about: "1.4",
      },
      { at: change.end + 0.3, tone: "good", says: "✓ Red is clear of the wall", count: "0 errors", about: "0 }" },
    ],
    until: safe.end + 0.3,
  }),
  captions(spoken),
  letter(["Red.", "The wall is real this time. Stand on the mark.", "Burn this."], {
    at: CUT,
    voice: words,
    paper: "old",
    feelings: { real: "danger", mark: "gain" },
    stains: [{ kind: "mug", at: [0.76, 0.84], size: 0.34, strength: 0.6 }],
    ending: "burn",
  }),
);

export default firstLight;
