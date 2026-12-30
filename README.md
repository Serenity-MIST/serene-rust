![Serene Shell: a calm, fast replacement for the Windows shell](docs/images/hero.png)

<p align="center">
  <a href="https://github.com/Serenity-MIST/serene-rust/actions/workflows/build.yml"><img src="https://github.com/Serenity-MIST/serene-rust/actions/workflows/build.yml/badge.svg?branch=main" alt="Build"></a>
  <img src="https://img.shields.io/badge/Windows-11-4B58DC" alt="Windows 11">
  <img src="https://img.shields.io/badge/made%20with-Rust-4B58DC" alt="Made with Rust">
  <a href="LICENSE"><img src="https://img.shields.io/badge/licence-AGPL--3.0-4B58DC" alt="Licence: AGPL-3.0"></a>
</p>

<p align="center">
  <a href="#install"><b>Install</b></a> ·
  <a href="#what-it-replaces">What it replaces</a> ·
  <a href="#light-on-your-pc">Speed</a> ·
  <a href="#questions">Questions</a> ·
  <a href="#credits">Credits</a>
</p>

Serene Shell swaps the parts of Windows you look at all day for quieter, quicker ones: the taskbar, Start, the desktop,
the file manager, Settings, Task Manager and search. One installer puts them all in, and one uninstall gives you Windows back.

## What it replaces

| Windows' | Serene's |
|---|---|
| **Taskbar** | Black, on the left, small icons without names. Show desktop hides in the far right corner. |
| **Start** | Every app in two compact columns under its letter, with search on top. |
| **Quick settings and calendar** | Sound, night light and the other switches in one panel; reminders under the calendar. |
| **Desktop** | Icons close together, without names if you like. Live wallpapers can run behind them. |
| **File Explorer** | Serene Files: tabs, split view, quick look, tags, workspaces and search over the whole PC. |
| **Settings** | Plain and searchable, white or black with Windows. |
| **Task Manager** | Processes, performance, start-up apps and services, with a memory and processor heat map. |
| **Phone Link** | Your Android phone under This PC like a USB stick, the PC's folders on the phone, one clipboard, and the phone as a touchpad and remote. At home only: no account, no server. |

You can turn Windows' own Start, search, widgets, Phone Link and Task Manager on again one by one in Settings.

![The quick panel and the calendar](docs/images/panels.png)

<table>
  <tr>
    <td width="50%"><img src="docs/images/files.png" alt="Serene Files searching the whole PC"><br><b>Serene Files</b> finds a file anywhere on the PC as you type.</td>
    <td width="50%"><img src="docs/images/settings.png" alt="Settings in dark mode"><br><b>Settings</b> has Windows' settings and Serene's in one place.</td>
  </tr>
</table>

<details>
<summary><b>See Task Manager</b></summary>
<br>
<img src="docs/images/task-manager.png" alt="Task Manager with its heat map">
</details>

## Light on your PC

Every build is installed, measured, crashed on purpose and removed again on a clean Windows test machine. From one of those runs:

| | |
|---|---|
| Start, the quick panel or the calendar is on the screen | about **0.1 s** after the click |
| Processor time of everything together behind a full screen window | **0.14 s** in 20 s |
| The taskbar or the desktop is back after a crash | in **5 to 6 s**, by itself |

While something is full screen, the file index waits too.

## Install

> [!IMPORTANT]
> This is the first version and it has not been tried on many PCs yet. Make a restore point first.

1. **Remove other taskbar replacements** (WinRust, Seelen UI and the like) and restart. The installer stops while one is there.
2. **Download `Serene.exe`** from [Releases](https://github.com/Serenity-MIST/serene-rust/releases). If there is none yet, open the
   newest [build](https://github.com/Serenity-MIST/serene-rust/actions/workflows/build.yml), signed in to GitHub, and take
   **Serene** under Artifacts.
3. **Run it** and say yes to the administrator prompt. It asks once.

The file is not signed yet, so Windows may warn you: "More info", then "Run anyway". You need 64-bit Windows 11.

## Questions

<details>
<summary><b>How do I get Windows back?</b></summary>
<br>
Windows Settings, Apps, Serene, Uninstall. Or run <code>Serene.exe rollback --yes</code>. Serene writes down what it changes in
Windows before it changes it, and puts it back from there.
</details>

<details>
<summary><b>The taskbar is gone. What now?</b></summary>
<br>
Wait ten seconds: it is started again by itself. If it is not, press Ctrl+Shift+Esc, choose "Run new task" and type
<code>explorer</code>.
</details>

<details>
<summary><b>How does it update?</b></summary>
<br>
Serene looks for new releases itself. You can also run a newer <code>Serene.exe</code> over the installed one. A download that broke
off or was changed on the way is thrown away.
</details>

<details>
<summary><b>Can I change how it looks?</b></summary>
<br>
It has one look, light or dark with Windows. The accent colour is yours to pick (from your wallpaper, or your own), and so are the
taskbar's place, size and transparency.
</details>

<details>
<summary><b>Does it work with Wallpaper Engine?</b></summary>
<br>
It is made to. Each build is tested with a live wallpaper that attaches itself the same way, but not with Wallpaper Engine itself.
</details>

## Building it

```powershell
powershell -ExecutionPolicy Bypass -File scripts\build-all.ps1   # every part, then the installer with all of them inside
powershell -ExecutionPolicy Bypass -File scripts\check.ps1       # lints and tests
```

[AGENTS.md](AGENTS.md) is the map of the code, [docs/plan.md](docs/plan.md) says what is done and what is next.

## Credits

Serene Shell stands on two projects, and would not exist without them:

- [**Arke**](https://github.com/Koimsurai/Arke) by Koimsurai: the file manager and the design.
- [**WinRust**](https://github.com/HuhDept/WinRust) by Lemxy and its contributors: the taskbar, desktop, search, Task Manager and more.

It is not made or supported by their authors. Licensed under the [GNU AGPL, version 3 only](LICENSE); parts of it keep their own
licences, listed in [NOTICE.md](NOTICE.md).
