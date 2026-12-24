// Port of RandomAdvance.cpp (methods declared in Rng.hpp).

use crate::Rng::RngView;

impl RngView {
    pub fn GetRandomU32SkipNextPair(&mut self) -> u32 {
        let r0 = self.GetRandomU16();
        let r1 = self.GetRandomU16();
        let _r2 = self.GetRandomU16();
        let _r3 = self.GetRandomU16();
        // Little-endian interpretation of result[0..2] in the original.
        (r0 as u32) | ((r1 as u32) << 16)
    }
}
