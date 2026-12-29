// Copyright (C) 2026 the Serene Shell authors
// SPDX-License-Identifier: AGPL-3.0-only

//! The displays, colour circles and wallpapers of a page.

use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::Arc;
use std::time::SystemTime;

use arke_ui::{
    assets::Icon,
    components::{IconButton, IconButtonSize},
    theme,
};
use gpui::{
    AnyElement, Bounds, Context, InteractiveElement as _, IntoElement, MouseButton, ObjectFit,
    ParentElement as _, Pixels, Point, RenderImage, StatefulInteractiveElement as _, Styled as _,
    StyledImage as _, canvas, div, img, prelude::FluentBuilder as _, px, relative, rgb,
};
use serene_settings::front::{self, Display, Drawn, Look, Mouse, Thumb};

use crate::view::{Settings, image};

/// A wallpaper's file and when it was changed.
type Wall = (Option<PathBuf>, Option<SystemTime>);
pub(crate) type Walls = HashMap<Wall, Arc<RenderImage>>;

/// Height of the arrangement and of the desktop's picture.
const TALL: f32 = 208.;

thread_local! {
    /// The open page's wallpapers: it is read again at every change of a value.
    static READ: RefCell<Walls> = RefCell::default();
}

/// The wallpapers these need, each file read once while its page is open.
pub(crate) fn read_walls<'a>(drawn: impl Iterator<Item = &'a Drawn>, scale: f32) -> Walls {
    let known = READ.with_borrow_mut(std::mem::take);
    let mut walls = Walls::new();
    for part in drawn {
        let (needed, wide, high): (Vec<Wall>, f32, f32) = match part {
            Drawn::Thumbs(line, _) => (line.iter().map(|t| (t.file.clone(), None)).collect(), 208., 72.),
            Drawn::Desktop(file, when, shape) => (vec![(file.clone(), *when)], 176. * shape, 176.),
            _ => continue,
        };
        for wall in needed {
            let picture = known.get(&wall).or_else(|| walls.get(&wall)).cloned().or_else(|| {
                let size = |v: f32| (v * scale).round() as i32;
                front::wallpaper(wall.0.as_deref(), size(wide), size(high)).and_then(image)
            });
            if let Some(picture) = picture {
                walls.insert(wall, picture);
            }
        }
    }
    READ.set(walls.clone());
    walls
}

impl Settings {
    /// None: `front` only has a picture of it.
    pub(crate) fn drawn(&self, row: usize, cx: &Context<Self>) -> Option<AnyElement> {
        Some(match self.page.drawn.get(&row)? {
            Drawn::Displays(all) => displays(row, all, cx),
            Drawn::Circles(all) => circles(row, all, cx),
            Drawn::Thumbs(line, fit) => self.thumbs(row, line, *fit, cx),
            Drawn::Looks(line, fit) => looks(row, line, *fit, cx),
            Drawn::Positions(names, now) => positions(row, names, *now, cx),
            Drawn::Power(title, names) => power(row, title, names, cx),
            Drawn::MenuItem(name, line, may) => menu_item(row, name, *line, *may, cx),
            Drawn::Desktop(file, when, shape) => div()
                .w_full()
                .h(theme::scaled_px(TALL))
                .flex()
                .items_center()
                .justify_center()
                .child(
                    div()
                        .h(theme::scaled_px(176.))
                        .w(theme::scaled_px(176. * shape))
                        .max_w_full()
                        .rounded(theme::r_8())
                        .overflow_hidden()
                        .children(self.wall(file.clone(), *when)),
                )
                .into_any_element(),
        })
    }

    fn wall(&self, file: Option<PathBuf>, when: Option<SystemTime>) -> Option<gpui::Img> {
        let picture = self.page.walls.get(&(file, when))?.clone();
        Some(img(picture).size_full().object_fit(ObjectFit::Cover).rounded(theme::r_8()))
    }

    /// A line of wallpapers.
    fn thumbs(&self, row: usize, line: &[Thumb], fit: usize, cx: &Context<Self>) -> AnyElement {
        let tiles = line.iter().enumerate().map(|(i, thumb)| {
            div()
                .id(("wallpaper", row * 16 + i))
                .w(relative(1. / fit as f32))
                .p(theme::s_6())
                .flex()
                .flex_col()
                .gap(theme::s_4())
                .cursor_pointer()
                .on_click(cx.listener(move |_, _, _, cx| Self::act(cx, move || front::press_thumb(row, i, false))))
                .child(
                    div()
                        .relative()
                        .w_full()
                        .h(theme::scaled_px(76.))
                        .p(px(2.))
                        .rounded(theme::r_8())
                        .border_2()
                        .border_color(if thumb.chosen { theme::signal() } else { gpui::transparent_black().into() })
                        .hover(|s| if thumb.chosen { s } else { s.border_color(theme::line()) })
                        .child(div().size_full().rounded(theme::r_8()).overflow_hidden().bg(theme::wash()).children(self.wall(thumb.file.clone(), None)))
                        .children(thumb.bin.map(|armed| {
                            div().absolute().top(theme::s_6()).right(theme::s_6()).rounded(theme::r_8()).bg(theme::card()).child(
                                IconButton::new(("wallpaper-bin", row * 16 + i), Icon::Trash, "Remove")
                                    .size(IconButtonSize::Small)
                                    .danger(armed)
                                    .on_click(cx.listener(move |_, _, _, cx| {
                                        cx.stop_propagation();
                                        Self::act(cx, move || front::press_thumb(row, i, true));
                                    })),
                            )
                        })),
                )
                .child(
                    theme::type_detail(div())
                        .w_full()
                        .truncate()
                        .text_center()
                        .text_color(if thumb.chosen { theme::text() } else { theme::text_muted() })
                        .child(thumb.title.clone()),
                )
        });
        div().w_full().p(theme::s_6()).flex().children(tiles).into_any_element()
    }
}

/// The user's colours; a ring in the accent around those they picked.
fn circles(row: usize, all: &[(u32, &'static str, bool)], cx: &Context<Settings>) -> AnyElement {
    let circle = |(i, &(color, name, own)): (usize, &(u32, &'static str, bool))| {
        div()
            .id(("color", row * 16 + i))
            .flex_1()
            .min_w_0()
            .py(theme::s_12())
            .flex()
            .flex_col()
            .items_center()
            .gap(theme::s_8())
            .cursor_pointer()
            .hover(|s| s.bg(theme::wash()))
            .on_click(cx.listener(move |_, _, _, cx| Settings::act(cx, move || front::press_circle(row, i))))
            .child(
                div()
                    .size(theme::scaled_px(40.))
                    .p(px(3.))
                    .rounded_full()
                    .border_2()
                    .border_color(if own { theme::signal() } else { theme::line() })
                    .child(div().size_full().rounded_full().border_1().border_color(theme::line()).bg(paint(color))),
            )
            .child(theme::type_detail(div()).max_w_full().truncate().text_color(theme::text_muted()).child(name))
    };
    div().w_full().flex().children(all.iter().enumerate().map(circle)).into_any_element()
}

/// The color of 0x00BBGGRR.
fn paint(color: u32) -> gpui::Rgba {
    let [r, g, b, _] = color.to_le_bytes();
    rgb(u32::from_be_bytes([0, r, g, b]))
}

/// A tile with something drawn on it and its name below; a ring around the chosen one.
fn tile(id: (&'static str, usize), name: &'static str, chosen: bool, inside: gpui::Div) -> gpui::Stateful<gpui::Div> {
    div()
        .id(id)
        .p(theme::s_6())
        .flex()
        .flex_col()
        .gap(theme::s_4())
        .cursor_pointer()
        .child(
            div()
                .w_full()
                .h(theme::scaled_px(76.))
                .p(px(2.))
                .rounded(theme::r_8())
                .border_2()
                .border_color(if chosen { theme::signal() } else { gpui::transparent_black().into() })
                .hover(|s| if chosen { s } else { s.border_color(theme::line()) })
                .child(inside.relative().size_full().overflow_hidden()),
        )
        .child(
            theme::type_detail(div())
                .w_full()
                .truncate()
                .text_center()
                .text_color(if chosen { theme::text() } else { theme::text_muted() })
                .child(name),
        )
}

/// A line of looks: a small screen in the colors of each.
fn looks(row: usize, line: &[Look], fit: usize, cx: &Context<Settings>) -> AnyElement {
    let one = |(i, look): (usize, &Look)| {
        let round = |d: gpui::Div| if look.square { d } else { d.rounded(px(4.)) };
        let bar = |wide: f32, high: f32, color: u32| round(div().w(relative(wide)).h(theme::scaled_px(high)).bg(paint(color)));
        let buttons = [look.accent, look.text, look.dim].map(|c| round(div().size(theme::scaled_px(7.)).bg(paint(c))));
        let screen = round(div())
            .bg(paint(look.ground))
            .p(theme::s_8())
            .flex()
            .flex_col()
            .gap(theme::s_6())
            .child(bar(0.6, 6., look.text))
            .child(bar(0.4, 4., look.dim))
            .child(
                div().absolute().bottom_0().left_0().right_0().h(theme::scaled_px(15.)).bg(paint(look.bar)).flex().items_center().justify_center().gap(theme::s_4()).children(buttons),
            );
        tile(("look", row * 16 + i), look.name, look.chosen, screen)
            .w(relative(1. / fit as f32))
            .on_click(cx.listener(move |_, _, _, cx| Settings::act(cx, move || front::press_look(row, i))))
    };
    div().w_full().p(theme::s_6()).flex().children(line.iter().enumerate().map(one)).into_any_element()
}

/// Where the taskbar goes: below, above, left, right.
fn positions(row: usize, names: &[&'static str; 4], now: usize, cx: &Context<Settings>) -> AnyElement {
    let one = |(i, &name): (usize, &&'static str)| {
        let bar = div().absolute().bg(if i == now { theme::signal() } else { theme::text_muted() });
        let thick = theme::scaled_px(8.);
        let bar = match i {
            0 => bar.bottom_0().left_0().right_0().h(thick),
            1 => bar.top_0().left_0().right_0().h(thick),
            2 => bar.left_0().top_0().bottom_0().w(thick),
            _ => bar.right_0().top_0().bottom_0().w(thick),
        };
        tile(("place", row * 16 + i), name, i == now, div().rounded(theme::r_8()).bg(theme::wash_strong()).child(bar))
            .flex_1()
            .min_w_0()
            .on_click(cx.listener(move |_, _, _, cx| Settings::act(cx, move || front::press_position(row, i))))
    };
    div().w_full().p(theme::s_6()).flex().children(names.iter().enumerate().map(one)).into_any_element()
}

/// The name of a line on the left, its buttons on the right.
fn with_buttons(name: impl IntoElement, buttons: impl IntoIterator<Item = AnyElement>) -> AnyElement {
    div()
        .w_full()
        .px(theme::s_16())
        .py(theme::s_12())
        .flex()
        .items_center()
        .gap(theme::s_8())
        .child(div().flex_1().min_w_0().truncate().child(name))
        .children(buttons)
        .into_any_element()
}

/// The order of the power buttons; a click moves one to the right.
fn power(row: usize, title: &'static str, names: &[&'static str; 3], cx: &Context<Settings>) -> AnyElement {
    let one = |(i, &name): (usize, &&'static str)| {
        div()
            .id(("power", row * 16 + i))
            .px(theme::s_12())
            .py(theme::s_4())
            .rounded(theme::r_8())
            .bg(theme::wash())
            .cursor_pointer()
            .hover(|s| s.bg(theme::wash_strong()))
            .on_click(cx.listener(move |_, _, _, cx| Settings::act(cx, move || front::press_power(row, i))))
            .child(name)
            .into_any_element()
    };
    with_buttons(title, names.iter().enumerate().map(one))
}

/// An entry of the taskbar's menu: up, down, a line above it, away.
fn menu_item(row: usize, name: &str, line: bool, may: bool, cx: &Context<Settings>) -> AnyElement {
    let button = |i: usize, icon: Icon, tip: &'static str| {
        IconButton::new(("menu-item", row * 16 + i), icon, tip)
            .size(IconButtonSize::Small)
            .on_click(cx.listener(move |_, _, _, cx| Settings::act(cx, move || front::press_menu_item(row, i))))
            .into_any_element()
    };
    let buttons = [
        Some(button(0, Icon::ArrowUp, "Up")),
        Some(button(1, Icon::ArrowDown, "Down")),
        may.then(|| button(2, Icon::Divider, "Line above")),
        Some(button(3, Icon::Close, "Hide")),
    ];
    let item = with_buttons(name.to_owned(), buttons.into_iter().flatten());
    div().w_full().when(line, |s| s.border_t_2().border_color(theme::signal())).child(item).into_any_element()
}

/// The displays as they stand; a drag moves one.
fn displays(row: usize, all: &[Display], cx: &Context<Settings>) -> AnyElement {
    let bounds = Rc::new(Cell::new(None::<Bounds<Pixels>>));
    let send = {
        let bounds = Rc::clone(&bounds);
        move |at: Point<Pixels>, event: Mouse, cx: &mut Context<Settings>| {
            let Some(b) = bounds.get() else { return };
            let one = b.size.height / TALL;
            let (x, y) = ((at.x - b.center().x) / one, (at.y - b.center().y) / one);
            Settings::act(cx, move || front::press_display(row, x, y, event));
        }
    };
    let (down, moved, up) = (send.clone(), send.clone(), send);
    let one = |d: &Display| {
        let (ground, ink) = if d.chosen { (theme::signal(), theme::on_signal()) } else { (theme::wash_strong(), theme::text()) };
        div()
            .absolute()
            .left(relative(0.5))
            .top(relative(0.5))
            .ml(theme::scaled_px(d.x + 2.))
            .mt(theme::scaled_px(d.y + 2.))
            .w(theme::scaled_px(d.wide - 4.))
            .h(theme::scaled_px(d.high - 4.))
            .rounded(theme::r_8())
            .border_1()
            .border_color(theme::line())
            .bg(ground)
            .text_color(ink)
            .when(d.held, |s| s.opacity(0.8))
            .flex()
            .items_center()
            .justify_center()
            .child(theme::type_page_title(div()).text_color(ink).child(d.number.to_string()))
            // The primary one has a taskbar.
            .when(d.primary, |s| {
                s.child(div().absolute().bottom(theme::s_6()).left(relative(0.3)).right(relative(0.3)).h(theme::s_4()).rounded_full().bg(ink))
            })
    };
    div()
        .id(("displays", row))
        .relative()
        .w_full()
        .h(theme::scaled_px(TALL))
        .overflow_hidden()
        .cursor_pointer()
        .children(all.iter().map(one))
        .child(canvas(move |b, _, _| bounds.set(Some(b)), |_, (), _, _| ()).absolute().inset_0())
        .on_mouse_down(MouseButton::Left, cx.listener(move |_, e: &gpui::MouseDownEvent, _, cx| down(e.position, Mouse::Down, cx)))
        .on_mouse_move(cx.listener(move |_, e: &gpui::MouseMoveEvent, _, cx| {
            if e.pressed_button == Some(MouseButton::Left) {
                moved(e.position, Mouse::Move, cx);
            }
        }))
        .on_mouse_up(MouseButton::Left, cx.listener(move |_, e: &gpui::MouseUpEvent, _, cx| up(e.position, Mouse::Up, cx)))
        .into_any_element()
}
