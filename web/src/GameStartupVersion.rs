// Port of GameStartupVersion.cpp (data globals come from ProductData.asm).

use crate::FileSystem;
use crate::GameErrorContext::g_GameErrorContext;
use crate::PbgArchive::g_MainPbgArchive;

pub static g_GameStartupArchiveFilename: &str = "th10.dat";
pub static g_GameStartupVersionFilenameFormat: &str = "th10_%.4x%c.ver";
pub static g_GameStartupArchiveError: &str = "error : データファイルが存在しません\r\n";
pub static g_GameStartupVersionError: &str = "error : データのバージョンが違います\r\n";

pub static mut g_GameStartupVersionSize: i32 = 0;
pub static mut g_GameStartupVersionData: Option<Vec<u8>> = None;

pub fn GameLoadStartupVersion() -> i32 {
    let archiveLoaded = unsafe {
        (*core::ptr::addr_of_mut!(g_MainPbgArchive)).Load(g_GameStartupArchiveFilename)
    };
    if archiveLoaded {
        let versionFile = format!("th10_{:04x}{}.ver", 0x100u32, 'a');
        let mut fileSize: i32 = 0;
        let data = FileSystem::OpenFile(&versionFile, Some(&mut fileSize), 0);
        unsafe {
            g_GameStartupVersionData = data;
            g_GameStartupVersionSize = fileSize;
            if g_GameStartupVersionData.is_none() {
                (*core::ptr::addr_of_mut!(g_GameErrorContext)).Fatal(g_GameStartupVersionError);
                return -1;
            }
        }
        return 0;
    }

    unsafe {
        (*core::ptr::addr_of_mut!(g_GameErrorContext)).Fatal(g_GameStartupArchiveError);
    }
    -1
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn startup_version_filename_matches_format() {
        let formatted = format!("th10_{:04x}{}.ver", 0x100u32, 'a');
        assert_eq!(formatted, "th10_0100a.ver");
        assert_eq!(g_GameStartupArchiveFilename, "th10.dat");
    }
}
