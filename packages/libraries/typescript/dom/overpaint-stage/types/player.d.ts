import type { Player } from "../src/play.ts";

declare global {
  var overpaint: Player | undefined;
}
