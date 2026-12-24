// Port of ScriptViewerWorker.hpp + ScriptViewerWorker.cpp (types, constructor
// body from ScriptViewer.cpp, Stop/Start/destructor).
//
// The wasm port is single-threaded: _beginthreadex is unavailable, so Start()
// records the entry/context in the worker fields without creating a thread
// (matching the single-threaded emulation used by MainLifecycle/Startup).

use core::ffi::c_void;
use core::ptr::null_mut;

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

    // ScriptViewerWorker.cpp: ScriptViewerWorkerView::Stop
    // Original waits for a real thread handle; the web port never creates one,
    // so with thread == NULL this is a no-op exactly like the original guard.
    pub fn Stop(&mut self) {
        if !self.thread.is_null() {
            self.stopRequested = 1;
            self.running = 0;
            // TODO(Platform): WaitForSingleObject/Sleep loop is unnecessary on
            // the single-threaded web target (thread handles are never created).
            self.thread = null_mut();
            self.entry018 = null_mut();
        }
    }

    // ScriptViewerWorker.cpp: ScriptViewerWorkerView::Start
    pub unsafe fn Start(
        &mut self,
        context: *mut c_void,
        entry: Option<unsafe extern "C" fn() -> i32>,
    ) {
        self.Stop();
        self.entry018 = match entry {
            Some(entry_fn) => entry_fn as usize as *mut c_void,
            None => null_mut(),
        };
        self.running = 1;
        self.stopRequested = 0;
        // The browser passes its no-argument, plain-RET load entry unchanged.
        // Preserve the address; no CRT thread is created on web.
        let _ = context;
    }
}

impl Drop for ScriptViewerWorkerView {
    // ScriptViewerWorker.cpp: ScriptViewerWorkerView::~ScriptViewerWorkerView
    fn drop(&mut self) {
        self.Stop();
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

    unsafe extern "C" fn test_entry() -> i32 {
        7
    }

    #[test]
    fn start_records_entry_without_thread() {
        let mut worker = ScriptViewerWorkerView::new();
        unsafe {
            worker.Start(0x1234usize as *mut c_void, Some(test_entry));
        }
        assert_eq!(worker.running, 1);
        assert_eq!(worker.stopRequested, 0);
        assert!(worker.thread.is_null());
        assert_eq!(worker.entry018, test_entry as usize as *mut c_void);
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
