# serene-link and the app in `android/`

The owner's phone as a part of the shell, in the home network only: no account, no server, nothing from the internet.

| Way | How |
|---|---|
| phone → PC, port 47810 | TLS 1.3, both sides know the other's certificate since pairing (`tls.rs`, `Keys.kt`); HTTP with JSON (`serve.rs`, `Computer.kt`) |
| the phone looks for the PC, UDP 47811 | "SERENE1 <first 32 of the print>" (`find.rs`) |
| PC → phone, port 47812 | WebDAV in the app (`Server.kt`), `/_serene/search`, `/_serene/debugging` |
| our programs → serene-link, 127.0.0.1:47813 | WebDAV of the phone for Serene Files (`tunnel.rs`: goes on after a break), `/_serene/<ring, send, open, helper, pair, unpair>`; the password is in `%LOCALAPPDATA%\Serene\link\local.txt` and in the Credential Manager |
| PC → phone news | lines of JSON on the open `GET /events` (`phone.rs`, `LinkService.heard`) |

- Other programs use `common/src/phone.rs` only: state in `HKCU\Software\Serene\Link`, the message `SerenePhoneChanged`, what the owner
  switched off in `LinkOptions`. The taskbar keeps `serene-link.exe` running while a phone is paired (`phone::keep`).
- Everything but `src/win` runs on any system. `cargo test -p serene-link` has a made-up phone (`tests/both.rs`); on Linux the program
  itself is a test computer for the emulator (`scripts/try-phone.sh`), and `examples/phone.rs` is a test phone for Windows
  (`scripts/try-link.ps1`). A change of the protocol goes into both sides and both tests.
- A phone that sleeps notices a broken connection late. So its files are asked for where it was last, connected or not, and while it is
  away `tunnel.rs` knocks on its port (`X-Serene-Knock`): that wakes it up and it connects anew. While it answers it holds a wake lock.
- adb (`win/adb.rs`) is packed into serene-link.exe by `build.rs` from `adb\`, which `scripts/fetch-adb.ps1` fills; it only starts the
  clipboard helper (`win/helper.rs`, `Shell.kt`). A build without the files works, but has no helper.
- A file for the phone goes straight there: Serene Files asks for a pass (`arke-platform` `suite_phone::send_file`, `suite_put`) and sends it itself.
- "Wi-Fi beside your PC" (`HomeWifi.kt`): only the clipboard helper may change the Wi-Fi, so it works while that runs. Android ends the
  helper with wireless debugging, each time the Wi-Fi goes, unless USB debugging is on (`KeepOn` in `Options.kt` asks
  the owner once; never switch it on unasked). Each start shows a notification of Android, so `keep` in `helper.rs` starts it by itself at once only for a new
  start of the phone or a new app, else every three hours at most. Apps that stay on the phone: `Muted.kt`.
- The app's screens: `Home.kt` (welcome, tabs, first page), `Options.kt` (settings, updates), `Files.kt`, `Remote.kt`, `Muted.kt`; colours and
  building blocks in `Look.kt`, `Icons.kt`, `Sea.kt`. `scripts/try-phone.sh` taps their texts: change both.
- The app has two forms: `standard`, and `full` with a notification listener (messages, calls), which Google Play would not take.
  It needs the Android SDK, so it is built on GitHub (`phone` in `build.yml`). Without the secret `SERENE_KEYSTORE` every build has a
  key of its own, and a phone takes it only after the older app was uninstalled.
