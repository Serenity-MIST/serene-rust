// Copyright (C) 2026 the Serene Shell authors
// SPDX-License-Identifier: AGPL-3.0-only

//! What Serene Shell's own GPUI programs share, so that they look and behave as one: opening the
//! window, its title bar with the caption buttons, and the list of pages on the left. The colors,
//! sizes, icons and controls are Arke's design system (`arke_ui`).

use arke_ui::{
    assets::{Assets, Icon},
    chrome::{self, ChromeExt as _},
    theme::{self, UiFont as _},
};
use gpui::{
    AnyElement, App, Bounds, ClickEvent, Context, Div, FontWeight, InteractiveElement as _,
    IntoElement, ParentElement as _, QuitMode, Render, SharedString, Stateful,
    StatefulInteractiveElement as _, Styled as _, TitlebarOptions, Window, WindowBounds,
    WindowControlArea, WindowOptions, div, prelude::FluentBuilder as _, px, size, svg,
};

/// Starts GPUI with one window showing `view`; the program ends when the window closes.
pub fn run<V: Render + 'static>(
    title: &'static str,
    app_id: &'static str,
    wide: f32,
    high: f32,
    view: impl FnOnce(&mut Window, &mut Context<V>) -> V + 'static,
) {
    gpui_platform::application()
        .with_assets(Assets)
        .with_quit_mode(QuitMode::LastWindowClosed)
        .run(move |cx: &mut App| {
            theme::set_dark(true);
            arke_ui::text_input::bind_keys(cx);
            let options = WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(Bounds::centered(
                    None,
                    size(px(wide), px(high)),
                    cx,
                ))),
                titlebar: Some(TitlebarOptions {
                    title: Some(title.into()),
                    appears_transparent: true,
                    ..Default::default()
                }),
                window_decorations: Some(chrome::DECORATIONS),
                window_min_size: Some(size(px(640.), px(420.))),
                app_id: Some(app_id.into()),
                ..Default::default()
            };
            let opened = cx.open_window(options, move |window, cx| {
                use gpui::AppContext as _;
                cx.new(|cx| view(window, cx))
            });
            if let Err(err) = opened {
                log::error!("cannot open the window: {err:#}");
                cx.quit();
            }
            cx.activate(true);
        });
}

/// The window's root: font, colors, a column.
pub fn root() -> Div {
    div()
        .size_full()
        .flex()
        .flex_col()
        .ui_font()
        .text_size(theme::fs_13())
        .text_color(theme::text())
        .bg(theme::frame_solid())
}

/// The title bar: the program's name, `middle` (a search box), and Minimize, Maximize, Close.
pub fn title_bar(title: &'static str, middle: impl IntoElement, window: &Window) -> impl IntoElement {
    let maximized = window.is_maximized();
    div()
        .flex_none()
        .h(theme::h_bar())
        .flex()
        .items_center()
        .pr(theme::s_8())
        // Two empty stretches move the window; a drag area around the box would take its clicks.
        .child(
            div()
                .text_size(theme::fs_14())
                .font_weight(FontWeight::SEMIBOLD)
                .flex_1()
                .h_full()
                .pl(theme::s_16())
                .flex()
                .items_center()
                .caption_area(WindowControlArea::Drag)
                .child(title),
        )
        .child(middle)
        .child(div().flex_1().h_full().caption_area(WindowControlArea::Drag))
        .child(
            div()
                .flex_none()
                .flex()
                .gap(theme::s_2())
                .child(caption("min", Icon::WinMin, WindowControlArea::Min))
                .child(caption(
                    "max",
                    if maximized { Icon::WinRestore } else { Icon::WinMax },
                    WindowControlArea::Max,
                ))
                .child(caption("close", Icon::WinClose, WindowControlArea::Close)),
        )
}

fn caption(id: &'static str, icon: Icon, area: WindowControlArea) -> impl IntoElement {
    let close = area == WindowControlArea::Close;
    div()
        .id(id)
        .size(theme::h_ctl())
        .flex()
        .items_center()
        .justify_center()
        .rounded(theme::r_8())
        .hover(move |s| s.bg(if close { theme::danger() } else { theme::wash_strong() }))
        .caption_area(area)
        .child(glyph(icon).text_color(theme::text_muted()))
}

/// An icon at the size beside text, in the color it is given.
pub fn glyph(icon: Icon) -> gpui::Svg {
    svg().path(icon.path()).size(theme::icon()).flex_none()
}

/// One page in the list on the left.
pub fn nav_item(
    id: &'static str,
    icon: Icon,
    label: impl Into<SharedString>,
    on: bool,
    click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> Stateful<Div> {
    div()
        .id(id)
        .h(theme::h_row())
        .px(theme::s_12())
        .flex()
        .items_center()
        .gap(theme::s_12())
        .rounded(theme::r_8())
        .text_color(if on { theme::text() } else { theme::text_muted() })
        .when(on, |d| d.bg(theme::signal_wash()))
        .when(!on, |d| d.hover(|s| s.bg(theme::wash_strong())))
        .child(glyph(icon).text_color(if on { theme::signal() } else { theme::text_muted() }))
        .child(label.into())
        .on_click(click)
}

/// The list of pages, and the page on its sheet of paper.
pub fn pages(nav: impl IntoIterator<Item = AnyElement>, page: impl IntoElement) -> impl IntoElement {
    div()
        .flex_1()
        .min_h_0()
        .flex()
        .child(
            div()
                .flex_none()
                .w(theme::scaled_px(196.))
                .p(theme::s_8())
                .flex()
                .flex_col()
                .gap(theme::s_2())
                .children(nav),
        )
        .child(
            div()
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
                .child(page),
        )
}

/// A number that stands out: a graph's value now.
pub fn figure(text: impl Into<SharedString>) -> Div {
    div()
        .text_size(theme::fs_20())
        .font_weight(FontWeight::SEMIBOLD)
        .child(text.into())
}
