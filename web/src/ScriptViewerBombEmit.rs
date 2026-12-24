// Port of ScriptViewerBombEmit.cpp.

use core::ffi::c_void;

use crate::BulletManager::g_ScriptViewerBullets;
use crate::EnemyCancel::EnemyCancelManagerView;
use crate::EnemyGameState::g_EnemyGameState;
use crate::Gui::{EnemyEffectWaitManager, g_EnemyLaserManager};
use crate::Player::PlayerFloat3;
use crate::ScriptViewerOwners::ScriptViewerBombOwnerView;

impl ScriptViewerBombOwnerView {
    // Target 0x405AC0: one-shot Bomb clearing at the owner's current world
    // center, using the actual bullet and enemy-laser cancellation interfaces.
    // Special spell IDs have the observed distinct cancel-flags behavior.
    pub unsafe fn EmitAuxiliary(&mut self) -> i32 {
        if self.mode28 == 0 {
            return 0;
        }

        let state = g_EnemyGameState;
        if state.is_null() {
            return 0;
        }
        let spellFlags = (*state).flags378C;
        let specialSpell = ((spellFlags & 1u32) != 0
            && (*state).spellId >= 93
            && (*state).spellId <= 96)
            || (*state).spellId == 109;

        let bullets = g_ScriptViewerBullets;
        if !bullets.is_null() {
            let position =
                &self.position30 as *const crate::AnmManager::AnmFloat3View as *const c_void;
            let flags = ((!spellFlags) & 1u32) as i32;
            let cancel = bullets as *mut EnemyCancelManagerView;
            if specialSpell {
                (*cancel).CancelBulletPattern(position, self.collisionRadius, flags, 0);
            } else {
                (*cancel).CancelBulletPattern(position, self.collisionRadius, flags, 1);
            }
        }

        let laser = g_EnemyLaserManager;
        if !laser.is_null() {
            let laserMode = ((!(*state).flags378C) & 1u32) as i32;
            let manager = laser as *mut EnemyEffectWaitManager;
            let position = &self.position30 as *const crate::AnmManager::AnmFloat3View
                as *const PlayerFloat3;
            (*manager).ApplyPatternCancel(position, self.collisionRadius, laserMode);
        }
        0
    }
}
