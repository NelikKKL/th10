// Port of ScriptViewerOwners.hpp (types + helper; destructors live in
// ScriptViewerLifecycle.rs, creation/update bodies in ScriptViewerBombCreate.rs
// and ScriptViewerPopupCreate.rs, as in the original translation units).
//
// ScriptViewerBombOwnerView and g_ScriptViewerBomb are already declared in
// Player.rs (they are shared with Player.cpp). They are re-exported here under
// their original ScriptViewerOwners.hpp names instead of being duplicated.

use core::ffi::c_void;
use core::ptr::null_mut;

use crate::AnmManager::{AnmFloat3View, AnmVmTimerView, AnmVmView};
use crate::Chain::ChainElem;

pub use crate::Player::{g_ScriptViewerBomb, ScriptViewerBombOwnerView};

// ---------------------------------------------------------------------------
// ScriptViewerBombOwnerView (layout lives in Player.rs; see the layout test
// in Player.rs):
//   unsigned int flags; unsigned int unknown004;
//   ChainElem *updateTask; ChainElem *drawTask;
//   unsigned int unknown010; AnmVmTimerView timer;
//   int mode28; unsigned int vmId2C; AnmFloat3View position30;
//   float collisionRadius; float value40; int damageMode;
// ---------------------------------------------------------------------------

// Template helper from ScriptViewerOwners.hpp:
//   template <class T> inline void ScriptViewerDeleteOwned(T *const &owner)
// The Rust port allocates these owners with Box and lets Drop run the C++
// destructor before releasing the allocation.
pub unsafe fn ScriptViewerDeleteOwned<T>(owner: *mut T) {
    if !owner.is_null() {
        drop(Box::from_raw(owner));
    }
}

// Target record: 0x40 bytes at owner+0x3C4, with its timer at +0x1C.
// The record array is intentionally not a constructed C++ member: original
// outer-object initialization clears it after initializing its VM member.
#[repr(C)]
pub struct ScriptViewerPopupRecord {
    pub digits: [u8; 12],
    pub position: AnmFloat3View,
    pub color: u32,
    pub timer: AnmVmTimerView,
    pub reserved30: [u8; 8],
    pub active: u8,
    pub digitCount: u8,
    pub reserved3A: [u8; 6],
}

#[repr(C)]
pub struct ScriptViewerPopupOwnerView {
    pub unknown000: [u8; 8],
    pub updateTask: *mut ChainElem,
    pub drawTask: *mut ChainElem,
    // Shared ASCII ANM file installed by Initialize, used by Draw's digit sprites.
    pub loadedDigitAnm: *mut crate::AnmManager::AnmLoadedView,
    pub nextPopupIndex: i32,
    pub vm: AnmVmView,
    // Physical record storage (723 * 0x40 bytes on the native target): the
    // retail outer constructor clears it after the ANM VM is initialized.
    pub opaque3C4: [u8; 0xb884 - 0x3c4],
}

impl ScriptViewerPopupOwnerView {
    // C++: ScriptViewerPopupRecord *PopupRecords()
    //     { return reinterpret_cast<ScriptViewerPopupRecord *>(opaque3C4); }
    pub fn PopupRecords(&mut self) -> *mut ScriptViewerPopupRecord {
        self.opaque3C4.as_mut_ptr() as *mut ScriptViewerPopupRecord
    }
}

// `extern void *g_ScriptViewerPopups;` (ProductData 0x477840). Canonical
// definition used by ItemManagerUpdate, ScriptViewerPopupCreate and
// ScriptViewerLifecycle.
pub static mut g_ScriptViewerPopups: *mut c_void = null_mut();
