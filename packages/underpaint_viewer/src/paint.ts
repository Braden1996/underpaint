/** The usual colour of each material, as in the film. */
const USUAL: ReadonlyMap<string, string> = new Map([
  ["plaster", "#c9c2b4"],
  ["stone", "#96928a"],
  ["brick", "#9c5942"],
  ["wood", "#805c3b"],
  ["cobbles", "#827e77"],
  ["earth", "#867058"],
  ["grass", "#627c3e"],
  ["snow", "#e6ecf2"],
  ["sand", "#cfb88c"],
  ["water", "#2f4d5e"],
  ["leaves", "#4a6830"],
  ["tiles", "#8c4c39"],
  ["metal", "#8a8e94"],
  ["cloth", "#8a3f3c"],
]);

/** The colour that a script gives a thing, or else the usual one of its material. */
export const paintOf = (material = "plaster", colour?: string): string => colour ?? USUAL.get(material) ?? "#999999";
