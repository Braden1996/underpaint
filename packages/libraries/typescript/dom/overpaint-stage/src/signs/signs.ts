import {
  type Captions,
  type Film,
  type Note,
  type Page,
  pagesOf,
  safeArea,
  type Second,
  type Span,
  type Title,
} from "@underpaint/overpaint";

import { drawReelCaption } from "./caption.ts";
import type { Caption, SpokenWord } from "./frame.ts";
import { drawQuietNote } from "./note.ts";
import { SignPress } from "./press.ts";
import { drawWidescreenSubtitle, drawWidescreenTitle } from "./quiet.ts";
import { drawTallTitle } from "./tall.ts";
import { FRAMES_PER_SECOND, REEL_CAPTION_STYLE } from "./theme.ts";

type Sign = Captions | Note | Title;

const clockOf = ({ at, until }: Span, time: Second): { readonly age: number; readonly left: number } => ({
  age: (time - at) * FRAMES_PER_SECOND,
  left: (until - time) * FRAMES_PER_SECOND,
});

const plain = (word: string): string => word.toLowerCase().replaceAll(/[^\p{L}\p{N}]/gu, "");

/** Lettering over a film. Everything is worked out from the second, so frames can be drawn in any order. */
export class Signs {
  readonly canvas: HTMLCanvasElement;
  readonly #film: Film;
  readonly #press: SignPress;
  readonly #pages = new Map<Captions, readonly Page[]>();

  constructor(film: Film) {
    this.#film = film;
    this.canvas = document.createElement("canvas");
    [this.canvas.width, this.canvas.height] = film.size;
    this.#press = new SignPress(this.canvas);
  }

  /** Whether there is something to see of a sign at a second. */
  shows(sign: Sign, time: Second): boolean {
    return sign.kind === "captions" ? this.#pageOf(sign, time) !== undefined : sign.at <= time && time < sign.until;
  }

  #pageOf(captions: Captions, time: Second): Page | undefined {
    const pages = this.#pages.get(captions) ?? pagesOf(captions.words, this.#film);
    this.#pages.set(captions, pages);
    return pages.find(({ at, until }) => at <= time && time < until);
  }

  #captionOf(captions: Captions, time: Second): Caption | undefined {
    const page = this.#pageOf(captions, time);
    if (page === undefined) {
      return undefined;
    }
    const marks = new Map(Object.entries(captions.feelings).map(([word, mark]) => [plain(word), mark]));
    const words = page.words.map(({ word, start, end }): SpokenWord => {
      const mark = marks.get(plain(word));
      const [from, to] = [(start - page.at) * FRAMES_PER_SECOND, (end - page.at) * FRAMES_PER_SECOND];
      return { text: word, from, to, mark };
    });
    return { ...clockOf(page, time), words };
  }

  /** Draws one sign on the clear canvas. */
  draw(sign: Sign, time: Second): void {
    const press = this.#press;
    const [width, height] = this.#film.size;
    const wide = width >= height;
    const scale = wide ? height / 1080 : width / 1080;
    press.beginFrame(time);
    press.setPortraitViewportTransform(0, scale);
    switch (sign.kind) {
      case "captions": {
        const caption = this.#captionOf(sign, time);
        if (caption !== undefined && wide) {
          drawWidescreenSubtitle(press, caption, width / scale);
        } else if (caption !== undefined) {
          drawReelCaption(press, caption, REEL_CAPTION_STYLE);
        }
        break;
      }
      case "title": {
        const heading = {
          ...clockOf(sign, time),
          name: sign.name,
          under: sign.under,
        };
        if (wide) {
          drawWidescreenTitle(press, heading, width / scale);
        } else {
          drawTallTitle(press, heading);
        }
        break;
      }
      case "note": {
        const { left, top } = safeArea(this.#film);
        press.setPortraitViewportTransform(left, scale * (wide ? 0.8 : 1), top);
        drawQuietNote(press, { ...clockOf(sign, time), text: sign.text });
        break;
      }
    }
    press.finishFrame();
  }
}
