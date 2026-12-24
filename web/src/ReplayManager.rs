// Port of ReplayManager.hpp (types/structures only).
//
// Methods declared in ReplayManager.hpp and defined in ReplayManager.cpp
// (ReplayManager::Initialize/LoadReplay/SaveReplay/Create/Load/Destroy,
// BeginStage, ProcessFrame, DrawFps, ControlPlaybackFrames) are intentionally
// NOT ported in this batch. ReplayDataHeader/ReplayStageDataHeader/
// ReplayFrameData/ReplayStageState constructors declared in the header live in
// ReplayManager.cpp / ReplayStageRestore.cpp and are represented here only by
// the `zeroed()` test/allocation helper, not by the real constructor bodies.

use core::ffi::c_void;
use core::ptr::null_mut;

use crate::ReplayChain::ReplayChainElement;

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

impl ReplayManager {
    // Zeroed placeholder for tests/allocation; the real constructor body lives
    // in ReplayManager.cpp and is not part of this header batch.
    pub fn zeroed() -> Self {
        unsafe { core::mem::zeroed() }
    }
}

// Original global pointer (ReplayManager.hpp extern; canonical owner).
// MainLifecycle.rs and Gui.rs re-export this static.
pub static mut g_ReplayManager: *mut ReplayManager = null_mut();

#[cfg(test)]
mod tests {
    use super::*;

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
