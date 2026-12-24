// Port of InputKeyboardSnapshot.cpp.

use crate::InputPolling::InputKeyboardSnapshotView;
use crate::Platform;

// TH10 0x44B010: use Win32 keys or DirectInput depending on supervisor flags.
impl InputKeyboardSnapshotView {
    pub fn ReadKeyboardState(&mut self, state: &mut [u8; 256]) -> i32 {
        state.fill(0);
        if unsafe { crate::InputPolling::g_InputEnabled } == 0 {
            return 0;
        }
        if (unsafe { crate::InputPolling::g_InputSupervisorFlags } & 0x200) == 0 {
            Platform::GetKeyboardState(state);
            return 0;
        }
        let device = unsafe { crate::InputPolling::g_InputKeyboardDevice };
        if device.is_null() {
            return 1;
        }
        let vtable = unsafe { (*device).vtable };
        if vtable.is_null() {
            return 1;
        }
        let result = match unsafe { (*vtable).GetDeviceState } {
            Some(get_state) => unsafe {
                get_state(device, 256, state.as_mut_ptr() as *mut core::ffi::c_void)
            },
            None => return 1,
        };
        if result == (0x8007_001eu32 as i32) {
            if let Some(acquire) = unsafe { (*vtable).Acquire } {
                unsafe {
                    acquire(device);
                }
            }
            return 1;
        }
        if result != 0 {
            if let Some(acquire) = unsafe { (*vtable).Acquire } {
                unsafe {
                    acquire(device);
                }
            }
        }
        1
    }
}
