// Port of GuiDraw.cpp: the stage GUI draw owner (GuiView::DrawStageElements)
// and its chain callback. AnmFloatRectView/DrawColoredRectangle are declared
// locally because AnmRectangle.cpp is not ported yet.

use core::ffi::c_void;

use crate::AnmManager::{g_AnmRenderManagerView, AnmVmView};
use crate::Gui::{g_EnemyManager, g_GuiState4C58, GuiView};

// Port of the part of AnmRectangle.hpp consumed by GuiDraw.cpp.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct AnmFloatRectView {
    pub left: f32,
    pub top: f32,
    pub right: f32,
    pub bottom: f32,
}

impl AnmFloatRectView {
    pub const fn new() -> Self {
        Self {
            left: 0.0,
            top: 0.0,
            right: 0.0,
            bottom: 0.0,
        }
    }
}

// AnmRectangle.cpp: DrawColoredRectangle (not ported in this batch).
pub unsafe fn DrawColoredRectangle(rectangle: *mut AnmFloatRectView, color: u32) {
    let _ = (rectangle, color);
    todo!("AnmRectangle.cpp: DrawColoredRectangle not ported yet")
}

// Complete stage GUI draw owner 0x00415800-0x00415AD3 (724 bytes).
impl GuiView {
    pub unsafe fn DrawStageElements(gui: *mut GuiView) -> i32 {
        let mut i: i32 = 0;
        while i < 10 {
            let manager = g_AnmRenderManagerView;
            (*manager).Draw(&mut (*gui).displayVms0[i as usize] as *mut AnmVmView);
            (*manager).Draw(&mut (*gui).displayVms1[i as usize] as *mut AnmVmView);
            i += 1;
        }
        i = 0;
        while i < 9 {
            let manager = g_AnmRenderManagerView;
            (*manager).Draw(&mut (*gui).displayVms2[i as usize] as *mut AnmVmView);
            i += 1;
        }
        i = 0;
        while i < 4 {
            let manager = g_AnmRenderManagerView;
            (*manager).Draw(&mut (*gui).displayVms3[i as usize] as *mut AnmVmView);
            i += 1;
        }
        i = 0;
        while i < 7 {
            let manager = g_AnmRenderManagerView;
            (*manager).Draw(&mut (*gui).displayVms5[i as usize] as *mut AnmVmView);
            i += 1;
        }

        let mut rectangle = AnmFloatRectView::new();
        let mut color: u32;
        if g_GuiState4C58 != 0 {
            color = ((*gui).displayVms5[0].primaryColor.alpha() as u32) << 24;
            rectangle.left = 51.0f32;
            rectangle.top = 461.0f32;
            rectangle.right = g_GuiState4C58 as f32;
            rectangle.right *= 0.29230770468711853f32;
            rectangle.bottom = 463.0f32;
            rectangle.right += 51.0f32;
            DrawColoredRectangle(&mut rectangle, color);

            color = (((*gui).displayVms5[0].primaryColor.alpha() as u32) << 24) | 0x00ff_ffffu32;
            rectangle.left = 50.0f32;
            rectangle.top = 460.0f32;
            rectangle.right -= 1.0f32;
            rectangle.bottom = 462.0f32;
            DrawColoredRectangle(&mut rectangle, color);
        }

        if (*gui).bossGaugeDisplayed > 0.0f32 {
            rectangle.left = 41.0f32;
            rectangle.top = 23.0f32;
            rectangle.right = (*gui).bossGaugeDisplayed * 342.0f32 + 41.0f32;
            rectangle.bottom = 25.0f32;
            DrawColoredRectangle(&mut rectangle, 0xff00_0000u32);

            rectangle.left = 40.0f32;
            rectangle.top = 22.0f32;
            rectangle.right -= 1.0f32;
            rectangle.bottom = 24.0f32;
            DrawColoredRectangle(&mut rectangle, 0xffff_ffffu32);

            i = 0;
            while i < 4 {
                if (*gui).bossGaugeValues[i as usize].value != 0.0f32 {
                    let value = if (*gui).bossGaugeValues[i as usize].value
                        < (*gui).bossGaugeDisplayed
                    {
                        (*gui).bossGaugeValues[i as usize].value
                    } else {
                        (*gui).bossGaugeDisplayed
                    };
                    color = (*gui).bossGaugeValues[i as usize].color;
                    rectangle.left = 40.0f32;
                    rectangle.top = 22.0f32;
                    rectangle.right = value * 342.0f32 + 40.0f32;
                    rectangle.bottom = 24.0f32;
                    DrawColoredRectangle(&mut rectangle, color);
                }
                i += 1;
            }
        }

        let mut manager = g_EnemyManager;
        if !manager.is_null() {
            let boss = (*manager).specialEnemySlots[0];
            // The target tests inverted bits 4 and 0 from one DWORD flag value.
            if !boss.is_null()
                && ((!((*boss).runtime.flags >> 4)) & 1u32) != 0
                && ((!(*boss).runtime.flags) & 1u32) != 0
            {
                let renderManager = g_AnmRenderManagerView;
                (*renderManager).Draw(&mut (*gui).bossPositionVm as *mut AnmVmView);
                manager = g_EnemyManager;
            }
            if !manager.is_null()
                && (*gui).spellSeconds >= 0
                && !(*manager).specialEnemySlots[0].is_null()
                && (*gui).message.is_null()
            {
                i = 0;
                while i < 2 {
                    let renderManager = g_AnmRenderManagerView;
                    (*renderManager)
                        .Draw(&mut (*gui).displayVms4[i as usize] as *mut AnmVmView);
                    i += 1;
                }
            }
        }
        1
    }
}

// Registered draw callback at target 0x00415AF0 (push ecx; call; ret).
pub unsafe extern "C" fn GuiDrawCallback(owner: *mut c_void) -> i32 {
    GuiView::DrawStageElements(owner as *mut GuiView)
}
