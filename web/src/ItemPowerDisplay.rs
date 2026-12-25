// Port of ItemPowerDisplay.hpp (view type, UpdatePowerDisplay declaration and
// global pointer).
//
// ItemPowerDisplayOwnerView::UpdatePowerDisplay is defined in ItemManager.cpp;
// its body is implemented below.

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
    // Target 0x4054B0 (defined in ItemManager.cpp): binds sprites for the
    // integer and two fractional power digits. The intervening VM is not
    // changed by this helper.
    pub fn UpdatePowerDisplay(&mut self, value: i32, percent: i32) {
        unsafe {
            let anm = self.frontAnm;
            if anm.is_null() {
                return;
            }
            let vms = self.powerVms.as_mut_ptr();
            (*anm).SetSprite(vms.add(0), value + 8);
            (*anm).SetSprite(vms.add(2), percent / 10 + 8);
            (*anm).SetSprite(vms.add(3), percent % 10 + 8);
        }
    }
}

// ProductData.asm aliases g_ItemPowerDisplayOwner (0x47770C) with g_GuiView
// and g_PlayerDrawGate9EB8: the power-display fields are a view over GuiView.
#[inline]
pub unsafe fn ItemPowerDisplayOwnerPointer() -> *mut ItemPowerDisplayOwnerView {
    crate::Gui::g_GuiView as *mut ItemPowerDisplayOwnerView
}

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
