/** Red, green and blue, each from 0 to 1. */
export type Rgb = readonly [number, number, number];

const linear = (part: number): number => (part <= 0.04045 ? part / 12.92 : ((part + 0.055) / 1.055) ** 2.4);

/** The hue of a colour in OKLCH, in degrees. A theme gives it its own lightness, so that words on it can be read. */
export const hueOf = ([red, green, blue]: Rgb): number => {
  const [r, g, b] = [linear(red), linear(green), linear(blue)];
  const l = Math.cbrt(0.4122 * r + 0.5363 * g + 0.0515 * b);
  const m = Math.cbrt(0.2119 * r + 0.6807 * g + 0.1074 * b);
  const s = Math.cbrt(0.0883 * r + 0.2817 * g + 0.63 * b);
  const across = 1.978 * l - 2.4286 * m + 0.4506 * s;
  const down = 0.0259 * l + 0.7828 * m - 0.8087 * s;
  return Math.round(((Math.atan2(down, across) * 180) / Math.PI + 360) % 360);
};
