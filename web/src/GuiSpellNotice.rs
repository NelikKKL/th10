// Port of GuiSpellNotice.cpp: GuiShowScoreNotice and EnemyEndSpell (with the
// local CreateScoreNoticeDigit helper).

use core::ptr::addr_of_mut;

use crate::AnmManager::{g_AnmRenderManagerView, AnmLoadedView, AnmVmView};
use crate::AnmVmId::AnmVmIdView;
use crate::EnemyGameState::EnemyGameStateView;
use crate::EnemySoundQueue::EnemySoundQueueView;
use crate::GameScoreState::g_GameScoreState;
use crate::Gui::{
    g_GameAnimationSlots, g_GameStatisticsRows, g_GuiView, g_ReplayManager, GuiView,
    REPLAY_MANAGER_PLAYBACK,
};
use crate::GuiScore::g_GuiScore;
use crate::VmIdInterrupt::EnemyMarkPendingInterrupt;

unsafe fn CreateScoreNoticeDigit(
    loaded: *mut AnmLoadedView,
    scriptIndex: i32,
) -> AnmVmIdView {
    let vm: *mut AnmVmView = (*g_AnmRenderManagerView).AllocateVm();
    let flags = (*vm).flags35C;
    (*vm).renderLayer = 15;
    (*vm).flags35C = flags | 0x40000000u32;
    (*loaded).InitializeVm(vm, scriptIndex);
    (*g_AnmRenderManagerView).AddVmVariant0(vm)
}

// Physical owner: 640 code bytes plus a 28-byte switch table.
pub unsafe fn GuiShowScoreNotice(kind: i32, gui: *mut GuiView, value: i32) {
    match kind {
        0 => {
            (*gui).specialVmId9E14.MarkForDeletionAndClear();
            (*gui).specialVmId9E14.value =
                (*(*gui).frontAnm).CreateVmVariant0(0x47, 15).value;
            let mut visible: i32 = 0;
            let mut remaining = value;
            let mut divisor: i32 = 10000000;
            let mut index: i32 = 0;
            while index < 8 {
                let id = &mut (*gui).valueVmIds[index as usize] as *mut AnmVmIdView;
                (*id).MarkForDeletionAndClear();
                *id = CreateScoreNoticeDigit((*gui).frontAnm, 0x27 + index);
                let digit = remaining / divisor;
                let remainder = remaining % divisor;
                if digit != 0 {
                    visible = 1;
                }
                let vm = (*g_AnmRenderManagerView).FindVm(*id);
                if !vm.is_null() {
                    (*(*vm).anmFile).SetSprite(vm, digit + 8);
                }
                if visible == 0 {
                    (*id).ClearFlag2();
                } else {
                    (*id).SetFlag2();
                }
                remaining = remainder;
                divisor /= 10;
                index += 1;
            }
        }
        1 => {
            (*gui).specialVmId9E14.MarkForDeletionAndClear();
            (*gui).specialVmId9E14.value =
                (*(*gui).frontAnm).CreateVmVariant0(0x48, 15).value;
        }
        2 => {
            (*gui).specialVmId9E18.MarkForDeletionAndClear();
            (*gui).specialVmId9E18.value =
                (*(*gui).frontAnm).CreateVmVariant0(0x49, 15).value;
        }
        3 => {
            (*gui).specialVmId9E18.MarkForDeletionAndClear();
            (*gui).specialVmId9E18.value =
                (*(*gui).frontAnm).CreateVmVariant0(0x4a, 15).value;
        }
        4 => {
            (*gui).specialVmId9E18.MarkForDeletionAndClear();
            (*gui).specialVmId9E18.value =
                (*(*gui).frontAnm).CreateVmVariant0(0x4b, 15).value;
        }
        6 => {
            (*gui).specialVmId9E14.MarkForDeletionAndClear();
            (*gui).specialVmId9E14.value =
                (*(*gui).frontAnm).CreateVmVariant0(0x4c, 15).value;
        }
        _ => {}
    }
}

// Target 0x00409C00. ECL's actual spell-end case supplies this receiver.
pub unsafe fn EnemyEndSpell(state: *mut EnemyGameStateView) {
    if ((*state).flags378C & 1) == 0 {
        return;
    }
    let chainOwner = g_GameAnimationSlots as *mut u8;
    *(chainOwner.add(0x2a18) as *mut u32) |= 1;

    let p0 = &mut (*state).panelVmIds.get(0).value as *mut i32;
    let p1 = &mut (*state).panelVmIds.get(1).value as *mut i32;
    let p2 = &mut (*state).panelVmIds.get(2).value as *mut i32;
    EnemyMarkPendingInterrupt(p0);
    EnemyMarkPendingInterrupt(p1);
    EnemyMarkPendingInterrupt(p2);

    let manager = g_AnmRenderManagerView;
    (*state).flags378C &= !1u32;
    let managedId = &mut (*state).managedVmId as *mut i32 as *mut AnmVmIdView;
    (*manager).MarkVmForDeletion(*managedId);
    *managedId = AnmVmIdView::new();

    if ((*state).flags378C & 2) != 0 {
        g_GuiScore.Add((*state).currentSpellBonus);
        GuiShowScoreNotice(0, g_GuiView, (*state).currentSpellBonus);
        if (*g_ReplayManager).mode != REPLAY_MANAGER_PLAYBACK {
            let scoreState = addr_of_mut!(g_GameScoreState);
            let groupA = (*scoreState).history.statisticsGroupA;
            let groupB = (*scoreState).history.statisticsGroupB;
            let group = groupA.wrapping_mul(3).wrapping_add(groupB);
            let rows = g_GameStatisticsRows;
            let row = (*rows).records.as_mut_ptr().add(group as usize);
            let record = (*row).SpellHistoryAt((*state).spellId);
            if (*record).captures < 99999 {
                (*record).captures += 1;
            }
            let row = (*rows).records.as_mut_ptr().add(6);
            let record = (*row).SpellHistoryAt((*state).spellId);
            if (*record).captures < 99999 {
                (*record).captures += 1;
            }
        }
        let soundOwner =
            addr_of_mut!(crate::Main::g_MainSoundOwner) as *mut EnemySoundQueueView;
        (*soundOwner).QueueSoundSample(45, 0);
    } else {
        let gui = g_GuiView;
        let id = &mut (*gui).specialVmId9E14 as *mut AnmVmIdView;
        (*g_AnmRenderManagerView).MarkVmForDeletion(*id);
        *id = AnmVmIdView::new();
        let created = (*(*gui).frontAnm).CreateVmVariant0(0x48, 15);
        (*id).value = created.value;
    }
}
