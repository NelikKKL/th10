// Port of AnmVmVertexBuffer.cpp.
//
// Target 0x0040B250..0x0040B28B: the native caller supplies the ANM VM in ECX
// and eleven dwords (44 bytes) of vertex data in EDX. The function stores a
// copy in a fresh 44-byte allocation (vm->generatedVertices) and mirrors the
// first three stored dwords into vm->positionOffset (+0x340..+0x348).

use core::ffi::c_void;

use crate::AnmManager::{AnmFloat3View, AnmVmView};

// AnmManager.cpp / AnmVmVertexBuffer.cpp: InstallAnmVmVertexBuffer
pub unsafe fn InstallAnmVmVertexBuffer(vm: *mut AnmVmView, vertices: *const u32) -> i32 {
    if vm.is_null() || vertices.is_null() {
        return 0;
    }

    let layout = std::alloc::Layout::from_size_align(44, 8).unwrap();
    let stored = std::alloc::alloc(layout);
    if stored.is_null() {
        return 0;
    }
    core::ptr::copy_nonoverlapping(vertices as *const u8, stored, 44);
    (*vm).generatedVertices = stored as *mut c_void;

    // These three words are at +0x340..+0x348 in the existing VM layout.
    // Copy them through a byte pointer to avoid assuming alignment of the raw
    // allocation relative to the destination field.
    let mut positionOffset = AnmFloat3View::new();
    core::ptr::copy_nonoverlapping(
        stored,
        &mut positionOffset as *mut AnmFloat3View as *mut u8,
        12,
    );
    (*vm).positionOffset = positionOffset;
    0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn install_copies_vertices_and_position_offset() {
        unsafe {
            let mut vm: AnmVmView = core::mem::zeroed();
            vm.activeSpriteIndex = -1;
            let mut words = [0u32; 11];
            words[0] = 0x3f80_0000; // 1.0f
            words[1] = 0x4000_0000; // 2.0f
            words[2] = 0x4040_0000; // 3.0f
            words[3] = 0x1111_2222;
            words[10] = 0xdead_beef;

            assert_eq!(InstallAnmVmVertexBuffer(&mut vm, words.as_ptr()), 0);
            assert!(!vm.generatedVertices.is_null());
            assert_eq!(vm.positionOffset.x, 1.0f32);
            assert_eq!(vm.positionOffset.y, 2.0f32);
            assert_eq!(vm.positionOffset.z, 3.0f32);
            let stored = vm.generatedVertices as *const u32;
            assert_eq!(*stored.add(0), 0x3f80_0000);
            assert_eq!(*stored.add(3), 0x1111_2222);
            assert_eq!(*stored.add(10), 0xdead_beef);

            // Release the raw 44-byte allocation (no Drop frees it yet).
            let layout = std::alloc::Layout::from_size_align(44, 8).unwrap();
            std::alloc::dealloc(vm.generatedVertices as *mut u8, layout);
            vm.generatedVertices = core::ptr::null_mut();
        }
    }
}
