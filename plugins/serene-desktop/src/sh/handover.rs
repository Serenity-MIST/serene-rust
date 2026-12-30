//! Files of a phone or a server that come from Serene Files: it copies them itself, with its own progress. Read from here they would
//! come through Windows' window for it, and both programs would stand still until the end.
use std::{os::windows::ffi::OsStrExt, path::Path};
use windows::{core::*, Win32::{Foundation::*, System::{Com::*, DataExchange::RegisterClipboardFormatW, Memory::{GMEM_MOVEABLE, GlobalAlloc, GlobalLock, GlobalUnlock}}}};

/// `FORMAT` in `files/crates/app/src/suite_handover.rs`.
const FORMAT: PCWSTR = w!("Serene Copy Into");

/// The same for a paste: what Serene Files put on the clipboard goes into `to`.
pub fn paste(to: &Path) -> bool {
    use windows::Win32::System::DataExchange::IsClipboardFormatAvailable;
    if unsafe { IsClipboardFormatAvailable(RegisterClipboardFormatW(FORMAT)) }.is_err() { return false; }
    let files = std::path::PathBuf::from(serene_common::launch::program_files_dir()).join(r"serene-files\serene-files.exe");
    files.is_file() && serene_common::launch::executable_args(&files, &["--set", "paste_into", &to.to_string_lossy()])
}

/// True: they are on their way into `to`, and nothing is left to do.
pub(super) fn to_serene_files(data: &IDataObject, to: &Path) -> bool {
    let format = FORMATETC { cfFormat: unsafe { RegisterClipboardFormatW(FORMAT) } as u16, ptd: std::ptr::null_mut(), dwAspect: DVASPECT_CONTENT.0, lindex: -1, tymed: TYMED_HGLOBAL.0 as u32 };
    if unsafe { data.QueryGetData(&format) } != S_OK { return false; }
    let text: Vec<u16> = to.as_os_str().encode_wide().chain([0]).collect();
    unsafe {
        let Ok(memory) = GlobalAlloc(GMEM_MOVEABLE, text.len() * 2) else { return false };
        let p = GlobalLock(memory) as *mut u16;
        if p.is_null() { let _ = GlobalFree(Some(memory)); return false; }
        std::ptr::copy_nonoverlapping(text.as_ptr(), p, text.len());
        let _ = GlobalUnlock(memory);
        let medium = STGMEDIUM { tymed: TYMED_HGLOBAL.0 as u32, u: STGMEDIUM_0 { hGlobal: memory }, pUnkForRelease: Default::default() };
        // not given away: whether it was taken or not, the memory is ours to free
        let taken = data.SetData(&format, &medium, false).is_ok();
        let _ = GlobalFree(Some(memory));
        taken
    }
}
