# Plan

What the owner wants, and where it stands. The owner is not a programmer: describe results in plain words.

## Decisions
- The whole suite is open source (AGPL-3.0-only) and uses Arke's and WinRust's code, with credit.
- Every screen moves to GPUI and Arke's design system (`files/crates/ui`), so that all apps look alike. The programs
  under `plugins/` still draw with Win32 until their turn.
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
1. A page of off switches for each Windows part, with "Restore Windows".
2. Task Manager, Settings, Start and the panels, then the taskbar, in GPUI.
3. One file index for the launcher and Serene Files.
4. Settings search opens our Settings, not Windows'. Explorer's taskbar flashing over ours.
5. Signed updates: put a key in `update-key.pub` and its private half in the repository's Actions secrets.
