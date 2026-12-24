// Port of GameEffectUpdate.hpp.

use core::ptr::null_mut;

use crate::AnmManager::AnmLoadedView;

// Shared view of the existing effect owner, not a second owner or global.
#[repr(C)]
pub struct GameEffectUpdateView {
    pub unknown0000: [u8; 0x899C],
    pub loadedResource: *mut AnmLoadedView,
    pub firstVmId: i32,
    pub secondVmId: i32,
}

// Target global 0x4776E0 (ProductData BSS pointer, starts null).
pub static mut g_GameEffectUpdate: *mut GameEffectUpdateView = null_mut();

#[cfg(test)]
mod tests {
    use super::*;

    // The embedded pointer widens and realigns the tail on 64-bit hosts; the
    // original layout check is for the native 32-bit target.
    #[cfg(target_pointer_width = "32")]
    #[test]
    fn game_effect_update_layout_matches_native_32bit() {
        assert_eq!(
            core::mem::offset_of!(GameEffectUpdateView, loadedResource),
            0x899c
        );
        assert_eq!(
            core::mem::offset_of!(GameEffectUpdateView, firstVmId),
            0x89a0
        );
        assert_eq!(
            core::mem::offset_of!(GameEffectUpdateView, secondVmId),
            0x89a4
        );
        assert_eq!(core::mem::size_of::<GameEffectUpdateView>(), 0x89a8);
    }
}
