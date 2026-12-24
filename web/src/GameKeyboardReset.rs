// Port of GameKeyboardReset.cpp.

use crate::Platform;

pub fn ClearKeyboardHighBits() {
    let mut keyState = [0u8; 256];
    Platform::GetKeyboardState(&mut keyState);
    for i in 0..256 {
        keyState[i] &= 0x7f;
    }
    Platform::SetKeyboardState(&keyState);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Platform::g_PlatformTestLock;

    #[test]
    fn clear_keyboard_high_bits_preserves_low_bits() {
        let _guard = g_PlatformTestLock
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        let mut state = [0u8; 256];
        state[0x5a] = 0x80;
        state[0x10] = 0x81;
        state[0x1b] = 0xff;
        Platform::set_keyboard_state_raw(&state);
        ClearKeyboardHighBits();
        let result = Platform::get_keyboard_state_raw();
        assert_eq!(result[0x5a], 0x00);
        assert_eq!(result[0x10], 0x01);
        assert_eq!(result[0x1b], 0x7f);
        Platform::clear_keyboard_state();
    }
}
