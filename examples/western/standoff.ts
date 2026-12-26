import type { Scene } from "../../packages/libraries/rust/pure/block-in-script/src/ts/schema.ts";
import { actor, scene, soft, way } from "../../packages/libraries/rust/pure/block-in-script/src/ts/underpaint.ts";
import { hat, looks, street } from "./street.ts";

// Coverage: eight cameras film the same four seconds. Nobody has to walk twice for it, so try every one of them.

const ruth = actor("ruth", { at: [0, -1.8], facing: 0, ...looks.ruth });
const cole = actor("cole", { at: [0.4, 8.4], facing: 180, ...looks.cole });

ruth.look(cole).go("stroll", [0, 3.4]).how("without hurry, the right hand loose beside the holster");
cole.look(ruth).act("lets the coat fall open and does not move", 4);

/** Every shot films these seconds. */
const same = { from: 0.4, seconds: 4 } as const;
const [start, end] = [same.from, same.from + same.seconds];
const allow = { "time-jump": "Every camera films the same seconds: this is coverage" };

const film: Scene = scene({
  id: "standoff",
  look: "A western street, late in the day: sun-bleached timber fronts with crooked signs, a boardwalk with a broken plank, a water trough, hitching rails, dust and wheel tracks on the ground, long low sunlight from one end of the street",
  light: { sky: "golden", haze: 0.22, sun: [318, 27] },
  ground: { material: "sand" },
  props: [...street, ...hat(ruth, "#4a3324"), ...hat(cole, "#15161a")],
  cast: [ruth, cole],
  shots: [
    {
      id: "push-in",
      ...same,
      allow,
      of: "ruth",
      size: "full",
      side: "front",
      lens: 50,
      move: ["push in"],
      operator: "dolly",
    },
    {
      id: "orbit",
      ...same,
      allow,
      of: "ruth",
      size: "full",
      side: "front left",
      lens: 28,
      move: ["orbit right"],
      operator: "dolly",
    },
    {
      id: "crane",
      ...same,
      allow,
      of: "ruth",
      size: "wide",
      side: "behind",
      lens: 28,
      move: ["crane up"],
      operator: "dolly",
    },
    {
      id: "dolly-zoom",
      ...same,
      allow,
      of: "cole",
      size: "medium full",
      side: "front",
      lens: 35,
      move: ["dolly zoom"],
      operator: "dolly",
    },
    {
      id: "shoulder",
      ...same,
      allow,
      of: "ruth",
      over: "cole",
      size: "full",
      side: "front right",
      lens: 50,
      operator: "tripod",
    },
    {
      id: "handheld",
      ...same,
      allow,
      of: "ruth",
      size: "medium full",
      side: "back right",
      lens: 28,
      operator: "handheld",
    },
    {
      id: "low",
      ...same,
      allow,
      of: "ruth",
      size: "full",
      side: "front right",
      lens: 24,
      angle: "ground level",
      operator: "steadicam",
    },
    {
      id: "free",
      ...same,
      allow,
      of: "cole",
      size: "wide",
      lens: 24,
      path: way(start, end, (time) => {
        const down = soft(time, start, end - 0.4);
        return {
          eye: [-2.6 + 2.9 * down, -9 + 15.4 * down, 8.5 - 6.75 * down],
          at: [0.4, 8.4, 1.62],
          lens: 24 + 14 * down,
          roll: 16 * (1 - down),
        };
      }),
    },
  ],
});
export default film;
