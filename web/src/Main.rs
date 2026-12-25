// Port of Main.hpp (types, enum, inline methods and globals) plus Main.cpp
// (WinMain, GameWindowView::*, FpsCounterView, MainAllocationRegistryView,
// screenshot helpers and platform shims).
//
// Methods owned by other files are intentionally NOT duplicated here:
//   - MainSupervisorView::new / ReleaseGame (MainLifecycle.rs)
//   - MainSupervisorView::StartModeThread (GameManagerLifecycle.rs)
//   - MainSupervisorView::LeaveLock / UpdateGameMode / OnUpdate (SupervisorModes.rs)
//   - MainSupervisorView::MatchDebugRecord (MainDebugRecords.rs)
//
// Win32/D3D9/DirectInput/COM APIs do not exist in the browser. Local minimal
// shims live at the bottom of this file (no real Win32); time comes from
// Platform::now_ms(). D3D9 calls still go through the vtable views so a future
// Renderer can supply the real device.

use core::ffi::c_void;
use core::ptr::{null, null_mut};

use crate::AnmManager::{
    AnmFloat3View, AnmMatrixView, AnmRenderManagerView, AnmViewportOwnerView, AnmViewportView,
};
use crate::Chain::ChainElem;
use crate::D3d9View::{D3d9DeviceView, D3d9LockedRectView, D3d9SurfaceView};
use crate::GameConfiguration::GameConfigurationView;
use crate::GameErrorContext::g_GameErrorContext;
use crate::Platform::{
    self, CRITICAL_SECTION, HANDLE, HINSTANCE, HWND, LARGE_INTEGER, LPARAM, LRESULT, STARTUPINFOA,
    UINT, WPARAM,
};
use crate::ReplayTimingSource::{g_ReplayTimingSource, ReplayTimingSource};
use crate::ScriptViewerWorker::ScriptViewerWorkerView;

// D3d9ClearRectView is shared with D3d9View.hpp's port.
pub use crate::D3d9View::D3d9ClearRectView;

// StartupWorkerView is defined in Startup.rs (consolidated re-export).
// MidiTimerView / MidiOutputView are owned by Midi.rs.
pub use crate::Midi::{MidiOutputView, MidiTimerView};
pub use crate::Startup::StartupWorkerView;

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum MainRenderResult {
    MAIN_RENDER_KEEP_RUNNING = 0,
    MAIN_RENDER_EXIT = 1,
    MAIN_RENDER_RESTART = 2,
    MAIN_RENDER_ERROR = -1,
}

// C++ unscoped enum constants are visible unqualified; mirror that here.
pub const MAIN_RENDER_KEEP_RUNNING: i32 = MainRenderResult::MAIN_RENDER_KEEP_RUNNING as i32;
pub const MAIN_RENDER_EXIT: i32 = MainRenderResult::MAIN_RENDER_EXIT as i32;
pub const MAIN_RENDER_RESTART: i32 = MainRenderResult::MAIN_RENDER_RESTART as i32;
pub const MAIN_RENDER_ERROR: i32 = MainRenderResult::MAIN_RENDER_ERROR as i32;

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
        // Both Main screen camera records start as full 640x480 viewports;
        // GameWindowView::Render and the ANM screen-layer callbacks install
        // cameraRecords[1]/[0] viewports before drawing each frame.
        let mut prefix = AnmViewportOwnerView::new();
        prefix.viewport.x = 0;
        prefix.viewport.y = 0;
        prefix.viewport.width = 640;
        prefix.viewport.height = 480;
        prefix.viewport.minZ = 0.0;
        prefix.viewport.maxZ = 1.0;
        Self {
            prefix,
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

// AnmRenderManagerView::FlushVertexBuffer is implemented in AnmManager.rs.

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

// ---------------------------------------------------------------------------
// Main.cpp constants (MainD3d9Constants / MainSupervisorFlags)
// ---------------------------------------------------------------------------

pub struct MainD3d9Constants;
impl MainD3d9Constants {
    pub const MAIN_D3D_SDK_VERSION: u32 = 0x20;
    pub const MAIN_D3D_DEVICE_HAL: u32 = 1;
    pub const MAIN_D3D_DEVICE_REF: u32 = 2;
    pub const MAIN_D3D_CREATE_SOFTWARE_VERTEXPROCESSING: u32 = 0x20;
    pub const MAIN_D3D_CREATE_HARDWARE_VERTEXPROCESSING: u32 = 0x40;
    pub const MAIN_D3D_FORMAT_X8R8G8B8: u32 = 0x16;
    pub const MAIN_D3D_FORMAT_R5G6B5: u32 = 0x17;
    pub const MAIN_D3D_FORMAT_A8R8G8B8: u32 = 0x15;
    pub const MAIN_D3D_FORMAT_D16: u32 = 0x50;
    pub const MAIN_D3D_RESOURCE_TEXTURE: u32 = 3;
    pub const MAIN_D3D_SWAP_DISCARD: u32 = 1;
    pub const MAIN_D3D_SWAP_COPY: u32 = 3;
    pub const MAIN_D3D_PRESENT_LOCKABLE_BACKBUFFER: u32 = 1;
    pub const MAIN_D3D_PRESENT_INTERVAL_ONE: u32 = 1;
    pub const MAIN_D3D_PRESENT_INTERVAL_IMMEDIATE: u32 = 0x8000_0000;
    pub const MAIN_D3D_TRANSFORM_VIEW: u32 = 2;
    pub const MAIN_D3D_TRANSFORM_PROJECTION: u32 = 3;
}

pub const MAIN_D3D_SDK_VERSION: u32 = MainD3d9Constants::MAIN_D3D_SDK_VERSION;
pub const MAIN_D3D_DEVICE_HAL: u32 = MainD3d9Constants::MAIN_D3D_DEVICE_HAL;
pub const MAIN_D3D_DEVICE_REF: u32 = MainD3d9Constants::MAIN_D3D_DEVICE_REF;
pub const MAIN_D3D_CREATE_SOFTWARE_VERTEXPROCESSING: u32 =
    MainD3d9Constants::MAIN_D3D_CREATE_SOFTWARE_VERTEXPROCESSING;
pub const MAIN_D3D_CREATE_HARDWARE_VERTEXPROCESSING: u32 =
    MainD3d9Constants::MAIN_D3D_CREATE_HARDWARE_VERTEXPROCESSING;
pub const MAIN_D3D_FORMAT_X8R8G8B8: u32 = MainD3d9Constants::MAIN_D3D_FORMAT_X8R8G8B8;
pub const MAIN_D3D_FORMAT_R5G6B5: u32 = MainD3d9Constants::MAIN_D3D_FORMAT_R5G6B5;
pub const MAIN_D3D_FORMAT_A8R8G8B8: u32 = MainD3d9Constants::MAIN_D3D_FORMAT_A8R8G8B8;
pub const MAIN_D3D_FORMAT_D16: u32 = MainD3d9Constants::MAIN_D3D_FORMAT_D16;
pub const MAIN_D3D_RESOURCE_TEXTURE: u32 = MainD3d9Constants::MAIN_D3D_RESOURCE_TEXTURE;
pub const MAIN_D3D_SWAP_DISCARD: u32 = MainD3d9Constants::MAIN_D3D_SWAP_DISCARD;
pub const MAIN_D3D_SWAP_COPY: u32 = MainD3d9Constants::MAIN_D3D_SWAP_COPY;
pub const MAIN_D3D_PRESENT_LOCKABLE_BACKBUFFER: u32 =
    MainD3d9Constants::MAIN_D3D_PRESENT_LOCKABLE_BACKBUFFER;
pub const MAIN_D3D_PRESENT_INTERVAL_ONE: u32 = MainD3d9Constants::MAIN_D3D_PRESENT_INTERVAL_ONE;
pub const MAIN_D3D_PRESENT_INTERVAL_IMMEDIATE: u32 =
    MainD3d9Constants::MAIN_D3D_PRESENT_INTERVAL_IMMEDIATE;
pub const MAIN_D3D_TRANSFORM_VIEW: u32 = MainD3d9Constants::MAIN_D3D_TRANSFORM_VIEW;
pub const MAIN_D3D_TRANSFORM_PROJECTION: u32 = MainD3d9Constants::MAIN_D3D_TRANSFORM_PROJECTION;

pub struct MainSupervisorFlags;
impl MainSupervisorFlags {
    pub const MAIN_FLAG_HARDWARE_VERTEX_PROCESSING: u32 = 0x001;
    pub const MAIN_FLAG_LOCKABLE_BACKBUFFER: u32 = 0x002;
    pub const MAIN_FLAG_32BIT_TEXTURES: u32 = 0x004;
    pub const MAIN_FLAG_DEVICE_NEEDS_RESET: u32 = 0x010;
    pub const MAIN_FLAG_NO_STARTUP_TITLE: u32 = 0x040;
    pub const MAIN_FLAG_CLOSE_REQUESTED: u32 = 0x080;
}

pub const MAIN_FLAG_HARDWARE_VERTEX_PROCESSING: u32 =
    MainSupervisorFlags::MAIN_FLAG_HARDWARE_VERTEX_PROCESSING;
pub const MAIN_FLAG_LOCKABLE_BACKBUFFER: u32 =
    MainSupervisorFlags::MAIN_FLAG_LOCKABLE_BACKBUFFER;
pub const MAIN_FLAG_32BIT_TEXTURES: u32 = MainSupervisorFlags::MAIN_FLAG_32BIT_TEXTURES;
pub const MAIN_FLAG_DEVICE_NEEDS_RESET: u32 = MainSupervisorFlags::MAIN_FLAG_DEVICE_NEEDS_RESET;
pub const MAIN_FLAG_NO_STARTUP_TITLE: u32 = MainSupervisorFlags::MAIN_FLAG_NO_STARTUP_TITLE;
pub const MAIN_FLAG_CLOSE_REQUESTED: u32 = MainSupervisorFlags::MAIN_FLAG_CLOSE_REQUESTED;

// Win32 message / dialog / power constants used by Main.cpp.
pub const ERROR_ALREADY_EXISTS: u32 = 183;
pub const WM_LBUTTONDOWN: UINT = 0x0201;
pub const MM_MOM_DONE: UINT = 0x03BD;
pub const WM_SETCURSOR: UINT = 0x0020;
pub const WM_CLOSE: UINT = 0x0010;
pub const WM_ERASEBKGND: UINT = 0x0014;
pub const WM_ACTIVATEAPP: UINT = 0x001C;
pub const WM_SYSCOMMAND: UINT = 0x0112;
pub const SC_MINIMIZE: WPARAM = 0xF020;
pub const SC_RESTORE: WPARAM = 0xF120;
pub const WS_OVERLAPPEDWINDOW: u32 = 0x00CF_0000;
pub const WS_VISIBLE: u32 = 0x1000_0000;
pub const WS_MINIMIZEBOX: u32 = 0x0002_0000;
pub const WS_SYSMENU: u32 = 0x0008_0000;
pub const SW_HIDE: i32 = 0;
pub const PM_REMOVE: u32 = 0x0001;
pub const SM_CXDLGFRAME: i32 = 7;
pub const SM_CYDLGFRAME: i32 = 8;
pub const SM_CYCAPTION: i32 = 4;
pub const IDC_ARROW: usize = 32512;
pub const BLACK_BRUSH: i32 = 4;
pub const WM_INITDIALOG: UINT = 0x0110;
pub const WM_COMMAND: UINT = 0x0111;
pub const BM_SETCHECK: UINT = 0x00F1;
pub const BST_CHECKED: u32 = 1;
pub const IDYES: isize = 6;
pub const IDNO: isize = 7;
pub const SPI_GETSCREENSAVEACTIVE: u32 = 0x0010;
pub const SPI_SETSCREENSAVEACTIVE: u32 = 0x0011;
pub const SPI_GETLOWPOWERACTIVE: u32 = 0x0053;
pub const SPI_SETLOWPOWERACTIVE: u32 = 0x0054;
pub const SPI_GETPOWEROFFACTIVE: u32 = 0x0055;
pub const SPI_SETPOWEROFFACTIVE: u32 = 0x0056;
pub const SPIF_SENDCHANGE: u32 = 0x0002;
pub const BI_RGB: u32 = 0;

// ---------------------------------------------------------------------------
// Main.cpp strings (decoded from ProductData.asm Shift-JIS to UTF-8)
// ---------------------------------------------------------------------------

pub static g_MainWindowTitle: &str = "東方風神録　〜 Mountain of Faith. ver 1.00a";
pub static g_MainStartupLog: &str =
    "東方動作記録 --------------------------------------------- \r\n";
pub static g_MainRestartLog: &str =
    "再起動を要するオプションが変更されたので再起動します\r\n";
pub static g_MainAlreadyRunningError: &str = "二つは起動できません\r\n";
pub static g_MainD3dCreateError: &str =
    "Direct3D オブジェクトは何故か作成出来なかった\r\n";
pub static g_MainD3d32BitLog: &str = "初回起動、画面を 32Bits で初期化しました\r\n";
pub static g_MainD3dRefresh60Log: &str = "リフレッシュレートを60Hzに変更を試みます\r\n";
pub static g_MainD3dImmediateLog: &str = "VSync非同期可能かどうかを試みます\r\n";
pub static g_MainD3dHardwareLog: &str = "T&L HAL で動作しま〜す\r\n";
pub static g_MainD3dSoftwareLog: &str = "HAL で動作します\r\n";
pub static g_MainD3dReferenceLog: &str =
    "REF で動作しますが、重すぎて恐らくゲームになりません...\r\n";
pub static g_MainD3dHardwareUnavailableLog: &str =
    "T&L HAL は使用できないようです\r\n";
pub static g_MainD3dSoftwareUnavailableLog: &str = "HAL も使用できないようです\r\n";
pub static g_MainD3dRefreshFailedLog: &str = "リフレッシュレートが変更できません\r\n";
pub static g_MainD3dImmediateFailedLog: &str =
    "非同期更新も行えません。一番汚いモードに変更します\r\n";
pub static g_MainD3dFatalError: &str =
    "Direct3D の初期化に失敗、これではゲームは出来ません\r\n";
pub static g_MainD3dTextureOperationWarning: &str =
    "D3DTEXOPCAPS_ADD をサポートしていません、色加算エミュレートモードで動作します\r\n";
pub static g_MainD3dTextureSizeWarning: &str =
    "512 以上のテクスチャをサポートしていません。殆どの絵がボケて表示されます。\r\n";
pub static g_MainD3dTextureFormatWarning: &str =
    "D3DFMT_A8R8G8B8 をサポートしていません、減色モードで動作します\r\n";
pub static g_MainScreenshotUnexpectedFormat: &str = "error ? .\\src\\game\\mother.cpp\r\n";
pub static g_MainScreenshotAllocationError: &str = "snapShotScreen : 確保しくり\r\n";
pub static g_MainScreenshot16BitUnsupported: &str = "16bit は取り込めない\r\n";

// ---------------------------------------------------------------------------
// Screenshot / capture local views and Win32 GDI structs
// ---------------------------------------------------------------------------

// BITMAPFILEHEADER is packed to 2 bytes on Win32 (sizeof == 14).
#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct BITMAPFILEHEADER {
    pub bfType: u16,
    pub bfSize: u32,
    pub bfReserved1: u16,
    pub bfReserved2: u16,
    pub bfOffBits: u32,
}

impl BITMAPFILEHEADER {
    pub const fn new() -> Self {
        Self {
            bfType: 0,
            bfSize: 0,
            bfReserved1: 0,
            bfReserved2: 0,
            bfOffBits: 0,
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BITMAPINFOHEADER {
    pub biSize: u32,
    pub biWidth: i32,
    pub biHeight: i32,
    pub biPlanes: u16,
    pub biBitCount: u16,
    pub biCompression: u32,
    pub biSizeImage: u32,
    pub biXPelsPerMeter: i32,
    pub biYPelsPerMeter: i32,
    pub biClrUsed: u32,
    pub biClrImportant: u32,
}

impl BITMAPINFOHEADER {
    pub const fn new() -> Self {
        Self {
            biSize: 0,
            biWidth: 0,
            biHeight: 0,
            biPlanes: 0,
            biBitCount: 0,
            biCompression: 0,
            biSizeImage: 0,
            biXPelsPerMeter: 0,
            biYPelsPerMeter: 0,
            biClrUsed: 0,
            biClrImportant: 0,
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RGBQUAD {
    pub rgbBlue: u8,
    pub rgbGreen: u8,
    pub rgbRed: u8,
    pub rgbReserved: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BITMAPINFO {
    pub bmiHeader: BITMAPINFOHEADER,
    pub bmiColors: [RGBQUAD; 1],
}

impl BITMAPINFO {
    pub const fn new() -> Self {
        Self {
            bmiHeader: BITMAPINFOHEADER::new(),
            bmiColors: [RGBQUAD {
                rgbBlue: 0,
                rgbGreen: 0,
                rgbRed: 0,
                rgbReserved: 0,
            }],
        }
    }
}

// Local partial view over g_MainSupervisorView (same offsets as Main.cpp).
#[repr(C)]
pub struct MainScreenshotContextView {
    pub unknown000: [u8; 8],
    pub device: *mut D3d9DeviceView,
    pub unknown00C: [u8; 0xe0],
    pub format: u32,
    pub unknown0F0: [u8; 0x41c],
    pub pending: i32,
    pub fileHeader: BITMAPFILEHEADER,
    pub bitmapInfo: *mut BITMAPINFO,
    pub pixels: *mut u8,
    pub filename: [u8; 256],
}

// Target-observed capture request prefix (0x4c bytes).
#[repr(C)]
pub struct MainAnmCaptureRequestView {
    pub surfaceIndex: i32,
    pub anmIndex: i32,
    pub textureSourceX: i32,
    pub textureSourceY: i32,
    pub textureSourceWidth: i32,
    pub textureSourceHeight: i32,
    pub textureDestinationX: i32,
    pub textureDestinationY: i32,
    pub textureDestinationWidth: i32,
    pub textureDestinationHeight: i32,
    pub textureIndex: i32,
    pub surfaceSourceX: i32,
    pub surfaceSourceY: i32,
    pub surfaceSourceWidth: i32,
    pub surfaceSourceHeight: i32,
    pub surfaceDestinationX: i32,
    pub surfaceDestinationY: i32,
    pub surfaceDestinationWidth: i32,
    pub surfaceDestinationHeight: i32,
}

// ProductData.asm global g_MainScreenshotThreadHandle (unsigned long = u32).
pub static mut g_MainScreenshotThreadHandle: u32 = 0;

// ---------------------------------------------------------------------------
// FpsCounterView (Main.cpp target 0x413350..0x413699)
// ---------------------------------------------------------------------------

#[repr(C, packed(4))]
pub struct FpsSampleGateView {
    pub unknown000: [u8; 0x58],
    pub flags58: u32,
}

#[repr(C, packed(4))]
pub struct FpsCounterView {
    pub unknown000: [u8; 0x0c],
    pub drawElement: *mut ChainElem,
    pub unknown010: [u8; 4],
    pub lastFpsTimestamp: f64,
    pub clockAnomalyCount: i32,
    pub fpsFrameCount: u32,
    pub lagNumerator: f64,
    pub lagDenominator: f64,
    pub currentFps: f32,
    pub unknown038: [u8; 0x54],
}

impl FpsCounterView {
    pub const fn zeroed() -> Self {
        Self {
            unknown000: [0; 0x0c],
            drawElement: null_mut(),
            unknown010: [0; 4],
            lastFpsTimestamp: 0.0,
            clockAnomalyCount: 0,
            fpsFrameCount: 0,
            lagNumerator: 0.0,
            lagDenominator: 0.0,
            currentFps: 0.0,
            unknown038: [0; 0x54],
        }
    }

    // Main.cpp: FpsCounterView::CalculateFps
    pub unsafe fn CalculateFps(&mut self) -> i32 {
        let currentTime = GameWindowView::GetTimestamp();
        let mut lastFpsTimestamp = self.lastFpsTimestamp;
        if lastFpsTimestamp > currentTime {
            lastFpsTimestamp = currentTime;
            self.lastFpsTimestamp = lastFpsTimestamp;
        }

        if currentTime - lastFpsTimestamp >= 0.5 {
            let elapsed = currentTime - lastFpsTimestamp;
            lastFpsTimestamp += elapsed;
            self.lastFpsTimestamp = lastFpsTimestamp;
            let currentFps = (self.fpsFrameCount as f64 / elapsed) as f32;
            self.currentFps = currentFps;

            if currentFps > 65.0f32 {
                self.clockAnomalyCount = self.clockAnomalyCount.wrapping_add(1);
                if self.clockAnomalyCount == 2 {
                    let window = core::ptr::addr_of_mut!(g_GameWindowView);
                    let ts = GameWindowView::GetTimestamp();
                    (*window).lastTimestamp = ts;
                    (*window).currentTimestamp = ts;
                    (*window).lastFrameTime = ts;
                    (*window).timeOrigin = ts;
                } else if self.clockAnomalyCount == 4 {
                    let window = core::ptr::addr_of_mut!(g_GameWindowView);
                    (*window).performanceFrequency.QuadPart = 0;
                    let ts = GameWindowView::GetTimestamp();
                    (*window).lastTimestamp = ts;
                    (*window).currentTimestamp = ts;
                    (*window).lastFrameTime = ts;
                    (*window).timeOrigin = ts;
                    self.clockAnomalyCount = 0;
                }
            } else {
                self.clockAnomalyCount = 0;
            }

            let gate = g_FpsSampleGateView;
            if !gate.is_null() {
                if ((*gate).flags58 & 0x14) == 0 {
                    self.lagDenominator += 60.0;
                    if currentFps > 57.0f32 {
                        self.lagNumerator += 60.0;
                    } else {
                        self.lagNumerator += currentFps as f64;
                    }
                }
                (*gate).flags58 &= !0x80u32;
            }
            self.fpsFrameCount = 0;
        }
        1
    }

    // Main.cpp: FpsCounterView::DrawFpsCounter
    pub unsafe fn DrawFpsCounter(&mut self) -> i32 {
        self.CalculateFps();
        if g_FpsDisplayMode != 14 {
            let asciiManager = crate::AnmManager::g_AsciiManagerView;
            let fps = self.currentFps;
            if !asciiManager.is_null() {
                let color: u32 = if fps < 30.0f32 {
                    0xff50_50ff
                } else if fps < 40.0f32 {
                    0xffa0_a0ff
                } else {
                    0xffff_ffff
                };
                (*asciiManager).color = color;
                let mut position = AnmFloat3View::from_xyz(590.0, 470.0, 0.0);
                let text = format!("{:2.1}fps", fps);
                (*asciiManager).AddSmallFormatText(&mut position, &text);
                (*asciiManager).color = 0xffff_ffff;
            }
        }
        let supervisor = core::ptr::addr_of!(g_MainSupervisorView);
        self.fpsFrameCount = self
            .fpsFrameCount
            .wrapping_add((*supervisor).configuration.frameskip as u32 + 1u32);
        1
    }
}

// ProductData.asm globals declared extern in Main.cpp.
pub static mut g_FpsSampleGateView: *mut FpsSampleGateView = null_mut();
pub static mut g_FpsDisplayMode: i32 = 0;

// ---------------------------------------------------------------------------
// Win32 / DirectX / COM local shims (web has no real Win32)
// ---------------------------------------------------------------------------

static mut g_MainLastError: u32 = 0;

pub fn GetLastError() -> u32 {
    unsafe { g_MainLastError }
}

// QueryPerformanceCounter/Frequency are mapped to Platform::now_ms() with a
// 1000 Hz (millisecond) tick frequency.
pub const MAIN_QPC_FREQUENCY: i64 = 1000;

pub unsafe fn QueryPerformanceFrequency(out: &mut LARGE_INTEGER) -> i32 {
    out.QuadPart = MAIN_QPC_FREQUENCY;
    1
}

pub unsafe fn QueryPerformanceCounter(out: &mut LARGE_INTEGER) -> i32 {
    out.QuadPart = Platform::now_ms() as i64;
    1
}

pub fn timeGetTime() -> u32 {
    // Wrap like a 32-bit DWORD; f64->u32 in Rust saturates, so truncate via i64.
    (Platform::now_ms() as i64) as u32
}

pub fn timeBeginPeriod(_period: u32) -> u32 {
    0
}

pub fn timeEndPeriod(_period: u32) -> u32 {
    0
}

pub fn Sleep(_milliseconds: u32) {
    // Single-threaded web: no blocking sleep.
}

// Single-instance mutex shim. The browser tab is the only instance; report a
// non-null handle and no ERROR_ALREADY_EXISTS.
pub unsafe fn CreateMutexA(
    _attributes: *mut c_void,
    _initial_owner: i32,
    _name: *const u8,
) -> HANDLE {
    g_MainLastError = 0;
    1
}

pub unsafe fn InitializeCriticalSection(cs: &mut CRITICAL_SECTION) {
    *cs = CRITICAL_SECTION::new();
}

pub unsafe fn DeleteCriticalSection(_cs: &mut CRITICAL_SECTION) {}

// GetModuleFileNameA wrapper: Platform returns empty in the browser, so fall
// back to the canonical "th10.exe" VFS name for checksum/version checks.
pub unsafe fn GetModuleFileNameA(module: usize, buffer: &mut [u8], size: usize) -> u32 {
    let mut name = Platform::GetModuleFileNameA(module);
    if name.is_empty() {
        name = String::from("th10.exe");
    }
    if buffer.is_empty() || size == 0 {
        return 0;
    }
    let bytes = name.as_bytes();
    let capacity = size.min(buffer.len()).saturating_sub(1);
    let copy_len = bytes.len().min(capacity);
    buffer[..copy_len].copy_from_slice(&bytes[..copy_len]);
    buffer[copy_len] = 0;
    copy_len as u32
}

pub unsafe fn GetConsoleTitleA(buffer: &mut [u8], size: usize) -> u32 {
    let len = size.min(buffer.len());
    for byte in buffer[..len].iter_mut() {
        *byte = 0;
    }
    0
}

pub unsafe fn GetStartupInfoA(info: &mut STARTUPINFOA) {
    let cb = info.cb;
    *info = STARTUPINFOA::new();
    info.cb = cb;
    info.lpTitle = null_mut();
}

pub fn GetSystemMetrics(index: i32) -> i32 {
    match index {
        0 => 640, // SM_CXSCREEN
        1 => 480, // SM_CYSCREEN
        SM_CYCAPTION => 19,
        SM_CXDLGFRAME => 4,
        SM_CYDLGFRAME => 4,
        _ => 0,
    }
}

pub fn GetStockObject(_index: i32) -> usize {
    0
}

pub unsafe fn LoadCursorA(_instance: HINSTANCE, _name: *const u8) -> *mut c_void {
    null_mut()
}

#[repr(C)]
pub struct WNDCLASSA {
    pub style: UINT,
    pub lpfnWndProc: Option<unsafe extern "system" fn(HWND, UINT, WPARAM, LPARAM) -> LRESULT>,
    pub cbClsExtra: i32,
    pub cbWndExtra: i32,
    pub hInstance: HINSTANCE,
    pub hIcon: usize,
    pub hCursor: usize,
    pub hbrBackground: usize,
    pub lpszMenuName: *const u8,
    pub lpszClassName: *const u8,
}

impl WNDCLASSA {
    pub const fn new() -> Self {
        Self {
            style: 0,
            lpfnWndProc: None,
            cbClsExtra: 0,
            cbWndExtra: 0,
            hInstance: 0,
            hIcon: 0,
            hCursor: 0,
            hbrBackground: 0,
            lpszMenuName: null(),
            lpszClassName: null(),
        }
    }
}

#[repr(C)]
pub struct MSG {
    pub hwnd: HWND,
    pub message: UINT,
    pub wParam: WPARAM,
    pub lParam: LPARAM,
    pub time: u32,
    pub pt_x: i32,
    pub pt_y: i32,
}

impl MSG {
    pub const fn new() -> Self {
        Self {
            hwnd: 0,
            message: 0,
            wParam: 0,
            lParam: 0,
            time: 0,
            pt_x: 0,
            pt_y: 0,
        }
    }
}

pub unsafe fn RegisterClassA(_windowClass: *const WNDCLASSA) -> u16 {
    1
}

// The browser has no Win32 window: hand out a fixed non-zero fake HWND so
// GameWindowView::CreateGameWindow succeeds and the Renderer/WebBridge can
// present into the DOM canvas instead.
pub const MAIN_FAKE_HWND: HWND = 0x10001;

pub unsafe fn CreateWindowExA(
    _ex_style: u32,
    _class_name: *const u8,
    _window_name: *const u8,
    _style: u32,
    _x: i32,
    _y: i32,
    _width: i32,
    _height: i32,
    _parent: HWND,
    _menu: usize,
    _instance: HINSTANCE,
    _param: *mut c_void,
) -> HWND {
    MAIN_FAKE_HWND
}

pub unsafe fn SendMessageA(
    _window: HWND,
    _message: UINT,
    _wparam: WPARAM,
    _lparam: LPARAM,
) -> LRESULT {
    0
}

pub unsafe fn ShowWindow(_window: HWND, _command: i32) -> i32 {
    1
}

pub unsafe fn MoveWindow(
    _window: HWND,
    _x: i32,
    _y: i32,
    _width: i32,
    _height: i32,
    _repaint: i32,
) -> i32 {
    1
}

pub unsafe fn DestroyWindow(_window: HWND) -> i32 {
    1
}

pub unsafe fn SetForegroundWindow(_window: HWND) -> i32 {
    1
}

pub unsafe fn ShowCursor(_show: i32) -> i32 {
    0
}

pub unsafe fn SetCursor(_cursor: *mut c_void) -> *mut c_void {
    null_mut()
}

pub unsafe fn PeekMessageA(
    _message: *mut MSG,
    _window: HWND,
    _min_filter: UINT,
    _max_filter: UINT,
    _remove: UINT,
) -> i32 {
    // No Win32 message queue in the browser.
    0
}

pub unsafe fn TranslateMessage(_message: *const MSG) -> i32 {
    0
}

pub unsafe fn DispatchMessageA(_message: *const MSG) -> LRESULT {
    0
}

pub unsafe fn DefWindowProcA(
    _window: HWND,
    _message: UINT,
    _wparam: WPARAM,
    _lparam: LPARAM,
) -> LRESULT {
    0
}

pub unsafe fn GetDlgItem(_dialog: HWND, _id: i32) -> HWND {
    0
}

pub unsafe fn IsDlgButtonChecked(_dialog: HWND, _id: i32) -> u32 {
    0
}

pub unsafe fn EndDialog(_dialog: HWND, _result: isize) -> i32 {
    0
}

pub type MainDialogProc =
    Option<unsafe extern "system" fn(HWND, UINT, WPARAM, LPARAM) -> isize>;

pub unsafe fn DialogBoxParamA(
    _instance: HINSTANCE,
    _template_name: *const u8,
    _owner: HWND,
    _dialog_proc: MainDialogProc,
    _init_param: LPARAM,
) -> isize {
    // No configuration dialog in the browser; choose windowed (IDNO != IDYES).
    IDNO
}

pub unsafe fn SystemParametersInfoA(
    action: u32,
    _param: u32,
    pv_param: *mut c_void,
    _win_ini: u32,
) -> i32 {
    // No screen saver / power state in the browser; GET actions report zero.
    match action {
        SPI_GETSCREENSAVEACTIVE | SPI_GETLOWPOWERACTIVE | SPI_GETPOWEROFFACTIVE => {
            if !pv_param.is_null() {
                *(pv_param as *mut i32) = 0;
            }
        }
        _ => {}
    }
    1
}

pub unsafe fn WINNLSEnableIME(_window: HWND, _enable: i32) -> i32 {
    0
}

pub unsafe fn _mkdir(_path: &str) -> i32 {
    // VFS is flat; directory creation is a no-op.
    0
}

pub unsafe fn _beginthread(
    start: unsafe extern "C" fn(*mut c_void),
    _stack_size: u32,
    arg: *mut c_void,
) -> u32 {
    // Single-threaded web: run the screenshot worker synchronously.
    start(arg);
    0
}

// ---------------------------------------------------------------------------
// Minimal software D3D9 device (web bootstrap)
// ---------------------------------------------------------------------------
//
// The browser has no D3D9. Direct3DCreate9 hands out a stub COM interface
// whose CreateDevice() allocates a software device backed by a 640x480 RGBA
// backbuffer: Clear() fills it and Present() forwards it to
// Platform::present_frame(). Renderer.rs (WebGL2) can replace this later
// without touching the game code, which only talks to the vtable views.

const MAIN_SOFTWARE_WIDTH: usize = 640;
const MAIN_SOFTWARE_HEIGHT: usize = 480;

#[repr(C)]
struct MainD3d9SoftwareDevice {
    view: MainD3d9DeviceView,
    _vtable: Box<MainD3d9DeviceVtableView>,
    backbuffer: Vec<u8>,
}

unsafe fn main_d3d_sw_from_device(
    device: *mut MainD3d9DeviceView,
) -> Option<&'static mut MainD3d9SoftwareDevice> {
    if device.is_null() {
        None
    } else {
        Some(&mut *(device as *mut MainD3d9SoftwareDevice))
    }
}

unsafe extern "system" fn main_d3d_interface_release_sw(_this: *mut c_void) -> u32 {
    0
}

unsafe extern "system" fn main_d3d_get_adapter_display_mode_sw(
    _d3d: *mut MainD3d9InterfaceView,
    _adapter: u32,
    display_mode: *mut MainD3d9DisplayModeView,
) -> i32 {
    if !display_mode.is_null() {
        (*display_mode).width = 640;
        (*display_mode).height = 480;
        (*display_mode).refreshRate = 60;
        (*display_mode).format = MAIN_D3D_FORMAT_X8R8G8B8;
    }
    0
}

unsafe extern "system" fn main_d3d_check_device_format_sw(
    _d3d: *mut MainD3d9InterfaceView,
    _adapter: u32,
    _device_type: u32,
    _adapter_format: u32,
    _usage: u32,
    _resource_type: u32,
    _check_format: u32,
) -> i32 {
    0
}

unsafe extern "system" fn main_d3d_device_release_sw(this: *mut c_void) -> u32 {
    if !this.is_null() {
        drop(Box::from_raw(this as *mut MainD3d9SoftwareDevice));
    }
    0
}

unsafe extern "system" fn main_d3d_device_test_coop_sw(
    _device: *mut MainD3d9DeviceView,
) -> i32 {
    0
}

unsafe extern "system" fn main_d3d_device_get_caps_sw(
    _device: *mut MainD3d9DeviceView,
    caps: *mut c_void,
) -> i32 {
    if !caps.is_null() {
        let bytes = caps as *mut u8;
        for i in 0..0x130usize {
            *bytes.add(i) = 0;
        }
        // InitD3DRendering checks D3DCAPS byte 0x90 bit 0x40 (texture
        // operations) and the MaxTextureWidth dword at 0x58 (> 0x100).
        *bytes.add(0x90) = 0x40;
        let max_texture = 4096u32.to_le_bytes();
        *bytes.add(0x58) = max_texture[0];
        *bytes.add(0x59) = max_texture[1];
        *bytes.add(0x5A) = max_texture[2];
        *bytes.add(0x5B) = max_texture[3];
    }
    0
}

unsafe extern "system" fn main_d3d_device_reset_sw(
    _device: *mut MainD3d9DeviceView,
    _present_parameters: *mut MainD3d9PresentParametersView,
) -> i32 {
    0
}

unsafe extern "system" fn main_d3d_device_present_sw(
    device: *mut MainD3d9DeviceView,
    _source_rect: *const c_void,
    _dest_rect: *const c_void,
    _dest_window: HWND,
    _dirty_region: *const c_void,
) -> i32 {
    if let Some(software) = main_d3d_sw_from_device(device) {
        Platform::present_frame(
            &software.backbuffer,
            MAIN_SOFTWARE_WIDTH as u32,
            MAIN_SOFTWARE_HEIGHT as u32,
        );
    }
    0
}

unsafe extern "system" fn main_d3d_device_begin_scene_sw(
    _device: *mut MainD3d9DeviceView,
) -> i32 {
    0
}

unsafe extern "system" fn main_d3d_device_end_scene_sw(
    _device: *mut MainD3d9DeviceView,
) -> i32 {
    0
}

unsafe extern "system" fn main_d3d_device_clear_sw(
    device: *mut MainD3d9DeviceView,
    _count: u32,
    _rectangles: *const D3d9ClearRectView,
    _flags: u32,
    color: u32,
    _z: f32,
    _stencil: u32,
) -> i32 {
    if let Some(software) = main_d3d_sw_from_device(device) {
        let a = ((color >> 24) & 0xff) as u8;
        let r = ((color >> 16) & 0xff) as u8;
        let g = ((color >> 8) & 0xff) as u8;
        let b = (color & 0xff) as u8;
        let alpha = if a == 0 { 255 } else { a };
        for pixel in software.backbuffer.chunks_exact_mut(4) {
            pixel[0] = r;
            pixel[1] = g;
            pixel[2] = b;
            pixel[3] = alpha;
        }
    }
    0
}

unsafe extern "system" fn main_d3d_device_set_transform_sw(
    _device: *mut MainD3d9DeviceView,
    _state: u32,
    _matrix: *const c_void,
) -> i32 {
    0
}

unsafe extern "system" fn main_d3d_device_set_viewport_sw(
    _device: *mut MainD3d9DeviceView,
    _viewport: *const AnmViewportView,
) -> i32 {
    0
}

unsafe extern "system" fn main_d3d_device_get_viewport_sw(
    _device: *mut MainD3d9DeviceView,
    viewport: *mut AnmViewportView,
) -> i32 {
    if !viewport.is_null() {
        (*viewport).x = 0;
        (*viewport).y = 0;
        (*viewport).width = 640;
        (*viewport).height = 480;
        (*viewport).minZ = 0.0f32;
        (*viewport).maxZ = 1.0f32;
    }
    0
}

unsafe extern "system" fn main_d3d_device_set_render_state_sw(
    _device: *mut MainD3d9DeviceView,
    _state: u32,
    _value: u32,
) -> i32 {
    0
}

unsafe extern "system" fn main_d3d_device_set_texture_sw(
    _device: *mut MainD3d9DeviceView,
    _stage: u32,
    _texture: *mut c_void,
) -> i32 {
    0
}

unsafe extern "system" fn main_d3d_device_set_texture_stage_state_sw(
    _device: *mut MainD3d9DeviceView,
    _stage: u32,
    _state: u32,
    _value: u32,
) -> i32 {
    0
}

unsafe extern "system" fn main_d3d_device_set_sampler_state_sw(
    _device: *mut MainD3d9DeviceView,
    _sampler: u32,
    _state: u32,
    _value: u32,
) -> i32 {
    0
}

fn main_d3d_software_device_vtable() -> MainD3d9DeviceVtableView {
    MainD3d9DeviceVtableView {
        QueryInterface: null_mut(),
        AddRef: null_mut(),
        Release: Some(main_d3d_device_release_sw),
        TestCooperativeLevel: Some(main_d3d_device_test_coop_sw),
        slot010: null_mut(),
        Call014: None,
        slot018: null_mut(),
        GetDeviceCaps: Some(main_d3d_device_get_caps_sw),
        slots020To03C: [null_mut(); 8],
        Reset: Some(main_d3d_device_reset_sw),
        Present: Some(main_d3d_device_present_sw),
        slots048To0A0: [null_mut(); 23],
        BeginScene: Some(main_d3d_device_begin_scene_sw),
        EndScene: Some(main_d3d_device_end_scene_sw),
        Clear: Some(main_d3d_device_clear_sw),
        SetTransform: Some(main_d3d_device_set_transform_sw),
        slots0B4To0B8: [null_mut(); 2],
        SetViewport: Some(main_d3d_device_set_viewport_sw),
        GetViewport: Some(main_d3d_device_get_viewport_sw),
        slots0C4To0E0: [null_mut(); 8],
        SetRenderState: Some(main_d3d_device_set_render_state_sw),
        slots0E8To100: [null_mut(); 7],
        SetTexture: Some(main_d3d_device_set_texture_sw),
        slot108: null_mut(),
        SetTextureStageState: Some(main_d3d_device_set_texture_stage_state_sw),
        slot110: null_mut(),
        SetSamplerState: Some(main_d3d_device_set_sampler_state_sw),
    }
}

unsafe extern "system" fn main_d3d_create_device_sw(
    _d3d: *mut MainD3d9InterfaceView,
    _adapter: u32,
    _device_type: u32,
    _focus_window: HWND,
    _behavior_flags: u32,
    _present_parameters: *mut MainD3d9PresentParametersView,
    device: *mut *mut MainD3d9DeviceView,
) -> i32 {
    let vtable_box = Box::new(main_d3d_software_device_vtable());
    let vtable_ptr: *mut MainD3d9DeviceVtableView =
        &*vtable_box as *const MainD3d9DeviceVtableView as *mut MainD3d9DeviceVtableView;
    let mut backbuffer = vec![0u8; MAIN_SOFTWARE_WIDTH * MAIN_SOFTWARE_HEIGHT * 4];
    for pixel in backbuffer.chunks_exact_mut(4) {
        pixel[0] = 0;
        pixel[1] = 0;
        pixel[2] = 0;
        pixel[3] = 255;
    }
    let software = Box::into_raw(Box::new(MainD3d9SoftwareDevice {
        view: MainD3d9DeviceView { vtable: vtable_ptr },
        _vtable: vtable_box,
        backbuffer,
    }));
    if !device.is_null() {
        *device = software as *mut MainD3d9DeviceView;
    }
    0
}

static mut g_MainD3d9SoftwareInterface: *mut MainD3d9InterfaceView = null_mut();

// Direct3DCreate9: real CPU/WebGL-compatible device supplied by Renderer.rs.
pub unsafe fn Direct3DCreate9(_sdk_version: u32) -> *mut MainD3d9InterfaceView {
    crate::Renderer::create_d3d9_interface()
}

pub unsafe fn D3DXMatrixLookAtLH(
    output: &mut AnmMatrixView,
    eye: &AnmFloat3View,
    at: &AnmFloat3View,
    up: &AnmFloat3View,
) -> *mut AnmMatrixView {
    let mut zx = at.x - eye.x;
    let mut zy = at.y - eye.y;
    let mut zz = at.z - eye.z;
    let zlen = (zx * zx + zy * zy + zz * zz).sqrt();
    if zlen != 0.0 {
        let inv = 1.0f32 / zlen;
        zx *= inv;
        zy *= inv;
        zz *= inv;
    }
    let mut xx = up.y * zz - up.z * zy;
    let mut xy = up.z * zx - up.x * zz;
    let mut xz = up.x * zy - up.y * zx;
    let xlen = (xx * xx + xy * xy + xz * xz).sqrt();
    if xlen != 0.0 {
        let inv = 1.0f32 / xlen;
        xx *= inv;
        xy *= inv;
        xz *= inv;
    }
    let yx = zy * xz - zz * xy;
    let yy = zz * xx - zx * xz;
    let yz = zx * xy - zy * xx;
    output.values = [
        xx,
        yx,
        zx,
        0.0f32,
        xy,
        yy,
        zy,
        0.0f32,
        xz,
        yz,
        zz,
        0.0f32,
        -(xx * eye.x + xy * eye.y + xz * eye.z),
        -(yx * eye.x + yy * eye.y + yz * eye.z),
        -(zx * eye.x + zy * eye.y + zz * eye.z),
        1.0f32,
    ];
    output as *mut AnmMatrixView
}

pub unsafe fn D3DXMatrixPerspectiveFovLH(
    output: &mut AnmMatrixView,
    fov: f32,
    aspect: f32,
    near_plane: f32,
    far_plane: f32,
) -> *mut AnmMatrixView {
    let half = fov * 0.5f32;
    let height = half.cos() / half.sin();
    let width = height / aspect;
    let mut values = [0.0f32; 16];
    values[0] = width;
    values[5] = height;
    values[10] = far_plane / (far_plane - near_plane);
    values[11] = 1.0f32;
    values[14] = -near_plane * far_plane / (far_plane - near_plane);
    output.values = values;
    output as *mut AnmMatrixView
}

// ---------------------------------------------------------------------------
// Sound / Midi / ScriptViewer seams (owners: Sound.rs / Midi.rs / ScriptViewerWorker.rs)
// ---------------------------------------------------------------------------

pub use crate::Sound::{
    MainJoinSoundThread, MainReleaseSound, MainRequestSoundThreadStop, MainStartSoundThread,
    SoundPlayerView_ProcessQueues,
};

unsafe fn MidiOutputView_UnprepareHeader(owner: *mut c_void, header: *mut c_void) {
    crate::Midi::MidiOutputView_UnprepareHeader(
        owner as *mut crate::Midi::MidiOutputView,
        header as *mut crate::Platform::MIDIHDR,
    );
}

unsafe fn MidiOutputView_StopPlayback(owner: *mut c_void) {
    crate::Midi::MidiOutputView_StopPlayback(owner as *mut crate::Midi::MidiOutputView);
}

unsafe fn ScriptViewerWorkerView_Stop(worker: *mut ScriptViewerWorkerView) {
    if !worker.is_null() {
        (*worker).Stop();
    }
}

// ProductBridge.cpp: MainInitializeControllerCaps / MainResetInput.
pub unsafe fn MainInitializeControllerCaps() {
    let _ = crate::InputWinmmJoystickCapabilities::InputReadWinmmJoystickCapabilities();
}

pub unsafe fn MainResetInput() {
    crate::GameKeyboardReset::ClearKeyboardHighBits();
}

// ---------------------------------------------------------------------------
// D3D9 vtable helpers
// ---------------------------------------------------------------------------

unsafe fn main_d3d_get_adapter_display_mode(
    supervisor: *mut MainSupervisorView,
    adapter: u32,
    mode: *mut MainD3d9DisplayModeView,
) -> i32 {
    let d3d = (*supervisor).d3dInterface;
    if d3d.is_null() {
        return -1;
    }
    let vtable = (*d3d).vtable;
    if vtable.is_null() {
        return -1;
    }
    match (*vtable).GetAdapterDisplayMode {
        Some(call) => call(d3d, adapter, mode),
        None => -1,
    }
}

unsafe fn main_d3d_create_device(
    supervisor: *mut MainSupervisorView,
    device_type: u32,
    behavior_flags: u32,
    present_parameters: *mut MainD3d9PresentParametersView,
) -> i32 {
    let d3d = (*supervisor).d3dInterface;
    if d3d.is_null() {
        return -1;
    }
    let vtable = (*d3d).vtable;
    if vtable.is_null() {
        return -1;
    }
    let window = core::ptr::addr_of!(g_GameWindowView);
    match (*vtable).CreateDevice {
        Some(call) => call(
            d3d,
            0,
            device_type,
            (*window).window,
            behavior_flags,
            present_parameters,
            core::ptr::addr_of_mut!((*supervisor).d3dDevice),
        ),
        None => -1,
    }
}

unsafe fn main_d3d_check_device_format(
    supervisor: *mut MainSupervisorView,
    adapter: u32,
    device_type: u32,
    adapter_format: u32,
    usage: u32,
    resource_type: u32,
    check_format: u32,
) -> i32 {
    let d3d = (*supervisor).d3dInterface;
    if d3d.is_null() {
        return -1;
    }
    let vtable = (*d3d).vtable;
    if vtable.is_null() {
        return -1;
    }
    match (*vtable).CheckDeviceFormat {
        Some(call) => call(
            d3d,
            adapter,
            device_type,
            adapter_format,
            usage,
            resource_type,
            check_format,
        ),
        None => -1,
    }
}

unsafe fn main_d3d_release_interface(d3d: *mut MainD3d9InterfaceView) {
    if d3d.is_null() {
        return;
    }
    let vtable = (*d3d).vtable;
    if vtable.is_null() {
        return;
    }
    if let Some(release) = (*vtable).Release {
        release(d3d as *mut c_void);
    }
}

unsafe fn main_d3d_release_device(device: *mut MainD3d9DeviceView) {
    if device.is_null() {
        return;
    }
    let vtable = (*device).vtable;
    if vtable.is_null() {
        return;
    }
    if let Some(release) = (*vtable).Release {
        release(device as *mut c_void);
    }
}

unsafe fn main_d3d_device_test_cooperative_level(device: *mut MainD3d9DeviceView) -> i32 {
    if device.is_null() {
        return -1;
    }
    let vtable = (*device).vtable;
    if vtable.is_null() {
        return -1;
    }
    match (*vtable).TestCooperativeLevel {
        Some(call) => call(device),
        None => -1,
    }
}

unsafe fn main_d3d_device_reset(
    device: *mut MainD3d9DeviceView,
    present_parameters: *mut MainD3d9PresentParametersView,
) -> i32 {
    if device.is_null() {
        return -1;
    }
    let vtable = (*device).vtable;
    if vtable.is_null() {
        return -1;
    }
    match (*vtable).Reset {
        Some(call) => call(device, present_parameters),
        None => -1,
    }
}

unsafe fn main_d3d_device_present(device: *mut MainD3d9DeviceView) -> i32 {
    if device.is_null() {
        return -1;
    }
    let vtable = (*device).vtable;
    if vtable.is_null() {
        return -1;
    }
    match (*vtable).Present {
        Some(call) => call(
            device,
            core::ptr::null(),
            core::ptr::null(),
            0,
            core::ptr::null(),
        ),
        None => -1,
    }
}

unsafe fn main_d3d_device_begin_scene(device: *mut MainD3d9DeviceView) -> i32 {
    if device.is_null() {
        return -1;
    }
    let vtable = (*device).vtable;
    if vtable.is_null() {
        return -1;
    }
    match (*vtable).BeginScene {
        Some(call) => call(device),
        None => -1,
    }
}

unsafe fn main_d3d_device_end_scene(device: *mut MainD3d9DeviceView) -> i32 {
    if device.is_null() {
        return -1;
    }
    let vtable = (*device).vtable;
    if vtable.is_null() {
        return -1;
    }
    match (*vtable).EndScene {
        Some(call) => call(device),
        None => -1,
    }
}

unsafe fn main_d3d_device_clear(device: *mut MainD3d9DeviceView, color: u32) -> i32 {
    if device.is_null() {
        return -1;
    }
    let vtable = (*device).vtable;
    if vtable.is_null() {
        return -1;
    }
    match (*vtable).Clear {
        Some(call) => call(device, 0, core::ptr::null(), 3, color, 1.0f32, 0),
        None => -1,
    }
}

unsafe fn main_d3d_device_set_transform(
    device: *mut MainD3d9DeviceView,
    state: u32,
    matrix: *const c_void,
) -> i32 {
    if device.is_null() {
        return -1;
    }
    let vtable = (*device).vtable;
    if vtable.is_null() {
        return -1;
    }
    match (*vtable).SetTransform {
        Some(call) => call(device, state, matrix),
        None => -1,
    }
}

unsafe fn main_d3d_device_set_viewport(
    device: *mut MainD3d9DeviceView,
    viewport: *const AnmViewportView,
) -> i32 {
    if device.is_null() {
        return -1;
    }
    let vtable = (*device).vtable;
    if vtable.is_null() {
        return -1;
    }
    match (*vtable).SetViewport {
        Some(call) => call(device, viewport),
        None => -1,
    }
}

unsafe fn main_d3d_device_get_viewport(
    device: *mut MainD3d9DeviceView,
    viewport: *mut AnmViewportView,
) -> i32 {
    if device.is_null() {
        return -1;
    }
    let vtable = (*device).vtable;
    if vtable.is_null() {
        return -1;
    }
    match (*vtable).GetViewport {
        Some(call) => call(device, viewport),
        None => -1,
    }
}

unsafe fn main_d3d_device_get_caps(device: *mut MainD3d9DeviceView, caps: *mut c_void) -> i32 {
    if device.is_null() {
        return -1;
    }
    let vtable = (*device).vtable;
    if vtable.is_null() {
        return -1;
    }
    match (*vtable).GetDeviceCaps {
        Some(call) => call(device, caps),
        None => -1,
    }
}

unsafe fn main_d3d_device_set_render_state(
    device: *mut MainD3d9DeviceView,
    state: u32,
    value: u32,
) -> i32 {
    if device.is_null() {
        return -1;
    }
    let vtable = (*device).vtable;
    if vtable.is_null() {
        return -1;
    }
    match (*vtable).SetRenderState {
        Some(call) => call(device, state, value),
        None => -1,
    }
}

unsafe fn main_d3d_device_set_texture(
    device: *mut MainD3d9DeviceView,
    stage: u32,
    texture: *mut c_void,
) -> i32 {
    if device.is_null() {
        return -1;
    }
    let vtable = (*device).vtable;
    if vtable.is_null() {
        return -1;
    }
    match (*vtable).SetTexture {
        Some(call) => call(device, stage, texture),
        None => -1,
    }
}

unsafe fn main_d3d_device_set_texture_stage_state(
    device: *mut MainD3d9DeviceView,
    stage: u32,
    state: u32,
    value: u32,
) -> i32 {
    if device.is_null() {
        return -1;
    }
    let vtable = (*device).vtable;
    if vtable.is_null() {
        return -1;
    }
    match (*vtable).SetTextureStageState {
        Some(call) => call(device, stage, state, value),
        None => -1,
    }
}

unsafe fn main_d3d_device_set_sampler_state(
    device: *mut MainD3d9DeviceView,
    sampler: u32,
    state: u32,
    value: u32,
) -> i32 {
    if device.is_null() {
        return -1;
    }
    let vtable = (*device).vtable;
    if vtable.is_null() {
        return -1;
    }
    match (*vtable).SetSamplerState {
        Some(call) => call(device, sampler, state, value),
        None => -1,
    }
}

fn MainD3dFailed(result: i32) -> bool {
    result < 0
}

// ---------------------------------------------------------------------------
// Main.cpp screenshot / capture helpers
// ---------------------------------------------------------------------------

// Target 0x00438A30: release and clear the 32 primary surfaces.
pub unsafe fn MainReleaseAnmSurfaces(manager: *mut AnmRenderManagerView) {
    if manager.is_null() {
        return;
    }
    for i in 0..32usize {
        let surface = (*manager).surfaces[i];
        if !surface.is_null() {
            let vtable = (*surface).vtable;
            if !vtable.is_null() {
                if let Some(release) = (*vtable).Release {
                    release(surface);
                }
            }
            (*manager).surfaces[i] = null_mut();
        }
    }
}

// AnmRenderManagerView::CaptureToTexture/CaptureToSurface are implemented in
// AnmManager.rs.

// Target 0x00438A60.
pub unsafe fn MainServiceAnmScreenshots(manager: *mut AnmRenderManagerView) {
    if manager.is_null() {
        return;
    }
    let request = manager as *mut MainAnmCaptureRequestView;
    if (*request).anmIndex >= 0 {
        (*manager).CaptureToTexture(
            (*request).anmIndex,
            (*request).textureIndex,
            (*request).textureSourceX,
            (*request).textureSourceY,
            (*request).textureSourceWidth,
            (*request).textureSourceHeight,
            (*request).textureDestinationX,
            (*request).textureDestinationY,
            (*request).textureDestinationWidth,
            (*request).textureDestinationHeight,
        );
        (*request).anmIndex = -1;
    }
    if (*request).surfaceIndex >= 0 {
        (*manager).CaptureToSurface(
            (*request).surfaceIndex,
            (*request).surfaceSourceX,
            (*request).surfaceSourceY,
            (*request).surfaceSourceWidth,
            (*request).surfaceSourceHeight,
            (*request).surfaceDestinationX,
            (*request).surfaceDestinationY,
            (*request).surfaceDestinationWidth,
            (*request).surfaceDestinationHeight,
        );
        (*request).surfaceIndex = -1;
    }
}

unsafe fn main_cstr_to_string(ptr: *const u8) -> String {
    if ptr.is_null() {
        return String::new();
    }
    let mut len = 0usize;
    while *ptr.add(len) != 0 {
        len += 1;
    }
    let bytes = core::slice::from_raw_parts(ptr, len);
    String::from_utf8_lossy(bytes).into_owned()
}

unsafe fn main_cbuffer_to_string(buffer: &[u8]) -> String {
    let len = buffer.iter().position(|&b| b == 0).unwrap_or(buffer.len());
    String::from_utf8_lossy(&buffer[..len]).into_owned()
}

// Target 0x00420540: write the captured BMP and retire its two buffers.
pub unsafe extern "C" fn MainScreenshotWorker(_argument: *mut c_void) {
    let state = core::ptr::addr_of_mut!(g_MainSupervisorView) as *mut MainScreenshotContextView;
    let filename = main_cbuffer_to_string(&(*state).filename);
    crate::FileSystem::OpenWriteFile(&filename);

    let header_size = core::mem::size_of::<BITMAPFILEHEADER>();
    let header_slice = core::slice::from_raw_parts(
        core::ptr::addr_of!((*state).fileHeader) as *const u8,
        header_size,
    );
    crate::FileSystem::WriteToOpenFile(header_slice, header_size as u32);

    if !(*state).bitmapInfo.is_null() {
        let info_size = core::mem::size_of::<BITMAPINFOHEADER>();
        let info_slice = core::slice::from_raw_parts(
            (*state).bitmapInfo as *const u8,
            info_size,
        );
        crate::FileSystem::WriteToOpenFile(info_slice, info_size as u32);
    }
    if !(*state).pixels.is_null() {
        let pixel_size = 640 * 480 * 3;
        let pixels = core::slice::from_raw_parts((*state).pixels, pixel_size);
        crate::FileSystem::WriteToOpenFile(pixels, pixel_size as u32);
    }
    crate::FileSystem::CloseWriteFile();

    if !(*state).bitmapInfo.is_null() {
        drop(Box::from_raw((*state).bitmapInfo));
        (*state).bitmapInfo = null_mut();
    }
    if !(*state).pixels.is_null() {
        let slice_ptr =
            core::ptr::slice_from_raw_parts_mut((*state).pixels, 640 * 480 * 3);
        drop(Box::from_raw(slice_ptr));
        (*state).pixels = null_mut();
    }
    g_MainScreenshotThreadHandle = 0;
}

// Target 0x00420670.
pub unsafe fn MainTakeScreenshot(supervisor: *mut MainSupervisorView, path: &str) -> i32 {
    let state = supervisor as *mut MainScreenshotContextView;
    while (*state).pending != 0 {
        Sleep(10);
    }

    let mut surface: *mut D3d9SurfaceView = null_mut();
    let device = (*state).device;
    if !device.is_null() {
        let vtable = (*device).vtable;
        if !vtable.is_null() {
            if let Some(get_back_buffer) = (*vtable).GetBackBuffer {
                get_back_buffer(device, 0, 0, 0, &mut surface);
            }
        }
    }

    (*state).fileHeader = BITMAPFILEHEADER::new();
    (*state).fileHeader.bfType = 0x4d42;
    (*state).fileHeader.bfOffBits = 54;
    (*state).fileHeader.bfSize = 54;
    let path_bytes = path.as_bytes();
    let copy_len = path_bytes.len().min(255);
    let filename = &mut (*state).filename;
    filename[..copy_len].copy_from_slice(&path_bytes[..copy_len]);
    filename[copy_len] = 0;

    let format = (*state).format;
    match format {
        MAIN_D3D_FORMAT_X8R8G8B8 => {
            let bitmap_info = Box::into_raw(Box::new(BITMAPINFO::new()));
            (*state).bitmapInfo = bitmap_info;
            let pixels_box: Box<[u8]> = vec![0u8; 640 * 480 * 3].into_boxed_slice();
            let pixels_ptr = Box::into_raw(pixels_box) as *mut u8;
            (*state).pixels = pixels_ptr;

            let file_size = (*state).fileHeader.bfSize;
            (*state).fileHeader.bfSize = file_size + 640 * 480 * 3;
            (*bitmap_info).bmiHeader.biBitCount = 24;
            (*bitmap_info).bmiHeader.biSize =
                core::mem::size_of::<BITMAPINFOHEADER>() as u32;
            (*bitmap_info).bmiHeader.biWidth = 640;
            (*bitmap_info).bmiHeader.biHeight = 480;
            (*bitmap_info).bmiHeader.biPlanes = 1;
            (*bitmap_info).bmiHeader.biCompression = BI_RGB;

            let mut locked = D3d9LockedRectView {
                pitch: 0,
                bits: null_mut(),
            };
            if !surface.is_null() {
                let vtable = (*surface).vtable;
                if !vtable.is_null() {
                    if let Some(lock_rect) = (*vtable).LockRect {
                        lock_rect(surface, &mut locked, core::ptr::null(), 0);
                    }
                }
            }
            if !locked.bits.is_null() {
                let mut output_offset = 0usize;
                let mut row = 479i32;
                while row > -1 {
                    let destination = pixels_ptr.add(output_offset);
                    let source =
                        (locked.bits as *const u8).offset((locked.pitch * row) as isize);
                    for column in 0..640usize {
                        let src = source.add(column * 4);
                        let dst = destination.add(column * 3);
                        *dst = *src;
                        *dst.add(1) = *src.add(1);
                        *dst.add(2) = *src.add(2);
                    }
                    output_offset += 640 * 3;
                    row -= 1;
                }
            }
            if !surface.is_null() {
                let vtable = (*surface).vtable;
                if !vtable.is_null() {
                    if let Some(unlock_rect) = (*vtable).UnlockRect {
                        unlock_rect(surface);
                    }
                }
            }
            g_MainScreenshotThreadHandle = _beginthread(MainScreenshotWorker, 0, null_mut());
        }
        MAIN_D3D_FORMAT_R5G6B5 => {
            (*core::ptr::addr_of_mut!(g_GameErrorContext))
                .Log(g_MainScreenshot16BitUnsupported);
        }
        _ => {
            (*core::ptr::addr_of_mut!(g_GameErrorContext))
                .Log(g_MainScreenshotUnexpectedFormat);
            return 1;
        }
    }

    if !surface.is_null() {
        let vtable = (*surface).vtable;
        if !vtable.is_null() {
            if let Some(release) = (*vtable).Release {
                release(surface);
            }
        }
    }
    0
}

// ---------------------------------------------------------------------------
// FpsCounter allocation helpers
// ---------------------------------------------------------------------------

pub unsafe extern "C" fn FpsCounterDrawCallback(counter: *mut c_void) -> i32 {
    (*(counter as *mut FpsCounterView)).DrawFpsCounter()
}

// Target 0x00413350.
pub fn CreateFpsCounter() -> *mut FpsCounterView {
    unsafe {
        let allocated: *mut FpsCounterView =
            Box::into_raw(Box::new(FpsCounterView::zeroed()));
        let counter;
        if !allocated.is_null() {
            *(allocated as *mut u32) |= 2u32;
            g_ReplayTimingSource = allocated as *mut ReplayTimingSource;
            counter = allocated;
        } else {
            counter = null_mut();
        }

        let task = Box::into_raw(Box::new(ChainElem {
            prio: 0,
            flags: 0,
            callback: None,
            addedCallback: None,
            deletedCallback: None,
            self_: null_mut(),
            next: null_mut(),
            prev: null_mut(),
            arg: null_mut(),
        }));
        ChainElem::construct_at(task);
        (*task).callback = Some(FpsCounterDrawCallback);
        (*task).addedCallback = None;
        (*task).deletedCallback = None;
        (*task).arg = counter as *mut c_void;
        (*task).flags |= 3u32;
        let chain = crate::Chain::g_Chain;
        if !chain.is_null() {
            (*chain).AddToDrawChain(task, 47);
        }
        if !counter.is_null() {
            (*counter).drawElement = task;
        }
        counter
    }
}

// Target 0x00413450..0x004134A3.
pub unsafe fn DeleteFpsCounter(counter: *mut FpsCounterView) {
    if !counter.is_null() {
        let element = (*counter).drawElement;
        let chain = crate::Chain::g_Chain;
        if !element.is_null() {
            let supervisor = core::ptr::addr_of_mut!(g_MainSupervisorView);
            Platform::EnterCriticalSection(&mut (*supervisor).criticalSections[0]);
            (*supervisor).criticalSectionLockCounts[0] =
                (*supervisor).criticalSectionLockCounts[0].wrapping_add(1);
            if !chain.is_null() {
                (*chain).UnregisterElem(element);
            }
            Platform::LeaveCriticalSection(&mut (*supervisor).criticalSections[0]);
            (*supervisor).criticalSectionLockCounts[0] =
                (*supervisor).criticalSectionLockCounts[0].wrapping_sub(1);
        }
        g_ReplayTimingSource = null_mut();
        drop(Box::from_raw(counter));
    }
}

// ---------------------------------------------------------------------------
// Main.cpp system parameters / timestamp / screen clear helpers
// ---------------------------------------------------------------------------

// Target 0x004392E0..0x00439343.
pub unsafe fn MainInitializeSystemParameters() {
    let window = core::ptr::addr_of_mut!(g_GameWindowView);
    SystemParametersInfoA(
        SPI_GETSCREENSAVEACTIVE,
        0,
        core::ptr::addr_of_mut!((*window).screenSaveActive) as *mut c_void,
        0,
    );
    SystemParametersInfoA(
        SPI_GETLOWPOWERACTIVE,
        0,
        core::ptr::addr_of_mut!((*window).lowPowerActive) as *mut c_void,
        0,
    );
    SystemParametersInfoA(
        SPI_GETPOWEROFFACTIVE,
        0,
        core::ptr::addr_of_mut!((*window).powerOffActive) as *mut c_void,
        0,
    );
    SystemParametersInfoA(SPI_SETSCREENSAVEACTIVE, 0, null_mut(), SPIF_SENDCHANGE);
    SystemParametersInfoA(SPI_SETLOWPOWERACTIVE, 0, null_mut(), SPIF_SENDCHANGE);
    SystemParametersInfoA(SPI_SETPOWEROFFACTIVE, 0, null_mut(), SPIF_SENDCHANGE);
    QueryPerformanceFrequency(&mut (*window).performanceFrequency);
    QueryPerformanceCounter(&mut (*window).performanceStart);
}

// Target 0x00439350..0x0043938D.
pub unsafe fn MainRestoreSystemParameters() {
    let window = core::ptr::addr_of!(g_GameWindowView);
    SystemParametersInfoA(
        SPI_SETSCREENSAVEACTIVE,
        (*window).screenSaveActive as u32,
        null_mut(),
        SPIF_SENDCHANGE,
    );
    SystemParametersInfoA(
        SPI_SETLOWPOWERACTIVE,
        (*window).lowPowerActive as u32,
        null_mut(),
        SPIF_SENDCHANGE,
    );
    SystemParametersInfoA(
        SPI_SETPOWEROFFACTIVE,
        (*window).powerOffActive as u32,
        null_mut(),
        SPIF_SENDCHANGE,
    );
    WINNLSEnableIME(0, 1);
}

// Target 0x00439660..0x004396F7.
pub unsafe fn MainGetTimestampUnlocked() -> f64 {
    let window = core::ptr::addr_of_mut!(g_GameWindowView);
    let mut timestamp: f64;
    if (*window).performanceFrequency.QuadPart != 0 {
        let mut current = LARGE_INTEGER::new();
        QueryPerformanceCounter(&mut current);
        timestamp = (current.QuadPart - (*window).performanceStart.QuadPart) as f64
            / (*window).performanceFrequency.QuadPart as f64;
    } else {
        timeBeginPeriod(1);
        timestamp = timeGetTime() as f64;
        timeEndPeriod(1);
        timestamp *= 0.001;
    }
    if (*window).timeOrigin > timestamp {
        (*window).timeOrigin = timestamp;
    }
    timestamp - (*window).timeOrigin
}

// Target 0x0043BC40 / 135 bytes. Both Present calls are unconditional; Reset
// runs on signed failure.
unsafe fn main_clear_present_once(color: u32) {
    let supervisor = core::ptr::addr_of_mut!(g_MainSupervisorView);
    let mut device = (*supervisor).d3dDevice;
    main_d3d_device_clear(device, color);
    device = (*supervisor).d3dDevice;
    if main_d3d_device_present(device) < 0 {
        device = (*supervisor).d3dDevice;
        main_d3d_device_reset(
            device,
            core::ptr::addr_of_mut!((*supervisor).presentParameters),
        );
    }
}

pub unsafe fn MainClearPresentTwice(color: u32) {
    main_clear_present_once(color);
    main_clear_present_once(color);
}

// Target 0x0043BCD0 / 108 bytes.
pub unsafe fn MainSetScreenColor(color: u32) {
    let manager = crate::AnmManager::g_AnmRenderManagerView;
    if !manager.is_null() {
        (*manager).FlushVertexBuffer();
    }

    let supervisor = core::ptr::addr_of_mut!(g_MainSupervisorView);
    let device = (*supervisor).d3dDevice;
    (*supervisor).viewport.x = 0;
    (*supervisor).viewport.y = 0;
    (*supervisor).viewport.width = 640;
    (*supervisor).viewport.height = 480;
    (*supervisor).viewport.minZ = 0.0f32;
    (*supervisor).viewport.maxZ = 1.0f32;
    main_d3d_device_set_viewport(device, core::ptr::addr_of!((*supervisor).viewport));
    MainClearPresentTwice(color);
}

// ---------------------------------------------------------------------------
// MainSupervisorView / MainAllocationRegistryView methods from Main.cpp
// ---------------------------------------------------------------------------

impl MainSupervisorView {
    // Main.cpp: MainSupervisorView::SetNextGameMode
    pub fn SetNextGameMode(&mut self, mode: i32) {
        if (self.flags & 0x1000u32) == 0 {
            self.nextGameMode = mode;
        } else {
            self.nextGameMode = 2;
        }
    }
}

impl MainAllocationRegistryView {
    // Main.cpp: MainAllocationRegistryView::MainAllocationRegistryView()
    pub fn new() -> Self {
        Self {
            entries: [null_mut(); 0x2800],
            hasEntries: 0,
        }
    }
}

impl Drop for MainAllocationRegistryView {
    // Main.cpp: MainAllocationRegistryView::~MainAllocationRegistryView()
    fn drop(&mut self) {
        if self.hasEntries != 0 {
            for i in 0..0x2800usize {
                if !self.entries[i].is_null() {
                    // Original: free(entries[i]). Registry entries are never
                    // populated by the reconstructed Main.cpp and the web port
                    // has no malloc/free size metadata; clear the slot.
                    self.entries[i] = null_mut();
                }
            }
        }
    }
}

// ---------------------------------------------------------------------------
// MainConfigurationDialogProc
// ---------------------------------------------------------------------------

pub unsafe extern "system" fn MainConfigurationDialogProc(
    dialog: HWND,
    message: UINT,
    wparam: WPARAM,
    lparam: LPARAM,
) -> isize {
    let _ = lparam;
    match message {
        WM_INITDIALOG => {
            SendMessageA(GetDlgItem(dialog, 202), BM_SETCHECK, BST_CHECKED as WPARAM, 0);
            0
        }
        WM_COMMAND => {
            let command = (wparam as u32) & 0xFFFF;
            match command {
                201 => {
                    let supervisor = core::ptr::addr_of_mut!(g_MainSupervisorView);
                    if IsDlgButtonChecked(dialog, 202) == BST_CHECKED {
                        (*supervisor).configuration.options |= 0x100;
                    } else {
                        (*supervisor).configuration.options &= !0x100u32;
                    }
                    EndDialog(dialog, IDYES);
                }
                203 => {
                    let supervisor = core::ptr::addr_of_mut!(g_MainSupervisorView);
                    if IsDlgButtonChecked(dialog, 202) == BST_CHECKED {
                        (*supervisor).configuration.options |= 0x100;
                    } else {
                        (*supervisor).configuration.options &= !0x100u32;
                    }
                    EndDialog(dialog, IDNO);
                }
                _ => return 0,
            }
            0
        }
        _ => 0,
    }
}

// ---------------------------------------------------------------------------
// GameWindowView methods (Main.cpp)
// ---------------------------------------------------------------------------

impl GameWindowView {
    // Target 0x0043A1B0.
    pub unsafe fn ActivateWindow(window: HWND) {
        SetForegroundWindow(window);
    }

    // Target 0x004390E0. Standard WNDPROC signature (extern "system").
    pub unsafe extern "system" fn WindowProc(
        window: HWND,
        message: UINT,
        wparam: WPARAM,
        lparam: LPARAM,
    ) -> LRESULT {
        match message {
            WM_LBUTTONDOWN => {
                Self::ActivateWindow(window);
            }
            MM_MOM_DONE => {
                let supervisor = core::ptr::addr_of!(g_MainSupervisorView);
                if !(*supervisor).musicOwner.is_null() {
                    MidiOutputView_UnprepareHeader(
                        (*supervisor).musicOwner,
                        lparam as *mut c_void,
                    );
                }
            }
            WM_SETCURSOR => {
                let supervisor = core::ptr::addr_of!(g_MainSupervisorView);
                let gameWindow = core::ptr::addr_of!(g_GameWindowView);
                if (*supervisor).configuration.windowed == 0
                    && (*gameWindow).windowIsInactive == 0
                {
                    ShowCursor(0);
                    SetCursor(null_mut());
                } else {
                    SetCursor(LoadCursorA(0, IDC_ARROW as *const u8));
                    ShowCursor(1);
                }
                return 1;
            }
            WM_CLOSE => {
                let supervisor = core::ptr::addr_of_mut!(g_MainSupervisorView);
                (*supervisor).flags |= MAIN_FLAG_CLOSE_REQUESTED;
                return 1;
            }
            WM_ERASEBKGND => {
                return 1;
            }
            WM_ACTIVATEAPP => {
                let gameWindow = core::ptr::addr_of_mut!(g_GameWindowView);
                (*gameWindow).windowIsInactive = if wparam == 0 { 1 } else { 0 };
                (*gameWindow).windowIsActive = wparam as i32;
            }
            _ => {}
        }
        DefWindowProcA(window, message, wparam, lparam)
    }

    // Target 0x004391F0.
    pub unsafe fn Present() {
        let supervisor = core::ptr::addr_of_mut!(g_MainSupervisorView);
        let device = (*supervisor).d3dDevice;
        if MainD3dFailed(main_d3d_device_present(device)) {
            MainReleaseAnmSurfaces(crate::AnmManager::g_AnmRenderManagerView);
            let device = (*supervisor).d3dDevice;
            main_d3d_device_reset(
                device,
                core::ptr::addr_of_mut!((*supervisor).presentParameters),
            );
            Self::ResetRenderState();
            (*supervisor).screenTransitionCountdown = 2;
        }

        MainServiceAnmScreenshots(crate::AnmManager::g_AnmRenderManagerView);
        if (g_MainInputEdges & 0x0800) != 0 {
            _mkdir("snapshot");
            let mut screenshot_index = 0i32;
            let mut screenshot_path = String::new();
            while screenshot_index < 1000 {
                screenshot_path = format!("snapshot/th{:03}.bmp", screenshot_index);
                if crate::FileSystem::CheckIfFileAlreadyExists(&screenshot_path) == 0 {
                    break;
                }
                screenshot_index += 1;
            }
            if screenshot_index < 1000 {
                MainTakeScreenshot(supervisor, &screenshot_path);
            }
        }
    }

    // Target 0x00439390.
    pub unsafe fn Render(&mut self) -> i32 {
        self.currentTimestamp = Self::GetTimestamp();
        if self.currentTimestamp < self.lastTimestamp {
            self.lastFrameTime = self.currentTimestamp;
        }
        self.lastTimestamp = self.currentTimestamp;

        if self.currentTimestamp > self.lastFrameTime {
            while self.lastFrameTime < self.currentTimestamp {
                self.lastFrameTime += 1.0 / 60.0;
            }

            let supervisor = core::ptr::addr_of_mut!(g_MainSupervisorView);
            let manager = crate::AnmManager::g_AnmRenderManagerView;
            if !manager.is_null() {
                (*manager).FlushVertexBuffer();
            }
            (*supervisor).activeViewport =
                core::ptr::addr_of_mut!((*supervisor).cameraRecords[1].prefix);
            let active = (*supervisor).activeViewport;
            crate::MainViewport::MainConfigureCamera(active);
            let device = (*supervisor).d3dDevice;
            main_d3d_device_set_viewport(
                device,
                core::ptr::addr_of!((*active).viewport),
            );
            (*supervisor).viewportConfigured = 1;

            let calcResult =
                crate::Chain::MainRunCalcChain(crate::Chain::g_Chain as *mut c_void);
            let _ = SoundPlayerView_ProcessQueues();
            if calcResult == 0 {
                ScriptViewerWorkerView_Stop(&mut (*supervisor).modeWorker);
                return MAIN_RENDER_EXIT as i32;
            }
            if calcResult == -1 {
                ScriptViewerWorkerView_Stop(&mut (*supervisor).modeWorker);
                return MAIN_RENDER_RESTART as i32;
            }

            self.framesSinceRedraw = self.framesSinceRedraw.wrapping_add(1);
            if ((*supervisor).configuration.frameskip as i32 + 1)
                <= (self.framesSinceRedraw as i32)
            {
                let device = (*supervisor).d3dDevice;
                main_d3d_device_begin_scene(device);
                if !manager.is_null() {
                    (*manager).spritesToDraw = 0;
                    let buffer_start =
                        core::ptr::addr_of_mut!((*manager).vertexBuffer) as *mut crate::AnmManager::AnmRenderVertexView;
                    (*manager).vertexBufferEnd = buffer_start;
                    (*manager).vertexBufferStart = buffer_start;
                }
                (*supervisor).cachedFogEnabled = 0xff;
                crate::MainViewport::StageDisableSupervisorFog(supervisor);
                crate::Chain::MainRunDrawChain(crate::Chain::g_Chain as *mut c_void);
                if !manager.is_null() {
                    (*manager).FlushVertexBuffer();
                }
                let device = (*supervisor).d3dDevice;
                main_d3d_device_set_texture(device, 0, null_mut());
                main_d3d_device_end_scene(device);
                self.framesSinceRedraw = 0;
                Self::Present();
            }

            (*supervisor).lastFrameDuration = Self::GetTimestamp() - self.currentTimestamp;
        } else {
            Sleep(0);
        }
        MAIN_RENDER_KEEP_RUNNING as i32
    }

    // Target 0x00439540.
    pub unsafe fn GetTimestamp() -> f64 {
        let supervisor = core::ptr::addr_of_mut!(g_MainSupervisorView);
        let window = core::ptr::addr_of_mut!(g_GameWindowView);

        Platform::EnterCriticalSection(&mut (*supervisor).criticalSections[5]);
        (*supervisor).criticalSectionLockCounts[5] =
            (*supervisor).criticalSectionLockCounts[5].wrapping_add(1);

        if (*window).performanceFrequency.QuadPart != 0 {
            let mut performance_counter_value = LARGE_INTEGER::new();
            QueryPerformanceCounter(&mut performance_counter_value);
            let timestamp_value = (performance_counter_value.QuadPart
                - (*window).performanceStart.QuadPart) as f64
                / (*window).performanceFrequency.QuadPart as f64;
            if (*window).timeOrigin > timestamp_value {
                (*window).timeOrigin = timestamp_value;
            }
            Platform::LeaveCriticalSection(&mut (*supervisor).criticalSections[5]);
            (*supervisor).criticalSectionLockCounts[5] =
                (*supervisor).criticalSectionLockCounts[5].wrapping_sub(1);
            return timestamp_value - (*window).timeOrigin;
        }

        timeBeginPeriod(1);
        let timestamp = timeGetTime() as f64;
        timeEndPeriod(1);
        if (*window).timeOrigin > timestamp {
            (*window).timeOrigin = timestamp;
        }
        let mut timestamp_value = (*window).timeOrigin * 1000.0;
        timestamp_value = (timestamp - timestamp_value) / 1000.0;
        Platform::LeaveCriticalSection(&mut (*supervisor).criticalSections[5]);
        (*supervisor).criticalSectionLockCounts[5] =
            (*supervisor).criticalSectionLockCounts[5].wrapping_sub(1);
        timestamp_value
    }

    // Target 0x00439730.
    pub unsafe fn CreateGameWindow(instance: HINSTANCE) -> i32 {
        let supervisor = core::ptr::addr_of_mut!(g_MainSupervisorView);
        let gameWindow = core::ptr::addr_of_mut!(g_GameWindowView);
        let mut windowClass = WNDCLASSA::new();
        windowClass.hbrBackground = GetStockObject(BLACK_BRUSH);
        windowClass.hCursor = LoadCursorA(0, IDC_ARROW as *const u8) as usize;
        windowClass.hInstance = instance;
        windowClass.lpfnWndProc = Some(Self::WindowProc);
        (*gameWindow).windowIsActive = 1;
        (*gameWindow).windowIsInactive = 0;
        windowClass.lpszClassName = b"BASE\0".as_ptr();
        RegisterClassA(&windowClass);

        let width: i32;
        let height: i32;
        if (*supervisor).configuration.windowed == 0 {
            width = 640;
            height = 480;
            (*gameWindow).window = CreateWindowExA(
                0,
                b"BASE\0".as_ptr(),
                g_MainWindowTitle.as_ptr(),
                WS_OVERLAPPEDWINDOW,
                0,
                0,
                width,
                height,
                0,
                0,
                instance,
                null_mut(),
            );
        } else {
            width = GetSystemMetrics(SM_CXDLGFRAME) * 2 + 640;
            height = GetSystemMetrics(SM_CYDLGFRAME) * 2
                + GetSystemMetrics(SM_CYCAPTION)
                + 480;
            (*gameWindow).window = CreateWindowExA(
                0,
                b"BASE\0".as_ptr(),
                g_MainWindowTitle.as_ptr(),
                WS_VISIBLE | WS_MINIMIZEBOX | WS_SYSMENU,
                crate::Platform::CW_USEDEFAULT,
                crate::Platform::CW_USEDEFAULT,
                width,
                height,
                0,
                0,
                instance,
                null_mut(),
            );
        }

        (*supervisor).gameWindow = (*gameWindow).window;
        if (*gameWindow).window == 0 {
            return 1;
        }

        SendMessageA((*gameWindow).window, WM_SYSCOMMAND, SC_MINIMIZE, 0);
        Sleep(16);
        SendMessageA((*gameWindow).window, WM_SYSCOMMAND, SC_RESTORE, 0);
        0
    }

    // Target 0x00439700.
    pub unsafe fn InitD3DInterface() -> i32 {
        let supervisor = core::ptr::addr_of_mut!(g_MainSupervisorView);
        (*supervisor).d3dInterface = Direct3DCreate9(MAIN_D3D_SDK_VERSION);
        if (*supervisor).d3dInterface.is_null() {
            (*core::ptr::addr_of_mut!(g_GameErrorContext)).Fatal(g_MainD3dCreateError);
            return 1;
        }
        0
    }

    // Target 0x00439890..0x00439D16.
    pub unsafe fn InitD3DRendering() -> i32 {
        let supervisor = core::ptr::addr_of_mut!(g_MainSupervisorView);
        let gameWindow = core::ptr::addr_of_mut!(g_GameWindowView);
        let mut presentParameters = MainD3d9PresentParametersView::new();
        let mut displayMode = MainD3d9DisplayModeView {
            width: 0,
            height: 0,
            refreshRate: 0,
            format: 0,
        };
        let mut usingHardwareRenderer = true;
        let mut failedToSetRefreshRate: i32;

        main_d3d_get_adapter_display_mode(supervisor, 0, &mut displayMode);
        if (*supervisor).configuration.windowed == 0 {
            if ((*supervisor).configuration.options & 1) != 0 {
                presentParameters.backBufferFormat = MAIN_D3D_FORMAT_R5G6B5;
                (*supervisor).configuration.colorMode = 1;
            } else if (*supervisor).configuration.colorMode == -1 {
                presentParameters.backBufferFormat = MAIN_D3D_FORMAT_X8R8G8B8;
                (*supervisor).configuration.colorMode = 0;
                (*core::ptr::addr_of_mut!(g_GameErrorContext)).Log(g_MainD3d32BitLog);
            } else {
                presentParameters.backBufferFormat =
                    if (*supervisor).configuration.colorMode == 0 {
                        MAIN_D3D_FORMAT_X8R8G8B8
                    } else {
                        MAIN_D3D_FORMAT_R5G6B5
                    };
            }

            if (*gameWindow).usesRelativePath != 0 {
                (*supervisor).disableVsync = 1;
                presentParameters.fullScreenRefreshRate = 0;
                presentParameters.swapEffect = MAIN_D3D_SWAP_DISCARD;
                presentParameters.presentationInterval = MAIN_D3D_PRESENT_INTERVAL_IMMEDIATE;
                (*core::ptr::addr_of_mut!(g_GameErrorContext)).Log(g_MainD3dImmediateLog);
            } else if (*supervisor).disableVsync == 0 {
                presentParameters.fullScreenRefreshRate = 60;
                presentParameters.presentationInterval = MAIN_D3D_PRESENT_INTERVAL_ONE;
                (*core::ptr::addr_of_mut!(g_GameErrorContext)).Log(g_MainD3dRefresh60Log);
                presentParameters.swapEffect = MAIN_D3D_SWAP_DISCARD;
            } else {
                presentParameters.fullScreenRefreshRate = 0;
                presentParameters.swapEffect = MAIN_D3D_SWAP_DISCARD;
                presentParameters.presentationInterval = MAIN_D3D_PRESENT_INTERVAL_IMMEDIATE;
                (*core::ptr::addr_of_mut!(g_GameErrorContext)).Log(g_MainD3dImmediateLog);
            }
        } else {
            presentParameters.backBufferFormat = displayMode.format;
            presentParameters.swapEffect = MAIN_D3D_SWAP_DISCARD;
            presentParameters.windowed = 1;
        }

        presentParameters.backBufferWidth = 640;
        presentParameters.backBufferHeight = 480;
        presentParameters.enableAutoDepthStencil = 1;
        presentParameters.autoDepthStencilFormat = MAIN_D3D_FORMAT_D16;
        presentParameters.flags = MAIN_D3D_PRESENT_LOCKABLE_BACKBUFFER;
        (*supervisor).flags |= MAIN_FLAG_LOCKABLE_BACKBUFFER;
        (*supervisor).couldSetRefreshRate = 1;

        failedToSetRefreshRate = 0;
        loop {
            let mut go_reference = false;
            if ((*supervisor).configuration.options & 2) != 0 {
                go_reference = true;
            } else if MainD3dFailed(main_d3d_create_device(
                supervisor,
                MAIN_D3D_DEVICE_HAL,
                MAIN_D3D_CREATE_HARDWARE_VERTEXPROCESSING,
                &mut presentParameters,
            )) {
                if failedToSetRefreshRate != 0 {
                    (*core::ptr::addr_of_mut!(g_GameErrorContext))
                        .Log(g_MainD3dHardwareUnavailableLog);
                }

                if MainD3dFailed(main_d3d_create_device(
                    supervisor,
                    MAIN_D3D_DEVICE_HAL,
                    MAIN_D3D_CREATE_SOFTWARE_VERTEXPROCESSING,
                    &mut presentParameters,
                )) {
                    if failedToSetRefreshRate != 0 {
                        (*core::ptr::addr_of_mut!(g_GameErrorContext))
                            .Log(g_MainD3dSoftwareUnavailableLog);
                    }
                    go_reference = true;
                } else {
                    (*core::ptr::addr_of_mut!(g_GameErrorContext)).Log(g_MainD3dSoftwareLog);
                    (*supervisor).flags &= !MAIN_FLAG_HARDWARE_VERTEX_PROCESSING;
                }
            } else {
                (*core::ptr::addr_of_mut!(g_GameErrorContext)).Log(g_MainD3dHardwareLog);
                (*supervisor).flags |= MAIN_FLAG_HARDWARE_VERTEX_PROCESSING;
            }

            if go_reference {
                if MainD3dFailed(main_d3d_create_device(
                    supervisor,
                    MAIN_D3D_DEVICE_REF,
                    MAIN_D3D_CREATE_SOFTWARE_VERTEXPROCESSING,
                    &mut presentParameters,
                )) {
                    if (*supervisor).disableVsync == 0 {
                        (*core::ptr::addr_of_mut!(g_GameErrorContext))
                            .Log(g_MainD3dRefreshFailedLog);
                        presentParameters.fullScreenRefreshRate = 0;
                        (*supervisor).couldSetRefreshRate = 0;
                        failedToSetRefreshRate = 1;
                        continue;
                    }
                    if presentParameters.presentationInterval
                        == MAIN_D3D_PRESENT_INTERVAL_IMMEDIATE
                    {
                        (*core::ptr::addr_of_mut!(g_GameErrorContext))
                            .Log(g_MainD3dImmediateFailedLog);
                        presentParameters.presentationInterval =
                            MAIN_D3D_PRESENT_INTERVAL_ONE;
                        presentParameters.swapEffect = MAIN_D3D_SWAP_COPY;
                        continue;
                    }

                    (*core::ptr::addr_of_mut!(g_GameErrorContext)).Fatal(g_MainD3dFatalError);
                    if !(*supervisor).d3dInterface.is_null() {
                        main_d3d_release_interface((*supervisor).d3dInterface);
                        (*supervisor).d3dInterface = null_mut();
                    }
                    return 1;
                } else {
                    (*core::ptr::addr_of_mut!(g_GameErrorContext)).Log(g_MainD3dReferenceLog);
                    (*supervisor).flags &= !MAIN_FLAG_HARDWARE_VERTEX_PROCESSING;
                    usingHardwareRenderer = false;
                }
            }
            break;
        }

        (*supervisor).presentParameters = presentParameters;
        let fieldOfView: f32 = 0.5235988f32;
        let eye = AnmFloat3View {
            x: 320.0f32,
            y: -240.0f32,
            z: -(240.0f32 / (fieldOfView / 2.0f32).tan()),
        };
        let at = AnmFloat3View {
            x: 320.0f32,
            y: -240.0f32,
            z: 0.0f32,
        };
        let up = AnmFloat3View {
            x: 0.0f32,
            y: 1.0f32,
            z: 0.0f32,
        };
        D3DXMatrixLookAtLH(
            &mut (*supervisor).viewMatrix,
            &eye,
            &at,
            &up,
        );
        D3DXMatrixPerspectiveFovLH(
            &mut (*supervisor).projectionMatrix,
            fieldOfView,
            640.0f32 / 480.0f32,
            100.0f32,
            10000.0f32,
        );
        let device = (*supervisor).d3dDevice;
        main_d3d_device_set_transform(
            device,
            MAIN_D3D_TRANSFORM_VIEW,
            core::ptr::addr_of!((*supervisor).viewMatrix) as *const c_void,
        );
        main_d3d_device_set_transform(
            device,
            MAIN_D3D_TRANSFORM_PROJECTION,
            core::ptr::addr_of!((*supervisor).projectionMatrix) as *const c_void,
        );
        main_d3d_device_get_viewport(
            device,
            core::ptr::addr_of_mut!((*supervisor).viewport),
        );
        main_d3d_device_get_caps(
            device,
            core::ptr::addr_of_mut!((*supervisor).d3dCaps) as *mut c_void,
        );

        if ((*supervisor).d3dCaps[0x90] & 0x40) == 0 {
            (*core::ptr::addr_of_mut!(g_GameErrorContext))
                .Log(g_MainD3dTextureOperationWarning);
        }
        let texture_size = u32::from_le_bytes([
            (*supervisor).d3dCaps[0x58],
            (*supervisor).d3dCaps[0x59],
            (*supervisor).d3dCaps[0x5A],
            (*supervisor).d3dCaps[0x5B],
        ]);
        if texture_size <= 0x100 {
            (*core::ptr::addr_of_mut!(g_GameErrorContext))
                .Log(g_MainD3dTextureSizeWarning);
        }

        if ((*supervisor).configuration.options & 1) == 0 && usingHardwareRenderer {
            if main_d3d_check_device_format(
                supervisor,
                0,
                MAIN_D3D_DEVICE_HAL,
                presentParameters.backBufferFormat,
                0,
                MAIN_D3D_RESOURCE_TEXTURE,
                MAIN_D3D_FORMAT_A8R8G8B8,
            ) == 0
            {
                (*supervisor).flags |= MAIN_FLAG_32BIT_TEXTURES;
            } else {
                (*supervisor).flags &= !MAIN_FLAG_32BIT_TEXTURES;
                (*supervisor).configuration.options |= 1;
                (*core::ptr::addr_of_mut!(g_GameErrorContext))
                    .Log(g_MainD3dTextureFormatWarning);
            }
        }

        Self::ResetRenderState();
        MainSetScreenColor(0xff000000u32);
        (*gameWindow).windowIsClosing = 0;
        (*supervisor).lastRenderTime = 0;
        0
    }

    // Target 0x00439D20.
    pub unsafe fn ResetRenderState() {
        let supervisor = core::ptr::addr_of!(g_MainSupervisorView);
        let device = (*supervisor).d3dDevice;

        let set_render_state = |state: u32, value: u32| {
            main_d3d_device_set_render_state(device, state, value);
        };
        let set_texture_stage_state = |state: u32, value: u32| {
            main_d3d_device_set_texture_stage_state(device, 0, state, value);
        };
        let set_sampler_state = |state: u32, value: u32| {
            main_d3d_device_set_sampler_state(device, 0, state, value);
        };

        set_render_state(0x07, 0x00000001);
        set_render_state(0x89, 0x00000000);
        set_render_state(0x16, 0x00000001);
        set_render_state(0x1b, 0x00000001);
        set_render_state(0x09, 0x00000002);
        set_render_state(0x13, 0x00000005);
        set_render_state(0x14, 0x00000006);
        set_render_state(0x17, 0x00000008);
        set_render_state(0x0f, 0x00000001);
        set_render_state(0x18, 0x00000001);
        set_render_state(0x19, 0x00000007);
        set_render_state(0x1c, 0x00000001);
        set_render_state(0x26, 1.0f32.to_bits());
        set_render_state(0x23, 0x00000000);
        set_render_state(0x8c, 0x00000003);
        set_render_state(0x22, 0xffa0a0a0);
        set_render_state(0x24, 1000.0f32.to_bits());
        set_render_state(0x25, 5000.0f32.to_bits());
        set_render_state(0xa1, 0x00000000);

        set_texture_stage_state(0x04, 0x00000004);
        set_texture_stage_state(0x05, 0x00000002);
        set_texture_stage_state(0x06, 0x00000003);
        set_texture_stage_state(0x01, 0x00000004);
        set_texture_stage_state(0x02, 0x00000002);
        set_texture_stage_state(0x03, 0x00000003);
        set_texture_stage_state(0x18, 0x00000002);
        set_texture_stage_state(0x0b, 0x00000000);

        set_sampler_state(0x07, 0x00000000);
        set_sampler_state(0x05, 0x00000002);
        set_sampler_state(0x06, 0x00000002);
        set_sampler_state(0x03, 0x00000003);
        set_sampler_state(0x01, 0x00000001);
        set_sampler_state(0x02, 0x00000001);

        let manager = crate::AnmManager::g_AnmRenderManagerView;
        if !manager.is_null() {
            (*manager).currentBlendMode = 3;
            (*manager).currentColorOperation = 0xff;
            (*manager).currentVertexShader = 0xff;
            (*manager).currentTexture = null_mut();
            (*manager).currentCameraMode = 0xff;
        }
    }

    // Target 0x00439FF0.
    pub unsafe fn CheckForRunningGameInstance() -> i32 {
        let supervisor = core::ptr::addr_of_mut!(g_MainSupervisorView);
        let gameWindow = core::ptr::addr_of_mut!(g_GameWindowView);
        g_MainExclusiveMutex =
            CreateMutexA(null_mut(), 1, b"Touhou 10 App\0".as_ptr());
        if GetLastError() == ERROR_ALREADY_EXISTS {
            (*core::ptr::addr_of_mut!(g_GameErrorContext)).Fatal(g_MainAlreadyRunningError);
            return -1;
        }

        let mut startupInfo = STARTUPINFOA::new();
        startupInfo.cb = core::mem::size_of::<STARTUPINFOA>() as u32;
        let mut moduleFilename = [0u8; 264];
        let mut consoleTitle = [0u8; 264];
        GetModuleFileNameA(0, &mut moduleFilename, 0x105);
        GetConsoleTitleA(&mut consoleTitle, 0x105);
        GetStartupInfoA(&mut startupInfo);

        if !startupInfo.lpTitle.is_null() {
            let title = main_cstr_to_string(startupInfo.lpTitle as *const u8);
            let mut console = main_cbuffer_to_string(&consoleTitle);
            if crate::FileSystem::CheckIfFileAlreadyExists(&title) != 0 {
                if let Some(dot) = title.rfind('.') {
                    let is_lnk = title[dot..].eq_ignore_ascii_case(".lnk");
                    if is_lnk {
                        let original = title.clone();
                        loop {
                            let mut destination = [0u8; 0x104];
                            let resolved = Self::ResolveShortcut(
                                &original,
                                &mut destination,
                                0x104,
                            );
                            if resolved == 0 {
                                break;
                            }
                            let resolved_title = main_cbuffer_to_string(&destination);
                            let resolved_is_lnk = resolved_title
                                .rfind('.')
                                .map(|d| resolved_title[d..].eq_ignore_ascii_case(".lnk"))
                                .unwrap_or(false);
                            console = resolved_title;
                            if !resolved_is_lnk {
                                break;
                            }
                        }
                    } else {
                        console = title.clone();
                    }
                    let module = main_cbuffer_to_string(&moduleFilename);
                    if module != console {
                        (*gameWindow).usesRelativePath = 1;
                    }
                }
            }
            (*supervisor).flags &= !MAIN_FLAG_NO_STARTUP_TITLE;
        } else {
            (*supervisor).flags |= MAIN_FLAG_NO_STARTUP_TITLE;
        }
        if g_MainExclusiveMutex != 0 {
            0
        } else {
            -1
        }
    }

    // Target 0x0043A290. COM shell links are not available in the browser, so
    // the web stub reports failure and leaves the destination unchanged.
    pub unsafe fn ResolveShortcut(
        _shortcut_path: &str,
        _destination: &mut [u8],
        _destination_size: i32,
    ) -> i32 {
        0
    }

    // Target 0x0043A1C0.
    pub unsafe fn CalcExecutableChecksum() -> i32 {
        let mut moduleFilename = [0u8; 264];
        if GetModuleFileNameA(0, &mut moduleFilename, 0x105) != 0 {
            let module = main_cbuffer_to_string(&moduleFilename);
            let mut fileSize: i32 = 0;
            let data = crate::FileSystem::OpenFile(&module, Some(&mut fileSize), 1);
            let fileData = match data {
                Some(bytes) => bytes,
                None => return -1,
            };
            let mut checksum: u32 = 0;
            let dword_count = fileData.len() / 4;
            let mut remaining = fileSize / 4 - 1;
            let mut cursor = 0usize;
            while remaining > 0 {
                if cursor + 4 <= fileData.len() {
                    checksum = checksum.wrapping_add(u32::from_le_bytes([
                        fileData[cursor],
                        fileData[cursor + 1],
                        fileData[cursor + 2],
                        fileData[cursor + 3],
                    ]));
                }
                cursor += 4;
                remaining -= 1;
            }
            let _ = dword_count;
            g_MainExecutableSize = fileSize as u32;
            g_MainExecutableChecksum = checksum;
            return checksum as i32;
        }
        -1
    }
}

// ---------------------------------------------------------------------------
// WinMain (target 0x00438AD0)
// ---------------------------------------------------------------------------

unsafe fn MainWinMainStopCleanup() {
    let supervisor = core::ptr::addr_of_mut!(g_MainSupervisorView);
    let gameWindow = core::ptr::addr_of_mut!(g_GameWindowView);

    let manager = crate::AnmManager::g_AnmRenderManagerView;
    if !manager.is_null() {
        drop(Box::from_raw(manager));
        crate::AnmManager::g_AnmRenderManagerView = null_mut();
    }

    if !(*supervisor).d3dDevice.is_null() {
        let device = (*supervisor).d3dDevice;
        main_d3d_device_reset(
            device,
            core::ptr::addr_of_mut!((*supervisor).presentParameters),
        );
        if !(*supervisor).d3dDevice.is_null() {
            main_d3d_release_device((*supervisor).d3dDevice);
            (*supervisor).d3dDevice = null_mut();
        }
    }
    if !(*supervisor).d3dInterface.is_null() {
        main_d3d_release_interface((*supervisor).d3dInterface);
        (*supervisor).d3dInterface = null_mut();
    }
    if (*gameWindow).window != 0 {
        ShowWindow((*gameWindow).window, SW_HIDE);
        MoveWindow((*gameWindow).window, 0, 0, 0, 0, 0);
        DestroyWindow((*gameWindow).window);
        (*gameWindow).window = 0;
    }
    ShowCursor(1);
}

// ---------------------------------------------------------------------------
// WinMain bootstrap helpers (shared by blocking WinMain and WebRuntime)
// ---------------------------------------------------------------------------

// Pre-restart startup: allocation registry, critical sections, startup log,
// single-instance check, configuration and executable checksum. Returns true
// when WinMain would `goto stop`.
unsafe fn MainProcessSetup(instance: HINSTANCE) -> bool {
    let supervisor = core::ptr::addr_of_mut!(g_MainSupervisorView);
    let gameWindow = core::ptr::addr_of_mut!(g_GameWindowView);

    (*gameWindow).instance = instance;
    {
        let registry = Box::into_raw(Box::new(MainAllocationRegistryView::new()));
        g_MainAllocationRegistry = registry;
    }

    {
        let mut i = 7;
        let mut section = (*supervisor).criticalSections.as_mut_ptr();
        while i != 0 {
            InitializeCriticalSection(&mut *section);
            section = section.add(1);
            i -= 1;
        }
    }
    (*core::ptr::addr_of_mut!(g_GameErrorContext)).Log(g_MainStartupLog);

    let mut goto_stop =
        GameWindowView::CheckForRunningGameInstance() == MAIN_RENDER_ERROR as i32;

    if !goto_stop {
        (*supervisor).instance = instance;
        MainInitializeSystemParameters();
        if crate::MainConfiguration::MainLoadConfiguration("th10.cfg", supervisor) != 0 {
            goto_stop = true;
        }
    }

    if !goto_stop && ((*supervisor).configuration.options & 0x100) != 0 {
        let dialogResult = DialogBoxParamA(
            instance,
            203usize as *const u8,
            0,
            Some(MainConfigurationDialogProc),
            0,
        );
        (*supervisor).configuration.windowed = if dialogResult != IDYES { 1 } else { 0 };
    }

    if !goto_stop {
        GameWindowView::CalcExecutableChecksum();
    }

    goto_stop
}

// One iteration of the WinMain `restart:` block up to entering the frame loop.
// Returns (stop, renderResult): when stop is false and renderResult is
// MAIN_RENDER_KEEP_RUNNING the caller enters the frame loop, otherwise it
// follows the WinMain teardown/restart path.
unsafe fn MainRestartSetup(instance: HINSTANCE) -> (bool, i32) {
    let supervisor = core::ptr::addr_of_mut!(g_MainSupervisorView);
    let gameWindow = core::ptr::addr_of_mut!(g_GameWindowView);
    let mut renderResult = MAIN_RENDER_KEEP_RUNNING as i32;

    {
        let chain = Box::into_raw(Box::new(crate::Chain::Chain::new()));
        crate::Chain::g_Chain = chain;
    }
    let mut stop = false;
    if GameWindowView::InitD3DInterface() != 0 {
        stop = true;
    }
    if !stop && GameWindowView::CreateGameWindow(instance) != 0 {
        stop = true;
    }
    if !stop {
        for byte in g_MainSoundOwner.iter_mut() {
            *byte = 0;
        }
        MainStartSoundThread(
            core::ptr::addr_of_mut!(g_MainSoundOwner) as *mut u8,
            (*gameWindow).window,
        );
        if GameWindowView::InitD3DRendering() != 0 {
            stop = true;
        }
    }
    if !stop {
        MainInitializeControllerCaps();
        MainResetInput();
        {
            let layout = core::alloc::Layout::new::<AnmRenderManagerView>();
            let ptr = std::alloc::alloc_zeroed(layout) as *mut AnmRenderManagerView;
            if ptr.is_null() {
                std::alloc::handle_alloc_error(layout);
            }
            // Main.cpp uses `new AnmRenderManagerView`, which runs the
            // constructor (VM pool init + chain callback registration).
            AnmRenderManagerView::construct_at(ptr);
            crate::AnmManager::g_AnmRenderManagerView = ptr;
        }

        if (*supervisor).configuration.windowed == 0 {
            WINNLSEnableIME(0, 0);
            ShowCursor(0);
            SetCursor(null_mut());
        }

        (*gameWindow).timeOrigin = 0.0;
        let ts = GameWindowView::GetTimestamp();
        (*gameWindow).lastTimestamp = ts;
        (*gameWindow).currentTimestamp = ts;
        (*gameWindow).lastFrameTime = ts;
        (*gameWindow).timeOrigin = ts;
        SetForegroundWindow((*gameWindow).window);

        renderResult = crate::SupervisorModes::MainRegisterChain();
        if renderResult != MAIN_RENDER_KEEP_RUNNING as i32 {
            if renderResult != MAIN_RENDER_ERROR as i32 {
                renderResult = MAIN_RENDER_RESTART as i32;
            }
        } else {
            renderResult = MAIN_RENDER_KEEP_RUNNING as i32;
            (*gameWindow).framesSinceRedraw = -4;
        }
    }
    (stop, renderResult)
}

// One iteration of the WinMain inner message/device/render loop. Returns false
// when the loop must break (renderResult != KEEP_RUNNING or device reset
// failed).
unsafe fn MainFrameStep(renderResult: &mut i32) -> bool {
    let supervisor = core::ptr::addr_of_mut!(g_MainSupervisorView);
    let gameWindow = core::ptr::addr_of_mut!(g_GameWindowView);
    let mut message = MSG::new();
    if PeekMessageA(&mut message, 0, 0, 0, PM_REMOVE) != 0 {
        TranslateMessage(&message);
        DispatchMessageA(&message);
        true
    } else {
        let device = (*supervisor).d3dDevice;
        let deviceStatus = main_d3d_device_test_cooperative_level(device);
        if deviceStatus == 0 {
            *renderResult = (*gameWindow).Render();
            if *renderResult != MAIN_RENDER_KEEP_RUNNING as i32 {
                return false;
            }
            (*supervisor).flags &= !MAIN_FLAG_DEVICE_NEEDS_RESET;
        } else if deviceStatus == 0x8876_0869u32 as i32 {
            MainReleaseAnmSurfaces(crate::AnmManager::g_AnmRenderManagerView);
            let device = (*supervisor).d3dDevice;
            if main_d3d_device_reset(
                device,
                core::ptr::addr_of_mut!((*supervisor).presentParameters),
            ) != 0
            {
                return false;
            }
            GameWindowView::ResetRenderState();
            (*supervisor).screenTransitionCountdown = 3;
            (*supervisor).flags |= MAIN_FLAG_DEVICE_NEEDS_RESET;
        }
        true
    }
}

// `releaseGame` through the `stop:` label of WinMain (one run).
unsafe fn MainTearDownRun(stop: bool, _renderResult: i32) {
    let supervisor = core::ptr::addr_of_mut!(g_MainSupervisorView);
    if !stop {
        (*supervisor).ReleaseGame();
    }
    if !crate::Chain::g_Chain.is_null() {
        drop(Box::from_raw(crate::Chain::g_Chain));
        crate::Chain::g_Chain = null_mut();
    }
    while SoundPlayerView_ProcessQueues() != 0 {}

    MainRequestSoundThreadStop(core::ptr::addr_of_mut!(g_MainSoundOwner) as *mut u8);
    MainJoinSoundThread(core::ptr::addr_of_mut!(g_MainSoundOwner) as *mut u8);
    MainReleaseSound(core::ptr::addr_of_mut!(g_MainSoundOwner) as *mut u8);
    MainWinMainStopCleanup();
}

// Restart preamble from WinMain: reset the error buffer, log the restart,
// restore IME and drain at most 60 pending messages.
unsafe fn MainRestartPreamble() {
    let supervisor = core::ptr::addr_of!(g_MainSupervisorView);
    (*core::ptr::addr_of_mut!(g_GameErrorContext)).ResetBuffer();
    (*core::ptr::addr_of_mut!(g_GameErrorContext)).Log(g_MainRestartLog);
    if (*supervisor).configuration.windowed == 0 {
        WINNLSEnableIME(0, 1);
    }
    let mut message = MSG::new();
    for _ in 0..60 {
        if PeekMessageA(&mut message, 0, 0, 0, PM_REMOVE) != 0 {
            TranslateMessage(&message);
            DispatchMessageA(&message);
        }
    }
}

// Final WinMain tail after the restart loop.
unsafe fn MainFinalizeProcess() {
    let supervisor = core::ptr::addr_of_mut!(g_MainSupervisorView);
    let gameWindow = core::ptr::addr_of_mut!(g_GameWindowView);
    let configurationBytes = core::slice::from_raw_parts(
        core::ptr::addr_of!((*supervisor).configuration) as *const u8,
        0x34,
    );
    crate::FileSystem::WriteFile("th10.cfg", configurationBytes, 0x34);
    if !(*supervisor).musicOwner.is_null() {
        MidiOutputView_StopPlayback((*supervisor).musicOwner);
        // MidiOutputView is not ported yet; do not Box::from_raw unknown memory.
        (*supervisor).musicOwner = null_mut();
    }
    (*core::ptr::addr_of_mut!(g_GameErrorContext)).Flush();

    {
        let mut i = 7;
        let mut section = (*supervisor).criticalSections.as_mut_ptr();
        while i != 0 {
            DeleteCriticalSection(&mut *section);
            section = section.add(1);
            i -= 1;
        }
    }
    SystemParametersInfoA(
        SPI_SETSCREENSAVEACTIVE,
        (*gameWindow).screenSaveActive as u32,
        null_mut(),
        SPIF_SENDCHANGE,
    );
    SystemParametersInfoA(
        SPI_SETLOWPOWERACTIVE,
        (*gameWindow).lowPowerActive as u32,
        null_mut(),
        SPIF_SENDCHANGE,
    );
    SystemParametersInfoA(
        SPI_SETPOWEROFFACTIVE,
        (*gameWindow).powerOffActive as u32,
        null_mut(),
        SPIF_SENDCHANGE,
    );
    WINNLSEnableIME(0, 1);

    if !g_MainAllocationRegistry.is_null() {
        drop(Box::from_raw(g_MainAllocationRegistry));
        g_MainAllocationRegistry = null_mut();
    }
}

pub unsafe fn WinMain(
    instance: HINSTANCE,
    previousInstance: HINSTANCE,
    commandLine: *mut u8,
    showCommand: i32,
) -> i32 {
    let _ = (previousInstance, commandLine, showCommand);
    let gameWindow = core::ptr::addr_of_mut!(g_GameWindowView);
    let mut renderResult = MAIN_RENDER_KEEP_RUNNING as i32;

    let early_stop = MainProcessSetup(instance);
    if early_stop {
        MainWinMainStopCleanup();
    }

    if !early_stop {
        'restart: loop {
            let (stop, setup_result) = MainRestartSetup(instance);
            if !stop {
                renderResult = setup_result;
                if renderResult == MAIN_RENDER_KEEP_RUNNING as i32 {
                    while (*gameWindow).windowIsClosing == 0 {
                        if !MainFrameStep(&mut renderResult) {
                            break;
                        }
                    }
                }
            }

            MainTearDownRun(stop, renderResult);

            if renderResult == MAIN_RENDER_RESTART as i32 {
                MainRestartPreamble();
                continue 'restart;
            }
            break 'restart;
        }
    }

    MainFinalizeProcess();
    0
}

// ---------------------------------------------------------------------------
// WebRuntime: non-blocking, frame-stepped replacement for the WinMain loop
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum WebRuntimeState {
    NotStarted = 0,
    Running = 1,
    Closed = 2,
    Failed = 3,
}

pub struct WebRuntime {
    pub state: WebRuntimeState,
    pub instance: HINSTANCE,
    pub renderResult: i32,
    pub frames: u64,
    pub error: String,
}

impl WebRuntime {
    pub const fn new() -> Self {
        Self {
            state: WebRuntimeState::NotStarted,
            instance: 0,
            renderResult: MAIN_RENDER_KEEP_RUNNING,
            frames: 0,
            error: String::new(),
        }
    }

    // Initializes everything WinMain does before entering the frame loop
    // (Win32/COM shims, config, chain, AnmRenderManagerView, MainRegisterChain).
    // Returns 0 on success, negative on failure (see error message).
    pub unsafe fn start() -> i32 {
        let rt = &mut *core::ptr::addr_of_mut!(g_WebRuntime);
        match rt.state {
            WebRuntimeState::Running => return 0,
            WebRuntimeState::Closed => return 1,
            WebRuntimeState::Failed => return -1,
            WebRuntimeState::NotStarted => {}
        }
        rt.error.clear();
        rt.frames = 0;
        rt.renderResult = MAIN_RENDER_KEEP_RUNNING;

        let instance: HINSTANCE = 0;
        rt.instance = instance;

        let goto_stop = MainProcessSetup(instance);
        if goto_stop {
            MainTearDownRun(true, MAIN_RENDER_KEEP_RUNNING);
            MainFinalizeProcess();
            rt.state = WebRuntimeState::Failed;
            rt.error = "startup failed (configuration or running-instance check)".to_string();
            return -1;
        }

        let (mut stop, mut result) = MainRestartSetup(instance);
        let mut restart_guard = 0u32;
        loop {
            if stop {
                MainTearDownRun(true, result);
                MainFinalizeProcess();
                rt.state = WebRuntimeState::Failed;
                rt.renderResult = result;
                rt.error = format!("startup failed (renderResult={})", result);
                return -1;
            }
            if result == MAIN_RENDER_KEEP_RUNNING as i32 {
                break;
            }
            // MainRegisterChain returned EXIT / RESTART / ERROR before the
            // frame loop: follow the WinMain teardown/restart path.
            MainTearDownRun(false, result);
            if result == MAIN_RENDER_RESTART as i32 && restart_guard < 4 {
                restart_guard += 1;
                MainRestartPreamble();
                let next = MainRestartSetup(instance);
                stop = next.0;
                result = next.1;
                continue;
            }
            MainFinalizeProcess();
            rt.renderResult = result;
            if result == MAIN_RENDER_ERROR as i32 || result == MAIN_RENDER_RESTART as i32 {
                rt.state = WebRuntimeState::Failed;
                rt.error = format!("startup aborted (renderResult={})", result);
                return -1;
            }
            rt.state = WebRuntimeState::Closed;
            return 0;
        }

        rt.renderResult = result;
        rt.state = WebRuntimeState::Running;
        0
    }

    // Advances exactly one frame. Returns MAIN_RENDER_KEEP_RUNNING while the
    // game is running, MAIN_RENDER_EXIT when it closed, or MAIN_RENDER_ERROR.
    pub unsafe fn frame() -> i32 {
        let rt = &mut *core::ptr::addr_of_mut!(g_WebRuntime);
        if rt.state == WebRuntimeState::Closed {
            return MAIN_RENDER_EXIT as i32;
        }
        if rt.state != WebRuntimeState::Running {
            return MAIN_RENDER_ERROR as i32;
        }

        rt.frames = rt.frames.wrapping_add(1);
        let gameWindow = core::ptr::addr_of!(g_GameWindowView);
        let mut finished = (*gameWindow).windowIsClosing != 0;
        if !finished && !MainFrameStep(&mut rt.renderResult) {
            finished = true;
        }
        if !finished {
            MainServiceWebWorkers();
            return MAIN_RENDER_KEEP_RUNNING as i32;
        }

        // Inner loop finished: releaseGame .. stop:, then restart or finalize.
        MainTearDownRun(false, rt.renderResult);
        if rt.renderResult == MAIN_RENDER_RESTART as i32 {
            MainRestartPreamble();
            let (stop, result) = MainRestartSetup(rt.instance);
            if !stop && result == MAIN_RENDER_KEEP_RUNNING as i32 {
                rt.renderResult = result;
                MainServiceWebWorkers();
                return MAIN_RENDER_KEEP_RUNNING as i32;
            }
            MainTearDownRun(stop, result);
            rt.renderResult = result;
        }

        let failed = rt.renderResult == MAIN_RENDER_ERROR as i32
            || rt.renderResult == MAIN_RENDER_RESTART as i32;
        rt.state = if failed {
            WebRuntimeState::Failed
        } else {
            WebRuntimeState::Closed
        };
        rt.renderResult = if failed {
            MAIN_RENDER_ERROR as i32
        } else {
            MAIN_RENDER_EXIT as i32
        };
        if failed {
            rt.error = "runtime aborted".to_string();
        }
        MainFinalizeProcess();
        rt.renderResult
    }

    pub unsafe fn current_state() -> WebRuntimeState {
        (*core::ptr::addr_of!(g_WebRuntime)).state
    }

    pub unsafe fn current_mode() -> i32 {
        (*core::ptr::addr_of!(g_MainSupervisorView)).currentGameMode
    }

    pub unsafe fn frame_count() -> u64 {
        (*core::ptr::addr_of!(g_WebRuntime)).frames
    }

    pub unsafe fn error_message() -> String {
        (*core::ptr::addr_of!(g_WebRuntime)).error.clone()
    }
}

static mut g_WebRuntime: WebRuntime = WebRuntime::new();

// Single-threaded web: background workers (StartupThread, FrontEndLoadThread,
// GameManagerLoadThread, InputDeviceInitThread, ScriptViewerLoadThread) are
// stored as entry pointers + running flags by the port when C++ would call
// _beginthreadex. Drive those pending entries cooperatively from the frame
// loop instead of blocking the browser.
pub unsafe fn MainServiceWebWorkers() {
    let supervisor = core::ptr::addr_of_mut!(g_MainSupervisorView);
    let startup = crate::Startup::g_StartupWorker;
    if !startup.is_null() {
        let worker = &mut (*startup).worker;
        if worker.running != 0 && !worker.entry018.is_null() && worker.stopRequested == 0 {
            worker.running = 0;
            let _ = crate::Startup::StartupWorkerView::StartupThread(startup);
        }
    }

    // C++ FrontEndLoadThread waits on the startup signature animation
    // (g_StartupWorker->frames < 300) before releasing sig.anm (index 1) and
    // enabling the front-end update task. The web port is single-threaded, so
    // defer the call until that frame count is reached (or close requested)
    // instead of releasing sig.anm while its VM is still on screen.
    let front = crate::SupervisorModes::g_FrontEndControllerView;
    if !front.is_null() {
        let startup_frames = if startup.is_null() {
            300
        } else {
            (*startup).frames
        };
        let close_requested = ((*supervisor).flags & MAIN_FLAG_CLOSE_REQUESTED) != 0;
        let worker = &mut (*front).worker;
        if worker.running != 0
            && !worker.entry018.is_null()
            && worker.stopRequested == 0
            && (startup_frames >= 300 || close_requested)
        {
            worker.running = 0;
            let _ = crate::FrontEnd::FrontEndLoadThread();
        }
    }

    if (*supervisor).modeWorker.running != 0
        && !(*supervisor).modeWorker.entry018.is_null()
        && (*supervisor).modeWorker.stopRequested == 0
    {
        (*supervisor).modeWorker.running = 0;
        let _ = crate::GameManagerLifecycle::GameManagerLoadThread();
    }

    let scan = core::ptr::addr_of_mut!(crate::MainLifecycle::g_MainScanWorker);
    if (*scan).running != 0 && !(*scan).entry018.is_null() && (*scan).stopRequested == 0 {
        (*scan).running = 0;
        let _ = crate::InputDirectInputInit::InputDeviceInitThread();
    }

    let script_viewer = crate::ScriptViewer::g_ScriptViewer;
    if !script_viewer.is_null() {
        let worker = &mut (*script_viewer).worker;
        if worker.running != 0 && !worker.entry018.is_null() && worker.stopRequested == 0 {
            worker.running = 0;
            let _ = crate::ScriptViewer::ScriptViewerLoadThread();
        }
    }
}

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

    #[test]
    fn main_cpp_constants_and_local_view_layouts() {
        assert_eq!(MainD3d9Constants::MAIN_D3D_SDK_VERSION, 0x20);
        assert_eq!(MainD3d9Constants::MAIN_D3D_FORMAT_X8R8G8B8, 0x16);
        assert_eq!(MainD3d9Constants::MAIN_D3D_PRESENT_INTERVAL_IMMEDIATE, 0x8000_0000);
        assert_eq!(MainSupervisorFlags::MAIN_FLAG_CLOSE_REQUESTED, 0x080);
        assert_eq!(core::mem::size_of::<BITMAPFILEHEADER>(), 14);
        assert_eq!(core::mem::size_of::<BITMAPINFOHEADER>(), 40);
        assert_eq!(core::mem::size_of::<BITMAPINFO>(), 44);
        assert_eq!(core::mem::size_of::<MainAnmCaptureRequestView>(), 0x4c);
        assert_eq!(core::mem::offset_of!(MainAnmCaptureRequestView, textureIndex), 0x28);
        assert_eq!(core::mem::offset_of!(MainAnmCaptureRequestView, surfaceSourceX), 0x2c);
    }

    #[cfg(target_pointer_width = "32")]
    #[test]
    fn main_cpp_32bit_view_layouts() {
        assert_eq!(core::mem::size_of::<MainScreenshotContextView>(), 0x628);
        assert_eq!(core::mem::offset_of!(MainScreenshotContextView, device), 8);
        assert_eq!(core::mem::offset_of!(MainScreenshotContextView, format), 0xec);
        assert_eq!(core::mem::offset_of!(MainScreenshotContextView, pending), 0x50c);
        assert_eq!(core::mem::offset_of!(MainScreenshotContextView, fileHeader), 0x510);
        assert_eq!(core::mem::offset_of!(MainScreenshotContextView, bitmapInfo), 0x520);
        assert_eq!(core::mem::offset_of!(MainScreenshotContextView, pixels), 0x524);
        assert_eq!(core::mem::offset_of!(MainScreenshotContextView, filename), 0x528);
        assert_eq!(core::mem::size_of::<FpsCounterView>(), 0x8c);
        assert_eq!(core::mem::offset_of!(FpsCounterView, lastFpsTimestamp), 0x14);
        assert_eq!(core::mem::offset_of!(FpsCounterView, fpsFrameCount), 0x20);
        assert_eq!(core::mem::offset_of!(FpsCounterView, currentFps), 0x34);
    }

    #[test]
    fn set_next_game_mode_sets_mode_or_restarts() {
        let mut supervisor = MainSupervisorView::zeroed();
        supervisor.SetNextGameMode(5);
        assert_eq!(supervisor.nextGameMode, 5);
        supervisor.flags |= 0x1000;
        supervisor.SetNextGameMode(7);
        assert_eq!(supervisor.nextGameMode, 2);
    }

    #[test]
    fn allocation_registry_ctor_and_dtor() {
        let mut registry = Box::new(MainAllocationRegistryView::new());
        assert_eq!(registry.hasEntries, 0);
        assert!(registry.entries[0].is_null());
        assert!(registry.entries[0x27ff].is_null());
        registry.hasEntries = 1;
        registry.entries[0] = null_mut();
        drop(registry);
    }

    #[test]
    fn timestamp_helpers_with_qpc_shim() {
        let _guard = Platform::g_PlatformTestLock
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        unsafe {
            let prev = g_GameWindowView;
            let prev_counts = g_MainSupervisorView.criticalSectionLockCounts;
            let window = core::ptr::addr_of_mut!(g_GameWindowView);

            (*window).performanceFrequency.QuadPart = MAIN_QPC_FREQUENCY;
            (*window).performanceStart.QuadPart = (Platform::now_ms() as i64) - 2000;
            (*window).timeOrigin = 0.0;
            let ts = GameWindowView::GetTimestamp();
            assert!((ts - 2.0).abs() < 0.5, "ts={}", ts);

            // timeOrigin clamp makes the returned timestamp zero.
            (*window).performanceStart.QuadPart = (Platform::now_ms() as i64) - 1000;
            (*window).timeOrigin = 100.0;
            let clamped = GameWindowView::GetTimestamp();
            assert_eq!(clamped, 0.0);

            (*window).performanceStart.QuadPart = (Platform::now_ms() as i64) - 2000;
            (*window).timeOrigin = 0.0;
            let unlocked = MainGetTimestampUnlocked();
            assert!((unlocked - 2.0).abs() < 0.5, "unlocked={}", unlocked);

            // timeGetTime fallback branch.
            (*window).performanceFrequency.QuadPart = 0;
            (*window).timeOrigin = 0.0;
            let fallback = MainGetTimestampUnlocked();
            assert!(fallback.is_finite());
            assert!(fallback >= 0.0);

            g_GameWindowView = prev;
            g_MainSupervisorView.criticalSectionLockCounts = prev_counts;
        }
    }

    #[test]
    fn calc_executable_checksum_on_prepared_vfs() {
        let _guard = Platform::g_PlatformTestLock
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        unsafe {
            let prev_checksum = g_MainExecutableChecksum;
            let prev_size = g_MainExecutableSize;
            let data: [u8; 12] = [1, 0, 0, 0, 2, 0, 0, 0, 3, 0, 0, 0];
            Platform::vfs_put_file("th10.exe", &data);
            let result = GameWindowView::CalcExecutableChecksum();
            assert_eq!(result, 3);
            assert_eq!(g_MainExecutableChecksum, 3);
            assert_eq!(g_MainExecutableSize, 12);

            Platform::vfs_remove_file("th10.exe");
            assert_eq!(GameWindowView::CalcExecutableChecksum(), -1);

            g_MainExecutableChecksum = prev_checksum;
            g_MainExecutableSize = prev_size;
        }
    }

    #[test]
    fn resolve_shortcut_stub_and_running_instance_check() {
        let _guard = Platform::g_PlatformTestLock
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        unsafe {
            let mut destination = [0xABu8; 16];
            assert_eq!(
                GameWindowView::ResolveShortcut("test.lnk", &mut destination, 16),
                0
            );
            assert_eq!(destination, [0xABu8; 16]);

            let prev_flags = g_MainSupervisorView.flags;
            let prev_relative = g_GameWindowView.usesRelativePath;
            let prev_mutex = g_MainExclusiveMutex;
            g_MainSupervisorView.flags = 0;
            g_GameWindowView.usesRelativePath = 0;
            g_MainExclusiveMutex = 0;
            (*core::ptr::addr_of_mut!(g_GameErrorContext)).ResetBuffer();

            assert_eq!(GameWindowView::CheckForRunningGameInstance(), 0);
            assert_ne!(g_MainExclusiveMutex, 0);
            assert_ne!(
                g_MainSupervisorView.flags & MAIN_FLAG_NO_STARTUP_TITLE,
                0
            );

            g_MainSupervisorView.flags = prev_flags;
            g_GameWindowView.usesRelativePath = prev_relative;
            g_MainExclusiveMutex = prev_mutex;
            (*core::ptr::addr_of_mut!(g_GameErrorContext)).ResetBuffer();
        }
    }

    #[test]
    fn set_screen_color_with_null_device_updates_viewport() {
        let _guard = Platform::g_PlatformTestLock
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        unsafe {
            let prev_manager = crate::AnmManager::g_AnmRenderManagerView;
            let prev_device = g_MainSupervisorView.d3dDevice;
            let prev_viewport = g_MainSupervisorView.viewport;
            crate::AnmManager::g_AnmRenderManagerView = null_mut();
            g_MainSupervisorView.d3dDevice = null_mut();

            MainSetScreenColor(0xff000000);

            assert_eq!(g_MainSupervisorView.viewport.x, 0);
            assert_eq!(g_MainSupervisorView.viewport.y, 0);
            assert_eq!(g_MainSupervisorView.viewport.width, 640);
            assert_eq!(g_MainSupervisorView.viewport.height, 480);
            assert_eq!(g_MainSupervisorView.viewport.minZ, 0.0);
            assert_eq!(g_MainSupervisorView.viewport.maxZ, 1.0);

            crate::AnmManager::g_AnmRenderManagerView = prev_manager;
            g_MainSupervisorView.d3dDevice = prev_device;
            g_MainSupervisorView.viewport = prev_viewport;
        }
    }

    #[test]
    fn window_proc_handles_messages() {
        let _guard = Platform::g_PlatformTestLock
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        unsafe {
            let prev_flags = g_MainSupervisorView.flags;
            let prev_window = g_GameWindowView;

            g_MainSupervisorView.flags = 0;
            assert_eq!(
                GameWindowView::WindowProc(0, WM_CLOSE, 0, 0),
                1
            );
            assert_ne!(
                g_MainSupervisorView.flags & MAIN_FLAG_CLOSE_REQUESTED,
                0
            );
            assert_eq!(GameWindowView::WindowProc(0, WM_ERASEBKGND, 0, 0), 1);
            assert_eq!(GameWindowView::WindowProc(0, WM_SETCURSOR, 0, 0), 1);

            g_GameWindowView.windowIsActive = 0;
            g_GameWindowView.windowIsInactive = 0;
            GameWindowView::WindowProc(0, WM_ACTIVATEAPP, 0, 0);
            assert_eq!(g_GameWindowView.windowIsInactive, 1);
            assert_eq!(g_GameWindowView.windowIsActive, 0);
            GameWindowView::WindowProc(0, WM_ACTIVATEAPP, 1, 0);
            assert_eq!(g_GameWindowView.windowIsInactive, 0);
            assert_eq!(g_GameWindowView.windowIsActive, 1);

            assert_eq!(GameWindowView::WindowProc(0, 0x1234, 0, 0), 0);

            g_MainSupervisorView.flags = prev_flags;
            g_GameWindowView = prev_window;
        }
    }

    #[test]
    fn configuration_dialog_proc_command_201() {
        let _guard = Platform::g_PlatformTestLock
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        unsafe {
            let prev_options = g_MainSupervisorView.configuration.options;
            g_MainSupervisorView.configuration.options = 0x100;
            assert_eq!(
                MainConfigurationDialogProc(0, WM_COMMAND, 201, 0),
                0
            );
            assert_eq!(g_MainSupervisorView.configuration.options & 0x100, 0);
            g_MainSupervisorView.configuration.options = 0x100;
            assert_eq!(
                MainConfigurationDialogProc(0, WM_COMMAND, 203, 0),
                0
            );
            assert_eq!(g_MainSupervisorView.configuration.options & 0x100, 0);
            assert_eq!(MainConfigurationDialogProc(0, WM_INITDIALOG, 0, 0), 0);
            assert_eq!(MainConfigurationDialogProc(0, 0x1234, 0, 0), 0);
            g_MainSupervisorView.configuration.options = prev_options;
        }
    }

    #[test]
    fn main_initialize_system_parameters_sets_qpc_shim() {
        let _guard = Platform::g_PlatformTestLock
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        unsafe {
            let prev = g_GameWindowView;
            g_GameWindowView = GameWindowView::zeroed();
            MainInitializeSystemParameters();
            assert_eq!(g_GameWindowView.performanceFrequency.QuadPart, MAIN_QPC_FREQUENCY);
            assert_ne!(g_GameWindowView.performanceStart.QuadPart, 0);
            g_GameWindowView = prev;
        }
    }

    #[test]
    fn create_and_delete_fps_counter() {
        let _guard = Platform::g_PlatformTestLock
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        unsafe {
            let prev_chain = crate::Chain::g_Chain;
            let prev_timing = g_ReplayTimingSource;
            let prev_counts = g_MainSupervisorView.criticalSectionLockCounts;
            let chain = Box::into_raw(Box::new(crate::Chain::Chain::new()));
            crate::Chain::g_Chain = chain;

            let counter = CreateFpsCounter();
            assert!(!counter.is_null());
            assert_eq!(g_ReplayTimingSource, counter as *mut ReplayTimingSource);
            assert!(!(*counter).drawElement.is_null());
            assert_eq!(*(counter as *const u32) & 2, 2);

            DeleteFpsCounter(counter);
            assert!(g_ReplayTimingSource.is_null());
            assert!((*(*chain).DrawList()).next.is_null());
            assert_eq!(
                g_MainSupervisorView.criticalSectionLockCounts[0],
                prev_counts[0]
            );

            g_MainSupervisorView.criticalSectionLockCounts = prev_counts;
            drop(Box::from_raw(chain));
            crate::Chain::g_Chain = prev_chain;
            g_ReplayTimingSource = prev_timing;
        }
    }
}
