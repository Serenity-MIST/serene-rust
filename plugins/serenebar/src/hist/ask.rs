//! The search asks for the copied texts here (`clip:`, `serene_common::copied`). Only our own search gets an answer.
use super::*;
use serene_common::copied::{self, Copied};

/// The card of the search has room for about this many.
const MOST: usize = 12;
const SEARCH: &str = "serene-launcher.exe";

pub(super) unsafe fn listen() {
    let (class, inst) = (crate::wide(copied::CLASS), GetModuleHandleW(null()));
    RegisterClassW(&WNDCLASSW { lpfnWndProc: Some(proc), hInstance: inst, lpszClassName: class.as_ptr(), ..zeroed() });
    let me = CreateWindowExW(0, class.as_ptr(), null(), 0, 0, 0, 0, 0, HWND_MESSAGE, null_mut(), inst, null());
    if !me.is_null() { ChangeWindowMessageFilterEx(me, WM_COPYDATA, MSGFLT_ALLOW, null_mut()); } // the taskbar may run with more rights
}

/// The last ones with these words; a picture has none.
fn found(v: &[Entry], words: &str) -> Vec<Copied> {
    let mut hits: Vec<&Entry> = search::visible(v, words).into_iter().map(|i| &v[i]).collect();
    hits.sort_by_key(|e| std::cmp::Reverse(e.order));
    hits.into_iter().filter_map(|e| match &e.content {
        Content::Text(t) => Some(Copied { id: e.order, files: false, text: t.clone() }),
        Content::Files(f) => Some(Copied { id: e.order, files: true, text: f.join(", ") }),
        Content::Image { .. } => None,
    }).take(MOST).collect()
}

unsafe extern "system" fn proc(h: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    if msg != WM_COPYDATA { return DefWindowProcW(h, msg, wp, lp); }
    let asker = wp as HWND;
    // the phone, from Serene Link: this window is the one our programs find the taskbar by
    if let Some(t) = copied::said(lp, serene_common::phone::TOLD) {
        let Some(t) = serene_common::phone::Told::read(&t).filter(|_| copied::is_ours(asker, "serene-link.exe")) else { return 0 };
        crate::notif_phone::told(t);
        return 1;
    }
    if !copied::is_ours(asker, SEARCH) { return 0; }
    if let Some(words) = copied::said(lp, copied::FIND) {
        let answer = HIST.with_borrow(|v| copied::write(&found(v, &words)));
        return copied::say(asker, h, copied::FOUND, &answer) as LRESULT;
    }
    let Some(entry) = copied::said(lp, copied::TAKE).and_then(|id| id.parse().ok()).and_then(|id: u64| HIST.with_borrow(|v| v.iter().find(|e| e.order == id).cloned())) else { return 0 };
    if !clipboard::set_entry(h, &entry) { return 0; }
    HIST.with_borrow_mut(|v| store::push(v, entry.content)); // the newest again
    1
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_last_copy_comes_first_and_pictures_stay_out() {
        let entry = |content, pinned, order| Entry { content, pinned, protected: false, order };
        let v = [
            entry(Content::Text("pinned note".into()), true, 1),
            entry(Content::Image { dib: Packed::new(vec![1; 64]), thumb: vec![], w: 4, h: 4 }, false, 4),
            entry(Content::Files(vec![r"C:\note.txt".into()]), false, 3),
            entry(Content::Text("other".into()), false, 2),
        ];
        let ids = |q: &str| found(&v, q).iter().map(|c| c.id).collect::<Vec<_>>();
        assert_eq!(ids(""), [3, 2, 1]);
        assert_eq!(ids("NOTE"), [3, 1]);
        assert!(ids("nothing").is_empty());
    }
}
