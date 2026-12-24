// Port of GameConfiguration.hpp + ResetDefaults (body from GameManagerLifecycle.cpp).

pub static mut g_DefaultGameKeyBindings: [i16; 9] = [0, 1, 2, 3, -1, -1, -1, -1, 4];

#[derive(Clone, Copy)]
#[repr(C)]
pub struct GameConfigurationView {
    pub format: u32,
    pub keyBindings: [i16; 9],
    pub unknown016: u16,
    pub unknown018: u16,
    pub colorMode: i8,
    pub unknown01B: u8,
    pub unknown01C: u8,
    pub windowed: u8,
    pub frameskip: u8,
    pub unknown01F: u8,
    pub bgmVolume: i8,
    pub sfxVolume: i8,
    pub hintMode: i8,
    pub unknown023: [u8; 0x0d],
    pub options: u32,
}

impl GameConfigurationView {
    pub const fn new() -> Self {
        Self {
            format: 0,
            keyBindings: [0; 9],
            unknown016: 0,
            unknown018: 0,
            colorMode: 0,
            unknown01B: 0,
            unknown01C: 0,
            windowed: 0,
            frameskip: 0,
            unknown01F: 0,
            bgmVolume: 0,
            sfxVolume: 0,
            hintMode: 0,
            unknown023: [0; 0x0d],
            options: 0,
        }
    }

    pub fn ResetDefaults(&mut self) {
        *self = Self::new();
        self.colorMode = 0;
        self.unknown016 = 600;
        self.unknown018 = 600;
        self.unknown01B = 1;
        self.unknown01C = 1;
        self.options |= 0x100;
        self.format = 0x100003;
        self.windowed = 0;
        self.frameskip = 0;
        self.keyBindings = unsafe { g_DefaultGameKeyBindings };
        self.unknown01F = 2;
        self.hintMode = 0;
        self.bgmVolume = 100;
        self.sfxVolume = 80;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn configuration_defaults() {
        let mut config = GameConfigurationView::new();
        config.ResetDefaults();
        assert_eq!(std::mem::size_of::<GameConfigurationView>(), 0x34);
        assert_eq!(config.format, 0x100003);
        assert_eq!(config.unknown016, 600);
        assert_eq!(config.unknown018, 600);
        assert_eq!(config.options, 0x100);
        assert_eq!(config.bgmVolume, 100);
        assert_eq!(config.sfxVolume, 80);
        assert_eq!(config.unknown01F, 2);
        assert_eq!(config.keyBindings, [0, 1, 2, 3, -1, -1, -1, -1, 4]);
    }
}
