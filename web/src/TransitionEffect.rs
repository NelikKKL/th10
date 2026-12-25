// Port of TransitionEffect.hpp + TransitionEffect.cpp.
//
// Dependencies on AnmManager/Chain/GuiDraw use the existing Rust modules.
// ResultGameManagerView/g_ResultGameManager/g_GameStartupCounter/g_Transition*
// are not ported to web yet; they are declared here as opaque placeholders
// with TODO markers so the callbacks compile. When FrontEnd/ResultMenu.rs and
// the ProductData owner land, consolidate these declarations (remove the
// duplicates and re-export the real owners).

use core::ffi::c_void;
use core::ptr::null_mut;

use crate::AnmManager::{
    g_AnmRenderManagerView, g_Direct3DDevice, AnmRandomU32InRange, AnmRenderManagerView,
    AnmViewportView, AnmVmTimerView,
};
use crate::Chain::{g_Chain, g_ChainNestCounter, g_CriticalSections, Chain, ChainElem};
use crate::GuiDraw::{AnmFloatRectView, DrawColoredRectangle};
use crate::Rng::g_RngView;

// ---------------------------------------------------------------------------
// Unported FrontEnd/ResultMenu/ProductData dependencies (opaque placeholders)
// ---------------------------------------------------------------------------

// Same existing partial view used in FrontEnd.cpp.
#[repr(C)]
pub struct ResultGameChainView {
    pub unknown00: u32,
    pub flags: u32,
}

// TODO(FrontEnd/ResultMenu): move to the real owner when ported.
#[repr(C)]
pub struct ResultGameManagerView {
    pub unknown000: [u8; 8],
    pub updateChain: *mut ResultGameChainView,
    pub drawChain: *mut c_void,
    pub timer: AnmVmTimerView,
    pub unknown024: [u8; 0x34],
    pub flags58: u32,
    pub initializationMode: i32,
}

// ProductData.asm 0x477810 / 0x4918A4. TODO(consolidate with FrontEnd/GameManager).
// ProductData.asm aliases g_ResultGameManager (0x477810) with g_GameManager.
#[inline]
pub unsafe fn ResultGameManagerPointer() -> *mut ResultGameManagerView {
    crate::GameManager::g_GameManager as *mut ResultGameManagerView
}
pub static mut g_GameStartupCounter: i32 = 0;

// Direct target storage, deliberately not silently replaced with a field of
// whichever render-manager pointer happens to be current.
// TODO(ProductData/Stage): consolidate g_TransitionViewport (0x491CF4, retains
// minZ/maxZ) and the shake globals (0x491E64/0x491E68) with their real owner.
pub static mut g_TransitionViewport: AnmViewportView = AnmViewportView::new();
// ProductData.asm aliases crate::StageCameraDefaults::g_StagePublishedCamera.value0E8/Y with StagePublishedCamera.value0E8/value0EC.

// AnmRenderManagerView::FlushVertexBuffer is implemented in AnmManager.rs.

// Target allocation is 0x44 bytes, zeroed as seventeen dwords.
#[repr(C)]
pub struct TransitionEffectView {
    pub flags: u32,
    pub unknown04: u32,
    pub updateNode: *mut ChainElem,
    pub drawNode: *mut ChainElem,
    pub kind: i32,
    pub unknown14: u32,
    pub alpha: i32,
    pub frames: i32,
    pub value0: u32,
    pub value1: u32,
    pub value2: u32,
    pub released: i32,
    pub timer: AnmVmTimerView,
}

// 43BD40-43BD9C. All callbacks use the existing scheduler callback contract.
unsafe extern "C" fn TransitionFadeOut(argument: *mut c_void) -> i32 {
    let effect = argument as *mut TransitionEffectView;
    if g_GameStartupCounter != 0 {
        return 7;
    }
    if (*effect).frames != 0 {
        (*effect).alpha = (255.0f32
            - (*effect).timer.subframe * 255.0f32 / (*effect).frames as f32) as i32;
        if (*effect).alpha < 0 {
            (*effect).alpha = 0;
        }
    }
    if (*effect).timer.current >= (*effect).frames {
        return 7;
    }
    (*effect).timer.Tick();
    1
}

// 43C1A0-43C225. Rectangle renderer has its own later global-manager reload.
unsafe extern "C" fn TransitionDrawScreen(argument: *mut c_void) -> i32 {
    let effect = argument as *mut TransitionEffectView;
    let manager = g_AnmRenderManagerView;
    let mut rectangle = AnmFloatRectView {
        left: 0.0,
        top: 0.0,
        right: 640.0,
        bottom: 480.0,
    };
    if !manager.is_null() {
        (*manager).FlushVertexBuffer();
    }
    g_TransitionViewport.x = 0;
    g_TransitionViewport.y = 0;
    let device = g_Direct3DDevice;
    g_TransitionViewport.width = 640;
    g_TransitionViewport.height = 480;
    if !device.is_null() && !(*device).vtable.is_null() {
        if let Some(set_viewport) = (*(*device).vtable).SetViewport {
            set_viewport(
                device,
                core::ptr::addr_of!(g_TransitionViewport) as *const c_void,
            );
        }
    }
    DrawColoredRectangle(
        &mut rectangle,
        ((*effect).alpha as u32) << 24 | (*effect).value0,
    );
    1
}

// 43C230-43C2B4; the terminal frame has two extra ticks.
unsafe extern "C" fn TransitionFadeIn(argument: *mut c_void) -> i32 {
    let effect = argument as *mut TransitionEffectView;
    if g_GameStartupCounter != 0 {
        return 7;
    }
    if (*effect).frames != 0 {
        if (*effect).timer.current < (*effect).frames {
            (*effect).alpha =
                ((*effect).timer.subframe * 255.0f32 / (*effect).frames as f32) as i32;
        } else {
            (*effect).alpha = 255;
        }
        if (*effect).alpha < 0 {
            (*effect).alpha = 0;
        }
    }
    // Target is 32-bit wrapping addition. Unsigned addition avoids C++ signed
    // overflow; the cast follows the target compiler's two's-complement model.
    let endBits = (*effect).frames as u32 + 2u32;
    // VC7.1 Win32 preserves the signed low DWORD when interpreting the
    // modulo-2^32 duration bound.
    let end = endBits as i32;
    if (*effect).timer.current >= end {
        return 7;
    }
    let game = ResultGameManagerPointer();
    // Native pause gate combines the 0x04 bit with bit zero through a right
    // shift and OR; both expressions test the same two bits.
    if game.is_null() || ((((*game).flags58 >> 2) | (*game).flags58) & 1u32) == 0 {
        (*effect).timer.Tick();
    }
    1
}

// 43C2C0-43C303.
unsafe extern "C" fn TransitionDrawPlayfield(argument: *mut c_void) -> i32 {
    let effect = argument as *mut TransitionEffectView;
    let mut rectangle = AnmFloatRectView {
        left: 32.0,
        top: 16.0,
        right: 416.0,
        bottom: 464.0,
    };
    DrawColoredRectangle(
        &mut rectangle,
        ((*effect).alpha as u32) << 24 | (*effect).value0,
    );
    1
}

// 43C310-43C3BE. No startup-abort or game-manager pause gate in this mode.
unsafe extern "C" fn TransitionDim(argument: *mut c_void) -> i32 {
    let effect = argument as *mut TransitionEffectView;
    let timer = core::ptr::addr_of_mut!((*effect).timer);
    if (*effect).released == 0 {
        if (*effect).frames != 0 && (*timer).current <= (*effect).frames {
            (*effect).alpha =
                ((*timer).subframe * 128.0f32 / (*effect).frames as f32) as i32;
        }
    } else {
        if (*timer).current <= 8 {
            (*effect).alpha = 128 - ((*timer).subframe * 16.0f32) as i32;
        } else {
            return 7;
        }
    }
    (*timer).Tick();
    1
}

// 43C3C0-43C403; unlike TransitionDrawScreen, do not reset viewport first.
unsafe extern "C" fn TransitionDrawDimScreen(argument: *mut c_void) -> i32 {
    let effect = argument as *mut TransitionEffectView;
    let mut rectangle = AnmFloatRectView {
        left: 0.0,
        top: 0.0,
        right: 640.0,
        bottom: 480.0,
    };
    DrawColoredRectangle(
        &mut rectangle,
        ((*effect).alpha as u32) << 24 | (*effect).value0,
    );
    1
}

// 43C410-43C453: distinct registered callback, same playfield geometry.
unsafe extern "C" fn TransitionDrawDimPlayfield(argument: *mut c_void) -> i32 {
    let effect = argument as *mut TransitionEffectView;
    let mut rectangle = AnmFloatRectView {
        left: 32.0,
        top: 16.0,
        right: 416.0,
        bottom: 464.0,
    };
    DrawColoredRectangle(
        &mut rectangle,
        ((*effect).alpha as u32) << 24 | (*effect).value0,
    );
    1
}

// 43C460-43C4F9. Return0 deliberately does not run the delete callback.
unsafe extern "C" fn TransitionPulse(argument: *mut c_void) -> i32 {
    let effect = argument as *mut TransitionEffectView;
    let abort = g_GameStartupCounter;
    let initialAlpha = (*effect).value1 >> 24;
    if abort != 0 {
        return 0;
    }
    if (*effect).timer.current < (*effect).frames {
        (*effect).alpha = initialAlpha as i32
            - ((initialAlpha as f32 * (*effect).timer.subframe)
                / (*effect).frames as f32) as i32;
        if (*effect).alpha < 0 {
            (*effect).alpha = 0;
        }
    } else {
        (*effect).alpha = 0;
        (*effect).value0 = (*effect).value0.wrapping_sub(1);
        if (*effect).value0 as i32 <= 0 {
            return 0;
        }
        (*effect).timer.SetCurrent(0);
    }
    (*effect).timer.Tick();
    1
}

// 43C500-43C549.
unsafe extern "C" fn TransitionDrawPulse(argument: *mut c_void) -> i32 {
    let effect = argument as *mut TransitionEffectView;
    let mut rectangle = AnmFloatRectView {
        left: 32.0,
        top: 16.0,
        right: 416.0,
        bottom: 464.0,
    };
    DrawColoredRectangle(
        &mut rectangle,
        ((*effect).value1 & 0x00ff_ffffu32) | (((*effect).alpha as u32) << 24),
    );
    1
}

// The linear callback reads both seed halfwords and updates the live one.
unsafe fn AdvanceShakeRng() -> u16 {
    let rng = core::ptr::addr_of_mut!(g_RngView);
    // memcpy(&state, &g_RngView, sizeof(state)): first 4 bytes of RngView
    // (seed at +0, savedSeed at +2, little-endian on wasm/x86).
    let mut state: u32 = ((*rng).seed as u32) | (((*rng).savedSeed as u32) << 16);
    state = (state ^ 0x9630u32).wrapping_sub(0x6553u32);
    let result = (((state as u16) >> 14) as u32)
        .wrapping_add(state << 2) as u16;
    (*rng).seed = result;
    (*rng).generationCount = (*rng).generationCount.wrapping_add(1);
    result
}

// 43C550-43C706. Each axis advances twice and duplicates the SECOND half.
// Deliberately not equivalent to GetRandomU32 or AnmRandomU32InRange.
unsafe extern "C" fn TransitionShakeLinear(argument: *mut c_void) -> i32 {
    let effect = argument as *mut TransitionEffectView;
    if g_GameStartupCounter != 0 {
        return 7;
    }
    (*effect).timer.Tick();
    // The target retains the frame-duration word through the terminal gate
    // and the subsequent x87 amplitude evaluation.
    let duration = (*effect).frames;
    if (*effect).timer.current >= duration {
        return 7;
    }
    let initialOffset = (*effect).value0 as i32;
    let difference =
        (*effect).value1.wrapping_sub(initialOffset as u32) as i32;
    let scaled = (difference as f32) * (*effect).timer.subframe;
    let amplitude = scaled / duration as f32 + initialOffset as f32;
    AdvanceShakeRng();
    let mut half = AdvanceShakeRng() as u32;
    let mut choice = ((half << 16) | half) % 3u32;
    match choice {
        0 => crate::StageCameraDefaults::g_StagePublishedCamera.value0E8 = 0.0f32,
        1 => crate::StageCameraDefaults::g_StagePublishedCamera.value0E8 = amplitude,
        2 => crate::StageCameraDefaults::g_StagePublishedCamera.value0E8 = -amplitude,
        _ => {}
    }
    AdvanceShakeRng();
    half = AdvanceShakeRng() as u32;
    choice = ((half << 16) | half) % 3u32;
    match choice {
        0 => crate::StageCameraDefaults::g_StagePublishedCamera.value0EC = 0.0f32,
        1 => crate::StageCameraDefaults::g_StagePublishedCamera.value0EC = amplitude,
        2 => crate::StageCameraDefaults::g_StagePublishedCamera.value0EC = -amplitude,
        _ => {}
    }
    1
}

// 43C710-43C86C. Decay's unsigned conversions are visible in target x87 code.
unsafe extern "C" fn TransitionShakeEnvelope(argument: *mut c_void) -> i32 {
    let effect = argument as *mut TransitionEffectView;
    if g_GameStartupCounter != 0 {
        return 7;
    }
    let game = ResultGameManagerPointer();
    if game.is_null() {
        return 1;
    }
    if (((((*game).flags58 >> 2) | (*game).flags58) & 1u32) != 0)
        || (((*game).flags58 & 0x72u32) != 0)
    {
        return 1;
    }
    (*effect).timer.Tick();
    let phaseTail = (*effect).value2;
    let envelope: f32;
    if (*effect).timer.current < (*effect).value0 as i32 {
        envelope = (*effect).timer.subframe / (*effect).value0 as f32;
    } else if (*effect).timer.current
        < ((*effect).value0.wrapping_add((*effect).value1)) as i32
    {
        envelope = 1.0f32;
    } else if (*effect).timer.current
        < ((phaseTail
            .wrapping_add((*effect).value1))
            .wrapping_add((*effect).value0)) as i32
    {
        let phaseSum = (*effect)
            .value0
            .wrapping_add((*effect).value1)
            .wrapping_add((*effect).value2);
        envelope = (phaseSum as f32 - (*effect).timer.subframe) / (*effect).value2 as f32;
    } else {
        return 7;
    }
    // The retail callback materializes the amplitude into a float stack slot
    // before both RNG calls; keep that observable x87 lifetime.
    let amplitude: f32 = (*effect).frames as f32 * envelope;
    match AnmRandomU32InRange(&mut g_RngView, 3) {
        0 => crate::StageCameraDefaults::g_StagePublishedCamera.value0E8 = 0.0f32,
        1 => crate::StageCameraDefaults::g_StagePublishedCamera.value0E8 = amplitude,
        2 => crate::StageCameraDefaults::g_StagePublishedCamera.value0E8 = -amplitude,
        _ => {}
    }
    match AnmRandomU32InRange(&mut g_RngView, 3) {
        0 => crate::StageCameraDefaults::g_StagePublishedCamera.value0EC = 0.0f32,
        1 => crate::StageCameraDefaults::g_StagePublishedCamera.value0EC = amplitude,
        2 => crate::StageCameraDefaults::g_StagePublishedCamera.value0EC = -amplitude,
        _ => {}
    }
    1
}

impl TransitionEffectView {
    // 43CB00-43CB7E. Windows critical sections are recursive: return7 reaches
    // this while the scheduler already holds the same lock. Do not clear
    // pointers or invent idempotence; mode4 can leave updateNode stale after
    // return0.
    pub unsafe fn Cleanup(&mut self) {
        let mut node = self.updateNode;
        let mut chain = g_Chain;
        if !node.is_null() {
            crate::Platform::EnterCriticalSection(&mut g_CriticalSections[0]);
            g_ChainNestCounter = g_ChainNestCounter.wrapping_add(1);
            if !chain.is_null() {
                (*chain).UnregisterElem(node);
            }
            crate::Platform::LeaveCriticalSection(&mut g_CriticalSections[0]);
            g_ChainNestCounter = g_ChainNestCounter.wrapping_sub(1);
        }
        node = self.drawNode;
        chain = g_Chain;
        if !node.is_null() {
            crate::Platform::EnterCriticalSection(&mut g_CriticalSections[0]);
            g_ChainNestCounter = g_ChainNestCounter.wrapping_add(1);
            if !chain.is_null() {
                (*chain).UnregisterElem(node);
            }
            crate::Platform::LeaveCriticalSection(&mut g_CriticalSections[0]);
            g_ChainNestCounter = g_ChainNestCounter.wrapping_sub(1);
        }
    }

    // 43C930-43C968.
    pub fn Release(&mut self) {
        self.released = 1;
        self.timer.SetCurrent(0);
    }

    // 43C970-43CAD4 and nine selector entries 43CAD8-43CAFB.
    pub unsafe fn Initialize(
        &mut self,
        drawPriority: i32,
        effectKind: i32,
        duration: i32,
        first: u32,
        second: u32,
        third: u32,
    ) {
        let this = self as *mut TransitionEffectView as *mut c_void;
        match effectKind {
            0 => {
                self.updateNode = Chain::RegisterCalc(this, 14, Some(TransitionFadeOut));
                self.drawNode =
                    Chain::RegisterDraw(this, drawPriority, Some(TransitionDrawScreen));
            }
            1 => {
                self.updateNode = Chain::RegisterCalc(this, 14, Some(TransitionShakeLinear));
            }
            2 => {
                self.updateNode = Chain::RegisterCalc(this, 14, Some(TransitionFadeIn));
                self.drawNode =
                    Chain::RegisterDraw(this, drawPriority, Some(TransitionDrawPlayfield));
            }
            3 => {
                self.alpha = 255;
                self.updateNode = Chain::RegisterCalc(this, 14, Some(TransitionFadeOut));
                self.drawNode =
                    Chain::RegisterDraw(this, drawPriority, Some(TransitionDrawPlayfield));
            }
            5 => {
                self.updateNode = Chain::RegisterCalc(this, 14, Some(TransitionFadeIn));
                self.drawNode =
                    Chain::RegisterDraw(this, drawPriority, Some(TransitionDrawScreen));
            }
            4 => {
                self.updateNode = Chain::RegisterCalc(this, 14, Some(TransitionPulse));
                self.drawNode =
                    Chain::RegisterDraw(this, drawPriority, Some(TransitionDrawPulse));
            }
            6 => {
                self.updateNode = Chain::RegisterCalc(this, 14, Some(TransitionDim));
                self.drawNode =
                    Chain::RegisterDraw(this, drawPriority, Some(TransitionDrawDimScreen));
            }
            7 => {
                self.updateNode = Chain::RegisterCalc(this, 14, Some(TransitionDim));
                self.drawNode =
                    Chain::RegisterDraw(this, drawPriority, Some(TransitionDrawDimPlayfield));
            }
            8 => {
                self.updateNode = Chain::RegisterCalc(this, 14, Some(TransitionShakeEnvelope));
            }
            _ => {}
        }
        // Invalid kind/failed registration is intentionally not a safe-success
        // path (same as the original unguarded write through updateNode).
        (*self.updateNode).deletedCallback = Some(TransitionDelete);
        self.timer.SetCurrent(0);
        self.frames = duration;
        self.kind = effectKind;
        self.value0 = first;
        self.value1 = second;
        self.value2 = third;
    }

    // Existing timer member construction precedes the complete observed reset.
    // This natural constructor model does not identify the original class/TU.
    pub const fn new() -> Self {
        Self {
            flags: 2,
            unknown04: 0,
            updateNode: null_mut(),
            drawNode: null_mut(),
            kind: 0,
            unknown14: 0,
            alpha: 0,
            frames: 0,
            value0: 0,
            value1: 0,
            value2: 0,
            released: 0,
            timer: AnmVmTimerView::new(),
        }
    }
}

// Logical null-safe deletion owner for 43C910; 43C870 is its scheduler entry.
pub unsafe fn DestroyTransitionEffect(effect: *mut TransitionEffectView) {
    if !effect.is_null() {
        (*effect).Cleanup();
        drop(Box::from_raw(effect));
    }
}

unsafe extern "C" fn TransitionDelete(argument: *mut c_void) -> i32 {
    DestroyTransitionEffect(argument as *mut TransitionEffectView);
    0
}

// Target 43C8B0 calls the one-size ordinary allocator at 452493.
pub unsafe fn StageCreateTransitionEffect(
    drawPriority: i32,
    kind: i32,
    frames: i32,
    value0: u32,
    value1: u32,
    value2: u32,
) -> *mut c_void {
    let effect = Box::into_raw(Box::new(TransitionEffectView::new()));
    if !effect.is_null() {
        (*effect).Initialize(drawPriority, kind, frames, value0, value1, value2);
    }
    effect as *mut c_void
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn constructor_zeroes_fields_and_sets_flag2() {
        let effect = TransitionEffectView::new();
        assert_eq!(effect.flags, 2);
        assert_eq!(effect.unknown04, 0);
        assert!(effect.updateNode.is_null());
        assert!(effect.drawNode.is_null());
        assert_eq!(effect.kind, 0);
        assert_eq!(effect.alpha, 0);
        assert_eq!(effect.frames, 0);
        assert_eq!(effect.value0, 0);
        assert_eq!(effect.value1, 0);
        assert_eq!(effect.value2, 0);
        assert_eq!(effect.released, 0);
        assert_eq!(effect.timer.current, 0);
        assert_eq!(effect.timer.subframe, 0.0);
    }

    #[test]
    fn release_sets_flag_and_resets_timer() {
        let mut effect = TransitionEffectView::new();
        effect.released = 0;
        effect.Release();
        assert_eq!(effect.released, 1);
        assert_eq!(effect.timer.current, 0);
        assert_eq!(effect.timer.subframe, 0.0);
        assert_eq!(effect.timer.previous, -1);
    }

    #[test]
    fn advance_shake_rng_matches_linear_formula() {
        unsafe {
            let saved_seed = g_RngView.seed;
            let saved_saved = g_RngView.savedSeed;
            let saved_gen = g_RngView.generationCount;

            g_RngView.seed = 0x1234;
            g_RngView.savedSeed = 0x5678;
            g_RngView.generationCount = 0;
            let state_in = 0x5678_1234u32;
            let state = (state_in ^ 0x9630u32).wrapping_sub(0x6553u32);
            let expected =
                (((state as u16) >> 14) as u32).wrapping_add(state << 2) as u16;
            let result = AdvanceShakeRng();
            assert_eq!(result, expected);
            assert_eq!(g_RngView.seed, expected);
            assert_eq!(g_RngView.generationCount, 1);

            g_RngView.seed = saved_seed;
            g_RngView.savedSeed = saved_saved;
            g_RngView.generationCount = saved_gen;
        }
    }
}
