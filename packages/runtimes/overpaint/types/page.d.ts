import type { Picture, Take } from "@underpaint/overpaint/take";

declare global {
  /** What `play` of Overpaint leaves in the page. That code is for a browser, so nothing here can import it. */
  var overpaint:
    | {
        readonly draw: (picture: number, time: number) => Promise<void>;
      }
    | undefined;
  /** What draws a take. */
  var overpaintScreen:
    | {
        readonly open: (take: Take) => void;
        readonly draw: (index: number, picture: Picture, shape: "arrow" | "hand") => Promise<void>;
      }
    | undefined;
  /** The clock of a page that is filmed. */
  var overpaintClock:
    | {
        readonly hold: () => void;
        readonly step: (milliseconds: number) => Promise<void>;
      }
    | undefined;
}
