export const clamp = (value: number, least = 0, most = 1): number => Math.min(most, Math.max(least, value));

/** From 0 to 1 with a soft start and a soft stop. */
export const smooth = (share: number): number => share * share * (3 - 2 * share);

export const mix = (from: number, to: number, share: number): number => from + (to - from) * share;
