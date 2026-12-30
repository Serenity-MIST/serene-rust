// Copyright (C) 2026 Koimsurai
// SPDX-License-Identifier: AGPL-3.0-only
// Additional terms under section 7 of the license: see NOTICE.

//! The radio group the welcome page's choices sit in (`welcome/page.rs`).

use std::borrow::Cow;
use std::rc::Rc;

use gpui::{AnyElement, App, FocusHandle, div, prelude::*};

use crate::a11y::A11yExt as _;
use crate::keynav::{KeyStop as _, step_around};
use crate::theme;

/// Whether a group has the focus, and whether by keyboard.
pub(in crate::workspace) type Held = (bool, bool);

/// What picking a choice does.
pub(in crate::workspace) type OnPick = Rc<dyn Fn(&mut App)>;

/// Choices of which one is picked, one Tab stop for all; the arrow keys go through them. Each does its own of `picks`.
pub(in crate::workspace) fn radio_group_with(
    id: &'static str,
    label: Cow<'static, str>,
    focus: &FocusHandle,
    picks: Vec<OnPick>,
    selected: Option<usize>,
    tiles: Vec<AnyElement>,
) -> gpui::Stateful<gpui::Div> {
    let count = picks.len();
    div()
        .id(id)
        .a11y(gpui::Role::RadioGroup, label.into_owned())
        .track_focus(focus)
        .key_stop_plain()
        .on_key_down(move |event: &gpui::KeyDownEvent, _, cx| {
            if event.keystroke.modifiers.modified() || count == 0 {
                return;
            }
            let at = selected.unwrap_or(0);
            let to = match event.keystroke.key.as_str() {
                // None picked yet: the first.
                "left" | "up" | "right" | "down" if selected.is_none() => 0,
                "left" | "up" => step_around(Some(at), count, false),
                "right" | "down" => step_around(Some(at), count, true),
                "home" => 0,
                "end" => count - 1,
                _ => return,
            };
            cx.stop_propagation();
            picks[to](cx);
        })
        .flex()
        .flex_wrap()
        .gap(theme::s_8())
        .children(tiles)
}

