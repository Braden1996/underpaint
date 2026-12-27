import type { Performer } from "../../packages/libraries/rust/pure/block-in-script/src/ts/schema.ts";
import {
  beast,
  beat,
  camera,
  cause,
  cut,
  fallTime,
  prop,
  scene,
} from "../../packages/libraries/rust/pure/block-in-script/src/ts/underpaint.ts";

// Jo and the hound keep pace as a ball drops beside the track. Check the landing with underpaint impacts.
const seconds = 3;
const speed = 2.5;
const start = -(speed * seconds) / 2;
const jo: Performer = {
  id: "jo",
  at: [-0.8, start],
  facing: 0,
  height: 1.72,
  look: "A runner in a blue tracksuit and white shoes",
  actions: [
    {
      kind: "walk",
      pace: "run",
      start: 0,
      end: seconds,
      to: [-0.8, -start],
      how: "runs lightly, matching the hound stride for stride",
    },
  ],
};
const hound = beast("hound", {
  from: 0,
  to: seconds,
  tall: 0.75,
  steps: 2,
  colour: "#775437",
  way: (t) => ({ at: [0.7, start + t * speed] }),
  look: "A lean brown hound with a white muzzle",
});

const drop = cause("drop", { at: 1, does: "A yellow ball drops beside the runners." });
const height = 1.25;
const ball = prop("ball", {
  size: [0.22, 0.22, 0.22],
  at: [1.8, 0],
  shape: "ball",
  lift: height,
  colour: "#f6cc30",
  look: "A yellow rubber ball",
  body: { until: drop.id, weight: 0.3, bounce: 0.35 },
});
const lands = drop.at + fallTime(height);
const landing = beat("landing", {
  from: drop.at,
  until: seconds,
  subject: ball,
  purpose: "action",
  attention: "action",
  why: "Keep the ball in view when it hits the track beside the runners.",
});

export default scene({
  id: "stride",
  cast: [jo],
  props: [hound.props, ball],
  causes: [drop],
  filmLanguage: { beats: [landing] },
  look: "An outdoor training track in morning light. White painted lines cross cracked red clay. Behind the fence, long grass bends towards willows along the river bank and bright clouds reflect in puddles.",
  light: { sky: "golden", sun: [90, 18] },
  motion: {
    feet: [jo],
    stride: [jo],
    paws: [hound.trunk],
    // Keep the recorded stride around the estimated landing, in scene seconds.
    protect: [[lands - 0.2, lands + 0.2]],
  },
  shots: cut({
    id: "together",
    of: jo,
    seconds,
    lens: 35,
    size: "full",
    operator: "dolly",
    rig: camera.rig(camera.group([hound.trunk, ball])),
  }),
});
