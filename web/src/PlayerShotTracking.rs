// Port of PlayerShotTracking.cpp.

use core::mem::size_of;
use core::ptr::null_mut;

use crate::Enemy::EnemyFullObjectView;
use crate::EnemyMotion::EnemyWrapAngle;
use crate::Player::{
    Player, PlayerFloat3, PlayerOptionRuntime, PlayerShotRuntimeView,
};

// Target 0x00428AD0: install Player's currently tracked Enemy as this shot's
// target only if its world X remains in the 224-unit playfield window.
pub unsafe fn PlayerShotAcquireTarget(
    player: *mut Player,
    shot: *mut PlayerShotRuntimeView,
    _unusedFrame: i32,
) -> i32 {
    (*shot).trackedEnemy = null_mut();
    let enemy = (*player).trackedEnemy;
    if !enemy.is_null() {
        (*shot).trackedEnemy = enemy;
        let x = (*enemy).runtime.worldMotion.position.x;
        if x.abs() > 224.0f32 {
            (*shot).trackedEnemy = null_mut();
        }
    }
    0
}

// Native target 0x00428CE0 (same body shape as BulletAngleDifference).
pub fn PlayerShotAngleDifference(angle: f32, reference: f32) -> f64 {
    let mut difference = angle - reference;
    if difference > 3.1415927f32 {
        return (angle - (reference + 6.2831855f32)) as f64;
    }
    if reference - angle > 3.1415927f32 {
        difference = angle - (reference - 6.2831855f32);
    }
    difference as f64
}

// Target 0x00428C20..0x00428C9C: a shot's initial position comes from the
// indicated player option's fixed-point replay coordinates, then receives the
// descriptor offset minus shot velocity.
pub unsafe fn PlayerShotSetOptionOrigin(
    player: *mut Player,
    shot: *mut PlayerShotRuntimeView,
) -> i32 {
    let descriptor = (*shot).descriptor;
    let optionIndex = (*descriptor).sourceIndex as i32 - 1;
    let optionsBase = (*player).options.as_mut_ptr() as *mut u8;
    let option = optionsBase.wrapping_add(
        (optionIndex as u32 as usize).wrapping_mul(size_of::<PlayerOptionRuntime>()),
    ) as *const PlayerOptionRuntime;
    let optionPosition = &(*option).replayPair1;
    let origin = PlayerFloat3::from_xyz(
        optionPosition.x as f32 * 0.01f32,
        optionPosition.y as f32 * 0.01f32,
        0.0f32,
    );
    (*shot).motion.position = origin;
    (*shot).motion.position.x +=
        (*descriptor).spawnOffsetX - (*shot).motion.velocity.x;
    (*shot).motion.position.y +=
        (*descriptor).spawnOffsetY - (*shot).motion.velocity.y;
    0
}

// Target 0x00428B10: track the assigned enemy, adjusting turn rate and speed.
pub unsafe fn PlayerShotTrackEnemy(
    _unidentifiedOwner: *mut core::ffi::c_void,
    shot: *mut PlayerShotRuntimeView,
) -> i32 {
    if (*shot).state == 2 {
        return 0;
    }
    let mut enemy = (*shot).trackedEnemy;
    if !enemy.is_null()
        && ((((*enemy).runtime.flags & 0x11u32) != 0)
            || (((*enemy).runtime.flags & 0xC0000u32) != 0))
    {
        (*shot).trackedEnemy = null_mut();
        enemy = null_mut();
    }
    if !enemy.is_null() {
        let dx = (*enemy).runtime.worldMotion.position.x - (*shot).motion.position.x;
        let dy = (*enemy).runtime.worldMotion.position.y - (*shot).motion.position.y;
        let turn = PlayerShotAngleDifference(
            (dy as f64).atan2(dx as f64) as f32,
            (*shot).motion.angle,
        ) as f32;
        let mut magnitude = (*shot).motion.speedOrAngleStep;
        if (*shot).timer.current < 120 {
            if turn.abs() >= 0.7853982f32 {
                magnitude -= 0.3f32;
                if magnitude < 4.0f32 {
                    magnitude = 4.0f32;
                }
            } else if turn.abs() < 0.2617994f32 {
                magnitude += 0.1f32;
                if magnitude > 16.0f32 {
                    magnitude = 16.0f32;
                }
            }
            (*shot).motion.angle = EnemyWrapAngle(turn * 0.2f32 + (*shot).motion.angle);
            (*shot).motion.speedOrAngleStep = magnitude;
            return 0;
        }
        (*shot).motion.speedOrAngleStep = magnitude + 0.2f32;
        return 0;
    }
    let mut magnitude = (*shot).motion.speedOrAngleStep + 0.1f32;
    if magnitude > 16.0f32 {
        magnitude = 16.0f32;
    }
    (*shot).motion.speedOrAngleStep = magnitude;
    0
}
