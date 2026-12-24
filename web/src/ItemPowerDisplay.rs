// Port of ItemPowerDisplay.hpp (view type, UpdatePowerDisplay declaration and
// global pointer).
//
// ItemPowerDisplayOwnerView::UpdatePowerDisplay is implemented in
// ItemPowerDisplay.cpp and is kept here as a todo!() stub in this batch.

use core::ptr::null_mut;

use crate::AnmManager::{AnmLoadedView, AnmVmView};
use crate::AnmVmId::AnmVmIdView;

#[repr(C)]
pub struct ItemPowerDisplayOwnerView {
    pub unknown0000: [u8; 0x6a8c],
    // AnmVmView is not Copy; it is stored directly as an array field like the
    // original embedded C++ array.
    pub powerVms: [AnmVmView; 4],
    pub unknown793C: [u8; 0x9e18 - 0x793c],
    pub powerNoticeVmId: AnmVmIdView,
    pub unknown9E1C: [u8; 0x9ec8 - 0x9e1c],
    pub frontAnm: *mut AnmLoadedView,
}

impl ItemPowerDisplayOwnerView {
    // Implemented in ItemPowerDisplay.cpp (not ported yet).
    pub fn UpdatePowerDisplay(&mut self, value: i32, percent: i32) {
        let _ = (value, percent);
        todo!("ItemPowerDisplay.cpp: ItemPowerDisplayOwnerView::UpdatePowerDisplay not ported yet")
    }
}

pub static mut g_ItemPowerDisplayOwner: *mut ItemPowerDisplayOwnerView = null_mut();

#[cfg(test)]
mod tests {
    use super::*;

    // AnmVmView embeds pointers, so all offsets after the byte prefix shift on
    // 64-bit hosts; the native layout is checked for the 32-bit target only.
    #[cfg(target_pointer_width = "32")]
    #[test]
    fn item_power_display_layout_matches_native_32bit() {
        assert_eq!(
            core::mem::offset_of!(ItemPowerDisplayOwnerView, powerVms),
            0x6a8c
        );
        assert_eq!(
            core::mem::offset_of!(ItemPowerDisplayOwnerView, unknown793C),
            0x793c
        );
        assert_eq!(
            core::mem::offset_of!(ItemPowerDisplayOwnerView, powerNoticeVmId),
            0x9e18
        );
        assert_eq!(
            core::mem::offset_of!(ItemPowerDisplayOwnerView, unknown9E1C),
            0x9e1c
        );
        assert_eq!(
            core::mem::offset_of!(ItemPowerDisplayOwnerView, frontAnm),
            0x9ec8
        );
        assert_eq!(core::mem::size_of::<ItemPowerDisplayOwnerView>(), 0x9ecc);
    }
}
