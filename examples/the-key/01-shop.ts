import {
  actor,
  beside,
  between,
  cut,
  held,
  prop,
  room,
  scene,
  together,
  whole,
} from "../../packages/libraries/rust/pure/block-in-script/src/ts/underpaint.ts";
import { ada as clockmaker, finn as son, key as brass, shop } from "./movie.ts";

// Ada gives her son the key, and does not ask when he comes back.

const bench = prop("bench", {
  at: [0, 1.6],
  size: [1.6, 0.5, 0.8],
  facing: 180,
  material: "wood",
  look: "A clockmaker's bench",
});
const key = held("key", { ...brass.as(), size: [0.03, 0.01, 0.08], material: "metal" });
const ada = actor("ada", {
  ...clockmaker.as("shop"),
  height: 1.7,
  ...beside(bench, "front", 0.4),
  wears: { top: "#46617e" },
});
const finn = actor("finn", {
  ...son.as(),
  height: 1.8,
  at: [2, -0.6],
  facing: 300,
  wears: { cut: "coat", top: "#5a4030" },
});

ada.hold(key).act("polishes the key on a sleeve, slower and slower", 1.2).look(finn);
finn.look(ada).at(0.4).walk(ada).how("quick, then careful for the last step");
together(ada, finn);
const given = whole(ada.now);
ada.give(key, finn).how("lets go late");
const taken = whole(ada.now + 0.6);
finn.at(ada).say("I will bring it back.").how("without looking up");

const talk = between(ada, finn);
export default scene({
  id: "01-shop",
  place: shop.as(),
  props: [room("shop", [0, 0], [6, 5], { look: "Dark panels hung with clocks" }), bench, key],
  cast: [ada, finn],
  shots: cut(
    talk.both({ id: "comes", until: given, size: "medium full", lens: 35 }),
    { id: "gives", until: taken, of: key, size: "close", lens: 85, side: "right", angle: "high angle" },
    talk.over(finn, { id: "promises", until: whole(finn.now), size: "medium close", lens: 65 }),
  ),
});
