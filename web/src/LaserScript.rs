// Port of LaserScript.cpp.

use core::ptr::addr_of_mut;

use crate::AnmManager::AnmVmView;
use crate::AnmVmStartScript::AnmVmStartScript;
use crate::BulletManager::g_Player;
use crate::EnemyLaser::{
    EnemyLaserBulletSpriteScriptBase, EnemyLaserCommandView, EnemyLaserLineView,
    EnemyLaserVectorView,
};
use crate::EnemyPrimaryResources::g_EnemyPrimaryResourceOwner;
use crate::EnemySoundQueue::EnemySoundQueueView;
use crate::Main::g_MainSoundOwner;

// Target 0x0041CA80, virtual slot 0. Commands are the type-0 request's live
// 24-byte records at +0x2c. Keep signed PC, mutable arguments and post-call
// PC reads.
impl EnemyLaserLineView {
    pub unsafe fn RunCommands(&mut self) {
        while self.commandIndex < 18 {
            let commandIndex = self.commandIndex;
            let command = &mut self.request.commands[commandIndex as usize]
                as *mut EnemyLaserCommandView;
            if (*command).opcode == 0 {
                return;
            }
            if (*command).allowWhileActive == 0 && self.flags != 0 {
                return;
            }
            if (*command).opcode == 0x8000_0000u32 {
                self.commandIndex += 1;
                continue;
            }
            let opcode = (*command).opcode;
            match opcode {
                1u32 => {
                    self.flags |= 1u32;
                    self.patterns[0].timer.SetCurrent(0);
                    self.patterns[0].values[4].integer = 0;
                }
                0x10u32 => {
                    self.flags |= 0x10u32;
                    self.patterns[1].values[0].scalar = (*command).arguments[0].scalar;
                    let arg1 = (*command).arguments[1].scalar;
                    let selectedAngle;
                    if arg1 <= -990.0f32 {
                        selectedAngle = self.angle;
                    } else if arg1 >= 990.0f32 {
                        let position = &self.position as *const EnemyLaserVectorView
                            as *const crate::BulletManager::PlayerFloat3;
                        selectedAngle = (*g_Player).AngleFromPosition(position);
                    } else {
                        selectedAngle = arg1;
                    }
                    self.patterns[1].values[1].scalar = selectedAngle;
                    self.patterns[1].timer.SetCurrent(0);
                    self.patterns[1].values[5].integer = (*command).arguments[2].integer;
                    let vector = &mut self.patterns[1].values[2] as *mut _
                        as *mut EnemyLaserVectorView;
                    let angleValue = self.patterns[1].values[1].scalar;
                    let magnitude = self.patterns[1].values[0].scalar;
                    (*vector).FromAngleMagnitude(angleValue, magnitude);
                    if commandIndex != 0 && self.soundId >= 0 {
                        let sound = addr_of_mut!(g_MainSoundOwner) as *mut EnemySoundQueueView;
                        (*sound).QueueSoundSample(self.soundId, 0);
                    }
                }
                0x20u32 => {
                    self.flags |= 0x20u32;
                    self.patterns[2].values[0].scalar = (*command).arguments[0].scalar;
                    self.patterns[2].values[1].scalar = (*command).arguments[1].scalar;
                    self.patterns[2].timer.SetCurrent(0);
                    self.patterns[2].values[5].integer = (*command).arguments[2].integer;
                    if commandIndex != 0 && self.soundId >= 0 {
                        let sound = addr_of_mut!(g_MainSoundOwner) as *mut EnemySoundQueueView;
                        (*sound).QueueSoundSample(self.soundId, 0);
                    }
                }
                0x40u32 | 0x80u32 | 0x100u32 => {
                    self.flags |= opcode;
                    self.patterns[3].values[1].integer = (*command).arguments[0].integer;
                    let arg1 = (*command).arguments[1].scalar;
                    self.patterns[3].values[0].scalar = if arg1 > -999.0f32 {
                        arg1
                    } else {
                        self.growSpeed
                    };
                    self.patterns[3].timer.SetCurrent(0);
                    self.patterns[3].values[5].integer = (*command).arguments[2].integer;
                    self.patterns[3].values[6].integer = (*command).arguments[3].integer;
                    self.patterns[3].values[7].integer = 0;
                }
                0x4000u32 => {
                    let script = EnemyLaserBulletSpriteScriptBase(
                        (*command).arguments[2].integer,
                    ) + (*command).arguments[3].integer;
                    if !g_EnemyPrimaryResourceOwner.is_null() {
                        let primary = (*g_EnemyPrimaryResourceOwner).primaryEnemyResource;
                        let vm = &mut self.primaryVm as *mut AnmVmView;
                        AnmVmStartScript(primary, vm, script);
                    }
                }
                0x8000u32 => {
                    self.flags |= opcode;
                    self.patterns[5]
                        .timer
                        .SetCurrent((*command).arguments[2].integer);
                }
                0x20000u32 => {
                    let sound = addr_of_mut!(g_MainSoundOwner) as *mut EnemySoundQueueView;
                    (*sound).QueueSoundCue((*command).arguments[2].integer, self.position.x);
                }
                0x10000u32 => {
                    self.unknown00C = 3;
                }
                0x100000u32 => {
                    self.flags |= opcode;
                    self.patterns[6]
                        .timer
                        .SetCurrent((*command).arguments[2].integer);
                }
                0x200000u32 => {
                    self.flags |= opcode;
                    self.patterns[6]
                        .timer
                        .SetCurrent((*command).arguments[2].integer);
                }
                0x1000000u32 => {
                    self.id = (*command).arguments[2].bits;
                    self.commandIndex += 1;
                    continue;
                }
                0x2000000u32 => {
                    self.commandIndex = (*command).arguments[2].integer;
                    continue;
                }
                0x400u32 | 0x800u32 | 0x8000000u32 => {
                    if (*command).arguments[2].integer > 0 {
                        self.flags |= opcode;
                        let arg0 = (*command).arguments[0].scalar;
                        self.patterns[4].values[0].scalar = if arg0 >= 0.0f32 {
                            arg0
                        } else {
                            self.growSpeed
                        };
                        (*command).arguments[2].integer -= 1;
                        self.patterns[4].values[6].integer = 0;
                        self.patterns[4].values[5].integer = 0;
                    }
                }
                0x4000000u32 => {
                    self.flags |= 0x4000000u32;
                    self.patterns[8].values[0].scalar = (*command).arguments[0].scalar;
                    self.patterns[8].values[1].scalar = (*command).arguments[1].scalar;
                    self.patterns[8].timer.SetCurrent(0);
                    self.patterns[8].values[5].integer = (*command).arguments[2].integer;
                }
                _ => {}
            }
            self.commandIndex += 1;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn commands_stop_on_zero_and_respect_active_flag() {
        let mut line = EnemyLaserLineView::zeroed();
        line.commandIndex = 0;
        line.flags = 0;
        unsafe {
            line.RunCommands();
            assert_eq!(line.commandIndex, 0);

            line.request.commands[0].opcode = 0x10000;
            line.request.commands[0].allowWhileActive = 0;
            line.flags = 1;
            line.RunCommands();
            assert_eq!(line.commandIndex, 0);
            assert_eq!(line.unknown00C, 0);
        }
    }

    #[test]
    fn commands_set_state_jump_and_increment() {
        let mut line = EnemyLaserLineView::zeroed();
        unsafe {
            line.commandIndex = 0;
            line.flags = 0;
            line.request.commands[0].opcode = 0x8000_0000u32;
            line.request.commands[1].opcode = 0x10000u32;
            line.request.commands[1].allowWhileActive = 1;
            line.request.commands[2].opcode = 0;
            line.RunCommands();
            assert_eq!(line.unknown00C, 3);
            assert_eq!(line.commandIndex, 2);

            let mut line = EnemyLaserLineView::zeroed();
            line.request.commands[0].opcode = 0x2000000u32;
            line.request.commands[0].arguments[2].integer = 5;
            line.request.commands[5].opcode = 0;
            line.RunCommands();
            assert_eq!(line.commandIndex, 5);
        }
    }

    #[test]
    fn command_400_decrements_argument_and_sets_fallback_speed() {
        let mut line = EnemyLaserLineView::zeroed();
        line.growSpeed = 12.0;
        unsafe {
            line.request.commands[0].opcode = 0x400u32;
            line.request.commands[0].arguments[0].scalar = -1.0;
            line.request.commands[0].arguments[2].integer = 2;
            line.RunCommands();
            assert_eq!(line.flags, 0x400u32);
            assert_eq!(line.patterns[4].values[0].scalar, 12.0);
            assert_eq!(line.request.commands[0].arguments[2].integer, 1);
            assert_eq!(line.commandIndex, 1);
        }
    }
}
