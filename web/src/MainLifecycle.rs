// Port of MainLifecycle.cpp.
//
// MainSupervisorView constructor, ReleaseModeOwners and ReleaseGame. Unported
// owners (ScriptViewerWorker::Stop, SoundPlayerView, FpsCounter, text
// resources, MidiTimerView) are local `todo!()` stubs with comments; the
// self-contained parts (vtable Release/Call020 on input objects, quad vertex
// buffer release, g_MainPbgArchive.Release()) are ported directly.

use core::ffi::c_void;
use core::ptr::null_mut;

use crate::Main::{MainInputObjectView, MainSupervisorView, MidiTimerView, StartupWorkerView};
use crate::ScriptViewerWorker::ScriptViewerWorkerView;

// ---------------------------------------------------------------------------
// ProductData / cross-TU globals declared extern in MainLifecycle.cpp.
// Placeholders until Startup.rs / ReplayManager.rs / ProductData owners land.
// ---------------------------------------------------------------------------

// Canonical owners live in ReplayManager.rs / Startup.rs; re-exported so
// existing `crate::MainLifecycle::g_*` references resolve to one static.
pub use crate::ReplayManager::{g_ReplayManager, ReplayManager};
pub use crate::Startup::g_StartupWorker;

// ProductData.asm: ScriptViewerWorkerView g_MainScanWorker.
pub static mut g_MainScanWorker: ScriptViewerWorkerView = ScriptViewerWorkerView::new();

// ProductData.asm: "dummy\0" at rdata_00046DF98.
pub static mut g_MainDummyBgmPath: [u8; 6] = *b"dummy\0";

// ---------------------------------------------------------------------------
// Stubs for unported dependencies
// ---------------------------------------------------------------------------

// ScriptViewerWorker.cpp: ScriptViewerWorkerView::Stop.
unsafe fn ScriptViewerWorkerView_Stop(worker: *mut ScriptViewerWorkerView) {
    if !worker.is_null() {
        (*worker).Stop();
    }
}

unsafe fn sound_owner_ptr() -> *mut crate::Sound::SoundPlayerView {
    core::ptr::addr_of_mut!(crate::Main::g_MainSoundOwner)
        as *mut crate::Sound::SoundPlayerView
}

// Sound.cpp: SoundPlayerView::soundDataLoadState field write.
unsafe fn SoundPlayerView_SetSoundDataLoadState(value: i32) {
    (*sound_owner_ptr()).soundDataLoadState = value;
}

// Sound.cpp: SoundPlayerView::QueueCommand.
unsafe fn SoundPlayerView_QueueCommand(path: *const u8, opcode: i32, argument: i32) {
    let mut len = 0usize;
    if !path.is_null() {
        while *path.add(len) != 0 {
            len += 1;
        }
    }
    let text = if path.is_null() {
        String::new()
    } else {
        String::from_utf8_lossy(core::slice::from_raw_parts(path, len)).into_owned()
    };
    (*sound_owner_ptr()).QueueCommand(&text, opcode, argument);
}

// ProductBridge.cpp: MainReleaseTextResources.
unsafe fn MainReleaseTextResources() {
    crate::ProductBridge::MainReleaseTextResources();
}

// Midi.cpp: MidiTimerView methods.
unsafe fn MidiTimerView_StopTimer(timer: *mut MidiTimerView) {
    crate::Midi::MidiTimerView_StopTimer(timer);
}

unsafe fn MidiTimerView_Delete(timer: *mut MidiTimerView) {
    if !timer.is_null() {
        drop(Box::from_raw(timer));
    }
}

// MainLifecycle.cpp calls free(buffer764). No producer allocates buffer764 on
// the web path yet; release with the global allocator if one appears.
unsafe fn MainFreeBuffer(buffer: *mut c_void) {
    if !buffer.is_null() {
        drop(Box::from_raw(buffer as *mut u8));
    }
}

unsafe fn input_vtable_call020(object: *mut MainInputObjectView) {
    let vtable = (*object).vtable;
    if !vtable.is_null() {
        if let Some(call020) = (*vtable).Call020 {
            call020(object);
        }
    }
}

unsafe fn input_vtable_release(object: *mut MainInputObjectView) {
    let vtable = (*object).vtable;
    if !vtable.is_null() {
        if let Some(release) = (*vtable).Release {
            release(object);
        }
    }
}

// ---------------------------------------------------------------------------
// MainSupervisorView::MainSupervisorView() (target 421F00..421F46)
// ---------------------------------------------------------------------------

impl MainSupervisorView {
    // memset(this, 0, sizeof(*this)); flags |= 0x140;
    pub fn new() -> Self {
        let mut supervisor = MainSupervisorView::zeroed();
        supervisor.flags |= 0x140;
        supervisor
    }
}

// ---------------------------------------------------------------------------
// ReleaseModeOwners (target 4203F0..42046F)
// ---------------------------------------------------------------------------

pub fn ReleaseModeOwners() {
    unsafe {
        let game = crate::GameManager::g_GameManager;
        if !game.is_null() {
            crate::SupervisorModes::GameManagerDelete(game);
        }
        let front = crate::SupervisorModes::g_FrontEndControllerView;
        if !front.is_null() {
            crate::SupervisorModes::FrontEndDelete(front);
        }
        let startup = g_StartupWorker;
        if !startup.is_null() {
            crate::StartupNullableDelete::StartupNullableDelete(startup as *mut c_void);
        }
        let ending = crate::SupervisorModes::g_EndingView;
        if !ending.is_null() {
            crate::SupervisorModes::EndingDelete(ending as *mut c_void);
        }
        let replay = g_ReplayManager;
        if !replay.is_null() {
            // Opaque placeholder; real destructor comes with ReplayManager.rs.
            drop(Box::from_raw(replay));
        }
    }
}

// ---------------------------------------------------------------------------
// MainSupervisorView::ReleaseGame (target 420270..420394)
// ---------------------------------------------------------------------------

impl MainSupervisorView {
    pub fn ReleaseGame(&mut self) -> i32 {
        unsafe {
            ScriptViewerWorkerView_Stop(core::ptr::addr_of_mut!(g_MainScanWorker));
            SoundPlayerView_SetSoundDataLoadState(2);
            ScriptViewerWorkerView_Stop(&mut self.modeWorker);
            if !self.buffer764.is_null() {
                MainFreeBuffer(self.buffer764);
                self.buffer764 = null_mut();
            }
            ReleaseModeOwners();
            crate::Main::DeleteFpsCounter(
                crate::ReplayTimingSource::g_ReplayTimingSource as *mut crate::Main::FpsCounterView,
            );
            let render = crate::AnmManager::g_AnmRenderManagerView;
            if !render.is_null() {
                let vertexBuffer = (*render).quadVertexBuffer;
                if !vertexBuffer.is_null() {
                    let object = vertexBuffer as *mut MainInputObjectView;
                    input_vtable_release(object);
                    (*render).quadVertexBuffer = null_mut();
                }
            }
            SoundPlayerView_QueueCommand(
                core::ptr::addr_of!(g_MainDummyBgmPath) as *const u8,
                4,
                0,
            );
            MainReleaseTextResources();

            if !self.inputDevice0.is_null() {
                input_vtable_call020(self.inputDevice0);
                if !self.inputDevice0.is_null() {
                    input_vtable_release(self.inputDevice0);
                    self.inputDevice0 = null_mut();
                }
            }
            if !self.inputDevice1.is_null() {
                input_vtable_call020(self.inputDevice1);
                if !self.inputDevice1.is_null() {
                    input_vtable_release(self.inputDevice1);
                    self.inputDevice1 = null_mut();
                }
            }
            if !self.inputInterface.is_null() {
                input_vtable_release(self.inputInterface);
                self.inputInterface = null_mut();
            }
            if !self.timerOwner.is_null() {
                MidiTimerView_StopTimer(self.timerOwner);
                MidiTimerView_Delete(self.timerOwner);
                self.timerOwner = null_mut();
            }
            crate::PbgArchive::g_MainPbgArchive.Release();
        }
        0
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Platform::g_PlatformTestLock;

    #[test]
    fn supervisor_constructor_memset_and_flags() {
        let supervisor = MainSupervisorView::new();
        assert_eq!(supervisor.flags, 0x140);
        assert!(supervisor.d3dInterface.is_null());
        assert!(supervisor.d3dDevice.is_null());
        assert!(supervisor.inputInterface.is_null());
        assert!(supervisor.inputDevice0.is_null());
        assert!(supervisor.inputDevice1.is_null());
        assert!(supervisor.activeViewport.is_null());
        assert!(supervisor.buffer764.is_null());
        assert!(supervisor.startupWorker.is_null());
        assert_eq!(supervisor.currentGameMode, 0);
        assert_eq!(supervisor.nextGameMode, 0);
        assert_eq!(supervisor.previousGameMode, 0);
        assert_eq!(supervisor.updateGate, 0);
        assert_eq!(supervisor.cachedFogEnabled, 0);
        assert_eq!(supervisor.clearColor, 0);
        assert_eq!(supervisor.criticalSectionLockCounts, [0u8; 7]);
        assert_eq!(supervisor.configuration.format, 0);
    }

    #[test]
    fn release_mode_owners_with_null_globals_is_noop() {
        let _guard = g_PlatformTestLock
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        unsafe {
            let prev_game = crate::GameManager::g_GameManager;
            let prev_front = crate::SupervisorModes::g_FrontEndControllerView;
            let prev_startup = g_StartupWorker;
            let prev_ending = crate::SupervisorModes::g_EndingView;
            let prev_replay = g_ReplayManager;

            crate::GameManager::g_GameManager = null_mut();
            crate::SupervisorModes::g_FrontEndControllerView = null_mut();
            g_StartupWorker = null_mut();
            crate::SupervisorModes::g_EndingView = null_mut();
            g_ReplayManager = null_mut();

            ReleaseModeOwners();

            crate::GameManager::g_GameManager = prev_game;
            crate::SupervisorModes::g_FrontEndControllerView = prev_front;
            g_StartupWorker = prev_startup;
            crate::SupervisorModes::g_EndingView = prev_ending;
            g_ReplayManager = prev_replay;
        }
    }
}
