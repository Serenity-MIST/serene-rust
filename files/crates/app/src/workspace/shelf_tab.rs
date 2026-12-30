// Copyright (C) 2026 Koimsurai
// SPDX-License-Identifier: AGPL-3.0-only
// Additional terms under section 7 of the license: see NOTICE.

//! The shelf as a tab: one whose pane lists what is on the shelf in place of a folder
//! ([`Explorer::show_shelf_items`](crate::explorer::Explorer::show_shelf_items)). A window has one
//! at a time. It comes back with the session, and folders opened from it open beside it.

use gpui::{App, Context, Window};

use super::{Workspace, home};

impl Workspace {
    /// The tab, and the pane of it, that lists the shelf.
    pub(super) fn shelf_tab(&self, cx: &App) -> Option<(usize, usize)> {
        self.tabs.iter().enumerate().find_map(|(ix, tab)| {
            let pane = tab
                .panes
                .iter()
                .position(|pane| pane.view.read(cx).shows_shelf_itself())?;
            Some((ix, pane))
        })
    }

    /// Goes to the tab that lists the shelf. `false` when there is none.
    pub(super) fn go_to_shelf_tab(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        let Some((tab, pane)) = self.shelf_tab(cx) else {
            return false;
        };
        self.activate_pane(tab, pane, window, cx);
        true
    }

    /// "Open as a tab": lists the shelf in a new tab, or goes to the one that does already.
    pub(super) fn open_shelf_tab(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.go_to_shelf_tab(window, cx) {
            return;
        }
        let at = self.insert_tab(home(), self.end_of_tabs(), true, window, cx);
        if let Some(tab) = self.tabs.get(at) {
            let view = tab.view().clone();
            view.update(cx, crate::explorer::Explorer::show_shelf_items);
        }
    }

    /// The Gallery (`explorer/gallery.rs`) in a tab of its own, or the one there is already.
    pub(super) fn open_gallery_tab(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let there = self.tabs.iter().enumerate().find_map(|(ix, tab)| {
            Some((ix, tab.panes.iter().position(|pane| pane.view.read(cx).shows_gallery())?))
        });
        if let Some((tab, pane)) = there {
            self.activate_pane(tab, pane, window, cx);
            return;
        }
        let at = self.insert_tab(home(), self.end_of_tabs(), true, window, cx);
        if let Some(tab) = self.tabs.get(at) {
            let view = tab.view().clone();
            view.update(cx, crate::explorer::Explorer::show_gallery);
        }
    }

    /// The phone's pictures are others now: a Gallery looks again, the folders above Pictures and Videos are drawn anew.
    pub(super) fn phone_pictures_changed(&self, cx: &mut Context<Self>) {
        for pane in self.tabs.iter().flat_map(|tab| &tab.panes) {
            pane.view.update(cx, |view, cx| {
                view.look_again();
                cx.notify();
            });
        }
    }
}

/// [`Workspace::phone_pictures_changed`] in every window.
#[cfg(windows)]
pub(crate) fn phone_pictures_changed_everywhere(cx: &mut App) {
    for window in cx.windows() {
        if let Some(workspace) = window.downcast::<Workspace>() {
            let _ = workspace.update(cx, |ws, _, cx| ws.phone_pictures_changed(cx));
        }
    }
}
