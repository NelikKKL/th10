// Port of BulletDraw.cpp.

use core::ffi::c_void;

use crate::AnmManager::{g_AnmRenderManagerView, AddNormalizeAngle, AnmVmView};
use crate::BulletManager::{
    g_BulletDrawWorldOffsetX, g_BulletDrawWorldOffsetY, BulletUpdateGatePointer, BulletManagerView,
};

// Native target-read float operands in the shared game constant pool:
//   g_BulletDrawWorldOffsetX = +224.0f, g_BulletDrawWorldOffsetY = +16.0f
// (defined in BulletManager.rs from ProductData.asm).
//
// _ReadWriteBarrier() ordering in the original is a compiler-only fence before
// reading the next volatile word; Rust field accesses are already ordered
// against the volatile reads modelled here.

// Target 0x004066E0, complete 134-byte draw-bucket owner.
impl BulletManagerView {
    pub fn DrawBucket(&mut self, bucketIndex: i32) -> i32 {
        unsafe {
            let this = self as *mut BulletManagerView;
            if bucketIndex < 0 || bucketIndex >= 6 {
                // Retail reads a flat Win32 address word even when a
                // script-derived bucket number exceeds the declared array;
                // guard the index so Rust stays memory-safe.
                return 1;
            }
            let mut bullet = (*this).drawBucketHeads[bucketIndex as usize];
            while !bullet.is_null() {
                let worldX = (*bullet).position.x;
                let worldY = (*bullet).position.y;
                let worldZ = (*bullet).position.z;
                let angle = (*bullet).angle;
                {
                    let vm = &mut (*bullet).vm;
                    vm.position.x = worldX + g_BulletDrawWorldOffsetX;
                    vm.position.y = worldY + g_BulletDrawWorldOffsetY;
                    // The original writes both float offsets before loading the Z word.
                    vm.position.z = worldZ;
                    // The original tests the flags DWORD after publishing X/Y/Z.
                    if (vm.flags35C & 0x08000000u32) != 0 {
                        vm.rotation.z = AddNormalizeAngle(angle, 1.5707964f32);
                        vm.flags35C |= 4u32;
                    }
                    if !g_AnmRenderManagerView.is_null() {
                        (*g_AnmRenderManagerView).Draw(vm as *mut AnmVmView);
                    }
                }
                bullet = (*bullet).nextInDrawBucket;
            }
            1
        }
    }
}

// Target 0x004067A0: registered draw chain callback over all six buckets.
pub unsafe extern "C" fn BulletManagerDrawCallback(arg: *mut c_void) -> i32 {
    let manager = arg as *mut BulletManagerView;
    let gate = BulletUpdateGatePointer();
    if gate.is_null() || ((*gate).flags58 & 4u32) == 0 {
        if !manager.is_null() {
            for bucket in 0..6 {
                (*manager).DrawBucket(bucket);
            }
        }
    }
    1
}

