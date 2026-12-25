// Port of PlayerCollision.hpp + PlayerCollision.cpp.

use crate::Gui::g_GuiView;
use crate::Player::{Player, PlayerHandleCollisionHit};

// Maintained position view for the shared bullet/enemy collision callee.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct PlayerCollisionPositionView {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

#[repr(C)]
struct PlayerCollisionBounds2 {
    x: f32,
    y: f32,
}

// Target 0x004266B0. TH10 passes the three logical arguments in
// ECX=position, EDX=player and EAX=collisionSize.
impl PlayerCollisionPositionView {
    pub fn CheckPlayerCollision(
        &self,
        player: *mut Player,
        collisionSize: *const f32,
    ) -> i32 {
        unsafe {
            let sizeX = *collisionSize;
            let sizeY = *collisionSize.add(1);
            let mut boundsMin = PlayerCollisionBounds2 {
                x: self.x - sizeX * 0.5f32,
                y: self.y - sizeY * 0.5f32,
            };
            let mut boundsMax = PlayerCollisionBounds2 {
                x: self.x + sizeX * 0.5f32,
                y: self.y + sizeY * 0.5f32,
            };

            if (*player).derivedMin0.x > boundsMax.x
                || (*player).derivedMin0.y > boundsMax.y
                || (*player).derivedMax0.x < boundsMin.x
                || (*player).derivedMax0.y < boundsMin.y
            {
                boundsMin.x = self.x - 24.0f32;
                boundsMin.y = self.y - 24.0f32;
                boundsMax.x = self.x + 24.0f32;
                boundsMax.y = self.y + 24.0f32;
                if (*player).derivedMin0.x > boundsMax.x
                    || (*player).derivedMin0.y > boundsMax.y
                    || (*player).derivedMax0.x < boundsMin.x
                    || (*player).derivedMax0.y < boundsMin.y
                {
                    return 0;
                }
                return 2;
            }

            // g_PlayerDrawGate9EB8 is GuiView::message (ProductData 0x47770C).
            if (g_GuiView.is_null() || (*g_GuiView).message.is_null())
                && (*player).runtimeState != 2
                && (*player).runtimeState != 4
                && (*player).runtimeState != 3
            {
                if (*player).highlightTimer.current <= 0 {
                    PlayerHandleCollisionHit(player);
                }
                return 1;
            }
            0
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn collision_position_layout() {
        assert_eq!(core::mem::size_of::<PlayerCollisionPositionView>(), 0x0c);
    }
}
