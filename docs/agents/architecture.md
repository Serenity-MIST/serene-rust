# Architecture

Serene is one installer (`serene-setup.exe`, shipped as `Serene.exe`) and a set of independent programs ("plugins") that replace
parts of Windows. Each program is its own exe; none of them links to another. They talk through files, named pipes and the registry.

## Pieces

| Piece | Where | Role |
|---|---|---|
| Installer | `src/` | Window (`ui.rs`, `ui/`), command line (`cli.rs`), self update (`update/`), the `PLUGINS` table (`main.rs`). Needs admin. |
| Install code | `src/install/` | Per plugin: what it changes in Windows and how that is undone. See `src/install/AGENTS.md`. |
| Shared crate | `common/` | `serene-common`: translations, style, registry, services, MFT, change journal format. See `common/AGENTS.md`. |
| Programs | `plugins/*`, `SereneKeys/` | The exes that run on the user's machine. |
| Glass UI | `vendor/rust-glass` | Renderer for the macOS-style look (used by serenebar and oxid-settings). Own project, not in the workspace. Surface acquisition failures (`Outdated`/`Lost`/errors in `src/app.rs`) use bounded retries (`MAX_SURFACE_RETRIES = 4`) with exponential backoff via `wake_at`, resetting on `Success`/`Suboptimal` or window events (`Resized`, `Focused(true)`, `ScaleFactorChanged`, `Occluded(false)`). |
| Signing tool | `tools/serene-sign` | Signs the update manifest and checks it. |
| Mods | `mods/` | Scripts for serene-search (`.rhai`, `.txt`) plus the signed list of reviewed ones. |

## The plugins

| Plugin (`PLUGINS` name) | Exe | What it is |
|---|---|---|
| `serene-search` | `serene-index.exe`, `serene-launcher.exe` | NTFS file search service (reads the MFT, follows the USN journal, answers over a named pipe) and the Alt+Space launcher. Own project: `plugins/serene-search/AGENTS.md`. |
| `serene-tasks` | `Task manager.exe` | Task manager; installed as an IFEO Debugger for `taskmgr.exe`. Ships `serene-clean.exe` and `debloat.exe` (for optional Speed page actions, not run automatically) next to it. |
| `serenebar` | `serenebar.exe`, `serenekeys.exe` | The taskbar replacement and its hotkey helper. `plugins/serenebar/AGENTS.md`. |
| (no entry) | `serene-link.exe` | The owner's Android phone at home: its files for Serene Files, clipboard, messages, touchpad. Installed with serenebar, which starts it once a phone is paired. `plugins/serene-link/AGENTS.md`, the app in `android/`. |
| `serene-desktop` | `serene-desktop.exe`, `serene-session.exe` | File manager, desktop and shell replacement. `plugins/serene-desktop/AGENTS.md`. |
| `serene-files` | `serene-desktop.exe` | The same file manager without replacing Explorer. |
| `serene-settings` | `serene-settings.exe`, `serene-wallpaper.exe` | Settings app. `plugins/serene-settings/AGENTS.md`. `serene-wallpaper.exe` plays video wallpapers behind the desktop icons; the two talk through `%APPDATA%\Serene\wallpaper.txt` (`common/src/live_wallpaper.rs`). |
| `debloat` | `debloat.exe` | The optional groups of the Task Manager's Speed page, with undo. Not a component of its own. |
| (no entry) | `oxid-settings.exe` | Settings dock for the glass style, installed with serenebar. `plugins/oxid-settings/src/bg.rs` debounces `save_glass`/`write_accent`/`broadcast` (140 ms, flushed on close and bar switch) and runs wallpaper decoding and `dock_seen()` polling off the UI thread (headless `--shot` stays synchronous). |
| (no entry) | `rusty-lyrics.exe` | Synced Spotify lyrics over the bar, installed with serenebar, off until the user switches it on. `plugins/rusty-lyrics/README.md`. |

## How the pieces connect

1. `payload.txt` lists the exes. `build.rs` packs them (xz) into the installer, `src/payload.rs` unpacks them and checks their SHA-256; `scripts\build-plugins.ps1` copies them to `payload\`.
2. `install_plugin(i)` (in `src/install/mod.rs`) unpacks the needed exes into a temporary admin-only folder, runs the plugin's
   install function, then deletes the folder. Only a cargo `target\release` build reads a `payload\` folder in the repository (two levels up); a `payload\` folder next to the installer is ignored.
3. Every system change goes through the journal (`src/install/journal.rs`, format in `common/src/journal.rs`): the old value is
   written to `%ProgramFiles%\Serene\journal\<plugin>.txt` first, and uninstall replays it. Failed first installs roll back at once.
4. Updates: a SYSTEM scheduled task runs `Serene.exe autoupdate watch` every hour (one check, then it exits). On the default Stable channel, it reads the signed manifest of the latest GitHub release,
   downloads only changed exes, and swaps each in by renaming the running one to `.old` (`src/update/`). The signing public key
   is `update-key.pub`. The optional Developer channel checks anonymously. Unattended installation requires
   Developer auto-update, Notify only disabled, and a manifest verified with the separate `dev-update-key.pub`.
   Without a signed release, the unelevated helper downloads Actions artifacts through Git Credential Manager.
   Installation verifies the artifact and prompts for confirmation for each unsigned build. See [owner setup](../dev-channel-owner-setup.md).
5. Programs find each other by path (`targets()` in `src/update/mod.rs` lists where each exe lives), by `serene-common` helpers
   (`launch`, `settings`, `style`) and by the settings under `%ProgramData%\Serene` and `%APPDATA%\Serene`.
6. Shared work: `common/src/gaming.rs` (the taskbar says that something is full screen or that Serene rests, background work waits),
   `common/src/changes.rs` (sleep until a file in a folder changes), `common/src/apps/shared.rs` (one list of programs for all),
   `common/src/health.rs` (which parts run; the page Health). `common::files::save` writes every file of settings.
7. Language and style are global: the language file is read by every program and a "style changed" window message makes them repaint.

## Disk scan limitations

`common::mft` has two read-only paths. NTFS reads the MFT through a raw volume handle and needs administrator rights; the directory walk
used for ReFS, FAT and exFAT uses documented Win32 directory APIs and works with the caller's normal permissions. Both paths share the
same `Rec` map and `totals` aggregation.

- NTFS MFT path: attribute lists are not followed. Extension records found in the MFT are merged into their base record, but data or
  names outside the read MFT range can be missed. Folder index sizes and a directory's own size are not counted; hard links share one
  MFT record and are counted once; reparse points are not followed; `$BadClus` (record 8) is excluded.
- Directory-walk path: hard links are counted per directory entry. ReFS block clones share blocks, so the sum of per-file
  `AllocationSize` can exceed physical usage. Sparse files report their logical size separately from allocation. Inaccessible folders
  are skipped with a warning (stderr in `serene-clean`, the status line in `Serene Disk`), reparse points (including normal files with
  cloud/WOF reparse attributes) are listed with zero size and not followed, paths past 32767 UTF-16 code units are not traversed, and
  a directory's own size is zero.
- `serene-clean` keeps warnings on stderr so `--json` on stdout stays valid. `Serene Disk` shows the first scan issue and the number of
  additional issues in its status line. The same limitations are listed in `plugins/serene-clean/README.md`.

## Live wallpaper host (`serene-wallpaper`)

`plugins/serene-wallpaper/src/host.rs` selects the desktop host by window style rather than OS version (sending `0x052C` to `Progman` first in all cases):

- **Windows 11 24H2/25H2 Raised Desktop (`WS_EX_NOREDIRECTIONBITMAP` on `Progman`):** surfaces are created as `WS_EX_LAYERED` (`SetLayeredWindowAttributes` with `LWA_ALPHA` `0xFF`) `WS_CHILD | WS_CLIPSIBLINGS` children of `Progman`, positioned in host client coordinates (handling negative virtual-desktop origins) directly below `SHELLDLL_DefView`. `ZOrderGuard` installs an out-of-context `SetWinEventHook` (`WINEVENT_SKIPOWNPROCESS`, scoped to `Progman`'s PID) that posts a coalesced `WM_ZORDER` to the main message loop; `restack_plan` checks `GetWindow(..., GW_HWNDNEXT)` before calling `SetWindowPos` so restacking is idempotent across single and multi-monitor layouts, and retries transiently if `SHELLDLL_DefView` is not yet present.
- **Win10 / Win11 <=23H2 Explorer and `serene-desktop --desktop`:** `Progman` does not carry `WS_EX_NOREDIRECTIONBITMAP`, so `serene-wallpaper` uses the legacy `WorkerW` host (child `WorkerW` for `serene-desktop --desktop`, top-level `WorkerW` sibling after `SHELLDLL_DefView` for older Explorer) with `ex_style == 0`, no `WS_EX_LAYERED`, and no WinEvent hook.

## Where to start for common tasks

- Change what a plugin does in Windows: its file in `src/install/`.
- Change how a program looks or behaves: its crate under `plugins/`.
- Add text the user sees: `t!`/`tf!` (see `common/AGENTS.md`).
- Add a configurable shortcut: `docs/agents/shortcuts.md`.
- Add a plugin: the checklist in the root `AGENTS.md`.
- Module size and layout rules: `docs/adr/0001-module-size-and-structure.md`.
