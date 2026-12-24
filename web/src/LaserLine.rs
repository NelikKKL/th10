// Port of LaserLine.cpp (and Player::CheckLaserContact, whose body lives in
// LaserLine.cpp in the original).

use core::ptr::addr_of_mut;

use crate::AnmManager::{
    g_AnmGameSpeed, g_AnmRenderManagerView, AddNormalizeAngle, AnmFloat3View, AnmVmView,
};
use crate::AnmManager::AnmRenderManagerView;
use crate::BulletManager::g_Player;
use crate::EnemyLaser::{
    EnemyLaserLineView, EnemyLaserPatternRecordView, EnemyLaserVectorView,
};
use crate::EnemyLaserLine::EnemyLaserAccelerationRecordView;
use crate::EnemyPrimaryResources::g_EnemyPrimaryResourceOwner;
use crate::EnemySoundQueue::EnemySoundQueueView;
use crate::Gui::g_GuiView;
use crate::Main::g_MainSoundOwner;
use crate::Player::{Player, PlayerFloat3, PlayerHandleCollisionHit};

unsafe fn AddLaserPosition<'a>(
    position: &'a mut EnemyLaserVectorView,
    delta: &EnemyLaserVectorView,
) -> &'a mut EnemyLaserVectorView {
    position.x += delta.x;
    position.y += delta.y;
    position.z += delta.z;
    position
}

unsafe fn SetLaserScaleComponent(component: *mut f32, flags: *mut u32, value: f32) {
    *flags |= 8u32;
    *component = value;
}

// Rotate X/Y while the caller retains relative Z for its complete bounds copies.
unsafe fn RotateContactPosition(
    result: *mut AnmFloat3View,
    position: *const AnmFloat3View,
    angle: f32,
) {
    let inverseAngle = -(angle as f64);
    let sine = inverseAngle.sin() as f32;
    let cosine = inverseAngle.cos() as f32;
    (*result).x = (*position).x * cosine - sine * (*position).y;
    (*result).y = sine * (*position).x + cosine * (*position).y;
}

// LaserLine.cpp: Player::CheckLaserContact (target 0x004267F0).
//
// Player.rs currently defines an inherent `CheckLaserContact` todo!() stub
// (the body was not ported there because it lives in LaserLine.cpp). Until
// that stub is removed, the real implementation is exposed as a trait method
// with the same name and called through UFCS.
pub trait PlayerLaserContact {
    fn CheckLaserContact(
        &mut self,
        origin: *const PlayerFloat3,
        angle: f32,
        width: f32,
        length: f32,
    ) -> i32;
}

impl PlayerLaserContact for Player {
    fn CheckLaserContact(
        &mut self,
        origin: *const PlayerFloat3,
        angle: f32,
        width: f32,
        length: f32,
    ) -> i32 {
        unsafe {
            let origin = &*origin;
            let rotated = AnmFloat3View::from_xyz(
                self.drawPosition.x - origin.x,
                self.drawPosition.y - origin.y,
                self.drawPosition.z - origin.z,
            );
            let lower = rotated;
            let mut rotatedOut = AnmFloat3View::new();
            RotateContactPosition(&mut rotatedOut, &lower, angle);
            let halfSize = AnmFloat3View::from_xyz(
                self.extent0.x,
                self.extent0.y,
                self.extent0.z,
            );
            let lower = rotatedOut - halfSize;
            let upper = rotatedOut + halfSize;
            if !(lower.x > length)
                && !(width * 0.5f32 < lower.y)
                && !(upper.x < 0.0f32)
                && !(width * -0.5f32 > upper.y)
            {
                if !g_GuiView.is_null() && !(*g_GuiView).message.is_null() {
                    return 0;
                }
                if self.runtimeState == 2 || self.runtimeState == 4 || self.runtimeState == 3 {
                    return 0;
                }
                if self.highlightTimer.current > 0 {
                    return 0;
                }
                PlayerHandleCollisionHit(self as *mut Player);
                return 1;
            }
            if !(lower.x > length)
                && !(upper.x < 0.0f32)
                && !(width * 1.5f32 < lower.y)
                && !(width * -1.5f32 > lower.y)
            {
                return 2;
            }
            0
        }
    }
}

// Target 0x0041D3D0: EnemyLaserLineView::Update
impl EnemyLaserLineView {
    pub unsafe fn Update(&mut self) -> i32 {
        self.RunCommands();
        if self.flags != 0 {
            if (self.flags & 1u32) != 0 {
                self.Motion0001();
            }
            if (self.flags & 0x10u32) != 0 {
                self.Motion0010();
            }
            if (self.flags & 0x20u32) != 0 {
                self.Motion0020();
            }
            if (self.flags & 0x40u32) != 0 {
                self.Motion0040();
            }
            if (self.flags & 0x100u32) != 0 {
                self.Motion0100();
            }
            if (self.flags & 0x80u32) != 0 {
                self.Motion0080();
            }
            if (self.flags & 0x0800_0c00u32) != 0 {
                self.Bounce();
            }
            if (self.flags & 0x100000u32) != 0 {
                self.Motion100000();
            }
            if (self.flags & 0x200000u32) != 0 {
                self.Motion200000();
            }
            if (self.flags & 0x0400_0000u32) != 0 {
                self.Motion4000000();
            }
            if (self.flags & 0x8000u32) != 0 {
                if self.patterns[5].timer.current <= 0 {
                    self.flags ^= 0x8000u32;
                } else {
                    self.patterns[5].timer.Add(-1.0f32);
                }
            }
        }
        if self.length < self.request.maximumLength {
            self.length += g_AnmGameSpeed * self.growSpeed;
            if self.length > self.request.maximumLength {
                self.length = self.request.maximumLength;
            }
        } else {
            self.traveled += g_AnmGameSpeed * self.growSpeed;
            let mut delta = EnemyLaserVectorView::new();
            delta.x = g_AnmGameSpeed * self.velocity.x;
            delta.y = g_AnmGameSpeed * self.velocity.y;
            delta.z = g_AnmGameSpeed * self.velocity.z;
            AddLaserPosition(&mut self.position, &delta);
            if self.request.terminalDistance > 0.0f32
                && self.traveled + self.length > self.request.terminalDistance
            {
                self.length = self.request.terminalDistance - self.traveled;
                self.request.maximumLength = self.length;
                if self.length <= 0.0f32 {
                    return 1;
                }
            }
        }
        if self.holdTimer.current <= 0 {
            // The native polar helper writes only X/Y; Z prefill is unknown;
            // the following bounds helper consumes X/Y only.
            let mut head = EnemyLaserVectorView::new();
            head.FromAngleMagnitude(self.angle, self.length);
            AddLaserPosition(&mut head, &self.position);
            if self.position.IsOutsidePlayfield(self.width, self.width) != 0
                && head.IsOutsidePlayfield(self.width, self.width) != 0
            {
                return 1;
            }
        } else {
            self.holdTimer.Add(-1.0f32);
        }

        if self.length > 16.0f32 && self.width > 3.0f32 {
            let mut point = EnemyLaserVectorView::new();
            point.FromAngleMagnitude(self.angle, self.length * 0.1f32);
            AddLaserPosition(&mut point, &self.position);
            let collisionWidth = if self.width < 32.0f32 {
                self.width * 0.5f32
            } else {
                self.width - (self.width + 16.0f32) * 0.5f32
            };
            let player = g_Player as *mut Player;
            if !player.is_null() {
                let collision = <Player as PlayerLaserContact>::CheckLaserContact(
                    &mut *player,
                    &point as *const EnemyLaserVectorView as *const PlayerFloat3,
                    self.angle,
                    collisionWidth,
                    self.length * 0.800000011920929f32,
                );
                if collision == 1 {
                    let mut hitSize = EnemyLaserVectorView {
                        x: 32.0f32,
                        y: 32.0f32,
                        z: 0.0f32,
                    };
                    self.CheckCollisionBox(
                        &mut (*player).drawPosition as *mut PlayerFloat3
                            as *mut EnemyLaserVectorView,
                        &mut hitSize,
                        0,
                    );
                } else if collision == 2 && (self.age.current % 5) == 0 {
                    if !g_EnemyPrimaryResourceOwner.is_null() {
                        let resource = (*g_EnemyPrimaryResourceOwner).primaryEnemyResource;
                        if !resource.is_null() {
                            (*resource).CreateVmAtWorldVariant0(
                                434,
                                &(*player).drawPosition as *const PlayerFloat3
                                    as *const AnmFloat3View,
                            );
                        }
                    }
                    let sound = addr_of_mut!(g_MainSoundOwner) as *mut EnemySoundQueueView;
                    (*sound).QueueSoundCue(28, self.position.x);
                }
            }
        }
        let mut sprite = self.primaryVm.loadedSprite;
        let vm = &mut self.primaryVm as *mut AnmVmView;
        if !sprite.is_null() {
            SetLaserScaleComponent(
                addr_of_mut!((*vm).scaleX),
                addr_of_mut!((*vm).flags35C),
                self.width / (*sprite).width,
            );
        }
        sprite = self.primaryVm.loadedSprite;
        if !sprite.is_null() {
            SetLaserScaleComponent(
                addr_of_mut!((*vm).scaleY),
                addr_of_mut!((*vm).flags35C),
                self.length / (*sprite).height,
            );
        }
        AnmRenderManagerView::ExecuteScript(vm);
        if self.traveled == 0.0f32 {
            let secondary = &mut self.secondaryVm as *mut AnmVmView;
            AnmRenderManagerView::ExecuteScript(secondary);
        }
        0
    }

    // Target 0x0041D2C0, current origin classification remains indeterminate.
    pub unsafe fn Motion0010(&mut self) {
        let motion = &mut self.patterns[1] as *mut EnemyLaserPatternRecordView
            as *mut EnemyLaserAccelerationRecordView;
        if (*motion).timer.current >= (*motion).duration {
            self.flags &= !0x10u32;
        } else {
            self.growSpeed += g_AnmGameSpeed * (*motion).growAcceleration;
            let mut delta = EnemyLaserVectorView::new();
            delta.x = g_AnmGameSpeed * (*motion).velocityAcceleration.x;
            delta.y = g_AnmGameSpeed * (*motion).velocityAcceleration.y;
            delta.z = g_AnmGameSpeed * (*motion).velocityAcceleration.z;
            AddLaserPosition(&mut self.velocity, &delta);
            if self.velocity.x.abs() > 0.0001f32 || self.velocity.y.abs() > 0.0001f32 {
                self.angle = (self.velocity.y as f64).atan2(self.velocity.x as f64) as f32;
            }
        }
        (*motion).timer.Tick();
    }
}

unsafe fn SetLaserScreenPosition(
    destination: *mut AnmFloat3View,
    position: *const EnemyLaserVectorView,
) {
    (*destination).x = (*position).x + 224.0f32;
    (*destination).y = (*position).y + 16.0f32;
    (*destination).z = (*position).z;
}

// Target 0x0041D7C0: EnemyLaserLineView::Draw
impl EnemyLaserLineView {
    pub unsafe fn Draw(&mut self) -> i32 {
        let vm = &mut self.primaryVm as *mut AnmVmView;
        SetLaserScreenPosition(addr_of_mut!((*vm).position), &self.position);
        (*vm).rotation.z = AddNormalizeAngle(self.angle, 1.5707964f32);
        (*vm).flags35C |= 4u32;
        if !g_AnmRenderManagerView.is_null() {
            (*g_AnmRenderManagerView).Draw(vm);
        }
        if self.traveled == 0.0f32 {
            let secondary = &mut self.secondaryVm as *mut AnmVmView;
            SetLaserScreenPosition(addr_of_mut!((*secondary).position), &self.position);
            if !g_AnmRenderManagerView.is_null() {
                (*g_AnmRenderManagerView).Draw(secondary);
            }
        }
        0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rotate_contact_position_matches_target_math() {
        let position = AnmFloat3View::from_xyz(1.0, 0.0, 5.0);
        let mut result = AnmFloat3View::new();
        unsafe {
            RotateContactPosition(&mut result, &position, 0.0);
        }
        assert!((result.x - 1.0).abs() < 0.0001);
        assert!(result.y.abs() < 0.0001);

        let mut result90 = AnmFloat3View::new();
        unsafe {
            RotateContactPosition(&mut result90, &position, 1.5707964f32);
        }
        // -angle rotates (1,0) to (0,-1).
        assert!(result90.x.abs() < 0.0001);
        assert!((result90.y + 1.0).abs() < 0.0001);
    }
}
