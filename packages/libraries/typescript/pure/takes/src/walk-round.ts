import { button, drag, look, press, rest, take, type Take } from "@underpaint/overpaint/take";

import { desk, stage } from "./desk.ts";

/** Round the stage by hand, and then along behind the film camera. */
const walkRound: Take = take(
  desk("walk-round"),
  look(stage, { fill: 0.92 }),
  drag({ ...stage, spot: [0.62, 0.72] }, [-330, -46], 1.7),
  rest(0.25),
  press(button("Ride")),
  rest(1.2),
);

export default walkRound;
