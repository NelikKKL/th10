// Platform layer for the web port. This file is new (not translated from TH10).
// It provides an in-memory VFS, Win32-looking file shims over that VFS, and the
// small JS bridge used by wasm builds. Game modules should go through this file
// instead of touching browser APIs directly.

use std::collections::HashMap;

use wasm_bindgen::prelude::wasm_bindgen;

use crate::InputPolling::{InputJoystickCapsView, InputJoystickInfoView};

pub type BOOL = i32;
pub type DWORD = u32;
pub type LONG = i32;
pub type HANDLE = u64;

// Minimal Win32 scalar/handle aliases used by Main.hpp and other header views.
// HWND/HINSTANCE are pointer-sized handles; on the wasm32 target they are 4
// bytes, matching the original x86 layout.
pub type HWND = usize;
pub type HINSTANCE = usize;
pub type UINT = u32;
pub type WPARAM = usize;
pub type LPARAM = isize;
pub type LRESULT = isize;

// Win32 LARGE_INTEGER is a union of LowPart/HighPart and QuadPart; only
// QuadPart is used by the reconstructed sources.
#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct LARGE_INTEGER {
    pub QuadPart: i64,
}

impl LARGE_INTEGER {
    pub const fn new() -> Self {
        Self { QuadPart: 0 }
    }
}

pub const TRUE: BOOL = 1;
pub const FALSE: BOOL = 0;
pub const GENERIC_READ: DWORD = 0x8000_0000;
pub const GENERIC_WRITE: DWORD = 0x4000_0000;
pub const FILE_SHARE_READ: DWORD = 0x0000_0001;
pub const OPEN_EXISTING: DWORD = 3;
pub const CREATE_ALWAYS: DWORD = 2;
pub const OPEN_ALWAYS: DWORD = 4;
pub const FILE_ATTRIBUTE_NORMAL: DWORD = 0x80;
pub const FILE_FLAG_SEQUENTIAL_SCAN: DWORD = 0x0800_0000;
pub const FILE_BEGIN: DWORD = 0;
pub const FILE_CURRENT: DWORD = 1;
pub const FILE_END: DWORD = 2;
pub const INVALID_HANDLE_VALUE: HANDLE = u64::MAX;
pub const MAX_PATH: usize = 260;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CRITICAL_SECTION {
    pub lock_count: i32,
    // x86 Win32 CRITICAL_SECTION is 24 bytes; padding keeps layouts that embed
    // CRITICAL_SECTION (e.g. MainSupervisorView.criticalSections[7]) aligned
    // with the observed original offsets.
    pub _padding: [u8; 20],
}

impl CRITICAL_SECTION {
    pub const fn new() -> Self {
        Self {
            lock_count: 0,
            _padding: [0; 20],
        }
    }
}

pub fn EnterCriticalSection(_cs: &mut CRITICAL_SECTION) {}
pub fn LeaveCriticalSection(_cs: &mut CRITICAL_SECTION) {}

#[cfg(target_arch = "wasm32")]
#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_namespace = th10Platform, js_name = nowMs)]
    fn js_now_ms() -> f64;

    #[wasm_bindgen(js_namespace = th10Platform, js_name = log)]
    fn js_log(message: &str);

    #[wasm_bindgen(js_namespace = th10Platform, js_name = messageBox)]
    fn js_message_box(text: &str, title: &str);

    #[wasm_bindgen(js_namespace = th10Platform, js_name = presentFrame)]
    fn js_present_frame(pixels: &[u8], width: u32, height: u32);

    #[wasm_bindgen(js_namespace = th10Platform, js_name = readFileChunk)]
    fn js_read_file_chunk(name: &str, offset: u32, buffer: &mut [u8]) -> u32;
}

pub fn now_ms() -> f64 {
    #[cfg(target_arch = "wasm32")]
    {
        js_now_ms()
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        use std::time::{SystemTime, UNIX_EPOCH};
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_secs_f64() * 1000.0)
            .unwrap_or(0.0)
    }
}

pub fn platform_log(message: &str) {
    #[cfg(target_arch = "wasm32")]
    {
        js_log(message);
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        eprintln!("{}", message);
    }
}

pub fn platform_message_box(text: &str, title: &str) {
    #[cfg(target_arch = "wasm32")]
    {
        js_message_box(text, title);
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        eprintln!("[{}] {}", title, text);
    }
}

// Present one RGBA frame (640x480) to the browser canvas. On wasm this calls
// th10Platform.presentFrame(pixels, width, height); on native it is a no-op.
pub fn present_frame(pixels: &[u8], width: u32, height: u32) {
    if pixels.is_empty() || width == 0 || height == 0 {
        return;
    }
    #[cfg(target_arch = "wasm32")]
    {
        js_present_frame(pixels, width, height);
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let _ = (pixels, width, height);
    }
}

// Normalize a Windows-style path to a VFS key. Backslashes become slashes,
// "." segments are dropped and ".." pops a previous segment. The VFS root is
// the directory containing th10.dat, so leading ".." components are clamped
// at the root (e.g. "../../bgm/thbgm.fmt" -> "bgm/thbgm.fmt").
pub fn normalize_path(path: &str) -> String {
    let replaced = path.replace('\\', "/");
    let absolute = replaced.starts_with('/');
    let mut parts: Vec<&str> = Vec::new();
    for part in replaced.split('/') {
        match part {
            "" | "." => {}
            ".." => {
                if let Some(last) = parts.last() {
                    if *last != ".." {
                        parts.pop();
                    }
                }
            }
            other => parts.push(other),
        }
    }
    let mut out = String::new();
    if absolute {
        out.push('/');
    }
    out.push_str(&parts.join("/"));
    out
}

// ---------------------------------------------------------------------------
// Virtual file system + Win32-like file API shims
// ---------------------------------------------------------------------------

static mut g_VfsFiles: Option<HashMap<String, Vec<u8>>> = None;
static mut g_VfsStreamSizes: Option<HashMap<String, usize>> = None;

fn with_vfs<R>(f: impl FnOnce(&mut HashMap<String, Vec<u8>>) -> R) -> R {
    unsafe {
        let map = (*core::ptr::addr_of_mut!(g_VfsFiles)).get_or_insert_with(HashMap::new);
        f(map)
    }
}

fn with_vfs_streams<R>(f: impl FnOnce(&mut HashMap<String, usize>) -> R) -> R {
    unsafe {
        let map = (*core::ptr::addr_of_mut!(g_VfsStreamSizes)).get_or_insert_with(HashMap::new);
        f(map)
    }
}

pub fn vfs_put_file(name: &str, data: &[u8]) {
    let key = normalize_path(name);
    with_vfs(|map| {
        map.insert(key, data.to_vec());
    });
}

// Large read-only files (thbgm.dat) stay in JS memory and are read on demand
// instead of being copied into the wasm linear memory.
pub fn vfs_register_stream(name: &str, size: usize) {
    let key = normalize_path(name);
    with_vfs_streams(|map| {
        map.insert(key, size);
    });
}

fn vfs_stream_size(name: &str) -> Option<usize> {
    let key = normalize_path(name);
    with_vfs_streams(|map| map.get(&key).copied())
}

pub fn vfs_read_file(name: &str) -> Option<Vec<u8>> {
    let key = normalize_path(name);
    with_vfs(|map| map.get(&key).cloned())
}

pub fn vfs_file_exists(name: &str) -> bool {
    let key = normalize_path(name);
    with_vfs(|map| map.contains_key(&key)) || vfs_stream_size(&key).is_some()
}

pub fn vfs_remove_file(name: &str) -> bool {
    let key = normalize_path(name);
    let removed = with_vfs(|map| map.remove(&key).is_some());
    let removed_stream = with_vfs_streams(|map| map.remove(&key).is_some());
    removed || removed_stream
}

pub fn vfs_list_files() -> Vec<String> {
    let mut names = with_vfs(|map| map.keys().cloned().collect::<Vec<String>>());
    let streams = with_vfs_streams(|map| map.keys().cloned().collect::<Vec<String>>());
    names.extend(streams);
    names.sort();
    names.dedup();
    names
}

static mut g_Resources: Option<HashMap<String, Vec<u8>>> = None;

fn with_resources<R>(f: impl FnOnce(&mut HashMap<String, Vec<u8>>) -> R) -> R {
    unsafe {
        let map = (*core::ptr::addr_of_mut!(g_Resources)).get_or_insert_with(HashMap::new);
        f(map)
    }
}

pub fn resource_put(name: &str, data: &[u8]) {
    with_resources(|map| {
        map.insert(name.to_string(), data.to_vec());
    });
}

pub fn load_resource(name: &str) -> Option<Vec<u8>> {
    with_resources(|map| map.get(name).cloned())
}

struct OpenHandle {
    key: String,
    data: Vec<u8>,
    size: usize,
    streamed: bool,
    pos: usize,
    access: DWORD,
}

static mut g_OpenHandles: Option<HashMap<HANDLE, OpenHandle>> = None;
static mut g_NextHandle: HANDLE = 1;
static mut g_LastError: DWORD = 0;

fn with_handles<R>(f: impl FnOnce(&mut HashMap<HANDLE, OpenHandle>) -> R) -> R {
    unsafe {
        let map = (*core::ptr::addr_of_mut!(g_OpenHandles)).get_or_insert_with(HashMap::new);
        f(map)
    }
}

pub fn CreateFileA(
    filename: &str,
    desired_access: DWORD,
    _share_mode: DWORD,
    _security_attributes: usize,
    creation_disposition: DWORD,
    _flags_and_attributes: DWORD,
    _template_file: usize,
) -> HANDLE {
    let key = normalize_path(filename);
    let mut streamed = false;
    let mut stream_size = 0usize;
    let mut opened = false;
    if creation_disposition == CREATE_ALWAYS || creation_disposition == OPEN_ALWAYS {
        with_vfs(|map| {
            if creation_disposition == CREATE_ALWAYS || !map.contains_key(&key) {
                map.insert(key.clone(), Vec::new());
            }
        });
        opened = true;
    } else if with_vfs(|map| map.contains_key(&key)) {
        opened = true;
    } else if let Some(size) = vfs_stream_size(&key) {
        streamed = true;
        stream_size = size;
        opened = true;
    }
    if !opened {
        unsafe {
            g_LastError = 2; // ERROR_FILE_NOT_FOUND
        }
        return INVALID_HANDLE_VALUE;
    }
    let data = if streamed {
        Vec::new()
    } else {
        with_vfs(|map| map.get(&key).cloned()).unwrap_or_default()
    };
    let size = if streamed { stream_size } else { data.len() };
    unsafe {
        let handle = g_NextHandle;
        g_NextHandle = g_NextHandle.wrapping_add(1);
        if g_NextHandle == INVALID_HANDLE_VALUE || g_NextHandle == 0 {
            g_NextHandle = 1;
        }
        with_handles(|map| {
            map.insert(
                handle,
                OpenHandle {
                    key,
                    data,
                    size,
                    streamed,
                    pos: 0,
                    access: desired_access,
                },
            );
        });
        handle
    }
}

pub fn ReadFile(handle: HANDLE, buffer: &mut [u8]) -> DWORD {
    if handle == INVALID_HANDLE_VALUE {
        return 0;
    }
    with_handles(|map| {
        if let Some(h) = map.get_mut(&handle) {
            let remaining = h.size.saturating_sub(h.pos);
            let count = remaining.min(buffer.len());
            if count == 0 {
                return 0;
            }
            let read = if h.streamed {
                #[cfg(target_arch = "wasm32")]
                {
                    js_read_file_chunk(&h.key, h.pos as u32, &mut buffer[..count]) as usize
                }
                #[cfg(not(target_arch = "wasm32"))]
                {
                    0usize
                }
            } else {
                buffer[..count].copy_from_slice(&h.data[h.pos..h.pos + count]);
                count
            };
            h.pos += read;
            read as DWORD
        } else {
            0
        }
    })
}

pub fn WriteFile(handle: HANDLE, data: &[u8]) -> DWORD {
    if handle == INVALID_HANDLE_VALUE {
        return 0;
    }
    with_handles(|map| {
        if let Some(h) = map.get_mut(&handle) {
            if (h.access & GENERIC_WRITE) == 0 || h.streamed {
                return 0;
            }
            let end = h.pos.saturating_add(data.len());
            if end > h.data.len() {
                h.data.resize(end, 0);
            }
            h.data[h.pos..h.pos + data.len()].copy_from_slice(data);
            h.size = h.data.len();
            h.pos = end;
            data.len() as DWORD
        } else {
            0
        }
    })
}

pub fn CloseHandle(handle: HANDLE) -> BOOL {
    if handle == INVALID_HANDLE_VALUE {
        return FALSE;
    }
    let removed = with_handles(|map| map.remove(&handle));
    match removed {
        Some(h) => {
            if (h.access & GENERIC_WRITE) != 0 && !h.streamed {
                with_vfs(|map| {
                    map.insert(h.key.clone(), h.data.clone());
                });
            }
            TRUE
        }
        None => FALSE,
    }
}

pub fn SetFilePointer(handle: HANDLE, distance: LONG, _distance_high: usize, method: DWORD) -> DWORD {
    if handle == INVALID_HANDLE_VALUE {
        return u32::MAX;
    }
    with_handles(|map| {
        if let Some(h) = map.get_mut(&handle) {
            let base = match method {
                FILE_BEGIN => 0i64,
                FILE_CURRENT => h.pos as i64,
                FILE_END => h.size as i64,
                _ => return u32::MAX,
            };
            let new_pos = base + distance as i64;
            if new_pos < 0 {
                unsafe {
                    g_LastError = 131; // ERROR_NEGATIVE_SEEK
                }
                return u32::MAX;
            }
            h.pos = new_pos as usize;
            h.pos as DWORD
        } else {
            u32::MAX
        }
    })
}

pub fn GetFileSize(handle: HANDLE) -> DWORD {
    if handle == INVALID_HANDLE_VALUE {
        return 0;
    }
    with_handles(|map| {
        map.get(&handle)
            .map(|h| h.size.min(u32::MAX as usize) as DWORD)
            .unwrap_or(0)
    })
}

pub fn DeleteFileA(filename: &str) -> BOOL {
    if vfs_remove_file(filename) {
        TRUE
    } else {
        FALSE
    }
}

pub fn GetLastError() -> DWORD {
    unsafe { g_LastError }
}

pub fn FormatMessageA(error_code: DWORD) -> String {
    format!("Win32 error {}", error_code)
}

pub fn GetModuleFileNameA(_module: usize) -> String {
    // Browser has no executable path; relative paths resolve against the VFS.
    String::new()
}

pub fn MessageBoxA(_window: usize, text: &str, title: &str, _flags: u32) -> i32 {
    platform_message_box(text, title);
    1
}

// ---------------------------------------------------------------------------
// Version / process / keyboard / joystick shims
// ---------------------------------------------------------------------------

// Win32 OSVERSIONINFOA / GetVersionExA. The browser has no legacy Windows
// version, so report a modern Windows NT 10.0 (platform 2).
pub const VER_PLATFORM_WIN32s: DWORD = 0;
pub const VER_PLATFORM_WIN32_WINDOWS: DWORD = 1;
pub const VER_PLATFORM_WIN32_NT: DWORD = 2;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OSVERSIONINFOA {
    pub dwOSVersionInfoSize: DWORD,
    pub dwMajorVersion: DWORD,
    pub dwMinorVersion: DWORD,
    pub dwBuildNumber: DWORD,
    pub dwPlatformId: DWORD,
    pub szCSDVersion: [u8; 128],
}

impl OSVERSIONINFOA {
    pub const fn new() -> Self {
        Self {
            dwOSVersionInfoSize: 0,
            dwMajorVersion: 0,
            dwMinorVersion: 0,
            dwBuildNumber: 0,
            dwPlatformId: 0,
            szCSDVersion: [0; 128],
        }
    }
}

pub fn GetVersionExA(version: &mut OSVERSIONINFOA) -> BOOL {
    version.dwMajorVersion = 10;
    version.dwMinorVersion = 0;
    version.dwBuildNumber = 19045;
    version.dwPlatformId = VER_PLATFORM_WIN32_NT;
    version.szCSDVersion = [0; 128];
    TRUE
}

// Win32 STARTUPINFOA / PROCESS_INFORMATION / CreateProcessA. Process launch is
// not available in the browser; the shim always fails with ERROR_NOT_SUPPORTED.
pub const CW_USEDEFAULT: i32 = i32::MIN;
pub const SW_SHOWDEFAULT: u16 = 10;
pub const NORMAL_PRIORITY_CLASS: DWORD = 0x0000_0020;
pub const STILL_ACTIVE: DWORD = 259;
pub const ERROR_NOT_SUPPORTED: DWORD = 50;

#[repr(C)]
pub struct STARTUPINFOA {
    pub cb: DWORD,
    pub lpReserved: *mut core::ffi::c_void,
    pub lpDesktop: *mut core::ffi::c_void,
    pub lpTitle: *mut core::ffi::c_void,
    pub dwX: i32,
    pub dwY: i32,
    pub dwXSize: i32,
    pub dwYSize: i32,
    pub dwXCountChars: i32,
    pub dwYCountChars: i32,
    pub dwFillAttribute: DWORD,
    pub dwFlags: DWORD,
    pub wShowWindow: u16,
    pub cbReserved2: u16,
    pub lpReserved2: *mut core::ffi::c_void,
    pub hStdInput: HANDLE,
    pub hStdOutput: HANDLE,
    pub hStdError: HANDLE,
}

impl STARTUPINFOA {
    pub const fn new() -> Self {
        Self {
            cb: 0,
            lpReserved: core::ptr::null_mut(),
            lpDesktop: core::ptr::null_mut(),
            lpTitle: core::ptr::null_mut(),
            dwX: 0,
            dwY: 0,
            dwXSize: 0,
            dwYSize: 0,
            dwXCountChars: 0,
            dwYCountChars: 0,
            dwFillAttribute: 0,
            dwFlags: 0,
            wShowWindow: 0,
            cbReserved2: 0,
            lpReserved2: core::ptr::null_mut(),
            hStdInput: 0,
            hStdOutput: 0,
            hStdError: 0,
        }
    }
}

#[repr(C)]
pub struct PROCESS_INFORMATION {
    pub hProcess: HANDLE,
    pub hThread: HANDLE,
    pub dwProcessId: DWORD,
    pub dwThreadId: DWORD,
}

impl PROCESS_INFORMATION {
    pub const fn new() -> Self {
        Self {
            hProcess: 0,
            hThread: 0,
            dwProcessId: 0,
            dwThreadId: 0,
        }
    }
}

pub fn CreateProcessA(
    _application_name: Option<&str>,
    _command_line: &str,
    _process_attributes: *mut core::ffi::c_void,
    _thread_attributes: *mut core::ffi::c_void,
    _inherit_handles: BOOL,
    _creation_flags: DWORD,
    _environment: *mut core::ffi::c_void,
    _current_directory: Option<&str>,
    _startup_info: &STARTUPINFOA,
    _process_info: &mut PROCESS_INFORMATION,
) -> BOOL {
    unsafe {
        g_LastError = ERROR_NOT_SUPPORTED;
    }
    FALSE
}

pub fn GetExitCodeProcess(_handle: HANDLE, exit_code: &mut DWORD) -> BOOL {
    *exit_code = 0;
    FALSE
}

// Keyboard state buffer filled by the JS bridge (see WebBridge::web_set_key_state).
// Win32 convention: bit 0x80 in byte[vk] means the key is held down.
static mut g_KeyboardState: [u8; 256] = [0; 256];

pub fn GetKeyboardState(state: &mut [u8; 256]) -> BOOL {
    unsafe {
        state.copy_from_slice(&*core::ptr::addr_of!(g_KeyboardState));
    }
    TRUE
}

pub fn SetKeyboardState(state: &[u8; 256]) -> BOOL {
    unsafe {
        *core::ptr::addr_of_mut!(g_KeyboardState) = *state;
    }
    TRUE
}

pub fn set_key_state(vk: u32, pressed: bool) {
    let index = vk as usize;
    if index >= 256 {
        return;
    }
    unsafe {
        let state = &mut *core::ptr::addr_of_mut!(g_KeyboardState);
        if pressed {
            state[index] |= 0x80;
        } else {
            state[index] &= !0x80;
        }
    }
}

pub fn set_keyboard_state_raw(state: &[u8; 256]) {
    SetKeyboardState(state);
}

pub fn get_keyboard_state_raw() -> [u8; 256] {
    unsafe { *core::ptr::addr_of!(g_KeyboardState) }
}

pub fn clear_keyboard_state() {
    unsafe {
        *core::ptr::addr_of_mut!(g_KeyboardState) = [0; 256];
    }
}

// ---------------------------------------------------------------------------
// Win32 thread/event/timer/message shims used by Sound.cpp / Midi.cpp.
// The web target is single-threaded: handles are fake ids, waits complete
// immediately and timers are no-ops. TODO(WebAudio): drive BGM streaming and
// MIDI timers from the WebAudio clock.
// ---------------------------------------------------------------------------
pub const WAIT_OBJECT_0: u32 = 0;
pub const WAIT_TIMEOUT: u32 = 258;
pub const INFINITE: u32 = 0xFFFF_FFFF;
pub const QS_KEY: u32 = 0x0001;
pub const QS_MOUSEMOVE: u32 = 0x0002;
pub const QS_MOUSEBUTTON: u32 = 0x0004;
pub const QS_POSTMESSAGE: u32 = 0x0008;
pub const QS_TIMER: u32 = 0x0010;
pub const QS_PAINT: u32 = 0x0020;
pub const QS_HOTKEY: u32 = 0x0080;
pub const WM_QUIT: u32 = 0x0012;
pub const PM_REMOVE: u32 = 0x0001;

static mut g_NextEventHandle: HANDLE = 0xF000_0000;

pub fn CreateEventA(
    _security_attributes: usize,
    _manual_reset: BOOL,
    _initial_state: BOOL,
    _name: Option<&str>,
) -> HANDLE {
    unsafe {
        let handle = g_NextEventHandle;
        g_NextEventHandle = g_NextEventHandle.wrapping_add(1);
        if g_NextEventHandle == 0 || g_NextEventHandle == INVALID_HANDLE_VALUE {
            g_NextEventHandle = 0xF000_0000;
        }
        handle
    }
}

pub fn WaitForSingleObject(_handle: HANDLE, _milliseconds: DWORD) -> DWORD {
    WAIT_OBJECT_0
}

pub fn PostThreadMessageA(_thread_id: DWORD, _message: UINT, _wparam: WPARAM, _lparam: LPARAM) -> BOOL {
    TRUE
}

pub fn MsgWaitForMultipleObjects(
    _count: DWORD,
    _handles: *const HANDLE,
    _wait_all: BOOL,
    _milliseconds: DWORD,
    _wake_mask: DWORD,
) -> DWORD {
    WAIT_OBJECT_0
}

pub fn SetTimer(_window: HWND, _id: usize, _elapsed: UINT, _timer_proc: usize) -> usize {
    1
}

pub fn KillTimer(_window: HWND, _id: usize) -> BOOL {
    TRUE
}

pub fn Sleep(_milliseconds: DWORD) {
    // Single-threaded web: no blocking sleep.
}

pub fn timeBeginPeriod(_period: UINT) -> UINT {
    0
}

pub fn timeEndPeriod(_period: UINT) -> UINT {
    0
}

pub fn timeKillEvent(_timer_id: UINT) -> UINT {
    0
}

// ---------------------------------------------------------------------------
// WinMM MIDI output shims. The reconstructed MidiOutputView parses and
// schedules MIDI events; actual note synthesis is TODO(WebAudio/WebMIDI).
// ---------------------------------------------------------------------------
pub const MMSYSERR_NOERROR: u32 = 0;
pub type HMIDIOUT = HANDLE;

#[repr(C)]
pub struct MIDIHDR {
    pub lpData: *mut i8,
    pub dwBufferLength: u32,
    pub dwBytesRecorded: u32,
    pub dwUser: usize,
    pub dwFlags: u32,
    pub dwLoops: u32,
    pub lpNext: *mut MIDIHDR,
    pub reserved: usize,
}

impl MIDIHDR {
    pub const fn new() -> Self {
        Self {
            lpData: core::ptr::null_mut(),
            dwBufferLength: 0,
            dwBytesRecorded: 0,
            dwUser: 0,
            dwFlags: 0,
            dwLoops: 0,
            lpNext: core::ptr::null_mut(),
            reserved: 0,
        }
    }
}

pub fn midiOutReset(_handle: HMIDIOUT) -> u32 {
    MMSYSERR_NOERROR
}

pub fn midiOutClose(_handle: HMIDIOUT) -> u32 {
    MMSYSERR_NOERROR
}

pub fn midiOutShortMsg(_handle: HMIDIOUT, _message: u32) -> u32 {
    MMSYSERR_NOERROR
}

pub fn midiOutPrepareHeader(_handle: HMIDIOUT, _header: *mut MIDIHDR, _size: u32) -> u32 {
    MMSYSERR_NOERROR
}

pub fn midiOutUnprepareHeader(_handle: HMIDIOUT, _header: *mut MIDIHDR, _size: u32) -> u32 {
    MMSYSERR_NOERROR
}

pub fn midiOutLongMsg(_handle: HMIDIOUT, _header: *mut MIDIHDR, _size: u32) -> u32 {
    MMSYSERR_NOERROR
}

// WinMM joystick shims. The browser has no WinMM joystick slots, so queries
// report an unplugged device; keyboard input remains functional.
pub const JOYERR_UNPLUGGED: u32 = 167;
pub const MMSYSERR_NODRIVER: u32 = 6;

pub fn joyGetPosEx(_id: u32, _info: &mut InputJoystickInfoView) -> u32 {
    JOYERR_UNPLUGGED
}

pub fn joyGetDevCapsA(_id: u32, _caps: &mut InputJoystickCapsView, _size: u32) -> u32 {
    MMSYSERR_NODRIVER
}

#[cfg(test)]
pub(crate) static g_PlatformTestLock: std::sync::Mutex<()> = std::sync::Mutex::new(());
