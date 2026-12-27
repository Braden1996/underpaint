import { actor, camera, cut, scene } from "../../packages/libraries/rust/pure/block-in-script/src/ts/underpaint.ts";

// We start with a face and finish with the sea the traveller is watching.
const traveller = actor("traveller", {
  height: 1.75,
  at: [0, 0],
  facing: 0,
  look: "A traveller in a salt-stained blue coat with a red scarf",
});
traveller.act("breathes in the salt air and lets the scarf blow free", 6);

export default scene({
  id: "orbit",
  cast: [traveller],
  look: "A cliff at sunset. A low orange sun lights the grass, a worn footpath, white surf, black rocks and the sea beyond.",
  light: { sky: "golden", sun: [300, 6] },
  shots: cut({
    id: "sea",
    of: traveller,
    seconds: 6,
    size: "medium",
    lens: 35,
    operator: "dolly",
    rig: camera.rig(
      camera.subject(),
      camera.orbit({ degrees: 180 }),
      camera.dolly({ distanceRatio: 1.3, span: [0.5, 1] }),
    ),
  }),
});
