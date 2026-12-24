// Port of PbgArchive.hpp + PbgArchive.cpp.

use crate::Decompress::DecompressData;
use crate::FileSystem;
use crate::PbgFile::{CPbgFile, IPbgFile, g_PbgFileOpenModes};
use crate::Platform::FILE_BEGIN;
use crate::ResFile::CWin32ResourcePbgFile;

pub type u8_ = u8;
pub type u32_ = u32;
pub type i32_ = i32;

#[repr(C)]
pub struct PbgArchiveHeader {
    pub magic: u32,
    pub encodedFileTableDecompressedSize: i32,
    pub encodedFileTableCompressedSize: i32,
    pub encodedEntryCount: i32,
}

pub struct PbgArchiveEntry {
    pub filename: Option<String>,
    pub dataOffset: u32,
    pub decompressedSize: u32,
    pub unconsumedMetadata: u32,
}

impl PbgArchiveEntry {
    pub fn new() -> Self {
        Self {
            filename: None,
            dataOffset: 0,
            decompressedSize: 0,
            unconsumedMetadata: 0,
        }
    }
}

impl Drop for PbgArchiveEntry {
    fn drop(&mut self) {
        self.filename = None;
    }
}

#[derive(Clone, Copy)]
#[repr(C)]
pub struct PbgDecryptProfile {
    pub xorValue: u8,
    pub xorValueIncrement: u8,
    pub unknown02: [u8; 2],
    pub chunkSize: i32,
    pub maxBytes: i32,
}

pub static g_PbgDecryptProfiles: [PbgDecryptProfile; 8] = [
    PbgDecryptProfile {
        xorValue: 0x1b,
        xorValueIncrement: 0x37,
        unknown02: [0xaa, 0x00],
        chunkSize: 0x40,
        maxBytes: 0x2800,
    },
    PbgDecryptProfile {
        xorValue: 0x51,
        xorValueIncrement: 0xe9,
        unknown02: [0xbb, 0x00],
        chunkSize: 0x40,
        maxBytes: 0x3000,
    },
    PbgDecryptProfile {
        xorValue: 0xc1,
        xorValueIncrement: 0x51,
        unknown02: [0xcc, 0x00],
        chunkSize: 0x80,
        maxBytes: 0x3200,
    },
    PbgDecryptProfile {
        xorValue: 0x03,
        xorValueIncrement: 0x19,
        unknown02: [0xdd, 0x00],
        chunkSize: 0x400,
        maxBytes: 0x7800,
    },
    PbgDecryptProfile {
        xorValue: 0xab,
        xorValueIncrement: 0xcd,
        unknown02: [0xee, 0x00],
        chunkSize: 0x200,
        maxBytes: 0x2800,
    },
    PbgDecryptProfile {
        xorValue: 0x12,
        xorValueIncrement: 0x34,
        unknown02: [0xff, 0x00],
        chunkSize: 0x80,
        maxBytes: 0x3200,
    },
    PbgDecryptProfile {
        xorValue: 0x35,
        xorValueIncrement: 0x97,
        unknown02: [0x11, 0x00],
        chunkSize: 0x80,
        maxBytes: 0x2800,
    },
    PbgDecryptProfile {
        xorValue: 0x99,
        xorValueIncrement: 0x37,
        unknown02: [0x77, 0x00],
        chunkSize: 0x400,
        maxBytes: 0x2000,
    },
];

pub struct PbgArchive {
    pub(crate) m_Entries: Option<Vec<PbgArchiveEntry>>,
    pub(crate) m_NumOfEntries: i32,
    pub(crate) m_Filename: Option<String>,
    pub(crate) m_FileAbstraction: Option<Box<dyn IPbgFile>>,
}

impl PbgArchive {
    pub const fn new() -> Self {
        Self {
            m_Entries: None,
            m_NumOfEntries: 0,
            m_Filename: None,
            m_FileAbstraction: None,
        }
    }

    pub fn Load(&mut self, filename: &str) -> bool {
        self.Release();

        self.m_FileAbstraction = Some(Box::new(CPbgFile::new()));
        if self.m_FileAbstraction.is_none() {
            return false;
        }

        if self.ParseHeader(filename) {
            self.m_Filename = Self::CopyFileName(filename);
            if self.m_Filename.is_some() {
                if let Some(file) = self.m_FileAbstraction.as_mut() {
                    file.Open(self.m_Filename.as_deref().unwrap_or(""), g_PbgFileOpenModes[0]);
                }
                return true;
            }
        }

        self.Release();
        false
    }

    pub fn LoadFromResource(&mut self, resourceName: &str) -> bool {
        self.Release();

        self.m_FileAbstraction = Some(Box::new(CWin32ResourcePbgFile::new()));
        if self.m_FileAbstraction.is_none() {
            return false;
        }

        if self.ParseHeader(resourceName) {
            self.m_Filename = Self::CopyFileName(resourceName);
            if self.m_Filename.is_some() {
                return true;
            }
        }

        self.Release();
        false
    }

    pub fn Release(&mut self) {
        self.m_Filename = None;

        self.m_Entries = None;

        self.m_FileAbstraction = None;

        self.m_NumOfEntries = 0;
    }

    pub fn ReadDecompressEntry(
        &mut self,
        filename: &str,
        outBuffer: Option<Vec<u8>>,
    ) -> Option<Vec<u8>> {
        if self.m_FileAbstraction.is_none() {
            return None;
        }

        let (data_offset, decompressed_size, entry_name, next_offset) = {
            let entries = self.m_Entries.as_ref()?;
            let idx = Self::FindEntryIndexIn(entries, filename)?;
            let entry = entries.get(idx)?;
            let next = entries.get(idx + 1)?;
            (
                entry.dataOffset,
                entry.decompressedSize,
                entry.filename.clone().unwrap_or_default(),
                next.dataOffset,
            )
        };

        let compressedSize = next_offset.wrapping_sub(data_offset) as i32;
        let decompressedSize = decompressed_size;
        if compressedSize < 0 {
            return None;
        }

        let same_size = compressedSize == decompressedSize as i32;
        let mut out = outBuffer;
        let mut compressedData: Vec<u8>;
        if same_size && out.is_some() {
            compressedData = out.take().unwrap();
            compressedData.resize(compressedSize as usize, 0);
        } else {
            compressedData = vec![0u8; compressedSize as usize];
        }

        {
            let file = self.m_FileAbstraction.as_mut()?;
            if !file.Seek(data_offset, FILE_BEGIN) {
                return None;
            }
            if file.Read(&mut compressedData[..compressedSize as usize]) == 0 {
                return None;
            }
        }

        let mut filenameChecksum: u8 = 0;
        for byte in entry_name.as_bytes() {
            filenameChecksum = filenameChecksum.wrapping_add(*byte);
        }
        filenameChecksum %= 8;
        let profile = g_PbgDecryptProfiles[filenameChecksum as usize];
        FileSystem::Decrypt(
            &mut compressedData,
            compressedSize,
            profile.xorValue,
            profile.xorValueIncrement,
            profile.chunkSize,
            profile.maxBytes,
        );

        if !same_size {
            DecompressData(
                &compressedData,
                compressedSize,
                out,
                decompressedSize as i32,
            )
        } else {
            Some(compressedData)
        }
    }

    pub fn GetEntryDecompressedSize(&self, filename: &str) -> u32 {
        if let Some(entry) = self.FindEntry(filename) {
            entry.decompressedSize
        } else {
            0
        }
    }

    pub fn FindEntry(&self, filename: &str) -> Option<&PbgArchiveEntry> {
        let entries = self.m_Entries.as_ref()?;
        let idx = Self::FindEntryIndexIn(entries, filename)?;
        entries.get(idx)
    }

    fn FindEntryIndexIn(entries: &[PbgArchiveEntry], filename: &str) -> Option<usize> {
        let count = entries.len();
        let mut i = 0usize;
        while i < count {
            if let Some(name) = &entries[i].filename {
                if name.eq_ignore_ascii_case(filename) {
                    return Some(i);
                }
            }
            i += 1;
        }
        None
    }

    pub fn GetArchiveFilename(&self) -> &str {
        self.m_Filename.as_deref().unwrap_or("")
    }

    pub fn ParseHeader(&mut self, filename: &str) -> bool {
        if self.m_FileAbstraction.is_none() {
            return false;
        }

        let parsed: Option<(Vec<PbgArchiveEntry>, i32)> = (|| {
            let file = self.m_FileAbstraction.as_mut()?;
            if !file.Open(filename, g_PbgFileOpenModes[0]) {
                return None;
            }
            let mut header = PbgArchiveHeader {
                magic: 0,
                encodedFileTableDecompressedSize: 0,
                encodedFileTableCompressedSize: 0,
                encodedEntryCount: 0,
            };
            let mut headerBytes = [0u8; 16];
            if file.Read(&mut headerBytes) == 0 {
                return None;
            }
            FileSystem::Decrypt(&mut headerBytes, 16, 0x1b, 0x37, 16, 16);
            header.magic = u32::from_le_bytes([
                headerBytes[0],
                headerBytes[1],
                headerBytes[2],
                headerBytes[3],
            ]);
            if header.magic != 0x31414854 {
                return None;
            }
            header.encodedFileTableDecompressedSize = i32::from_le_bytes([
                headerBytes[4],
                headerBytes[5],
                headerBytes[6],
                headerBytes[7],
            ])
            .wrapping_sub(123456789);
            header.encodedFileTableCompressedSize = i32::from_le_bytes([
                headerBytes[8],
                headerBytes[9],
                headerBytes[10],
                headerBytes[11],
            ])
            .wrapping_sub(987654321);
            header.encodedEntryCount = i32::from_le_bytes([
                headerBytes[12],
                headerBytes[13],
                headerBytes[14],
                headerBytes[15],
            ])
            .wrapping_sub(135792468);

            let numEntries = header.encodedEntryCount;
            let archiveSize = file.GetSize();
            let fileTableOffset =
                archiveSize.wrapping_sub(header.encodedFileTableCompressedSize as u32);
            file.Seek(fileTableOffset, FILE_BEGIN);

            let fileTableSize = header.encodedFileTableCompressedSize;
            if fileTableSize < 0 {
                return None;
            }
            let mut fileTableBuffer = vec![0u8; fileTableSize as usize];
            if file.Read(&mut fileTableBuffer) == 0 {
                return None;
            }

            FileSystem::Decrypt(
                &mut fileTableBuffer,
                fileTableSize,
                0x3e,
                0x9b,
                0x80,
                fileTableSize,
            );
            let decompressedFileTable = DecompressData(
                &fileTableBuffer,
                fileTableSize,
                None,
                header.encodedFileTableDecompressedSize,
            )?;
            let entries = Self::AllocEntries(
                &decompressedFileTable,
                numEntries,
                fileTableOffset,
            )?;
            Some((entries, numEntries))
        })();

        match parsed {
            Some((entries, numEntries)) => {
                self.m_Entries = Some(entries);
                self.m_NumOfEntries = numEntries;
                true
            }
            None => {
                self.m_FileAbstraction = None;
                self.m_Entries = None;
                self.m_NumOfEntries = 0;
                false
            }
        }
    }

    pub fn AllocEntries(
        entryBuffer: &[u8],
        count: i32,
        dataOffset: u32,
    ) -> Option<Vec<PbgArchiveEntry>> {
        if count < 0 {
            return None;
        }
        let mut buffer: Vec<PbgArchiveEntry> = Vec::with_capacity(count as usize + 1);
        let mut entryPos: usize = 0;

        let mut i = 0i32;
        while i < count {
            // CopyFileName((const char *)entryData)
            let nameStart = entryPos;
            if entryPos >= entryBuffer.len() {
                return None;
            }
            let mut nameEnd = nameStart;
            while nameEnd < entryBuffer.len() && entryBuffer[nameEnd] != 0 {
                nameEnd += 1;
            }
            if nameEnd >= entryBuffer.len() {
                return None;
            }
            let filename = String::from_utf8_lossy(&entryBuffer[nameStart..nameEnd]).into_owned();

            // SeekPastString
            let mut nameSize = nameEnd - nameStart + 1;
            if nameSize % 4 != 0 {
                nameSize += 4 - nameSize % 4;
            }
            entryPos = nameStart + nameSize;
            if entryPos + 12 > entryBuffer.len() {
                return None;
            }

            let mut entry = PbgArchiveEntry::new();
            entry.filename = Some(filename);
            entry.dataOffset = u32::from_le_bytes([
                entryBuffer[entryPos],
                entryBuffer[entryPos + 1],
                entryBuffer[entryPos + 2],
                entryBuffer[entryPos + 3],
            ]);
            entryPos += 4;
            entry.decompressedSize = u32::from_le_bytes([
                entryBuffer[entryPos],
                entryBuffer[entryPos + 1],
                entryBuffer[entryPos + 2],
                entryBuffer[entryPos + 3],
            ]);
            entryPos += 4;
            entry.unconsumedMetadata = u32::from_le_bytes([
                entryBuffer[entryPos],
                entryBuffer[entryPos + 1],
                entryBuffer[entryPos + 2],
                entryBuffer[entryPos + 3],
            ]);
            entryPos += 4;
            buffer.push(entry);
            i += 1;
        }

        let mut sentinel = PbgArchiveEntry::new();
        sentinel.dataOffset = dataOffset;
        sentinel.decompressedSize = 0;
        sentinel.unconsumedMetadata = 0;
        buffer.push(sentinel);
        Some(buffer)
    }

    pub fn CopyFileName(filename: &str) -> Option<String> {
        Some(filename.to_string())
    }

    pub fn SeekPastInt(ptr: &mut usize) -> i32 {
        *ptr += 4;
        0
    }

    pub fn SeekPastString(ptr: &mut usize, buffer: &[u8]) -> usize {
        let start = *ptr;
        let mut end = start;
        while end < buffer.len() && buffer[end] != 0 {
            end += 1;
        }
        let mut size = end.saturating_sub(start) + 1;
        if size % 4 != 0 {
            size += 4 - size % 4;
        }
        *ptr = start + size;
        *ptr
    }
}

impl Drop for PbgArchive {
    fn drop(&mut self) {
        self.Release();
    }
}

// Globals originally defined in ProductData.asm.
pub static mut g_PbgArchives: [PbgArchive; 20] = [const { PbgArchive::new() }; 20];
pub static mut g_PbgArchiveCount: i32 = 0;
pub static mut g_MainPbgArchive: PbgArchive = PbgArchive::new();
