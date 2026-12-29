//! The displays, colour circles and wallpapers of a page as things the other window draws itself, and clicks on them.
use super::*;
use crate::serenebar_opts::{barmenu_ui, position_ui};
use std::path::PathBuf;

/// One display in the arrangement, in pixels at 100 % from the middle of the drawing.
#[derive(Clone, PartialEq, Debug)]
pub struct Display {
    pub x: f32,
    pub y: f32,
    pub wide: f32,
    pub high: f32,
    pub number: usize,
    pub primary: bool,
    pub chosen: bool,
    pub held: bool,
}

/// A wallpaper in the grid.
#[derive(Clone, PartialEq, Debug)]
pub struct Thumb {
    pub file: Option<PathBuf>,
    pub title: String,
    pub chosen: bool,
    /// The user's own: has a bin. Some(true): it was clicked once, the title asks to click again.
    pub bin: Option<bool>,
}

/// A look of the suite, by the colours a small screen of it is drawn with (0x00BBGGRR).
#[derive(Clone, PartialEq, Debug)]
pub struct Look {
    pub name: &'static str,
    pub chosen: bool,
    pub square: bool,
    pub ground: u32,
    pub text: u32,
    pub dim: u32,
    pub bar: u32,
    pub accent: u32,
}

pub enum Drawn {
    /// One line of looks and how many fit in one.
    Looks(Vec<Look>, usize),
    /// Bottom, top, left, right: the names, and where the taskbar is.
    Positions([&'static str; 4], usize),
    /// Restart, hibernate and shut down in their order; a click on one moves it on.
    Power(&'static str, [&'static str; 3]),
    /// An entry of the taskbar's menu: its name, whether a line is above it, whether there may be one.
    MenuItem(String, bool, bool),
    Displays(Vec<Display>),
    /// Colour (0x00BBGGRR), name, whether the user picked it.
    Circles(Vec<(u32, &'static str, bool)>),
    /// One line of the grid and how many fit in one.
    Thumbs(Vec<Thumb>, usize),
    /// What the desktop shows now, when it last changed, and the screen's width by its height.
    Desktop(Option<PathBuf>, Option<std::time::SystemTime>, f32),
}

/// The width of the drawing in the hidden window at 100 %.
fn wide_of() -> i32 { let (l, r) = col(WIDE, 96); r - l }

/// What the picture that starts at `row` is made of. None: only [`picture`] can show it.
pub fn drawn(row: usize) -> Option<Drawn> {
    APP.with_borrow(|a| Some(match a.pages.get(a.page)?.rows.get(row)? {
        Row::Arrange(0) => {
            let half = wide_of() / 2 - 16;
            Drawn::Displays(displays(&a.layout, a.arr.as_ref().map(|d| (d.idx, d.cur)), display::selected_index(), RECT { left: -half, top: 10 - ROW_H * 2, right: half, bottom: ROW_H * 2 - 10 }))
        }
        Row::Swatches(0) => Drawn::Circles(look::circles().to_vec()),
        Row::Walls(line, 0) => {
            let playing = serene_common::live_wallpaper::Live::load();
            Drawn::Thumbs(line.iter().map(|v| {
                let bin = live::in_own(&v.path).then(|| a.armed.as_deref() == Some(v.path.as_str()));
                Thumb { file: v.preview.clone(), title: if bin == Some(true) { again().into() } else { v.title.clone() }, chosen: live::chosen(&playing, &v.path), bin }
            }).collect(), live::PER_LINE)
        }
        Row::Preview(0) => {
            let (file, when) = backdrop::shown(&serene_common::live_wallpaper::Live::load());
            let (w, h) = unsafe { (GetSystemMetrics(SM_CXSCREEN), GetSystemMetrics(SM_CYSCREEN)) };
            Drawn::Desktop(file, when, w as f32 / h.max(1) as f32)
        }
        Row::Styles(k) if k % 2 == 0 => {
            let from = *k as usize / 2 * look::GALLERY_COLS;
            let now = serene_common::style::bar_style();
            Drawn::Looks(serene_common::style::ALL.iter().skip(from).take(look::GALLERY_COLS).map(|&s| {
                let p = serene_common::style::base_pal(s);
                Look { name: s.title(), chosen: s == now, square: s.square(), ground: p.bg, text: p.text, dim: p.dim, bar: p.active, accent: p.accent }
            }).collect(), look::GALLERY_COLS)
        }
        Row::BarPosition(0) => Drawn::Positions(position_ui::names(), position_ui::current()),
        Row::PowerOrder => Drawn::Power(position_ui::power_title(), position_ui::power_names()),
        Row::BarMenuItem(item, line, first) => Drawn::MenuItem(barmenu_ui::name(*item)?, *line, !*first),
        _ => return None,
    }))
}

fn displays(all: &[display::Mon], held: Option<(usize, (i32, i32))>, chosen: usize, view: RECT) -> Vec<Display> {
    let map = arr_map(all, view);
    all.iter().enumerate().map(|(i, m)| {
        let held = held.filter(|h| h.0 == i);
        let (x, y) = held.map_or((m.x, m.y), |h| h.1);
        let ((l, t), (r, b)) = (map.dev(x, y), map.dev(x + m.w, y + m.h));
        Display { x: l as f32, y: t as f32, wide: (r - l) as f32, high: (b - t) as f32, number: i + 1, primary: m.primary, chosen: i == chosen, held: held.is_some() }
    }).collect()
}

/// The pointer in the arrangement, in the same pixels as [`Display`].
pub fn press_display(row: usize, x: f32, y: f32, event: Mouse) {
    let part = |v: f32, whole: i32| (v / whole as f32 + 0.5).clamp(0.0, 1.0);
    press_picture(row, part(x, wide_of()), part(y, ROW_H * 4), event);
}

fn click(row: usize, x: f32, y: f32) {
    press_picture(row, x, y, Mouse::Down);
    press_picture(row, x, y, Mouse::Up);
}

/// A click on the circle `i` of a row of them.
pub fn press_circle(row: usize, i: usize) { click(row, (i as f32 + 0.5) / look::SWATCHES as f32, 0.3) }

/// A click on the wallpaper `i` of a line, or on its bin.
pub fn press_thumb(row: usize, i: usize, bin: bool) {
    let view = live::tile(0, wide_of(), 0, i, 96);
    let r = if bin { live::trash(view, 96) } else { RECT { bottom: view.bottom + 16, ..view } };
    click(row, (r.left + r.right) as f32 / 2.0 / wide_of() as f32, (r.top + r.bottom) as f32 / 2.0 / (ROW_H * 2) as f32);
}

/// A click on the look `i` of a line of them.
pub fn press_look(row: usize, i: usize) { click(row, (i as f32 + 0.5) / look::GALLERY_COLS as f32, 0.3) }

/// A click on one of the four places of the taskbar.
pub fn press_position(row: usize, i: usize) { click(row, position_ui::middle(i, wide_of()) as f32 / wide_of() as f32, 0.3) }

/// A click on the power button at place `i`.
pub fn press_power(row: usize, i: usize) { click(row, position_ui::pill_middle(i, wide_of()) as f32 / wide_of() as f32, 0.5) }

/// Up, down, a line above, away: the buttons of an entry of the taskbar's menu.
pub fn press_menu_item(row: usize, i: usize) { click(row, barmenu_ui::middle(i, wide_of()) as f32 / wide_of() as f32, 0.5) }

/// A wallpaper's file as a picture of that size; without a file the desktop's colour.
pub fn wallpaper(file: Option<&std::path::Path>, wide: i32, high: i32) -> Option<Picture> { pictures::of_file(file, wide, high) }

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn displays_lie_around_the_middle_and_a_held_one_moves() {
        let mon = |x, primary| display::Mon { x, y: 0, w: 1920, h: 1080, primary };
        let all = [mon(0, true), mon(1920, false)];
        let view = RECT { left: -400, top: -94, right: 400, bottom: 94 };
        let still = displays(&all, None, 1, view);
        assert!((still[0].x + still[1].x + still[1].wide).abs() < 2.0 && (still[0].y * 2.0 + still[0].high).abs() < 2.0);
        assert!(still[0].primary && still[1].chosen && !still[0].chosen && still[1].number == 2);
        let moved = displays(&all, Some((1, (1920, 540))), 1, view);
        assert!(moved[1].held && moved[1].y > still[1].y && moved[0] == still[0]);
    }

    #[test]
    fn a_click_on_a_bin_is_not_one_on_its_picture() {
        let view = live::tile(0, wide_of(), 0, 2, 96);
        let bin = live::trash(view, 96);
        let mid = (view.left + view.right) / 2;
        assert!(mid < bin.left, "the picture's middle is beside its bin");
    }
}
