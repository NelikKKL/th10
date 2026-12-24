// Port of BulletPoolCreation.cpp.

use core::ffi::c_void;
use core::ptr::{self, null_mut};
use std::alloc::{alloc_zeroed, Layout};

use crate::AnmManager::g_AnmRenderManagerView;
use crate::BulletDraw::BulletManagerDrawCallback;
use crate::BulletManager::{
    g_GameOwnerBulletAnmErrorMessage, g_ScriptViewerBullets, BulletManagerUpdateCallback,
    BulletManagerView,
};
use crate::Chain::{g_Chain, Chain};
use crate::GameErrorContext::g_GameErrorContext;

impl BulletManagerView {
    // Target 0x00406060: the constructor clears the whole allocation and
    // publishes it as the ScriptViewer bullet owner.
    pub unsafe fn construct_at(this: *mut BulletManagerView) {
        ptr::write_bytes(
            this as *mut u8,
            0,
            core::mem::size_of::<BulletManagerView>(),
        );
        g_ScriptViewerBullets = this;
    }

    // Target 0x00405E20: the task chain is installed only after the bullet ANM
    // resource was actually preloaded. The two callbacks are registered with
    // priorities 20/29 and independent handles at +8/+0xC.
    pub unsafe fn Initialize(&mut self) -> i32 {
        let renderManager = g_AnmRenderManagerView;
        if renderManager.is_null() {
            // TODO: native dereferences g_AnmRenderManagerView directly.
            return -1;
        }
        self.bulletAnm = (*renderManager).PreloadAnm(7, "bullet.anm");
        if self.bulletAnm.is_null() {
            (*ptr::addr_of_mut!(g_GameErrorContext)).Log(g_GameOwnerBulletAnmErrorMessage);
            return -1;
        }
        self.bulletCursor = self.bullets.as_mut_ptr();
        self.bullets[2000].state = 5;

        let task = Chain::AllocElem(Some(BulletManagerUpdateCallback));
        (*task).arg = self as *mut BulletManagerView as *mut c_void;
        (*task).flags &= !2u32;
        if !g_Chain.is_null() {
            (*g_Chain).AddToCalcChain(task, 20);
        }
        self.updateTask = task;

        let task = Chain::AllocElem(Some(BulletManagerDrawCallback));
        (*task).arg = self as *mut BulletManagerView as *mut c_void;
        (*task).flags &= !2u32;
        if !g_Chain.is_null() {
            (*g_Chain).AddToDrawChain(task, 29);
        }
        self.drawTask = task;
        0
    }
}

// Target 0x00406060: allocate the complete game projectile manager, perform
// its native array construction and global publication, register tasks and
// on a failure run its existing real destructor and scalar delete.
pub fn CreateBulletManager() -> *mut BulletManagerView {
    let layout = Layout::new::<BulletManagerView>();
    // The native object is ~4 MiB on wasm32; allocate zeroed directly on the
    // heap to avoid building a temporary on the small wasm stack.
    let manager = unsafe { alloc_zeroed(layout) } as *mut BulletManagerView;
    if manager.is_null() {
        return null_mut();
    }
    unsafe {
        BulletManagerView::construct_at(manager);
        if (*manager).Initialize() != 0 {
            drop(Box::from_raw(manager));
            return null_mut();
        }
    }
    manager
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Platform::g_PlatformTestLock;

    #[test]
    fn create_bullet_manager_fails_without_render_manager() {
        let _guard = g_PlatformTestLock
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        unsafe {
            let previousRender = g_AnmRenderManagerView;
            let previousScriptViewer = g_ScriptViewerBullets;
            g_AnmRenderManagerView = null_mut();
            g_ScriptViewerBullets = null_mut();

            let manager = CreateBulletManager();
            assert!(manager.is_null());
            assert!(g_ScriptViewerBullets.is_null());

            g_AnmRenderManagerView = previousRender;
            g_ScriptViewerBullets = previousScriptViewer;
        }
    }
}
