// Port of Rng.hpp.

#[derive(Clone, Copy)]
#[repr(C)]
pub struct RngView {
    pub seed: u16,
    pub savedSeed: u16,
    pub generationCount: u32,
}

impl RngView {
    pub const fn new() -> Self {
        Self {
            seed: 0,
            savedSeed: 0,
            generationCount: 0,
        }
    }

    pub fn GetRandomU32InRange(&mut self, range: u32) -> u32 {
        if range != 0 {
            self.GetRandomU32() % range
        } else {
            0
        }
    }

    pub fn GetRandomF32InRange(&mut self, range: f32) -> f32 {
        self.GetRandomF32() * range
    }
}

pub static mut g_RngView: RngView = RngView::new();
pub static mut g_AlternateRngView: RngView = RngView::new();
