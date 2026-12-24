// Port of GameManager.hpp.
//
// The constructor body (full memset) lives in GameManagerLifecycle.cpp and is
// ported in GameManagerLifecycle.rs as GameManager::new.

use core::ptr::null_mut;

use crate::AnmManager::AnmVmTimerView;
use crate::GameConfiguration::GameConfigurationView;

// Opaque chain-element view; the original C++ type is only forward-declared in
// the header. Chain.rs owns the real element structure.
pub struct GameChainElementView;

#[repr(C)]
pub struct GameManager {
    pub unknown000: u32,
    pub stageResourceIndex: i32,
    pub updateChain: *mut GameChainElementView,
    pub drawChain: *mut GameChainElementView,
    pub stageTimer: AnmVmTimerView,
    pub configuration: GameConfigurationView,
    pub m_Flags: u32,
    pub initializationMode: i32,
}

// Original storage is the pointer global at 0x474F58.
pub static mut g_GameManager: *mut GameManager = null_mut();

// GameManagerCreate is implemented in GameManagerLifecycle.rs
// (GameManagerLifecycle.cpp in the original). GameManagerDelete lives in
// SupervisorModes.cpp and GameManagerCleanup in GameManager.cpp; both are
// still unported, so GameManagerCleanup stays a stub here.
pub fn GameManagerCleanup(manager: *mut GameManager) {
    let _ = manager;
    todo!("GameManager.cpp: GameManagerCleanup not ported yet")
}

#[cfg(test)]
mod tests {
    use super::*;

    // The layout depends on the pointer width (updateChain/drawChain/stageTimer
    // contain pointers), so the original offsets are checked on 32-bit only.
    #[cfg(target_pointer_width = "32")]
    #[test]
    fn game_manager_layout() {
        assert_eq!(
            core::mem::offset_of!(GameManager, initializationMode),
            0x5c
        );
        assert_eq!(core::mem::size_of::<GameManager>(), 0x60);
    }
}
