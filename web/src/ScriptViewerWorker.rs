// Port of ScriptViewerWorker.hpp (types, constructor body from ScriptViewer.cpp).
//
// ScriptViewerWorkerView::Stop(), Start() and the destructor are implemented
// in ScriptViewerWorker.cpp and are intentionally not ported in this header
// batch. No current module needs those bodies yet.

use core::ffi::c_void;

#[repr(C)]
pub struct ScriptViewerWorkerView {
    // Implicit C++ vptr from the virtual destructor; unnamed in the header.
    // Kept explicitly so the observed 0x1c prefix layout (running at +0x10)
    // matches the original 32-bit record.
    pub __vtable: *const c_void,
    pub thread: *mut c_void,
    pub threadId: u32,
    pub stopRequested: i32,
    pub running: i32,
    pub unknown014: u32,
    pub entry018: *mut c_void,
}

impl ScriptViewerWorkerView {
    // Body from ScriptViewer.cpp ScriptViewerWorkerView::ScriptViewerWorkerView().
    // The C++ constructor leaves unknown014 and entry018 unset; the Rust
    // placeholder zeroes them (and the implicit vptr) for safe initialization.
    pub const fn new() -> Self {
        Self {
            __vtable: core::ptr::null(),
            thread: core::ptr::null_mut(),
            threadId: 0,
            stopRequested: 0,
            running: 0,
            unknown014: 0,
            entry018: core::ptr::null_mut(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn constructor_zeroes_thread_state() {
        let worker = ScriptViewerWorkerView::new();
        assert!(worker.__vtable.is_null());
        assert!(worker.thread.is_null());
        assert_eq!(worker.threadId, 0);
        assert_eq!(worker.stopRequested, 0);
        assert_eq!(worker.running, 0);
        assert_eq!(worker.unknown014, 0);
        assert!(worker.entry018.is_null());
    }

    #[cfg(target_pointer_width = "32")]
    #[test]
    fn shared_worker_prefix_layout_32() {
        assert_eq!(core::mem::size_of::<ScriptViewerWorkerView>(), 0x1c);
        assert_eq!(
            core::mem::offset_of!(ScriptViewerWorkerView, running),
            0x10
        );
    }
}
