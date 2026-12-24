// Port of EnemyLaserType1.hpp.
//
// Known-slot view of vtable 0x46DA10. This is a layout view over the same
// D74-byte allocation as EnemyLaserType1StorageView (EnemyLaser.cpp).

use core::ffi::c_void;
use core::mem::MaybeUninit;

use crate::AnmManager::{AnmVmTimerView, AnmVmView};
use crate::EnemyLaser::{
    EnemyLaserPatternRecordView, EnemyLaserType1RequestView, EnemyLaserVectorView,
    EnemyLaserVtableType1,
};

#[repr(C)]
pub struct EnemyLaserType1View {
    pub vtable: *const c_void,
    pub previous: *mut c_void,
    pub next: *mut c_void,
    pub state: u32,
    pub age: AnmVmTimerView,
    pub position: EnemyLaserVectorView,
    pub velocity: EnemyLaserVectorView,
    pub angle: f32,
    pub length: f32,
    pub width: f32,
    pub growSpeed: f32,
    pub traveled: f32,
    pub deletionCounter: u8,
    pub unknown051: [u8; 3],
    pub id: u32,
    pub patterns: [EnemyLaserPatternRecordView; 18],
    pub commandIndex: i32,
    pub flags: u32,
    pub unknown408: u32,
    pub soundId: i32,
    pub holdTimer: AnmVmTimerView,
    pub request: EnemyLaserType1RequestView,
    pub primaryVm: AnmVmView,
    pub secondaryVm: AnmVmView,
}

impl EnemyLaserType1View {
    pub fn zeroed() -> Self {
        unsafe { MaybeUninit::<EnemyLaserType1View>::zeroed().assume_init() }
    }

    pub fn new() -> Self {
        let mut view = Self::zeroed();
        view.vtable = EnemyLaserVtableType1();
        view.age.SetCurrent(0);
        view.request = EnemyLaserType1RequestView::new();
        view
    }

    // EnemyLaserType1.hpp: RunCommands is not overridden by the type-1
    // object (base leaf Fn0041BEF0 is an empty no-op).
    pub unsafe fn RunCommands(&mut self) {}

    // EnemyLaserType1.hpp: unmodelled virtual slots 10h and 20h.
    pub unsafe fn UnknownSlot10(&mut self) {}
    pub unsafe fn UnknownSlot20(&mut self) {}
}

#[cfg(target_pointer_width = "32")]
#[cfg(test)]
mod layout_tests {
    use super::*;
    use core::mem::{offset_of, size_of};

    #[test]
    fn type1_view_layout_matches_header() {
        assert_eq!(size_of::<EnemyLaserType1View>(), 0xd74);
        assert_eq!(offset_of!(EnemyLaserType1View, state), 0xc);
        assert_eq!(offset_of!(EnemyLaserType1View, age), 0x10);
        assert_eq!(offset_of!(EnemyLaserType1View, position), 0x24);
        assert_eq!(offset_of!(EnemyLaserType1View, soundId), 0x40c);
        assert_eq!(offset_of!(EnemyLaserType1View, request), 0x424);
        assert_eq!(offset_of!(EnemyLaserType1View, primaryVm), 0x61c);
        assert_eq!(offset_of!(EnemyLaserType1View, secondaryVm), 0x9c8);
    }
}
