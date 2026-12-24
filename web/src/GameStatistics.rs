// Port of GameStatistics.hpp + GameStatistics.cpp.
//
// The canonical storage types (`GameStatisticsOwner`, `GameStatisticsRecord`,
// `GameStatisticsTail`, `GameStatisticsSpellHistoryEntryView`,
// `GameStatisticsRankScoreSlot`, `g_GameStatisticsRows`) already live in
// Gui.rs because GUI modules need them. This module re-exports those types and
// adds the self-initialization helpers/target data from GameStatistics.hpp:
//   - GameStatisticsFileHeader
//   - GameStatisticsTailPayloadView
//   - GameStatisticsRecord::StageInitialScore / StageStartupValue
//   - GameStatisticsOwner destructor (Drop)
//   - GameFinalizeStatistics42B1E0 (target 0x42B1E0..0x42B413)
//   - ReleaseGameStatistics (target 0x42AF90..0x42AFDB)
//
// GameStatisticsLoad.cpp lives in GameStatisticsLoad.rs; the record defaults in
// GameStatisticsRecordDefaults.rs and the rank-kind table/counter in
// GameStatisticsRankCount.rs.

use core::ffi::c_void;
use core::ptr::{self, null_mut};
use std::alloc::{alloc_zeroed, dealloc, Layout};

pub use crate::Gui::{
    g_GameStatisticsRows, GameStatisticsOwner, GameStatisticsRankScoreSlot,
    GameStatisticsRecord, GameStatisticsSpellHistoryEntryView, GameStatisticsTail,
};

#[repr(C)]
pub struct GameStatisticsFileHeader {
    pub magic: u32, // 0x30314854 (TH10) in the retail header.
    pub fileSize: u32,
    pub formatVersion: u16,
    pub unknown00A: u16,
    pub unknown0C: u32,
    pub compressedSize: i32,
    pub uncompressedSize: i32,
}

// Typed overlay of the 0x440-byte tail payload (GameStatistics.hpp union
// member parsedPayload). Gui.rs keeps the canonical byte array.
#[repr(C)]
pub struct GameStatisticsTailPayloadView {
    pub unknown008: [u8; 4],
    pub initialText0C: [u8; 0x3a],
    pub randomWords046: [u16; 512],
    pub unknown446: [u8; 2],
}

// ---------------------------------------------------------------------------
// Allocation registry
//
// GameStatisticsOwner::header is typed *mut c_void in Gui.rs and both header
// and loadedPayload are freed by the C++ destructor through free(). On Rust we
// allocate both through std::alloc and remember the exact layout size for the
// paired deallocation in Drop.
// ---------------------------------------------------------------------------

static mut g_GameStatisticsAllocations: Vec<(usize, usize)> = Vec::new();

pub(crate) unsafe fn GameStatisticsAlloc(size: usize) -> *mut u8 {
    if size == 0 {
        return null_mut();
    }
    let layout = match Layout::from_size_align(size, 8) {
        Ok(layout) => layout,
        Err(_) => return null_mut(),
    };
    let ptr = alloc_zeroed(layout);
    if ptr.is_null() {
        return null_mut();
    }
    g_GameStatisticsAllocations.push((ptr as usize, size));
    ptr
}

pub(crate) unsafe fn GameStatisticsFree(ptr: *mut u8) {
    if ptr.is_null() {
        return;
    }
    let key = ptr as usize;
    let mut found: Option<usize> = None;
    for i in 0..g_GameStatisticsAllocations.len() {
        if g_GameStatisticsAllocations[i].0 == key {
            found = Some(i);
            break;
        }
    }
    if let Some(index) = found {
        let (_, size) = g_GameStatisticsAllocations.remove(index);
        if let Ok(layout) = Layout::from_size_align(size, 8) {
            dealloc(ptr, layout);
        }
    }
}

// ---------------------------------------------------------------------------
// GameStatisticsRecord accessors declared in GameStatistics.hpp
// ---------------------------------------------------------------------------

impl GameStatisticsRecord {
    pub fn StageInitialScore(&self, stage: i32) -> i32 {
        unsafe {
            let base = self as *const GameStatisticsRecord as *const u8;
            ptr::read_unaligned(
                base.add((stage as usize).wrapping_mul(0xf0).wrapping_add(0x10))
                    as *const i32,
            )
        }
    }

    pub fn StageStartupValue(&self, stage: i32) -> i8 {
        unsafe {
            let base = self as *const GameStatisticsRecord as *const u8;
            *base.add((stage as usize).wrapping_mul(0xf0).wrapping_add(0x15)) as i8
        }
    }
}

// ---------------------------------------------------------------------------
// GameStatistics.cpp bodies
// ---------------------------------------------------------------------------

impl Drop for GameStatisticsOwner {
    // Target 0x42AEF0..0x42AF1C owns both loaded buffers.
    fn drop(&mut self) {
        unsafe {
            if !self.header.is_null() {
                GameStatisticsFree(self.header as *mut u8);
                self.header = null_mut();
            }
            if !self.loadedPayload.is_null() {
                GameStatisticsFree(self.loadedPayload);
                self.loadedPayload = null_mut();
            }
        }
    }
}

// Target 0x42B1E0..0x42B413, complete 564-byte owner.
pub unsafe fn GameFinalizeStatistics42B1E0(statistics: *mut GameStatisticsOwner) -> i32 {
    if (*statistics).header.is_null() {
        return -1;
    }
    let header = (*statistics).header as *mut GameStatisticsFileHeader;
    let mut scratch: Vec<u8> = vec![0u8; 0x200000];
    ptr::copy_nonoverlapping(header as *const u8, scratch.as_mut_ptr(), 0x18);
    let mut appendOffset: u32 = 0x18;

    let recordsBase = (*statistics).records.as_mut_ptr() as *mut u8;
    for i in 0..7u32 {
        let recordPtr = recordsBase
            .wrapping_add((i as usize).wrapping_mul(core::mem::size_of::<GameStatisticsRecord>()));
        let magic = ptr::read_unaligned(recordPtr as *const u16);
        if magic == 0x5243 {
            ptr::write_unaligned(recordPtr.add(0x0c) as *mut u32, i);
            let mut checksum: u32 = 0;
            let payload = recordPtr.add(8);
            for j in 0..0x4374usize {
                checksum = checksum.wrapping_add(*payload.add(j) as u32);
            }
            ptr::write_unaligned(recordPtr.add(4) as *mut u32, checksum);
            ptr::copy_nonoverlapping(
                recordPtr,
                scratch.as_mut_ptr().wrapping_add(appendOffset as usize),
                core::mem::size_of::<GameStatisticsRecord>(),
            );
            appendOffset = appendOffset
                .wrapping_add(core::mem::size_of::<GameStatisticsRecord>() as u32);
        }
    }

    let tailBase = core::ptr::addr_of_mut!((*statistics).tail) as *mut u8;
    let mut tailCursor = tailBase.add(8 + 2);
    let mut checksum: u32 = 0;
    let mut remaining: u32 = 0x110;
    loop {
        checksum = checksum
            .wrapping_add(*tailCursor.offset(-1) as u32)
            .wrapping_add(*tailCursor.offset(-2) as u32)
            .wrapping_add(*tailCursor.offset(1) as u32)
            .wrapping_add(*tailCursor.offset(0) as u32);
        tailCursor = tailCursor.add(4);
        remaining -= 1;
        if remaining == 0 {
            break;
        }
    }
    (*statistics).tail.checksum = checksum;
    ptr::copy_nonoverlapping(
        tailBase,
        scratch.as_mut_ptr().wrapping_add(appendOffset as usize),
        0x448,
    );

    (*header).uncompressedSize = appendOffset.wrapping_add(0x430) as i32;
    let uncompressedSize = (*header).uncompressedSize;
    let inputStart = 0x18usize;
    let inputEnd = inputStart.wrapping_add(uncompressedSize as usize);
    let mut compressedSize: i32 = 0;
    let compressed = crate::Lzss::CompressData(
        &scratch[inputStart..inputEnd],
        uncompressedSize,
        &mut compressedSize,
    );
    let mut compressed = match compressed {
        Some(buffer) => buffer,
        None => return -1,
    };
    (*header).compressedSize = compressedSize;
    (*header).fileSize = (compressedSize as u32).wrapping_add(0x18);
    crate::FileSystem::Encrypt(
        &mut compressed[..],
        compressedSize,
        0xac,
        0x35,
        0x10,
        compressedSize,
    );

    if crate::FileSystem::OpenWriteFile("scoreth10.dat") != 0 {
        return -1;
    }
    let headerBytes = core::slice::from_raw_parts(header as *const u8, 0x18);
    crate::FileSystem::WriteToOpenFile(headerBytes, 0x18);
    crate::FileSystem::WriteToOpenFile(&compressed[..], compressedSize as u32);
    crate::FileSystem::CloseWriteFile();
    0
}

// Target 0x42AF90..0x42AFDB clears the global after deleting the nullable owner.
pub unsafe fn ReleaseGameStatistics() {
    let rows = crate::Gui::g_GameStatisticsRows;
    if !rows.is_null() {
        drop(Box::from_raw(rows));
    }
    crate::Gui::g_GameStatisticsRows = null_mut();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn header_and_tail_payload_layout() {
        assert_eq!(core::mem::size_of::<GameStatisticsFileHeader>(), 0x18);
        assert_eq!(
            core::mem::offset_of!(GameStatisticsFileHeader, formatVersion),
            0x08
        );
        assert_eq!(
            core::mem::offset_of!(GameStatisticsFileHeader, compressedSize),
            0x10
        );
        assert_eq!(core::mem::size_of::<GameStatisticsTailPayloadView>(), 0x440);
        assert_eq!(
            core::mem::offset_of!(GameStatisticsTailPayloadView, initialText0C),
            0x04
        );
        assert_eq!(
            core::mem::offset_of!(GameStatisticsTailPayloadView, randomWords046),
            0x3e
        );
        assert_eq!(core::mem::size_of::<GameStatisticsRecord>(), 0x437c);
        assert_eq!(core::mem::size_of::<GameStatisticsTail>(), 0x448);
    }

    #[test]
    fn rank_score_slot_layout() {
        assert_eq!(core::mem::size_of::<GameStatisticsRankScoreSlot>(), 0x18);
        assert_eq!(core::mem::size_of::<GameStatisticsSpellHistoryEntryView>(), 0x90);
    }
}
