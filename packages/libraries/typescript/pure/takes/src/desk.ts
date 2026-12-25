import { button, css, type Setting, type Target } from "@underpaint/overpaint/take";

/** The large picture in the middle of the desk. */
export const stage: Target = css("main canvas", { nth: 0 });

/** How every take of the desk looks: `scripts/takes.sh` builds the page. Each one comes wide, and tall for phones. */
export const desk = (name: string): Setting => ({
  page: ".sergeant/out/underpaint/marketing/desk",
  window: [1440, 900],
  formats: [
    { name, size: [1600, 1000], margin: 52 },
    { name: `${name}-tall`, size: [1080, 1350], margin: 52, whole: { at: stage, fill: 0.8 }, closer: 1.25 },
  ],
  // The colour of the site, with the light of the two stand-ins in it.
  backdrop: {
    color: "#0e0f11",
    lights: [
      { color: "#5f2320", at: [0.08, 0.96], size: 0.5 },
      { color: "#1f3566", at: [0.94, 0.06], size: 0.52 },
    ],
  },
  rate: 60,
  density: 2,
  ready: button("Rises"),
  home: [0.58, 0.72],
  loops: true,
});
