// Port of EnemyCancel.hpp (types and declarations).
//
// EnemyCancelManagerView::CancelAllBullets / CancelBulletPattern and the
// EnemyCancelBulletRecord / EnemyApplyBulletClear helpers are defined in
// EnemyEclDispatcher.cpp; their real bodies live in EnemyEclDispatcher.rs.
// They are re-exported here so existing `crate::EnemyCancel::*` imports work.
//
// EnemyEffectWaitManager is still the partial view from Gui.rs in the
// CancelBulletPattern parameter comment.

use core::ffi::c_void;

use crate::AnmManager::AnmFloat3View;

pub use crate::EnemyEclDispatcher::{EnemyApplyBulletClear, EnemyCancelBulletRecord};

#[repr(C)]
pub struct EnemyCancelManagerView {
    pub unknown000000: [u8; 0x44],
    pub cancelCenter: AnmFloat3View,
    pub cancelSize: AnmFloat3View,
    pub unknown05C: u32,
    pub bulletStorage: [u8; 0x3e0af0],
    pub primaryEnemyResource: *mut c_void,
}

// EnemyCancelManagerView::CancelAllBullets / CancelBulletPattern are
// implemented in EnemyEclDispatcher.rs (impl block on the type).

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
