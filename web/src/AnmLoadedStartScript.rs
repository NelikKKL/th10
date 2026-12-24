// Port of AnmLoadedStartScript.hpp + AnmLoadedStartScript.cpp.

use core::ffi::c_void;
use core::ptr;

use crate::AnmManager::{
    g_AnmGameSpeed, g_AnmRenderManagerView, AnmLoadedView, AnmVmView,
};

// C++: struct AnimationObject_0043E710 : AnmVmView {};
pub type AnimationObject_0043E710 = AnmVmView;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AnimationResource_0043E710 {
    pub id: u16,
    pub reserved002: [u8; 0x11c - 0x002],
    pub scripts: *mut *mut c_void,
    pub reserved120: [u8; 0x124 - 0x120],
    pub loading: i32,
}

fn LoadScriptView(
    resource: *mut AnimationResource_0043E710,
    resourceOwner: *mut c_void,
    object: *mut AnimationObject_0043E710,
    index: i32,
) {
    if object.is_null() {
        return;
    }
    if resource.is_null() {
        unsafe {
            ptr::write_bytes(object as *mut AnmVmView, 0, 1);
        }
        return;
    }

    unsafe {
        let scripts = (*resource).scripts;
        let script = if scripts.is_null() {
            ptr::null_mut()
        } else {
            *scripts.offset(index as isize)
        };
        if script.is_null() || (*resource).loading != 0 {
            ptr::write_bytes(object as *mut AnmVmView, 0, 1);
            return;
        }

        (*object).Initialize();

        let flagRef = (*object).AnimationFlags();
        let mask = *flagRef & 0xffff_f9ffu32;
        let scriptIndexRef = (*object).ScriptIndex();
        *scriptIndexRef = index as i16;
        let resourceIdRef = (*object).ScriptResourceId();
        *resourceIdRef = (*resource).id;
        let resourceRef = (*object).ScriptResource();
        *resourceRef = resourceOwner;
        let flagRef = (*object).AnimationFlags();
        *flagRef = mask;

        let freshScripts = (*resource).scripts;
        let fresh = if freshScripts.is_null() {
            ptr::null_mut()
        } else {
            *freshScripts.offset(index as isize)
        };
        let baseRef = (*object).ScriptBase();
        *baseRef = fresh;
        let cursorRef = (*object).ScriptCursor();
        *cursorRef = fresh;

        let timer = &mut (*object).scriptTimer;
        if (timer.flags & 1u32) == 0 {
            timer.current = 0;
            timer.previous = 0xfff0_bdc1u32 as i32;
            timer.subframe = 0.0f32;
            timer.scale = core::ptr::addr_of_mut!(g_AnmGameSpeed);
            timer.flags |= 1u32;
        }

        timer.current = 0;
        timer.subframe = 0.0f32;
        timer.previous = -1;

        let flagRef = (*object).AnimationFlags();
        *flagRef &= !1u32;

        let _ = crate::AnmManager::AnmRenderManagerView::ExecuteScript(object);

        let manager = g_AnmRenderManagerView;
        if !manager.is_null() {
            (*manager).scriptsStartedThisFrame =
                (*manager).scriptsStartedThisFrame.wrapping_add(1);
        }
    }
}

// extern "C" __declspec(noinline) void __stdcall LoadScript_0043e710(...)
pub fn LoadScript_0043e710(
    resource: *mut AnimationResource_0043E710,
    object: *mut AnimationObject_0043E710,
    index: i32,
) {
    LoadScriptView(resource, resource as *mut c_void, object, index);
}

// inline void StartAnmLoadedScript(AnmLoadedView *resource, AnmVmView *object, int index)
//
// On the original 32-bit target AnmLoadedView and AnimationResource_0043E710
// overlap at id/scripts/loading offsets, so C++ simply reinterpreted the
// pointer. We map those three fields explicitly (the same bytes on wasm32)
// while still passing the original AnmLoadedView pointer as ScriptResource().
pub fn StartAnmLoadedScript(
    resource: *mut AnmLoadedView,
    object: *mut AnmVmView,
    index: i32,
) {
    if object.is_null() {
        return;
    }
    if resource.is_null() {
        unsafe {
            ptr::write_bytes(object, 0, 1);
        }
        return;
    }

    unsafe {
        let view = AnimationResource_0043E710 {
            id: (*resource).anmFileIndex as u16,
            reserved002: [0; 0x11c - 0x002],
            scripts: (*resource).scripts as *mut *mut c_void,
            reserved120: [0; 0x124 - 0x120],
            loading: (*resource).pendingLoadCount,
        };
        LoadScriptView(
            &view as *const AnimationResource_0043E710 as *mut AnimationResource_0043E710,
            resource as *mut c_void,
            object as *mut AnimationObject_0043E710,
            index,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use core::mem::MaybeUninit;

    fn dummy_resource(scripts: *mut *mut c_void, loading: i32) -> AnimationResource_0043E710 {
        AnimationResource_0043E710 {
            id: 0x1234,
            reserved002: [0; 0x11c - 0x002],
            scripts,
            reserved120: [0; 0x124 - 0x120],
            loading,
        }
    }

    #[test]
    fn load_script_null_script_clears_object() {
        let mut scripts = [core::ptr::null_mut::<c_void>()];
        let mut resource = dummy_resource(scripts.as_mut_ptr(), 0);
        let mut object: AnmVmView = unsafe { MaybeUninit::zeroed().assume_init() };
        object.id = 77;
        object.flags35C = 0x1234;
        object.position.x = 9.0;

        LoadScript_0043e710(
            &mut resource as *mut AnimationResource_0043E710,
            &mut object as *mut AnmVmView,
            0,
        );

        assert_eq!(object.id, 0);
        assert_eq!(object.flags35C, 0);
        assert_eq!(object.position.x, 0.0);
        assert_eq!(object.renderLayer, 0);
    }

    #[test]
    fn load_script_loading_flag_clears_object() {
        let mut scripts = [1usize as *mut c_void];
        let mut resource = dummy_resource(scripts.as_mut_ptr(), 1);
        let mut object: AnmVmView = unsafe { MaybeUninit::zeroed().assume_init() };
        object.id = 55;
        object.flags35C = 0x55;

        LoadScript_0043e710(
            &mut resource as *mut AnimationResource_0043E710,
            &mut object as *mut AnmVmView,
            0,
        );

        assert_eq!(object.id, 0);
        assert_eq!(object.flags35C, 0);
    }

    #[test]
    fn start_loaded_script_with_null_script_clears_object() {
        let mut scripts = [core::ptr::null_mut::<c_void>()];
        let mut resource: AnmLoadedView = unsafe { MaybeUninit::zeroed().assume_init() };
        resource.scripts = scripts.as_mut_ptr() as *mut *mut crate::AnmManager::AnmRawInstructionView;
        resource.pendingLoadCount = 0;
        let mut object: AnmVmView = unsafe { MaybeUninit::zeroed().assume_init() };
        object.id = 99;

        StartAnmLoadedScript(&mut resource, &mut object, 0);

        assert_eq!(object.id, 0);
        assert_eq!(object.flags35C, 0);
    }

    #[cfg(target_pointer_width = "32")]
    #[test]
    fn resource_layout_matches_native_32bit() {
        assert_eq!(
            core::mem::offset_of!(AnimationResource_0043E710, scripts),
            0x11c
        );
        assert_eq!(
            core::mem::offset_of!(AnimationResource_0043E710, loading),
            0x124
        );
    }
}
