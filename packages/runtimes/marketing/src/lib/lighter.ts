type Files = Readonly<Record<string, string>>;

const FIRST: Files = import.meta.glob<string>("../assets/{checks,films,recordings,studio}/*.mp4", {
  eager: true,
  import: "default",
  query: "?url",
});
/** The same films by the same names, as `scripts/lighter.sh` writes them. */
const COPIES: Files = import.meta.glob<string>("../assets/av1/*/*.mp4", {
  eager: true,
  import: "default",
  query: "?url",
});

const copyOf = new Map(
  Object.entries(FIRST).map(([name, address]) => [address, COPIES[name.replace("/assets/", "/assets/av1/")]]),
);

/** The most that any film here asks of a machine. */
const HARDEST = { width: 1600, height: 1000, framerate: 60, bitrate: 2_000_000 } as const;

async function ask(): Promise<boolean> {
  const { supported, smooth } = await navigator.mediaCapabilities.decodingInfo({
    type: "file",
    video: { ...HARDEST, contentType: 'video/mp4; codecs="av01.0.09M.08"' },
  });
  return supported && smooth;
}

let isAble: Promise<boolean> | undefined;

/** Where a film is that looks the same and is a half to a fifth of the size, if this machine plays it without effort. */
export async function lighterOf(address: string): Promise<string> {
  const copy = copyOf.get(address);
  if (copy === undefined) {
    return address;
  }
  isAble ??= ask().catch(() => false);
  return (await isAble) ? copy : address;
}
