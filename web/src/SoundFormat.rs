// Port of SoundFormat.hpp.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WAVEFORMATEX {
    pub wFormatTag: u16,
    pub nChannels: u16,
    pub nSamplesPerSec: u32,
    pub nAvgBytesPerSec: u32,
    pub nBlockAlign: u16,
    pub wBitsPerSample: u16,
    pub cbSize: u16,
}

impl WAVEFORMATEX {
    pub const fn new() -> Self {
        Self {
            wFormatTag: 0,
            nChannels: 0,
            nSamplesPerSec: 0,
            nAvgBytesPerSec: 0,
            nBlockAlign: 0,
            wBitsPerSample: 0,
            cbSize: 0,
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThBgmFormat {
    pub name: [u8; 16],
    pub startOffset: i32,
    pub preloadAllocSize: u32,
    pub introLength: i32,
    pub totalLength: i32,
    pub format: WAVEFORMATEX,
}

impl ThBgmFormat {
    pub const fn new() -> Self {
        Self {
            name: [0; 16],
            startOffset: 0,
            preloadAllocSize: 0,
            introLength: 0,
            totalLength: 0,
            format: WAVEFORMATEX::new(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bgm_format_layout() {
        assert_eq!(core::mem::size_of::<ThBgmFormat>(), 0x34);
        assert_eq!(core::mem::offset_of!(ThBgmFormat, startOffset), 0x10);
        assert_eq!(core::mem::offset_of!(ThBgmFormat, totalLength), 0x1c);
    }
}
