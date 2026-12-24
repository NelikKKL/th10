// Port of InputDirectInputRange.cpp.

use core::ffi::c_void;

use crate::InputPolling::{g_InputPadDevices, InputDeviceView};

#[repr(C)]
pub struct InputDirectObjectInstanceView {
    pub unknown000: [u8; 0x18],
    pub r#type: u32,
}

// DIPROPRANGE: 16-byte header followed by two signed joystick limits.
#[repr(C)]
pub struct InputAxisRangePropertyView {
    pub size: u32,
    pub headerSize: u32,
    pub object: u32,
    pub how: u32,
    pub minimum: i32,
    pub maximum: i32,
}

pub type InputSetPropertyFn = unsafe extern "system" fn(
    device: *mut InputDeviceView,
    property: *const c_void,
    range: *const InputAxisRangePropertyView,
) -> i32;

#[repr(C)]
pub struct InputSetPropertyVtableView {
    pub priorSlots: [*mut c_void; 6],
    pub SetProperty: Option<InputSetPropertyFn>,
}

pub fn InputEnumAxisRangeCallback(
    object: *const InputDirectObjectInstanceView,
    _context: *mut c_void,
) -> i32 {
    unsafe {
        let type_bits = (*object).r#type;
        if (type_bits & 3u32) != 0 {
            let range = InputAxisRangePropertyView {
                size: core::mem::size_of::<InputAxisRangePropertyView>() as u32,
                headerSize: 16,
                object: type_bits,
                how: 2,
                minimum: -1000,
                maximum: 1000,
            };
            let device = (*core::ptr::addr_of!(g_InputPadDevices))[0];
            if device.is_null() {
                return 1;
            }
            let vtable = (*device).vtable as *mut InputSetPropertyVtableView;
            if vtable.is_null() {
                return 1;
            }
            if let Some(set_property) = (*vtable).SetProperty {
                if set_property(device, 4usize as *const c_void, &range) < 0 {
                    return 0;
                }
            }
        }
    }
    1
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn axis_range_layout_and_unfiltered_type() {
        assert_eq!(core::mem::size_of::<InputAxisRangePropertyView>(), 0x18);
        let object = InputDirectObjectInstanceView {
            unknown000: [0; 0x18],
            r#type: 0,
        };
        assert_eq!(
            InputEnumAxisRangeCallback(&object, core::ptr::null_mut()),
            1
        );
    }
}
