/** Scenes whose sound stays in memory. */
const KEPT = 6;

/** The sounds of the scenes that somebody heard last, by their file. A scene of a minute takes twenty megabytes. */
export class Tapes<Tape> {
  readonly #read: (file: string) => Promise<Tape>;
  /** The one that was wanted last is at the end. Nothing stands for one that is on its way or did not come. */
  readonly #files = new Map<string, Tape | undefined>();
  readonly #missed = new Set<string>();

  constructor(read: (file: string) => Promise<Tape>) {
    this.#read = read;
  }

  of(file: string): Tape | undefined {
    return this.#files.get(file);
  }

  /** Reads it unless it is here. The one that nobody wanted for the longest time goes, and never the one that plays. */
  async want(file: string): Promise<void> {
    const isKnown = this.#files.has(file);
    const tape = this.#files.get(file);
    this.#files.delete(file);
    this.#files.set(file, tape);
    if (isKnown) return;
    const oldest = this.#files.keys().next().value;
    if (this.#files.size > KEPT && oldest !== undefined) this.#files.delete(oldest);
    try {
      const heard = await this.#read(file);
      if (this.#files.has(file)) this.#files.set(file, heard);
    } catch {
      // The film goes on without its sound, and its captions are still there.
      this.#missed.add(file);
    }
  }

  /** Asks again for what did not come. Not at every picture, or a server that is gone would be asked without an end. */
  retry(): void {
    for (const file of this.#missed) if (this.#files.get(file) === undefined) this.#files.delete(file);
    this.#missed.clear();
  }
}
