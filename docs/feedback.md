# What the owner found on their own PC

In the owner's order. Collected first, fixed together after.

## First test, 0.1.0

- [ ] **1. Desktop: an icon grows as soon as it is held to move it.** That hides where it will land.
      Wanted: it keeps its size, and the place it goes to is plain to see.
      Likely cause, not proven: our drag passes no picture (`sh/drop_util.rs`, `drag`), and Windows' `SHDoDragDrop` then
      shows its own large one at the pointer, on top of our preview of the target cell (`desk/drag.rs`).
- [ ] **2. Taskbar: no Restart and Shut down buttons in any style.** They are off in the default look, but came back next to the
      clock after switching Personalization to the Windows 11 style. Start keeps its own power buttons.
      To do with it: switching the style must not bring back anything else that the owner had taken out (language button,
      names, Mod store row); check every style.

- [ ] **2b. The settings gear leaves the taskbar and goes into Start's bottom row**, left of the lock (first thought: the hidden
      icons; then the owner marked this spot).

- [ ] **2c. Taskbar: an app that changes its own icon while it runs** (Serene Music with a theme) keeps its default icon on the
      bar. It has to follow at once, also when the app is pinned.

Found in the owner's log (first evening, Windows build 26300, 1366x768, 100 %):

- [ ] **3. Serene Files made a file index of its own** next to the shared one ("global search index built: C:"), a minute and a half
      after its first start, while the search service was answering. The welcome pages are the likely place it was turned on: they
      must not offer it while the service is there.
- [ ] **4. Serene Files stays in memory after its window is closed** (`keep_running`, about 55 MB): 22 ms to open again instead of 284.
      Closed should mean closed; what needs it running (folders opened from Windows' own windows) has to work without.
- [ ] 5. Not clear yet: Windows' "Pick an app" window was running, not to be seen on the screen. What asked for it?

No crash of any part in that log.

## Already open, same batch

To build, after the owner's points:

- [ ] The taskbar, Start, panels and desktop in the design of Serene Files and Settings.
- [ ] Settings: a first page with the most used controls; displays, colours and wallpapers drawn by the new window, not as
      pictures of the old one (seen in the owner's screenshot: the colour names under the circles are small and grey).
- [ ] The file manager's options inside Serene's Settings.
- [ ] An update that installs well but does not start goes back to the version before by itself.

- [ ] Settings: a button that puts every part's log into one file on the desktop, to send (asked for by the owner; the logs are
      spread over `%ProgramData%\serene-setup`, `%LOCALAPPDATA%\Serene*`, `serene-session`, `serene-index`).

To check:

- [ ] On the owner's PC: Wallpaper Engine, a full screen game, a restart, notifications with their times under the calendar.
- [ ] Waking from sleep, another screen scaling, a full disk, more than one monitor.

Later, with the owner: signed updates (their key), a certificate (optional).

## Idea for much later

- A Rust version of [TwinDesk](https://github.com/InukaAsith/TwinDesk) (GPL-3.0) as a part of the shell: mouse, keyboard, clipboard and
  files shared between devices, the phone on the PC. Its protocol is written down (`docs/protocol.md` there): a Windows side that
  speaks it could work with its phone apps as they are. To check before anything is promised.
