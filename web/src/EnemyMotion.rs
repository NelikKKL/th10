// Port of EnemyMotion.cpp.
//
// EnemyMotion.cpp calls EnemyWrapAngle, whose body is implemented in
// EnemyEclDispatcher.cpp (not ported yet). It is kept as a todo!() stub so
// EnemySetMotionAngle type-checks until the dispatcher batch lands.

use crate::Enemy::EnemyMotionView;

// TODO(EnemyEclDispatcher.cpp): EnemyWrapAngle body not ported yet.
pub fn EnemyWrapAngle(angle: f32) -> f32 {
    let _ = angle;
    todo!("EnemyEclDispatcher.cpp: EnemyWrapAngle not ported yet")
}

// Target 0x00413170-0x00413183 normalizes one motion angle and stores it in
// the +0x1C scalar used by the 0x11C/0x11E/0x120/0x122 ECL motion cases.
pub unsafe fn EnemySetMotionAngle(motion: *mut EnemyMotionView, angle: f32) {
    (*motion).value1C = EnemyWrapAngle(angle);
}
