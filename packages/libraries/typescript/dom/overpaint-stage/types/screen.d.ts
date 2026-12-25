import type { Clock } from "../src/screen/clock.effect.ts";
import type { Projector } from "../src/screen/play.ts";

declare global {
  var overpaintClock: Clock | undefined;
  var overpaintScreen: Projector | undefined;
}
