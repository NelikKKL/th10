// Port of StartupNullableDelete.cpp (target 0x0041FD70..0x0041FD81).
//
// void StartupNullableDelete(StartupWorkerView *worker)
// {
//     if (worker != NULL)
//         delete worker;
// }
//
// StartupWorkerView only exists as an empty placeholder in Main.rs; the real
// 0x3f0-byte layout lives in Startup.hpp/Startup.cpp (not ported yet). The
// signature therefore takes *mut c_void as allowed for the placeholder stage;
// when Startup.rs lands this should cast to the real StartupWorkerView.

use core::ffi::c_void;

pub fn StartupNullableDelete(worker: *mut c_void) {
    if !worker.is_null() {
        unsafe {
            drop(Box::from_raw(worker as *mut crate::Main::StartupWorkerView));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn null_worker_is_noop() {
        StartupNullableDelete(core::ptr::null_mut());
    }

    #[test]
    fn non_null_placeholder_is_freed() {
        // Main.rs's StartupWorkerView is a zero-sized placeholder; the Box
        // round-trip exercises the non-null delete path safely.
        let worker = Box::into_raw(Box::new(crate::Main::StartupWorkerView));
        StartupNullableDelete(worker as *mut c_void);
    }
}
