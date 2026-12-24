// Port of PbgFile.hpp + PbgFile.cpp.
// CPbgFile is implemented on top of the Platform Win32-like VFS shims.

use crate::Platform;
use crate::Platform::{
    CREATE_ALWAYS, DWORD, FILE_ATTRIBUTE_NORMAL, FILE_BEGIN, FILE_CURRENT, FILE_END,
    FILE_FLAG_SEQUENTIAL_SCAN, FILE_SHARE_READ, GENERIC_READ, GENERIC_WRITE, HANDLE,
    INVALID_HANDLE_VALUE, OPEN_ALWAYS, OPEN_EXISTING,
};

pub trait IPbgFile {
    fn Open(&mut self, filename: &str, mode: &str) -> bool;
    fn Close(&mut self);
    fn Read(&mut self, data: &mut [u8]) -> DWORD;
    fn Write(&mut self, data: &[u8]) -> bool;
    fn Tell(&mut self) -> DWORD;
    fn GetSize(&mut self) -> DWORD;
    fn Seek(&mut self, offset: DWORD, seekFrom: DWORD) -> bool;
}

pub const g_PbgFileOpenModes: [&str; 3] = ["r", "w", "a"];
pub const g_PbgFileSeekModes: [i32; 3] = [0, 1, 2];

pub struct CPbgFile {
    pub m_hFile: HANDLE,
    pub m_DesiredAccess: DWORD,
}

impl CPbgFile {
    pub const fn new() -> Self {
        Self {
            m_hFile: INVALID_HANDLE_VALUE,
            m_DesiredAccess: 0,
        }
    }

    pub fn GetFullFilePath(buffer: &mut String, filename: &str) {
        if filename.contains(':') {
            *buffer = filename.to_string();
        } else {
            let mut module = Platform::GetModuleFileNameA(0);
            if let Some(pos) = module.rfind('\\') {
                module.truncate(pos + 1);
            } else {
                module.clear();
            }
            *buffer = format!("{}{}", module, filename);
        }
    }

    pub fn ReadWholeFile(&mut self, maxSize: DWORD) -> Option<Vec<u8>> {
        if self.m_DesiredAccess != GENERIC_READ {
            return None;
        }

        let dataLen = self.GetSize();
        if dataLen > maxSize {
            return None;
        }

        let mut data = vec![0u8; dataLen as usize];
        let oldLocation = self.Tell();
        if !self.Seek(oldLocation, FILE_BEGIN) {
            return None;
        }

        if self.Read(&mut data) == 0 {
            return None;
        }

        self.Seek(oldLocation, FILE_BEGIN);
        Some(data)
    }
}

impl IPbgFile for CPbgFile {
    fn Open(&mut self, filename: &str, mode: &str) -> bool {
        let mut creationDisposition: DWORD = 0;
        let mut goToEnd = false;
        let mut foundMode = false;

        self.Close();

        for curMode in mode.chars() {
            if curMode == 'r' {
                self.m_DesiredAccess = GENERIC_READ;
                creationDisposition = OPEN_EXISTING;
                foundMode = true;
                break;
            }
            if curMode == 'w' {
                Platform::DeleteFileA(filename);
                self.m_DesiredAccess = GENERIC_WRITE;
                creationDisposition = CREATE_ALWAYS;
                foundMode = true;
                break;
            }
            if curMode == 'a' {
                goToEnd = true;
                self.m_DesiredAccess = GENERIC_WRITE;
                creationDisposition = OPEN_ALWAYS;
                foundMode = true;
                break;
            }
        }

        if !foundMode {
            return false;
        }

        let mut filePathBuffer = String::new();
        Self::GetFullFilePath(&mut filePathBuffer, filename);
        self.m_hFile = Platform::CreateFileA(
            &filePathBuffer,
            self.m_DesiredAccess,
            FILE_SHARE_READ,
            0,
            creationDisposition,
            FILE_ATTRIBUTE_NORMAL | FILE_FLAG_SEQUENTIAL_SCAN,
            0,
        );
        if self.m_hFile == INVALID_HANDLE_VALUE {
            return false;
        }

        if goToEnd {
            Platform::SetFilePointer(self.m_hFile, 0, 0, FILE_END);
        }
        true
    }

    fn Close(&mut self) {
        if self.m_hFile != INVALID_HANDLE_VALUE {
            Platform::CloseHandle(self.m_hFile);
            self.m_hFile = INVALID_HANDLE_VALUE;
            self.m_DesiredAccess = 0;
        }
    }

    fn Read(&mut self, data: &mut [u8]) -> DWORD {
        if self.m_DesiredAccess != GENERIC_READ {
            return 0;
        }
        Platform::ReadFile(self.m_hFile, data)
    }

    fn Write(&mut self, data: &[u8]) -> bool {
        if self.m_DesiredAccess != GENERIC_WRITE {
            return false;
        }
        let numBytesWritten = Platform::WriteFile(self.m_hFile, data);
        if data.len() as DWORD == numBytesWritten {
            true
        } else {
            false
        }
    }

    fn Tell(&mut self) -> DWORD {
        if self.m_hFile == INVALID_HANDLE_VALUE {
            return 0;
        }
        Platform::SetFilePointer(self.m_hFile, 0, 0, FILE_CURRENT)
    }

    fn GetSize(&mut self) -> DWORD {
        if self.m_hFile == INVALID_HANDLE_VALUE {
            return 0;
        }
        Platform::GetFileSize(self.m_hFile)
    }

    fn Seek(&mut self, offset: DWORD, seekFrom: DWORD) -> bool {
        if self.m_hFile == INVALID_HANDLE_VALUE {
            return false;
        }
        Platform::SetFilePointer(self.m_hFile, offset as i32, 0, seekFrom);
        true
    }
}

impl Drop for CPbgFile {
    fn drop(&mut self) {
        self.Close();
    }
}
