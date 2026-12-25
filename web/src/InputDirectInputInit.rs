// Port of InputDirectInputInit.cpp.
//
// Web platform note: DirectInput8 is not available in the browser. This file
// keeps the original structure and layout views, but DirectInput8Create is a
// local stub that always returns a failure HRESULT. Consequently
// g_InputDirectInput8 / owner->directInput8 stays null and InputInitializeDevices
// logs g_InputCreateFailureLog and returns -1. GetWindowLongA is also provided
// locally as a stub (Platform.rs is intentionally not modified).

use core::ffi::c_void;
use core::ptr::null_mut;

use crate::GameErrorContext::g_GameErrorContext;
use crate::InputDirectInputRange::InputDirectObjectInstanceView;
use crate::InputPolling::{g_InputKeyboardDevice, g_InputPadDevices, g_InputSupervisorFlags};
use crate::Main::{MainInputCapabilitiesView, MainSupervisorView};
use crate::Platform::{HINSTANCE, HWND};

// Local Win32 stub: the browser has no HWND/GWL_HINSTANCE (-6) value.
pub fn GetWindowLongA(_window: HWND, _index: i32) -> i32 {
    0
}

// Local DirectInput8Create stub. Returns a negative HRESULT (failure), so the
// caller clears owner->directInput8 and logs g_InputCreateFailureLog.
pub unsafe extern "system" fn DirectInput8Create(
    _instance: HINSTANCE,
    _version: u32,
    _iid: *const c_void,
    _out: *mut *mut c_void,
    _outer: *mut c_void,
) -> i32 {
    -1
}

// ProductData.asm data for DirectInput (values are irrelevant while the
// DirectInput8Create stub always fails; sizes are placeholders for the pointer
// arguments).
pub static g_InputDirectInputIID: [u8; 16] = [0; 16];
pub static g_InputKeyboardGuid: [u8; 16] = [0; 16];
pub static g_InputKeyboardDataFormat: [u8; 0x18] = [0; 0x18];
pub static g_InputJoystickDataFormat: [u8; 0x18] = [0; 0x18];

// ProductData.asm log strings (Shift-JIS decoded to UTF-8).
pub static g_InputCreateFailureLog: &str = "DirectInput が使用できません\r\n";
pub static g_InputKeyboardFormatFailureLog: &str =
    "DirectInput SetDataFormat が使用できません\r\n";
pub static g_InputKeyboardCoopFailureLog: &str =
    "DirectInput SetCooperativeLevel が使用できません\r\n";
pub static g_InputKeyboardAcquireLog: &str = "DirectInput は正常に初期化されました\r\n";
pub static g_InputJoystickEnumeratedLog: &str = "有効なパッドを発見しました\r\n";

// ---------------------------------------------------------------------------
// DirectInput interface/device views (InputDirectInputInit.cpp local copies)
// ---------------------------------------------------------------------------

pub type Direct8ReleaseFn = unsafe extern "system" fn(object: *mut InputDirect8Interface) -> u32;
pub type Direct8CreateDeviceFn = unsafe extern "system" fn(
    object: *mut InputDirect8Interface,
    guid: *const c_void,
    device: *mut *mut InputDirectDevice,
    outer: *mut c_void,
) -> i32;
pub type Direct8EnumDevicesCallback =
    Option<unsafe extern "system" fn(description: *const u8, context: *mut c_void) -> i32>;
pub type Direct8EnumDevicesFn = unsafe extern "system" fn(
    object: *mut InputDirect8Interface,
    device_type: u32,
    callback: Direct8EnumDevicesCallback,
    context: *mut c_void,
    flags: u32,
) -> i32;

#[repr(C)]
pub struct InputDirect8Methods {
    pub query: *mut c_void,
    pub addref: *mut c_void,
    pub Release: Option<Direct8ReleaseFn>,
    pub CreateDevice: Option<Direct8CreateDeviceFn>,
    pub EnumDevices: Option<Direct8EnumDevicesFn>,
}

#[repr(C)]
pub struct InputDirect8Interface {
    pub vtable: *mut InputDirect8Methods,
}

pub type DirectDeviceReleaseFn =
    unsafe extern "system" fn(object: *mut InputDirectDevice) -> u32;
pub type DirectDeviceGetCapabilitiesFn = unsafe extern "system" fn(
    object: *mut InputDirectDevice,
    capabilities: *mut MainInputCapabilitiesView,
) -> i32;
pub type DirectDeviceEnumObjectsCallback = Option<
    unsafe extern "system" fn(
        object: *const InputDirectObjectInstanceView,
        context: *mut c_void,
    ) -> i32,
>;
pub type DirectDeviceEnumObjectsFn = unsafe extern "system" fn(
    object: *mut InputDirectDevice,
    callback: DirectDeviceEnumObjectsCallback,
    context: *mut c_void,
    flags: u32,
) -> i32;
pub type DirectDeviceAcquireFn = unsafe extern "system" fn(object: *mut InputDirectDevice) -> i32;
pub type DirectDeviceSetDataFormatFn =
    unsafe extern "system" fn(object: *mut InputDirectDevice, format: *const c_void) -> i32;
pub type DirectDeviceSetCooperativeLevelFn =
    unsafe extern "system" fn(object: *mut InputDirectDevice, window: HWND, flags: u32) -> i32;

#[repr(C)]
pub struct InputDirectDeviceMethods {
    pub query: *mut c_void,
    pub addref: *mut c_void,
    pub Release: Option<DirectDeviceReleaseFn>,
    pub GetCapabilities: Option<DirectDeviceGetCapabilitiesFn>,
    pub EnumObjects: Option<DirectDeviceEnumObjectsFn>,
    pub GetProperty: *mut c_void,
    pub SetProperty: *mut c_void,
    pub Acquire: Option<DirectDeviceAcquireFn>,
    pub Unacquire: *mut c_void,
    pub GetDeviceState: *mut c_void,
    pub GetDeviceData: *mut c_void,
    pub SetDataFormat: Option<DirectDeviceSetDataFormatFn>,
    pub SetEventNotification: *mut c_void,
    pub SetCooperativeLevel: Option<DirectDeviceSetCooperativeLevelFn>,
}

#[repr(C)]
pub struct InputDirectDevice {
    pub vtable: *mut InputDirectDeviceMethods,
}

// ---------------------------------------------------------------------------
// InputDeviceOwnerView (offsets match the original 32-bit receiver)
// ---------------------------------------------------------------------------

#[repr(C)]
pub struct InputDeviceOwnerView {
    pub unknown000: [u8; 0x0c],
    pub directInput8: *mut InputDirect8Interface, // +0x0c / global 0x491c34
    pub keyboard: *mut InputDirectDevice,         // +0x10 / global 0x491c38
    pub joystick: *mut InputDirectDevice,         // +0x14 / global 0x491c3c
    pub unknown018: [u8; 0x48 - 0x18],
    pub window: HWND,                    // +0x48
    pub unknown04C: [u8; 0x150 - 0x4c],
    pub flags: u32, // +0x150
}

impl InputDeviceOwnerView {
    // Target original 0x00421D20: conditional release and clear of the parent
    // DirectInput8 pointer.
    pub fn ReleaseDirectInput8(&mut self) {
        let input = self.directInput8;
        if !input.is_null() {
            unsafe {
                let vtable = (*input).vtable;
                if !vtable.is_null() {
                    if let Some(release) = (*vtable).Release {
                        release(input);
                    }
                }
            }
            self.directInput8 = null_mut();
        }
    }
}

// Callback thunks with the __stdcall ABI expected by DirectInput vtable
// slots. The Rust callback bodies live in InputDirectInputDeviceEnum.rs /
// InputDirectInputRange.rs.
unsafe extern "system" fn InputEnumPadDeviceCallbackThunk(
    description: *const u8,
    context: *mut c_void,
) -> i32 {
    crate::InputDirectInputDeviceEnum::InputEnumPadDeviceCallback(description, context)
}

unsafe extern "system" fn InputEnumAxisRangeCallbackThunk(
    object: *const InputDirectObjectInstanceView,
    context: *mut c_void,
) -> i32 {
    crate::InputDirectInputRange::InputEnumAxisRangeCallback(object, context)
}

unsafe fn ReleaseDirectDevice(device: *mut InputDirectDevice) {
    if device.is_null() {
        return;
    }
    let vtable = (*device).vtable;
    if vtable.is_null() {
        return;
    }
    if let Some(release) = (*vtable).Release {
        release(device);
    }
}

// DirectInput8Create and the two enumeration callbacks have their real
// external code/data boundaries. The success/failure cleanup is not omitted.
pub unsafe fn InputInitializeDevices(owner: *mut InputDeviceOwnerView) -> i32 {
    if owner.is_null() {
        return -1;
    }
    let instance =
        GetWindowLongA((*owner).window, -6) as isize as HINSTANCE;
    if ((*owner).flags & 0x08u32) != 0 {
        return -1;
    }

    let iid = g_InputDirectInputIID.as_ptr() as *const c_void;
    let out = &mut (*owner).directInput8 as *mut *mut InputDirect8Interface
        as *mut *mut c_void;
    if DirectInput8Create(instance, 0x800u32, iid, out, null_mut()) < 0 {
        (*owner).directInput8 = null_mut();
        (*core::ptr::addr_of_mut!(g_GameErrorContext)).Log(g_InputCreateFailureLog);
        return -1;
    }

    let input = (*owner).directInput8;
    if input.is_null() {
        (*core::ptr::addr_of_mut!(g_GameErrorContext)).Log(g_InputCreateFailureLog);
        return -1;
    }
    let create_device_result = {
        let vtable = (*input).vtable;
        if vtable.is_null() {
            -1
        } else if let Some(create_device) = (*vtable).CreateDevice {
            let guid = g_InputKeyboardGuid.as_ptr() as *const c_void;
            create_device(
                input,
                guid,
                &mut (*owner).keyboard as *mut *mut InputDirectDevice,
                null_mut(),
            )
        } else {
            -1
        }
    };
    if create_device_result < 0 {
        if !(*owner).directInput8.is_null() {
            (*owner).ReleaseDirectInput8();
        }
        (*core::ptr::addr_of_mut!(g_GameErrorContext)).Log(g_InputCreateFailureLog);
        return -1;
    }

    let keyboard = (*owner).keyboard;
    let set_format_result = {
        if keyboard.is_null() {
            -1
        } else {
            let vtable = (*keyboard).vtable;
            if vtable.is_null() {
                -1
            } else if let Some(set_format) = (*vtable).SetDataFormat {
                set_format(
                    keyboard,
                    g_InputKeyboardDataFormat.as_ptr() as *const c_void,
                )
            } else {
                -1
            }
        }
    };
    if set_format_result < 0 {
        if !(*owner).keyboard.is_null() {
            ReleaseDirectDevice((*owner).keyboard);
            (*owner).keyboard = null_mut();
        }
        if !(*owner).directInput8.is_null() {
            (*owner).ReleaseDirectInput8();
        }
        (*core::ptr::addr_of_mut!(g_GameErrorContext)).Log(g_InputKeyboardFormatFailureLog);
        return -1;
    }

    let set_coop_result = {
        if keyboard.is_null() {
            -1
        } else {
            let vtable = (*keyboard).vtable;
            if vtable.is_null() {
                -1
            } else if let Some(set_coop) = (*vtable).SetCooperativeLevel {
                set_coop(keyboard, (*owner).window, 0x16u32)
            } else {
                -1
            }
        }
    };
    if set_coop_result < 0 {
        if !(*owner).keyboard.is_null() {
            ReleaseDirectDevice((*owner).keyboard);
            (*owner).keyboard = null_mut();
        }
        (*owner).ReleaseDirectInput8();
        (*core::ptr::addr_of_mut!(g_GameErrorContext)).Log(g_InputKeyboardCoopFailureLog);
        return -1;
    }

    let keyboard = (*owner).keyboard;
    if !keyboard.is_null() {
        let vtable = (*keyboard).vtable;
        if !vtable.is_null() {
            if let Some(acquire) = (*vtable).Acquire {
                acquire(keyboard);
            }
        }
    }
    (*core::ptr::addr_of_mut!(g_GameErrorContext)).Log(g_InputKeyboardAcquireLog);

    let input = (*owner).directInput8;
    if !input.is_null() {
        let vtable = (*input).vtable;
        if !vtable.is_null() {
            if let Some(enum_devices) = (*vtable).EnumDevices {
                enum_devices(
                    input,
                    4,
                    Some(InputEnumPadDeviceCallbackThunk),
                    null_mut(),
                    1,
                );
            }
        }
    }

    if !(*owner).joystick.is_null() {
        let joystick = (*owner).joystick;
        let vtable = (*joystick).vtable;
        if !vtable.is_null() {
            if let Some(set_format) = (*vtable).SetDataFormat {
                set_format(
                    joystick,
                    g_InputJoystickDataFormat.as_ptr() as *const c_void,
                );
            }
            if let Some(set_coop) = (*vtable).SetCooperativeLevel {
                set_coop(joystick, (*owner).window, 10);
            }
            let supervisor = core::ptr::addr_of_mut!(crate::Main::g_MainSupervisorView);
            (*supervisor).padCapabilities.size =
                core::mem::size_of::<MainInputCapabilitiesView>() as u32;
            if let Some(get_capabilities) = (*vtable).GetCapabilities {
                get_capabilities(
                    joystick,
                    &mut (*supervisor).padCapabilities,
                );
            }
            if let Some(enum_objects) = (*vtable).EnumObjects {
                enum_objects(
                    joystick,
                    Some(InputEnumAxisRangeCallbackThunk),
                    null_mut(),
                    0,
                );
            }
        }
        (*core::ptr::addr_of_mut!(g_GameErrorContext)).Log(g_InputJoystickEnumeratedLog);
    }
    0
}

// Original 0x43BA90: input initialization thread entry. Keep its two observed
// input-device availability bits separate from the enumerator callback.
pub unsafe extern "C" fn InputDeviceInitThread() -> i32 {
    g_InputSupervisorFlags &= !0x600u32;
    let supervisor =
        core::ptr::addr_of_mut!(crate::Main::g_MainSupervisorView) as *mut InputDeviceOwnerView;
    InputInitializeDevices(supervisor);
    let mut flags = g_InputSupervisorFlags;
    let keyboard_bit = if !g_InputKeyboardDevice.is_null() {
        1u32 << 9
    } else {
        0
    };
    flags ^= (flags ^ keyboard_bit) & 0x200u32;
    let pad_bit = if !g_InputPadDevices[0].is_null() {
        1u32 << 10
    } else {
        0
    };
    flags ^= (flags ^ pad_bit) & 0x400u32;
    g_InputSupervisorFlags = flags;
    // DirectInput is unavailable on the web; PollInputFrame falls back to the
    // Win32 keyboard-state path when flag 0x200 is clear.
    crate::InputPolling::g_InputEnabled = 1;
    flags as i32
}

#[cfg(all(test, target_pointer_width = "32"))]
#[test]
fn input_device_owner_layout_matches_native_32bit() {
    assert_eq!(
        core::mem::offset_of!(InputDeviceOwnerView, directInput8),
        0x0c
    );
    assert_eq!(
        core::mem::offset_of!(InputDeviceOwnerView, keyboard),
        0x10
    );
    assert_eq!(
        core::mem::offset_of!(InputDeviceOwnerView, joystick),
        0x14
    );
    assert_eq!(core::mem::offset_of!(InputDeviceOwnerView, window), 0x48);
    assert_eq!(core::mem::offset_of!(InputDeviceOwnerView, flags), 0x150);
    assert_eq!(core::mem::size_of::<InputDeviceOwnerView>(), 0x154);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::InputPolling::INPUT_PAD_DEVICE_COUNT;
    use crate::Platform::g_PlatformTestLock;

    #[test]
    fn input_device_init_thread_with_zeroed_globals() {
        let _guard = g_PlatformTestLock
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        unsafe {
            let prev_flags = g_InputSupervisorFlags;
            let prev_keyboard = g_InputKeyboardDevice;
            let prev_pads = g_InputPadDevices;
            let prev_supervisor = core::mem::replace(
                &mut *core::ptr::addr_of_mut!(crate::Main::g_MainSupervisorView),
                MainSupervisorView::zeroed(),
            );
            (*core::ptr::addr_of_mut!(g_GameErrorContext)).ResetBuffer();

            g_InputSupervisorFlags = 0x600;
            g_InputKeyboardDevice = null_mut();
            g_InputPadDevices = [null_mut(); INPUT_PAD_DEVICE_COUNT];

            let result = InputDeviceInitThread();
            assert_eq!(result, 0);
            assert_eq!(g_InputSupervisorFlags & 0x600, 0);
            assert_eq!(g_InputSupervisorFlags, 0);

            // Keyboard + first pad present: both bits are set by the
            // availability update.
            let mut dummy: crate::InputPolling::InputDeviceView =
                core::mem::MaybeUninit::zeroed().assume_init();
            let dummy_ptr = &mut dummy as *mut _;
            g_InputSupervisorFlags = 0;
            g_InputKeyboardDevice = dummy_ptr;
            g_InputPadDevices[0] = dummy_ptr;

            let result = InputDeviceInitThread();
            assert_eq!(g_InputSupervisorFlags & 0x200, 0x200);
            assert_eq!(g_InputSupervisorFlags & 0x400, 0x400);
            assert_eq!(g_InputSupervisorFlags, 0x600);
            assert_eq!(result, 0x600);

            (*core::ptr::addr_of_mut!(g_GameErrorContext)).ResetBuffer();
            g_InputSupervisorFlags = prev_flags;
            g_InputKeyboardDevice = prev_keyboard;
            g_InputPadDevices = prev_pads;
            *core::ptr::addr_of_mut!(crate::Main::g_MainSupervisorView) = prev_supervisor;
        }
    }

    #[test]
    fn direct_input_stub_fails_and_keeps_null() {
        unsafe {
            assert!(DirectInput8Create(0, 0x800, null_mut(), null_mut(), null_mut()) < 0);
        }
        let mut owner = InputDeviceOwnerView {
            unknown000: [0; 0x0c],
            directInput8: null_mut(),
            keyboard: null_mut(),
            joystick: null_mut(),
            unknown018: [0; 0x48 - 0x18],
            window: 0,
            unknown04C: [0; 0x150 - 0x4c],
            flags: 0,
        };
        unsafe {
            let result = InputInitializeDevices(&mut owner as *mut InputDeviceOwnerView);
            assert_eq!(result, -1);
        }
        assert!(owner.directInput8.is_null());
    }
}
