// Port of EnemyLaserManager.cpp.

use core::ffi::c_void;
use core::ptr::null_mut;
use std::alloc::{alloc_zeroed, Layout};

use crate::AnmManager::g_AnmRenderManagerView;
use crate::Chain::{g_Chain, Chain};
use crate::EnemyLaser::{
    EnemyLaserCommonStorageView, EnemyLaserConstructionBaseView, EnemyLaserDeleteNode,
    EnemyLaserManagerStorageView,
};
use crate::EnemyLaserUpdateList::{EnemyLaserDrawCallback, EnemyLaserUpdateCallback};
use crate::GameErrorContext::g_GameErrorContext;
use crate::Gui::{g_EnemyLaserManager, GameChainOwnerView};
use crate::Main::g_MainSupervisorView;
use crate::Platform::{EnterCriticalSection, LeaveCriticalSection};

impl EnemyLaserManagerStorageView {
    // Target 0x0041C0B0: Initialize
    pub unsafe fn Initialize(&mut self) -> i32 {
        let this = self as *mut EnemyLaserManagerStorageView;
        let renderManager = g_AnmRenderManagerView;
        if renderManager.is_null() {
            return -1;
        }
        (*this).effectResource = (*renderManager).PreloadAnm(7, "bullet.anm");
        if (*this).effectResource.is_null() {
            (*core::ptr::addr_of_mut!(g_GameErrorContext))
                .Log(crate::BulletManager::g_GameOwnerBulletAnmErrorMessage);
            return -1;
        }

        let task = Chain::AllocElem(Some(EnemyLaserUpdateCallback));
        (*task).flags &= !2u32;
        let chain = g_Chain;
        (*task).arg = this as *mut c_void;
        if !chain.is_null() {
            (*chain).AddToCalcChain(task, 0x13);
        }
        (*this).updateTask = task;

        let task = Chain::AllocElem(Some(EnemyLaserDrawCallback));
        (*task).flags &= !2u32;
        let chain = g_Chain;
        (*task).arg = this as *mut c_void;
        if !chain.is_null() {
            (*chain).AddToDrawChain(task, 0x1b);
        }
        (*this).drawTask = task;

        (*this).tail = core::ptr::addr_of_mut!((*this).sentinel)
            as *mut EnemyLaserConstructionBaseView
            as *mut EnemyLaserCommonStorageView;
        0
    }
}

// Target 0x0041C1C0: GameCleanupLinked41C1C0
pub unsafe fn GameCleanupLinked41C1C0(owner: *mut GameChainOwnerView) {
    let manager = owner as *mut EnemyLaserManagerStorageView;
    if manager.is_null() {
        g_EnemyLaserManager = null_mut();
        return;
    }
    let supervisor = core::ptr::addr_of_mut!(g_MainSupervisorView);

    let mut task = (*manager).updateTask;
    let mut chain = g_Chain;
    if !task.is_null() {
        EnterCriticalSection(&mut (*supervisor).criticalSections[0]);
        (*supervisor).criticalSectionLockCounts[0] =
            (*supervisor).criticalSectionLockCounts[0].wrapping_add(1);
        if !chain.is_null() {
            (*chain).UnregisterElem(task);
        }
        LeaveCriticalSection(&mut (*supervisor).criticalSections[0]);
        (*supervisor).criticalSectionLockCounts[0] =
            (*supervisor).criticalSectionLockCounts[0].wrapping_sub(1);
    }
    task = (*manager).drawTask;
    chain = g_Chain;
    if !task.is_null() {
        EnterCriticalSection(&mut (*supervisor).criticalSections[0]);
        (*supervisor).criticalSectionLockCounts[0] =
            (*supervisor).criticalSectionLockCounts[0].wrapping_add(1);
        if !chain.is_null() {
            (*chain).UnregisterElem(task);
        }
        LeaveCriticalSection(&mut (*supervisor).criticalSections[0]);
        (*supervisor).criticalSectionLockCounts[0] =
            (*supervisor).criticalSectionLockCounts[0].wrapping_sub(1);
    }

    let mut node = (*manager).sentinel.next;
    while !node.is_null() {
        let savedNext = (*node).next;
        let base = node as *mut EnemyLaserConstructionBaseView;
        (*base).Unlink();
        (*(*node).previous).next = (*node).next;
        if !(*node).next.is_null() {
            (*(*node).next).previous = (*node).previous;
        }
        EnemyLaserDeleteNode(base);
        node = savedNext;
    }
    g_EnemyLaserManager = null_mut();
}

// Target 0x0041C290: GameCreateOwner41C290
pub unsafe fn GameCreateOwner41C290() -> *mut c_void {
    let layout = Layout::new::<EnemyLaserManagerStorageView>();
    let manager = alloc_zeroed(layout) as *mut EnemyLaserManagerStorageView;
    if manager.is_null() {
        return null_mut();
    }
    EnemyLaserManagerStorageView::construct_at(manager);
    if (*manager).Initialize() != 0 {
        GameCleanupLinked41C1C0(manager as *mut GameChainOwnerView);
        drop(Box::from_raw(manager));
        return null_mut();
    }
    manager as *mut c_void
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cleanup_with_empty_manager_unlinks_and_clears_global() {
        unsafe {
            let manager = Box::into_raw(Box::new(EnemyLaserManagerStorageView::zeroed()));
            (*manager).updateTask = null_mut();
            (*manager).drawTask = null_mut();
            (*manager).tail = core::ptr::addr_of_mut!((*manager).sentinel)
                as *mut EnemyLaserConstructionBaseView
                as *mut EnemyLaserCommonStorageView;
            g_EnemyLaserManager = manager as *mut c_void;
            GameCleanupLinked41C1C0(manager as *mut GameChainOwnerView);
            assert!(g_EnemyLaserManager.is_null());
            drop(Box::from_raw(manager));
        }
    }
}
