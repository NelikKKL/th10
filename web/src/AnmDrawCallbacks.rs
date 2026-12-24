// Port of AnmDrawCallbacks.cpp.
//
// Chain callbacks registered for the ANM render manager: primary/secondary
// VM update adapters, per-layer draw callbacks, the special layer-3 camera/
// fog setup, layer-14 shake reset and the three screen-camera layer callbacks.
// The callback ABI matches ChainCallback (`unsafe extern "C" fn(void*) -> i32`);
// the registered manager arrives as the callback argument.

use core::ffi::c_void;

use crate::AnmManager::{g_AnmRenderManagerView, AnmRenderManagerView};

// Target 0x00448xxx: AnmRenderManagerView::OnUpdatePrimary
pub unsafe extern "C" fn OnUpdatePrimary(manager: *mut c_void) -> i32 {
    let manager = manager as *mut AnmRenderManagerView;
    if manager.is_null() {
        return 0;
    }
    (*manager).UpdatePrimaryVms()
}

// AnmRenderManagerView::OnUpdateSecondary
pub unsafe extern "C" fn OnUpdateSecondary(manager: *mut c_void) -> i32 {
    let manager = manager as *mut AnmRenderManagerView;
    if manager.is_null() {
        return 0;
    }
    (*manager).UpdateSecondaryVms()
}

#[inline]
unsafe fn anm_plain_layer_callback(manager: *mut c_void, layer: i32) -> i32 {
    let manager = manager as *mut AnmRenderManagerView;
    if manager.is_null() {
        return 0;
    }
    (*manager).DrawLayer(layer)
}

#[inline]
unsafe fn anm_screen_layer_callback(manager: *mut c_void, layer: i32) -> i32 {
    let manager = manager as *mut AnmRenderManagerView;
    if manager.is_null() {
        return 0;
    }
    // Main's second screen camera record (gameplayCamera at +0x26C).
    let supervisor = core::ptr::addr_of_mut!(crate::Main::g_MainSupervisorView);
    crate::MainViewport::MainConfigureGameplayViewport(supervisor, 1);
    (*manager).DrawLayer(layer)
}

// ANM_PLAIN_LAYER_CALLBACK(0, 1, 2, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13)
pub unsafe extern "C" fn DrawLayer0(manager: *mut c_void) -> i32 {
    anm_plain_layer_callback(manager, 0)
}
pub unsafe extern "C" fn DrawLayer1(manager: *mut c_void) -> i32 {
    anm_plain_layer_callback(manager, 1)
}
pub unsafe extern "C" fn DrawLayer2(manager: *mut c_void) -> i32 {
    anm_plain_layer_callback(manager, 2)
}

// Target 0x00448620/115: uses Main's first screen-camera record, then
// disables fog.
pub unsafe extern "C" fn DrawLayer3(manager: *mut c_void) -> i32 {
    let manager = manager as *mut AnmRenderManagerView;
    if manager.is_null() {
        return 0;
    }
    let supervisor = core::ptr::addr_of_mut!(crate::Main::g_MainSupervisorView);
    // cameraRecords[0].prefix, activeViewport, MainConfigureCamera, SetViewport,
    // viewportConfigured = 0.
    crate::MainViewport::MainConfigureGameplayViewport(supervisor, 0);
    // Flush + cachedFogEnabled = 0 + SetRenderState(28, 0) when fog was on.
    crate::MainViewport::StageDisableSupervisorFog(supervisor);
    (*manager).DrawLayer(3)
}

pub unsafe extern "C" fn DrawLayer4(manager: *mut c_void) -> i32 {
    anm_plain_layer_callback(manager, 4)
}
pub unsafe extern "C" fn DrawLayer5(manager: *mut c_void) -> i32 {
    anm_plain_layer_callback(manager, 5)
}
pub unsafe extern "C" fn DrawLayer6(manager: *mut c_void) -> i32 {
    anm_plain_layer_callback(manager, 6)
}
pub unsafe extern "C" fn DrawLayer7(manager: *mut c_void) -> i32 {
    anm_plain_layer_callback(manager, 7)
}
pub unsafe extern "C" fn DrawLayer8(manager: *mut c_void) -> i32 {
    anm_plain_layer_callback(manager, 8)
}
pub unsafe extern "C" fn DrawLayer9(manager: *mut c_void) -> i32 {
    anm_plain_layer_callback(manager, 9)
}
pub unsafe extern "C" fn DrawLayer10(manager: *mut c_void) -> i32 {
    anm_plain_layer_callback(manager, 10)
}
pub unsafe extern "C" fn DrawLayer11(manager: *mut c_void) -> i32 {
    anm_plain_layer_callback(manager, 11)
}
pub unsafe extern "C" fn DrawLayer12(manager: *mut c_void) -> i32 {
    anm_plain_layer_callback(manager, 12)
}
pub unsafe extern "C" fn DrawLayer13(manager: *mut c_void) -> i32 {
    anm_plain_layer_callback(manager, 13)
}

// Target 0x00448740/48: clears both the published camera shake and the active
// renderer shake.
pub unsafe extern "C" fn DrawLayer14(manager: *mut c_void) -> i32 {
    let manager = manager as *mut AnmRenderManagerView;
    if manager.is_null() {
        return 0;
    }
    let supervisor = core::ptr::addr_of_mut!(crate::Main::g_MainSupervisorView);
    (*supervisor).cameraRecords[0].screenShakeX = 0.0f32;
    (*supervisor).cameraRecords[0].screenShakeY = 0.0f32;
    let global = g_AnmRenderManagerView;
    if !global.is_null() {
        (*global).screenShakeX = 0.0f32;
        (*global).screenShakeY = 0.0f32;
    }
    (*manager).DrawLayer(14)
}

// ANM_SCREEN_LAYER_CALLBACK(15, 16, 19)
pub unsafe extern "C" fn DrawLayer15(manager: *mut c_void) -> i32 {
    anm_screen_layer_callback(manager, 15)
}
pub unsafe extern "C" fn DrawLayer16(manager: *mut c_void) -> i32 {
    anm_screen_layer_callback(manager, 16)
}
pub unsafe extern "C" fn DrawLayer19(manager: *mut c_void) -> i32 {
    anm_screen_layer_callback(manager, 19)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Platform::g_PlatformTestLock;

    #[test]
    fn update_callbacks_forward_to_manager_update_methods() {
        let _guard = g_PlatformTestLock
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        unsafe {
            let layout = std::alloc::Layout::new::<AnmRenderManagerView>();
            let manager_ptr =
                std::alloc::alloc_zeroed(layout) as *mut AnmRenderManagerView;
            assert!(!manager_ptr.is_null());
            assert_eq!(OnUpdatePrimary(manager_ptr as *mut c_void), 1);
            assert_eq!(OnUpdateSecondary(manager_ptr as *mut c_void), 1);
            std::alloc::dealloc(manager_ptr as *mut u8, layout);
        }
    }

    #[test]
    fn plain_layer_callback_draws_empty_layer() {
        let _guard = g_PlatformTestLock
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        unsafe {
            let layout = std::alloc::Layout::new::<AnmRenderManagerView>();
            let manager_ptr =
                std::alloc::alloc_zeroed(layout) as *mut AnmRenderManagerView;
            assert!(!manager_ptr.is_null());
            assert_eq!(DrawLayer0(manager_ptr as *mut c_void), 1);
            assert_eq!(DrawLayer13(manager_ptr as *mut c_void), 1);
            assert_eq!(DrawLayer0(core::ptr::null_mut()), 0);
            std::alloc::dealloc(manager_ptr as *mut u8, layout);
        }
    }
}
