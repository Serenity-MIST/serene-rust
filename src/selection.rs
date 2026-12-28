//! Default component selection for the installer window and `install all`.

pub(crate) const RUST_EXPLORER: &str = "serene-desktop";

pub(crate) fn selected_by_default(name: &str, installed: bool) -> bool {
    let _ = (name, installed);
    true // the parts are made to work together: all of them come unless one is unticked
}

/// Resolve explicit names and "all" in installer table order, regardless of the argument order.
pub(crate) fn install_order<'a, I: Iterator<Item = usize>>(
    names: &[&'a str],
    defaults: impl Fn() -> I,
    find: impl Fn(&str) -> Option<usize>,
) -> Result<Vec<usize>, &'a str> {
    let mut indices = Vec::new();
    for &name in names {
        if name == "all" {
            indices.extend(defaults());
        } else {
            indices.push(find(name).ok_or(name)?);
        }
    }
    indices.sort_unstable();
    indices.dedup();
    Ok(indices)
}

/// What the window's button does with the switches: (to remove, to install). A switch says "I want this installed", so
/// only the difference is touched. `rows` is in install order; removal runs backwards (serene-desktop before serenebar).
pub(crate) fn plan(rows: &[usize], installed: impl Fn(usize) -> bool, wanted: impl Fn(usize) -> bool) -> (Vec<usize>, Vec<usize>) {
    let remove = rows.iter().rev().copied().filter(|&i| installed(i) && !wanted(i)).collect();
    let install = rows.iter().copied().filter(|&i| !installed(i) && wanted(i)).collect();
    (remove, install)
}

/// A switch that drags another along: serene-desktop needs serenebar (on pulls serenebar on, serenebar off pulls serene-desktop off).
pub(crate) fn linked(name: &str, on: bool) -> Option<(&'static str, bool)> {
    match (name, on) {
        (RUST_EXPLORER, true) => Some(("serenebar", true)),
        ("serenebar", false) => Some((RUST_EXPLORER, false)),
        _ => None,
    }
}

/// What the last linked click changed besides itself: (clicked, dragged along, its switch before).
pub(crate) type Dragged = Option<(usize, usize, bool)>;

/// The other switch to set after `i` was clicked, and what to remember. A second click on `i` puts back what the first
/// one dragged along: without it, serenebar off and on again left the Explorer replacement marked for removal.
pub(crate) fn drag(memory: Dragged, i: usize, link: Option<(usize, bool)>, ticked: impl Fn(usize) -> bool) -> (Option<(usize, bool)>, Dragged) {
    match (memory, link) {
        (Some((by, other, was)), _) if by == i => (Some((other, was)), None),
        (_, Some((o, v))) if ticked(o) != v => (Some((o, v)), Some((i, o, ticked(o)))),
        (m, _) => (None, m.filter(|&(_, other, _)| other != i)), // the user decided about the dragged one
    }
}

/// Which installed plugins `update all` refreshes: non-cleanup components only (debloat/purge would re-apply).
pub(crate) fn updatable_all(plugins: impl IntoIterator<Item = (usize, bool, bool, bool)>) -> Vec<usize> {
    plugins.into_iter().filter(|&(_, has_actions, updatable, installed)| has_actions && updatable && installed).map(|(i, ..)| i).collect()
}

/// Whether `update <plugin>` must require `--yes` and print the plugin's warning first.
pub(crate) fn update_needs_yes(updatable: bool) -> bool {
    !updatable
}

#[derive(Debug, Eq, PartialEq)]
pub(crate) enum UpdateAction { Confirm, RefreshPurge, RefreshDebloat, Install }

pub(crate) fn update_action(name: &str, updatable: bool, yes: bool) -> UpdateAction {
    if update_needs_yes(updatable) && !yes { return UpdateAction::Confirm; }
    // These installers invoke --apply. An update may replace the tool but must not run it.
    match name {
        "purge" => UpdateAction::RefreshPurge,
        "debloat" => UpdateAction::RefreshDebloat,
        _ => UpdateAction::Install,
    }
}

/// The tools that replace nothing in Windows: the window installs them without questions.
pub(crate) fn replaces_nothing(name: &str) -> bool {
    matches!(name, "serenedisk" | "serenephotos" | "serene-settings")
}

/// The programs that are made to work together: a fresh install brings them all. Not the clean-up tools.
fn part_of_the_suite(name: &str) -> bool {
    matches!(name, "serene-search" | "serene-tasks" | "serenebar" | "serene-files" | "serene-settings" | "serene-shortcuts") || name == RUST_EXPLORER
}

/// What the window has picked when it opens: what is installed, and on a system without Serene the tools that replace nothing.
pub(crate) fn preselected(name: &str, installed: bool, fresh: bool) -> bool {
    installed || (fresh && (part_of_the_suite(name) || replaces_nothing(name)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn install_order_expands_defaults_and_deduplicates_in_table_order() {
        let plugins = ["serene-search", "serenebar", RUST_EXPLORER, "purge"];
        let defaults = || [0, 1].into_iter();
        let find = |name: &str| plugins.iter().position(|&plugin| plugin == name);
        assert_eq!(install_order(&[RUST_EXPLORER, "all", "serenebar"], defaults, find), Ok(vec![0, 1, 2]));
        assert_eq!(install_order(&["purge", "unknown"], defaults, find), Err("unknown"));
    }

    #[test]
    fn plan_touches_only_the_difference() {
        // 0 installed+wanted, 1 installed+unwanted, 2 new+wanted, 3 new+unwanted, 4 installed+unwanted
        let inst = [true, true, false, false, true];
        let want = [true, false, true, false, false];
        let (rm, add) = plan(&[0, 1, 2, 3, 4], |i| inst[i], |i| want[i]);
        assert_eq!(rm, vec![4, 1]); // backwards
        assert_eq!(add, vec![2]);
    }

    #[test]
    fn explorer_and_serenebar_go_together() {
        assert_eq!(linked(RUST_EXPLORER, true), Some(("serenebar", true)));
        assert_eq!(linked("serenebar", false), Some((RUST_EXPLORER, false)));
        assert_eq!(linked("serenebar", true), None);
    }

    #[test]
    fn a_second_click_puts_the_dragged_switch_back() {
        // 0 = serenebar, 1 = explorer, both on: serenebar off drags explorer off, serenebar on brings it back
        let (set, memory) = drag(None, 0, Some((1, false)), |_| true);
        assert_eq!((set, memory), (Some((1, false)), Some((0, 1, true))));
        assert_eq!(drag(memory, 0, None, |_| false), (Some((1, true)), None));
        // an unrelated click keeps the memory, a click on the dragged one drops it
        assert_eq!(drag(memory, 5, None, |_| false), (None, memory));
        assert_eq!(drag(memory, 1, Some((0, true)), |_| false), (Some((0, true)), Some((1, 0, false))));
        // nothing was dragged: nothing to put back
        assert_eq!(drag(None, 0, Some((1, false)), |_| false), (None, None));
    }

    #[test]
    fn fresh_install_brings_the_whole_suite() {
        assert!(selected_by_default(RUST_EXPLORER, false));
        assert!(selected_by_default("serenebar", false));
        assert!(selected_by_default("serene-search", false));
    }

    #[test]
    fn existing_serene_desktop_is_selected_for_gui_updates() {
        assert!(selected_by_default(RUST_EXPLORER, true));
    }

    #[test]
    fn window_starts_as_the_system_is_and_a_fresh_one_with_harmless_tools() {
        for name in ["debloat", "purge", "future-plugin"] {
            assert!(!preselected(name, false, true), "{name}");
            assert!(preselected(name, true, false), "{name}");
        }
        for name in ["serenedisk", "serenephotos", "serene-settings", "serene-search", "serene-tasks", "serenebar", "serene-files", RUST_EXPLORER] {
            assert!(preselected(name, false, true), "{name}");
            assert!(!preselected(name, false, false), "{name}"); // removed on purpose earlier: not picked again
        }
    }

    #[test]
    fn explicit_cleanup_updates_never_apply_cleanup() {
        use UpdateAction::*;
        for (name, action) in [("purge", RefreshPurge), ("debloat", RefreshDebloat)] {
            assert_eq!(update_action(name, false, false), Confirm);
            assert_eq!(update_action(name, false, true), action);
        }
        assert_eq!(update_action("serenebar", true, false), Install);
        assert_eq!(update_action("extra", false, false), Confirm);
        assert_eq!(update_action("extra", false, true), Install);
    }

    #[test]
    fn update_all_skips_cleanup_extras_and_single_extra_needs_yes() {
        // (index, has_actions, updatable, installed)
        let plugins = [
            (0, true, true, true),    // installed non-cleanup plugin (including serenetools / serene-files) -> updated
            (1, true, true, false),   // not installed -> skipped
            (2, false, true, true),   // stub -> skipped
            (3, true, false, true),   // cleanup (debloat / purge) installed -> skipped by `update all`
        ];
        assert_eq!(updatable_all(plugins), vec![0]);
        assert!(!update_needs_yes(true));
        assert!(update_needs_yes(false));
    }
}
