// Port of SpellPanel.cpp.
//
// Bodies ported here:
//   - EnemyGameStateView::UpdateSpellPanel (target 0x408D60)
//   - EnemySpellPanelUpdateCallback (target 0x409220)
//   - local port of AnmRenderManagerView::DrawTextRight used by the panel name
//     (the original lives in AnmManager.cpp and is not in AnmManager.rs yet)

use crate::AnmManager::{g_AnmRenderManagerView, AnmFloat3View, AnmRenderManagerView, AnmVmView};
use crate::AnmVmId::AnmVmIdView;
use crate::D3d9View::D3d9RectView;
use crate::EnemyGameState::EnemyGameStateView;
use crate::GameStatistics::g_GameStatisticsRows;
use crate::StageScript::StageScriptView;
use crate::TextRenderer::TextHelperView;

#[inline]
unsafe fn SpellPlayerDrawPositionY() -> f32 {
    let player = crate::BulletManager::g_Player as *mut crate::Player::Player;
    (*player).drawPosition.y
}

// AnmManager.cpp: AnmRenderManagerView::DrawTextRight wrapped as a local
// helper so SpellPanel.rs does not add a duplicate inherent method to
// AnmRenderManagerView (AnmManager.rs is owned by another batch).
pub(crate) unsafe fn SpellPanelDrawTextRight(vm: *mut AnmVmView, color: u32, text: &[u8]) {
    if vm.is_null() {
        return;
    }
    let glyphWidth = if (*vm).glyphWidth == 0 {
        17
    } else {
        (*vm).glyphWidth as i32
    };
    let sprite = (*vm).loadedSprite;
    if sprite.is_null() {
        (*vm).flags35C |= 1;
        return;
    }
    let textX = ((*sprite).width
        - ((text
            .len()
            .wrapping_mul((glyphWidth as usize).saturating_sub(1))
            / 2) as f32)) as i32;

    let glyph = if glyphWidth <= 0 { 17 } else { glyphWidth };
    if glyph <= 8 {
        return;
    }
    let rectangle = D3d9RectView {
        left: (*sprite).sourceX as i32,
        top: (*sprite).sourceY as i32,
        right: (*sprite).sourceRight as i32,
        bottom: (*sprite).sourceBottom as i32,
    };
    let useAlternate = ((*vm).textFlags360 >> 1) & 1;
    let mut buffer: Vec<u8> = Vec::with_capacity(text.len() + 1);
    buffer.extend_from_slice(text);
    buffer.push(0);
    let texture = (*sprite).texture;
    if useAlternate == 0 {
        TextHelperView::RenderTextToTexture(
            &rectangle,
            textX,
            glyph,
            color,
            buffer.as_ptr(),
            texture,
        );
    } else {
        TextHelperView::RenderTextToTextureAlternate(
            &rectangle,
            textX,
            glyph,
            color,
            buffer.as_ptr(),
            texture,
        );
    }
    (*vm).flags35C |= 1;
}

impl EnemyGameStateView {
    // Target 0x408D60.
    pub fn UpdateSpellPanel(&mut self) -> i32 {
        if (self.flags378C & 1u32) == 0 {
            return 1;
        }
        if self.spellTimer.current >= 60 {
            unsafe {
                let stage = crate::Gui::g_GameAnimationSlots as *mut StageScriptView;
                if !stage.is_null() {
                    (*stage).flags &= !1u32;
                }
            }
        }
        if self.spellTimer.current >= 300 && (self.flags378C & 8u32) == 0 {
            self.currentSpellBonus -= (self.initialSpellBonus - self.initialSpellBonus / 10)
                / (self.spellDuration - 300);
            self.currentSpellBonus -= self.currentSpellBonus % 10;
        }

        unsafe {
            AnmRenderManagerView::ExecuteScript(&mut self.stageVms[0]);
            AnmRenderManagerView::ExecuteScript(&mut self.stageVms[1]);
        }
        // Preserve the observed scale-first slow tick.
        self.spellTimer.previous = self.spellTimer.current;
        let scale = unsafe {
            let scalePtr = self.spellTimer.scale;
            if scalePtr.is_null() {
                1.0f32
            } else {
                *scalePtr
            }
        };
        if scale > 0.99f32 && scale < 1.01f32 {
            self.spellTimer.current += 1;
            self.spellTimer.subframe += 1.0f32;
        } else {
            let step = scale;
            self.spellTimer.subframe = step + self.spellTimer.subframe;
            self.spellTimer.current = self.spellTimer.subframe as i32;
        }
        if self.spellTimer.current >= 120 {
            unsafe {
                if (self.flags378C & 4u32) == 0 {
                    if SpellPlayerDrawPositionY() < 96.0f32 {
                        for i in 0..3u32 {
                            self.panelVmIds.get(i).SetInterrupt(3);
                        }
                        for i in 0..8usize {
                            self.frontVms[i].pendingInterrupt = 3;
                        }
                        for i in 0..5usize {
                            self.secondaryFrontVms[i].pendingInterrupt = 3;
                        }
                        self.flags378C |= 4u32;
                    }
                } else if SpellPlayerDrawPositionY() > 128.0f32 {
                    for i in 0..3u32 {
                        self.panelVmIds.get(i).SetInterrupt(2);
                    }
                    for i in 0..8usize {
                        self.frontVms[i].pendingInterrupt = 2;
                    }
                    for i in 0..5usize {
                        self.secondaryFrontVms[i].pendingInterrupt = 2;
                    }
                    self.flags378C &= !4u32;
                }
            }
        }

        unsafe {
            let gui = crate::Gui::g_GuiView;
            if (self.flags378C & 2u32) != 0 {
                let mut value = self.currentSpellBonus;
                let mut divisor = 10000000;
                for i in 0..8usize {
                    if !gui.is_null() && !(*gui).frontAnm.is_null() {
                        (*(*gui).frontAnm).SetSprite(&mut self.frontVms[i], value / divisor + 30);
                    }
                    AnmRenderManagerView::ExecuteScript(&mut self.frontVms[i]);
                    value %= divisor;
                    divisor /= 10;
                }
            } else {
                if !gui.is_null() && !(*gui).frontAnm.is_null() {
                    (*(*gui).frontAnm).SetSprite(&mut self.frontVms[2], 41);
                }
                AnmRenderManagerView::ExecuteScript(&mut self.frontVms[2]);
            }
        }

        // Selection slots share the established state base and are resampled below.
        let recordIndex = unsafe {
            let chapter = &*crate::EnemyGameState::g_EnemyChapterState();
            chapter.statisticsGroupB + chapter.statisticsGroupA * 3
        };
        let stats = unsafe { g_GameStatisticsRows };
        let mut count;
        unsafe {
            if stats.is_null() {
                count = 0;
            } else {
                let history = (*stats).records[recordIndex as usize].SpellHistoryAt(self.spellId);
                count = (*history).captures;
            }
        }
        if count >= 100 {
            count = 99;
        }
        unsafe {
            let gui = crate::Gui::g_GuiView;
            if !gui.is_null() && !(*gui).frontAnm.is_null() {
                let anm = (*gui).frontAnm;
                (*anm).SetSprite(&mut self.secondaryFrontVms[0], count / 10 + 30);
                (*anm).SetSprite(&mut self.secondaryFrontVms[1], count % 10 + 30);
            }
            if !stats.is_null() {
                let history = (*stats).records[recordIndex as usize].SpellHistoryAt(self.spellId);
                count = (*history).attempts;
            }
        }
        if count >= 100 {
            count = 99;
        }
        unsafe {
            let gui = crate::Gui::g_GuiView;
            if !gui.is_null() && !(*gui).frontAnm.is_null() {
                let anm = (*gui).frontAnm;
                (*anm).SetSprite(&mut self.secondaryFrontVms[3], count / 10 + 30);
                (*anm).SetSprite(&mut self.secondaryFrontVms[4], count % 10 + 30);
            }
        }
        for i in 0..5usize {
            unsafe {
                AnmRenderManagerView::ExecuteScript(&mut self.secondaryFrontVms[i]);
            }
        }

        unsafe {
            let manager = crate::Gui::g_EnemyManager;
            if !manager.is_null() {
                let slot = (*manager).specialEnemySlots[0];
                if !slot.is_null() {
                    let position = (*slot).runtime.worldMotion.position;
                    let positionView = AnmFloat3View::from_xyz(position.x, position.y, position.z);
                    self.effectPosition =
                        self.effectPosition + (positionView - self.effectPosition) * 0.05f32;
                    if !g_AnmRenderManagerView.is_null() {
                        (*g_AnmRenderManagerView).SetVmWorldPosition(
                            AnmVmIdView::from_value(self.managedVmId),
                            &self.effectPosition,
                        );
                    }
                }
            }
        }
        1
    }
}

// Target 0x409220 is the registered fastcall adapter.
pub unsafe extern "C" fn EnemySpellPanelUpdateCallback(
    state: *mut EnemyGameStateView,
) -> i32 {
    if state.is_null() {
        return 0;
    }
    (*state).UpdateSpellPanel()
}
