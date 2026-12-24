// Port of InputWinmmJoystickCapabilities.cpp.

use crate::InputPolling::{InputJoystickCapsView, InputJoystickInfoView};
use crate::Platform;

// Original Shift-JIS bytes of g_InputJoystickNotDetectedMessage
// (ProductData.asm 0x470580). Kept as bytes to preserve the source encoding.
pub static g_InputJoystickNotDetectedMessage: [u8; 41] = [
    0x8e, 0x67, 0x82, 0xa6, 0x82, 0xe9, 0x83, 0x70, 0x83, 0x62, 0x83, 0x68, 0x82, 0xaa, 0x91, 0xb6,
    0x8d, 0xdd, 0x82, 0xb5, 0x82, 0xc8, 0x82, 0xa2, 0x82, 0xe6, 0x82, 0xa4, 0x82, 0xc5, 0x82, 0xb7,
    0x81, 0x41, 0x8e, 0x63, 0x94, 0x4f, 0x0d, 0x0a, 0x00,
];

// Decoded form of the message above, for GameErrorContext::Log(&str).
const INPUT_JOYSTICK_NOT_DETECTED_MESSAGE_UTF8: &str =
    "\u{4f7f}\u{3048}\u{308b}\u{30d1}\u{30c3}\u{30c9}\u{304c}\u{5b58}\u{5728}\u{3057}\u{306a}\u{3044}\u{3088}\u{3046}\u{3067}\u{3059}\u{3001}\u{6b8b}\u{5ff5}\r\n";

// Original TH10 0x0044A0C0: probe WINMM slots 0 and 1 and load joystick
// capabilities only after one position query succeeds. Return is a 16-bit
// availability flag; the high half of EAX is unspecified by this routine.
pub fn InputReadWinmmJoystickCapabilities() -> u16 {
    let mut info = InputJoystickInfoView::new();
    info.size = core::mem::size_of::<InputJoystickInfoView>() as u32;
    info.flags = 0xff;
    if Platform::joyGetPosEx(0, &mut info) != 0 && Platform::joyGetPosEx(1, &mut info) != 0 {
        unsafe {
            let context =
                &mut *core::ptr::addr_of_mut!(crate::GameErrorContext::g_GameErrorContext);
            context.Log(INPUT_JOYSTICK_NOT_DETECTED_MESSAGE_UTF8);
        }
        return 1;
    }
    unsafe {
        let caps_ptr = core::ptr::addr_of_mut!(crate::InputPolling::g_InputJoystickCaps)
            as *mut InputJoystickCapsView;
        Platform::joyGetDevCapsA(
            0,
            &mut *caps_ptr,
            core::mem::size_of::<InputJoystickCapsView>() as u32,
        );
    }
    0
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Platform::g_PlatformTestLock;

    #[test]
    fn winmm_joystick_reports_not_detected() {
        let _guard = g_PlatformTestLock
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        assert_eq!(InputReadWinmmJoystickCapabilities(), 1);
        unsafe {
            let context =
                &mut *core::ptr::addr_of_mut!(crate::GameErrorContext::g_GameErrorContext);
            context.ResetBuffer();
        }
    }
}

