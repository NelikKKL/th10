// Port of RandomMath.cpp (methods declared in Rng.hpp).

use crate::Rng::RngView;

impl RngView {
    pub fn GetRandomU16(&mut self) -> u16 {
        let temp: u16 = (self.seed ^ 0x9630u16).wrapping_sub(0x6553u16);
        self.seed = ((temp & 0xc000u16) >> 14).wrapping_add(temp.wrapping_mul(4));
        self.generationCount = self.generationCount.wrapping_add(1);
        self.seed
    }

    pub fn GetRandomU32(&mut self) -> u32 {
        let high = self.GetRandomU16();
        let low = self.GetRandomU16();
        ((high as u32) << 16) | (low as u32)
    }

    pub fn GetRandomF32(&mut self) -> f32 {
        (self.GetRandomU32() as f32) / (u32::MAX as f32)
    }

    pub fn GetRandomF32Signed(&mut self) -> f32 {
        let roll = self.GetRandomU32() as f32;
        roll / (i32::MAX as f32) - 1.0f32
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rng_advances_deterministically() {
        let mut rng = RngView::new();
        rng.seed = 0x1234;
        let hi = rng.GetRandomU16();
        let lo = rng.GetRandomU16();
        let expected = ((hi as u32) << 16) | (lo as u32);
        assert_eq!(rng.generationCount, 2);
        assert_eq!(rng.seed, lo);

        let mut rng2 = RngView::new();
        rng2.seed = 0x1234;
        assert_eq!(expected, rng2.GetRandomU32());
        assert_eq!(rng2.generationCount, 2);
    }
}
