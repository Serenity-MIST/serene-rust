# Plan

What the owner wants, and where it stands. The owner is not a programmer: describe results in plain words.

## Decisions
- The whole suite is open source (AGPL-3.0-only) and uses Arke's and WinRust's code, with credit.
- One look everywhere: the colours, corners, spacing and fonts of Arke's design system (`files/crates/ui`). The owner
  left the toolkit open, "as long as that method will be as fast as GPUI or faster", so it is picked per part:
  - Programs that are opened and closed (Serene Files, Settings, Task Manager) are GPUI. Closed, they cost nothing.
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

## Next
To build:
1. One file index for search and Serene Files.
2. Settings in GPUI, with shortcuts edited in it instead of in `shortcuts.txt`.
3. Taskbar, Start, panels and desktop in the shared look. Time from click to drawn and frames per second against GPUI.
4. Task Manager in GPUI, all eleven pages as they are.

To fix or check:
1. Settings search opens our Settings, not Windows'.
2. Explorer's taskbar flashing over ours.
3. Uninstall: Windows' taskbar and Start back at once.
4. Each switch of the "Serene Shell" page, on and off again.
5. The updater from an older version to a newer one, also when the download breaks off or the new version is broken.
6. Signed updates: a key in `update-key.pub`, its private half in the repository's Actions secrets (the owner's step).

Questions to answer for every part before it goes on the owner's PC:
- Idle: how much memory (`processes*.txt` of the CI run), and does it use the processor or draw while nothing happens?
- Game: does anything pop up, take the focus, draw, scan or write while a window is full screen? The taskbar says
  so through `common::gaming`, the search's file index rests on it; indexing in Serene Files does not yet.
- Keyboard: how long does the hook hold a key? It must only look up and pass on, never read a file or wait.
- Crash: what is left on the screen if it dies, and who starts it again? Never a PC without a taskbar and a way back.
- Start-up: what does it add to signing in?
- Sleep, a second monitor, another scaling, a full disk, no network, a long file name, a folder without rights.
- Uninstall: is everything back, also when a part had crashed or an update was half done?
- Wallpaper Engine: does the wallpaper show, still pause in games, and take clicks?
