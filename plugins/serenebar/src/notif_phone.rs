//! The phone's messages and calls, as Serene Link hands them over (`common/src/phone.rs`): a card, and a line under the calendar.
use crate::{notif, notif_keep::{self, Origin}, notify_ui::{self, ToastCard, ToastSource, model::DEFAULT_TIMEOUT_MS}, *};
use serene_common::phone::Told;

/// Off the window's thread: whether the user may be disturbed is asked of Windows, which asks us.
pub(crate) fn told(t: Told) {
    if t.gone { return notif_keep::phone_cleared(&t.id); }
    shared::spawn(move || {
        let app = if t.app.is_empty() { t.title.clone() } else { t.app.clone() };
        let line = if t.title.is_empty() || t.title == app { t.text.clone() } else { format!("{}: {}", t.title, t.text) };
        let id = notif_keep::add(app.clone(), line, Origin::Phone { id: t.id, key: t.key, who: t.title.clone() });
        if toast_enabled(opt(Opt::NoToasts)) && notif::welcome() {
            let title = if t.title.is_empty() { app.clone() } else { t.title };
            notify_ui::enqueue(ToastCard::new(ToastSource::TrayBalloon(id), app, title, t.text, clock::short_time_now(), DEFAULT_TIMEOUT_MS));
            unsafe { PostMessageW(BAR.load(Relaxed) as HWND, TOAST, 0, 0) };
        }
    });
}
