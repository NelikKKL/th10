// Port of ResultMenu.hpp (types + header declarations).
//
// Bodies of ResultMenuView's constructor/Initialize/GameCreateController live
// in ResultMenuLifecycle.rs and the cleanup body lives in
// ResultMenuCleanup.rs (matching the C++ translation units).
//
// The functions ResultMenuOpenGameOver/GameCompleteStageTransition/
// ResultMenuUpdateResult/ResultMenuUpdate/ResultMenuDrawNameEntry/
// ResultMenuDrawRows are declared in ResultMenu.hpp but their C++ bodies live
// in FrontEnd.cpp (ported by the FrontEnd batch). They are declared here as
// TODO(FrontEnd.cpp) stubs so callers in this crate type-check; consolidate
// with FrontEnd.rs when it lands.
//
// ResultMenuPendingThree/PendingSix are small helpers defined in FrontEnd.cpp
// (0x4243F0/0x40C4D0); they are ported here because Ending.cpp and Player.cpp
// call them and they are ResultMenu-named.

use core::ffi::c_void;
use core::ptr::{null_mut, write_bytes};

use crate::AnmManager::{
    g_AnmRenderManagerView, AnmFloat3View, AnmLoadedView, AnmVmTimerView, AnmVmView,
};
use crate::AnmVmId::AnmVmIdView;
use crate::Chain::ChainElem;
use crate::Gui::GameChainOwnerView;
use crate::ReplayManager::ReplayManager;
use crate::SptTest::ScriptViewerCursorView;

// ResultMenu.hpp: ResultMenuVmIdStorage. The C++ default constructor is empty
// (slots are only constructed through the final memset), so the Rust view keeps
// the same four-byte representation and zeroes value for safe initialization.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct ResultMenuVmIdStorage {
    pub value: i32,
}

impl ResultMenuVmIdStorage {
    // C++ ResultMenuVmIdStorage() {} (value intentionally left for memset).
    pub const fn new() -> Self {
        Self { value: 0 }
    }

    // C++ operator=(AnmVmIdView id)
    pub fn set_id(&mut self, id: AnmVmIdView) {
        self.value = id.value;
    }

    pub fn from_id(id: AnmVmIdView) -> Self {
        Self { value: id.value }
    }

    // C++ operator AnmVmIdView() const
    pub fn as_id(&self) -> AnmVmIdView {
        AnmVmIdView::from_value(self.value)
    }

    // reinterpret_cast<AnmVmIdView *>(this); both are one #[repr(C)] i32 word.
    pub fn as_id_mut(&mut self) -> &mut AnmVmIdView {
        unsafe { &mut *(&mut self.value as *mut i32 as *mut AnmVmIdView) }
    }

    pub fn as_id_ptr(&mut self) -> *mut AnmVmIdView {
        &mut self.value as *mut i32 as *mut AnmVmIdView
    }

    pub fn SetInterrupt(&mut self, interrupt: i16) {
        self.as_id().SetInterrupt(interrupt);
    }

    pub fn SetFlag2(&mut self) {
        self.as_id().SetFlag2();
    }

    pub fn ClearFlag2(&mut self) {
        self.as_id().ClearFlag2();
    }
}

#[repr(C)]
pub struct ResultMenuView {
    pub unknown000: i32,
    pub state: i32,
    pub updateTask: *mut ChainElem,
    pub drawTask: *mut ChainElem,
    pub timer: AnmVmTimerView,
    pub cursor: ScriptViewerCursorView,
    pub keyboard: ScriptViewerCursorView,
    pub mainVm: ResultMenuVmIdStorage,
    pub secondaryVm: ResultMenuVmIdStorage,
    pub auxiliaryVm: ResultMenuVmIdStorage,
    pub nameIndex: i32,
    pub completed: i32,
    pub scoreUnavailable: i32,
    pub replayFiles: [*mut ReplayManager; 25],
    pub unknown250: [u8; 0x64],
    pub name: [u8; 9],
    pub unknown2BD: [u8; 3],
    pub savedSpeed: f32,
    pub frontAnm: *mut AnmLoadedView,
}

impl ResultMenuView {
    // Zeroed storage matching the memset performed by the constructor in
    // ResultMenuLifecycle.cpp.
    pub fn zeroed() -> Self {
        unsafe { core::mem::MaybeUninit::<ResultMenuView>::zeroed().assume_init() }
    }
}

// Target 0x4243F0 and 0x40C4D0 (FrontEnd.cpp): pending publication only, no
// script execution.
pub unsafe fn ResultMenuPendingSix(id: *const AnmVmIdView) {
    if id.is_null() {
        return;
    }
    let manager = g_AnmRenderManagerView;
    if manager.is_null() {
        return;
    }
    let vm = (*manager).FindVm(AnmVmIdView::from_value((*id).value));
    if vm.is_null() {
        return;
    }
    (*vm).pendingInterrupt = 6;
    if (*vm).layerNode.previous.is_null() {
        let mut node = (*vm).layerNode.next;
        while !node.is_null() {
            let child = (*node).owner as *mut AnmVmView;
            if !child.is_null() {
                (*child).pendingInterrupt = 6;
            }
            node = (*node).next;
        }
    }
}

pub unsafe fn ResultMenuPendingThree(id: *mut AnmVmIdView) {
    if id.is_null() {
        return;
    }
    let manager = g_AnmRenderManagerView;
    if manager.is_null() {
        return;
    }
    let vm = (*manager).FindVm(AnmVmIdView::from_value((*id).value));
    if vm.is_null() {
        return;
    }
    (*vm).pendingInterrupt = 3;
    if (*vm).layerNode.previous.is_null() {
        let mut node = (*vm).layerNode.next;
        while !node.is_null() {
            let child = (*node).owner as *mut AnmVmView;
            if !child.is_null() {
                (*child).pendingInterrupt = 3;
            }
            node = (*node).next;
        }
    }
}

// ---------------------------------------------------------------------------
// ResultMenu.hpp declarations whose bodies live in FrontEnd.cpp (ported in
// FrontEnd.rs). Re-exported here so ResultMenuLifecycle / existing callers
// resolve to the real implementations.
// ---------------------------------------------------------------------------

pub use crate::FrontEnd::{
    GameCompleteStageTransition, ResultMenuDrawNameEntry, ResultMenuDrawRows,
    ResultMenuDrawRowsCallback, ResultMenuOpenGameOver, ResultMenuUpdate,
    ResultMenuUpdateResult,
};

// Keep write_bytes referenced for the layout-oriented helper below.
#[allow(dead_code)]
unsafe fn result_menu_zero_view(this: *mut ResultMenuView) {
    write_bytes(this, 0, 1);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vm_id_storage_overlay() {
        let mut storage = ResultMenuVmIdStorage::new();
        assert_eq!(storage.value, 0);
        assert_eq!(core::mem::size_of::<ResultMenuVmIdStorage>(), 4);
        storage.set_id(AnmVmIdView::from_value(0x1234));
        assert_eq!(storage.value, 0x1234);
        assert_eq!(storage.as_id().value, 0x1234);
        storage.as_id_mut().value = 77;
        assert_eq!(storage.value, 77);
        assert_eq!(storage.as_id_ptr(), &mut storage.value as *mut i32 as *mut AnmVmIdView);
    }

    #[test]
    fn pending_three_is_null_safe_without_manager() {
        unsafe {
            let previous = g_AnmRenderManagerView;
            g_AnmRenderManagerView = null_mut();
            let mut id = AnmVmIdView::from_value(5);
            ResultMenuPendingThree(&mut id);
            assert_eq!(id.value, 5);
            ResultMenuPendingSix(&id);
            g_AnmRenderManagerView = previous;
        }
    }

    #[cfg(target_pointer_width = "32")]
    #[test]
    fn result_menu_layout_matches_native_32bit() {
        assert_eq!(core::mem::size_of::<ResultMenuView>(), 0x2c8);
        assert_eq!(core::mem::offset_of!(ResultMenuView, updateTask), 0x08);
        assert_eq!(core::mem::offset_of!(ResultMenuView, drawTask), 0x0c);
        assert_eq!(core::mem::offset_of!(ResultMenuView, timer), 0x10);
        assert_eq!(core::mem::offset_of!(ResultMenuView, cursor), 0x24);
        assert_eq!(core::mem::offset_of!(ResultMenuView, keyboard), 0xfc);
        assert_eq!(core::mem::offset_of!(ResultMenuView, mainVm), 0x1d4);
        assert_eq!(core::mem::offset_of!(ResultMenuView, secondaryVm), 0x1d8);
        assert_eq!(core::mem::offset_of!(ResultMenuView, auxiliaryVm), 0x1dc);
        assert_eq!(core::mem::offset_of!(ResultMenuView, nameIndex), 0x1e0);
        assert_eq!(core::mem::offset_of!(ResultMenuView, completed), 0x1e4);
        assert_eq!(core::mem::offset_of!(ResultMenuView, scoreUnavailable), 0x1e8);
        assert_eq!(core::mem::offset_of!(ResultMenuView, replayFiles), 0x1ec);
        assert_eq!(core::mem::offset_of!(ResultMenuView, name), 0x2b4);
        assert_eq!(core::mem::offset_of!(ResultMenuView, savedSpeed), 0x2c0);
        assert_eq!(core::mem::offset_of!(ResultMenuView, frontAnm), 0x2c4);
    }
}
