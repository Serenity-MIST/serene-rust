<p align="center"><img src="assets/logo.svg" alt="" width="112"></p>

# Serene Shell

A calm, fast replacement for the Windows shell, written in Rust: taskbar and Start, desktop, file manager,
settings, Task Manager and search, in one installer.

- **Taskbar** in the Windows 7 manner: on the left, small icons, no clutter, a hidden show-desktop corner.
- **Desktop** with icons close together and no names under them (both can be changed).
- **Serene Files**: tabs, split view, quick look, tags, workspaces, search.
- **Settings** and **Task Manager** that open in place of Windows' own.
- Every change to Windows is written down first and put back when you uninstall.

## Install

Download `Serene.exe` from the [latest release](https://github.com/Serenity-MIST/serene-rust/releases/latest) and
run it. Windows asks once for administrator rights; the parts that need them start without asking after that.
The file is not signed, so SmartScreen may warn: "More info", then "Run anyway". Remove WinRust, Seelen UI or another
taskbar replacement first: the installer stops while one is there.

To go back: Windows Settings, Apps, Serene, Uninstall, or `Serene.exe rollback --yes`.

## Credits

Serene Shell is built on [Arke](https://github.com/Koimsurai/Arke) by Koimsurai and
[WinRust](https://github.com/HuhDept/WinRust) by Lemxy and its contributors. See [NOTICE.md](NOTICE.md).

## For developers

[AGENTS.md](AGENTS.md) has the map of the code, [docs/plan.md](docs/plan.md) what is done and what is next.
