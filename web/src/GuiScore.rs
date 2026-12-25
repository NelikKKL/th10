// Port of GuiScore.hpp.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GuiScoreView {
    pub unknown00: i32,
    pub score: i32,
}

impl GuiScoreView {
    pub const fn new() -> Self {
        Self {
            unknown00: 0,
            score: 0,
        }
    }

    pub fn Add(&mut self, amount: i32) {
        self.score = self.score.wrapping_add(amount / 10);
        if self.score >= 1_000_000_000 {
            self.score = 999_999_999;
        }
    }
}

// ProductData.asm aliases g_GuiScore with g_GameScoreState (0x474C40); the
// leading two words are unknown00 and score.
pub use crate::GameScoreState::g_GameScoreState as g_GuiScore;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gui_score_add_and_clamp() {
        let mut score = GuiScoreView::new();
        score.Add(1234);
        assert_eq!(score.score, 123);
        score.score = 999_999_990;
        score.Add(1000);
        assert_eq!(score.score, 999_999_999);
        assert_eq!(core::mem::size_of::<GuiScoreView>(), 8);
    }
}
