# serene-desktop

The desktop and the Recycle Bin's window. Folders open in Serene Files (`files/`), which `startup::open_folder` starts. `main.rs` wires modules, re-exports shared state and runs `main()`; `state.rs` holds shared types/TLS state, `wndproc/` holds the main window procedure, `wall.rs` paints desktop wallpaper, `main_helpers.rs` holds startup/fullscreen helpers, and `main_tests.rs` holds tests. Test with `scripts\check.ps1 -p serene-desktop`; look at the bin with `scripts\shot-window.ps1 serene-desktop out.png --bin`.

| Path under `src/` | What |
|---|---|
| `actions/` | open, new, rename, paste (`pasted.rs`: select what came), properties and ZIP handling (`mod.rs`, submodules; `as_admin.rs` = a new item where only an administrator may write; `opening.rs` = what Enter and a double click open). |
| `appchooser/` | the "Choose an app" window of "Open with…" (#667): search field, handlers + Start menu programs, "Browse…" last. |
| `ask_delete.rs` | the question before files go to the Recycle Bin (#1931) and Shift+Delete permanent delete confirmation default (#4160). |
| `batch_rename/` | Rename (F2, toolbar, menus): the name box on one item, a window for several (`mod.rs`, `dialog.rs`; pure: `layout.rs` where its parts are, `plan.rs` new names and conflicts, `steps.rs` order and swaps). |
| `checksum.rs` | "SHA-256 checksum" of one file: progress, result and the comparison with the checksum on the clipboard, in one task dialog on its own thread. |
| `clipcue.rs` | the cue on files waiting on the clipboard (#681): cut = dimmed icon, copy = outline. |
| `desk/` | desktop icon layout, drag-and-drop and Wallpaper Engine host; `grid.rs` is the icon grid: each monitor's part with its own cell size, and which cell an icon gets (pure, tested). |
| `desk_alpha/` | Unified Windows 11-style 32-bit ARGB desktop compositor (`mod.rs`, `font.rs`, `label.rs`, `render.rs`, `input.rs`, `hit.rs`). |
| `desk_arrow.rs` | Shortcut arrow overlay (`imageres.dll` icon 163 / Windows `Shell Icons` value 29), visibility toggle (`no-shortcut-arrows`), and cross-window live broadcast (#3778, #3949). |
| `desk_icons.rs` | High-DPI desktop shell icon extraction (SHIL_LARGE / EXTRALARGE / JUMBO with GDI+ bicubic scaling) and translucent drag ghost bitmaps. |
| `desk_metrics.rs` | Desktop icon metrics: the icon size, the grid cell and the label font, in DIP. |
| `desktop/` | the desktop: icon options and its background menu. |
| `edits.rs` | the subclassed edit boxes. |
| `exact.rs` | std::fs for files whose name an ordinary path cannot say (`foo.`, `nul`): file jobs use it as `fs`; a row's file is `row_path`, never `dir.join(name)`. |
| `fences/` | Desktop fences: persistence and lifecycle, selection, layout/drag mechanics, mirrored folders, painting/text, menus and rename, window procedure and OLE drops (split from `fences.rs`). |
| `handlers/` | the big arms of the window procedure. |
| `icons_only.rs` | "Always show icons, never thumbnails" (#2856): Windows `IconsOnly` setting and `DisableThumbnails` policy, live sync across windows and desktop. |
| `jobs/` | Background file jobs (`mod.rs`, `walk.rs`, `volume.rs`, `copy.rs`, `delete.rs`, `archive.rs`, `tar_rar.rs`). |
| `layouts/` | desktop icon history, manual checkpoints and undo restore. |
| `listing/` | the desktop's folder as rows (`load.rs`, `rows.rs`, `format.rs`, `select.rs`). |
| `names.rs` | the name and icon a row shows. |
| `main.rs` | module declarations, re-exports and `fn main()`. |
| `main_helpers.rs` | `namespace_target`, `bin_wanted`, `focus_is_text_input`, `toggle_fullscreen`. |
| `main_tests.rs` | unit tests moved out of `main.rs`. |
| `menu/` | Serene menu drawing on top of native, keyboard-accessible popup menus. |
| `menus/` | the context menus and "open terminal here". |
| `newfile/` | "New" submenu: registry ShellNew file types with their icons, plus "Shortcut…" (`shortcut.rs`, #1888) and "New file type…". |
| `openwith.rs` | "Open with…" (#667): Windows' picker when Explorer is the shell, else our own list of the file type's programs (`IAssocHandler`) and "Choose another app…". |
| `places.rs` | wallpaper and where the desktop icons may go. |
| `power.rs` | The shut-down box behind Alt+F4 on the desktop (#189). |
| `progress/` | Windows 11 style file-operation progress dialog and `panel.rs`. |
| `recycle/` | serene-desktop --bin: the Recycle Bin window (reads `$Recycle.Bin\<SID>\$I*`; `follow.rs`: the open window follows the bin). |
| `sh/` | Shell COM: file operations, portable devices, clipboard, context menu, drag and drop (`handover.rs` = files dragged out of a phone go to Serene's own copy window). |
| `share/` | The Share submenu: the Windows share dialog, the share window of the program that syncs the files (`cloud.rs`), apps, `share.txt`. |
| `shellwin.rs` | answers "Show in folder" of other programs (`SHOpenFolderAndSelectItems`) and opens the folder in Serene Files. |
| `slideshow.rs` | Windows' desktop slideshow (`slideshow.ini`, `Desktop Slideshow` key), moved on by a background thread while Explorer is not the shell (#1934). |
| `startup.rs` | the command line; `open_folder` hands a folder to Serene Files, or to Windows Explorer without it. |
| `state.rs` | shared types (`Row`, `State`), constants and TLS state. |
| `ui/` | what the desktop and the bin's window share (`bin_list.rs`, `name_box.rs` = the box for a new name, `paint.rs`, `frame.rs`, `dialog_dpi.rs` = a dialog at the scale of its own monitor). |
| `undo/` | Ctrl+Z / Ctrl+Y undo and redo of file operations; `menu.rs` = their rows in the folder's menu. |
| `wall.rs` | desktop wallpaper painting. |
| `wndproc/` | main window procedure (`mod.rs`, `events.rs`). |
| `zipx/` | Our own ZIP engine (`mod.rs`, `huffman.rs`, `deflate.rs`, `inflate.rs`, `write.rs`, `read.rs`, `names.rs`). |

`picker/src/` holds the file-only Open dialog: `lib.rs` (public API, `View`, `run`, `open`), `window.rs` (window procedure, layout, controls, navigation, shortcuts), `listing.rs`, `paint.rs` and `main.rs`.
