// Port of BulletTransform.hpp + BulletTransform.cpp.
//
// The transform program runs on BulletRuntimeView::transforms (18 records of
// 0x18 bytes each). The two payload union members are modelled with accessor
// methods on BulletTransformPayloadView.

use core::mem::MaybeUninit;
use core::ptr::null_mut;

use crate::AnmManager::{AnmFloat3View, AnmVmTimerView};
use crate::AnmVmStartScript::AnmVmStartScript;
use crate::BulletManager::{
    g_BulletSpriteScriptBase, g_EnemyBulletManager, g_Player, BulletExStateView,
    BulletHomingStateView, BulletManagerView, BulletRuntimeView, BulletSpawnDescriptorView,
    SpawnBulletPattern,
};
use crate::EnemyCancel::EnemyCancelBulletRecord;
use crate::EnemySoundQueue::EnemySoundQueueView;

// ---------------------------------------------------------------------------
// Header types
// ---------------------------------------------------------------------------

#[repr(u32)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BulletTransformKindView {
    BULLET_TRANSFORM_NONE = 0x00000000,
    BULLET_TRANSFORM_DECELERATE = 0x00000001,
    BULLET_TRANSFORM_ACCELERATE_VECTOR = 0x00000010,
    BULLET_TRANSFORM_ACCELERATE_POLAR = 0x00000020,
    BULLET_TRANSFORM_CHANGE_DIRECTION_RELATIVE = 0x00000040,
    BULLET_TRANSFORM_CHANGE_DIRECTION_AIMED = 0x00000080,
    BULLET_TRANSFORM_CHANGE_DIRECTION_ABSOLUTE = 0x00000100,
    BULLET_TRANSFORM_BOUNCE_ALL_EDGES = 0x00000400,
    BULLET_TRANSFORM_BOUNCE_EXCEPT_BOTTOM = 0x00000800,
    BULLET_TRANSFORM_SET_CANCEL_BEHAVIOR = 0x00001000,
    BULLET_TRANSFORM_SET_CULL_DELAY = 0x00002000,
    BULLET_TRANSFORM_SET_SPRITE = 0x00004000,
    BULLET_TRANSFORM_WAIT = 0x00008000,
    BULLET_TRANSFORM_DESPAWN = 0x00010000,
    BULLET_TRANSFORM_PLAY_SOUND = 0x00020000,
    BULLET_TRANSFORM_WRAP_X = 0x00100000,
    BULLET_TRANSFORM_WRAP_Y = 0x00200000,
    BULLET_TRANSFORM_SPAWN_CHILD_PATTERN = 0x00400000,
    BULLET_TRANSFORM_SET_OWNER_TAG = 0x01000000,
    BULLET_TRANSFORM_JUMP = 0x02000000,
    // Steers toward the player's draw position using a turn factor, angle
    // offset and duration stored in extension state 8.
    BULLET_TRANSFORM_HOMING = 0x04000000,
    // Reflects at the horizontal playfield bounds without vertical bounces.
    BULLET_TRANSFORM_BOUNCE_HORIZONTAL_ONLY = 0x08000000,
    // Program control marker: advance to the next record without executing
    // an action.
    BULLET_TRANSFORM_SKIP = 0x80000000,
}

pub const BULLET_TRANSFORM_NONE: u32 = BulletTransformKindView::BULLET_TRANSFORM_NONE as u32;
pub const BULLET_TRANSFORM_DECELERATE: u32 =
    BulletTransformKindView::BULLET_TRANSFORM_DECELERATE as u32;
pub const BULLET_TRANSFORM_ACCELERATE_VECTOR: u32 =
    BulletTransformKindView::BULLET_TRANSFORM_ACCELERATE_VECTOR as u32;
pub const BULLET_TRANSFORM_ACCELERATE_POLAR: u32 =
    BulletTransformKindView::BULLET_TRANSFORM_ACCELERATE_POLAR as u32;
pub const BULLET_TRANSFORM_CHANGE_DIRECTION_RELATIVE: u32 =
    BulletTransformKindView::BULLET_TRANSFORM_CHANGE_DIRECTION_RELATIVE as u32;
pub const BULLET_TRANSFORM_CHANGE_DIRECTION_AIMED: u32 =
    BulletTransformKindView::BULLET_TRANSFORM_CHANGE_DIRECTION_AIMED as u32;
pub const BULLET_TRANSFORM_CHANGE_DIRECTION_ABSOLUTE: u32 =
    BulletTransformKindView::BULLET_TRANSFORM_CHANGE_DIRECTION_ABSOLUTE as u32;
pub const BULLET_TRANSFORM_BOUNCE_ALL_EDGES: u32 =
    BulletTransformKindView::BULLET_TRANSFORM_BOUNCE_ALL_EDGES as u32;
pub const BULLET_TRANSFORM_BOUNCE_EXCEPT_BOTTOM: u32 =
    BulletTransformKindView::BULLET_TRANSFORM_BOUNCE_EXCEPT_BOTTOM as u32;
pub const BULLET_TRANSFORM_SET_CANCEL_BEHAVIOR: u32 =
    BulletTransformKindView::BULLET_TRANSFORM_SET_CANCEL_BEHAVIOR as u32;
pub const BULLET_TRANSFORM_SET_CULL_DELAY: u32 =
    BulletTransformKindView::BULLET_TRANSFORM_SET_CULL_DELAY as u32;
pub const BULLET_TRANSFORM_SET_SPRITE: u32 =
    BulletTransformKindView::BULLET_TRANSFORM_SET_SPRITE as u32;
pub const BULLET_TRANSFORM_WAIT: u32 = BulletTransformKindView::BULLET_TRANSFORM_WAIT as u32;
pub const BULLET_TRANSFORM_DESPAWN: u32 =
    BulletTransformKindView::BULLET_TRANSFORM_DESPAWN as u32;
pub const BULLET_TRANSFORM_PLAY_SOUND: u32 =
    BulletTransformKindView::BULLET_TRANSFORM_PLAY_SOUND as u32;
pub const BULLET_TRANSFORM_WRAP_X: u32 = BulletTransformKindView::BULLET_TRANSFORM_WRAP_X as u32;
pub const BULLET_TRANSFORM_WRAP_Y: u32 = BulletTransformKindView::BULLET_TRANSFORM_WRAP_Y as u32;
pub const BULLET_TRANSFORM_SPAWN_CHILD_PATTERN: u32 =
    BulletTransformKindView::BULLET_TRANSFORM_SPAWN_CHILD_PATTERN as u32;
pub const BULLET_TRANSFORM_SET_OWNER_TAG: u32 =
    BulletTransformKindView::BULLET_TRANSFORM_SET_OWNER_TAG as u32;
pub const BULLET_TRANSFORM_JUMP: u32 = BulletTransformKindView::BULLET_TRANSFORM_JUMP as u32;
pub const BULLET_TRANSFORM_HOMING: u32 = BulletTransformKindView::BULLET_TRANSFORM_HOMING as u32;
pub const BULLET_TRANSFORM_BOUNCE_HORIZONTAL_ONLY: u32 =
    BulletTransformKindView::BULLET_TRANSFORM_BOUNCE_HORIZONTAL_ONLY as u32;
pub const BULLET_TRANSFORM_SKIP: u32 = BulletTransformKindView::BULLET_TRANSFORM_SKIP as u32;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BulletTransformPayloadView {
    pub float0: f32,
    pub float1: f32,
    // C++ anonymous union { int int0; short int0LowSigned16; };
    // int0 is the storage field; the signed low halfword is accessed through
    // the accessors below (little-endian target).
    pub int0: i32,
    pub int1: i32,
}

impl BulletTransformPayloadView {
    pub const fn zeroed() -> Self {
        Self {
            float0: 0.0,
            float1: 0.0,
            int0: 0,
            int1: 0,
        }
    }

    // C++ union member int0LowSigned16 (read).
    pub fn int0LowSigned16(&self) -> i16 {
        (self.int0 as u32 & 0xffffu32) as u16 as i16
    }

    // C++ union member int0LowSigned16 (write): only the low halfword is
    // overwritten, the high halfword of int0 is preserved.
    pub fn set_int0LowSigned16(&mut self, value: i16) {
        self.int0 = (self.int0 & !0xffff) | (value as u16 as i32);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BulletTransformRecordView {
    pub payload: BulletTransformPayloadView,
    pub kind: BulletTransformKindView,
    pub allowWhileActive: i32,
}

impl BulletTransformRecordView {
    pub const fn zeroed() -> Self {
        Self {
            payload: BulletTransformPayloadView::zeroed(),
            kind: BulletTransformKindView::BULLET_TRANSFORM_NONE,
            allowWhileActive: 0,
        }
    }
}

// ---------------------------------------------------------------------------
// BulletTransform.cpp
// ---------------------------------------------------------------------------

// C++: static __forceinline float SelectTransformAngle(
//     BulletRuntimeView *bullet, const float &value)
//
// Velocity and direction opcodes take an angle operand: values at or below
// -990 keep the bullet's angle, values at or above 990 aim at the player.
pub unsafe fn SelectTransformAngle(bullet: *mut BulletRuntimeView, value: f32) -> f32 {
    if value <= -990.0f32 {
        return (*bullet).angle;
    }
    if value >= 990.0f32 {
        let player = g_Player;
        if player.is_null() {
            // TODO(Player.hpp): g_Player is created by the Player batch; keep
            // the current bullet angle instead of dereferencing null headless.
            return (*bullet).angle;
        }
        return (*player).AngleFromPosition(&(*bullet).position as *const _);
    }
    value
}

unsafe fn LookupI32(table: &[i32], index: i32) -> i32 {
    if index < 0 {
        return 0;
    }
    table.get(index as usize).copied().unwrap_or(0)
}

unsafe fn MainSoundQueue() -> *mut EnemySoundQueueView {
    core::ptr::addr_of_mut!(crate::Main::g_MainSoundOwner) as *mut EnemySoundQueueView
}

// Target 0x00406D90-0x0040733D. Up to 18 transform records are executed per
// call. Numeric names are retained for the two TH10-only actions whose
// gameplay semantics remain unproven.
impl BulletRuntimeView {
    pub unsafe fn AdvanceTransformProgram(&mut self) {
        let this = self as *mut BulletRuntimeView;
        while (*this).transformIndex < 18 {
            let index = (*this).transformIndex;
            if index < 0 {
                // Native indexes the array unchecked; guard the signed index
                // so malformed jump targets cannot index out of bounds.
                return;
            }
            let record = (*this).transforms[index as usize];
            let kind = record.kind as u32;

            if kind == BULLET_TRANSFORM_NONE {
                return;
            }
            if record.allowWhileActive == 0 && (*this).activeTransformFlags != 0 {
                return;
            }
            if kind == BULLET_TRANSFORM_SKIP {
                (*this).transformIndex = index + 1;
                continue;
            }

            match kind {
                BULLET_TRANSFORM_DECELERATE => {
                    (*this).activeTransformFlags |= BULLET_TRANSFORM_DECELERATE;
                    (*this).exStates[0].timer.SetCurrent(0);
                    (*this).exStates[0].vector.z = 0.0f32;
                }

                BULLET_TRANSFORM_ACCELERATE_VECTOR => {
                    (*this).activeTransformFlags |= BULLET_TRANSFORM_ACCELERATE_VECTOR;
                    (*this).exStates[1].value0 = record.payload.float0;
                    (*this).exStates[1].value1 =
                        SelectTransformAngle(this, record.payload.float1);
                    (*this).exStates[1].timer.SetCurrent(0);
                    (*this).exStates[1].int0 = record.payload.int0;
                    let value1 = (*this).exStates[1].value1;
                    let value0 = (*this).exStates[1].value0;
                    (*this).exStates[1]
                        .vector
                        .FromAngleMagnitude(value1, value0);
                    if (*this).transformIndex != 0 && (*this).transformSound >= 0 {
                        (*MainSoundQueue()).QueueSoundSample((*this).transformSound, 0);
                    }
                }

                BULLET_TRANSFORM_ACCELERATE_POLAR => {
                    (*this).activeTransformFlags |= BULLET_TRANSFORM_ACCELERATE_POLAR;
                    (*this).exStates[2].value0 = record.payload.float0;
                    (*this).exStates[2].value1 = record.payload.float1;
                    (*this).exStates[2].timer.SetCurrent(0);
                    (*this).exStates[2].int0 = record.payload.int0;
                    if (*this).transformIndex != 0 && (*this).transformSound >= 0 {
                        (*MainSoundQueue()).QueueSoundSample((*this).transformSound, 0);
                    }
                }

                BULLET_TRANSFORM_CHANGE_DIRECTION_RELATIVE
                | BULLET_TRANSFORM_CHANGE_DIRECTION_AIMED
                | BULLET_TRANSFORM_CHANGE_DIRECTION_ABSOLUTE => {
                    let state = &mut (*this).exStates[3];
                    (*this).activeTransformFlags |= kind;
                    state.value1 = SelectTransformAngle(this, record.payload.float0);
                    state.value0 = if record.payload.float1 > -999.0f32 {
                        record.payload.float1
                    } else {
                        (*this).speed
                    };
                    if (state.timer.flags & 1u32) == 0 {
                        state.timer.current = 0;
                        state.timer.previous = -999999;
                        state.timer.subframe = 0.0f32;
                        state.timer.scale =
                            core::ptr::addr_of_mut!(crate::AnmManager::g_AnmGameSpeed);
                        state.timer.flags |= 1u32;
                    }
                    state.timer.current = 0;
                    state.timer.subframe = 0.0f32;
                    state.timer.previous = -1;
                    state.int0 = record.payload.int0;
                    state.int1 = record.payload.int1;
                    state.int2 = 0;
                }

                BULLET_TRANSFORM_BOUNCE_ALL_EDGES
                | BULLET_TRANSFORM_BOUNCE_EXCEPT_BOTTOM
                | BULLET_TRANSFORM_BOUNCE_HORIZONTAL_ONLY => {
                    (*this).activeTransformFlags |= kind;
                    (*this).exStates[4].value0 = record.payload.float0;
                    (*this).exStates[4].int1 = record.payload.int0;
                    (*this).exStates[4].int0 = 0;
                }

                BULLET_TRANSFORM_SET_CANCEL_BEHAVIOR => {
                    (*this).cancelBehavior = record.payload.int0;
                }

                BULLET_TRANSFORM_SET_CULL_DELAY => {
                    (*this).offscreenCullDelayFrames = record.payload.int0;
                    (*this).transformIndex = index + 1;
                    continue;
                }

                BULLET_TRANSFORM_SET_SPRITE => {
                    let manager = g_EnemyBulletManager as *mut BulletManagerView;
                    if !manager.is_null() {
                        let base = LookupI32(&g_BulletSpriteScriptBase, record.payload.int0);
                        let script = base.wrapping_add(record.payload.int1);
                        AnmVmStartScript(
                            (*manager).bulletAnm,
                            &mut (*this).vm as *mut _,
                            script,
                        );
                    }
                }

                BULLET_TRANSFORM_WAIT => {
                    (*this).activeTransformFlags |= kind;
                    (*this).exStates[5].timer.SetCurrent(record.payload.int0);
                }

                BULLET_TRANSFORM_DESPAWN => {
                    EnemyCancelBulletRecord(this as *mut u8);
                }

                BULLET_TRANSFORM_PLAY_SOUND => {
                    (*MainSoundQueue())
                        .QueueSoundCue(record.payload.int0, (*this).position.x);
                }

                BULLET_TRANSFORM_WRAP_X => {
                    (*this).activeTransformFlags |= kind;
                    (*this).exStates[6].timer.SetCurrent(record.payload.int0);
                }

                BULLET_TRANSFORM_WRAP_Y => {
                    (*this).activeTransformFlags |= kind;
                    (*this).exStates[7].timer.SetCurrent(record.payload.int0);
                }

                BULLET_TRANSFORM_SPAWN_CHILD_PATTERN => {
                    // A child pattern spans this record and the next one.
                    let mut pattern: BulletSpawnDescriptorView =
                        MaybeUninit::zeroed().assume_init();
                    pattern.position = (*this).position;
                    let despawnAfter = (record.payload.int0 as u32) & 0x80000000u32;
                    let packed = record.payload.int0;
                    pattern.aimMode = 0;
                    pattern.bulletType = 0;
                    pattern.color = ((packed as u32 >> 8) & 0xff) as u8 as i8 as i16;
                    pattern.speed1 = record.payload.float0;
                    pattern.transformStartIndex = packed & 0xff;
                    pattern.count1 = record.payload.int1 as i16;
                    let speed2Bits = record.payload.float1.to_bits();
                    if index + 1 >= 18 {
                        // Malformed record pair: stop advancing.
                        (*this).transformIndex = index + 1;
                        return;
                    }
                    let next = (*this).transforms[(index + 1) as usize];
                    let count2 = next.payload.int0 as i16;
                    let flags = next.payload.int1 as u32;
                    pattern.count2 = count2;
                    pattern.speed2 = f32::from_bits(speed2Bits);
                    pattern.transformFlags = flags;
                    pattern.angle = next.payload.float0;
                    pattern.angleStep = next.payload.float1;
                    pattern.transformSound = -1;
                    pattern.transforms = (*this).transforms;
                    SpawnBulletPattern(
                        g_EnemyBulletManager as *mut BulletManagerView,
                        &mut pattern as *mut BulletSpawnDescriptorView,
                    );
                    (*this).transformIndex = index + 2;
                    if despawnAfter == 0 {
                        continue;
                    }
                    EnemyCancelBulletRecord(this as *mut u8);
                    // C++ breaks out of the switch and then runs the trailing
                    // ++transformIndex (so index + 3).
                }

                BULLET_TRANSFORM_SET_OWNER_TAG => {
                    (*this).ownerTag = record.payload.int0;
                    (*this).transformIndex = index + 1;
                    continue;
                }

                BULLET_TRANSFORM_JUMP => {
                    (*this).transformIndex = record.payload.int0;
                    continue;
                }

                BULLET_TRANSFORM_HOMING => {
                    // The homing opcode value is also its active-transform flag bit.
                    let state = &mut *(&mut (*this).exStates[8] as *mut BulletExStateView
                        as *mut BulletHomingStateView);
                    (*this).activeTransformFlags |= BULLET_TRANSFORM_HOMING;
                    state.turnFactor = record.payload.float0;
                    state.targetAngleOffset = record.payload.float1;
                    if (state.timer.flags & 1u32) == 0 {
                        state.timer.current = 0;
                        state.timer.previous = -999999;
                        state.timer.subframe = 0.0f32;
                        state.timer.scale =
                            core::ptr::addr_of_mut!(crate::AnmManager::g_AnmGameSpeed);
                        state.timer.flags |= 1u32;
                    }
                    state.timer.current = 0;
                    state.timer.subframe = 0.0f32;
                    state.timer.previous = -1;
                    state.durationFrames = record.payload.int0;
                }

                _ => {}
            }
            (*this).transformIndex += 1;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::BulletManager::BulletRuntimeView;
    use crate::Platform::g_PlatformTestLock;

    fn zeroed_bullet() -> BulletRuntimeView {
        unsafe { MaybeUninit::zeroed().assume_init() }
    }

    fn record(
        kind: BulletTransformKindView,
        float0: f32,
        float1: f32,
        int0: i32,
        int1: i32,
    ) -> BulletTransformRecordView {
        BulletTransformRecordView {
            payload: BulletTransformPayloadView {
                float0,
                float1,
                int0,
                int1,
            },
            kind,
            allowWhileActive: 1,
        }
    }

    #[test]
    fn transform_layout_matches_native() {
        assert_eq!(core::mem::size_of::<BulletTransformKindView>(), 4);
        assert_eq!(core::mem::size_of::<BulletTransformPayloadView>(), 0x10);
        assert_eq!(core::mem::size_of::<BulletTransformRecordView>(), 0x18);
        assert_eq!(
            core::mem::offset_of!(BulletTransformPayloadView, int0),
            0x08
        );
        assert_eq!(
            core::mem::offset_of!(BulletTransformRecordView, kind),
            0x10
        );
        assert_eq!(
            core::mem::offset_of!(BulletTransformRecordView, allowWhileActive),
            0x14
        );
        assert_eq!(BULLET_TRANSFORM_NONE, 0);
        assert_eq!(BULLET_TRANSFORM_DECELERATE, 1);
        assert_eq!(BULLET_TRANSFORM_ACCELERATE_VECTOR, 0x10);
        assert_eq!(BULLET_TRANSFORM_HOMING, 0x04000000);
        assert_eq!(BULLET_TRANSFORM_SKIP, 0x80000000);
    }

    #[test]
    fn payload_low_halfword_accessors() {
        let mut payload = BulletTransformPayloadView::zeroed();
        payload.int0 = 0x1234_0000;
        assert_eq!(payload.int0LowSigned16(), 0);
        payload.set_int0LowSigned16(-2);
        assert_eq!(payload.int0, 0x1234_FFFEu32 as i32);
        assert_eq!(payload.int0LowSigned16(), -2);
        payload.set_int0LowSigned16(0x7fff);
        assert_eq!(payload.int0, 0x1234_7fff);
        assert_eq!(payload.int0LowSigned16(), 0x7fff);
    }

    #[test]
    fn simple_transform_ops_advance_program() {
        let mut bullet = zeroed_bullet();
        bullet.transformSound = -1;
        bullet.exStates[0].vector.z = 5.0;
        bullet.transforms[0] = record(BulletTransformKindView::BULLET_TRANSFORM_DECELERATE, 0.0, 0.0, 0, 0);
        bullet.transforms[1] = record(BulletTransformKindView::BULLET_TRANSFORM_SKIP, 0.0, 0.0, 0, 0);
        bullet.transforms[2] = record(BulletTransformKindView::BULLET_TRANSFORM_SET_CULL_DELAY, 0.0, 0.0, 7, 0);
        bullet.transforms[3] = record(BulletTransformKindView::BULLET_TRANSFORM_SET_OWNER_TAG, 0.0, 0.0, 42, 0);
        bullet.transforms[4] = record(BulletTransformKindView::BULLET_TRANSFORM_SET_CANCEL_BEHAVIOR, 0.0, 0.0, 3, 0);
        bullet.transforms[5] = record(BulletTransformKindView::BULLET_TRANSFORM_WAIT, 0.0, 0.0, 9, 0);

        unsafe {
            bullet.AdvanceTransformProgram();
        }

        assert_eq!(bullet.transformIndex, 6);
        assert_eq!(bullet.activeTransformFlags, 1 | 0x8000);
        assert_eq!(bullet.offscreenCullDelayFrames, 7);
        assert_eq!(bullet.ownerTag, 42);
        assert_eq!(bullet.cancelBehavior, 3);
        assert_eq!(bullet.exStates[0].vector.z, 0.0);
        assert_eq!(bullet.exStates[0].timer.current, 0);
        assert_eq!(bullet.exStates[0].timer.previous, -1);
        assert_eq!(bullet.exStates[0].timer.flags, 1);
        assert_eq!(bullet.exStates[5].timer.current, 9);
        assert_eq!(bullet.exStates[5].timer.flags, 1);
    }

    #[test]
    fn jumpe_loop_reaches_none_and_stops() {
        let mut bullet = zeroed_bullet();
        bullet.transformSound = -1;
        bullet.transforms[0] = record(BulletTransformKindView::BULLET_TRANSFORM_JUMP, 0.0, 0.0, 2, 0);
        bullet.transforms[1] = record(BulletTransformKindView::BULLET_TRANSFORM_SET_CANCEL_BEHAVIOR, 0.0, 0.0, 99, 0);
        bullet.transforms[2] = record(BulletTransformKindView::BULLET_TRANSFORM_SET_OWNER_TAG, 0.0, 0.0, 5, 0);
        unsafe {
            bullet.AdvanceTransformProgram();
        }
        assert_eq!(bullet.transformIndex, 3);
        assert_eq!(bullet.ownerTag, 5);
        assert_eq!(bullet.cancelBehavior, 0);
    }

    #[test]
    fn acceleration_direction_bounce_and_homing_records() {
        let mut bullet = zeroed_bullet();
        bullet.transformSound = -1;
        bullet.transforms[0] = record(
            BulletTransformKindView::BULLET_TRANSFORM_ACCELERATE_VECTOR,
            2.0,
            0.0,
            10,
            0,
        );
        bullet.transforms[1] = record(
            BulletTransformKindView::BULLET_TRANSFORM_ACCELERATE_POLAR,
            0.5,
            0.25,
            20,
            0,
        );
        bullet.transforms[2] = record(
            BulletTransformKindView::BULLET_TRANSFORM_CHANGE_DIRECTION_RELATIVE,
            1.5,
            3.0,
            5,
            2,
        );
        bullet.transforms[3] = record(
            BulletTransformKindView::BULLET_TRANSFORM_BOUNCE_ALL_EDGES,
            2.5,
            0.0,
            4,
            0,
        );
        bullet.transforms[4] = record(
            BulletTransformKindView::BULLET_TRANSFORM_HOMING,
            0.1,
            -0.2,
            30,
            0,
        );

        unsafe {
            bullet.AdvanceTransformProgram();
        }

        assert_eq!(bullet.transformIndex, 5);
        let expected = BULLET_TRANSFORM_ACCELERATE_VECTOR
            | BULLET_TRANSFORM_ACCELERATE_POLAR
            | BULLET_TRANSFORM_CHANGE_DIRECTION_RELATIVE
            | BULLET_TRANSFORM_BOUNCE_ALL_EDGES
            | BULLET_TRANSFORM_HOMING;
        assert_eq!(bullet.activeTransformFlags, expected);

        let accel = &bullet.exStates[1];
        assert_eq!(accel.value0, 2.0);
        assert_eq!(accel.value1, 0.0);
        assert_eq!(accel.int0, 10);
        assert!((accel.vector.x - 2.0).abs() < 1e-5);
        assert!(accel.vector.y.abs() < 1e-5);

        let polar = &bullet.exStates[2];
        assert_eq!(polar.value0, 0.5);
        assert_eq!(polar.value1, 0.25);
        assert_eq!(polar.int0, 20);

        let dir = &bullet.exStates[3];
        assert_eq!(dir.value0, 3.0);
        assert_eq!(dir.value1, 1.5);
        assert_eq!(dir.int0, 5);
        assert_eq!(dir.int1, 2);
        assert_eq!(dir.int2, 0);
        assert_eq!(dir.timer.flags, 1);
        assert_eq!(dir.timer.current, 0);
        assert_eq!(dir.timer.previous, -1);
        assert_eq!(
            dir.timer.scale,
            core::ptr::addr_of_mut!(crate::AnmManager::g_AnmGameSpeed)
        );

        let bounce = &bullet.exStates[4];
        assert_eq!(bounce.value0, 2.5);
        assert_eq!(bounce.int1, 4);
        assert_eq!(bounce.int0, 0);

        let homing = unsafe {
            &*(&bullet.exStates[8] as *const BulletExStateView as *const BulletHomingStateView)
        };
        assert_eq!(homing.turnFactor, 0.1);
        assert_eq!(homing.targetAngleOffset, -0.2);
        assert_eq!(homing.durationFrames, 30);
        assert_eq!(homing.timer.flags, 1);
        assert_eq!(homing.timer.previous, -1);
        assert_eq!(
            homing.timer.scale,
            core::ptr::addr_of_mut!(crate::AnmManager::g_AnmGameSpeed)
        );
    }

    #[test]
    fn select_transform_angle_sentinels() {
        let _guard = g_PlatformTestLock
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        let mut bullet = zeroed_bullet();
        bullet.angle = 0.7;
        unsafe {
            assert_eq!(SelectTransformAngle(&mut bullet, -990.0), 0.7);
            assert_eq!(SelectTransformAngle(&mut bullet, -1000.0), 0.7);
            assert_eq!(SelectTransformAngle(&mut bullet, 0.25), 0.25);
        }

        // >= 990 aims at the player: player at (0,0), bullet at (10,0) gives pi.
        let mut player = unsafe {
            MaybeUninit::<crate::BulletManager::Player>::zeroed().assume_init()
        };
        player.drawPosition.x = 0.0;
        player.drawPosition.y = 0.0;
        bullet.position.x = 10.0;
        bullet.position.y = 0.0;
        let previous_player = unsafe { g_Player };
        unsafe {
            g_Player = &mut player as *mut _;
            let aimed = SelectTransformAngle(&mut bullet, 990.0);
            assert!((aimed - core::f32::consts::PI).abs() < 1e-5);
            g_Player = previous_player;
        }
    }
}
