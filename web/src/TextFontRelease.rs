// Port of TextFontRelease.cpp.
//
// The original caller owns one render buffer (g_TextRenderBuffer, defined in
// TextRenderer.rs) and fifteen shared GDI fonts. On web, DeleteObject
// delegates to the GDI object table in TextRenderer.rs (fonts and DIB
// bitmaps are released there; unknown/dummy handles are ignored).

use core::ffi::c_void;
use core::ptr::null_mut;

use crate::TextRenderer::{HGDIOBJ, HFONT};

pub static mut g_TextFont17: HFONT = null_mut();
pub static mut g_TextFont18: HFONT = null_mut();
pub static mut g_TextFont19: HFONT = null_mut();
pub static mut g_TextFont20: HFONT = null_mut();
pub static mut g_TextFont21: HFONT = null_mut();
pub static mut g_TextFont22: HFONT = null_mut();
pub static mut g_TextFont23: HFONT = null_mut();
pub static mut g_TextFont24: HFONT = null_mut();
pub static mut g_TextFont25: HFONT = null_mut();
pub static mut g_TextFont26: HFONT = null_mut();
pub static mut g_TextFont27: HFONT = null_mut();
pub static mut g_TextFont28: HFONT = null_mut();
pub static mut g_TextFont29: HFONT = null_mut();
pub static mut g_TextFont30: HFONT = null_mut();
pub static mut g_TextFont31: HFONT = null_mut();

// Win32 DeleteObject: frees fonts/DIB bitmaps registered in TextRenderer.rs's
// GDI table. Safe for null, already-deleted and legacy dummy handles.
pub unsafe fn DeleteObject(hobject: HGDIOBJ) -> i32 {
    crate::TextRenderer::DeleteObject(hobject)
}

// Original TH10 0x437D10: release bitmap state, then delete every one of the
// fifteen retained fixed font slots. No null checks or slot resets are added.
pub unsafe fn TextReleaseFontResources() {
    crate::TextRenderer::g_TextRenderBuffer.ReleaseBuffer();
    DeleteObject(g_TextFont17);
    DeleteObject(g_TextFont18);
    DeleteObject(g_TextFont19);
    DeleteObject(g_TextFont20);
    DeleteObject(g_TextFont21);
    DeleteObject(g_TextFont22);
    DeleteObject(g_TextFont23);
    DeleteObject(g_TextFont24);
    DeleteObject(g_TextFont25);
    DeleteObject(g_TextFont26);
    DeleteObject(g_TextFont27);
    DeleteObject(g_TextFont28);
    DeleteObject(g_TextFont29);
    DeleteObject(g_TextFont30);
    DeleteObject(g_TextFont31);
}

// Keeps the c_void import available for the handle alias documentation.
#[allow(dead_code)]
type TextFontHandle = *mut c_void;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn font_slots_start_null_and_delete_object_stub_succeeds() {
        unsafe {
            let handles = [
                g_TextFont17,
                g_TextFont18,
                g_TextFont19,
                g_TextFont20,
                g_TextFont21,
                g_TextFont22,
                g_TextFont23,
                g_TextFont24,
                g_TextFont25,
                g_TextFont26,
                g_TextFont27,
                g_TextFont28,
                g_TextFont29,
                g_TextFont30,
                g_TextFont31,
            ];
            for handle in handles {
                assert!(handle.is_null());
            }
            assert_eq!(DeleteObject(core::ptr::null_mut()), 1);
            // TextReleaseFontResources must not trigger any todo!()/GDI call.
            TextReleaseFontResources();
        }
    }
}
