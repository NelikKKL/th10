// Port of GameStageDescriptor.hpp + the ProductData.asm route table.
//
// Layout / access strategy
// ------------------------
// The original C++ record is 0x30 bytes on 32-bit x86:
//
//   0x00 int resourceIndex
//   0x04 const char *menuPath
//   0x08 unsigned int unknown008      (actually a pointer to stgenmNN.anm)
//   0x0c const char *enemyPath
//   0x10 const char *musicPaths[2]
//   0x18 unsigned char unknown018[0x0c] (three 32-bit pointers: messageFiles[2],
//                                       stageUiFile)
//   0x24 int musicIndex
//   0x28 int value28
//   0x2c unsigned int unknown02C
//
// `GameStageUpdateView` keeps the same field order/names and stores the pointer
// slots as `*const u8` (and `unknown018` as three pointers). On 32-bit wasm the
// layout is byte-for-byte identical to the original (see the const asserts
// below). On 64-bit native targets pointers are wider, so the record is larger;
// therefore the port never casts raw byte buffers to `GameStageUpdateView` and
// all consumers use the typed table / helper methods below.
//
// Route table
// -----------
// Extracted from ProductData.asm labels `?g_FrontEndStageRecords@@3PAY0DA@EA`
// and `?g_ScriptViewerRouteDescriptor@@3PAEA` (same address, 0x474788):
//
//   records 0..6 (0x000..0x14f): stage00..stage06 (7 * 0x30 bytes)
//   record 7     (0x150..0x17f): stage07 (Extra stage), label
//                               `?g_FrontEndDefaultScoreFormatTable@@3PAEA`
//   record 8     (0x180..0x1af): address of
//                               `?g_FrontEndScoreEntryFormatTable@@3PAEA`
//                               (in ProductData.asm this address is shared with
//                               `g_PbgFileOpenModes`; the code only stores the
//                               pointer and never dereferences it as a stage
//                               record, so the slot is left neutral here).
//
// All string literals are the exact CP932/ASCII bytes from the rdata labels
// (`stage00.std`, `stgenm00.anm`, `stage00.ecl`, `bgm/th10_00.wav`,
// `st01_00.msg`, `st01logo.anm`, ...), NUL terminated.
//
// Pointer-slot aliases
// --------------------
// ProductData.asm places `g_FrontEndScoreFormatTable`,
// `g_FrontEndSelectedStageRecord`, `g_GameStageUpdate` and
// `g_ScriptViewerStageRoute` at one 4-byte pointer slot (0x477848). The
// canonical storage in this port is `Gui::g_ScriptViewerStageRoute` (`*mut
// c_void`, because GuiMessageLeaves.rs writes it directly); the other names are
// re-exported aliases of that slot and the helpers below perform the typed
// cast.

use core::ffi::c_void;
use core::ptr::null;

/// Number of 0x30-byte slots exposed at 0x474788 (stages 0..6, Extra stage 7,
/// and the score-entry-format-table address slot 8).
pub const GAME_STAGE_ROUTE_RECORD_COUNT: usize = 9;
/// Number of real stage records (stage00..stage07) in the table.
pub const GAME_STAGE_ROUTE_STAGE_RECORD_COUNT: usize = 8;
/// Index of the record labelled `g_FrontEndDefaultScoreFormatTable` (stage 07).
pub const FRONT_END_DEFAULT_SCORE_FORMAT_RECORD: usize = 7;
/// Index of the address labelled `g_FrontEndScoreEntryFormatTable`.
pub const FRONT_END_SCORE_ENTRY_FORMAT_RECORD: usize = 8;

#[repr(C)]
pub struct GameStageUpdateView {
    pub resourceIndex: i32,
    pub menuPath: *const u8,
    /// C++ declares this field as `unsigned int`; the ProductData table stores
    /// a pointer to the `stgenmNN.anm` string in this 32-bit slot.
    pub unknown008: *const u8,
    pub enemyPath: *const u8,
    pub musicPaths: [*const u8; 2],
    /// Original C++ field `unsigned char unknown018[0x0c]`: three 32-bit
    /// pointers (`messageFiles[0]`, `messageFiles[1]`, `stageUiFile`). Stored
    /// semantically as three pointers so it also works on 64-bit targets.
    pub unknown018: [*const u8; 3],
    pub musicIndex: i32,
    pub value28: i32,
    pub unknown02C: u32,
}

#[cfg(target_pointer_width = "32")]
const _: () = {
    assert!(core::mem::size_of::<GameStageUpdateView>() == 0x30);
    assert!(core::mem::offset_of!(GameStageUpdateView, resourceIndex) == 0x00);
    assert!(core::mem::offset_of!(GameStageUpdateView, menuPath) == 0x04);
    assert!(core::mem::offset_of!(GameStageUpdateView, unknown008) == 0x08);
    assert!(core::mem::offset_of!(GameStageUpdateView, enemyPath) == 0x0c);
    assert!(core::mem::offset_of!(GameStageUpdateView, musicPaths) == 0x10);
    assert!(core::mem::offset_of!(GameStageUpdateView, unknown018) == 0x18);
    assert!(core::mem::offset_of!(GameStageUpdateView, musicIndex) == 0x24);
    assert!(core::mem::offset_of!(GameStageUpdateView, value28) == 0x28);
    assert!(core::mem::offset_of!(GameStageUpdateView, unknown02C) == 0x2c);
};

unsafe fn route_cstr<'a>(ptr: *const u8) -> Option<&'a str> {
    if ptr.is_null() {
        return None;
    }
    let mut len = 0usize;
    while *ptr.add(len) != 0 {
        len += 1;
    }
    core::str::from_utf8(core::slice::from_raw_parts(ptr, len)).ok()
}

impl GameStageUpdateView {
    pub const fn new() -> Self {
        Self {
            resourceIndex: 0,
            menuPath: null(),
            unknown008: null(),
            enemyPath: null(),
            musicPaths: [null(), null()],
            unknown018: [null(), null(), null()],
            musicIndex: 0,
            value28: 0,
            unknown02C: 0,
        }
    }

    pub const fn new_route(
        resourceIndex: i32,
        menuPath: *const u8,
        unknown008: *const u8,
        enemyPath: *const u8,
        musicPaths: [*const u8; 2],
        unknown018: [*const u8; 3],
        musicIndex: i32,
        value28: i32,
        unknown02C: u32,
    ) -> Self {
        Self {
            resourceIndex,
            menuPath,
            unknown008,
            enemyPath,
            musicPaths,
            unknown018,
            musicIndex,
            value28,
            unknown02C,
        }
    }

    /// `menuPath` as a Rust string (None when null/invalid UTF-8).
    pub unsafe fn menuPathStr(&self) -> Option<&str> {
        route_cstr(self.menuPath)
    }

    /// `unknown008` (the `stgenmNN.anm` path pointer) as a Rust string.
    pub unsafe fn unknown008Str(&self) -> Option<&str> {
        route_cstr(self.unknown008)
    }

    /// `enemyPath` as a Rust string.
    pub unsafe fn enemyPathStr(&self) -> Option<&str> {
        route_cstr(self.enemyPath)
    }

    /// `musicPaths[index]` as a Rust string.
    pub unsafe fn musicPathStr(&self, index: usize) -> Option<&str> {
        let ptr = *self.musicPaths.get(index)?;
        route_cstr(ptr)
    }

    /// Raw `messageFiles[index]` pointer (the `unknown018` region, Gui route
    /// view offsets +0x18/+0x1c in the original 32-bit layout).
    pub fn messageFilePtr(&self, index: usize) -> *const u8 {
        *self.unknown018.get(index).unwrap_or(&null())
    }

    /// `messageFiles[index]` as a Rust string.
    pub unsafe fn messageFileStr(&self, index: usize) -> Option<&str> {
        route_cstr(self.messageFilePtr(index))
    }

    /// Raw `stageUiFile` pointer (`unknown018` +0x20 in the original layout).
    pub fn stageUiFilePtr(&self) -> *const u8 {
        self.unknown018[2]
    }

    /// `stageUiFile` as a Rust string.
    pub unsafe fn stageUiFileStr(&self) -> Option<&str> {
        route_cstr(self.stageUiFilePtr())
    }
}

/// `g_FrontEndStageRecords` / `g_ScriptViewerRouteDescriptor` (0x474788):
/// the complete route table decoded from ProductData.asm.
pub static mut g_ScriptViewerRouteDescriptor: [GameStageUpdateView;
    GAME_STAGE_ROUTE_RECORD_COUNT] = [
    // 0: stage00 (test stage); uses st01 messages/UI like the original table.
    GameStageUpdateView::new_route(
        0,
        b"stage00.std\0".as_ptr(),
        b"stgenm00.anm\0".as_ptr(),
        b"stage00.ecl\0".as_ptr(),
        [b"bgm/th10_00.wav\0".as_ptr(), b"bgm/th10_01.wav\0".as_ptr()],
        [
            b"st01_00.msg\0".as_ptr(),
            b"st01_00.msg\0".as_ptr(),
            b"st01logo.anm\0".as_ptr(),
        ],
        0,
        0,
        0,
    ),
    // 1: stage01
    GameStageUpdateView::new_route(
        1,
        b"stage01.std\0".as_ptr(),
        b"stgenm01.anm\0".as_ptr(),
        b"stage01.ecl\0".as_ptr(),
        [b"bgm/th10_00.wav\0".as_ptr(), b"bgm/th10_01.wav\0".as_ptr()],
        [
            b"st01_00.msg\0".as_ptr(),
            b"st01_01.msg\0".as_ptr(),
            b"st01logo.anm\0".as_ptr(),
        ],
        1,
        2,
        0,
    ),
    // 2: stage02
    GameStageUpdateView::new_route(
        2,
        b"stage02.std\0".as_ptr(),
        b"stgenm02.anm\0".as_ptr(),
        b"stage02.ecl\0".as_ptr(),
        [b"bgm/th10_03.wav\0".as_ptr(), b"bgm/th10_04.wav\0".as_ptr()],
        [
            b"st02_00.msg\0".as_ptr(),
            b"st02_01.msg\0".as_ptr(),
            b"st02logo.anm\0".as_ptr(),
        ],
        3,
        4,
        0,
    ),
    // 3: stage03
    GameStageUpdateView::new_route(
        3,
        b"stage03.std\0".as_ptr(),
        b"stgenm03.anm\0".as_ptr(),
        b"stage03.ecl\0".as_ptr(),
        [b"bgm/th10_05.wav\0".as_ptr(), b"bgm/th10_06.wav\0".as_ptr()],
        [
            b"st03_00.msg\0".as_ptr(),
            b"st03_01.msg\0".as_ptr(),
            b"st03logo.anm\0".as_ptr(),
        ],
        5,
        6,
        0,
    ),
    // 4: stage04
    GameStageUpdateView::new_route(
        4,
        b"stage04.std\0".as_ptr(),
        b"stgenm04.anm\0".as_ptr(),
        b"stage04.ecl\0".as_ptr(),
        [b"bgm/th10_07.wav\0".as_ptr(), b"bgm/th10_08.wav\0".as_ptr()],
        [
            b"st04_00.msg\0".as_ptr(),
            b"st04_01.msg\0".as_ptr(),
            b"st04logo.anm\0".as_ptr(),
        ],
        7,
        8,
        0,
    ),
    // 5: stage05
    GameStageUpdateView::new_route(
        5,
        b"stage05.std\0".as_ptr(),
        b"stgenm05.anm\0".as_ptr(),
        b"stage05.ecl\0".as_ptr(),
        [b"bgm/th10_09.wav\0".as_ptr(), b"bgm/th10_10.wav\0".as_ptr()],
        [
            b"st05_00.msg\0".as_ptr(),
            b"st05_01.msg\0".as_ptr(),
            b"st05logo.anm\0".as_ptr(),
        ],
        9,
        10,
        0,
    ),
    // 6: stage06
    GameStageUpdateView::new_route(
        6,
        b"stage06.std\0".as_ptr(),
        b"stgenm06.anm\0".as_ptr(),
        b"stage06.ecl\0".as_ptr(),
        [b"bgm/th10_11.wav\0".as_ptr(), b"bgm/th10_12.wav\0".as_ptr()],
        [
            b"st06_00.msg\0".as_ptr(),
            b"st06_01.msg\0".as_ptr(),
            b"st06logo.anm\0".as_ptr(),
        ],
        11,
        12,
        0,
    ),
    // 7: stage07 (Extra) == g_FrontEndDefaultScoreFormatTable label.
    GameStageUpdateView::new_route(
        7,
        b"stage07.std\0".as_ptr(),
        b"stgenm07.anm\0".as_ptr(),
        b"stage07.ecl\0".as_ptr(),
        [b"bgm/th10_15.wav\0".as_ptr(), b"bgm/th10_16.wav\0".as_ptr()],
        [
            b"st07_00.msg\0".as_ptr(),
            b"st07_01.msg\0".as_ptr(),
            b"st07logo.anm\0".as_ptr(),
        ],
        13,
        14,
        0,
    ),
    // 8: g_FrontEndScoreEntryFormatTable address slot (Clear score format).
    // Original bytes at this address are g_PbgFileOpenModes; the pointer is
    // only stored as g_FrontEndScoreFormatTable and never dereferenced.
    GameStageUpdateView::new_route(
        FRONT_END_SCORE_ENTRY_FORMAT_RECORD as i32,
        null(),
        null(),
        null(),
        [null(), null()],
        [null(), null(), null()],
        0,
        0,
        0,
    ),
];

// 0x477848 pointer slot aliases (see module comment).
pub use crate::Gui::g_ScriptViewerStageRoute as g_GameStageUpdate;

/// Typed view of the shared 0x477848 route pointer slot.
#[inline]
pub unsafe fn current_stage_update() -> *mut GameStageUpdateView {
    crate::Gui::g_ScriptViewerStageRoute as *mut GameStageUpdateView
}

/// Store a typed route record pointer into the shared 0x477848 slot.
#[inline]
pub unsafe fn set_stage_update(record: *mut GameStageUpdateView) {
    crate::Gui::g_ScriptViewerStageRoute = record as *mut c_void;
}

/// Pointer to route record `index` (`null` when out of range, avoiding UB for
/// bogus indices in the original unguarded pointer arithmetic).
#[inline]
pub unsafe fn stage_route_record_ptr(index: usize) -> *mut GameStageUpdateView {
    if index >= GAME_STAGE_ROUTE_RECORD_COUNT {
        return core::ptr::null_mut();
    }
    let base = core::ptr::addr_of_mut!(g_ScriptViewerRouteDescriptor)
        as *mut GameStageUpdateView;
    base.add(index)
}

/// Typed route record `index` (None when out of range).
#[inline]
pub unsafe fn stage_route_record(index: usize) -> Option<&'static GameStageUpdateView> {
    let ptr = stage_route_record_ptr(index);
    if ptr.is_null() {
        None
    } else {
        Some(&*ptr)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn route_table_matches_product_data() {
        unsafe {
            let table = &g_ScriptViewerRouteDescriptor;
            assert_eq!(table.len(), GAME_STAGE_ROUTE_RECORD_COUNT);
            assert_eq!(table[0].resourceIndex, 0);
            assert_eq!(table[0].menuPathStr(), Some("stage00.std"));
            assert_eq!(table[0].unknown008Str(), Some("stgenm00.anm"));
            assert_eq!(table[0].enemyPathStr(), Some("stage00.ecl"));
            assert_eq!(table[0].musicPathStr(0), Some("bgm/th10_00.wav"));
            assert_eq!(table[0].musicPathStr(1), Some("bgm/th10_01.wav"));
            assert_eq!(table[0].messageFileStr(0), Some("st01_00.msg"));
            assert_eq!(table[0].messageFileStr(1), Some("st01_00.msg"));
            assert_eq!(table[0].stageUiFileStr(), Some("st01logo.anm"));
            assert_eq!(table[0].musicIndex, 0);
            assert_eq!(table[0].value28, 0);
            assert_eq!(table[0].unknown02C, 0);

            assert_eq!(table[1].resourceIndex, 1);
            assert_eq!(table[1].menuPathStr(), Some("stage01.std"));
            assert_eq!(table[1].unknown008Str(), Some("stgenm01.anm"));
            assert_eq!(table[1].enemyPathStr(), Some("stage01.ecl"));
            assert_eq!(table[1].musicPathStr(0), Some("bgm/th10_00.wav"));
            assert_eq!(table[1].musicPathStr(1), Some("bgm/th10_01.wav"));
            assert_eq!(table[1].messageFileStr(0), Some("st01_00.msg"));
            assert_eq!(table[1].messageFileStr(1), Some("st01_01.msg"));
            assert_eq!(table[1].stageUiFileStr(), Some("st01logo.anm"));
            assert_eq!(table[1].musicIndex, 1);
            assert_eq!(table[1].value28, 2);
            assert_eq!(table[1].unknown02C, 0);

            assert_eq!(table[6].resourceIndex, 6);
            assert_eq!(table[6].menuPathStr(), Some("stage06.std"));
            assert_eq!(table[6].enemyPathStr(), Some("stage06.ecl"));
            assert_eq!(table[6].musicPathStr(0), Some("bgm/th10_11.wav"));
            assert_eq!(table[6].musicPathStr(1), Some("bgm/th10_12.wav"));
            assert_eq!(table[6].messageFileStr(0), Some("st06_00.msg"));
            assert_eq!(table[6].messageFileStr(1), Some("st06_01.msg"));
            assert_eq!(table[6].stageUiFileStr(), Some("st06logo.anm"));
            assert_eq!(table[6].musicIndex, 11);
            assert_eq!(table[6].value28, 12);

            // Record 7 is the original g_FrontEndDefaultScoreFormatTable label.
            assert_eq!(table[7].resourceIndex, 7);
            assert_eq!(table[7].menuPathStr(), Some("stage07.std"));
            assert_eq!(table[7].unknown008Str(), Some("stgenm07.anm"));
            assert_eq!(table[7].enemyPathStr(), Some("stage07.ecl"));
            assert_eq!(table[7].musicPathStr(0), Some("bgm/th10_15.wav"));
            assert_eq!(table[7].musicPathStr(1), Some("bgm/th10_16.wav"));
            assert_eq!(table[7].messageFileStr(0), Some("st07_00.msg"));
            assert_eq!(table[7].messageFileStr(1), Some("st07_01.msg"));
            assert_eq!(table[7].stageUiFileStr(), Some("st07logo.anm"));
            assert_eq!(table[7].musicIndex, 13);
            assert_eq!(table[7].value28, 14);

            // Slot 8 is the score-entry-format-table address slot.
            assert!(table[8].menuPathStr().is_none());
            assert!(table[8].enemyPathStr().is_none());
            assert!(table[8].stageUiFileStr().is_none());
        }
    }

    #[test]
    fn every_stage_record_has_nonempty_paths() {
        unsafe {
            let table = &g_ScriptViewerRouteDescriptor;
            for (index, record) in table.iter().take(GAME_STAGE_ROUTE_STAGE_RECORD_COUNT).enumerate()
            {
                assert_eq!(record.resourceIndex, index as i32);
                assert!(record.menuPathStr().is_some(), "stage {index} menuPath");
                assert!(record.unknown008Str().is_some(), "stage {index} unknown008");
                assert!(record.enemyPathStr().is_some(), "stage {index} enemyPath");
                assert!(record.musicPathStr(0).is_some(), "stage {index} music0");
                assert!(record.musicPathStr(1).is_some(), "stage {index} music1");
                assert!(record.messageFileStr(0).is_some(), "stage {index} msg0");
                assert!(record.messageFileStr(1).is_some(), "stage {index} msg1");
                assert!(record.stageUiFileStr().is_some(), "stage {index} stageUi");
            }
        }
    }

    #[test]
    fn stage_route_record_ptr_checks_bounds() {
        unsafe {
            assert!(stage_route_record_ptr(GAME_STAGE_ROUTE_RECORD_COUNT).is_null());
            let first = stage_route_record_ptr(0);
            assert!(!first.is_null());
            assert_eq!((*first).resourceIndex, 0);
            let second = stage_route_record_ptr(1);
            assert_eq!(second as usize - first as usize, core::mem::size_of::<GameStageUpdateView>());
            assert!(stage_route_record(8).is_some());
            assert!(stage_route_record(9).is_none());
        }
    }
}
