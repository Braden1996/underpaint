import { beat, cut } from "../../packages/libraries/rust/pure/block-in-script/src/ts/underpaint.ts";
import type { FilmLanguage, Scene } from "../../packages/libraries/rust/pure/block-in-script/src/ts/underpaint.ts";
import original from "../last-train.ts";

// Film one performance four ways. Keep the original scene and derive both marks from its dialogue.
const nora = original.cast?.find((one) => one.id === "nora");
const porter = original.cast?.find((one) => one.id === "porter");
const ticket = original.props?.find((one) => one.id === "ticket");
const told = porter?.actions?.find((action) => action.kind === "say")?.end;
const answer = nora?.actions?.find((action) => action.kind === "say")?.start;
const first = original.shots?.[0];
const last = original.shots?.[1];
if (!nora || !porter || !ticket || told === undefined || answer === undefined || !first || !last) {
  throw new Error("Keep the two speakers, the ticket and the two original shots in last-train.ts");
}

const news = beat("news", {
  from: told,
  until: answer,
  subject: nora,
  purpose: "reaction",
  attention: "face",
  rhythm: "hold",
  why: "We should see her relief before she answers.",
});

const filmLanguage = {
  styles: [{ name: "observational", weight: 2 }, { name: "intimate" }],
  beats: [news],
} satisfies FilmLanguage;

export const held: Scene = { ...original, id: "held", filmLanguage };

// Keep the porter's uncertain tilt of the head in view while Nora answers.
export const shared: Scene = {
  ...held,
  id: "shared",
  filmLanguage: {
    ...filmLanguage,
    beats: [{ ...news, listener: porter.id, viewpoint: "shared", attention: "action" }],
  },
  expect: [...(original.expect ?? []), { kind: "sees", shot: last.id, what: porter.id }],
  shots: [
    first,
    {
      id: last.id,
      from: last.from,
      seconds: last.seconds,
      of: nora.id,
      toward: porter.id,
      side: "front right",
      size: "full",
      lens: 50,
    },
  ],
};

// The deliberate interruption starts one second into the pause and lasts 0.79 seconds.
// A tripod on the ticket draws attention away from Nora. Keep the original answer and all its promises.
export const insert: Scene = {
  ...held,
  id: "insert",
  shots: [
    first,
    ...cut(
      {
        id: "pause",
        from: last.from,
        until: told + 1,
        of: nora,
        over: porter,
        side: "front right",
        size: "medium close",
        lens: 75,
      },
      {
        id: "ticket-detail",
        seconds: 0.79,
        of: ticket,
        size: "close",
        lens: 75,
        side: "front right",
        allow: { "crowded-shot": "Her seated pose continues off screen. Only the card is in view." },
      },
      {
        id: last.id,
        until: last.from + last.seconds,
        allow: { "crowded-shot": "She stays seated. Her smile and one word carry the answer." },
        of: nora,
        over: porter,
        side: "front right",
        size: "medium close",
        lens: 75,
      },
    ),
  ],
};

// The same cut can be the point. Only the declared preference changes.
export const fragment: Scene = {
  ...insert,
  id: "fragment",
  filmLanguage: {
    ...filmLanguage,
    beats: [{ ...news, rhythm: "fragment", why: "The ticket tells us she wanted to stay." }],
  },
};
