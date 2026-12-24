// Port of ArchiveOrDiskPath.hpp + its implementation in FileSystem.cpp.

use crate::PbgArchive::{g_PbgArchiveCount, g_PbgArchives};
use crate::PbgFile::{CPbgFile, IPbgFile, g_PbgFileOpenModes};
use crate::Platform::DWORD;

pub struct ArchiveOrDiskPathView<'a> {
    pub path: &'a str,
}

impl<'a> ArchiveOrDiskPathView<'a> {
    pub fn new(path: &'a str) -> Self {
        Self { path }
    }

    pub fn FindArchive(&self) -> Option<usize> {
        let path = self.path;
        let slashIndex = match path.find('/') {
            Some(index) => index as i32,
            None => -1,
        };
        let mut archiveFilename = path.to_string();
        if slashIndex >= 0 {
            let prefix = &path[..slashIndex as usize];
            archiveFilename = format!("{}{}", prefix, ".dat");
        }

        let count = unsafe { g_PbgArchiveCount };
        let mut index: i32 = 0;
        while index < count {
            let archive = unsafe {
                &*core::ptr::addr_of!(g_PbgArchives[index as usize])
            };
            if strcmp(archive.GetArchiveFilename(), &archiveFilename) {
                return Some(index as usize);
            }
            index = (index as u32).wrapping_add(1) as i32;
        }
        None
    }

    pub fn Read(&self, optionalBuffer: Option<Vec<u8>>) -> Option<Vec<u8>> {
        let path = self.path;
        match self.FindArchive() {
            Some(idx) => {
                let entryName = ArchiveEntryName(path);
                let archive = unsafe {
                    &mut *core::ptr::addr_of_mut!(g_PbgArchives[idx])
                };
                archive.ReadDecompressEntry(entryName, optionalBuffer)
            }
            None => {
                let mut file = CPbgFile::new();
                file.Open(path, g_PbgFileOpenModes[0]);
                let size = file.GetSize();
                file.ReadWholeFile(size)
            }
        }
    }

    pub fn GetSize(&self) -> DWORD {
        let path = self.path;
        match self.FindArchive() {
            Some(idx) => {
                let entryName = ArchiveEntryName(path);
                let archive = unsafe {
                    &*core::ptr::addr_of!(g_PbgArchives[idx])
                };
                archive.GetEntryDecompressedSize(entryName)
            }
            None => {
                let mut file = CPbgFile::new();
                file.Open(path, g_PbgFileOpenModes[0]);
                file.GetSize()
            }
        }
    }
}

fn ArchiveEntryName(path: &str) -> &str {
    match path.find('/') {
        Some(index) => &path[index + 1..],
        None => path,
    }
}

fn strcmp(a: &str, b: &str) -> bool {
    a == b
}
