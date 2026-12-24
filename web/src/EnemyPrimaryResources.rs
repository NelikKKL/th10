// Port of EnemyPrimaryResources.hpp.
//
// Partial view of target4776F0; complete storage/lifetime ownership stays open.
// The real object/pointer is owned by ProductData.asm / game setup, so the
// global starts null here (BSS default).

use core::ptr::null_mut;

use crate::AnmManager::AnmLoadedView;

#[repr(C)]
pub struct EnemyPrimaryResourceOwnerView {
    pub unknown000000: [u8; 0x3e0b50],
    pub primaryEnemyResource: *mut AnmLoadedView,
}

// Shared by EnemyPrimaryResources.hpp and ItemResources.hpp (both headers
// declare the same C++ extern symbol). This is the single Rust definition;
// ItemResources re-exports it.
pub static mut g_EnemyPrimaryResourceOwner: *mut EnemyPrimaryResourceOwnerView = null_mut();

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn primary_resource_owner_offset() {
        assert_eq!(
            core::mem::offset_of!(EnemyPrimaryResourceOwnerView, primaryEnemyResource),
            0x3e0b50
        );
    }

    #[cfg(target_pointer_width = "32")]
    #[test]
    fn primary_resource_owner_size_matches_native_32bit() {
        assert_eq!(
            core::mem::size_of::<EnemyPrimaryResourceOwnerView>(),
            0x3e0b54
        );
    }
}
