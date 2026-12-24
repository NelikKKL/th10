// Port of EnemyLaserPatternCancel.cpp.
//
// TH10 0x0041C800: update the shared world-space cancellation center and
// propagate one pattern-cancel operation through the live effect list.

use crate::EnemyLaser::ENEMY_EFFECT_WAIT_CANCEL_POSITION_OFFSET;
use crate::Gui::{EnemyEffectWaitManager, EnemyEffectWaitNode};
use crate::Player::PlayerFloat3;

impl EnemyEffectWaitManager {
    pub unsafe fn ApplyPatternCancel(
        &mut self,
        position: *const PlayerFloat3,
        radius: f32,
        mode: i32,
    ) -> u32 {
        let mut node = self.head;
        // EnemyEffectWaitManager::cancelPosition (+0x440 in EnemyLaser.hpp).
        // Gui.rs currently holds only the leading 0x1c bytes of this manager
        // view; consolidate by moving the complete layout into this module.
        let this = self as *mut EnemyEffectWaitManager as *mut u8;
        let cancelPosition = this.add(ENEMY_EFFECT_WAIT_CANCEL_POSITION_OFFSET)
            as *mut PlayerFloat3;
        *cancelPosition = *position;

        let mut applied: u32 = 0;
        while !node.is_null() {
            let next = (*node).next;
            if (*node).state != 1 {
                applied = applied.wrapping_add((*node).ApplyPatternCancel(position, radius, mode));
            }
            node = next;
        }
        applied
    }
}

impl EnemyEffectWaitNode {
    // EnemyEffectWaitNode::ApplyPatternCancel is a virtual slot; the concrete
    // effect-wait object implementations live outside the ported laser TUs
    // (EnemyEclDispatcher/effect owners). The manager traversal is real; this
    // virtual body stays a todo!() stub until those concrete owners land.
    pub unsafe fn ApplyPatternCancel(
        &mut self,
        position: *const PlayerFloat3,
        radius: f32,
        mode: i32,
    ) -> u32 {
        let _ = (position, radius, mode);
        todo!("EnemyEclDispatcher.cpp: EnemyEffectWaitNode::ApplyPatternCancel virtual implementations not ported yet")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn apply_pattern_cancel_updates_center_for_empty_list() {
        // Allocate a buffer large enough for the native 0x45c manager view;
        // Gui.rs's partial struct only declares the head field.
        let mut storage = [0u64; 0x100];
        unsafe {
            let manager = storage.as_mut_ptr() as *mut EnemyEffectWaitManager;
            (*manager).head = core::ptr::null_mut();
            let position = PlayerFloat3::from_xyz(12.5, -3.25, 7.0);
            let applied = (*manager).ApplyPatternCancel(&position, 64.0, 1);
            assert_eq!(applied, 0);
            let stored = *((storage.as_ptr() as *const u8)
                .add(ENEMY_EFFECT_WAIT_CANCEL_POSITION_OFFSET)
                as *const PlayerFloat3);
            assert_eq!(stored, position);
        }
    }
}
