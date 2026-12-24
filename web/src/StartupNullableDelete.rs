// Port of StartupNullableDelete.cpp (target 0x0041FD70..0x0041FD81).
//
// void StartupNullableDelete(StartupWorkerView *worker)
// {
//     if (worker != NULL)
//         delete worker;
// }
//
// StartupWorkerView (real 0x3f0-byte layout) lives in Startup.rs and is
// re-exported as crate::Main::StartupWorkerView; the signature keeps
// *mut c_void for callers and casts to the real type here.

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
    fn non_null_worker_is_freed() {
        // A zeroed StartupWorkerView has null chain elements/resources, so the
        // Drop cleanup is a safe no-op while the Box round-trip exercises the
        // non-null delete path.
        let worker = Box::into_raw(Box::new(unsafe {
            core::mem::zeroed::<crate::Main::StartupWorkerView>()
        }));
        StartupNullableDelete(worker as *mut c_void);
    }
}
