// Copyright (C) 2026 the Serene Shell authors
// SPDX-License-Identifier: AGPL-3.0-only

//! Serene Shell's Settings, drawn by GPUI with the design system of Serene Files. What it reads and
//! changes is `plugins/serene-settings`, through its `front` module; here are only the views.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

#[cfg(windows)]
mod drawn;
#[cfg(windows)]
mod keys;
#[cfg(windows)]
mod line;
#[cfg(windows)]
mod panes;
#[cfg(windows)]
mod view;

#[cfg(windows)]
fn main() {
    if serene_settings::front::helper() {
        return;
    }
    let (changed, changes) = flume::unbounded();
    let first = serene_settings::front::start(move |change| {
        let _ = changed.send(change);
    });
    if !first {
        return; // the window that is open already shows the page
    }
    serene_kit::run("Settings", "Serene.Settings", 1010., 690., move |window, cx| {
        view::Settings::new(changes, window, cx)
    });
}

#[cfg(not(windows))]
fn main() {}
