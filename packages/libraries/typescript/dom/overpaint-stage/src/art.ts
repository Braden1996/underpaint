import type { Overlay } from "@underpaint/overpaint";

import blood from "#art/blood.webp";
import fell from "#art/fell.woff2";
import ink from "#art/ink.webp";
import mug from "#art/mug.webp";
import old from "#art/old.webp";
import royal from "#art/royal.webp";
import scrap from "#art/scrap.webp";
import texturinaPrint from "#art/texturina-print.woff2";
import texturina from "#art/texturina.woff2";
import type { Pictures } from "./letters/page.ts";
import type { Own } from "./own.ts";

async function face(name: string, address: string): Promise<void> {
  document.fonts.add(await new FontFace(name, `url(${address})`).load());
}

async function picture(name: string, address: string): Promise<readonly [string, HTMLImageElement]> {
  const image = new Image();
  image.src = address;
  await image.decode();
  return [name, image];
}

/** Loads what the layers of an overlay are drawn with, and nothing that none of them needs. */
export async function artFor({ layers }: Overlay<Own>): Promise<Pictures> {
  const has = (...kinds: readonly string[]): boolean => layers.some(({ kind }) => kinds.includes(kind));
  const faces = [
    ...(has("captions", "note", "title")
      ? [face("Texturina", texturina), face("Texturina Print", texturinaPrint)]
      : []),
    ...(has("letter") ? [face("Fell", fell)] : []),
    ...[...document.fonts].map(async (known) => known.load()),
  ];
  const papers = has("letter") ? Object.entries({ blood, ink, mug, old, royal, scrap }) : [];
  const [pictures] = await Promise.all([
    Promise.all(papers.map(async ([name, address]) => picture(name, address))),
    ...faces,
  ]);
  return Object.fromEntries(pictures);
}
