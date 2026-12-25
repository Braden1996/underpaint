export {};

declare global {
  /** What `play` of Overpaint leaves in the page. That code is for a browser, so nothing here can import it. */
  var overpaint:
    | {
        readonly width: number;
        readonly height: number;
        readonly draw: (picture: number, time: number) => Promise<void>;
      }
    | undefined;
}
