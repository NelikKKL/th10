// Port of EnemySoundQueue.hpp (partial queue view; behavior methods are
// implemented by later sound/enemy batches).

#[repr(C)]
pub struct EnemySoundQueueView {
    pub unknown000: [u8; 0x408],
    pub cueValues: [i32; 134],
    pub activeSoundIds: [i32; 12],
    pub sampleCounts: [i32; 12],
    pub samples: [[i32; 128]; 12],
}

impl EnemySoundQueueView {
    pub const fn new() -> Self {
        Self {
            unknown000: [0; 0x408],
            cueValues: [0; 134],
            activeSoundIds: [0; 12],
            sampleCounts: [0; 12],
            samples: [[0; 128]; 12],
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sound_queue_layout() {
        assert_eq!(core::mem::offset_of!(EnemySoundQueueView, cueValues), 0x408);
        assert_eq!(core::mem::size_of::<EnemySoundQueueView>(), 0x1e80);
    }
}
