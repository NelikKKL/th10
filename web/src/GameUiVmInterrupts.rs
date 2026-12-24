// Port of GameUiVmInterrupts.hpp + GameUiVmInterrupts.cpp.

use crate::AnmManager::{
    g_AnmRenderManagerView, AnmFloat3View, AnmLoadedView, AnmVmLayerNodeView, AnmVmView,
};
use crate::AnmVmId::AnmVmIdView;

#[repr(C)]
pub struct GameUiVmTransitionView {
    pub unknown000: [u8; 0x3c8],
    pub transitionAnm: *mut AnmLoadedView,
    pub unknown3CC: [u8; 0x330],
    pub transitionState: i32,
}

// Three adjacent ANM VM IDs at 0x00477824..0x0047782F and the independent
// reset indicator at 0x00491BEC (ProductData.asm).
pub static mut g_GameUiTransitionVmIds: [AnmVmIdView; 3] =
    [AnmVmIdView::new(); 3];
pub static mut g_GameUiTransitionResetIndicator: i32 = 0;

impl GameUiVmTransitionView {
    // Target 0x00420F30: member initializer propagating the screen position.
    pub fn Initialize(&mut self, position: *const AnmFloat3View) {
        if self.transitionState != 0 {
            return;
        }
        unsafe {
            for index in 0..3usize {
                let resource = self.transitionAnm;
                let manager = g_AnmRenderManagerView;
                let vm = (*manager).AllocateVm();
                (*vm).flags35C |= 0x40000000u32;
                (*vm).renderLayer = 15;
                (*resource).InitializeVm(vm, index as i32);
                g_GameUiTransitionVmIds[index] = (*manager).AddVmVariant0(vm);
            }
            self.transitionState = 1;

            let manager = g_AnmRenderManagerView;
            for index in 0..3usize {
                (*manager).SetVmPosition(g_GameUiTransitionVmIds[index], &*position);
            }
        }
    }
}

// Target 0x00421180: initialize when needed, then restore the manager's
// default transition viewport when its capture index is negative.
pub unsafe fn GameUiTransitionInitializeSecondary(
    owner: *mut GameUiVmTransitionView,
    position: *const AnmFloat3View,
) {
    if (*owner).transitionState == 0 {
        for index in 0..3usize {
            let resource = (*owner).transitionAnm;
            let manager = g_AnmRenderManagerView;
            let vm = (*manager).AllocateVm();
            (*vm).flags35C |= 0x40000000u32;
            (*vm).renderLayer = 15;
            (*resource).InitializeVm(vm, index as i32);
            g_GameUiTransitionVmIds[index] = (*manager).AddVmVariant0(vm);
        }
        (*owner).transitionState = 1;

        let manager = g_AnmRenderManagerView;
        for index in 0..3usize {
            (*manager).SetVmPosition(g_GameUiTransitionVmIds[index], &*position);
        }
    }

    let manager = g_AnmRenderManagerView;
    if (*manager).captureAnmIndex < 0 {
        (*manager).captureAnmIndex = 8;
        (*manager).transitionViewportUnknown2C = 0;
        (*manager).transitionViewportUnknown30 = 0;
        (*manager).transitionViewportWidth = 0x280;
        (*manager).transitionViewportHeight = 0x1e0;
        (*manager).transitionViewportUnknown3C = 0;
        (*manager).transitionViewportUnknown40 = 0;
        (*manager).transitionViewportWidth2 = 0x280;
        (*manager).transitionViewportHeight2 = 0x1e0;
    }
}

unsafe fn GameUiSendVmInterruptToIds(owner: *mut GameUiVmTransitionView, interrupt: i16, nextState: i32) {
    if (*owner).transitionState == 1 {
        let renderer = g_AnmRenderManagerView;
        for index in 0..3usize {
            let vm = (*renderer).FindVm(g_GameUiTransitionVmIds[index]);
            if !vm.is_null() {
                (*vm).pendingInterrupt = interrupt;
                if (*vm).layerNode.previous.is_null() {
                    let mut node: *mut AnmVmLayerNodeView = (*vm).layerNode.next;
                    while !node.is_null() {
                        let child = (*node).owner as *mut AnmVmView;
                        if !child.is_null() {
                            (*child).pendingInterrupt = interrupt;
                        }
                        node = (*node).next;
                    }
                }
            }
        }
        g_GameUiTransitionVmIds[0].value = 0;
        g_GameUiTransitionVmIds[1].value = 0;
        g_GameUiTransitionVmIds[2].value = 0;
        (*owner).transitionState = nextState;
    }
    if g_GameUiTransitionResetIndicator != 0 {
        g_GameUiTransitionResetIndicator = 0;
    }
}

// Target 0x00421070: acknowledge a pending transition and broadcast interrupt 1.
pub unsafe fn GameUiSendVmInterrupt1(owner: *mut GameUiVmTransitionView) {
    GameUiSendVmInterruptToIds(owner, 1, 0);
}

// Target 0x00421300: acknowledge a pending transition and broadcast interrupt 2.
pub unsafe fn GameUiSendVmInterrupt2(owner: *mut GameUiVmTransitionView) {
    GameUiSendVmInterruptToIds(owner, 2, 2);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(target_pointer_width = "32")]
    #[test]
    fn game_ui_vm_transition_layout() {
        assert_eq!(core::mem::offset_of!(GameUiVmTransitionView, transitionAnm), 0x3c8);
        assert_eq!(core::mem::offset_of!(GameUiVmTransitionView, transitionState), 0x6fc);
        assert_eq!(core::mem::size_of::<GameUiVmTransitionView>(), 0x700);
    }
}
