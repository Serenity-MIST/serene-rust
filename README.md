<p align="center"><img src="assets/logo.svg" alt="" width="112"></p>

<h1 align="center">Serene Shell</h1>

<p align="center">A calm, fast replacement for the Windows shell, written in Rust.<br>
Taskbar, Start, desktop, file manager, Settings, Task Manager and search, in one installer.</p>

![Start and the taskbar](docs/images/start.png)

## What you get

- **Taskbar**: black, on the left, small icons without names, and a hidden show-desktop corner.
- **Start**: every app in two compact columns, sorted by letter, with search on top.
- **Quick panel and calendar**: sound, night light and the other switches in one place; reminders under the calendar.
- **Desktop**: icons close together and without names (both can be changed), with room for a live wallpaper behind them.
- **Serene Files**: a file manager with tabs, split view, quick look, tags, workspaces and search over the whole PC.
- **Settings** and **Task Manager** that open in place of Windows' own.
- **One accent colour** for all of it, taken from your wallpaper or picked by you.

It rests while you play: behind a full screen window it does next to nothing, and the file index waits until the game is over.

| Serene Files | Settings |
|---|---|
| ![Serene Files searching the PC](docs/images/files.png) | ![Settings in dark mode](docs/images/settings.png) |
| **Task Manager** | **Quick panel** |
| ![Task Manager](docs/images/task-manager.png) | ![The quick panel](docs/images/panel.png) |

## Status

This is the first version, and it is young. Each build is installed, used and removed by a test on a clean Windows. It has not
been tried on many real PCs yet, so make a restore point before you install it.

## Install

You need 64-bit Windows 11.

1. Uninstall WinRust, Seelen UI or any other taskbar replacement, then restart. The installer stops while one is there.
2. Download `Serene.exe` from [Releases](https://github.com/Serenity-MIST/serene-rust/releases). While there is no release
   yet: open the newest green run of [build](https://github.com/Serenity-MIST/serene-rust/actions/workflows/build.yml)
   (signed in to GitHub), download **Serene** under Artifacts and unzip it.
3. Run it. Windows asks once for administrator rights. The file is not signed, so SmartScreen may warn: "More info", then
   "Run anyway".

**Update**: Serene looks for new releases itself. You can also run a newer `Serene.exe` over the installed one.

## Uninstall

Windows Settings, Apps, Serene, Uninstall, or `Serene.exe rollback --yes`. Every change to Windows is written down before it is
made and put back here.

If the taskbar is ever gone and does not come back by itself: Ctrl+Shift+Esc, "Run new task", `explorer`.

## Credits

Serene Shell is built on [Arke](https://github.com/Koimsurai/Arke) by Koimsurai (the file manager and the design) and
[WinRust](https://github.com/HuhDept/WinRust) by Lemxy and its contributors (the rest of the shell). It is not made or
supported by them. See [NOTICE.md](NOTICE.md).

## Licence

[GNU AGPL, version 3 only](LICENSE). Parts of it keep their own licences, listed in [NOTICE.md](NOTICE.md).

## For developers

[AGENTS.md](AGENTS.md) has the map of the code, [docs/plan.md](docs/plan.md) what is done and what is next.

```powershell
powershell -ExecutionPolicy Bypass -File scripts\build-all.ps1   # every part, then the installer with all of them inside
powershell -ExecutionPolicy Bypass -File scripts\check.ps1       # lints and tests
```
