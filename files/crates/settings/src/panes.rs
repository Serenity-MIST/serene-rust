// Copyright (C) 2026 the Serene Shell authors
// SPDX-License-Identifier: AGPL-3.0-only

//! What stands around the lines of a page: the list of pages, the title, the cards, the bar at the bottom and
//! the open list of values.

use std::rc::Rc;

use arke_ui::{
    assets::Icon,
    components::{Button, ButtonVariant, Dropdown, DropdownOption, IconButton, IconButtonSize, search_frame},
    scrollbar::nested,
    theme,
};
use gpui::{
    AnyElement, Context, Focusable as _, InteractiveElement as _, IntoElement, ParentElement as _,
    StatefulInteractiveElement as _, Styled as _, Window, anchored, deferred, div, point,
    prelude::FluentBuilder as _, px, svg,
};
use serene_settings::front::{self, Bar};

use crate::view::Settings;

/// The font of the pages' glyphs, on every Windows 10 and 11.
const GLYPHS: &str = "Segoe MDL2 Assets";

impl Settings {
    pub(crate) fn nav(&self, cx: &Context<Self>) -> impl IntoElement {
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

    pub(crate) fn head(&self, window: &Window, cx: &Context<Self>) -> impl IntoElement {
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

    pub(crate) fn cards(&self, cx: &Context<Self>) -> AnyElement {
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

    pub(crate) fn bottom(&self, cx: &Context<Self>) -> Option<AnyElement> {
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
    pub(crate) fn popup(&self, cx: &Context<Self>) -> Option<AnyElement> {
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

pub(crate) fn glyph(mark: &'static str) -> gpui::Div {
    div().flex_none().w(theme::scaled_px(20.)).font_family(GLYPHS).text_size(theme::scaled_px(15.)).child(mark)
}

pub(crate) fn magnifier() -> impl IntoElement {
    svg().path(Icon::Search.path()).size(theme::icon_sm()).flex_none().text_color(theme::text_subtle())
}
