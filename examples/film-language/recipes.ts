import { actor, camera, cut, scene } from "../../packages/libraries/rust/pure/block-in-script/src/ts/underpaint.ts";
import type { CameraRig, Take } from "../../packages/libraries/rust/pure/block-in-script/src/ts/underpaint.ts";

// Coverage, like western/standoff.ts. The runner performs the same four seconds for every camera.
// Watch the horizon and the apparent speed. No cut sequence is implied.
const runner = actor("runner", {
  at: [0, -3],
  facing: 0,
  height: 1.76,
  look: "A courier with cropped hair in a mustard jacket and black boots",
});
runner.go("stroll", [0, 0.2]).how("each step carefully balanced on the painted line");

const shot = {
  from: 0,
  seconds: 4,
  of: runner,
  size: "full",
  lens: 32,
  operator: "dolly",
  allow: { "time-jump": "Each view films the same four seconds for comparison." },
} satisfies Omit<Take, "id">;
// Keep the single runner's type so individual shots can change size.
const view = (id: string, rig: CameraRig) => ({ ...shot, id, rig }) satisfies Take;
const body = camera.subject();
const door = camera.fixed({ eye: [0, 5, 1.5], at: [0, -1, 1.1] });
const route = camera.route({ offset: [3, -2, 0.4], lookAhead: 0.2, smoothing: 0.25 });
const middle = camera.span(shot, { from: 1, until: 3 });

export default scene({
  id: "recipes",
  cast: [runner],
  look: "An empty airfield. Low winter sun lights yellow stripes, cracks in the concrete, wind socks and an old hangar with two wide doors under a clear sky. Long shadows cross the runway towards a distant line of pine trees.",
  light: { sky: "golden", sun: [230, 9] },
  ground: { material: "stone" },
  shots: cut(
    view("still", camera.rig(door)),
    view("full-circle", camera.rig(body, camera.orbit({ degrees: 360, ease: "linear" }))),
    view("around", camera.rig(body, camera.verticalArc({ degrees: 110 }))),
    view("closer", camera.rig(body, camera.dolly({ distanceRatio: 0.8, span: middle }))),
    view("slide", camera.rig(body, camera.truck({ metres: 2, holdAim: true }))),
    view("rise", camera.rig(body, camera.pedestal({ metres: 0.5 }))),
    view("look", camera.rig(door, camera.pan({ degrees: 6 }), camera.tilt({ degrees: -4 }))),
    view("lean", camera.rig(body, camera.roll({ degrees: 15 }))),
    { ...view("detail", camera.rig(body, camera.zoom({ lens: 65 }))), size: "medium" },
    view("stretch", camera.rig(body, camera.dollyZoom({ distanceRatio: 0.7 }))),
    view("alongside", camera.rig(route)),
    {
      ...view("selfie", camera.rig(camera.mount({ host: runner, anchor: "eyes", offset: [0, 1.6, 0.1] }))),
      size: "medium",
    },
    view("spiral", camera.spiral({ degrees: 240, distanceRatio: 1.25, rise: 60 })),
    view("back", camera.backwardOrbit({ degrees: -110, distanceRatio: 1.5 })),
    view("swing", camera.pendulum({ degrees: 50 })),
    view("reveal", camera.risingReveal({ metres: 3 })),
    view("near", camera.slowPush()),
    view("turn", camera.whipPan({ degrees: 14 })),
    view("air", camera.overheadFlight({ at: [0, -1, 0], height: 12, metres: 4 })),
    view("late", camera.delayedTracking({ offset: [-3, -2, 1] })),
    view("bank", camera.fpvBank(route, { degrees: 20 })),
  ),
});
