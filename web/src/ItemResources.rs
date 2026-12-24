// Port of ItemResources.hpp.
//
// ItemPrimaryResourceOwnerView and EnemyPrimaryResourceOwnerView are two
// identical-layout views (same fields/offsets) over the same C++ object.
// ItemResources.hpp and EnemyPrimaryResources.hpp both declare the same
// extern global symbol `g_EnemyPrimaryResourceOwner` (typed as
// ItemPrimaryResourceOwnerView* vs EnemyPrimaryResourceOwnerView*). In Rust
// there is a single `static mut` in EnemyPrimaryResources; it is re-exported
// here so there is no second, divergent global with the same name.

pub use crate::EnemyPrimaryResources::g_EnemyPrimaryResourceOwner;

use crate::AnmManager::AnmLoadedView;

#[repr(C)]
pub struct ItemPrimaryResourceOwnerView {
    pub unknown000000: [u8; 0x3e0b50],
    pub primaryEnemyResource: *mut AnmLoadedView,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::EnemyPrimaryResources::EnemyPrimaryResourceOwnerView;

    #[test]
    fn item_primary_resource_owner_layout() {
        assert_eq!(
            core::mem::offset_of!(ItemPrimaryResourceOwnerView, primaryEnemyResource),
            0x3e0b50
        );
        assert_eq!(
            core::mem::size_of::<ItemPrimaryResourceOwnerView>(),
            core::mem::size_of::<EnemyPrimaryResourceOwnerView>()
        );
    }

    #[cfg(target_pointer_width = "32")]
    #[test]
    fn item_primary_resource_owner_size_matches_native_32bit() {
        assert_eq!(
            core::mem::size_of::<ItemPrimaryResourceOwnerView>(),
            0x3e0b54
        );
    }
}
