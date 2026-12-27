# Contributing

Install [Rust](https://rustup.rs), [Sergeant](https://github.com/Braden1996/sergeant-releases) and [mise](https://mise.jdx.dev). Then, once:

```console
mise install                              # every other tool, at the versions in mise.toml
sgt providers install --frozen
sgt install --frozen
git config core.hooksPath .githooks       # a push runs every check first
```

On Linux the desktop app is built against the WebKit of the system, and tested on a screen that nobody sees:

```console
sudo apt-get install libwebkit2gtk-4.1-dev librsvg2-dev libayatana-appindicator3-dev xvfb xauth dbus-daemon
```

The first Cargo command downloads the right compiler, because `rust-toolchain.toml` names one exact version.

| Command                       | Does                                                                                           |
| ----------------------------- | ---------------------------------------------------------------------------------------------- |
| `sgt fix`                     | Formats everything                                                                             |
| `sgt check`                   | Format, lints, types and crate layers                                                          |
| `sgt test`                    | Every test whose inputs changed                                                                |
| `sgt dev underpaint-renderer` | The desk with its server, both following your edits. `UNDERPAINT_MOVIE` is the folder it shows |
| `sgt build`                   | The command, the desk and the desktop app, in `.sergeant/out/underpaint/`                      |
| `sgt run app`                 | Opens movies in the real desktop app, after `sgt build`                                        |
| `sgt run site`                | The public site, with the real desk inside it, in `.sergeant/out/underpaint/marketing/`        |
| `sgt run deploy`              | The same, put on underpaint.xyz. It needs `bunx wrangler login` once                           |
| `sgt ci run --profile full`   | All of the above, the examples, the documentation of the crates, licences and known faults     |

## The desktop app

`sgt build` makes an app that you can start: `.sergeant/out/underpaint/main/underpaint-main`. To pack it for the computer that you sit at:

```console
sgt build
sgt run underpaint-main:bundle             # an .app and a .dmg on a Mac, in .sergeant/work/cargo/<target>/release/bundle/
```

A release for the Mac is made on a Mac with a Developer ID certificate, from a clean copy of the newest `main`. It runs every check, builds for both kinds of Mac, signs, has Apple check the app,
and leaves a draft on GitHub. A person publishes the draft, and only then do installed apps find it.

```console
rustup target add aarch64-apple-darwin x86_64-apple-darwin
sgt run underpaint-main:release -- 0.1.0
```

| Variable                             | Holds                                                                                     |
| ------------------------------------ | ----------------------------------------------------------------------------------------- |
| `APPLE_SIGNING_IDENTITY`             | The name of the certificate, "Developer ID Application: …"                                |
| `APPLE_ID`, `APPLE_TEAM_ID`          | The account that Apple checks the app for                                                 |
| `APPLE_PASSWORD`                     | An app-specific password of that account                                                  |
| `TAURI_SIGNING_PRIVATE_KEY`          | The key that signs updates, or its file. `bunx tauri signer generate -w <file>` makes one |
| `TAURI_SIGNING_PRIVATE_KEY_PASSWORD` | The password of that key                                                                  |
| `UNDERPAINT_UPDATER_KEY`             | Its public half, from `<file>.pub`. Installed apps take only updates that this key fits   |

Whoever loses the key can never update an installed app again, so keep a copy. None of these belongs in the repository.

## Rules

The rules for a change are in [AGENTS.md](../AGENTS.md). They are the same for people and for agents.

`sgt unused` reports a TypeScript export reached only by tests as an error (`unused/test-only`). Keep the helper private and exercise it through the production entry point. For types, use a field of the public result where possible. The scene SDK installed by `underpaint init` is a production entry point.

The site shows the western street as each department sees it, and four faults beside their repairs. After a change to
`examples/western`, a rule or the renderer, run `scripts/studio.sh` and look at what changed. After a change to `examples/western/crossing.ts`, whose lane the
editor of the site changes, run `scripts/crossing.sh`. `scripts/opening.sh` puts another film into the opening.

A new rule for the linter needs three things: a scene that breaks it, a good scene that stays quiet, and a fix that
settles the finding when somebody follows it word for word.

After a change to the scene format, regenerate the TypeScript types. After changing types or helpers,
format them before regenerating the reference. The SDK tests compare the installed pages with `docs/sdk`.

```console
cargo run -p block_in_script --example types -- --write
sgt fmt packages/libraries/rust/pure/block-in-script/src/ts
cargo run -p block_in_script --example types -- --docs
sgt fix
```

A message between the desktop app and its pages is changed in `packages/libraries/rust/pure/bridge`. Then do the same:

```console
cargo run -p underpaint_bridge --example types > packages/libraries/typescript/dom/bridge/src/messages.ts
```
