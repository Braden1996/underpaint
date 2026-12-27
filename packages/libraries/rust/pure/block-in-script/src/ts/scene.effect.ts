import { actor, beat, cut, scene, whole } from "./underpaint.ts";
import type { Scene } from "./underpaint.ts";

// The last train has gone. Nora is relieved to miss it.
// Run underpaint suggest scene.ts --watch --json as you write. See sdk/README.md for every option.
const nora = actor("nora", {
  height: 1.68,
  at: [0, 0],
  facing: 0,
  look: "A woman of thirty in a grey travelling coat, dark hair pinned up",
});

nora.act("checks the station clock and tugs at her coat sleeve", 1.8);
const told = nora.now;
nora.act("breathes out slowly, one corner of her mouth giving way", 2.2);
const answer = nora.now;
nora.say("Good.").how("quietly, to herself");

const news = beat("news", {
  from: told,
  until: answer,
  subject: nora,
  purpose: "reaction",
  attention: "face",
  rhythm: "hold",
  why: "Let us notice the smile before we hear her answer.",
});

const story: Scene = scene({
  id: "platform",
  cast: [nora],
  look: "An empty railway platform at dusk. A yellow lamp lights the wet stone, a wooden bench, an iron clock and the blue handrail beside the tracks.",
  light: { sky: "dusk", haze: 0.1 },
  ground: { material: "stone" },
  filmLanguage: { beats: [news] },
  shots: cut({
    id: "waits",
    of: nora,
    until: whole(nora.now),
    size: "medium close",
    lens: 65,
    operator: "locked",
    // To bring the smile forward, add camera to the import and uncomment the next line.
    // Underpaint protects explicit rigs from automatic changes.
    // rig: camera.slowPush(),
  }),
  expect: [{ kind: "showsFace", who: nora.id, shot: "waits" }],
});

export default story;
