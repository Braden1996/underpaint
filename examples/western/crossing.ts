import type { Scene } from "../../packages/libraries/rust/pure/block-in-script/src/ts/schema.ts";
import { actor, cut, prop, scene } from "../../packages/libraries/rust/pure/block-in-script/src/ts/underpaint.ts";
import { hat, looks, street } from "./street.ts";

/** Metres east of the middle of the street. */
const lane = 1.4;

const box = prop("box", { at: [0, 4], size: [1.2, 1.2, 1.1], material: "wood" });
const ruth = actor("ruth", { at: [lane, 8.6], facing: 180, ...looks.ruth });

ruth.walk([lane, 1]).how("in no hurry, eyes on the far end of the street");

const film: Scene = scene({
  id: "crossing",
  light: { sky: "golden", haze: 0.22, sun: [210, 34] },
  ground: { material: "sand" },
  props: [...street, ...hat(ruth, "#4a3324"), box],
  cast: [ruth],
  shots: cut({
    id: "she-crosses",
    seconds: 6,
    of: box,
    size: "wide",
    lens: 30,
    path: [
      { time: 0, eye: [-0.7, -3.6, 2.2], at: [0, 5, 0.9] },
      { time: 6, eye: [-0.7, -3.6, 2.2], at: [0, 5, 0.9] },
    ],
  }),
});
export default film;
