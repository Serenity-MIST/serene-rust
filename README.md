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
  <a href="#pc-care">PC care</a> ·
  <a href="#your-phone">Your phone</a> ·
  <a href="#light-on-your-pc">Speed</a> ·
  <a href="#questions">Questions</a> ·
  <a href="#credits">Credits</a>
</p>

Serene Shell swaps the parts of Windows you look at all day for quieter, quicker ones: the taskbar, Start, the desktop,
the file manager, Settings, Task Manager and search. They share one look, light or dark with Windows, and your Android phone joins in.
One installer puts them all in, and one uninstall gives you Windows back.

## What it replaces

| Windows' | Serene's |
|---|---|
| **Taskbar** | See-through and readable over any window, with Start and your apps in the middle. Show desktop hides in the far right corner. |
| **Start** | Every app in two compact columns under its letter, with search on top. |
| **Quick settings** | Sound, night light, what is playing and the other switches in one panel. |
| **Calendar and notifications** | Reminders and every notification under the calendar, the phone's too. They stay until you clear them. |
| **Desktop** | Icons close together, without names if you like. Live wallpapers can run behind them. |
| **File Explorer** | Serene Files: tabs, split view, quick look, tags, workspaces, folder sizes at once, and a gallery of all your photos and videos. |
| **Search** | Apps, files, settings and the phone's files in one box, as you type. |
| **Settings** | Windows' settings and Serene's in one place, with a search and [PC care](#pc-care). |
| **Task Manager** | Processes, performance, start-up apps and services, with a memory and processor heat map. |
| **Phone Link** | Files, clipboard, notifications and more, see [Your phone](#your-phone). |

You can turn Windows' own Start, search, widgets, Phone Link and Task Manager on again one by one in Settings.

![The quick panel and the calendar](docs/images/panels.png)

<table>
  <tr>
    <td width="50%"><img src="docs/images/files.png" alt="Serene Files searching the whole PC"><br><b>Serene Files</b> finds a file anywhere on the PC as you type.</td>
    <td width="50%"><img src="docs/images/settings.png" alt="Settings in dark mode"><br><b>Settings</b>, light or dark with Windows.</td>
  </tr>
</table>

<details>
<summary><b>See Task Manager</b></summary>
<br>
<img src="docs/images/task-manager.png" alt="Task Manager with its heat map">
</details>

## PC care

A page in Settings that says in plain words what makes your PC slow or fills its disk: a busy program, full memory, too many programs
at the start, forgotten downloads, an old Windows. You fix each one by itself, and "Recent fixes" below it is a timeline of what was changed and when, with Undo. Your own files are
never touched; where they are in the way, it opens the folder and you decide.

## Your phone

![The phone's files, notifications and app](docs/images/phone.png)

At home, over your own Wi-Fi. No account, and no server in between.

- **Its files under This PC**, like a USB stick, and the PC's folders on the phone. Drag, copy and paste both ways.
- **Its photos and videos** in Pictures, Videos and the Gallery, without filling the PC: a file is fetched when you open it.
- **One clipboard.** What you copy on the PC is on the phone, and the other way round: by itself after a one-time setup, or with one tap.
- **Search finds its files**, also while it is away.
- **Notifications** on the PC, from the apps you choose, with answers to messages from there. Do Not Disturb goes both ways.
- **Touchpad and remote:** the phone moves the pointer, types, and controls music and sound.
- **Back to the right Wi-Fi:** while its Bluetooth is connected to the PC, the phone returns to the Wi-Fi you chose.
- **A ring** when you cannot find it.

To connect it, open Settings › Phone on the PC and scan the code with the app. You need Android 10 or later. There are two apps on the
[Releases](https://github.com/Serenity-MIST/serene-rust/releases) page:

| | |
|---|---|
| `Serene.apk` | Everything above except notifications. |
| `Serene-full.apk` | Also notifications, answers and music that gets quieter during a call. Android asks extra questions before it allows that. |

## Light on your PC

Every build is installed, measured, crashed on purpose and removed again on a clean Windows test machine. From one of those runs:

| | |
|---|---|
| Start, the quick panel or the calendar is on the screen | about **0.1 s** after the click |
| Processor time of everything together behind a full screen window | **0.06 s** in 20 s |
| Memory of everything together at rest | about **100 MB** |
| The taskbar or the desktop is back after a crash | in **3 to 6 s**, by itself |

While something is full screen, the file index waits too.

## Install

> [!IMPORTANT]
> Serene is young and has not been tried on many PCs yet. Make a restore point first.

1. **Remove other taskbar replacements** (WinRust, Seelen UI and the like) and restart. The installer stops while one is there.
2. **Download `Serene.exe`** from [Releases](https://github.com/Serenity-MIST/serene-rust/releases/latest).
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
Serene looks for new versions and installs them itself, and a version that does not start is taken back. You can also run a newer
<code>Serene.exe</code> over the installed one. The phone app finds its own updates too; Android may ask you before it installs one.
</details>

<details>
<summary><b>Can I change how it looks?</b></summary>
<br>
It has one look, light or dark with Windows. The accent colour is yours to pick (from your wallpaper, or your own), and so are the
taskbar's place and size.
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
