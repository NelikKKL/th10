// Port of ReplayManager.hpp + ReplayManager.cpp (plus the ReplayManager.cpp
// local helper structures). Stage frame helpers live in ReplayStageHelpers.rs,
// header construction / GameRestoreReplayState / ReplayRestoreStagePosition in
// ReplayStageRestore.rs, and StampReplayHeaderTimeAndCompletion in
// ReplayHeaderStamp.rs.

use core::alloc::Layout;
use core::ffi::c_void;
use core::ptr::{
    addr_of, addr_of_mut, copy_nonoverlapping, null_mut, read_unaligned, write_unaligned,
};

use crate::AnmManager::{g_AsciiManagerView, AnmFloat3View};
use crate::Chain::{g_Chain, Chain, ChainElem};
use crate::Decompress::DecompressData;
use crate::FileSystem::{self, ReplayFile};
use crate::GameManager::g_GameManager;
use crate::GameScoreState::{g_GameScoreState, g_GameStartupState};
use crate::InputState::g_FrontEndInput;
use crate::Lzss::CompressData;
use crate::Main::{_mkdir, g_MainSupervisorView};
use crate::Platform;
use crate::Player::Player;
use crate::ReplayChain::ReplayChainElement;
use crate::ReplayStageHelpers::{
    ReplayAllocateFrameData, ReplayAppendRecord, ReplayClearStageFrameData,
};
use crate::ReplayStageRestore::{
    ReplayRestoreStagePosition, ReplaySetFaith, ReplaySetTimerCurrent,
};
use crate::ReplayTimingSource::g_ReplayTimingSource;
use crate::Rng::g_RngView;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReplayFileHeader {
    pub magic: u32,
    pub version: u16,
    pub unknown006: [u8; 0x06],
    pub userDataOffset: u32,
    pub gameVersion: u32,
    pub unknown014: [u8; 0x08],
    pub compressedPayloadSize: u32,
    pub decompressedPayloadSize: u32,
}

impl ReplayFileHeader {
    pub fn zeroed() -> Self {
        unsafe { core::mem::zeroed() }
    }

    // ReplayFileHeaderConstructionView (ReplayManager.cpp): memset + magic
    // 0x72303174, version 5, gameVersion 0x100.
    pub fn new() -> Self {
        let mut header = Self::zeroed();
        header.magic = 0x72303174;
        header.version = 5;
        header.gameVersion = 0x100;
        header
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReplayDataHeader {
    pub replayName: [u8; 9],
    pub unknown009: [u8; 3],
    pub timestamp: i32,
    pub score: i32,
    pub runtimeSnapshot: [u8; 0x34],
    pub slowRate: f32,
    pub stageCount: i32,
    pub character: i32,
    pub shotType: i32,
    pub difficulty: i32,
    pub completionState: i32,
    pub unknown060: u32,
}

impl ReplayDataHeader {
    pub fn zeroed() -> Self {
        unsafe { core::mem::zeroed() }
    }

    // ReplayDataHeaderConstructionView: ResetDefaults is followed by
    // memset(this, 0, sizeof(*this)), so the constructed header is zeroed.
    pub fn new() -> Self {
        Self::zeroed()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReplayStageRuntimePair {
    pub first: u32,
    pub second: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReplayStageDataHeader {
    pub stageIndex: i16,
    pub unknown002: u16,
    pub recordCount: i32,
    pub payloadSize: i32,
    pub unknown00C: u32,
    pub unknown010: u16,
    pub unknown012: u16,
    pub unknown014: u32,
    pub unknown018: u32,
    pub unknown01C: u32,
    pub unknown020: u32,
    pub unknown024: u32,
    pub unknown028: u32,
    pub runtimeSnapshot: [u8; 0x108],
    pub runtimePairs0: [ReplayStageRuntimePair; 4],
    pub runtimePairs1: [ReplayStageRuntimePair; 4],
    pub runtimePairs2: [ReplayStageRuntimePair; 4],
    pub runtimePairs3: [ReplayStageRuntimePair; 4],
    pub unknown1B4: u32,
    pub unknown1B8: u32,
    pub unknown1BC: u32,
    // C++ bitfields:
    //   unsigned int unknownFlag1C0 : 1;
    //   unsigned int unknownFlags1C0 : 31;
    // Stored as one u32 word with accessors (same pattern as Chain.rs).
    pub unknown1C0: u32,
}

impl ReplayStageDataHeader {
    pub fn zeroed() -> Self {
        unsafe { core::mem::zeroed() }
    }

    pub fn unknownFlag1C0(&self) -> u32 {
        self.unknown1C0 & 1
    }

    pub fn set_unknownFlag1C0(&mut self, value: u32) {
        self.unknown1C0 = (self.unknown1C0 & !1u32) | (value & 1);
    }

    pub fn unknownFlags1C0(&self) -> u32 {
        self.unknown1C0 >> 1
    }

    pub fn set_unknownFlags1C0(&mut self, value: u32) {
        self.unknown1C0 = (self.unknown1C0 & 1u32) | ((value & 0x7fff_ffffu32) << 1);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReplayRecData {
    pub input: u16,
    pub auxiliaryInput: u16,
    pub inputFlags: u16,
}

impl ReplayRecData {
    pub const fn new() -> Self {
        Self {
            input: 0,
            auxiliaryInput: 0,
            inputFlags: 0,
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReplayListNode {
    pub value: *mut c_void,
    pub next: *mut ReplayListNode,
    pub previous: *mut ReplayListNode,
}

impl ReplayListNode {
    pub const fn new() -> Self {
        Self {
            value: null_mut(),
            next: null_mut(),
            previous: null_mut(),
        }
    }
}

#[repr(C)]
pub struct ReplayFrameData {
    pub records: [ReplayRecData; 3600],
    pub recordEnd: *mut ReplayRecData,
    pub fpsSamples: [u8; 3600],
    pub fpsEnd: *mut u8,
    pub link: ReplayListNode,
}

impl ReplayFrameData {
    pub fn zeroed() -> Self {
        unsafe { core::mem::zeroed() }
    }
}

#[repr(C)]
pub struct ReplayStageState {
    pub recordStart: *mut u8,
    pub recordCursor: *mut u8,
    pub fpsStart: *mut u8,
    pub fpsCursor: *mut u8,
    pub header: *mut ReplayStageDataHeader,
    pub recordIndex: i32,
    pub link: ReplayListNode,
}

impl ReplayStageState {
    pub fn zeroed() -> Self {
        unsafe { core::mem::zeroed() }
    }

    // ReplayStageState::ReplayStageState()
    //   memset(this, 0, sizeof(*this));
    //   recordCursor = recordStart; fpsCursor = fpsStart;
    //   link.value = this;
    pub unsafe fn construct_at(this: *mut ReplayStageState) {
        core::ptr::write_bytes(
            this as *mut u8,
            0,
            core::mem::size_of::<ReplayStageState>(),
        );
        (*this).recordCursor = (*this).recordStart;
        (*this).fpsCursor = (*this).fpsStart;
        (*this).link.value = this as *mut c_void;
    }

    // ReplayStageState::~ReplayStageState()
    pub unsafe fn destruct_at(this: *mut ReplayStageState) {
        let link = addr_of_mut!((*this).link);
        if !(*link).next.is_null() {
            (*(*link).next).previous = (*link).previous;
        }
        if !(*link).previous.is_null() {
            (*(*link).previous).next = (*link).next;
        }
        (*link).next = null_mut();
        (*link).previous = null_mut();
    }
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ReplayManagerMode {
    REPLAY_MANAGER_RECORD = 0,
    REPLAY_MANAGER_PLAYBACK = 1,
    REPLAY_MANAGER_LOAD_ONLY = 2,
}

pub const REPLAY_MANAGER_RECORD: i32 = ReplayManagerMode::REPLAY_MANAGER_RECORD as i32;
pub const REPLAY_MANAGER_PLAYBACK: i32 = ReplayManagerMode::REPLAY_MANAGER_PLAYBACK as i32;
pub const REPLAY_MANAGER_LOAD_ONLY: i32 = ReplayManagerMode::REPLAY_MANAGER_LOAD_ONLY as i32;

#[repr(C)]
pub struct ReplayManager {
    pub unknown000: [u8; 0x08],
    pub updateChain: *mut ReplayChainElement,
    pub drawChain: *mut ReplayChainElement,
    pub mode: i32,
    pub fileHeader: *mut ReplayFileHeader,
    pub replayData: *mut ReplayDataHeader,
    pub stageHeaders: [*mut ReplayStageDataHeader; 8],
    pub stageFrameLists: [ReplayListNode; 8],
    pub currentFrameLink: *mut ReplayListNode,
    pub stageStates: [ReplayStageState; 8],
    pub decompressedPayload: *mut u8,
    pub replayFps: u8,
    pub unknown1C5: [u8; 3],
    pub frameCounter: i32,
    pub playbackChain: *mut ReplayChainElement,
    pub activeStage: i32,
    pub replayPath: [u8; 0x100],
}

// ReplayUserDataHeader (ReplayManager.cpp local structure).
#[repr(C)]
pub struct ReplayUserDataHeader {
    pub magic: u32,
    pub size: i32,
    pub r#type: u8,
    pub unknown009: [u8; 3],
}

// ReplayManager.cpp local views over ProductData globals.
#[repr(C)]
pub struct ReplayInputSource {
    pub currentInput: u32,
}

#[repr(C)]
pub struct ReplayInputPair {
    pub current: u16,
    pub previous: u16,
}

#[repr(C)]
pub struct ReplayFpsSource {
    pub unknown000: [u8; 0x34],
    pub currentFps: f32,
}

#[repr(C)]
pub struct ReplayRuntimeState {
    pub unknown000: [u8; 0x24],
    pub replaySnapshot: [u8; 0x34],
    pub flags: u32,
}

// ---------------------------------------------------------------------------
// External globals declared by ReplayManager.cpp. Their physical owner is
// ProductData.asm; no other Rust module declares them yet, so placeholder
// statics live here (same pattern as Player.rs/ReplayHeaderStamp.rs).
// ---------------------------------------------------------------------------

pub static mut g_ReplayRuntime: *mut ReplayRuntimeState = null_mut();
pub static mut g_ReplayInputSource: ReplayInputSource = ReplayInputSource { currentInput: 0 };
pub static mut g_ReplayInput: ReplayInputPair = ReplayInputPair {
    current: 0,
    previous: 0,
};
pub static mut g_ReplayInputHoldCounter: u16 = 0;
pub static mut g_ReplayAuxiliaryInput: u16 = 0;
pub static mut g_ReplayInputFlags: u16 = 0;
pub static mut g_ReplayInputBehaviorFlags: u32 = 0;
pub static mut g_ReplayFpsSource: *mut ReplayFpsSource = null_mut();
pub static mut g_ReplayCurrentStage: i32 = 0;
pub static mut g_ReplayCharacter: i32 = 0;
pub static mut g_ReplayShotType: i32 = 0;
pub static mut g_ReplayDifficulty: i32 = 0;
pub static mut g_ReplayStageSeed: u16 = 0;
pub static mut g_ReplayStageSeedCounter: i32 = 0;
pub static mut g_ReplayStageFlags: u32 = 0;
pub static mut g_ReplayStageValue00C: u32 = 0;
pub static mut g_ReplayStageValue010: u16 = 0;
pub static mut g_ReplayStageValue014: u32 = 0;
pub static mut g_ReplayStageValue018: u32 = 0;
pub static mut g_ReplayStageValue01C: u32 = 0;
pub static mut g_ReplayStageValue020: u32 = 0;
pub static mut g_ReplayStageValue1B4: u32 = 0;
pub static mut g_ReplayStageValue1B8: u32 = 0;
pub static mut g_ReplayChainManager: *mut c_void = null_mut();

// g_ReplayCharacterNames / g_ReplayDifficultyNames / user text strings from
// ProductData.asm (raw Shift-JIS bytes preserved, trailing NUL included).
pub static g_ReplayCharacterNames: [&[u8]; 6] = [
    b"RemiuA \0",
    b"RemiuB \0",
    b"RemiuC \0",
    b"MarisaA\0",
    b"MarisaB\0",
    b"MarisaC\0",
];
pub static g_ReplayDifficultyNames: [&[u8]; 5] = [
    b"Easy   \0",
    b"Normal \0",
    b"Hard   \0",
    b"Lunatic\0",
    b"Extra  \0",
];
pub static g_ReplayUserCommentText: &[u8] = &[
    0x83, 0x52, 0x83, 0x81, 0x83, 0x93, 0x83, 0x67, 0x82, 0xF0, 0x8F, 0x91, 0x82, 0xAF,
    0x82, 0xDC, 0x82, 0xB7, 0x00,
];
pub static g_ReplayUserInfoText: &[u8] = &[
    0x93, 0x8C, 0x95, 0xFB, 0x95, 0x97, 0x90, 0x5F, 0x98, 0x5E, 0x20, 0x83, 0x8A, 0x83,
    0x76, 0x83, 0x8C, 0x83, 0x43, 0x83, 0x74, 0x83, 0x40, 0x83, 0x43, 0x83, 0x8B, 0x8F,
    0xEE, 0x95, 0xF1, 0x0D, 0x0A, 0x00,
];

pub const REPLAY_FILE_LOAD_FROM_ARCHIVE: u32 = 0x20;

const PAYLOAD_ALIGN: usize = 8;
const REPLAY_USER_DATA_BUFFER_SIZE: usize = 0xffff;
const REPLAY_USER_DATA_MAGIC: u32 = 0x52455355;

// Original global pointer (ReplayManager.hpp extern; canonical owner).
// MainLifecycle.rs and Gui.rs re-export this static.
pub static mut g_ReplayManager: *mut ReplayManager = null_mut();

// ---------------------------------------------------------------------------
// Helpers
// ---------------------------------------------------------------------------

unsafe fn replay_player() -> *mut Player {
    crate::BulletManager::g_Player as *mut Player
}

// ReplayManager.cpp lines 105-113: retail inlines each chain cut under the
// first chain critical section.
unsafe fn ReplayCutChain(element: *mut ReplayChainElement) {
    if element.is_null() {
        return;
    }
    let chain = g_Chain;
    if chain.is_null() {
        return;
    }
    let supervisor = addr_of_mut!(g_MainSupervisorView);
    Platform::EnterCriticalSection(&mut (*supervisor).criticalSections[0]);
    (*supervisor).criticalSectionLockCounts[0] =
        (*supervisor).criticalSectionLockCounts[0].wrapping_add(1);
    (*chain).UnregisterElem(element as *mut ChainElem);
    Platform::LeaveCriticalSection(&mut (*supervisor).criticalSections[0]);
    (*supervisor).criticalSectionLockCounts[0] =
        (*supervisor).criticalSectionLockCounts[0].wrapping_sub(1);
}

unsafe fn replay_add_chain_element(
    callback: unsafe extern "C" fn(*mut c_void) -> i32,
    manager: *mut ReplayManager,
    prio: i32,
    draw: bool,
) -> *mut ReplayChainElement {
    let task: *mut ChainElem = Chain::AllocElem(Some(callback));
    (*task).addedCallback = None;
    (*task).deletedCallback = None;
    (*task).arg = manager as *mut c_void;
    (*task).flags = ((*task).flags & !2u32) | 1u32;
    if !g_Chain.is_null() {
        if draw {
            (*g_Chain).AddToDrawChain(task, prio);
        } else {
            (*g_Chain).AddToCalcChain(task, prio);
        }
    }
    task as *mut ReplayChainElement
}

fn replay_cstr(bytes: &[u8]) -> &[u8] {
    match bytes.iter().position(|&b| b == 0) {
        Some(index) => &bytes[..index],
        None => bytes,
    }
}

// ReplayFramePayloadSize (ReplayManager.cpp 650-654).
unsafe fn ReplayFrameRecordCount(frame: *const ReplayFrameData) -> i32 {
    let records = addr_of!((*frame).records) as *const ReplayRecData;
    let byteDiff = (*frame).recordEnd as isize - records as isize;
    (byteDiff / core::mem::size_of::<ReplayRecData>() as isize) as i32
}

unsafe fn ReplayFramePayloadSize(frame: *const ReplayFrameData) -> i32 {
    let recordBytes = ReplayFrameRecordCount(frame)
        .wrapping_mul(core::mem::size_of::<ReplayRecData>() as i32);
    let fpsSamples = addr_of!((*frame).fpsSamples) as *const u8;
    let fpsBytes = ((*frame).fpsEnd as isize - fpsSamples as isize) as i32;
    recordBytes.wrapping_add(fpsBytes)
}

fn replay_copy_into(buf: &mut [u8], cursorBits: i32, src: *const u8, len: usize) {
    let index = cursorBits as u32 as usize;
    if index >= buf.len() || len == 0 || src.is_null() {
        return;
    }
    let count = len.min(buf.len() - index);
    unsafe {
        copy_nonoverlapping(src, buf.as_mut_ptr().add(index), count);
    }
}

fn replay_write_string(buf: &mut [u8], cursor: &mut usize, bytes: &[u8]) {
    let position = *cursor;
    if position < buf.len() {
        let count = bytes.len().min(buf.len() - position);
        buf[position..position + count].copy_from_slice(&bytes[..count]);
    }
    let terminator = position.wrapping_add(bytes.len());
    if terminator < buf.len() {
        buf[terminator] = 0;
    }
    *cursor = terminator;
}

fn replay_align_user_data(cursor: &mut usize) {
    let remainder = *cursor % 4;
    if remainder != 0 {
        *cursor = cursor.wrapping_add(4 - remainder);
    }
}

struct ReplayLocalTime {
    tm_year: i32,
    tm_mon: i32,
    tm_mday: i32,
    tm_hour: i32,
    tm_min: i32,
}

// localtime((time_t *)&replayData->timestamp) equivalent. The browser port has
// no libc timezone database; this converts the timestamp as UTC so the Date
// line stays well-formed and deterministic in native tests.
fn replay_localtime(timestamp: i32) -> ReplayLocalTime {
    let totalSeconds = timestamp as i64;
    let days = totalSeconds.div_euclid(86400);
    let secondsOfDay = totalSeconds.rem_euclid(86400);
    let tm_hour = (secondsOfDay / 3600) as i32;
    let tm_min = ((secondsOfDay % 3600) / 60) as i32;

    // Howard Hinnant civil_from_days.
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

    ReplayLocalTime {
        tm_year: (year - 1900) as i32,
        tm_mon: (m - 1) as i32,
        tm_mday: d as i32,
        tm_hour,
        tm_min,
    }
}

// ---------------------------------------------------------------------------
// ReplayManager
// ---------------------------------------------------------------------------

impl ReplayManager {
    // ReplayManager::ReplayManager() { memset(this, 0, sizeof(*this)); }
    pub fn new() -> Self {
        Self::zeroed()
    }

    // Zeroed placeholder for tests/allocation; the real constructor body lives
    // in ReplayManager.cpp and is not part of this header batch.
    pub fn zeroed() -> Self {
        unsafe { core::mem::zeroed() }
    }

    // int ReplayManager::Initialize(int replayMode, const char *path)
    pub unsafe fn Initialize(&mut self, replayMode: i32, path: &str) -> i32 {
        let this = self as *mut ReplayManager;
        (*this).mode = replayMode;

        if (*this).mode == REPLAY_MANAGER_RECORD {
            g_ReplayManager = this;

            let selectedStage = g_GameScoreState.selectedStage;
            ReplayClearStageFrameData(this, selectedStage);
            (*this).currentFrameLink = ReplayAllocateFrameData(this, selectedStage);

            (*this).fileHeader =
                Box::into_raw(Box::new(ReplayFileHeader::new()));
            (*this).replayData =
                Box::into_raw(Box::new(ReplayDataHeader::new()));
            let stageHeader = Box::into_raw(Box::new(ReplayStageDataHeader::new()));
            (*this).stageHeaders[selectedStage as usize] = stageHeader;

            let replayData = (*this).replayData;
            (*replayData).character = g_GameScoreState.history.statisticsGroupA;
            (*replayData).shotType = g_GameScoreState.history.statisticsGroupB;
            (*replayData).difficulty = g_GameScoreState.history.selection.difficulty;
            if !g_GameManager.is_null() {
                let config = addr_of!((*g_GameManager).configuration) as *const u8;
                copy_nonoverlapping(
                    config,
                    (*replayData).runtimeSnapshot.as_mut_ptr(),
                    (*replayData).runtimeSnapshot.len(),
                );
            }

            (*stageHeader).stageIndex = selectedStage as i16;
            (*stageHeader).unknown002 = g_RngView.seed;
            g_RngView.generationCount = 0;
            (*stageHeader)
                .set_unknownFlag1C0(g_MainSupervisorView.newGameSession as u32);
            if g_MainSupervisorView.newGameSession != 0 {
                (*stageHeader).unknown024 = 0;
                (*stageHeader).unknown028 = 0;
            }
            (*stageHeader).unknown00C = g_GameScoreState.score as u32;
            (*stageHeader).unknown010 = g_GameScoreState.power as u16;
            (*stageHeader).unknown014 = g_GameScoreState.faith as u32;
            (*stageHeader).unknown018 = g_GameScoreState.timer.current as u32;
            (*stageHeader).unknown01C =
                i32::from_ne_bytes(g_GameScoreState.history.selection.unknown030) as u32;
            (*stageHeader).unknown020 = g_GameScoreState.rank as u32;
            let unknown44 = addr_of!((*addr_of!(g_GameScoreState)).unknown44) as *const u8;
            let value1B4 = read_unaligned(unknown44.add(12) as *const i32) as u32;
            (*stageHeader).unknown1B4 = value1B4;
            (*replayData).unknown060 = value1B4;

            (*this).updateChain = replay_add_chain_element(
                replay_process_frame_chain_callback,
                this,
                0x0b,
                false,
            );

            (*this).playbackChain = replay_add_chain_element(
                replay_playback_frame_control_chain_callback,
                this,
                0x1b,
                false,
            );

            (*this).drawChain = replay_add_chain_element(
                replay_draw_fps_chain_callback,
                this,
                5,
                true,
            );

            (*this).activeStage = selectedStage;
            return 0;
        }

        if (*this).mode == REPLAY_MANAGER_PLAYBACK {
            g_ReplayManager = this;
            if self.LoadReplay(path) != 0 {
                return -1;
            }

            if !g_GameManager.is_null() {
                let replayData = (*this).replayData;
                copy_nonoverlapping(
                    (*replayData).runtimeSnapshot.as_ptr(),
                    addr_of_mut!((*g_GameManager).configuration) as *mut u8,
                    (*replayData).runtimeSnapshot.len(),
                );
            }

            let selectedStage = g_GameScoreState.selectedStage;
            let stageState = addr_of_mut!((*this).stageStates[selectedStage as usize]);
            let stageHeader = (*stageState).header;
            (*stageState).recordCursor = (*stageState).recordStart;
            (*stageState).recordIndex = 0;
            (*stageState).fpsCursor = (*stageState).fpsStart;

            let replayData = (*this).replayData;
            g_GameScoreState.history.statisticsGroupA = (*replayData).character;
            g_GameScoreState.history.statisticsGroupB = (*replayData).shotType;
            g_GameScoreState.history.selection.difficulty = (*replayData).difficulty;
            if !stageHeader.is_null() {
                g_RngView.seed = (*stageHeader).unknown002;
                g_RngView.generationCount = 0;
                g_GameScoreState.score = (*stageHeader).unknown00C as i32;
                g_GameScoreState.power = (*stageHeader).unknown010 as i16;
                ReplaySetFaith(
                    addr_of_mut!(g_GameScoreState),
                    (*stageHeader).unknown014.wrapping_mul(10) as i32,
                );
                ReplaySetTimerCurrent(
                    addr_of_mut!(g_GameScoreState),
                    (*stageHeader).unknown018 as i32,
                );
                g_GameScoreState.history.selection.unknown030 =
                    (*stageHeader).unknown01C.to_ne_bytes();
                g_GameScoreState.rank = (*stageHeader).unknown020 as i32;
                let scoreBase = addr_of_mut!(g_GameScoreState);
                let unknown44 = addr_of_mut!((*scoreBase).unknown44) as *mut u8;
                write_unaligned(
                    unknown44.add(12) as *mut i32,
                    (*stageHeader).unknown1B4 as i32,
                );
                // Retail writes +0x5C through the score-state global itself;
                // the overlapping GameStartupStateView holds rankResetCounter.
                g_GameStartupState.rankResetCounter =
                    (*stageHeader).unknown1B8 as i32;
            }

            (*this).updateChain = replay_add_chain_element(
                replay_process_frame_chain_callback,
                this,
                0x0b,
                false,
            );
            (*this).playbackChain = replay_add_chain_element(
                replay_playback_frame_control_chain_callback,
                this,
                0x1b,
                false,
            );
            (*this).drawChain = replay_add_chain_element(
                replay_draw_fps_chain_callback,
                this,
                5,
                true,
            );

            (*this).activeStage = -1;
            return 0;
        }

        if (*this).mode == REPLAY_MANAGER_LOAD_ONLY {
            if self.LoadReplay(path) != 0 {
                return -1;
            }
        }

        0
    }

    // ReplayManager *__stdcall ReplayManager::Create(int replayMode, const char *path)
    pub unsafe fn Create(replayMode: i32, path: &str) -> *mut ReplayManager {
        let manager = Box::into_raw(Box::new(ReplayManager::new()));
        if (*manager).Initialize(replayMode, path) != 0 {
            drop(Box::from_raw(manager));
            return null_mut();
        }
        manager
    }

    // ReplayManager *__stdcall ReplayManager::Load(const char *path)
    pub unsafe fn Load(path: &str) -> *mut ReplayManager {
        let manager = Box::into_raw(Box::new(ReplayManager::new()));
        (*manager).mode = REPLAY_MANAGER_LOAD_ONLY;
        if (*manager).LoadReplay(path) != 0 {
            drop(Box::from_raw(manager));
            return null_mut();
        }
        manager
    }

    // void ReplayManager::Destroy(ReplayManager *replayManager)
    pub unsafe fn Destroy(replayManager: *mut ReplayManager) {
        if !replayManager.is_null() {
            drop(Box::from_raw(replayManager));
        }
    }

    // void ReplayManager::BeginStage()
    pub unsafe fn BeginStage(&mut self) {
        let this = self as *mut ReplayManager;
        if !(*this).updateChain.is_null() {
            (*(*this).updateChain).set_unknownFlag1(true);
        }
        if !(*this).playbackChain.is_null() {
            (*(*this).playbackChain).set_unknownFlag1(true);
        }
        if !(*this).drawChain.is_null() {
            (*(*this).drawChain).set_unknownFlag1(true);
        }

        if (*this).mode == REPLAY_MANAGER_RECORD {
            let selectedStage = g_GameScoreState.selectedStage;
            let stageHeader = (*this).stageHeaders[selectedStage as usize];

            ReplayClearStageFrameData(this, selectedStage);
            (*this).currentFrameLink = ReplayAllocateFrameData(this, selectedStage);

            if g_ReplayStageFlags == 0 {
                (*stageHeader).unknown00C = g_GameScoreState.score as u32;
                (*stageHeader).unknown010 = g_GameScoreState.power as u16;
                (*stageHeader).unknown014 = g_GameScoreState.faith as u32;
                (*stageHeader).unknown018 = g_GameScoreState.timer.current as u32;
                (*stageHeader).unknown01C = i32::from_ne_bytes(
                    g_GameScoreState.history.selection.unknown030,
                ) as u32;
                (*stageHeader).unknown020 = g_GameScoreState.rank as u32;
                let scoreBase = addr_of!(g_GameScoreState);
                let unknown44 = addr_of!((*scoreBase).unknown44) as *const u8;
                (*stageHeader).unknown1B4 =
                    read_unaligned(unknown44.add(12) as *const i32) as u32;
            }

            let runtime = replay_player();
            // *reinterpret_cast<PlayerPositionPair *>(&stageHeader->unknown024)
            //     = *reinterpret_cast<const PlayerPositionPair *>(&runtime->positionX);
            (*stageHeader).unknown024 = (*runtime).positionX as u32;
            (*stageHeader).unknown028 = (*runtime).positionY as u32;
            copy_nonoverlapping(
                (*runtime).replayPositionHistory.as_ptr() as *const u8,
                (*stageHeader).runtimeSnapshot.as_mut_ptr(),
                (*stageHeader).runtimeSnapshot.len(),
            );

            for i in 0..4usize {
                let slot = &(*runtime).options[i];
                (*stageHeader).runtimePairs0[i].first = slot.replayPair0.x as u32;
                (*stageHeader).runtimePairs0[i].second = slot.replayPair0.y as u32;
                (*stageHeader).runtimePairs1[i].first = slot.replayPair1.x as u32;
                (*stageHeader).runtimePairs1[i].second = slot.replayPair1.y as u32;
                (*stageHeader).runtimePairs2[i].first = slot.replayPair2.x as u32;
                (*stageHeader).runtimePairs2[i].second = slot.replayPair2.y as u32;
                (*stageHeader).runtimePairs3[i].first = slot.replayPair3.x as u32;
                (*stageHeader).runtimePairs3[i].second = slot.replayPair3.y as u32;
            }

            (*stageHeader).unknown1B8 = g_GameStartupState.rankResetCounter as u32;
            (*this).activeStage = selectedStage;
            (*this).stageHeaders[selectedStage as usize].as_mut().unwrap().unknown1BC =
                (*runtime).optionMode as u32;
        } else if (*this).mode == REPLAY_MANAGER_PLAYBACK {
            let stage = g_GameScoreState.selectedStage;
            let mut runtime = replay_player();
            let stageHeader = (*this).stageStates[stage as usize].header;
            (*this).activeStage = stage;
            ReplayRestoreStagePosition(
                runtime,
                addr_of!((*stageHeader).unknown024) as *const u32,
            );
            runtime = replay_player();
            copy_nonoverlapping(
                (*stageHeader).runtimeSnapshot.as_ptr(),
                (*runtime).replayPositionHistory.as_mut_ptr() as *mut u8,
                (*stageHeader).runtimeSnapshot.len(),
            );
            (*runtime).optionMode = (*stageHeader).unknown1BC as i32;
            crate::Player::RebuildPlayerOptions(runtime);
            runtime = replay_player();

            for i in 0..4usize {
                let option = &mut (*runtime).options[i];
                option.replayPair0 = crate::Player::PlayerPositionPair {
                    x: (*stageHeader).runtimePairs0[i].first as i32,
                    y: (*stageHeader).runtimePairs0[i].second as i32,
                };
                option.replayPair1 = crate::Player::PlayerPositionPair {
                    x: (*stageHeader).runtimePairs1[i].first as i32,
                    y: (*stageHeader).runtimePairs1[i].second as i32,
                };
                option.replayPair2 = crate::Player::PlayerPositionPair {
                    x: (*stageHeader).runtimePairs2[i].first as i32,
                    y: (*stageHeader).runtimePairs2[i].second as i32,
                };
                option.replayPair3 = crate::Player::PlayerPositionPair {
                    x: (*stageHeader).runtimePairs3[i].first as i32,
                    y: (*stageHeader).runtimePairs3[i].second as i32,
                };
                if g_GameScoreState.history.statisticsGroupB
                    + g_GameScoreState.history.statisticsGroupA * 3
                    == 5
                {
                    option.replayPair3 = crate::Player::PlayerPositionPair {
                        x: (*stageHeader).runtimePairs0[i].first as i32,
                        y: (*stageHeader).runtimePairs0[i].second as i32,
                    };
                }
            }
            for i in 0..4usize {
                (*runtime).options[i].resetFlag = 0;
            }

            crate::Player::PlayerResetRuntimeState(runtime);
        }

        (*this).frameCounter = 0;
    }

    // int ReplayManager::ProcessFrame()
    pub unsafe fn ProcessFrame(&mut self) -> i32 {
        let this = self as *mut ReplayManager;
        if g_ReplayRuntime.is_null() {
            return 1;
        }

        if (*this).mode == REPLAY_MANAGER_RECORD {
            g_FrontEndInput.previousHeld = g_FrontEndInput.previousRaw;
            g_FrontEndInput.previousRaw =
                (g_FrontEndInput.current & 0x01f7) as u16;
            if (g_ReplayInputBehaviorFlags & 0x0200) != 0 {
                if (g_FrontEndInput.previousRaw & 0x0001) != 0 {
                    g_FrontEndInput.replayHoldCounter =
                        g_FrontEndInput.replayHoldCounter.wrapping_add(1);
                    if g_FrontEndInput.replayHoldCounter >= 8 {
                        g_FrontEndInput.previousRaw |= 0x0004;
                        g_FrontEndInput.replayHoldCounter = 8;
                    }
                } else {
                    g_FrontEndInput.replayHoldCounter = 0;
                }
            }
            g_FrontEndInput.UpdateDebugRepeat();

            if (*this).frameCounter % 30 == 0 {
                let fpsSource = g_ReplayFpsSource;
                let fps = if !fpsSource.is_null() {
                    (*fpsSource).currentFps + 0.5f32
                } else {
                    0.5f32
                };
                let sample: u8 = if fps >= 256.0f32 {
                    0xff
                } else {
                    fps as u8
                };
                let frameData =
                    (*(*this).currentFrameLink).value as *mut ReplayFrameData;
                *(*frameData).fpsEnd = sample;
                (*frameData).fpsEnd = (*frameData).fpsEnd.add(1);
            }

            let frameData =
                (*(*this).currentFrameLink).value as *mut ReplayFrameData;
            if ReplayAppendRecord(
                frameData,
                g_FrontEndInput.previousRaw,
                g_FrontEndInput.frameMask032,
                g_FrontEndInput.frameMask034,
            ) != 0
            {
                (*this).currentFrameLink =
                    ReplayAllocateFrameData(this, (*this).activeStage);
            }
        } else if (*this).activeStage >= 0 && (*this).activeStage < 8 {
            let stage = (*this).activeStage as usize;
            g_FrontEndInput.previousHeld = g_FrontEndInput.previousRaw;
            if (*this).stageStates[stage].recordIndex
                < (*(*this).stageStates[stage].header).recordCount
            {
                let record = read_unaligned(
                    (*this).stageStates[stage].recordCursor as *const ReplayRecData,
                );
                g_FrontEndInput.previousRaw = record.input;
                g_FrontEndInput.frameMask032 = record.auxiliaryInput;
                g_FrontEndInput.frameMask034 = record.inputFlags;
                (*this).replayFps = *(*this).stageStates[stage].fpsCursor;
                (*this).stageStates[stage].recordCursor = (*this).stageStates[stage]
                    .recordCursor
                    .add(core::mem::size_of::<ReplayRecData>());
                if (*this).frameCounter % 30 == 0 {
                    (*this).stageStates[stage].fpsCursor =
                        (*this).stageStates[stage].fpsCursor.add(1);
                }
            } else {
                g_FrontEndInput.previousRaw = 0;
                g_FrontEndInput.frameMask032 = 0;
                g_FrontEndInput.frameMask034 = 0;
            }
            (*this).stageStates[stage].recordIndex =
                (*this).stageStates[stage].recordIndex.wrapping_add(1);
        } else {
            g_FrontEndInput.previousRaw = 0;
            g_FrontEndInput.frameMask032 = 0;
            g_FrontEndInput.frameMask034 = 0;
        }

        // A replay frame counter advances in native 32-bit i386 words.
        // Retain INT_MAX -> INT_MIN wrap instead of signed-overflow UB.
        (*this).frameCounter = ((*this).frameCounter as u32).wrapping_add(1u32) as i32;
        1
    }

    // TH10_REPLAY_FUNCTION: 0x00429A30 ReplayManager::ControlPlaybackFrames
    pub unsafe fn ControlPlaybackFrames(&mut self) -> i32 {
        if !g_ReplayRuntime.is_null() && self.mode == REPLAY_MANAGER_PLAYBACK
            && (g_FrontEndInput.current & 0x100) != 0
            && self.frameCounter % 4 != 0
        {
            return 6;
        }
        1
    }

    // TH10_REPLAY_FUNCTION: 0x00429A70 ReplayManager::DrawFps
    pub unsafe fn DrawFps(&mut self) -> i32 {
        if !g_ReplayRuntime.is_null()
            && self.mode != REPLAY_MANAGER_RECORD
            && self.mode == REPLAY_MANAGER_PLAYBACK
        {
            let mut position = AnmFloat3View::from_xyz(383.0f32, 450.0f32, 0.0f32);
            let fps = self.replayFps as f32;
            let color = if fps < 30.0f32 {
                0xff5050ffu32
            } else if fps < 50.0f32 {
                0xffa0a0ffu32
            } else {
                0xffffffffu32
            };
            let ascii = g_AsciiManagerView;
            if !ascii.is_null() {
                (*ascii).color = color;
                let text = format!("{:3}", self.replayFps);
                (*ascii).AddFormatText(&mut position as *mut AnmFloat3View, &text);
                (*ascii).color = 0xffffffffu32;
            }
        }
        1
    }

    // int ReplayManager::SaveReplay(const char *replayPath, const char *replayName)
    pub unsafe fn SaveReplay(&mut self, replayPath: &str, replayName: &str) -> i32 {
        let this = self as *mut ReplayManager;
        if (*this).fileHeader.is_null() || (*this).replayData.is_null() {
            return -1;
        }
        let replayData = (*this).replayData;
        let fileHeader = (*this).fileHeader;

        let mut firstStage = 0i32;
        let mut lastStage = 0i32;

        // Copy replayName into replayName[9] following the target's
        // copy-then-space-pad loop (bounded to the 9-byte field).
        let nameBytes = replayName.as_bytes();
        for i in 0..8usize {
            (*replayData).replayName[i] = if i < nameBytes.len() {
                nameBytes[i]
            } else {
                b' '
            };
        }
        if nameBytes.len() >= 8 {
            (*replayData).replayName[8] = 0;
        }

        _mkdir("replay");

        let fullPath = format!("replay/{}", replayPath);

        let mut allocationSize: i32 = core::mem::size_of::<ReplayDataHeader>() as i32;
        let mut stageCount = 0i32;

        for stage in 0..8usize {
            let stageHeader = (*this).stageHeaders[stage];
            if stageHeader.is_null() {
                continue;
            }
            if firstStage == 0 {
                firstStage = stage as i32;
            }
            (*stageHeader).payloadSize = 0;
            allocationSize = (allocationSize as u32)
                .wrapping_add(core::mem::size_of::<ReplayStageDataHeader>() as u32)
                as i32;
            lastStage = stage as i32;

            let mut link = (*this).stageFrameLists[stage].next;
            while !link.is_null() {
                let frameData = (*link).value as *const ReplayFrameData;
                let payloadSize = ReplayFramePayloadSize(frameData);
                allocationSize = (allocationSize as u32)
                    .wrapping_add(payloadSize as u32)
                    as i32;
                (*stageHeader).payloadSize = ((*stageHeader).payloadSize as u32)
                    .wrapping_add(payloadSize as u32)
                    as i32;
                let recordCount = ReplayFrameRecordCount(frameData);
                (*stageHeader).recordCount = ((*stageHeader).recordCount as u32)
                    .wrapping_add(recordCount as u32)
                    as i32;
                link = (*link).next;
            }
            stageCount += 1;
        }

        (*replayData).stageCount = stageCount;
        (*replayData).score = g_GameScoreState.score;
        let timing = g_ReplayTimingSource;
        let ratio = if !timing.is_null() {
            ((*timing).lagNumerator / (*timing).lagDenominator) as f32
        } else {
            0.0f32
        };
        (*replayData).slowRate = 100.0f32 - ratio * 100.0f32;

        if allocationSize < 0 {
            return -1;
        }
        let totalSize = allocationSize as usize;
        let mut uncompressedData = vec![0u8; totalSize];
        copy_nonoverlapping(
            replayData as *const u8,
            uncompressedData.as_mut_ptr(),
            core::mem::size_of::<ReplayDataHeader>(),
        );

        allocationSize = core::mem::size_of::<ReplayDataHeader>() as i32;
        for stage in 0..8usize {
            let stageHeader = (*this).stageHeaders[stage];
            if stageHeader.is_null() {
                continue;
            }
            replay_copy_into(
                &mut uncompressedData,
                allocationSize,
                stageHeader as *const u8,
                core::mem::size_of::<ReplayStageDataHeader>(),
            );
            allocationSize = (allocationSize as u32)
                .wrapping_add(core::mem::size_of::<ReplayStageDataHeader>() as u32)
                as i32;

            let mut link = (*this).stageFrameLists[stage].next;
            while !link.is_null() {
                let frameData = (*link).value as *mut ReplayFrameData;
                let recordCount = ReplayFrameRecordCount(frameData);
                let recordBytes = recordCount
                    .wrapping_mul(core::mem::size_of::<ReplayRecData>() as i32);
                if recordBytes > 0 {
                    replay_copy_into(
                        &mut uncompressedData,
                        allocationSize,
                        addr_of!((*frameData).records) as *const u8,
                        recordBytes as usize,
                    );
                }
                let recordStep = ((*frameData).recordEnd as isize
                    - addr_of!((*frameData).records) as isize) as i32;
                allocationSize = (allocationSize as u32)
                    .wrapping_add(recordStep as u32)
                    as i32;
                link = (*link).next;
            }

            // Target writes every node's records before any node's FPS samples.
            let mut link = (*this).stageFrameLists[stage].next;
            while !link.is_null() {
                let frameData = (*link).value as *mut ReplayFrameData;
                let fpsSamples = addr_of!((*frameData).fpsSamples) as *const u8;
                let fpsBytesBits = ((*frameData).fpsEnd as usize as u32)
                    .wrapping_sub(fpsSamples as usize as u32);
                let fpsBytes = fpsBytesBits as i32;
                if fpsBytes > 0 {
                    replay_copy_into(
                        &mut uncompressedData,
                        allocationSize,
                        fpsSamples,
                        fpsBytes as usize,
                    );
                }
                allocationSize = (allocationSize as u32)
                    .wrapping_add(fpsBytesBits)
                    as i32;
                link = (*link).next;
            }
        }

        let mut outputSize = 0i32;
        let mut compressedData = CompressData(
            &uncompressedData,
            allocationSize,
            &mut outputSize,
        )
        .unwrap_or_default();
        let compressedSize = outputSize;
        if compressedSize <= 0 || compressedData.len() < compressedSize as usize {
            return -1;
        }
        compressedData.truncate(compressedSize as usize);

        FileSystem::Encrypt(
            &mut compressedData,
            compressedSize,
            0x3d,
            0x7a,
            0x80,
            compressedSize,
        );
        FileSystem::Encrypt(
            &mut compressedData,
            compressedSize,
            0xaa,
            0xe1,
            0x400,
            compressedSize,
        );

        (*fileHeader).decompressedPayloadSize = allocationSize as u32;
        (*fileHeader).compressedPayloadSize = compressedSize as u32;
        (*fileHeader).userDataOffset = (*fileHeader)
            .compressedPayloadSize
            .wrapping_add(core::mem::size_of::<ReplayFileHeader>() as u32);

        FileSystem::OpenWriteFile(&fullPath);
        FileSystem::WriteToOpenFile(
            core::slice::from_raw_parts(
                fileHeader as *const u8,
                core::mem::size_of::<ReplayFileHeader>(),
            ),
            core::mem::size_of::<ReplayFileHeader>() as u32,
        );
        FileSystem::WriteToOpenFile(&compressedData, compressedSize as u32);

        // ---- USER data block 0 (info text) ----
        let mut userData = vec![0u8; REPLAY_USER_DATA_BUFFER_SIZE];
        userData[0..4].copy_from_slice(&REPLAY_USER_DATA_MAGIC.to_ne_bytes());
        userData[4..8].copy_from_slice(&0i32.to_ne_bytes());
        userData[8] = 0;
        let mut userDataCursor: usize = core::mem::size_of::<ReplayUserDataHeader>();

        replay_write_string(
            &mut userData,
            &mut userDataCursor,
            replay_cstr(g_ReplayUserInfoText),
        );

        replay_write_string(
            &mut userData,
            &mut userDataCursor,
            b"Version 1.00a\r\n",
        );

        let mut nameLine = Vec::new();
        nameLine.extend_from_slice(b"Name ");
        let replayNameBytes: &[u8] = unsafe { &(*replayData).replayName };
        let storedNameLen = replayNameBytes
            .iter()
            .position(|&b| b == 0)
            .unwrap_or(replayNameBytes.len());
        nameLine.extend_from_slice(&replayNameBytes[..storedNameLen]);
        nameLine.extend_from_slice(b"\r\n");
        replay_write_string(&mut userData, &mut userDataCursor, &nameLine);

        let localTime = replay_localtime((*replayData).timestamp);
        let dateLine = format!(
            "Date {:02}/{:02}/{:02} {:02}:{:02}\r\n",
            localTime.tm_year % 100,
            localTime.tm_mon + 1,
            localTime.tm_mday,
            localTime.tm_hour,
            localTime.tm_min
        );
        replay_write_string(
            &mut userData,
            &mut userDataCursor,
            dateLine.as_bytes(),
        );

        // Character/difficulty pointer-table lookups preserve the unsigned
        // indexing of the original address computation.
        let characterIndex = ((*replayData).character as u32)
            .wrapping_mul(3u32)
            .wrapping_add((*replayData).shotType as u32) as usize;
        let characterName = g_ReplayCharacterNames
            .get(characterIndex)
            .map(|entry| replay_cstr(entry))
            .unwrap_or(b"");
        let mut charaLine = Vec::new();
        charaLine.extend_from_slice(b"Chara ");
        charaLine.extend_from_slice(characterName);
        charaLine.extend_from_slice(b"\r\n");
        replay_write_string(&mut userData, &mut userDataCursor, &charaLine);

        let difficultyIndex = (*replayData).difficulty as u32 as usize;
        let difficultyName = g_ReplayDifficultyNames
            .get(difficultyIndex)
            .map(|entry| replay_cstr(entry))
            .unwrap_or(b"");
        let mut rankLine = Vec::new();
        rankLine.extend_from_slice(b"Rank ");
        rankLine.extend_from_slice(difficultyName);
        rankLine.extend_from_slice(b"\r\n");
        replay_write_string(&mut userData, &mut userDataCursor, &rankLine);

        if (*replayData).completionState > 7 {
            if firstStage == 7 {
                replay_write_string(
                    &mut userData,
                    &mut userDataCursor,
                    b"Extra Stage Clear\r\n",
                );
            } else {
                replay_write_string(
                    &mut userData,
                    &mut userDataCursor,
                    b"Stage All Clear\r\n",
                );
            }
        } else if firstStage == lastStage {
            if firstStage == 7 {
                replay_write_string(
                    &mut userData,
                    &mut userDataCursor,
                    b"Extra Stage\r\n",
                );
            } else {
                let line = format!("Stage {}\r\n", firstStage);
                replay_write_string(&mut userData, &mut userDataCursor, line.as_bytes());
            }
        } else {
            // The retail text uses the Shift-JIS wave-dash between stage numbers.
            let mut line = format!("Stage {} ", firstStage).into_bytes();
            line.push(0x81);
            line.push(0x60);
            line.extend_from_slice(format!(" {}\r\n", lastStage).as_bytes());
            replay_write_string(&mut userData, &mut userDataCursor, &line);
        }

        let scoreLine = format!("Score {}\r\n", (*replayData).score);
        replay_write_string(&mut userData, &mut userDataCursor, scoreLine.as_bytes());

        // Retail advances past the formatted slow-rate terminator as well.
        let slowLine = format!("Slow Rate {:.2}\r\n", (*replayData).slowRate);
        replay_write_string(&mut userData, &mut userDataCursor, slowLine.as_bytes());
        userDataCursor = userDataCursor.wrapping_add(1);

        replay_align_user_data(&mut userDataCursor);
        let userDataSize = userDataCursor as i32;
        userData[4..8].copy_from_slice(&userDataSize.to_ne_bytes());
        FileSystem::WriteToOpenFile(&userData[..userDataCursor], userDataSize as u32);

        // ---- USER data block 1 (comment text) ----
        userData.fill(0);
        userData[0..4].copy_from_slice(&REPLAY_USER_DATA_MAGIC.to_ne_bytes());
        userData[4..8].copy_from_slice(&0i32.to_ne_bytes());
        userData[8] = 1;
        userDataCursor = core::mem::size_of::<ReplayUserDataHeader>();
        // The comment USER block also includes its trailing formatted NUL.
        replay_write_string(
            &mut userData,
            &mut userDataCursor,
            replay_cstr(g_ReplayUserCommentText),
        );
        userDataCursor = userDataCursor.wrapping_add(1);

        replay_align_user_data(&mut userDataCursor);
        let userDataSize = userDataCursor as i32;
        userData[4..8].copy_from_slice(&userDataSize.to_ne_bytes());
        FileSystem::WriteToOpenFile(&userData[..userDataCursor], userDataSize as u32);

        FileSystem::CloseWriteFile();
        0
    }

    // int ReplayManager::LoadReplay(const char *path)
    pub unsafe fn LoadReplay(&mut self, path: &str) -> i32 {
        let this = self as *mut ReplayManager;

        let pathBytes = path.as_bytes();
        let replayPath = &mut (*this).replayPath;
        let copyLen = pathBytes.len().min(replayPath.len() - 1);
        replayPath[..copyLen].copy_from_slice(&pathBytes[..copyLen]);
        replayPath[copyLen] = 0;

        let compressedVec: Vec<u8>;

        if (g_GameStartupState.runtimeFlags & REPLAY_FILE_LOAD_FROM_ARCHIVE) == 0 {
            let fullPath = format!("replay/{}", path);
            if FileSystem::CheckIfFileAlreadyExists(&fullPath) == 0 {
                return -1;
            }
            if ReplayFile::Open(&fullPath) != 0 {
                return -1;
            }

            let headerBytes = match ReplayFile::Read(
                core::mem::size_of::<ReplayFileHeader>() as u32,
            ) {
                Some(bytes) => bytes,
                None => {
                    FileSystem::CloseWriteFile();
                    return -1;
                }
            };
            let header = replay_header_from_bytes(&headerBytes);
            (*this).fileHeader = header;

            if (*header).magic != 0x72303174 {
                FileSystem::CloseWriteFile();
                return -1;
            }
            if (*header).version != 5 {
                FileSystem::CloseWriteFile();
                return -1;
            }

            let compressedSize = (*header).compressedPayloadSize as usize;
            let mut bytes = match ReplayFile::Read(compressedSize as u32) {
                Some(bytes) => bytes,
                None => {
                    FileSystem::CloseWriteFile();
                    return -1;
                }
            };
            FileSystem::CloseWriteFile();
            if bytes.len() < compressedSize {
                bytes.resize(compressedSize, 0);
            }
            compressedVec = bytes;
        } else {
            let mut fileSize = 0i32;
            let fileData = match FileSystem::OpenFile(path, Some(&mut fileSize), 0) {
                Some(data) => data,
                None => return -1,
            };
            if fileData.len() < core::mem::size_of::<ReplayFileHeader>() {
                return -1;
            }
            let headerSlice =
                &fileData[..core::mem::size_of::<ReplayFileHeader>()];
            let header = replay_header_from_bytes(headerSlice);
            (*this).fileHeader = header;
            let compressedSize = (*header).compressedPayloadSize as usize;
            let remaining = &fileData[core::mem::size_of::<ReplayFileHeader>()..];
            let mut bytes = remaining[..compressedSize.min(remaining.len())].to_vec();
            if bytes.len() < compressedSize {
                bytes.resize(compressedSize, 0);
            }
            compressedVec = bytes;
        }

        let fileHeader = (*this).fileHeader;
        let decompressedSize = (*fileHeader).decompressedPayloadSize as usize;
        if decompressedSize == 0 {
            return -1;
        }

        let mut compressedData = compressedVec;
        let compressedSize = (*fileHeader).compressedPayloadSize as i32;
        FileSystem::Decrypt(
            &mut compressedData,
            compressedSize,
            0xaa,
            0xe1,
            0x400,
            compressedSize,
        );
        FileSystem::Decrypt(
            &mut compressedData,
            compressedSize,
            0x3d,
            0x7a,
            0x80,
            compressedSize,
        );

        let decompressed = match DecompressData(
            &compressedData,
            compressedSize,
            Some(vec![0u8; decompressedSize]),
            decompressedSize as i32,
        ) {
            Some(data) => data,
            None => return -1,
        };

        let layout = match Layout::from_size_align(decompressedSize, PAYLOAD_ALIGN) {
            Ok(layout) => layout,
            Err(_) => return -1,
        };
        let payload = std::alloc::alloc_zeroed(layout);
        if payload.is_null() {
            return -1;
        }
        let copyLen = decompressed.len().min(decompressedSize);
        copy_nonoverlapping(decompressed.as_ptr(), payload, copyLen);

        (*this).decompressedPayload = payload;
        (*this).replayData = payload as *mut ReplayDataHeader;
        let mut stageData = payload.add(core::mem::size_of::<ReplayDataHeader>());

        let stageCount = (*(*this).replayData).stageCount;
        let limit = if stageCount >= 8 { 6 } else { stageCount };
        let mut i = 0i32;
        while i < limit {
            let stageHeader = stageData as *mut ReplayStageDataHeader;
            let stageIndex = (*stageHeader).stageIndex as i32;
            if stageIndex >= 0 && stageIndex < 8 {
                (*this).stageStates[stageIndex as usize].header = stageHeader;
                let recordStart =
                    stageData.add(core::mem::size_of::<ReplayStageDataHeader>());
                (*this).stageStates[stageIndex as usize].recordStart = recordStart;
                let recordBytes = (*stageHeader).recordCount as isize
                    * core::mem::size_of::<ReplayRecData>() as isize;
                (*this).stageStates[stageIndex as usize].fpsStart =
                    recordStart.offset(recordBytes);
            }
            let payloadSize = (*stageHeader).payloadSize;
            if payloadSize < 0 {
                break;
            }
            stageData = stageData.add(
                core::mem::size_of::<ReplayStageDataHeader>()
                    + payloadSize as usize,
            );
            i += 1;
        }

        0
    }
}

impl Default for ReplayManager {
    fn default() -> Self {
        Self::new()
    }
}

impl Drop for ReplayManager {
    fn drop(&mut self) {
        unsafe {
            let this = self as *mut ReplayManager;
            let recordDataOwned = self.mode == REPLAY_MANAGER_RECORD
                && !self.fileHeader.is_null()
                && self.replayData != self.decompressedPayload as *mut ReplayDataHeader;

            if !self.fileHeader.is_null() {
                if !self.decompressedPayload.is_null() {
                    let size = (*self.fileHeader).decompressedPayloadSize as usize;
                    if size > 0 {
                        if let Ok(layout) =
                            Layout::from_size_align(size, PAYLOAD_ALIGN)
                        {
                            std::alloc::dealloc(self.decompressedPayload, layout);
                        }
                    }
                    self.decompressedPayload = null_mut();
                }
                drop(Box::from_raw(self.fileHeader));
                self.fileHeader = null_mut();
            }

            for stage in 0..8usize {
                ReplayClearStageFrameData(this, stage as i32);
            }

            if recordDataOwned && !self.replayData.is_null() {
                drop(Box::from_raw(self.replayData));
                self.replayData = null_mut();
            }

            for stage in 0..8usize {
                if !self.stageHeaders[stage].is_null() {
                    drop(Box::from_raw(self.stageHeaders[stage]));
                    self.stageHeaders[stage] = null_mut();
                }
            }

            if !self.updateChain.is_null() {
                ReplayCutChain(self.updateChain);
                self.updateChain = null_mut();
            }
            if !self.playbackChain.is_null() {
                ReplayCutChain(self.playbackChain);
                self.playbackChain = null_mut();
            }
            if !self.drawChain.is_null() {
                ReplayCutChain(self.drawChain);
                self.drawChain = null_mut();
            }

            if this == g_ReplayManager {
                g_ReplayManager = null_mut();
            }
        }
    }
}

unsafe fn replay_header_from_bytes(bytes: &[u8]) -> *mut ReplayFileHeader {
    let mut header = ReplayFileHeader::zeroed();
    let count = bytes.len().min(core::mem::size_of::<ReplayFileHeader>());
    copy_nonoverlapping(
        bytes.as_ptr(),
        &mut header as *mut ReplayFileHeader as *mut u8,
        count,
    );
    Box::into_raw(Box::new(header))
}

// ---------------------------------------------------------------------------
// Chain callbacks (ReplayManager.cpp 584-625)
// ---------------------------------------------------------------------------

// TH10_REPLAY_FUNCTION: 0x0042A3D0 ReplayProcessFrameCallback
pub unsafe fn ReplayProcessFrameCallback(manager: *mut ReplayManager) -> i32 {
    (*manager).ProcessFrame()
}

// TH10_REPLAY_FUNCTION: 0x0042A3E0 ReplayPlaybackFrameControlCallback
pub unsafe fn ReplayPlaybackFrameControlCallback(manager: *mut ReplayManager) -> i32 {
    let runtime = g_ReplayRuntime;
    if !runtime.is_null() {
        let mut result = 1;
        if ((*runtime).flags & 4u32) == 0
            && (*manager).mode == REPLAY_MANAGER_PLAYBACK
            && (g_FrontEndInput.current & 0x100u32) != 0
            && (*manager).frameCounter % 4 != 0
        {
            result = 6;
        }
        result
    } else {
        1
    }
}

// TH10_REPLAY_FUNCTION: 0x0042A430 ReplayDrawFpsCallback
pub unsafe fn ReplayDrawFpsCallback(manager: *mut ReplayManager) -> i32 {
    if !g_ReplayRuntime.is_null() && ((*g_ReplayRuntime).flags & 4) != 0 {
        return 1;
    }
    (*manager).DrawFps()
}

unsafe extern "C" fn replay_process_frame_chain_callback(arg: *mut c_void) -> i32 {
    ReplayProcessFrameCallback(arg as *mut ReplayManager)
}

unsafe extern "C" fn replay_playback_frame_control_chain_callback(
    arg: *mut c_void,
) -> i32 {
    ReplayPlaybackFrameControlCallback(arg as *mut ReplayManager)
}

unsafe extern "C" fn replay_draw_fps_chain_callback(arg: *mut c_void) -> i32 {
    ReplayDrawFpsCallback(arg as *mut ReplayManager)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::GameScoreState::g_GameScoreState;
    use crate::Platform::g_PlatformTestLock;
    use crate::Rng::g_RngView;

    #[test]
    fn replay_header_layout_matches_native() {
        assert_eq!(core::mem::size_of::<ReplayFileHeader>(), 0x24);
        assert_eq!(
            core::mem::offset_of!(ReplayFileHeader, userDataOffset),
            0x0c
        );
        assert_eq!(core::mem::offset_of!(ReplayFileHeader, gameVersion), 0x10);
        assert_eq!(
            core::mem::offset_of!(ReplayFileHeader, compressedPayloadSize),
            0x1c
        );
        assert_eq!(
            core::mem::offset_of!(ReplayFileHeader, decompressedPayloadSize),
            0x20
        );

        assert_eq!(core::mem::size_of::<ReplayDataHeader>(), 0x64);
        assert_eq!(
            core::mem::offset_of!(ReplayDataHeader, timestamp),
            0x0c
        );
        assert_eq!(
            core::mem::offset_of!(ReplayDataHeader, runtimeSnapshot),
            0x14
        );
        assert_eq!(core::mem::offset_of!(ReplayDataHeader, slowRate), 0x48);
        assert_eq!(core::mem::offset_of!(ReplayDataHeader, stageCount), 0x4c);
        assert_eq!(
            core::mem::offset_of!(ReplayDataHeader, completionState),
            0x5c
        );

        assert_eq!(core::mem::size_of::<ReplayStageRuntimePair>(), 0x08);
        assert_eq!(core::mem::size_of::<ReplayStageDataHeader>(), 0x1c4);
        assert_eq!(
            core::mem::offset_of!(ReplayStageDataHeader, recordCount),
            0x04
        );
        assert_eq!(
            core::mem::offset_of!(ReplayStageDataHeader, payloadSize),
            0x08
        );
        assert_eq!(
            core::mem::offset_of!(ReplayStageDataHeader, unknown00C),
            0x0c
        );
        assert_eq!(
            core::mem::offset_of!(ReplayStageDataHeader, runtimeSnapshot),
            0x2c
        );
        assert_eq!(
            core::mem::offset_of!(ReplayStageDataHeader, runtimePairs0),
            0x134
        );
        assert_eq!(
            core::mem::offset_of!(ReplayStageDataHeader, runtimePairs3),
            0x194
        );
        assert_eq!(
            core::mem::offset_of!(ReplayStageDataHeader, unknown1B4),
            0x1b4
        );
        assert_eq!(
            core::mem::offset_of!(ReplayStageDataHeader, unknown1B8),
            0x1b8
        );
        assert_eq!(
            core::mem::offset_of!(ReplayStageDataHeader, unknown1BC),
            0x1bc
        );
        assert_eq!(core::mem::size_of::<ReplayRecData>(), 0x06);
    }

    #[test]
    fn stage_header_bitfield_accessors() {
        let mut header = ReplayStageDataHeader::zeroed();
        assert_eq!(header.unknownFlag1C0(), 0);
        assert_eq!(header.unknownFlags1C0(), 0);
        header.set_unknownFlag1C0(1);
        assert_eq!(header.unknown1C0, 1);
        header.set_unknownFlags1C0(0x7fff_ffff);
        assert_eq!(header.unknown1C0, 0xffff_ffff);
        assert_eq!(header.unknownFlag1C0(), 1);
        assert_eq!(header.unknownFlags1C0(), 0x7fff_ffff);
        header.set_unknownFlag1C0(0);
        assert_eq!(header.unknown1C0, 0xffff_fffe);
        header.set_unknownFlags1C0(0x2a);
        assert_eq!(header.unknownFlags1C0(), 0x2a);
    }

    #[test]
    fn replay_local_types_layout() {
        assert_eq!(core::mem::size_of::<ReplayUserDataHeader>(), 0x0c);
        assert_eq!(core::mem::size_of::<ReplayInputSource>(), 0x04);
        assert_eq!(core::mem::size_of::<ReplayInputPair>(), 0x04);
        assert_eq!(core::mem::size_of::<ReplayFpsSource>(), 0x38);
        assert_eq!(core::mem::size_of::<ReplayRuntimeState>(), 0x5c);
        assert_eq!(
            core::mem::offset_of!(ReplayRuntimeState, replaySnapshot),
            0x24
        );
        assert_eq!(core::mem::offset_of!(ReplayRuntimeState, flags), 0x58);
        assert_eq!(
            core::mem::offset_of!(ReplayFpsSource, currentFps),
            0x34
        );
    }

    #[test]
    fn replay_constructors_and_names() {
        let header = ReplayFileHeader::new();
        assert_eq!(header.magic, 0x72303174);
        assert_eq!(header.version, 5);
        assert_eq!(header.gameVersion, 0x100);
        assert_eq!(header.compressedPayloadSize, 0);
        let data = ReplayDataHeader::new();
        assert_eq!(data.stageCount, 0);
        assert_eq!(data.replayName, [0u8; 9]);
        assert_eq!(replay_cstr(g_ReplayCharacterNames[0]), b"RemiuA ");
        assert_eq!(replay_cstr(g_ReplayCharacterNames[5]), b"MarisaC");
        assert_eq!(replay_cstr(g_ReplayDifficultyNames[0]), b"Easy   ");
        assert_eq!(replay_cstr(g_ReplayDifficultyNames[4]), b"Extra  ");
        assert_eq!(replay_cstr(g_ReplayUserInfoText).len(), 33);
        assert_eq!(replay_cstr(g_ReplayUserCommentText).len(), 18);
    }

    #[test]
    fn replay_localtime_components() {
        // 2000-01-01 00:00:00 UTC -> tm fields (year-1900, month 0, day 1).
        let t = replay_localtime(946684800);
        assert_eq!(t.tm_year, 100);
        assert_eq!(t.tm_mon, 0);
        assert_eq!(t.tm_mday, 1);
        assert_eq!(t.tm_hour, 0);
        assert_eq!(t.tm_min, 0);
        let t = replay_localtime(0);
        assert_eq!(t.tm_year, 70);
        assert_eq!(t.tm_mon, 0);
        assert_eq!(t.tm_mday, 1);
    }

    #[test]
    fn control_playback_frames_conditions() {
        let _guard = g_PlatformTestLock
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        unsafe {
            let prev_runtime = g_ReplayRuntime;
            let prev_current = g_FrontEndInput.current;
            let mut runtime = ReplayRuntimeState {
                unknown000: [0; 0x24],
                replaySnapshot: [0; 0x34],
                flags: 0,
            };
            g_ReplayRuntime = &mut runtime;

            let mut manager = ReplayManager::zeroed();
            manager.mode = REPLAY_MANAGER_PLAYBACK;
            manager.frameCounter = 1;
            g_FrontEndInput.current = 0x100;
            assert_eq!(manager.ControlPlaybackFrames(), 6);
            assert_eq!(ReplayPlaybackFrameControlCallback(&mut manager), 6);

            manager.frameCounter = 4;
            assert_eq!(manager.ControlPlaybackFrames(), 1);
            assert_eq!(ReplayPlaybackFrameControlCallback(&mut manager), 1);

            manager.frameCounter = 1;
            runtime.flags = 4;
            assert_eq!(ReplayPlaybackFrameControlCallback(&mut manager), 1);

            g_FrontEndInput.current = 0;
            assert_eq!(manager.ControlPlaybackFrames(), 1);

            // ReplayDrawFpsCallback short-circuits when flags&4 is set.
            assert_eq!(ReplayDrawFpsCallback(&mut manager), 1);
            runtime.flags = 0;
            manager.mode = REPLAY_MANAGER_RECORD;
            assert_eq!(ReplayDrawFpsCallback(&mut manager), 1);

            g_ReplayRuntime = prev_runtime;
            g_FrontEndInput.current = prev_current;
        }
    }

    #[test]
    fn save_and_load_replay_roundtrip() {
        let _guard = g_PlatformTestLock
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        unsafe {
            let prev_chain = g_Chain;
            let prev_timing = g_ReplayTimingSource;
            let prev_rt = g_ReplayRuntime;
            let prev_selected = g_GameScoreState.selectedStage;
            let prev_score = g_GameScoreState.score;
            let prev_power = g_GameScoreState.power;
            let prev_faith = g_GameScoreState.faith;
            let prev_rank = g_GameScoreState.rank;
            let prev_timer = g_GameScoreState.timer.current;
            let prev_group_a = g_GameScoreState.history.statisticsGroupA;
            let prev_group_b = g_GameScoreState.history.statisticsGroupB;
            let prev_difficulty = g_GameScoreState.history.selection.difficulty;
            let prev_unknown030 = g_GameScoreState.history.selection.unknown030;
            let prev_unknown44 = g_GameScoreState.unknown44;
            let prev_seed = g_RngView.seed;
            let prev_saved_seed = g_RngView.savedSeed;
            let prev_gen = g_RngView.generationCount;
            let prev_new_session = g_MainSupervisorView.newGameSession;
            let prev_game = g_GameManager;
            let prev_runtime_flags = g_GameStartupState.runtimeFlags;
            let prev_g_replay = g_ReplayManager;

            let mut chain = Box::new(Chain::new());
            let chain_ptr: *mut Chain = &mut *chain;
            g_Chain = chain_ptr;
            let mut timing = crate::ReplayTimingSource::ReplayTimingSource {
                unknown000: [0; 0x24],
                lagNumerator: 0.0,
                lagDenominator: 1.0,
            };
            g_ReplayTimingSource = &mut timing;
            g_ReplayRuntime = null_mut();
            g_GameManager = null_mut();
            g_MainSupervisorView.newGameSession = 1;
            g_GameStartupState.runtimeFlags = 0;

            g_GameScoreState.selectedStage = 0;
            g_GameScoreState.score = 12345;
            g_GameScoreState.power = 77;
            g_GameScoreState.faith = 5000;
            g_GameScoreState.rank = 3;
            g_GameScoreState.timer.current = 111;
            g_GameScoreState.history.statisticsGroupA = 1;
            g_GameScoreState.history.statisticsGroupB = 1;
            g_GameScoreState.history.selection.difficulty = 2;
            g_GameScoreState.history.selection.unknown030 = 0x0102_0304i32.to_ne_bytes();
            g_GameScoreState.unknown44 = [0u8; 0x14];
            let unknown44 = addr_of_mut!(g_GameScoreState.unknown44) as *mut u8;
            write_unaligned(unknown44.add(12) as *mut i32, 999);
            g_RngView.seed = 0x1357;
            g_RngView.generationCount = 9;

            let manager = ReplayManager::Create(REPLAY_MANAGER_RECORD, "");
            assert!(!manager.is_null());
            assert_eq!(g_ReplayManager, manager);
            assert_eq!((*manager).mode, REPLAY_MANAGER_RECORD);
            assert!(!(*manager).fileHeader.is_null());
            assert!(!(*manager).replayData.is_null());
            assert!(!(*manager).stageHeaders[0].is_null());
            assert!(!(*manager).currentFrameLink.is_null());
            assert_eq!(g_RngView.generationCount, 0);
            assert_eq!(
                (*((*manager).replayData)).character,
                1
            );
            assert_eq!(
                (*((*manager).replayData)).difficulty,
                2
            );
            assert_eq!((*((*manager).replayData)).unknown060, 999);
            assert_eq!((*(*manager).stageHeaders[0]).unknown1B4, 999);
            assert_eq!(
                (*((*manager).updateChain)).unknownFlag1(),
                false
            );

            (*((*manager).replayData)).timestamp = 946684800;
            (*((*manager).replayData)).completionState = 0;
            let saveResult = (*manager).SaveReplay("th10test.rpy", "TEST");
            assert_eq!(saveResult, 0);

            // Saved VFS file has the file header + user data blocks.
            let saved = Platform::vfs_read_file("replay/th10test.rpy")
                .expect("replay file was not saved to VFS");
            let savedHeader =
                core::ptr::read_unaligned(saved.as_ptr() as *const ReplayFileHeader);
            assert_eq!(savedHeader.magic, 0x72303174);
            assert_eq!(savedHeader.version, 5);
            assert!(savedHeader.compressedPayloadSize > 0);
            assert!(savedHeader.decompressedPayloadSize > 0);
            assert_eq!(
                savedHeader.userDataOffset,
                savedHeader.compressedPayloadSize + 0x24
            );
            let userOffset = savedHeader.userDataOffset as usize;
            assert_eq!(
                u32::from_ne_bytes(saved[userOffset..userOffset + 4].try_into().unwrap()),
                REPLAY_USER_DATA_MAGIC
            );
            assert_eq!(saved[userOffset + 8], 0);
            // First user-data text byte is Shift-JIS 0x93 (info text).
            assert_eq!(saved[userOffset + 12], 0x93);

            ReplayManager::Destroy(manager);
            assert!(g_ReplayManager.is_null());

            // Load it back via the disk branch (runtimeFlags & 0x20 == 0).
            let loaded = ReplayManager::Load("th10test.rpy");
            assert!(!loaded.is_null());
            assert_eq!((*loaded).mode, REPLAY_MANAGER_LOAD_ONLY);
            assert!(!(*loaded).replayData.is_null());
            assert_eq!((*((*loaded).replayData)).score, 12345);
            assert_eq!((*((*loaded).replayData)).stageCount, 1);
            assert_eq!((*((*loaded).replayData)).character, 1);
            assert_eq!((*((*loaded).replayData)).shotType, 1);
            assert_eq!((*((*loaded).replayData)).difficulty, 2);
            let loadedName: &[u8] = unsafe { &(*((*loaded).replayData)).replayName };
            assert_eq!(&loadedName[..8], b"TEST    ");
            assert!(!(*loaded).stageStates[0].header.is_null());
            assert_eq!(
                (*(*loaded).stageStates[0].header).stageIndex,
                0
            );
            assert_eq!(
                (*(*loaded).stageStates[0].header).unknown00C,
                12345
            );
            assert_eq!(
                (*(*loaded).stageStates[0].header).unknown002,
                0x1357
            );
            ReplayManager::Destroy(loaded);

            Platform::vfs_remove_file("replay/th10test.rpy");

            // Corrupt magic is rejected (Load returns NULL).
            Platform::vfs_put_file("replay/bad.rpy", &[0u8; 0x40]);
            let bad = ReplayManager::Load("bad.rpy");
            assert!(bad.is_null());
            Platform::vfs_remove_file("replay/bad.rpy");

            // Restore globals.
            g_Chain = prev_chain;
            g_ReplayTimingSource = prev_timing;
            g_ReplayRuntime = prev_rt;
            g_GameScoreState.selectedStage = prev_selected;
            g_GameScoreState.score = prev_score;
            g_GameScoreState.power = prev_power;
            g_GameScoreState.faith = prev_faith;
            g_GameScoreState.rank = prev_rank;
            g_GameScoreState.timer.current = prev_timer;
            g_GameScoreState.history.statisticsGroupA = prev_group_a;
            g_GameScoreState.history.statisticsGroupB = prev_group_b;
            g_GameScoreState.history.selection.difficulty = prev_difficulty;
            g_GameScoreState.history.selection.unknown030 = prev_unknown030;
            g_GameScoreState.unknown44 = prev_unknown44;
            g_RngView.seed = prev_seed;
            g_RngView.savedSeed = prev_saved_seed;
            g_RngView.generationCount = prev_gen;
            g_MainSupervisorView.newGameSession = prev_new_session;
            g_GameManager = prev_game;
            g_GameStartupState.runtimeFlags = prev_runtime_flags;
            g_ReplayManager = prev_g_replay;
        }
    }

    #[cfg(target_pointer_width = "32")]
    #[test]
    fn replay_pointer_structs_layout_32() {
        assert_eq!(core::mem::size_of::<ReplayListNode>(), 0x0c);

        assert_eq!(core::mem::size_of::<ReplayFrameData>(), 0x6284);
        assert_eq!(
            core::mem::offset_of!(ReplayFrameData, recordEnd),
            0x5460
        );
        assert_eq!(
            core::mem::offset_of!(ReplayFrameData, fpsSamples),
            0x5464
        );
        assert_eq!(core::mem::offset_of!(ReplayFrameData, fpsEnd), 0x6274);
        assert_eq!(core::mem::offset_of!(ReplayFrameData, link), 0x6278);

        assert_eq!(core::mem::size_of::<ReplayStageState>(), 0x24);
        assert_eq!(core::mem::offset_of!(ReplayStageState, header), 0x10);
        assert_eq!(
            core::mem::offset_of!(ReplayStageState, recordIndex),
            0x14
        );
        assert_eq!(core::mem::offset_of!(ReplayStageState, link), 0x18);

        assert_eq!(core::mem::size_of::<ReplayManager>(), 0x2d4);
        assert_eq!(core::mem::offset_of!(ReplayManager, mode), 0x10);
        assert_eq!(core::mem::offset_of!(ReplayManager, fileHeader), 0x14);
        assert_eq!(core::mem::offset_of!(ReplayManager, replayData), 0x18);
        assert_eq!(core::mem::offset_of!(ReplayManager, stageHeaders), 0x1c);
        assert_eq!(
            core::mem::offset_of!(ReplayManager, stageFrameLists),
            0x3c
        );
        assert_eq!(
            core::mem::offset_of!(ReplayManager, currentFrameLink),
            0x9c
        );
        assert_eq!(core::mem::offset_of!(ReplayManager, stageStates), 0xa0);
        assert_eq!(
            core::mem::offset_of!(ReplayManager, decompressedPayload),
            0x1c0
        );
        assert_eq!(core::mem::offset_of!(ReplayManager, replayFps), 0x1c4);
        assert_eq!(core::mem::offset_of!(ReplayManager, frameCounter), 0x1c8);
        assert_eq!(
            core::mem::offset_of!(ReplayManager, playbackChain),
            0x1cc
        );
        assert_eq!(core::mem::offset_of!(ReplayManager, activeStage), 0x1d0);
        assert_eq!(core::mem::offset_of!(ReplayManager, replayPath), 0x1d4);
    }
}
