// Copyright (C) 2026 the Serene Shell authors
// SPDX-License-Identifier: AGPL-3.0-only

//! The window: the list of pages, the open page and the bar at its bottom.
//!
//! What `front` does can open a Windows dialog or menu, whose messages reach this window while it
//! runs, and reading a page can too. So `front` is only called where GPUI isn't in the middle of
//! something: from a task ([`Settings::act`], [`read`]), never from an event handler or `render`.

use std::cell::Cell;
use std::collections::HashMap;
use std::rc::Rc;
use std::sync::Arc;

use arke_ui::{
    assets::Icon,
    components::{Button, ButtonVariant, Dropdown, DropdownOption, IconButton, IconButtonSize, search_frame},
    scrollbar::{ScrollbarDrag, ScrollbarState, nested},
    text_input::TextInput,
    theme,
};
use gpui::{
    AnyElement, AppContext as _, Bounds, Context, Entity, FocusHandle, Focusable as _,
    InteractiveElement as _, IntoElement, KeyDownEvent, MouseButton, ParentElement as _, Pixels,
    Render, RenderImage, ScrollHandle, SharedString, StatefulInteractiveElement as _, Styled as _,
    Window, anchored, deferred, div, point, prelude::FluentBuilder as _, px, svg,
};
use serene_kit::{root, title_bar};
use serene_settings::front::{self, Bar, Change, Line, Place};

/// The font of the pages' glyphs, on every Windows 10 and 11.
pub(crate) const GLYPHS: &str = "Segoe MDL2 Assets";

/// Everything the page shows, read in one go.
struct Page {
    number: usize,
    title: SharedString,
    inside: bool,
    lines: Vec<Line>,
    cards: Vec<(String, String, &'static str, u32)>,
    bar: Bar,
    filter: bool,
    wants_keys: bool,
    pictures: HashMap<usize, Arc<RenderImage>>,
    dark: bool,
    accent: u32,
}

/// Reads the open page. Not while GPUI is borrowed, see the module's text.
fn read(scale: f32) -> Page {
    let (number, title, inside) = front::page();
    let lines = front::lines();
    let pictures = lines
        .iter()
        .filter(|l| matches!(l.control, front::Control::Picture { .. }))
        .filter_map(|l| Some((l.row, image(front::picture(l.row, scale)?)?)))
        .collect();
    Page {
        number,
        title: title.into(),
        inside,
        cards: front::cards(),
        bar: front::bar_now(),
        filter: front::filter().is_some(),
        wants_keys: front::wants_keys(),
        pictures,
        dark: front::dark(),
        accent: front::accent(),
        lines,
    }
}

/// Pixels as GPUI draws them (BGRA, like Windows').
pub(crate) fn image(picture: front::Picture) -> Option<Arc<RenderImage>> {
    let pixels = image::RgbaImage::from_raw(picture.wide, picture.high, picture.bgra)?;
    Some(Arc::new(RenderImage::new(vec![image::Frame::new(pixels)])))
}

/// An open list of values, below or above its button.
pub(crate) struct List {
    pub(crate) row: usize,
    values: Vec<String>,
    now: Option<usize>,
    at: usize,
}

pub(crate) struct Settings {
    page: Page,
    places: Vec<Place>,
    searched: String,
    search: Entity<TextInput>,
    filter: Entity<TextInput>,
    answer: Entity<TextInput>,
    /// What the field at the bottom was last set up for.
    asked: Option<String>,
    pub(crate) list: Option<List>,
    /// Where the button of each list is.
    pub(crate) buttons: Rc<Cell<Option<Bounds<Pixels>>>>,
    pub(crate) icons: HashMap<(String, i32), Option<Arc<RenderImage>>>,
    /// Each slider's own "is being dragged".
    pub(crate) held: HashMap<usize, Rc<Cell<bool>>>,
    /// Where a held slider was moved to, until the page is read again.
    pub(crate) moved: HashMap<usize, f32>,
    pub(crate) focus: FocusHandle,
    nav_scroll: ScrollHandle,
    nav_drag: ScrollbarDrag,
    scroll: ScrollHandle,
    drag: ScrollbarDrag,
    scale: Rc<Cell<f32>>,
}

impl Settings {
    pub(crate) fn new(changes: flume::Receiver<Change>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let search = cx.new(|cx| TextInput::new("Search settings", cx));
        let filter = cx.new(|cx| TextInput::new("Search programs", cx));
        let answer = cx.new(|cx| TextInput::new("", cx));
        cx.observe(&search, |this, _, cx| this.look_for(cx)).detach();
        cx.observe(&filter, |this, field, cx| {
            let text = field.read(cx).text().to_owned();
            if this.page.filter {
                Self::act(cx, move || front::set_filter(&text));
            }
        })
        .detach();
        let scale = Rc::new(Cell::new(window.scale_factor()));
        let page = read(scale.get());
        let places = front::places("");
        let at = Rc::clone(&scale);
        cx.spawn_in(window, async move |this, cx| {
            while let Ok(first) = changes.recv_async().await {
                // Many come at once: one read answers all.
                let mut front = first == Change::Front;
                while let Ok(more) = changes.try_recv() {
                    front |= more == Change::Front;
                }
                let page = read(at.get());
                let shown = this.update_in(cx, |this, window, cx| {
                    this.take(page, window, cx);
                    if front {
                        window.activate_window();
                    }
                });
                if shown.is_err() {
                    break;
                }
            }
        })
        .detach();
        let focus = cx.focus_handle();
        focus.focus(window, cx);
        let mut this = Self {
            page,
            places,
            searched: String::new(),
            search,
            filter,
            answer,
            asked: None,
            list: None,
            buttons: Rc::default(),
            icons: HashMap::new(),
            held: HashMap::new(),
            moved: HashMap::new(),
            focus,
            nav_scroll: ScrollHandle::new(),
            nav_drag: Rc::new(ScrollbarState::default()),
            scroll: ScrollHandle::new(),
            drag: Rc::new(ScrollbarState::default()),
            scale,
        };
        this.look();
        this.read_icons(cx);
        this
    }

    /// Runs `job` of `front` as soon as GPUI is done with what it is doing.
    pub(crate) fn act(cx: &mut Context<Self>, job: impl FnOnce() + 'static) {
        cx.spawn(async move |_, _| job()).detach();
    }

    /// White or black, and the accent of the suite.
    fn look(&self) {
        theme::set_dark(self.page.dark);
        let [r, g, b, _] = self.page.accent.to_le_bytes();
        theme::set_accent(Some(u32::from_be_bytes([0, r, g, b])));
    }

    fn take(&mut self, page: Page, window: &mut Window, cx: &mut Context<Self>) {
        let other = page.number != self.page.number || page.inside != self.page.inside || page.title != self.page.title;
        let old = std::mem::replace(&mut self.page, page);
        for picture in old.pictures.into_values() {
            cx.drop_image(picture, Some(window));
        }
        if other {
            // The list of pages shows the open one.
            let sections = |i: usize| self.places.iter().take(i + 1).filter(|p| p.section.is_some()).count();
            if let Some(i) = self.places.iter().position(|p| p.path.is_empty() && p.page == self.page.number) {
                self.nav_scroll.scroll_to_item(i + sections(i));
            }
            self.list = None;
            self.scroll.set_offset(point(px(0.), px(0.)));
            if self.page.filter {
                self.filter.update(cx, |field, cx| field.set_text("", cx));
            }
        }
        if !self.held.values().any(|h| h.get()) {
            self.moved.clear();
        }
        if let Bar::Asks { label, text, secret, .. } = &self.page.bar {
            if self.asked.as_ref() != Some(label) {
                self.asked = Some(label.clone());
                let (text, secret) = (text.clone(), *secret);
                self.answer.update(cx, |field, cx| {
                    field.set_masked(secret, cx);
                    field.set_text(text, cx);
                    field.select_all_text(cx);
                });
                self.answer.focus_handle(cx).focus(window, cx);
            }
        } else if self.asked.take().is_some() || self.page.wants_keys {
            self.focus.focus(window, cx);
        }
        self.look();
        self.read_icons(cx);
        cx.notify();
        window.refresh();
    }

    /// The programs' icons, read once each and away from the window.
    fn read_icons(&mut self, cx: &mut Context<Self>) {
        let mut new = vec![];
        for line in &self.page.lines {
            if let front::Lead::Program(file, index) = &line.lead {
                let key = (file.clone(), *index);
                if !self.icons.contains_key(&key) {
                    self.icons.insert(key.clone(), None);
                    new.push(key);
                }
            }
        }
        if new.is_empty() {
            return;
        }
        let size = (20. * self.scale.get()).round() as i32;
        cx.spawn(async move |this, cx| {
            for some in new.chunks(24).map(<[_]>::to_vec) {
                let read = cx
                    .background_spawn(async move {
                        some.into_iter()
                            .map(|(file, index)| (front::program_picture(&file, index, size).and_then(image), (file, index)))
                            .collect::<Vec<_>>()
                    })
                    .await;
                let more = this.update(cx, |this, cx| {
                    this.icons.extend(read.into_iter().map(|(picture, key)| (key, picture)));
                    cx.notify();
                });
                if more.is_err() {
                    return;
                }
            }
        })
        .detach();
    }

    fn look_for(&mut self, cx: &mut Context<Self>) {
        let text = self.search.read(cx).text().to_owned();
        if text == self.searched {
            return;
        }
        self.searched.clone_from(&text);
        cx.spawn(async move |this, cx| {
            let places = front::places(&text);
            let _ = this.update(cx, |this, cx| {
                if this.searched == text {
                    this.places = places;
                    cx.notify();
                }
            });
        })
        .detach();
    }

    fn go(&mut self, i: usize, window: &mut Window, cx: &mut Context<Self>) {
        self.focus.focus(window, cx);
        self.list = None;
        // The list is read again: a place is used up by going there.
        let text = self.searched.clone();
        cx.spawn(async move |this, cx| {
            let place = front::places(&text).into_iter().nth(i);
            if let Some(place) = place {
                front::go(&place);
            }
            let _ = this.update(cx, |_, cx| cx.notify());
        })
        .detach();
    }

    pub(crate) fn open_list(&mut self, row: usize, cx: &mut Context<Self>) {
        if self.list.take().is_some_and(|l| l.row == row) {
            return cx.notify();
        }
        cx.spawn(async move |this, cx| {
            let Some((values, now)) = front::choices(row) else { return };
            let _ = this.update(cx, |this, cx| {
                this.list = Some(List { row, values, now, at: now.unwrap_or(0) });
                cx.notify();
            });
        })
        .detach();
    }

    fn choose(&mut self, i: usize, cx: &mut Context<Self>) {
        let Some(list) = self.list.take() else { return };
        Self::act(cx, move || front::choose(list.row, i));
        cx.notify();
    }

    fn answered(&mut self, yes: bool, cx: &mut Context<Self>) {
        let text = yes.then(|| self.answer.read(cx).text().to_owned());
        // Asked again (wrong, or the next step): the field is set up anew.
        self.asked = None;
        Self::act(cx, move || front::answer(text.as_deref()));
    }

    fn key(&mut self, event: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        let key = event.keystroke.key.as_str();
        let control = event.keystroke.modifiers.control;
        if self.page.wants_keys {
            if let Some(vk) = virtual_key(key) {
                Self::act(cx, move || front::key(vk));
                cx.stop_propagation();
            }
            return;
        }
        if let Some(list) = &mut self.list {
            match key {
                "up" => list.at = list.at.saturating_sub(1),
                "down" => list.at = (list.at + 1).min(list.values.len().saturating_sub(1)),
                "enter" => {
                    let i = list.at;
                    self.choose(i, cx);
                }
                "escape" => self.list = None,
                _ => return,
            }
            cx.notify();
            return cx.stop_propagation();
        }
        match (key, &self.page.bar) {
            ("enter", Bar::Confirm { .. }) => Self::act(cx, || front::confirm(true)),
            ("escape", Bar::Confirm { .. }) => Self::act(cx, || front::confirm(false)),
            ("enter", Bar::Asks { .. }) => self.answered(true, cx),
            ("escape", Bar::Asks { .. }) => self.answered(false, cx),
            ("escape", _) if !self.searched.is_empty() => {
                self.search.update(cx, |field, cx| field.set_text("", cx));
                self.focus.focus(window, cx);
            }
            ("escape" | "backspace", _) if self.page.inside && self.focus.is_focused(window) => Self::act(cx, || _ = front::back()),
            ("k" | "f", _) if control => self.search.focus_handle(cx).focus(window, cx),
            _ => return,
        }
        cx.stop_propagation();
    }

    fn nav(&self, cx: &Context<Self>) -> impl IntoElement {
        let found = !self.searched.is_empty();
        let entries = self.places.iter().enumerate().flat_map(|(i, place)| {
            let on = !found && place.page == self.page.number;
            let row = div()
                .id(("place", i))
                .flex_none()
                .min_h(theme::h_row())
                .px(theme::s_12())
                .when(found, |d| d.py(theme::s_6()))
                .flex()
                .items_center()
                .gap(theme::s_12())
                .rounded(theme::r_8())
                .cursor_pointer()
                .text_color(if on || found { theme::text() } else { theme::text_muted() })
                .when(on, |d| d.bg(theme::signal_wash()))
                .when(!on, |d| d.hover(|s| s.bg(theme::wash_strong())))
                .child(glyph(place.glyph).text_color(if on { theme::signal() } else { theme::text_muted() }))
                .child(
                    div()
                        .min_w_0()
                        .child(div().truncate().child(place.title.clone()))
                        .when(!place.path.is_empty(), |d| {
                            d.child(theme::type_detail(div()).truncate().text_color(theme::text_subtle()).child(place.path.clone()))
                        }),
                )
                .on_click(cx.listener(move |this, _, window, cx| this.go(i, window, cx)));
            let section = place.section.map(|name| {
                theme::type_nav_group(div())
                    .px(theme::s_12())
                    .pt(theme::s_8())
                    .pb(theme::s_2())
                    .text_color(theme::text_subtle())
                    .child(name)
                    .into_any_element()
            });
            section.into_iter().chain([row.into_any_element()])
        });
        let list = div()
            .id("places")
            .size_full()
            .overflow_y_scroll()
            .track_scroll(&self.nav_scroll)
            .p(theme::s_8())
            .flex()
            .flex_col()
            .gap(theme::s_2())
            .children(entries)
            .when(self.places.is_empty(), |d| {
                d.child(div().p(theme::s_12()).text_color(theme::text_subtle()).child("Nothing found"))
            });
        nested(list, &self.nav_scroll, Rc::clone(&self.nav_drag)).flex_none().w(theme::scaled_px(228.)).h_full()
    }

    fn head(&self, window: &Window, cx: &Context<Self>) -> impl IntoElement {
        div()
            .flex_none()
            .w_full()
            .max_w(theme::scaled_px(860.))
            .mx_auto()
            .px(theme::s_24())
            .pt(theme::s_24())
            .pb(theme::s_12())
            .flex()
            .items_center()
            .gap(theme::s_8())
            .when(self.page.inside, |d| {
                d.child(
                    IconButton::new("back", Icon::ArrowLeft, "Back")
                        .size(IconButtonSize::Small)
                        .on_click(cx.listener(|_, _, _, cx| Self::act(cx, || _ = front::back()))),
                )
            })
            .child(theme::type_page_title(div()).flex_1().min_w_0().truncate().child(self.page.title.clone()))
            .when(self.page.filter, |d| {
                let field = self.filter.read(cx);
                d.child(
                    search_frame(self.filter.focus_handle(cx).is_focused(window), !field.text().is_empty())
                        .w(theme::scaled_px(220.))
                        .child(magnifier())
                        .child(div().flex_1().min_w_0().child(self.filter.clone())),
                )
            })
    }

    fn cards(&self, cx: &Context<Self>) -> AnyElement {
        div()
            .grid()
            .grid_cols(2)
            .gap(theme::s_12())
            .children(self.page.cards.iter().enumerate().map(|(i, (title, text, mark, color))| {
                let [r, g, b, _] = color.to_le_bytes();
                // Green and amber say something, the other colors are only decoration.
                let state = matches!(*mark, "\u{E73E}" | "\u{E7BA}");
                let color = if state { gpui::rgb(u32::from_be_bytes([0, r, g, b])) } else { theme::text_muted() };
                div()
                    .id(("card", i))
                    .p(theme::s_16())
                    .flex()
                    .gap(theme::s_12())
                    .rounded(theme::r_8())
                    .border_1()
                    .border_color(theme::line())
                    .bg(theme::card())
                    .cursor_pointer()
                    .hover(|s| s.border_color(theme::line_strong()))
                    .child(glyph(mark).text_color(color))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .child(theme::type_card_heading(div()).truncate().child(title.clone()))
                            .child(theme::type_detail(div()).text_color(theme::text_subtle()).child(text.clone())),
                    )
                    .on_click(cx.listener(move |_, _, _, cx| Self::act(cx, move || front::press_card(i))))
            }))
            .into_any_element()
    }

    fn bottom(&self, cx: &Context<Self>) -> Option<AnyElement> {
        let sheet = || {
            div()
                .absolute()
                .bottom(theme::s_16())
                .left(theme::s_24())
                .right(theme::s_24())
                .occlude()
                .px(theme::s_16())
                .py(theme::s_12())
                .flex()
                .items_center()
                .gap(theme::s_12())
                .rounded(theme::r_8())
                .border_1()
                .border_color(theme::line_strong())
                .bg(theme::overlay())
                .shadow(theme::elev_menu())
        };
        let text = |text: String| div().flex_1().min_w_0().child(text);
        Some(match &self.page.bar {
            Bar::None => return None,
            Bar::Says(what) => sheet().child(text(what.clone())).into_any_element(),
            Bar::Confirm { seconds } => sheet()
                .child(text(format!("Keep this display setting? It goes back by itself in {seconds} s")))
                .child(Button::new("keep", "Keep").variant(ButtonVariant::Primary).on_click(cx.listener(|_, _, _, cx| Self::act(cx, || front::confirm(true)))))
                .child(Button::new("undo", "Go back").on_click(cx.listener(|_, _, _, cx| Self::act(cx, || front::confirm(false)))))
                .into_any_element(),
            Bar::Asks { label, wrong, .. } => sheet()
                .child(text(wrong.clone().unwrap_or_else(|| label.clone())).when(wrong.is_some(), |d| d.text_color(theme::danger())))
                .child(
                    search_frame(true, true)
                        .w(theme::scaled_px(260.))
                        .child(div().flex_1().min_w_0().child(self.answer.clone())),
                )
                .child(Button::new("ok", "OK").variant(ButtonVariant::Primary).on_click(cx.listener(|this, _, _, cx| this.answered(true, cx))))
                .child(Button::new("cancel", "Cancel").on_click(cx.listener(|this, _, _, cx| this.answered(false, cx))))
                .into_any_element(),
        })
    }

    /// The open list of values, over everything else.
    fn popup(&self, cx: &Context<Self>) -> Option<AnyElement> {
        let list = self.list.as_ref()?;
        let button = self.buttons.get()?;
        let options = list.values.iter().enumerate().map(|(i, value)| {
            DropdownOption::new(("value", i), value.clone())
                .selected(list.now == Some(i))
                .highlighted(list.at == i)
                .on_click(cx.listener(move |this, _, _, cx| this.choose(i, cx)))
        });
        let menu = Dropdown::new("values", list.values.len())
            .scrolls(true)
            .into_div()
            .min_w(button.size.width)
            .occlude()
            .children(options)
            .on_mouse_down_out(cx.listener(|this, _, _, cx| {
                this.list = None;
                cx.notify();
            }));
        Some(
            deferred(
                anchored()
                    .position(point(button.origin.x, button.bottom() + theme::s_4()))
                    .snap_to_window_with_margin(px(8.))
                    .child(menu),
            )
            .with_priority(1)
            .into_any_element(),
        )
    }
}

impl Render for Settings {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.scale.set(window.scale_factor());
        let typed = !self.search.read(cx).text().is_empty();
        let search = search_frame(self.search.focus_handle(cx).is_focused(window), typed)
            .w(theme::scaled_px(320.))
            .child(magnifier())
            .child(div().flex_1().min_w_0().child(self.search.clone()));
        let body = if self.page.cards.is_empty() { self.lines(window, cx) } else { self.cards(cx) };
        let content = div()
            .id("page")
            .size_full()
            .overflow_y_scroll()
            .track_scroll(&self.scroll)
            .child(
                div()
                    .w_full()
                    .max_w(theme::scaled_px(860.))
                    .mx_auto()
                    .px(theme::s_24())
                    // Room for the bar at the bottom.
                    .pb(theme::scaled_px(88.))
                    .child(body),
            );
        root()
            .track_focus(&self.focus)
            .on_key_down(cx.listener(Self::key))
            .child(title_bar("Settings", search, window))
            .child(
                div().flex_1().min_h_0().flex().child(self.nav(cx)).child(
                    div()
                        .relative()
                        .flex_1()
                        .min_w_0()
                        .mr(theme::s_8())
                        .mb(theme::s_8())
                        .rounded(theme::r_paper())
                        .border_1()
                        .border_color(theme::line())
                        .bg(theme::surface())
                        .overflow_hidden()
                        .flex()
                        .flex_col()
                        .child(self.head(window, cx))
                        .child(nested(content, &self.scroll, Rc::clone(&self.drag)).flex_1().min_h_0())
                        .children(self.bottom(cx)),
                ),
            )
            .children(self.popup(cx))
            .on_mouse_down(MouseButton::Navigate(gpui::NavigationDirection::Back), cx.listener(|_, _, _, cx| Self::act(cx, || _ = front::back())))
    }
}

impl Settings {
    pub(crate) fn page_lines(&self) -> &[Line] {
        &self.page.lines
    }
    pub(crate) fn picture_of(&self, row: usize) -> Option<Arc<RenderImage>> {
        self.page.pictures.get(&row).cloned()
    }
}

pub(crate) fn glyph(mark: &'static str) -> gpui::Div {
    div().flex_none().w(theme::scaled_px(20.)).font_family(GLYPHS).text_size(theme::scaled_px(15.)).child(mark)
}

fn magnifier() -> impl IntoElement {
    svg().path(Icon::Search.path()).size(theme::icon_sm()).flex_none().text_color(theme::text_subtle())
}

/// Windows' code of a key as GPUI names it.
fn virtual_key(key: &str) -> Option<u32> {
    let named = [
        ("escape", 0x1B), ("enter", 0x0D), ("space", 0x20), ("tab", 0x09), ("backspace", 0x08), ("delete", 0x2E), ("insert", 0x2D),
        ("home", 0x24), ("end", 0x23), ("pageup", 0x21), ("pagedown", 0x22), ("left", 0x25), ("up", 0x26), ("right", 0x27), ("down", 0x28),
        (";", 0xBA), ("=", 0xBB), (",", 0xBC), ("-", 0xBD), (".", 0xBE), ("/", 0xBF), ("`", 0xC0), ("[", 0xDB), ("\\", 0xDC), ("]", 0xDD), ("'", 0xDE),
    ];
    if let Some((_, code)) = named.iter().find(|(name, _)| *name == key) {
        return Some(*code);
    }
    if let Some(n) = key.strip_prefix('f').and_then(|n| n.parse::<u32>().ok()).filter(|n| (1..=24).contains(n)) {
        return Some(0x6F + n);
    }
    let mut chars = key.chars();
    match (chars.next(), chars.next()) {
        (Some(c), None) if c.is_ascii_alphanumeric() => Some(u32::from(c.to_ascii_uppercase())),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keys_have_windows_codes() {
        assert_eq!(virtual_key("a"), Some(0x41));
        assert_eq!(virtual_key("7"), Some(0x37));
        assert_eq!(virtual_key("f12"), Some(0x7B));
        assert_eq!(virtual_key("f"), Some(0x46));
        assert_eq!(virtual_key("space"), Some(0x20));
        assert_eq!(virtual_key("control"), None, "a modifier alone");
    }
}
