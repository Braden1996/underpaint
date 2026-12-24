# Contributing

Install [Rust](https://rustup.rs) and [Sergeant](https://github.com/Braden1996/sergeant-releases). The first command
downloads the right compiler, because `rust-toolchain.toml` names one exact version.

| Command                     | Does                                                                                           |
| --------------------------- | ---------------------------------------------------------------------------------------------- |
| `sgt fix`                   | Formats everything                                                                             |
| `sgt check`                 | Format, lints, types and crate layers                                                          |
| `sgt test`                  | Every test whose inputs changed                                                                |
| `sgt dev underpaint_viewer` | The desk with its server, both following your edits. `UNDERPAINT_MOVIE` is the folder it shows |
| `sgt build`                 | The command and the page of the desk, in `.sergeant/out/underpaint/`                           |
| `cargo deny check`          | Licences and known security faults in dependencies                                             |

The rules for a change are in [AGENTS.md](../AGENTS.md). They are the same for people and for agents.

A new rule for the linter needs three things: a scene that breaks it, a good scene that stays quiet, and a fix that
settles the finding when somebody follows it word for word.

After a change to the scene format, print its TypeScript types again, and then run `sgt fix`:

```console
cargo run -p underpaint_script --example types > packages/underpaint_script/src/ts/schema.ts
```
