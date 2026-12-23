import type { Scene } from "./schema.ts";
import { actor, cut, room, scene } from "./underpaint.ts";

const ada = actor("ada", {
  height: 1.7,
  at: [-1.6, 0],
  facing: 90,
  look: "A clockmaker of about sixty, silver hair in a bun, brown work apron",
  wears: { cut: "coat", head: "short", hair: "#b8b4ac", top: "#6a4a32" },
});

ada
  .hold("key", { grip: "point" })
  .look("clock")
  .wait(0.8)
  .walk([1.3, 0])
  .wait(0.4)
  .reach("clock", 1.2, { hand: "left" });

const clock: Scene = scene({
  id: "the-clock",
  look: "A small workshop at dusk, live-action period drama, warm lamp light, dust in the air",
  light: { sky: "dusk", haze: 0.1 },
  ground: { material: "wood" },
  props: [
    room("shop", [0, 0], [5, 4.6], { material: "plaster", colour: "#8f8468" }),
    { id: "clock", at: [2.1, 0], size: [0.5, 0.35, 1.9], facing: 270, material: "wood", look: "A tall oak clock" },
    { id: "lamp", at: [1.9, 1.7], size: [0.16, 0.16, 0.24], lift: 1.5, glow: { colour: "#ffb45e", reach: 2.2 } },
    { id: "key", at: [0, 0], size: [0.03, 0.01, 0.12], material: "metal", look: "A small brass key" },
  ],
  cast: [ada],
  shots: cut(
    {
      id: "enters",
      seconds: 3,
      of: "ada",
      size: "full",
      side: "left",
      lens: 24,
      operator: "dolly",
      without: ["shop-north"],
      story: "Careful, slow steps",
    },
    {
      id: "touch",
      seconds: 3,
      of: "ada",
      size: "medium",
      side: "front left",
      lens: 35,
      without: ["shop-east"],
      story: "A held breath, then a smile",
    },
  ),
  expect: [
    { kind: "showsFace", shot: "touch", who: "ada" },
    { kind: "holds", who: "ada", prop: "key", time: 5 },
  ],
});

export default clock;
