// Counters behind the ?debug overlay: they show where the chain
// "script thread -> shot -> bullet" breaks.
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};

pub static THREADS: AtomicU32 = AtomicU32::new(0);
pub static MISSING_SUBS: AtomicU32 = AtomicU32::new(0);
pub static SHOTS: AtomicU32 = AtomicU32::new(0);
pub static BULLETS: AtomicU32 = AtomicU32::new(0);

pub fn hit(counter: &AtomicU32) {
    counter.fetch_add(1, Relaxed);
}

pub fn report() -> String {
    let mut alive = 0u32;
    let (difficulty, budget);
    unsafe {
        let manager = crate::BulletManager::g_ScriptViewerBullets;
        if !manager.is_null() {
            for i in 0..2000 {
                if (*manager).bullets[i].state != 0 {
                    alive += 1;
                }
            }
        }
        difficulty = crate::ReplayManager::g_ReplayDifficulty;
        budget = crate::EclVm::g_EclVmBudgetHit;
    }
    let threads = THREADS.load(Relaxed);
    let missing = MISSING_SUBS.load(Relaxed);
    let shots = SHOTS.load(Relaxed);
    let bullets = BULLETS.load(Relaxed);
    format!(
        "diff={difficulty} threads={threads} missing={missing} shots={shots} \
         bullets={bullets} alive={alive} budget={budget}"
    )
}
