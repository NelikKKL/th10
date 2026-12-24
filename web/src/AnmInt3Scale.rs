// Port of AnmInt3Scale.cpp.

use core::ops::Mul;

use crate::AnmManager::AnmInt3View;

impl Mul<f32> for AnmInt3View {
    type Output = Self;

    fn mul(self, scale: f32) -> Self {
        ScaledAnmInt3(self, scale)
    }
}

fn ScaledAnmInt3(value: AnmInt3View, scale: f32) -> AnmInt3View {
    AnmInt3View::from_xzy(
        (value.x as f32 * scale) as i32,
        (value.z as f32 * scale) as i32,
        (value.y as f32 * scale) as i32,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn int3_operator_mul_truncates_and_keeps_xyz() {
        let value = AnmInt3View::from_xzy(10, -20, 30); // x=10, y=30, z=-20
        let scaled = value * 0.55;
        assert_eq!((scaled.x, scaled.y, scaled.z), (5, 16, -11));
    }
}
