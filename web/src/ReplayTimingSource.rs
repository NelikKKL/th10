// Port of ReplayTimingSource.hpp.

#[repr(C, packed(4))]
#[derive(Clone, Copy)]
pub struct ReplayTimingSource {
    pub unknown000: [u8; 0x24],
    pub lagNumerator: f64,
    pub lagDenominator: f64,
}

pub static mut g_ReplayTimingSource: *mut ReplayTimingSource = core::ptr::null_mut();

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn replay_timing_source_layout() {
        assert_eq!(core::mem::size_of::<ReplayTimingSource>(), 0x34);
        assert_eq!(core::mem::offset_of!(ReplayTimingSource, lagNumerator), 0x24);
        assert_eq!(core::mem::offset_of!(ReplayTimingSource, lagDenominator), 0x2c);
    }
}
