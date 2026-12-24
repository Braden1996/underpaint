import type { Scene } from "./schema.ts";
import { actor, beside, between, cut, held, prop, room, scene, sound, table, together, whole } from "./underpaint.ts";

// The change: a man who said he was nobody's brother is found out, and lies.

const hearth = prop("hearth", {
  at: [-2.6, 2.45],
  size: [1.5, 0.6, 0.4],
  facing: 180,
  material: "stone",
  look: "A low brick hearth, black with soot",
});
const fire = prop("fire", {
  at: [-2.6, 2.47],
  size: [0.5, 0.3, 0.42],
  lift: 0.4,
  shape: "cone",
  glow: { colour: "#ff7a2a", reach: 1.9 },
  look: "A small log fire",
});
const oak = table("table", { at: [-0.35, -0.2], size: [1.5, 0.85, 0.74], material: "wood", look: "A worn oak table" });
const candle = prop("candle", {
  at: [-0.45, -0.1],
  size: [0.07, 0.07, 0.2],
  lift: 0.74,
  shape: "cylinder",
  glow: { colour: "#ffb45e", reach: 0.95 },
  look: "A thick tallow candle",
});
const letter = held("letter", { size: [0.17, 0.02, 0.12], colour: "#efe6cf", look: "A folded letter, red wax seal" });

const osric = actor("osric", {
  height: 1.86,
  ...beside(hearth, "front", 0.55),
  look: "About fifty, heavy, bald, grey stubble, linen shirt, leather apron",
  wears: { head: "bald", top: "#b9a78a", legs: "#4a3a2c" },
});
const wren = actor("wren", {
  height: 1.66,
  at: [0.75, 1.15],
  facing: 270,
  look: "About twenty-five, cropped red hair, muddy green coat, still cold from the road",
  wears: { cut: "coat", head: "short", top: "#3f5a3a", hair: "#8c3b1e" },
});

wren.hold(letter, { grip: "upright" }).look(osric);
osric
  .look(fire)
  .act("warms both hands at the fire", 0.7)
  .look(wren)
  .how("over one shoulder first, the rest of the body late");
const walks = osric.now;
osric.go("stroll", wren).how("heavy on tired feet, wiping both palms on the apron");
const arrives = osric.now;
wren
  .at(osric.now - 0.6)
  .give(letter, osric)
  .how("elbow at the side, not sure this is the right man");
const taken = together(osric, wren);

osric
  .look(letter)
  .act("turns the letter to the firelight and sees the seal, and the breath stops", 1.1)
  .act("moves a thumb once across the wax, and swallows", 0.9)
  .look(wren)
  .say("I have no brother.")
  .how("quietly, a little too fast")
  .act("holds the look a moment too long", 0.6);
wren.at(osric).meanwhile("lets both shoulders sink a little", 0.6);

const talk = between(osric, wren, "right");

const story: Scene = scene({
  id: "the-letter",
  look: "Live-action period drama. A tavern at night, lit by a hearth and one candle: deep shadows, shallow focus, natural skin, a little film grain",
  light: { sky: "dusk", haze: 0.1 },
  ground: { material: "wood", colour: "#6a4c33" },
  props: [room("tavern", [0, 0], [7, 5.8], { colour: "#a08c70", height: 3 }), hearth, fire, oak, candle, letter],
  cast: [osric, wren],
  shots: cut(
    talk.single(osric, { id: "takes-it", until: taken, size: "medium full", lens: 35, operator: "steadicam" }),
    talk.over(osric, { id: "denies-it", until: whole(wren.now), size: "medium close", lens: 65 }),
  ),
  sounds: [
    sound("fire crackles", { start: 0, level: "bed", of: fire, like: ["fire"] }),
    sound("wind at the shutters", { start: 0, level: "bed", like: ["wind"] }),
    sound("steps on boards", { start: walks, end: arrives, of: osric, like: ["steps"] }),
    sound("Osric's breath stops", { start: taken, of: osric, like: ["breath"] }),
  ],
  expect: [
    { kind: "leftOf", shot: "denies-it", what: osric.id, of: wren.id },
    { kind: "showsFace", shot: "denies-it", who: osric.id },
    { kind: "holds", who: wren.id, prop: letter.id, time: 1 },
    { kind: "holds", who: osric.id, prop: letter.id, time: taken },
  ],
});

export default story;
