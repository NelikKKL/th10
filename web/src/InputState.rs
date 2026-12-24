// Port of InputState.hpp + InputState.cpp.

#[repr(C)]
pub struct FrontEndInputView {
    pub current: u32,
    pub repeated: u16,
    pub pressed: u16,
    pub mask008: u32,
    pub unknown00C: [u8; 0x1e],
    pub replayHoldCounter: u16,
    pub previousRaw: u16,
    pub previousHeld: u16,
    pub repeatFlags: u16,
    pub frameMask032: u16,
    pub frameMask034: u16,
    pub unknown036: u16,
    pub repeatCounters: [u16; 16],
}

impl FrontEndInputView {
    pub const fn new() -> Self {
        Self {
            current: 0,
            repeated: 0,
            pressed: 0,
            mask008: 0,
            unknown00C: [0; 0x1e],
            replayHoldCounter: 0,
            previousRaw: 0,
            previousHeld: 0,
            repeatFlags: 0,
            frameMask032: 0,
            frameMask034: 0,
            unknown036: 0,
            repeatCounters: [0; 16],
        }
    }

    pub fn raw(&self) -> u16 {
        (self.current & 0xffff) as u16
    }

    pub fn previous(&self) -> u16 {
        (self.current >> 16) as u16
    }

    pub fn set_raw(&mut self, value: u16) {
        self.current = (self.current & 0xffff_0000) | (value as u32);
    }

    pub fn set_previous(&mut self, value: u16) {
        self.current = (self.current & 0x0000_ffff) | ((value as u32) << 16);
    }

    pub fn IsActiveInline(&self, mask: u16) -> bool {
        ((self.pressed & mask) != 0) || ((self.repeated & mask) != 0)
    }

    pub fn UpdateDebugRepeat(&mut self) {
        let mut bits: u16 = self.previousRaw;
        self.repeated = 0;
        let mut i: usize = 0;
        while i < 16 {
            if (bits & 1) != 0 {
                self.repeatCounters[i] = self.repeatCounters[i].wrapping_add(1);
                if self.repeatCounters[i] >= 26 {
                    self.repeatFlags |= 1;
                    self.repeatCounters[i] = self.repeatCounters[i].wrapping_sub(8);
                }
            } else {
                self.repeatCounters[i] = 0;
            }
            bits >>= 1;
            i += 1;
        }
        self.frameMask032 = (self.previousRaw ^ self.previousHeld) & self.previousRaw;
        self.frameMask034 = (self.previousRaw ^ self.previousHeld) & !self.previousRaw;
    }
}

pub static mut g_FrontEndInput: FrontEndInputView = FrontEndInputView::new();
