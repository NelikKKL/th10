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

// ProductData.asm aliases g_GameEffectUpdate (0x4776E0) with g_AsciiManagerView.
#[inline]
pub unsafe fn GameEffectUpdatePointer() -> *mut GameEffectUpdateView {
    crate::AnmManager::g_AsciiManagerView as *mut GameEffectUpdateView
}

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
