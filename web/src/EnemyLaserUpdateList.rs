// Port of EnemyLaserUpdateList.cpp.

use core::ffi::c_void;
use core::mem::MaybeUninit;

use crate::AnmManager::g_AnmGameSpeed;
use crate::EnemyLaser::{
    EnemyLaserCommonStorageView, EnemyLaserConstructionBaseView, EnemyLaserDeleteNode,
    EnemyLaserManagerStorageView, EnemyLaserVectorView,
};
use crate::GameManager::g_GameManager;

impl EnemyLaserManagerStorageView {
    // Target 0x0041C330..0x0041C441: UpdateLinkedLasers
    pub unsafe fn UpdateLinkedLasers(&mut self) -> i32 {
        let this = self as *mut EnemyLaserManagerStorageView;
        let mut laser = (*this).sentinel.next as *mut EnemyLaserConstructionBaseView;
        if laser.is_null() {
            return 1;
        }

        loop {
            let next = (*laser).next as *mut EnemyLaserConstructionBaseView;
            let mut expired = false;
            if (*laser).removalPhase != 0 {
                let phase = (*laser).removalPhase.wrapping_add(1);
                (*laser).removalPhase = phase;
                expired = phase >= 2;
            }
            if expired || (*laser).unknown00C == 1 {
                (*laser).Unlink();
                (*this).count -= 1;
                let previous = (*laser).previous;
                let following = (*laser).next;
                (*previous).next = following;
                if !following.is_null() {
                    (*following).previous = previous;
                }
                if (*this).tail == laser as *mut EnemyLaserCommonStorageView {
                    (*this).tail = previous;
                }
                EnemyLaserDeleteNode(laser);
            } else if (*laser).Update() != 0 {
                (*laser).Unlink();
                (*this).count -= 1;
                let previous = (*laser).previous;
                let following = (*laser).next;
                (*previous).next = following;
                if !following.is_null() {
                    (*following).previous = previous;
                }
                if (*this).tail == laser as *mut EnemyLaserCommonStorageView {
                    (*this).tail = previous;
                }
                EnemyLaserDeleteNode(laser);
            } else {
                (*laser).timer.Tick();
            }
            laser = next;
            if laser.is_null() {
                break;
            }
        }
        1
    }

    // Target 0x0041C880..0x0041C8B5: AccumulatePointChecks
    pub unsafe fn AccumulatePointChecks(
        &mut self,
        point: *mut EnemyLaserVectorView,
        radius: f32,
    ) -> i32 {
        let mut total: i32 = 0;
        let mut laser =
            self.sentinel.next as *mut EnemyLaserConstructionBaseView;
        while !laser.is_null() {
            let next = (*laser).next as *mut EnemyLaserConstructionBaseView;
            if (*laser).unknown00C != 1 {
                total = total.wrapping_add((*laser).CheckPoint(point, radius));
            }
            laser = next;
        }
        total
    }
}

// EnemyLaserUpdateList.cpp local bitfield view over GameManager m_Flags (+0x58).
#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct LaserFrameFlagBits {
    pub raw: u32,
}

impl LaserFrameFlagBits {
    pub fn paused(&self) -> u32 {
        self.raw & 1
    }
    pub fn frozen(&self) -> u32 {
        (self.raw >> 1) & 1
    }
    pub fn idle(&self) -> u32 {
        (self.raw >> 2) & 1
    }
    pub fn deferred(&self) -> u32 {
        (self.raw >> 10) & 1
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LaserFrameFlagView {
    pub unused000: [u8; 0x58],
    pub bits: LaserFrameFlagBits,
}

impl LaserFrameFlagView {
    pub fn zeroed() -> Self {
        Self {
            unused000: [0u8; 0x58],
            bits: LaserFrameFlagBits { raw: 0 },
        }
    }
}

// Original registered Chain callback at 0x0041C480.
pub unsafe extern "C" fn EnemyLaserUpdateCallback(owner: *mut c_void) -> i32 {
    let manager = owner as *mut EnemyLaserManagerStorageView;
    if manager.is_null() || g_GameManager.is_null() {
        return 1;
    }
    let game = g_GameManager as *const LaserFrameFlagView;
    let bits = (*game).bits;
    if (bits.paused() | bits.idle()) != 0 {
        return 1;
    }
    if bits.deferred() != 0 {
        return 1;
    }
    if bits.frozen() != 0 {
        let oldSpeed = g_AnmGameSpeed;
        g_AnmGameSpeed = 0.0f32;
        let result = (*manager).UpdateLinkedLasers();
        g_AnmGameSpeed = oldSpeed;
        return result;
    }
    (*manager).UpdateLinkedLasers()
}

// The registered draw-chain callback at original 0x0041C4E0.
pub unsafe extern "C" fn EnemyLaserDrawCallback(owner: *mut c_void) -> i32 {
    if g_GameManager.is_null() {
        return 1;
    }
    let game = g_GameManager as *const LaserFrameFlagView;
    if (*game).bits.idle() == 0 {
        return EnemyLaserDrawList(owner);
    }
    1
}

// Target 0x0041C450..0x0041C47A: laser draw-list traversal.
pub unsafe fn EnemyLaserDrawList(owner: *mut c_void) -> i32 {
    let manager = owner as *mut EnemyLaserManagerStorageView;
    if manager.is_null() {
        return 1;
    }
    let mut laser = (*manager).sentinel.next as *mut EnemyLaserConstructionBaseView;
    while !laser.is_null() {
        let next = (*laser).next as *mut EnemyLaserConstructionBaseView;
        if (*laser).unknown00C != 1 {
            (*laser).Draw();
        }
        laser = next;
    }
    1
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::GameManager::GameManager;

    #[test]
    fn laser_frame_flag_layout() {
        assert_eq!(core::mem::size_of::<LaserFrameFlagBits>(), 4);
        assert_eq!(core::mem::offset_of!(LaserFrameFlagView, bits), 0x58);
        let bits = LaserFrameFlagBits { raw: 0x0000_0403 };
        assert_eq!(bits.paused(), 1);
        assert_eq!(bits.frozen(), 1);
        assert_eq!(bits.idle(), 0);
        assert_eq!(bits.deferred(), 1);
    }

    #[test]
    fn update_and_draw_callbacks_gate_on_flags() {
        unsafe {
            let prevGame = g_GameManager;
            let prevSpeed = g_AnmGameSpeed;
            let mut frameView = LaserFrameFlagView::zeroed();
            g_GameManager = &mut frameView as *mut LaserFrameFlagView as *mut GameManager;

            let mut managerBox = Box::new(EnemyLaserManagerStorageView::zeroed());
            let manager = &mut *managerBox as *mut EnemyLaserManagerStorageView;
            (*manager).tail = core::ptr::addr_of_mut!((*manager).sentinel)
                as *mut EnemyLaserConstructionBaseView
                as *mut EnemyLaserCommonStorageView;

            // Running (all clear): empty linked list returns 1.
            assert_eq!(
                EnemyLaserUpdateCallback(manager as *mut c_void),
                1
            );
            // Idle bit (m_Flags & 4) gates both update and draw.
            frameView.bits.raw = 4;
            assert_eq!(EnemyLaserUpdateCallback(manager as *mut c_void), 1);
            assert_eq!(EnemyLaserDrawCallback(manager as *mut c_void), 1);
            // Paused and deferred also gate the update callback.
            frameView.bits.raw = 1;
            assert_eq!(EnemyLaserUpdateCallback(manager as *mut c_void), 1);
            frameView.bits.raw = 0x400;
            assert_eq!(EnemyLaserUpdateCallback(manager as *mut c_void), 1);
            // Draw runs only when idle is clear.
            frameView.bits.raw = 0;
            assert_eq!(EnemyLaserDrawCallback(manager as *mut c_void), 1);
            // Frozen runs the list with g_AnmGameSpeed forced to zero.
            frameView.bits.raw = 2;
            g_AnmGameSpeed = 2.5;
            assert_eq!(EnemyLaserUpdateCallback(manager as *mut c_void), 1);
            assert_eq!(g_AnmGameSpeed, 2.5);

            g_GameManager = prevGame;
            g_AnmGameSpeed = prevSpeed;
        }
    }

    #[test]
    fn empty_manager_helpers() {
        let mut manager = EnemyLaserManagerStorageView::zeroed();
        unsafe {
            assert_eq!(manager.UpdateLinkedLasers(), 1);
            let mut point = EnemyLaserVectorView {
                x: 0.0,
                y: 0.0,
                z: 0.0,
            };
            assert_eq!(manager.AccumulatePointChecks(&mut point, 10.0), 0);
            assert!(manager.sentinel.next.is_null());
        }
    }
}
