import "./look.css";
import { type Overlay, overlay, panel } from "@underpaint/overpaint";

const WALL = 'const wall = prop("wall", { falls: 3.8 });';
const stands = (x: string): string => `const red = actor("red", { at: [${x}, -3.9] });`;
const STAYS = 'red.at(0).go("stand");';

/** One number puts Red inside the wall. The check finds it, and another number mends it. */
const code = panel("house.ts", {
  first: 46,
  width: 1000,
  place: (time) => [420 - time * 6, 372],
  code: [
    { at: 0.7, lines: [WALL, stands("1.45"), STAYS] },
    { at: 4.5, lines: [WALL, stands("0"), STAYS] },
  ],
  foot: [
    { at: 1.4, tone: "quiet", says: "underpaint check" },
    {
      at: 2.3,
      tone: "error",
      says: "✕ Red is inside the wall",
      count: "1 error",
      more: "At 3.8 seconds, by 0.12 m. Stand Red farther from it.",
      about: "1.45",
    },
    { at: 5.1, tone: "good", says: "✓ Red is clear of the wall", count: "0 errors", about: "[0" },
  ],
  until: 8,
});

const house: Overlay = overlay({ size: [1920, 804], seconds: 8.5 }, code);

export default house;
