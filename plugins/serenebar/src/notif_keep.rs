//! Notifications that nobody else keeps: what a program says through its tray icon, the phone's messages, and those Windows had until
//! their program took them back. They stay under the calendar until the user clears them; not over a restart.

use crate::notif::{LIST, Note};
use crate::notify_ui::model::Teller;
use std::sync::{Mutex, atomic::{AtomicU32, Ordering::Relaxed}};

/// Who is told of a click.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Origin {
    /// Windows had it; its program is opened like that of any other.
    Windows,
    Tray(Teller),
    /// `id`: the phone's name for it. `key`: empty when it cannot be answered.
    Phone { id: String, key: String, who: String },
}

#[derive(Clone)]
struct Kept { note: Note, origin: Origin }

static KEPT: Mutex<Vec<Kept>> = Mutex::new(Vec::new());
/// Windows counts its own from the bottom.
const OURS: u32 = 0x8000_0000;
static NEXT: AtomicU32 = AtomicU32::new(OURS);
const MOST: usize = 100;

/// Never held while `LIST` is asked for: a read of Windows' list holds that one and asks for this.
fn kept() -> std::sync::MutexGuard<'static, Vec<Kept>> { KEPT.lock().unwrap_or_else(|e| e.into_inner()) }

fn now() -> i64 {
    let t = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default();
    (t.as_nanos() / 100) as i64 + 116_444_736_000_000_000
}

/// Windows' list and ours as one, the newest first. `was`: the list shown so far; what is in it and not in Windows' any more was taken
/// back by its program, for the user's own clearing is taken out of `was` at once.
fn merge(windows: Vec<Note>, was: &[Note], kept: &mut Vec<Kept>) -> Vec<Note> {
    let gone = was.iter().filter(|n| n.id < OURS && !windows.iter().any(|w| w.id == n.id) && !kept.iter().any(|k| k.note.id == n.id));
    kept.extend(gone.cloned().collect::<Vec<_>>().into_iter().map(|note| Kept { note, origin: Origin::Windows }));
    // said again, or changed a little: the one Windows has is enough
    kept.retain(|k| !(k.origin == Origin::Windows && windows.iter().any(|w| w.id == k.note.id || w.aumid == k.note.aumid && w.app == k.note.app && w.text == k.note.text)));
    kept.sort_by_key(|k| std::cmp::Reverse(k.note.at));
    kept.truncate(MOST);
    let mut all = windows;
    all.extend(kept.iter().map(|k| k.note.clone()));
    all.sort_by_key(|n| std::cmp::Reverse(n.at)); // stable: Windows' own order among those without a time
    all
}

/// `windows`: None when Windows gives its list to nobody; ours is there all the same.
pub(crate) fn with_ours(windows: Option<Vec<Note>>, was: Option<&[Note]>) -> Option<Vec<Note>> {
    let mut kept = kept();
    match windows {
        Some(w) => Some(merge(w, was.unwrap_or_default(), &mut kept)),
        None if kept.is_empty() => None,
        None => Some(merge(vec![], &[], &mut kept)),
    }
}

/// Keeps one and gives it a number.
pub(crate) fn add(app: String, text: String, origin: Origin) -> u32 {
    let id = NEXT.fetch_add(1, Relaxed).max(OURS);
    let note = Note { id, aumid: String::new(), app, text, at: now() };
    // a phone's message that changed takes the place of itself
    if let Origin::Phone { id: phone, .. } = &origin { phone_cleared(phone); }
    {
        let mut kept = kept();
        kept.insert(0, Kept { note: note.clone(), origin });
        kept.truncate(MOST);
    }
    LIST.lock().unwrap_or_else(|e| e.into_inner()).get_or_insert_default().insert(0, note);
    crate::notif::mark_seen(id); // it pops up by itself, not as a new one of the list
    id
}

/// Seen or cleared on the phone: gone here, too.
pub(crate) fn phone_cleared(phone: &str) {
    let ids: Vec<u32> = kept().iter().filter(|k| matches!(&k.origin, Origin::Phone { id, .. } if id == phone)).map(|k| k.note.id).collect();
    for id in ids { forget(id); }
}

/// Out of our part and out of the list.
pub(crate) fn forget(id: u32) {
    kept().retain(|k| k.note.id != id);
    if let Some(l) = LIST.lock().unwrap_or_else(|e| e.into_inner()).as_mut() { l.retain(|n| n.id != id); }
}

pub(crate) fn forget_all() { kept().clear(); }

/// What a click on it does. None: not one of ours, or one Windows had. Some(false): there is nothing to do with it but read it.
pub(crate) fn open(id: u32) -> Option<bool> {
    let k = kept().iter().find(|k| k.note.id == id).cloned()?;
    Some(match k.origin {
        Origin::Windows => return None,
        Origin::Tray(teller) => unsafe { teller.tell() },
        Origin::Phone { key, .. } if key.is_empty() => false,
        Origin::Phone { key, who, .. } => serene_common::phone::ask(&["--reply", &key, &who, &k.note.text]),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn note(id: u32, text: &str, at: i64) -> Note { Note { id, aumid: "a".into(), app: "App".into(), text: text.into(), at } }
    fn ids(v: &[Note]) -> Vec<u32> { v.iter().map(|n| n.id).collect() }

    #[test]
    fn what_a_program_takes_back_stays() {
        let mut kept = vec![];
        let first = merge(vec![note(2, "two", 20), note(1, "one", 10)], &[], &mut kept);
        assert_eq!((ids(&first), kept.len()), (vec![2, 1], 0));
        let second = merge(vec![note(3, "three", 30)], &first, &mut kept);
        assert_eq!(ids(&second), [3, 2, 1]);
        assert_eq!(ids(&merge(vec![note(3, "three", 30)], &second, &mut kept)), [3, 2, 1], "once");
    }

    #[test]
    fn what_the_user_cleared_does_not_come_back() {
        let mut kept = vec![];
        let mut list = merge(vec![note(2, "two", 20), note(1, "one", 10)], &[], &mut kept);
        list.retain(|n| n.id != 1); // as `dismiss` does before Windows is told
        assert_eq!(ids(&merge(vec![note(2, "two", 20)], &list, &mut kept)), [2]);
    }

    #[test]
    fn one_said_again_is_there_once_and_ours_stand_between_them() {
        let mut kept = vec![Kept { note: note(1, "one", 10), origin: Origin::Windows }, Kept { note: note(OURS + 1, "tray", 25), origin: Origin::Tray(Teller::default()) }];
        assert_eq!(ids(&merge(vec![note(5, "one", 40), note(4, "x", 20)], &[], &mut kept)), [5, OURS + 1, 4]);
        for i in 0..150 { kept.push(Kept { note: note(OURS + 10 + i, "n", 100 + i as i64), origin: Origin::Tray(Teller::default()) }); }
        assert_eq!(merge(vec![], &[], &mut kept).len(), MOST);
    }
}
