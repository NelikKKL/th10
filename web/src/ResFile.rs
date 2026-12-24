// Port of ResFile.hpp + ResFile.cpp.

use crate::ArchiveOrDiskPath::ArchiveOrDiskPathView;
use crate::PbgFile::IPbgFile;
use crate::Platform;
use crate::Platform::{DWORD, FILE_BEGIN, FILE_CURRENT, FILE_END};

pub struct CMemoryPbgFile {
    pub m_Size: DWORD,
    pub m_Current: i64,
    pub m_Data: Option<Vec<u8>>,
}

impl CMemoryPbgFile {
    pub const fn new() -> Self {
        Self {
            m_Size: 0,
            m_Current: 0,
            m_Data: None,
        }
    }

    pub fn Contains(&self, offset: i64) -> bool {
        offset >= 0 && offset < self.m_Size as i64
    }
}

impl IPbgFile for CMemoryPbgFile {
    fn Open(&mut self, filename: &str, _mode: &str) -> bool {
        let path = ArchiveOrDiskPathView { path: filename };
        let data = path.Read(None);
        let size = path.GetSize();
        self.m_Data = data;
        self.m_Size = size;
        self.m_Current = 0;
        self.m_Data.is_some()
    }

    fn Close(&mut self) {
        self.m_Data = None;
        self.m_Size = 0;
        self.m_Current = 0;
    }

    fn Read(&mut self, data: &mut [u8]) -> DWORD {
        let bytesRemaining = self.m_Size as i64 - self.m_Current;
        if bytesRemaining < 0 {
            return 0;
        }
        let wanted = data.len() as i64;
        let count = if bytesRemaining >= wanted {
            wanted
        } else {
            bytesRemaining
        };
        if count <= 0 {
            return 0;
        }
        let start = self.m_Current as usize;
        let count_usize = count as usize;
        if let Some(buffer) = &self.m_Data {
            if let Some(end) = start.checked_add(count_usize) {
                if end <= buffer.len() {
                    data[..count_usize].copy_from_slice(&buffer[start..end]);
                    self.m_Current += count;
                    return count as DWORD;
                }
            }
        }
        0
    }

    fn Write(&mut self, _data: &[u8]) -> bool {
        false
    }

    fn Tell(&mut self) -> DWORD {
        self.m_Current as DWORD
    }

    fn GetSize(&mut self) -> DWORD {
        self.m_Size
    }

    fn Seek(&mut self, offset: DWORD, seekFrom: DWORD) -> bool {
        let distance = offset as i32 as i64;
        match seekFrom {
            FILE_BEGIN => {
                if !self.Contains(distance) {
                    return false;
                }
                self.m_Current = distance;
                true
            }
            FILE_CURRENT => {
                if (self.m_Size as i64 - self.m_Current) <= distance {
                    return false;
                }
                self.m_Current += distance;
                true
            }
            FILE_END => {
                if distance > 0 {
                    return false;
                }
                let abs_distance = if distance < 0 { -distance } else { distance };
                if abs_distance >= self.m_Size as i64 {
                    return false;
                }
                self.m_Current = self.m_Size as i64 + distance;
                true
            }
            _ => false,
        }
    }
}

impl Drop for CMemoryPbgFile {
    fn drop(&mut self) {
        self.Close();
    }
}

pub struct CWin32ResourcePbgFile {
    pub base: CMemoryPbgFile,
}

impl CWin32ResourcePbgFile {
    pub const fn new() -> Self {
        Self {
            base: CMemoryPbgFile::new(),
        }
    }
}

impl IPbgFile for CWin32ResourcePbgFile {
    fn Open(&mut self, resourceName: &str, _mode: &str) -> bool {
        self.Close();
        if let Some(bytes) = Platform::load_resource(resourceName) {
            self.base.m_Size = bytes.len() as DWORD;
            self.base.m_Data = Some(bytes);
            self.base.m_Current = 0;
            true
        } else {
            self.Close();
            true
        }
    }

    fn Close(&mut self) {
        self.base.Close();
    }

    fn Read(&mut self, data: &mut [u8]) -> DWORD {
        self.base.Read(data)
    }

    fn Write(&mut self, data: &[u8]) -> bool {
        self.base.Write(data)
    }

    fn Tell(&mut self) -> DWORD {
        self.base.Tell()
    }

    fn GetSize(&mut self) -> DWORD {
        self.base.GetSize()
    }

    fn Seek(&mut self, offset: DWORD, seekFrom: DWORD) -> bool {
        self.base.Seek(offset, seekFrom)
    }
}
