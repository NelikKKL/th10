// Port of ItemManagerUpdate.cpp.
//
// Body ported here:
//   - ItemManagerUpdateBody (target 0x41AFD0-0x41B89C)
//
// Dependencies that remain unported elsewhere and are stubbed with todo!():
//   - ScriptViewerPopupOwnerView::EmitValuePopup (ScriptViewer.cpp)
//   - EnemySoundQueueView::QueueSoundCue (BulletManager.rs stub)
//   - EnemySoundQueueView::QueueSoundSample (Gui.rs stub)

use core::ffi::c_void;
use core::ptr::null_mut;

use crate::AnmManager::{AnmFloat3View, AnmRenderManagerView, AnmVmView};
use crate::AnmVmStartScript::AnmVmStartScript;
use crate::Enemy::EnemyAngleFromPlayer;
use crate::EnemyPrimaryResources::g_EnemyPrimaryResourceOwner;
use crate::EnemySoundQueue::EnemySoundQueueView;
use crate::GameScoreState::{g_PlayerTimerScale, GameScoreStateView};
use crate::GuiScore::GuiScoreView;
use crate::ItemManager::{ItemManagerView, ItemRecordView};
use crate::ItemPowerDisplay::g_ItemPowerDisplayOwner;
use crate::Player::{Player, PlayerFloat3};

// ---------------------------------------------------------------------------
// External views / globals declared in ItemManagerUpdate.cpp
// ---------------------------------------------------------------------------

#[repr(C)]
pub struct ItemAutoCollectGateView {
    pub unknown000: [u8; 0x28],
    pub value28: i32,
}

pub static mut g_ItemAutoCollectGate: *mut ItemAutoCollectGateView = null_mut();

// ScriptViewerOwners.hpp: ScriptViewerPopupOwnerView (0xB884 bytes target).
// Only EmitValuePopup is used by this TU; the full owner lives in the future
// ScriptViewer port.
#[repr(C)]
pub struct ScriptViewerPopupOwnerView {
    pub _opaque: [u8; 0],
}

impl ScriptViewerPopupOwnerView {
    // ScriptViewer.cpp: ScriptViewerPopupOwnerView::EmitValuePopup (not ported yet)
    pub fn EmitValuePopup(
        &mut self,
        position: *const AnmFloat3View,
        value: i32,
        color: u32,
    ) {
        let _ = (position, value, color);
        todo!("ScriptViewer.cpp: ScriptViewerPopupOwnerView::EmitValuePopup not ported yet")
    }
}

pub static mut g_ScriptViewerPopups: *mut c_void = null_mut();

// C++ extern int g_GameDifficulty alias (Enemy.cpp canonical global).
use crate::Enemy::g_EnemyDifficulty;

// ---------------------------------------------------------------------------
// Helpers
// ---------------------------------------------------------------------------

fn ItemOutsideBox(
    minX: f32,
    minY: f32,
    maxX: f32,
    maxY: f32,
    min: &PlayerFloat3,
    max: &PlayerFloat3,
) -> bool {
    min.x > minX || min.y > minY || max.x < maxX || max.y < maxY
}

unsafe fn ItemEmitValuePopup(position: *const AnmFloat3View, value: i32, color: u32) {
    let popups = g_ScriptViewerPopups as *mut ScriptViewerPopupOwnerView;
    if popups.is_null() {
        return;
    }
    (*popups).EmitValuePopup(position, value, color);
}

unsafe fn ItemQueueSoundCue(soundId: i32, positionX: f32) {
    let sound =
        core::ptr::addr_of_mut!(crate::Main::g_MainSoundOwner) as *mut EnemySoundQueueView;
    (*sound).QueueSoundCue(soundId, positionX);
}

#[inline]
unsafe fn ItemPlayerOptionValue08(player: *mut Player) -> f32 {
    let optionData = (*player).optionData;
    if optionData.is_null() {
        0.0f32
    } else {
        (*optionData).value08
    }
}

// ---------------------------------------------------------------------------
// ItemManagerUpdateBody
// ---------------------------------------------------------------------------

pub unsafe fn ItemManagerUpdateBody(manager: *mut ItemManagerView) -> i32 {
    let items = (*manager).items.as_mut_ptr();
    let mut convertPowerItems = 0;
    (*manager).delayedSpawnRequests = 0;
    (*manager).animatedItemCount = 0;

    let scoreState = core::ptr::addr_of_mut!(crate::GameScoreState::g_GameScoreState);
    let startupState = core::ptr::addr_of_mut!(crate::GameScoreState::g_GameStartupState);

    for index in 0..0x896usize {
        let item = &mut *items.add(index);
        if item.active == 0 {
            continue;
        }

        if item.active == 5 {
            item.delayFrames = item.delayFrames.wrapping_sub(1);
            if item.delayFrames < 0 {
                item.active = 2;
                let resourceOwner = g_EnemyPrimaryResourceOwner;
                if !resourceOwner.is_null() {
                    let resource = (*resourceOwner).primaryEnemyResource;
                    if !resource.is_null() {
                        AnmVmStartScript(resource, &mut item.vm, item.kind + 0x176);
                    }
                }
            }
            continue;
        }

        let player = crate::BulletManager::g_Player as *mut Player;
        let mut runAttract = false;

        if item.active == 1 {
            let autoCollect = {
                let gate = g_ItemAutoCollectGate;
                !gate.is_null() && (*gate).value28 != 0
            };
            if ((*player).runtimeState != 2
                && (*player).runtimeState != 4
                && (*player).drawPosition.y < 128.0f32)
                || autoCollect
            {
                item.attractionSpeed = ItemPlayerOptionValue08(player);
                item.active = 3;
                runAttract = true;
            } else {
                let scale = g_PlayerTimerScale;
                let velocity = item.velocity * scale;
                item.worldPosition.x += velocity.x;
                item.worldPosition.y += velocity.y;
                item.worldPosition.z += velocity.z;
                item.velocity.y += scale * 0.03f32;
                if item.velocity.y >= 0.0f32 {
                    item.velocity.x = 0.0f32;
                }
                if item.velocity.y > 2.0f32 {
                    item.velocity.y = 2.0f32;
                }
                if item.worldPosition.y > 472.0f32 {
                    item.active = 0;
                    continue;
                }
            }
        } else if item.active == 2 {
            let scale = g_PlayerTimerScale;
            let velocity = item.velocity * scale;
            item.worldPosition.x += velocity.x;
            item.worldPosition.y += velocity.y;
            item.worldPosition.z += velocity.z;
            item.velocity.y += scale * 0.03f32;
            if item.velocity.y >= 0.0f32 {
                item.attractionSpeed = ItemPlayerOptionValue08(player);
                item.active = 3;
                runAttract = true;
            } else if item.worldPosition.y > 472.0f32 {
                item.active = 0;
                (*scoreState).AddRank(-4);
                continue;
            }
        }

        if runAttract || item.active == 3 {
            // attract:
            let dx = (*player).drawPosition.x - item.worldPosition.x;
            let dy = (*player).drawPosition.y - item.worldPosition.y;
            let angle = if dy == 0.0f32 && dx == 0.0f32 {
                1.5707963705062866f32
            } else {
                (dy as f64).atan2(dx as f64) as f32
            };
            item.velocity.FromAngleMagnitude(angle, item.attractionSpeed);
            let scale = g_PlayerTimerScale;
            let velocity = item.velocity * scale;
            item.worldPosition.x += velocity.x;
            item.worldPosition.y += velocity.y;
            item.worldPosition.z += velocity.z;
            if item.attractionSpeed < 12.0f32 {
                item.attractionSpeed += 0.2f32;
            }
            if (*player).runtimeState == 4 {
                item.active = 1;
                item.velocity.x = 0.0f32;
                item.velocity.y = 0.0f32;
            }
        } else if item.active == 4 {
            let speed = item.attractionSpeed;
            let angle = EnemyAngleFromPlayer(
                crate::BulletManager::g_Player,
                &item.worldPosition as *const AnmFloat3View
                    as *const crate::BulletManager::PlayerFloat3,
            );
            item.velocity.FromAngleMagnitude(angle, speed);
            let scale = g_PlayerTimerScale;
            let velocity = item.velocity * scale;
            item.worldPosition.x += velocity.x;
            item.worldPosition.y += velocity.y;
            item.worldPosition.z += velocity.z;
            if item.attractionSpeed < 12.0f32 {
                item.attractionSpeed += 0.2f32;
            }
            if (*player).runtimeState == 4 {
                item.active = 1;
                item.velocity.x = 0.0f32;
                item.velocity.y = 0.0f32;
            }
        }

        let mut skipToAnimate = false;
        if (*player).runtimeState == 2 {
            skipToAnimate = true;
        }

        if !skipToAnimate {
            let pointX = item.worldPosition.x;
            let pointY = item.worldPosition.y;
            if !ItemOutsideBox(
                pointX,
                pointY,
                pointX,
                pointY,
                &(*player).derivedVectors[0],
                &(*player).derivedVectors[1],
            ) {
                let mut pickupScore: i32 = 0;
                let mut rankDelta: i32 = 0;
                let mut addScore = false;

                match item.kind {
                    1 | 10 => {
                        let changed = (*scoreState).AddPower(1);
                        let power = (*scoreState).power as i32;
                        if !g_ItemPowerDisplayOwner.is_null() {
                            (*g_ItemPowerDisplayOwner)
                                .UpdatePowerDisplay(power / 20, ((power % 20) * 100) / 20);
                        }
                        if changed != 0 {
                            crate::Player::RebuildPlayerOptions(player);
                            ItemEmitValuePopup(
                                &item.worldPosition as *const AnmFloat3View,
                                -1,
                                0xffffff40,
                            );
                            ItemQueueSoundCue(29, item.worldPosition.x);
                            if (*scoreState).power >= 100 {
                                convertPowerItems = 1;
                            }
                            (*scoreState).AddRank(12);
                            (*startupState).score.ExtendFaithTimer(60);
                        } else {
                            ItemEmitValuePopup(
                                &item.worldPosition as *const AnmFloat3View,
                                (*scoreState).power as i32 / 2,
                                0xffff4040,
                            );
                            (*startupState).score.ExtendFaithTimer(60);
                        }
                    }
                    2 => {
                        if (*player).drawPosition.y < 144.0f32 {
                            let scaledFaith = (*scoreState).faith * 10;
                            pickupScore = scaledFaith - scaledFaith % 10;
                            ItemEmitValuePopup(
                                &item.worldPosition as *const AnmFloat3View,
                                pickupScore,
                                0xffffff00,
                            );
                            rankDelta = 8;
                            addScore = true;
                        } else {
                            let distanceScale = ((*player).drawPosition.y - 144.0f32)
                                / (448.0f32 - 144.0f32);
                            let reduction = (distanceScale
                                * ((*scoreState).faith as f32 * 0.5f32 - 5000.0f32))
                                as i32;
                            pickupScore = (*scoreState).faith * 10 / 2 - reduction;
                            pickupScore -= pickupScore % 10;
                            ItemEmitValuePopup(
                                &item.worldPosition as *const AnmFloat3View,
                                pickupScore,
                                0xffffffff,
                            );
                            rankDelta = 1;
                            addScore = true;
                        }
                    }
                    5 => {
                        pickupScore = (*scoreState).faith;
                        pickupScore *= 10;
                        ItemEmitValuePopup(
                            &item.worldPosition as *const AnmFloat3View,
                            pickupScore,
                            0xffffff00,
                        );
                        rankDelta = 8;
                        addScore = true;
                    }
                    3 => {
                        let mut amount = 5000;
                        match g_EnemyDifficulty {
                            0 | 1 => amount = 5000,
                            2 => amount = 8000,
                            3 | 4 => amount = 10000,
                            _ => {}
                        }
                        ItemEmitValuePopup(
                            &item.worldPosition as *const AnmFloat3View,
                            amount,
                            0xff00ff00,
                        );
                        (*scoreState).AddFaith(amount);
                        (*startupState).score.ExtendFaithTimer(120);
                    }
                    8 => {
                        (*scoreState).AddFaith(10);
                        (*startupState).score.ExtendFaithTimer(3);
                        let guiScore = core::ptr::addr_of_mut!((*startupState).score)
                            as *mut GameScoreStateView
                            as *mut GuiScoreView;
                        (*guiScore).Add(10);
                    }
                    9 => {
                        ItemEmitValuePopup(
                            &item.worldPosition as *const AnmFloat3View,
                            100,
                            0xff00ff00,
                        );
                        (*scoreState).AddFaith(100);
                        (*startupState).score.ExtendFaithTimer(60);
                    }
                    4 | 11 => {
                        let changed = (*scoreState).AddPower(20);
                        let power = (*scoreState).power as i32;
                        if !g_ItemPowerDisplayOwner.is_null() {
                            (*g_ItemPowerDisplayOwner)
                                .UpdatePowerDisplay(power / 20, ((power % 20) * 100) / 20);
                        }
                        if changed != 0 {
                            crate::Player::RebuildPlayerOptions(player);
                            ItemQueueSoundCue(29, item.worldPosition.x);
                            ItemEmitValuePopup(
                                &item.worldPosition as *const AnmFloat3View,
                                -1,
                                0xffffff40,
                            );
                            (*scoreState).AddRank(24);
                            if power >= 100 {
                                convertPowerItems = 1;
                            }
                        } else {
                            ItemEmitValuePopup(
                                &item.worldPosition as *const AnmFloat3View,
                                (*scoreState).power as i32 / 2,
                                0xffff4040,
                            );
                        }
                        // largePowerTimer:
                        (*startupState).score.ExtendFaithTimer(20);
                    }
                    7 => {
                        (*scoreState).AddLives(1);
                        (*scoreState).AddRank(256);
                    }
                    _ => {}
                }

                if addScore {
                    (*scoreState).AddRank(rankDelta);
                    (*core::ptr::addr_of_mut!(crate::GuiScore::g_GuiScore)).Add(pickupScore);
                    (*startupState).score.ExtendFaithTimer(100);
                }

                item.active = 0;
                ItemQueueSoundCue(20, item.worldPosition.x);
                continue;
            }

            if item.active != 4 && item.active != 3 {
                let focused = crate::Player::g_PlayerInputBits & 4;
                if (focused != 0
                    && !ItemOutsideBox(
                        pointX,
                        pointY,
                        pointX,
                        pointY,
                        &(*player).derivedVectors[2],
                        &(*player).derivedVectors[3],
                    ))
                    || ((focused as i16) == 0
                        && !ItemOutsideBox(
                            pointX,
                            pointY,
                            pointX,
                            pointY,
                            &(*player).derivedVectors[4],
                            &(*player).derivedVectors[5],
                        ))
                {
                    let speed = ItemPlayerOptionValue08(player);
                    item.active = 4;
                    item.attractionSpeed = speed * 0.3333333432674408f32;
                }
            }
        }

        // animate:
        AnmRenderManagerView::ExecuteScript(&mut item.vm as *mut AnmVmView);
        item.timer.previous = item.timer.current;
        let timerScale = item.timer.scale;
        let scale = if timerScale.is_null() {
            1.0f32
        } else {
            *timerScale
        };
        if scale > 0.99f32 && scale < 1.01f32 {
            item.timer.current += 1;
            item.timer.subframe += 1.0f32;
        } else {
            item.timer.subframe += scale;
            item.timer.current = item.timer.subframe as i32;
        }
        (*manager).animatedItemCount += 1;
    }

    if convertPowerItems != 0 {
        (*manager).ConvertPowerItems();
    }
    1
}
