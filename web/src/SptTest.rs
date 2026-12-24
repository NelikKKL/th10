// Port of SptTest.hpp + SptTest.cpp.
//
// Local minimal FrontEndCursorView / ScriptViewerCursorView copies are kept
// here because FrontEnd.rs/ScriptViewer.rs are not ported yet (consolidate when
// they are). Win32 FindFirstFileA/FindNextFileA/FindClose and WIN32_FIND_DATAA
// are local web stubs: directory enumeration is unavailable in the browser, so
// FindFirstFileA always returns INVALID_HANDLE_VALUE.

use core::ffi::c_void;
use core::mem::MaybeUninit;
use core::ptr::{null_mut, write_bytes};

use crate::AnmManager::{g_AsciiManagerView, AnmFloat3View};
use crate::Chain::{g_Chain, Chain, ChainElem};
use crate::EclVm::{EclVmHost, EclVmScriptDatabase};
use crate::InputState::{g_FrontEndInput, FrontEndInputView};
use crate::Main::{g_MainSupervisorView, MainSupervisorView};
use crate::Platform::{BOOL, HANDLE, INVALID_HANDLE_VALUE};
use crate::ScriptViewerWorker::ScriptViewerWorkerView;

// ---------------------------------------------------------------------------
// Local partial copies of FrontEnd.hpp cursor types (consolidate with
// FrontEnd.rs/ScriptViewer.rs when ported).
// ---------------------------------------------------------------------------

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FrontEndCursorView {
    pub current: i32,
    pub previous: i32,
    pub count: i32,
    pub savedCurrent: [i32; 16],
    pub savedCount: [i32; 16],
    pub saveDepth: i32,
    pub disabledEntries: [i32; 16],
    pub wraps: i32,
    pub disabledEntryCount: i32,
}

impl FrontEndCursorView {
    pub fn zeroed() -> Self {
        unsafe { MaybeUninit::<FrontEndCursorView>::zeroed().assume_init() }
    }

    // FrontEnd.cpp: FrontEndCursorView::Move (target cursor helper family).
    pub fn Move(&mut self, amount: i32) -> i32 {
        if self.count <= 0 {
            return self.current;
        }
        'try_again: loop {
            self.current = self.current.wrapping_add(amount);
            while self.current >= self.count {
                if self.wraps != 0 {
                    self.current = self.current.wrapping_sub(self.count);
                } else {
                    self.current = self.count - 1;
                }
            }
            while self.current < 0 {
                if self.wraps != 0 {
                    self.current = self.current.wrapping_add(self.count);
                } else {
                    self.current = 0;
                }
            }
            let mut i = 0;
            while i < self.disabledEntryCount {
                if i >= 0 && (i as usize) < self.disabledEntries.len() {
                    if self.disabledEntries[i as usize] == self.current {
                        continue 'try_again;
                    }
                }
                i += 1;
            }
            return self.current;
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScriptViewerCursorView {
    pub current: i32,
    pub previous: i32,
    pub count: i32,
    pub savedCurrent: [i32; 16],
    pub savedCount: [i32; 16],
    pub saveDepth: i32,
    pub disabledEntries: [i32; 16],
    pub wraps: i32,
    pub disabledEntryCount: i32,
}

impl ScriptViewerCursorView {
    // FrontEnd.hpp: ScriptViewerCursorView()
    pub fn new() -> Self {
        let mut cursor = Self::zeroed();
        cursor.saveDepth = 0;
        cursor.current = 0;
        cursor.disabledEntryCount = 0;
        cursor.wraps = 1;
        cursor.count = 999;
        cursor
    }

    pub fn zeroed() -> Self {
        unsafe { MaybeUninit::<ScriptViewerCursorView>::zeroed().assume_init() }
    }

    pub fn Move(&mut self, amount: i32) -> i32 {
        unsafe {
            (*(self as *mut ScriptViewerCursorView as *mut FrontEndCursorView)).Move(amount)
        }
    }
}

// ---------------------------------------------------------------------------
// Win32 file enumeration stubs (web: file enumeration is unavailable)
// ---------------------------------------------------------------------------

#[repr(C)]
pub struct WIN32_FIND_DATAA {
    pub dwFileAttributes: u32,
    pub ftCreationTime: [u8; 8],
    pub ftLastAccessTime: [u8; 8],
    pub ftLastWriteTime: [u8; 8],
    pub nFileSizeHigh: u32,
    pub nFileSizeLow: u32,
    pub dwReserved0: u32,
    pub dwReserved1: u32,
    pub cFileName: [u8; 260],
    pub cAlternateFileName: [u8; 14],
}

impl WIN32_FIND_DATAA {
    pub fn zeroed() -> Self {
        unsafe { MaybeUninit::<WIN32_FIND_DATAA>::zeroed().assume_init() }
    }
}

pub fn FindFirstFileA(_pattern: &str, _find: *mut WIN32_FIND_DATAA) -> HANDLE {
    // web: file enumeration is unavailable.
    INVALID_HANDLE_VALUE
}

pub fn FindNextFileA(_handle: HANDLE, _find: *mut WIN32_FIND_DATAA) -> BOOL {
    // web: file enumeration is unavailable.
    0
}

pub fn FindClose(_handle: HANDLE) -> BOOL {
    // web: file enumeration is unavailable.
    1
}

// ---------------------------------------------------------------------------
// Local opaque external type + stubs for not-yet-ported modules
// ---------------------------------------------------------------------------

// SptTest.hpp forward declaration; canonical definition lives in Enemy.rs.
pub use crate::Enemy::EnemyEclHostBaseView;

impl FrontEndInputView {
    // FrontEnd.cpp: FrontEndInputView::IsRepeated. Kept here until FrontEnd.rs
    // is ported (consolidate then).
    pub fn IsRepeated(&self, mask: u16) -> i32 {
        if (self.pressed & mask) == 0 && (self.repeated & mask) == 0 {
            return 0;
        }
        1
    }
}

impl ScriptViewerWorkerView {
    // ScriptViewerWorker.cpp: ScriptViewerWorkerView::Start (not ported yet).
    pub fn Start(
        &mut self,
        context: *mut c_void,
        entry: Option<unsafe extern "C" fn() -> i32>,
    ) {
        let _ = (context, entry);
        todo!("ScriptViewerWorker.cpp: ScriptViewerWorkerView::Start not ported yet")
    }
}

impl EclVmHost {
    // EclVm.cpp: EclVmHost::Run (not ported yet).
    pub fn Run(&mut self, timeDelta: f32) -> i32 {
        let _ = timeDelta;
        todo!("EclVm.cpp: EclVmHost::Run not ported yet")
    }
}

impl EclVmScriptDatabase {
    // EclVm.cpp: EclVmScriptDatabase::CreateHost (not ported yet).
    pub fn CreateHost(&mut self, name: *const u8) -> *mut EnemyEclHostBaseView {
        let _ = name;
        todo!("EclVm.cpp: EclVmScriptDatabase::CreateHost not ported yet")
    }
}

// The real loader callback42BE10 ignores the context; declared dependency only.
pub unsafe extern "C" fn SptTestLoadCallback() -> i32 {
    todo!("SptTest loader callback 0x42BE10 not reconstructed")
}

// The complete cleanup owner at 0x0042BC30; natural definition not ported.
pub unsafe extern "C" fn SptTestCleanupOwner42BC30(view: *mut SptTestView) {
    let _ = view;
    todo!("SptTest.cpp: SptTestCleanupOwner42BC30 not reconstructed")
}

// ---------------------------------------------------------------------------
// SptTestView
// ---------------------------------------------------------------------------

// Target-backed view of the separate Spt Test owner (allocation 0x2e4).
#[repr(C)]
pub struct SptTestView {
    pub flags: u32,
    pub unknown004: u32,
    pub updateTask: *mut ChainElem,
    pub drawTask: *mut ChainElem,
    pub worker: ScriptViewerWorkerView,
    pub unknown02C: u32,
    pub state: i32,
    pub scriptNames: *mut *mut u8,
    pub scriptCount: i32,
    pub menu: ScriptViewerCursorView,
    pub files: ScriptViewerCursorView,
    pub entries: ScriptViewerCursorView,
    pub position: AnmFloat3View,
    pub value2D0: i32,
    pub flags2D4: u32,
    pub scriptDatabase: *mut EclVmScriptDatabase,
    pub activeVm: *mut EnemyEclHostBaseView,
    pub scriptData: *mut u8,
}

pub static mut g_SptTestView: *mut SptTestView = null_mut();

impl SptTestView {
    pub fn zeroed() -> Self {
        unsafe { MaybeUninit::<SptTestView>::zeroed().assume_init() }
    }

    // SptTest.cpp: SptTestView::SptTestView() (memset + flags |= 2).
    pub fn new() -> Self {
        let mut view = Self::zeroed();
        view.flags |= 2;
        view
    }

    pub unsafe fn construct_at(this: *mut SptTestView) {
        write_bytes(this, 0, 1);
        (*this).flags |= 2;
        g_SptTestView = this;
    }

    // SptTest.cpp: SptTestView::RegisterTasks
    pub unsafe fn RegisterTasks(&mut self) -> i32 {
        let mut task = Chain::AllocElem(Some(SptTestUpdateCallback));
        (*task).flags |= 2;
        (*task).arg = self as *mut SptTestView as *mut c_void;
        (*g_Chain).AddToCalcChain(task, 5);
        self.updateTask = task;

        task = Chain::AllocElem(Some(SptTestDrawCallback));
        (*task).flags |= 2;
        (*task).arg = self as *mut SptTestView as *mut c_void;
        (*g_Chain).AddToDrawChain(task, 0x27);
        self.drawTask = task;
        0
    }

    // SptTest.cpp: SptTestView::ClearScriptNames
    pub fn ClearScriptNames(&mut self) {
        if !self.scriptNames.is_null() {
            unsafe {
                let count = if self.scriptCount > 0 {
                    self.scriptCount as usize
                } else {
                    0
                };
                let mut i = 0;
                while i < self.scriptCount {
                    let slot = self.scriptNames.add(i as usize);
                    if !(*slot).is_null() {
                        // free(scriptNames[i]) for CString allocations.
                        drop(std::ffi::CString::from_raw(
                            *slot as *mut core::ffi::c_char,
                        ));
                        *slot = null_mut();
                    }
                    i += 1;
                }
                if count > 0 {
                    // free(scriptNames) for the Vec allocation.
                    drop(Vec::from_raw_parts(self.scriptNames, count, count));
                }
                self.scriptNames = null_mut();
            }
        }
    }

    unsafe fn script_name_at(&self, index: i32) -> String {
        if self.scriptNames.is_null() {
            return String::new();
        }
        let ptr = *self.scriptNames.add(index as usize);
        cstr_to_string(ptr)
    }

    // 0x42C360: this is not the ScriptViewer owner at 0x40A940.
    pub unsafe fn Draw(&mut self) -> i32 {
        let mut textPosition = AnmFloat3View::from_xyz(0.0, 0.0, 0.0);
        (*g_AsciiManagerView)
            .AddSmallFormatText(&mut textPosition as *mut AnmFloat3View, "Spt Test\n");
        match self.state {
            2 => {
                (*g_AsciiManagerView).color = 0xffff_4040;
                textPosition.x = 32.0f32;
                textPosition.y = 16.0f32;
                textPosition.z = 0.0f32;
                let name = self.script_name_at(self.files.current);
                let text = format!("Loading {}", name);
                (*g_AsciiManagerView).AddSmallFormatText(
                    &mut textPosition as *mut AnmFloat3View,
                    &text,
                );
                (*g_AsciiManagerView).color = 0xffff_ffff;
                return 1;
            }
            1 => {
                textPosition.x = 42.0f32;
                textPosition.y = 16.0f32;
                textPosition.z = 0.0f32;
                if self.scriptCount != 0 {
                    let name = self.script_name_at(self.files.current);
                    let text = format!("File {}", name);
                    (*g_AsciiManagerView).AddSmallFormatText(
                        &mut textPosition as *mut AnmFloat3View,
                        &text,
                    );
                } else {
                    (*g_AsciiManagerView).AddSmallFormatText(
                        &mut textPosition as *mut AnmFloat3View,
                        "File not found.",
                    );
                }
                textPosition.y = 26.0f32;
                if !self.scriptDatabase.is_null() {
                    let sub = (*self.scriptDatabase)
                        .subroutines
                        .add(self.entries.current as usize);
                    let name = cstr_to_string((*sub).name);
                    let text = format!("Ecl {}", name);
                    (*g_AsciiManagerView).AddSmallFormatText(
                        &mut textPosition as *mut AnmFloat3View,
                        &text,
                    );
                } else {
                    (*g_AsciiManagerView).AddSmallFormatText(
                        &mut textPosition as *mut AnmFloat3View,
                        "Ecl not load",
                    );
                }
                textPosition.y = 36.0f32;
                (*g_AsciiManagerView).AddSmallFormatText(
                    &mut textPosition as *mut AnmFloat3View,
                    "Quit",
                );
                textPosition.x = 32.0f32;
                textPosition.y = self.menu.current as f32 * 10.0f32 + 16.0f32;
                (*g_AsciiManagerView).AddSmallFormatText(
                    &mut textPosition as *mut AnmFloat3View,
                    ">",
                );
                (*g_AsciiManagerView).color = 0xffff_ffff;
            }
            3 => {
                (*g_AsciiManagerView).color = 0xffa0_a0a0;
                let mut statusPosition = AnmFloat3View::from_xyz(32.0, 16.0, 0.0);
                let text = format!(
                    "Pos {:03} {:03}",
                    self.position.x as i32, self.position.y as i32
                );
                (*g_AsciiManagerView).AddSmallFormatText(
                    &mut statusPosition as *mut AnmFloat3View,
                    &text,
                );
                (*g_AsciiManagerView).color = 0xffff_ffff;
                return 1;
            }
            _ => {}
        }
        1
    }

    // SptTest.cpp: SptTestView::Update
    pub unsafe fn Update(&mut self) -> i32 {
        let mut find = WIN32_FIND_DATAA::zeroed();
        match self.state {
            4 => {
                (*(self.activeVm as *mut EclVmHost)).Run(1.0f32);
                if !self.activeVm.is_null() {
                    let host = self.activeVm as *mut EclVmHost;
                    let ctx = (*host).activeContext;
                    if !ctx.is_null() && !(*ctx).instruction.is_null() {
                        return 1;
                    }
                }
                if !self.activeVm.is_null() {
                    // C++ delete activeVm; web: deletion belongs to the future
                    // EclVm/EnemyEclHost destructor.
                }
                self.activeVm = null_mut();
                self.state = 1;
            }
            1 => {
                RememberScriptViewerCursor(
                    &mut self.menu as *mut ScriptViewerCursorView as *mut FrontEndCursorView,
                );
                if g_FrontEndInput.IsActiveInline(0x20) {
                    self.menu.Move(1);
                }
                if g_FrontEndInput.IsActiveInline(0x10) {
                    self.menu.Move(-1);
                }
                match self.menu.current {
                    2 => {
                        if (g_FrontEndInput.pressed & 0x1001) != 0 {
                            g_MainSupervisorView.SetNextGameMode(3);
                        }
                    }
                    1 => {
                        if !self.scriptDatabase.is_null() {
                            RememberScriptViewerCursor(
                                &mut self.entries as *mut ScriptViewerCursorView
                                    as *mut FrontEndCursorView,
                            );
                            if g_FrontEndInput.IsRepeated(0x80) != 0 {
                                self.entries.Move(1);
                            }
                            if g_FrontEndInput.IsRepeated(0x40) != 0 {
                                self.entries.Move(-1);
                            }
                            if (g_FrontEndInput.mask008 & 0x1001) != 0 {
                                if !self.activeVm.is_null() {
                                    // C++ delete activeVm; web: see above.
                                    self.activeVm = null_mut();
                                }
                                let sub = (*self.scriptDatabase)
                                    .subroutines
                                    .add(self.entries.current as usize);
                                let name = (*sub).name;
                                self.activeVm = (*self.scriptDatabase).CreateHost(name);
                                self.state = 4;
                            }
                        }
                    }
                    0 => {
                        RememberScriptViewerCursor(
                            &mut self.files as *mut ScriptViewerCursorView
                                as *mut FrontEndCursorView,
                        );
                        if g_FrontEndInput.IsActiveInline(0x80) {
                            self.files.Move(1);
                        }
                        if g_FrontEndInput.IsActiveInline(0x40) {
                            self.files.Move(-1);
                        }
                        if (g_FrontEndInput.pressed & 0x1001) != 0 {
                            self.flags2D4 &= !2u32;
                            let this = self as *mut SptTestView;
                            (*this).worker.Start(
                                this as *mut c_void,
                                Some(SptTestLoadCallback),
                            );
                            self.state = 2;
                        }
                    }
                    _ => {}
                }
            }
            0 => {
                self.ClearScriptNames();
                let mut count = 0i32;
                let mut search = FindFirstFileA("../../data/*.ecl", &mut find);
                if search != INVALID_HANDLE_VALUE {
                    loop {
                        count += 1;
                        if FindNextFileA(search, &mut find) == 0 {
                            break;
                        }
                    }
                }
                FindClose(search);
                self.scriptCount = count;
                if count != 0 {
                    let mut names: Vec<*mut u8> = vec![null_mut(); count as usize];
                    search = FindFirstFileA("../../data/*.ecl", &mut find);
                    let mut i = 0i32;
                    while i < count {
                        let nameLen = find
                            .cFileName
                            .iter()
                            .position(|&b| b == 0)
                            .unwrap_or(find.cFileName.len());
                        let cstr = std::ffi::CString::new(
                            find.cFileName[..nameLen].to_vec(),
                        )
                        .unwrap_or_else(|_| std::ffi::CString::new("").unwrap());
                        names[i as usize] = cstr.into_raw() as *mut u8;
                        if FindNextFileA(search, &mut find) == 0 {
                            break;
                        }
                        i += 1;
                    }
                    FindClose(search);
                    let ptr = names.as_mut_ptr();
                    core::mem::forget(names);
                    self.scriptNames = ptr;
                }
                self.menu.count = 3;
                self.menu.wraps = 1;
                SelectScriptViewerEntry(
                    &mut self.menu as *mut ScriptViewerCursorView as *mut FrontEndCursorView,
                    0,
                );
                self.files.count = count;
                self.files.wraps = 1;
                SelectScriptViewerEntry(
                    &mut self.files as *mut ScriptViewerCursorView as *mut FrontEndCursorView,
                    0,
                );
                self.entries.count = 1;
                self.entries.wraps = 1;
                SelectScriptViewerEntry(
                    &mut self.entries as *mut ScriptViewerCursorView as *mut FrontEndCursorView,
                    0,
                );
                self.state = 1;
                self.position.x = 0.0f32;
                self.position.y = 32.0f32;
                self.position.z = 0.0f32;
                self.value2D0 = 1000;
            }
            _ => {}
        }
        1
    }
}

unsafe fn SelectScriptViewerEntry(cursor: *mut FrontEndCursorView, value: i32) {
    if (*cursor).count != 0 {
        (*cursor).current = if value >= (*cursor).count {
            (*cursor).count - 1
        } else {
            value
        };
    } else {
        (*cursor).current = 0;
    }
}

unsafe fn RememberScriptViewerCursor(cursor: *mut FrontEndCursorView) {
    (*cursor).previous = (*cursor).current;
}

fn cstr_to_string(ptr: *const u8) -> String {
    if ptr.is_null() {
        return String::new();
    }
    unsafe {
        let mut len = 0usize;
        while *ptr.add(len) != 0 {
            len += 1;
        }
        String::from_utf8_lossy(core::slice::from_raw_parts(ptr, len)).into_owned()
    }
}

pub unsafe extern "C" fn SptTestDrawCallback(context: *mut c_void) -> i32 {
    if context.is_null() {
        return 0;
    }
    (*(context as *mut SptTestView)).Draw()
}

pub unsafe extern "C" fn SptTestUpdateCallback(context: *mut c_void) -> i32 {
    if context.is_null() {
        return 0;
    }
    (*(context as *mut SptTestView)).Update()
}

pub unsafe fn SptTestCreate() -> *mut SptTestView {
    let view = Box::into_raw(Box::new(SptTestView::zeroed()));
    SptTestView::construct_at(view);
    if (*view).RegisterTasks() != 0 {
        if !view.is_null() {
            SptTestCleanupOwner42BC30(view);
            drop(Box::from_raw(view));
        }
        return null_mut();
    }
    view
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spt_test_view_zeroed_and_constructor() {
        let zeroed = SptTestView::zeroed();
        assert_eq!(zeroed.flags, 0);
        assert_eq!(zeroed.state, 0);
        assert!(zeroed.scriptNames.is_null());
        assert_eq!(zeroed.scriptCount, 0);
        assert!(zeroed.scriptDatabase.is_null());
        assert!(zeroed.activeVm.is_null());
        assert!(zeroed.scriptData.is_null());
        assert!(zeroed.updateTask.is_null());
        assert!(zeroed.drawTask.is_null());

        let view = SptTestView::new();
        assert_eq!(view.flags, 2);
        assert_eq!(view.state, 0);
        assert!(view.scriptNames.is_null());
        assert_eq!(view.position.y, 0.0);
    }

    #[test]
    fn construct_at_publishes_global_and_sets_flag() {
        let mut view = SptTestView::zeroed();
        let ptr = &mut view as *mut SptTestView;
        unsafe {
            SptTestView::construct_at(ptr);
            assert_eq!(view.flags, 2);
            assert_eq!(g_SptTestView, ptr);
            g_SptTestView = null_mut();
        }
    }

    #[test]
    fn clear_script_names_on_zeroed_structure() {
        let mut view = SptTestView::zeroed();
        view.ClearScriptNames();
        assert!(view.scriptNames.is_null());
        assert_eq!(view.scriptCount, 0);

        // Null pointer with nonzero count is left untouched (C++ guard).
        view.scriptCount = 5;
        view.ClearScriptNames();
        assert!(view.scriptNames.is_null());
        assert_eq!(view.scriptCount, 5);
    }

    #[test]
    fn script_viewer_cursor_constructor_and_move() {
        let mut cursor = ScriptViewerCursorView::new();
        assert_eq!(cursor.current, 0);
        assert_eq!(cursor.previous, 0);
        assert_eq!(cursor.count, 999);
        assert_eq!(cursor.wraps, 1);
        assert_eq!(cursor.saveDepth, 0);
        assert_eq!(cursor.disabledEntryCount, 0);

        cursor.count = 3;
        cursor.wraps = 1;
        cursor.current = 0;
        assert_eq!(cursor.Move(-1), 2);
        assert_eq!(cursor.Move(1), 0);
        assert_eq!(cursor.Move(1), 1);

        cursor.wraps = 0;
        cursor.current = 2;
        assert_eq!(cursor.Move(1), 2);
        cursor.current = 0;
        assert_eq!(cursor.Move(-1), 0);

        // Disabled entries are skipped with wrap.
        cursor.wraps = 1;
        cursor.count = 3;
        cursor.current = 0;
        cursor.disabledEntries[0] = 1;
        cursor.disabledEntryCount = 1;
        assert_eq!(cursor.Move(1), 2);
        assert_eq!(cursor.Move(1), 0);

        assert_eq!(core::mem::size_of::<FrontEndCursorView>(), 0xd8);
        assert_eq!(core::mem::size_of::<ScriptViewerCursorView>(), 0xd8);
    }

    #[test]
    fn select_entry_clamps_against_count() {
        let mut cursor = FrontEndCursorView::zeroed();
        unsafe {
            SelectScriptViewerEntry(&mut cursor, 0);
            assert_eq!(cursor.current, 0);
            cursor.count = 3;
            SelectScriptViewerEntry(&mut cursor, 2);
            assert_eq!(cursor.current, 2);
            SelectScriptViewerEntry(&mut cursor, 10);
            assert_eq!(cursor.current, 2);
            cursor.count = 0;
            SelectScriptViewerEntry(&mut cursor, 5);
            assert_eq!(cursor.current, 0);
        }
    }

    #[cfg(target_pointer_width = "32")]
    #[test]
    fn spt_test_layout_matches_native_32bit() {
        assert_eq!(core::mem::offset_of!(SptTestView, state), 0x30);
        assert_eq!(core::mem::offset_of!(SptTestView, menu), 0x3c);
        assert_eq!(core::mem::offset_of!(SptTestView, files), 0x114);
        assert_eq!(core::mem::offset_of!(SptTestView, entries), 0x1ec);
        assert_eq!(core::mem::offset_of!(SptTestView, position), 0x2c4);
        assert_eq!(core::mem::offset_of!(SptTestView, scriptDatabase), 0x2d8);
        assert_eq!(core::mem::offset_of!(SptTestView, worker), 0x10);
        assert_eq!(core::mem::offset_of!(SptTestView, activeVm), 0x2dc);
        assert_eq!(core::mem::offset_of!(SptTestView, scriptData), 0x2e0);
        assert_eq!(core::mem::size_of::<SptTestView>(), 0x2e4);
    }
}
