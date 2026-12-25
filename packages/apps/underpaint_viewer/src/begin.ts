/** Starts work that nobody waits for. When it fails, the page says so where it says every other fault. */
export const begin = (work: Promise<unknown> | undefined): void => {
  work?.catch((fault: unknown) => {
    reportError(fault);
  });
};
