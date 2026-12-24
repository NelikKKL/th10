// Port of LaserType1.cpp.

use core::ptr::addr_of_mut;

use crate::AnmManager::{
    g_AnmGameSpeed, g_AnmRenderManagerView, AddNormalizeAngle, AnmFloat3View, AnmVmView,
};
use crate::AnmManager::AnmRenderManagerView;
use crate::AnmVmStartScript::AnmVmStartScript;
use crate::BulletManager::g_Player;
use crate::EnemyLaser::{
    EnemyLaserBulletSpriteScriptBase, EnemyLaserManagerStorageView, EnemyLaserVectorView,
};
use crate::EnemyLaserType1::EnemyLaserType1View;
use crate::EnemyPrimaryResources::g_EnemyPrimaryResourceOwner;
use crate::EnemySoundQueue::EnemySoundQueueView;
use crate::Gui::{g_EnemyLaserManager, g_EnemyManager};
use crate::LaserLine::PlayerLaserContact;
use crate::Main::g_MainSoundOwner;
use crate::Player::{Player, PlayerFloat3};

unsafe fn AddType1Position<'a>(
    position: &'a mut EnemyLaserVectorView,
    delta: &EnemyLaserVectorView,
) -> &'a mut EnemyLaserVectorView {
    position.x += delta.x;
    position.y += delta.y;
    position.z += delta.z;
    position
}

unsafe fn SetType1ScaleComponent(component: *mut f32, flags: *mut u32, value: f32) {
    *flags |= 8u32;
    *component = value;
}

// Target 41E5C0: slot 4, copies 126 dwords, RET 4/EAX 0. Width starts at 2;
// request 2C is growth speed, independent of request 28's eventual beam width.
impl EnemyLaserType1View {
    pub unsafe fn Initialize(&mut self, initial: *const crate::EnemyLaser::EnemyLaserType1RequestView) -> i32 {
        self.request = *initial;
        self.state = 3;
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
        if (self.request.flags44 & 2u32) != 0 {
            (*vm).flags35C = ((*vm).flags35C & !0x20u32) | 0x10u32;
        }
        self.primaryVm.flags35C = (self.primaryVm.flags35C & 0xfc63_ffffu32) | 0x0060_0000u32;
        let vm = &mut self.secondaryVm as *mut AnmVmView;
        AnmVmStartScript(resource, vm, self.request.color as i32 + 0x103);
        self.secondaryVm.pendingInterrupt = 2;
        AnmRenderManagerView::ExecuteScript(vm);
        (*vm).flags35C = ((*vm).flags35C & !0x20u32) | 0x10u32;
        self.secondaryVm.flags35C = (self.secondaryVm.flags35C & 0xfc7f_ffffu32) | 0x0040_0000u32;
        self.position = self.request.position;
        self.soundId = 24;
        self.length = self.request.initialLength;
        self.width = 2.0f32;
        self.growSpeed = self.request.growSpeed;
        self.angle = self.request.angle;
        0
    }

    // Target 41E700 plus its four-pointer state table 41EA30, complete 832 bytes.
    pub unsafe fn Update(&mut self) -> i32 {
        if self.length < self.request.maximumLength {
            self.length += g_AnmGameSpeed * self.growSpeed;
            if self.length > self.request.maximumLength {
                self.length = self.request.maximumLength;
            }
        }
        self.angle = AddNormalizeAngle(
            self.angle,
            g_AnmGameSpeed * self.request.angularVelocity,
        );
        if (self.request.flags44 & 1u32) != 0 && !g_EnemyManager.is_null() {
            let slot = (*g_EnemyManager).specialEnemySlots[0];
            if !slot.is_null() {
                let follow = (*slot).runtime.worldMotion.position;
                self.position = EnemyLaserVectorView {
                    x: follow.x,
                    y: follow.y,
                    z: follow.z,
                };
            }
        }
        let mut delta = EnemyLaserVectorView::new();
        delta.x = g_AnmGameSpeed * self.request.velocity.x;
        delta.y = g_AnmGameSpeed * self.request.velocity.y;
        delta.z = g_AnmGameSpeed * self.request.velocity.z;
        AddType1Position(&mut self.position, &delta);

        let mut phase: i32 = 0;
        if self.state == 3 {
            if self.age.current >= self.request.waitFrames {
                self.age.SetCurrent(0);
                self.state = 4;
            }
        } else if self.state == 4 {
            if self.age.current >= self.request.growFrames {
                self.age.SetCurrent(0);
                self.state = 2;
                self.width = self.request.width;
                phase = 2;
            } else {
                self.width =
                    self.request.width * self.age.subframe / (self.request.growFrames as f32);
            }
        } else if self.state == 2 {
            phase = 2;
        } else if self.state == 5 {
            phase = 5;
        }

        if phase == 2 {
            if self.age.current < self.request.holdFrames {
                phase = 0;
            } else {
                self.age.SetCurrent(0);
                self.state = 5;
                phase = 5;
            }
        }
        if phase == 5 {
            if self.age.current >= self.request.shrinkFrames {
                return 1;
            }
            let fullWidth = self.request.width;
            self.width = fullWidth
                - fullWidth * self.age.subframe / (self.request.shrinkFrames as f32);
        }

        if (self.state == 4 || self.state == 2) && self.length > 16.0f32 {
            let mut point = EnemyLaserVectorView::new();
            point.FromAngleMagnitude(self.angle, self.length * 0.1f32);
            AddType1Position(&mut point, &self.position);
            let collisionWidth = if self.width < 32.0f32 {
                self.width * 0.5f32
            } else {
                self.width - (self.width + 16.0f32) * 0.3333333432674408f32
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
            SetType1ScaleComponent(
                addr_of_mut!((*vm).scaleX),
                addr_of_mut!((*vm).flags35C),
                self.width / (*sprite).width,
            );
        }
        sprite = self.primaryVm.loadedSprite;
        if !sprite.is_null() {
            SetType1ScaleComponent(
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
}

unsafe fn SetType1ScreenPosition(
    destination: *mut AnmFloat3View,
    position: *const EnemyLaserVectorView,
) {
    (*destination).x = (*position).x + 224.0f32;
    (*destination).y = (*position).y + 16.0f32;
    (*destination).z = (*position).z;
}

// Target 41EA40: position 334 is distinct from the allocating creator's offset 340.
impl EnemyLaserType1View {
    pub unsafe fn Draw(&mut self) -> i32 {
        let vm = &mut self.primaryVm as *mut AnmVmView;
        SetType1ScreenPosition(addr_of_mut!((*vm).position), &self.position);
        (*vm).rotation.z = AddNormalizeAngle(self.angle, 1.5707964f32);
        (*vm).flags35C |= 4u32;
        if !g_AnmRenderManagerView.is_null() {
            (*g_AnmRenderManagerView).Draw(vm);
        }
        if self.traveled == 0.0f32 {
            let secondary = &mut self.secondaryVm as *mut AnmVmView;
            SetType1ScreenPosition(addr_of_mut!((*secondary).position), &self.position);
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
    fn type1_scale_component_sets_flag() {
        let mut scale = 1.0f32;
        let mut flags = 0u32;
        unsafe {
            SetType1ScaleComponent(&mut scale as *mut f32, &mut flags as *mut u32, 2.5);
        }
        assert_eq!(scale, 2.5);
        assert_eq!(flags, 8);
    }
}
