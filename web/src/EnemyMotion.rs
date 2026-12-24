// Port of EnemyMotion.cpp.
//
// EnemyMotion.cpp calls EnemyWrapAngle, whose body is implemented in
// EnemyEclDispatcher.cpp (ported in EnemyEclDispatcher.rs and re-exported
// here so existing crate::EnemyMotion::EnemyWrapAngle callers keep working).

use crate::Enemy::EnemyMotionView;

pub use crate::EnemyEclDispatcher::EnemyWrapAngle;

// Target 0x00413170-0x00413183 normalizes one motion angle and stores it in
// the +0x1C scalar used by the 0x11C/0x11E/0x120/0x122 ECL motion cases.
pub unsafe fn EnemySetMotionAngle(motion: *mut EnemyMotionView, angle: f32) {
    (*motion).value1C = EnemyWrapAngle(angle);
}
