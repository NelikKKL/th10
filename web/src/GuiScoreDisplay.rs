// Port of GuiScoreDisplay.cpp: GameScoreStateView::AddLives and the
// score-display update GameUpdateGui (target 0x00417040).

use core::ptr::{addr_of_mut, null_mut};

use crate::AnmManager::{g_AnmRenderManagerView, AnmRenderManagerView, AnmVmView};
use crate::AnmVmId::AnmVmIdView;
use crate::EnemySoundQueue::EnemySoundQueueView;
use crate::GameScoreState::{g_GameScoreState, GameScoreStateView};
use crate::Gui::{
    g_GuiDifficulty, g_GuiExtraExtendScores, g_GuiGameFlags, g_GuiNormalExtendScores, g_GuiView,
    GuiSetLivesDisplayCount, GuiView,
};

// Target 0x004188A0: cap lives at nine, publish a successful extend notice,
// then refresh the life display from the shared global state.
impl GameScoreStateView {
    pub fn AddLives(&mut self, amount: i32) {
        unsafe {
            let base = self as *mut GameScoreStateView as *mut u8;
            let lives = &mut *(base.add(0x30) as *mut i32);
            *lives = lives.wrapping_add(amount);
            if *lives > 9 {
                *lives = 9;
            } else {
                let soundOwner = addr_of_mut!(crate::Main::g_MainSoundOwner)
                    as *mut EnemySoundQueueView;
                (*soundOwner).QueueSoundSample(0x2c, 0);
                let gui = g_GuiView;
                let id = &mut (*gui).specialVmId9E18 as *mut AnmVmIdView;
                (*g_AnmRenderManagerView).MarkVmForDeletion(*id);
                *id = AnmVmIdView::new();
                let created = (*(*gui).frontAnm).CreateVmVariant0(0x4b, 15);
                (*id).value = created.value;
            }
            let livesValue = *((addr_of_mut!(g_GameScoreState) as *mut u8).add(0x30)
                as *const i32);
            GuiSetLivesDisplayCount(g_GuiView, livesValue);
        }
    }
}

// Complete score-display update at 0x00417040.
pub unsafe fn GameUpdateGui(gui: *mut GuiView) {
    let digitBoundary: i32 = 100000000;
    let scoreState = addr_of_mut!(g_GameScoreState);
    if (*scoreState).score != (*gui).value9E78 {
        let previousScore = (*gui).value9E78;
        let mut step = ((*scoreState).score - (*gui).value9E78) / 32;
        if step >= 0x8d55e {
            step = 0x8d55e;
        } else if step == 0 {
            step = 1;
        }
        if (*gui).value9E7C < step {
            (*gui).value9E7C = step;
        }
        if (*gui).value9E7C > (*scoreState).score - (*gui).value9E78 {
            (*gui).value9E7C = (*scoreState).score - (*gui).value9E78;
        }
        (*gui).value9E78 = (*gui).value9E78.wrapping_add((*gui).value9E7C);
        if (*gui).value9E78 >= (*scoreState).score {
            (*gui).value9E7C = 0;
        }
        if (*gui).value9E78 >= digitBoundary && previousScore < digitBoundary {
            (*gui).displayVms1[9].pendingInterrupt = 4;
        }
    }
    if (*scoreState).unknown00 < (*gui).value9E78 {
        (*scoreState).unknown00 = (*gui).value9E78;
        crate::GameScoreState::g_GameScoreState.guiValue94 = crate::GameScoreState::g_GameScoreState.startupValue90;
        g_GuiGameFlags |= 4;
        if (g_GuiGameFlags & 4) == 0 {
            let owner = g_GuiView;
            let id = &mut (*owner).specialVmId9E18 as *mut AnmVmIdView;
            (*g_AnmRenderManagerView).MarkVmForDeletion(*id);
            *id = AnmVmIdView::new();
            let created = (*(*owner).frontAnm).CreateVmVariant0(0x4a, 15);
            (*id).value = created.value;
        }
    }
    if (*gui).frameTimer.current >= 20 {
        if (*scoreState).unknown00 >= digitBoundary && (*gui).value9E74 < digitBoundary {
            (*gui).displayVms0[9].pendingInterrupt = 4;
        }
        (*gui).value9E74 = (*scoreState).unknown00;
    }

    let mut highScore = (*scoreState).unknown00;
    let mut score = (*gui).value9E78;
    let mut i: i32 = 1;
    while i < 10 {
        if highScore != 0 {
            (*(*gui).frontAnm).SetSprite(
                &mut (*gui).displayVms0[i as usize] as *mut AnmVmView,
                highScore % 10 + 8,
            );
            highScore /= 10;
        } else {
            (*(*gui).frontAnm)
                .SetSprite(&mut (*gui).displayVms0[i as usize] as *mut AnmVmView, 8);
        }
        if score != 0 {
            (*(*gui).frontAnm).SetSprite(
                &mut (*gui).displayVms1[i as usize] as *mut AnmVmView,
                score % 10 + 8,
            );
            score /= 10;
        } else {
            (*(*gui).frontAnm)
                .SetSprite(&mut (*gui).displayVms1[i as usize] as *mut AnmVmView, 8);
        }
        AnmRenderManagerView::ExecuteScript(
            &mut (*gui).displayVms0[i as usize] as *mut AnmVmView,
        );
        AnmRenderManagerView::ExecuteScript(
            &mut (*gui).displayVms1[i as usize] as *mut AnmVmView,
        );
        i += 1;
    }
    (*(*gui).frontAnm).SetSprite(
        &mut (*gui).displayVms0[0] as *mut AnmVmView,
        crate::GameScoreState::g_GameScoreState.guiValue94 + 8,
    );
    (*(*gui).frontAnm).SetSprite(
        &mut (*gui).displayVms1[0] as *mut AnmVmView,
        crate::GameScoreState::g_GameScoreState.startupValue90 + 8,
    );
    AnmRenderManagerView::ExecuteScript(&mut (*gui).displayVms0[0] as *mut AnmVmView);
    AnmRenderManagerView::ExecuteScript(&mut (*gui).displayVms1[0] as *mut AnmVmView);
    if ((*gui).guiFlags & 0x20) == 0 {
        let extendIndex = crate::GameScoreState::g_GameScoreState.rankResetCounter as usize;
        if g_GuiDifficulty != 4 {
            let normalPtr =
                core::ptr::addr_of!(g_GuiNormalExtendScores) as *const i32;
            if (*gui).value9E78 >= *normalPtr.add(extendIndex) {
                (*scoreState).AddLives(1);
                crate::GameScoreState::g_GameScoreState.rankResetCounter += 1;
            }
        } else {
            let extraPtr = core::ptr::addr_of!(g_GuiExtraExtendScores) as *const i32;
            if (*gui).value9E78 >= *extraPtr.add(extendIndex) {
                (*scoreState).AddLives(1);
                crate::GameScoreState::g_GameScoreState.rankResetCounter += 1;
            }
        }
    }
}

// Keep null_mut import meaningful for future GUI state resets.
#[allow(dead_code)]
fn _gui_score_display_null_marker() -> *mut GuiView {
    null_mut()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn add_lives_caps_at_nine_without_extend_notice() {
        let mut gui = GuiView::zeroed();
        unsafe {
            let oldGui = g_GuiView;
            g_GuiView = &mut gui as *mut GuiView;
            let globalBase = addr_of_mut!(g_GameScoreState) as *mut u8;
            *(globalBase.add(0x30) as *mut i32) = 8;
            (*addr_of_mut!(g_GameScoreState)).AddLives(5);
            assert_eq!(*(globalBase.add(0x30) as *const i32), 9);
            // GuiSetLivesDisplayCount refreshed all nine icons as visible.
            for i in 0..9 {
                assert_eq!(gui.displayVms2[i].flags35C & 2, 2);
            }
            *(globalBase.add(0x30) as *mut i32) = 0;
            g_GuiView = oldGui;
        }
    }
}
