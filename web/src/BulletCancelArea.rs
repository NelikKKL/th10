// Port of BulletCancelArea.cpp.

use crate::AnmManager::{g_AnmRenderManagerView, AnmColorView, AnmFloat3View};
use crate::BulletManager::{
    g_BulletCancelPaletteLarge, g_BulletCancelPaletteMedium, g_BulletCancelPaletteSmall,
    g_ItemManager, BulletManagerView, PlayerFloat3,
};

fn LookupU32(table: &[u32], index: i32) -> u32 {
    if index < 0 {
        return 0;
    }
    table.get(index as usize).copied().unwrap_or(0)
}

// Three target data-array bases used to tint newly created cancellation VMs
// (values decoded from ProductData.asm; in the original these share storage
// with g_EnemyCancelColorLow/Mid/High).

// Target 0x00408210: cancels a rectangular slice of the active 2000-bullet
// pool. The manager supplies the area center and full dimensions; the target
// precomputes all three components, although overlap tests use only X and Y.
impl BulletManagerView {
    pub fn CancelBulletsInArea(&mut self, spawnItems: i32) -> i32 {
        unsafe {
            let this = self as *mut BulletManagerView;
            let half = (*this).cancelAreaSize * 0.5f32;
            let lower = (*this).cancelAreaCenter - half;
            let upper = half + (*this).cancelAreaCenter;

            let base = (*this).bullets.as_mut_ptr();
            for i in 0..2000 {
                let bullet = base.add(i);
                if (*bullet).state == 0 || (*bullet).state == 3 {
                    continue;
                }

                let halfWidth = (*bullet).collisionWidth * 0.5f32;
                let bulletLowerX = (*bullet).position.x - halfWidth;
                let halfHeight = (*bullet).collisionHeight * 0.5f32;
                let bulletLowerY = (*bullet).position.y - halfHeight;
                let bulletUpperX = (*bullet).position.x + halfWidth;
                let bulletUpperY = (*bullet).position.y + halfHeight;
                if bulletUpperX < lower.x
                    || bulletLowerX > upper.x
                    || bulletUpperY < lower.y
                    || bulletLowerY > upper.y
                {
                    continue;
                }

                (*bullet).flags |= 8u32;
                if spawnItems != 0 {
                    let itemManager = g_ItemManager;
                    if !itemManager.is_null() {
                        (*itemManager).Spawn(
                            &(*bullet).position as *const PlayerFloat3
                                as *const AnmFloat3View,
                            8,
                            (-1i32) as u32,
                            -1.5707964f32,
                            0.6f32,
                        );
                    }
                }

                let renderManager = g_AnmRenderManagerView;
                let anm = (*this).bulletAnm;
                if !renderManager.is_null() && !anm.is_null() {
                    let id = (*anm).CreateVmAtWorldVariant0(
                        0x173,
                        &(*bullet).position as *const PlayerFloat3 as *const AnmFloat3View,
                    );
                    let effectVm = (*renderManager).FindVm(id);
                    let sprite = (*bullet).vm.loadedSprite;
                    if !sprite.is_null() && !effectVm.is_null() {
                        let color = (*bullet).color as i32;
                        let value = if (*sprite).width <= 16.0f32 {
                            LookupU32(&g_BulletCancelPaletteSmall, color)
                        } else if (*sprite).width <= 32.0f32 {
                            LookupU32(&g_BulletCancelPaletteMedium, color)
                        } else {
                            LookupU32(&g_BulletCancelPaletteLarge, color)
                        };
                        (*effectVm).primaryColor = AnmColorView::from_value(value);
                    }
                }
                (*bullet).unknown450 = 0;
            }
            0
        }
    }
}
