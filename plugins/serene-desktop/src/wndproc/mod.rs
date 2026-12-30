#![allow(unsafe_op_in_unsafe_fn)]
use super::*;
mod events;
pub(crate) use events::dispatch_loop_key;

pub(crate) unsafe extern "system" fn proc(h: HWND, m: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    unsafe {
        if m != WM_NULL && m == desktop::shadow::changed_msg() {
            if wp != h as usize { desktop::shadow::sync_desktop(h, ST.with_borrow(|st| st.list), true); }
            return 0;
        }
        if m == WM_SETTINGCHANGE {
            desktop::shadow::sync_desktop(h, ST.with_borrow(|st| st.list), false);
        }
        if m != WM_NULL && m == icons_only::msg() {
            if icons_only::reload() { icons_only::apply(); }
            return 0;
        }
        if m != WM_NULL && m == desk_arrow::msg() {
            if wp != h as usize && desk_arrow::reload() { desk_arrow::apply(h); }
            return 0;
        }
        if m == WM_SETTINGCHANGE && icons_only::reload() { icons_only::apply(); }
        // Explorer can run without serenebar. Desktop labels have a separate Windows font.
        let style_changed = m == serene_common::style::msg()
            || (m == WM_SETTINGCHANGE && (wp == SPI_SETNONCLIENTMETRICS as usize || (wp == SPI_SETICONTITLELOGFONT as usize)));
        let windows_changed = (m == WM_THEMECHANGED || (m == WM_SETTINGCHANGE && wp == 0))
            && serene_common::style::refresh_light();
        if style_changed || windows_changed {
            // the serenebar switched the Serene style or UI font: take it now (the desktop's list keeps its see-through colours)
            if style_changed { serene_common::style::reload(); }
            menu::invalidate();
            ui::dark_mode();
            desk_alpha::clear_label_cache(); fences::refresh_look();
            let list = ST.with_borrow(|st| st.list);
            if !list.is_null() {
                if style_changed {
                    set_desktop_spacing(list);
                    place_desk_list(list);
                }
            }
            redraw_desktop(h);
            return 0;
        }
        if m == serene_common::shortcuts::msg() {
            serene_common::shortcuts::reload();
            return 0;
        }
        match m {
            WM_CREATE => on_create(h),
            WM_DPICHANGED => {
                let old = ui::sc(96) as isize;
                let dpi = (wp & 0xFFFF) as isize;
                if dpi == 0 || dpi == old { return 0; }
                let list = ST.with_borrow(|st| st.list);
                ui::set_dpi(dpi as u32);
                // The desktop spans the virtual screen, independently of the suggested window rectangle.
                apply_icon_size(list);
                place_desk_list(list);
                redraw_desktop(h);
                0
            }
            // the bar came, went or changed size (it sets the work area), or the screen changed: the icon list follows
            WM_SETTINGCHANGE | WM_DISPLAYCHANGE => {
                desk::work_area_changed();
                if m == WM_DISPLAYCHANGE {
                    ui::set_dpi(ui::dpi_default());
                    desk_alpha::clear_label_cache(); // resolution or monitor DPI changed: refresh the font and cached labels
                    apply_icon_size(ST.with_borrow(|st| st.list));
                    reload_wall(); // monitors came, went or changed resolution: each one gets its picture again
                    let (vx, vy, vw, vh) = virt();
                    SetWindowPos(h, HWND_BOTTOM, vx, vy, vw, vh, SWP_NOACTIVATE); // WM_SIZE lays out
                    desk_alpha::invalidate_wallpaper(ST.with_borrow(|st| st.list));
                    redraw_desktop(h);
                } else if wp == SPI_SETDESKWALLPAPER as usize {
                    follow_wallpaper(h);
                } else if wp == SPI_SETWORKAREA as usize {
                    serene_common::style::reload();
                    let list = ST.with_borrow(|st| st.list);
                    if !list.is_null() {
                        set_desktop_spacing(list);
                        place_desk_list(list);
                    }
                }
                0
            }
            WM_SIZE => {
                let list = ST.with_borrow(|st| st.list);
                let (cw, ch) = ((lp & 0xFFFF) as i32, ((lp >> 16) & 0xFFFF) as i32);
                if wp == SIZE_MINIMIZED as usize { ShowWindow(h, SW_SHOWNOACTIVATE); return 0; } // else a lone "serene-desk" title bar (#3423)
                place_desk_list(list);
                desk::size_workerw(cw, ch); desk::check_live(h, list);
                0
            }
            WM_ERASEBKGND if desk::erase(wp as _, h) => 1,
            WM_WINDOWPOSCHANGING => { // the desktop never rises above other windows
                let wp = &mut *(lp as *mut WINDOWPOS);
                wp.hwndInsertAfter = HWND_BOTTOM;
                wp.flags |= SWP_NOACTIVATE;
                0
            }
            WM_DRAWITEM | WM_MEASUREITEM if menu::message(h, m, lp) => 1,
            WM_INITMENUPOPUP => {
                let result = sh::menu_msg(m, wp, lp);
                if menu::themed_shell_active() { menu::init_shell_popup(wp as HMENU); }
                result.unwrap_or_else(|| DefWindowProcW(h, m, wp, lp))
            }
            WM_MENUCHAR => sh::menu_msg(m, wp, lp).filter(|&r| r != 0) // our own popups need it as much as themed Shell rows
                .or_else(|| menu::menu_char(lp as HMENU, wp as u16))
                .unwrap_or_else(|| DefWindowProcW(h, m, wp, lp)),
            WM_DRAWITEM | WM_MEASUREITEM => sh::menu_msg(m, wp, lp)
                .unwrap_or_else(|| DefWindowProcW(h, m, wp, lp)),
            WM_NOTIFY => on_notify(h, lp),
            WM_SETFOCUS => { SetFocus(ST.with_borrow(|st| st.list)); 0 }
            WM_APP => { reload(); 0 }
            WM_RETRY => { retry_rename(h); 0 }
            wm::WM_DROP_TRANSFER => { actions::run_drop(h, wm::DROP_TRANSFER.take(wp)); 0 }
            wm::WM_SHELL_TRANSFER => { actions::finish_shell_transfer(h, wm::SHELL_TRANSFER.take(wp)); 0 }
            WM_JOB => {
                let done = wm::JOB.take(wp);
                if done.invalidate_undo { record_unsupported(); }
                if let Some(undo) = done.undo { record(undo); }
                actions::finish_job_transfer(h, done.err.is_none() && !jobs::last_cancelled());
                reload();
                if let Some(e) = done.err { MessageBoxW(h, w(&e).as_ptr(), w("Serene Files").as_ptr(), MB_ICONWARNING); }
                if let Some(seq) = done.cut { actions::cut_arrived(seq); }
                if let Some((files, open)) = done.taken { actions::taken(h, files, open); }
                actions::drain_queued(h); // a paste that waited for this job
                0
            }
            WM_DESTHUMB => {
                let res = wm::DESTHUMB.take(wp);
                if !icons_only::on() {
                    let list = ST.with_borrow(|st| st.list);
                    desk_thumbs::on_result(list, res);
                }
                0
            }
            wm::WM_OWN_ICONS => {
                desk_alpha::request_render(ST.with_borrow(|st| st.list));
                fences::icons_came();
                0
            }
            WM_CONTEXTMENU => {
                desk::context_menu(h, ST.with_borrow(|st| st.list), lp);
                0
            }
            WM_DESKCHANGED => { SetTimer(h, 8, 300, None); 0 } wm::WM_FENCE_PROBE => { fences::PROBE_DONE.store(true, Relaxed); 0 } // debounce; fence hang probe
            WM_CLIPBOARDUPDATE => { PostMessageW(h, wm::WM_CLIPCUE, 0, 0); 0 }
            wm::WM_CLIPCUE => { clipcue::refresh(); 0 }
            desk::SPAWN_WORKERW => { desk::spawn_workerw(h); 0 }
            WM_TIMER => events::on_timer(h, wp).unwrap_or_else(|| DefWindowProcW(h, m, wp, lp)),
            // Alt+F4 on the desktop or its icon list (Windows passes it up to us) ends up here. Like Explorer's desktop it
            // offers to shut down; DefWindowProcW would destroy the desktop, wallpaper and icons included (#189)
            WM_CLOSE => { power::ask(); 0 }
            WM_DESTROY => { fences::trace("chrome WM_DESTROY (main window destroyed -> quit)"); wm::LISTING.bump(); PostQuitMessage(0); 0 }
            _ => DefWindowProcW(h, m, wp, lp),
        }
    }
}
