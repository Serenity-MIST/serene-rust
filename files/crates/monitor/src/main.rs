// Copyright (C) 2026 the Serene Shell authors
// SPDX-License-Identifier: AGPL-3.0-only

//! Serene Shell's Task Manager: what runs, how busy the computer is, and what starts at sign-in.
//! Drawn by GPUI with the design system of Serene Files.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod sample;
mod system;
mod view;

const TITLE: &str = "Task Manager";

fn main() {
    // Ending other users' and protected programs needs an administrator: the installer made a task
    // that starts this program as one, so nobody is asked. `--here` stays as it is.
    let here = std::env::args().any(|a| a == "--here" || a == "--from-task");
    if !here && !system::elevated() && system::through_task() {
        return;
    }
    if !system::only_one(TITLE) {
        return;
    }
    serene_kit::run(TITLE, "Serene.Tasks", 980., 660., view::Monitor::new);
}
