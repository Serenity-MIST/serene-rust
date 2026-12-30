//! What is on the bar, and how large its buttons are.

use super::*;

/// Whether the Settings gear shows at the bar's left end.
pub(crate) fn gear_on_bar() -> bool {
    opt(Opt::NoGear) == 0
}

/// Bar button width limits in bar pixels for the bar size: (smallest compact, largest compact, largest labeled).
pub(crate) fn bar_button_limits() -> (i32, i32, i32) {
    let s = i18n::style::bar_size() as usize % 4;
    (sc(16), sc(44 + [-6, 0, 8, -12][s] + spacing_delta()), sc(160 + [-12, 0, 20, -24][s]))
}

/// Gap between the bar's app buttons.
pub(crate) fn bar_gap() -> i32 {
    sc(if side_titles() { 2 } else { 4 })
}

/// Whether app buttons get a label and a wide slot: only with the never-combine option.
pub(crate) fn show_labels() -> bool {
    uncombine() && !vert()
}

/// The width of the show-desktop strip at the bar's right end, in logical px.
pub(crate) fn showdesk_w() -> i32 {
    12
}

/// Effective Search state: `(shown, wide_pill)`.
pub(crate) fn search_state() -> (bool, bool) {
    (opt(Opt::NoSearch) == 0, opt(Opt::SearchPill) != 0)
}

/// Effective Task View button visibility.
pub(crate) fn taskview_shown() -> bool {
    opt(Opt::NoTaskView) == 0
}

/// Effective Mod store banner visibility in Start.
pub(crate) fn store_shown() -> bool {
    opt(Opt::NoStore) == 0
}
