// Port of EnemyCallback.cpp.
//
// Target 0x004127A0-0x004129F0 is called from both callback checkpoints in
// EnemyRuntimeUpdate. The overlay below exposes only the Player words that the
// timer-expiry branch changes; their broader Player semantics remain unknown.
//
// Unported dependencies:
//   - GameAdditionalChainView (GameManager.cpp) -> opaque zero-sized type.
//   - g_PlayerTimerScale lives in GameScoreState.rs and is used directly.
//   - GuiView / g_GuiView come from Gui.rs (the spellSeconds field is the real
//     GuiView field at native +0x9EC0).

use core::ptr::null_mut;
use core::sync::atomic::{compiler_fence, Ordering};

use crate::Enemy::{EnemyFullObjectView, EnemyRuntimeTimerView};
use crate::Gui::g_GuiView;

// extern "C" void _ReadWriteBarrier(void)
#[inline]
fn _ReadWriteBarrier() {
    compiler_fence(Ordering::SeqCst);
}

// ---------------------------------------------------------------------------
// Overlay views
// ---------------------------------------------------------------------------

#[repr(C)]
pub struct EnemyCallbackPlayerStateView {
    pub unknown0000: [u8; 0x0ad4],
    pub flags0AD4: u32,
    pub unknown0AD8: [u8; 0x03a8],
    pub flags0E80: u32,
    pub unknown0E84: [u8; 0x0754],
    pub flags15D8: u32,
    pub unknown15DC: [u8; 0x03a8],
    pub flags1984: u32,
    pub unknown1988: [u8; 0x03a8],
    pub flags1D30: u32,
    pub unknown1D34: [u8; 0x03a8],
    pub flags20DC: u32,
    pub unknown20E0: [u8; 0x03a8],
    pub flags2488: u32,
    pub unknown248C: [u8; 0x12ac],
    pub state3738: i32,
    pub unknown373C: [u8; 0x50],
    pub flags378C: u32,
    pub state3790: i32,
}

// C++ bitfield view over the runtime flag word:
// unsigned int reserved : 16; timeoutCallback : 1; remaining : 15;
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct EnemyCallbackRuntimeFlagWordView {
    pub raw: u32,
}

impl EnemyCallbackRuntimeFlagWordView {
    pub const fn new() -> Self {
        Self { raw: 0 }
    }

    pub const fn from_word(raw: u32) -> Self {
        Self { raw }
    }

    pub const fn to_word(&self) -> u32 {
        self.raw
    }

    pub fn reserved(&self) -> u32 {
        self.raw & 0xffff
    }

    pub fn set_reserved(&mut self, value: u32) {
        self.raw = (self.raw & !0xffffu32) | (value & 0xffff);
    }

    pub fn timeoutCallback(&self) -> u32 {
        (self.raw >> 16) & 1
    }

    pub fn set_timeoutCallback(&mut self, value: u32) {
        self.raw = (self.raw & !0x10000u32) | ((value & 1) << 16);
    }

    pub fn remaining(&self) -> u32 {
        self.raw >> 17
    }

    pub fn set_remaining(&mut self, value: u32) {
        self.raw = (self.raw & 0x1ffffu32) | ((value & 0x7fff) << 17);
    }
}

// ---------------------------------------------------------------------------
// Unported owners/globals
// ---------------------------------------------------------------------------

// TODO(consolidate with GameManager.rs): GameAdditionalChainView is defined in
// GameManager.cpp and not ported yet. Only pointer identity is used here.
#[repr(C)]
pub struct GameAdditionalChainView {
    _opaque: [u8; 0],
}

// ProductData.asm globals (BSS defaults).

pub use crate::EnemyGameState::g_EnemyGameState as g_GameOwner4776F4;

// ---------------------------------------------------------------------------
// EnemyCallback.cpp body
// ---------------------------------------------------------------------------

// static __forceinline void EnemyResetCallbackTimer(EnemyRuntimeTimerView *timer)
#[inline]
unsafe fn EnemyResetCallbackTimer(timer: *mut EnemyRuntimeTimerView) {
    if ((*timer).flags & 1u32) == 0 {
        (*timer).current = 0;
        (*timer).previous = -999999;
        (*timer).subframe = 0.0f32;
        (*timer).scale = core::ptr::addr_of_mut!(crate::GameScoreState::g_PlayerTimerScale);
        (*timer).flags |= 1u32;
    }
    (*timer).current = 0;
    (*timer).subframe = 0.0f32;
    (*timer).previous = -1;
}

pub unsafe fn EnemyResolveRuntimeCallback(owner: *mut EnemyFullObjectView) -> *const u8 {
    let zero: i32 = 0;

    let mut lifeIndex: u32 = 0;
    while lifeIndex < 8 {
        let lifeThreshold = core::ptr::read_volatile(
            &(*owner).runtime.callbackThresholds[lifeIndex as usize].lifeThreshold as *const i32,
        );
        if lifeThreshold >= zero {
            let threshold =
                (*owner).runtime.callbackThresholds[lifeIndex as usize].lifeThreshold;
            (*owner).runtime.lifeToNextCallback =
                ((*owner).runtime.life as u32).wrapping_sub(threshold as u32) as i32;
            if (*owner).runtime.life <= threshold {
                (*owner).runtime.life = threshold;
                (*owner).runtime.callbackThresholds[lifeIndex as usize].lifeThreshold = -1;
                EnemyResetCallbackTimer(&mut (*owner).runtime.updateTimer);
                (*owner).runtime.flags &= !0x10000u32;
                return (*owner).runtime.callbackThresholds[lifeIndex as usize].lifeCallbackName;
            }
            break;
        }
        lifeIndex += 1;
    }

    let mut timerIndex: u32 = 0;
    while timerIndex < 8 {
        let timerLifeThreshold = core::ptr::read_volatile(
            &(*owner).runtime.callbackThresholds[timerIndex as usize].lifeThreshold as *const i32,
        );
        if timerLifeThreshold >= zero
            && (*owner).runtime.callbackThresholds[timerIndex as usize].timerThreshold > zero
        {
            let timerThreshold =
                (*owner).runtime.callbackThresholds[timerIndex as usize].timerThreshold;
            let current = (*owner).runtime.updateTimer.current;
            let seconds = (((timerThreshold as u32)
                .wrapping_sub(current as u32)
                .wrapping_add(59u32)) as i32)
                / 60;
            let seconds = if seconds > 99 { 99 } else { seconds };

            let gui = g_GuiView;
            if !gui.is_null() {
                (*gui).spellSeconds = seconds;
            }

            if (*owner).runtime.updateTimer.current < timerThreshold {
                return null_mut();
            }

            let lifeThreshold =
                (*owner).runtime.callbackThresholds[timerIndex as usize].lifeThreshold;
            (*owner).runtime.life = lifeThreshold;
            (*owner).runtime.callbackThresholds[timerIndex as usize].lifeThreshold = -1;
            EnemyResetCallbackTimer(&mut (*owner).runtime.updateTimer);

            let mut runtimeFlags =
                EnemyCallbackRuntimeFlagWordView::from_word((*owner).runtime.flags);
            runtimeFlags.set_timeoutCallback(1);
            (*owner).runtime.flags = runtimeFlags.to_word();
            _ReadWriteBarrier();

            crate::GameScoreState::g_GameScoreState.faith = (crate::GameScoreState::g_GameScoreState.faith as u32).wrapping_sub(3000u32) as i32;
            if crate::GameScoreState::g_GameScoreState.faith < 5000 {
                crate::GameScoreState::g_GameScoreState.faith = 5000;
            }

            let player = g_GameOwner4776F4 as *mut EnemyCallbackPlayerStateView;
            if !player.is_null() {
                let mut flags378C = (*player).flags378C;
                if (flags378C & 8u32) == 0 && (*player).state3738 >= 60 {
                    (*player).state3790 = 0;
                    _ReadWriteBarrier();
                    flags378C &= !2u32;
                    (*player).flags378C = flags378C;
                    _ReadWriteBarrier();
                    (*player).flags0AD4 &= !2u32;
                    (*player).flags0E80 &= !2u32;
                    (*player).flags15D8 &= !2u32;
                    (*player).flags1984 &= !2u32;
                    (*player).flags1D30 &= !2u32;
                    (*player).flags20DC &= !2u32;
                    (*player).flags2488 &= !2u32;
                }
            }
            return (*owner).runtime.callbackThresholds[timerIndex as usize].timerCallbackName;
        }
        timerIndex += 1;
    }
    null_mut()
}

#[cfg(test)]
mod tests {
    use super::*;
    use core::mem::{offset_of, size_of};

    use crate::Platform::g_PlatformTestLock;

    fn zeroed_owner() -> Box<EnemyFullObjectView> {
        let mut owner = Box::<EnemyFullObjectView>::new_uninit();
        unsafe {
            owner.as_mut_ptr().write_bytes(0, 1);
            owner.assume_init()
        }
    }

    fn clear_thresholds(owner: &mut EnemyFullObjectView) {
        for threshold in owner.runtime.callbackThresholds.iter_mut() {
            threshold.lifeThreshold = -1;
            threshold.timerThreshold = 0;
            threshold.lifeCallbackName = core::ptr::null();
            threshold.timerCallbackName = core::ptr::null();
        }
    }

    #[test]
    fn overlay_layouts_and_flag_word_bits() {
        assert_eq!(offset_of!(EnemyCallbackPlayerStateView, flags0AD4), 0x0ad4);
        assert_eq!(offset_of!(EnemyCallbackPlayerStateView, flags0E80), 0x0e80);
        assert_eq!(offset_of!(EnemyCallbackPlayerStateView, flags15D8), 0x15d8);
        assert_eq!(offset_of!(EnemyCallbackPlayerStateView, flags1984), 0x1984);
        assert_eq!(offset_of!(EnemyCallbackPlayerStateView, flags1D30), 0x1d30);
        assert_eq!(offset_of!(EnemyCallbackPlayerStateView, flags20DC), 0x20dc);
        assert_eq!(offset_of!(EnemyCallbackPlayerStateView, flags2488), 0x2488);
        assert_eq!(offset_of!(EnemyCallbackPlayerStateView, state3738), 0x3738);
        assert_eq!(offset_of!(EnemyCallbackPlayerStateView, flags378C), 0x378c);
        assert_eq!(offset_of!(EnemyCallbackPlayerStateView, state3790), 0x3790);
        assert_eq!(size_of::<EnemyCallbackPlayerStateView>(), 0x3794);

        assert_eq!(size_of::<EnemyCallbackRuntimeFlagWordView>(), 4);
        let mut flags = EnemyCallbackRuntimeFlagWordView::from_word(0xffff_ffff);
        assert_eq!(flags.reserved(), 0xffff);
        assert_eq!(flags.timeoutCallback(), 1);
        assert_eq!(flags.remaining(), 0x7fff);

        flags.set_timeoutCallback(0);
        assert_eq!(flags.raw, 0xfffe_ffff);
        assert_eq!(flags.timeoutCallback(), 0);
        flags.set_timeoutCallback(1);
        assert_eq!(flags.raw, 0xffff_ffff);

        let mut flags = EnemyCallbackRuntimeFlagWordView::new();
        flags.set_reserved(0x1234);
        flags.set_timeoutCallback(1);
        flags.set_remaining(0x5678);
        assert_eq!(flags.raw, (0x5678 << 17) | 0x10000 | 0x1234);
        assert_eq!(flags.reserved(), 0x1234);
        assert_eq!(flags.timeoutCallback(), 1);
        assert_eq!(flags.remaining(), 0x5678);

    }

    #[cfg(target_pointer_width = "32")]
    #[test]
    fn gui_spell_seconds_offset_matches_native_32bit() {
        // GuiView::spellSeconds is the real Gui.rs field at native +0x9EC0.
        assert_eq!(offset_of!(crate::Gui::GuiView, spellSeconds), 0x9ec0);
    }

    #[test]
    fn life_callback_branch() {
        let mut owner = zeroed_owner();
        clear_thresholds(&mut owner);
        static LIFE_NAME: [u8; 5] = *b"life\0";
        owner.runtime.callbackThresholds[0].lifeThreshold = 50;
        owner.runtime.callbackThresholds[0].lifeCallbackName = LIFE_NAME.as_ptr();
        owner.runtime.life = 40;
        owner.runtime.flags = 0xffff_ffff;
        owner.runtime.updateTimer.previous = 0;
        owner.runtime.updateTimer.current = 5;
        owner.runtime.updateTimer.subframe = 5.0;
        owner.runtime.updateTimer.flags = 0;
        owner.runtime.updateTimer.scale = null_mut();

        let result = unsafe { EnemyResolveRuntimeCallback(&mut *owner) };
        assert_eq!(result, LIFE_NAME.as_ptr());
        assert_eq!(owner.runtime.life, 50);
        assert_eq!(owner.runtime.lifeToNextCallback, -10);
        assert_eq!(owner.runtime.callbackThresholds[0].lifeThreshold, -1);
        assert_eq!(owner.runtime.flags & 0x10000, 0);
        assert_eq!(owner.runtime.flags, 0xfffe_ffff);
        assert_eq!(owner.runtime.updateTimer.current, 0);
        assert_eq!(owner.runtime.updateTimer.previous, -1);
        assert_eq!(owner.runtime.updateTimer.subframe, 0.0);
        assert_eq!(owner.runtime.updateTimer.flags & 1, 1);
        assert_eq!(
            owner.runtime.updateTimer.scale,
            unsafe { core::ptr::addr_of_mut!(crate::GameScoreState::g_PlayerTimerScale) }
        );

        // Life above the threshold only updates the delta and falls through.
        let mut owner = zeroed_owner();
        clear_thresholds(&mut owner);
        owner.runtime.callbackThresholds[0].lifeThreshold = 50;
        owner.runtime.life = 60;
        let result = unsafe { EnemyResolveRuntimeCallback(&mut *owner) };
        assert!(result.is_null());
        assert_eq!(owner.runtime.life, 60);
        assert_eq!(owner.runtime.lifeToNextCallback, 10);
        assert_eq!(owner.runtime.callbackThresholds[0].lifeThreshold, 50);
    }

    #[test]
    fn timeout_callback_and_player_flags() {
        let _guard = g_PlatformTestLock
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        unsafe {
            let prev_timeout = crate::GameScoreState::g_GameScoreState.faith;
            let prev_owner = g_GameOwner4776F4;
            let prev_gui = g_GuiView;

            let mut player_uninit = Box::<EnemyCallbackPlayerStateView>::new_uninit();
            player_uninit.as_mut_ptr().write_bytes(0, 1);
            let mut player = player_uninit.assume_init();
            player.state3738 = 60;
            player.state3790 = 7;
            player.flags378C = 0xffff_fff7;
            player.flags0AD4 = 0xffff_ffff;
            player.flags0E80 = 0xffff_ffff;
            player.flags15D8 = 0xffff_ffff;
            player.flags1984 = 0xffff_ffff;
            player.flags1D30 = 0xffff_ffff;
            player.flags20DC = 0xffff_ffff;
            player.flags2488 = 0xffff_ffff;

            let mut gui_uninit = Box::<crate::Gui::GuiView>::new_uninit();
            gui_uninit.as_mut_ptr().write_bytes(0, 1);
            let mut gui = gui_uninit.assume_init();
            g_GameOwner4776F4 = &mut *player as *mut EnemyCallbackPlayerStateView
                as *mut crate::EnemyGameState::EnemyGameStateView;
            g_GuiView = &mut *gui;
            crate::GameScoreState::g_GameScoreState.faith = 10000;

            static TIMER_NAME: [u8; 6] = *b"timer\0";
            let mut owner = zeroed_owner();
            clear_thresholds(&mut owner);
            owner.runtime.callbackThresholds[0].lifeThreshold = 25;
            owner.runtime.callbackThresholds[0].timerThreshold = 180;
            owner.runtime.callbackThresholds[0].timerCallbackName = TIMER_NAME.as_ptr();
            owner.runtime.updateTimer.current = 180;
            owner.runtime.updateTimer.previous = 0;
            owner.runtime.updateTimer.subframe = 0.0;
            owner.runtime.updateTimer.flags = 0;
            owner.runtime.updateTimer.scale = null_mut();
            owner.runtime.life = 100;
            owner.runtime.flags = 0;

            let result = EnemyResolveRuntimeCallback(&mut *owner);
            let seconds = gui.spellSeconds;

            assert_eq!(result, TIMER_NAME.as_ptr());
            assert_eq!(seconds, 0);
            assert_eq!(owner.runtime.life, 25);
            assert_eq!(owner.runtime.callbackThresholds[0].lifeThreshold, -1);
            assert_eq!(owner.runtime.updateTimer.current, 0);
            assert_eq!(owner.runtime.updateTimer.previous, -1);
            assert_eq!(owner.runtime.updateTimer.subframe, 0.0);
            assert_eq!(owner.runtime.updateTimer.flags & 1, 1);
            assert_eq!(owner.runtime.flags & 0x10000, 0x10000);
            assert_eq!(crate::GameScoreState::g_GameScoreState.faith, 7000);
            assert_eq!(player.state3790, 0);
            assert_eq!(player.flags378C, 0xffff_fff5);
            assert_eq!(player.flags0AD4, 0xffff_fffd);
            assert_eq!(player.flags0E80, 0xffff_fffd);
            assert_eq!(player.flags15D8, 0xffff_fffd);
            assert_eq!(player.flags1984, 0xffff_fffd);
            assert_eq!(player.flags1D30, 0xffff_fffd);
            assert_eq!(player.flags20DC, 0xffff_fffd);
            assert_eq!(player.flags2488, 0xffff_fffd);

            // Timeout floor clamps to 5000.
            crate::GameScoreState::g_GameScoreState.faith = 6000;
            owner.runtime.callbackThresholds[0].lifeThreshold = 25;
            owner.runtime.callbackThresholds[0].timerThreshold = 180;
            owner.runtime.updateTimer.current = 180;
            owner.runtime.life = 100;
            let result = EnemyResolveRuntimeCallback(&mut *owner);
            assert_eq!(result, TIMER_NAME.as_ptr());
            assert_eq!(crate::GameScoreState::g_GameScoreState.faith, 5000);

            // Timer not reached: spell seconds update, callback not dispatched.
            crate::GameScoreState::g_GameScoreState.faith = 9000;
            owner.runtime.callbackThresholds[0].lifeThreshold = 25;
            owner.runtime.callbackThresholds[0].timerThreshold = 240;
            owner.runtime.updateTimer.current = 180;
            owner.runtime.life = 100;
            owner.runtime.flags = 0;
            let result = EnemyResolveRuntimeCallback(&mut *owner);
            let seconds = gui.spellSeconds;
            assert!(result.is_null());
            assert_eq!(seconds, 1);
            assert_eq!(owner.runtime.life, 100);
            assert_eq!(owner.runtime.callbackThresholds[0].lifeThreshold, 25);
            assert_eq!(owner.runtime.flags & 0x10000, 0);
            assert_eq!(crate::GameScoreState::g_GameScoreState.faith, 9000);

            // Seconds clamp at 99.
            owner.runtime.callbackThresholds[0].timerThreshold = 100000;
            owner.runtime.updateTimer.current = 0;
            let result = EnemyResolveRuntimeCallback(&mut *owner);
            let seconds = gui.spellSeconds;
            assert!(result.is_null());
            assert_eq!(seconds, 99);

            // Player flag clearing is gated by state3738 >= 60 and bit 3 clear.
            player.state3738 = 59;
            player.state3790 = 7;
            player.flags378C = 0xffff_fff7;
            player.flags0AD4 = 0xffff_ffff;
            crate::GameScoreState::g_GameScoreState.faith = 9000;
            owner.runtime.callbackThresholds[0].lifeThreshold = 25;
            owner.runtime.callbackThresholds[0].timerThreshold = 180;
            owner.runtime.updateTimer.current = 180;
            let result = EnemyResolveRuntimeCallback(&mut *owner);
            assert_eq!(result, TIMER_NAME.as_ptr());
            assert_eq!(player.state3790, 7);
            assert_eq!(player.flags378C, 0xffff_fff7);
            assert_eq!(player.flags0AD4, 0xffff_ffff);

            crate::GameScoreState::g_GameScoreState.faith = prev_timeout;
            g_GameOwner4776F4 = prev_owner;
            g_GuiView = prev_gui;
        }
    }
}
