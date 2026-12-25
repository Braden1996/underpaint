import { existsSync, readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";

import { faintPairs } from "./contrast.ts";

const LINK = /\s(?:href|src|poster|data-src)="([^"]*)"/gu;
/** Code or styles inside a page. The security policy in `public/_headers` refuses all of them. */
const REFUSED = /<style|<script(?![^>]*\ssrc=)|<[^>]*\s(?:style|on[a-z]+)="/u;

/** What is wrong with one page: links that lead nowhere, and anything that the security policy refuses. */
export function faultsOf(page: string, html: string, exists: (file: string) => boolean): string[] {
  const faults: string[] = [];
  const refused = REFUSED.exec(html);
  if (refused !== null) {
    faults.push(`${page} has code or styles inside it: ${refused[0]}`);
  }
  for (const [, link = ""] of html.matchAll(LINK)) {
    const url = new URL(link.replaceAll("&amp;", "&"), `http://site.invalid/${page.replace(/index\.html$/u, "")}`);
    if (url.host !== "site.invalid") {
      continue;
    }
    const path = decodeURIComponent(url.pathname).slice(1);
    const file = path === "" || path.endsWith("/") ? `${path}index.html` : path;
    const anchor = url.hash.slice(1);
    if (!exists(file) || (file === page && anchor !== "" && !html.includes(`id="${anchor}"`))) {
      faults.push(`${page} links to ${link}, which is not there`);
    }
  }
  return faults;
}

/** Fails the build when a built page has a fault. */
export function checkPages(root: string): string {
  const pages = readdirSync(root, { recursive: true, encoding: "utf8" }).filter((file) => file.endsWith(".html"));
  const faults = pages.flatMap((page) =>
    faultsOf(page, readFileSync(join(root, page), "utf8"), (file) => existsSync(join(root, file))),
  );
  const sheets = readdirSync(root, { recursive: true, encoding: "utf8" }).filter((file) => file.endsWith(".css"));
  faults.push(...faintPairs(sheets.map((file) => readFileSync(join(root, file), "utf8")).join("\n")));
  if (faults.length > 0) {
    throw new Error(faults.join("\n"));
  }
  return `${pages.length} pages have no broken link, no faint text and nothing that the security policy refuses`;
}
