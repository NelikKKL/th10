// Port of ReplayHeaderStamp.cpp (physical target 0x00429B30..0x00429B53).

use crate::Platform;
use crate::ReplayManager::{ReplayDataHeader, ReplayManager};

// ReplayHeaderStamp.cpp declares `extern int g_GameStartupMode; // Existing
// 0x00474C7C storage, not a new copy.` The real owner is ProductData.asm; no
// supervisor module in web/src declares it yet, so it is declared here
// locally. Consolidate if SupervisorModes/GameManager adds its owner.

// int StampReplayHeaderTimeAndCompletion(ReplayManager *manager,
//     unsigned int completionSelector)
pub fn StampReplayHeaderTimeAndCompletion(
    manager: *mut ReplayManager,
    completionSelector: u32,
) -> i32 {
    if manager.is_null() {
        return 0;
    }
    unsafe {
        let replayData: *mut ReplayDataHeader = (*manager).replayData;
        if replayData.is_null() {
            return 0;
        }
        // time(reinterpret_cast<time_t *>(&manager->replayData->timestamp)):
        // time() returns whole seconds since epoch; Platform::now_ms() returns
        // milliseconds since epoch.
        (*replayData).timestamp = (Platform::now_ms() / 1000.0) as i32;
        let mut state = completionSelector.wrapping_add(7u32);
        if completionSelector == 0 {
            state = crate::GameScoreState::g_GameScoreState.selectedStage as u32;
        }
        (*replayData).completionState = state as i32;
    }
    0
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ReplayManager::ReplayDataHeader;
    use crate::Platform::g_PlatformTestLock;

    #[test]
    fn stamp_on_zeroed_local_manager() {
        let _guard = g_PlatformTestLock
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        let mut manager = ReplayManager::zeroed();
        let mut data = ReplayDataHeader::zeroed();
        manager.replayData = &mut data as *mut ReplayDataHeader;

        unsafe {
            let previous_mode = crate::GameScoreState::g_GameScoreState.selectedStage;
            crate::GameScoreState::g_GameScoreState.selectedStage = 2;

            let result = StampReplayHeaderTimeAndCompletion(&mut manager, 0);
            assert_eq!(result, 0);
            assert_ne!(data.timestamp, 0);
            assert_eq!(data.completionState, 2);

            // completionSelector != 0: state = selector + 7 (wrapping u32).
            let result = StampReplayHeaderTimeAndCompletion(&mut manager, 5);
            assert_eq!(result, 0);
            assert_eq!(data.completionState, 12);
            assert_ne!(data.timestamp, 0);

            let result = StampReplayHeaderTimeAndCompletion(&mut manager, u32::MAX);
            assert_eq!(result, 0);
            assert_eq!(data.completionState, 6);

            crate::GameScoreState::g_GameScoreState.selectedStage = previous_mode;
        }
    }

    #[test]
    fn stamp_selector_zero_uses_signed_startup_mode_bits() {
        let mut manager = ReplayManager::zeroed();
        let mut data = ReplayDataHeader::zeroed();
        manager.replayData = &mut data as *mut ReplayDataHeader;
        unsafe {
            let previous_mode = crate::GameScoreState::g_GameScoreState.selectedStage;
            crate::GameScoreState::g_GameScoreState.selectedStage = -1;
            assert_eq!(StampReplayHeaderTimeAndCompletion(&mut manager, 0), 0);
            assert_eq!(data.completionState, -1);
            crate::GameScoreState::g_GameScoreState.selectedStage = previous_mode;
        }
    }

    #[test]
    fn null_targets_are_safe() {
        assert_eq!(
            StampReplayHeaderTimeAndCompletion(core::ptr::null_mut(), 0),
            0
        );
        let mut manager = ReplayManager::zeroed();
        assert_eq!(StampReplayHeaderTimeAndCompletion(&mut manager, 0), 0);
    }
}
