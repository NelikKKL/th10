// Port of GuiMessage.cpp: EnemyKillAll and the GuiMessageVmView constructor.

use core::ffi::c_void;

use crate::AnmManager::{
    g_AnmRenderManagerView, g_AsciiManagerView, AnmFloat3View, AnmLoadedView, AnmRenderManagerView,
    AnmVmView,
};
use crate::EnemyCancel::EnemyCancelBulletRecord;
use crate::Gui::{
    g_EnemyBulletManager, g_EnemyLaserManager, g_EnemyManager, BulletManagerView,
    EnemyEffectWaitManager, EnemyManagerView, GuiMessageVmIdStorageView, GuiMessageVmView,
    GUI_MESSAGE_TEXT_LINE_0, GUI_MESSAGE_TEXT_LINE_1,
};

// EnemyCancelBulletRecord is declared in EnemyLaser/BulletManager TUs in the
// original; the maintained port exposes it from EnemyCancel.rs.

// Complete target 0x0040E6A0 (182 bytes). The argument owns the traversal and
// timer; effect resources deliberately come from the global enemy manager.
pub unsafe fn EnemyKillAll(manager: *mut EnemyManagerView) {
    let mut node = (*manager).enemyListHead;
    while !node.is_null() {
        let enemy = (*node).enemy;
        let next = (*node).next;
        if !enemy.is_null() {
            let flags = (*enemy).runtime.flags;
            if ((flags & 0x50u32) == 0 && (flags & 0xc000u32) == 0)
                || (flags & 0x80u32) != 0
            {
                if (*enemy).runtime.deathEffectScript >= 0 {
                    let index = (*enemy).runtime.deathEffectResourceIndex as usize;
                    let resource = (*g_EnemyManager)
                        .resources
                        .effectResources[index] as *mut AnmLoadedView;
                    let position = &(*enemy).runtime.worldMotion.position
                        as *const crate::Gui::PlayerFloat3
                        as *const AnmFloat3View;
                    (*resource).CreateVmAtWorldVariant0(
                        (*enemy).runtime.deathEffectScript,
                        position,
                    );
                }
                (*enemy).runtime.flags |= 0x20000u32;
            }
        }
        node = next;
    }

    // Retail reads the pointed-to scale as volatile before the subframe.
    let timerScale = (*manager).timer.scale;
    (*manager).timer.previous = (*manager).timer.current;
    let scaleValue = *timerScale;
    if scaleValue > 0.99f32 && scaleValue < 1.01f32 {
        // Native i386 timer advances one 32-bit word, including INT_MAX wrap.
        let nextTimeBits = ((*manager).timer.current as u32).wrapping_add(1);
        (*manager).timer.current = nextTimeBits as i32;
        (*manager).timer.subframe += 1.0f32;
    } else {
        (*manager).timer.subframe = scaleValue + (*manager).timer.subframe;
        (*manager).timer.current = (*manager).timer.subframe as i32;
    }
}

unsafe fn ResolveDialogueTextVm(
    manager: *mut AnmRenderManagerView,
    id: &mut GuiMessageVmIdStorageView,
) -> *mut AnmVmView {
    let vm = (*manager).FindVm(id.as_id());
    if vm.is_null() {
        id.value = 0;
    }
    vm
}

impl GuiMessageVmView {
    // Complete target 0x00415B00 (683 bytes). Member construction precedes
    // the target bulk clear; ordinary new in the real caller owns failure
    // cleanup.
    pub unsafe fn construct_at(this: *mut GuiMessageVmView, record: *const u8) {
        let message = this;
        core::ptr::write_bytes(message, 0, 1);
        (*message).lifetimeTimer.SetCurrent(0);
        (*message).instructionTimer.SetCurrent(0);
        (*message).unknown58 = 0;
        (*message).waitTimer.SetCurrent(0);
        (*message).currentInstruction = record as *mut u8;

        let mut anm = g_AnmRenderManagerView;
        let mut text = (*g_AsciiManagerView).textAnm;
        let mut vm = (*anm).AllocateVm();
        (*vm).renderLayer = 15;
        (*vm).flags35C |= 0x40000000u32;
        (*text).InitializeVm(vm, 0);
        anm = g_AnmRenderManagerView;
        {
            let createdId = (*anm).AddVmVariant0(vm);
            (*message).vmIds[GUI_MESSAGE_TEXT_LINE_0].value = createdId.value;
        }

        text = (*g_AsciiManagerView).textAnm;
        vm = (*anm).AllocateVm();
        (*vm).renderLayer = 15;
        (*vm).flags35C |= 0x40000000u32;
        (*text).InitializeVm(vm, 1);
        anm = g_AnmRenderManagerView;
        {
            let createdId = (*anm).AddVmVariant0(vm);
            (*message).vmIds[GUI_MESSAGE_TEXT_LINE_1].value = createdId.value;
        }

        let line0 = ResolveDialogueTextVm(anm, &mut (*message).vmIds[GUI_MESSAGE_TEXT_LINE_0]);
        (*line0).glyphWidth = 16;
        (*line0).glyphHeight = 16;
        let line1 = ResolveDialogueTextVm(anm, &mut (*message).vmIds[GUI_MESSAGE_TEXT_LINE_1]);
        (*line1).glyphWidth = 16;
        (*line1).glyphHeight = 16;

        (*message).textPositions[0] = AnmFloat3View::from_xyz(8.0, 0.0, 0.0);
        (*message).alternatingLine = 0;
        (*message).textColors[0] = 0x00f8_f08f;
        (*message).textColors[1] = 0x0080_88ff;
        (*message).activeSide = 0;
        (*message).textPositions[1] = AnmFloat3View::from_xyz(24.0, 0.0, 0.0);

        let bullets = g_EnemyBulletManager as *mut BulletManagerView;
        let mut bullet = (*bullets).bullets.as_mut_ptr();
        let mut remainingBullets = 2000;
        loop {
            if (*bullet).state != 0 && (*bullet).state != 3 {
                EnemyCancelBulletRecord(bullet as *mut u8);
            }
            bullet = bullet.add(1);
            remainingBullets -= 1;
            if remainingBullets == 0 {
                break;
            }
        }

        let laserManager = g_EnemyLaserManager as *mut EnemyEffectWaitManager;
        let mut laser = (*laserManager).head;
        while !laser.is_null() {
            let next = (*laser).next;
            if (*laser).state != 1 {
                (*laser).ApplyClear(0);
            }
            laser = next;
        }
        EnemyKillAll(g_EnemyManager);
    }

    // Value-returning constructor wrapper for Rust callers.
    pub unsafe fn new(record: *const u8) -> Self {
        let mut message = Self::zeroed();
        Self::construct_at(&mut message as *mut GuiMessageVmView, record);
        message
    }
}

// Silence unused import warning for c_void if constructors change; the
// module-level allow already covers unused imports, this keeps the intent.
#[allow(dead_code)]
fn _gui_message_c_void_marker(_: *mut c_void) {}
