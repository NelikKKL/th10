// Port of LaserType1Clear.cpp.

use crate::AnmLoadedStartScript::StartAnmLoadedScript;
use crate::AnmManager::{g_AnmRenderManagerView, AnmFloat3View};
use crate::BulletManager::g_ItemManager;
use crate::EnemyLaser::{EnemyLaserManagerStorageView, EnemyLaserVectorView};
use crate::EnemyLaserType1::EnemyLaserType1View;
use crate::Gui::g_EnemyLaserManager;

// Target 41F400, slot 14h / RET 4 / integer EAX count. Count every segment;
// only the outer 16-unit rectangle permits animation or nested item creation.
impl EnemyLaserType1View {
    pub unsafe fn Clear(&mut self, spawnItems: i32) -> i32 {
        let mut distance = 6.0f32;
        let mut count = 0;
        let mut step = EnemyLaserVectorView::new();
        step.FromAngleMagnitude(self.angle, 6.0f32);
        let mut point = AnmFloat3View::from_xyz(
            step.x + self.position.x,
            step.y + self.position.y,
            self.position.z,
        );
        step.z = 0.0f32;
        step.x += step.x;
        step.y += step.y;
        if 12.0f32 < self.length {
            loop {
                count += 1;
                if !(point.x + 16.0f32 <= -192.0f32)
                    && !(point.x - 16.0f32 >= 192.0f32)
                {
                    let animationY = point.y + 16.0f32;
                    if !(animationY <= 0.0f32) && !(point.y - 16.0f32 >= 448.0f32) {
                        let scriptIndex = self.request.color as i32 * 2 + 0x11;
                        let manager = g_EnemyLaserManager as *mut EnemyLaserManagerStorageView;
                        let resource = if manager.is_null() {
                            core::ptr::null_mut()
                        } else {
                            (*manager).effectResource
                        };
                        let renderManager = g_AnmRenderManagerView;
                        if !renderManager.is_null() {
                            let vm = (*renderManager).AllocateVm();
                            if !vm.is_null() {
                                let flags = (*vm).flags35C;
                                (*vm).flags35C = flags | 0x4000_0000u32;
                                (*vm).renderLayer = 0;
                                let effectPosition = &mut (*vm).positionOffset;
                                effectPosition.x = point.x + 224.0f32;
                                effectPosition.y = animationY;
                                effectPosition.z = point.z;
                                StartAnmLoadedScript(resource, vm, scriptIndex);
                                (*renderManager).AddVmVariant0(vm);
                            }
                        }
                        if spawnItems != 0
                            && !(point.x + 32.0f32 <= -192.0f32)
                            && !(point.x - 32.0f32 >= 192.0f32)
                            && !(point.y + 32.0f32 <= 0.0f32)
                            && !(point.y - 32.0f32 >= 448.0f32)
                        {
                            let itemManager = g_ItemManager;
                            if !itemManager.is_null() {
                                (*itemManager).Spawn(
                                    &point as *const AnmFloat3View,
                                    8,
                                    0xffff_ffffu32,
                                    -1.5707964f32,
                                    0.6f32,
                                );
                            }
                        }
                    }
                }
                point.x += step.x;
                point.y += step.y;
                point.z += step.z;
                distance += 12.0f32;
                if !(distance + 6.0f32 < self.length) {
                    break;
                }
            }
        }
        self.state = 1;
        count
    }
}
