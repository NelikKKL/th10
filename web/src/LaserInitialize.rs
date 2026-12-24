// Port of LaserInitialize.cpp.

use core::ptr::addr_of_mut;

use crate::AnmManager::AnmVmView;
use crate::AnmManager::AnmRenderManagerView;
use crate::AnmVmStartScript::AnmVmStartScript;
use crate::EnemyLaser::{
    EnemyLaserBulletSpriteScriptBase, EnemyLaserLineView, EnemyLaserManagerStorageView,
    EnemyLaserPatternRecordView, EnemyLaserType0RequestView,
};
use crate::EnemySoundQueue::EnemySoundQueueView;
use crate::Gui::g_EnemyLaserManager;
use crate::Main::g_MainSoundOwner;

fn DeceleratedLaserSpeed(speed: f32, elapsed: f32, duration: i32) -> f32 {
    speed - (speed * elapsed) / (duration as f32)
}

// Target 0x0041C8C0: virtual slot 4, one stack request, RET 4.
impl EnemyLaserLineView {
    pub unsafe fn Initialize(&mut self, initial: *const EnemyLaserType0RequestView) -> i32 {
        self.request = *initial;
        self.unknown00C = 2;
        let manager = g_EnemyLaserManager as *mut EnemyLaserManagerStorageView;
        let resource = if manager.is_null() {
            core::ptr::null_mut()
        } else {
            (*manager).effectResource
        };
        let vm = &mut self.primaryVm as *mut AnmVmView;
        AnmVmStartScript(
            resource,
            vm,
            self.request.color as i32
                + EnemyLaserBulletSpriteScriptBase(self.request.r#type as i32),
        );
        self.primaryVm.pendingInterrupt = 2;
        AnmRenderManagerView::ExecuteScript(vm);
        if (self.request.flags & 1u32) != 0 {
            (*vm).flags35C = ((*vm).flags35C & !0x20u32) | 0x10u32;
        }
        self.primaryVm.flags35C = (self.primaryVm.flags35C & 0xfc63_ffffu32) | 0x0060_0000u32;

        let vm = &mut self.secondaryVm as *mut AnmVmView;
        AnmVmStartScript(resource, vm, self.request.color as i32 + 0x103);
        self.secondaryVm.pendingInterrupt = 2;
        AnmRenderManagerView::ExecuteScript(vm);
        (*vm).flags35C = ((*vm).flags35C & !0x20u32) | 0x10u32;
        self.secondaryVm.flags35C = (self.secondaryVm.flags35C & 0xfc7f_ffffu32) | 0x0040_0000u32;

        self.holdTimer.SetCurrent(30);
        self.position = self.request.position;
        self.soundId = 24;
        self.length = self.request.initialLength;
        self.width = self.request.width;
        self.growSpeed = self.request.speed;
        self.angle = self.request.angle;
        if self.length > 0.0f32 {
            self.traveled = 0.01f32;
        } else {
            self.traveled = 0.0f32;
        }
        self.velocity.FromAngleMagnitude(self.angle, self.growSpeed);
        0
    }

    // Target 0x0041D170, virtual motion slot 30h / flag 40h.
    pub unsafe fn Motion0040(&mut self) {
        let motion = &mut self.patterns[3] as *mut EnemyLaserPatternRecordView;
        let duration = (*motion).values[5].integer;
        let magnitude;
        if (*motion).timer.current >= duration {
            if self.soundId >= 0 {
                let sound = addr_of_mut!(g_MainSoundOwner) as *mut EnemySoundQueueView;
                (*sound).QueueSoundSample(self.soundId, 0);
            }
            (*motion).values[7].integer += 1;
            if (*motion).values[7].integer >= (*motion).values[6].integer {
                self.flags &= !0x40u32;
            }
            self.angle += (*motion).values[1].scalar;
            self.growSpeed = (*motion).values[0].scalar;
            magnitude = self.growSpeed;
            (*motion).timer.SetCurrent(0);
        } else {
            magnitude =
                DeceleratedLaserSpeed(self.growSpeed, (*motion).timer.subframe, duration);
        }
        self.velocity.FromAngleMagnitude(self.angle, magnitude);
        (*motion).timer.Tick();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decelerated_speed_formula() {
        assert_eq!(DeceleratedLaserSpeed(10.0, 1.0, 2), 5.0);
        assert_eq!(DeceleratedLaserSpeed(8.0, 0.0, 4), 8.0);
    }
}
