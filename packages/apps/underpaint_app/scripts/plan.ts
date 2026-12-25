/** What a packed app is made of, worked out without touching a file. */

const MAC = ["aarch64-apple-darwin", "x86_64-apple-darwin"] as const;
/** One app for both kinds of Mac. */
export const BOTH = "universal-apple-darwin";

const RELEASES = "https://github.com/Braden1996/underpaint/releases/download";

/** The processors that a target is compiled for. */
export const triples = (target: string): readonly string[] => (target === BOTH ? MAC : [target]);

const ending = (triple: string): string => (triple.includes("windows") ? ".exe" : "");

/** What Tauri calls a program that goes into the app beside the app itself. */
export const sidecar = (folder: string, triple: string): string => `${folder}/underpaint-${triple}${ending(triple)}`;

/** What Cargo calls the command. */
export const command = (work: string, triple: string): string =>
  `${work}/${triple}/release/underpaint${ending(triple)}`;

export interface Wish {
  /** The root of the repository, as Tauri finds it from the folder of the app. */
  root: string;
  /** The folder with the programs from `sidecar`. */
  staged: string;
  version: string | undefined;
  /** The public key that updates are checked with. Without it the app never looks for one. */
  key: string | undefined;
}

export interface Settings {
  version?: string;
  bundle: { externalBin: string[]; resources: Record<string, string>; createUpdaterArtifacts: boolean };
  plugins?: { updater: { pubkey: string } };
}

/** What `sgt build` and Cargo made, laid over `tauri.conf.json`. */
export const settings = ({ root, staged, version, key }: Wish): Settings => {
  const built = `${root}/.sergeant/out/underpaint`;
  const examples = ["gate", "letter", "manners"].map((name) => `examples/${name}.scene.json`);
  const made: Settings = {
    bundle: {
      externalBin: [`${staged}/underpaint`],
      resources: {
        [`${built}/viewer/`]: "desk/",
        [`${built}/home/`]: "home/",
        // The others need Node, or are broken on purpose.
        ...Object.fromEntries(examples.map((file) => [`${root}/${file}`, file])),
      },
      createUpdaterArtifacts: key !== undefined,
    },
  };
  if (version !== undefined) made.version = version;
  if (key !== undefined) made.plugins = { updater: { pubkey: key } };
  return made;
};

export interface Feed {
  version: string;
  pub_date: string;
  platforms: Record<string, { signature: string; url: string }>;
}

/** What an installed app reads to find a newer version. */
export const feed = (version: string, date: string, archive: string, signature: string): Feed => {
  const both = { signature: signature.trim(), url: `${RELEASES}/v${version}/${encodeURIComponent(archive)}` };
  return { version, pub_date: date, platforms: { "darwin-aarch64": both, "darwin-x86_64": both } };
};

/** Only whole versions are released: an installed app compares them. */
export const isVersion = (text: string | undefined): text is string => /^\d+\.\d+\.\d+$/u.test(text ?? "");
