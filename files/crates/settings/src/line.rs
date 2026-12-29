// Copyright (C) 2026 the Serene Shell authors
// SPDX-License-Identifier: AGPL-3.0-only

//! The lines of a page: their cards, and what is at the right of each.

use std::cell::Cell;
use std::rc::Rc;

use arke_ui::{
    assets::Icon,
    components::{IconButton, IconButtonSize, Switch, dropdown_button},
    slider::slider,
    theme,
};
use gpui::{
    AnyElement, Context, Div, InteractiveElement as _, IntoElement, MouseButton,
    ParentElement as _, Stateful, StatefulInteractiveElement as _, Styled as _, Window, canvas,
    div, img, prelude::FluentBuilder as _, px, relative, svg,
};
use serene_settings::front::{self, Control, Lead, Line, Mood, Mouse, Part};

use crate::{panes::glyph, view::Settings};

impl Settings {
    pub(crate) fn lines(&mut self, window: &Window, cx: &mut Context<Self>) -> AnyElement {
        let mut cards: Vec<(Option<String>, Vec<AnyElement>)> = vec![];
        let lines = self.page_lines().to_vec();
        for line in &lines {
            if line.control == Control::Title {
                cards.push((Some(line.label.clone()), vec![]));
                continue;
            }
            if cards.is_empty() {
                cards.push((None, vec![]));
            }
            let made = self.line(line, window, cx);
            if let Some((_, rows)) = cards.last_mut() {
                rows.push(made);
            }
        }
        div()
            .flex()
            .flex_col()
            .gap(theme::s_24())
            .children(cards.into_iter().filter(|(title, rows)| title.is_some() || !rows.is_empty()).map(|(title, rows)| {
                div()
                    .flex()
                    .flex_col()
                    .gap(theme::s_8())
                    .children(title.map(|t| theme::type_card_heading(div()).child(t)))
                    .when(!rows.is_empty(), |d| {
                        d.child(
                            div()
                                .rounded(theme::r_8())
                                .border_1()
                                .border_color(theme::line())
                                .bg(theme::card())
                                .overflow_hidden()
                                .children(rows.into_iter().enumerate().map(|(i, row)| {
                                    div().when(i > 0, |d| d.border_t_1().border_color(theme::line())).child(row)
                                })),
                        )
                    })
            }))
            .into_any_element()
    }

    fn line(&mut self, line: &Line, window: &Window, cx: &mut Context<Self>) -> AnyElement {
        let row = line.row;
        if let Control::Picture { lines } = line.control {
            return self.drawn(row, cx).unwrap_or_else(|| self.picture(row, lines, cx));
        }
        let press = move |part: Part| cx_press(row, part);
        let clicks = match &line.control {
            Control::Button(_) => true,
            _ => line.folds.is_some(),
        };
        let whole = matches!(line.control, Control::List(_) | Control::Switch(Some(_))) && line.folds.is_none();
        let end = self.end(line, window, cx);
        let lead = self.lead(line);
        div()
            .id(("line", row))
            .min_h(theme::scaled_px(if line.detail { 34. } else { 52. }))
            .px(theme::s_16())
            .py(theme::s_6())
            .when(line.detail, |d| d.pl(theme::s_32()))
            .flex()
            .items_center()
            .gap(theme::s_12())
            .when(line.found, |d| d.bg(theme::signal_wash()))
            .when(clicks || whole, |d| d.cursor_pointer().hover(|s| s.bg(theme::wash())))
            .when(clicks, |d| d.on_click(cx.listener(move |_, _, _, cx| Self::act(cx, press(Part::Label)))))
            .when(whole, |d| {
                let list = matches!(line.control, Control::List(_));
                d.on_click(cx.listener(move |this, _, _, cx| {
                    if list { this.open_list(row, cx) } else { Self::act(cx, press(Part::Label)) }
                }))
            })
            .on_mouse_up(MouseButton::Right, cx.listener(move |_, _, _, cx| Self::act(cx, move || front::menu(row))))
            .children(lead)
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .child(div().truncate().when(line.detail, |d| d.text_color(theme::text_muted())).child(line.label.clone()))
                    .when(!line.hint.is_empty(), |d| {
                        d.child(theme::type_detail(div()).text_color(theme::text_subtle()).child(line.hint.clone()))
                    }),
            )
            .child(end)
            .into_any_element()
    }

    fn lead(&self, line: &Line) -> Option<AnyElement> {
        Some(match &line.lead {
            Lead::None => return None,
            Lead::Glyph(mark, on) => glyph(mark).text_color(if *on { theme::signal() } else { theme::text_subtle() }).into_any_element(),
            Lead::Signal(bars, on) => div()
                .flex_none()
                .h(theme::scaled_px(16.))
                .flex()
                .items_end()
                .gap(px(2.))
                .children((0..4u32).map(|i| {
                    let lit = i < *bars;
                    let color = if !lit { theme::wash_strong() } else if *on { theme::signal() } else { theme::text() };
                    div().w(px(3.)).h(theme::scaled_px(4. * (i + 1) as f32)).rounded(px(1.)).bg(color)
                }))
                .into_any_element(),
            Lead::Program(file, index) => {
                let icon = self.icons.get(&(file.clone(), *index)).cloned().flatten();
                div().flex_none().size(theme::scaled_px(20.)).children(icon.map(|i| img(i).size_full())).into_any_element()
            }
        })
    }

    fn end(&mut self, line: &Line, window: &Window, cx: &mut Context<Self>) -> AnyElement {
        let row = line.row;
        let words = |text: &str| div().max_w(relative(0.6)).min_w_0().truncate().text_color(theme::text_muted()).child(text.to_owned());
        let turn = |d: Div, open: bool| {
            d.child(
                svg()
                    .path(Icon::ChevronRight.path())
                    .flex_none()
                    .size(theme::icon_sm())
                    .text_color(theme::text_subtle())
                    .when(open, |s| s.with_transformation(gpui::Transformation::rotate(gpui::radians(std::f32::consts::FRAC_PI_2)))),
            )
        };
        let end = div().flex_none().max_w(relative(0.62)).flex().items_center().justify_end().gap(theme::s_8());
        match &line.control {
            Control::Title | Control::Picture { .. } => end,
            Control::Text(text) => end.child(words(text).max_w_full()),
            Control::State(text, mood) => {
                let color = match mood {
                    Mood::Good => theme::synced(),
                    Mood::Todo => theme::signal(),
                    Mood::Off => theme::text_muted(),
                };
                end.child(words(text).max_w_full().text_color(color))
            }
            Control::Percent(n) => end
                .child(div().w(theme::scaled_px(200.)).h(theme::s_6()).rounded_full().bg(theme::wash_strong()).child(
                    div().h_full().rounded_full().bg(theme::signal()).w(relative(f32::from((*n).min(100)) / 100.)),
                ))
                .child(div().text_color(theme::text_muted()).child(format!("{n}%"))),
            Control::Switch(on) => {
                let view = cx.entity();
                let folds = line.folds;
                let part = if folds.is_some() { Part::End } else { Part::Label };
                let end = if let Some(open) = folds { turn(end, open) } else { end };
                end.child(
                    // Its click isn't the line's too.
                    div().id(("switch", row)).on_click(|_, _, cx| cx.stop_propagation()).child(
                        Switch::new(("on", row), *on == Some(true)).label(line.label.clone()).disabled(on.is_none()).on_toggle(move |_, _, cx| {
                            view.update(cx, |_, cx| Self::act(cx, cx_press(row, part)));
                        }),
                    ),
                )
            }
            Control::List(value) => {
                let open = self.list.as_ref().is_some_and(|l| l.row == row);
                let at = Rc::clone(&self.buttons);
                end.child(
                    div()
                        .relative()
                        .max_w_full()
                        .child(dropdown_button("list", value.clone(), None, open).max_w_full())
                        .when(open, |d| d.child(canvas(move |bounds, _, _| at.set(Some(bounds)), |_, (), _, _| ()).absolute().inset_0())),
                )
            }
            Control::Button(text) => {
                let open = line.folds.unwrap_or(false);
                let end = turn(end.child(words(text).max_w_full()), open);
                if line.bin {
                    end.child(
                        IconButton::new(("bin", row), Icon::Trash, "Remove")
                            .size(IconButtonSize::Small)
                            .quiet()
                            .danger(true)
                            .on_click(cx.listener(move |_, _, _, cx| {
                                cx.stop_propagation();
                                Self::act(cx, cx_press(row, Part::End));
                            })),
                    )
                } else {
                    end
                }
            }
            Control::Slider(level) => {
                let level = self.moved.get(&row).copied().or(*level);
                let held = Rc::clone(self.held.entry(row).or_insert_with(|| Rc::new(Cell::new(false))));
                let view = cx.entity();
                let number = level.map_or_else(|| "—".to_owned(), |v| format!("{:.0}%", v * 100.));
                let _ = window;
                end.child(div().w(theme::scaled_px(44.)).text_right().text_color(theme::text_muted()).child(number)).child(
                    div().w(theme::scaled_px(240.)).when(level.is_none(), |d| d.opacity(0.4)).child(
                        slider(level.unwrap_or(0.), held, Rc::new(move |to, _, cx| {
                            view.update(cx, |this, cx| {
                                if level.is_some() {
                                    this.moved.insert(row, to);
                                    Self::act(cx, move || front::slide(row, to));
                                    cx.notify();
                                }
                            });
                        }))
                        .w_full(),
                    ),
                )
            }
        }
        .into_any_element()
    }

    /// A preview only the older drawing code knows how to draw; its clicks go there too.
    fn picture(&self, row: usize, lines: usize, cx: &Context<Self>) -> AnyElement {
        let bounds = Rc::new(Cell::new(None::<gpui::Bounds<gpui::Pixels>>));
        let send = {
            let bounds = Rc::clone(&bounds);
            move |at: gpui::Point<gpui::Pixels>, event: Mouse, cx: &mut Context<Self>| {
                let Some(b) = bounds.get() else { return };
                let (x, y) = ((at.x - b.origin.x) / b.size.width, (at.y - b.origin.y) / b.size.height);
                Self::act(cx, move || front::press_picture(row, x.clamp(0., 1.), y.clamp(0., 1.), event));
            }
        };
        let (down, moved, up) = (send.clone(), send.clone(), send);
        let body: Stateful<Div> = div()
            .id(("picture", row))
            .relative()
            .w_full()
            .h(theme::scaled_px(52. * lines as f32))
            .cursor_pointer()
            .children(self.picture_of(row).map(|i| img(i).size_full()))
            .child(canvas(move |b, _, _| bounds.set(Some(b)), |_, (), _, _| ()).absolute().inset_0())
            .on_mouse_down(MouseButton::Left, cx.listener(move |_, e: &gpui::MouseDownEvent, _, cx| down(e.position, Mouse::Down, cx)))
            .on_mouse_move(cx.listener(move |_, e: &gpui::MouseMoveEvent, _, cx| {
                if e.pressed_button == Some(MouseButton::Left) {
                    moved(e.position, Mouse::Move, cx);
                }
            }))
            .on_mouse_up(MouseButton::Left, cx.listener(move |_, e: &gpui::MouseUpEvent, _, cx| up(e.position, Mouse::Up, cx)));
        body.into_any_element()
    }
}

fn cx_press(row: usize, part: Part) -> impl FnOnce() + 'static {
    move || front::press(row, part)
}
