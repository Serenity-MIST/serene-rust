//! Files of the owner's phone under those of this computer (`common/src/phone.rs`).
use crate::*;
use serene_common::{phone, t};

/// The action of such a row: `/` or `-` for a folder or a file, then its path on the phone.
pub(crate) const ACT: &str = "phone:";

/// From the list kept on this computer, so while the phone is away, too.
pub(crate) fn rows(q: &str) -> Vec<String> {
    let Some(p) = phone::get() else { return vec![] };
    let on = t!("На телефоне", "On the phone", de: "Auf dem Handy", es: "En el teléfono", fr: "Sur le téléphone", pt: "No celular", uk: "На телефоні", pl: "Na telefonie");
    let away = t!("На телефоне, он сейчас не рядом", "On the phone, which is away", de: "Auf dem Handy, das nicht da ist", es: "En el teléfono, que no está cerca", fr: "Sur le téléphone, qui est absent", pt: "No celular, que está ausente", uk: "На телефоні, він зараз не поруч", pl: "Na telefonie, którego teraz nie ma");
    let on = if p.online { on } else { away };
    phone::search(q).into_iter().take(20).map(|f| row(on, &f)).collect()
}

fn row(on: &str, f: &phone::Found) -> String {
    let folder = f.path.rsplit_once('/').map_or("", |p| p.0).trim_start_matches('/');
    let sub = if folder.is_empty() { on.to_string() } else { format!("{on} · {folder}") };
    quick::row(&f.name, &sub, "\u{E8EA}", &format!("{ACT}{}{}", if f.folder { '/' } else { '-' }, f.path))
}

pub(crate) fn go(at: &str) {
    if let Some(path) = at.get(1..) { phone::show(path, at.starts_with('/')); }
}

#[cfg(test)]
#[test]
fn a_row_says_where_it_is_and_leads_there() {
    let r = row("На телефоне", &phone::Found { name: "a.jpg".into(), path: "/DCIM/Camera/a.jpg".into(), folder: false });
    let (title, sub, .., act) = quick::split(&r).unwrap();
    assert_eq!((title, sub, act), ("a.jpg", "На телефоне · DCIM/Camera", "phone:-/DCIM/Camera/a.jpg"));
}
