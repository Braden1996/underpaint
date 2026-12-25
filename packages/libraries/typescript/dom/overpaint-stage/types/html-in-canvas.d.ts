// Chrome draws elements into a canvas from version 157. The types of the DOM do not have it yet.
interface HTMLCanvasElement {
  onpaint: (() => void) | null;
  requestPaint: () => void;
}

interface WebGL2RenderingContext {
  texElementSubImage2D: (target: number, level: number, x: number, y: number, element: Element) => void;
}
