// Port of EnemyCancel.hpp (types and declarations).
//
// The bodies of EnemyCancelManagerView::CancelAllBullets /
// CancelBulletPattern and of EnemyCancelBulletRecord / EnemyApplyBulletClear
// are implemented in EnemyCancel.cpp / EnemyEclDispatcher.cpp; they are
// placeholder todo!() stubs in this batch so callers can type-check.
//
// Forward-declared types not ported yet:
//   - PlayerFloat3  -> `*const core::ffi::c_void` in CancelBulletPattern
//   - EnemyEffectWaitManager -> `*mut core::ffi::c_void` in
//     EnemyApplyBulletClear (real definition lives in EnemyLaser.hpp)

use core::ffi::c_void;

use crate::AnmManager::AnmFloat3View;

#[repr(C)]
pub struct EnemyCancelManagerView {
    pub unknown000000: [u8; 0x44],
    pub cancelCenter: AnmFloat3View,
    pub cancelSize: AnmFloat3View,
    pub unknown05C: u32,
    pub bulletStorage: [u8; 0x3e0af0],
    pub primaryEnemyResource: *mut c_void,
}

impl EnemyCancelManagerView {
    // Implemented in EnemyCancel.cpp (not ported yet).
    pub fn CancelAllBullets(&mut self, mode: i32) -> u32 {
        let _ = mode;
        todo!("EnemyCancel.cpp: EnemyCancelManagerView::CancelAllBullets not ported yet")
    }

    // Implemented in EnemyCancel.cpp (not ported yet).
    // C++ parameter: const PlayerFloat3 *position (PlayerFloat3 not ported yet).
    pub fn CancelBulletPattern(
        &mut self,
        position: *const c_void,
        radius: f32,
        mode: i32,
        flags: i32,
    ) -> u32 {
        let _ = (position, radius, mode, flags);
        todo!("EnemyCancel.cpp: EnemyCancelManagerView::CancelBulletPattern not ported yet")
    }
}

// Implemented in EnemyEclDispatcher.cpp (not ported yet).
pub fn EnemyCancelBulletRecord(bullet: *mut u8) -> u32 {
    let _ = bullet;
    todo!("EnemyEclDispatcher.cpp: EnemyCancelBulletRecord not ported yet")
}

// Implemented in EnemyEclDispatcher.cpp (not ported yet).
// C++ parameter: EnemyEffectWaitManager *manager (forward-declared in the
// header, real definition lives in EnemyLaser.hpp).
pub fn EnemyApplyBulletClear(manager: *mut c_void, mode: i32) -> u32 {
    let _ = (manager, mode);
    todo!("EnemyEclDispatcher.cpp: EnemyApplyBulletClear not ported yet")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cancel_manager_offsets() {
        assert_eq!(
            core::mem::offset_of!(EnemyCancelManagerView, cancelCenter),
            0x44
        );
        assert_eq!(
            core::mem::offset_of!(EnemyCancelManagerView, cancelSize),
            0x50
        );
        assert_eq!(
            core::mem::offset_of!(EnemyCancelManagerView, unknown05C),
            0x5c
        );
        assert_eq!(
            core::mem::offset_of!(EnemyCancelManagerView, bulletStorage),
            0x60
        );
        assert_eq!(
            core::mem::offset_of!(EnemyCancelManagerView, primaryEnemyResource),
            0x3e0b50
        );
    }

    // Size depends on pointer width; 0x3e0b54 is the native 32-bit layout.
    #[cfg(target_pointer_width = "32")]
    #[test]
    fn cancel_manager_size_matches_native_32bit() {
        assert_eq!(core::mem::size_of::<EnemyCancelManagerView>(), 0x3e0b54);
    }
}
