// Port of FrontEnd.hpp + FrontEnd.cpp + FrontEndLaunch.cpp +
// FrontEndLifecycle.cpp.
//
// ProductData.asm globals that are only consumed by the front end (profile
// pointer, keyboard snapshot buffers, music/sound globals and the
// replay/score-entry tables) are defined here with the values decoded from
// ProductData.asm; the stage route records are re-exported from
// GameStageDescriptor.rs. Win32/D3D9 dependencies go through the existing shims in
// Platform.rs/Main.rs/SptTest.rs; the single-threaded web target never starts a
// background thread (ScriptViewerWorkerView::Start prepares the fields only).
//
// The ResultMenu* bodies at the end of FrontEnd.cpp are kept here as well
// (they were physically part of FrontEnd.cpp); their ResultMenuView /
// ResultMenuVmIdStorage types come from ResultMenu.rs.

use core::ffi::c_void;
use core::ptr::{addr_of, addr_of_mut, null_mut};

use crate::AnmManager::{
    g_AnmGameSpeed, g_AnmRenderManagerView, g_AsciiManagerView, AnmFloat3View, AnmLoadedView,
    AnmRenderManagerView, AnmVmLayerNodeView, AnmVmTimerView, AnmVmView, AsciiManagerView,
};
use crate::AnmVmId::AnmVmIdView;
use crate::Chain::{Chain, ChainElem};
use crate::EnemySoundQueue::EnemySoundQueueView;
use crate::FileSystem;
use crate::GameConfiguration::GameConfigurationView;
use crate::GameErrorContext::g_GameErrorContext;
use crate::GameStatisticsRankCount::CountGameStatisticsRankKind;
use crate::Gui::{
    g_GameRuntimeFlags, g_GuiView, GuiView,
};
use crate::InputPolling::{
    FrontEndGetControllerState, InputBindingSetPtr, InputKeyboardSnapshotView,
};
use crate::InputState::{g_FrontEndInput, FrontEndInputView};
use crate::Main::{g_MainSoundOwner, g_MainSupervisorView, MainSupervisorView};
use crate::ReplayManager::{
    g_ReplayCharacterNames, g_ReplayDifficulty, g_ReplayDifficultyNames, g_ReplayManager,
    ReplayDataHeader, ReplayManager,
};
use crate::ReplayTimingSource::g_ReplayTimingSource;
use crate::ResultMenu::{ResultMenuView, ResultMenuVmIdStorage};
use crate::ScriptViewerWorker::ScriptViewerWorkerView;
use crate::Startup::{g_FrontEndMusicCommentAnm, g_StartupFrontError, g_StartupWorker};
use crate::SupervisorModes::{g_MainModeTransitionCounter, g_ScriptViewerRouteDescriptor};
use crate::TransitionEffect::{
    g_GameStartupCounter, ResultGameManagerPointer, ResultGameManagerView,
};
use crate::VmIdInterrupt::EnemyMarkPendingInterrupt;

// ---------------------------------------------------------------------------
// Constants / enums (FrontEnd.hpp + FrontEnd.cpp anonymous namespace)
// ---------------------------------------------------------------------------

pub type FrontEndScreenView = i32;
pub const FRONT_END_SCREEN_INITIALIZE: i32 = 0;
pub const FRONT_END_SCREEN_MAIN_MENU: i32 = 1;
pub const FRONT_END_SCREEN_MAIN_MENU_RETURN: i32 = 2;
pub const FRONT_END_SCREEN_START_GAME: i32 = 3;
pub const FRONT_END_SCREEN_OPTIONS: i32 = 4;
pub const FRONT_END_SCREEN_KEY_CONFIG: i32 = 5;
pub const FRONT_END_SCREEN_DIFFICULTY: i32 = 6;
pub const FRONT_END_SCREEN_CHARACTER: i32 = 7;
pub const FRONT_END_SCREEN_SHOT_TYPE: i32 = 8;
pub const FRONT_END_SCREEN_STAGE: i32 = 9;
pub const FRONT_END_SCREEN_START_GAME_10: i32 = 10;
pub const FRONT_END_SCREEN_PRACTICE: i32 = 11;
pub const FRONT_END_SCREEN_REPLAY: i32 = 12;
pub const FRONT_END_SCREEN_START_GAME_13: i32 = 13;
pub const FRONT_END_SCREEN_MUSIC_ROOM: i32 = 14;
pub const FRONT_END_SCREEN_SCORE_ENTRY: i32 = 15;
pub const FRONT_END_SCREEN_REPLAY_SAVE: i32 = 16;

pub type FrontEndOptionsStateView = i32;
pub const FRONT_END_OPTIONS_INITIALIZE: i32 = 0;
pub const FRONT_END_OPTIONS_OPENING: i32 = 1;
pub const FRONT_END_OPTIONS_ACTIVE: i32 = 2;
pub const FRONT_END_OPTIONS_UNUSED: i32 = 3;
pub const FRONT_END_OPTIONS_CLOSING: i32 = 4;

pub type FrontEndKeyConfigStateView = i32;
pub const FRONT_END_KEY_CONFIG_INITIALIZE: i32 = 0;
pub const FRONT_END_KEY_CONFIG_OPENING: i32 = 1;
pub const FRONT_END_KEY_CONFIG_ACTIVE: i32 = 2;
pub const FRONT_END_KEY_CONFIG_UNUSED: i32 = 3;
pub const FRONT_END_KEY_CONFIG_CLOSING: i32 = 4;

pub type FrontEndSelectionStateView = i32;
pub const FRONT_END_SELECTION_INITIALIZE: i32 = 0;
pub const FRONT_END_SELECTION_OPENING: i32 = 1;
pub const FRONT_END_SELECTION_ACTIVE: i32 = 2;
pub const FRONT_END_SELECTION_CONFIRMED: i32 = 3;
pub const FRONT_END_SELECTION_CLOSING: i32 = 4;

pub type FrontEndReplayStateView = i32;
pub const FRONT_END_REPLAY_INITIALIZE: i32 = 0;
pub const FRONT_END_REPLAY_OPENING: i32 = 1;
pub const FRONT_END_REPLAY_SELECT_FILE: i32 = 2;
pub const FRONT_END_REPLAY_STARTING: i32 = 3;
pub const FRONT_END_REPLAY_SELECT_STAGE: i32 = 4;
pub const FRONT_END_REPLAY_CLOSING: i32 = 5;

pub type FrontEndReplaySaveStateView = i32;
pub const FRONT_END_REPLAY_SAVE_INITIALIZE: i32 = 0;
pub const FRONT_END_REPLAY_SAVE_OPENING: i32 = 1;
pub const FRONT_END_REPLAY_SAVE_SELECT_SLOT: i32 = 2;
pub const FRONT_END_REPLAY_SAVE_ENTER_NAME: i32 = 3;
pub const FRONT_END_REPLAY_SAVE_CLOSING: i32 = 4;

pub type FrontEndPracticeStateView = i32;
pub const FRONT_END_PRACTICE_INITIALIZE: i32 = 0;
pub const FRONT_END_PRACTICE_OPENING: i32 = 1;
pub const FRONT_END_PRACTICE_ACTIVE: i32 = 2;
pub const FRONT_END_PRACTICE_CLOSING: i32 = 3;

pub type FrontEndScoreEntryStateView = i32;
pub const FRONT_END_SCORE_ENTRY_INITIALIZE: i32 = 0;
pub const FRONT_END_SCORE_ENTRY_OPENING: i32 = 1;
pub const FRONT_END_SCORE_ENTRY_ACTIVE: i32 = 2;
pub const FRONT_END_SCORE_ENTRY_CLOSING: i32 = 3;

const FRONT_END_FLAG_DEMO_TRANSITION: u32 = 0x20;
const FRONT_END_DRAW_CALLBACK_UNLOCKED: u32 = 0x02;
const FRONT_END_ROOT_VM: usize = 1;
const FRONT_END_RENDER_LAYER: u32 = 15;
const FRONT_END_INPUT_UP: u16 = 0x10;
const FRONT_END_INPUT_DOWN: u16 = 0x20;
const FRONT_END_INPUT_LEFT: u16 = 0x40;
const FRONT_END_INPUT_RIGHT: u16 = 0x80;
const FRONT_END_INPUT_CANCEL: u16 = 0x0a;
const FRONT_END_INPUT_CONFIRM: u16 = 0x1001;
const FRONT_END_SOUND_PREVIEW: i32 = 4;
const FRONT_END_SOUND_SELECT: i32 = 10;
const FRONT_END_SOUND_CANCEL: i32 = 11;
const FRONT_END_SOUND_MOVE: i32 = 12;
const FRONT_END_SOUND_UNLOCK: i32 = 44;
const FRONT_END_PRACTICE_RECORD_COUNT: i32 = 110;
const FRONT_END_PRACTICE_ROWS_PER_PAGE: i32 = 10;
const FRONT_END_SCORE_ENTRY_ROWS: i32 = 10;
const FRONT_END_SCORE_ENTRY_NAME_LENGTH: i32 = 8;
const FRONT_END_SCORE_ENTRY_COLUMNS: i32 = 13;

pub type FrontEndKeyConfigBindingView = i32;
const FRONT_END_KEY_CONFIG_SHOT: usize = 0;
const FRONT_END_KEY_CONFIG_BOMB: usize = 1;
const FRONT_END_KEY_CONFIG_FOCUS: usize = 2;
const FRONT_END_KEY_CONFIG_MENU: usize = 3;
const FRONT_END_KEY_CONFIG_SKIP: usize = 4;
const FRONT_END_KEY_CONFIG_BINDING_COUNT: i32 = 5;
const FRONT_END_KEY_CONFIG_ROOT_VM: usize = 2;
const FRONT_END_CONTROLLER_BUTTON_COUNT: i32 = 31;

// ---------------------------------------------------------------------------
// Cursor views (FrontEnd.hpp)
// ---------------------------------------------------------------------------

#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct FrontEndCursorView {
    pub current: i32,
    pub previous: i32,
    pub count: i32,
    pub savedCurrent: [i32; 16],
    pub savedCount: [i32; 16],
    pub saveDepth: i32,
    pub disabledEntries: [i32; 16],
    pub wraps: i32,
    pub disabledEntryCount: i32,
}

impl FrontEndCursorView {
    pub const fn zeroed() -> Self {
        Self {
            current: 0,
            previous: 0,
            count: 0,
            savedCurrent: [0; 16],
            savedCount: [0; 16],
            saveDepth: 0,
            disabledEntries: [0; 16],
            wraps: 0,
            disabledEntryCount: 0,
        }
    }

    // FrontEnd.hpp: FrontEndCursorView::SetCurrent
    pub fn SetCurrent(&mut self, value: i32) -> i32 {
        unsafe { FrontEndCursorSetCurrent(value, self as *mut FrontEndCursorView) }
    }

    // FrontEnd.hpp: inline FrontEndCursorView::Select
    pub fn Select(&mut self, value: i32) {
        if self.count != 0 {
            self.current = if value >= self.count {
                self.count - 1
            } else {
                value
            };
        } else {
            self.current = value;
        }
    }

    // FrontEnd.hpp: inline FrontEndCursorView::DisableEntry
    pub fn DisableEntry(&mut self, value: i32) {
        let index = self.disabledEntryCount as usize;
        if self.disabledEntryCount >= 0 && index < self.disabledEntries.len() {
            self.disabledEntries[index] = value;
        }
        self.disabledEntryCount = self.disabledEntryCount.wrapping_add(1);
    }

    // FrontEnd.cpp: FrontEndCursorView::Push
    pub fn Push(&mut self) {
        let depth = self.saveDepth;
        if depth >= 0 && (depth as usize) < self.savedCurrent.len() {
            self.savedCurrent[depth as usize] = self.current;
            self.savedCount[depth as usize] = self.count;
        }
        self.saveDepth = self.saveDepth.wrapping_add(1);
        if self.saveDepth >= 16 {
            self.saveDepth = 15;
        }
        self.disabledEntryCount = 0;
    }

    // FrontEnd.cpp: FrontEndCursorView::Pop
    pub fn Pop(&mut self) {
        self.saveDepth = self.saveDepth.wrapping_sub(1);
        if self.saveDepth < 0 {
            self.saveDepth = 0;
        }
        let depth = self.saveDepth as usize;
        if depth < self.savedCurrent.len() {
            self.current = self.savedCurrent[depth];
            self.count = self.savedCount[depth];
        }
        self.disabledEntryCount = 0;
    }

    // FrontEnd.cpp: FrontEndCursorView::Move
    pub fn Move(&mut self, amount: i32) -> i32 {
        if self.count <= 0 {
            return self.current;
        }
        'try_again: loop {
            self.current = self.current.wrapping_add(amount);
            while self.current >= self.count {
                if self.wraps != 0 {
                    self.current = self.current.wrapping_sub(self.count);
                } else {
                    self.current = self.count - 1;
                }
            }
            while self.current < 0 {
                if self.wraps != 0 {
                    self.current = self.current.wrapping_add(self.count);
                } else {
                    self.current = 0;
                }
            }
            let mut i = 0;
            while i < self.disabledEntryCount {
                if i >= 0
                    && (i as usize) < self.disabledEntries.len()
                    && self.disabledEntries[i as usize] == self.current
                {
                    continue 'try_again;
                }
                i += 1;
            }
            return self.current;
        }
    }
}

// FrontEnd.hpp: ScriptViewerCursorView : FrontEndCursorView.
// Rust keeps the C++ name as a type alias (layout-identical) and adds a
// constructor helper on the shared struct.
pub type ScriptViewerCursorView = FrontEndCursorView;

impl FrontEndCursorView {
    // FrontEnd.hpp: ScriptViewerCursorView()
    pub const fn new_script_viewer() -> Self {
        Self {
            current: 0,
            previous: 0,
            count: 999,
            savedCurrent: [0; 16],
            savedCount: [0; 16],
            saveDepth: 0,
            disabledEntries: [0; 16],
            wraps: 1,
            disabledEntryCount: 0,
        }
    }
}

// FrontEnd.cpp: FrontEndCursorSetCurrent (target 0x0040AD20)
pub unsafe fn FrontEndCursorSetCurrent(value: i32, cursor: *mut FrontEndCursorView) -> i32 {
    if cursor.is_null() {
        return value;
    }
    let count = (*cursor).count;
    if count != 0 {
        if value >= count {
            // The original LEA/DEC publishes count-1 as a signed native DWORD
            // even when the source count is INT_MIN.
            let nextCountBits = (count as u32).wrapping_sub(1u32);
            let next = nextCountBits as i32;
            (*cursor).current = next;
            return next;
        }
        let chosen = if value < 0 { 0 } else { value };
        (*cursor).current = chosen;
        return chosen;
    }
    (*cursor).current = value;
    value
}

// FrontEnd.cpp: FrontEndInputView::IsRepeated (target 0x0040ACE0).
impl FrontEndInputView {
    pub fn IsRepeated(&self, mask: u16) -> i32 {
        if (self.pressed & mask) == 0 && (self.repeated & mask) == 0 {
            0
        } else {
            1
        }
    }
}

pub fn FrontEndInputIsRepeated(input: &FrontEndInputView, mask: u16) -> i32 {
    input.IsRepeated(mask)
}

// Helper: cursor method shims for the layout-compatible cursor carried inside
// ResultMenuView (ResultMenu.rs reuses SptTest::ScriptViewerCursorView).
#[inline]
unsafe fn cursor_move(cursor: *mut c_void, amount: i32) -> i32 {
    (*(cursor as *mut FrontEndCursorView)).Move(amount)
}
#[inline]
unsafe fn cursor_select(cursor: *mut c_void, value: i32) {
    (*(cursor as *mut FrontEndCursorView)).Select(value)
}
#[inline]
unsafe fn cursor_push(cursor: *mut c_void) {
    (*(cursor as *mut FrontEndCursorView)).Push()
}
#[inline]
unsafe fn cursor_pop(cursor: *mut c_void) {
    (*(cursor as *mut FrontEndCursorView)).Pop()
}
#[inline]
unsafe fn cursor_disable_entry(cursor: *mut c_void, value: i32) {
    (*(cursor as *mut FrontEndCursorView)).DisableEntry(value)
}

// ---------------------------------------------------------------------------
// FrontEnd.hpp types
// ---------------------------------------------------------------------------

#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct FrontEndTransitionOwnerView {
    pub unknown000: i32,
    pub flags004: u32,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct FrontEndControllerMappingView {
    pub shotButton: i16,
    pub bombButton: i16,
    pub focusButton: i16,
    pub menuButton: i16,
    pub upButton: i16,
    pub downButton: i16,
    pub leftButton: i16,
    pub rightButton: i16,
    pub skipButton: i16,
}

// FrontEnd.hpp: FrontEndVmIdStorageView.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct FrontEndVmIdStorageView {
    pub value: i32,
}

impl FrontEndVmIdStorageView {
    pub const fn new() -> Self {
        Self { value: 0 }
    }

    pub fn set_id(&mut self, id: AnmVmIdView) {
        self.value = id.value;
    }

    pub fn as_id(&self) -> AnmVmIdView {
        AnmVmIdView::from_value(self.value)
    }

    // FrontEnd.cpp: FrontEndVmIdStorageView::FindChild
    pub fn FindChild(&mut self, scriptIndex: i32) -> AnmVmIdView {
        let mut id = AnmVmIdView::from_value(self.value);
        let result = unsafe { find_animation_child(&mut id, scriptIndex) };
        self.value = id.value;
        result
    }

    // FrontEnd.hpp: inline FrontEndVmIdStorageView::SetInterrupt
    pub fn SetInterrupt(&self, interrupt: i16) {
        AnmVmIdView::from_value(self.value).SetInterrupt(interrupt);
    }

    // FrontEnd.hpp: inline FrontEndVmIdStorageView::GetVm
    pub fn GetVm(&mut self) -> *mut AnmVmView {
        let mut id = AnmVmIdView::from_value(self.value);
        let vm = id.GetVm();
        self.value = id.value;
        vm
    }
}

// FrontEnd.hpp: FrontEndControllerView.
#[repr(C)]
pub struct FrontEndControllerView {
    pub flags: u32,
    pub unknown008: u32,
    pub updateTask: *mut ChainElem,
    pub drawTask: *mut ChainElem,
    pub frontAnm: *mut AnmLoadedView,
    pub titleAnm: *mut AnmLoadedView,
    pub screen: i32,
    pub screenState: i32,
    pub cursor: FrontEndCursorView,
    pub practiceDifficultyCursor: FrontEndCursorView,
    pub practicePageCursor: FrontEndCursorView,
    pub practiceDisplayedEntries: i32,
    pub stateTimer: AnmVmTimerView,
    pub vmIds: [FrontEndVmIdStorageView; 0xad],
    pub unknown578: [u8; 0x058],
    pub difficultyAuxVmId: FrontEndVmIdStorageView,
    pub practiceRowVmIds: [FrontEndVmIdStorageView; 10],
    pub unknown5FC: [u8; 0x18],
    pub musicRowVmIds: [FrontEndVmIdStorageView; 20],
    pub musicCommentVmIds: [FrontEndVmIdStorageView; 8],
    pub titleAuxVmId: FrontEndVmIdStorageView,
    pub musicTrackCount: i32,
    pub musicCommentLine: i32,
    pub musicSelectedTrack: i32,
    pub musicWarning: i32,
    pub musicPaths: [[u8; 0x40]; 32],
    pub musicTitles: [[u8; 0x42]; 32],
    pub musicComments: [[[u8; 0x42]; 8]; 32],
    pub musicListOffset: i32,
    pub scoreEntryName: [u8; 9],
    pub unknown58E5: [u8; 3],
    pub scoreEntryNameCursor: i32,
    pub scoreEntryUnavailable: i32,
    pub savedDifficulty: i32,
    pub scoreEntryKeyboardCursor: FrontEndCursorView,
    pub keyConfigBindings: [i16; 5],
    pub unknown59D6: [u8; 2],
    pub replayListOffset: i32,
    pub selectedReplay: i32,
    pub selectedReplayStage: i32,
    pub replayFiles: [*mut ReplayManager; 50],
    pub musicText: *mut u8,
    pub worker: ScriptViewerWorkerView,
}

// ---------------------------------------------------------------------------
// Local C++ structs declared in FrontEnd.cpp
// ---------------------------------------------------------------------------

#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct FrontEndStageScoreRecordView {
    pub score: i32,
    pub unknown004: u8,
    pub available: u8,
    pub unknown006: [u8; 2],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FrontEndScoreRecordView {
    pub score: i32,
    pub stageNameIndex: i8,
    pub scoreSuffix: i8,
    pub name: [u8; 10],
    pub timestamp: i32,
    pub slowdownRate: f32,
}

impl Default for FrontEndScoreRecordView {
    fn default() -> Self {
        Self {
            score: 0,
            stageNameIndex: 0,
            scoreSuffix: 0,
            name: [0; 10],
            timestamp: 0,
            slowdownRate: 0.0,
        }
    }
}

#[repr(C)]
pub struct FrontEndScoreTableView {
    pub unknown000: [u8; 0x10],
    pub records: [[FrontEndScoreRecordView; 10]; 5],
}

#[repr(C)]
pub struct ScoreEntryShotView {
    pub prefix: [u8; 8],
    pub scores: FrontEndScoreTableView,
    pub sessionStarts: i32,
    pub activeFrames: i32,
    pub difficultyClears: [i32; 5],
    pub remaining: [u8; 0x437c - 0x4e4],
}

#[repr(C)]
pub struct FrontEndPracticeShotView {
    pub unknown000: [u8; 0x4e4],
    pub stages: [[FrontEndStageScoreRecordView; 6]; 5],
    pub remaining: [u8; 0x437c - 0x4e4 - 5 * 6 * 8],
}

#[repr(C)]
pub struct ScoreEntryProfileView {
    pub shots: [[ScoreEntryShotView; 3]; 2],
    pub remaining: [u8; 0x1d878 - 6 * 0x437c],
    pub lastName: [u8; 9],
}

// ---------------------------------------------------------------------------
// ProductData / extern globals
// ---------------------------------------------------------------------------

pub static mut g_FrontEndControllerView: *mut FrontEndControllerView = null_mut();

pub use crate::Gui::g_GameRuntimeFlags as g_FrontEndFlags;
pub static mut g_FrontEndDemoFrames: i32 = 0;
pub static mut g_FrontEndDemoIndex: i32 = 0;
pub static g_FrontEndDemoPaths: [&[u8]; 4] = [
    b"demo/demo1.rpy",
    b"demo/demo2.rpy",
    b"demo/demo3.rpy",
    b"demo/demo0.rpy",
];
// 0x477710: g_FrontEndDemoPath and g_GameDefaultReplayPath are aliases in
// ProductData.asm; GameManager.rs re-exports this buffer under the second name.
pub static mut g_FrontEndDemoPath: [u8; 0x100] = [0; 0x100];
// 0x474788: g_FrontEndStageRecords is an alias of g_ScriptViewerRouteDescriptor
// (records 0..7 are stage00..stage07, slot 8 is the score-entry slot).
pub use crate::SupervisorModes::g_ScriptViewerRouteDescriptor as g_FrontEndStageRecords;
// 0x477848: g_FrontEndSelectedStageRecord and g_FrontEndScoreFormatTable share
// the same pointer slot as g_GameStageUpdate / g_ScriptViewerStageRoute.
pub use crate::Gui::g_ScriptViewerStageRoute as g_FrontEndSelectedStageRecord;
// 0x474C7C: crate::GameScoreState::g_GameScoreState.selectedStage aliases g_GameStartupMode /
// crate::GameScoreState::g_GameScoreState.selectedStage / crate::GameScoreState::g_GameScoreState.selectedStage in ProductData.asm.
pub static mut g_FrontEndSelectedStageMirror: i32 = 0;
pub static mut g_FrontEndStageCursor: i32 = 0;
pub static mut g_FrontEndStageShortcut: i32 = 0;
pub static mut g_FrontEndSavedDifficulty: i32 = 0;
pub static mut g_FrontEndSupervisorFlags: u32 = 0;
pub static mut g_FrontEndNextGameMode: i32 = 0;
pub static mut g_FrontEndProfileData: *mut u8 = null_mut();
pub static g_FrontEndStageNames: [&[u8]; 10] = [
    b"test   ",
    b"Stage 1",
    b"Stage 2",
    b"Stage 3",
    b"Stage 4",
    b"Stage 5",
    b"Stage 6",
    b"Extra  ",
    b"Clear  ",
    b"ExClear",
];
pub static mut g_FrontEndKeyboardState: [u8; 256] = [0; 256];
pub static mut g_FrontEndStageKeyboardState: [u8; 256] = [0; 256];
pub static mut g_FrontEndPreviousKeyboardState: [u8; 256] = [0; 256];
pub static mut g_FrontEndKeyboardTransitions: [u8; 256] = [0; 256];
pub static mut g_FrontEndPracticeSecretIdleFrames: i32 = 0;
pub static mut g_FrontEndPracticeSecretProgress: i32 = 0;
pub static g_FrontEndPracticeSecretKeys: [u32; 22] = [
    0x17, 0x20, 0x18, 0x31, 0x14, 0x20, 0x13, 0x17, 0x31, 0x25, 0x30, 0x12, 0x12, 0x13, 0x14,
    0x18, 0x12, 0x31, 0x20, 0x17, 0x31, 0x22,
];
// "No.%3d " + 24 fullwidth '?' (CP932 0x81 0x48) + " %4d/%4d\0"
pub static g_FrontEndPracticeUnavailableFormat: [u8; 64] = [
    0x4e, 0x6f, 0x2e, 0x25, 0x33, 0x64, 0x20, 0x81, 0x48, 0x81, 0x48, 0x81, 0x48, 0x81, 0x48,
    0x81, 0x48, 0x81, 0x48, 0x81, 0x48, 0x81, 0x48, 0x81, 0x48, 0x81, 0x48, 0x81, 0x48, 0x81,
    0x48, 0x81, 0x48, 0x81, 0x48, 0x81, 0x48, 0x81, 0x48, 0x81, 0x48, 0x81, 0x48, 0x81, 0x48,
    0x81, 0x48, 0x81, 0x48, 0x81, 0x48, 0x81, 0x48, 0x81, 0x48, 0x20, 0x25, 0x34, 0x64, 0x2f,
    0x25, 0x34, 0x64, 0x00,
];
pub static g_FrontEndScoreEntryAlphabet: &[u8] = &[
    0x41, 0x42, 0x43, 0x44, 0x45, 0x46, 0x47, 0x48, 0x49, 0x4a, 0x4b, 0x4c, 0x4d, 0x4e, 0x4f,
    0x50, 0x51, 0x52, 0x53, 0x54, 0x55, 0x56, 0x57, 0x58, 0x59, 0x5a, 0x61, 0x62, 0x63, 0x64,
    0x65, 0x66, 0x67, 0x68, 0x69, 0x6a, 0x6b, 0x6c, 0x6d, 0x6e, 0x6f, 0x70, 0x71, 0x72, 0x73,
    0x74, 0x75, 0x76, 0x77, 0x78, 0x79, 0x7a, 0x30, 0x31, 0x32, 0x33, 0x34, 0x35, 0x36, 0x37,
    0x38, 0x39, 0x2b, 0x2d, 0x3d, 0x2e, 0x2c, 0x21, 0x3f, 0x40, 0x3a, 0x3b, 0x5b, 0x5d, 0x28,
    0x29, 0x5f, 0x2f, 0x7b, 0x7d, 0x7c, 0x7e, 0x5e, 0x23, 0x24, 0x25, 0x26, 0x2a, 0x20, 0x20,
    0x20,
];
// 0x477848: same pointer slot as g_GameStageUpdate / g_FrontEndSelectedStageRecord.
pub use crate::Gui::g_ScriptViewerStageRoute as g_FrontEndScoreFormatTable;
// ProductData.asm: record 7 is labelled g_FrontEndDefaultScoreFormatTable and
// record 8 holds the g_FrontEndScoreEntryFormatTable address.
// (FRONT_END_DEFAULT_SCORE_FORMAT_RECORD / FRONT_END_SCORE_ENTRY_FORMAT_RECORD
// live in GameStageDescriptor.rs.)
pub static mut g_FrontEndReplayCursor: i32 = 0;
pub static mut g_FrontEndSoundBgmVolume: i32 = 0;
pub static mut g_FrontEndSoundSfxVolume: i32 = 0;
pub static mut g_FrontEndSoundBgmAttenuation: i32 = 0;

pub static g_MusicLockedTitleFormat: &[u8] = &[
    0x4e, 0x6f, 0x2e, 0x25, 0x64, 0x20, 0x20, 0x81, 0x48, 0x81, 0x48, 0x81, 0x48, 0x81, 0x48,
    0x81, 0x48, 0x81, 0x48, 0x81, 0x48, 0x81, 0x48, 0x81, 0x48, 0x81, 0x48, 0x81, 0x48,
];

pub static g_MusicWarningLines: [&[u8]; 8] = [
    &[0x81, 0x40],
    &[
        0x81, 0x40, 0x81, 0x40, 0x81, 0x96, 0x81, 0x96, 0x91, 0x49, 0x91, 0xf0, 0x82, 0xb5, 0x82,
        0xbd, 0x8b, 0xc8, 0x82, 0xcd, 0x82, 0xdc, 0x82, 0xbe, 0x83, 0x51, 0x81, 0x5b, 0x83, 0x80,
        0x92, 0x86, 0x82, 0xc5, 0x8d, 0xc4, 0x90, 0xb6, 0x82, 0xb3, 0x82, 0xea, 0x82, 0xc4, 0x82,
        0xa2, 0x82, 0xdc, 0x82, 0xb9, 0x82, 0xf1, 0x81, 0x96, 0x81, 0x96,
    ],
    &[0x20],
    &[
        0x81, 0x40, 0x81, 0x40, 0x81, 0x40, 0x81, 0x40, 0x8b, 0xc8, 0x82, 0xcc, 0x83, 0x52, 0x83,
        0x81, 0x83, 0x93, 0x83, 0x67, 0x82, 0xaa, 0x83, 0x6c, 0x83, 0x5e, 0x83, 0x6f, 0x83, 0x8c,
        0x82, 0xc9, 0x82, 0xc8, 0x82, 0xe9, 0x8b, 0xb0, 0x82, 0xea, 0x82, 0xaa, 0x82, 0xa0, 0x82,
        0xe8, 0x82, 0xdc, 0x82, 0xb7, 0x81, 0x42,
    ],
    &[
        0x81, 0x40, 0x81, 0x40, 0x81, 0x40, 0x81, 0x40, 0x81, 0x40, 0x81, 0x40, 0x81, 0x40, 0x81,
        0x40, 0x81, 0x40, 0x82, 0xbb, 0x82, 0xea, 0x82, 0xc5, 0x82, 0xe0, 0x8d, 0xc4, 0x90, 0xb6,
        0x82, 0xb5, 0x82, 0xdc, 0x82, 0xb7, 0x82, 0xa9, 0x81, 0x48,
    ],
    &[0x81, 0x40],
    &[
        0x81, 0x40, 0x81, 0x40, 0x81, 0x40, 0x8d, 0xc4, 0x90, 0xb6, 0x82, 0xb5, 0x82, 0xbd, 0x82,
        0xa2, 0x95, 0xfb, 0x82, 0xcd, 0x82, 0xe0, 0x82, 0xa4, 0x88, 0xea, 0x93, 0x78, 0x8c, 0x88,
        0x92, 0xe8, 0x83, 0x7b, 0x83, 0x5e, 0x83, 0x93, 0x82, 0xf0, 0x89, 0x9f, 0x82, 0xb5, 0x82,
        0xc4, 0x82, 0xad, 0x82, 0xbe, 0x82, 0xb3, 0x82, 0xa2,
    ],
    &[
        0x81, 0x40, 0x81, 0x40, 0x81, 0x40, 0x8d, 0xc4, 0x90, 0xb6, 0x82, 0xb5, 0x82, 0xbd, 0x82,
        0xad, 0x82, 0xc8, 0x82, 0xa2, 0x95, 0xfb, 0x82, 0xcd, 0x81, 0x41, 0x83, 0x4a, 0x81, 0x5b,
        0x83, 0x5c, 0x83, 0x8b, 0x82, 0xf0, 0x88, 0xda, 0x93, 0xae, 0x82, 0xb5, 0x82, 0xc4, 0x82,
        0xad, 0x82, 0xbe, 0x82, 0xb3, 0x82, 0xa2,
    ],
];

pub static g_ReplayCompletionNames: [&[u8]; 10] = [
    b"tst", b"St1", b"St2", b"St3", b"St4", b"St5", b"St6", b"Ex ", b"All", b"ExA",
];
pub static g_ResultDifficultyShortNames: [&[u8]; 5] = [b"E", b"N", b"H", b"L", b"X"];

// Extra storage for the two demo fields that live past GameStartupStateView's
// ported extent (+0x64/+0x68 on the native target).
static mut g_FrontEndDemoIdleFrames: i32 = 0;
static mut g_FrontEndDemoNextDemo: i32 = 0;

// Owned allocation length for the musiccmt.txt buffer referenced by musicText.
static mut g_FrontEndMusicTextLength: i32 = 0;
static mut g_FrontEndMusicTextCapacity: usize = 0;

// Null-safe fallback for the profile blob (normally published by ScriptViewer).
static mut g_FrontEndProfileFallback: [u8; 0x1d900] = [0; 0x1d900];

unsafe fn front_end_profile_ptr() -> *mut u8 {
    if g_FrontEndProfileData.is_null() {
        addr_of_mut!(g_FrontEndProfileFallback) as *mut u8
    } else {
        g_FrontEndProfileData
    }
}

unsafe fn front_end_sound_owner() -> *mut EnemySoundQueueView {
    addr_of_mut!(g_MainSoundOwner) as *mut EnemySoundQueueView
}

// Target 41F60?/FrontEndPlaySound: retail inlines every front-end sound cue as
// a direct queue call on g_MainSoundOwner.
pub unsafe fn FrontEndPlaySound(soundId: i32) {
    let owner = front_end_sound_owner();
    if !owner.is_null() {
        (*owner).QueueSoundSample(soundId, 0);
    }
}

// Sound.cpp: FrontEndQueueSoundCommand queues the command on g_MainSoundOwner.
pub unsafe fn FrontEndQueueSoundCommand(command: &str, parameter0: i32, parameter1: i32) {
    crate::Sound::FrontEndQueueSoundCommand(command, parameter0, parameter1);
}

// ---------------------------------------------------------------------------
// Small formatting / byte-string helpers (CP932-preserving)
// ---------------------------------------------------------------------------

unsafe fn cstr_len(ptr: *const u8) -> usize {
    let mut len = 0usize;
    while *ptr.add(len) != 0 {
        len += 1;
    }
    len
}

unsafe fn cstr_bytes<'a>(ptr: *const u8) -> &'a [u8] {
    let len = cstr_len(ptr);
    core::slice::from_raw_parts(ptr, len)
}

unsafe fn cstr_copy(dst: *mut u8, src: *const u8) {
    let mut i = 0usize;
    loop {
        let byte = *src.add(i);
        *dst.add(i) = byte;
        if byte == 0 {
            break;
        }
        i += 1;
    }
}

unsafe fn cstr_vec_ptr(ptr: *const u8) -> Vec<u8> {
    let mut out = Vec::new();
    let mut i = 0usize;
    loop {
        let byte = *ptr.add(i);
        if byte == 0 {
            break;
        }
        out.push(byte);
        i += 1;
    }
    out
}

unsafe fn append_cstr_ptr(out: &mut Vec<u8>, ptr: *const u8, maxLen: usize) {
    let mut i = 0usize;
    while i < maxLen {
        let byte = *ptr.add(i);
        if byte == 0 {
            break;
        }
        out.push(byte);
        i += 1;
    }
}

unsafe fn cstr_copy_bytes(dst: *mut u8, src: &[u8]) {
    let mut i = 0usize;
    while i < src.len() {
        *dst.add(i) = src[i];
        i += 1;
    }
    *dst.add(i) = 0;
}

unsafe fn fixed_copy(dst: &mut [u8], src: &[u8]) {
    let n = src.len().min(dst.len());
    dst[..n].copy_from_slice(&src[..n]);
    dst[n..].fill(0);
}

unsafe fn add_format_text_bytes(ascii: *mut AsciiManagerView, position: *mut AnmFloat3View, bytes: &[u8]) {
    if ascii.is_null() {
        return;
    }
    let a = &mut *ascii;
    if a.numStrings >= 256 {
        return;
    }
    let index = a.numStrings as usize;
    a.numStrings += 1;
    let next = &mut a.strings[index];
    next.text.fill(0);
    let n = bytes.len().min(63);
    next.text[..n].copy_from_slice(&bytes[..n]);
    next.position = if position.is_null() {
        AnmFloat3View::new()
    } else {
        *position
    };
    next.color = a.color;
    next.scaleX = a.scaleX;
    next.scaleY = a.scaleY;
    next.viewportIndex = a.viewportIndex;
    next.smallFont = 0;
    next.drawShadow = a.drawShadow;
}

unsafe fn draw_text_left_bytes(manager: &mut AnmRenderManagerView, vm: *mut AnmVmView, color: u32, bytes: &[u8]) {
    if vm.is_null() {
        return;
    }
    let sprite = (*vm).loadedSprite;
    if sprite.is_null() {
        return;
    }
    let textGlyphWidth = (*vm).glyphWidth as i32;
    let mut text = bytes.to_vec();
    text.push(0);
    manager.DrawTextInner(
        (*sprite).texture,
        sprite,
        0,
        textGlyphWidth,
        color,
        text.as_ptr(),
        (((*vm).textFlags360 >> 1) & 1) as i32,
    );
    (*vm).flags35C |= 1u32;
}

unsafe fn draw_text_centered_bytes(manager: &mut AnmRenderManagerView, vm: *mut AnmVmView, color: u32, bytes: &[u8]) {
    if vm.is_null() {
        return;
    }
    let sprite = (*vm).loadedSprite;
    if sprite.is_null() {
        return;
    }
    let textGlyphWidth = if (*vm).glyphWidth <= 0 {
        17
    } else {
        (*vm).glyphWidth as i32
    };
    let len = bytes.len() as i32;
    let textX = ((*sprite).width as i32) / 2 - (len * (textGlyphWidth - 1)) / 4;
    let mut text = bytes.to_vec();
    text.push(0);
    manager.DrawTextInner(
        (*sprite).texture,
        sprite,
        textX,
        textGlyphWidth,
        color,
        text.as_ptr(),
        (((*vm).textFlags360 >> 1) & 1) as i32,
    );
    (*vm).flags35C |= 1u32;
}

#[inline]
fn push_dec(out: &mut Vec<u8>, value: i32) {
    out.extend_from_slice(format!("{}", value).as_bytes());
}

fn pad_left(out: &mut Vec<u8>, value: i32, width: usize, zero: bool) {
    let text = format!("{}", value);
    if text.len() >= width {
        out.extend_from_slice(text.as_bytes());
        return;
    }
    let pad = width - text.len();
    if zero {
        out.extend_from_slice(b"0".repeat(pad).as_slice());
    } else {
        out.extend_from_slice(b" ".repeat(pad).as_slice());
    }
    out.extend_from_slice(text.as_bytes());
}

fn format_signed_width(out: &mut Vec<u8>, value: i64, width: usize, zero: bool) {
    let text = format!("{}", value);
    if text.len() >= width {
        out.extend_from_slice(text.as_bytes());
        return;
    }
    let pad = width - text.len();
    if zero {
        // C++ %0Nd prints the sign before the zero padding.
        if text.starts_with('-') {
            out.push(b'-');
            out.extend_from_slice(b"0".repeat(pad).as_slice());
            out.extend_from_slice(&text.as_bytes()[1..]);
            return;
        }
        out.extend_from_slice(b"0".repeat(pad).as_slice());
    } else {
        out.extend_from_slice(b" ".repeat(pad).as_slice());
    }
    out.extend_from_slice(text.as_bytes());
}

// Local UTC calendar conversion matching ReplayManager.rs's replay_localtime.
struct FrontEndLocalTime {
    tm_year: i32,
    tm_mon: i32,
    tm_mday: i32,
    tm_hour: i32,
    tm_min: i32,
}

fn front_end_localtime(timestamp: i32) -> FrontEndLocalTime {
    let totalSeconds = timestamp as i64;
    let days = totalSeconds.div_euclid(86400);
    let secondsOfDay = totalSeconds.rem_euclid(86400);
    let tm_hour = (secondsOfDay / 3600) as i32;
    let tm_min = ((secondsOfDay % 3600) / 60) as i32;
    let z = days + 719468;
    let era = if z >= 0 { z } else { z - 146096 } / 146097;
    let doe = z - era * 146097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = if m <= 2 { y + 1 } else { y };
    FrontEndLocalTime {
        tm_year: (year - 1900) as i32,
        tm_mon: (m - 1) as i32,
        tm_mday: d as i32,
        tm_hour,
        tm_min,
    }
}

fn front_end_time() -> i32 {
    (crate::Platform::now_ms() / 1000.0) as i32
}

// Stub for _chdir: the web VFS is flat, so directory changes are no-ops.
unsafe fn _chdir(_path: &str) -> i32 {
    0
}

// ProductData.asm aliases g_ReplayDifficulty (0x474C74) with
// g_GameScoreState.history.selection.difficulty, g_GuiDifficulty,
// g_GameStartingStage and g_EnemyDifficulty. Keep the Rust owners in sync.
unsafe fn set_front_end_difficulty(value: i32) {
    g_ReplayDifficulty = value;
}

// ---------------------------------------------------------------------------
// Demo-state overlay helpers (FrontEndDemoStateView over g_GameStartupState)
// ---------------------------------------------------------------------------

// FrontEndDemoStateView overlays g_GameStartupState, whose leading 0x5c bytes
// are the shared GameScoreStateView (g_GameScoreState in ProductData.asm).
// GameScoreState.rs keeps the two structs as separate Rust statics, so the
// score fields below go through g_GameScoreState; only runtimeFlags (offset
// 0x60) lives in g_GameStartupState.
unsafe fn demo_character() -> i32 {
    crate::GameScoreState::g_GameScoreState
        .history
        .statisticsGroupA
}
unsafe fn demo_set_character(value: i32) {
    crate::GameScoreState::g_GameScoreState
        .history
        .statisticsGroupA = value;
}
unsafe fn demo_shot_type() -> i32 {
    crate::GameScoreState::g_GameScoreState
        .history
        .statisticsGroupB
}
unsafe fn demo_set_shot_type(value: i32) {
    crate::GameScoreState::g_GameScoreState
        .history
        .statisticsGroupB = value;
}
unsafe fn demo_difficulty() -> i32 {
    crate::ReplayManager::g_ReplayDifficulty
}
unsafe fn demo_set_difficulty(value: i32) {
    crate::ReplayManager::g_ReplayDifficulty = value;
}
unsafe fn demo_saved_difficulty() -> i32 {
    let ptr = addr_of!(
        crate::GameScoreState::g_GameScoreState
            .history
            .selection
            .unknown038
    ) as *const i32;
    core::ptr::read_unaligned(ptr)
}
unsafe fn demo_set_saved_difficulty(value: i32) {
    let ptr = addr_of_mut!(
        crate::GameScoreState::g_GameScoreState
            .history
            .selection
            .unknown038
    ) as *mut i32;
    core::ptr::write_unaligned(ptr, value);
}
unsafe fn demo_selected_stage() -> i32 {
    crate::GameScoreState::g_GameScoreState.selectedStage
}
unsafe fn demo_set_selected_stage(value: i32) {
    crate::GameScoreState::g_GameScoreState.selectedStage = value;
}
unsafe fn demo_initial_stage() -> i32 {
    crate::FrontEnd::g_FrontEndSelectedStageMirror
}
unsafe fn demo_set_initial_stage(value: i32) {
    crate::FrontEnd::g_FrontEndSelectedStageMirror = value;
}
unsafe fn demo_flags() -> u32 {
    g_GameRuntimeFlags
}
unsafe fn demo_set_flags(value: u32) {
    g_GameRuntimeFlags = value;
}

// ---------------------------------------------------------------------------
// VM helpers
// ---------------------------------------------------------------------------

unsafe fn resolve_vm(id: &mut FrontEndVmIdStorageView) -> *mut AnmVmView {
    let manager = g_AnmRenderManagerView;
    if manager.is_null() {
        id.value = 0;
        return null_mut();
    }
    let vm = (*manager).FindVm(AnmVmIdView::from_value(id.value));
    if vm.is_null() {
        id.value = 0;
    }
    vm
}

unsafe fn find_child_vm_id(parent_id: *mut FrontEndVmIdStorageView, scriptIndex: i16) -> i32 {
    let parent = resolve_vm(&mut *parent_id);
    if parent.is_null() {
        return 0;
    }
    let mut node = &mut (*parent).layerNode as *mut AnmVmLayerNodeView;
    while !node.is_null() {
        let vm = (*node).owner as *mut AnmVmView;
        if !vm.is_null() && (*vm).scriptIndex == scriptIndex {
            return (*vm).id;
        }
        node = (*node).next;
    }
    0
}

unsafe fn interrupt_child_vm(controller: *mut FrontEndControllerView, rootIndex: usize, scriptIndex: i16, interrupt: i16) {
    let id = find_child_vm_id(&mut (*controller).vmIds[rootIndex], scriptIndex);
    let manager = g_AnmRenderManagerView;
    if !manager.is_null() {
        (*manager).SetVmPendingInterrupt(AnmVmIdView::from_value(id), interrupt);
    }
}

unsafe fn disable_vm_tree(id: i32) {
    let manager = g_AnmRenderManagerView;
    if manager.is_null() {
        return;
    }
    let vm = (*manager).FindVm(AnmVmIdView::from_value(id));
    if vm.is_null() {
        return;
    }
    (*vm).set_drawEnabled(0);
    if !(*vm).layerNode.previous.is_null() {
        return;
    }
    let mut node = (*vm).layerNode.next;
    while !node.is_null() {
        let child = (*node).owner as *mut AnmVmView;
        if !child.is_null() {
            (*child).set_drawEnabled(0);
        }
        node = (*node).next;
    }
}

unsafe fn disable_child_vm_tree(controller: *mut FrontEndControllerView, rootIndex: usize, scriptIndex: i16) {
    let id = find_child_vm_id(&mut (*controller).vmIds[rootIndex], scriptIndex);
    disable_vm_tree(id);
}

unsafe fn find_animation_child(id: &mut AnmVmIdView, scriptIndex: i32) -> AnmVmIdView {
    let manager = g_AnmRenderManagerView;
    if manager.is_null() {
        id.value = 0;
        return AnmVmIdView::new();
    }
    let vm = (*manager).FindVm(*id);
    if vm.is_null() {
        id.value = 0;
        return AnmVmIdView::new();
    }
    let mut node = &mut (*vm).layerNode as *mut AnmVmLayerNodeView;
    while !node.is_null() {
        let entry = (*node).owner as *mut AnmVmView;
        if !entry.is_null() && (*entry).scriptIndex == scriptIndex as i16 {
            return AnmVmIdView::from_value((*entry).id);
        }
        node = (*node).next;
    }
    AnmVmIdView::from_value(0)
}

unsafe fn front_end_set_sprite(vm: *mut AnmVmView, spriteIndex: i32) {
    if vm.is_null() {
        return;
    }
    let anm = (*vm).anmFile;
    if !anm.is_null() {
        (*anm).SetSprite(vm, spriteIndex);
    }
}

unsafe fn interrupt_vm_now(controller: *mut FrontEndControllerView, index: usize, interrupt: i16) {
    let manager = g_AnmRenderManagerView;
    if manager.is_null() {
        return;
    }
    let id = (*controller).vmIds[index].value;
    (*manager).SetVmPendingInterruptAndExecute(AnmVmIdView::from_value(id), interrupt);
}

unsafe fn interrupt_vm(controller: *mut FrontEndControllerView, index: usize, interrupt: i16) {
    (*controller).vmIds[index].SetInterrupt(interrupt);
}

unsafe fn interrupt_vm_id(id: i32, interrupt: i16) {
    let manager = g_AnmRenderManagerView;
    if !manager.is_null() {
        (*manager).SetVmPendingInterrupt(AnmVmIdView::from_value(id), interrupt);
    }
}

unsafe fn input_repeated(mask: u16) -> i32 {
    FrontEndInputIsRepeated(&g_FrontEndInput, mask)
}

unsafe fn find_child_vm(controller: *mut FrontEndControllerView, scriptIndex: i16) -> *mut AnmVmView {
    let id = find_child_vm_id(&mut (*controller).vmIds[FRONT_END_ROOT_VM], scriptIndex);
    let manager = g_AnmRenderManagerView;
    if manager.is_null() {
        return null_mut();
    }
    (*manager).FindVm(AnmVmIdView::from_value(id))
}

unsafe fn set_child_sprite(controller: *mut FrontEndControllerView, scriptIndex: i16, spriteIndex: i32) {
    let vm = find_child_vm(controller, scriptIndex);
    if !vm.is_null() {
        front_end_set_sprite(vm, spriteIndex);
    }
}

unsafe fn reset_state_timer(controller: *mut FrontEndControllerView) {
    (*controller).stateTimer.SetCurrent(0);
}

unsafe fn set_screen(controller: *mut FrontEndControllerView, screen: i32) {
    (*controller).screen = screen;
    (*controller).screenState = 0;
    reset_state_timer(controller);
}

unsafe fn set_screen_state(controller: *mut FrontEndControllerView, state: i32) {
    (*controller).screenState = state;
    reset_state_timer(controller);
}

unsafe fn read_replay_menu_pressed_input() -> u32 {
    // Confirm and cancel share the four-byte sample beginning at pressed.
    let base = addr_of!(g_FrontEndInput) as *const u8;
    let ptr = base.add(core::mem::offset_of!(FrontEndInputView, pressed));
    core::ptr::read_unaligned(ptr as *const u32)
}

// Options helpers (FrontEndOptionsApplicationView overlays supervisor+sound;
// the Rust supervisor stores the sound queue separately in g_MainSoundOwner).
unsafe fn get_options_configuration() -> *mut GameConfigurationView {
    addr_of_mut!(g_MainSupervisorView.configuration)
}

unsafe fn queue_options_sound(soundId: i32) {
    FrontEndPlaySound(soundId);
}

unsafe fn run_options_cursor(controller: *mut FrontEndControllerView) {
    let manager = g_AnmRenderManagerView;
    if manager.is_null() {
        return;
    }
    let id = (*controller).vmIds[FRONT_END_ROOT_VM].value;
    (*manager).SetVmPendingInterruptAndExecute(AnmVmIdView::from_value(id), 3);
}

unsafe fn find_options_child_id(
    controller: *mut FrontEndControllerView,
    manager: *mut AnmRenderManagerView,
    scriptIndex: i16,
) -> AnmVmIdView {
    if manager.is_null() {
        return AnmVmIdView::new();
    }
    let parentId = &mut (*controller).vmIds[FRONT_END_ROOT_VM];
    let parent = (*manager).FindVm(AnmVmIdView::from_value(parentId.value));
    if parent.is_null() {
        parentId.value = 0;
        return AnmVmIdView::new();
    }
    let mut node = &mut (*parent).layerNode as *mut AnmVmLayerNodeView;
    while !node.is_null() {
        let child = (*node).owner as *mut AnmVmView;
        if !child.is_null() && (*child).scriptIndex == scriptIndex {
            return AnmVmIdView::from_value((*child).id);
        }
        node = (*node).next;
    }
    AnmVmIdView::new()
}

unsafe fn find_options_child_vm(
    controller: *mut FrontEndControllerView,
    manager: *mut AnmRenderManagerView,
    scriptIndex: i16,
) -> *mut AnmVmView {
    if manager.is_null() {
        return null_mut();
    }
    let child = find_options_child_id(controller, manager, scriptIndex);
    (*manager).FindVm(child)
}

unsafe fn set_option_draw(
    controller: *mut FrontEndControllerView,
    manager: *mut AnmRenderManagerView,
    scriptIndex: i16,
    enabled: u32,
) {
    let vm = find_options_child_vm(controller, manager, scriptIndex);
    if !vm.is_null() {
        (*vm).set_drawEnabled(enabled);
    }
}

unsafe fn set_options_label_sprite(
    manager: *mut AnmRenderManagerView,
    controller: *mut FrontEndControllerView,
    scriptIndex: i16,
    spriteIndex: i32,
) {
    let child = find_options_child_id(controller, manager, scriptIndex);
    let manager = g_AnmRenderManagerView;
    if manager.is_null() {
        return;
    }
    let vm = (*manager).FindVm(child);
    if !vm.is_null() {
        front_end_set_sprite(vm, spriteIndex);
    }
}

unsafe fn set_hint_mode_sprites(manager: *mut AnmRenderManagerView, controller: *mut FrontEndControllerView) {
    let hint = (*get_options_configuration()).hintMode as i32;
    if hint == 0 {
        set_options_label_sprite(manager, controller, 0x1f, 0x2e);
        set_options_label_sprite(manager, controller, 0x20, 0x2f);
    } else if hint == 1 {
        set_options_label_sprite(manager, controller, 0x1f, 0x30);
        set_options_label_sprite(manager, controller, 0x20, 0x31);
    } else {
        set_options_label_sprite(manager, controller, 0x1f, 0x2c);
        set_options_label_sprite(manager, controller, 0x20, 0x2d);
    }
}

unsafe fn get_live_controller_mapping() -> *mut FrontEndControllerMappingView {
    let binding = InputBindingSetPtr(0);
    &mut (*binding).controllerMappings as *mut [i16; 9] as *mut FrontEndControllerMappingView
}

unsafe fn load_key_config_bindings(controller: *mut FrontEndControllerView) {
    let mapping = &*get_live_controller_mapping();
    (*controller).keyConfigBindings[FRONT_END_KEY_CONFIG_SHOT] = mapping.shotButton;
    (*controller).keyConfigBindings[FRONT_END_KEY_CONFIG_BOMB] = mapping.bombButton;
    (*controller).keyConfigBindings[FRONT_END_KEY_CONFIG_FOCUS] = mapping.focusButton;
    (*controller).keyConfigBindings[FRONT_END_KEY_CONFIG_MENU] = mapping.menuButton;
    (*controller).keyConfigBindings[FRONT_END_KEY_CONFIG_SKIP] = mapping.skipButton;
    (*controller).RefreshKeyConfigDisplay();
}

unsafe fn commit_key_config_bindings(controller: *mut FrontEndControllerView) {
    let mapping = &mut *get_live_controller_mapping();
    mapping.shotButton = (*controller).keyConfigBindings[FRONT_END_KEY_CONFIG_SHOT];
    mapping.bombButton = (*controller).keyConfigBindings[FRONT_END_KEY_CONFIG_BOMB];
    mapping.focusButton = (*controller).keyConfigBindings[FRONT_END_KEY_CONFIG_FOCUS];
    mapping.menuButton = (*controller).keyConfigBindings[FRONT_END_KEY_CONFIG_MENU];
    mapping.skipButton = (*controller).keyConfigBindings[FRONT_END_KEY_CONFIG_SKIP];

    let saved = (*get_options_configuration()).keyBindings.as_mut_ptr() as *mut FrontEndControllerMappingView;
    *saved = *mapping;
}

unsafe fn find_key_config_child_id(
    controller: *mut FrontEndControllerView,
    manager: *mut AnmRenderManagerView,
    scriptIndex: i16,
) -> AnmVmIdView {
    if manager.is_null() {
        return AnmVmIdView::new();
    }
    let parentId = &mut (*controller).vmIds[FRONT_END_KEY_CONFIG_ROOT_VM];
    let parent = (*manager).FindVm(AnmVmIdView::from_value(parentId.value));
    if parent.is_null() {
        parentId.value = 0;
        return AnmVmIdView::new();
    }
    let mut node = &mut (*parent).layerNode as *mut AnmVmLayerNodeView;
    while !node.is_null() {
        let child = (*node).owner as *mut AnmVmView;
        if !child.is_null() && (*child).scriptIndex == scriptIndex {
            return AnmVmIdView::from_value((*child).id);
        }
        node = (*node).next;
    }
    AnmVmIdView::new()
}

unsafe fn find_key_config_child_vm(
    controller: *mut FrontEndControllerView,
    manager: *mut AnmRenderManagerView,
    scriptIndex: i16,
) -> *mut AnmVmView {
    if manager.is_null() {
        return null_mut();
    }
    let child = find_key_config_child_id(controller, manager, scriptIndex);
    (*manager).FindVm(child)
}

// ---------------------------------------------------------------------------
// FrontEndLifecycle.cpp + FrontEndLaunch.cpp
// ---------------------------------------------------------------------------

impl FrontEndControllerView {
    // FrontEndLifecycle.cpp: FrontEndControllerView::FrontEndControllerView()
    pub unsafe fn construct_at(this: *mut FrontEndControllerView) {
        core::ptr::write_bytes(this, 0, 1);
        (*this).flags |= 2;
        g_FrontEndControllerView = this;
    }

    // FrontEndLifecycle.cpp: FrontEndControllerView::GetSize()
    pub fn GetSize(&self) -> u32 {
        core::mem::size_of::<FrontEndControllerView>() as u32
    }

    // FrontEndLaunch.cpp: FrontEndControllerView::RegisterTasks()
    pub unsafe fn RegisterTasks(&mut self) -> i32 {
        let this = self as *mut FrontEndControllerView;
        let chain = crate::Chain::g_Chain;
        let element = Chain::AllocElem(Some(FrontEndUpdateCallback));
        (*element).flags &= !2u32;
        (*element).arg = this as *mut c_void;
        if !chain.is_null() {
            (*chain).AddToCalcChain(element, 6);
        }
        self.updateTask = element;

        let element = Chain::AllocElem(Some(FrontEndDrawCallback));
        (*element).arg = this as *mut c_void;
        (*element).flags &= !2u32;
        if !chain.is_null() {
            (*chain).AddToDrawChain(element, 3);
        }
        self.drawTask = element;

        let manager = g_AnmRenderManagerView;
        if manager.is_null() {
            (*addr_of_mut!(g_GameErrorContext)).Log(g_StartupFrontError);
            return -1;
        }
        self.frontAnm = (*manager).PreloadAnm(25, "title.anm");
        if self.frontAnm.is_null() {
            (*addr_of_mut!(g_GameErrorContext)).Log(g_StartupFrontError);
            return -1;
        }
        self.titleAnm = (*manager).PreloadAnm(26, "title_v.anm");
        if self.titleAnm.is_null() {
            (*addr_of_mut!(g_GameErrorContext)).Log(g_StartupFrontError);
            return -1;
        }
        self.cursor.wraps = 1;
        g_GameStartupCounter = 0;
        0
    }

    // FrontEnd.cpp: FrontEndControllerView::CreateVm
    pub unsafe fn CreateVm(&mut self, scriptIndex: i32) {
        let resource = self.frontAnm;
        let manager = g_AnmRenderManagerView;
        if manager.is_null() {
            return;
        }
        let vm = (*manager).AllocateVm();
        if vm.is_null() {
            return;
        }
        (*vm).renderLayer = FRONT_END_RENDER_LAYER;
        (*vm).flags35C |= 0x4000_0000u32;
        if !resource.is_null() {
            (*resource).InitializeVm(vm, scriptIndex);
        }
        let id = (*manager).AddVmVariant0(vm);
        if scriptIndex >= 0 && (scriptIndex as usize) < self.vmIds.len() {
            self.vmIds[scriptIndex as usize].value = id.value;
        }
    }

    // FrontEnd.cpp: FrontEndControllerView::MarkVmInterrupt
    pub unsafe fn MarkVmInterrupt(&mut self, index: i32, interrupt: i16) {
        let id = AnmVmIdView::from_value(self.vmIds[index as usize].value);
        let manager = g_AnmRenderManagerView;
        if manager.is_null() {
            return;
        }
        let vm = (*manager).FindVm(id);
        if vm.is_null() {
            return;
        }
        (*vm).pendingInterrupt = interrupt;
        if (*vm).layerNode.previous.is_null() {
            let mut node = (*vm).layerNode.next;
            while !node.is_null() {
                let child = (*node).owner as *mut AnmVmView;
                if !child.is_null() {
                    (*child).pendingInterrupt = interrupt;
                }
                node = (*node).next;
            }
        }
    }

    // Target 0x0042C730
    pub unsafe fn InterruptVmNowTwo(&mut self, index: i32) {
        let manager = g_AnmRenderManagerView;
        if manager.is_null() {
            return;
        }
        let id = AnmVmIdView::from_value(self.vmIds[index as usize].value);
        (*manager).SetVmPendingInterruptAndExecute(id, 2);
    }

    // Target 0x0042C750
    pub unsafe fn InterruptVmNowThree(&mut self, index: i32) {
        let manager = g_AnmRenderManagerView;
        if manager.is_null() {
            return;
        }
        let id = AnmVmIdView::from_value(self.vmIds[index as usize].value);
        (*manager).SetVmPendingInterruptAndExecute(id, 3);
    }

    // FrontEnd.cpp: FrontEndControllerView::SetScreenStateTarget
    pub unsafe fn SetScreenStateTarget(&mut self, state: i32) {
        self.screenState = state;
        self.stateTimer.SetCurrent(0);
    }

    // FrontEnd.cpp: FrontEndControllerView::SetScreenTarget
    pub unsafe fn SetScreenTarget(&mut self, screen: i32) {
        self.screen = screen;
        self.screenState = 0;
        self.stateTimer.SetCurrent(0);
    }
}

impl Drop for FrontEndControllerView {
    // FrontEndLifecycle.cpp: FrontEndControllerView::~FrontEndControllerView()
    fn drop(&mut self) {
        unsafe {
            self.worker.Stop();
            remove_front_end_task(self.updateTask);
            remove_front_end_task(self.drawTask);
            let manager = g_AnmRenderManagerView;
            if !manager.is_null() {
                (*manager).ReleaseAnm(25);
                (*manager).ReleaseAnm(26);
            }
            for i in 0..50 {
                let replay = self.replayFiles[i];
                if !replay.is_null() {
                    ReplayManager::Destroy(replay);
                    self.replayFiles[i] = null_mut();
                }
            }
            if !manager.is_null() {
                let auxId = AnmVmIdView::from_value(self.difficultyAuxVmId.value);
                let auxiliary = (*manager).FindVm(auxId);
                if !auxiliary.is_null() {
                    (*auxiliary).pendingInterrupt = 1;
                    if (*auxiliary).layerNode.previous.is_null() {
                        let mut node = (*auxiliary).layerNode.next;
                        while !node.is_null() {
                            let child = (*node).owner as *mut AnmVmView;
                            if !child.is_null() {
                                (*child).pendingInterrupt = 1;
                            }
                            node = (*node).next;
                        }
                    }
                }
            }
            if !self.musicText.is_null() {
                free_front_end_music_text(self.musicText);
                self.musicText = null_mut();
            }
            g_FrontEndControllerView = null_mut();
        }
    }
}

unsafe fn free_front_end_music_text(ptr: *mut u8) {
    let len = g_FrontEndMusicTextLength as usize;
    let capacity = g_FrontEndMusicTextCapacity;
    if !ptr.is_null() && capacity > 0 && len <= capacity {
        drop(Vec::from_raw_parts(ptr, len, capacity));
    }
    g_FrontEndMusicTextLength = 0;
    g_FrontEndMusicTextCapacity = 0;
}

// static void RemoveFrontEndTask(ChainElem *element) (FrontEndLifecycle.cpp)
unsafe fn remove_front_end_task(element: *mut ChainElem) {
    let chain = crate::Chain::g_Chain;
    if element.is_null() || chain.is_null() {
        return;
    }
    let supervisor = addr_of_mut!(g_MainSupervisorView);
    crate::Platform::EnterCriticalSection(&mut (*supervisor).criticalSections[0]);
    (*supervisor).criticalSectionLockCounts[0] =
        (*supervisor).criticalSectionLockCounts[0].wrapping_add(1);
    (*chain).UnregisterElem(element);
    crate::Platform::LeaveCriticalSection(&mut (*supervisor).criticalSections[0]);
    (*supervisor).criticalSectionLockCounts[0] =
        (*supervisor).criticalSectionLockCounts[0].wrapping_sub(1);
}

// FrontEndLifecycle.cpp: FrontEndCreate (target 0x42CD50)
pub unsafe fn FrontEndCreate() -> *mut FrontEndControllerView {
    let uninit = Box::<FrontEndControllerView>::new_uninit();
    let controller = Box::into_raw(uninit) as *mut FrontEndControllerView;
    FrontEndControllerView::construct_at(controller);
    let threadWorker = &mut (*controller).worker;
    threadWorker.Stop();
    threadWorker.entry018 = FrontEndLoadThread as usize as *mut c_void;
    threadWorker.running = 1;
    threadWorker.stopRequested = 0;
    // Single-threaded web: no _beginthreadex is available. The worker fields
    // record the entry point; FrontEndLoadThread is not launched in a thread.
    // TODO(web worker scheduling): invoke FrontEndLoadThread cooperatively.
    controller
}

// Output of the lifecycle destructor's `delete controller;` helper
// (SupervisorModes.cpp FrontEndDelete).
pub unsafe fn FrontEndDelete(controller: *mut FrontEndControllerView) {
    if !controller.is_null() {
        drop(Box::from_raw(controller));
    }
}

// FrontEndLaunch.cpp: FrontEndLoadThread
pub unsafe fn FrontEndLoadThread() -> i32 {
    let controller = g_FrontEndControllerView;
    if controller.is_null() {
        return 0;
    }
    if (*controller).RegisterTasks() != 0 {
        g_MainSupervisorView.nextGameMode =
            (((!(g_MainSupervisorView.flags >> 12)) & 1) | 2) as i32;
        return 0;
    }
    let startupWorker = g_StartupWorker;
    if !startupWorker.is_null() {
        // On the single-threaded web target frames never advance in another
        // thread; bound the wait loop when Sleep cannot make progress.
        let mut guard = 0u32;
        while (*startupWorker).frames < 300 {
            if (g_MainSupervisorView.flags & 0x80) != 0 {
                break;
            }
            crate::Main::Sleep(16);
            guard += 1;
            if guard >= 1 {
                // No other thread can advance startupWorker.frames here.
                break;
            }
        }
        let manager = g_AnmRenderManagerView;
        if !manager.is_null() {
            (*manager).ReleaseAnm(1);
        }
    }
    let update = (*controller).updateTask;
    if !update.is_null() {
        (*update).flags |= 2;
    }
    0
}

// ---------------------------------------------------------------------------
// FrontEnd.cpp free helpers
// ---------------------------------------------------------------------------

// Target 0x0042C6D0
pub unsafe fn DeleteVm(controller: *mut FrontEndControllerView, index: i32) {
    if controller.is_null() {
        return;
    }
    let id = &mut (*controller).vmIds[index as usize];
    let manager = g_AnmRenderManagerView;
    if manager.is_null() {
        id.value = 0;
        return;
    }
    let vm = (*manager).FindVm(AnmVmIdView::from_value(id.value));
    if !vm.is_null() {
        (*vm).pendingInterrupt = 1;
        if (*vm).layerNode.previous.is_null() {
            let mut node = (*vm).layerNode.next;
            while !node.is_null() {
                let child = (*node).owner as *mut AnmVmView;
                if !child.is_null() {
                    (*child).pendingInterrupt = 1;
                }
                node = (*node).next;
            }
        }
    }
    id.value = 0;
}

// Target 0x0042C850
pub unsafe fn FrontEndHasAnyClear(profile: *const u8) -> i32 {
    if profile.is_null() {
        return 0;
    }
    if *profile.add(0x1d888) != 0
        || *profile.add(0x1d889) != 0
        || *profile.add(0x1d88a) != 0
        || *profile.add(0x1d88b) != 0
        || *profile.add(0x1d88c) != 0
        || *profile.add(0x1d88d) != 0
    {
        return 1;
    }
    0
}

// Target 0x0042C8C0
pub unsafe fn FrontEndUnlockPracticeRecords(profile: *mut u8) {
    if profile.is_null() {
        return;
    }
    for entry in 0..16 {
        *profile.add(0x1d882 + entry) = 1;
    }
    for group in 0..6 {
        for difficulty in 0..4 {
            for stage in 0..6 {
                *profile.add(
                    0x4e9 + group * 0x437c + (difficulty * 6 + stage) * 8,
                ) = 1;
            }
        }
    }
}

// FrontEnd.cpp: FrontEndUpdateCallback
pub unsafe extern "C" fn FrontEndUpdateCallback(controller: *mut c_void) -> i32 {
    let controller = controller as *mut FrontEndControllerView;
    if controller.is_null() {
        return 0;
    }
    (*controller).Update()
}

// FrontEnd.cpp: FrontEndDrawCallback
pub unsafe extern "C" fn FrontEndDrawCallback(controller: *mut c_void) -> i32 {
    let controller = controller as *mut FrontEndControllerView;
    if controller.is_null() {
        return 0;
    }
    (*controller).Draw()
}

// FrontEnd.cpp: AsciiManagerView::EnsureSelectionVm
impl AsciiManagerView {
    pub unsafe fn EnsureSelectionVm(&mut self, x: f32, y: f32) -> i32 {
        let position = AnmFloat3View::from_xyz(x, y, 0.0f32);
        let mut vmId = self.auxiliaryVm89A4;
        if vmId == 0 {
            let anm = self.asciiAnm;
            if anm.is_null() {
                return 0;
            }
            vmId = (*anm)
                .CreateVmAtScreenVariant0(6, &position as *const AnmFloat3View)
                .value;
            self.auxiliaryVm89A4 = vmId;
        }
        vmId
    }
}

// FrontEnd.cpp: AnmRenderManagerView::RequestCaptureRectangle (target 0x424480)
impl AnmRenderManagerView {
    pub unsafe fn RequestCaptureRectangle(
        &mut self,
        id: AnmVmIdView,
        x: i32,
        y: i32,
        width: i32,
        height: i32,
    ) -> i32 {
        let manager = g_AnmRenderManagerView;
        if manager.is_null() {
            return -1;
        }
        let vm = (*manager).FindVm(id);
        if vm.is_null() {
            return -1;
        }
        let sprite = (*vm).loadedSprite;
        if sprite.is_null() {
            return -1;
        }
        let sourceHeight = (*sprite).height as i32;
        let sourceWidth = (*sprite).width as i32;
        let sourceY = (*sprite).sourceY as i32;
        let sourceX = (*sprite).sourceX as i32;
        if self.captureSurfaceIndex >= 0 {
            return -1;
        }
        let anm = (*vm).anmFile;
        if !anm.is_null() {
            self.captureSurfaceIndex = (*anm).anmFileIndex;
        } else {
            self.captureSurfaceIndex = 0;
        }
        self.captureDestinationX = x;
        self.captureDestinationY = y;
        self.captureDestinationWidth = width;
        self.captureDestinationHeight = height;
        self.captureSourceX = sourceX;
        self.captureSourceHeight = sourceHeight;
        self.captureSourceY = sourceY;
        self.captureSourceWidth = sourceWidth;
        self.captureRequestState = 0;
        0
    }
}

// FrontEnd.cpp: FrontEndLoadMusic (target 0x00420A90)
pub unsafe fn FrontEndLoadMusic(slot: i32, path: &str) -> i32 {
    let mut name = path.as_bytes().to_vec();
    if let Some(dot) = name.iter().rposition(|&b| b == b'.') {
        if dot + 1 < name.len() {
            name[dot + 1] = b'w';
        }
        if dot + 2 < name.len() {
            name[dot + 2] = b'a';
        }
        if dot + 3 < name.len() {
            name[dot + 3] = b'v';
        }
    }
    if let Ok(text) = core::str::from_utf8(&name) {
        FrontEndQueueSoundCommand(text, 1, slot);
    }
    1
}

// FrontEnd.cpp: FrontEndPlayMusic (target 0x00420B10)
pub unsafe fn FrontEndPlayMusic(slot: i32, trackIndex: i32) -> i32 {
    if (g_FrontEndSupervisorFlags & 0x10) != 0 {
        FrontEndQueueSoundCommand("dummy", 4, 0);
    }
    FrontEndQueueSoundCommand("dummy", 2, slot);
    let profile = front_end_profile_ptr();
    let offset = 0x1d892usize.wrapping_add(trackIndex as u32 as usize);
    *profile.add(offset) = 1;
    0
}

// FrontEnd.cpp: GameQueueScaledSoundCommand (target 0x00420C30)
pub unsafe fn GameQueueScaledSoundCommand(magnitude: f32) -> i32 {
    let value: f64;
    if g_AnmGameSpeed == 0.0f32 {
        value = magnitude as f64;
    } else if g_AnmGameSpeed > 1.0f32 {
        value = magnitude as f64;
    } else {
        value = magnitude as f64 / g_AnmGameSpeed as f64;
    }
    FrontEndQueueSoundCommand("", 5, value as i32);
    0
}

// FrontEnd.cpp: StartMusicRowInterpolation (target 0x00434A80)
pub unsafe fn StartMusicRowInterpolation(
    vm: *mut AnmVmView,
    duration: i32,
    initial: *const AnmFloat3View,
    final_: *const AnmFloat3View,
    mode: u8,
) {
    if vm.is_null() {
        return;
    }
    (*vm).positionInterpolation.duration = duration;
    (*vm).positionInterpolation.initialTangent = crate::AnmManager::g_AnmZeroVector491C14;
    (*vm).positionInterpolation.finalTangent = crate::AnmManager::g_AnmZeroVector491C14;
    (*vm).positionInterpolation.mode = mode as i32;
    if !initial.is_null() {
        (*vm).positionInterpolation.initial = *initial;
    }
    if !final_.is_null() {
        (*vm).positionInterpolation.r#final = *final_;
    }
    (*vm).positionInterpolation.timer.SetCurrent(0);
}

// FrontEnd.cpp: FrontEndMusicSkipLine
unsafe fn front_end_music_skip_line(mut cursor: *mut u8, remaining: *mut i32) -> *mut u8 {
    while *cursor != b'\n' && *cursor != b'\r' {
        if *remaining == 0 {
            return cursor;
        }
        cursor = cursor.add(1);
        *remaining -= 1;
    }
    if *remaining != 0 {
        while (*cursor == b'\n' || *cursor == b'\r') && *remaining != 0 {
            cursor = cursor.add(1);
            *remaining -= 1;
        }
    }
    cursor
}

// FrontEnd.cpp: FrontEndMusicCopyLine
unsafe fn front_end_music_copy_line(
    destination: *mut u8,
    mut cursor: *mut u8,
    remaining: *mut i32,
) -> *mut u8 {
    let mut end = cursor;
    while *end != b'\n' && *end != b'\r' {
        if *remaining == 0 {
            return end;
        }
        end = end.add(1);
        *remaining -= 1;
    }
    if *remaining != 0 {
        *end = 0;
        cstr_copy(destination, cursor);
        end = end.add(1);
        *remaining -= 1;
        while (*end == b'\n' || *end == b'\r') && *remaining != 0 {
            end = end.add(1);
            *remaining -= 1;
        }
    }
    end
}

// ---------------------------------------------------------------------------
// Main menu / idle demo / Update / Draw
// ---------------------------------------------------------------------------

// FrontEnd.cpp: FrontEndUpdateMainMenu (target 0x0042D300)
pub unsafe fn FrontEndUpdateMainMenu(controller: *mut FrontEndControllerView) -> i32 {
    let manager = g_AnmRenderManagerView;
    match (*controller).screenState {
        0 => {
            let vm58 = if manager.is_null() {
                null_mut()
            } else {
                (*manager).FindVm(AnmVmIdView::from_value(
                    (*controller).vmIds[0x58].value,
                ))
            };
            if vm58.is_null() {
                (*controller).CreateVm(0x58);
                (*controller).CreateVm(0x5a);
                let titleAnm = (*controller).titleAnm;
                if !titleAnm.is_null() {
                    (*controller).titleAuxVmId.value =
                        (*titleAnm).CreateVmVariant0(0, 15).value;
                }
            }
            (*controller).SetScreenStateTarget(1);
            (*controller).cursor.Select(0);
            // Opening timer check runs on the initialization frame too.
            if (*controller).stateTimer.current > 10 {
                (*controller).SetScreenStateTarget(2);
            }
        }
        1 => {
            if (*controller).stateTimer.current > 10 {
                (*controller).SetScreenStateTarget(2);
            }
        }
        2 => {
            if (g_FrontEndInput.pressed & 0x160b) != 0 {
                (*controller).MarkVmInterrupt(0x5a, 6);
                (*controller).SetScreenStateTarget(4);
                FrontEndPlaySound(0x20);
                EnemyMarkPendingInterrupt(&mut (*controller).titleAuxVmId.value);
            }
        }
        4 => {
            if (*controller).stateTimer.current >= 30 {
                (*controller).SetScreenTarget(FRONT_END_SCREEN_MAIN_MENU_RETURN);
            }
        }
        _ => {}
    }
    1
}

// FrontEnd.cpp: FrontEndUpdateMainMenuReturn (target 0x0042D420)
pub unsafe fn FrontEndUpdateMainMenuReturn(controller: *mut FrontEndControllerView) -> i32 {
    let manager = g_AnmRenderManagerView;
    match (*controller).screenState {
        0 => {
            (*controller).cursor.count = 8;
            if FrontEndHasAnyClear(front_end_profile_ptr()) == 0 {
                (*controller).cursor.DisableEntry(1);
            }
            if (g_FrontEndFlags & 0x10) != 0 {
                (*controller).cursor.Select(2);
                g_FrontEndFlags &= !0x10u32;
            }
            let vm58 = if manager.is_null() {
                null_mut()
            } else {
                (*manager).FindVm(AnmVmIdView::from_value(
                    (*controller).vmIds[0x58].value,
                ))
            };
            if vm58.is_null() {
                (*controller).CreateVm(0x58);
            }
            (*controller).CreateVm(0);
            (*controller).SetScreenStateTarget(1);
            if (*controller).stateTimer.current > 10 {
                (*controller).SetScreenStateTarget(2);
                if !manager.is_null() {
                    let id = AnmVmIdView::from_value((*controller).vmIds[0].value);
                    (*manager).SetVmPendingInterruptAndExecute(id, 3);
                }
                (*controller)
                    .MarkVmInterrupt(0, ((*controller).cursor.current + 0x11) as i16);
            }
        }
        1 => {
            if (*controller).stateTimer.current > 10 {
                (*controller).SetScreenStateTarget(2);
                if !manager.is_null() {
                    let id = AnmVmIdView::from_value((*controller).vmIds[0].value);
                    (*manager).SetVmPendingInterruptAndExecute(id, 3);
                }
                (*controller)
                    .MarkVmInterrupt(0, ((*controller).cursor.current + 0x11) as i16);
            }
        }
        2 => {
            let cursor = &mut (*controller).cursor as *mut FrontEndCursorView;
            (*cursor).previous = (*cursor).current;
            if FrontEndInputIsRepeated(&g_FrontEndInput, FRONT_END_INPUT_UP) != 0 {
                (*cursor).Move(-1);
            }
            if FrontEndInputIsRepeated(&g_FrontEndInput, FRONT_END_INPUT_DOWN) != 0 {
                (*cursor).Move(1);
            }
            if (*cursor).previous != (*cursor).current {
                FrontEndPlaySound(FRONT_END_SOUND_MOVE);
                if !manager.is_null() {
                    let id = AnmVmIdView::from_value((*controller).vmIds[0].value);
                    (*manager).SetVmPendingInterruptAndExecute(id, 3);
                }
                (*controller).MarkVmInterrupt(0, ((*cursor).current + 7) as i16);
            }
            let mut quit = false;
            if (g_FrontEndInput.pressed & FRONT_END_INPUT_CANCEL) != 0 {
                if (*cursor).current == 7 {
                    quit = true;
                } else {
                    FrontEndPlaySound(FRONT_END_SOUND_CANCEL);
                    (*cursor).Select(7);
                    (*controller).InterruptVmNowThree(0);
                    (*controller).MarkVmInterrupt(0, ((*cursor).current + 7) as i16);
                }
            }
            if !quit && (g_FrontEndInput.pressed & FRONT_END_INPUT_CONFIRM) != 0 {
                (*controller).MarkVmInterrupt(0, 6);
                match (*cursor).current {
                    0 | 1 | 2 | 3 | 4 => {
                        FrontEndPlaySound(FRONT_END_SOUND_SELECT);
                        (*controller).MarkVmInterrupt(0x5a, 7);
                        (*controller).MarkVmInterrupt(0x5b, 7);
                        (*controller).SetScreenStateTarget(4);
                    }
                    5 => {
                        FrontEndPlaySound(FRONT_END_SOUND_SELECT);
                        (*controller).MarkVmInterrupt(0x5a, 7);
                        (*controller).MarkVmInterrupt(0x5b, 7);
                        (*controller).SetScreenStateTarget(4);
                        FrontEndPlaySound(FRONT_END_SOUND_SELECT);
                    }
                    6 => {
                        FrontEndPlaySound(FRONT_END_SOUND_SELECT);
                        (*controller).SetScreenStateTarget(4);
                        (*controller).InterruptVmNowThree(0x5a);
                        (*controller).InterruptVmNowThree(0x5b);
                    }
                    7 => {
                        FrontEndPlaySound(FRONT_END_SOUND_CANCEL);
                        (*controller).SetScreenStateTarget(4);
                    }
                    _ => {}
                }
            }
        }
        4 => {
            if (*controller).stateTimer.current >= 20 {
                let cursor = &mut (*controller).cursor as *mut FrontEndCursorView;
                match (*cursor).current {
                    0 => {
                        g_FrontEndFlags &= !0x10u32;
                        DeleteVm(controller, 0x58);
                        (*controller).SetScreenTarget(FRONT_END_SCREEN_DIFFICULTY);
                        (*cursor).Push();
                        if g_ReplayDifficulty >= 4 {
                            set_front_end_difficulty(1);
                        }
                        FrontEndCursorSetCurrent(g_ReplayDifficulty, cursor);
                    }
                    1 => {
                        g_FrontEndFlags &= !0x10u32;
                        DeleteVm(controller, 0x58);
                        (*controller).SetScreenTarget(FRONT_END_SCREEN_DIFFICULTY);
                        (*cursor).Push();
                        (*controller).savedDifficulty = g_ReplayDifficulty;
                        set_front_end_difficulty(4);
                        (*cursor).Select(0);
                    }
                    2 => {
                        g_FrontEndFlags |= 0x10;
                        DeleteVm(controller, 0x58);
                        (*controller).SetScreenTarget(FRONT_END_SCREEN_DIFFICULTY);
                        (*cursor).Push();
                        if g_ReplayDifficulty >= 4 {
                            set_front_end_difficulty(1);
                        }
                        FrontEndCursorSetCurrent(g_ReplayDifficulty, cursor);
                    }
                    3 => {
                        DeleteVm(controller, 0x58);
                        (*controller).SetScreenTarget(FRONT_END_SCREEN_REPLAY);
                        (*cursor).Push();
                    }
                    4 => {
                        DeleteVm(controller, 0x58);
                        (*controller).SetScreenTarget(FRONT_END_SCREEN_PRACTICE);
                        (*cursor).Push();
                    }
                    5 => {
                        DeleteVm(controller, 0x58);
                        (*controller).SetScreenTarget(FRONT_END_SCREEN_MUSIC_ROOM);
                        (*cursor).Push();
                    }
                    6 => {
                        (*controller).SetScreenTarget(FRONT_END_SCREEN_OPTIONS);
                        (*cursor).Push();
                    }
                    7 => {
                        (*controller).SetScreenTarget(FRONT_END_SCREEN_START_GAME);
                    }
                    _ => {}
                }
            }
        }
        _ => {}
    }
    1
}

// FrontEnd.cpp: FrontEndUpdateIdleDemo
unsafe fn front_end_update_idle_demo(controller: *mut FrontEndControllerView) -> i32 {
    if (*controller).screen == FRONT_END_SCREEN_MAIN_MENU
        || (*controller).screen == FRONT_END_SCREEN_MAIN_MENU_RETURN
    {
        g_FrontEndDemoIdleFrames = g_FrontEndDemoIdleFrames.wrapping_add(1);
        if (g_FrontEndInput.current & 0x160b) != 0 {
            g_FrontEndDemoIdleFrames = 0;
        } else if g_FrontEndDemoIdleFrames >= 900 {
            let flags = demo_flags();
            demo_set_flags((flags & !0x40u32) | FRONT_END_FLAG_DEMO_TRANSITION);
            let next = g_FrontEndDemoNextDemo;
            if next >= 0 && (next as usize) < g_FrontEndDemoPaths.len() {
                let path = g_FrontEndDemoPaths[next as usize];
                cstr_copy_bytes(addr_of_mut!(g_FrontEndDemoPath) as *mut u8, path);
            }
            let pathBytes = cstr_bytes(addr_of!(g_FrontEndDemoPath) as *const u8).to_vec();
            let pathStr = core::str::from_utf8(&pathBytes).unwrap_or("");
            let replay = ReplayManager::Load(pathStr);
            g_FrontEndDemoNextDemo = (g_FrontEndDemoNextDemo + 1) % 4;
            if replay.is_null() {
                return g_MainModeTransitionCounter;
            }
            let mut stage = 0i32;
            while stage < 8 && (*replay).stageStates[stage as usize].header.is_null() {
                stage += 1;
            }
            if stage >= 8 {
                stage = 7;
            }
            g_FrontEndSelectedStageRecord = crate::GameStageDescriptor::stage_route_record_ptr(
                stage as usize,
            ) as *mut c_void;
            demo_set_selected_stage(stage);
            demo_set_initial_stage(stage);
            g_MainSupervisorView.nextGameMode = 12;
            let header = (*replay).replayData;
            if !header.is_null() {
                demo_set_character((*header).character);
                demo_set_shot_type((*header).shotType);
                demo_set_saved_difficulty(demo_difficulty());
                demo_set_difficulty((*header).difficulty);
            }
            ReplayManager::Destroy(replay);
            let screen = (*controller).screen;
            g_FrontEndDemoIdleFrames = 0;
            g_MainModeTransitionCounter = if screen != FRONT_END_SCREEN_MAIN_MENU {
                1
            } else {
                0
            };
            return g_MainModeTransitionCounter;
        }
    }
    g_MainModeTransitionCounter
}

impl FrontEndControllerView {
    // FrontEnd.cpp: FrontEndControllerView::Update (target 0x0042CDF0)
    pub unsafe fn Update(&mut self) -> i32 {
        let this = self as *mut FrontEndControllerView;
        let mut mode = front_end_update_idle_demo(this);
        match self.screen {
            FRONT_END_SCREEN_INITIALIZE => {
                let manager = g_AnmRenderManagerView;
                if !manager.is_null() {
                    let loaded6 = (*manager).loadedAnms[6];
                    let loaded7 = (*manager).loadedAnms[7];
                    let loaded2 = (*manager).loadedAnms[2];
                    let loaded3 = (*manager).loadedAnms[3];
                    let loaded0 = (*manager).loadedAnms[0];
                    (*manager).MarkLoadedVmsForDeletion(loaded6);
                    (*manager).MarkLoadedVmsForDeletion(loaded7);
                    (*manager).MarkLoadedVmsForDeletion(loaded2);
                    (*manager).MarkLoadedVmsForDeletion(loaded3);
                    (*manager).MarkLoadedVmsForDeletion(loaded0);
                }
                let ascii = g_AsciiManagerView;
                if !ascii.is_null() {
                    EnemyMarkPendingInterrupt(&mut (*ascii).auxiliaryVm89A4);
                    (*ascii).auxiliaryVm89A4 = 0;
                }

                if mode == 3 {
                    self.cursor.count = 10;
                    self.cursor.Select(0);
                    self.cursor.Push();
                    self.SetScreenTarget(FRONT_END_SCREEN_SCORE_ENTRY);
                    self.CreateVm(0x5b);
                    self.MarkVmInterrupt(0x5b, 9);
                    g_MainModeTransitionCounter = 1;
                    let drawTask = self.drawTask;
                    if !drawTask.is_null() {
                        (*drawTask).flags |= FRONT_END_DRAW_CALLBACK_UNLOCKED;
                    }
                    FrontEndControllerView::UpdateScoreEntry(this);
                } else {
                    if (demo_flags() & FRONT_END_FLAG_DEMO_TRANSITION) == 0 {
                        FrontEndLoadMusic(0, "bgm/th10_02.wav");
                        FrontEndPlayMusic(0, 0);
                        mode = g_MainModeTransitionCounter;
                    } else {
                        demo_set_difficulty(demo_saved_difficulty());
                    }
                    demo_set_flags(demo_flags() & !FRONT_END_FLAG_DEMO_TRANSITION);

                    if mode == 0 {
                        self.SetScreenTarget(mode + 1);
                        g_MainModeTransitionCounter = 1;
                    } else if mode == 1 {
                        if demo_difficulty() == 4 {
                            self.cursor.Select(1);
                        }
                        self.SetScreenTarget(FRONT_END_SCREEN_MAIN_MENU_RETURN);
                        self.CreateVm(0x5b);
                        let drawTask = self.drawTask;
                        if !drawTask.is_null() {
                            (*drawTask).flags |= FRONT_END_DRAW_CALLBACK_UNLOCKED;
                        }
                        FrontEndUpdateMainMenuReturn(this);
                    } else if mode == 2 {
                        self.cursor.count = 10;
                        self.cursor.Select(3);
                        self.cursor.Push();
                        self.SetScreenTarget(FRONT_END_SCREEN_REPLAY);
                        self.CreateVm(0x5b);
                        self.MarkVmInterrupt(0x5b, 9);
                        g_MainModeTransitionCounter = 1;
                        let drawTask = self.drawTask;
                        if !drawTask.is_null() {
                            (*drawTask).flags |= FRONT_END_DRAW_CALLBACK_UNLOCKED;
                        }
                        FrontEndControllerView::UpdateReplay(this);
                    } else {
                        FrontEndUpdateMainMenu(this);
                    }
                }
            }
            FRONT_END_SCREEN_MAIN_MENU => {
                FrontEndUpdateMainMenu(this);
            }
            FRONT_END_SCREEN_MAIN_MENU_RETURN => {
                let drawTask = self.drawTask;
                if !drawTask.is_null() {
                    (*drawTask).flags |= FRONT_END_DRAW_CALLBACK_UNLOCKED;
                }
                FrontEndUpdateMainMenuReturn(this);
            }
            FRONT_END_SCREEN_OPTIONS => {
                FrontEndControllerView::UpdateOptions(this);
            }
            FRONT_END_SCREEN_KEY_CONFIG => {
                FrontEndControllerView::UpdateKeyConfig(this);
            }
            FRONT_END_SCREEN_START_GAME => {
                g_MainSupervisorView.nextGameMode =
                    (((!(g_MainSupervisorView.flags >> 12)) & 1) | 2) as i32;
                let _ = crate::GameManager::GamePrepareDummyMusic();
            }
            FRONT_END_SCREEN_START_GAME_10 | FRONT_END_SCREEN_START_GAME_13 => {
                let _ = crate::GameManager::GamePrepareDummyMusic();
            }
            FRONT_END_SCREEN_DIFFICULTY => {
                FrontEndControllerView::UpdateDifficulty(this);
            }
            FRONT_END_SCREEN_CHARACTER => {
                FrontEndControllerView::UpdateCharacter(this);
            }
            FRONT_END_SCREEN_SHOT_TYPE => {
                FrontEndControllerView::UpdateShotType(this);
            }
            FRONT_END_SCREEN_STAGE => {
                FrontEndControllerView::UpdateStage(this);
            }
            FRONT_END_SCREEN_MUSIC_ROOM => {
                FrontEndUpdateMusicRoom(this);
            }
            FRONT_END_SCREEN_PRACTICE => {
                FrontEndControllerView::UpdatePractice(this);
            }
            FRONT_END_SCREEN_REPLAY => {
                FrontEndControllerView::UpdateReplay(this);
            }
            FRONT_END_SCREEN_SCORE_ENTRY => {
                FrontEndControllerView::UpdateScoreEntry(this);
            }
            FRONT_END_SCREEN_REPLAY_SAVE => {
                FrontEndControllerView::UpdateReplaySave(this);
            }
            _ => {}
        }
        self.stateTimer.Tick();
        1
    }

    // FrontEnd.cpp: FrontEndControllerView::Draw (target 0x0042D260)
    pub unsafe fn Draw(&mut self) -> i32 {
        let this = self as *mut FrontEndControllerView;
        match self.screen {
            FRONT_END_SCREEN_REPLAY => {
                FrontEndControllerView::DrawReplay(this);
            }
            FRONT_END_SCREEN_PRACTICE => {
                self.DrawPractice();
            }
            FRONT_END_SCREEN_SCORE_ENTRY => {
                FrontEndControllerView::DrawScoreEntry(this);
            }
            FRONT_END_SCREEN_REPLAY_SAVE => {
                FrontEndControllerView::DrawReplaySave(this);
            }
            FRONT_END_SCREEN_STAGE => {
                self.DrawStageScores();
            }
            _ => {}
        }
        1
    }
}

// ---------------------------------------------------------------------------
// Options screen
// ---------------------------------------------------------------------------

impl FrontEndControllerView {
    // FrontEnd.cpp: FrontEndControllerView::UpdateOptions (target 0x0042D920)
    pub unsafe fn UpdateOptions(controller: *mut FrontEndControllerView) -> i32 {
        match (*controller).screenState {
            FRONT_END_OPTIONS_INITIALIZE => {
                (*controller).cursor.count = 6;
                (*controller).cursor.Select(0);
                (*controller).CreateVm(FRONT_END_ROOT_VM as i32);
                (*controller).RefreshOptionsDisplay();
                (*controller).SetScreenStateTarget(FRONT_END_OPTIONS_OPENING);
                if (*controller).stateTimer.current > 6 {
                    (*controller).SetScreenStateTarget(FRONT_END_OPTIONS_ACTIVE);
                    run_options_cursor(controller);
                    set_hint_mode_sprites(g_AnmRenderManagerView, controller);
                    (*controller).MarkVmInterrupt(
                        FRONT_END_ROOT_VM as i32,
                        ((*controller).cursor.current + 0x11) as i16,
                    );
                }
            }
            FRONT_END_OPTIONS_OPENING => {
                if (*controller).stateTimer.current > 6 {
                    (*controller).SetScreenStateTarget(FRONT_END_OPTIONS_ACTIVE);
                    run_options_cursor(controller);
                    set_hint_mode_sprites(g_AnmRenderManagerView, controller);
                    (*controller).MarkVmInterrupt(
                        FRONT_END_ROOT_VM as i32,
                        ((*controller).cursor.current + 0x11) as i16,
                    );
                }
            }
            FRONT_END_OPTIONS_ACTIVE => {
                let cursor = &mut (*controller).cursor as *mut FrontEndCursorView;
                (*cursor).previous = (*cursor).current;
                if FrontEndInputIsRepeated(&g_FrontEndInput, FRONT_END_INPUT_UP) != 0 {
                    (*cursor).Move(-1);
                }
                if FrontEndInputIsRepeated(&g_FrontEndInput, FRONT_END_INPUT_DOWN) != 0 {
                    (*cursor).Move(1);
                }
                if (*cursor).previous != (*cursor).current {
                    queue_options_sound(FRONT_END_SOUND_MOVE);
                    run_options_cursor(controller);
                    (*controller).MarkVmInterrupt(
                        FRONT_END_ROOT_VM as i32,
                        ((*cursor).current + 7) as i16,
                    );
                }
                if (g_FrontEndInput.pressed & FRONT_END_INPUT_CANCEL) != 0 {
                    if (*cursor).current == 5 {
                        (*controller).MarkVmInterrupt(FRONT_END_ROOT_VM as i32, 6);
                        queue_options_sound(FRONT_END_SOUND_CANCEL);
                        (*controller).SetScreenStateTarget(FRONT_END_OPTIONS_CLOSING);
                    } else {
                        queue_options_sound(FRONT_END_SOUND_CANCEL);
                        (*cursor).Select(5);
                        (*controller).InterruptVmNowThree(FRONT_END_ROOT_VM as i32);
                        (*controller).MarkVmInterrupt(
                            FRONT_END_ROOT_VM as i32,
                            ((*cursor).current + 7) as i16,
                        );
                    }
                } else {
                    if (*cursor).current == 2 {
                        let timer = &(*controller).stateTimer as *const AnmVmTimerView
                            as *const crate::Player::PlayerTimerView;
                        if (*timer).HasIntervalTick(60) != 0 {
                            queue_options_sound(FRONT_END_SOUND_PREVIEW);
                        }
                    }
                    let mut manager = g_AnmRenderManagerView;
                    if FrontEndInputIsRepeated(&g_FrontEndInput, FRONT_END_INPUT_LEFT) != 0 {
                        manager = g_AnmRenderManagerView;
                        match (*cursor).current {
                            0 => {
                                let cfg = &mut *get_options_configuration();
                                if (cfg.hintMode as u8) > 0 {
                                    cfg.hintMode = (cfg.hintMode as i32 - 1) as i8;
                                } else {
                                    cfg.hintMode = 2;
                                }
                                set_hint_mode_sprites(manager, controller);
                                queue_options_sound(FRONT_END_SOUND_MOVE);
                            }
                            1 => {
                                let cfg = &mut *get_options_configuration();
                                if (cfg.bgmVolume as i32) < 5 {
                                    cfg.bgmVolume = 0;
                                } else {
                                    cfg.bgmVolume = cfg.bgmVolume.wrapping_add(0xFBu8 as i8);
                                }
                                (*controller).RefreshOptionsDisplay();
                            }
                            2 => {
                                let cfg = &mut *get_options_configuration();
                                if (cfg.sfxVolume as i32) < 5 {
                                    cfg.sfxVolume = 0;
                                } else {
                                    cfg.sfxVolume = cfg.sfxVolume.wrapping_add(0xFBu8 as i8);
                                }
                                (*controller).RefreshOptionsDisplay();
                            }
                            _ => {}
                        }
                    }
                    if FrontEndInputIsRepeated(&g_FrontEndInput, FRONT_END_INPUT_RIGHT) != 0 {
                        match (*cursor).current {
                            0 => {
                                let cfg = &mut *get_options_configuration();
                                if (cfg.hintMode as u8) < 2 {
                                    cfg.hintMode = (cfg.hintMode as i32 + 1) as i8;
                                } else {
                                    cfg.hintMode = 0;
                                }
                                queue_options_sound(FRONT_END_SOUND_MOVE);
                                set_hint_mode_sprites(manager, controller);
                            }
                            1 => {
                                let cfg = &mut *get_options_configuration();
                                let next = cfg.bgmVolume as i32 + 5;
                                cfg.bgmVolume = if next > 100 { 100 } else { next as i8 };
                                (*controller).RefreshOptionsDisplay();
                            }
                            2 => {
                                let cfg = &mut *get_options_configuration();
                                let next = cfg.sfxVolume as i32 + 5;
                                cfg.sfxVolume = if next > 100 { 100 } else { next as i8 };
                                (*controller).RefreshOptionsDisplay();
                            }
                            _ => {}
                        }
                    }
                    if (g_FrontEndInput.pressed & FRONT_END_INPUT_CONFIRM) != 0 {
                        match (*cursor).current {
                            5 => {
                                (*controller).MarkVmInterrupt(FRONT_END_ROOT_VM as i32, 6);
                                queue_options_sound(FRONT_END_SOUND_CANCEL);
                                (*controller).SetScreenStateTarget(FRONT_END_OPTIONS_CLOSING);
                            }
                            4 => {
                                let cfg = &mut *get_options_configuration();
                                cfg.bgmVolume = 100;
                                cfg.sfxVolume = 80;
                                cfg.hintMode = 0;
                                (*controller).RefreshOptionsDisplay();
                                set_hint_mode_sprites(manager, controller);
                                queue_options_sound(FRONT_END_SOUND_SELECT);
                            }
                            3 => {
                                (*controller).MarkVmInterrupt(FRONT_END_ROOT_VM as i32, 6);
                                queue_options_sound(FRONT_END_SOUND_SELECT);
                                (*controller).SetScreenStateTarget(FRONT_END_OPTIONS_CLOSING);
                            }
                            _ => {}
                        }
                    }
                }
            }
            FRONT_END_OPTIONS_CLOSING => {
                if (*controller).stateTimer.current >= 10 {
                    let cursor = &mut (*controller).cursor as *mut FrontEndCursorView;
                    match (*cursor).current {
                        3 => {
                            (*controller).SetScreenTarget(FRONT_END_SCREEN_KEY_CONFIG);
                            (*cursor).Push();
                        }
                        5 => {
                            (*controller).InterruptVmNowTwo(0x5a);
                            (*controller).InterruptVmNowTwo(0x5b);
                            (*controller).SetScreenTarget(FRONT_END_SCREEN_MAIN_MENU_RETURN);
                            (*cursor).Pop();
                        }
                        _ => {}
                    }
                }
            }
            _ => {}
        }
        1
    }

    // FrontEnd.cpp: FrontEndControllerView::RefreshOptionsDisplay (0x0042E5A0)
    pub unsafe fn RefreshOptionsDisplay(&mut self) {
        let this = self as *mut FrontEndControllerView;
        let manager = g_AnmRenderManagerView;

        g_FrontEndSoundBgmVolume = (*get_options_configuration()).bgmVolume as i32;
        FrontEndQueueSoundCommand("SetVol", 8, 0);
        g_FrontEndSoundSfxVolume = (*get_options_configuration()).sfxVolume as i32;

        if g_FrontEndSoundSfxVolume != 0 {
            let mut volume = g_FrontEndSoundBgmVolume as f32 / 100.0f32;
            volume = 1.0f32 - volume;
            volume *= volume;
            volume *= volume;
            volume = 1.0f32 - volume;
            g_FrontEndSoundBgmAttenuation =
                -5000 - (-5000.0f32 * volume) as i32;
        } else {
            g_FrontEndSoundBgmAttenuation = -10000;
        }

        let bgm = (*get_options_configuration()).bgmVolume as i32;
        let sfx = (*get_options_configuration()).sfxVolume as i32;

        let mut vm = find_options_child_vm(this, manager, 0x25);
        if !vm.is_null() {
            front_end_set_sprite(vm, bgm / 100 + 0x33);
        }
        vm = find_options_child_vm(this, manager, 0x26);
        if !vm.is_null() {
            front_end_set_sprite(vm, bgm / 10 % 10 + 0x33);
        }
        vm = find_options_child_vm(this, manager, 0x27);
        if !vm.is_null() {
            front_end_set_sprite(vm, bgm % 10 + 0x33);
        }
        vm = find_options_child_vm(this, manager, 0x29);
        if !vm.is_null() {
            front_end_set_sprite(vm, bgm / 100 + 0x3d);
        }
        vm = find_options_child_vm(this, manager, 0x2a);
        if !vm.is_null() {
            front_end_set_sprite(vm, bgm / 10 % 10 + 0x3d);
        }
        vm = find_options_child_vm(this, manager, 0x2b);
        if !vm.is_null() {
            front_end_set_sprite(vm, bgm % 10 + 0x3d);
        }

        vm = find_options_child_vm(this, manager, 0x2d);
        if !vm.is_null() {
            front_end_set_sprite(vm, sfx / 100 + 0x33);
        }
        vm = find_options_child_vm(this, manager, 0x2e);
        if !vm.is_null() {
            front_end_set_sprite(vm, sfx / 10 % 10 + 0x33);
        }
        vm = find_options_child_vm(this, manager, 0x2f);
        if !vm.is_null() {
            front_end_set_sprite(vm, sfx % 10 + 0x33);
        }
        vm = find_options_child_vm(this, manager, 0x31);
        if !vm.is_null() {
            front_end_set_sprite(vm, sfx / 100 + 0x3d);
        }
        vm = find_options_child_vm(this, manager, 0x32);
        if !vm.is_null() {
            front_end_set_sprite(vm, sfx / 10 % 10 + 0x3d);
        }
        vm = find_options_child_vm(this, manager, 0x33);
        if !vm.is_null() {
            front_end_set_sprite(vm, sfx % 10 + 0x3d);
        }

        if bgm < 10 {
            set_option_draw(this, manager, 0x25, 0);
            set_option_draw(this, manager, 0x26, 0);
            set_option_draw(this, manager, 0x29, 0);
            set_option_draw(this, manager, 0x2a, 0);
        } else if bgm < 100 {
            set_option_draw(this, manager, 0x25, 0);
            set_option_draw(this, manager, 0x26, 1);
            set_option_draw(this, manager, 0x29, 0);
            set_option_draw(this, manager, 0x2a, 1);
        } else {
            set_option_draw(this, manager, 0x25, 1);
            set_option_draw(this, manager, 0x26, 1);
            set_option_draw(this, manager, 0x29, 1);
            set_option_draw(this, manager, 0x2a, 1);
        }

        if sfx < 10 {
            set_option_draw(this, manager, 0x2d, 0);
            set_option_draw(this, manager, 0x2e, 0);
            set_option_draw(this, manager, 0x31, 0);
            set_option_draw(this, manager, 0x32, 0);
        } else if sfx < 100 {
            set_option_draw(this, manager, 0x2d, 0);
            set_option_draw(this, manager, 0x2e, 1);
            set_option_draw(this, manager, 0x31, 0);
            set_option_draw(this, manager, 0x32, 1);
        } else {
            set_option_draw(this, manager, 0x2d, 1);
            set_option_draw(this, manager, 0x2e, 1);
            set_option_draw(this, manager, 0x31, 1);
            set_option_draw(this, manager, 0x32, 1);
        }
    }
}

// ---------------------------------------------------------------------------
// Key config screen
// ---------------------------------------------------------------------------

unsafe fn select_key_config_item(cursor: *mut FrontEndCursorView, index: i32) {
    if (*cursor).count != 0 {
        (*cursor).current = if index >= (*cursor).count {
            (*cursor).count - 1
        } else {
            index
        };
    } else {
        (*cursor).current = 0;
    }
}

unsafe fn run_key_config_cursor(controller: *mut FrontEndControllerView) {
    let manager = g_AnmRenderManagerView;
    if manager.is_null() {
        return;
    }
    let id = AnmVmIdView::from_value((*controller).vmIds[FRONT_END_KEY_CONFIG_ROOT_VM].value);
    (*manager).SetVmPendingInterruptAndExecute(id, 3);
}

unsafe fn handle_key_config_input(controller: *mut FrontEndControllerView) {
    let restore_bindings = 5i32;
    let exit_bindings = 6i32;

    let cursor = &mut (*controller).cursor as *mut FrontEndCursorView;
    (*cursor).previous = (*cursor).current;
    if FrontEndInputIsRepeated(&g_FrontEndInput, FRONT_END_INPUT_UP) != 0 {
        (*cursor).Move(-1);
    }
    if FrontEndInputIsRepeated(&g_FrontEndInput, FRONT_END_INPUT_DOWN) != 0 {
        (*cursor).Move(1);
    }

    if (*cursor).previous != (*cursor).current {
        FrontEndPlaySound(FRONT_END_SOUND_MOVE);
        run_key_config_cursor(controller);
        (*controller).MarkVmInterrupt(
            FRONT_END_KEY_CONFIG_ROOT_VM as i32,
            ((*cursor).current + 7) as i16,
        );
    }

    let state = FrontEndGetControllerState(0);
    let buttons = state as *const i8 as *const u8;
    for button in 0..FRONT_END_CONTROLLER_BUTTON_COUNT {
        if (*buttons.add(button as usize) & 0x80u8) != 0 {
            if (*cursor).current <= FRONT_END_KEY_CONFIG_BINDING_COUNT - 1 {
                (*controller).AssignKeyConfigBinding((*cursor).current, button);
            }
            break;
        }
    }

    if (g_FrontEndInput.pressed & FRONT_END_INPUT_CANCEL) != 0
        && (*cursor).current == exit_bindings
    {
        load_key_config_bindings(controller);
    } else {
        if ((g_FrontEndInput.pressed as u32) & FRONT_END_INPUT_CONFIRM as u32) == 0 {
            return;
        }
        match (*cursor).current {
            x if x == restore_bindings => {
                load_key_config_bindings(controller);
                FrontEndPlaySound(FRONT_END_SOUND_SELECT);
                return;
            }
            x if x == exit_bindings => {
                commit_key_config_bindings(controller);
            }
            _ => return,
        }
    }

    FrontEndPlaySound(FRONT_END_SOUND_CANCEL);
    (*controller).MarkVmInterrupt(FRONT_END_KEY_CONFIG_ROOT_VM as i32, 6);
    (*controller).SetScreenStateTarget(FRONT_END_KEY_CONFIG_CLOSING);
}

impl FrontEndControllerView {
    // FrontEnd.cpp: FrontEndControllerView::UpdateKeyConfig (0x0042F540)
    pub unsafe fn UpdateKeyConfig(controller: *mut FrontEndControllerView) -> i32 {
        match (*controller).screenState {
            FRONT_END_KEY_CONFIG_INITIALIZE => {
                (*controller).cursor.count = 7;
                select_key_config_item(
                    &mut (*controller).cursor as *mut FrontEndCursorView,
                    0,
                );
                (*controller).CreateVm(FRONT_END_KEY_CONFIG_ROOT_VM as i32);
                (*controller).SetScreenStateTarget(FRONT_END_KEY_CONFIG_OPENING);
                load_key_config_bindings(controller);
                if (*controller).stateTimer.current > 6 {
                    (*controller).SetScreenStateTarget(FRONT_END_KEY_CONFIG_ACTIVE);
                    run_key_config_cursor(controller);
                    (*controller).MarkVmInterrupt(
                        FRONT_END_KEY_CONFIG_ROOT_VM as i32,
                        ((*controller).cursor.current + 0x11) as i16,
                    );
                }
            }
            FRONT_END_KEY_CONFIG_OPENING => {
                if (*controller).stateTimer.current > 6 {
                    (*controller).SetScreenStateTarget(FRONT_END_KEY_CONFIG_ACTIVE);
                    run_key_config_cursor(controller);
                    (*controller).MarkVmInterrupt(
                        FRONT_END_KEY_CONFIG_ROOT_VM as i32,
                        ((*controller).cursor.current + 0x11) as i16,
                    );
                }
            }
            FRONT_END_KEY_CONFIG_ACTIVE => {
                handle_key_config_input(controller);
            }
            FRONT_END_KEY_CONFIG_CLOSING => {
                if (*controller).stateTimer.current >= 10 {
                    (*controller).SetScreenTarget(FRONT_END_SCREEN_OPTIONS);
                    (*controller).cursor.Pop();
                }
            }
            _ => {}
        }
        1
    }

    // FrontEnd.cpp: FrontEndControllerView::RefreshKeyConfigDisplay (0x0042F8B0)
    pub unsafe fn RefreshKeyConfigDisplay(&mut self) {
        let this = self as *mut FrontEndControllerView;
        let manager = g_AnmRenderManagerView;
        // (scriptIndex, bindingIndex, digitKind: 0 = /10, 1 = %10)
        let entries: [(i16, usize, u8); 20] = [
            (0x43, FRONT_END_KEY_CONFIG_SHOT, 0),
            (0x44, FRONT_END_KEY_CONFIG_SHOT, 1),
            (0x4d, FRONT_END_KEY_CONFIG_SHOT, 0),
            (0x4e, FRONT_END_KEY_CONFIG_SHOT, 1),
            (0x45, FRONT_END_KEY_CONFIG_BOMB, 0),
            (0x46, FRONT_END_KEY_CONFIG_BOMB, 1),
            (0x4f, FRONT_END_KEY_CONFIG_BOMB, 0),
            (0x50, FRONT_END_KEY_CONFIG_BOMB, 1),
            (0x47, FRONT_END_KEY_CONFIG_FOCUS, 0),
            (0x48, FRONT_END_KEY_CONFIG_FOCUS, 1),
            (0x51, FRONT_END_KEY_CONFIG_FOCUS, 0),
            (0x52, FRONT_END_KEY_CONFIG_FOCUS, 1),
            (0x49, FRONT_END_KEY_CONFIG_MENU, 0),
            (0x4a, FRONT_END_KEY_CONFIG_MENU, 1),
            (0x53, FRONT_END_KEY_CONFIG_MENU, 0),
            (0x54, FRONT_END_KEY_CONFIG_MENU, 1),
            (0x4b, FRONT_END_KEY_CONFIG_SKIP, 0),
            (0x4c, FRONT_END_KEY_CONFIG_SKIP, 1),
            (0x55, FRONT_END_KEY_CONFIG_SKIP, 0),
            (0x56, FRONT_END_KEY_CONFIG_SKIP, 1),
        ];
        for &(script, binding, digit) in entries.iter() {
            let vm = find_key_config_child_vm(this, manager, script);
            if !vm.is_null() {
                let value = (*this).keyConfigBindings[binding] as i32;
                let sprite = if digit == 0 { value / 10 } else { value % 10 };
                front_end_set_sprite(vm, sprite + 0x33);
            }
        }
    }

    // FrontEnd.cpp: FrontEndControllerView::AssignKeyConfigBinding (0x00430250)
    pub unsafe fn AssignKeyConfigBinding(&mut self, bindingIndex: i32, controllerButton: i32) {
        let idx = bindingIndex as usize;
        if idx >= self.keyConfigBindings.len() {
            return;
        }
        let previousBinding = self.keyConfigBindings[idx];
        if previousBinding as i32 == controllerButton {
            return;
        }

        if idx != FRONT_END_KEY_CONFIG_SHOT
            && self.keyConfigBindings[FRONT_END_KEY_CONFIG_SHOT] as i32 == controllerButton
        {
            self.keyConfigBindings[FRONT_END_KEY_CONFIG_SHOT] = previousBinding;
        }
        if idx != FRONT_END_KEY_CONFIG_BOMB
            && self.keyConfigBindings[FRONT_END_KEY_CONFIG_BOMB] as i32 == controllerButton
        {
            self.keyConfigBindings[FRONT_END_KEY_CONFIG_BOMB] = self.keyConfigBindings[idx];
        }
        if idx != FRONT_END_KEY_CONFIG_FOCUS
            && self.keyConfigBindings[FRONT_END_KEY_CONFIG_FOCUS] as i32 == controllerButton
        {
            self.keyConfigBindings[FRONT_END_KEY_CONFIG_FOCUS] = self.keyConfigBindings[idx];
        }
        if idx != FRONT_END_KEY_CONFIG_MENU
            && self.keyConfigBindings[FRONT_END_KEY_CONFIG_MENU] as i32 == controllerButton
        {
            self.keyConfigBindings[FRONT_END_KEY_CONFIG_MENU] = self.keyConfigBindings[idx];
        }
        if idx != FRONT_END_KEY_CONFIG_SKIP
            && self.keyConfigBindings[FRONT_END_KEY_CONFIG_SKIP] as i32 == controllerButton
        {
            self.keyConfigBindings[FRONT_END_KEY_CONFIG_SKIP] = self.keyConfigBindings[idx];
        }

        self.keyConfigBindings[idx] = controllerButton as i16;
        self.RefreshKeyConfigDisplay();
        FrontEndPlaySound(FRONT_END_SOUND_SELECT);
    }
}

// ---------------------------------------------------------------------------
// Difficulty / Character / ShotType / Stage
// ---------------------------------------------------------------------------

unsafe fn stop_confirmed_difficulty_child(controller: *mut FrontEndControllerView, rootIndex: usize) {
    if g_ReplayDifficulty < 4 {
        let mut child = (*controller).vmIds[rootIndex]
            .FindChild((*controller).cursor.current + 0x6d);
        child.SetInterrupt(2);
    } else {
        let mut root = AnmVmIdView::from_value((*controller).vmIds[rootIndex].value);
        let child = find_animation_child(&mut root, 0x71);
        (*controller).vmIds[rootIndex].value = root.value;
        child.SetInterrupt(2);
    }
}

impl FrontEndControllerView {
    // FrontEnd.cpp: UpdateDifficulty (target 0x00430320)
    pub unsafe fn UpdateDifficulty(controller: *mut FrontEndControllerView) -> i32 {
        let rootIndex = (0x77 + if g_ReplayDifficulty >= 4 { 1 } else { 0 }) as usize;
        let manager = g_AnmRenderManagerView;
        match (*controller).screenState {
            FRONT_END_SELECTION_INITIALIZE => {
                let vm5e = if manager.is_null() {
                    null_mut()
                } else {
                    (*manager).FindVm(AnmVmIdView::from_value(
                        (*controller).vmIds[0x5e].value,
                    ))
                };
                if vm5e.is_null() {
                    (*controller).CreateVm(0x5e);
                    let ascii = g_AsciiManagerView;
                    if !ascii.is_null() {
                        let resource = (*ascii).asciiAnm;
                        if !resource.is_null() {
                            let created = (*resource).CreateVmVariant0(8, FRONT_END_RENDER_LAYER);
                            (*controller).difficultyAuxVmId.value = created.value;
                        }
                    }
                }
                (*controller).cursor.count = if g_ReplayDifficulty < 4 { 4 } else { 1 };
                DeleteVm(controller, rootIndex as i32);
                (*controller).CreateVm(rootIndex as i32);
                if !manager.is_null() {
                    let id = AnmVmIdView::from_value((*controller).vmIds[rootIndex].value);
                    (*manager).SetVmPendingInterruptAndExecute(id, 3);
                }
                (*controller).MarkVmInterrupt(
                    rootIndex as i32,
                    ((*controller).cursor.current + 0x11) as i16,
                );
                (*controller).CreateVm(0x62);
                (*controller).SetScreenStateTarget(FRONT_END_SELECTION_OPENING);
                if (*controller).stateTimer.current > 6 {
                    (*controller).SetScreenStateTarget(FRONT_END_SELECTION_ACTIVE);
                }
            }
            FRONT_END_SELECTION_OPENING => {
                if (*controller).stateTimer.current > 6 {
                    (*controller).SetScreenStateTarget(FRONT_END_SELECTION_ACTIVE);
                }
            }
            FRONT_END_SELECTION_ACTIVE => {
                if g_ReplayDifficulty < 4 {
                    let cursor = &mut (*controller).cursor as *mut FrontEndCursorView;
                    (*cursor).previous = (*cursor).current;
                    if FrontEndInputIsRepeated(&g_FrontEndInput, FRONT_END_INPUT_UP) != 0 {
                        (*cursor).Move(-1);
                    }
                    if FrontEndInputIsRepeated(&g_FrontEndInput, FRONT_END_INPUT_DOWN) != 0 {
                        (*cursor).Move(1);
                    }
                    if (*cursor).previous != (*cursor).current {
                        FrontEndPlaySound(FRONT_END_SOUND_MOVE);
                        (*controller).InterruptVmNowThree(rootIndex as i32);
                        (*controller).MarkVmInterrupt(
                            rootIndex as i32,
                            ((*cursor).current + 7) as i16,
                        );
                    }
                }
                let pressed = read_replay_menu_pressed_input();
                if (pressed & FRONT_END_INPUT_CANCEL as u32) != 0 {
                    (*controller).SetScreenStateTarget(FRONT_END_SELECTION_CLOSING);
                    FrontEndPlaySound(FRONT_END_SOUND_CANCEL);
                    DeleteVm(controller, rootIndex as i32);
                } else if (pressed & FRONT_END_INPUT_CONFIRM as u32) != 0 {
                    (*controller).MarkVmInterrupt(rootIndex as i32, 6);
                    stop_confirmed_difficulty_child(controller, rootIndex);
                    (*controller).SetScreenStateTarget(FRONT_END_SELECTION_CONFIRMED);
                    FrontEndPlaySound(FRONT_END_SOUND_SELECT);
                }
            }
            FRONT_END_SELECTION_CONFIRMED => {
                if (*controller).stateTimer.current >= 14 {
                    DeleteVm(controller, 0x62);
                    (*controller).SetScreenTarget(FRONT_END_SCREEN_CHARACTER);
                    if g_ReplayDifficulty < 4 {
                        set_front_end_difficulty((*controller).cursor.current);
                    }
                    (*controller).cursor.Push();
                    (*controller).cursor.count = 2;
                    (*controller).cursor.SetCurrent(crate::GameScoreState::g_GameScoreState.history.statisticsGroupA);
                }
            }
            FRONT_END_SELECTION_CLOSING => {
                if (*controller).stateTimer.current >= 6 {
                    DeleteVm(controller, 0x62);
                    (*controller).MarkVmInterrupt(0x5a, 8);
                    (*controller).MarkVmInterrupt(0x5b, 8);
                    DeleteVm(controller, 0x5e);
                    EnemyMarkPendingInterrupt(&mut (*controller).difficultyAuxVmId.value);
                    (*controller).SetScreenTarget(FRONT_END_SCREEN_MAIN_MENU_RETURN);
                    if g_ReplayDifficulty < 4 {
                        set_front_end_difficulty((*controller).cursor.current);
                    } else {
                        let saved = (*controller).savedDifficulty;
                        set_front_end_difficulty(saved);
                    }
                    (*controller).cursor.Pop();
                }
            }
            _ => {}
        }
        1
    }

    // FrontEnd.cpp: UpdateCharacter (target 0x004306A0)
    pub unsafe fn UpdateCharacter(controller: *mut FrontEndControllerView) -> i32 {
        let manager = g_AnmRenderManagerView;
        match (*controller).screenState {
            FRONT_END_SELECTION_INITIALIZE => {
                (*controller).cursor.count = 2;
                if g_ReplayDifficulty == 4 {
                    let profile = front_end_profile_ptr();
                    if *profile.add(0x1d888) == 0
                        && *profile.add(0x1d889) == 0
                        && *profile.add(0x1d88a) == 0
                    {
                        if (*controller).cursor.current == 0 {
                            (*controller).cursor.Select(1);
                        }
                        (*controller).cursor.DisableEntry(0);
                    }
                    if *profile.add(0x1d88b) == 0
                        && *profile.add(0x1d88c) == 0
                        && *profile.add(0x1d88d) == 0
                    {
                        if (*controller).cursor.current == 1 {
                            (*controller).cursor.Select(0);
                        }
                        (*controller).cursor.DisableEntry(1);
                    }
                }

                (*controller).CreateVm(0x63);
                DeleteVm(controller, 0x7d);
                (*controller).CreateVm(0x7d);
                if !manager.is_null() {
                    let id = AnmVmIdView::from_value((*controller).vmIds[0x7d].value);
                    (*manager).SetVmPendingInterruptAndExecute(id, 3);
                }
                (*controller).MarkVmInterrupt(
                    0x7d,
                    ((*controller).cursor.current + 0x11) as i16,
                );
                (*controller).SetScreenStateTarget(FRONT_END_SELECTION_OPENING);
                if (*controller).stateTimer.current > 6 {
                    (*controller).SetScreenStateTarget(FRONT_END_SELECTION_ACTIVE);
                }
            }
            FRONT_END_SELECTION_OPENING => {
                if (*controller).stateTimer.current > 6 {
                    (*controller).SetScreenStateTarget(FRONT_END_SELECTION_ACTIVE);
                }
            }
            FRONT_END_SELECTION_ACTIVE => {
                let cursor = &mut (*controller).cursor as *mut FrontEndCursorView;
                (*cursor).previous = (*cursor).current;
                if (g_FrontEndInput.pressed & FRONT_END_INPUT_LEFT) != 0
                    || (g_FrontEndInput.repeated & FRONT_END_INPUT_LEFT) != 0
                {
                    (*cursor).Move(-1);
                }
                if (g_FrontEndInput.pressed & FRONT_END_INPUT_RIGHT) != 0
                    || (g_FrontEndInput.repeated & FRONT_END_INPUT_RIGHT) != 0
                {
                    (*cursor).Move(1);
                }
                if (*cursor).previous != (*cursor).current {
                    FrontEndPlaySound(FRONT_END_SOUND_MOVE);
                    (*controller).InterruptVmNowThree(0x7d);
                    (*controller).MarkVmInterrupt(0x7d, ((*cursor).current + 7) as i16);
                }
                let pressed = read_replay_menu_pressed_input();
                if (pressed & FRONT_END_INPUT_CANCEL as u32) != 0 {
                    (*controller).SetScreenStateTarget(FRONT_END_SELECTION_CLOSING);
                    FrontEndPlaySound(FRONT_END_SOUND_CANCEL);
                } else if (pressed & FRONT_END_INPUT_CONFIRM as u32) != 0 {
                    let root = &mut (*controller).vmIds[0x7d];
                    {
                        let cur = (*cursor).current;
                        let mut child = root.FindChild(cur + 0x79);
                        child.SetInterrupt(6);
                    }
                    {
                        let cur = (*cursor).current;
                        let mut child = root.FindChild(cur + 0x7b);
                        child.SetInterrupt(6);
                    }
                    {
                        let cur = (*cursor).current;
                        let mut child = root.FindChild(0x7a - cur);
                        child.SetInterrupt(1);
                    }
                    {
                        let cur = (*cursor).current;
                        let mut child = root.FindChild(0x7c - cur);
                        child.SetInterrupt(1);
                    }
                    FrontEndPlaySound(FRONT_END_SOUND_SELECT);
                    (*controller).SetScreenStateTarget(FRONT_END_SELECTION_CONFIRMED);
                }
            }
            FRONT_END_SELECTION_CONFIRMED => {
                if (*controller).stateTimer.current >= 14 {
                    DeleteVm(controller, 0x63);
                    (*controller).SetScreenTarget(FRONT_END_SCREEN_SHOT_TYPE);
                    let selected = (*controller).cursor.current;
                    let previous = crate::GameScoreState::g_GameScoreState.history.statisticsGroupA;
                    crate::GameScoreState::g_GameScoreState.history.statisticsGroupA = selected;
                    (*controller).cursor.Push();
                    (*controller).cursor.count = 3;
                    if previous != selected {
                        (*controller).cursor.Select(0);
                    } else {
                        (*controller).cursor.SetCurrent(crate::GameScoreState::g_GameScoreState.history.statisticsGroupB);
                    }
                }
            }
            FRONT_END_SELECTION_CLOSING => {
                if (*controller).stateTimer.current >= 6 {
                    DeleteVm(controller, 0x7d);
                    DeleteVm(controller, 0x63);
                    (*controller).SetScreenTarget(FRONT_END_SCREEN_DIFFICULTY);
                    crate::GameScoreState::g_GameScoreState.history.statisticsGroupA = (*controller).cursor.current;
                    (*controller).cursor.Pop();
                }
            }
            _ => {}
        }
        1
    }
}

unsafe fn hide_uncleared_shot_mark(controller: *mut FrontEndControllerView, shot: i32) {
    let character = crate::GameScoreState::g_GameScoreState
        .history
        .statisticsGroupA;
    let record = (character as u32)
        .wrapping_mul(0x329du32)
        .wrapping_add(g_ReplayDifficulty as u32);
    let profile = front_end_profile_ptr();
    let clearsPtr = profile.add(
        0x4d0u32
            .wrapping_add((shot as u32).wrapping_mul(0x437cu32))
            .wrapping_add(record.wrapping_mul(4u32)) as usize,
    ) as *const i32;
    if *clearsPtr == 0 {
        let rootIndex = (character + 0x96) as usize;
        let mut root = AnmVmIdView::from_value((*controller).vmIds[rootIndex].value);
        let child = find_animation_child(&mut root, character * 3 + 0x8a + shot);
        (*controller).vmIds[rootIndex].value = root.value;
        child.ClearFlag2();
    }
}

impl FrontEndControllerView {
    // FrontEnd.cpp: UpdateShotType (target 0x00430A60)
    pub unsafe fn UpdateShotType(controller: *mut FrontEndControllerView) -> i32 {
        let character = crate::GameScoreState::g_GameScoreState
            .history
            .statisticsGroupA;
        let manager = g_AnmRenderManagerView;
        match (*controller).screenState {
            FRONT_END_SELECTION_INITIALIZE => {
                (*controller).cursor.count = 3;
                if g_ReplayDifficulty == 4 {
                    let profile = front_end_profile_ptr();
                    let base = (character * 3 + 0x1d888) as usize;
                    if *profile.add(base) == 0 {
                        if (*controller).cursor.current == 0 {
                            if *profile.add(base + 1) != 0 {
                                (*controller).cursor.Select(1);
                            } else {
                                (*controller).cursor.Select(2);
                            }
                        }
                        (*controller).cursor.DisableEntry(0);
                    }
                    if *profile.add(base + 1) == 0 {
                        if (*controller).cursor.current == 1 {
                            if *profile.add(base) != 0 {
                                (*controller).cursor.Select(0);
                            } else {
                                (*controller).cursor.Select(2);
                            }
                        }
                        (*controller).cursor.DisableEntry(1);
                    }
                    let selectedCharacter = character;
                    if *profile.add((selectedCharacter * 3 + 0x1d88a) as usize) == 0 {
                        if (*controller).cursor.current == 2 {
                            if *profile.add(base) != 0 {
                                (*controller).cursor.Select(0);
                            } else {
                                (*controller).cursor.Select(1);
                            }
                        }
                        (*controller).cursor.DisableEntry(2);
                    }
                }

                (*controller).CreateVm(0x64);
                DeleteVm(controller, character + 0x96);
                (*controller).CreateVm(character + 0x96);
                if !manager.is_null() {
                    let id = AnmVmIdView::from_value(
                        (*controller).vmIds[(character + 0x96) as usize].value,
                    );
                    (*manager).SetVmPendingInterruptAndExecute(id, 3);
                }
                (*controller).MarkVmInterrupt(
                    character + 0x96,
                    ((*controller).cursor.current + 0x11) as i16,
                );
                (*controller).SetScreenStateTarget(FRONT_END_SELECTION_OPENING);
                hide_uncleared_shot_mark(controller, 0);
                hide_uncleared_shot_mark(controller, 1);
                hide_uncleared_shot_mark(controller, 2);
                if (*controller).stateTimer.current > 6 {
                    (*controller).SetScreenStateTarget(FRONT_END_SELECTION_ACTIVE);
                }
            }
            FRONT_END_SELECTION_OPENING => {
                if (*controller).stateTimer.current > 6 {
                    (*controller).SetScreenStateTarget(FRONT_END_SELECTION_ACTIVE);
                }
            }
            FRONT_END_SELECTION_ACTIVE => {
                let cursor = &mut (*controller).cursor as *mut FrontEndCursorView;
                (*cursor).previous = (*cursor).current;
                if (g_FrontEndInput.pressed & FRONT_END_INPUT_UP) != 0
                    || (g_FrontEndInput.repeated & FRONT_END_INPUT_UP) != 0
                {
                    (*cursor).Move(-1);
                }
                if (g_FrontEndInput.pressed & FRONT_END_INPUT_DOWN) != 0
                    || (g_FrontEndInput.repeated & FRONT_END_INPUT_DOWN) != 0
                {
                    (*cursor).Move(1);
                }
                if (*cursor).previous != (*cursor).current {
                    FrontEndPlaySound(FRONT_END_SOUND_MOVE);
                    (*controller).InterruptVmNowThree(character + 0x96);
                    (*controller).MarkVmInterrupt(
                        character + 0x96,
                        ((*cursor).current + 7) as i16,
                    );
                }
                let pressed = read_replay_menu_pressed_input();
                if (pressed & FRONT_END_INPUT_CANCEL as u32) != 0 {
                    (*controller).SetScreenStateTarget(FRONT_END_SELECTION_CLOSING);
                    FrontEndPlaySound(FRONT_END_SOUND_CANCEL);
                } else if (pressed & FRONT_END_INPUT_CONFIRM as u32) != 0 {
                    (*controller).SetScreenStateTarget(FRONT_END_SELECTION_CONFIRMED);
                    FrontEndPlaySound(FRONT_END_SOUND_SELECT);
                    let idx = (character + 0x96) as usize;
                    let mut root =
                        AnmVmIdView::from_value((*controller).vmIds[idx].value);
                    let child = find_animation_child(
                        &mut root,
                        (*cursor).current + (character * 3 + 0x3f) * 2,
                    );
                    (*controller).vmIds[idx].value = root.value;
                    child.SetInterrupt(6);
                }
            }
            FRONT_END_SELECTION_CONFIRMED => {
                if (*controller).stateTimer.current == 10 {
                    if (g_GameRuntimeFlags & 0x10) == 0 {
                        let ascii = g_AsciiManagerView;
                        if !ascii.is_null() {
                            (*ascii).EnsureSelectionVm(480.0f32, 392.0f32);
                        }
                        crate::TransitionEffect::StageCreateTransitionEffect(
                            0x2b, 5, 0x20, 0, 0, 0,
                        );
                    } else {
                        crate::GameScoreState::g_GameScoreState
                            .history
                            .statisticsGroupB = (*controller).cursor.current;
                        (*controller).cursor.Push();
                        DeleteVm(controller, 0x64);
                        (*controller).SetScreenTarget(FRONT_END_SCREEN_STAGE);
                    }
                }
                if (*controller).stateTimer.current >= 40 {
                    crate::GameScoreState::g_GameScoreState
                        .history
                        .statisticsGroupB = (*controller).cursor.current;
                    (*controller).cursor.Push();
                    if (g_GameRuntimeFlags & 0x10) == 0 {
                        (*controller).SetScreenTarget(FRONT_END_SCREEN_START_GAME);
                        if g_ReplayDifficulty < 4 {
                            g_FrontEndSelectedStageRecord =
                                crate::GameStageDescriptor::stage_route_record_ptr(1)
                                    as *mut c_void;
                            crate::GameScoreState::g_GameScoreState.selectedStage = 1;
                            crate::FrontEnd::g_FrontEndSelectedStageMirror = 1;
                        } else {
                            g_FrontEndSelectedStageRecord =
                                crate::GameStageDescriptor::stage_route_record_ptr(
                                    crate::GameStageDescriptor::FRONT_END_DEFAULT_SCORE_FORMAT_RECORD,
                                ) as *mut c_void;
                            crate::GameScoreState::g_GameScoreState.selectedStage = 7;
                            crate::FrontEnd::g_FrontEndSelectedStageMirror = 7;
                        }
                        g_MainSupervisorView.nextGameMode = 7;
                        GameQueueScaledSoundCommand(6.0f32);
                    } else {
                        DeleteVm(controller, 0x64);
                        (*controller).SetScreenTarget(FRONT_END_SCREEN_STAGE);
                    }
                }
            }
            FRONT_END_SELECTION_CLOSING => {
                if (*controller).stateTimer.current >= 6 {
                    DeleteVm(controller, character + 0x96);
                    DeleteVm(controller, 0x64);
                    (*controller).SetScreenTarget(FRONT_END_SCREEN_CHARACTER);
                    (*controller).cursor.Pop();
                }
            }
            _ => {}
        }
        1
    }
}

unsafe fn select_practice_stage_cursor(cursor: *mut FrontEndCursorView, index: i32) {
    let count = (*cursor).count;
    if count != 0 {
        (*cursor).current = if index >= count {
            count - 1
        } else if index < 0 {
            0
        } else {
            index
        };
    } else {
        (*cursor).current = index;
    }
}

impl FrontEndControllerView {
    // FrontEnd.cpp: UpdateStage (target 0x00430FF0)
    pub unsafe fn UpdateStage(controller: *mut FrontEndControllerView) -> i32 {
        match (*controller).screenState {
            FRONT_END_SELECTION_INITIALIZE => {
                (*controller).cursor.count = 6;
                select_practice_stage_cursor(
                    &mut (*controller).cursor as *mut FrontEndCursorView,
                    g_FrontEndStageCursor,
                );
                (*controller).CreateVm(0x6a);
                let characterSlot = crate::GameScoreState::g_GameScoreState.history.statisticsGroupA + 0x6b;
                (*controller).CreateVm(characterSlot);
                (*controller).SetScreenStateTarget(FRONT_END_SELECTION_OPENING);
                if (*controller).stateTimer.current > 10 {
                    (*controller).SetScreenStateTarget(FRONT_END_SELECTION_ACTIVE);
                }
            }
            FRONT_END_SELECTION_OPENING => {
                if (*controller).stateTimer.current > 10 {
                    (*controller).SetScreenStateTarget(FRONT_END_SELECTION_ACTIVE);
                }
            }
            FRONT_END_SELECTION_ACTIVE => {
                let cursor = &mut (*controller).cursor as *mut FrontEndCursorView;
                (*cursor).previous = (*cursor).current;
                if (g_FrontEndInput.pressed & FRONT_END_INPUT_UP) != 0
                    || (g_FrontEndInput.repeated & FRONT_END_INPUT_UP) != 0
                {
                    (*cursor).Move(-1);
                }
                if (g_FrontEndInput.pressed & FRONT_END_INPUT_DOWN) != 0
                    || (g_FrontEndInput.repeated & FRONT_END_INPUT_DOWN) != 0
                {
                    (*cursor).Move(1);
                }
                if (*cursor).previous != (*cursor).current {
                    FrontEndPlaySound(FRONT_END_SOUND_MOVE);
                }
                let pressed = read_replay_menu_pressed_input();
                if (pressed & FRONT_END_INPUT_CANCEL as u32) != 0 {
                    (*controller).SetScreenStateTarget(FRONT_END_SELECTION_CLOSING);
                    FrontEndPlaySound(FRONT_END_SOUND_CANCEL);
                    g_FrontEndStageCursor = (*cursor).current;
                } else if (pressed & FRONT_END_INPUT_CONFIRM as u32) != 0 {
                    let profileBase = front_end_profile_ptr() as *mut FrontEndPracticeShotView;
                    let character = crate::GameScoreState::g_GameScoreState.history.statisticsGroupA;
                    let shot = crate::GameScoreState::g_GameScoreState.history.statisticsGroupB;
                    let difficulty = g_ReplayDifficulty;
                    let stage = (*cursor).current;
                    let available = if character >= 0
                        && character < 2
                        && shot >= 0
                        && shot < 3
                        && difficulty >= 0
                        && difficulty < 5
                        && stage >= 0
                        && stage < 6
                    {
                        (*profileBase.add((character * 3 + shot) as usize))
                            .stages[difficulty as usize][stage as usize]
                            .available
                    } else {
                        0
                    };
                    if available == 0 {
                        FrontEndPlaySound(0x25);
                    } else {
                        (*controller).SetScreenStateTarget(FRONT_END_SELECTION_CONFIRMED);
                        FrontEndPlaySound(FRONT_END_SOUND_SELECT);
                    }
                    g_FrontEndStageCursor = (*cursor).current;
                    g_FrontEndStageShortcut = 0;
                    let mut keyboard = InputKeyboardSnapshotView;
                    let read = keyboard.ReadKeyboardState(&mut g_FrontEndStageKeyboardState);
                    if read == 0 {
                        let keys = *&g_FrontEndStageKeyboardState;
                        let targets = [
                            (b'1', 1),
                            (b'2', 2),
                            (b'3', 3),
                            (b'4', 4),
                            (b'5', 5),
                            (b'6', 6),
                            (b'7', 7),
                            (b'8', 8),
                            (b'9', 9),
                        ];
                        for &(ch, shortcut) in targets.iter() {
                            if (keys[ch as usize] & 0x80) != 0 {
                                g_FrontEndStageShortcut = shortcut;
                                break;
                            }
                        }
                    } else {
                        let keys = *&g_FrontEndStageKeyboardState;
                        for vk in 2..11usize {
                            if (keys[vk] & 0x80) != 0 {
                                g_FrontEndStageShortcut = (vk - 1) as i32;
                                break;
                            }
                        }
                    }
                }
            }
            FRONT_END_SELECTION_CONFIRMED => {
                if (*controller).stateTimer.current == 10 {
                    let ascii = g_AsciiManagerView;
                    if !ascii.is_null() {
                        (*ascii).EnsureSelectionVm(480.0f32, 392.0f32);
                    }
                    crate::TransitionEffect::StageCreateTransitionEffect(0x2b, 5, 0x20, 0, 0, 0);
                }
                if (*controller).stateTimer.current >= 40 {
                    let cursor = &mut (*controller).cursor as *mut FrontEndCursorView;
                    (*cursor).Push();
                    (*controller).SetScreenTarget(FRONT_END_SCREEN_START_GAME);
                    let stage = (*cursor).current + 1;
                    if stage >= 0 && (stage as usize) < g_ScriptViewerRouteDescriptor.len() {
                        g_FrontEndSelectedStageRecord =
                            crate::GameStageDescriptor::stage_route_record_ptr(stage as usize)
                                as *mut c_void;
                    }
                    crate::GameScoreState::g_GameScoreState.selectedStage = stage;
                    g_FrontEndSelectedStageMirror = stage;
                    GameQueueScaledSoundCommand(6.0f32);
                    g_MainSupervisorView.nextGameMode = 7;
                }
            }
            FRONT_END_SELECTION_CLOSING => {
                if (*controller).stateTimer.current >= 6 {
                    DeleteVm(controller, 0x6a);
                    DeleteVm(controller, 0x6b + crate::GameScoreState::g_GameScoreState.history.statisticsGroupA);
                    (*controller).SetScreenTarget(FRONT_END_SCREEN_SHOT_TYPE);
                    (*controller).cursor.Pop();
                }
            }
            _ => {}
        }
        1
    }
}

unsafe fn get_front_end_stage_score_record(stage: i32) -> *const FrontEndStageScoreRecordView {
    let state = &crate::GameScoreState::g_GameScoreState;
    let groupA = state.history.statisticsGroupA;
    let groupB = state.history.statisticsGroupB;
    let difficulty = crate::ReplayManager::g_ReplayDifficulty;
    let idx = groupA * 3 + groupB;
    let base = front_end_profile_ptr() as *const FrontEndPracticeShotView;
    if idx < 0 || idx >= 6 || difficulty < 0 || difficulty >= 5 {
        return null_mut();
    }
    let stageIdx = if stage >= 1 && stage <= 6 { stage - 1 } else { 0 };
    &(*base.add(idx as usize)).stages[difficulty as usize][stageIdx as usize]
}

impl FrontEndControllerView {
    // FrontEnd.cpp: DrawStageScores (target 0x00431410)
    pub unsafe fn DrawStageScores(&mut self) -> i32 {
        if self.screenState >= FRONT_END_SELECTION_ACTIVE
            && self.screenState <= FRONT_END_SELECTION_CONFIRMED
        {
            let ascii = g_AsciiManagerView;
            if ascii.is_null() {
                return 1;
            }
            (*ascii).drawShadow = 1;
            let mut position = AnmFloat3View::from_xyz(80.0f32, 80.0f32, 0.0f32);

            if self.stateTimer.current >= 10
                || self.screenState == FRONT_END_SELECTION_CONFIRMED
            {
                position.y = 216.0f32;
                position.x = 168.0f32;
                if crate::GameScoreState::g_GameScoreState
                    .history
                    .statisticsGroupA
                    != 0
                {
                    position.x = 296.0f32;
                }

                for stage in 1..7 {
                    let record = get_front_end_stage_score_record(stage);
                    let available = if record.is_null() { 0 } else { (*record).available };
                    if self.cursor.current == stage - 1 {
                        if available != 0 {
                            if self.screenState == FRONT_END_SELECTION_CONFIRMED
                                && self.stateTimer.current % 4 >= 2
                            {
                                (*ascii).color = 0xff000000;
                            } else {
                                (*ascii).color = 0xffffff00;
                            }
                        } else {
                            (*ascii).color = 0xffdfdfdf;
                        }
                    } else {
                        (*ascii).color = 0xff808080;
                    }

                    let stageName = core::str::from_utf8(g_FrontEndStageNames[stage as usize])
                        .unwrap_or("");
                    if available == 0 {
                        let text = format!("{}  ---------", stageName);
                        (*ascii).AddFormatText(&mut position, &text);
                    } else {
                        let score = if record.is_null() { 0 } else { (*record).score };
                        let text = format!("{}  {:08}0", stageName, score);
                        (*ascii).AddFormatText(&mut position, &text);
                    }
                    position.y += 18.0f32;
                }
            }

            (*ascii).color = 0xffffffff;
            (*ascii).drawShadow = 0;
        }
        1
    }
}

// ---------------------------------------------------------------------------
// Replay browser
// ---------------------------------------------------------------------------

fn bytes_at<'a>(table: &'a [&'a [u8]], index: i32) -> &'a [u8] {
    if index >= 0 && (index as usize) < table.len() {
        let entry = table[index as usize];
        match entry.iter().position(|&b| b == 0) {
            Some(end) => &entry[..end],
            None => entry,
        }
    } else {
        b""
    }
}

fn append_replay_header(
    out: &mut Vec<u8>,
    no: i32,
    name: &[u8],
    timestamp: i32,
    character: i32,
    shotType: i32,
    difficulty: i32,
    completion: i32,
    slowRate: f32,
) {
    let date = front_end_localtime(timestamp);
    out.extend_from_slice(format!("No.{:02} ", no).as_bytes());
    out.extend_from_slice(name);
    out.extend_from_slice(
        format!(
            " {:02}/{:02}/{:02} {:02}:{:02} ",
            date.tm_year % 100,
            date.tm_mon + 1,
            date.tm_mday,
            date.tm_hour,
            date.tm_min
        )
        .as_bytes(),
    );
    out.extend_from_slice(bytes_at(&g_ReplayCharacterNames, character * 3 + shotType));
    out.push(b' ');
    out.extend_from_slice(bytes_at(&g_ReplayDifficultyNames, difficulty));
    out.push(b' ');
    out.extend_from_slice(bytes_at(&g_ReplayCompletionNames, completion));
    out.push(b' ');
    out.extend_from_slice(format!("{:2.1}%", slowRate).as_bytes());
}

unsafe fn replay_reset_opening_timer(timer: *mut AnmVmTimerView) {
    (*timer).SetCurrent(0);
}

impl FrontEndControllerView {
    // FrontEnd.cpp: FrontEndControllerView::UpdateReplay (target 0x004315C0)
    pub unsafe fn UpdateReplay(controller: *mut FrontEndControllerView) -> i32 {
        let manager = g_AnmRenderManagerView;
        match (*controller).screenState {
            FRONT_END_REPLAY_INITIALIZE => {
                (*controller).cursor.count = 25;
                FrontEndCursorSetCurrent(
                    g_FrontEndReplayCursor,
                    &mut (*controller).cursor as *mut FrontEndCursorView,
                );
                g_FrontEndReplayCursor = 0;

                let vm5e = if manager.is_null() {
                    null_mut()
                } else {
                    (*manager).FindVm(AnmVmIdView::from_value(
                        (*controller).vmIds[0x5e].value,
                    ))
                };
                if vm5e.is_null() {
                    (*controller).CreateVm(0x5e);
                    let ascii = g_AsciiManagerView;
                    if !ascii.is_null() {
                        let resource = (*ascii).asciiAnm;
                        if !resource.is_null() {
                            let created = (*resource).CreateVmVariant0(8, FRONT_END_RENDER_LAYER);
                            (*controller).difficultyAuxVmId.value = created.value;
                        }
                    }
                }
                (*controller).CreateVm(0x65);
                (*controller).SetScreenStateTarget(FRONT_END_REPLAY_OPENING);

                for i in 0..50 {
                    (*controller).replayFiles[i] = null_mut();
                }
                for replayNumber in 1..=25 {
                    let path = format!("th10_{:02}.rpy", replayNumber);
                    (*controller).replayFiles[(replayNumber - 1) as usize] =
                        ReplayManager::Load(&path);
                }

                let _ = crate::Main::_mkdir("replay");
                _chdir("replay");
                let mut findData = crate::SptTest::WIN32_FIND_DATAA::zeroed();
                let search = crate::SptTest::FindFirstFileA(
                    "th10_ud????.rpy",
                    &mut findData as *mut crate::SptTest::WIN32_FIND_DATAA,
                );
                if search != crate::Platform::INVALID_HANDLE_VALUE {
                    for replayIndex in 25..50 {
                        _chdir("../");
                        let nameBytes = cstr_bytes(findData.cFileName.as_ptr());
                        let name = String::from_utf8_lossy(nameBytes).into_owned();
                        (*controller).replayFiles[replayIndex as usize] =
                            ReplayManager::Load(&name);
                        _chdir("replay");
                        if crate::SptTest::FindNextFileA(
                            search,
                            &mut findData as *mut crate::SptTest::WIN32_FIND_DATAA,
                        ) == 0
                        {
                            break;
                        }
                    }
                }
                crate::SptTest::FindClose(search);
                _chdir("../");
                (*controller).replayListOffset = 0;

                // Opening timer check also runs on the initialization frame.
                if (*controller).stateTimer.current > 6 {
                    (*controller).screenState = FRONT_END_REPLAY_SELECT_FILE;
                    replay_reset_opening_timer(&mut (*controller).stateTimer);
                }
            }
            FRONT_END_REPLAY_OPENING => {
                if (*controller).stateTimer.current > 6 {
                    (*controller).screenState = FRONT_END_REPLAY_SELECT_FILE;
                    replay_reset_opening_timer(&mut (*controller).stateTimer);
                }
            }
            FRONT_END_REPLAY_SELECT_FILE => {
                let cursor = &mut (*controller).cursor as *mut FrontEndCursorView;
                (*cursor).previous = (*cursor).current;
                if (g_FrontEndInput.pressed & FRONT_END_INPUT_UP) != 0
                    || (g_FrontEndInput.repeated & FRONT_END_INPUT_UP) != 0
                {
                    (*cursor).Move(-1);
                }
                if (g_FrontEndInput.pressed & FRONT_END_INPUT_DOWN) != 0
                    || (g_FrontEndInput.repeated & FRONT_END_INPUT_DOWN) != 0
                {
                    (*cursor).Move(1);
                }
                if (*cursor).previous != (*cursor).current {
                    FrontEndPlaySound(FRONT_END_SOUND_MOVE);
                }
                let pressed = read_replay_menu_pressed_input();
                if (pressed & FRONT_END_INPUT_CANCEL as u32) != 0 {
                    (*controller).SetScreenStateTarget(FRONT_END_REPLAY_CLOSING);
                    FrontEndPlaySound(FRONT_END_SOUND_CANCEL);
                } else if (pressed & FRONT_END_INPUT_CONFIRM as u32) != 0 {
                    let selected = (*cursor).current;
                    let file = if selected >= 0 && selected < 50 {
                        (*controller).replayFiles[selected as usize]
                    } else {
                        null_mut()
                    };
                    if !file.is_null() {
                        (*controller).SetScreenStateTarget(FRONT_END_REPLAY_SELECT_STAGE);
                        (*controller).selectedReplay = selected;
                        (*cursor).Push();
                        FrontEndPlaySound(FRONT_END_SOUND_SELECT);

                        (*controller).cursor.count = 7;
                        (*cursor).Select(0);
                        let mut stage = 0i32;
                        loop {
                            let selectedReplay = (*controller).selectedReplay;
                            let replay = (*controller).replayFiles[selectedReplay as usize];
                            let header = if !replay.is_null() {
                                (*replay).stageStates[(stage + 1) as usize].header
                            } else {
                                null_mut()
                            };
                            if header.is_null() {
                                (*cursor).DisableEntry(stage);
                            }
                            stage += 1;
                            if stage >= 7 {
                                break;
                            }
                        }
                        (*cursor).Move(-1);
                        (*cursor).Move(1);
                    }
                }
            }
            FRONT_END_REPLAY_SELECT_STAGE => {
                if (*controller).stateTimer.current < 15 {
                    return 1;
                }
                let cursor = &mut (*controller).cursor as *mut FrontEndCursorView;
                (*cursor).previous = (*cursor).current;
                if FrontEndInputIsRepeated(&g_FrontEndInput, FRONT_END_INPUT_UP) != 0 {
                    (*cursor).Move(-1);
                }
                if FrontEndInputIsRepeated(&g_FrontEndInput, FRONT_END_INPUT_DOWN) != 0 {
                    (*cursor).Move(1);
                }
                if (*cursor).previous != (*cursor).current {
                    FrontEndPlaySound(FRONT_END_SOUND_MOVE);
                }
                let pressed = read_replay_menu_pressed_input();
                if (pressed & FRONT_END_INPUT_CANCEL as u32) != 0 {
                    (*cursor).Pop();
                    (*controller).cursor.count = 25;
                    (*controller).cursor.disabledEntryCount = 0;
                    (*controller).SetScreenStateTarget(FRONT_END_REPLAY_SELECT_FILE);
                    FrontEndPlaySound(FRONT_END_SOUND_CANCEL);
                } else if (pressed & FRONT_END_INPUT_CONFIRM as u32) != 0 {
                    (*controller).selectedReplayStage = (*cursor).current;
                    (*controller).SetScreenStateTarget(FRONT_END_REPLAY_STARTING);
                }
            }
            FRONT_END_REPLAY_STARTING => {
                if (*controller).stateTimer.current == 2 {
                    crate::TransitionEffect::StageCreateTransitionEffect(0x2b, 5, 0x20, 0, 0, 0);
                    let ascii = g_AsciiManagerView;
                    if !ascii.is_null() {
                        (*ascii).EnsureSelectionVm(480.0f32, 392.0f32);
                    }
                }
                if (*controller).stateTimer.current >= 32 {
                    (*controller).SetScreenTarget(FRONT_END_SCREEN_START_GAME);
                    let stage = (*controller).selectedReplayStage + 1;
                    g_FrontEndSelectedStageRecord =
                        crate::GameStageDescriptor::stage_route_record_ptr(stage as usize)
                            as *mut c_void;
                    crate::GameScoreState::g_GameScoreState.selectedStage = stage;
                    crate::FrontEnd::g_FrontEndSelectedStageMirror = stage;
                    GameQueueScaledSoundCommand(6.0f32);
                    g_MainSupervisorView.nextGameMode = 12;

                    let replay = (*controller).replayFiles[(*controller).selectedReplay as usize];
                    if !replay.is_null() {
                        cstr_copy(
                            addr_of_mut!(g_FrontEndDemoPath) as *mut u8,
                            (*replay).replayPath.as_ptr(),
                        );
                        let header = (*replay).replayData;
                        if !header.is_null() {
                            crate::GameScoreState::g_GameScoreState
                                .history
                                .statisticsGroupA = (*header).character;
                            crate::GameScoreState::g_GameScoreState
                                .history
                                .statisticsGroupB = (*header).shotType;
                            crate::GameScoreState::g_GameScoreState
                                .history
                                .selection
                                .difficulty = (*header).difficulty;
                        }
                    }
                    g_MainModeTransitionCounter = 2;
                    g_FrontEndReplayCursor = (*controller).selectedReplay;
                }
            }
            FRONT_END_REPLAY_CLOSING => {
                if (*controller).stateTimer.current >= 6 {
                    for i in 0..50 {
                        let replay = (*controller).replayFiles[i];
                        if !replay.is_null() {
                            ReplayManager::Destroy(replay);
                            (*controller).replayFiles[i] = null_mut();
                        }
                    }
                    DeleteVm(controller, 0x65);
                    (*controller).MarkVmInterrupt(0x5a, 8);
                    (*controller).MarkVmInterrupt(0x5b, 8);
                    DeleteVm(controller, 0x5e);
                    EnemyMarkPendingInterrupt(&mut (*controller).difficultyAuxVmId.value);
                    (*controller).SetScreenTarget(FRONT_END_SCREEN_MAIN_MENU_RETURN);
                    (*controller).cursor.Pop();
                }
            }
            _ => {}
        }
        1
    }

    // FrontEnd.cpp: FrontEndControllerView::DrawReplay (target 0x00431BA0)
    pub unsafe fn DrawReplay(controller: *mut FrontEndControllerView) -> i32 {
        let ascii = g_AsciiManagerView;
        if ascii.is_null() {
            return 1;
        }
        match (*controller).screenState {
            FRONT_END_REPLAY_SELECT_STAGE => {
                let replay = (*controller).replayFiles[(*controller).selectedReplay as usize];
                if replay.is_null() {
                    return 1;
                }
                let data = (*replay).replayData;
                if data.is_null() {
                    return 1;
                }
                let mut position = AnmFloat3View::from_xyz(80.0f32, 80.0f32, 0.0f32);
                if (*controller).stateTimer.current < 10 {
                    position.y = (10.0f32 - (*controller).stateTimer.subframe)
                        * ((*controller).selectedReplay * 15) as f32
                        * 0.1f32
                        + 80.0f32;
                }
                (*ascii).drawShadow = 1;
                let mut out = Vec::new();
                let replayNameVec = cstr_vec_ptr(addr_of!((*data).replayName) as *const u8);
                append_replay_header(
                    &mut out,
                    (*controller).selectedReplay + 1,
                    &replayNameVec,
                    (*data).timestamp,
                    (*data).character,
                    (*data).shotType,
                    (*data).difficulty,
                    (*data).completionState,
                    (*data).slowRate,
                );
                add_format_text_bytes(ascii, &mut position, &out);

                if (*controller).stateTimer.current >= 10 {
                    position.x = 220.0f32;
                    position.y = 128.0f32;
                    for stage in 1..8i32 {
                        (*ascii).color = if (*controller).cursor.current == stage - 1 {
                            0xffffff00
                        } else {
                            0xff808080
                        };
                        let stageStateHeader = (*replay).stageStates[stage as usize].header;
                        let stageName = bytes_at(&g_FrontEndStageNames, stage);
                        let mut line = Vec::new();
                        if stageStateHeader.is_null() {
                            line.extend_from_slice(stageName);
                            line.extend_from_slice(b"  ---------");
                        } else {
                            let nextHeader = if stage < 6 {
                                (*replay).stageStates[(stage + 1) as usize].header
                            } else {
                                null_mut()
                            };
                            line.extend_from_slice(stageName);
                            line.extend_from_slice(b"  ");
                            if !nextHeader.is_null() {
                                format_signed_width(
                                    &mut line,
                                    (*nextHeader).unknown00C as i64,
                                    8,
                                    true,
                                );
                                line.extend_from_slice(
                                    format!("{}", (*nextHeader).unknown1B4).as_bytes(),
                                );
                            } else {
                                format_signed_width(&mut line, (*data).score as i64, 8, true);
                                line.extend_from_slice(
                                    format!("{}", (*data).unknown060).as_bytes(),
                                );
                            }
                        }
                        add_format_text_bytes(ascii, &mut position, &line);
                        position.y += 18.0f32;
                    }
                }
            }
            FRONT_END_REPLAY_SELECT_FILE => {
                let mut position = AnmFloat3View::from_xyz(58.0f32, 80.0f32, 0.0f32);
                (*ascii).drawShadow = 1;
                for replayIndex in 0..25i32 {
                    (*ascii).color = if (*controller).cursor.current == replayIndex {
                        0xffffff00
                    } else {
                        0xff808080
                    };
                    let replay = (*controller).replayFiles[replayIndex as usize];
                    let mut out = Vec::new();
                    if !replay.is_null() && !(*replay).replayData.is_null() {
                        let data = (*replay).replayData;
                        let nameBytes = (*data).replayName;
                        let nameLen = cstr_len(nameBytes.as_ptr());
                        append_replay_header(
                            &mut out,
                            replayIndex + 1,
                            &nameBytes[..nameLen],
                            (*data).timestamp,
                            (*data).character,
                            (*data).shotType,
                            (*data).difficulty,
                            (*data).completionState,
                            (*data).slowRate,
                        );
                    } else {
                        out.extend_from_slice(
                            format!(
                                "No.{:02} -------- --/--/-- --:-- ------- ------- --- ---%",
                                replayIndex + 1
                            )
                            .as_bytes(),
                        );
                    }
                    add_format_text_bytes(ascii, &mut position, &out);
                    position.y += 15.0f32;
                }
            }
            _ => return 1,
        }
        (*ascii).color = 0xffffffff;
        (*ascii).drawShadow = 0;
        1
    }
}

// ---------------------------------------------------------------------------
// Practice screen
// ---------------------------------------------------------------------------

unsafe fn find_practice_record_vm(
    manager: *mut AnmRenderManagerView,
    id: i32,
) -> *mut AnmVmView {
    if id == 0 || manager.is_null() {
        return null_mut();
    }
    let mut node = (*manager).primaryVmListHead;
    while !node.is_null() {
        let vm = (*node).owner as *mut AnmVmView;
        if !vm.is_null() && (*vm).id == id {
            return vm;
        }
        node = (*node).next;
    }
    node = (*manager).secondaryVmListHead;
    while !node.is_null() {
        let vm = (*node).owner as *mut AnmVmView;
        if !vm.is_null() && (*vm).id == id {
            return vm;
        }
        node = (*node).next;
    }
    null_mut()
}

unsafe fn stop_practice_row_vm(vm: *mut AnmVmView, interrupt: u16) {
    if vm.is_null() {
        return;
    }
    (*vm).pendingInterrupt = interrupt as i16;
    if (*vm).layerNode.previous.is_null() {
        let mut child = (*vm).layerNode.next;
        while !child.is_null() {
            let childVm = (*child).owner as *mut AnmVmView;
            if !childVm.is_null() {
                (*childVm).pendingInterrupt = interrupt as i16;
            }
            child = (*child).next;
        }
    }
}

unsafe fn animate_practice_input(controller: *mut FrontEndControllerView, index: usize) {
    let manager = g_AnmRenderManagerView;
    if manager.is_null() {
        return;
    }
    let id = AnmVmIdView::from_value((*controller).vmIds[index].value);
    (*manager).SetVmPendingInterruptAndExecute(id, 2);
}

unsafe fn select_practice_cursor(cursor: *mut FrontEndCursorView, index: i32) {
    if (*cursor).count != 0 {
        (*cursor).current = if index >= (*cursor).count {
            (*cursor).count - 1
        } else {
            index
        };
    } else {
        (*cursor).current = index;
    }
}

unsafe fn interrupt_practice_rows(controller: *mut FrontEndControllerView) {
    for row in 0..FRONT_END_PRACTICE_ROWS_PER_PAGE as usize {
        EnemyMarkPendingInterrupt(&mut (*controller).practiceRowVmIds[row].value);
    }
}

unsafe fn update_practice_secret_sequence() {
    let prev = addr_of_mut!(g_FrontEndPreviousKeyboardState) as *mut u8;
    let cur = addr_of_mut!(g_FrontEndKeyboardState) as *mut u8;
    core::ptr::copy_nonoverlapping(cur, prev, 256);
    let mut keyboard = InputKeyboardSnapshotView;
    let read = keyboard.ReadKeyboardState(&mut g_FrontEndKeyboardState);
    if read == 0 {
        // tickTimeout
    } else {
        for key in 0..256usize {
            let previous = *prev.add(key);
            let current = *cur.add(key);
            *((addr_of_mut!(g_FrontEndKeyboardTransitions) as *mut u8).add(key)) =
                (previous ^ current) & current;
        }
        if g_FrontEndPracticeSecretProgress >= 22 {
            FrontEndUnlockPracticeRecords(front_end_profile_ptr());
            FrontEndPlaySound(FRONT_END_SOUND_UNLOCK);
            g_FrontEndPracticeSecretProgress = 0;
        } else {
            let progress = g_FrontEndPracticeSecretProgress;
            let key = if progress >= 0 && (progress as usize) < g_FrontEndPracticeSecretKeys.len() {
                g_FrontEndPracticeSecretKeys[progress as usize] as usize
            } else {
                0
            };
            if key < 256 && (g_FrontEndKeyboardTransitions[key] & 0x80) != 0 {
                g_FrontEndPracticeSecretProgress += 1;
                g_FrontEndPracticeSecretIdleFrames = 0;
            } else {
                let mut pressed: u8 = 0;
                for key in 0..57usize {
                    pressed |= g_FrontEndKeyboardTransitions[key];
                }
                if (pressed & 0x80) != 0 {
                    g_FrontEndPracticeSecretProgress = 0;
                }
            }
        }
    }
    g_FrontEndPracticeSecretIdleFrames =
        g_FrontEndPracticeSecretIdleFrames.wrapping_add(1);
    if g_FrontEndPracticeSecretIdleFrames > 300 {
        g_FrontEndPracticeSecretProgress = 0;
        g_FrontEndPracticeSecretIdleFrames = 0;
    }
}

impl FrontEndControllerView {
    // FrontEnd.cpp: UpdatePractice (target 0x00430FF0)
    pub unsafe fn UpdatePractice(controller: *mut FrontEndControllerView) -> i32 {
        let manager = g_AnmRenderManagerView;
        match (*controller).screenState {
            FRONT_END_PRACTICE_INITIALIZE => {
                (*controller).cursor.count = 6;
                select_practice_cursor(&mut (*controller).cursor as *mut FrontEndCursorView, 0);
                (*controller).practiceDifficultyCursor.count = 5;
                select_practice_cursor(
                    &mut (*controller).practiceDifficultyCursor as *mut FrontEndCursorView,
                    1,
                );
                (*controller).practiceDifficultyCursor.wraps = 1;

                let diff = (*controller).practiceDifficultyCursor.current;
                let count = CountGameStatisticsRankKind(0, diff);
                (*controller).practicePageCursor.count = (count + 9) / 10 + 1;
                select_practice_cursor(
                    &mut (*controller).practicePageCursor as *mut FrontEndCursorView,
                    0,
                );
                (*controller).practicePageCursor.wraps = 1;

                let vm5e = if manager.is_null() {
                    null_mut()
                } else {
                    (*manager).FindVm(AnmVmIdView::from_value(
                        (*controller).vmIds[0x5e].value,
                    ))
                };
                if vm5e.is_null() {
                    (*controller).CreateVm(0x5e);
                    let ascii = g_AsciiManagerView;
                    if !ascii.is_null() {
                        let resource = (*ascii).asciiAnm;
                        if !resource.is_null() {
                            let created = (*resource).CreateVmVariant0(8, FRONT_END_RENDER_LAYER);
                            (*controller).difficultyAuxVmId.value = created.value;
                        }
                    }
                }

                (*controller).CreateVm(0x66);
                (*controller).SetScreenStateTarget(FRONT_END_PRACTICE_OPENING);
                let cur = (*controller).cursor.current;
                (*controller).CreateVm(0x98 + cur / 3);
                (*controller).CreateVm(0x9a + cur);
                let diffCur = (*controller).practiceDifficultyCursor.current;
                (*controller).CreateVm(0xa0 + diffCur);
                (*controller).CreateVm(0xa8);
                (*controller).CreateVm(0xa9);
                (*controller).CreateVm(0xaa);
                (*controller).CreateVm(0xab);
                (*controller).CreateVm(0xa5);
                (*controller).CreateVm(0xa6);
                (*controller).CreateVm(0xa7);
                (*controller).CreateVm(0xac);
                if (*controller).stateTimer.current > 6 {
                    (*controller).SetScreenStateTarget(FRONT_END_PRACTICE_ACTIVE);
                }
            }
            FRONT_END_PRACTICE_OPENING => {
                if (*controller).stateTimer.current > 6 {
                    (*controller).SetScreenStateTarget(FRONT_END_PRACTICE_ACTIVE);
                }
            }
            FRONT_END_PRACTICE_ACTIVE => {
                (*controller).cursor.previous = (*controller).cursor.current;
                (*controller)
                    .practiceDifficultyCursor
                    .previous = (*controller).practiceDifficultyCursor.current;
                (*controller).practicePageCursor.previous =
                    (*controller).practicePageCursor.current;

                if input_repeated(FRONT_END_INPUT_UP) != 0 {
                    (*controller).practiceDifficultyCursor.Move(-1);
                    animate_practice_input(controller, 0xaa);
                }
                if input_repeated(FRONT_END_INPUT_DOWN) != 0 {
                    (*controller).practiceDifficultyCursor.Move(1);
                    animate_practice_input(controller, 0xab);
                }

                if (*controller).practiceDifficultyCursor.previous
                    != (*controller).practiceDifficultyCursor.current
                {
                    FrontEndPlaySound(FRONT_END_SOUND_MOVE);
                    let prevDiff = (*controller).practiceDifficultyCursor.previous;
                    DeleteVm(controller, 0xa0 + prevDiff);
                    let curDiff = (*controller).practiceDifficultyCursor.current;
                    (*controller).CreateVm(0xa0 + curDiff);
                    if (*controller).practicePageCursor.current > 0 {
                        select_practice_cursor(
                            &mut (*controller).practicePageCursor as *mut FrontEndCursorView,
                            1,
                        );
                        (*controller).RefreshPracticeRecords();
                    }
                    let diff = (*controller).practiceDifficultyCursor.current;
                    let count = CountGameStatisticsRankKind(0, diff);
                    (*controller).practicePageCursor.count = (count + 9) / 10 + 1;
                }

                if input_repeated(FRONT_END_INPUT_LEFT) != 0 {
                    (*controller).cursor.Move(-1);
                    animate_practice_input(controller, 0xa8);
                }
                if input_repeated(FRONT_END_INPUT_RIGHT) != 0 {
                    (*controller).cursor.Move(1);
                    animate_practice_input(controller, 0xa9);
                }

                if (*controller).cursor.previous != (*controller).cursor.current {
                    FrontEndPlaySound(FRONT_END_SOUND_MOVE);
                    let cur = (*controller).cursor.current;
                    let prev = (*controller).cursor.previous;
                    if cur / 3 != prev / 3 {
                        DeleteVm(controller, 0x98 + prev / 3);
                        (*controller).CreateVm(0x98 + cur / 3);
                    }
                    DeleteVm(controller, 0x9a + prev);
                    (*controller).CreateVm(0x9a + cur);
                    if (*controller).practicePageCursor.current > 0 {
                        (*controller).RefreshPracticeRecords();
                    }
                }

                if (g_FrontEndInput.pressed & FRONT_END_INPUT_CONFIRM) != 0 {
                    if (*controller).practicePageCursor.current == 0 {
                        let ascii = g_AsciiManagerView;
                        if !ascii.is_null() {
                            let resource = (*ascii).textAnm;
                            if !resource.is_null() {
                                for row in 0..FRONT_END_PRACTICE_ROWS_PER_PAGE {
                                    let id = (*resource)
                                        .CreateVmVariant0(row + 0x17, FRONT_END_RENDER_LAYER);
                                    (*controller).practiceRowVmIds[row as usize].value = id.value;
                                }
                            }
                        }
                    }
                    let page = &mut (*controller).practicePageCursor as *mut FrontEndCursorView;
                    (*page).Move(1);
                    if (*page).current == 0 {
                        interrupt_practice_rows(controller);
                    } else {
                        (*controller).RefreshPracticeRecords();
                    }
                    FrontEndPlaySound(FRONT_END_SOUND_SELECT);
                }

                if (*controller).practiceDifficultyCursor.current == 4
                    && (*controller).cursor.current == 2
                {
                    if (g_FrontEndInput.pressed & 0x160b) != 0 {
                        g_FrontEndPracticeSecretProgress = 0;
                        g_FrontEndPracticeSecretIdleFrames = 0;
                    }
                    update_practice_secret_sequence();
                }

                if (g_FrontEndInput.pressed & FRONT_END_INPUT_CANCEL) != 0 {
                    (*controller).SetScreenStateTarget(FRONT_END_PRACTICE_CLOSING);
                    FrontEndPlaySound(FRONT_END_SOUND_CANCEL);
                    let diff = (*controller).practiceDifficultyCursor.current;
                    let cur = (*controller).cursor.current;
                    DeleteVm(controller, 0xa0 + diff);
                    DeleteVm(controller, 0x9a + cur);
                    DeleteVm(controller, 0x98 + cur / 3);
                    DeleteVm(controller, 0xa8);
                    DeleteVm(controller, 0xa9);
                    DeleteVm(controller, 0xaa);
                    DeleteVm(controller, 0xab);
                    DeleteVm(controller, 0xa5);
                    DeleteVm(controller, 0xa6);
                    DeleteVm(controller, 0xa7);
                    DeleteVm(controller, 0xac);
                    for row in 0..FRONT_END_PRACTICE_ROWS_PER_PAGE as usize {
                        let vm = find_practice_record_vm(
                            manager,
                            (*controller).practiceRowVmIds[row].value,
                        );
                        stop_practice_row_vm(vm, 1);
                    }
                }
            }
            FRONT_END_PRACTICE_CLOSING => {
                if (*controller).stateTimer.current >= 6 {
                    DeleteVm(controller, 0x66);
                    (*controller).MarkVmInterrupt(0x5a, 8);
                    (*controller).MarkVmInterrupt(0x5b, 8);
                    DeleteVm(controller, 0x5e);
                    EnemyMarkPendingInterrupt(&mut (*controller).difficultyAuxVmId.value);
                    (*controller).SetScreenTarget(FRONT_END_SCREEN_MAIN_MENU_RETURN);
                    (*controller).cursor.Pop();
                }
            }
            _ => {}
        }
        1
    }

    // FrontEnd.cpp: RefreshPracticeRecords (target 0x00432690)
    pub unsafe fn RefreshPracticeRecords(&mut self) -> i32 {
        let this = self as *mut FrontEndControllerView;
        let mut record = 0i32;
        let mut skipped = 0i32;
        let pageTarget = self.practicePageCursor.current * FRONT_END_PRACTICE_ROWS_PER_PAGE
            - FRONT_END_PRACTICE_ROWS_PER_PAGE;
        while skipped < pageTarget {
            if record < 0 || record >= FRONT_END_PRACTICE_RECORD_COUNT {
                break;
            }
            if crate::GameStatisticsRankCount::g_GameStatisticsRankKind[record as usize] as i32
                == self.practiceDifficultyCursor.current
            {
                skipped += 1;
            }
            record += 1;
        }

        self.practiceDisplayedEntries = 0;
        let manager = g_AnmRenderManagerView;
        let profile = crate::Gui::g_GameStatisticsRows;
        let mut row = 0i32;
        while row < FRONT_END_PRACTICE_ROWS_PER_PAGE {
            while record < FRONT_END_PRACTICE_RECORD_COUNT
                && crate::GameStatisticsRankCount::g_GameStatisticsRankKind[record as usize] as i32
                    != (*this).practiceDifficultyCursor.current
            {
                record += 1;
            }

            if record >= FRONT_END_PRACTICE_RECORD_COUNT {
                while row < FRONT_END_PRACTICE_ROWS_PER_PAGE {
                    let rowIdx = row as usize;
                    let unusedRow = &mut (*this).practiceRowVmIds[rowIdx] as *mut FrontEndVmIdStorageView;
                    let vm = find_practice_record_vm(manager, (*unusedRow).value);
                    if vm.is_null() {
                        (*unusedRow).value = 0;
                    }
                    if !manager.is_null() {
                        (*manager).DrawTextCentered(vm, 0xffffffffu32, " ");
                    }
                    row += 1;
                }
                break;
            }

            if profile.is_null() {
                break;
            }
            let catalog = &mut (*profile).records[6] as *mut crate::Gui::GameStatisticsRecord;
            let rowIdx = row as usize;
            let rowId = &mut (*this).practiceRowVmIds[rowIdx] as *mut FrontEndVmIdStorageView;
            let attempts = (*catalog).spellHistory[record as usize].attempts;
            if attempts != 0 {
                let namePtr = (*catalog).spellHistory[record as usize].name.as_ptr();
                let srcLen = cstr_len(namePtr).min(0x80);
                let mut name: Vec<u8> = core::slice::from_raw_parts(namePtr, srcLen).to_vec();
                let mut length = name.len();
                if length < 42 {
                    name.resize(42, b' ');
                    length = 42;
                }
                let vm = find_practice_record_vm(manager, (*rowId).value);
                if vm.is_null() {
                    (*rowId).value = 0;
                }
                let cur = (*this).cursor.current as usize;
                let resultPtr: *mut crate::Gui::GameStatisticsSpellHistoryEntryView =
                    if cur < 7 {
                        &mut (*profile).records[cur].spellHistory[record as usize] as *mut _
                    } else {
                        core::ptr::null_mut()
                    };
                let (captures, attemptsVal) = if resultPtr.is_null() {
                    (0, 0)
                } else {
                    ((*resultPtr).captures, (*resultPtr).attempts)
                };
                let _ = length;
                if !manager.is_null() {
                    let mut out = Vec::new();
                    out.extend_from_slice(format!("No.{:3} ", record + 1).as_bytes());
                    out.extend_from_slice(&name);
                    out.extend_from_slice(
                        format!(" {:4}/{:4}", captures, attemptsVal).as_bytes(),
                    );
                    draw_text_centered_bytes(
                        &mut *manager,
                        vm,
                        if captures != 0 { 0x00ffff80u32 } else { 0x00efefefu32 },
                        &out,
                    );
                }
                record += 1;
            } else {
                let cur = (*this).cursor.current as usize;
                let vm = find_practice_record_vm(manager, (*rowId).value);
                if vm.is_null() {
                    (*rowId).value = 0;
                }
                let resultPtr: *mut crate::Gui::GameStatisticsSpellHistoryEntryView =
                    if cur < 7 {
                        &mut (*profile).records[cur].spellHistory[record as usize] as *mut _
                    } else {
                        core::ptr::null_mut()
                    };
                let (captures, attemptsVal) = if resultPtr.is_null() {
                    (0, 0)
                } else {
                    ((*resultPtr).captures, (*resultPtr).attempts)
                };
                if !manager.is_null() {
                    let mut out = Vec::new();
                    out.extend_from_slice(format!("No.{:3} ", record + 1).as_bytes());
                    for _ in 0..24 {
                        out.push(0x81);
                        out.push(0x48);
                    }
                    out.extend_from_slice(
                        format!(" {:4}/{:4}", captures, attemptsVal).as_bytes(),
                    );
                    draw_text_centered_bytes(&mut *manager, vm, 0x00808080u32, &out);
                }
                record += 1;
            }

            self.practiceDisplayedEntries += 1;
            row += 1;
        }
        0
    }

    // FrontEnd.cpp: DrawPractice (target 0x004329f0)
    pub unsafe fn DrawPractice(&mut self) -> i32 {
        let this = self as *mut FrontEndControllerView;
        if self.screenState == FRONT_END_PRACTICE_ACTIVE {
            let ascii = g_AsciiManagerView;
            if ascii.is_null() {
                return 1;
            }
            let mut position = AnmFloat3View::from_xyz(48.0f32, 160.0f32, 0.0f32);
            let difficulty = self.practiceDifficultyCursor.current;
            (*ascii).drawShadow = 1;

            if self.practicePageCursor.current == 0 {
                let cur = self.cursor.current;
                if cur >= 0 && cur < 2 {
                    for row in 0..FRONT_END_PRACTICE_ROWS_PER_PAGE {
                        let shade = 0xff - row * 0x10;
                        let rank = row + 1;
                        (*ascii).color = 0xff0000ffu32 | (((shade << 8) | shade) << 8) as u32;
                        let shots = front_end_profile_ptr() as *mut ScoreEntryShotView;
                        let shotEntry = &mut *shots.add(cur as usize);
                        let rec = &mut shotEntry.scores.records[difficulty as usize]
                            [row as usize] as *mut FrontEndScoreRecordView;
                        let mut out = Vec::new();
                        pad_left(&mut out, rank, 2, false);
                        out.extend_from_slice(b"  ");
                        append_cstr_ptr(&mut out, addr_of!((*rec).name) as *const u8, 9);
                        out.extend_from_slice(b"  ");
                        format_signed_width(&mut out, (*rec).score as i64, 9, false);
                        out.extend_from_slice(format!("{}", (*rec).scoreSuffix).as_bytes());
                        if (*rec).timestamp != 0 {
                            let date = front_end_localtime((*rec).timestamp);
                            out.extend_from_slice(
                                format!(
                                    "  {:04}/{:02}/{:02} {:02}:{:02}  ",
                                    date.tm_year + 1900,
                                    date.tm_mon + 1,
                                    date.tm_mday,
                                    date.tm_hour,
                                    date.tm_min
                                )
                                .as_bytes(),
                            );
                            out.extend_from_slice(bytes_at(
                                &g_FrontEndStageNames,
                                (*rec).stageNameIndex as i32,
                            ));
                            out.extend_from_slice(b"  ");
                            out.extend_from_slice(
                                format!("{:2.1}%", (*rec).slowdownRate).as_bytes(),
                            );
                        } else {
                            out.extend_from_slice(b"  ----/--/-- --:--  Stage -  ---%");
                        }
                        add_format_text_bytes(ascii, &mut position, &out);
                        position.y += 18.0f32;
                    }
                }
            }

            (*ascii).color = 0xffffffff;
            position.x = 328.0f32;
            position.y = 378.0f32;
            let cur = self.cursor.current;
            let shots = front_end_profile_ptr() as *mut ScoreEntryShotView;
            let shotEntry = &mut *shots.add(if cur >= 0 && cur < 2 { cur as usize } else { 0 });
            let sessionStarts = shotEntry.sessionStarts;
            add_format_text_bytes(
                ascii,
                &mut position,
                format!("    {:5}", sessionStarts).as_bytes(),
            );
            position.y = 396.0f32;
            let active = shotEntry.activeFrames;
            add_format_text_bytes(
                ascii,
                &mut position,
                format!(
                    "{:3}:{:02}:{:02}",
                    active / 216000,
                    active / 3600 % 60,
                    active / 60 % 60
                )
                .as_bytes(),
            );
            position.y = 414.0f32;
            let clears = if difficulty >= 0 && difficulty < 5 {
                shotEntry.difficultyClears[difficulty as usize]
            } else {
                0
            };
            add_format_text_bytes(
                ascii,
                &mut position,
                format!("    {:5}", clears).as_bytes(),
            );

            (*ascii).color = 0xffffffff;
            (*ascii).drawShadow = 0;
        }
        let _ = this;
        1
    }
}

// ---------------------------------------------------------------------------
// Score entry screen
// ---------------------------------------------------------------------------

unsafe fn get_practice_profile_shots() -> *mut ScoreEntryShotView {
    front_end_profile_ptr() as *mut ScoreEntryShotView
}

unsafe fn get_current_score_entry_table() -> *mut FrontEndScoreTableView {
    let c = crate::GameScoreState::g_GameScoreState.history.statisticsGroupA;
    let s = crate::GameScoreState::g_GameScoreState.history.statisticsGroupB;
    if c < 0 || c >= 2 || s < 0 || s >= 3 {
        return null_mut();
    }
    let profile = front_end_profile_ptr() as *mut ScoreEntryProfileView;
    &mut (*profile).shots[c as usize][s as usize].scores as *mut FrontEndScoreTableView
}

unsafe fn get_front_end_score_table(shot: i32) -> *mut FrontEndScoreTableView {
    let base = front_end_profile_ptr();
    base.add((shot as u32).wrapping_mul(0x437cu32).wrapping_add(8u32) as usize)
        as *mut FrontEndScoreTableView
}

fn select_score_entry_row(cursor: *mut FrontEndCursorView, index: i32) {
    unsafe {
        if (*cursor).count != 0 {
            (*cursor).current = if index >= (*cursor).count {
                (*cursor).count - 1
            } else if index < 0 {
                0
            } else {
                index
            };
        } else {
            (*cursor).current = index;
        }
    }
}

unsafe fn write_score_entry_character(
    controller: *mut FrontEndControllerView,
    character: u8,
    alphabetLength: i32,
) {
    let cursor = (*controller).scoreEntryNameCursor;
    if cursor < FRONT_END_SCORE_ENTRY_NAME_LENGTH {
        if cursor >= 0 && (cursor as usize) < (*controller).scoreEntryName.len() {
            (*controller).scoreEntryName[cursor as usize] = character;
        }
        (*controller).scoreEntryNameCursor = cursor + 1;
        if (*controller).scoreEntryNameCursor >= FRONT_END_SCORE_ENTRY_NAME_LENGTH {
            FrontEndCursorSetCurrent(
                alphabetLength - 1,
                &mut (*controller).scoreEntryKeyboardCursor as *mut FrontEndCursorView,
            );
        }
    } else {
        let idx = cursor - 1;
        if idx >= 0 && (idx as usize) < (*controller).scoreEntryName.len() {
            (*controller).scoreEntryName[idx as usize] = character;
        }
    }
}

unsafe fn erase_score_entry_character(controller: *mut FrontEndControllerView) {
    let cursor = (*controller).scoreEntryNameCursor - 1;
    (*controller).scoreEntryNameCursor = cursor;
    if cursor >= 0 && (cursor as usize) < (*controller).scoreEntryName.len() {
        (*controller).scoreEntryName[cursor as usize] = b' ';
    }
}

unsafe fn insert_completed_run_score() -> i32 {
    let stageCount = 8i32;
    crate::GameScoreState::g_GameScoreState.selectedStage = stageCount;
    g_FrontEndSelectedStageMirror = stageCount;
    g_FrontEndScoreFormatTable = crate::GameStageDescriptor::stage_route_record_ptr(
        crate::GameStageDescriptor::FRONT_END_SCORE_ENTRY_FORMAT_RECORD,
    ) as *mut c_void;
    let rank = FrontEndInsertScore(get_current_score_entry_table());
    g_FrontEndScoreFormatTable =
        crate::GameStageDescriptor::stage_route_record_ptr(0) as *mut c_void;
    crate::GameScoreState::g_GameScoreState.selectedStage = 0;
    g_FrontEndSelectedStageMirror = 0;
    rank
}

unsafe fn cstr_equals_spaces8(ptr: *const u8) -> bool {
    // strcmp(name, "        ") == 0
    for i in 0..8usize {
        if *ptr.add(i) != b' ' {
            return false;
        }
    }
    *ptr.add(8) == 0
}

unsafe fn copy_last_name_into(dst: &mut [u8; 9], src: *const u8) {
    dst.fill(0);
    for i in 0..9usize {
        let b = *src.add(i);
        dst[i] = b;
        if b == 0 {
            break;
        }
    }
}

impl FrontEndControllerView {
    // FrontEnd.cpp: UpdateScoreEntry (target 0x00432CB0)
    pub unsafe fn UpdateScoreEntry(controller: *mut FrontEndControllerView) -> i32 {
        let manager = g_AnmRenderManagerView;
        match (*controller).screenState {
            FRONT_END_SCORE_ENTRY_INITIALIZE => {
                (*controller).cursor.count = 30;
                FrontEndLoadMusic(0, "bgm/th10_17.wav");
                FrontEndPlayMusic(0, 17);

                let vm5e = if manager.is_null() {
                    null_mut()
                } else {
                    (*manager).FindVm(AnmVmIdView::from_value(
                        (*controller).vmIds[0x5e].value,
                    ))
                };
                if vm5e.is_null() {
                    (*controller).CreateVm(0x5e);
                    let ascii = g_AsciiManagerView;
                    if !ascii.is_null() {
                        let resource = (*ascii).asciiAnm;
                        if !resource.is_null() {
                            let backdrop =
                                (*resource).CreateVmVariant0(8, FRONT_END_RENDER_LAYER);
                            (*controller).difficultyAuxVmId.value = backdrop.value;
                        }
                    }
                }

                (*controller).CreateVm(0x68);
                (*controller).SetScreenStateTarget(FRONT_END_SCORE_ENTRY_OPENING);
                (*controller).CreateVm(0x98 + crate::GameScoreState::g_GameScoreState.history.statisticsGroupA);
                (*controller).CreateVm(0x9a + crate::GameScoreState::g_GameScoreState.history.statisticsGroupA * 3 + crate::GameScoreState::g_GameScoreState.history.statisticsGroupB);
                (*controller).CreateVm(0xa0 + g_ReplayDifficulty);

                let insertedRow = insert_completed_run_score();

                if insertedRow >= 0 {
                    (*controller).stateTimer.SetCurrent(0);
                    (*controller).cursor.wraps = 1;
                    FrontEndCursorSetCurrent(
                        insertedRow,
                        &mut (*controller).cursor as *mut FrontEndCursorView,
                    );

                    let keyboard =
                        &mut (*controller).scoreEntryKeyboardCursor as *mut FrontEndCursorView;
                    select_score_entry_row(keyboard, 0);
                    (*controller).scoreEntryKeyboardCursor.count =
                        g_FrontEndScoreEntryAlphabet.len() as i32;
                    (*controller).scoreEntryKeyboardCursor.wraps = 1;

                    let profile = front_end_profile_ptr() as *const ScoreEntryProfileView;
                    copy_last_name_into(
                        &mut (*controller).scoreEntryName,
                        (*profile).lastName.as_ptr(),
                    );
                    if !cstr_equals_spaces8((*controller).scoreEntryName.as_ptr()) {
                        (*keyboard).Move(-1);
                    }

                    let mut cursor = FRONT_END_SCORE_ENTRY_NAME_LENGTH;
                    while cursor > 0 {
                        if (*controller).scoreEntryName[(cursor - 1) as usize] != b' ' {
                            break;
                        }
                        cursor -= 1;
                    }
                    (*controller).scoreEntryNameCursor = cursor;
                    (*controller).scoreEntryUnavailable = 0;
                } else {
                    select_score_entry_row(
                        &mut (*controller).cursor as *mut FrontEndCursorView,
                        -1,
                    );
                    (*controller).scoreEntryUnavailable = 1;
                }
                if (*controller).stateTimer.current > 6 {
                    (*controller).SetScreenStateTarget(FRONT_END_SCORE_ENTRY_ACTIVE);
                }
            }
            FRONT_END_SCORE_ENTRY_OPENING => {
                if (*controller).stateTimer.current > 6 {
                    (*controller).SetScreenStateTarget(FRONT_END_SCORE_ENTRY_ACTIVE);
                }
            }
            FRONT_END_SCORE_ENTRY_ACTIVE => {
                if (*controller).scoreEntryUnavailable == 0 {
                    let input = &g_FrontEndInput;
                    let keyboard =
                        &mut (*controller).scoreEntryKeyboardCursor as *mut FrontEndCursorView;
                    (*keyboard).previous = (*keyboard).current;
                    if FrontEndInputIsRepeated(input, FRONT_END_INPUT_UP) != 0 {
                        (*keyboard).Move(-FRONT_END_SCORE_ENTRY_COLUMNS);
                    }
                    if FrontEndInputIsRepeated(input, FRONT_END_INPUT_DOWN) != 0 {
                        (*keyboard).Move(FRONT_END_SCORE_ENTRY_COLUMNS);
                    }
                    if FrontEndInputIsRepeated(input, FRONT_END_INPUT_LEFT) != 0 {
                        if (*keyboard).current % FRONT_END_SCORE_ENTRY_COLUMNS != 0 {
                            (*keyboard).Move(-1);
                        } else {
                            (*keyboard).Move(FRONT_END_SCORE_ENTRY_COLUMNS - 1);
                        }
                    }
                    if FrontEndInputIsRepeated(input, FRONT_END_INPUT_RIGHT) != 0 {
                        if (*keyboard).current % FRONT_END_SCORE_ENTRY_COLUMNS
                            != FRONT_END_SCORE_ENTRY_COLUMNS - 1
                        {
                            (*keyboard).Move(1);
                        } else {
                            (*keyboard).Move(1 - FRONT_END_SCORE_ENTRY_COLUMNS);
                        }
                    }
                    if (*keyboard).previous != (*keyboard).current {
                        FrontEndPlaySound(FRONT_END_SOUND_MOVE);
                    }
                }

                if (g_FrontEndInput.pressed & FRONT_END_INPUT_CONFIRM) != 0 {
                    if (*controller).scoreEntryUnavailable == 0 {
                        let alphabet = g_FrontEndScoreEntryAlphabet;
                        let alphabetLength = alphabet.len() as i32;
                        let key = (*controller).scoreEntryKeyboardCursor.current;
                        if key >= 0 && key < alphabetLength - 3 {
                            write_score_entry_character(
                                controller,
                                alphabet[key as usize],
                                alphabetLength,
                            );
                            FrontEndPlaySound(FRONT_END_SOUND_SELECT);
                        } else if key == alphabetLength - 3 {
                            write_score_entry_character(controller, b' ', alphabetLength);
                            FrontEndPlaySound(FRONT_END_SOUND_SELECT);
                        } else if key == alphabetLength - 2 {
                            if (*controller).scoreEntryNameCursor == 0 {
                                return 1;
                            }
                            erase_score_entry_character(controller);
                            FrontEndPlaySound(FRONT_END_SOUND_SELECT);
                        } else if key == alphabetLength - 1 {
                            let difficulty = g_ReplayDifficulty as usize;
                            let row = (*controller).cursor.current as usize;
                            let table = get_current_score_entry_table();
                            if !table.is_null() && difficulty < 5 && row < 10 {
                                let record = &mut (*table).records[difficulty][row]
                                    as *mut FrontEndScoreRecordView;
                                cstr_copy(
                                    (*record).name.as_mut_ptr(),
                                    (*controller).scoreEntryName.as_ptr(),
                                );
                            }
                            let profile = front_end_profile_ptr() as *mut ScoreEntryProfileView;
                            cstr_copy(
                                (*profile).lastName.as_mut_ptr(),
                                (*controller).scoreEntryName.as_ptr(),
                            );
                            (*controller).SetScreenStateTarget(FRONT_END_SCORE_ENTRY_CLOSING);
                            FrontEndPlaySound(FRONT_END_SOUND_SELECT);
                        } else {
                            FrontEndPlaySound(FRONT_END_SOUND_SELECT);
                        }
                    } else {
                        (*controller).SetScreenStateTarget(FRONT_END_SCORE_ENTRY_CLOSING);
                        FrontEndPlaySound(FRONT_END_SOUND_SELECT);
                    }
                }

                if (g_FrontEndInput.pressed & FRONT_END_INPUT_CANCEL) != 0 {
                    if (*controller).scoreEntryUnavailable == 0 {
                        if (*controller).scoreEntryNameCursor == 0 {
                            return 1;
                        }
                        FrontEndPlaySound(FRONT_END_SOUND_CANCEL);
                        erase_score_entry_character(controller);
                    } else {
                        (*controller).SetScreenStateTarget(FRONT_END_SCORE_ENTRY_CLOSING);
                        FrontEndPlaySound(FRONT_END_SOUND_SELECT);
                    }
                }
            }
            FRONT_END_SCORE_ENTRY_CLOSING => {
                if (*controller).stateTimer.current >= 6 {
                    DeleteVm(controller, 0x68);
                    let character = crate::GameScoreState::g_GameScoreState.history.statisticsGroupA;
                    DeleteVm(controller, 0x98 + character);
                    DeleteVm(controller, 0x9a + character * 3 + crate::GameScoreState::g_GameScoreState.history.statisticsGroupB);
                    DeleteVm(controller, 0xa0 + g_ReplayDifficulty);
                    (*controller).SetScreenTarget(FRONT_END_SCREEN_REPLAY_SAVE);
                }
            }
            _ => {}
        }
        1
    }

    // FrontEnd.cpp: DrawScoreEntry (target 0x00433230)
    pub unsafe fn DrawScoreEntry(controller: *mut FrontEndControllerView) -> i32 {
        let ascii = g_AsciiManagerView;
        if ascii.is_null() {
            return 1;
        }
        if (*controller).screenState == FRONT_END_SCORE_ENTRY_ACTIVE {
            let mut position = AnmFloat3View::from_xyz(48.0f32, 160.0f32, 0.0f32);
            let difficulty = g_ReplayDifficulty as usize;
            (*ascii).drawShadow = 1;
            let table = get_current_score_entry_table();
            for row in 0..FRONT_END_SCORE_ENTRY_ROWS {
                let shade = 0xff - row * 0x10;
                let rank = row + 1;
                if (*controller).scoreEntryUnavailable != 0 {
                    (*ascii).color =
                        ((((shade << 8) | shade) << 8) as u32) | 0xff0000ffu32;
                } else {
                    (*ascii).color = if (*controller).cursor.current != row {
                        0xff404040
                    } else {
                        0xffffffff
                    };
                }
                let mut out = Vec::new();
                if !table.is_null() && difficulty < 5 {
                    let rec = &mut (*table).records[difficulty][row as usize]
                        as *mut FrontEndScoreRecordView;
                    pad_left(&mut out, rank, 2, false);
                    out.extend_from_slice(b"  ");
                    append_cstr_ptr(&mut out, addr_of!((*rec).name) as *const u8, 9);
                    out.extend_from_slice(b"  ");
                    format_signed_width(&mut out, (*rec).score as i64, 9, false);
                    out.extend_from_slice(format!("{}", (*rec).scoreSuffix).as_bytes());
                    if (*rec).timestamp != 0 {
                        let date = front_end_localtime((*rec).timestamp);
                        out.extend_from_slice(
                            format!(
                                "  {:04}/{:02}/{:02} {:02}:{:02}  ",
                                date.tm_year + 1900,
                                date.tm_mon + 1,
                                date.tm_mday,
                                date.tm_hour,
                                date.tm_min
                            )
                            .as_bytes(),
                        );
                        out.extend_from_slice(bytes_at(
                            &g_FrontEndStageNames,
                            (*rec).stageNameIndex as i32,
                        ));
                        out.extend_from_slice(b"  ");
                        out.extend_from_slice(
                            format!("{:2.1}%", (*rec).slowdownRate).as_bytes(),
                        );
                    } else {
                        out.extend_from_slice(b"  ----/--/-- --:--  Stage -  ---%");
                    }
                }
                add_format_text_bytes(ascii, &mut position, &out);
                position.y += 18.0f32;
            }

            if (*controller).scoreEntryUnavailable == 0 {
                let alphabetLength = g_FrontEndScoreEntryAlphabet.len() as i32;
                position.x = 84.0f32;
                position.y = (*controller).cursor.current as f32 * 18.0f32 + 160.0f32;
                position.z = 0.0f32;
                (*ascii).color = 0xffffffff;
                let nameVec = cstr_vec_ptr(
                    addr_of!((*controller).scoreEntryName) as *const u8,
                );
                add_format_text_bytes(ascii, &mut position, &nameVec);

                position.x = ((*controller).scoreEntryNameCursor * 9) as f32 + 84.0f32;
                if (*controller).scoreEntryNameCursor == FRONT_END_SCORE_ENTRY_NAME_LENGTH {
                    position.x -= 9.0f32;
                }
                (*ascii).color = 0xffffff00;
                add_format_text_bytes(ascii, &mut position, b"_");

                (*ascii).color = 0xffffffff;
                position.x = 212.0f32;
                position.y = 360.0f32;
                position.z = 0.0f32;
                for key in 0..alphabetLength {
                    (*ascii).color = if (*controller).scoreEntryKeyboardCursor.current == key {
                        0xffffff00
                    } else {
                        0xff808080
                    };
                    let byte = if key < alphabetLength - 3 {
                        g_FrontEndScoreEntryAlphabet[key as usize]
                    } else if key == alphabetLength - 3 {
                        0x81
                    } else if key == alphabetLength - 2 {
                        0x7f
                    } else {
                        0x80
                    };
                    add_format_text_bytes(ascii, &mut position, &[byte]);
                    if (key as u32) % FRONT_END_SCORE_ENTRY_COLUMNS as u32
                        == (FRONT_END_SCORE_ENTRY_COLUMNS - 1) as u32
                    {
                        position.x = 212.0f32;
                        position.y += 16.0f32;
                    } else {
                        position.x += 18.0f32;
                    }
                }
                (*ascii).color = 0xffffffff;
            }
        }
        1
    }
}

// ---------------------------------------------------------------------------
// Replay save screen
// ---------------------------------------------------------------------------

impl FrontEndControllerView {
    // FrontEnd.cpp: UpdateReplaySave (target 0x00433570)
    pub unsafe fn UpdateReplaySave(controller: *mut FrontEndControllerView) -> i32 {
        match (*controller).screenState {
            FRONT_END_REPLAY_SAVE_INITIALIZE => {
                (*controller).cursor.count = 25;
                (*controller).cursor.wraps = 1;
                (*controller).cursor.Select(0);
                g_FrontEndSelectedStageRecord =
                    crate::GameStageDescriptor::stage_route_record_ptr(
                        crate::GameStageDescriptor::FRONT_END_SCORE_ENTRY_FORMAT_RECORD,
                    ) as *mut c_void;
                crate::GameScoreState::g_GameScoreState.selectedStage = 8;
                crate::FrontEnd::g_FrontEndSelectedStageMirror = 8;
                for replayNumber in 1..=25 {
                    let path = format!("th10_{:02}.rpy", replayNumber);
                    (*controller).replayFiles[(replayNumber - 1) as usize] =
                        ReplayManager::Load(&path);
                }
                (*controller).CreateVm(0x69);
                (*controller).SetScreenStateTarget(FRONT_END_REPLAY_SAVE_OPENING);
                if (*controller).stateTimer.current > 6 {
                    (*controller).SetScreenStateTarget(FRONT_END_REPLAY_SAVE_SELECT_SLOT);
                }
            }
            FRONT_END_REPLAY_SAVE_OPENING => {
                if (*controller).stateTimer.current > 6 {
                    (*controller).SetScreenStateTarget(FRONT_END_REPLAY_SAVE_SELECT_SLOT);
                }
            }
            FRONT_END_REPLAY_SAVE_SELECT_SLOT => {
                let cursor = &mut (*controller).cursor as *mut FrontEndCursorView;
                (*cursor).previous = (*cursor).current;
                if (g_FrontEndInput.pressed & FRONT_END_INPUT_UP) != 0
                    || (g_FrontEndInput.repeated & FRONT_END_INPUT_UP) != 0
                {
                    (*cursor).Move(-1);
                }
                if (g_FrontEndInput.pressed & FRONT_END_INPUT_DOWN) != 0
                    || (g_FrontEndInput.repeated & FRONT_END_INPUT_DOWN) != 0
                {
                    (*cursor).Move(1);
                }
                if (*cursor).previous != (*cursor).current {
                    FrontEndPlaySound(FRONT_END_SOUND_MOVE);
                }
                let pressed = read_replay_menu_pressed_input();
                if (pressed & FRONT_END_INPUT_CANCEL as u32) != 0 {
                    (*controller).SetScreenStateTarget(FRONT_END_REPLAY_SAVE_CLOSING);
                    FrontEndPlaySound(FRONT_END_SOUND_CANCEL);
                } else if (pressed & FRONT_END_INPUT_CONFIRM as u32) != 0 {
                    let keyboard =
                        &mut (*controller).scoreEntryKeyboardCursor as *mut FrontEndCursorView;
                    (*controller).selectedReplay = (*cursor).current;
                    (*keyboard).Select(0);
                    (*controller).scoreEntryKeyboardCursor.count =
                        g_FrontEndScoreEntryAlphabet.len() as i32;
                    (*controller).scoreEntryKeyboardCursor.wraps = 1;
                    let replayManager = g_ReplayManager;
                    if !replayManager.is_null() && !(*replayManager).replayData.is_null() {
                        let header = (*replayManager).replayData;
                        (*header).timestamp = front_end_time();
                        (*header).completionState = 8;
                    }
                    copy_last_name_into(
                        &mut (*controller).scoreEntryName,
                        front_end_profile_ptr().add(0x1d878),
                    );
                    (*controller).scoreEntryNameCursor = 0;
                    if !cstr_equals_spaces8((*controller).scoreEntryName.as_ptr()) {
                        (*keyboard).Move(-1);
                    }
                    let mut length = FRONT_END_SCORE_ENTRY_NAME_LENGTH;
                    while length > 0 {
                        if (*controller).scoreEntryName[(length - 1) as usize] != b' ' {
                            break;
                        }
                        length -= 1;
                    }
                    (*controller).scoreEntryNameCursor = length;
                    FrontEndPlaySound(FRONT_END_SOUND_SELECT);
                    (*controller).SetScreenStateTarget(FRONT_END_REPLAY_SAVE_ENTER_NAME);
                }
            }
            FRONT_END_REPLAY_SAVE_ENTER_NAME => {
                let keyboard =
                    &mut (*controller).scoreEntryKeyboardCursor as *mut FrontEndCursorView;
                (*keyboard).previous = (*keyboard).current;
                if FrontEndInputIsRepeated(&g_FrontEndInput, FRONT_END_INPUT_UP) != 0 {
                    (*keyboard).Move(-FRONT_END_SCORE_ENTRY_COLUMNS);
                }
                if FrontEndInputIsRepeated(&g_FrontEndInput, FRONT_END_INPUT_DOWN) != 0 {
                    (*keyboard).Move(FRONT_END_SCORE_ENTRY_COLUMNS);
                }
                if FrontEndInputIsRepeated(&g_FrontEndInput, FRONT_END_INPUT_LEFT) != 0 {
                    if (*keyboard).current % FRONT_END_SCORE_ENTRY_COLUMNS != 0 {
                        (*keyboard).Move(-1);
                    } else {
                        (*keyboard).Move(FRONT_END_SCORE_ENTRY_COLUMNS - 1);
                    }
                }
                if FrontEndInputIsRepeated(&g_FrontEndInput, FRONT_END_INPUT_RIGHT) != 0 {
                    if (*keyboard).current % FRONT_END_SCORE_ENTRY_COLUMNS
                        != FRONT_END_SCORE_ENTRY_COLUMNS - 1
                    {
                        (*keyboard).Move(1);
                    } else {
                        (*keyboard).Move(1 - FRONT_END_SCORE_ENTRY_COLUMNS);
                    }
                }
                if (*keyboard).previous != (*keyboard).current {
                    FrontEndPlaySound(FRONT_END_SOUND_MOVE);
                }

                if (g_FrontEndInput.pressed & FRONT_END_INPUT_CONFIRM) != 0 {
                    let alphabet = g_FrontEndScoreEntryAlphabet;
                    let alphabetLength = alphabet.len() as i32;
                    let key = (*keyboard).current;
                    if key >= 0 && key < alphabetLength - 3 {
                        let cursor = (*controller).scoreEntryNameCursor;
                        if cursor < FRONT_END_SCORE_ENTRY_NAME_LENGTH {
                            if cursor >= 0
                                && (cursor as usize) < (*controller).scoreEntryName.len()
                            {
                                (*controller).scoreEntryName[cursor as usize] =
                                    alphabet[key as usize];
                            }
                            (*controller).scoreEntryNameCursor = cursor + 1;
                            if (*controller).scoreEntryNameCursor
                                >= FRONT_END_SCORE_ENTRY_NAME_LENGTH
                            {
                                FrontEndCursorSetCurrent(alphabetLength - 1, keyboard);
                            }
                        } else if cursor - 1 >= 0
                            && ((cursor - 1) as usize) < (*controller).scoreEntryName.len()
                        {
                            (*controller).scoreEntryName[(cursor - 1) as usize] =
                                alphabet[key as usize];
                        }
                    } else if key == alphabetLength - 3 {
                        let cursor = (*controller).scoreEntryNameCursor;
                        if cursor < FRONT_END_SCORE_ENTRY_NAME_LENGTH {
                            if cursor >= 0
                                && (cursor as usize) < (*controller).scoreEntryName.len()
                            {
                                (*controller).scoreEntryName[cursor as usize] = b' ';
                            }
                            (*controller).scoreEntryNameCursor = cursor + 1;
                            if (*controller).scoreEntryNameCursor
                                >= FRONT_END_SCORE_ENTRY_NAME_LENGTH
                            {
                                FrontEndCursorSetCurrent(alphabetLength - 1, keyboard);
                            }
                        } else if cursor - 1 >= 0
                            && ((cursor - 1) as usize) < (*controller).scoreEntryName.len()
                        {
                            (*controller).scoreEntryName[(cursor - 1) as usize] = b' ';
                        }
                    } else if key == alphabetLength - 2 {
                        if (*controller).scoreEntryNameCursor == 0 {
                            return 1;
                        }
                        (*controller).scoreEntryNameCursor -= 1;
                        let c = (*controller).scoreEntryNameCursor;
                        if c >= 0 && (c as usize) < (*controller).scoreEntryName.len() {
                            (*controller).scoreEntryName[c as usize] = b' ';
                        }
                    } else if key == alphabetLength - 1 {
                        FrontEndPlaySound(FRONT_END_SOUND_UNLOCK);
                        let slot = (*controller).cursor.current;
                        let path = format!("th10_{:02}.rpy", slot + 1);
                        if slot >= 0 && slot < 50 {
                            let old = (*controller).replayFiles[slot as usize];
                            if !old.is_null() {
                                ReplayManager::Destroy(old);
                            }
                        }
                        let nameVec = cstr_vec_ptr(
                            addr_of!((*controller).scoreEntryName) as *const u8,
                        );
                        let nameStr = core::str::from_utf8(&nameVec).unwrap_or("");
                        let replayManager = g_ReplayManager;
                        if !replayManager.is_null() {
                            (*replayManager).SaveReplay(&path, nameStr);
                        }
                        if slot >= 0 && slot < 50 {
                            (*controller).replayFiles[slot as usize] =
                                ReplayManager::Load(&path);
                        }
                        cstr_copy(
                            front_end_profile_ptr().add(0x1d878),
                            (*controller).scoreEntryName.as_ptr(),
                        );
                        (*controller).SetScreenStateTarget(FRONT_END_REPLAY_SAVE_SELECT_SLOT);
                    }
                    FrontEndPlaySound(FRONT_END_SOUND_SELECT);
                }
                if (g_FrontEndInput.pressed & FRONT_END_INPUT_CANCEL) != 0 {
                    if (*controller).scoreEntryNameCursor == 0 {
                        (*controller).SetScreenStateTarget(FRONT_END_REPLAY_SAVE_SELECT_SLOT);
                    } else {
                        FrontEndPlaySound(FRONT_END_SOUND_CANCEL);
                        (*controller).scoreEntryNameCursor -= 1;
                        let c = (*controller).scoreEntryNameCursor;
                        if c >= 0 && (c as usize) < (*controller).scoreEntryName.len() {
                            (*controller).scoreEntryName[c as usize] = b' ';
                        }
                    }
                }
            }
            FRONT_END_REPLAY_SAVE_CLOSING => {
                if (*controller).stateTimer.current >= 6 {
                    DeleteVm(controller, 0x69);
                    (*controller).MarkVmInterrupt(0x5a, 8);
                    (*controller).MarkVmInterrupt(0x5b, 8);
                    DeleteVm(controller, 0x5e);
                    EnemyMarkPendingInterrupt(&mut (*controller).difficultyAuxVmId.value);
                    (*controller).SetScreenTarget(FRONT_END_SCREEN_MAIN_MENU_RETURN);
                    (*controller).cursor.Pop();
                    let recorded = g_ReplayManager;
                    if !recorded.is_null() {
                        ReplayManager::Destroy(recorded);
                        g_ReplayManager = null_mut();
                    }
                    FrontEndLoadMusic(0, "bgm/th10_02.wav");
                    FrontEndPlayMusic(0, 0);
                    for i in 0..25 {
                        let replay = (*controller).replayFiles[i];
                        if !replay.is_null() {
                            ReplayManager::Destroy(replay);
                            (*controller).replayFiles[i] = null_mut();
                        }
                    }
                    for i in 25..50 {
                        (*controller).replayFiles[i] = null_mut();
                    }
                }
            }
            _ => {}
        }
        1
    }

    // FrontEnd.cpp: DrawReplaySave (target 0x00433B30)
    pub unsafe fn DrawReplaySave(controller: *mut FrontEndControllerView) -> i32 {
        let ascii = g_AsciiManagerView;
        if ascii.is_null() {
            return 1;
        }
        match (*controller).screenState {
            FRONT_END_REPLAY_SAVE_ENTER_NAME => {
                let mut position = AnmFloat3View::from_xyz(58.0f32, 240.0f32, 0.0f32);
                let slot = (*controller).selectedReplay;
                if (*controller).stateTimer.current < 10 {
                    position.y = (10.0f32 - (*controller).stateTimer.subframe)
                        * (((slot * 15 + 80) as f32) - 240.0f32)
                        * 0.1f32
                        + 240.0f32;
                }
                let replayManager = g_ReplayManager;
                if !replayManager.is_null() && !(*replayManager).replayData.is_null() {
                    let data = (*replayManager).replayData;
                    let mut out = Vec::new();
                    append_replay_header(
                        &mut out,
                        slot + 1,
                        b"        ",
                        (*data).timestamp,
                        (*data).character,
                        (*data).shotType,
                        (*data).difficulty,
                        8,
                        (*data).slowRate,
                    );
                    add_format_text_bytes(ascii, &mut position, &out);
                }
                if (*controller).stateTimer.current >= 10 {
                    let alphabetLength = g_FrontEndScoreEntryAlphabet.len() as i32;
                    position.x = 112.0f32;
                    position.y = 240.0f32;
                    position.z = 0.0f32;
                    (*ascii).color = 0xffffffff;
                    let nameVec = cstr_vec_ptr(
                        addr_of!((*controller).scoreEntryName) as *const u8,
                    );
                    add_format_text_bytes(ascii, &mut position, &nameVec);
                    position.x = ((*controller).scoreEntryNameCursor * 9) as f32 + 112.0f32;
                    if (*controller).scoreEntryNameCursor == FRONT_END_SCORE_ENTRY_NAME_LENGTH
                    {
                        position.x -= 9.0f32;
                    }
                    (*ascii).color = 0xffffff00;
                    add_format_text_bytes(ascii, &mut position, b"_");
                    (*ascii).color = 0xffffffff;
                    position.x = 212.0f32;
                    position.y = 360.0f32;
                    position.z = 0.0f32;
                    for key in 0..alphabetLength {
                        (*ascii).color = if (*controller).scoreEntryKeyboardCursor.current == key {
                            0xffffff00
                        } else {
                            0xff808080
                        };
                        let byte = if key < alphabetLength - 3 {
                            g_FrontEndScoreEntryAlphabet[key as usize]
                        } else if key == alphabetLength - 3 {
                            0x81
                        } else if key == alphabetLength - 2 {
                            0x7f
                        } else {
                            0x80
                        };
                        add_format_text_bytes(ascii, &mut position, &[byte]);
                        if (key as u32) % FRONT_END_SCORE_ENTRY_COLUMNS as u32
                            == (FRONT_END_SCORE_ENTRY_COLUMNS - 1) as u32
                        {
                            position.x = 212.0f32;
                            position.y += 16.0f32;
                        } else {
                            position.x += 18.0f32;
                        }
                    }
                    (*ascii).color = 0xffffffff;
                }
            }
            FRONT_END_REPLAY_SAVE_SELECT_SLOT => {
                let mut position = AnmFloat3View::from_xyz(58.0f32, 80.0f32, 0.0f32);
                (*ascii).drawShadow = 1;
                for slot in 0..25i32 {
                    (*ascii).color = if (*controller).cursor.current == slot {
                        0xffffff00
                    } else {
                        0xff808080
                    };
                    let replay = (*controller).replayFiles[slot as usize];
                    let mut out = Vec::new();
                    if !replay.is_null() && !(*replay).replayData.is_null() {
                        let data = (*replay).replayData;
                        let nameBytes = (*data).replayName;
                        let nameLen = cstr_len(nameBytes.as_ptr());
                        append_replay_header(
                            &mut out,
                            slot + 1,
                            &nameBytes[..nameLen],
                            (*data).timestamp,
                            (*data).character,
                            (*data).shotType,
                            (*data).difficulty,
                            (*data).completionState,
                            (*data).slowRate,
                        );
                    } else {
                        out.extend_from_slice(
                            format!(
                                "No.{:02} -------- --/--/-- --:-- ------- ------- --- ---%",
                                slot + 1
                            )
                            .as_bytes(),
                        );
                    }
                    add_format_text_bytes(ascii, &mut position, &out);
                    position.y += 15.0f32;
                }
            }
            _ => return 1,
        }
        (*ascii).color = 0xffffffff;
        (*ascii).drawShadow = 0;
        1
    }
}

// ---------------------------------------------------------------------------
// FrontEnd.cpp: FrontEndInsertScore (target 0x00421FA0)
// ---------------------------------------------------------------------------

pub unsafe fn FrontEndInsertScore(table: *mut FrontEndScoreTableView) -> i32 {
    if table.is_null() {
        return -1;
    }
    let difficulty = g_ReplayDifficulty;
    if difficulty < 0 || difficulty >= 5 {
        return -1;
    }
    let diff = difficulty as usize;
    let currentScore = crate::GameScoreState::g_GameScoreState.score;
    let mut row = 0usize;
    while row < 10 {
        if (*table).records[diff][row].score <= currentScore {
            break;
        }
        row += 1;
    }
    if row >= 10 {
        return -1;
    }
    let mut index = 9usize;
    while index > row {
        (*table).records[diff][index] = (*table).records[diff][index - 1];
        index -= 1;
    }
    let rec = &mut (*table).records[diff][row] as *mut FrontEndScoreRecordView;
    (*rec).score = currentScore;
    (*rec).scoreSuffix = crate::GameScoreState::g_GameScoreState.startupValue90 as i8;
    (*rec).stageNameIndex = crate::GameScoreState::g_GameScoreState.selectedStage as i8;
    (*rec).timestamp = front_end_time();
    cstr_copy_bytes((*rec).name.as_mut_ptr(), b"        ");
    let timing = g_ReplayTimingSource;
    let slowdown = if timing.is_null() {
        100.0f32
    } else {
        100.0f32
            - (((*timing).lagNumerator / (*timing).lagDenominator) as f32) * 100.0f32
    };
    (*rec).slowdownRate = slowdown;
    row as i32
}

// ---------------------------------------------------------------------------
// Music room
// ---------------------------------------------------------------------------

unsafe fn create_music_preview_vm(loaded: *mut AnmLoadedView, script: i32) -> AnmVmIdView {
    let manager = g_AnmRenderManagerView;
    if manager.is_null() || loaded.is_null() {
        return AnmVmIdView::new();
    }
    let vm = (*manager).AllocateVm();
    if vm.is_null() {
        return AnmVmIdView::new();
    }
    (*vm).flags35C |= 0x4000_0000u32;
    (*vm).renderLayer = 15;
    (*loaded).InitializeVm(vm, script);
    (*manager).AddVmVariant0(vm)
}

unsafe fn create_music_track_row_vm(loaded: *mut AnmLoadedView, script: i32) -> AnmVmIdView {
    let manager = g_AnmRenderManagerView;
    if manager.is_null() || loaded.is_null() {
        return AnmVmIdView::new();
    }
    let vm = (*manager).AllocateVm();
    if vm.is_null() {
        return AnmVmIdView::new();
    }
    let flags = (*vm).flags35C;
    (*vm).renderLayer = 15;
    (*vm).flags35C = flags | 0x4000_0000u32;
    (*loaded).InitializeVm(vm, script);
    (*manager).AddVmVariant0(vm)
}

unsafe fn close_music_room(controller: *mut FrontEndControllerView) {
    let manager = g_AnmRenderManagerView;
    if !(*controller).musicText.is_null() {
        free_front_end_music_text((*controller).musicText);
        (*controller).musicText = null_mut();
    }
    (*controller).musicText = null_mut();
    (*controller).cursor.Pop();
    let trackCount = (*controller).musicTrackCount;
    for i in 0..trackCount {
        if i >= 0 && (i as usize) < (*controller).musicRowVmIds.len() {
            EnemyMarkPendingInterrupt(&mut (*controller).musicRowVmIds[i as usize].value);
        }
    }
    for i in 0..8usize {
        let id = (*controller).musicCommentVmIds[i].value;
        if manager.is_null() {
            continue;
        }
        let vm = (*manager).FindVm(AnmVmIdView::from_value(id));
        if !vm.is_null() {
            (*vm).pendingInterrupt = 1;
            if (*vm).layerNode.previous.is_null() {
                let mut node = (*vm).layerNode.next;
                while !node.is_null() {
                    let child = (*node).owner as *mut AnmVmView;
                    if !child.is_null() {
                        (*child).pendingInterrupt = 1;
                    }
                    node = (*node).next;
                }
            }
        }
    }
    FrontEndPlaySound(11);
    set_screen_state(controller, 3);
}

unsafe fn draw_music_comment_line(controller: *mut FrontEndControllerView) {
    let manager = g_AnmRenderManagerView;
    if manager.is_null() {
        return;
    }
    let line = (*controller).musicCommentLine;
    if line < 0 || line >= 8 {
        return;
    }
    let lineIdx = line as usize;
    let mut vm = (*controller).musicCommentVmIds[lineIdx].GetVm();
    let profile = front_end_profile_ptr();
    let selected = (*controller).musicSelectedTrack;
    let locked = selected >= 0 && selected < 32
        && *profile.add(0x1d892 + selected as usize) == 0;
    if locked && (*controller).musicWarning != 0 {
        let bytes = g_MusicWarningLines[lineIdx.min(g_MusicWarningLines.len() - 1)];
        draw_text_left_bytes(&mut *manager, vm, 0x8080ff, bytes);
    } else if selected >= 0 && selected < 32 {
        let commentPtr = (*controller).musicComments[selected as usize][lineIdx].as_ptr();
        let bytes = cstr_bytes(commentPtr);
        draw_text_left_bytes(&mut *manager, vm, 0xffffff, bytes);
    }
    if !vm.is_null() {
        (*vm).pendingInterrupt = 2;
    }
    (*controller).musicCommentLine += 1;
}

// FrontEnd.cpp: FrontEndUpdateMusicRoom
pub unsafe fn FrontEndUpdateMusicRoom(controller: *mut FrontEndControllerView) -> i32 {
    let mut position = AnmFloat3View::new();
    let manager = g_AnmRenderManagerView;

    match (*controller).screenState {
        0 => {
            if (*controller).stateTimer.current == 1 {
                (*controller).cursor.count = 6;
                (*controller).cursor.Select(0);
                let vm5f = if manager.is_null() {
                    null_mut()
                } else {
                    (*manager).FindVm(AnmVmIdView::from_value(
                        (*controller).vmIds[0x5f].value,
                    ))
                };
                if vm5f.is_null() {
                    (*controller).CreateVm(0x5f);
                    let ascii = g_AsciiManagerView;
                    if !ascii.is_null() {
                        let resource = (*ascii).asciiAnm;
                        if !resource.is_null() {
                            let id = (*resource).CreateVmVariant0(8, 15);
                            (*controller).difficultyAuxVmId.value = id.value;
                        }
                    }
                }
                (*controller).CreateVm(0x67);
                let mut count = 0i32;
                let mut remaining = 0i32;
                let opened = FileSystem::OpenFile("musiccmt.txt", Some(&mut remaining), 0);
                let mut cursor: *mut u8 = null_mut();
                match opened {
                    Some(mut data) => {
                        let originalLen = data.len();
                        data.push(0);
                        let len = data.len();
                        let capacity = data.capacity();
                        let ptr = data.as_mut_ptr();
                        core::mem::forget(data);
                        g_FrontEndMusicTextLength = len as i32;
                        g_FrontEndMusicTextCapacity = capacity;
                        (*controller).musicText = ptr;
                        remaining = originalLen as i32;
                        cursor = ptr;
                    }
                    None => {
                        (*controller).musicText = null_mut();
                        g_FrontEndMusicTextLength = 0;
                        g_FrontEndMusicTextCapacity = 0;
                    }
                }
                if cursor.is_null() {
                    close_music_room(controller);
                    return 0;
                }
                while remaining > 0 {
                    if *cursor == b'#' || *cursor != b'@' {
                        cursor = front_end_music_skip_line(cursor, &mut remaining as *mut i32);
                    } else {
                        if count >= 32 {
                            break;
                        }
                        let countIdx = count as usize;
                        cursor = front_end_music_copy_line(
                            (*controller).musicPaths[countIdx].as_mut_ptr(),
                            cursor.add(1),
                            &mut remaining as *mut i32,
                        );
                        cursor = front_end_music_copy_line(
                            (*controller).musicTitles[countIdx].as_mut_ptr(),
                            cursor,
                            &mut remaining as *mut i32,
                        );
                        for line in 0..8usize {
                            cursor = front_end_music_copy_line(
                                (*controller).musicComments[countIdx][line].as_mut_ptr(),
                                cursor,
                                &mut remaining as *mut i32,
                            );
                        }
                        count += 1;
                    }
                }
                (*controller).cursor.count = count;
                (*controller).cursor.Select(0);
                (*controller).musicListOffset = 0;
                (*controller).musicTrackCount = count;
                for i in 0..8usize {
                    let id = create_music_preview_vm(
                        g_FrontEndMusicCommentAnm,
                        i as i32 + 0x27,
                    );
                    (*controller).musicCommentVmIds[i].value = id.value;
                }
                (*controller).musicCommentLine = 0;
                (*controller).musicSelectedTrack = 0;
                (*controller).musicWarning = 0;
            }
            if (*controller).stateTimer.current < 10 {
                let currentTimer = (*controller).stateTimer.current;
                position.x = 64.0f32;
                position.z = 0.0f32;
                position.y = 96.0f32
                    - ((*controller).musicListOffset as f32) * 20.0f32
                    + ((currentTimer * 40 - 40) as f32);
                for i in (currentTimer * 2 - 2)..(currentTimer * 2) {
                    if i >= (*controller).musicTrackCount {
                        break;
                    }
                    if i < 0 || i >= 20 {
                        continue;
                    }
                    let created = create_music_track_row_vm((*controller).frontAnm, i + 0xad);
                    (*controller).musicRowVmIds[i as usize].value = created.value;
                    let rowId =
                        &mut (*controller).musicRowVmIds[i as usize] as *mut FrontEndVmIdStorageView;
                    if manager.is_null() {
                        position.y += 20.0f32;
                        continue;
                    }
                    let vm = (*manager).FindVm(AnmVmIdView::from_value((*rowId).value));
                    if vm.is_null() {
                        (*rowId).value = 0;
                        position.y += 20.0f32;
                        continue;
                    }
                    let profile = front_end_profile_ptr();
                    let unlocked = *profile.add(0x1d892 + i as usize) != 0;
                    if unlocked {
                        let titlePtr = (*controller).musicTitles[i as usize].as_ptr();
                        let title = cstr_bytes(titlePtr).to_vec();
                        draw_text_left_bytes(&mut *manager, vm, 0xffffff, &title);
                    } else {
                        let mut out = Vec::new();
                        out.extend_from_slice(format!("No.{}  ", i + 1).as_bytes());
                        for _ in 0..11 {
                            out.push(0x81);
                            out.push(0x48);
                        }
                        draw_text_left_bytes(&mut *manager, vm, 0xffffff, &out);
                    }
                    if i >= (*controller).musicListOffset
                        && i < (*controller).musicListOffset + 10
                    {
                        (*vm).flags35C |= 2u32;
                    } else {
                        (*vm).flags35C &= !2u32;
                    }
                    if i == (*controller).cursor.current {
                        position.x -= 4.0f32;
                    }
                    StartMusicRowInterpolation(
                        vm,
                        4,
                        &(*vm).position as *const AnmFloat3View,
                        &position as *const AnmFloat3View,
                        0,
                    );
                    if i == (*controller).cursor.current {
                        position.x += 4.0f32;
                    }
                    position.y += 20.0f32;
                    (*vm).pendingInterrupt = if i != (*controller).cursor.current { 3 } else { 2 };
                }
            }
            if (*controller).stateTimer.current >= 10 {
                set_screen_state(controller, 1);
            }
        }
        1 => {
            if (*controller).stateTimer.current % 2 == 0
                && (*controller).musicCommentLine < 8
            {
                draw_music_comment_line(controller);
            }
            if (*controller).stateTimer.current > 4 {
                (*controller).SetScreenStateTarget(2);
            }
        }
        2 => {
            if (*controller).stateTimer.current % 2 == 0
                && (*controller).musicCommentLine < 8
            {
                draw_music_comment_line(controller);
            }
            {
                let menuCursor = &mut (*controller).cursor as *mut FrontEndCursorView;
                (*menuCursor).previous = (*menuCursor).current;
                if input_repeated(0x10) != 0 {
                    (*menuCursor).Move(-1);
                }
                if input_repeated(0x20) != 0 {
                    (*menuCursor).Move(1);
                }
                if (*menuCursor).previous != (*menuCursor).current {
                    FrontEndPlaySound(12);
                    let scroll = (*controller).musicListOffset;
                    let selection = (*menuCursor).current;
                    if selection < scroll {
                        (*controller).musicListOffset = selection;
                    } else if selection >= scroll + 10 {
                        (*controller).musicListOffset = selection - 9;
                    }
                    position.x = 64.0f32;
                    position.z = 0.0f32;
                    position.y = 96.0f32 - ((*controller).musicListOffset as f32) * 20.0f32;
                    let trackCount = (*controller).musicTrackCount;
                    for i in 0..trackCount {
                        if i < 0 || i >= 20 {
                            break;
                        }
                        let rowId =
                            &mut (*controller).musicRowVmIds[i as usize] as *mut FrontEndVmIdStorageView;
                        let vm = if manager.is_null() {
                            null_mut()
                        } else {
                            (*manager).FindVm(AnmVmIdView::from_value((*rowId).value))
                        };
                        if vm.is_null() {
                            (*rowId).value = 0;
                        } else {
                            if i >= (*controller).musicListOffset
                                && i < (*controller).musicListOffset + 10
                            {
                                (*vm).flags35C |= 2u32;
                            } else {
                                (*vm).flags35C &= !2u32;
                            }
                            if i == (*menuCursor).current {
                                position.x -= 4.0f32;
                            }
                            if ((*vm).position.y - position.y).abs() < 40.0f32 {
                                StartMusicRowInterpolation(
                                    vm,
                                    4,
                                    &(*vm).position as *const AnmFloat3View,
                                    &position as *const AnmFloat3View,
                                    0,
                                );
                            } else {
                                (*vm).position = position;
                            }
                            if i == (*menuCursor).current {
                                position.x += 4.0f32;
                            }
                            (*vm).pendingInterrupt =
                                if i != (*menuCursor).current { 3 } else { 2 };
                        }
                        position.y += 20.0f32;
                    }
                    (*controller).musicWarning = 0;
                }
            }
            if (g_FrontEndInput.pressed & 0x1001) != 0 {
                for i in 0..8usize {
                    if manager.is_null() {
                        break;
                    }
                    let id = (*controller).musicCommentVmIds[i].value;
                    let vm = (*manager).FindVm(AnmVmIdView::from_value(id));
                    if !vm.is_null() {
                        (*vm).pendingInterrupt = 3;
                        if (*vm).layerNode.previous.is_null() {
                            let mut node = (*vm).layerNode.next;
                            while !node.is_null() {
                                let child = (*node).owner as *mut AnmVmView;
                                if !child.is_null() {
                                    (*child).pendingInterrupt = 3;
                                }
                                node = (*node).next;
                            }
                        }
                    }
                }
                (*controller).musicSelectedTrack = (*controller).cursor.current;
                (*controller).musicCommentLine = 0;
                reset_state_timer(controller);
                let selected = (*controller).musicSelectedTrack;
                let profile = front_end_profile_ptr();
                let locked = selected >= 0
                    && selected < 32
                    && *profile.add(0x1d892 + selected as usize) == 0;
                if locked && (*controller).musicWarning == 0 {
                    if (g_FrontEndSupervisorFlags & 0x10) != 0 {
                        FrontEndQueueSoundCommand("dummy", 4, 0);
                    } else {
                        FrontEndQueueSoundCommand("dummy", 3, 0);
                    }
                    (*controller).musicWarning = 1;
                    return 0;
                }
                let cur = (*controller).cursor.current;
                if cur >= 0 && cur < 32 {
                    let pathPtr = (*controller).musicPaths[cur as usize].as_ptr();
                    let path = cstr_bytes(pathPtr).to_vec();
                    if let Ok(pathStr) = core::str::from_utf8(&path) {
                        FrontEndLoadMusic(0, pathStr);
                    }
                }
                if (g_FrontEndSupervisorFlags & 0x10) != 0 {
                    FrontEndQueueSoundCommand("dummy", 4, 0);
                }
                FrontEndQueueSoundCommand("dummy", 2, 0);
                *front_end_profile_ptr().add(0x1d892) = 1;
                (*controller).musicWarning = 0;
                return 0;
            }
            if (g_FrontEndInput.pressed & 0x0a) == 0 {
                return 0;
            }
            close_music_room(controller);
            return 0;
        }
        3 => {
            if (*controller).stateTimer.current >= 10 {
                DeleteVm(controller, 0x67);
                (*controller).MarkVmInterrupt(0x5a, 8);
                (*controller).MarkVmInterrupt(0x5b, 8);
                DeleteVm(controller, 0x5f);
                EnemyMarkPendingInterrupt(&mut (*controller).difficultyAuxVmId.value);
                (*controller).SetScreenTarget(2);
                FrontEndLoadMusic(0, "bgm/th10_02.wav");
                FrontEndPlayMusic(0, 0);
                (*controller).cursor.Pop();
            }
        }
        _ => {}
    }
    0
}

// ---------------------------------------------------------------------------
// ResultMenu / pause-menu controller (physically in FrontEnd.cpp)
// ---------------------------------------------------------------------------

const RESULT_MENU_PAUSE_CLOSED: i32 = 0;
const RESULT_MENU_PAUSE_OPENING: i32 = 1;
const RESULT_MENU_PAUSE_CHOOSING: i32 = 2;
const RESULT_MENU_PAUSE_CLOSING: i32 = 3;
const RESULT_MENU_PAUSE_CONFIRM_OPENING: i32 = 4;
const RESULT_MENU_PAUSE_CONFIRM_RESOLVING: i32 = 5;

unsafe fn result_menu_sound(soundId: i32) {
    FrontEndPlaySound(soundId);
}

// FrontEnd.cpp: ResultMenuPendingSix(const AnmVmIdView &id)
pub unsafe fn ResultMenuPendingSix(id: &AnmVmIdView) {
    crate::ResultMenu::ResultMenuPendingSix(id as *const AnmVmIdView);
}

// FrontEnd.cpp: ResultMenuPendingThree(AnmVmIdView *id)
pub unsafe fn ResultMenuPendingThree(id: *mut AnmVmIdView) {
    crate::ResultMenu::ResultMenuPendingThree(id);
}

// FrontEnd.cpp: ResultMenuFindScript(AnmVmIdView *id, int scriptIndex)
pub unsafe fn ResultMenuFindScript(id: *mut AnmVmIdView, scriptIndex: i32) -> AnmVmIdView {
    if id.is_null() {
        return AnmVmIdView::new();
    }
    find_animation_child(&mut *id, scriptIndex)
}

unsafe fn result_menu_find_script_storage(
    id: *mut ResultMenuVmIdStorage,
    scriptIndex: i32,
) -> AnmVmIdView {
    if id.is_null() {
        return AnmVmIdView::new();
    }
    find_animation_child((*id).as_id_mut(), scriptIndex)
}

// FrontEnd.cpp: ResultMenuSynchronizeScore (target 0x421F60)
pub unsafe fn ResultMenuSynchronizeScore(gui: *mut GuiView) {
    if gui.is_null() {
        return;
    }
    (*gui).value9E78 = crate::GameScoreState::g_GameScoreState.score;
    let score = (*gui).value9E78;
    if crate::GameScoreState::g_GameScoreState.unknown00 < score {
        crate::GameScoreState::g_GameScoreState.unknown00 = score;
    }
}

// FrontEnd.cpp: ResultMenuClose (target 0x423510)
pub unsafe fn ResultMenuClose(menu: *mut ResultMenuView) {
    if menu.is_null() {
        return;
    }
    (*menu).state = 13;
    (*menu).timer.SetCurrent(0);
    EnemyMarkPendingInterrupt(&mut (*menu).secondaryVm.value);
    EnemyMarkPendingInterrupt(&mut (*menu).mainVm.value);
    g_AnmGameSpeed = (*menu).savedSpeed;
}

// FrontEnd.cpp: ResultMenuPrepareScore (target 0x423570)
pub unsafe fn ResultMenuPrepareScore(menu: *mut ResultMenuView) {
    if menu.is_null() {
        return;
    }
    if crate::GameScoreState::g_GameScoreState.selectedStage == 7 && (*menu).completed != 0 {
        g_FrontEndScoreFormatTable = crate::GameStageDescriptor::stage_route_record_ptr(
            crate::GameStageDescriptor::FRONT_END_SCORE_ENTRY_FORMAT_RECORD,
        ) as *mut c_void;
        crate::GameScoreState::g_GameScoreState.selectedStage = 8;
        g_FrontEndSelectedStageMirror = 8;
    }
    let row = FrontEndInsertScore(get_front_end_score_table(
        crate::GameScoreState::g_GameScoreState.history.statisticsGroupB + crate::GameScoreState::g_GameScoreState.history.statisticsGroupA * 3,
    ));
    if crate::GameScoreState::g_GameScoreState.selectedStage == 7 && (*menu).completed != 0 {
        g_FrontEndScoreFormatTable = crate::GameStageDescriptor::stage_route_record_ptr(
            crate::GameStageDescriptor::FRONT_END_DEFAULT_SCORE_FORMAT_RECORD,
        ) as *mut c_void;
        crate::GameScoreState::g_GameScoreState.selectedStage = 7;
        g_FrontEndSelectedStageMirror = 7;
    }
    if row >= 0 {
        let cursor = &mut (*menu).cursor as *mut crate::SptTest::ScriptViewerCursorView
            as *mut FrontEndCursorView;
        let keyboard = &mut (*menu).keyboard as *mut crate::SptTest::ScriptViewerCursorView
            as *mut FrontEndCursorView;
        (*cursor).count = 25;
        (*cursor).wraps = 1;
        (*cursor).Select(row);
        (*keyboard).Select(0);
        (*keyboard).count = g_FrontEndScoreEntryAlphabet.len() as i32;
        (*keyboard).wraps = 1;
        copy_last_name_into(&mut (*menu).name, front_end_profile_ptr().add(0x1d878));
        (*menu).nameIndex = 0;
        if !cstr_equals_spaces8((*menu).name.as_ptr()) {
            (*keyboard).Move(-1);
        }
        let mut length = 8i32;
        while length > 0 {
            if (*menu).name[(length - 1) as usize] != b' ' {
                break;
            }
            length -= 1;
        }
        (*menu).nameIndex = length;
        (*menu).scoreUnavailable = 0;
    } else {
        (*menu).scoreUnavailable = 1;
    }
}

unsafe fn result_menu_enter_save_choice(menu: *mut ResultMenuView, selection: i32) {
    (*menu).state = 8;
    let cursor = &mut (*menu).cursor as *mut crate::SptTest::ScriptViewerCursorView
        as *mut FrontEndCursorView;
    (*cursor).count = 3;
    (*cursor).wraps = 1;
    (*cursor).Select(selection);
    crate::ResultMenu::ResultMenuPendingThree((*menu).mainVm.as_id_ptr());
    (*menu)
        .mainVm
        .SetInterrupt(((*cursor).current + 7) as i16);
}

// FrontEnd.cpp: ResultMenuUpdateResult (target 0x4236F0)
pub unsafe fn ResultMenuUpdateResult(menu: *mut ResultMenuView) {
    if menu.is_null() {
        return;
    }
    let entryState = (*menu).state;
    match entryState {
        6 => {
            if (*menu).timer.current >= 10 && (g_FrontEndInput.pressed & 0x1001) != 0 {
                result_menu_sound(10);
                (*menu).state = 7;
                (*menu).mainVm.SetInterrupt(2);
                (*menu).timer.SetCurrent(0);
            }
        }
        7 => {
            if (*menu).timer.current < 10 {
                return;
            }
            ResultMenuSynchronizeScore(g_GuiView);
            if (g_GameRuntimeFlags & 0x10) != 0 {
                let shotWord = (crate::GameScoreState::g_GameScoreState.history.statisticsGroupA as u32)
                    .wrapping_mul(3u32)
                    .wrapping_add(crate::GameScoreState::g_GameScoreState.history.statisticsGroupB as u32);
                let stageWord = (crate::GameScoreState::g_GameScoreState.selectedStage as u32)
                    .wrapping_add((g_ReplayDifficulty as u32).wrapping_mul(6u32));
                let profile = front_end_profile_ptr();
                let record = profile.add(
                    shotWord
                        .wrapping_mul(0x437cu32)
                        .wrapping_add(0x4dcu32)
                        .wrapping_add(stageWord.wrapping_mul(8u32)) as usize,
                ) as *mut i32;
                if crate::GameScoreState::g_GameScoreState.score > *record {
                    *record = crate::GameScoreState::g_GameScoreState.score;
                }
                result_menu_enter_save_choice(menu, 2);
                return;
            }

            ResultMenuPrepareScore(menu);
            (*menu).timer.SetCurrent(0);
            if (*menu).scoreUnavailable == 0 {
                (*menu).state = 12;
                (*menu).mainVm.ClearFlag2();
                return;
            }
            result_menu_enter_save_choice(menu, 2);
        }
        8 => {
            {
                let rows = &mut (*menu).cursor as *mut crate::SptTest::ScriptViewerCursorView
                    as *mut FrontEndCursorView;
                (*rows).previous = (*rows).current;
                if (g_FrontEndInput.pressed & 0x10) != 0
                    || (g_FrontEndInput.repeated & 0x10) != 0
                {
                    (*rows).Move(-1);
                }
                if (g_FrontEndInput.pressed & 0x20) != 0
                    || (g_FrontEndInput.repeated & 0x20) != 0
                {
                    (*rows).Move(1);
                }
                if (*rows).previous != (*rows).current {
                    (*menu).mainVm.SetInterrupt(((*rows).current + 7) as i16);
                    result_menu_sound(12);
                }
            }
            if (g_FrontEndInput.pressed & 0x1001) != 0 {
                let mut choice = (*menu).cursor.current;
                let mut child = result_menu_find_script_storage(
                    &mut (*menu).mainVm as *mut ResultMenuVmIdStorage,
                    choice + 0x7c,
                );
                crate::ResultMenu::ResultMenuPendingSix(&child as *const AnmVmIdView);
                result_menu_sound(10);
                (*menu).state = 13;
                (*menu).timer.SetCurrent(0);
                ResultMenuSynchronizeScore(g_GuiView);
                choice = (*menu).cursor.current;
                match choice {
                    1 => {
                        (*menu).state = 10;
                        (*menu).timer.SetCurrent(0);
                        (*menu).mainVm.ClearFlag2();
                        let cursor =
                            &mut (*menu).cursor as *mut crate::SptTest::ScriptViewerCursorView
                                as *mut FrontEndCursorView;
                        (*cursor).Push();
                        (*cursor).count = 25;
                        (*cursor).wraps = 1;
                        (*cursor).Select(0);
                        for slot in 1..=25 {
                            let path = format!("th10_{:02}.rpy", slot);
                            (*menu).replayFiles[(slot - 1) as usize] = ReplayManager::Load(&path);
                        }
                    }
                    2 => {
                        (*menu).state = 13;
                        (*menu).timer.SetCurrent(0);
                        result_menu_sound(10);
                    }
                    _ => {}
                }
            }
            if (g_FrontEndInput.pressed & 0x0a) != 0 {
                result_menu_sound(11);
                if (*menu).cursor.current != 2 {
                    cursor_select(
                        &mut (*menu).cursor as *mut crate::SptTest::ScriptViewerCursorView
                            as *mut c_void,
                        2,
                    );
                    (*menu)
                        .mainVm
                        .SetInterrupt(((*menu).cursor.current + 7) as i16);
                }
            }
        }
        10 => {
            if (*menu).timer.current < 10 {
                return;
            }
            {
                let rows = &mut (*menu).cursor as *mut crate::SptTest::ScriptViewerCursorView
                    as *mut FrontEndCursorView;
                (*rows).previous = (*rows).current;
                if FrontEndInputIsRepeated(&g_FrontEndInput, 0x10) != 0 {
                    (*rows).Move(-1);
                }
                if FrontEndInputIsRepeated(&g_FrontEndInput, 0x20) != 0 {
                    (*rows).Move(1);
                }
                if (*rows).previous != (*rows).current {
                    result_menu_sound(12);
                }
            }
            if (g_FrontEndInput.pressed & 0x1001) != 0 {
                (*menu).state = 11;
                (*menu).timer.SetCurrent(0);
                let keyboard = &mut (*menu).keyboard
                    as *mut crate::SptTest::ScriptViewerCursorView
                    as *mut FrontEndCursorView;
                (*keyboard).Select(0);
                (*keyboard).count = g_FrontEndScoreEntryAlphabet.len() as i32;
                (*keyboard).wraps = 1;
                let replayManager = g_ReplayManager;
                if !replayManager.is_null() && !(*replayManager).replayData.is_null() {
                    let data = (*replayManager).replayData;
                    (*data).timestamp = front_end_time();
                    if (*menu).completed != 0 && (g_GameRuntimeFlags & 0x10) == 0 {
                        (*data).completionState = 8;
                    } else {
                        (*data).completionState = crate::GameScoreState::g_GameScoreState.selectedStage;
                    }
                }
                copy_last_name_into(
                    &mut (*menu).name,
                    front_end_profile_ptr().add(0x1d878),
                );
                (*menu).nameIndex = 0;
                if !cstr_equals_spaces8((*menu).name.as_ptr()) {
                    (*keyboard).Move(-1);
                }
                let mut length = 8i32;
                loop {
                    if (*menu).name[(length - 1) as usize] != b' ' {
                        break;
                    }
                    length -= 1;
                    if length <= 0 {
                        break;
                    }
                }
                (*menu).nameIndex = length;
                result_menu_sound(10);
                return;
            }
            if (g_FrontEndInput.pressed & 0x0a) != 0 {
                (*menu).state = 8;
                (*menu).timer.SetCurrent(0);
                (*menu).mainVm.SetFlag2();
                let cursor = &mut (*menu).cursor as *mut crate::SptTest::ScriptViewerCursorView
                    as *mut FrontEndCursorView;
                (*cursor).Pop();
                (*cursor).count = 3;
                (*cursor).wraps = 1;
                (*menu)
                    .mainVm
                    .SetInterrupt(((*cursor).current + 7) as i16);
                for remaining in 0..25 {
                    let file = (*menu).replayFiles[remaining as usize];
                    if !file.is_null() {
                        ReplayManager::Destroy(file);
                    }
                    (*menu).replayFiles[remaining as usize] = null_mut();
                }
                (*menu).state = 8;
                (*menu).timer.SetCurrent(0);
                result_menu_sound(11);
            }
        }
        11 => {
            if (*menu).timer.current < 10 {
                return;
            }
            let keyboard = &mut (*menu).keyboard as *mut crate::SptTest::ScriptViewerCursorView
                as *mut FrontEndCursorView;
            (*keyboard).previous = (*keyboard).current;
            if FrontEndInputIsRepeated(&g_FrontEndInput, 0x10) != 0 {
                (*keyboard).Move(-13);
            }
            if FrontEndInputIsRepeated(&g_FrontEndInput, 0x20) != 0 {
                (*keyboard).Move(13);
            }
            if FrontEndInputIsRepeated(&g_FrontEndInput, 0x40) != 0 {
                if (*keyboard).current % 13 != 0 {
                    (*keyboard).Move(-1);
                } else {
                    (*keyboard).Move(12);
                }
            }
            if FrontEndInputIsRepeated(&g_FrontEndInput, 0x80) != 0 {
                if (*keyboard).current % 13 != 12 {
                    (*keyboard).Move(1);
                } else {
                    (*keyboard).Move(-12);
                }
            }
            if (*keyboard).previous != (*keyboard).current {
                result_menu_sound(12);
            }
            if (g_FrontEndInput.pressed & 0x1001) != 0 {
                let alphabet = g_FrontEndScoreEntryAlphabet;
                let length = alphabet.len() as i32;
                let key = (*keyboard).current;
                if key >= 0 && key < length - 3 {
                    if (*menu).nameIndex < 8 {
                        if (*menu).nameIndex >= 0
                            && ((*menu).nameIndex as usize) < (*menu).name.len()
                        {
                            (*menu).name[(*menu).nameIndex as usize] = alphabet[key as usize];
                        }
                        (*menu).nameIndex += 1;
                        if (*menu).nameIndex >= 8 {
                            FrontEndCursorSetCurrent(length - 1, keyboard);
                        }
                    } else if (*menu).nameIndex - 1 >= 0
                        && (((*menu).nameIndex - 1) as usize) < (*menu).name.len()
                    {
                        (*menu).name[((*menu).nameIndex - 1) as usize] = alphabet[key as usize];
                    }
                } else if key == length - 3 {
                    if (*menu).nameIndex < 8 {
                        if (*menu).nameIndex >= 0
                            && ((*menu).nameIndex as usize) < (*menu).name.len()
                        {
                            (*menu).name[(*menu).nameIndex as usize] = b' ';
                        }
                        (*menu).nameIndex += 1;
                        if (*menu).nameIndex >= 8 {
                            FrontEndCursorSetCurrent(length - 1, keyboard);
                        }
                    } else if (*menu).nameIndex - 1 >= 0
                        && (((*menu).nameIndex - 1) as usize) < (*menu).name.len()
                    {
                        (*menu).name[((*menu).nameIndex - 1) as usize] = b' ';
                    }
                } else if key == length - 2 {
                    if (*menu).nameIndex == 0 {
                        return;
                    }
                    (*menu).nameIndex -= 1;
                    let idx = (*menu).nameIndex;
                    if idx >= 0 && (idx as usize) < (*menu).name.len() {
                        (*menu).name[idx as usize] = b' ';
                    }
                    result_menu_sound(11);
                    return;
                } else if key == length - 1 {
                    result_menu_sound(44);
                    let slot = (*menu).cursor.current;
                    let path = format!("th10_{:02}.rpy", slot + 1);
                    if slot >= 0 && slot < 25 {
                        let old = (*menu).replayFiles[slot as usize];
                        if !old.is_null() {
                            ReplayManager::Destroy(old);
                        }
                    }
                    let nameVec = cstr_vec_ptr(addr_of!((*menu).name) as *const u8);
                    if let Ok(nameStr) = core::str::from_utf8(&nameVec) {
                        let replayManager = g_ReplayManager;
                        if !replayManager.is_null() {
                            (*replayManager).SaveReplay(&path, nameStr);
                        }
                    }
                    if slot >= 0 && slot < 25 {
                        (*menu).replayFiles[slot as usize] = ReplayManager::Load(&path);
                    }
                    (*menu).state = 10;
                    (*menu).timer.SetCurrent(0);
                    cstr_copy(
                        front_end_profile_ptr().add(0x1d878),
                        (*menu).name.as_ptr(),
                    );
                    return;
                }
                result_menu_sound(10);
            }
            if (g_FrontEndInput.pressed & 0x0a) != 0 {
                result_menu_sound(11);
                if (*menu).nameIndex == 0 {
                    (*menu).state = 10;
                    (*menu).timer.SetCurrent(0);
                    return;
                }
                (*menu).nameIndex -= 1;
                let idx = (*menu).nameIndex;
                if idx >= 0 && (idx as usize) < (*menu).name.len() {
                    (*menu).name[idx as usize] = b' ';
                }
                return;
            }
        }
        12 => {
            if (*menu).timer.current < 10 {
                return;
            }
            if (*menu).scoreUnavailable == 0 {
                let keyboard = &mut (*menu).keyboard
                    as *mut crate::SptTest::ScriptViewerCursorView
                    as *mut FrontEndCursorView;
                (*keyboard).previous = (*keyboard).current;
                if FrontEndInputIsRepeated(&g_FrontEndInput, 0x10) != 0 {
                    (*keyboard).Move(-13);
                }
                if FrontEndInputIsRepeated(&g_FrontEndInput, 0x20) != 0 {
                    (*keyboard).Move(13);
                }
                if FrontEndInputIsRepeated(&g_FrontEndInput, 0x40) != 0 {
                    if (*keyboard).current % 13 != 0 {
                        (*keyboard).Move(-1);
                    } else {
                        (*keyboard).Move(12);
                    }
                }
                if FrontEndInputIsRepeated(&g_FrontEndInput, 0x80) != 0 {
                    if (*keyboard).current % 13 != 12 {
                        (*keyboard).Move(1);
                    } else {
                        (*keyboard).Move(-12);
                    }
                }
                if (*keyboard).previous != (*keyboard).current {
                    result_menu_sound(12);
                }
            }
            if (g_FrontEndInput.pressed & 0x1001) != 0 {
                if (*menu).scoreUnavailable == 0 {
                    let alphabet = g_FrontEndScoreEntryAlphabet;
                    let length = alphabet.len() as i32;
                    let keyboard_fec = &mut (*menu).keyboard
                        as *mut crate::SptTest::ScriptViewerCursorView
                        as *mut FrontEndCursorView;
                    let key = (*menu).keyboard.current;
                    if key >= 0 && key < length - 3 {
                        if (*menu).nameIndex < 8 {
                            if (*menu).nameIndex >= 0
                                && ((*menu).nameIndex as usize) < (*menu).name.len()
                            {
                                (*menu).name[(*menu).nameIndex as usize] =
                                    alphabet[key as usize];
                            }
                            (*menu).nameIndex += 1;
                            if (*menu).nameIndex >= 8 {
                                FrontEndCursorSetCurrent(length - 1, keyboard_fec);
                            }
                        } else if (*menu).nameIndex - 1 >= 0
                            && (((*menu).nameIndex - 1) as usize) < (*menu).name.len()
                        {
                            (*menu).name[((*menu).nameIndex - 1) as usize] =
                                alphabet[key as usize];
                        }
                    } else if key == length - 3 {
                        if (*menu).nameIndex < 8 {
                            if (*menu).nameIndex >= 0
                                && ((*menu).nameIndex as usize) < (*menu).name.len()
                            {
                                (*menu).name[(*menu).nameIndex as usize] = b' ';
                            }
                            (*menu).nameIndex += 1;
                            if (*menu).nameIndex >= 8 {
                                FrontEndCursorSetCurrent(length - 1, keyboard_fec);
                            }
                        } else if (*menu).nameIndex - 1 >= 0
                            && (((*menu).nameIndex - 1) as usize) < (*menu).name.len()
                        {
                            (*menu).name[((*menu).nameIndex - 1) as usize] = b' ';
                        }
                    } else if key == length - 2 {
                        if (*menu).nameIndex == 0 {
                            return;
                        }
                        (*menu).nameIndex -= 1;
                        let idx = (*menu).nameIndex;
                        if idx >= 0 && (idx as usize) < (*menu).name.len() {
                            (*menu).name[idx as usize] = b' ';
                        }
                    } else if key == length - 1 {
                        let shotWord = (crate::GameScoreState::g_GameScoreState.history.statisticsGroupA as u32)
                            .wrapping_mul(3u32)
                            .wrapping_add(crate::GameScoreState::g_GameScoreState.history.statisticsGroupB as u32);
                        let slotWord = ((*menu).cursor.current as u32)
                            .wrapping_add((g_ReplayDifficulty as u32).wrapping_mul(10u32));
                        let dst = front_end_profile_ptr().add(
                            shotWord
                                .wrapping_mul(0x437cu32)
                                .wrapping_add(0x1eu32)
                                .wrapping_add(slotWord.wrapping_mul(0x18u32))
                                as usize,
                        );
                        cstr_copy(dst, (*menu).name.as_ptr());
                        cstr_copy(
                            front_end_profile_ptr().add(0x1d878),
                            (*menu).name.as_ptr(),
                        );
                        (*menu).mainVm.SetFlag2();
                        result_menu_enter_save_choice(menu, 0);
                    }
                    result_menu_sound(10);
                } else {
                    (*menu).mainVm.SetFlag2();
                    result_menu_enter_save_choice(menu, 0);
                }
            }
            if (g_FrontEndInput.pressed & 0x0a) != 0 {
                let cursor = &mut (*menu).cursor as *mut crate::SptTest::ScriptViewerCursorView
                    as *mut FrontEndCursorView;
                if (*cursor).current >= 0 {
                    if (*menu).nameIndex != 0 {
                        result_menu_sound(11);
                        (*menu).nameIndex -= 1;
                        let idx = (*menu).nameIndex;
                        if idx >= 0 && (idx as usize) < (*menu).name.len() {
                            (*menu).name[idx as usize] = b' ';
                        }
                    }
                } else {
                    (*menu).state = 8;
                    (*cursor).count = 3;
                    (*cursor).Select(0);
                    (*menu).timer.SetCurrent(0);
                    result_menu_sound(10);
                    return;
                }
            }
        }
        13 => {
            if (*menu).timer.current < 12 {
                return;
            }
            ResultMenuClose(menu);
            (*menu).state = 21;
            match (*menu).cursor.current {
                0 => {
                    crate::Main::g_MainSupervisorView.nextGameMode = if (*menu).completed != 0 { 10 } else { 13 };
                }
                1 => {
                    g_MainSupervisorView.SetNextGameMode(4);
                }
                2 => {
                    g_MainSupervisorView.SetNextGameMode(4);
                }
                _ => {}
            }
        }
        _ => {}
    }
}

// FrontEnd.cpp: ResultMenuUpdate (target 0x4223F0)
pub unsafe fn ResultMenuUpdate(menu: *mut ResultMenuView) -> i32 {
    if menu.is_null() {
        return 0;
    }
    match (*menu).state {
        0 => {
            let game = ResultGameManagerPointer();
            if (g_GameRuntimeFlags & 0x20) == 0
                && ((g_FrontEndInput.pressed & 8) != 0
                    || (crate::GameManager::g_GameConfigurationFlags & 0x10) != 0)
                && !game.is_null()
                && !(*game).updateChain.is_null()
                && ((*(*game).updateChain).flags & 2) != 0
                && (*game).timer.current >= 30
            {
                ResultMenuOpenPause(menu);
            }
        }
        1..=5 => {
            ResultMenuUpdatePause(menu);
        }
        6..=13 => {
            ResultMenuUpdateResult(menu);
        }
        _ => {}
    }
    (*menu).timer.previous = (*menu).timer.current;
    let scalePtr = (*menu).timer.scale;
    if !scalePtr.is_null() {
        let scale = *scalePtr;
        if scale > 0.99f32 && scale < 1.01f32 {
            (*menu).timer.current += 1;
            (*menu).timer.subframe += 1.0f32;
        } else {
            (*menu).timer.subframe += scale;
            (*menu).timer.current = (*menu).timer.subframe as i32;
        }
    } else {
        (*menu).timer.current += 1;
        (*menu).timer.subframe += 1.0f32;
    }
    1
}

// FrontEnd.cpp: ResultMenuDrawNameEntry (target 0x4224C0)
pub unsafe fn ResultMenuDrawNameEntry(menu: *mut ResultMenuView, mut position: AnmFloat3View) {
    if menu.is_null() {
        return;
    }
    let ascii = g_AsciiManagerView;
    if ascii.is_null() {
        return;
    }
    let characterCount = g_FrontEndScoreEntryAlphabet.len() as i32;
    let nameVec = cstr_vec_ptr(addr_of!((*menu).name) as *const u8);
    add_format_text_bytes(ascii, &mut position, &nameVec);
    position.x += ((*menu).nameIndex * 9) as f32;
    if (*menu).nameIndex == 8 {
        position.x -= 9.0f32;
    }
    (*ascii).color = 0xffffff00;
    add_format_text_bytes(ascii, &mut position, b"_");
    (*ascii).color = 0xffffffff;

    position.x = 112.0f32;
    position.y = 320.0f32;
    position.z = 0.0f32;
    for index in 0..characterCount {
        (*ascii).color = if (*menu).keyboard.current == index {
            0xffffff00
        } else {
            0xff808080
        };
        let byte = if index < characterCount - 3 {
            g_FrontEndScoreEntryAlphabet[index as usize]
        } else if index == characterCount - 3 {
            0x81
        } else if index == characterCount - 2 {
            0x7f
        } else {
            0x80
        };
        add_format_text_bytes(ascii, &mut position, &[byte]);
        if (index as u32) % 13 == 12 {
            position.x = 112.0f32;
            position.y += 16.0f32;
        } else {
            position.x += 18.0f32;
        }
    }
    (*ascii).color = 0xffffffff;
}

unsafe fn get_result_rows_score_table() -> *mut FrontEndScoreTableView {
    let shotType = demo_shot_type();
    let c = crate::GameScoreState::g_GameScoreState.history.statisticsGroupA;
    let s = shotType;
    if c < 0 || c >= 2 || s < 0 || s >= 3 {
        return null_mut();
    }
    let profile = front_end_profile_ptr() as *mut ScoreEntryProfileView;
    &mut (*profile).shots[c as usize][s as usize].scores as *mut FrontEndScoreTableView
}

unsafe fn get_result_rows_score_record(row: i32) -> *mut FrontEndScoreRecordView {
    let table = get_result_rows_score_table();
    let difficulty = g_ReplayDifficulty;
    if table.is_null() || difficulty < 0 || difficulty >= 5 || row < 0 || row >= 10 {
        return null_mut();
    }
    &mut (*table).records[difficulty as usize][row as usize] as *mut FrontEndScoreRecordView
}

// FrontEnd.cpp: ResultMenuDrawRows (target 0x422660)
pub unsafe fn ResultMenuDrawRows(menu: *mut ResultMenuView) -> i32 {
    let ascii = g_AsciiManagerView;
    if ascii.is_null() || menu.is_null() {
        return 0;
    }
    (*ascii).drawShadow = 1;
    match (*menu).state {
        10 | 17 => {
            let mut position = AnmFloat3View::from_xyz(48.0f32, 64.0f32, 0.0f32);
            for row in 0..25i32 {
                (*ascii).color = if (*menu).cursor.current == row {
                    0xffffff00
                } else {
                    0xff808080
                };
                let file = (*menu).replayFiles[row as usize];
                let mut out = Vec::new();
                if !file.is_null() && !(*file).replayData.is_null() {
                    let data = (*file).replayData;
                    let date = front_end_localtime((*data).timestamp);
                    out.extend_from_slice(format!("No.{:02} ", row + 1).as_bytes());
                    append_cstr_ptr(&mut out, addr_of!((*data).replayName) as *const u8, 9);
                    out.extend_from_slice(
                        format!(
                            " {:02}/{:02}/{:02} ",
                            date.tm_year % 100,
                            date.tm_mon + 1,
                            date.tm_mday
                        )
                        .as_bytes(),
                    );
                    out.extend_from_slice(bytes_at(
                        &g_ReplayCharacterNames,
                        (*data).character * 3 + (*data).shotType,
                    ));
                    out.push(b' ');
                    out.extend_from_slice(bytes_at(
                        &g_ResultDifficultyShortNames,
                        (*data).difficulty,
                    ));
                    out.push(b' ');
                    out.extend_from_slice(bytes_at(
                        &g_ReplayCompletionNames,
                        (*data).completionState,
                    ));
                } else {
                    out.extend_from_slice(
                        format!(
                            "No.{:02} -------- --/--/-- ------- - St-",
                            row + 1
                        )
                        .as_bytes(),
                    );
                }
                add_format_text_bytes(ascii, &mut position, &out);
                position.y += 15.0f32;
            }
            (*ascii).color = 0xffffffff;
        }
        11 | 18 => {
            let mut position = AnmFloat3View::new();
            position.z = 0.0f32;
            let selected = (*menu).cursor.current;
            if (*menu).timer.current < 10 {
                let settled = selected as f32 * 15.0f32 + 64.0f32;
                position.y = settled
                    + (224.0f32 - settled) * (*menu).timer.current as f32 * 0.1f32;
            } else {
                position.y = 224.0f32;
            }
            position.x = 102.0f32;
            ResultMenuDrawNameEntry(menu, position);
            position.x = 48.0f32;
            let replayManager = g_ReplayManager;
            if !replayManager.is_null() && !(*replayManager).replayData.is_null() {
                let data = (*replayManager).replayData;
                let date = front_end_localtime((*data).timestamp);
                let mut out = Vec::new();
                out.extend_from_slice(
                    format!(
                        "No.{:02}          {:02}/{:02}/{:02} ",
                        selected + 1,
                        date.tm_year % 100,
                        date.tm_mon + 1,
                        date.tm_mday
                    )
                    .as_bytes(),
                );
                out.extend_from_slice(bytes_at(
                    &g_ReplayCharacterNames,
                    (*data).character * 3 + (*data).shotType,
                ));
                out.push(b' ');
                out.extend_from_slice(bytes_at(
                    &g_ResultDifficultyShortNames,
                    (*data).difficulty,
                ));
                out.push(b' ');
                out.extend_from_slice(bytes_at(
                    &g_ReplayCompletionNames,
                    crate::GameScoreState::g_GameScoreState.selectedStage,
                ));
                add_format_text_bytes(ascii, &mut position, &out);
            }
        }
        12 | 19 => {
            let mut position = AnmFloat3View::new();
            position.x = 48.0f32;
            position.z = 0.0f32;
            let mut selected = (*menu).cursor.current;
            position.y = 64.0f32;
            add_format_text_bytes(ascii, &mut position, b"            Score Ranking!!");
            position.x = 75.0f32;
            position.y = selected as f32 * 18.0f32 + 96.0f32;
            if (*menu).scoreUnavailable == 0 {
                ResultMenuDrawNameEntry(menu, position);
            } else {
                selected = -1;
            }
            position.x = 48.0f32;
            position.y = 96.0f32;
            for row in 0..10i32 {
                (*ascii).color = if row == selected {
                    0xffffff00
                } else {
                    0xff808080
                };
                let rec = get_result_rows_score_record(row);
                let mut out = Vec::new();
                if !rec.is_null() && (*rec).timestamp != 0 {
                    let date = front_end_localtime((*rec).timestamp);
                    pad_left(&mut out, row + 1, 2, false);
                    out.push(b' ');
                    append_cstr_ptr(&mut out, addr_of!((*rec).name) as *const u8, 9);
                    out.push(b' ');
                    format_signed_width(&mut out, (*rec).score as i64, 9, true);
                    out.extend_from_slice(format!("{}", (*rec).scoreSuffix).as_bytes());
                    out.push(b' ');
                    out.extend_from_slice(
                        format!(
                            "{:02}/{:02}/{:02} ",
                            date.tm_year % 100,
                            date.tm_mon + 1,
                            date.tm_mday
                        )
                        .as_bytes(),
                    );
                    out.extend_from_slice(bytes_at(
                        &g_FrontEndStageNames,
                        (*rec).stageNameIndex as i32,
                    ));
                } else if rec.is_null() {
                    pad_left(&mut out, row + 1, 2, false);
                    out.extend_from_slice(b"  --/--/-- Stage -");
                } else {
                    pad_left(&mut out, row + 1, 2, false);
                    out.push(b' ');
                    append_cstr_ptr(&mut out, addr_of!((*rec).name) as *const u8, 9);
                    out.push(b' ');
                    format_signed_width(&mut out, (*rec).score as i64, 9, true);
                    out.extend_from_slice(format!("{}", (*rec).scoreSuffix).as_bytes());
                    out.extend_from_slice(b" --/--/-- Stage -");
                }
                add_format_text_bytes(ascii, &mut position, &out);
                position.y += 18.0f32;
            }
            (*ascii).color = 0xffffffff;
        }
        _ => {}
    }
    (*ascii).drawShadow = 0;
    1
}

// FrontEnd.cpp: ResultMenuDrawRowsCallback (target 0x422AA0)
pub unsafe fn ResultMenuDrawRowsCallback(menu: *mut ResultMenuView) -> i32 {
    ResultMenuDrawRows(menu)
}

// FrontEnd.cpp: ResultMenuOpenPause (target 0x422AB0)
pub unsafe fn ResultMenuOpenPause(menu: *mut ResultMenuView) {
    if menu.is_null() {
        return;
    }
    (*menu).state = 1;
    (*menu).timer.SetCurrent(0);
    let game = ResultGameManagerPointer();
    if !game.is_null() {
        (*game).flags58 |= 0x10;
    }
    let manager = g_AnmRenderManagerView;
    let ascii = g_AsciiManagerView;
    if manager.is_null() || ascii.is_null() {
        return;
    }
    let resource = (*ascii).captureAnm;
    if resource.is_null() {
        return;
    }
    let vm = (*manager).AllocateVm();
    if vm.is_null() {
        return;
    }
    let vmFlags = (*vm).flags35C;
    (*vm).renderLayer = 15;
    (*vm).flags35C = vmFlags | 0x40000000u32;
    (*resource).InitializeVm(vm, 0);
    let id = (*manager).AddVmVariant1(vm);
    (*menu).secondaryVm.set_id(id);
    (*manager).RequestCaptureRectangle(id, 32, 16, 384, 448);
    let gui = g_GuiView;
    if !gui.is_null() {
        let front = (*gui).frontAnm;
        (*menu).frontAnm = front;
        if !front.is_null() {
            let vm2 = (*manager).AllocateVm();
            if !vm2.is_null() {
                let flags2 = (*vm2).flags35C;
                (*vm2).renderLayer = 15;
                (*vm2).flags35C = flags2 | 0x40000000u32;
                (*front).InitializeVm(vm2, 121);
                let mainId = (*manager).AddVmVariant1(vm2);
                (*menu).mainVm.set_id(mainId);
            }
        }
    }
    crate::ResultMenu::ResultMenuPendingThree((*menu).mainVm.as_id_ptr());
    result_menu_sound(32);
    FrontEndQueueSoundCommand("Pause", 6, 0);
    if !game.is_null() && (*game).initializationMode != 0 {
        let mut child = result_menu_find_script_storage(
            &mut (*menu).mainVm as *mut ResultMenuVmIdStorage,
            117,
        );
        child.MarkForDeletionAndClear();
    }
    (*menu).savedSpeed = g_AnmGameSpeed;
    g_AnmGameSpeed = 1.0f32;
}

unsafe fn result_menu_open_result_scene(menu: *mut ResultMenuView, script: i32, completed: i32) {
    let game = ResultGameManagerPointer();
    if !game.is_null() && (*game).initializationMode == 1 {
        crate::Main::g_MainSupervisorView.nextGameMode = if (crate::GameManager::g_GameConfigurationFlags & 0x1000) != 0 {
            2
        } else {
            4
        };
        return;
    }
    (*menu).state = 6;
    (*menu).timer.SetCurrent(0);
    if !game.is_null() {
        (*game).flags58 |= 0x10;
    }
    let manager = g_AnmRenderManagerView;
    let ascii = g_AsciiManagerView;
    if ascii.is_null() {
        return;
    }
    let resource = (*ascii).captureAnm;
    if resource.is_null() {
        return;
    }
    let secondary = (*resource).CreateVmVariant1(0, 15);
    (*menu).secondaryVm.set_id(secondary);
    if !manager.is_null() {
        (*manager).RequestCaptureRectangle(secondary, 32, 16, 384, 448);
    }
    let gui = g_GuiView;
    if !gui.is_null() {
        let front = (*gui).frontAnm;
        (*menu).frontAnm = front;
        if !front.is_null() {
            let mainId = (*front).CreateVmVariant1(script, 15);
            (*menu).mainVm.set_id(mainId);
        }
    }
    FrontEndLoadMusic(0, "bgm/th10_17.wav");
    if (g_FrontEndSupervisorFlags & 0x10) != 0 {
        FrontEndQueueSoundCommand("dummy", 4, 0);
    }
    FrontEndQueueSoundCommand("dummy", 2, 0);
    *front_end_profile_ptr().add(0x1d8a3) = 1;
    (*menu).completed = completed;
    (*menu).savedSpeed = g_AnmGameSpeed;
    g_AnmGameSpeed = 1.0f32;
}

// FrontEnd.cpp: ResultMenuOpenGameOver (target 0x4231D0)
pub unsafe fn ResultMenuOpenGameOver(menu: *mut ResultMenuView) {
    if menu.is_null() {
        return;
    }
    result_menu_open_result_scene(menu, 128, 0);
}

// FrontEnd.cpp: GameCompleteStageTransition (target 0x423370)
pub unsafe fn GameCompleteStageTransition(menu: *mut ResultMenuView) {
    if menu.is_null() {
        return;
    }
    result_menu_open_result_scene(menu, 129, 1);
}

// FrontEnd.cpp: ResultMenuResume (target 0x422C30)
pub unsafe fn ResultMenuResume(menu: *mut ResultMenuView) {
    if menu.is_null() {
        return;
    }
    let game = ResultGameManagerPointer();
    if !game.is_null() {
        (*game).flags58 &= !0x10u32;
    }
    FrontEndQueueSoundCommand("UnPause", 7, 0);
    let manager = g_AnmRenderManagerView;
    if !manager.is_null() {
        (*manager).MarkVmForDeletion((*menu).auxiliaryVm.as_id());
    }
    (*menu).auxiliaryVm.value = 0;
    g_AnmGameSpeed = (*menu).savedSpeed;
}

fn pause_menu_input_active(input: &FrontEndInputView, mask: u16) -> i16 {
    if (input.pressed & mask) != 0 {
        return 1;
    }
    if (input.repeated & mask) != 0 {
        return 1;
    }
    0
}

// FrontEnd.cpp: ResultMenuUpdatePause (target 0x00422C80)
pub unsafe fn ResultMenuUpdatePause(menu: *mut ResultMenuView) {
    if menu.is_null() {
        return;
    }
    let game = ResultGameManagerPointer();
    match (*menu).state {
        RESULT_MENU_PAUSE_OPENING => {
            if (*menu).timer.current >= 10 {
                (*menu).state = RESULT_MENU_PAUSE_CHOOSING;
                let count = if !game.is_null() && (*game).initializationMode != 0 {
                    2
                } else {
                    3
                };
                let cursor =
                    &mut (*menu).cursor as *mut crate::SptTest::ScriptViewerCursorView
                        as *mut FrontEndCursorView;
                (*cursor).count = count;
                (*cursor).wraps = 1;
                (*cursor).Select(0);
                (*menu)
                    .mainVm
                    .SetInterrupt(((*cursor).current + 7) as i16);
                return;
            }
        }
        RESULT_MENU_PAUSE_CHOOSING => {
            let cursor = &mut (*menu).cursor as *mut crate::SptTest::ScriptViewerCursorView
                as *mut FrontEndCursorView;
            (*cursor).previous = (*cursor).current;
            if pause_menu_input_active(&g_FrontEndInput, FRONT_END_INPUT_UP) != 0 {
                (*cursor).Move(-1);
            }
            if pause_menu_input_active(&g_FrontEndInput, FRONT_END_INPUT_DOWN) != 0 {
                (*cursor).Move(1);
            }
            if (*cursor).previous != (*cursor).current {
                (*menu)
                    .mainVm
                    .SetInterrupt(((*cursor).current + 7) as i16);
                result_menu_sound(FRONT_END_SOUND_MOVE);
            }
            if ((g_FrontEndInput.pressed as u32) & FRONT_END_INPUT_CONFIRM as u32) != 0 {
                result_menu_sound(FRONT_END_SOUND_SELECT);
                match (*cursor).current {
                    2 => {
                        let mut child = result_menu_find_script_storage(
                            &mut (*menu).mainVm as *mut ResultMenuVmIdStorage,
                            117,
                        );
                        crate::ResultMenu::ResultMenuPendingSix(&child as *const AnmVmIdView);
                        (*menu).state = RESULT_MENU_PAUSE_CONFIRM_OPENING;
                    }
                    1 => {
                        let mut child = result_menu_find_script_storage(
                            &mut (*menu).mainVm as *mut ResultMenuVmIdStorage,
                            116,
                        );
                        crate::ResultMenu::ResultMenuPendingSix(&child as *const AnmVmIdView);
                        (*menu).state = if !game.is_null() && (*game).initializationMode != 0 {
                            RESULT_MENU_PAUSE_CLOSING
                        } else {
                            RESULT_MENU_PAUSE_CONFIRM_OPENING
                        };
                    }
                    0 => {
                        EnemyMarkPendingInterrupt(&mut (*menu).secondaryVm.value);
                        EnemyMarkPendingInterrupt(&mut (*menu).mainVm.value);
                        EnemyMarkPendingInterrupt(&mut (*menu).auxiliaryVm.value);
                        (*menu).state = RESULT_MENU_PAUSE_CLOSING;
                    }
                    _ => {}
                }
                (*menu).timer.SetCurrent(0);
            }
            if ((g_FrontEndInput.pressed as u32) & 0x4000) != 0 {
                result_menu_sound(FRONT_END_SOUND_SELECT);
                let mut child = result_menu_find_script_storage(
                    &mut (*menu).mainVm as *mut ResultMenuVmIdStorage,
                    117,
                );
                crate::ResultMenu::ResultMenuPendingSix(&child as *const AnmVmIdView);
                (*menu).state = RESULT_MENU_PAUSE_CLOSING;
                (*menu).timer.SetCurrent(0);
                (*cursor).Select(2);
                EnemyMarkPendingInterrupt(&mut (*menu).secondaryVm.value);
            }
            if ((g_FrontEndInput.pressed as u32) & 0x200) != 0 {
                result_menu_sound(FRONT_END_SOUND_SELECT);
                let mut child = result_menu_find_script_storage(
                    &mut (*menu).mainVm as *mut ResultMenuVmIdStorage,
                    116,
                );
                crate::ResultMenu::ResultMenuPendingSix(&child as *const AnmVmIdView);
                (*menu).state = RESULT_MENU_PAUSE_CLOSING;
                (*menu).timer.SetCurrent(0);
                (*cursor).Select(1);
            }
            if ((g_FrontEndInput.pressed as u32) & 8) != 0 {
                (*cursor).Select(0);
                EnemyMarkPendingInterrupt(&mut (*menu).secondaryVm.value);
                EnemyMarkPendingInterrupt(&mut (*menu).mainVm.value);
                EnemyMarkPendingInterrupt(&mut (*menu).auxiliaryVm.value);
                (*menu).state = RESULT_MENU_PAUSE_CLOSING;
                (*menu).timer.SetCurrent(0);
            }
            return;
        }
        RESULT_MENU_PAUSE_CONFIRM_OPENING => {
            if (*menu).timer.current < 20 {
                return;
            }
            let cursor = &mut (*menu).cursor as *mut crate::SptTest::ScriptViewerCursorView
                as *mut FrontEndCursorView;
            if (*menu).timer.current == 20 {
                (*cursor).Push();
                (*cursor).count = 2;
                (*cursor).wraps = 1;
                (*cursor).Select(1);
                (*menu).mainVm.SetInterrupt(14);
            }
            if (*menu).timer.current < 30 {
                return;
            }
            if (*menu).timer.current == 30 {
                (*menu)
                    .mainVm
                    .SetInterrupt(((*cursor).current + 15) as i16);
            }

            (*cursor).previous = (*cursor).current;
            if FrontEndInputIsRepeated(&g_FrontEndInput, FRONT_END_INPUT_UP) != 0 {
                (*cursor).Move(-1);
            }
            if FrontEndInputIsRepeated(&g_FrontEndInput, FRONT_END_INPUT_DOWN) != 0 {
                (*cursor).Move(1);
            }
            if (*cursor).previous != (*cursor).current {
                (*menu)
                    .mainVm
                    .SetInterrupt(((*cursor).current + 15) as i16);
                result_menu_sound(FRONT_END_SOUND_MOVE);
            }
            if ((g_FrontEndInput.pressed as u32) & FRONT_END_INPUT_CONFIRM as u32) != 0 {
                result_menu_sound(FRONT_END_SOUND_SELECT);
                match (*cursor).current {
                    1 => {
                        let mut child = result_menu_find_script_storage(
                            &mut (*menu).mainVm as *mut ResultMenuVmIdStorage,
                            120,
                        );
                        crate::ResultMenu::ResultMenuPendingSix(&child as *const AnmVmIdView);
                        (*menu).state = RESULT_MENU_PAUSE_CONFIRM_RESOLVING;
                    }
                    0 => {
                        let mut child = result_menu_find_script_storage(
                            &mut (*menu).mainVm as *mut ResultMenuVmIdStorage,
                            119,
                        );
                        crate::ResultMenu::ResultMenuPendingSix(&child as *const AnmVmIdView);
                        (*menu).state = RESULT_MENU_PAUSE_CONFIRM_RESOLVING;
                    }
                    _ => {}
                }
                (*menu).timer.SetCurrent(0);
            }
            if ((g_FrontEndInput.pressed as u32) & 8) != 0 {
                (*cursor).Select(0);
                EnemyMarkPendingInterrupt(&mut (*menu).secondaryVm.value);
                EnemyMarkPendingInterrupt(&mut (*menu).mainVm.value);
                EnemyMarkPendingInterrupt(&mut (*menu).auxiliaryVm.value);
                (*menu).state = RESULT_MENU_PAUSE_CLOSING;
                (*menu).timer.SetCurrent(0);
            }
            return;
        }
        RESULT_MENU_PAUSE_CONFIRM_RESOLVING => {
            if (*menu).timer.current < 20 {
                return;
            }
            let cursor = &mut (*menu).cursor as *mut crate::SptTest::ScriptViewerCursorView
                as *mut FrontEndCursorView;
            match (*cursor).current {
                1 => {
                    (*cursor).Pop();
                    let mut frame = (*cursor).current as i16;
                    frame += 7;
                    (*menu).mainVm.SetInterrupt(frame);
                    (*menu).state = RESULT_MENU_PAUSE_CHOOSING;
                    (*menu).timer.SetCurrent(0);
                    return;
                }
                0 => {
                    EnemyMarkPendingInterrupt(&mut (*menu).secondaryVm.value);
                    EnemyMarkPendingInterrupt(&mut (*menu).mainVm.value);
                    (*menu).state = RESULT_MENU_PAUSE_CLOSING;
                    (*cursor).Pop();
                }
                _ => {}
            }
            (*menu).timer.SetCurrent(0);
            return;
        }
        RESULT_MENU_PAUSE_CLOSING => {
            if (*menu).timer.current < 12 {
                return;
            }
            (*menu).state = RESULT_MENU_PAUSE_CLOSED;
            match (*menu).cursor.current {
                2 => {
                    EnemyMarkPendingInterrupt(&mut (*menu).mainVm.value);
                    crate::Main::g_MainSupervisorView.nextGameMode = 10;
                    return;
                }
                1 => {
                    EnemyMarkPendingInterrupt(&mut (*menu).secondaryVm.value);
                    EnemyMarkPendingInterrupt(&mut (*menu).mainVm.value);
                    g_MainSupervisorView.SetNextGameMode(4);
                    return;
                }
                0 => {
                    ResultMenuResume(menu);
                }
                _ => {}
            }
        }
        _ => {}
    }
}

// ---------------------------------------------------------------------------
// Unit tests for pure front-end logic
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Platform::g_PlatformTestLock;

    fn lock() -> std::sync::MutexGuard<'static, ()> {
        g_PlatformTestLock
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    #[test]
    fn cursor_move_wraps_and_skips_disabled() {
        let mut cursor = FrontEndCursorView::zeroed();
        cursor.count = 4;
        cursor.wraps = 1;
        assert_eq!(cursor.Move(-1), 3);
        cursor.DisableEntry(3);
        assert_eq!(cursor.Move(1), 0);
        cursor.wraps = 0;
        cursor.disabledEntryCount = 0;
        assert_eq!(cursor.Move(100), 3);
        assert_eq!(cursor.Move(-100), 0);
        cursor.count = 0;
        cursor.current = 2;
        assert_eq!(cursor.Move(5), 2);
    }

    #[test]
    fn cursor_set_current_matches_native_bits() {
        let mut cursor = FrontEndCursorView::zeroed();
        cursor.count = 5;
        unsafe {
            assert_eq!(FrontEndCursorSetCurrent(7, &mut cursor), 4);
            assert_eq!(cursor.current, 4);
            assert_eq!(FrontEndCursorSetCurrent(-3, &mut cursor), 0);
            cursor.count = 0;
            assert_eq!(FrontEndCursorSetCurrent(-3, &mut cursor), -3);
            cursor.count = i32::MIN;
            assert_eq!(FrontEndCursorSetCurrent(0, &mut cursor), 0x7fff_ffffi32);
        }
    }

    #[test]
    fn cursor_push_pop_roundtrip() {
        let mut cursor = FrontEndCursorView::new_script_viewer();
        cursor.count = 10;
        cursor.Select(4);
        cursor.DisableEntry(2);
        cursor.Push();
        assert_eq!(cursor.disabledEntryCount, 0);
        cursor.Select(9);
        cursor.Push();
        cursor.Select(1);
        cursor.Pop();
        assert_eq!(cursor.current, 9);
        assert_eq!(cursor.count, 10);
        cursor.Pop();
        assert_eq!(cursor.current, 4);
    }

    #[test]
    fn input_is_repeated_checks_pressed_and_repeated() {
        let mut input = FrontEndInputView::new();
        assert_eq!(input.IsRepeated(0x10), 0);
        input.pressed = 0x10;
        assert_eq!(input.IsRepeated(0x10), 1);
        input.pressed = 0;
        input.repeated = 0x20;
        assert_eq!(input.IsRepeated(0x20), 1);
        assert_eq!(input.IsRepeated(0x40), 0);
    }

    #[test]
    fn has_any_clear_scans_six_bytes() {
        let mut profile = vec![0u8; 0x1d890];
        assert_eq!(unsafe { FrontEndHasAnyClear(profile.as_ptr()) }, 0);
        profile[0x1d88d] = 1;
        assert_eq!(unsafe { FrontEndHasAnyClear(profile.as_ptr()) }, 1);
        profile[0x1d88d] = 0;
        profile[0x1d888] = 1;
        assert_eq!(unsafe { FrontEndHasAnyClear(profile.as_ptr()) }, 1);
    }

    #[test]
    fn unlock_practice_records_marks_progress() {
        // 0x1d882 + 16 entries reaches 0x1d891 inclusive.
        let mut profile = vec![0u8; 0x1d892];
        unsafe {
            FrontEndUnlockPracticeRecords(profile.as_mut_ptr());
        }
        for entry in 0..16 {
            assert_eq!(profile[0x1d882 + entry], 1);
        }
        for group in 0..6usize {
            for difficulty in 0..4usize {
                for stage in 0..6usize {
                    let offset =
                        0x4e9 + group * 0x437c + (difficulty * 6 + stage) * 8;
                    assert_eq!(profile[offset], 1);
                }
            }
        }
    }

    #[test]
    fn insert_score_orders_and_rejects_low_scores() {
        let _guard = lock();
        unsafe {
            let prev_rep = crate::ReplayManager::g_ReplayDifficulty;
            let prev_stage = crate::GameScoreState::g_GameScoreState.selectedStage;
            let prev_suffix = crate::GameScoreState::g_GameScoreState.startupValue90;
            let prev_profile = g_FrontEndProfileData;
            let prev_timing = g_ReplayTimingSource;
            let prev_score = crate::GameScoreState::g_GameScoreState.score;
            g_FrontEndProfileData = null_mut();
            g_ReplayTimingSource = null_mut();

            let mut table: FrontEndScoreTableView = core::mem::zeroed();
            for row in 0..10 {
                table.records[0][row].score = 0;
            }
            table.records[0][0].score = 100;
            table.records[0][1].score = 50;
            table.records[0][2].score = 20;
            for row in 3..10 {
                table.records[0][row].score = 1;
            }
            table.records[0][1].name[9] = 0xAA;
            crate::ReplayManager::g_ReplayDifficulty = 0;
            crate::GameScoreState::g_GameScoreState.selectedStage = 3;
            crate::GameScoreState::g_GameScoreState.startupValue90 = 7;
            crate::GameScoreState::g_GameScoreState.score = 75;
            let row = FrontEndInsertScore(&mut table);
            assert_eq!(row, 1);
            assert_eq!(table.records[0][1].score, 75);
            assert_eq!(table.records[0][2].score, 50);
            assert_eq!(table.records[0][1].scoreSuffix, 7);
            assert_eq!(table.records[0][1].stageNameIndex, 3);
            assert_eq!(&table.records[0][1].name[..9], b"        \0");
            assert_eq!(table.records[0][2].name[9], 0xAA);
            assert_eq!(table.records[0][1].slowdownRate, 100.0);

            for row in 0..10 {
                table.records[0][row].score = 200;
            }
            crate::GameScoreState::g_GameScoreState.score = 10;
            assert_eq!(FrontEndInsertScore(&mut table), -1);

            crate::ReplayManager::g_ReplayDifficulty = prev_rep;
            crate::GameScoreState::g_GameScoreState.selectedStage = prev_stage;
            crate::GameScoreState::g_GameScoreState.startupValue90 = prev_suffix;
            g_FrontEndProfileData = prev_profile;
            g_ReplayTimingSource = prev_timing;
            crate::GameScoreState::g_GameScoreState.score = prev_score;
        }
    }

    #[test]
    fn localtime_converts_epoch_and_2000() {
        let epoch = front_end_localtime(0);
        assert_eq!(
            (epoch.tm_year, epoch.tm_mon, epoch.tm_mday, epoch.tm_hour, epoch.tm_min),
            (70, 0, 1, 0, 0)
        );
        let y2k = front_end_localtime(946684800);
        assert_eq!(
            (y2k.tm_year, y2k.tm_mon, y2k.tm_mday, y2k.tm_hour, y2k.tm_min),
            (100, 0, 1, 0, 0)
        );
    }

    #[test]
    fn format_helpers_align_numbers() {
        let mut out = Vec::new();
        pad_left(&mut out, 7, 3, false);
        assert_eq!(out, b"  7");
        out.clear();
        format_signed_width(&mut out, -12, 5, true);
        assert_eq!(out, b"-0012");
        out.clear();
        format_signed_width(&mut out, 5, 4, false);
        assert_eq!(out, b"   5");
        out.clear();
        format_signed_width(&mut out, 123, 3, true);
        assert_eq!(out, b"123");
    }

    #[test]
    fn replay_header_format_matches_target_spacing() {
        let mut out = Vec::new();
        append_replay_header(&mut out, 1, b"NAME    ", 0, 0, 0, 0, 0, 50.0);
        let text = String::from_utf8(out).unwrap();
        assert_eq!(text, "No.01 NAME     70/01/01 00:00 RemiuA  Easy    tst 50.0%");
    }

    #[test]
    fn music_parser_copies_lines_and_skips_crlf() {
        unsafe {
            let mut data =
                b"ignored\n@path\r\ntitle\r\nc1\nc2\nc3\nc4\nc5\nc6\nc7\nc8\n".to_vec();
            let mut remaining = data.len() as i32;
            let base = data.as_mut_ptr();
            let mut cursor = base;
            cursor = front_end_music_skip_line(cursor, &mut remaining as *mut i32);
            assert_eq!(*cursor, b'@');
            let mut path = [0u8; 0x40];
            let mut title = [0u8; 0x42];
            cursor = front_end_music_copy_line(
                path.as_mut_ptr(),
                cursor.add(1),
                &mut remaining as *mut i32,
            );
            cursor = front_end_music_copy_line(
                title.as_mut_ptr(),
                cursor,
                &mut remaining as *mut i32,
            );
            assert_eq!(cstr_bytes(path.as_ptr()), b"path");
            assert_eq!(cstr_bytes(title.as_ptr()), b"title");

            let mut line = [0u8; 0x42];
            cursor = front_end_music_copy_line(
                line.as_mut_ptr(),
                cursor,
                &mut remaining as *mut i32,
            );
            assert_eq!(cstr_bytes(line.as_ptr()), b"c1");
            line = [0u8; 0x42];
            cursor = front_end_music_copy_line(
                line.as_mut_ptr(),
                cursor,
                &mut remaining as *mut i32,
            );
            assert_eq!(cstr_bytes(line.as_ptr()), b"c2");
        }
    }

    #[test]
    fn cursor_and_mapping_layout() {
        assert_eq!(core::mem::size_of::<FrontEndCursorView>(), 0xd8);
        assert_eq!(
            core::mem::offset_of!(FrontEndCursorView, savedCurrent),
            0x0c
        );
        assert_eq!(core::mem::offset_of!(FrontEndCursorView, wraps), 0xd0);
        assert_eq!(
            core::mem::offset_of!(FrontEndCursorView, disabledEntryCount),
            0xd4
        );
        assert_eq!(core::mem::size_of::<FrontEndVmIdStorageView>(), 4);
        assert_eq!(core::mem::size_of::<FrontEndControllerMappingView>(), 0x12);
        assert_eq!(core::mem::size_of::<FrontEndStageScoreRecordView>(), 8);
        assert_eq!(core::mem::size_of::<FrontEndScoreRecordView>(), 0x18);
        assert_eq!(core::mem::offset_of!(ScoreEntryShotView, sessionStarts), 0x4c8);
        assert_eq!(core::mem::offset_of!(ScoreEntryShotView, activeFrames), 0x4cc);
        assert_eq!(
            core::mem::offset_of!(ScoreEntryShotView, difficultyClears),
            0x4d0
        );
        assert_eq!(core::mem::size_of::<ScoreEntryShotView>(), 0x437c);
        assert_eq!(core::mem::size_of::<FrontEndPracticeShotView>(), 0x437c);
        assert_eq!(
            core::mem::offset_of!(ScoreEntryProfileView, lastName),
            0x1d878
        );
    }

    #[test]
    fn result_menu_find_script_null_manager_is_safe() {
        let _guard = lock();
        unsafe {
            let prev = g_AnmRenderManagerView;
            g_AnmRenderManagerView = null_mut();
            let mut id = AnmVmIdView::from_value(7);
            let child = ResultMenuFindScript(&mut id, 12);
            assert_eq!(child.value, 0);
            assert_eq!(id.value, 0);
            g_AnmRenderManagerView = prev;
        }
    }
}
