import { beat, type Scene } from "../../packages/libraries/rust/pure/block-in-script/src/ts/underpaint.ts";
import rescue from "../rescue.ts";

// The same rescue could be about her expression. Choose attention: "face" for that reading.
const lift = rescue.shots?.find((shot) => shot.id === "haul");
if (!lift) throw new Error("Keep the haul shot in rescue.ts");

export default {
  ...rescue,
  id: "haul",
  filmLanguage: {
    beats: [
      beat("over-the-edge", {
        subject: "alien",
        listener: "traveller",
        from: lift.from,
        until: lift.from + lift.seconds,
        attention: "action",
        purpose: "action",
        rhythm: "hold",
        why: "Hold on the lift so we see how she gets him over the edge before the bird’s silent stare.",
      }),
    ],
  },
} satisfies Scene;
