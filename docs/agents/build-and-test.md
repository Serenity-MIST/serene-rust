# Build and test

## The check that decides if a change is good

```powershell
powershell -ExecutionPolicy Bypass -File scripts\check.ps1            # clippy (warnings are errors) + tests, all three Cargo projects
powershell -ExecutionPolicy Bypass -File scripts\check.ps1 -p serenebar  # one workspace package
```

It covers the workspace and `plugins/serene-search`. If `payload\` has no exes it builds the plugins first, because
the installer embeds them (`build.rs`) and does not compile with an empty payload.

`vendor/rust-glass` is a separate project: run `cargo test` inside it if you change it.

## Build

| Goal | Command |
|---|---|
| Everything (plugins, then `payload\`, then the installer) | `powershell -ExecutionPolicy Bypass -File scripts\build-all.ps1` |
| Only the plugins | `scripts\build-plugins.ps1` |
| Only the installer (needs a filled `payload\`) | `cargo build --release -p serene-setup` |

Every workspace exe lands in `target\release`. Close a running `serene-setup.exe` before rebuilding. The embedded exe list is
`payload.txt`.

## Tests

- `cargo test --workspace` for the workspace, `cargo test` inside `plugins\serene-search`.
- Plain `cargo test` at the root runs only the installer's extra test targets (see `docs/agents/gotchas.md`).
- Put logic that needs no Windows call in small pure modules with tests (examples: `plugins/serenebar/src/pinmatch.rs`, `fit.rs`).
- Tests expect Russian texts: use `lang!()` / `en!()`.

## Look at a window

```powershell
powershell -ExecutionPolicy Bypass -File scripts\shot-window.ps1 serene-settings out.png
powershell -ExecutionPolicy Bypass -File scripts\shot-window.ps1 serene-desktop out.png C:\Windows
```

All of them in light and dark at once, into `target\shots`: `scripts\shot-all.ps1`. The QA checklist is in `qa.md`.

## Update an installed plugin (needs a person)

```powershell
powershell -ExecutionPolicy Bypass -File scripts\update-plugin.ps1 <serene-search|serene-tasks|serenebar|serene-desktop|serene-settings>
```

It rebuilds the plugins, refreshes `payload\` and runs `serene-setup update <plugin>` through `explorer.exe`. A UAC window opens:
the person presses Yes. Do not bypass UAC or change its settings. Afterwards:

1. Read the end of `%ProgramData%\serene-setup\install.log` (UTF-8). Success is `<plugin>: updated`; warnings follow `|`; failure is `ERROR`.
2. Check the process runs (`Get-Process serenebar,serenekeys` and so on).
3. If there is no `updated` or there is an error, show the text to the person. Do not delete files or repair the registry yourself.

`update` is only for a plugin that is already installed. `install`, `uninstall` and `rollback` only on a direct request.

## Add a plugin

1. A crate in `plugins/` and a line in `members` of the root `Cargo.toml`.
2. A line in `payload.txt`.
3. A file in `src/install/` with the install and uninstall pair; save old values in the journal before changing anything.
4. An entry in `PLUGINS` (`src/main.rs`), plus `targets()` and (if not `CLEANUP`) `plugin_files()` in `src/update/release_targets.rs`, and its window on the installer's desktop: a place in `src/ui/layout.rs` (a test asks for it), a picture in `art()` of `src/ui/desk.rs`.
5. Texts through `t!`/`tf!`; mention the plugin in the READMEs.

## A release

1. The version is in the root `Cargo.toml` and nowhere else (`common/build.rs` hands it to every program; the crates themselves say
   `0.0.0`). After changing it: `cargo update --workspace --offline`, for the one line in `Cargo.lock`.
2. Write what is new in `docs/whats-new.md`: it is the text of the release.
3. Push to `serene-shell`: everything is built, checked, installed, updated and removed there (about 35 minutes).
4. Merge into `main`. The workflow sees a version without a tag, finds the run of step 3 with the very same files
   (`scripts/tested-run.sh`; only `docs/` may differ) and publishes its installer within minutes. Without such a run it does all of step 3
   again first. Nobody makes a tag. If it did not go through, "Run workflow" on `main` tries again.
