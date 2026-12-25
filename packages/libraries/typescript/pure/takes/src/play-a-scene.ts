import { button, look, press, rest, take, type Take } from "@underpaint/overpaint/take";

import { desk, stage } from "./desk.ts";

/** A press on a scene in the timeline, and the stage plays it. */
const playAScene: Take = take(
  desk("play-a-scene"),
  rest(0.3),
  press(button("2 The letter")),
  look(stage, { fill: 0.96, pace: "slow" }),
  rest(4.9),
);

export default playAScene;
