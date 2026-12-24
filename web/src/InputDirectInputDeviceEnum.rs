// Port of InputDirectInputDeviceEnum.cpp.

use core::ffi::c_void;

use crate::InputPolling::{g_InputPadDevices, InputDeviceView};

pub type InputCreateDeviceFn = unsafe extern "system" fn(
    input: *mut InputDirectInput8View,
    deviceGuid: *const c_void,
    output: *mut *mut InputDeviceView,
    outer: *mut c_void,
) -> i32;

#[repr(C)]
pub struct InputDirectInput8VtableView {
    pub queryInterface: *mut c_void,
    pub addRef: *mut c_void,
    pub release: *mut c_void,
    pub CreateDevice: Option<InputCreateDeviceFn>,
}

#[repr(C)]
pub struct InputDirectInput8View {
    pub vtable: *mut InputDirectInput8VtableView,
}

// Original global storage is in ProductData.asm (0x491C34 in the target).
pub static mut g_InputDirectInput8: *mut InputDirectInput8View = core::ptr::null_mut();

// Original 0x43BAF0: EnumDevices callback scans until one candidate can be
// instantiated. The incoming device instance's GUID begins at offset +4.
pub fn InputEnumPadDeviceCallback(
    deviceDescription: *const u8,
    _context: *mut c_void,
) -> i32 {
    unsafe {
        let first_pad = (*core::ptr::addr_of!(g_InputPadDevices))[0];
        if first_pad.is_null() {
            let input = g_InputDirectInput8;
            if input.is_null() {
                return 1;
            }
            let vtable = (*input).vtable;
            if vtable.is_null() {
                return 1;
            }
            if let Some(create_device) = (*vtable).CreateDevice {
                let guid = deviceDescription.add(4) as *const c_void;
                let output = core::ptr::addr_of_mut!(g_InputPadDevices[0]);
                if create_device(input, guid, output, core::ptr::null_mut()) < 0 {
                    return 1;
                }
            } else {
                return 1;
            }
        }
    }
    0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pad_enum_callback_with_null_global_stops_scan() {
        // No DirectInput device is present on web; the callback reports failure
        // to stop the enumeration without dereferencing a null vtable.
        let description = [0u8; 32];
        assert_eq!(
            InputEnumPadDeviceCallback(description.as_ptr(), core::ptr::null_mut()),
            1
        );
    }
}
