# What the owner found on their own PC

In the owner's order. Collected first, fixed together after.

## For 0.1.3: smarter search and file work

Whatever the owner finds in 0.1.2 comes first. When they ask for the list, show all of it.

- [x] **0. After a restart the pin of Serene Files is gone from the taskbar** (the owner, on their PC). Cause found in their logs of 2026-12-30:
      they unpinned it once, which wrote `serene:file-manager|` into `unpinned.txt`; pinning it again from its own window did not take that
      away, so every start hid it ("shown 1 of 3" in `story.log`, four shortcuts in `pinned`). Other pins stayed. The fix is on
      `fix/phone-update`, for 0.1.5; it also brings the pin back by itself. To tick when it is there on their PC.
- [x] **0g. For 0.1.5: "Save logs" takes everything** (the owner, 2026-12-30). It takes the logs of all parts on the PC already. Missing: the phone
      app's (asked over the link while it is connected), and more than their start from Settings, the Task Manager and Serene Link.
- [x] **0h. The desktop stood still for more than 1.5 s** shortly after a start, six times in three days in the same logs (`fence-trace.log`).

- [x] **0b. Serene Files: sometimes the sizes of folders do not appear** (picture: a home folder, "…" in every row). They were worked out one
      at a time in the order the rows were first drawn: a huge folder, or a phone's that does not answer (`CrossDevice`), held up all
      after it. Now four at once, the rows on screen first (`files/crates/app/src/explorer/sizes.rs`).
- [x] **0n. "Couldn't open … HTTP 503" on the phone** (the owner, 2026-12-30, with a picture). The phone was not connected: asleep, it noticed the
      broken connection late and tried again even later, and the PC did not try at all. Its app was also ended by Android when the connection was
      made anew on the main thread. Now: the PC asks where the phone was last, knocks while it is away (`X-Serene-Knock`), the phone stays awake
      while it answers and connects when its screen goes on; Serene Files says what is wrong and opens the folder by itself when it is back.
- [ ] **0l. Copying between the phone and the PC runs at about 100 Mbit/s on a 400 Mbit/s link** (the owner, 2026-12-30). With both on
      Wi-Fi each byte crosses the air twice, so about that is to be expected. To measure on the real phone, then to try: several
      connections for one copy, no wait after each 4 MB (`tunnel.rs`, `PIECE`), and Wi-Fi Direct, which leaves the router out.
- [x] **0m. One look only: Serene's** (the owner, 2026-12-30). All other themes and their code go, and the switch "Opaque when a window is
      maximized", which brought the old solid bar back. The bar is see-through; Start has Serene's colours, light or dark with Windows.
- [x] **0d. After an update from 0.1.3 to 0.1.4, Settings said "This part of Serene is not installed" for the phone.** The updater left out
      a file that was new. Fixed on `fix/phone-update`, comes with the next version (the owner, 2026-12-30).
- [ ] **0e. For the next version, decided by the owner (2026-12-30): text copied on the phone is on the PC without a tap.**
      - [x] An optional step in the app to set up wireless debugging, once
      - [x] The PC follows the phone's clipboard by itself: a helper with adb's rights, as scrcpy has it, text only
      - [x] After a restart of the phone it comes back by itself: `WRITE_SECURE_SETTINGS` granted once, as TwinDesk does (`Clip.kt`)
      - [ ] It switches wireless debugging on while the phone is locked, too (wished by the owner). To try: before the first unlock after
            a restart, and the question Android asks once for each Wi-Fi ("Always allow on this network")
      - [x] When it is off or breaks, the one tap (tile, notification, app) works as before
      Not tried on a real phone yet. Other ways are worse: our own keyboard, or reading Android's log (asks again from Android 13).
- [ ] **0f. For 0.1.5, decided by the owner (2026-12-30, changed the same day): the phone's pictures and videos, without copies.** They are in
      their Google Photos already; a third copy on the PC is a waste of storage. So nothing is brought over by itself:
      - [x] The phone's folders with pictures show with those of the PC in Pictures, its videos in Videos: from the index, with small previews. A
            file is fetched when it is opened or copied, not before
      - [x] A Gallery as in Windows 11's File Explorer: all pictures and videos, the newest first, of the PC and the phone together
      - [x] An index of the phone on the PC: search at once, names are found while the phone is away too
      - [x] New photos are not copied to the PC any more by default; the switch in the app stays
      Dropped: "Bring all my pictures over" and choosing its folders.
- [x] **0i. For 0.1.5: files from the phone onto the desktop** (the owner, 2026-12-30, with a picture). Dragged from Serene Files to the desktop:
      both stood still, Windows' old "Copying..." window came, and a white block (the picture at the pointer) stayed until it was done.
      Cause: `sh/drop.rs` let Windows write them and waited. Now the desktop tells Serene Files the folder, which copies with its own progress.
- [x] **0j. For 0.1.5: the phone app updates itself** (the owner, 2026-12-30): it says that there is a new version, one tap downloads and installs it.
      Needs one key for every build: the secrets `SERENE_KEYSTORE` and `SERENE_KEYSTORE_PASSWORD`, which only the owner can save on GitHub
      (`phone` in `build.yml` takes them already). Saved by the owner on 2026-12-30; the key itself is only on their PC. The first build with it
      needs one last uninstall. `main` is protected since then: changes come through a pull request only.
- [ ] **0k. For 0.1.5: notifications stay in the list under the calendar, and can be answered there** (the owner, 2026-12-30, with a picture: several
      came, only one of Claude's was in the list). Seen in the code, not yet on their PC: the list is only what Windows itself still keeps
      (`notif.rs`). What a program says through its tray icon, the phone's messages and calls with it (`tray/msg.rs`), pops up and is kept nowhere;
      one that its program takes back is gone too.
      - [x] A list of our own: everything that popped up stays until it is cleared, the phone's too
      - [x] The phone's messages are answered in the list
      - [x] Seen or cleared on the phone: gone here too. Cleared here: it stays on the phone (the owner; one way only)
      - [x] Those of programs on the PC: a click opens the program. Not possible from outside so far: whether their own reply field can be used from outside
- [x] **0c. Folder sizes from the index, and the count of what is indexed** (the owner asked why sizes are not indexed, and could not find the
      number of indexed items, which Arke showed on its Search page). Our search service keeps names only, and Arke's own index with its page
      is off and hidden, so that there are not two. To do: sizes in `serene-index` (the file table has them; the change journal does not, so a
      changed file is asked for its size), folder totals answered to Serene Files at once; the count in Settings.
- [x] 1. The search finds open windows (a click goes there)
- [x] 2. The search finds copied texts, only on a word of its own ("clip:"), never by itself
- [x] 3. Look at a file from the search without opening it
- [x] 4. One list of recent files for the search, the desktop and Serene Files
- [x] 5. A running copy or download, of any program, shows in the quick panel, and Restart, Shut down and Sign out say so before they cut it off
- [x] 6. Icons shared between the parts: measured and dropped. All parts but the file index take 42 MB together, of which icons kept twice are about 1 MB
- [x] 7. The full test in parts that run beside each other, small tests for what changed, so that a fix is there sooner

Still to see on a real Windows: 1 to 5 in the pictures of the full test (`scripts/try-search.ps1`).

## For 0.1.2

The checklist, agreed with the owner. When they ask for the list, show all of it, always all of these lines; tick a line here when it is done.
The details are in the notes below it.

- [x] 1. Old unused code removed
- [x] 2. Quieter in games (the desktop looks every 10 s instead of 2 while something is full screen)
- [x] 3. Pins (0.1.1 keeps them: tested with the published release over two sign-ins as Windows does them, `scripts/try-real.ps1`; the owner's own PC has not run 0.1.1 yet)
- [x] 4. Sleep, second monitor, screen scaling, full disk (`scripts/try-hard.ps1`: three resolutions, 150 %, a second monitor plugged in, the messages of waking up, a disk with 0 bytes free; not tried: pulling the second monitor out again, real sleep)
- [x] 5. Default apps page and old desktop menu entries
- [x] 6. Last old pictures in Settings, every menu and small window
- [x] 7. One shared list of apps (Start and the search; "Choose an app" reads the shortcuts itself, it needs more of them)
- [x] 8. Signals instead of looking every few seconds
- [x] 9. "Save as" jumps to the folder open in Serene Files
- [x] 10. Health page
- [x] 11. "Rest Serene"
- [x] 12. Memory limit in the tests (98 MB at rest for all parts, 60 of them the file index; limit 140)
- [x] 13. Speed comparison with GPUI (from click to screen: Start 78 to 110 ms, the panel 95 to 120, a GPUI menu 78 to 155)
- [x] 14. Smaller download (40 MB instead of 136)
- [x] 15. The bar of an update shows the real download, in MB (it only counted up to 92 % by the clock; the owner, 2026-12-29)

### Notes

What is left of the original plan, and what the owner found since:

- [ ] **1. Pins**, if 0.1.1 does not keep them on the owner's PC (see below, "a pinned app unpins itself").
- [ ] **2. Situations never tried:** waking from sleep, a second monitor, another screen scaling, a full disk.
- [ ] **3. One look everywhere:** the previews on the Taskbar page of Settings are still old pictures; go through every right-click menu and
      small window.
- [ ] **4. Low memory:** a limit in the tests, so that no version gets heavier unnoticed.
- [ ] **5. As fast as GPUI or faster:** compare the taskbar, Start and panels with it, from click to drawn and frames per second.
- [ ] **6. The last piece of the hive: one store for icons.** Start, the taskbar, the search and Serene Files each load and keep the icons of
      programs themselves. The index, the accent, light or dark, the installer and the updates are shared already. Measure first
      what sharing the icons saves in memory and time; drop it if it is not worth a part that all the others depend on.
- [ ] **7. What the owner finds** in 0.1.1.

Ideas for the hive, from research on 2026-12-29. In order of what they bring; for 0.1.2 only what the checklist names:

- One list of programs for Start, search, "Choose an app" and notifications: four parts read it from Windows on their own today.
- Signals instead of looking every few seconds: Serene Files reads the accent every 2 s, the taskbar looks at the wallpaper every 4 s.
  The desktop's own 2 s look stays: Wallpaper Engine relies on it.
- The full screen signal for every part: only the search's index and Serene Files' background work listen to it now.
- Open and Save windows of other programs can jump to the folder open in Serene Files, on a click, never by itself.
- The search box also finds open windows, later copied texts.
- A running copy shows in the quick panel, and Restart warns about it.
- Preview of a file from the search.
- One list of recent files.
- Icons: what is shared should be a file on disk that every part can do without. 200 icons are about 2 MB, so expect speed, not memory.

From the Graphify map of the code (2026-12-29), checked by hand:

- [ ] Settings, "Default apps": the page is about Notepad, Player and Photo Viewer, which were taken out. Make it about what is there
      (folders in Serene Files, Task Manager, search) or take it away (`plugins/serene-settings/src/default_apps.rs`).
- [x] Unused, taken out (the menu entries are still there): `common/src/serenetools.rs`, and `continue_svc`, `set_variant`, `is_hdd`, `is_ssd`, `reset_slot`, `rect_is_valid`,
      `from_build`, `run_url` in `common/`. Menu entries for the removed photo viewer and disk map in `serene-desktop`.
- [ ] `Serene.exe` still carries programs for removed or rare things (`payload.txt`: debloat, serene-clean, oxid-settings and others).
      Measure their size; leave out what no install uses.
- [ ] The helper `wide` is written about 30 times: one in `common/`, when a file is touched anyway.

Added by the owner on 2026-12-29:

- [ ] A health page in Settings: every part with "running", its memory and its last trouble, a button to restart it, next to "Save logs".
- [ ] "Rest Serene": one switch that makes every part quiet at once, as a full screen game does by itself.
- [ ] For 0.1.7: Serene Music as a part of the hive. Its song and colour in the taskbar and the panels, the accent from the album cover
      if wanted.
      Decided (the owner, 2026-12-31): it stays an app of its own (`Serenity-MIST/Serene-Music`) with its own updates, and Serene connects to
      the one that is installed. Not packed into Serene. A small fixed language between them (what plays, its colour, pause, next), so that
      either can be older; the library, playlists and settings somebody has stay untouched.
      Looked at (its code, not run): it asks GitHub at the start, on phone and PC, and takes the whole new version (goes on after a break,
      checked). On the PC the library is `serene.db` in the app's data folder, apart from the program folder an update replaces.
      On the phone it is in the app's own storage: updates keep it, uninstalling deletes it. Its repository is changed only when the owner says so.
- [ ] For 0.1.7: small updates, for the PC and the phone (the owner, 2026-12-31: the network is slow, and an update is the whole app, 25 MB
      and 38 MB). The release also has a patch from the version before; measure 0.1.5 to 0.1.6 first.
      - The phone puts the new APK together from its own and the patch, byte for byte the released one, so the signature stays right.
      - The PC: the programs in `Serene.exe` are packed one by one (`build.rs`), so a patch works on the unpacked ones: those that did not
        change are copied, the others get their changes and are packed again to the same bytes.
      - Checked: the old file, the patch, the finished file (SHA-256). Does something not match, or was a version skipped: the whole file.
      - A download that broke goes on where it stopped. Nothing is installed before everything is there and checked.
      - Measured 0.1.5 to 0.1.6 (bsdiff, the parts packed with xz, applied and compared): phone 25.4 MB to 1.8 MB; PC 38.3 MB to about 10 MB,
        3 of them adb, which came in with 0.1.6. Serene Files is 4.6 MB of it, Settings 1.0, serenebar 0.6. Not checked yet: that packing
        a program again on the PC gives the same bytes. The whole APK packed with xz is 6.2 MB: for when a patch cannot be used.
      - The first small update is from 0.1.7 to the version after it.

      Order, approved by the owner (2026-12-31), to start on Sunday 2027-01-03 at 23:00 (UTC+2): 1. small updates and the packed whole APK;
      2. song, colour, pause and next, from what Serene Music already shares with Windows (to be tested first); 3. last, music that moves
      between PC and phone. 0.1.7 is released without asking once the full build and every test passed (the owner, 2027-01-01); what is
      not finished is left out and named.

Ideas of 2026-12-30, with what the owner said. No version set yet but for the first:

- [x] **PC care, for 0.1.6: wanted most of all.** Says in plain words what makes the PC slow or fills the disk, each put right by itself, never all at once, and what was
      changed is on a page of its own, "Recent fixes", a timeline with Undo (the owner: "fix all" may break something nobody can find again). Parts of it are there
      (the Task Manager's Speed page and heat map, the disk cleaner).
- [x] **For 0.1.6: the see-through taskbar is readable over any window** (the owner, 2026-12-30). With a white window behind the bar the
      clock, the tray and the apps' names can hardly be read: `atmosphere::ground()` looks only at the wallpaper. It stays see-through,
      also on the side and on other monitors, and follows windows as they move.
- [x] **For 0.1.6: sending to the phone shows how far it is** (the owner, 2026-12-30). "Send to the phone" (`tunnel.rs` `send`) says nothing until
      it is done. It gets the copy window that a paste has: how far, how fast, cancel.
- [x] **For 0.1.6: a file for the phone goes through one program** (the owner, 2026-12-30, saw two busy in the Task Manager). A paste goes from
      Serene Files over 127.0.0.1 to serene-link and from there to the phone, so the Task Manager counts it up to three times. Also
      for 0l: `tunnel.rs` `put` takes 4 MB, sends them, waits for the answer, and only then takes the next; to be measured on the real phone.
      Measured by the owner on 0.1.5 (2026-12-30): a zip of about 700 MB in 59.8 s, so about 12 MB/s on average, 18 at the peak, going up and down.
      To look at too: `WIFI_MODE_FULL_HIGH_PERF` does no more on new Android what it did (their phone has Android 16).
- [x] **For 0.1.6: a copy to a phone that is away waits, and says so** (from the owner's logs, 2026-12-30). The phone's connection broke and was back
      52 s later; a paste in between failed after 17 s with "name taken" (`remote_shell.rs`: `found_at` did not get an answer, which counts
      as "something is there"), though the name was free.
- [x] **For 0.1.6: no "Wireless debugging" notification each time the Wi-Fi is back** (the owner, 2026-12-30). Android ends the clipboard
  helper when the Wi-Fi goes, and the PC started it again each time. It must stay automatic, too: one tap keeps the helper on for good.
  Without that it starts at once after a restart or a new app, else every three hours at most.
- [x] **For 0.1.6, from the owner (2026-12-30), started:**
      - [x] The app brings the phone back to a chosen Wi-Fi (the 5 GHz access point of their room) by itself while its Bluetooth is connected to
            the laptop: Samsung does not go back to it after the router was restarted.
      - [x] Nothing to download later: what the clipboard helper needs (adb) comes with Serene.
      - [x] In the phone's app: which apps' notifications show on the PC (somebody else may sit at the laptop: no WhatsApp).
      - [x] The phone's screen on the PC goes: not needed. "Find my phone" stays.
      - [x] Disconnecting the phone in Settings always forgets it, also when the phone cannot be reached or has a new app: it gave an error.
      - [x] Serene Files is two buttons on the taskbar: the pinned one opens another one beside it, also after pinning again. Their log
            has five shortcuts, "Serene Files" to "Serene Files (5)".
      - [x] A much better look for the app, with its settings and updates easy to find (gear on the first page). (the owner, 2026-12-30)
- [ ] When this, then that ("headphones in: open music"): as a switch that is off until it is wanted.
- [ ] Your day, one panel: reminders, calendar, weather, running downloads, the battery of phone and PC with whether they are charging.
- [ ] Not answered yet: one search that also does things; photos by what is in them; a shelf (asked whether that is not the clipboard).
- Not wanted: windows and tabs back after a restart, modes (Game, Work, Sleep), undo for everything.

Not to do: hooks into Explorer, web views, programs kept loaded, web results in Start, one central program that all parts need.

Parked by the owner: signed updates (their own key as the secret `SERENE_UPDATE_KEY`, when their PC is ready; no SignPath).

Order of the versions (set by the owner, 2026-12-29): 0.1.2 solid, light and together; 0.1.3 a smarter search and file work; 0.1.4
devices in the hive; 0.1.5 the phone without a tap, and what was left over (0, 0c, 0d, 0e, 0f above); 0.1.6 PC care and a readable see-through bar; 0.1.7 small updates and Serene Music in
the hive (moved by the owner, 2026-12-30); 0.2.0 a browser of our own.

- [ ] For 0.2.0: a browser of our own, built from scratch, not Chromium and not somebody else's with our name on it (the owner, 2026-12-29).
      Not in one go: it grows over many versions, and each step is of use by itself.
      1. Simple pages: text, pictures, links, in our look. 2. Pages as they are laid out today (CSS). 3. JavaScript. 4. Tabs,
      bookmarks, passwords, downloads. 5. Sound and film. 6. Speed, and each website locked in a process of its own from step 3 on.
      To learn from, not to copy: [Hemoglobin](https://github.com/G-man3207/Hemoglobin) (GPL-3.0, has a window, runs on Windows),
      [Blood Browser](https://github.com/context-dot-dev/blood-browser) (MIT, the one the owner saw), Servo, Blitz, Ladybird.
      Before it starts: the same small thing twice, in Rust and in Blood (opens a simple page), compared in speed, memory and how often it
      breaks. Blood builds a DLL that Rust can load; it calls itself early pre-alpha, and Windows is experimental there (2026-12-29).
      For JavaScript, seen by the owner: [V8 in Blood](https://github.com/yvescomputer/v8-blood) (BSD-3-Clause, x64 Linux, an experiment); also
      [ichor](https://github.com/terror/ichor). To compare with V8 itself when step 3 comes.
      To decide with the owner: how much from scratch. Encryption, picture and film formats come from proven libraries in any case.
      Films with copy protection and banking stay in the usual browser.
- [x] For 0.1.4: the owner's devices as a part of the shell, not an outside app with a window of its own. TwinDesk's way of connecting, inside
      our parts: a phone stands under This PC in Serene Files, "Send to" in the file menu, its battery and notifications in the panels,
      a copied text on both, pairing in Settings. Over Wi-Fi it has to feel like a USB stick: open the phone, go to any folder, copy and
      paste both ways, without a "send" step first (a place in `files/crates/remote`, beside phones over USB). It comes back by
      itself when the phone is near again; a copy that broke off goes on.
      Both ways: the PC is on the phone too. A Serene app for Android, in our look, in which the owner opens the PC, goes to a folder and
      takes a file, as TwinDesk's app does. It can begin from TwinDesk's Android app (GPL-3.0, Kotlin).
      The owner uses TwinDesk with Android's wireless debugging: that is what lets a PC show the phone's screen and apps. First the link of
      the app itself (files, clipboard, notifications), then wireless debugging for screen and apps.
      Only at home, on the own Wi-Fi (the owner, 2026-12-29): no account, no server, nothing from outside. Whatever needs that is out.
      All wanted by the owner:
      - [x] one search over PC and phone
      - [x] new photos and screenshots there at once
      - [x] a call makes the music quieter and shows on the PC; answer a message from the PC
      - [x] the phone as touchpad and remote: volume, pause, sleep
      - [x] "carry on here": the page or video that is open on the other one
      - [x] quiet on one is quiet on both, in a game too
      - [x] the Serene app on the phone takes the accent of the wallpaper
      - [x] "find my phone" in the panel
      - [ ] with 0.1.7: music that moves between PC and phone at the same second
      The TV: much later, 0.2.0 or 0.3.0.

## For 0.1.1

- [x] **1. The taskbar, Start and panels follow light mode.** They stay dark when the owner switches Windows to light. The default look
      (`Win7Dark`) has no light partner. `common/src/style/windows_looks.rs` can already follow Windows with a pair of looks, but only
      when one is chosen. To watch: `plugins/serenebar/src/system_theme.rs` sets Windows' `SystemUsesLightTheme` to the bar's own look,
      so the owner's switch must win over it. Wanted: a light look with the colours of Serene Files' light theme, on by default.
      Done: `Win7Dark` is now called Serene and has both (`serene_light`, `SERENE_LIGHT`). The Windows 11 styles stay as they are named.

- [ ] **2. Taskbar: a pinned app unpins itself.** The owner tried for a while (Windows build 26300);
      the pin is gone after a restart, not right away. The log of that evening lists one pin
      (Chrome). Likely cause, not proven: our pins are kept in Windows' own folder for them (`pins.rs`, `pin_dir`), and Explorer, which
      runs for a moment at every sign-in, removes shortcuts there that its own list does not have; our bar then reads the folder again.
      To do: find out who deletes it, keep our pins in a folder of our own, and test pinning, a restart of the bar and a new sign-in.
      Changed: our pins are in `serenebar-taskband\pinned`. Not proven that this was the cause: on CI Explorer left a foreign shortcut
      alone, but it only opened a window there and never was the shell. To see on the owner's PC.

- [x] **3. Volume mixer: Serene Music is called "package:media_kit".** That is the default title its audio library gives the sound
      session, and the mixer prefers such a title to the program's own name (`plugins/serenebar/src/fly/mixer/audio.rs`,
      `merge_sessions`). To do: a title that is a library's (`package:…`) does not count, the program's name is shown.
      Look at the volume list in Settings too.
      Done: such a title does not count (`mixer/meta.rs`).

## First test, 0.1.0

- [x] **1. Desktop: an icon grows as soon as it is held to move it.** That hides where it will land.
      Wanted: it keeps its size, and the place it goes to is plain to see.
      Likely cause, not proven: our drag passes no picture (`sh/drop_util.rs`, `drag`), and Windows' `SHDoDragDrop` then
      shows its own large one at the pointer, on top of our preview of the target cell (`desk/drag.rs`).
      Done: the picture at the pointer is the icon itself, and its place is marked.
- [x] **2. Taskbar: no Restart and Shut down buttons in any style.** They are off in the default look, but came back next to the
      clock after switching Personalization to the Windows 11 style. Start keeps its own power buttons.
      To do with it: switching the style must not bring back anything else that the owner had taken out (language button,
      names, Mod store row); check every style.
      Done: one list of our own defaults for every style (`common/src/bar_defaults.rs`).

- [x] **2b. The settings gear leaves the taskbar and goes into Start's bottom row**, left of the lock (first thought: the hidden
      icons; then the owner marked this spot).
      Done: as wanted.

- [x] **2c. Taskbar: an app that changes its own icon while it runs** (Serene Music with a theme) keeps its default icon on the
      bar. It has to follow at once, also when the app is pinned.
      Done: the bar asks the window for its icon and follows it (`plugins/serenebar/src/apps/own_picture.rs`).

Found in the owner's log (first evening, Windows build 26300, 1366x768, 100 %):

- [x] **3. Serene Files made a file index of its own** next to the shared one ("global search index built: C:"), a minute and a half
      after its first start, while the search service was answering. The welcome pages are the likely place it was turned on: they
      must not offer it while the service is there.
      Done: `files/crates/app/src/suite.rs`: no index of its own while the search service is there.
- [x] **4. Serene Files stays in memory after its window is closed** (`keep_running`, about 55 MB): 22 ms to open again instead of 284.
      Closed should mean closed; what needs it running (folders opened from Windows' own windows) has to work without.
      Done: it ends with its last window.
- [x] 5. Windows' "Pick an app" window was running, not to be seen on the screen. What asked for it?
      Cause: a file no program is known for. Windows starts its own chooser but never shows it while Explorer is not the shell. Serene
      Files and the desktop now show the desktop's own window.

No crash of any part in that log.

## Already open, same batch

To build, after the owner's points:

- [x] The taskbar, Start, panels and desktop in the design of Serene Files and Settings.
      Done: the default look has the colours and corners of `files/crates/ui`; the bar is one flat near-black.
- [x] Settings: a first page with the most used controls; displays, colours and wallpapers drawn by the new window, not as
      pictures of the old one (seen in the owner's screenshot: the colour names under the circles are small and grey).
      Done: a Home page, and `files/crates/settings/src/drawn.rs`. The previews on the Taskbar page are still pictures.
- [x] The file manager's options inside Serene's Settings.
      Done: a page with the ones used most; the rest opens in the file manager.
- [x] An update that installs well but does not start goes back to the version before by itself.
      Done: `src/update/back.rs`, tested by `scripts/try-update.ps1`.

- [x] Settings: a button that puts every part's log into one file on the desktop, to send (asked for by the owner; the logs are
      spread over `%ProgramData%\serene-setup`, `%LOCALAPPDATA%\Serene*`, `serene-session`, `serene-index`).
      Done: About, "Save logs".

To check:

- [x] On the owner's PC: Wallpaper Engine, a restart, an app that changes its icon (all with the new version), a full screen game
      (with the version before it).
- [ ] On the owner's PC: notifications with their times under the calendar.
- [x] From the log of that evening: Serene Files was still started at sign-in by a shortcut the version before had made; the taskbar was
      started twice at a slow sign-in, which counted as a crash; the desktop stood still for a second to write a report about being slow.
- [ ] Between installing over the old version and the restart, a dropped desktop icon took about half a second to move. Gone after
      the restart; cause not known.
- [ ] Waking from sleep, another screen scaling, a full disk, more than one monitor.

Later, with the owner: signed updates (their key), a certificate (optional).

## Idea for much later

- A Rust version of [TwinDesk](https://github.com/InukaAsith/TwinDesk) (GPL-3.0) as a part of the shell: mouse, keyboard, clipboard and
  files shared between devices, the phone on the PC. Its protocol is written down (`docs/protocol.md` there): a Windows side that
  speaks it could work with its phone apps as they are. To check before anything is promised.
  Looked at on 2026-12-29: about 240,000 lines of shared JavaScript and 51,000 for Windows, so not a conversion but a Windows side of our
  own that keeps their phone app. Its fast input lane is Rust already (`native/tdfast`). [Rust Anything](https://github.com/erkamyaman/rust-anything)
  (MIT) records what a function does and checks a port against it: good for the protocol and pairing code, not for windows, input hooks
  or video. Shape: a small native program in the background, its window in GPUI on `serene-kit`, nothing running until a device is paired.
