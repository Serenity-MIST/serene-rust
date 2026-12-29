//! What a taskbar option is while it has no file in `%APPDATA%`. One list for the bar, which obeys the options, and Settings,
//! which shows and changes them: with a list each, Settings showed what is off by default as on and could not turn it on.

/// The default of the option kept in `file`. A value like it has no file, any other one (0 too) has.
pub fn of(file: &str) -> u32 {
    match file {
        // Serene Shell's own look: no language label, no mod store row, no search or Task View button, and no power buttons
        // on the bar in any style. Start keeps its power buttons, and has the settings gear next to them.
        "serenebar-no-lang.txt" | "serenebar-no-store.txt" | "serenebar-no-bar-hibernate.txt" | "serenebar-no-taskview.txt"
        | "serenebar-no-search.txt" | "serenebar-no-power.txt" | "serenebar-no-gear.txt" => 1,
        _ => 0,
    }
}

#[cfg(test)]
#[test]
fn the_bar_has_no_power_buttons_until_they_are_asked_for() {
    assert_eq!(of("serenebar-no-power.txt"), 1);
    assert_eq!(of("serenebar-no-clock.txt"), 0);
}
