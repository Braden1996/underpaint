import { actor, beat, cut, scene } from "../../packages/libraries/rust/pure/block-in-script/src/ts/underpaint.ts";

// The push draws us towards what she knows. Try the still alternative and watch who discovers it first.
const jo = actor("jo", {
  at: [0, 0],
  facing: 0,
  height: 1.72,
  look: "A lighthouse keeper with a short silver braid in a blue wool cardigan",
});
const from = jo.now;
jo.act("watches the horizon through the glass, blinks twice, then lets her shoulders drop", 5);
const until = jo.now;
const relief = beat("relief", {
  from,
  until,
  purpose: "reaction",
  subject: jo,
  motion: "still",
  why: "Leave it to the audience to spot the change.",
});

export default scene({
  id: "push",
  cast: [jo],
  look: "Pale morning light streams through salt-streaked glass onto brass instruments, a chipped mug and damp green woodwork in the lantern room.",
  light: { sky: "golden", sun: [80, 12] },
  filmLanguage: { beats: [relief] },
  shots: cut({ id: "horizon", of: jo, until, size: "medium", lens: 50, operator: "dolly", move: ["push in"] }),
});
