// Port of LegacyWindowsVersion.cpp.

use crate::Platform::{
    GetVersionExA, OSVERSIONINFOA, VER_PLATFORM_WIN32_NT, VER_PLATFORM_WIN32_WINDOWS,
    VER_PLATFORM_WIN32s,
};

pub fn DetectLegacyWindowsVersion() -> i32 {
    let mut version = OSVERSIONINFOA::new();
    version.dwOSVersionInfoSize = core::mem::size_of::<OSVERSIONINFOA>() as u32;
    GetVersionExA(&mut version);

    match version.dwPlatformId {
        VER_PLATFORM_WIN32s => 31,
        VER_PLATFORM_WIN32_WINDOWS => {
            if version.dwMajorVersion == 4 {
                95 + if version.dwMinorVersion != 0 { 3 } else { 0 }
            } else {
                version
                    .dwMajorVersion
                    .wrapping_mul(100)
                    .wrapping_add(version.dwMinorVersion) as i32
            }
        }
        VER_PLATFORM_WIN32_NT => {
            if version.dwMajorVersion == 5 {
                2000
            } else {
                version
                    .dwMajorVersion
                    .wrapping_mul(100)
                    .wrapping_add(version.dwMinorVersion)
                    .wrapping_mul(10) as i32
            }
        }
        _ => -1,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detect_legacy_windows_version_reports_nt10() {
        // Platform::GetVersionExA returns Windows NT 10.0 for web builds.
        assert_eq!(DetectLegacyWindowsVersion(), 10000);
    }
}
