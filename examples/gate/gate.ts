import type { Scene } from "../../packages/libraries/rust/pure/block-in-script/src/ts/schema.ts";
import { actor, cut, held, prop, scene } from "../../packages/libraries/rust/pure/block-in-script/src/ts/underpaint.ts";
import { looks, town } from "./town.ts";

const cart = prop("cart", { at: [0.4, 5], size: [1.2, 2, 1.1], material: "wood" });
const lantern = held("lantern", { size: [0.18, 0.18, 0.3], glow: { colour: "#ffb35c", reach: 1.1 } });

const mara = actor("mara", { at: [0, 0], facing: 0, ...looks.mara });
const guard = actor("guard", { at: [0, 10.2], facing: 180, ...looks.guard });

mara.hold(lantern).walk([-1.4, 5], [0, 8.7]).how("slower with every step, the lantern held out");
mara.look(guard).at(10).act("breathes out, and lifts the lantern to show her face", 2);
guard.at(2).look(mara).at(7.5).act("studies her face, and does not move aside", 2);

const film: Scene = scene({
  id: "the-gate",
  light: { sky: "dusk", haze: 0.35 },
  ground: { material: "cobbles" },
  props: [...town, cart, lantern],
  cast: [mara, guard],
  shots: cut(
    { id: "arrival", until: 7.5, of: mara, size: "wide", side: "back right", lens: 32, operator: "dolly" },
    { id: "guard-waits", seconds: 2.5, of: guard, over: mara, size: "medium", side: "front left", lens: 50 },
    { id: "mara-answers", seconds: 2.5, of: mara, over: guard, size: "close", side: "front right", lens: 85 },
    { id: "lantern-light", seconds: 1.5, of: lantern, size: "extreme close", side: "front right", lens: 100 },
  ),
  expect: [
    { kind: "showsFace", shot: "guard-waits", who: "guard" },
    { kind: "leftOf", shot: "mara-answers", what: "mara", of: "guard" },
  ],
});
export default film;
