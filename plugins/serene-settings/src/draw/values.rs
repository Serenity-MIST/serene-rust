//! What was read for a page and may be out of date.

use super::*;

/// Something may have changed: the next paint reads the rows' values again.
pub(crate) fn stale() {
    security::stale();
    audio::forget();
}
