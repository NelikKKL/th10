// Port of PlayerHudStartSpell.cpp (panel copy and appearance source informed
// by th10-decomp MIT).
//
// Body ported here:
//   - EnemyGameStateView::StartSpell
//   - local helpers CountSpellAttempt / CopySpellRecordName / CopyPanelName /
//     CreatePanelAnimation / CreateStageAnimation / FindInline /
//     GetPanelAnimation / FindPanelChild

use core::ptr::null_mut;

use crate::AnmLoadedStartScript::StartAnmLoadedScript;
use crate::AnmManager::{
    g_AnmRenderManagerView, g_AsciiManagerView, AddVmToPrimaryBack, AnmFloat3View,
    AnmLoadedView, AnmVmLayerNodeView, AnmVmView,
};
use crate::AnmVmId::AnmVmIdView;
use crate::AnmVmStartScript::AnmVmStartScript;
use crate::EnemyGameState::EnemyGameStateView;
use crate::EnemyPrimaryResources::g_EnemyPrimaryResourceOwner;
use crate::EnemySoundQueue::EnemySoundQueueView;
use crate::GameStatistics::GameStatisticsSpellHistoryEntryView;
use crate::SpellPanel::SpellPanelDrawTextRight;

// ---------------------------------------------------------------------------
// Local helpers
// ---------------------------------------------------------------------------

unsafe fn CStringBytes<'a>(source: *const u8) -> &'a [u8] {
    if source.is_null() {
        return &[];
    }
    let mut length = 0usize;
    while *source.add(length) != 0 {
        length += 1;
    }
    core::slice::from_raw_parts(source, length)
}

unsafe fn CopyCString(destination: *mut u8, destinationLength: usize, source: *const u8) {
    if destination.is_null() || destinationLength == 0 {
        return;
    }
    if source.is_null() {
        *destination = 0;
        return;
    }
    let mut index = 0usize;
    while index + 1 < destinationLength {
        let value = *source.add(index);
        *destination.add(index) = value;
        if value == 0 {
            return;
        }
        index += 1;
    }
    *destination.add(destinationLength - 1) = 0;
}

unsafe fn CountSpellAttempt(record: *mut GameStatisticsSpellHistoryEntryView) {
    if (*record).attempts < 99999 {
        (*record).attempts += 1;
    }
}

unsafe fn CopySpellRecordName(destination: *mut u8, source: *const u8) {
    CopyCString(destination, 0x80, source);
}

unsafe fn CopyPanelName(destination: *mut u8, source: *const u8) {
    CopyCString(destination, 0x40, source);
}

struct SpellPanelAppearance {
    renderLayer: i32,
    flags: u32,
}

unsafe fn CreatePanelAnimationWithAppearance(
    resource: *mut AnmLoadedView,
    script: i32,
    appearance: SpellPanelAppearance,
) -> AnmVmIdView {
    let manager = g_AnmRenderManagerView;
    if manager.is_null() || resource.is_null() {
        return AnmVmIdView::new();
    }
    let object = (*manager).AllocateVm();
    if object.is_null() {
        return AnmVmIdView::new();
    }
    (*object).renderLayer = appearance.renderLayer as u32;
    (*object).flags35C |= appearance.flags;
    (*resource).InitializeVm(object, script);
    *AddVmToPrimaryBack(&mut *manager, object)
}

unsafe fn CreatePanelAnimation(resource: *mut AnmLoadedView, script: i32) -> AnmVmIdView {
    CreatePanelAnimationWithAppearance(
        resource,
        script,
        SpellPanelAppearance {
            renderLayer: 15,
            flags: 0x40000000u32,
        },
    )
}

unsafe fn CreateStageAnimationWithAppearance(
    resource: *mut AnmLoadedView,
    script: i32,
    appearance: SpellPanelAppearance,
) -> AnmVmIdView {
    let manager = g_AnmRenderManagerView;
    if manager.is_null() || resource.is_null() {
        return AnmVmIdView::new();
    }
    let object = (*manager).AllocateVm();
    if object.is_null() {
        return AnmVmIdView::new();
    }
    (*object).renderLayer = appearance.renderLayer as u32;
    (*object).flags35C |= appearance.flags;
    (*resource).InitializeVm(object, script);
    (*manager).AddVmVariant0(object)
}

unsafe fn CreateStageAnimation(resource: *mut AnmLoadedView, script: i32) -> AnmVmIdView {
    CreateStageAnimationWithAppearance(
        resource,
        script,
        SpellPanelAppearance {
            renderLayer: 15,
            flags: 0x40000000u32,
        },
    )
}

unsafe fn FindInline(handle: i32) -> *mut AnmVmView {
    if handle == 0 {
        return null_mut();
    }
    let manager = g_AnmRenderManagerView;
    if manager.is_null() {
        return null_mut();
    }
    let mut node = (*manager).primaryVmListHead;
    while !node.is_null() {
        let owner = (*node).owner as *mut AnmVmView;
        if !owner.is_null() && (*owner).id == handle {
            return owner;
        }
        node = (*node).next;
    }
    node = (*manager).secondaryVmListHead;
    while !node.is_null() {
        let owner = (*node).owner as *mut AnmVmView;
        if !owner.is_null() && (*owner).id == handle {
            return owner;
        }
        node = (*node).next;
    }
    null_mut()
}

unsafe fn GetPanelAnimation(handle: &mut i32) -> *mut AnmVmView {
    let object = FindInline(*handle);
    if object.is_null() {
        *handle = 0;
    }
    object
}

unsafe fn FindPanelChild(handle: &mut i32, script: i32) -> *mut AnmVmView {
    let object = GetPanelAnimation(handle);
    if object.is_null() {
        return null_mut();
    }
    let mut link: *mut AnmVmLayerNodeView = &mut (*object).layerNode;
    while !link.is_null() {
        let owner = (*link).owner as *mut AnmVmView;
        if !owner.is_null() && (*owner).scriptIndex as i32 == script {
            return owner;
        }
        link = (*link).next;
    }
    null_mut()
}

// ---------------------------------------------------------------------------
// EnemyGameStateView::StartSpell
// ---------------------------------------------------------------------------

impl EnemyGameStateView {
    pub unsafe fn StartSpell(
        &mut self,
        index: i32,
        name: *const u8,
        duration: i32,
        _unused: i32,
    ) {
        let spellIndex = index;
        self.spellTimer.SetCurrent(0);
        self.spellId = spellIndex;

        CopyCString(self.spellName.as_mut_ptr(), self.spellName.len(), name);

        self.flags378C = (self.flags378C & !0x18u32) | 3u32;

        let replay = crate::ReplayManager::g_ReplayManager;
        if replay.is_null() || (*replay).mode != crate::ReplayManager::REPLAY_MANAGER_PLAYBACK {
            let statistics = crate::Gui::g_GameStatisticsRows;
            if !statistics.is_null() {
                let history = (*core::ptr::addr_of!(
                    crate::GameScoreState::g_GameScoreState
                ))
                .history;
                let groupIndex =
                    history.statisticsGroupA * 3 + history.statisticsGroupB;
                let records = (*statistics).records.as_mut_ptr();
                let record = (*records.wrapping_add(groupIndex as usize))
                    .SpellHistoryAt(spellIndex);
                CopySpellRecordName((*record).name.as_mut_ptr(), name);

                let record = (*records.wrapping_add(groupIndex as usize))
                    .SpellHistoryAt(spellIndex);
                CountSpellAttempt(record);

                let panelRecord = (*records.add(6)).SpellHistoryAt(spellIndex);
                CopyPanelName((*panelRecord).name.as_mut_ptr(), name);
                CountSpellAttempt(panelRecord);
            }
        }

        let gui = crate::Gui::g_GuiView;
        let frontAnm = if gui.is_null() {
            null_mut()
        } else {
            (*gui).frontAnm
        };
        for digit in 0..8usize {
            StartAnmLoadedScript(
                frontAnm,
                &mut self.frontVms[digit] as *mut AnmVmView,
                digit as i32 + 58,
            );
        }
        for digit in 0..5usize {
            StartAnmLoadedScript(
                frontAnm,
                &mut self.secondaryFrontVms[digit] as *mut AnmVmView,
                digit as i32 + 66,
            );
        }

        let ascii = g_AsciiManagerView;
        let asciiAnm = if ascii.is_null() {
            null_mut()
        } else {
            (*ascii).asciiAnm
        };
        let textAnm = if ascii.is_null() {
            null_mut()
        } else {
            (*ascii).textAnm
        };
        *self.panelVmIds.get(0) = CreatePanelAnimation(asciiAnm, 1);
        *self.panelVmIds.get(1) = CreatePanelAnimation(textAnm, 72);
        *self.panelVmIds.get(2) = CreatePanelAnimation(asciiAnm, 2);

        // Retail 0x00409681 calls the right-aligned ANM text renderer with
        // the loaded panel name.
        let mut handle = self.panelVmIds.slots[1] as i32;
        let nameVm = GetPanelAnimation(&mut handle);
        self.panelVmIds.slots[1] = handle as u32;
        SpellPanelDrawTextRight(nameVm, 0x00ffffff, CStringBytes(name));

        {
            let sound = core::ptr::addr_of_mut!(crate::Main::g_MainSoundOwner)
                as *mut EnemySoundQueueView;
            (*sound).QueueSoundSample(14, 0);
        }

        let resourceOwner = g_EnemyPrimaryResourceOwner;
        let primary = if resourceOwner.is_null() {
            null_mut()
        } else {
            (*resourceOwner).bulletAnm
        };
        self.managedVmId = CreatePanelAnimation(primary, 417).value;

        let enemyManager = crate::Gui::g_EnemyManager;
        if !enemyManager.is_null() {
            let slot = (*enemyManager).specialEnemySlots[0];
            if !slot.is_null() {
                let position = (*slot).runtime.worldMotion.position;
                self.effectPosition =
                    AnmFloat3View::from_xyz(position.x, position.y, position.z);
            }
        }
        if !g_AnmRenderManagerView.is_null() {
            (*g_AnmRenderManagerView).SetVmWorldPosition(
                AnmVmIdView::from_value(self.managedVmId),
                &self.effectPosition,
            );
        }

        let mut handle = self.managedVmId;
        let child415 = FindPanelChild(&mut handle, 415);
        if !child415.is_null() {
            (*child415).intVar2 = duration;
        }
        self.managedVmId = handle;

        let mut handle = self.managedVmId;
        let child416 = FindPanelChild(&mut handle, 416);
        if !child416.is_null() {
            (*child416).intVar2 = duration;
        }
        self.managedVmId = handle;

        self.spellDuration = duration;
        let scoreState = core::ptr::addr_of!(crate::GameScoreState::g_GameScoreState);
        let stageTerm = (*scoreState)
            .selectedStage
            .wrapping_mul(3)
            .wrapping_add(10);
        self.currentSpellBonus = stageTerm
            .wrapping_mul((*scoreState).faith)
            .wrapping_mul(10);
        self.initialSpellBonus = self.currentSpellBonus;
        if self.currentSpellBonus >= 100000000 {
            self.initialSpellBonus = 99999999;
        }

        CreatePanelAnimation(primary, 427);

        let stageAnm = if enemyManager.is_null() {
            null_mut()
        } else {
            (*enemyManager).stageAnimationAnm()
        };
        match crate::GameScoreState::g_GameScoreState.selectedStage {
            1 => {
                AnmVmStartScript(stageAnm, &mut self.stageVms[0], 12);
                AnmVmStartScript(stageAnm, &mut self.stageVms[1], 11);
                if spellIndex >= 2 {
                    CreateStageAnimation(stageAnm, 14);
                } else {
                    CreateStageAnimation(stageAnm, 15);
                }
            }
            2 => {
                AnmVmStartScript(stageAnm, &mut self.stageVms[0], 14);
                AnmVmStartScript(stageAnm, &mut self.stageVms[1], 15);
                CreateStageAnimation(stageAnm, 17);
            }
            3 => {
                AnmVmStartScript(stageAnm, &mut self.stageVms[0], 18);
                AnmVmStartScript(stageAnm, &mut self.stageVms[1], 19);
                CreateStageAnimation(stageAnm, 21);
            }
            4 => {
                AnmVmStartScript(stageAnm, &mut self.stageVms[0], 19);
                AnmVmStartScript(stageAnm, &mut self.stageVms[1], 20);
                CreateStageAnimation(stageAnm, 22);
            }
            5 => {
                AnmVmStartScript(stageAnm, &mut self.stageVms[0], 12);
                AnmVmStartScript(stageAnm, &mut self.stageVms[1], 13);
                CreateStageAnimation(stageAnm, 15);
            }
            6 => {
                AnmVmStartScript(stageAnm, &mut self.stageVms[0], 33);
                AnmVmStartScript(stageAnm, &mut self.stageVms[1], 34);
                CreateStageAnimation(stageAnm, 36);
            }
            7 => {
                if (*crate::EnemyGameState::g_EnemyChapterState()).chapter < 24 {
                    AnmVmStartScript(stageAnm, &mut self.stageVms[0], 38);
                    CreateStageAnimation(stageAnm, 40);
                } else {
                    AnmVmStartScript(stageAnm, &mut self.stageVms[0], 27);
                    AnmVmStartScript(stageAnm, &mut self.stageVms[1], 28);
                    CreateStageAnimation(stageAnm, 30);
                }
            }
            _ => {}
        }
    }
}
