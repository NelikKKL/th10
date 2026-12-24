// Port of StageAnimationSlots.cpp.

use crate::Gui::GameChainOwnerView;
use crate::StageScript::{StageInstructionView, StageObjectPrimitiveView, StageScriptView};

// Forward-declared opaque owner view in StageAnimationSlots.cpp; the real
// owner is the menu-side StageScriptView alias (g_GameMenu).
pub struct GameMenuView;

// Target 404450, called by the game update through its stage-owner view.
// Original source ownership is unknown; the observed stage layout supplies
// the object records, embedded VM bank and script-reset fields.
pub unsafe fn GamePrepareAnimationSlots(owner: *mut GameChainOwnerView) {
    let stage = owner as *mut StageScriptView;
    (*((*stage).updateChain)).flags |= 2u32;
    (*((*stage).earlyDrawChain)).flags |= 2u32;
    (*((*stage).lateDrawChain)).flags |= 2u32;

    let mut vmIndex: i32 = 0;
    let objectCount = (*(*stage).data).objectCount;
    for objectIndex in 0..objectCount {
        let object = *(*stage)
            .objects
            .wrapping_offset(objectIndex as isize);
        (*object).flags = 1;
        let mut primitive = core::ptr::addr_of_mut!((*object).firstPrimitive);
        while (*primitive).r#type >= 0 {
            let vm = (*stage).objectVms.wrapping_offset(vmIndex as isize);
            crate::AnmVmStartScript::AnmVmStartScript(
                (*stage).anm,
                vm,
                (*primitive).unknown004 as i32,
            );
            (*primitive).vmIndex = vmIndex as i16;
            vmIndex += 1;
            primitive = (primitive as *mut u8)
                .wrapping_offset((*primitive).byteSize as isize)
                as *mut StageObjectPrimitiveView;
        }
    }
    (*stage).instruction = (*stage).scriptBase as *mut StageInstructionView;
}

// Target 404530 starts the alternate stage owner's 30-frame transition.
pub unsafe fn GameEnterMenuState(owner: *mut GameMenuView) {
    let stage = owner as *mut StageScriptView;
    // The target retains this real factory call at 404540.
    crate::TransitionEffect::StageCreateTransitionEffect(15, 2, 30, 0, 0, 0);
    (*stage).transitionTimer.SetCurrent(30);
    (*stage).flags |= 2u32;
}

#[cfg(test)]
mod tests {
    use super::*;
    use core::mem::MaybeUninit;

    use crate::AnmManager::{AnmFloat3View, AnmVmView};
    use crate::Chain::ChainElem;
    use crate::StageScript::{StageDataHeaderView, StageObjectView};

    #[repr(C)]
    struct SyntheticObject {
        view: StageObjectView,
        extra: [StageObjectPrimitiveView; 2],
    }

    #[test]
    fn prepare_animation_slots_marks_chains_and_reindexes_primitives() {
        assert_eq!(core::mem::size_of::<StageObjectView>(), 0x24);

        let mut object = SyntheticObject {
            view: StageObjectView {
                id: 0,
                layer: 0,
                flags: 0,
                position: AnmFloat3View::new(),
                extent: AnmFloat3View::new(),
                firstPrimitive: StageObjectPrimitiveView {
                    r#type: 0,
                    byteSize: 8,
                    unknown004: 5,
                    vmIndex: -1,
                },
            },
            extra: [
                StageObjectPrimitiveView {
                    r#type: 0,
                    byteSize: 8,
                    unknown004: 6,
                    vmIndex: -1,
                },
                StageObjectPrimitiveView {
                    r#type: -1,
                    byteSize: 0,
                    unknown004: 0,
                    vmIndex: 0,
                },
            ],
        };
        let mut objects: [*mut StageObjectView; 1] = [&mut object.view as *mut StageObjectView];
        let mut data = StageDataHeaderView {
            objectCount: 1,
            objectVmCount: 2,
            instancesOffset: 0,
            scriptOffset: 0,
            unknown00C: 0,
            anmPath: [0; 0x80],
        };
        let mut scriptBase = [0u8; 16];
        let mut objectVms: [AnmVmView; 2] =
            unsafe { MaybeUninit::<[AnmVmView; 2]>::zeroed().assume_init() };
        let mut updateElement: ChainElem =
            unsafe { MaybeUninit::<ChainElem>::zeroed().assume_init() };
        let mut earlyElement: ChainElem =
            unsafe { MaybeUninit::<ChainElem>::zeroed().assume_init() };
        let mut lateElement: ChainElem =
            unsafe { MaybeUninit::<ChainElem>::zeroed().assume_init() };

        let mut stage = StageScriptView::new();
        stage.updateChain = &mut updateElement as *mut ChainElem;
        stage.earlyDrawChain = &mut earlyElement as *mut ChainElem;
        stage.lateDrawChain = &mut lateElement as *mut ChainElem;
        stage.data = &mut data as *mut StageDataHeaderView;
        stage.objects = objects.as_mut_ptr();
        stage.scriptBase = scriptBase.as_mut_ptr();
        stage.anm = core::ptr::null_mut();
        stage.objectVms = objectVms.as_mut_ptr();

        unsafe {
            let owner = &mut stage as *mut StageScriptView as *mut GameChainOwnerView;
            GamePrepareAnimationSlots(owner);
        }

        assert_eq!(updateElement.flags & 2, 2);
        assert_eq!(earlyElement.flags & 2, 2);
        assert_eq!(lateElement.flags & 2, 2);
        assert_eq!(object.view.flags, 1);
        assert_eq!(object.view.firstPrimitive.vmIndex, 0);
        assert_eq!(object.extra[0].vmIndex, 1);
        assert_eq!(object.extra[1].vmIndex, 0);
        assert_eq!(
            stage.instruction,
            scriptBase.as_mut_ptr() as *mut StageInstructionView
        );

        // Do not run StageScriptView::drop: its pointers refer to stack
        // fixtures (chains/data/objectVms) that were never heap-allocated by
        // LoadData, and no heap allocations are owned here.
        core::mem::forget(stage);
    }
}
