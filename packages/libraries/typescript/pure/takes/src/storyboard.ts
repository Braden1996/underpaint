import { button, look, move, named, press, rest, tab, take, type Take } from "@underpaint/overpaint/take";

import { desk } from "./desk.ts";

/** Above the name of a board, on its picture: the hand must not cover what it points at. */
const OVER = [1.7, -1.6] as const;

/** From the stage to the storyboard, over its boards, and back. */
const storyboard: Take = take(
  desk("storyboard"),
  rest(0.2),
  press(tab("Storyboard")),
  look(named("region", "The letter"), { fill: 0.98 }),
  move(button("Mara answers", { nth: 1, spot: OVER })),
  rest(0.3),
  move(button("Rises", { spot: OVER })),
  rest(0.3),
  move(button("Hand over", { spot: OVER })),
  rest(0.4),
  press(tab("Stage")),
);

export default storyboard;
