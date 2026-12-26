import type { Scene } from "../../packages/libraries/rust/pure/block-in-script/src/ts/schema.ts";
import {
  actor,
  cut,
  prop,
  scene,
  sound,
} from "../../packages/libraries/rust/pure/block-in-script/src/ts/underpaint.ts";
import { hat, looks, street } from "./street.ts";

// Ruth comes up the street for the strongbox, and Cole stands before it. `ambush-broken.ts` is the same scene with four faults.

const freight = prop("freight", { at: [0.3, 1.8], size: [1.5, 2.6, 1.2], material: "wood", colour: "#7a5637" });
const strongbox = prop("strongbox", { at: [0.6, 12.8], size: [0.6, 0.45, 0.5], material: "metal", colour: "#8a6a35" });
const ruth = actor("ruth", { at: [0.3, -3], facing: 0, ...looks.ruth });
const cole = actor("cole", { at: [0.6, 11.6], facing: 180, ...looks.cole });

ruth.look(cole);
ruth.walk([1.9, 0.4], [1.9, 3.4], [0.4, 7.6]).how("without hurry, the right hand loose beside the holster");
ruth.at(0).act("walks as if nobody else were there", 5);
ruth.at(8.4).act("stands, and lets the hand hang open", 4);
cole.look(ruth).act("lets the coat fall open and does not move", 4);
cole.at(8).act("tips the head back a little and waits", 4);

const film: Scene = scene({
  id: "ambush",
  light: { sky: "golden", haze: 0.2, sun: [250, 36] },
  ground: { material: "sand" },
  props: [...street, ...hat(ruth, "#4a3324"), ...hat(cole, "#15161a"), freight, strongbox],
  cast: [ruth, cole],
  sounds: [
    sound("wind over the sand", { start: 0, level: "bed", like: ["wind"] }),
    sound("boots on dry ground", { start: 0.3, end: 8.3, of: ruth, like: ["steps"] }),
    sound("a church bell, far off", { start: 8.2, like: ["bell"] }),
    sound("his coat falls open", { start: 9.6, end: 10.4, of: cole, like: ["cloth"] }),
  ],
  shots: cut(
    {
      id: "arrival",
      until: 5,
      of: ruth,
      size: "wide",
      lens: 35,
      path: [
        { time: 0, eye: [-2.6, 7, 2.9], at: [0.6, 0, 0.8] },
        { time: 5, eye: [-2.3, 8, 2.5], at: [0.7, 1.8, 0.9] },
      ],
    },
    { id: "the-street", seconds: 3, of: ruth, size: "full", side: "front", lens: 35, operator: "steadicam" },
    { id: "cole-waits", seconds: 2.5, of: cole, over: ruth, size: "medium full", side: "front left", lens: 40 },
    { id: "ruth-answers", seconds: 2.5, of: ruth, over: cole, size: "medium full", side: "front right", lens: 40 },
    {
      id: "the-strongbox",
      seconds: 3,
      of: strongbox,
      size: "wide",
      lens: 35,
      path: [
        { time: 13, eye: [3.4, 9.6, 1.5], at: [0.6, 12.6, 0.7] },
        { time: 16, eye: [3, 10.2, 1.4], at: [0.6, 12.6, 0.6] },
      ],
    },
  ),
});
export default film;
