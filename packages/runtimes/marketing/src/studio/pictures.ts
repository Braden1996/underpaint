const FILES: Readonly<Record<string, string>> = import.meta.glob<string>("../assets/studio/*", {
  eager: true,
  import: "default",
  query: "?url",
});

/** The address of something that `scripts/studio.sh` drew. */
export function drawn(name: string): string {
  const address = FILES[`../assets/studio/${name}`];
  if (address === undefined) {
    throw new Error(`There is no ${name}. Run scripts/studio.sh`);
  }
  return address;
}
