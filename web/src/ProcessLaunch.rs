// Port of ProcessLaunch.cpp.

use crate::Platform::{
    CreateProcessA, GetExitCodeProcess, CW_USEDEFAULT, DWORD, FALSE, NORMAL_PRIORITY_CLASS,
    PROCESS_INFORMATION, STARTUPINFOA, STILL_ACTIVE, SW_SHOWDEFAULT,
};

pub fn LaunchProcessWithOptionalWait(
    _unused: *mut core::ffi::c_void,
    commandLine: &str,
    applicationName: Option<&str>,
    waitForExit: i32,
) -> i32 {
    let mut startup = STARTUPINFOA::new();
    startup.cb = core::mem::size_of::<STARTUPINFOA>() as u32;
    startup.lpReserved = core::ptr::null_mut();
    startup.lpDesktop = core::ptr::null_mut();
    startup.lpTitle = core::ptr::null_mut();
    startup.dwX = CW_USEDEFAULT;
    startup.dwY = CW_USEDEFAULT;
    startup.dwXSize = CW_USEDEFAULT;
    startup.dwYSize = CW_USEDEFAULT;
    startup.dwXCountChars = 80;
    startup.dwYCountChars = 25;
    startup.dwFillAttribute = 0;
    startup.dwFlags = 0;
    startup.wShowWindow = SW_SHOWDEFAULT;
    startup.cbReserved2 = 0;
    startup.lpReserved2 = core::ptr::null_mut();
    startup.hStdInput = 0;
    startup.hStdOutput = 0;
    startup.hStdError = 0;

    let mut process = PROCESS_INFORMATION::new();
    if CreateProcessA(
        applicationName,
        commandLine,
        core::ptr::null_mut(),
        core::ptr::null_mut(),
        FALSE,
        NORMAL_PRIORITY_CLASS,
        core::ptr::null_mut(),
        None,
        &startup,
        &mut process,
    ) == 0
    {
        return -1;
    }
    if waitForExit != 0 {
        let mut exitCode: DWORD = STILL_ACTIVE;
        loop {
            GetExitCodeProcess(process.hProcess, &mut exitCode);
            if exitCode != STILL_ACTIVE {
                break;
            }
        }
        return exitCode as i32;
    }
    0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn launch_process_reports_failure_on_web() {
        let result = LaunchProcessWithOptionalWait(core::ptr::null_mut(), "th10.exe", None, 1);
        assert_eq!(result, -1);
        let result = LaunchProcessWithOptionalWait(core::ptr::null_mut(), "th10.exe", None, 0);
        assert_eq!(result, -1);
    }
}
