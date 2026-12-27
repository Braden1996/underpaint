export const ORIGIN = "https://underpaint.xyz";
export const REPOSITORY = "https://github.com/Braden1996/underpaint";

/** A file of the repository, as GitHub shows it. */
export const source = (path: string): string => `${REPOSITORY}/blob/main/${path}`;

/** What Underpaint is, in the words that every page, card and file uses. */
export const SENTENCE =
  "Underpaint is open source previs that your agent writes as code. Settle who stands where, what the camera sees and when it cuts. Then pay a video model to paint it.";

/** What a visitor gives to their own agent. There is no release yet, so it builds from the source. */
export const PROMPT = `Clone ${REPOSITORY} and build it with "cargo build --release". The command is then target/release/underpaint. Read README.agents.md before you write anything.

Use "underpaint init film" and "underpaint sdk". Ask what changes for the viewer. Write the scene and run "underpaint suggest film/scene.ts --json". Fix errors and weigh optional advice against my brief. Show me the animatic. Use "underpaint next film --json" for production. Ask me before spending money.`;
