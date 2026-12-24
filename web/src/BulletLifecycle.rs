// Port of BulletLifecycle.cpp.

use core::ptr;

use crate::AnmManager::g_AnmRenderManagerView;
use crate::BulletManager::BulletManagerView;

// TH10 0x405ED0..0x405EFC. The final array entry is explicitly set to state
// 5 after clearing all 2001 records; the surrounding draw buckets/count and
// loaded-resource pointer are outside that clear.
impl BulletManagerView {
    pub fn ResetPool(&mut self) {
        unsafe {
            let renderManager = g_AnmRenderManagerView;
            if !renderManager.is_null() {
                (*renderManager).MarkLoadedVmsForDeletion(self.bulletAnm);
            }
            ptr::write_bytes(
                self.bullets.as_mut_ptr(),
                0,
                self.bullets.len(),
            );
            self.bulletCursor = self.bullets.as_mut_ptr();
            self.bullets[2000].state = 5;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::BulletManager::g_ScriptViewerBullets;
    use crate::Platform::g_PlatformTestLock;
    use core::ptr::null_mut;
    use std::alloc::{alloc_zeroed, Layout};

    #[test]
    fn reset_pool_and_empty_manager_cycle() {
        let _guard = g_PlatformTestLock
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        unsafe {
            let previousRender = g_AnmRenderManagerView;
            let previousScriptViewer = g_ScriptViewerBullets;
            g_AnmRenderManagerView = null_mut();
            g_ScriptViewerBullets = null_mut();

            let layout = Layout::new::<BulletManagerView>();
            let manager = alloc_zeroed(layout) as *mut BulletManagerView;
            assert!(!manager.is_null());
            BulletManagerView::construct_at(manager);
            assert_eq!(g_ScriptViewerBullets, manager);

            (*manager).ResetPool();
            assert_eq!((*manager).bulletCursor, (*manager).bullets.as_mut_ptr());
            assert_eq!((*manager).bullets[2000].state, 5);
            assert_eq!((*manager).bullets[0].state, 0);

            // All-zero pool: no active bullets, UpdateBullets returns 1 and
            // does not invoke BulletUpdateRuntime/ExecuteScript.
            assert_eq!((*manager).UpdateBullets(), 1);
            assert_eq!((*manager).activeBulletCount, 0);
            for bucket in 0..6 {
                assert_eq!((*manager).DrawBucket(bucket), 1);
            }
            // Out-of-range script bucket is guarded (native reads flat memory).
            assert_eq!((*manager).DrawBucket(7), 1);

            // CancelBulletsInArea skips state 0/3 bullets and bullets outside
            // the (zero-sized) cancel area without creating effect VMs/items.
            (*manager).bullets[0].state = 1;
            (*manager).bullets[0].position.x = 1000.0;
            (*manager).bullets[0].position.y = 1000.0;
            assert_eq!((*manager).CancelBulletsInArea(0), 0);
            assert_eq!((*manager).bullets[0].flags, 0);

            drop(Box::from_raw(manager));
            assert!(g_ScriptViewerBullets.is_null());
            g_AnmRenderManagerView = previousRender;
            g_ScriptViewerBullets = previousScriptViewer;
        }
    }
}
