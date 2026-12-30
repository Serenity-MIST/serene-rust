#![allow(unsafe_op_in_unsafe_fn)]
//! The name box of an icon: what is selected in it, what may be typed, and where it stays.
use super::*;

thread_local! {
    pub(crate) static EDIT_ROW: Cell<isize> = const { Cell::new(-1) }; // row currently being renamed inline
    pub(crate) static EDIT_RECT: Cell<RECT> = const { Cell::new(RECT { left: 0, top: 0, right: 0, bottom: 0 }) }; // clamped rect for the rename EDIT control
}

/// UTF-16 code-unit length of the stem to pre-select on rename (keeps file extensions unselected).
pub(crate) fn stem_utf16_len(name: &str, is_dir: bool) -> usize {
    let name = name.rsplit('\\').next().unwrap_or(name); // a search hit's row holds the whole path, the box only the name
    if is_dir { return name.encode_utf16().count(); }
    match name.rfind('.') {
        Some(dot) if dot > 0 => name[..dot].encode_utf16().count(),
        _ => name.encode_utf16().count(),
    }
}

/// The name to rename `from` to: a shortcut's `.lnk` / `.url` / `.pif` is never shown by Windows, so a typed name
/// without it keeps it; the Shell's rename drops it otherwise and the shortcut no longer opens (#986).
pub(crate) fn keep_link_ext(from: &std::path::Path, new: String) -> String {
    let Some(ext) = from.extension().and_then(|e| e.to_str()).filter(|e| ["lnk", "url", "pif"].iter().any(|x| e.eq_ignore_ascii_case(x))) else { return new };
    if std::path::Path::new(&new).extension().is_some_and(|e| e.eq_ignore_ascii_case(ext)) { new } else { format!("{new}.{ext}") }
}

/// True when `name` cannot be a file name: \ / : * ? " < > | or a control character (a rename to it is refused with an explanation, #683).
pub(crate) fn has_invalid_name_chars(name: &str) -> bool {
    name.chars().any(|c| c.is_control() || matches!(c, '\\' | '/' | ':' | '*' | '?' | '"' | '<' | '>' | '|'))
}

/// Preselect only the name stem of the label being renamed; the list view sets its own selection after
/// LVN_BEGINLABELEDIT returns, so post EM_SETSEL instead of sending it now (#682).
pub(crate) unsafe fn select_rename_stem(edit: HWND, is_dir: bool, name: &str) {
    PostMessageW(edit, EM_SETSEL, 0, stem_utf16_len(name, is_dir) as isize);
}

/// Prevents SysListView32 from shrinking or shifting the rename EDIT control while typing.
pub unsafe fn clamp_rename_pos(lp: LPARAM) {
    if EDIT_ROW.get() < 0 { return; }
    let wp = &mut *(lp as *mut WINDOWPOS);
    if (wp.flags & SWP_HIDEWINDOW) != 0 { return; }
    let r = EDIT_RECT.get();
    wp.x = r.left;
    wp.y = r.top;
    wp.cx = r.right - r.left;
    wp.cy = r.bottom - r.top;
}

pub(crate) fn bad_name_text() -> &'static str { t!("Имя файла не может содержать ни один из следующих символов:\n\\ / : * ? \" < > |", "A file name can't contain any of the following characters:\n\\ / : * ? \" < > |", ar: "لا يمكن أن يحتوي اسم ملف على أي من الأحرف التالية:\n\\ / : * ؟ \" < > |", ja: "ファイル名に次の文字を含めることはできません:\n\\ / : * ? \" < > |", pt: "Um nome de arquivo não pode conter nenhum dos seguintes caracteres:\n\\ / : * ? \" < > |", zh: "文件名不能包含以下任何字符:\n\\ / : * ? \" < > |", es: "Un nombre de archivo no puede contener ninguno de los siguientes caracteres:\n\\ / : * ? \" < > |", de: "Ein Dateiname darf keines der folgenden Zeichen enthalten:\n\\ / : * ? \" < > |", fr: "Un nom de fichier ne peut contenir aucun des caractères suivants :\n\\ / : * ? \" < > |", tr: "Dosya adı aşağıdaki karakterlerden hiçbirini içeremez:\n\\ / : * ? \" < > |", tw: "檔案名稱不能包含以下任何字元:\n\\ / : * ? \" < > |", uk: "Ім'я файлу не може містити жодного з таких символів:\n\\ / : * ? \" < > |", pl: "Nazwa pliku nie może zawierać żadnego z następujących znaków:\n\\ / : * ? \" < > |") }

/// The name box closed.
pub(crate) fn end_rename() { EDIT_ROW.set(-1); }
