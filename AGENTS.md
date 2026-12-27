# For an agent that changes this repository

To write a scene, read [README.agents.md](README.agents.md) instead.

Read [docs/architecture.md](docs/architecture.md) before you add a file or a crate.

Underpaint is previs written as code. Start with the shot an agent struggles to direct and what the viewer needs to understand.

1. **Keep movement easy to write.** Poses, actions and timing alone should give a useful rehearsal. A more detailed preview
   should work from that same script. Let the engine handle joints and physics automatically. Keep fine control optional.
2. **Keep revision fast.** Let the agent check a change and try again quickly. Make expensive work optional and replay deterministic.
   Leave creative choices to the director.
3. **Test the benefit.** Compare with the simplest working version. Show what a person can judge better in the animatic or
   what a video model follows better in the finished take. The [roadmap](docs/roadmap.md#how-far-to-take-physics) gives examples.

Before you call a change finished:

1. `mise install` once, for every tool at its pinned version. `git config core.hooksPath .githooks` once, so that a push runs the checks.
2. `sgt fix`, then `sgt doctor` and `sgt ci run --profile full`. Fix what they report. That is every check there is: format, lints, types,
   layers, unused code, spelling, secrets, links, workflows, tests, the examples, the documentation, the dependencies, and movies in the real desktop app. GitHub does not
   run them for you: its checks start only by hand. Start them before a release, for macOS and Windows.
3. If you changed a command, a field or a rule, change `README.agents.md` and the skills in
   `plugins/underpaint/skills` in the same commit. If you changed what works, change the tables in `README.md`.

Rules:

- A crate depends only on the layers above it in `sergeant.jsonc`.
- The types in `block_in_schema` are the one source of truth. Never write a second copy by hand.
- The same scene gives the same bytes on every machine. No clock, no random numbers without a seed, no order from a
  hash map.
- A finding names who, when, and one fix that works. Add a scene to the tests that has the fault, and check that a
  good scene stays quiet.
- A package of the 3D engine begins with `block-in`, and one of Overpaint with `overpaint`. Its `sergeant.jsonc` has the tag of its part, such as `part:block-in`. Overpaint and the cut never use Block-in. Joining and repairing takes belongs to the cut, and whatever lies on top of a film
  to Overpaint.
- What runs goes into `packages/runtimes`, and nothing depends on it. Everything else is a library: Rust in `packages/libraries/rust/pure`, and what pages are
  made of in `packages/libraries/typescript/dom`. A new one gets a line in the layers of `sergeant.jsonc`.
- No `any`, no `!` and no `as` without a `// SAFETY:` line that says why. A rule is turned off in `oxlint.config.ts`, for one file, with a
  reason. Never in the code, and never with `sgt allow`.
- No `#[allow]`. Use `#[expect(lint, reason = "...")]` on one item.
- A file has at most 400 lines.
- Never copy code from a tool with a copyleft licence. [docs/prior-art.md](docs/prior-art.md) lists them.
- A number in the README is one that somebody measured, and says where.
