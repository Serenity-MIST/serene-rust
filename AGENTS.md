# Serene: notes for coding agents

`serene-setup.exe` installs and removes plugins that replace parts of Windows. User docs: `README.md`, plans: `ROADMAP.md`.

The owner's wishes, what is done and what is next: `docs/plan.md`. The versions and everything planned for them: `docs/feedback.md`. `files/` is Serene Files (from Arke, GPUI), a workspace of its own
with its own docs in `files/docs/`; the rest of the repository comes from WinRust.

## Read first, by task

Nested `AGENTS.md` files are loaded by most tools when you work in that folder; if yours does not, open the file yourself.

| If you work on | Read |
|---|---|
| anything that touches the registry, services, files outside the repo, or UAC | `docs/agents/gotchas.md` |
| how the parts fit (installer, payload, journal, updates) | `docs/agents/architecture.md` |
| build, tests, updating an installed plugin, adding a plugin | `docs/agents/build-and-test.md` |
| `src/install/` | `src/install/AGENTS.md` |
| adding or changing keyboard shortcuts | `docs/agents/shortcuts.md` |
| shell windows, DWM, undocumented COM, UCPD on Windows 11 24H2+, or disk I/O on HDDs | `docs/agents/windows-internals-and-hdd.md` |
| `common/` (texts, style, registry, MFT) | `common/AGENTS.md` |
| `plugins/serenebar`, `plugins/serene-desktop`, `plugins/serene-search`, `plugins/serene-tasks`, `plugins/serene-settings` | the `AGENTS.md` in that folder |
| the phone: `plugins/serene-link`, `android/` | `plugins/serene-link/AGENTS.md` |
| `mods/` | `mods/README.md` |

## Check every change

```powershell
powershell -ExecutionPolicy Bypass -File scripts\check.ps1            # clippy (warnings are errors) + tests, both projects
powershell -ExecutionPolicy Bypass -File scripts\check.ps1 -p serenebar  # one workspace package
powershell -ExecutionPolicy Bypass -File scripts\shot-window.ps1 serene-settings out.png   # look at a window
```

- Do **not** run `cargo fmt` expecting anything: the code is hand-formatted and `rustfmt.toml` disables it. Match the lines around yours.
- `cargo test` alone tests only the installer's test targets. Use `--workspace`, or `check.ps1`.
- `python -X utf8 scripts/check-adr-lines.py --base origin/main` (CI) checks the ADR-0001 file length: it warns over 300 lines
  and fails when your change takes a file over 500 or makes one already over 500 longer.
- The installer has `test = false` (its manifest demands admin). A testable installer module gets its own `[[test]]` in `Cargo.toml`.
- In unit tests texts are always Russian: use `lang!()` / `en!()` there, not `lang()`.

## Never without a person asking

These change the live system: `serene-setup install | uninstall | update | rollback`, `scripts\update-plugin.ps1`, starting `serenebar`
(hides the taskbar), `rs` (replaces Windows Search) or `serene-desktop --desktop`. Do not bypass UAC.

To see what installing a plugin touches, read the source: `scripts\install-touches.ps1 serenebar`, or `serene-setup install serenebar --dry-run --json`
for the component list. Before changing system state in `src/install/`, save the old value so that uninstall restores it.

If your shell runs inside a packaged (MSIX) app, its HKCU writes and reads go to a private copy of the registry, not the real one:
start the installer through `explorer.exe` (details in `docs/agents/gotchas.md`).

## Map

| Path | What |
|---|---|
| `src/main.rs` | the `PLUGINS` table and shared state |
| `src/install/` | what each plugin changes and how it is undone, a file per plugin |
| `src/cli.rs`, `src/ui.rs`, `src/update/` | command line, window (`ui/desk.rs` draws the desktop of components, `ui/layout.rs` places them), self update |
| `common/` | `serene-common`: `t!`/`tf!` translations, style, registry, services, processes, MFT. Look here before writing a helper |
| `plugins/*`, `SereneKeys/` | the programs; the big ones have their own `AGENTS.md` (see the table above) |
| `vendor/rust-glass/` | glass renderer, an own Cargo project |
| `mods/` | serene-search mods and the signed list of reviewed ones |
| `docs/agents/` | architecture, gotchas, build and test notes for agents |
| `scripts/` | build, check, update and screenshot scripts (PowerShell) |
| `payload.txt` | the only list of embedded exes |

One Cargo workspace (`target\`), except `plugins/serene-search` and `vendor/rust-glass`: they need `panic = "unwind"`
or are separate projects. More in `docs/agents/gotchas.md`.

Full build: `scripts\build-all.ps1`. Adding a plugin: `docs/agents/build-and-test.md`.

## Working with the owner

- When the owner names a tool or a way of doing it, use that one. If something blocks it, say so at once and ask them to allow it.
  Do not quietly do it another way, and do not say it is impossible before looking into it.

## Commits

`type(part): what changes`, with `feat`, `fix`, `perf`, `refactor`, `docs`, `test`, `ci` or `chore`; the part (`taskbar`, `desktop`, `files`,
`settings`, `install`, …) may be left out. The owner is the author; no co-author lines. `[skip ci]` goes in the body.

## Code shape

- Follow `docs/adr/0001-module-size-and-structure.md` (ADR-0001): aim for 300 lines or fewer in new and refactored Rust source files, never over 500 (excluding `#[cfg(test)]`, static/generated data tables, and necessary cohesive tables or FFI/Win32 glue), and group multi-file features into submodules rather than flat files in `src/`.
- A large program is `main.rs` (types, shared state, entry point) plus modules by feature (using `use super::*;` or `use crate::*;` in nested submodules).
  Put a new function in the module of its feature, not in `main.rs`. State used by one module lives in that module.
- A long `match` arm of a window procedure or painter becomes its own function (`handlers.rs`, `pages.rs`).
- Keep logic that needs no Windows call in small pure modules with tests (see `plugins/serenebar/src/pinmatch.rs`, `fit.rs`).
- User-visible texts go through `t!` / `tf!` (12 languages, see `common/AGENTS.md`).
- Configurable shortcuts go through `common::shortcuts` (see `docs/agents/shortcuts.md`), not hardcoded VK checks.
- `README*.md` and `ROADMAP*.md` exist in several languages: change them together.
- Rust 1.95 or later (edition 2024): the locked dependencies need it (`sysinfo`).
