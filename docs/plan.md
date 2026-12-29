# Plan

What the owner wants, and where it stands. The owner is not a programmer: describe results in plain words.

The list of what comes in which version, with the ideas, the research and the links behind them: `docs/feedback.md`. Read it before
you plan or build anything, and write new wishes of the owner there.

## Decisions
- The whole suite is open source (AGPL-3.0-only) and uses Arke's and WinRust's code, with credit.
- One look everywhere: the colours, corners, spacing and fonts of Arke's design system (`files/crates/ui`). The owner
  left the toolkit open, "as long as that method will be as fast as GPUI or faster", so it is picked per part:
  - Programs that are opened and closed (Serene Files, Settings) are GPUI. Closed, they cost nothing. The Task Manager
    stays native: liked as it is.
  - What always runs (taskbar, Start, panels, desktop) stays native: Win32, DWM and Direct2D, without a graphics
    engine of its own. It has to open and animate at least as fast as GPUI does: measure it, and move the part to GPUI
    if it does not.
  - Not a web view (Tauri, Electron): a browser in memory all day. Not WinUI: large, and it leans on parts we switch off.
- The parts are installed together and share one index, one look and one settings store, as separate processes.
- One administrator prompt, at install. The file manager runs with normal rights.
- Every change to Windows can be undone.
- Low memory use, nothing that disturbs games.

## Taste
- Taskbar: dark Windows 7 look, apps on the left, small icons without names, no language button, no power buttons, no
  Mod store row in Start; show desktop in the far right corner, invisible until the pointer is there.
- Kept from WinRust as they are liked: the quick settings panel, the Start list (on the left), the calendar with
  reminders and notifications. Notifications show when they came.
- Desktop: no names under icons, icons close together; both are choices in the desktop's View menu.
- File manager: Arke's look and behaviour in full.
- Task Manager: the owner prefers WinRust's (`plugins/serene-tasks`) to the first GPUI one (`files/crates/monitor`, not
  installed). A GPUI version has to keep all eleven pages, the blue heat map and the graphs as they are.
- One accent for every app: from the wallpaper (Wallpaper Engine's too), or one picked in Settings; blue #0A84FF when
  the wallpaper has no colour. The taskbar stays black by default, its transparency is a setting. Serene Files follows it (`accent.txt`).
- Wallpaper Engine is used on the owner's PC and has to work with our desktop.

- Settings is plain: white in Windows' light mode, black in dark mode, no aurora
  (it stays a switch).
- Start is the app list in two compact columns under letters, as in the owner's screenshot, not the Windows 7 menu.
- Only the shell's own parts ship: taskbar with Start and panels, desktop, file manager, search, Task Manager, Settings.
  WinRust's Notepad/Calculator bundle, photo viewer, disk map, shortcut editor and clean-up tools were taken out.

## Done
- Both projects in one repository under Serene names, own logo, own updater (releases of this repository).
- The taste above, in the Win32 taskbar and desktop. Folders open in Serene Files from everywhere.
- CI builds the installer, installs it on a clean Windows, takes pictures and uninstalls it.

- One file index: Serene Files searches this PC through the search service (`files/crates/app/src/suite_index.rs`); its own
  index is only for searches by size or date alone, and off until turned on.
- Settings is a GPUI window (`files/crates/settings`) on the logic of the Win32 one; shortcuts are changed in it.
- Every `ms-settings:` address we have a page for opens ours.
- An uninstall gives Windows' taskbar and Start back in seconds (`fresh_shell_host`).
- CI also opens a full screen window (quiet, index at rest) and turns every Windows part on and off.

## Next
To build:
1. Settings: the previews on the Taskbar page are still pictures from the older drawing code (`plugins/serene-settings/src/front.rs`).
2. Time from click to drawn and frames per second of the taskbar, Start and panels against GPUI.
3. Task Manager stays WinRust's native one: the owner loves it as it is, and it is fast. Only its colours follow the suite.

To fix or check:
1. The updater: CI updates from a server of its own (`scripts/try-update.ps1`: cut off, changed, a version that does not start, good).
2. Signed updates: a key in `update-key.pub`, its private half in the repository's Actions secrets (the owner's step).

Questions to answer for every part before it goes on the owner's PC:
- Idle: how much memory (`processes*.txt` of the CI run), and does it use the processor or draw while nothing happens?
- Game: does anything pop up, take the focus, draw, scan or write while a window is full screen? The taskbar says
  so through `common::gaming`; the search's file index and the one of Serene Files rest on it.
- Keyboard: how long does the hook hold a key? It must only look up and pass on, never read a file or wait.
- Crash: what is left on the screen if it dies, and who starts it again? Never a PC without a taskbar and a way back.
- Start-up: what does it add to signing in?
- Sleep, a second monitor, another scaling, a full disk, no network, a long file name, a folder without rights.
- Uninstall: is everything back, also when a part had crashed or an update was half done?
- Wallpaper Engine: does the wallpaper show, still pause in games, and take clicks?
