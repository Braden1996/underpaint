/** Waits until the browser has nothing to draw for a moment, so that work can be done in small parts between two frames. */
export async function rest(): Promise<void> {
  await new Promise<void>((resolve) => {
    // Safari can't say when it rests.
    if ("requestIdleCallback" in window) {
      requestIdleCallback(
        () => {
          resolve();
        },
        { timeout: 200 },
      );
    } else {
      setTimeout(resolve, 16);
    }
  });
}

/** Does one thing after the other, and waits for a quiet moment before each. */
export async function inTurn(steps: readonly (() => void)[]): Promise<void> {
  const [step, ...others] = steps;
  if (step !== undefined) {
    await rest();
    step();
    await inTurn(others);
  }
}
