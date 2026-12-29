import { type Area, type Film, safeArea, type Second, type Span } from "./film.ts";
import type { Layer, OwnLayer } from "./layers.ts";
import { panelArea } from "./panel.ts";
import { lettersOf, pagesOf } from "./voice.ts";

/** One thing that is up for a time. A captions layer has one for each page. */
export interface Part extends Span {
  readonly name: string;
  /** What somebody has to read, in letters. It is 0 for what is also heard, because a voice gives its own time. */
  readonly letters: number;
  /** Where it is at a second. The width of lettering is an estimate, because no typeface is loaded here. */
  readonly area: (time: Second) => Area;
}

/** The width of a letter beside its height, over a line of English. */
const NARROW = 0.5;

/** The parts of a layer, one after the other. */
export function partsOf(layer: Layer | OwnLayer, film: Film): readonly Part[] {
  const [width, height] = film.size;
  const wide = width >= height;
  const [across, down] = wide ? [height / 1080, height / 1080] : [width / 1080, height / 1920];
  const box = (left: number, top: number, long: number, high: number) => (): Area => ({
    left: left * across,
    top: top * down,
    width: long * across,
    height: high * down,
  });
  const middle = width / across / 2;
  switch (layer.kind) {
    case "captions":
      return pagesOf(layer.words, film).map((page) => {
        const letters = lettersOf(page.words);
        const long = Math.min(wide ? 1120 : 870, letters * (wide ? 48 : 102) * NARROW);
        const rows = wide && letters * 48 * NARROW <= 1120 ? 1 : 2;
        const [top, high] = wide ? [1006 - rows * 58, rows * 58] : [1265, 245];
        return {
          at: page.at,
          until: page.until,
          name: `"${page.words.map(({ word }) => word).join(" ")}"`,
          letters: 0,
          area: box(middle - long / 2, top, long, high),
        };
      });
    case "title": {
      const long = Math.max(layer.name.length * (wide ? 62 : 110) * NARROW, (layer.under?.length ?? 0) * 24 * 0.8);
      const area = wide
        ? box((width / across) * 0.065, 810, long, 130)
        : box(middle - Math.min(long, 860) / 2, 250, Math.min(long, 860), 260);
      return [{ ...layer, name: `"${layer.name}"`, letters: layer.name.length + (layer.under?.length ?? 0), area }];
    }
    case "note": {
      const safe = safeArea(film);
      const size = wide ? 43 : 54;
      const most = wide ? 702 : 878;
      const full = layer.text.length * size * NARROW;
      const area = {
        left: safe.left,
        top: safe.top,
        width: Math.min(most, full) * across,
        height: Math.ceil(full / most) * size * 1.16 * across,
      };
      return [{ ...layer, name: `"${layer.text}"`, letters: layer.text.length, area: () => area }];
    }
    case "panel": {
      const at = layer.code.at(0)?.at ?? 0;
      return [{ at, until: layer.until, name: layer.name, letters: 0, area: (time) => panelArea(layer, film, time) }];
    }
    case "letter": {
      return [{ ...layer, name: "the letter", letters: 0, area: () => ({ left: 0, top: 0, width, height }) }];
    }
    case "own":
      // Only the project knows where it draws.
      return [
        {
          at: layer.at,
          until: layer.until,
          name: layer.name,
          letters: 0,
          area: () => ({ left: 0, top: 0, width: 0, height: 0 }),
        },
      ];
    default:
      throw new Error("Unknown layer");
  }
}
