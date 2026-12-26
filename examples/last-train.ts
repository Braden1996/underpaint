import type { Scene } from "../packages/libraries/rust/pure/block-in-script/src/ts/schema.ts";
import {
  actor,
  beside,
  between,
  cut,
  held,
  prop,
  scene,
  together,
  wall,
  whole,
} from "../packages/libraries/rust/pure/block-in-script/src/ts/underpaint.ts";

// The change: she came to leave, the last train has gone, and she is relieved.

const bench = prop("bench", {
  at: [0, 0],
  size: [1.8, 0.5, 0.46],
  facing: 180,
  material: "wood",
  look: "A slatted oak bench",
});
const lamp = prop("lamp", {
  at: [1.6, 0.3],
  size: [0.24, 0.24, 0.34],
  lift: 2.4,
  glow: { colour: "#ffd9a0", reach: 1.6 },
  look: "An iron platform lamp",
});
const suitcase = prop("suitcase", {
  at: [-0.75, -0.55],
  size: [0.6, 0.22, 0.42],
  material: "wood",
  look: "A small tan suitcase, tied with string",
});
const ticket = held("ticket", { size: [0.09, 0.01, 0.05], colour: "#f0e4c0", look: "A pink card ticket" });

const nora = actor("nora", {
  height: 1.68,
  ...beside(bench, "front", 0.2),
  facing: 180,
  look: "About thirty, dark hair pinned up, grey wool coat, good shoes",
  wears: { cut: "coat", head: "long", top: "#6b6f78" },
});
const porter = actor("porter", {
  height: 1.75,
  at: [4.2, -1.0],
  facing: 270,
  manner: "old",
  look: "About sixty-five, white moustache, navy porter's jacket and cap",
});

nora.hold(ticket, { grip: "upright" }).already("sit", 99, bench).how("coat still buttoned to the neck");
nora.at(0.4).act("runs a thumb along the edge of the ticket, over and over", 1.4);
porter.walk(nora).how("in no hurry, keys knocking at the hip");
nora
  .at(porter.now - 1.2)
  .look(porter)
  .how("chin up at once, ready for bad news");
porter.look(nora).say("That was the last one, miss.").how("softly, cap already in one hand");
const told = together(nora, porter);
nora
  .act("breathes in to answer, and nothing comes", 1)
  .act("looks down at the ticket, and one corner of the mouth gives way", 1.2)
  .say("Good.")
  .how("almost to herself, on the breath out");
porter.meanwhile("tilts the head, not sure he heard right", 1);

const talk = between(nora, porter, "right");
const story: Scene = scene({
  id: "the-last-train",
  look: "Live-action drama, a small country railway platform late at night, wet stone, one warm lamp, blue dark beyond, light mist",
  light: { sky: "night", haze: 0.3 },
  ground: { material: "stone" },
  props: [
    bench,
    lamp,
    suitcase,
    ticket,
    wall("station", [-4, 0.7], [4, 0.7], { material: "brick", height: 3.4, look: "The brick wall of the station" }),
  ],
  cast: [nora, porter],
  shots: cut(
    talk.single(nora, { id: "waits", until: told - 1, size: "wide", lens: 32, operator: "dolly" }),
    talk.over(nora, { id: "good", until: whole(nora.now), size: "medium close", lens: 75 }),
  ),
  expect: [
    { kind: "showsFace", shot: "good", who: nora.id },
    { kind: "holds", who: nora.id, prop: ticket.id, time: told },
  ],
});
export default story;
