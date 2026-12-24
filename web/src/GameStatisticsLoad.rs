// Port of GameStatisticsLoad.cpp.
//
// Bodies ported here:
//   - GameStatisticsOwner::GameStatisticsOwner (as new/construct_at)
//   - CreateStatistics42AF20
//   - GameStatisticsOwner::Load42B030 (target 0x42B030)
//   - InitializeStatisticsTail42ADD0 (target 0x42ADD0)

use core::mem::{size_of, MaybeUninit};
use core::ptr::{self, null_mut};

use crate::Decompress::DecompressData;
use crate::FileSystem;
use crate::GameStatistics::{
    g_GameStatisticsRows, GameStatisticsFileHeader, GameStatisticsOwner, GameStatisticsRecord,
    GameStatisticsTail,
};

impl GameStatisticsOwner {
    // GameStatisticsLoad.cpp: GameStatisticsOwner::GameStatisticsOwner
    pub unsafe fn construct_at(this: *mut GameStatisticsOwner) {
        ptr::write_bytes(this as *mut u8, 0, size_of::<GameStatisticsOwner>());
        let mut fileSize: i32 = 0;
        let data = FileSystem::OpenFile("scoreth10.dat", Some(&mut fileSize), 1);
        (*this).header = if let Some(ref bytes) = data {
            let size = bytes.len().max(0x18);
            let buffer = crate::GameStatistics::GameStatisticsAlloc(size);
            if !buffer.is_null() {
                ptr::copy_nonoverlapping(
                    bytes.as_ptr(),
                    buffer,
                    bytes.len().min(size),
                );
            }
            buffer as *mut core::ffi::c_void
        } else {
            null_mut()
        };
        InitializeStatisticsTail42ADD0(core::ptr::addr_of_mut!((*this).tail));
        for index in 0..7usize {
            let record = (*this).records.as_mut_ptr().add(index);
            crate::GameStatisticsRecordDefaults::InitializeGameStatisticsRecord(record);
        }
        (*this).Load42B030();
    }

    pub fn new() -> Self {
        unsafe {
            let mut owner: Self = MaybeUninit::<Self>::zeroed().assume_init();
            let ptr = &mut owner as *mut GameStatisticsOwner;
            GameStatisticsOwner::construct_at(ptr);
            owner
        }
    }

    // Target 0x42B030.
    pub unsafe fn Load42B030(&mut self) -> i32 {
        let this = self as *mut GameStatisticsOwner;
        let header = (*this).header as *mut GameStatisticsFileHeader;
        if !header.is_null() && (*header).magic == 0x30314854 && (*header).formatVersion == 3 {
            let compressedSize = (*header).compressedSize;
            if compressedSize > 0 {
                let dataPtr = (header as *mut u8).add(0x18);
                let dataSlice =
                    core::slice::from_raw_parts_mut(dataPtr, compressedSize as usize);
                FileSystem::Decrypt(
                    dataSlice,
                    compressedSize,
                    0xac,
                    0x35,
                    0x10,
                    compressedSize,
                );
            }
            let inputPtr = (header as *mut u8).add(0x18);
            let allocSize = ((*header).uncompressedSize as u32) << 2;
            let payload = crate::GameStatistics::GameStatisticsAlloc(allocSize as usize);
            (*this).loadedPayload = payload;
            let inputSlice = if compressedSize > 0 {
                core::slice::from_raw_parts(inputPtr, compressedSize as usize)
            } else {
                &[][..]
            };
            if let Some(decompressed) = DecompressData(
                inputSlice,
                compressedSize,
                None,
                (*header).uncompressedSize,
            ) {
                if !payload.is_null() {
                    let copyLen = decompressed.len().min(allocSize as usize);
                    ptr::copy_nonoverlapping(
                        decompressed.as_ptr(),
                        payload,
                        copyLen,
                    );
                }
            }

            let mut remaining: i32 = (*header).uncompressedSize;
            let mut cursor = payload;
            let recordsBase = (*this).records.as_mut_ptr() as *mut u8;
            while remaining > 0 {
                if cursor.is_null() {
                    return GameStatisticsLoadFallback(this);
                }
                let magic = ptr::read_unaligned(cursor as *const u16);
                let unknown02 = ptr::read_unaligned(cursor.add(2) as *const u16);
                let unknown08 = ptr::read_unaligned(cursor.add(8) as *const u32);
                if magic == 0x5243 {
                    if unknown02 == 0 {
                        let mut checksum: u32 = 0;
                        for i in 0..0x4374usize {
                            checksum =
                                checksum.wrapping_add(*cursor.add(8 + i) as u32);
                        }
                        let recordChecksum =
                            ptr::read_unaligned(cursor.add(4) as *const u32);
                        if checksum == recordChecksum && unknown08 == 0x437c {
                            let recordIndex =
                                ptr::read_unaligned(cursor.add(0x0c) as *const u32);
                            let dst = recordsBase.wrapping_add(
                                (recordIndex as usize).wrapping_mul(size_of::<GameStatisticsRecord>()),
                            );
                            ptr::copy_nonoverlapping(cursor, dst, 0x437c);
                        }
                    }
                } else if magic == 0x5453 {
                    if unknown02 == 0 {
                        let mut checksum: u32 = 0;
                        for i in 0..0x440usize {
                            checksum =
                                checksum.wrapping_add(*cursor.add(8 + i) as u32);
                        }
                        let recordChecksum =
                            ptr::read_unaligned(cursor.add(4) as *const u32);
                        if checksum == recordChecksum && unknown08 == 0x448 {
                            ptr::copy_nonoverlapping(
                                cursor,
                                core::ptr::addr_of_mut!((*this).tail) as *mut u8,
                                0x448,
                            );
                        }
                    }
                } else {
                    return GameStatisticsLoadFallback(this);
                }
                let remainingBits = (remaining as u32).wrapping_sub(unknown08);
                remaining = remainingBits as i32;
                if remaining < 0 {
                    return GameStatisticsLoadFallback(this);
                }
                cursor = cursor.wrapping_add(unknown08 as usize);
            }
            return 0;
        }
        GameStatisticsLoadFallback(this)
    }
}

unsafe fn GameStatisticsLoadFallback(this: *mut GameStatisticsOwner) -> i32 {
    if !(*this).header.is_null() {
        crate::GameStatistics::GameStatisticsFree((*this).header as *mut u8);
        (*this).header = null_mut();
    }
    let buffer = crate::GameStatistics::GameStatisticsAlloc(0x18);
    (*this).header = buffer as *mut core::ffi::c_void;
    let header = buffer as *mut GameStatisticsFileHeader;
    if !header.is_null() {
        (*header).magic = 0x30314854;
        (*header).formatVersion = 3;
        (*header).unknown0C = 0x100;
    }
    0
}

// GameStatisticsLoad.cpp: CreateStatistics42AF20
pub unsafe fn CreateStatistics42AF20() -> *mut GameStatisticsOwner {
    let ptr = Box::into_raw(Box::<GameStatisticsOwner>::new_uninit())
        as *mut GameStatisticsOwner;
    GameStatisticsOwner::construct_at(ptr);
    g_GameStatisticsRows = ptr;
    ptr
}

// GameStatisticsLoad.cpp: InitializeStatisticsTail42ADD0
pub unsafe fn InitializeStatisticsTail42ADD0(tail: *mut GameStatisticsTail) {
    ptr::write_bytes(tail as *mut u8, 0, size_of::<GameStatisticsTail>());
    let bytes = tail as *mut u8;
    (*tail).magic = 0x5453;
    (*tail).unknown002 = 0;
    // The ST record length is a serialized four-byte word at +8.
    let serializedSize: u32 = size_of::<GameStatisticsTail>() as u32;
    ptr::write_unaligned(bytes.add(8) as *mut u32, serializedSize);
    // strcpy(parsedPayload.initialText0C, "        "): payload offset 4 => +0x0C.
    let text = b"        \0";
    ptr::copy_nonoverlapping(text.as_ptr(), bytes.add(0x0c), text.len());
    // randomWords046[512] starts at payload offset 0x3E => tail +0x46.
    let words = bytes.add(0x46) as *mut u16;
    for i in 0..512usize {
        let value = crate::Rng::g_RngView.GetRandomU16();
        ptr::write_unaligned(words.add(i), value);
    }
}
