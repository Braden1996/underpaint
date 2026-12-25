# Contributing

Install [Rust](https://rustup.rs), [Sergeant](https://github.com/Braden1996/sergeant-releases) and [mise](https://mise.jdx.dev). Then, once:

```console
mise install                              # every other tool, at the versions in mise.toml
sgt providers install --frozen
sgt install --frozen
git config core.hooksPath .githooks       # a push runs every check first
```

The first Cargo command downloads the right compiler, because `rust-toolchain.toml` names one exact version.

| Command                       | Does                                                                                           |
| ----------------------------- | ---------------------------------------------------------------------------------------------- |
| `sgt fix`                     | Formats everything                                                                             |
| `sgt check`                   | Format, lints, types and crate layers                                                          |
| `sgt test`                    | Every test whose inputs changed                                                                |
| `sgt dev underpaint-renderer` | The desk with its server, both following your edits. `UNDERPAINT_MOVIE` is the folder it shows |
| `sgt build`                   | The command and the page of the desk, in `.sergeant/out/underpaint/`                           |
| `sgt run site`                | The public site, with the real desk inside it, in `.sergeant/out/underpaint/marketing/`        |
| `sgt run deploy`              | The same, put on underpaint.xyz. It needs `bunx wrangler login` once                           |
| `sgt ci run --profile full`   | All of the above, the examples, the documentation of the crates, licences and known faults     |

The rules for a change are in [AGENTS.md](../AGENTS.md). They are the same for people and for agents.

The site shows the western street as each department sees it, and four faults beside their repairs. After a change to
`examples/western`, a rule or the renderer, run `scripts/studio.sh` and look at what changed. After a change to `examples/western/crossing.ts`, whose lane the
editor of the site changes, run `scripts/crossing.sh`. `scripts/opening.sh` puts another film into the opening.

A new rule for the linter needs three things: a scene that breaks it, a good scene that stays quiet, and a fix that
settles the finding when somebody follows it word for word.

After a change to the scene format, print its TypeScript types again, and then run `sgt fix`:

```console
cargo run -p underpaint_script --example types > packages/libraries/rust/pure/script/src/ts/schema.ts
```
