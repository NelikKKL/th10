// Port of SpellPanelDraw.cpp.

use crate::AnmManager::g_AnmRenderManagerView;
use crate::EnemyGameState::EnemyGameStateView;

impl EnemyGameStateView {
    // TH10 0x004091C0: draw the eight score-digit VMs and the five auxiliary
    // VMs only when the spell-panel's draw-enabled flag is set.
    pub fn DrawPanelVms(&mut self) -> i32 {
        if (self.flags378C & 1u32) != 0 {
            unsafe {
                let manager = g_AnmRenderManagerView;
                if !manager.is_null() {
                    for i in 0..8usize {
                        (*manager).Draw(&mut self.frontVms[i]);
                    }
                    for i in 0..5usize {
                        (*manager).Draw(&mut self.secondaryFrontVms[i]);
                    }
                }
            }
        }
        1
    }
}

// TH10 0x00409270, ten-byte registered fastcall adapter to DrawPanelVms.
pub unsafe extern "C" fn EnemySpellPanelDrawCallback(
    state: *mut EnemyGameStateView,
) -> i32 {
    if state.is_null() {
        return 0;
    }
    (*state).DrawPanelVms()
}
