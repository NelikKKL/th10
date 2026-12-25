// Port of EnemyGameState.hpp (header-only view types, inline
// InvalidateSpellBonus and globals).
//
// Out-of-line declarations from the header live in
// EnemyGameStateLifecycle.cpp / EnemyGameState.cpp and are intentionally not
// ported in this batch:
//   - EnemyGameStateView::EnemyGameStateView() / ~EnemyGameStateView() /
//     RegisterTasks / UpdateSpellPanel / DrawPanelVms / StartSpell
//   - EnemyGameStateView *CreateEnemyGameState()
//   - int __fastcall EnemySpellPanelUpdateCallback(EnemyGameStateView *)
//   - int __fastcall EnemySpellPanelDrawCallback(EnemyGameStateView *)
//
// `th10::ChainElem *` fields (`updateTask`, `drawTask`, `auxiliaryDrawTask`)
// are kept as `*mut core::ffi::c_void` because Chain.hpp is not ported yet.

use core::ffi::c_void;
use core::ptr::null_mut;

use crate::AnmManager::{AnmFloat3View, AnmVmTimerView, AnmVmView};
use crate::AnmVmId::AnmVmIdView;

// Shared partial view of the spell-card/panel owner, target global4776F4.
// Original class/data ownership remains open; all fields below have TH10 evidence.
// The native panel constructor does NOT run AnmVmIdView's default
// constructor on these three slots. They are bitwise storage until the
// subsequent full-object clear, then are used by VM-ID operations.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SpellPanelIdSlotsView {
    pub slots: [u32; 3],
}

impl SpellPanelIdSlotsView {
    pub const fn new() -> Self {
        Self { slots: [0; 3] }
    }

    // C++: AnmVmIdView &operator[](unsigned int index)
    //     { return *reinterpret_cast<AnmVmIdView *>(&slots[index]); }
    // AnmVmIdView is a single #[repr(C)] 32-bit word, so reinterpreting a slot
    // word is size/alignment compatible. Rust has no overloadable `[]` for
    // inherent methods, so the operator is exposed as `get`.
    pub fn get(&mut self, index: u32) -> &mut AnmVmIdView {
        unsafe {
            &mut *(core::ptr::addr_of_mut!(self.slots[index as usize]) as *mut u32
                as *mut AnmVmIdView)
        }
    }
}

#[repr(C)]
pub struct EnemyGameStateView {
    pub flags: u32,
    pub unknown004: u32,
    // th10::ChainElem *updateTask / drawTask (Chain not ported yet).
    pub updateTask: *mut c_void,
    pub drawTask: *mut c_void,
    pub stageVms: [AnmVmView; 2],
    pub panelVmIds: SpellPanelIdSlotsView,
    pub managedVmId: i32,
    pub frontVms: [AnmVmView; 8],
    pub secondaryFrontVms: [AnmVmView; 5],
    pub spellTimer: AnmVmTimerView,
    // C++ `char spellName[0x40]`; raw Shift-JIS/ASCII bytes.
    pub spellName: [u8; 0x40],
    pub spellId: i32,
    pub flags378C: u32,
    pub currentSpellBonus: i32,
    pub initialSpellBonus: i32,
    pub spellDuration: i32,
    pub effectPosition: AnmFloat3View,
    pub unknown37A8: u32,
    // th10::ChainElem *auxiliaryDrawTask (Chain not ported yet).
    pub auxiliaryDrawTask: *mut c_void,
}

impl EnemyGameStateView {
    // Clear the timed spell bonus and keep front VM slot two.
    pub fn InvalidateSpellBonus(&mut self) {
        if self.spellTimer.current < 60 {
            return;
        }
        self.currentSpellBonus = 0;
        self.flags378C &= !2u32;
        for slot in 0..8 {
            if slot != 2 {
                self.frontVms[slot].flags35C &= !2u32;
            }
        }
    }
}

// Target global 0x00474C40. These are the exact state words used by spell
// start, bonus calculation and ECL difficulty/rank dispatch.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct EnemyChapterStateView {
    pub unknown000: [u8; 0x0c],
    pub spellBonusBase: i32,
    pub unknown010: [u8; 0x18],
    pub statisticsGroupA: i32,
    pub statisticsGroupB: i32,
    pub unknown030: [u8; 0x0c],
    pub stage: i32,
    pub unknown040: [u8; 4],
    pub chapter: i32,
    pub unknown048: i32,
    pub chapterTimer: i32,
    pub unknown050: [u8; 8],
    pub rank: i32,
}

impl EnemyChapterStateView {
    pub const fn new() -> Self {
        Self {
            unknown000: [0; 0x0c],
            spellBonusBase: 0,
            unknown010: [0; 0x18],
            statisticsGroupA: 0,
            statisticsGroupB: 0,
            unknown030: [0; 0x0c],
            stage: 0,
            unknown040: [0; 4],
            chapter: 0,
            unknown048: 0,
            chapterTimer: 0,
            unknown050: [0; 8],
            rank: 0,
        }
    }
}

// ProductData.asm places g_EnemyChapterState over g_GameScoreState
// (0x474C40); the two 0x5C-byte layouts overlap field-for-field.
#[inline]
pub unsafe fn g_EnemyChapterState() -> *mut EnemyChapterStateView {
    core::ptr::addr_of_mut!(crate::GameScoreState::g_GameScoreState)
        as *mut EnemyChapterStateView
}

pub static mut g_EnemyGameState: *mut EnemyGameStateView = null_mut();

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn panel_vm_id_slots_access_aliases_storage() {
        let mut slots = SpellPanelIdSlotsView::new();
        assert_eq!(slots.slots, [0, 0, 0]);
        {
            let id = slots.get(1);
            id.value = 0x1234_5678;
        }
        assert_eq!(slots.slots[1], 0x1234_5678);
        assert_eq!(slots.get(1).value, 0x1234_5678);

        let pre = slots.get(2).post_increment();
        assert_eq!(pre, 0);
        assert_eq!(slots.slots[2], 1);
        assert_eq!(core::mem::size_of::<SpellPanelIdSlotsView>(), 0x0c);
    }

    #[test]
    fn enemy_chapter_state_offsets() {
        assert_eq!(
            core::mem::offset_of!(EnemyChapterStateView, spellBonusBase),
            0x0c
        );
        assert_eq!(
            core::mem::offset_of!(EnemyChapterStateView, statisticsGroupA),
            0x28
        );
        assert_eq!(
            core::mem::offset_of!(EnemyChapterStateView, statisticsGroupB),
            0x2c
        );
        assert_eq!(core::mem::offset_of!(EnemyChapterStateView, stage), 0x3c);
        assert_eq!(core::mem::offset_of!(EnemyChapterStateView, chapter), 0x44);
        assert_eq!(
            core::mem::offset_of!(EnemyChapterStateView, chapterTimer),
            0x4c
        );
        assert_eq!(core::mem::offset_of!(EnemyChapterStateView, rank), 0x58);
        assert_eq!(core::mem::size_of::<EnemyChapterStateView>(), 0x5c);

        let state = EnemyChapterStateView::new();
        assert_eq!(state.rank, 0);
        assert_eq!(state.chapterTimer, 0);
    }

    #[test]
    fn invalidate_spell_bonus_requires_timer_and_keeps_slot_two() {
        // EnemyGameStateView contains only plain integers/floats/raw pointers,
        // so zeroed bytes are a valid initial value for this logic test.
        let mut state: EnemyGameStateView =
            unsafe { core::mem::MaybeUninit::<EnemyGameStateView>::zeroed().assume_init() };

        state.currentSpellBonus = 12345;
        state.flags378C = 0xffff_ffff;
        for vm in state.frontVms.iter_mut() {
            vm.flags35C = 0xffff_ffff;
        }

        // Below 60 ticks the timer gate leaves everything untouched.
        state.spellTimer.current = 59;
        state.InvalidateSpellBonus();
        assert_eq!(state.currentSpellBonus, 12345);
        assert_eq!(state.flags378C, 0xffff_ffff);
        assert!(state
            .frontVms
            .iter()
            .all(|vm| vm.flags35C == 0xffff_ffff));

        // At 60 ticks the bonus is cleared, flag bit 1 is cleared on the
        // state and on every front VM except slot 2.
        state.spellTimer.current = 60;
        state.InvalidateSpellBonus();
        assert_eq!(state.currentSpellBonus, 0);
        assert_eq!(state.flags378C, 0xffff_fffd);
        for (slot, vm) in state.frontVms.iter().enumerate() {
            if slot == 2 {
                assert_eq!(vm.flags35C, 0xffff_ffff);
            } else {
                assert_eq!(vm.flags35C, 0xffff_fffd);
            }
        }
    }

    #[cfg(target_pointer_width = "32")]
    #[test]
    fn enemy_game_state_layout_matches_native_32bit() {
        assert_eq!(
            core::mem::offset_of!(EnemyGameStateView, updateTask),
            8
        );
        assert_eq!(core::mem::offset_of!(EnemyGameStateView, drawTask), 0x0c);
        assert_eq!(core::mem::offset_of!(EnemyGameStateView, stageVms), 0x10);
        assert_eq!(
            core::mem::offset_of!(EnemyGameStateView, managedVmId),
            0x774
        );
        assert_eq!(core::mem::offset_of!(EnemyGameStateView, frontVms), 0x778);
        assert_eq!(
            core::mem::offset_of!(EnemyGameStateView, secondaryFrontVms),
            0x24d8
        );
        assert_eq!(
            core::mem::offset_of!(EnemyGameStateView, spellTimer),
            0x3734
        );
        assert_eq!(
            core::mem::offset_of!(EnemyGameStateView, spellName),
            0x3748
        );
        assert_eq!(core::mem::offset_of!(EnemyGameStateView, spellId), 0x3788);
        assert_eq!(
            core::mem::offset_of!(EnemyGameStateView, flags378C),
            0x378c
        );
        assert_eq!(
            core::mem::offset_of!(EnemyGameStateView, currentSpellBonus),
            0x3790
        );
        assert_eq!(
            core::mem::offset_of!(EnemyGameStateView, initialSpellBonus),
            0x3794
        );
        assert_eq!(
            core::mem::offset_of!(EnemyGameStateView, spellDuration),
            0x3798
        );
        assert_eq!(
            core::mem::offset_of!(EnemyGameStateView, effectPosition),
            0x379c
        );
        assert_eq!(
            core::mem::offset_of!(EnemyGameStateView, auxiliaryDrawTask),
            0x37ac
        );
        assert_eq!(core::mem::size_of::<EnemyGameStateView>(), 0x37b0);
    }
}
