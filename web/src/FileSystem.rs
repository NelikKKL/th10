// Port of FileSystem.hpp + FileSystem.cpp (plus ReplayFile namespace and
// ArchiveOrDiskPathView selection methods are kept in ArchiveOrDiskPath.rs).

use crate::PbgArchive::{g_MainPbgArchive, g_PbgArchiveCount, g_PbgArchives};
use crate::PbgFile::g_PbgFileOpenModes;
use crate::Platform;
use crate::Platform::{
    CRITICAL_SECTION, CREATE_ALWAYS, DWORD, FILE_ATTRIBUTE_NORMAL, FILE_BEGIN, FILE_CURRENT,
    FILE_END, FILE_FLAG_SEQUENTIAL_SCAN, FILE_SHARE_READ, GENERIC_READ, GENERIC_WRITE, HANDLE,
    INVALID_HANDLE_VALUE, OPEN_EXISTING,
};

pub static mut gReplayFileHandle: HANDLE = INVALID_HANDLE_VALUE;
pub static mut gReplayFileCriticalSection: CRITICAL_SECTION = CRITICAL_SECTION::new();
pub static mut gReplayFileOpenCount: u8 = 0;

pub mod ReplayFile {
    use super::*;

    pub fn Open(path: &str) -> i32 {
        unsafe {
            Platform::EnterCriticalSection(&mut gReplayFileCriticalSection);
            gReplayFileOpenCount = gReplayFileOpenCount.wrapping_add(1);
            gReplayFileHandle = Platform::CreateFileA(
                path,
                GENERIC_READ,
                FILE_SHARE_READ,
                0,
                OPEN_EXISTING,
                FILE_ATTRIBUTE_NORMAL | FILE_FLAG_SEQUENTIAL_SCAN,
                0,
            );
            if gReplayFileHandle == INVALID_HANDLE_VALUE {
                let errorMessage = Platform::FormatMessageA(Platform::GetLastError());
                Platform::platform_log(&errorMessage);
                Platform::LeaveCriticalSection(&mut gReplayFileCriticalSection);
                gReplayFileOpenCount = gReplayFileOpenCount.wrapping_sub(1);
                return -1;
            }
        }
        0
    }

    pub fn Read(size: u32) -> Option<Vec<u8>> {
        unsafe {
            if gReplayFileHandle == INVALID_HANDLE_VALUE {
                return None;
            }

            let mut data = vec![0u8; size as usize];
            Platform::ReadFile(gReplayFileHandle, &mut data);
            Some(data)
        }
    }
}

pub fn OpenFile(path: &str, sizeOut: Option<&mut i32>, mode: i32) -> Option<Vec<u8>> {
    unsafe {
        Platform::EnterCriticalSection(&mut gReplayFileCriticalSection);
        gReplayFileOpenCount = gReplayFileOpenCount.wrapping_add(1);
    }

    let result: Option<Vec<u8>>;
    if mode == 0 {
        let tail = match path.rfind('\\') {
            Some(index) => &path[index + 1..],
            None => path,
        };
        let name = match tail.rfind('/') {
            Some(index) => &tail[index + 1..],
            None => path,
        };
        let size = unsafe {
            (*core::ptr::addr_of!(g_MainPbgArchive)).GetEntryDecompressedSize(name)
        };
        if let Some(out) = sizeOut {
            *out = size as i32;
        }
        if size == 0 {
            result = None;
        } else {
            let data = vec![0u8; size as usize];
            let read = unsafe {
                (*core::ptr::addr_of_mut!(g_MainPbgArchive))
                    .ReadDecompressEntry(name, Some(data))
            };
            result = read;
        }
    } else {
        let file = Platform::CreateFileA(
            path,
            GENERIC_READ,
            FILE_SHARE_READ,
            0,
            OPEN_EXISTING,
            FILE_ATTRIBUTE_NORMAL | FILE_FLAG_SEQUENTIAL_SCAN,
            0,
        );
        if file == INVALID_HANDLE_VALUE {
            result = None;
        } else {
            let mut size = Platform::GetFileSize(file);
            let mut data = vec![0u8; size as usize];
            size = Platform::ReadFile(file, &mut data);
            if let Some(out) = sizeOut {
                *out = size as i32;
            }
            Platform::CloseHandle(file);
            result = Some(data);
        }
    }

    unsafe {
        Platform::LeaveCriticalSection(&mut gReplayFileCriticalSection);
        gReplayFileOpenCount = gReplayFileOpenCount.wrapping_sub(1);
    }
    result
}

pub fn CheckIfFileAlreadyExists(path: &str) -> i32 {
    unsafe {
        Platform::EnterCriticalSection(&mut gReplayFileCriticalSection);
        gReplayFileOpenCount = gReplayFileOpenCount.wrapping_add(1);
    }
    let handle = Platform::CreateFileA(
        path,
        GENERIC_READ,
        FILE_SHARE_READ,
        0,
        OPEN_EXISTING,
        FILE_ATTRIBUTE_NORMAL | FILE_FLAG_SEQUENTIAL_SCAN,
        0,
    );
    let result;
    if handle != INVALID_HANDLE_VALUE {
        Platform::CloseHandle(handle);
        result = 1;
    } else {
        result = 0;
    }
    unsafe {
        Platform::LeaveCriticalSection(&mut gReplayFileCriticalSection);
        gReplayFileOpenCount = gReplayFileOpenCount.wrapping_sub(1);
    }
    result
}

pub fn WriteFile(path: &str, data: &[u8], size: u32) -> i32 {
    unsafe {
        Platform::EnterCriticalSection(&mut gReplayFileCriticalSection);
        gReplayFileOpenCount = gReplayFileOpenCount.wrapping_add(1);
    }
    let handle = Platform::CreateFileA(
        path,
        GENERIC_WRITE,
        FILE_SHARE_READ,
        0,
        CREATE_ALWAYS,
        FILE_ATTRIBUTE_NORMAL,
        0,
    );
    if handle == INVALID_HANDLE_VALUE {
        let errorMessage = Platform::FormatMessageA(Platform::GetLastError());
        Platform::platform_log(&errorMessage);
        unsafe {
            Platform::LeaveCriticalSection(&mut gReplayFileCriticalSection);
            gReplayFileOpenCount = gReplayFileOpenCount.wrapping_sub(1);
        }
        return -1;
    }
    let slice = &data[..(size as usize).min(data.len())];
    let bytesWritten = Platform::WriteFile(handle, slice);
    if (size as usize) != (bytesWritten as usize) {
        Platform::CloseHandle(handle);
        unsafe {
            Platform::LeaveCriticalSection(&mut gReplayFileCriticalSection);
            gReplayFileOpenCount = gReplayFileOpenCount.wrapping_sub(1);
        }
        return -2;
    }
    Platform::CloseHandle(handle);
    unsafe {
        Platform::LeaveCriticalSection(&mut gReplayFileCriticalSection);
        gReplayFileOpenCount = gReplayFileOpenCount.wrapping_sub(1);
    }
    0
}

pub fn LoadArchive(filename: &str) -> bool {
    let count = unsafe { g_PbgArchiveCount };
    if count >= 0 && (count as usize) < 20 {
        let loaded = unsafe {
            (*core::ptr::addr_of_mut!(g_PbgArchives[count as usize])).Load(filename)
        };
        if loaded {
            let nextArchiveCountBits = (count as u32).wrapping_add(1);
            unsafe {
                g_PbgArchiveCount = nextArchiveCountBits as i32;
            }
            return true;
        }
    }
    false
}

pub fn Decrypt(
    data: &mut [u8],
    size: i32,
    mut xorValue: u8,
    mut xorValueIncrement: u8,
    mut chunkSize: i32,
    mut maxBytes: i32,
) {
    if chunkSize == 0 {
        return;
    }
    let mut size = size;
    if size < 0 || size as usize > data.len() || maxBytes < 0 {
        return;
    }
    let remainder = size % chunkSize;
    let unencryptedBytes = if remainder < chunkSize / 4 {
        remainder
    } else {
        0
    };
    let copySize = if maxBytes > size { size } else { maxBytes };
    let mut temporary = data[..copySize as usize].to_vec();

    size -= (size & 1) + unencryptedBytes;
    let mut chunkStart: i64 = 0;
    let mut inputPos: usize = 0;
    while size > 0 && maxBytes > 0 {
        if size < chunkSize {
            chunkSize = size;
        }
        let end = chunkStart + chunkSize as i64;

        let mut output = end - 1;
        let mut i = (chunkSize + 1) / 2;
        while i > 0 {
            if output >= 0
                && (output as usize) < data.len()
                && inputPos < temporary.len()
            {
                data[output as usize] = temporary[inputPos] ^ xorValue;
            }
            output -= 2;
            xorValue = xorValue.wrapping_add(xorValueIncrement);
            inputPos += 1;
            i -= 1;
        }

        output = end - 2;
        i = chunkSize / 2;
        while i > 0 {
            if output >= 0
                && (output as usize) < data.len()
                && inputPos < temporary.len()
            {
                data[output as usize] = temporary[inputPos] ^ xorValue;
            }
            output -= 2;
            xorValue = xorValue.wrapping_add(xorValueIncrement);
            inputPos += 1;
            i -= 1;
        }

        chunkStart = end;
        size -= chunkSize;
        maxBytes -= chunkSize;
    }
}

pub fn Encrypt(
    data: &mut [u8],
    size: i32,
    mut xorValue: u8,
    mut xorValueIncrement: u8,
    mut chunkSize: i32,
    mut maxBytes: i32,
) {
    if chunkSize == 0 {
        return;
    }
    let mut size = size;
    if size < 0 || size as usize > data.len() || maxBytes < 0 {
        return;
    }
    let remainder = size % chunkSize;
    let unencryptedBytes = if remainder < chunkSize / 4 {
        remainder
    } else {
        0
    };
    let copySize = if maxBytes > size { size } else { maxBytes };
    let temporary = data[..copySize as usize].to_vec();

    size -= (size & 1) + unencryptedBytes;
    let mut inputCursor: i64 = 0;
    let mut outputPos: usize = 0;
    while size > 0 && maxBytes > 0 {
        if size < chunkSize {
            chunkSize = size;
        }
        let end = inputCursor + chunkSize as i64;

        let mut input = end - 1;
        let mut i = (chunkSize + 1) / 2;
        while i > 0 {
            let byte = if input >= 0 && (input as usize) < temporary.len() {
                temporary[input as usize]
            } else {
                0
            };
            if outputPos < data.len() {
                data[outputPos] = byte ^ xorValue;
            }
            outputPos += 1;
            input -= 2;
            xorValue = xorValue.wrapping_add(xorValueIncrement);
            i -= 1;
        }

        input = end - 2;
        i = chunkSize / 2;
        while i > 0 {
            let byte = if input >= 0 && (input as usize) < temporary.len() {
                temporary[input as usize]
            } else {
                0
            };
            if outputPos < data.len() {
                data[outputPos] = byte ^ xorValue;
            }
            outputPos += 1;
            input -= 2;
            xorValue = xorValue.wrapping_add(xorValueIncrement);
            i -= 1;
        }

        inputCursor = end;
        size -= chunkSize;
        maxBytes -= chunkSize;
    }
}

pub fn OpenWriteFile(path: &str) -> i32 {
    unsafe {
        Platform::EnterCriticalSection(&mut gReplayFileCriticalSection);
        gReplayFileOpenCount = gReplayFileOpenCount.wrapping_add(1);
        gReplayFileHandle = Platform::CreateFileA(
            path,
            GENERIC_WRITE,
            FILE_SHARE_READ,
            0,
            CREATE_ALWAYS,
            FILE_ATTRIBUTE_NORMAL,
            0,
        );
        if gReplayFileHandle == INVALID_HANDLE_VALUE {
            let errorMessage = Platform::FormatMessageA(Platform::GetLastError());
            Platform::platform_log(&errorMessage);
            Platform::LeaveCriticalSection(&mut gReplayFileCriticalSection);
            gReplayFileOpenCount = gReplayFileOpenCount.wrapping_sub(1);
            return -1;
        }
    }
    0
}

pub fn WriteToOpenFile(data: &[u8], size: u32) -> i32 {
    unsafe {
        if gReplayFileHandle == INVALID_HANDLE_VALUE {
            return -1;
        }
        let slice = &data[..(size as usize).min(data.len())];
        let bytesWritten = Platform::WriteFile(gReplayFileHandle, slice);
        if (size as usize) != (bytesWritten as usize) {
            Platform::CloseHandle(gReplayFileHandle);
            Platform::LeaveCriticalSection(&mut gReplayFileCriticalSection);
            gReplayFileOpenCount = gReplayFileOpenCount.wrapping_sub(1);
            return -2;
        }
    }
    0
}

pub fn CloseWriteFile() -> i32 {
    unsafe {
        if gReplayFileHandle != INVALID_HANDLE_VALUE {
            Platform::CloseHandle(gReplayFileHandle);
            Platform::LeaveCriticalSection(&mut gReplayFileCriticalSection);
            gReplayFileOpenCount = gReplayFileOpenCount.wrapping_sub(1);
        }
    }
    0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decrypt_encrypt_roundtrip() {
        let original: Vec<u8> = (0..64u32).map(|i| (i * 7 + 3) as u8).collect();
        let mut encrypted = original.clone();
        Encrypt(&mut encrypted, 64, 0x1b, 0x37, 16, 64);
        assert_ne!(encrypted, original);
        let mut decrypted = encrypted.clone();
        Decrypt(&mut decrypted, 64, 0x1b, 0x37, 16, 64);
        assert_eq!(decrypted, original);
    }
}
