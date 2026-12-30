# serene-settings

Settings app: Win+I and the bar menus open it instead of Windows Settings (so it works without Explorer). Test with
`scripts\check.ps1 -p serene-settings`; look at it with `scripts\shot-window.ps1 serene-settings out.png`.
It changes real system state (display mode, volume, Wi-Fi, services): run it only for a safe look, not to try risky pages.

The window is `main.rs` (module wiring and entry) plus `types.rs`, `state.rs`, `wndproc.rs`, and feature modules that use
documented Win32 or WinRT calls only: no `reg.exe`, no shell, no strings run as commands.

| File or directory under `src/` | What |
|---|---|
| `lib.rs`, `types.rs`, `state.rs`, `wndproc.rs`, `events.rs` | what Settings reads and changes; its window is drawn by `files/crates/settings` |
| `front.rs`, `front/` | the pages as that window asks for them |
| `rows/` (`mod`, `app_meta`, `devices`, `system`, `pages`, `serene_updates`, `serene_apply`, `serene_channel`, `serene_channel_io`) | row builders for every page and Serene updater/developer-channel status, dialogs, and apply rows |
| `rows/care.rs` | the page "PC care"; `serene_common::care` measures and weighs (`findings`, pure), `care::fixed` puts right one thing at a time and keeps the history with Undo that `rows/fixes.rs` shows (`%LOCALAPPDATA%\Serene\care.txt`); no "fix all", the owner does not want one |
| `sidebar.rs`, `chrome.rs` | the sidebar with its search and badges; the window's own caption buttons and scroll thumb |
| `draw/` (`mod`, `paint`, `ink`, `rows`, `values`, `popups`, `cache`, `video`) | colours (`theme`) and shapes, one frame, its texts, page rows, their cached values, bottom bar and open list, GDI caches |
| `bright.rs` | brightness of the selected display (its own panel, or DDC/CI for a monitor on a cable) |
| `handlers.rs`, `input/` (`mod`, `nav`, `commands`) | window-procedure helpers; clicks, navigation, and command dispatch |
| `labels/` (`mod`, `picker`), `prompts.rs`, `fields.rs` | formatted values, `ms-settings:` routing, and dropdown picker; text prompt and Wi-Fi dialogs; the text fields' key handling |
| `find.rs` | what the sidebar's search finds: rows by the labels the pages have in memory; opens a result's page with the row in view and marked |
| `sys.rs`, `look.rs`, `default_apps.rs` | registry reads/writes; Serene style/appearance choices; default apps status |
| `startmenu_rows.rs` | Start menu switches (list/grid, first-letter grouping) on Personalization |
| `display/` (`mod`, `config`, `refresh`, `arrange`, `dpi`) | resolution, refresh rate (with DisplayConfig VRR reconciliation), orientation, DisplayConfig topology/DPI/HDR, monitor arrangement, and runtime display-scale changes (`WM_DPICHANGED`) |
| `audio.rs` | volume, mute, device lists (uses `serene-common` feature `audio`) |
| `netdata.rs` | the Network page's data, read in a thread (`WM_NET`) |
| `net/` (`mod`, `dns`, `dns_apply`, `ip`, `ip_apply`, `status`), `wifi/` (`mod`, `profile`), `hotspot.rs`, `bt/` (`mod`, `device`, `list`, `scan`) | adapters, manual IPv4 assignment, DNS presets/custom config, and native adapter status/properties dialog, WLAN API and XML profiles, mobile hotspot, Bluetooth radios/pairing/audio and the live search for devices |
| `power.rs`, `power_mode.rs`, `disk.rs` | battery, power plan, lid/timeout actions; power mode row; drive info and free space |
| `security/` (`mod`, `ops`, `wmi`, `defender`, `status`, `cards`, `icons`, `paint`, `rows`), `wu.rs` | Security Center, WMI/Defender CLI, security page cards/painting/rows; Windows Update Agent |
| `wall/` (`mod`, `link`, `address`, `download`, `image`) | a solid color as the wallpaper and keeping a picture as the wallpaper; the rows for wallpaper sites and a copied link; which addresses may be opened; the download (WinINet); whether the picture is complete |
| `backdrop.rs` | the desktop picture, on every display or on one |
| `live/` (`mod`, `engine`, `grid`, `remove`) | local video wallpapers and Wallpaper Engine Workshop integration (played by `plugins/serene-wallpaper`) |
| `ext/` (`mod`, `proxy_vpn`, `cleanup`, `night`, `apps`, `app_sizes`), `menu.rs` | proxy, VPN, disk cleanup, night light, installed apps and sizes; right-click menu extensions |

A frame draws its shapes first and all its texts in one pass at the end (`Ink`): every Direct2D pass copies the whole window, so
do not call `text()` per row. Values of the rows on screen are cached between frames; `stale()` drops them after every message
that can change something. Painting never waits for the compositor (`frame.rs` paces it). Check that a frame of a new view stays
near 10 ms at 1515 x 1110.

A page that has no own implementation opens Windows' Settings page (`common::settings`), which works only while Explorer is the shell.
