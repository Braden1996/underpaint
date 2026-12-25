/** Starts work that nobody waits for. A failure still reaches the console of the browser. */
export function begin(work: Promise<unknown>): void {
  work.catch(reportError);
}
