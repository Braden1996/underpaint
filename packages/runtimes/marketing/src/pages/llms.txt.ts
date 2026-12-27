import type { APIRoute } from "astro";

import { PROMPT, REPOSITORY, SENTENCE, source } from "../data/site.ts";

const TEXT = `# Underpaint

> ${SENTENCE}

Underpaint is written in Rust and TypeScript, under the MIT licence. It runs on the user's own computer. There is no release yet, so build it from the source.

## Start

${PROMPT}

## Files

- [For agents](${source("README.agents.md")}): the loop, every command and every rule. Read this first.
- [README](${source("README.md")}): what it is for, for people.
- [Full TypeScript SDK](${source("docs/sdk/README.md")}) and [Film Language](${source("docs/film-language.md")}) for directing with code.
- [Architecture](${source("docs/architecture.md")}): how the packages fit together.
- [Roadmap](${source("docs/roadmap.md")}): what works, what does not, and every paid take so far.
- [Repository](${REPOSITORY})
`;

export const GET: APIRoute = () => new Response(TEXT);
