// Copyright (C) 2026 the Serene Shell authors
// SPDX-License-Identifier: AGPL-3.0-only

//! The options Serene Shell's Settings changes from its own window: `serene-files.exe --set <name> <value>`. A running Serene
//! Files changes them itself (`api.rs`, `set`); otherwise the settings file is changed.

use std::path::Path;

use serde_json::{Value, json};

use super::Settings;
use super::migrate::SETTINGS_VERSION;
use crate::json_store;

const SWITCHES: [&str; 13] = [
    "show_hidden",
    "show_extensions",
    "show_thumbnails",
    "folder_sizes",
    "show_checkboxes",
    "single_click",
    "double_click_up",
    "archives_as_folders",
    "sidebar_follow",
    "one_tab_per_folder",
    "double_click_closes_tab",
    "confirm_recycle",
    "warn_extension_change",
];
const LISTS: [(&str, &[&str]); 3] = [
    ("folders", &["first", "always_first", "mixed"]),
    ("start_location", &["home_page", "home", "last_folder", "last_session"]),
    ("new_tab", &["go_to_folder", "home"]),
];

/// Whether `value` is one that `name` can have, of the options offered outside.
pub(crate) fn may_set(name: &str, value: &Value) -> bool {
    match value {
        Value::Bool(_) => SWITCHES.contains(&name),
        Value::String(value) => {
            (LISTS.iter()).any(|(list, values)| *list == name && values.contains(&value.as_str()))
        }
        _ => false,
    }
}

impl Settings {
    /// Puts one of those options in; anything else changes nothing.
    pub(crate) fn set_from_outside(&mut self, name: &str, value: Value) {
        if !may_set(name, &value) {
            return;
        }
        let changed = super::file::to_file(self).and_then(|mut file| {
            if let Some(object) = file.as_object_mut() {
                object.insert(name.to_owned(), value);
            }
            super::file::decode(&serde_json::to_vec(&file)?)
        });
        match changed {
            Ok(changed) => *self = changed,
            Err(err) => log::warn!("setting {name} from outside: {err}"),
        }
    }
}

/// The same in the settings file, while no Serene Files runs. A file that can't be read stays as it is.
pub(crate) fn set_in_file(path: &Path, name: &str, value: Value) -> bool {
    let mut file = match json_store::bytes(path) {
        Ok(None) => json!({ "version": SETTINGS_VERSION }),
        Ok(Some(bytes)) => {
            let bytes = bytes.strip_prefix(&[0xEF, 0xBB, 0xBF]).unwrap_or(&bytes);
            match serde_json::from_slice(bytes) {
                Ok(file) => file,
                Err(_) => return false,
            }
        }
        Err(_) => return false,
    };
    let Some(object) = file.as_object_mut().filter(|_| may_set(name, &value)) else {
        return false;
    };
    object.insert(name.to_owned(), value);
    json_store::write(path, &file).is_ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every option is one of `Settings` and takes every value offered for it.
    #[test]
    fn the_options_are_settings() {
        let names = SWITCHES
            .iter()
            .map(|name| (*name, vec![json!(true), json!(false)]))
            .chain(LISTS.iter().map(|(name, values)| (*name, values.iter().map(|v| json!(v)).collect())));
        for (name, values) in names {
            for value in values {
                let mut settings = Settings::default();
                settings.set_from_outside(name, value.clone());
                let file = crate::settings::file::to_file(&settings).unwrap();
                assert_eq!(file.get(name), Some(&value), "{name}");
            }
        }
        let mut settings = Settings::default();
        settings.set_from_outside("folders", json!("nonsense"));
        settings.set_from_outside("version", json!(1));
        assert_eq!(settings, Settings::default());
    }

    #[test]
    fn the_file_keeps_everything_else() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("settings.json");
        assert!(set_in_file(&path, "show_hidden", json!(true)), "the first setting makes the file");
        std::fs::write(&path, "{\"version\": 4, \"ours\": [1], \"folders\": \"first\"}").unwrap();
        assert!(set_in_file(&path, "folders", json!("mixed")));
        assert!(!set_in_file(&path, "ours", json!(true)));
        let file: Value = serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
        assert_eq!(file, json!({"version": 4, "ours": [1], "folders": "mixed"}));
        std::fs::write(&path, "{broken").unwrap();
        assert!(!set_in_file(&path, "folders", json!("mixed")));
        assert_eq!(std::fs::read(&path).unwrap(), b"{broken");
    }
}
