// Port of GameScoreState.hpp (types and globals; behavior methods are
// implemented in their original source files in later batches).

#[repr(C)]
pub struct GameScoreTimerView {
    pub previous: i32,
    pub current: i32,
    pub subframe: f32,
    pub scale: *mut f32,
    pub flags: u32,
}

impl GameScoreTimerView {
    pub const fn new() -> Self {
        Self {
            previous: 0,
            current: 0,
            subframe: 0.0,
            scale: core::ptr::null_mut(),
            flags: 0,
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GameScoreHistorySelection {
    pub unknown030: i32,
    pub difficulty: i32,
    pub unknown038: [u8; 4],
}

impl GameScoreHistorySelection {
    pub const fn new() -> Self {
        Self {
            unknown030: 0,
            // ProductData.asm initial dword at 0x474C74 is 1 (Normal).
            difficulty: 1,
            unknown038: [0; 4],
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GameScoreHistory {
    pub statisticsGroupA: i32,
    pub statisticsGroupB: i32,
    pub selection: GameScoreHistorySelection,
}

impl GameScoreHistory {
    pub const fn new() -> Self {
        Self {
            statisticsGroupA: 0,
            statisticsGroupB: 0,
            selection: GameScoreHistorySelection::new(),
        }
    }
}

#[repr(C)]
pub struct GameScoreStateView {
    pub unknown00: i32,
    pub score: i32,
    pub power: i16,
    pub unknown0A: u16,
    pub faith: i32,
    pub unknown10: i32,
    pub timer: GameScoreTimerView,
    // Original header overlays `unknown28[0x14]` with `history`; the named
    // history view is kept in the port.
    pub history: GameScoreHistory,
    pub selectedStage: i32,
    pub nextStage: i32,
    // Formerly written through unknown44 byte offsets in GameManager.cpp.
    pub dialogIndex: i32,
    pub frameCounter0: i32,
    pub dialogState: i32,
    pub startupValue90: i32,
    pub guiValue94: i32,
    pub rank: i32,
    // GameStartupStateView::rankResetCounter at +0x5C.
    pub rankResetCounter: i32,
}

impl GameScoreStateView {
    // GuiScore.cpp / GuiScoreView::Add is the same 8-byte view over this
    // structure (unknown00/score at +0x00/+0x04).
    pub fn Add(&mut self, amount: i32) {
        self.score = self.score.wrapping_add(amount / 10);
        if self.score >= 1_000_000_000 {
            self.score = 999_999_999;
        }
    }

    pub const fn new() -> Self {
        Self {
            unknown00: 0,
            score: 0,
            power: 0,
            unknown0A: 0,
            faith: 0,
            unknown10: 0,
            timer: GameScoreTimerView::new(),
            history: GameScoreHistory::new(),
            selectedStage: 0,
            nextStage: 0,
            dialogIndex: 0,
            frameCounter0: 0,
            dialogState: 0,
            startupValue90: 0,
            guiValue94: 0,
            rank: 0,
            rankResetCounter: 0,
        }
    }
}

pub static mut g_GameScoreState: GameScoreStateView = GameScoreStateView::new();
// ProductData.asm aliases g_AnmGameSpeed / g_PlayerTimerScale at 0x491C78.
pub use crate::AnmManager::g_AnmGameSpeed as g_PlayerTimerScale;
