// Port of EnemyLaserLine.hpp.
//
// Known-slot partial interface of the existing type-0 object (vtable 0x46DA60).
// The one-object layout matches EnemyLaserType0StorageView (0xD58 on the
// native 32-bit target). Methods live in the modules that own their .cpp
// bodies (LaserInitialize.rs / LaserLine.rs / LaserScript.rs / LaserClear.rs /
// LaserLinePoint.rs / EnemyLaser.rs).

use core::ffi::c_void;
use core::mem::MaybeUninit;

use crate::AnmManager::{AnmVmTimerView, AnmVmView};
use crate::EnemyLaser::{
    EnemyLaserPatternRecordView, EnemyLaserType0RequestView, EnemyLaserVectorView,
    EnemyLaserVtableType0,
};

#[repr(C)]
pub struct EnemyLaserLineView {
    pub vtable: *const c_void,
    pub previous: *mut c_void,
    pub next: *mut c_void,
    pub unknown00C: u32,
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
    pub request: EnemyLaserType0RequestView,
    pub primaryVm: AnmVmView,
    pub secondaryVm: AnmVmView,
}

impl EnemyLaserLineView {
    pub fn zeroed() -> Self {
        unsafe { MaybeUninit::<EnemyLaserLineView>::zeroed().assume_init() }
    }

    pub fn new() -> Self {
        let mut view = Self::zeroed();
        view.vtable = EnemyLaserVtableType0();
        view.age.SetCurrent(0);
        view.request = EnemyLaserType0RequestView::new();
        view
    }

    // EnemyLaserLine.hpp virtual slots with no authored body (base leaf
    // no-ops in ProductBridge.cpp / DecomphelpLeafAccessors.cpp).
    pub fn Motion0001(&mut self) {}
    pub fn Motion0020(&mut self) {}
    pub fn Motion0100(&mut self) {}
    pub fn Motion0080(&mut self) {}
    pub fn Motion100000(&mut self) {}
    pub fn Motion200000(&mut self) {}
    pub fn Motion4000000(&mut self) {}

    // ProductBridge.cpp: EnemyLaserType0StorageView::Unlink -> Fn0041D870()
    // (leaf returns 0; UpdateLinkedLasers performs the link surgery itself).
    pub unsafe fn Unlink(&mut self) -> i32 {
        0
    }
}

// EnemyLaserLine.hpp: acceleration record overlaid on patterns[1].
#[repr(C)]
pub struct EnemyLaserAccelerationRecordView {
    pub timer: AnmVmTimerView,
    pub growAcceleration: f32,
    pub unknown018: u32,
    pub velocityAcceleration: EnemyLaserVectorView,
    pub duration: i32,
    pub unknown02C: [u8; 8],
}

// EnemyLaserLine.hpp layout checks (native 32-bit pointer width).
#[cfg(target_pointer_width = "32")]
#[cfg(test)]
mod layout_tests {
    use super::*;
    use core::mem::{offset_of, size_of};

    #[test]
    fn line_view_layout_matches_header() {
        assert_eq!(size_of::<EnemyLaserLineView>(), 0xd58);
        assert_eq!(offset_of!(EnemyLaserLineView, age), 0x10);
        assert_eq!(offset_of!(EnemyLaserLineView, position), 0x24);
        assert_eq!(offset_of!(EnemyLaserLineView, velocity), 0x30);
        assert_eq!(offset_of!(EnemyLaserLineView, flags), 0x404);
        assert_eq!(offset_of!(EnemyLaserLineView, holdTimer), 0x410);
        assert_eq!(offset_of!(EnemyLaserLineView, request), 0x424);
        assert_eq!(offset_of!(EnemyLaserLineView, primaryVm), 0x600);
        assert_eq!(offset_of!(EnemyLaserLineView, secondaryVm), 0x9ac);
    }

    #[test]
    fn acceleration_record_layout() {
        assert_eq!(size_of::<EnemyLaserAccelerationRecordView>(), 0x34);
        assert_eq!(offset_of!(EnemyLaserAccelerationRecordView, growAcceleration), 0x14);
        assert_eq!(offset_of!(EnemyLaserAccelerationRecordView, velocityAcceleration), 0x1c);
        assert_eq!(offset_of!(EnemyLaserAccelerationRecordView, duration), 0x28);
    }
}
