/** How far a thing is that starts at a second and takes some: 0 before it, and 1 after it. */
export const share = (time: number, start: number, long: number): number =>
  Math.min(1, Math.max(0, (time - start) / long));

export const mix = (from: number, to: number, part: number): number => from + (to - from) * part;

/** Quick at first and slow at the end, as something that arrives. */
export const arrive = (part: number): number => 1 - (1 - part) ** 4;

/** The same, with less haste. */
export const settle = (part: number): number => 1 - (1 - part) ** 2;

/** What is going on at a second: the last step that has begun, and the one before it. */
export function stepAt<Step extends { readonly at: number }>(
  steps: readonly Step[],
  time: number,
): readonly [now: Step | undefined, before: Step | undefined] {
  const begun = steps.filter(({ at }) => at <= time);
  return [begun.at(-1), begun.at(-2)];
}
