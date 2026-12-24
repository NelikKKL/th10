// Port of ScriptViewerBombCreate.cpp.
//
// ScriptViewerBombOwnerView is declared in Player.rs (shared with Player.cpp)
// and re-exported from ScriptViewerOwners.rs under its original header name.

use core::ffi::c_void;
use core::mem::MaybeUninit;
use core::ptr::null_mut;

use crate::AnmManager::{g_AnmRenderManagerView, AnmFloat3View, AnmVmView};
use crate::AnmVmId::AnmVmIdView;
use crate::Chain::{g_Chain, Chain, ChainElem};
use crate::EnemyGameState::g_EnemyGameState;
use crate::Player::g_GameStatisticsIndex0;
use crate::ScriptViewerOwners::{ScriptViewerBombOwnerView, g_ScriptViewerBomb};

// DecomphelpLeafAccessors.cpp: th10::leaf::Fn00405850 (0x405850: mov eax,1; ret).
// Local copy until DecomphelpLeafAccessors.cpp is ported; adapted to the
// ChainCallback signature below.
pub unsafe extern "C" fn Fn00405850() -> i32 {
    1
}

unsafe extern "C" fn ScriptViewerBombDrawCallback405850(_owner: *mut c_void) -> i32 {
    Fn00405850()
}

impl ScriptViewerBombOwnerView {
    pub fn zeroed() -> Self {
        unsafe { MaybeUninit::<ScriptViewerBombOwnerView>::zeroed().assume_init() }
    }

    // ScriptViewerBombCreate.cpp: ScriptViewerBombOwnerView::ScriptViewerBombOwnerView
    // Rust cannot name a constructor like C++; construct_at/new_boxed preserve it.
    pub unsafe fn construct_at(this: *mut ScriptViewerBombOwnerView) {
        core::ptr::write_bytes(
            this as *mut u8,
            0,
            core::mem::size_of::<ScriptViewerBombOwnerView>(),
        );
        (*this).flags |= 2u32;
        g_ScriptViewerBomb = this as *mut c_void;
    }

    // ScriptViewerBombCreate.cpp: ScriptViewerBombOwnerView::RegisterTasks
    // Target 0x4055C0 registers the two retained frame chain nodes.
    pub unsafe fn RegisterTasks(&mut self) -> i32 {
        let task: *mut ChainElem = Chain::AllocElem(Some(ScriptViewerBombUpdateCallback405840));
        (*task).flags |= 2u32;
        (*task).arg = self as *mut ScriptViewerBombOwnerView as *mut c_void;
        if !g_Chain.is_null() {
            (*g_Chain).AddToCalcChain(task, 17);
        }
        self.updateTask = task;

        let task: *mut ChainElem = Chain::AllocElem(Some(ScriptViewerBombDrawCallback405850));
        (*task).flags |= 2u32;
        (*task).arg = self as *mut ScriptViewerBombOwnerView as *mut c_void;
        if !g_Chain.is_null() {
            (*g_Chain).AddToDrawChain(task, 34);
        }
        self.drawTask = task;
        0
    }

    // ScriptViewerBombCreate.cpp: ScriptViewerBombOwnerView::Update
    // Target 0x405750: stateful per-frame Bomb owner update.
    pub unsafe fn Update(&mut self) -> i32 {
        if self.mode28 != 0 {
            ScriptViewerBombStep(self as *mut ScriptViewerBombOwnerView);
        }
        1
    }
}

// A missing VM clears its id through the pointer. That store may alias the
// owner's mode, which orders the target's two zero stores.
unsafe fn ScriptViewerBombFindVmOrClear(
    manager: *mut crate::AnmManager::AnmRenderManagerView,
    id: *mut AnmVmIdView,
) -> *mut AnmVmView {
    if id.is_null() {
        return null_mut();
    }
    let vm = if manager.is_null() {
        null_mut()
    } else {
        (*manager).FindVm(*id)
    };
    if vm.is_null() {
        (*id).value = 0;
    }
    vm
}

// Mode 1 follows its VM and drifts upwards; every active mode ticks the timer.
// A missing VM returns into Update's shared `return 1`.
unsafe fn ScriptViewerBombStep(bomb: *mut ScriptViewerBombOwnerView) {
    match (*bomb).mode28 {
        1 => {
            let id = &mut (*bomb).vmId2C as *mut u32 as *mut AnmVmIdView;
            let manager = g_AnmRenderManagerView;
            let vm = ScriptViewerBombFindVmOrClear(manager, id);
            if vm.is_null() {
                (*bomb).mode28 = 0;
                return;
            }
            let state = g_EnemyGameState;
            let specialSpell = !state.is_null()
                && ((*state).flags378C & 1u32) != 0
                && (((*state).spellId >= 93 && (*state).spellId <= 96)
                    || (*state).spellId == 109);
            if specialSpell {
                (*bomb).position30.y -= 0.5f32;
            } else if g_GameStatisticsIndex0 == 0 {
                (*bomb).position30.y -= 1.0f32;
            } else {
                (*bomb).position30.y -= 1.3f32;
            }
            let screenPosition = AnmFloat3View::from_xyz(
                (*bomb).position30.x + 224.0f32,
                (*bomb).position30.y + 16.0f32,
                (*bomb).position30.z,
            );
            if !manager.is_null() {
                (*manager).SetVmPosition(*id, &screenPosition);
            }
            (*bomb).collisionRadius = (*vm).scaleY;
            (*bomb).EmitAuxiliary();
        }
        _ => {}
    }
    // The target calls the shared timer Tick here rather than expanding it.
    (*bomb).timer.Tick();
}

// Target 0x405840 is an independent ECX update chain callback.
pub unsafe extern "C" fn ScriptViewerBombUpdateCallback405840(owner: *mut c_void) -> i32 {
    if owner.is_null() {
        return 0;
    }
    (*(owner as *mut ScriptViewerBombOwnerView)).Update()
}

// Original 0x4056B0 creates the owner and tears it down on registration
// failure. The nullable branch is an original codegen constraint.
pub unsafe fn ScriptViewerCreateBomb() -> *mut c_void {
    let value: ScriptViewerBombOwnerView = ScriptViewerBombOwnerView::zeroed();
    let owner = Box::into_raw(Box::new(value));
    ScriptViewerBombOwnerView::construct_at(owner);
    if (*owner).RegisterTasks() != 0 {
        if !owner.is_null() {
            drop(Box::from_raw(owner));
        }
        return null_mut();
    }
    owner as *mut c_void
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Platform::g_PlatformTestLock;

    fn lock() -> std::sync::MutexGuard<'static, ()> {
        g_PlatformTestLock
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    #[test]
    fn bomb_constructor_and_missing_vm_update() {
        let _guard = lock();
        unsafe {
            let prevGlobal = g_ScriptViewerBomb;
            let prevRender = g_AnmRenderManagerView;
            {
                let mut bomb = ScriptViewerBombOwnerView::zeroed();
                let ptr = &mut bomb as *mut ScriptViewerBombOwnerView;
                ScriptViewerBombOwnerView::construct_at(ptr);
                assert_eq!(bomb.flags, 2);
                assert_eq!(bomb.mode28, 0);
                assert_eq!(bomb.timer.flags, 0);
                assert_eq!(g_ScriptViewerBomb, ptr as *mut c_void);

                // Inactive mode returns 1 without touching the timer.
                bomb.timer.current = 9;
                assert_eq!(bomb.Update(), 1);
                assert_eq!(bomb.timer.current, 9);

                // Mode 1 with a missing VM clears mode/vmId and returns before
                // the shared timer Tick (original early return).
                g_AnmRenderManagerView = null_mut();
                bomb.mode28 = 1;
                bomb.vmId2C = 123;
                assert_eq!(bomb.Update(), 1);
                assert_eq!(bomb.mode28, 0);
                assert_eq!(bomb.vmId2C, 0);
                assert_eq!(bomb.timer.current, 9);

                // EmitAuxiliary is a no-op for inactive mode.
                assert_eq!(bomb.EmitAuxiliary(), 0);
            }
            assert!(g_ScriptViewerBomb.is_null());
            g_ScriptViewerBomb = prevGlobal;
            g_AnmRenderManagerView = prevRender;
        }
    }

    #[test]
    fn bomb_create_registers_tasks_at_native_priorities() {
        let _guard = lock();
        unsafe {
            let prevGlobal = g_ScriptViewerBomb;
            let prevChain = g_Chain;
            let chain = Box::into_raw(Box::new(Chain::new()));
            g_Chain = chain;

            let owner = ScriptViewerCreateBomb() as *mut ScriptViewerBombOwnerView;
            assert!(!owner.is_null());
            assert_eq!((*owner).flags, 2);
            assert_eq!(g_ScriptViewerBomb, owner as *mut c_void);
            let update = (*owner).updateTask;
            let draw = (*owner).drawTask;
            assert!(!update.is_null());
            assert!(!draw.is_null());
            assert_eq!((*update).prio, 17);
            assert_eq!((*draw).prio, 34);
            assert_eq!((*update).flags & 2, 2);
            assert_eq!((*draw).flags & 2, 2);
            assert_eq!((*update).arg, owner as *mut c_void);
            assert_eq!((*draw).arg, owner as *mut c_void);

            // Destructor unregisters both chain tasks and clears the global.
            drop(Box::from_raw(owner));
            assert!(g_ScriptViewerBomb.is_null());

            g_ScriptViewerBomb = prevGlobal;
            g_Chain = prevChain;
            drop(Box::from_raw(chain));
        }
    }
}
