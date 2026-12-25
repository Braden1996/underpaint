import "./look.css";
import { captions, type Film, note, type Overlay, overlay, title } from "@underpaint/overpaint";

import voice from "./voice/first-light.json";

const film: Film = { size: [1080, 1920], seconds: 10.8 };
const words = voice.words.filter(({ start }) => start < film.seconds);

/** The first shot again, for a phone. The captions light up with the voice. */
const firstLight: Overlay = overlay(
  film,
  title("Nevada", { under: "First light", at: 0.4, until: 2.5 }),
  captions(words, { close: "danger", falls: "danger", away: "gain" }),
  note("The wall weighs two tons. It has one window.", { at: 6.6, until: 10.4 }),
);

export default firstLight;
