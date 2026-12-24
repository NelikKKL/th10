// Port of LaserLinePoint.cpp.

use crate::EnemyLaser::{EnemyLaserLineView, EnemyLaserVectorView};

// Original TH10 JP 1.00a @0x0041E4D0 (226 bytes). Vtable 0x0046DA60 slot +0x20.
// Rotate a 3D point into the beam's local XY plane and test the full beam
// length/half-width including the caller-specified circle radius.
impl EnemyLaserLineView {
    pub unsafe fn CheckPoint(&mut self, point: *mut EnemyLaserVectorView, radius: f32) -> i32 {
        let relative = EnemyLaserVectorView {
            x: (*point).x - self.position.x,
            y: (*point).y - self.position.y,
            z: (*point).z - self.position.z,
        };

        let negAngle = -(self.angle as f64);
        let sine = negAngle.sin();
        let cosine = negAngle.cos();
        let localX = (relative.x as f64 * cosine - relative.y as f64 * sine) as f32;
        let localY = (relative.x as f64 * sine + relative.y as f64 * cosine) as f32;

        let forwardNear = localX - radius;
        let transverseNear = localY - radius;
        let forwardFar = localX + radius;
        let transverseFar = localY + radius;
        // Native FCOMP/FNSTSW accepts unordered inputs at each of these four
        // comparisons. Negated strict rejects preserve that native edge case.
        if !(forwardNear > self.length)
            && !(transverseNear > self.width * 0.5f32)
            && !(forwardFar < 0.0f32)
            && !(transverseFar < self.width * -0.5f32)
        {
            return 2;
        }
        0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn make_line() -> EnemyLaserLineView {
        let mut line = EnemyLaserLineView::zeroed();
        line.position = EnemyLaserVectorView {
            x: 0.0,
            y: 0.0,
            z: 0.0,
        };
        line.angle = 0.0;
        line.length = 100.0;
        line.width = 20.0;
        line
    }

    #[test]
    fn point_inside_beam_returns_two() {
        let mut line = make_line();
        let mut point = EnemyLaserVectorView {
            x: 50.0,
            y: 0.0,
            z: 0.0,
        };
        unsafe {
            assert_eq!(line.CheckPoint(&mut point, 1.0), 2);
        }
    }

    #[test]
    fn point_beyond_tip_or_side_returns_zero() {
        let mut line = make_line();
        let mut beyond = EnemyLaserVectorView {
            x: 150.0,
            y: 0.0,
            z: 0.0,
        };
        let mut side = EnemyLaserVectorView {
            x: 50.0,
            y: 20.0,
            z: 0.0,
        };
        unsafe {
            assert_eq!(line.CheckPoint(&mut beyond, 1.0), 0);
            assert_eq!(line.CheckPoint(&mut side, 1.0), 0);
        }
    }
}
