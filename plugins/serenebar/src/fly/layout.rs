//! serenebar flyouts: panel geometry and hit-test rectangle layout.

use super::*;

pub(super) fn rects(k: Kind) -> Vec<(RECT, Act)> {
    let (w, h) = size(k);
    match k {
        Kind::Quick => {
            // 3-column grid of supported tiles; Wi-Fi, Bluetooth and the hotspot have a round "more" button in the corner (found first: act_at searches backwards)
            let mut v = vec![];
            for i in visible_tiles() {
                if let Some(rc) = tile_rect(i) {
                    v.push((rc, Act::Tile(i)));
                }
                v.extend(more_rect(i));
                v.extend(vpn_quit_rect(i));
            }
            let mc = media_card(w);
            let glass = false;
            for j in 0..3u8 {
                let x = mc.right - sc(16 + 40 * (3 - j as i32));
                let inset = sc(10); // round buttons on the glass
                v.push((RECT { left: x, top: mc.top + inset, right: x + sc(36), bottom: mc.bottom - inset }, Act::Media(j)));
            }
            let mut y = sl_top();
            if BRIGHT.get() >= 0 {
                v.push((quick_slider_rect(w, y, false, Act::BrightSlide), Act::BrightSlide));
                y += 44;
            }
            v.push((r(24, y, 60, y + 40), Act::Mute));
            v.push((quick_slider_rect(w, y, false, Act::VolSlide), Act::VolSlide));
            v.push((r(w - 60, y, w - 24, y + 40), Act::Mixer));
            v.push((r(24, y + 44, w - 24, y + 44 + OUTPUT_H), Act::Outputs));
            v.push((r(w - 54, h - 50, w - 14, h - 10), Act::Settings("ms-settings:")));
            v
        }
        Kind::Volume => draw::volume_rects(w, h),
        Kind::Cal => {
            let cm = cal_metrics();
            let cy = cm.clock_h;
            let mut v = vec![
                (rm(CAL_W - 84, cy + 10, CAL_W - 52, cy + 42), Act::CalPrev),
                (rm(CAL_W - 48, cy + 10, CAL_W - 16, cy + 42), Act::CalNext),
                (rm(16, cy + 10, CAL_W - 100, cy + 42), Act::CalToday),
            ];
            let (y, m) = CAL.get();
            // six weeks: the grey days around the month count on from its 1st, before (< 1) and after it (past its last)
            let first = cal_wheel::glide::column((y, m), week_rule().first_day);
            v.extend((1 - first..=42 - first).map(|d| {
                let (col, row) = ((first + d - 1) % 7, (first + d - 1) / 7);
                (rm(18 + 42 * col, cy + 84 + 40 * row, 60 + 42 * col, cy + 120 + 40 * row), Act::CalDay(d))
            }));
            if !cm.show_rem && !cm.show_notifs { return v; }
            let page = calendar_page();
            if cm.show_rem {
                if !REM_PAST.get() { v.push((rem_every(w), Act::RemEvery)); }
                v.push((rem_add(w), Act::RemAdd));
                v.extend((0..page.reminders.0.len()).map(|i| (rem_del(w, i as i32), Act::RemDel(i))));
            }
            if cm.show_notifs {
                if let Some(list) = page.notes.as_ref().filter(|l| !l.is_empty()) {
                    v.push((r(w - 110, cm.note_y + 6, w - 16, cm.note_y + 34), Act::NoteClear));
                    v.extend(note_cards(list, w).flat_map(|(n, rect, x)| [(rect, Act::NoteOpen(n.id)), (x, Act::Note(n.id))]));
                }
            }
            v
        }
        Kind::Wifi => {
            // the password box covers the list: no row under it takes a click
            let portal = wifi_portal_shown();
            let rows = if PASS.with_borrow(|p| p.is_some()) { Vec::new() } else { wifi_rows().0 };
            let mut v: Vec<_> = rows.iter().enumerate().map(|(i, &(t, b))| (r(12, t, w - 12, b), Act::Net(i))).collect();
            NETS.with_borrow(|n| {
                for (i, &(t, b)) in rows.iter().enumerate().filter(|(i, _)| n[*i].connected) {
                    v.push((r(w - 12 - 108, t + 14, w - 24, t + 46), Act::NetOff(i)));
                    if portal {
                        v.push((r(12 + 44, b - 28, w - 24, b - 4), Act::Portal));
                    }
                }
            });
            let hdr = detail_header::detail_header_rects(w, detail_header::wifi_back(), false, wifi_on());
            if let Some([l, t, ri, b]) = hdr.back { v.push((r(l, t, ri, b), Act::WifiBack)); }
            v.push((r(hdr.switch[0], hdr.switch[1], hdr.switch[2], hdr.switch[3]), Act::WifiSwitch));
            if let Some([l, t, ri, b]) = hdr.scan { v.push((r(l, t, ri, b), Act::WifiScan)); }
            v.push((r(12, h - 44, w - 84, h - 8), Act::Settings("ms-settings:network-wifi")));
            v.push((r(w - 80, h - 44, w - 12, h - 8), Act::Settings("ms-settings:network-vpn"))); // #340
            v.extend(ctx_rects()); // last: on top of the rows
            v
        }
        Kind::Bt => {
            let rows = bt_rows().0;
            let mut v = Vec::with_capacity(rows.len() + 4);
            BT_DEVS.with_borrow(|devs| {
                for (i, &(t, b)) in rows.iter().enumerate() {
                    v.push((r(12, t, w - 12, b), Act::BtDev(i)));
                    if devs.get(i).is_some_and(|d| d.connected) {
                        v.push((r(w - 12 - 108, t + 14, w - 24, b - 14), Act::BtOff(i)));
                    }
                }
            });
            let hdr = detail_header::detail_header_rects(w, detail_header::bt_back(), false, BT_ON.get() == Some(true));
            if let Some([l, t, ri, b]) = hdr.back { v.push((r(l, t, ri, b), Act::BtBack)); }
            v.push((r(hdr.switch[0], hdr.switch[1], hdr.switch[2], hdr.switch[3]), Act::BtSwitch));
            if let Some([l, t, ri, b]) = hdr.scan { v.push((r(l, t, ri, b), Act::BtScan)); }
            v.push((r(12, h - 44, w - 12, h - 8), Act::Settings("ms-settings:bluetooth")));
            v
        }
        Kind::Mixer => mixer::mixer_rects(),
        Kind::Menu => {
            let rows = menu_rows().0;
            let mut v = Vec::with_capacity(rows.len() + 2);
            if MHEAD.with_borrow(Option::is_some) {
                if MHEAD_ACT.with_borrow(Option::is_some) { v.push((menu_head_rect(w), Act::MenuHead)); }
                if MBACK.with_borrow(Option::is_some) { v.push((menu_back_rect(w), Act::MenuBack)); }
            }
            // a section caption has no rect: it cannot be clicked or lit
            let m = serene_common::style::MENU_OUTER_MARGIN;
            MITEMS.with_borrow(|m_items| v.extend(rows.iter().enumerate().filter(|(i, _)| !m_items.get(*i).is_some_and(|it| it.head)).map(|(i, &(t, b))| (r(m, t, w - m, b), Act::Menu(i as u8)))));
            // after the rows: the × wins over the row it sits on
            MITEMS.with_borrow(|m| {
                let closable = rows.iter().enumerate().filter(|(i, _)| m.get(*i).is_some_and(|it| it.close));
                v.extend(closable.map(|(i, &(t, b))| (close_box(w, t, b), Act::MenuClose(i as u8))));
            });
            v
        }
        Kind::Tools => crate::tools_keys().iter().enumerate().map(|(i, &key)| (win7::tool_rect(i), Act::Tool(key))).collect(),
        Kind::Start => {
            let mut content_h = None;
            let mut v = {
                let layout = start_layout(w);
                content_h = Some(layout.content_h);
                let mut nodes_v = start_content_rects(w, &layout);
                if !start_letters_active() {
                    nodes_v.extend(layout.rail.iter().enumerate().filter_map(|(i, t)| Some((clip_to_vp(r(t.left, t.top, t.right, t.bottom))?, Act::StartLetter(i)))));
                }
                nodes_v
            };
            v.extend(start_bar::strip(content_h).map(|rc| (rc, Act::StartScroll))); // over the rows, under an open card or menu
            if store_on() {
                v.push((r(20, start_top(), w - 20, start_top() + 52), Act::Store));
            }
            v.extend(power_rects(w, h));
            if show_start_kbd() { v.push((start_kbd_rect(w), Act::Keyboard)); } // inside the search field, at its right end
            if fav_on() {
                let tw = (w - 32) / FAV_N as i32;
                v.extend(favorites().into_iter().enumerate().map(|(j, ai)| {
                    let (c, top) = ((j % FAV_N) as i32, fav_y() + FAV_ROW * (j / FAV_N) as i32);
                    (r(16 + tw * c, top + 2, 16 + tw * (c + 1), top + FAV_H - 8), Act::Fav(ai))
                }));
            }
            if QUERY.with_borrow(|q| q.is_empty()) {
                if let Some((og, _, members)) = open_group_snapshot() {
                    let vis_rows = group_visible_rows(h, members.len());
                    let card = group_card_rect(w, h, members.len());
                    v.push((r(0, 0, w, h), Act::PinGroupBackdrop));
                    v.push((card, Act::PinGroupCard));
                    v.push((group_title_rect(card), Act::PinGroupTitle));
                    for j in 0..members.len() {
                        if let Some(mrc) = group_member_rect(card, j, og.scroll_row, vis_rows) {
                            v.push((mrc, Act::PinGroupMember(j)));
                        }
                    }
                }
            }
            // Win7: the open group card lies over the two columns, so its hit rects come last (act_at searches backwards).
            v
        }
    }
}
/// Slider row hit-test rect in `Kind::Quick` (`glass` = Oxid style) for `a` at logical row top `y`.
pub(super) fn quick_slider_rect(w: i32, y: i32, glass: bool, a: Act) -> RECT {
    if glass { r(QM + 38, y, if a == Act::BrightSlide { w - QM } else { w - QM - 38 }, y + 40) }
    else if a == Act::BrightSlide { r(64, y, w - 24, y + 40) }
    else { r(64, y, w - 64, y + 40) }
}

/// Capsule rectangle of an Oxid slider inside its hit-test row `rc`.
pub(super) fn slider_capsule(k: Kind, rc: RECT) -> RECT {
    if k == Kind::Volume {
        RECT { left: rc.left + sc(4), top: rc.top + sc(7), right: rc.right - sc(SL_PCT_W + 4), bottom: rc.bottom - sc(7) }
    } else {
        RECT { left: rc.left, top: rc.top + sc(5), right: rc.right, bottom: rc.bottom - sc(5) }
    }
}

/// Active thumb-center travel span shared by slider drawing and pointer hit mapping.
pub(super) fn slider_span(k: Kind, mac: bool, rc: RECT) -> crate::slider::Span {
    if mac && k != Kind::Mixer { let c = slider_capsule(k, rc); crate::slider::Span::capsule(c.left, c.top, c.right, c.bottom) }
    else { crate::slider::Span::track(rc.left, rc.right, sc(10), sc(10 + SL_PCT_W)) }
}

pub(super) fn act_at(k: Kind, x: i32, y: i32) -> Option<(RECT, Act)> {
    if k == Kind::Cal { return calendar_hit(x, y); }
    rects(k).into_iter().rev().find(|(r, _)| x >= r.left && x < r.right && y >= r.top && y < r.bottom)
}
