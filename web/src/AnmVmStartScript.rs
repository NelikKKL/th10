// Port of AnmVmStartScript.cpp.

use crate::AnmLoadedStartScript::StartAnmLoadedScript;
use crate::AnmManager::{AnmFloat3View, AnmLoadedView, AnmVmView};

// Target 0x00404F30: reset a VM, clear its three position vectors and start
// one script of a loaded ANM resource.
pub fn AnmVmStartScript(resource: *mut AnmLoadedView, vm: *mut AnmVmView, scriptIndex: i32) {
    if vm.is_null() {
        return;
    }
    unsafe {
        (*vm).Initialize();
        (*vm).positionOffset = AnmFloat3View::from_xyz(0.0f32, 0.0f32, 0.0f32);
        (*vm).position = AnmFloat3View::from_xyz(0.0f32, 0.0f32, 0.0f32);
        (*vm).alternatePosition = AnmFloat3View::from_xyz(0.0f32, 0.0f32, 0.0f32);
        (*vm).glyphWidth = 0x10;
        (*vm).glyphHeight = 0x10;
        (*vm).scriptIndex = scriptIndex as i16;
    }
    StartAnmLoadedScript(resource, vm, scriptIndex);
}

#[cfg(test)]
mod tests {
    use super::*;
    use core::ffi::c_void;
    use core::mem::MaybeUninit;

    // With a null script slot, StartAnmLoadedScript clears the object and
    // returns before ExecuteScript (which is still a todo!() stub).
    #[test]
    fn start_script_resets_vm_for_invalid_script() {
        let mut scripts = [core::ptr::null_mut::<c_void>(); 4];
        let mut resource: AnmLoadedView = unsafe { MaybeUninit::zeroed().assume_init() };
        resource.scripts =
            scripts.as_mut_ptr() as *mut *mut crate::AnmManager::AnmRawInstructionView;
        resource.pendingLoadCount = 0;

        let mut vm: AnmVmView = unsafe { MaybeUninit::zeroed().assume_init() };
        vm.id = 123;
        vm.renderLayer = 4;
        vm.position.x = 7.0;

        AnmVmStartScript(&mut resource, &mut vm, 3);

        // Initialize ran, then the invalid script path memset the object.
        assert_eq!(vm.id, 0);
        assert_eq!(vm.renderLayer, 0);
        assert_eq!(vm.position.x, 0.0);
        assert_eq!(vm.scriptIndex, 0);
        assert_eq!(vm.glyphWidth, 0);
    }
}
