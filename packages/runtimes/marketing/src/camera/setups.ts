/** The shots of `examples/western/standoff.ts`, in the order in which the film has them. Each one films the same four seconds. */
export interface Setup {
  readonly id: string;
  readonly name: string;
  /** What a camera report says of it. */
  readonly lens: string;
  readonly frame: string;
  readonly rig: string;
  /** Why somebody would choose it. */
  readonly does: string;
}

/** How long each one is in the film, in seconds. */
export const LASTS = 4;

export const SETUPS: readonly Setup[] = [
  {
    id: "push-in",
    name: "Push in",
    lens: "50 mm",
    frame: "Full, front",
    rig: "Dolly",
    does: "Closes on her while she closes on him.",
  },
  {
    id: "orbit",
    name: "Orbit",
    lens: "28 mm",
    frame: "Full, front left",
    rig: "Dolly",
    does: "Swings round her and lets the street go by.",
  },
  {
    id: "crane",
    name: "Crane up",
    lens: "28 mm",
    frame: "Wide, behind",
    rig: "Crane",
    does: "Leaves her small in the town.",
  },
  {
    id: "dolly-zoom",
    name: "Dolly zoom",
    lens: "35 mm, zooming",
    frame: "Medium full, front",
    rig: "Dolly",
    does: "Holds his size while the street stretches behind him.",
  },
  {
    id: "shoulder",
    name: "Over the shoulder",
    lens: "50 mm",
    frame: "Full, over Cole",
    rig: "Tripod",
    does: "Puts you where he stands.",
  },
  {
    id: "handheld",
    name: "Handheld",
    lens: "28 mm",
    frame: "Medium full, back right",
    rig: "Handheld",
    does: "Walks with her and shakes a little.",
  },
  {
    id: "low",
    name: "Ground level",
    lens: "24 mm",
    frame: "Full, front right",
    rig: "Steadicam",
    does: "Makes her as tall as the houses.",
  },
  {
    id: "free",
    name: "Free flight",
    lens: "24 to 38 mm",
    frame: "Your own path",
    rig: "None",
    does: "Drops over the roofs, rolls level and lands on him.",
  },
];
