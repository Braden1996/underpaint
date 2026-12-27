import { actor, camera, cut, scene } from "../../packages/libraries/rust/pure/block-in-script/src/ts/underpaint.ts";

// A shared view keeps the listener's hands visible while the speaker talks.
const greta = actor("greta", { at: [-1, 0], facing: 0, height: 1.68, look: "A woman in a charcoal coat" });
const sam = actor("sam", { at: [1, 0], facing: 0, height: 1.82, look: "A man in a grey suit" });
greta.say("There is room for one more.").how("still watching the departing boat");
sam.act("closes one fist at his side, then opens it", 4);

export default scene({
  id: "group",
  cast: [greta, sam],
  look: "Low morning light hits a wooden pier, coiled ropes, damp boards, an empty bench and a row of mooring posts. White paint peels off the rail. Beyond the harbour wall, waves break against black rocks beneath heavy clouds.",
  light: { sky: "golden", sun: [125, 8] },
  shots: cut({
    id: "pier",
    seconds: 4,
    of: greta,
    size: "full",
    lens: 45,
    rig: camera.rig(camera.group([sam], { margin: 0.08, headroom: 0.04, screen: [0.5, 0.52] })),
  }),
  expect: [{ kind: "sees", shot: "pier", what: sam.id }],
});
