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
    // Option orbs and script animations: do they exist, where, would they draw?
    let mut extra = String::new();
    unsafe {
        let anm = crate::AnmManager::g_AnmRenderManagerView;
        let player = crate::BulletManager::g_Player as *mut crate::Player::Player;
        if !anm.is_null() {
            let (mut total, mut hidden) = (0u32, 0u32);
            let mut node = (*anm).primaryVmListHead;
            while !node.is_null() && total < 8192 {
                let vm = (*node).owner as *const crate::AnmManager::AnmVmView;
                if !vm.is_null() {
                    total += 1;
                    if (*vm).visible() == 0
                        || (*vm).drawEnabled() == 0
                        || (*vm).primaryColor.alpha() == 0
                    {
                        hidden += 1;
                    }
                }
                node = (*node).next;
            }
            extra.push_str(&format!("\nanims={total} hidden={hidden}"));
            if !player.is_null() {
                let count = (*player).optionCount.clamp(0, 4) as usize;
                for i in 0..count {
                    let id = (*player).options[i].primaryVmId;
                    let key = crate::AnmVmId::AnmVmIdView::from_value(id as i32);
                    let vm = (*anm).FindVm(key);
                    if vm.is_null() {
                        extra.push_str(&format!("\norb{i}: MISSING id={id}"));
                        continue;
                    }
                    let (x, y) = ((*vm).positionOffset.x, (*vm).positionOffset.y);
                    let (scale, layer) = ((*vm).scaleX, (*vm).renderLayer);
                    let alpha = (*vm).primaryColor.alpha();
                    let (seen, on) = ((*vm).visible(), (*vm).drawEnabled());
                    extra.push_str(&format!(
                        "\norb{i}: x={x:.0} y={y:.0} scale={scale:.2} alpha={alpha} \
                         visible={seen} draw={on} layer={layer}"
                    ));
                }
            }
        }
    }
    format!(
        "diff={difficulty} threads={threads} missing={missing} shots={shots} \
         bullets={bullets} alive={alive} budget={budget}{extra}"
    )
}
