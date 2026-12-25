import { dirname, resolve } from "node:path";

export interface Host {
  readonly address: string;
  /** Lays a picture ready for the page, and gives what the page makes of it. */
  readonly exchange: (picture: number, pixels: Uint8Array) => Promise<Uint8Array>;
  readonly stop: () => Promise<void>;
}

const PAGE =
  '<!doctype html><meta charset="utf-8"><link rel="stylesheet" href="/overlay.css"><script type="module" src="/overlay.js"></script>';

/** Builds an overlay, and serves it to this computer alone. */
export async function serve(overlay: string): Promise<Host> {
  // The page is written here, so that the file of an overlay only says what lies over the film. The stage is the one that the overlay has.
  const written = resolve(overlay);
  const entry = resolve(import.meta.dir, "page.ts");
  const page = `import overlay from ${JSON.stringify(written)};
import { play } from ${JSON.stringify(Bun.resolveSync("@underpaint/overpaint-stage/play", dirname(written)))};
await play(overlay);`;
  const built = await Bun.build({
    entrypoints: [entry],
    files: { [entry]: page },
    target: "browser",
    naming: { entry: "overlay.[ext]", asset: "[name]-[hash].[ext]" },
    publicPath: "/",
    loader: { ".webp": "file", ".woff2": "file" },
  });
  const files = new Map(built.outputs.map((file) => [file.path.replace(/^\.?\/?/u, "/"), file]));
  const waiting = new Map<string, { readonly pixels: Uint8Array; readonly done: (made: Uint8Array) => void }>();
  const server = Bun.serve({
    hostname: "127.0.0.1",
    port: 0,
    maxRequestBodySize: 256 * 1024 * 1024,
    fetch: async (request) => {
      const { pathname } = new URL(request.url);
      const [, kind, picture = ""] = pathname.split("/");
      const asked = waiting.get(picture);
      if (kind === "film" && asked !== undefined) {
        return new Response(asked.pixels.slice());
      }
      if (kind === "done" && asked !== undefined) {
        waiting.delete(picture);
        asked.done(new Uint8Array(await request.arrayBuffer()));
        return new Response(null, { status: 204 });
      }
      const file = files.get(pathname);
      if (file !== undefined) {
        return new Response(file);
      }
      return pathname === "/"
        ? new Response(PAGE, { headers: { "content-type": "text/html" } })
        : new Response(null, { status: 404 });
    },
  });
  return {
    address: server.url.href,
    exchange: (picture, pixels) => {
      const { promise, resolve: done } = Promise.withResolvers<Uint8Array>();
      waiting.set(String(picture), { pixels, done });
      return promise;
    },
    stop: () => server.stop(true),
  };
}
