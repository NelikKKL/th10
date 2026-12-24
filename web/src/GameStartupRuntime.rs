// Port of GameStartupRuntime.cpp (target 0x004201B0..0x00420269, 186-byte
// runtime bootstrap).
//
// Single-threaded web note: CreateThread/_beginthreadex are not called.
// g_SoundDataLoadThreadHandle stays zero and g_MainScanWorker only stores the
// entry/state fields (no real worker thread is started).

use core::ffi::c_void;

use crate::AnmManager::AnmRenderManagerView;
use crate::Platform::{self, HANDLE};
use crate::Rng::{g_AlternateRngView, g_RngView};
use crate::ScriptViewerWorker::ScriptViewerWorkerView;

// ProductData.asm global g_MainScanWorker. MainLifecycle.rs (parallel core
// port) already declares this exact global; re-export it here so callers see
// GameStartupRuntime::g_MainScanWorker without creating a second copy.
pub use crate::MainLifecycle::g_MainScanWorker;

// ProductData.asm / original target data references 0x491FF8 and 0x4923A8.
pub static mut g_GameStartupTimeTick: u32 = 0;
pub static mut g_GameStartupTextColor: u32 = 0;

// ProductData.asm: HANDLE g_SoundDataLoadThreadHandle.
pub static mut g_SoundDataLoadThreadHandle: HANDLE = 0;

// AnmManager.cpp: AnmRenderManagerView::SetupVertexBuffer (not ported yet).
// A private extension trait (same pattern as Main.rs FlushVertexBuffer) avoids
// colliding with an inherent implementation that may be added by the ANM
// agent; Rust method resolution prefers an inherent method if one exists.
trait AnmRenderManagerSetupVertexBufferStub {
    fn SetupVertexBuffer(&mut self);
}

impl AnmRenderManagerSetupVertexBufferStub for AnmRenderManagerView {
    fn SetupVertexBuffer(&mut self) {
        todo!("AnmManager.cpp: AnmRenderManagerView::SetupVertexBuffer not ported yet")
    }
}

// StageScript.hpp/StageCameraDefaults.cpp: StageResetPublishedCameras is owned
// by the unported StageScript port. Local todo!() stub as requested.
pub fn StageResetPublishedCameras() {
    todo!("StageScript.cpp: StageResetPublishedCameras not ported yet")
}

// Main.cpp: CreateFpsCounter allocates an FpsCounterView (Main.cpp not ported
// yet). Opaque placeholder + todo!() stub.
pub struct FpsCounterView;

pub fn CreateFpsCounter() -> *mut FpsCounterView {
    todo!("Main.cpp: CreateFpsCounter not ported yet")
}

// Sound.cpp: SoundDataLoaderThread (Sound/Audio not ported yet). Not launched
// on the single-threaded web target.
pub fn SoundDataLoaderThread() {
    todo!("Sound.cpp: SoundDataLoaderThread not ported yet")
}

// TextRenderer.hpp: namespace TextHelperView { void CreateTextBuffer(); }.
// Opaque placeholder + todo!() stub; consolidate with TextRenderer.rs later.
pub struct TextHelperView;

impl TextHelperView {
    pub fn CreateTextBuffer() {
        todo!("TextRenderer.cpp: TextHelperView::CreateTextBuffer not ported yet")
    }
}

// Target 0x004201B0..0x00420269, CC-delimited 186-byte runtime bootstrap.
pub fn GameInitializeRuntimeSystems() -> i32 {
    crate::GameStartupVersion::GameLoadStartupVersion();
    unsafe {
        crate::AnmManager::g_AnmGameSpeed = 1.0f32;
        g_GameStartupTextColor = 0xff000000u32;
    }
    StageResetPublishedCameras();

    // timeGetTime(): milliseconds since system start; Platform::now_ms()
    // returns milliseconds, so the u32 cast reproduces the wrapping 32-bit
    // tick value used as the initial RNG seed.
    let tick = Platform::now_ms() as u32;
    unsafe {
        g_GameStartupTimeTick = tick;
        g_RngView.seed = tick as u16;
        g_AlternateRngView.seed = tick as u16;
    }

    // Sound.cpp: CreateThread(NULL, 0, &SoundDataLoaderThread,
    //     g_MainSoundOwner, 0, &threadId)
    // Single-threaded web port: no thread is created; keep the handle zero and
    // do not invoke the stub.
    unsafe {
        g_SoundDataLoadThreadHandle = 0;
    }

    CreateFpsCounter();

    // The original call site invokes Stop, then prepares the worker fields and
    // passes all six arguments to the CRT thread-launcher in this owner.
    // Single-threaded web port: Stop() (ScriptViewerWorker.cpp) is not ported
    // yet and is skipped; fields are filled, no thread is created.
    unsafe {
        let worker: *mut ScriptViewerWorkerView = core::ptr::addr_of_mut!(g_MainScanWorker);
        let entry: unsafe extern "C" fn() -> i32 =
            crate::InputDirectInputInit::InputDeviceInitThread;
        (*worker).entry018 = entry as usize as *mut c_void;
        (*worker).running = 1;
        (*worker).stopRequested = 0;
        // thread / threadId stay zero; _beginthreadex is not called.
        // Context would have been &g_MainSupervisorView.
    }

    unsafe {
        let manager = crate::AnmManager::g_AnmRenderManagerView;
        if !manager.is_null() {
            (*manager).SetupVertexBuffer();
        }
    }
    TextHelperView::CreateTextBuffer();
    0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn runtime_globals_default_to_zero() {
        unsafe {
            // Initial placeholder state; not a guarantee once bootstrap runs.
            assert_eq!(g_SoundDataLoadThreadHandle, 0);
            let _ = g_GameStartupTimeTick;
            let _ = g_GameStartupTextColor;
        }
    }
}
