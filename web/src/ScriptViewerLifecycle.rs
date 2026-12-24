// Port of ScriptViewerLifecycle.cpp.
//
// Destructors for ScriptViewerBombOwnerView / ScriptViewerPopupOwnerView and
// the observed nullable release entries used by ScriptViewerView.
// BulletManagerView::~BulletManagerView (also defined in this source file) is
// already ported as `impl Drop for BulletManagerView` in BulletManager.rs and
// is deliberately not duplicated here.

use core::ffi::c_void;
use core::ptr::null_mut;

use crate::BulletManager::BulletManagerView;
use crate::Chain::ChainElem;
use crate::Enemy::EnemyManagerView;
use crate::Gui::{GuiView, g_GuiView};
use crate::ItemManager::ItemManagerView;
use crate::ScriptViewerOwners::{
    ScriptViewerBombOwnerView, ScriptViewerDeleteOwned, ScriptViewerPopupOwnerView,
};

// Original helper repeated in every destructor:
//   EnterCriticalSection(&g_MainSupervisorView.criticalSections[0]);
//   ++g_MainSupervisorView.criticalSectionLockCounts[0];
//   chain->UnregisterElem(task);
//   LeaveCriticalSection(...); --g_MainSupervisorView.criticalSectionLockCounts[0];
pub(crate) unsafe fn ScriptViewerUnregisterChainTask(task: *mut ChainElem) {
    if task.is_null() {
        return;
    }
    let chain = crate::Chain::g_Chain;
    let supervisor = core::ptr::addr_of_mut!(crate::Main::g_MainSupervisorView);
    crate::Platform::EnterCriticalSection(&mut (*supervisor).criticalSections[0]);
    (*supervisor).criticalSectionLockCounts[0] =
        (*supervisor).criticalSectionLockCounts[0].wrapping_add(1);
    if !chain.is_null() {
        (*chain).UnregisterElem(task);
    }
    crate::Platform::LeaveCriticalSection(&mut (*supervisor).criticalSections[0]);
    (*supervisor).criticalSectionLockCounts[0] =
        (*supervisor).criticalSectionLockCounts[0].wrapping_sub(1);
}

impl Drop for ScriptViewerBombOwnerView {
    // ScriptViewerLifecycle.cpp: ScriptViewerBombOwnerView::~ScriptViewerBombOwnerView
    fn drop(&mut self) {
        unsafe {
            ScriptViewerUnregisterChainTask(self.updateTask);
            ScriptViewerUnregisterChainTask(self.drawTask);
            crate::ScriptViewerOwners::g_ScriptViewerBomb = null_mut();
        }
    }
}

impl Drop for ScriptViewerPopupOwnerView {
    // ScriptViewerLifecycle.cpp: ScriptViewerPopupOwnerView::~ScriptViewerPopupOwnerView
    fn drop(&mut self) {
        unsafe {
            ScriptViewerUnregisterChainTask(self.updateTask);
            ScriptViewerUnregisterChainTask(self.drawTask);
            crate::ScriptViewerOwners::g_ScriptViewerPopups = null_mut();
        }
    }
}

// Separate observed nullable delete entries.
// ScriptViewerLifecycle.cpp: ScriptViewerReleaseGui
pub unsafe fn ScriptViewerReleaseGui(owner: *mut GuiView) {
    if owner.is_null() {
        return;
    }
    // ScriptViewerDeleteOwned(owner) == ~GuiView() + operator delete.
    // TODO(Gui.cpp): ~GuiView resource/callback cleanup is owned by Gui.rs;
    // when GuiView gets a Drop impl it runs through Box::from_raw below.
    drop(Box::from_raw(owner));
    g_GuiView = null_mut();
}

// ScriptViewerLifecycle.cpp: ScriptViewerReleasePlayer
pub unsafe fn ScriptViewerReleasePlayer(owner: *mut crate::Player::Player) {
    if owner.is_null() {
        return;
    }
    // Player::~Player() is an explicit destructor method (Player.rs), not Drop.
    crate::Player::Player::destructor(owner);
    drop(Box::from_raw(owner));
}

// ScriptViewerLifecycle.cpp: ScriptViewerReleaseBullets
pub unsafe fn ScriptViewerReleaseBullets(owner: *mut BulletManagerView) {
    ScriptViewerDeleteOwned(owner);
}

// ScriptViewerLifecycle.cpp: ScriptViewerReleaseBomb
pub unsafe fn ScriptViewerReleaseBomb(owner: *mut c_void) {
    ScriptViewerDeleteOwned(owner as *mut ScriptViewerBombOwnerView);
}

// ScriptViewerLifecycle.cpp: ScriptViewerReleaseItems
pub unsafe fn ScriptViewerReleaseItems(owner: *mut ItemManagerView) {
    ScriptViewerDeleteOwned(owner);
}

// ScriptViewerLifecycle.cpp: ScriptViewerReleasePopups
pub unsafe fn ScriptViewerReleasePopups(owner: *mut c_void) {
    ScriptViewerDeleteOwned(owner as *mut ScriptViewerPopupOwnerView);
}

// ScriptViewerLifecycle.cpp: ScriptViewerReleaseEnemies
pub unsafe fn ScriptViewerReleaseEnemies(owner: *mut EnemyManagerView) {
    ScriptViewerDeleteOwned(owner);
}
