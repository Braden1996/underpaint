/** The colours of text, and what each of them may stand on. */
const PAIRS = [
  ["text", "page"],
  ["text", "panel"],
  ["text", "raised"],
  ["soft", "page"],
  ["soft", "panel"],
  ["soft", "raised"],
  ["error", "panel"],
  ["ready", "panel"],
  ["amber", "panel"],
] as const;
/** What WCAG 2 asks for between text and what is behind it. */
const LEAST = 4.5;

/** How light a colour looks, from 0 to 1. A sheet may write it with three digits. */
function light(sheet: string, name: string): number {
  const written = new RegExp(`--${name}:\\s*#([0-9a-f]{3,6})\\b`, "iu").exec(sheet)?.[1];
  if (written === undefined) {
    throw new Error(`no sheet has a colour named --${name}`);
  }
  const hex = written.length === 3 ? written.replaceAll(/./gu, "$&$&") : written;
  const channel = (at: number): number => {
    const value = Number.parseInt(hex.slice(at, at + 2), 16) / 255;
    return value <= 0.040_45 ? value / 12.92 : ((value + 0.055) / 1.055) ** 2.4;
  };
  return 0.2126 * channel(0) + 0.7152 * channel(2) + 0.0722 * channel(4);
}

/** The pairs of colours of the brand that are too close to read. */
export function faintPairs(sheet: string): string[] {
  return PAIRS.flatMap(([text, ground]) => {
    const [dark = 0, bright = 0] = [light(sheet, text), light(sheet, ground)].toSorted((a, b) => a - b);
    const contrast = (bright + 0.05) / (dark + 0.05);
    return contrast < LEAST
      ? [`--${text} on --${ground} has a contrast of ${contrast.toFixed(1)}, under ${LEAST}`]
      : [];
  });
}
