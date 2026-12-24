// Port of Main.hpp (types, enum, inline methods and globals).
//
// Out-of-line methods declared in Main.hpp and implemented in Main.cpp /
// MainLifecycle.cpp (SetNextGameMode, StartModeThread, UpdateGameMode,
// ReleaseGame, LeaveLock, OnUpdate, GameWindowView::*, MainSupervisorView
// constructor, MainAllocationRegistryView constructor/destructor, ...) are
// intentionally not ported in this header batch. MainSupervisorView::
// MatchDebugRecord lives in MainDebugRecords.rs.

use core::ffi::c_void;
use core::ptr::null_mut;

use crate::AnmManager::{AnmMatrixView, AnmRenderManagerView, AnmViewportOwnerView, AnmViewportView};
use crate::GameConfiguration::GameConfigurationView;
use crate::Platform::{
    CRITICAL_SECTION, HANDLE, HINSTANCE, HWND, LARGE_INTEGER, LPARAM, LRESULT, UINT, WPARAM,
};
use crate::ScriptViewerWorker::ScriptViewerWorkerView;

// D3d9ClearRectView is shared with D3d9View.hpp's port.
pub use crate::D3d9View::D3d9ClearRectView;

// Forward declarations from Main.hpp. Full definitions live in Startup.hpp
// and Midi.hpp (not ported yet); kept opaque here so MainSupervisorView can be
// compiled now. Consolidate with Startup.rs / Midi.rs when those are ported.
pub struct StartupWorkerView;
pub struct MidiTimerView;

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum MainRenderResult {
    MAIN_RENDER_KEEP_RUNNING = 0,
    MAIN_RENDER_EXIT = 1,
    MAIN_RENDER_RESTART = 2,
    MAIN_RENDER_ERROR = -1,
}

// ---------------------------------------------------------------------------
// D3D9 interface/device views used by Main.cpp
// ---------------------------------------------------------------------------

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MainD3d9DisplayModeView {
    pub width: u32,
    pub height: u32,
    pub refreshRate: u32,
    pub format: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MainD3d9PresentParametersView {
    pub backBufferWidth: u32,
    pub backBufferHeight: u32,
    pub backBufferFormat: u32,
    pub backBufferCount: u32,
    pub multiSampleType: u32,
    pub multiSampleQuality: u32,
    pub swapEffect: u32,
    pub deviceWindow: HWND,
    pub windowed: i32,
    pub enableAutoDepthStencil: i32,
    pub autoDepthStencilFormat: u32,
    pub flags: u32,
    pub fullScreenRefreshRate: u32,
    pub presentationInterval: u32,
}

impl MainD3d9PresentParametersView {
    pub const fn new() -> Self {
        Self {
            backBufferWidth: 0,
            backBufferHeight: 0,
            backBufferFormat: 0,
            backBufferCount: 0,
            multiSampleType: 0,
            multiSampleQuality: 0,
            swapEffect: 0,
            deviceWindow: 0,
            windowed: 0,
            enableAutoDepthStencil: 0,
            autoDepthStencilFormat: 0,
            flags: 0,
            fullScreenRefreshRate: 0,
            presentationInterval: 0,
        }
    }
}

pub type MainD3d9Release = Option<unsafe extern "system" fn(*mut c_void) -> u32>;
pub type MainD3d9GetAdapterDisplayMode = Option<
    unsafe extern "system" fn(
        d3d: *mut MainD3d9InterfaceView,
        adapter: u32,
        displayMode: *mut MainD3d9DisplayModeView,
    ) -> i32,
>;
pub type MainD3d9CheckDeviceFormat = Option<
    unsafe extern "system" fn(
        d3d: *mut MainD3d9InterfaceView,
        adapter: u32,
        deviceType: u32,
        adapterFormat: u32,
        usage: u32,
        resourceType: u32,
        checkFormat: u32,
    ) -> i32,
>;
pub type MainD3d9CreateDevice = Option<
    unsafe extern "system" fn(
        d3d: *mut MainD3d9InterfaceView,
        adapter: u32,
        deviceType: u32,
        focusWindow: HWND,
        behaviorFlags: u32,
        presentParameters: *mut MainD3d9PresentParametersView,
        device: *mut *mut MainD3d9DeviceView,
    ) -> i32,
>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MainD3d9InterfaceVtableView {
    pub QueryInterface: *mut c_void,
    pub AddRef: *mut c_void,
    pub Release: MainD3d9Release,
    pub slots0CTo1C: [*mut c_void; 5],
    pub GetAdapterDisplayMode: MainD3d9GetAdapterDisplayMode,
    pub slot24: *mut c_void,
    pub CheckDeviceFormat: MainD3d9CheckDeviceFormat,
    pub slots2CTo3C: [*mut c_void; 5],
    pub CreateDevice: MainD3d9CreateDevice,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MainD3d9InterfaceView {
    pub vtable: *mut MainD3d9InterfaceVtableView,
}

pub type MainD3d9DeviceCall014 =
    Option<unsafe extern "system" fn(device: *mut MainD3d9DeviceView) -> i32>;

pub type MainD3d9TestCooperativeLevel =
    Option<unsafe extern "system" fn(device: *mut MainD3d9DeviceView) -> i32>;
pub type MainD3d9GetDeviceCaps =
    Option<unsafe extern "system" fn(device: *mut MainD3d9DeviceView, caps: *mut c_void) -> i32>;
pub type MainD3d9Reset = Option<
    unsafe extern "system" fn(
        device: *mut MainD3d9DeviceView,
        presentParameters: *mut MainD3d9PresentParametersView,
    ) -> i32,
>;
pub type MainD3d9Present = Option<
    unsafe extern "system" fn(
        device: *mut MainD3d9DeviceView,
        sourceRectangle: *const c_void,
        destinationRectangle: *const c_void,
        destinationWindow: HWND,
        dirtyRegion: *const c_void,
    ) -> i32,
>;
pub type MainD3d9BeginScene =
    Option<unsafe extern "system" fn(device: *mut MainD3d9DeviceView) -> i32>;
pub type MainD3d9EndScene =
    Option<unsafe extern "system" fn(device: *mut MainD3d9DeviceView) -> i32>;
pub type MainD3d9Clear = Option<
    unsafe extern "system" fn(
        device: *mut MainD3d9DeviceView,
        count: u32,
        rectangles: *const D3d9ClearRectView,
        flags: u32,
        color: u32,
        z: f32,
        stencil: u32,
    ) -> i32,
>;
pub type MainD3d9SetTransform = Option<
    unsafe extern "system" fn(
        device: *mut MainD3d9DeviceView,
        state: u32,
        matrix: *const c_void,
    ) -> i32,
>;
pub type MainD3d9SetViewport = Option<
    unsafe extern "system" fn(
        device: *mut MainD3d9DeviceView,
        viewport: *const AnmViewportView,
    ) -> i32,
>;
pub type MainD3d9GetViewport = Option<
    unsafe extern "system" fn(
        device: *mut MainD3d9DeviceView,
        viewport: *mut AnmViewportView,
    ) -> i32,
>;
pub type MainD3d9SetRenderState = Option<
    unsafe extern "system" fn(device: *mut MainD3d9DeviceView, state: u32, value: u32) -> i32,
>;
pub type MainD3d9SetTexture = Option<
    unsafe extern "system" fn(
        device: *mut MainD3d9DeviceView,
        stage: u32,
        texture: *mut c_void,
    ) -> i32,
>;
pub type MainD3d9SetTextureStageState = Option<
    unsafe extern "system" fn(
        device: *mut MainD3d9DeviceView,
        stage: u32,
        state: u32,
        value: u32,
    ) -> i32,
>;
pub type MainD3d9SetSamplerState = Option<
    unsafe extern "system" fn(
        device: *mut MainD3d9DeviceView,
        sampler: u32,
        state: u32,
        value: u32,
    ) -> i32,
>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MainD3d9DeviceVtableView {
    pub QueryInterface: *mut c_void,
    pub AddRef: *mut c_void,
    pub Release: MainD3d9Release,
    pub TestCooperativeLevel: MainD3d9TestCooperativeLevel,
    pub slot010: *mut c_void,
    pub Call014: MainD3d9DeviceCall014,
    pub slot018: *mut c_void,
    pub GetDeviceCaps: MainD3d9GetDeviceCaps,
    pub slots020To03C: [*mut c_void; 8],
    pub Reset: MainD3d9Reset,
    pub Present: MainD3d9Present,
    pub slots048To0A0: [*mut c_void; 23],
    pub BeginScene: MainD3d9BeginScene,
    pub EndScene: MainD3d9EndScene,
    pub Clear: MainD3d9Clear,
    pub SetTransform: MainD3d9SetTransform,
    pub slots0B4To0B8: [*mut c_void; 2],
    pub SetViewport: MainD3d9SetViewport,
    pub GetViewport: MainD3d9GetViewport,
    pub slots0C4To0E0: [*mut c_void; 8],
    pub SetRenderState: MainD3d9SetRenderState,
    pub slots0E8To100: [*mut c_void; 7],
    pub SetTexture: MainD3d9SetTexture,
    pub slot108: *mut c_void,
    pub SetTextureStageState: MainD3d9SetTextureStageState,
    pub slot110: *mut c_void,
    pub SetSamplerState: MainD3d9SetSamplerState,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MainD3d9DeviceView {
    pub vtable: *mut MainD3d9DeviceVtableView,
}

// ---------------------------------------------------------------------------
// GameWindowView
// ---------------------------------------------------------------------------

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GameWindowView {
    pub window: HWND,
    pub windowIsClosing: i32,
    pub instance: HINSTANCE,
    pub windowIsActive: i32,
    pub windowIsInactive: i32,
    pub framesSinceRedraw: i8,
    pub padding015: [u8; 3],
    pub performanceFrequency: LARGE_INTEGER,
    pub performanceStart: LARGE_INTEGER,
    pub usesRelativePath: u8,
    pub unknown029: [u8; 3],
    pub screenSaveActive: i32,
    pub lowPowerActive: i32,
    pub powerOffActive: i32,
    pub currentTimestamp: f64,
    pub lastTimestamp: f64,
    pub lastFrameTime: f64,
    pub timeOrigin: f64,
}

impl GameWindowView {
    // Zero placeholder for the static global; GameWindowView methods are
    // implemented in Main.cpp and are not ported in this batch.
    pub const fn zeroed() -> Self {
        Self {
            window: 0,
            windowIsClosing: 0,
            instance: 0,
            windowIsActive: 0,
            windowIsInactive: 0,
            framesSinceRedraw: 0,
            padding015: [0; 3],
            performanceFrequency: LARGE_INTEGER::new(),
            performanceStart: LARGE_INTEGER::new(),
            usesRelativePath: 0,
            unknown029: [0; 3],
            screenSaveActive: 0,
            lowPowerActive: 0,
            powerOffActive: 0,
            currentTimestamp: 0.0,
            lastTimestamp: 0.0,
            lastFrameTime: 0.0,
            timeOrigin: 0.0,
        }
    }
}

// ---------------------------------------------------------------------------
// Input / camera views
// ---------------------------------------------------------------------------

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MainInputVtableView {
    pub slots000To004: [*mut c_void; 2],
    pub Release: Option<unsafe extern "system" fn(object: *mut MainInputObjectView) -> u32>,
    pub slots00CTo01C: [*mut c_void; 5],
    pub Call020: Option<unsafe extern "system" fn(object: *mut MainInputObjectView) -> i32>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MainInputObjectView {
    pub vtable: *mut MainInputVtableView,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MainInputCapabilitiesView {
    pub size: u32,
    pub fields004: [u8; 0x28],
}

impl MainInputCapabilitiesView {
    pub const fn new() -> Self {
        Self {
            size: 0,
            fields004: [0; 0x28],
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MainCameraRecordView {
    pub prefix: AnmViewportOwnerView,
    pub unknown0E4: u32,
    pub screenShakeX: f32,
    pub screenShakeY: f32,
    pub unknown0F0: [u8; 0x28],
}

impl MainCameraRecordView {
    pub const fn new() -> Self {
        Self {
            prefix: AnmViewportOwnerView::new(),
            unknown0E4: 0,
            screenShakeX: 0.0,
            screenShakeY: 0.0,
            unknown0F0: [0; 0x28],
        }
    }
}

// ---------------------------------------------------------------------------
// MainSupervisorView
// ---------------------------------------------------------------------------

// Temporary bridge for AnmManager.hpp's AnmRenderManagerView::FlushVertexBuffer,
// which is implemented in AnmManager.cpp and not yet present in AnmManager.rs
// (owned by the ANM agent). A trait method avoids adding a conflicting inherent
// impl from Main.rs; if AnmManager.rs later gains the inherent method, Rust
// method resolution prefers it and this stub can be removed.
trait AnmRenderManagerFlushVertexBufferStub {
    fn FlushVertexBuffer(&mut self);
}

impl AnmRenderManagerFlushVertexBufferStub for AnmRenderManagerView {
    fn FlushVertexBuffer(&mut self) {
        todo!("AnmManager.cpp: AnmRenderManagerView::FlushVertexBuffer not ported yet")
    }
}

#[repr(C)]
pub struct MainSupervisorView {
    pub instance: HINSTANCE,
    pub d3dInterface: *mut MainD3d9InterfaceView,
    pub d3dDevice: *mut MainD3d9DeviceView,
    pub inputInterface: *mut MainInputObjectView,
    pub inputDevice0: *mut MainInputObjectView,
    pub inputDevice1: *mut MainInputObjectView,
    pub unknown018: [u8; 4],
    pub padCapabilities: MainInputCapabilitiesView,
    pub gameWindow: HWND,
    pub viewMatrix: AnmMatrixView,
    pub projectionMatrix: AnmMatrixView,
    pub viewport: AnmViewportView,
    pub presentParameters: MainD3d9PresentParametersView,
    pub timerOwner: *mut MidiTimerView,
    pub configuration: GameConfigurationView,
    pub cameraRecords: [MainCameraRecordView; 2],
    pub activeViewport: *mut AnmViewportOwnerView,
    pub viewportConfigured: i32,
    pub currentGameMode: i32,
    pub nextGameMode: i32,
    pub previousGameMode: i32,
    pub unknown398: u32,
    pub newGameSession: i32,
    pub unknown3A0: [u8; 0x00C],
    pub screenTransitionCountdown: i32,
    pub unknown3B0: [u8; 0x004],
    pub disableVsync: i32,
    pub couldSetRefreshRate: i32,
    pub lastRenderTime: i32,
    pub musicOwner: *mut c_void,
    pub unknown3C4: [u8; 0x008],
    pub flags: u32,
    pub unknown3D0: [u8; 0x008],
    pub d3dCaps: [u8; 0x130],
    pub unknown508: [u8; 0x124],
    pub modeWorker: ScriptViewerWorkerView,
    pub updateGate: i32,
    pub criticalSections: [CRITICAL_SECTION; 7],
    pub criticalSectionLockCounts: [u8; 7],
    pub unknown6FB: [u8; 0x055],
    pub cachedFogEnabled: u32,
    pub unknown754: [u8; 0x00C],
    pub bufferBytes760: u32,
    pub buffer764: *mut c_void,
    pub startupWorker: *mut StartupWorkerView,
    pub unknown76C: [u8; 0x00C],
    pub lastFrameDuration: f64,
    pub clearColor: u32,
}

impl MainSupervisorView {
    // Zero placeholder for the static global (and tests). The real
    // MainSupervisorView() constructor is in MainLifecycle.cpp (memset + flags
    // |= 0x140) and is not ported in this batch.
    pub const fn zeroed() -> Self {
        Self {
            instance: 0,
            d3dInterface: null_mut(),
            d3dDevice: null_mut(),
            inputInterface: null_mut(),
            inputDevice0: null_mut(),
            inputDevice1: null_mut(),
            unknown018: [0; 4],
            padCapabilities: MainInputCapabilitiesView::new(),
            gameWindow: 0,
            viewMatrix: AnmMatrixView::new(),
            projectionMatrix: AnmMatrixView::new(),
            viewport: AnmViewportView::new(),
            presentParameters: MainD3d9PresentParametersView::new(),
            timerOwner: null_mut(),
            configuration: GameConfigurationView::new(),
            cameraRecords: [MainCameraRecordView::new(); 2],
            activeViewport: null_mut(),
            viewportConfigured: 0,
            currentGameMode: 0,
            nextGameMode: 0,
            previousGameMode: 0,
            unknown398: 0,
            newGameSession: 0,
            unknown3A0: [0; 0x00C],
            screenTransitionCountdown: 0,
            unknown3B0: [0; 0x004],
            disableVsync: 0,
            couldSetRefreshRate: 0,
            lastRenderTime: 0,
            musicOwner: null_mut(),
            unknown3C4: [0; 0x008],
            flags: 0,
            unknown3D0: [0; 0x008],
            d3dCaps: [0; 0x130],
            unknown508: [0; 0x124],
            modeWorker: ScriptViewerWorkerView::new(),
            updateGate: 0,
            criticalSections: [CRITICAL_SECTION::new(); 7],
            criticalSectionLockCounts: [0; 7],
            unknown6FB: [0; 0x055],
            cachedFogEnabled: 0,
            unknown754: [0; 0x00C],
            bufferBytes760: 0,
            buffer764: null_mut(),
            startupWorker: null_mut(),
            unknown76C: [0; 0x00C],
            lastFrameDuration: 0.0,
            clearColor: 0,
        }
    }

    pub fn SetFogEnabled(&mut self, value: u32) {
        if self.cachedFogEnabled != value {
            unsafe {
                let manager = crate::AnmManager::g_AnmRenderManagerView;
                if !manager.is_null() {
                    (*manager).FlushVertexBuffer();
                }
            }
            self.cachedFogEnabled = value;
            unsafe {
                let device = self.d3dDevice;
                if !device.is_null() {
                    let vtable = (*device).vtable;
                    if !vtable.is_null() {
                        if let Some(set_render_state) = (*vtable).SetRenderState {
                            set_render_state(device, 28, value);
                        }
                    }
                }
            }
        }
    }
}

// ---------------------------------------------------------------------------
// MainAllocationRegistryView
// ---------------------------------------------------------------------------

#[repr(C)]
pub struct MainAllocationRegistryView {
    pub entries: [*mut c_void; 0x2800],
    pub hasEntries: i32,
}

// ---------------------------------------------------------------------------
// Header-declared globals (zero/null placeholders; real initialization belongs
// to Main.cpp / MainLifecycle.cpp / ProductData).
// ---------------------------------------------------------------------------

pub static mut g_GameWindowView: GameWindowView = GameWindowView::zeroed();
pub static mut g_MainSupervisorView: MainSupervisorView = MainSupervisorView::zeroed();
pub static mut g_MainAllocationRegistry: *mut MainAllocationRegistryView = null_mut();
pub static mut g_MainSoundOwner: [u8; 0x52d0] = [0; 0x52d0];
pub static mut g_MainExclusiveMutex: HANDLE = 0;
pub static mut g_MainInputEdges: u16 = 0;
pub static mut g_MainExecutableChecksum: u32 = 0;
pub static mut g_MainExecutableSize: u32 = 0;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn main_header_view_sizes() {
        assert_eq!(core::mem::size_of::<MainD3d9DisplayModeView>(), 16);
        assert_eq!(core::mem::size_of::<MainInputCapabilitiesView>(), 0x2c);
        assert_eq!(core::mem::size_of::<MainCameraRecordView>(), 0x118);
        assert_eq!(core::mem::size_of::<LARGE_INTEGER>(), 8);
    }

    #[test]
    fn set_fog_enabled_noop_when_cache_matches() {
        let mut supervisor = MainSupervisorView::zeroed();
        supervisor.cachedFogEnabled = 1;
        // Value already cached: inline body must not flush the vertex buffer
        // (the FlushVertexBuffer stub is todo!()) and must keep the cache.
        supervisor.SetFogEnabled(1);
        assert_eq!(supervisor.cachedFogEnabled, 1);
    }

    #[test]
    fn render_result_values() {
        assert_eq!(MainRenderResult::MAIN_RENDER_KEEP_RUNNING as i32, 0);
        assert_eq!(MainRenderResult::MAIN_RENDER_EXIT as i32, 1);
        assert_eq!(MainRenderResult::MAIN_RENDER_RESTART as i32, 2);
        assert_eq!(MainRenderResult::MAIN_RENDER_ERROR as i32, -1);
    }
}
