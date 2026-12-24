// Port of BulletRuntime.cpp.

use core::ffi::c_void;
use core::mem::MaybeUninit;

use crate::AnmManager::{g_AnmGameSpeed, AnmFloat3View, AnmRenderManagerView, AnmVmView};
use crate::BulletManager::{
    g_EnemyBulletManager, g_Player, BulletManagerView, BulletPositionView, BulletRuntimeView,
    PlayerFloat3,
};
use crate::BulletTransform::BULLET_TRANSFORM_HOMING;
use crate::EnemySoundQueue::EnemySoundQueueView;

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BulletVectorView {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

impl BulletVectorView {
    // C++: BulletVectorView() {}
    pub const fn new() -> Self {
        Self {
            x: 0.0,
            y: 0.0,
            z: 0.0,
        }
    }

    // C++: BulletVectorView(float x, float y, float z)
    pub const fn from_xyz(x: f32, y: f32, z: f32) -> Self {
        Self { x, y, z }
    }
}

impl core::ops::Mul<f32> for BulletVectorView {
    type Output = BulletVectorView;
    fn mul(self, scalar: f32) -> BulletVectorView {
        BulletVectorView::from_xyz(self.x * scalar, self.y * scalar, self.z * scalar)
    }
}

impl core::ops::AddAssign for BulletVectorView {
    fn add_assign(&mut self, other: BulletVectorView) {
        self.x += other.x;
        self.y += other.y;
        self.z += other.z;
    }
}

// TODO(PlayerCollision.hpp): PlayerCollisionPositionView lives in
// PlayerCollision.hpp (PlayerCollision.rs is not ported yet). Local view and
// todo!() stub so BulletUpdateRuntime type-checks.
#[repr(C)]
pub struct PlayerCollisionPositionView {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

impl PlayerCollisionPositionView {
    // Delegates to the real body in PlayerCollision.rs (0x004266B0).
    pub fn CheckPlayerCollision(&self, player: *mut c_void, collisionSize: *const f32) -> i32 {
        unsafe {
            let view = self as *const PlayerCollisionPositionView
                as *const crate::PlayerCollision::PlayerCollisionPositionView;
            (*view).CheckPlayerCollision(player as *mut crate::Player::Player, collisionSize)
        }
    }
}

unsafe fn MainSoundQueue() -> *mut EnemySoundQueueView {
    core::ptr::addr_of_mut!(crate::Main::g_MainSoundOwner) as *mut EnemySoundQueueView
}

unsafe fn AddVelocityTimesGameSpeed(bullet: *mut BulletRuntimeView, extraScale: f32) {
    let position =
        &mut *(&mut (*bullet).position as *mut PlayerFloat3 as *mut BulletVectorView);
    let velocity =
        &*(&(*bullet).velocity as *const PlayerFloat3 as *const BulletVectorView);
    // C++: position += (velocity * g_AnmGameSpeed) * extraScale
    *position += (*velocity * g_AnmGameSpeed) * extraScale;
}

// Target 0x00406240. TH10 passes the bullet as one callee-clean stack argument.
pub unsafe fn BulletUpdateRuntime(bullet: *mut BulletRuntimeView) -> i32 {
    if ((*bullet).flags & 8u32) != 0 {
        (*bullet).Deactivate();
        return -1;
    }

    let mut runActive = false;
    match (*bullet).state {
        3 => {
            AddVelocityTimesGameSpeed(bullet, 0.5f32);
        }

        2 => {
            AddVelocityTimesGameSpeed(bullet, 0.5f32);
            if (*bullet).vm.intVar0 != 0 {
                (*bullet).state = 1;
                runActive = true;
            }
        }

        1 => {
            runActive = true;
        }

        _ => {}
    }

    if runActive {
        (*bullet).AdvanceTransformProgram();
        if (*bullet).activeTransformFlags != 0 {
            if ((*bullet).activeTransformFlags & 0x00000001u32) != 0 {
                (*bullet).UpdateDeceleration();
            }
            if ((*bullet).activeTransformFlags & 0x00000010u32) != 0 {
                (*bullet).UpdateVectorAcceleration();
            }
            if ((*bullet).activeTransformFlags & 0x00000020u32) != 0 {
                (*bullet).UpdatePolarAcceleration();
            }
            if ((*bullet).activeTransformFlags & 0x00000040u32) != 0 {
                (*bullet).UpdateRelativeDirectionChange();
            }
            if ((*bullet).activeTransformFlags & 0x00000100u32) != 0 {
                (*bullet).UpdateAbsoluteDirectionChange();
            }
            if ((*bullet).activeTransformFlags & 0x00000080u32) != 0 {
                (*bullet).UpdateAimedDirectionChange();
            }
            if ((*bullet).activeTransformFlags & 0x08000c00u32) != 0 {
                (*bullet).UpdateBoundaryBounce();
            }
            if ((*bullet).activeTransformFlags & BULLET_TRANSFORM_HOMING) != 0 {
                (*bullet).UpdateHoming();
            }
            if ((*bullet).activeTransformFlags & 0x00008000u32) != 0 {
                if (*bullet).exStates[5].timer.current <= 0 {
                    (*bullet).activeTransformFlags ^= 0x00008000u32;
                } else {
                    (*bullet).exStates[5].timer.Add(-1.0f32);
                }
            }
        }

        AddVelocityTimesGameSpeed(bullet, 1.0f32);

        if ((*bullet).flags & 2u32) != 0 {
            let collision = (*(&(*bullet).position as *const PlayerFloat3
                as *const PlayerCollisionPositionView))
                .CheckPlayerCollision(
                    g_Player as *mut c_void,
                    &(*bullet).collisionWidth as *const f32,
                );
            if collision == 1 {
                (*bullet).state = 3;
                (*bullet).vm.pendingInterrupt = 1;
                if (*bullet).effectScript >= 0 {
                    let manager = g_EnemyBulletManager as *mut BulletManagerView;
                    if !manager.is_null() {
                        let anm = (*manager).bulletAnm;
                        if !anm.is_null() {
                            (*anm).CreateVmAtWorldVariant0(
                                (*bullet).effectScript,
                                &(*bullet).position as *const PlayerFloat3
                                    as *const AnmFloat3View,
                            );
                        }
                    }
                }
            } else if collision == 2 && ((*bullet).flags & 4u32) == 0 {
                (*bullet).flags |= 4u32;
                let manager = g_EnemyBulletManager as *mut BulletManagerView;
                if !manager.is_null() {
                    let anm = (*manager).bulletAnm;
                    if !anm.is_null() {
                        (*anm).CreateVmAtWorldVariant0(
                            0x1b2,
                            &(*bullet).position as *const PlayerFloat3 as *const AnmFloat3View,
                        );
                    }
                }
                (*MainSoundQueue()).QueueSoundCue(0x1c, (*bullet).position.x);
            }
        }
    }

    if !(*bullet).vm.loadedSprite.is_null() {
        if ((*bullet).activeTransformFlags & 0x00100000u32) != 0 {
            (*bullet).UpdateHorizontalWrap();
        }
        if ((*bullet).activeTransformFlags & 0x00200000u32) != 0 {
            (*bullet).UpdateVerticalWrap();
        }
        if (*bullet).offscreenCullDelayFrames <= 0 {
            let sprite = (*bullet).vm.loadedSprite;
            let outside = (*(&(*bullet).position as *const PlayerFloat3
                as *const BulletPositionView))
                .IsOutsidePlayfield((*sprite).width, (*sprite).height);
            if outside != 0 {
                (*bullet).Deactivate();
                return -1;
            }
        }
    }

    if (*bullet).cancelBehavior != 0 {
        (*bullet).cancelBehavior = (*bullet).cancelBehavior.wrapping_sub(1);
    }
    if (*bullet).offscreenCullDelayFrames > 0 {
        (*bullet).offscreenCullDelayFrames =
            (*bullet).offscreenCullDelayFrames.wrapping_sub(1);
    }

    if AnmRenderManagerView::ExecuteScript(&mut (*bullet).vm as *mut AnmVmView) != 0 {
        (*bullet).Deactivate();
        return -1;
    }
    0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bullet_vector_view_layout_and_arithmetic() {
        assert_eq!(core::mem::size_of::<BulletVectorView>(), 0x0c);
        let v = BulletVectorView::from_xyz(1.0, -2.0, 0.5);
        assert_eq!(v * 2.0, BulletVectorView::from_xyz(2.0, -4.0, 1.0));
        let mut acc = BulletVectorView::new();
        acc += v;
        acc += BulletVectorView::from_xyz(1.0, 2.0, 0.5);
        assert_eq!(acc, BulletVectorView::from_xyz(2.0, 0.0, 1.0));
    }

    #[test]
    fn flag_eight_deactivates_without_running_scripts() {
        let mut bullet: BulletRuntimeView = unsafe { MaybeUninit::zeroed().assume_init() };
        bullet.flags = 8;
        bullet.state = 1;
        bullet.stateTimer.current = 5;
        bullet.activeTimer.current = 7;
        let result = unsafe { BulletUpdateRuntime(&mut bullet) };
        assert_eq!(result, -1);
        assert_eq!(bullet.state, 0);
        assert_eq!(bullet.stateTimer.current, 0);
        assert_eq!(bullet.activeTimer.current, 0);
        assert_eq!(bullet.stateTimer.previous, -1);
    }
}
