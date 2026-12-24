// Port of AnmVmCreate.cpp.

use core::ops::BitOr;

use crate::AnmManager::{AnmFloat3View, AnmLoadedView, AnmVmView};

// The value wrapper preserves the original flag word as a distinct value
// while the three animation-space vectors are reset.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AnmVmFlagValue {
    pub value: u32,
}

impl AnmVmFlagValue {
    pub const fn new(bits: u32) -> Self {
        Self { value: bits }
    }
}

impl BitOr<u32> for AnmVmFlagValue {
    type Output = Self;
    fn bitor(self, bits: u32) -> Self {
        Self {
            value: self.value | bits,
        }
    }
}

impl AnmLoadedView {
    // Target 0x00449870: initialize the existing object's position, base
    // position and render offset, then bind the selected script without
    // replacing its render-layer or list identity.
    pub fn InitializeVm(&mut self, vm: *mut AnmVmView, scriptIndex: i32) {
        if vm.is_null() {
            return;
        }
        unsafe {
            let flags = AnmVmFlagValue::new((*vm).flags35C);
            (*vm).positionOffset = AnmFloat3View::from_xyz(0.0f32, 0.0f32, 0.0f32);
            (*vm).position = AnmFloat3View::from_xyz(0.0f32, 0.0f32, 0.0f32);
            (*vm).flags35C = (flags | 0x4000_0000u32).value;
            (*vm).scriptIndex = scriptIndex as i16;
            (*vm).alternatePosition = AnmFloat3View::from_xyz(0.0f32, 0.0f32, 0.0f32);
            (*vm).glyphHeight = 0x10;
            (*vm).glyphWidth = 0x10;
            self.SetAndExecuteScriptIndex(vm, scriptIndex);
        }
    }
}

// g_AnmLoadedVmInitializer is only a linker/LTCG retention marker in the
// original translation unit (a pointer-to-member to InitializeVm); it has no
// runtime consumer in the port and is intentionally omitted.

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn flag_value_operator_or() {
        let flags = AnmVmFlagValue::new(0x0000_0100);
        let updated = flags | 0x4000_0000u32;
        assert_eq!(updated.value, 0x4000_0100);
        assert_eq!(flags.value, 0x0000_0100);
        assert_eq!(core::mem::size_of::<AnmVmFlagValue>(), 4);
    }
}
