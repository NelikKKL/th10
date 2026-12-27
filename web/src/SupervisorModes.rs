// Port of SupervisorModes.cpp.
//
// Mode-switch / supervisor lifecycle owners. ProductData.asm globals used here
// are re-exported from their canonical owners (GameStageDescriptor for the
// stage route table, FrontEnd/Ending/Startup/Sound for the rest).

use core::ffi::c_void;
use core::ptr::null_mut;

use crate::AnmManager::AnmRenderManagerView;
use crate::Chain::Chain;
use crate::GameManager::{GameManager, GameManagerCleanup};
use crate::GameScoreState::GameScoreStateView;
use crate::Main::{MainSupervisorView, StartupWorkerView};
use crate::Platform;

// ---------------------------------------------------------------------------
// Unported owner placeholders
// ---------------------------------------------------------------------------

// FrontEnd.rs now owns FrontEndControllerView, its ProductData global and
// FrontEndCreate/FrontEndDelete; re-export them so existing callers
// (MainLifecycle.rs, tests) keep referencing SupervisorModes.
pub use crate::FrontEnd::{FrontEndControllerView, g_FrontEndControllerView};

// Ending.hpp owns `EndingView *g_EndingView`; Ending.rs is the owner.
pub use crate::Ending::g_EndingView;

// ProductData.asm globals declared extern in SupervisorModes.cpp.
// 0x491C00, original role unknown.
pub static mut g_MainModeTransitionCounter: i32 = 0;
// 0x474788 stage route/record table (ProductData.asm). The real decoded table
// lives in GameStageDescriptor.rs; re-export it under the name used by
// SupervisorModes.cpp / FrontEnd.cpp / ScriptViewer.cpp.
pub use crate::GameStageDescriptor::g_ScriptViewerRouteDescriptor;

// ---------------------------------------------------------------------------
// Stubs for unported owners
// ---------------------------------------------------------------------------

// FrontEndLifecycle.cpp: FrontEndCreate (real body lives in FrontEnd.rs).
pub use crate::FrontEnd::FrontEndCreate;

// Ending.cpp: EndingCreate / EndingDelete (real bodies live in Ending.rs).
pub unsafe fn EndingCreate() -> *mut c_void {
    crate::Ending::EndingCreate() as *mut c_void
}

pub unsafe fn EndingDelete(ending: *mut c_void) {
    crate::Ending::EndingDelete(ending as *mut crate::Ending::EndingView);
}

// Startup.hpp: CreateStartupWorker (real body lives in Startup.rs).
pub unsafe fn CreateStartupWorker() -> *mut StartupWorkerView {
    crate::Startup::CreateStartupWorker()
}

// Sound.hpp: SoundPlayerView::ServiceBgmFades is called in C++ through
// reinterpret_cast<SoundPlayerView *>(g_MainSoundOwner). Sound.cpp/Audio.rs are
// not ported yet; g_MainSoundOwner exists in Main.rs.
pub unsafe fn SoundPlayerView_ServiceBgmFades() {
    crate::Sound::SoundPlayerView_ServiceBgmFades();
}

// ---------------------------------------------------------------------------
// Nullable deletes (targets 418150 / 42CDB0)
// ---------------------------------------------------------------------------

// void GameManagerDelete(GameManager *manager)
// GameManagerCleanup's body lives in GameManager.cpp and is still a todo!()
// stub in GameManager.rs; freeing happens through Box::from_raw.
pub fn GameManagerDelete(manager: *mut GameManager) {
    if !manager.is_null() {
        unsafe {
            GameManagerCleanup(manager);
            drop(Box::from_raw(manager));
        }
    }
}

// void FrontEndDelete(FrontEndControllerView *controller)
// `delete controller;` (null-safe like C++). Runs the real
// FrontEndControllerView destructor in FrontEnd.rs.
pub fn FrontEndDelete(controller: *mut FrontEndControllerView) {
    if !controller.is_null() {
        unsafe {
            crate::FrontEnd::FrontEndDelete(controller);
        }
    }
}

// ---------------------------------------------------------------------------
// MainSupervisorView methods
// ---------------------------------------------------------------------------

impl MainSupervisorView {
    // Target 421C50..421C68.
    pub fn LeaveLock(&mut self, index: i32) {
        let index = index as usize;
        Platform::LeaveCriticalSection(&mut self.criticalSections[index]);
        self.criticalSectionLockCounts[index] =
            self.criticalSectionLockCounts[index].wrapping_sub(1);
    }

    // Target 4218D0: code through 421B0B plus two jump tables and a byte index
    // map. C++ gotos are represented with flags:
    //   `quit`   -> shared case 3 tail (ReleaseModeOwners + LeaveLock + 4)
    //   `finish` -> jump from case 15 default to the common tail.
    pub fn UpdateGameMode(&mut self) -> i32 {
        if self.currentGameMode != self.nextGameMode {
            Platform::EnterCriticalSection(&mut self.criticalSections[5]);
            let previous = self.currentGameMode;
            self.criticalSectionLockCounts[5] =
                self.criticalSectionLockCounts[5].wrapping_add(1);
            self.previousGameMode = previous;
            self.clearColor = 0xff000000u32;

            let mut quit = false;
            let mut goto_finish = false;
            match self.nextGameMode {
                0 => {
                    self.nextGameMode = 1;
                    self.startupWorker = unsafe { CreateStartupWorker() };
                    if self.startupWorker.is_null() {
                        self.nextGameMode = 3;
                        quit = true;
                    }
                }
                4 => match previous {
                    7 => {
                        unsafe {
                            GameManagerDelete(crate::GameManager::g_GameManager);
                        }
                        // Fall through to recreate the title screen.
                        unsafe {
                            FrontEndCreate();
                        }
                    }
                    1 | 2 => unsafe {
                        FrontEndCreate();
                    },
                    14 => unsafe {
                        EndingDelete(g_EndingView as *mut c_void);
                        FrontEndCreate();
                    },
                    _ => {}
                },
                15 => match previous {
                    2 => {}
                    14 => unsafe {
                        EndingDelete(g_EndingView as *mut c_void);
                    },
                    7 => unsafe {
                        GameManagerDelete(crate::GameManager::g_GameManager);
                    },
                    _ => goto_finish = true,
                },
                7 => {
                    if previous == 4 {
                        unsafe {
                            FrontEndDelete(g_FrontEndControllerView);
                        }
                    }
                    self.newGameSession = 1;
                    unsafe {
                        crate::GameManagerLifecycle::GameManagerCreate(0);
                    }
                }
                12 => {
                    if previous == 4 {
                        unsafe {
                            FrontEndDelete(g_FrontEndControllerView);
                        }
                    }
                    self.nextGameMode = 7;
                    self.newGameSession = 1;
                    unsafe {
                        crate::GameManagerLifecycle::GameManagerCreate(1);
                    }
                }
                11 => {
                    let mode = unsafe { (*crate::GameManager::g_GameManager).initializationMode };
                    self.newGameSession = 0;
                    if previous == 7 {
                        unsafe {
                            GameManagerDelete(crate::GameManager::g_GameManager);
                        }
                    }
                    self.nextGameMode = 7;
                    unsafe {
                        crate::GameManagerLifecycle::GameManagerCreate(mode);
                    }
                }
                10 => {
                    unsafe {
                        GameManagerDelete(crate::GameManager::g_GameManager);
                    }
                    self.newGameSession = 1;
                    self.nextGameMode = 7;
                    unsafe {
                        crate::GameScoreState::g_GameScoreState.SelectNextStage();
                        crate::GameManagerLifecycle::GameManagerCreate(0);
                    }
                }
                13 => {
                    unsafe {
                        GameManagerDelete(crate::GameManager::g_GameManager);
                    }
                    self.newGameSession = 1;
                    self.nextGameMode = 7;
                    unsafe {
                        crate::GameManagerLifecycle::GameManagerCreate(0);
                    }
                }
                14 => {
                    if previous == 7 {
                        unsafe {
                            GameManagerDelete(crate::GameManager::g_GameManager);
                        }
                    }
                    unsafe {
                        EndingCreate();
                    }
                }
                3 => {
                    quit = true;
                }
                _ => {}
            }

            if goto_finish {
                // Label finish: fall through without any extra action.
            }

            if quit {
                // Label quit: shared case-3 tail.
                unsafe {
                    crate::MainLifecycle::ReleaseModeOwners();
                }
                self.LeaveLock(5);
                return 4;
            }

            // Label finish:
            self.currentGameMode = self.nextGameMode;
            Platform::LeaveCriticalSection(&mut self.criticalSections[5]);
            self.criticalSectionLockCounts[5] =
                self.criticalSectionLockCounts[5].wrapping_sub(1);
        }
        1
    }

    // Target 41FF80..41FFF0 is the real caller of the mode transition owner.
    // Sound fade maintenance uses the already established global Sound owner.
    pub unsafe fn OnUpdate(supervisor: *mut MainSupervisorView) -> i32 {
        if ((*supervisor).flags & 0x80) != 0 && (*supervisor).modeWorker.running == 0 {
            crate::Main::g_MainSupervisorView.nextGameMode = 3;
        }
        SoundPlayerView_ServiceBgmFades();
        let _ = crate::InputPolling::PollInputFrame(0);
        let manager = crate::AnmManager::g_AnmRenderManagerView;
        if !manager.is_null() && crate::AnmManager::ServicePreloadedAnms(&mut *manager) != 0 {
            return 4;
        }
        if (*supervisor).updateGate != 0 {
            return if (*supervisor).updateGate == 2 { 4 } else { 1 };
        }
        let result = (*supervisor).UpdateGameMode();
        if result != 1 {
            return result;
        }
        1
    }
}

// ---------------------------------------------------------------------------
// Chain registration (target 420470..42053B)
// ---------------------------------------------------------------------------

// Chain callbacks live in ProductBridge.cpp (owner: ProductBridge.rs).
pub use crate::ProductBridge::{
    MainAddedCallback, MainDrawCallback, MainDrawFinalCallback, MainDrawLateCallback,
};

// C++ takes the address of the member/static function
// `reinterpret_cast<ChainCallback>(MainSupervisorView::OnUpdate)`; Rust needs
// an explicit extern "C" trampoline with the ChainCallback signature.
unsafe extern "C" fn on_update_chain_callback(arg: *mut c_void) -> i32 {
    MainSupervisorView::OnUpdate(arg as *mut MainSupervisorView)
}

pub unsafe fn MainRegisterChain() -> i32 {
    let supervisor = core::ptr::addr_of_mut!(crate::Main::g_MainSupervisorView);
    (*supervisor).currentGameMode = -2;
    (*supervisor).nextGameMode = 0;
    (*supervisor).unknown398 = 0;
    let element = Chain::AllocElem(Some(on_update_chain_callback));
    (*element).arg = supervisor as *mut c_void;
    (*element).flags |= 2;
    (*element).addedCallback = Some(MainAddedCallback);
    let result = (*crate::Chain::g_Chain).AddToCalcChain(element, 1);
    if result != 0 {
        return result;
    }
    let element = Chain::AllocElem(Some(MainDrawCallback));
    (*element).arg = supervisor as *mut c_void;
    (*element).flags |= 2;
    (*crate::Chain::g_Chain).AddToDrawChain(element, 1);
    let element = Chain::AllocElem(Some(MainDrawLateCallback));
    (*element).arg = supervisor as *mut c_void;
    (*element).flags |= 2;
    (*crate::Chain::g_Chain).AddToDrawChain(element, 40);
    let element = Chain::AllocElem(Some(MainDrawFinalCallback));
    (*element).arg = supervisor as *mut c_void;
    (*element).flags |= 2;
    (*crate::Chain::g_Chain).AddToDrawChain(element, 50);
    0
}

// ---------------------------------------------------------------------------
// GameScoreStateView::SelectNextStage (target 421B70..421B86)
// ---------------------------------------------------------------------------

impl GameScoreStateView {
    pub fn SelectNextStage(&mut self) {
        unsafe {
            crate::GameScoreState::g_GameScoreState.selectedStage =
                crate::FrontEnd::g_FrontEndSelectedStageMirror;
            let record = crate::GameStageDescriptor::stage_route_record_ptr(
                crate::FrontEnd::g_FrontEndSelectedStageMirror as usize,
            );
            crate::GameStageDescriptor::set_stage_update(record);
        }
    }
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
    fn leave_lock_decrements_count() {
        let mut supervisor = MainSupervisorView::zeroed();
        supervisor.criticalSectionLockCounts[3] = 5;
        supervisor.LeaveLock(3);
        assert_eq!(supervisor.criticalSectionLockCounts[3], 4);
    }

    #[test]
    fn leave_lock_wraps_unsigned_byte() {
        let mut supervisor = MainSupervisorView::zeroed();
        supervisor.LeaveLock(2);
        assert_eq!(supervisor.criticalSectionLockCounts[2], 0xff);
    }

    #[test]
    fn update_game_mode_same_mode_returns_one() {
        let mut supervisor = MainSupervisorView::zeroed();
        supervisor.currentGameMode = 5;
        supervisor.nextGameMode = 5;
        assert_eq!(supervisor.UpdateGameMode(), 1);
        assert_eq!(supervisor.previousGameMode, 0);
        assert_eq!(supervisor.criticalSectionLockCounts[5], 0);
    }

    #[test]
    fn update_game_mode_case_15_default_goes_to_finish() {
        let mut supervisor = MainSupervisorView::zeroed();
        supervisor.currentGameMode = 5;
        supervisor.nextGameMode = 15;
        assert_eq!(supervisor.UpdateGameMode(), 1);
        assert_eq!(supervisor.previousGameMode, 5);
        assert_eq!(supervisor.currentGameMode, 15);
        assert_eq!(supervisor.nextGameMode, 15);
        assert_eq!(supervisor.clearColor, 0xff000000);
        assert_eq!(supervisor.criticalSectionLockCounts[5], 0);
    }

    #[test]
    fn update_game_mode_quit_returns_four() {
        let _guard = lock();
        unsafe {
            let prev_game = crate::GameManager::g_GameManager;
            let prev_front = g_FrontEndControllerView;
            let prev_startup = crate::MainLifecycle::g_StartupWorker;
            let prev_ending = g_EndingView;
            let prev_replay = crate::MainLifecycle::g_ReplayManager;
            crate::GameManager::g_GameManager = null_mut();
            g_FrontEndControllerView = null_mut();
            crate::MainLifecycle::g_StartupWorker = null_mut();
            g_EndingView = null_mut();
            crate::MainLifecycle::g_ReplayManager = null_mut();

            let mut supervisor = MainSupervisorView::zeroed();
            supervisor.currentGameMode = 0;
            supervisor.nextGameMode = 3;
            assert_eq!(supervisor.UpdateGameMode(), 4);
            assert_eq!(supervisor.previousGameMode, 0);
            // quit skips the finish tail: currentGameMode stays unchanged.
            assert_eq!(supervisor.currentGameMode, 0);
            assert_eq!(supervisor.nextGameMode, 3);
            assert_eq!(supervisor.clearColor, 0xff000000);
            assert_eq!(supervisor.criticalSectionLockCounts[5], 0);

            crate::GameManager::g_GameManager = prev_game;
            g_FrontEndControllerView = prev_front;
            crate::MainLifecycle::g_StartupWorker = prev_startup;
            g_EndingView = prev_ending;
            crate::MainLifecycle::g_ReplayManager = prev_replay;
        }
    }

    #[test]
    fn select_next_stage_publishes_stage_update_pointer() {
        let _guard = lock();
        unsafe {
            let prev_update = crate::GameStageDescriptor::current_stage_update();
            let prev_stage = crate::GameScoreState::g_GameScoreState.selectedStage;
            let prev_mirror = crate::FrontEnd::g_FrontEndSelectedStageMirror;
            let mut score = GameScoreStateView::new();
            crate::FrontEnd::g_FrontEndSelectedStageMirror = 2;
            score.SelectNextStage();
            assert_eq!(crate::GameScoreState::g_GameScoreState.selectedStage, 2);
            let base = core::ptr::addr_of_mut!(g_ScriptViewerRouteDescriptor)
                as *mut crate::GameStageDescriptor::GameStageUpdateView;
            let expected = base.wrapping_add(2);
            assert_eq!(crate::GameStageDescriptor::current_stage_update(), expected);
            assert_eq!(
                crate::GameStageDescriptor::g_GameStageUpdate as usize,
                expected as usize
            );
            assert_eq!((*expected).resourceIndex, 2);
            assert_eq!((*expected).menuPathStr(), Some("stage02.std"));
            crate::GameStageDescriptor::set_stage_update(prev_update);
            crate::GameScoreState::g_GameScoreState.selectedStage = prev_stage;
            crate::FrontEnd::g_FrontEndSelectedStageMirror = prev_mirror;
        }
    }

    #[test]
    fn stage_route_pointer_slot_aliases_share_storage() {
        let _guard = lock();
        unsafe {
            let prev = crate::GameStageDescriptor::current_stage_update();
            let record = crate::GameStageDescriptor::stage_route_record_ptr(1);
            crate::Gui::g_ScriptViewerStageRoute = record as *mut c_void;
            assert_eq!(crate::GameStageDescriptor::current_stage_update(), record);
            assert_eq!(
                crate::GameStageDescriptor::g_GameStageUpdate as usize,
                record as usize
            );
            assert_eq!(
                crate::FrontEnd::g_FrontEndSelectedStageRecord as usize,
                record as usize
            );
            assert_eq!(
                crate::FrontEnd::g_FrontEndScoreFormatTable as usize,
                record as usize
            );
            crate::GameStageDescriptor::set_stage_update(prev);
        }
    }

    #[test]
    fn delete_null_owners_is_noop() {
        GameManagerDelete(null_mut());
        FrontEndDelete(null_mut());
    }
}
