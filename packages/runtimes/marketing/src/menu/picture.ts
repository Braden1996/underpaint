import type { Rect } from "./shape.ts";

/** Sent to a canvas before it is copied. One that WebGL draws on has to draw now, or there is nothing on it. */
export const BEFORE_COPY = "beforecopy";

const CLEAR = /^rgba\(.*, 0\)$|^transparent$/u;
const crosses = (a: DOMRect, b: Rect): boolean =>
  a.width > 0 && a.left < b.left + b.width && a.right > b.left && a.top < b.top + b.height && a.bottom > b.top;

/** Writes the words of a text where the browser has put them. */
function words(pen: CanvasRenderingContext2D, node: Text, look: CSSStyleDeclaration, box: Rect): void {
  if (CLEAR.test(look.color)) {
    return;
  }
  pen.font = `${look.fontWeight} ${look.fontSize} ${look.fontFamily}`;
  pen.fillStyle = look.color;
  pen.letterSpacing = look.letterSpacing === "normal" ? "0px" : look.letterSpacing;
  const { fontBoundingBoxAscent: up, fontBoundingBoxDescent: down } = pen.measureText("x");
  const range = document.createRange();
  for (const { index, 0: word } of node.data.matchAll(/\S+/gu)) {
    range.setStart(node, index);
    range.setEnd(node, index + word.length);
    const at = range.getBoundingClientRect();
    if (crosses(at, box)) {
      pen.fillText(word, at.left, at.top + (at.height - up - down) / 2 + up);
    }
  }
}

/** The part of a picture that fills a box of another shape, as `object-fit: cover` does. */
function covering(wide: number, high: number, at: DOMRect): readonly [number, number, number, number] {
  const scale = Math.min(wide / at.width, high / at.height);
  const [width, height] = [at.width * scale, at.height * scale];
  return [(wide - width) / 2, (high - height) / 2, width, height];
}

/** Draws one element without what is in it: its ground, its edge, and its picture when it is one. */
function surface(pen: CanvasRenderingContext2D, element: Element, look: CSSStyleDeclaration, at: DOMRect): void {
  const radius = Number.parseFloat(look.borderTopLeftRadius);
  const round = Math.min(Number.isNaN(radius) ? 0 : radius, at.width / 2, at.height / 2);
  if (!CLEAR.test(look.backgroundColor)) {
    pen.beginPath();
    pen.roundRect(at.left, at.top, at.width, at.height, round);
    pen.fillStyle = look.backgroundColor;
    pen.fill();
  }
  if (element instanceof HTMLCanvasElement && element.width > 0) {
    element.dispatchEvent(new Event(BEFORE_COPY));
    pen.drawImage(element, at.left, at.top, at.width, at.height);
  } else if (element instanceof HTMLImageElement && element.complete && element.naturalWidth > 0) {
    const part = covering(element.naturalWidth, element.naturalHeight, at);
    pen.drawImage(element, ...part, at.left, at.top, at.width, at.height);
  } else if (element instanceof HTMLVideoElement && element.readyState >= HTMLMediaElement.HAVE_CURRENT_DATA) {
    pen.drawImage(element, at.left, at.top, at.width, at.height);
  }
}

/**
 * Copies a part of the window to a canvas: grounds, words, pictures and canvases, where the browser has put them. No browser
 * but Chrome lets a filter bend the live page, and a copy can be bent in all of them. What it leaves out, such as shadows
 * and gradients, can't be told through glass.
 */
export function pictureOf(box: Rect, scale: number, without: readonly Element[]): HTMLCanvasElement {
  const canvas = document.createElement("canvas");
  [canvas.width, canvas.height] = [Math.round(box.width * scale), Math.round(box.height * scale)];
  const pen = canvas.getContext("2d", { alpha: false });
  if (pen === null) {
    return canvas;
  }
  pen.fillStyle = getComputedStyle(document.body).backgroundColor;
  pen.fillRect(0, 0, canvas.width, canvas.height);
  pen.setTransform(scale, 0, 0, scale, -box.left * scale, -box.top * scale);

  const paint = (element: Element, faint: number): void => {
    const at = element.getBoundingClientRect();
    if (without.includes(element) || element instanceof SVGElement || (at.width > 0 && !crosses(at, box))) {
      return;
    }
    const look = getComputedStyle(element);
    const light = faint * Number(look.opacity);
    if (look.display === "none" || light < 0.03) {
      return;
    }
    const isSeen = look.visibility === "visible";
    pen.globalAlpha = light;
    if (isSeen && at.width > 0) {
      surface(pen, element, look, at);
    }
    const isCut = look.overflowX !== "visible" && at.width > 0;
    if (isCut) {
      pen.save();
      pen.beginPath();
      pen.rect(at.left, at.top, at.width, at.height);
      pen.clip();
    }
    for (const child of element.childNodes) {
      if (child instanceof Element) {
        paint(child, light);
      } else if (isSeen && child instanceof Text && child.data.trim() !== "") {
        pen.globalAlpha = light;
        words(pen, child, look, box);
      }
    }
    if (isCut) {
      pen.restore();
    }
  };
  for (const child of document.body.children) {
    paint(child, 1);
  }
  return canvas;
}
