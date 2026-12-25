import type { Point } from "@underpaint/overpaint/take";

/** What a cursor looks like. The page says which one it wants, as it does to the system. */
export type Shape = "arrow" | "hand";

interface Drawing {
  readonly path: Path2D;
  /** The place that points, from which everything is drawn. */
  readonly tip: Point;
}

/** Drawn on a field of 32 by 32. */
const SHAPES: Readonly<Record<Shape, Drawing>> = {
  arrow: {
    tip: [6, 3],
    path: new Path2D(
      "M6 4.2v19.1c0 .9 1 1.3 1.6.7l4.3-4.1 2.9 6.7c.2.6.9.8 1.4.6l2.4-1c.6-.3.8-.9.6-1.5l-2.9-6.6h6c.9 0 1.3-1 .7-1.6L7.6 3.5C7 2.9 6 3.3 6 4.2z",
    ),
  },
  hand: {
    tip: [12.4, 3.4],
    path: new Path2D(
      "M12.4 3.2c-1.2 0-2.1 1-2.1 2.2v11.1l-1.9-2.4c-.8-1-2.2-1.2-3.2-.5-1 .8-1.1 2.2-.4 3.2l5 7.4c1.5 2.3 4 3.6 6.700 3.600h1.900c4.300 0 7.700-3.400 7.700-7.700v-5.600c0-1.200-.9-2.100-2.100-2.100-.5 0-.9.1-1.200.4-.3-.9-1.100-1.500-2-1.500-.6 0-1.100.2-1.500.6-.4-.8-1.100-1.300-2-1.300-.4 0-.8.1-1.100.3V5.400c0-1.200-.9-2.200-2.100-2.200z",
    ),
  },
};

/** Pixels of the page that the field of a cursor takes. It is larger than that of a system: a film is watched from farther away. */
const LONG = 44;

/** Draws a cursor whose tip is at the middle of the pen's own axes. One pixel there is one of the page. */
export function drawCursor(
  pen: CanvasRenderingContext2D,
  shape: Shape,
  { lean, pressed, shown }: { readonly lean: number; readonly pressed: number; readonly shown: number },
): void {
  const { path, tip } = SHAPES[shape];
  const size = (LONG / 32) * (1 - 0.16 * pressed);
  pen.save();
  pen.rotate(lean);
  pen.scale(size, size);
  pen.translate(-tip[0], -tip[1]);
  pen.globalAlpha *= shown;
  pen.lineJoin = "round";
  pen.strokeStyle = "#fff";
  pen.lineWidth = 2.6;
  pen.shadowColor = "rgb(0 0 0 / .45)";
  pen.shadowBlur = 7 * pen.getTransform().a;
  pen.shadowOffsetY = 2.4 * pen.getTransform().a;
  pen.stroke(path);
  pen.shadowColor = "transparent";
  pen.fillStyle = "#0b0b0c";
  pen.fill(path);
  pen.restore();
}
