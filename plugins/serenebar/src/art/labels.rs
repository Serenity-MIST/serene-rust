//! serenebar: macOS dock app names, hover labels, and clock text.

use super::*;

thread_local! {
    static NAMES: RefCell<HashMap<String, String>> = RefCell::new(HashMap::new()); // exe -> product name
}

/// The product name of an exe ("Google Chrome"), else its file name; cached.
pub(crate) unsafe fn app_name(exe: &str) -> String {
    if let Some(n) = NAMES.with_borrow(|m| m.get(exe).cloned()) {
        return n;
    }
    let stem = || std::path::Path::new(exe).file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
    // the version resource's FileDescription, else its ProductName (`version_strings`)
    let mut name = crate::apps::version_strings(exe).into_iter().next().unwrap_or_default();
    if name.is_empty() {
        name = stem();
    }
    NAMES.with_borrow_mut(|m| m.insert(exe.to_string(), name.clone()));
    name
}

