// Port of EnemyGameStateLifecycle.cpp.
//
// Target bodies:
//   - EnemyGameStateView::EnemyGameStateView() (0x00408910)
//   - EnemyGameStateView::RegisterTasks()       (0x004089C0)
//   - EnemyGameStateView::~EnemyGameStateView() (0x00408AF0)
//   - CreateEnemyGameState()                    (0x00408C90)
//
// Unported callback dependencies:
//   - EnemySpellPanelUpdateCallback (SpellPanel.cpp)
//   - EnemySpellPanelDrawCallback   (SpellPanelDraw.cpp)
//   - AnmPairOwnerDrawCallback      (AnmManager.cpp)
// They are kept as todo!() stubs with the original names plus thin
// ChainCallback adapters; replace the adapters when those files are ported.

use core::ffi::c_void;
use core::ptr::null_mut;

use crate::AnmManager::{g_AnmRenderManagerView, AnmVmView};
use crate::AnmVmId::AnmVmIdView;
use crate::Chain::{g_Chain, Chain, ChainElem};
use crate::EnemyGameState::{g_EnemyGameState, EnemyGameStateView};
use crate::Platform;

// ---------------------------------------------------------------------------
// Unported callback stubs (TODO consolidate with their real owners)
// ---------------------------------------------------------------------------

// AnmManager.cpp: AnmPairDrawOwnerView (0x00409230 region).
#[repr(C)]
pub struct AnmPairDrawOwnerView {
    pub unknown000: [u8; 0x10],
    pub firstVm: AnmVmView,
    pub secondVm: AnmVmView,
    pub unknown768: [u8; 0x3024],
    pub drawFlags: u32,
}

// Real callback owners now live in SpellPanel.rs / SpellPanelDraw.rs.
pub use crate::SpellPanel::EnemySpellPanelUpdateCallback;
pub use crate::SpellPanelDraw::EnemySpellPanelDrawCallback;

// AnmManager.cpp 0x00409230: draws both VMs when drawFlags bit 0 is set.
pub unsafe extern "C" fn AnmPairOwnerDrawCallback(owner: *mut AnmPairDrawOwnerView) -> i32 {
    if owner.is_null() {
        return 1;
    }
    if ((*owner).drawFlags & 1) != 0 {
        let manager = g_AnmRenderManagerView;
        if !manager.is_null() {
            (*manager).Draw(core::ptr::addr_of_mut!((*owner).firstVm));
            (*manager).Draw(core::ptr::addr_of_mut!((*owner).secondVm));
        }
    }
    1
}

unsafe extern "C" fn EnemySpellPanelUpdateTaskCallback(arg: *mut c_void) -> i32 {
    EnemySpellPanelUpdateCallback(arg as *mut EnemyGameStateView)
}

unsafe extern "C" fn EnemySpellPanelDrawTaskCallback(arg: *mut c_void) -> i32 {
    EnemySpellPanelDrawCallback(arg as *mut EnemyGameStateView)
}

unsafe extern "C" fn AnmPairOwnerDrawTaskCallback(arg: *mut c_void) -> i32 {
    AnmPairOwnerDrawCallback(arg as *mut AnmPairDrawOwnerView)
}

// ---------------------------------------------------------------------------
// EnemyGameStateView lifecycle
// ---------------------------------------------------------------------------

impl EnemyGameStateView {
    // Target 0x00408910. The C++ constructor also stores g_EnemyGameState =
    // this; Rust moves values, so publication happens in CreateEnemyGameState /
    // construct_at after the object reaches its final address.
    pub fn new() -> Self {
        let mut state: Self =
            unsafe { core::mem::MaybeUninit::<Self>::zeroed().assume_init() };
        state.flags |= 2u32;
        state
    }

    // Placement form of the constructor: clears the full 0x37B0-byte object,
    // sets flags bit 1 and publishes the process global at its final address.
    pub unsafe fn construct_at(this: *mut EnemyGameStateView) {
        core::ptr::write_bytes(
            this as *mut u8,
            0,
            core::mem::size_of::<EnemyGameStateView>(),
        );
        (*this).flags |= 2u32;
        g_EnemyGameState = this;
    }

    // Target 0x004089C0. Register three tasks in observed calc/draw order and
    // prepare the spell timer. No success/error check is present on AllocElem.
    pub fn RegisterTasks(&mut self) -> i32 {
        let selfArg = self as *mut EnemyGameStateView as *mut c_void;
        unsafe {
            let task = Chain::AllocElem(Some(EnemySpellPanelUpdateTaskCallback));
            (*task).arg = selfArg;
            (*task).flags &= !2u32;
            (*g_Chain).AddToCalcChain(task, 22);
            self.updateTask = task as *mut c_void;

            let task = Chain::AllocElem(Some(AnmPairOwnerDrawTaskCallback));
            (*task).flags &= !2u32;
            (*task).arg = selfArg;
            (*g_Chain).AddToDrawChain(task, 14);
            self.drawTask = task as *mut c_void;

            let task = Chain::AllocElem(Some(EnemySpellPanelDrawTaskCallback));
            (*task).arg = selfArg;
            (*task).flags &= !2u32;
            (*g_Chain).AddToDrawChain(task, 37);
            self.auxiliaryDrawTask = task as *mut c_void;
        }

        self.spellTimer.SetCurrent(0);
        0
    }
}

// Target 0x00408AF0. The concrete compiler-generated destructor tail reverses
// the 5, 8 and 2 VM arrays automatically; do not memcpy/skip them.
impl Drop for EnemyGameStateView {
    fn drop(&mut self) {
        unsafe {
            let anm = g_AnmRenderManagerView;
            for slot in 0..3 {
                let id = AnmVmIdView::from_value(self.panelVmIds.slots[slot] as i32);
                if !anm.is_null() {
                    (*anm).MarkVmForDeletion(id);
                }
                self.panelVmIds.slots[slot] = 0;
            }

            let chain = g_Chain;
            let tasks = [
                self.updateTask as *mut ChainElem,
                self.drawTask as *mut ChainElem,
                self.auxiliaryDrawTask as *mut ChainElem,
            ];
            for task in tasks {
                if !task.is_null() && !chain.is_null() {
                    let supervisor = core::ptr::addr_of_mut!(crate::Main::g_MainSupervisorView);
                    Platform::EnterCriticalSection(&mut (*supervisor).criticalSections[0]);
                    (*supervisor).criticalSectionLockCounts[0] =
                        (*supervisor).criticalSectionLockCounts[0].wrapping_add(1);
                    (*chain).UnregisterElem(task);
                    Platform::LeaveCriticalSection(&mut (*supervisor).criticalSections[0]);
                    (*supervisor).criticalSectionLockCounts[0] =
                        (*supervisor).criticalSectionLockCounts[0].wrapping_sub(1);
                }
            }

            // Only clear the global when it still points at this object. This
            // preserves the native destructor behavior for real owners while
            // keeping zeroed temporary values safe in tests.
            if g_EnemyGameState == self as *mut EnemyGameStateView {
                g_EnemyGameState = null_mut();
            }
        }
    }
}

// Target 0x00408C90, including construction, task-registration failure cleanup
// through the genuine destructor, and operator delete.
pub fn CreateEnemyGameState() -> *mut EnemyGameStateView {
    let state: *mut EnemyGameStateView =
        Box::into_raw(Box::new(EnemyGameStateView::new()));
    unsafe {
        // Publish the global at the final heap address (see new()).
        g_EnemyGameState = state;
        if (*state).RegisterTasks() != 0 {
            drop(Box::from_raw(state));
            return null_mut();
        }
    }
    state
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Chain::ListNode;
    use crate::Platform::g_PlatformTestLock;

    unsafe fn list_prios(list_head: *mut ListNode) -> Vec<i32> {
        let mut prios = Vec::new();
        let mut node = (*list_head).next;
        while !node.is_null() {
            let elem = (*node).elem;
            if !elem.is_null() {
                prios.push((*elem).prio);
            }
            node = (*node).next;
        }
        prios
    }

    #[test]
    fn constructor_zeroes_and_sets_flags() {
        let state = EnemyGameStateView::new();
        assert_eq!(state.flags & 2, 2);
        assert_eq!(state.unknown004, 0);
        assert!(state.updateTask.is_null());
        assert!(state.drawTask.is_null());
        assert!(state.auxiliaryDrawTask.is_null());
        assert_eq!(state.spellId, 0);
        assert_eq!(state.panelVmIds.slots, [0, 0, 0]);
        // Drop runs with null globals; guard keeps it a no-op.
        drop(state);
    }

    #[test]
    fn create_registers_tasks_and_destructor_unregisters() {
        let _guard = g_PlatformTestLock
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        unsafe {
            let prev_chain = g_Chain;
            let prev_state = g_EnemyGameState;
            let prev_anm = g_AnmRenderManagerView;

            g_AnmRenderManagerView = null_mut();
            let chain = Box::into_raw(Box::new(Chain::new()));
            g_Chain = chain;
            g_EnemyGameState = null_mut();

            let state = CreateEnemyGameState();
            assert!(!state.is_null());
            assert_eq!(g_EnemyGameState, state);
            assert_eq!((*state).flags & 2, 2);
            assert!(!(*state).updateTask.is_null());
            assert!(!(*state).drawTask.is_null());
            assert!(!(*state).auxiliaryDrawTask.is_null());

            // spellTimer.SetCurrent(0)
            assert_eq!((*state).spellTimer.current, 0);
            assert_eq!((*state).spellTimer.previous, -1);
            assert_eq!((*state).spellTimer.flags & 1, 1);

            assert_eq!(list_prios((*chain).CalcList()), vec![22]);
            assert_eq!(list_prios((*chain).DrawList()), vec![14, 37]);

            // delete state -> destructor unregisters tasks and clears global.
            drop(Box::from_raw(state));
            assert!(g_EnemyGameState.is_null());
            assert!(list_prios((*chain).CalcList()).is_empty());
            assert!(list_prios((*chain).DrawList()).is_empty());
            assert_eq!(
                crate::Main::g_MainSupervisorView.criticalSectionLockCounts[0],
                0
            );

            drop(Box::from_raw(chain));
            g_Chain = prev_chain;
            g_EnemyGameState = prev_state;
            g_AnmRenderManagerView = prev_anm;
        }
    }
}
