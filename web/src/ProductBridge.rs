// Port of ProductBridge.cpp.
//
// Product-build bridge for TH10 v1.00a whole-program link:
//   1. Placeholder-named cross-TU functions forwarded to their exact owners.
//   2. The four runtime chain callbacks (0x00420000, 0x004200D0, 0x0042BC30,
//      0x0042BE10) referenced by SupervisorModes.cpp and SptTest.cpp.
//   3. EnemyLaser virtual method dispatch (already implemented as inherent
//      methods on EnemyLaserConstructionBaseView / Type0StorageView /
//      Type1StorageView in EnemyLaser.rs, Laser*.rs and EnemyLaserLine.rs).
//   4. Cancel-effect helpers used by EnemyCancelManagerView::CancelAllBullets.

use core::ffi::c_void;
use core::ptr::{addr_of_mut, drop_in_place, null_mut};

use crate::AnmManager::{
    g_AnmRenderManagerView, g_Direct3DDevice, AnmColorView, AnmRenderManagerView,
};
use crate::AnmVmId::AnmVmIdView;
use crate::BulletManager::BulletManagerView;
use crate::Chain;
use crate::D3d9View::D3d9DeviceView;
use crate::Enemy::{g_EnemyCallbackCriticalSection, EnemyAnimationOwnerView};
use crate::EnemyGameState::EnemyGameStateView;
use crate::GameManager::{g_StageScriptGlobal4923A8, GameAdditionalChainView, GameChainOwnerView};
use crate::GameUiVmInterrupts::{GameUiSendVmInterrupt1, GameUiSendVmInterrupt2, GameUiVmTransitionView};
use crate::ItemManager::g_ItemManager;
use crate::Main::{g_MainSupervisorView, MainSupervisorView};
use crate::ScriptViewerOwners::{ScriptViewerBombOwnerView, ScriptViewerPopupOwnerView};
use crate::ScriptViewerWorker::ScriptViewerWorkerView;
use crate::SptTest::{g_SptTestView, SptTestView};
use crate::StageScript::StageCameraStateView;

// Re-exported EnemyLaser dispatch views (implementations live in EnemyLaser.rs
// and the Laser* modules; ProductBridge.cpp only forwards virtual slots).
pub use crate::EnemyLaser::{
    EnemyLaserConstructionBaseView, EnemyLaserType0CollisionView, EnemyLaserType0StorageView,
    EnemyLaserType1StorageView,
};

// ---------------------------------------------------------------------------
// 1. Placeholder-named functions forwarded to exact owners
// ---------------------------------------------------------------------------

// ProductBridge.cpp: GameCleanupLoader405620 -> ~ScriptViewerBombOwnerView().
pub unsafe fn GameCleanupLoader405620(owner: *mut GameChainOwnerView) {
    if !owner.is_null() {
        drop_in_place(owner as *mut ScriptViewerBombOwnerView);
    }
}

// ProductBridge.cpp: GameCreateLoaderOwner -> ScriptViewerCreateBomb().
pub unsafe fn GameCreateLoaderOwner() -> *mut c_void {
    crate::ScriptViewerBombCreate::ScriptViewerCreateBomb()
}

// ProductBridge.cpp: GameCleanupAnimation405F70 -> ~BulletManagerView().
pub unsafe fn GameCleanupAnimation405F70(owner: *mut GameChainOwnerView) {
    if !owner.is_null() {
        drop_in_place(owner as *mut BulletManagerView);
    }
}

// ProductBridge.cpp: GameCreateProjectilePool -> CreateBulletManager().
pub unsafe fn GameCreateProjectilePool() -> *mut c_void {
    crate::BulletPoolCreation::CreateBulletManager() as *mut c_void
}

// ProductBridge.cpp: ScriptViewerCreateBullets -> CreateBulletManager().
pub unsafe fn ScriptViewerCreateBullets() -> *mut c_void {
    crate::BulletPoolCreation::CreateBulletManager() as *mut c_void
}

// ProductBridge.cpp: GameCleanupOwner408AF0 -> ~EnemyGameStateView().
pub unsafe fn GameCleanupOwner408AF0(owner: *mut GameAdditionalChainView) {
    if !owner.is_null() {
        drop_in_place(owner as *mut EnemyGameStateView);
    }
}

// ProductBridge.cpp: GameCreateOwner408C90 -> CreateEnemyGameState().
pub unsafe fn GameCreateOwner408C90() -> *mut c_void {
    crate::EnemyGameStateLifecycle::CreateEnemyGameState() as *mut c_void
}

// ProductBridge.cpp: MainDrawLateCallback -> th10::leaf::Fn004200C0().
pub unsafe extern "C" fn MainDrawLateCallback(_arg: *mut c_void) -> i32 {
    crate::DecomphelpLeafAccessors::Fn004200C0()
}

// ProductBridge.cpp: MainAddedCallback -> GameInitializeRuntimeSystems().
pub unsafe extern "C" fn MainAddedCallback(_supervisor: *mut c_void) -> i32 {
    crate::GameStartupRuntime::GameInitializeRuntimeSystems()
}

// ProductBridge.cpp: GameStartSoundState -> GameUiSendVmInterrupt1.
pub unsafe fn GameStartSoundState(owner: *mut u8) {
    GameUiSendVmInterrupt1(owner as *mut GameUiVmTransitionView);
}

// ProductBridge.cpp: GameStopSoundState -> GameUiSendVmInterrupt2.
pub unsafe fn GameStopSoundState(owner: *mut u8) {
    GameUiSendVmInterrupt2(owner as *mut GameUiVmTransitionView);
}

// ProductBridge.cpp: GameCleanupOwner42B570 -> ~ScriptViewerPopupOwnerView().
pub unsafe fn GameCleanupOwner42B570(owner: *mut GameChainOwnerView) {
    if !owner.is_null() {
        drop_in_place(owner as *mut ScriptViewerPopupOwnerView);
    }
}

// GameManager.cpp declares `extern void *GameCreateOwner42B660();` whereas
// ScriptViewerPopupCreate.cpp defines `ScriptViewerPopupOwnerView *GameCreateOwner42B660()`.
// ScriptViewerCreatePopups forwards to the same owner.
pub unsafe fn ScriptViewerCreatePopups() -> *mut c_void {
    crate::ScriptViewerPopupCreate::GameCreateOwner42B660() as *mut c_void
}

// ProductBridge.cpp: MainReleaseTextResources -> TextReleaseFontResources().
pub unsafe fn MainReleaseTextResources() {
    crate::TextFontRelease::TextReleaseFontResources();
}

// ProductBridge.cpp: EnemyLoadAnimationResource ->
// reinterpret_cast<AnmRenderManagerView *>(owner)->PreloadAnm(index, path).
pub unsafe fn EnemyLoadAnimationResource(
    index: i32,
    owner: *mut EnemyAnimationOwnerView,
    path: *const u8,
) -> *mut c_void {
    if owner.is_null() {
        return null_mut();
    }
    let manager = owner as *mut AnmRenderManagerView;
    let path_string = if path.is_null() {
        String::new()
    } else {
        let mut len = 0usize;
        while *path.add(len) != 0 {
            len += 1;
        }
        String::from_utf8_lossy(core::slice::from_raw_parts(path, len)).into_owned()
    };
    (*manager).PreloadAnm(index, &path_string) as *mut c_void
}

// ProductBridge.cpp: MainInitializeControllerCaps / MainResetInput are already
// implemented in Main.rs; re-export instead of duplicating.
pub use crate::Main::{MainInitializeControllerCaps, MainResetInput};

// ---------------------------------------------------------------------------
// 2. Runtime callbacks (0x00420000, 0x004200D0, 0x0042BC30, 0x0042BE10)
// ---------------------------------------------------------------------------

// 0x00420000: MainDrawCallback.
pub unsafe extern "C" fn MainDrawCallback(supervisor_ptr: *mut c_void) -> i32 {
    let anm = g_AnmRenderManagerView;
    if !anm.is_null() {
        // Target resets the render-state cache in this exact order.
        (*anm).currentSprite = null_mut();
        (*anm).currentTexture = null_mut();
        (*anm).currentColorOperation = 0xff;
        (*anm).currentBlendMode = 3;
        (*anm).currentZWrite = 0xff;
        (*anm).currentCameraMode = 0xff;
        (*anm).currentTextureFilter = 0xff;
        (*anm).currentVertexShader = 0xff;
        (*anm).useMixColor = 0;
        (*anm).mixColor = AnmColorView::from_value(0x8080_8080u32);
        (*anm).screenShakeX = 0.0f32;
        (*anm).flushesThisFrame = 0;
    }

    if supervisor_ptr.is_null() {
        return 1;
    }
    let supervisor = supervisor_ptr as *mut MainSupervisorView;
    let supBytes = supervisor as *mut u8;
    // sup+0x26c: second MainCameraRecordView viewed as StageCameraStateView
    // (same prefix layout through the screen-shake fields at +0xe8/+0xec).
    let camera = core::ptr::addr_of_mut!((*supervisor).cameraRecords[1])
        as *mut StageCameraStateView;
    (*supervisor).activeViewport = core::ptr::addr_of_mut!((*supervisor).cameraRecords[1].prefix);
    (*camera).ConfigureCamera();

    let device = (*supervisor).d3dDevice as *mut D3d9DeviceView;
    if !device.is_null() {
        let viewport = core::ptr::addr_of!((*camera).viewport) as *const c_void;
        (*device).SetViewport(viewport);
    }
    (*supervisor).viewportConfigured = 1;

    // IDirect3DDevice9::Clear (vtable +0xAC): flags=1 (D3DCLEAR_TARGET),
    // color from g_StageScriptGlobal4923A8, z=1.0, stencil=0.
    let d3dDev = g_Direct3DDevice;
    if !d3dDev.is_null() {
        let vtable = (*d3dDev).vtable;
        if !vtable.is_null() {
            if let Some(clear) = (*vtable).Clear {
                clear(
                    d3dDev,
                    0,
                    core::ptr::null(),
                    1,
                    g_StageScriptGlobal4923A8 as u32,
                    1.0f32,
                    0,
                );
            }
        }
    }
    let _ = supBytes;
    1
}

// 0x004200D0: MainDrawFinalCallback.
pub unsafe extern "C" fn MainDrawFinalCallback(_arg: *mut c_void) -> i32 {
    let anm = g_AnmRenderManagerView;
    if !anm.is_null() {
        (*anm).FlushVertexBuffer();
    }
    crate::StageCameraDefaults::g_StagePublishedCamera.value0E8 = 0.0f32;
    crate::StageCameraDefaults::g_StagePublishedCamera.value0EC = 0.0f32;
    1
}

// 0x0042BC30: SptTestCleanupOwner42BC30.
pub unsafe extern "C" fn SptTestCleanupOwner42BC30(view: *mut SptTestView) {
    if view.is_null() {
        return;
    }
    (*view).ClearScriptNames();

    let elem0 = (*view).updateTask;
    if !elem0.is_null() {
        let cs = addr_of_mut!(g_EnemyCallbackCriticalSection) as *mut crate::Platform::CRITICAL_SECTION;
        crate::Platform::EnterCriticalSection(&mut *cs);
        Chain::g_ChainNestCounter = Chain::g_ChainNestCounter.wrapping_add(1);
        if !Chain::g_Chain.is_null() {
            (*Chain::g_Chain).UnregisterElem(elem0);
        }
        crate::Platform::LeaveCriticalSection(&mut *cs);
        Chain::g_ChainNestCounter = Chain::g_ChainNestCounter.wrapping_sub(1);
    }

    let elem1 = (*view).drawTask;
    if !elem1.is_null() {
        let cs = addr_of_mut!(g_EnemyCallbackCriticalSection) as *mut crate::Platform::CRITICAL_SECTION;
        crate::Platform::EnterCriticalSection(&mut *cs);
        Chain::g_ChainNestCounter = Chain::g_ChainNestCounter.wrapping_add(1);
        if !Chain::g_Chain.is_null() {
            (*Chain::g_Chain).UnregisterElem(elem1);
        }
        crate::Platform::LeaveCriticalSection(&mut *cs);
        Chain::g_ChainNestCounter = Chain::g_ChainNestCounter.wrapping_sub(1);
    }

    // +0x2e0 scriptData: C++ free(). No Rust producer exists yet (SptTestLoad
    // callback is still unported), so only clear the slot.
    if !(*view).scriptData.is_null() {
        // TODO(Rust allocator): free scriptData via the allocation owner once
        // SptTestLoadCallback allocates it.
        (*view).scriptData = null_mut();
    }

    // +0x2d8 scriptDatabase: free subroutines (+0x8c) then delete the object.
    let database = (*view).scriptDatabase;
    if !database.is_null() {
        if !(*database).subroutines.is_null() {
            // TODO(Rust allocator): free the EclVmSubroutineEntry array with the
            // count used by the ECL loader; currently only clear the pointer.
            (*database).subroutines = null_mut();
        }
        drop(Box::from_raw(database));
        (*view).scriptDatabase = null_mut();
    }

    // +0x2dc activeVm: virtual deleting destructor Delete(1).
    let active_vm = (*view).activeVm;
    if !active_vm.is_null() {
        drop(Box::from_raw(active_vm));
        (*view).activeVm = null_mut();
    }

    // AnmRenderManagerView::loadedAnms[7] (+0x3ad088) and [6] (+0x3ad084).
    let anm = g_AnmRenderManagerView;
    if !anm.is_null() {
        let slot0 = (*anm).loadedAnms[7];
        if !slot0.is_null() {
            (*slot0).Release();
            drop(Box::from_raw(slot0));
            (*anm).loadedAnms[7] = null_mut();
        }
        let slot1 = (*anm).loadedAnms[6];
        if !slot1.is_null() {
            (*slot1).Release();
            drop(Box::from_raw(slot1));
            (*anm).loadedAnms[6] = null_mut();
        }
    }

    g_SptTestView = null_mut();
    (*view).worker.Stop();
}

// 0x0042BE10: SptTestLoadCallback.
pub unsafe extern "C" fn SptTestLoadCallback() -> i32 {
    if !g_SptTestView.is_null() {
        (*g_SptTestView).RegisterTasks();
    }
    0
}

// ---------------------------------------------------------------------------
// 3. EnemyLaser virtual method dispatch
// ---------------------------------------------------------------------------
//
// The vtables 0x46DAB0 / 0x46DA60 / 0x46DA10 are already modelled by inherent
// methods in EnemyLaser.rs:
//   EnemyLaserConstructionBaseView::{RunCommands, ApplyRequest, Update, Draw,
//       Unlink, Clear, CheckBox, CheckCircle, CheckPoint, Motion*, Bounce}
//   EnemyLaserType0StorageView::{RunCommands, ApplyRequest, Update, Draw,
//       Unlink, Clear, CheckBox, CheckCircle, CheckPoint, Motion0010,
//       Motion0040, Bounce}
//   EnemyLaserType1StorageView::{ApplyRequest, Update, Draw, Unlink, Clear,
//       CheckBox, CheckCircle, CheckPoint} (CheckPoint is 0x0041F670 in
//       EnemyLaser.rs)
// The base leaf motions Fn0041BEF0/10/20/90/A0/B0/C0/D0/E0/F0/1C000/1C010/
// 1C020 are empty-return-0/void leaves and the Type0/Type1 Unlink leaves
// Fn0041D870/Fn0041EAF0 return 0; both are implemented by those methods and
// by DecomphelpLeafAccessors.rs. No duplicate impls are emitted here.

// ---------------------------------------------------------------------------
// 4. Cancel-effect helpers referenced by EnemyCancelManagerView::CancelAllBullets
// ---------------------------------------------------------------------------

pub unsafe fn EnemySpawnCancelEffect(
    position: *mut f32,
    kind: i32,
    color: i32,
    angle: f32,
    scale: f32,
) {
    let manager = g_ItemManager;
    if !manager.is_null() {
        (*manager).Spawn(
            position as *const crate::AnmManager::AnmFloat3View,
            kind,
            color as u32,
            angle,
            scale,
        );
    }
}

pub unsafe fn EnemyCreateCancelVm(resource: *mut c_void) -> *mut i32 {
    static mut s_vmId: i32 = 0;
    let _ = resource;
    s_vmId = 0;
    addr_of_mut!(s_vmId)
}

pub unsafe fn EnemyResolveCancelVm(id: i32) -> i32 {
    let manager = g_AnmRenderManagerView;
    if manager.is_null() {
        return 0;
    }
    let vmId = AnmVmIdView::from_value(id);
    let vm = (*manager).FindVm(vmId);
    vm as usize as i32
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cancel_vm_create_resets_and_returns_slot() {
        unsafe {
            let first = EnemyCreateCancelVm(null_mut());
            assert!(!first.is_null());
            *first = 42;
            let second = EnemyCreateCancelVm(null_mut());
            assert_eq!(first, second);
            assert_eq!(*second, 0);
        }
    }

    #[test]
    fn resolve_cancel_vm_without_manager_returns_zero() {
        let _guard = crate::Platform::g_PlatformTestLock
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        unsafe {
            let previous = g_AnmRenderManagerView;
            g_AnmRenderManagerView = null_mut();
            assert_eq!(EnemyResolveCancelVm(1), 0);
            g_AnmRenderManagerView = previous;
        }
    }

    #[test]
    fn spawn_cancel_effect_without_item_manager_is_noop() {
        let _guard = crate::Platform::g_PlatformTestLock
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        unsafe {
            let previous = g_ItemManager;
            g_ItemManager = null_mut();
            let mut position = [1.0f32, 2.0f32, 3.0f32];
            EnemySpawnCancelEffect(position.as_mut_ptr(), 8, -1, -1.5707964f32, 0.6f32);
            g_ItemManager = previous;
        }
    }

    #[test]
    fn main_draw_late_callback_returns_leaf_value() {
        unsafe {
            assert_eq!(MainDrawLateCallback(null_mut()), 1);
        }
    }
}
