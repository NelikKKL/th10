// Port of ResultMenuLifecycle.cpp.
//
// ResultMenuView constructor (target 0x4220E0), Initialize (0x422150),
// GameCreateController (0x422360), ResultMenuMarkTasks422200 (0x422200) and
// the scheduler update callback adapter (0x422A90).

use core::ffi::c_void;
use core::ptr::{null_mut, write_bytes};

use crate::Chain::ChainElem;
use crate::Gui::{g_GameOwner477830, GameChainOwnerView};
use crate::ResultMenu::ResultMenuView;

// Original 0x422A90 adapts the update callback to ResultMenuUpdate (0x4223F0).
// ResultMenuUpdate's C++ body is in FrontEnd.cpp and is currently a
// TODO(FrontEnd.cpp) stub in ResultMenu.rs.
pub unsafe extern "C" fn ResultMenuUpdateCallback(owner: *mut c_void) -> i32 {
    crate::ResultMenu::ResultMenuUpdate(owner as *mut ResultMenuView)
}

// Target 0x422AA0 adapter, already declared in ResultMenu.hpp.
unsafe extern "C" fn result_menu_draw_rows_chain_callback(owner: *mut c_void) -> i32 {
    crate::ResultMenu::ResultMenuDrawRowsCallback(owner as *mut ResultMenuView)
}

impl ResultMenuView {
    // Original 0x4220E0: the observed clear spans all 0x2c8 bytes; it must not
    // be reduced to selected member initialization.
    pub unsafe fn construct_at(this: *mut ResultMenuView) {
        write_bytes(this, 0, 1);
        (*this).unknown000 |= 2;
        g_GameOwner477830 = this as *mut GameChainOwnerView;
    }

    // Original 0x422150: both frame callbacks are registered, then the timer
    // is reset.
    pub unsafe fn Initialize(&mut self) -> i32 {
        let this = self as *mut ResultMenuView;
        let chain = crate::Chain::g_Chain;

        let elem = crate::Chain::Chain::AllocElem(Some(ResultMenuUpdateCallback));
        (*elem).set_pendingRemoval(false);
        (*elem).arg = this as *mut c_void;
        if !chain.is_null() {
            (*chain).AddToCalcChain(elem, 9);
        }
        (*this).updateTask = elem;

        let elem = crate::Chain::Chain::AllocElem(Some(result_menu_draw_rows_chain_callback));
        (*elem).arg = this as *mut c_void;
        (*elem).set_pendingRemoval(false);
        if !chain.is_null() {
            (*chain).AddToDrawChain(elem, 46);
        }
        (*this).drawTask = elem;

        (*this).timer.SetCurrent(0);
        0
    }
}

// Original 0x422360 calls the actual constructor, initializer and the
// separately reviewed controller cleanup. Preserve the retail null-allocation
// branch, not an invented failure success path.
pub unsafe fn GameCreateController() -> *mut c_void {
    let owner = Box::into_raw(Box::new(ResultMenuView::zeroed()));
    ResultMenuView::construct_at(owner);
    if (*owner).Initialize() != 0 {
        crate::ResultMenuCleanup::GameCleanupController422220(owner as *mut GameChainOwnerView);
        drop(Box::from_raw(owner));
        return null_mut();
    }
    owner as *mut c_void
}

// Target 0x00422200: mark both frame callback elements for removal.
pub unsafe fn ResultMenuMarkTasks422200(owner: *mut ResultMenuView) {
    if owner.is_null() {
        return;
    }
    if !(*owner).updateTask.is_null() {
        (*(*owner).updateTask).set_pendingRemoval(true);
    }
    if !(*owner).drawTask.is_null() {
        (*(*owner).drawTask).set_pendingRemoval(true);
    }
}

// Keep ChainElem referenced for consumers that only need the type re-export.
pub type ResultMenuChainElem = *mut ChainElem;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Chain::{g_Chain, Chain};
    use crate::Platform::g_PlatformTestLock;

    fn lock() -> std::sync::MutexGuard<'static, ()> {
        g_PlatformTestLock
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    #[test]
    fn constructor_sets_flag_and_publishes_owner() {
        let _guard = lock();
        unsafe {
            let previous_owner = g_GameOwner477830;
            let mut menu = ResultMenuView::zeroed();
            let ptr = &mut menu as *mut ResultMenuView;
            ResultMenuView::construct_at(ptr);
            assert_eq!(menu.unknown000, 2);
            assert_eq!(g_GameOwner477830, ptr as *mut GameChainOwnerView);
            g_GameOwner477830 = previous_owner;
        }
    }

    #[test]
    fn mark_tasks_sets_pending_removal_on_both() {
        let mut update = ChainElem {
            prio: 0,
            flags: 0,
            callback: None,
            addedCallback: None,
            deletedCallback: None,
            self_: null_mut(),
            next: null_mut(),
            prev: null_mut(),
            arg: null_mut(),
        };
        let mut draw = ChainElem {
            prio: 0,
            flags: 0,
            callback: None,
            addedCallback: None,
            deletedCallback: None,
            self_: null_mut(),
            next: null_mut(),
            prev: null_mut(),
            arg: null_mut(),
        };
        let mut menu = ResultMenuView::zeroed();
        menu.updateTask = &mut update as *mut ChainElem;
        menu.drawTask = &mut draw as *mut ChainElem;
        unsafe {
            ResultMenuMarkTasks422200(&mut menu as *mut ResultMenuView);
        }
        assert_ne!(update.flags & 2, 0);
        assert_ne!(draw.flags & 2, 0);
        // Null fields are skipped.
        let mut empty = ResultMenuView::zeroed();
        unsafe {
            ResultMenuMarkTasks422200(&mut empty as *mut ResultMenuView);
        }
    }

    #[test]
    fn initialize_registers_callbacks_and_cleanup_unregisters() {
        let _guard = lock();
        unsafe {
            let previous_chain = g_Chain;
            let previous_owner = g_GameOwner477830;
            let previous_manager = crate::AnmManager::g_AnmRenderManagerView;
            crate::AnmManager::g_AnmRenderManagerView = null_mut();

            let mut chain = Box::new(Chain::new());
            g_Chain = &mut *chain as *mut Chain;

            let mut menu = ResultMenuView::zeroed();
            let ptr = &mut menu as *mut ResultMenuView;
            ResultMenuView::construct_at(ptr);
            assert_eq!((*ptr).Initialize(), 0);
            assert!(!menu.updateTask.is_null());
            assert!(!menu.drawTask.is_null());
            assert_eq!((*menu.updateTask).prio, 9);
            assert_eq!((*menu.drawTask).prio, 46);
            assert!((*menu.updateTask).callback.is_some());
            assert!((*menu.drawTask).callback.is_some());
            assert_eq!(menu.timer.current, 0);

            crate::ResultMenuCleanup::GameCleanupController422220(
                ptr as *mut GameChainOwnerView,
            );
            // Cleanup clears the published owner slot and the auxiliary VM id.
            assert!(g_GameOwner477830.is_null());
            assert_eq!(menu.auxiliaryVm.value, 0);
            // Both elements were unregistered (heap-allocated elements are
            // dropped by UnregisterElem).
            menu.updateTask = null_mut();
            menu.drawTask = null_mut();

            g_Chain = previous_chain;
            g_GameOwner477830 = previous_owner;
            crate::AnmManager::g_AnmRenderManagerView = previous_manager;
        }
    }
}
