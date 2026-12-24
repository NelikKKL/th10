// Port of EclWorldAnchor.hpp + EclWorldAnchor.cpp.

use crate::AnmManager::AnmFloat3View;

// Target globals: a persistent 3-float screen-space anchor at 0x497D80 and
// its state bit at 0x497D8C. Data allocation and original names remain open.
pub static mut g_EclWorldAnchor: AnmFloat3View = AnmFloat3View::new();
pub static mut g_EclWorldAnchorFlags: u32 = 0;
// ProductData.asm initializers (shared aliases with the bullet draw offsets):
//   g_EclWorldOffsetX = 0x43600000 = 224.0f
//   g_EclWorldOffsetY = 0x41800000 = 16.0f
pub static mut g_EclWorldOffsetX: f32 = 224.0;
pub static mut g_EclWorldOffsetY: f32 = 16.0;

// Target 0x00418810..0x0041884F: return the published world-to-screen point.
// Native compiler-private input uses EAX, not a proved C++ source ABI (Rust
// takes the AnmFloat3View pointer directly).
pub fn PublishEclWorldAnchor(position: *const AnmFloat3View) -> *mut AnmFloat3View {
    let enabled: u32 = 1u32;
    unsafe {
        let prior = *(core::ptr::addr_of!(g_EclWorldAnchorFlags) as *const u8);
        if (prior & (enabled as u8)) == 0 {
            g_EclWorldAnchorFlags |= enabled;
        }
        let worldX = (*position).x;
        let worldY = (*position).y;
        g_EclWorldAnchor.x = worldX + g_EclWorldOffsetX;
        g_EclWorldAnchor.y = worldY + g_EclWorldOffsetY;
        g_EclWorldAnchor.z = (*position).z;
        core::ptr::addr_of_mut!(g_EclWorldAnchor)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn publishes_offset_position_and_sets_enabled_bit() {
        unsafe {
            g_EclWorldAnchor = AnmFloat3View::new();
            g_EclWorldAnchorFlags = 0x100; // bit 0 clear, unrelated bits set
            g_EclWorldOffsetX = 224.0;
            g_EclWorldOffsetY = 16.0;

            let position = AnmFloat3View::from_xyz(10.0, -4.0, 3.5);
            let result = PublishEclWorldAnchor(&position);

            assert_eq!(g_EclWorldAnchorFlags, 0x101);
            assert_eq!(result, core::ptr::addr_of_mut!(g_EclWorldAnchor));
            assert_eq!(g_EclWorldAnchor.x, 234.0);
            assert_eq!(g_EclWorldAnchor.y, 12.0);
            assert_eq!(g_EclWorldAnchor.z, 3.5);

            // Repeated publish preserves already-set flag bits and overwrites
            // the anchor values.
            let second = AnmFloat3View::from_xyz(-224.0, -16.0, 9.0);
            let result2 = PublishEclWorldAnchor(&second);
            assert_eq!(g_EclWorldAnchorFlags, 0x101);
            assert_eq!(result2, result);
            assert_eq!(g_EclWorldAnchor.x, 0.0);
            assert_eq!(g_EclWorldAnchor.y, 0.0);
            assert_eq!(g_EclWorldAnchor.z, 9.0);

            // Restore defaults for any later test in the same process.
            g_EclWorldAnchor = AnmFloat3View::new();
            g_EclWorldAnchorFlags = 0;
            g_EclWorldOffsetX = 224.0;
            g_EclWorldOffsetY = 16.0;
        }
    }
}
