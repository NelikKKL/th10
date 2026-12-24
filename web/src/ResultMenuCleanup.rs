// TH10 0x422220: independent ResultMenu lifecycle teardown
// (ResultMenuCleanup.cpp).

use core::ptr::{addr_of_mut, null_mut};

use crate::AnmManager::{g_AnmRenderManagerView, AnmVmView};
use crate::AnmVmId::AnmVmIdView;
use crate::Gui::{g_GameOwner477830, GameChainOwnerView};
use crate::Main::g_MainSupervisorView;
use crate::Platform;
use crate::ResultMenu::ResultMenuView;

// Original receiver is supplied on the stack; never change the RET 4 ABI.
pub unsafe fn GameCleanupController422220(opaque: *mut GameChainOwnerView) {
    let owner = opaque as *mut ResultMenuView;
    if owner.is_null() {
        return;
    }
    let supervisor = addr_of_mut!(g_MainSupervisorView);

    let mut task = (*owner).updateTask;
    let mut chain = crate::Chain::g_Chain;
    if !task.is_null() {
        Platform::EnterCriticalSection(&mut (*supervisor).criticalSections[0]);
        (*supervisor).criticalSectionLockCounts[0] =
            (*supervisor).criticalSectionLockCounts[0].wrapping_add(1);
        if !chain.is_null() {
            (*chain).UnregisterElem(task);
        }
        Platform::LeaveCriticalSection(&mut (*supervisor).criticalSections[0]);
        (*supervisor).criticalSectionLockCounts[0] =
            (*supervisor).criticalSectionLockCounts[0].wrapping_sub(1);
    }

    task = (*owner).drawTask;
    chain = crate::Chain::g_Chain;
    if !task.is_null() {
        Platform::EnterCriticalSection(&mut (*supervisor).criticalSections[0]);
        (*supervisor).criticalSectionLockCounts[0] =
            (*supervisor).criticalSectionLockCounts[0].wrapping_add(1);
        if !chain.is_null() {
            (*chain).UnregisterElem(task);
        }
        Platform::LeaveCriticalSection(&mut (*supervisor).criticalSections[0]);
        (*supervisor).criticalSectionLockCounts[0] =
            (*supervisor).criticalSectionLockCounts[0].wrapping_sub(1);
    }

    for i in 0..25 {
        let replay = (*owner).replayFiles[i];
        if !replay.is_null() {
            drop(Box::from_raw(replay));
        }
    }

    let manager = g_AnmRenderManagerView;
    if !manager.is_null() {
        let vm = (*manager).FindVm(AnmVmIdView::from_value((*owner).auxiliaryVm.value));
        if !vm.is_null() {
            const DELETION_FLAG: u32 = 0x0400_0000u32;
            (*vm).flags35C |= DELETION_FLAG;
            if (*vm).layerNode.previous.is_null() {
                let mut node = (*vm).layerNode.next;
                while !node.is_null() {
                    let child = (*node).owner as *mut AnmVmView;
                    if !child.is_null() {
                        (*child).flags35C |= DELETION_FLAG;
                    }
                    node = (*node).next;
                }
            }
        }
    }
    (*owner).auxiliaryVm.value = 0;
    g_GameOwner477830 = null_mut();
}
