import { type Area, cornerOf, type Film, type Second } from "./film.ts";
import type { CodeStep, FootStep, Panel } from "./layers.ts";

/** The heights of the parts of a panel, in pixels of the film. */
export const PANEL = { bar: 66, row: 44, air: 20, foot: 62, more: 48 } as const;
/** What stands left and right of the code, and how wide a letter of it is. */
const [MARGIN, LETTER] = [86 + 28, 15.4];

/** The last step that has begun at a second. */
export const stepOf = <Step extends { readonly at: Second }>(steps: readonly Step[], time: Second): Step | undefined =>
  steps.findLast(({ at }) => at <= time);

/** The height of the bar and the code. The foot comes below it. */
export function codeHeight({ code }: Panel): number {
  const rows = Math.max(0, ...code.map(({ lines }) => lines.length));
  return PANEL.bar + 2 * PANEL.air + rows * PANEL.row;
}

/** Where a panel is at a second, with its foot open or not. */
export function panelArea(panel: Panel, film: Film, time: Second): Area {
  const more = stepOf(panel.foot, time)?.more === undefined ? 0 : PANEL.more;
  const size = [panel.width, codeHeight(panel) + PANEL.foot] as const;
  const [left, top] = cornerOf(panel.place, film, [size[0], size[1] + PANEL.more], time);
  return { left, top, width: size[0], height: size[1] + more };
}

/** How wide a panel must be for a line. */
export const widthFor = (line: string): number => MARGIN + line.length * LETTER;

/** Where a piece of code stands: its line, its first column and its letters. */
export function whereIs(
  { code }: Panel,
  { at, about }: FootStep,
): readonly [line: number, column: number, letters: number] | undefined {
  const lines = (stepOf<CodeStep>(code, at) ?? code.at(0))?.lines ?? [];
  if (about === undefined || about === "") {
    return undefined;
  }
  const line = lines.findIndex((one) => one.includes(about));
  return line < 0 ? undefined : [line, lines.at(line)?.indexOf(about) ?? 0, about.length];
}
