// Port of GameManagerLifecycle.cpp.
//
// GameConfigurationView::ResetDefaults is intentionally NOT duplicated here:
// its port lives in GameConfiguration.rs (the body was moved there to avoid
// pulling the whole lifecycle file for one function).

use core::ffi::c_void;
use core::ptr::null_mut;

use crate::GameManager::{g_GameManager, GameManager};
use crate::Main::MainSupervisorView;
use crate::Platform;
use crate::{AnmManager, GameConfiguration};

// GameManagerLifecycle.cpp declares this extern; the body lives in
// GameManager.cpp and is ported in GameManager.rs. Re-exported here so
// existing GameManagerLifecycle::GameManagerInitialize paths keep working.
pub use crate::GameManager::GameManagerInitialize;

// Target417C70..417C7B is the actual argument-ignoring callback used as the
// mode-thread entry.
pub unsafe extern "C" fn GameManagerLoadThread() -> i32 {
    GameManagerInitialize(g_GameManager)
}

impl GameManager {
    // Target418C40..418CBC: memset(this, 0, sizeof(*this)).
    pub fn new() -> Self {
        Self {
            unknown000: 0,
            stageResourceIndex: 0,
            updateChain: null_mut(),
            drawChain: null_mut(),
            stageTimer: AnmManager::AnmVmTimerView::new(),
            configuration: GameConfiguration::GameConfigurationView::new(),
            m_Flags: 0,
            initializationMode: 0,
        }
    }
}

impl MainSupervisorView {
    // Target420EA0..420F15 expands the worker launch under critical section 6.
    // The web port is single-threaded: the worker fields are prepared exactly
    // as in the original, but no background thread is started.
    pub fn StartModeThread(
        &mut self,
        entry: Option<unsafe extern "C" fn() -> i32>,
        context: *mut c_void,
    ) -> i32 {
        unsafe {
            Platform::EnterCriticalSection(&mut self.criticalSections[6]);
            self.criticalSectionLockCounts[6] =
                self.criticalSectionLockCounts[6].wrapping_add(1);
            {
                // TODO(ScriptViewerWorker.cpp): threadWorker.Stop() is not
                // ported yet; it is skipped here.
                let threadWorker = &mut self.modeWorker;
                threadWorker.entry018 = match entry {
                    Some(entry_fn) => entry_fn as usize as *mut c_void,
                    None => null_mut(),
                };
                threadWorker.running = 1;
                threadWorker.stopRequested = 0;
                // No _beginthreadex on wasm: thread/threadId stay zero and
                // the entry is not invoked.
                let _ = context;
            }
            Platform::LeaveCriticalSection(&mut self.criticalSections[6]);
            self.criticalSectionLockCounts[6] =
                self.criticalSectionLockCounts[6].wrapping_sub(1);
        }
        0
    }
}

// Target4180E0..41814A preserves construction even before the full 60-byte clear.
pub fn GameManagerCreate(mode: i32) -> *mut GameManager {
    let manager: *mut GameManager = Box::into_raw(Box::new(GameManager::new()));
    unsafe {
        let supervisor = core::ptr::addr_of_mut!(crate::Main::g_MainSupervisorView);
        let device = (*supervisor).d3dDevice;
        if !device.is_null() {
            let vtable = (*device).vtable;
            if !vtable.is_null() {
                if let Some(call014) = (*vtable).Call014 {
                    call014(device);
                }
            }
        }
        (*manager).initializationMode = mode;
        g_GameManager = manager;
        (*manager).m_Flags |= 4;
        (*supervisor).StartModeThread(Some(GameManagerLoadThread), null_mut());
    }
    manager
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Platform::g_PlatformTestLock;

    #[test]
    fn game_manager_constructor_zeroes_storage() {
        let manager = GameManager::new();
        assert_eq!(manager.unknown000, 0);
        assert_eq!(manager.stageResourceIndex, 0);
        assert!(manager.updateChain.is_null());
        assert!(manager.drawChain.is_null());
        assert_eq!(manager.m_Flags, 0);
        assert_eq!(manager.initializationMode, 0);
        // GameManager::GameManager only memsets; configuration defaults are
        // applied later by GameConfigurationView::ResetDefaults.
        assert_eq!(manager.configuration.format, 0);
    }

    #[test]
    fn game_manager_create_publishes_global_without_threads() {
        let _guard = g_PlatformTestLock
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        unsafe {
            (*core::ptr::addr_of_mut!(crate::Main::g_MainSupervisorView)) =
                MainSupervisorView::zeroed();

            let manager = GameManagerCreate(2);
            assert!(!manager.is_null());
            assert_eq!(g_GameManager, manager);
            assert_eq!((*manager).initializationMode, 2);
            assert_eq!((*manager).m_Flags & 4, 4);

            // The single-threaded worker stores the entry but never runs it,
            // so GameManagerInitialize is not triggered.
            let supervisor = &*core::ptr::addr_of!(crate::Main::g_MainSupervisorView);
            assert_eq!(supervisor.modeWorker.running, 1);
            assert_eq!(supervisor.modeWorker.stopRequested, 0);
            assert!(!supervisor.modeWorker.entry018.is_null());
            assert_eq!(supervisor.criticalSectionLockCounts[6], 0);

            drop(Box::from_raw(manager));
            g_GameManager = null_mut();
        }
    }
}
