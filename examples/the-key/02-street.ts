import { actor, cut, prop, scene } from "../../packages/libraries/rust/pure/block-in-script/src/ts/underpaint.ts";
import { ada as clockmaker, finn as son, passers, street } from "./movie.ts";

// He goes down to the harbour. She has followed him as far as the corner, and he does not turn round.

const houses = [-1, 1].flatMap((side) =>
  Array.from({ length: 5 }, (_, at) =>
    prop(`house-${side < 0 ? "west" : "east"}-${at + 1}`, {
      at: [side * 6, at * 6],
      size: [5, 5.6, 8 + ((at * 3) % 4)],
      look: "A tall narrow house with a slate roof",
    }),
  ),
);

const ada = actor("ada", {
  ...clockmaker.as("travelling"),
  height: 1.7,
  at: [-1, 0],
  facing: 5,
  wears: { cut: "coat", top: "#6d7076" },
});
const finn = actor("finn", {
  ...son.as(),
  height: 1.8,
  at: [0.4, 3],
  facing: 0,
  wears: { cut: "coat", top: "#5a4030" },
});
const baker = actor("baker", { ...passers.as("baker"), height: 1.76, at: [2.4, 16], facing: 190 });
const clerk = actor("clerk", { ...passers.as("clerk"), height: 1.66, at: [-2.2, 21], facing: 170 });

finn.walk([0.4, 13]).how("hands deep in the pockets, faster than he needs to");
ada.look(finn).act("lifts one hand to wave, and puts it in her pocket instead", 5);
baker.walk([2.4, 6]).how("in a hurry, blowing into both hands");
clerk.walk([-2.2, 12]).how("eyes on the ground, careful on the wet stones");

export default scene({
  id: "02-street",
  place: street.as(),
  light: { sky: "overcast", haze: 0.3 },
  ground: { material: "cobbles" },
  props: houses,
  cast: [ada, finn, baker, clerk],
  shots: cut(
    {
      id: "goes",
      seconds: 4,
      of: finn,
      size: "wide",
      side: "behind",
      lens: 50,
      story: "He leaves, and will not look back",
    },
    { id: "stays", seconds: 3, of: ada, size: "medium close", side: "front right", lens: 85 },
  ),
});
