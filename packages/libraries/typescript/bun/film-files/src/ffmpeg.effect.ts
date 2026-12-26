/** Every player reads the colours of a film with these marks in the same way. */
export const COLOUR = "scale=out_color_matrix=bt709:out_range=tv,format=yuv420p";
export const MARKS: readonly string[] = ["-colorspace", "bt709", "-color_primaries", "bt709", "-color_trc", "bt709"];

/** Waits for a program, and fails when it did. */
export async function ended(program: string, child: { readonly exited: Promise<number> }): Promise<void> {
  const code = await child.exited;
  if (code !== 0) {
    throw new Error(`${program} stopped with ${code}`);
  }
}
