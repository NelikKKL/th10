// Port of Gui.hpp: message instruction helpers, GUI message VM view, GuiView
// layout, inline logic moved from Gui.cpp (lives display count) and globals.
//
// Gui.cpp itself is not ported in this batch; GuiView::Initialize/LoadData/
// UpdateStageElements and GuiMessageVmView::Run are declared here as todo!()
// stubs so the header API type-checks. Minimal local views of not-yet-ported
// external types (Player, Enemy*, Bullet*, ReplayManager, GameStatistics*)
// and stubs for not-yet-ported AnmManager/EnemySoundQueue/Main methods are
// kept in this file for consolidation once those modules exist.

use core::ffi::c_void;
use core::ptr::null_mut;

use crate::AnmManager::{
    g_AnmRenderManagerView, AnmFloat3View, AnmLoadedView, AnmRenderManagerView, AnmVmTimerView,
    AnmVmView, AsciiManagerView,
};
use crate::AnmVmId::AnmVmIdView;
use crate::Chain::ChainElem;
use crate::EnemySoundQueue::EnemySoundQueueView;
use crate::Main::MainSupervisorView;

// ---------------------------------------------------------------------------
// GuiMessage instruction view (variable sized records)
// ---------------------------------------------------------------------------

pub type GuiMessageInstructionView = u8;

// C++ inline: unsigned short GuiMessageInstructionTime(const u8 *p)
pub fn GuiMessageInstructionTime(p: *const GuiMessageInstructionView) -> u16 {
    unsafe { u16::from_le_bytes([*p, *p.add(1)]) }
}

// C++ inline: unsigned char GuiMessageInstructionOpcode(const u8 *p)
pub fn GuiMessageInstructionOpcode(p: *const GuiMessageInstructionView) -> u8 {
    unsafe { *p.add(2) }
}

// C++ inline: unsigned char *GuiMessageInstructionPayload(u8 *p)
pub fn GuiMessageInstructionPayload(p: *mut GuiMessageInstructionView) -> *mut u8 {
    p.wrapping_add(4)
}

// C++ inline: int GuiMessageInstructionIntArgument(const u8 *p)
pub fn GuiMessageInstructionIntArgument(p: *const GuiMessageInstructionView) -> i32 {
    unsafe {
        let mut bytes = [0u8; 4];
        core::ptr::copy_nonoverlapping(p.add(4), bytes.as_mut_ptr(), 4);
        i32::from_le_bytes(bytes)
    }
}

// C++ inline: GuiMessageInstructionView *GuiMessageInstructionNext(u8 *p)
// Encoded instruction lengths advance a native, wrapping 32-bit address.
pub fn GuiMessageInstructionNext(
    p: *mut GuiMessageInstructionView,
) -> *mut GuiMessageInstructionView {
    unsafe {
        let payloadSize = *p.add(3) as usize;
        (p as usize)
            .wrapping_add(4)
            .wrapping_add(payloadSize) as *mut GuiMessageInstructionView
    }
}

#[repr(i32)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GuiMessageVmIdSlot {
    GUI_MESSAGE_PLAYER_PORTRAIT = 0,
    GUI_MESSAGE_ENEMY_PORTRAIT = 1,
    GUI_MESSAGE_TEXT_BOX = 2,
    GUI_MESSAGE_TEXT_LINE_0 = 3,
    GUI_MESSAGE_TEXT_LINE_1 = 4,
    GUI_MESSAGE_ENEMY_NAME = 5,
    GUI_MESSAGE_VM_COUNT = 6,
}

// Unqualified slot indices matching the C++ enumerators for array indexing.
pub const GUI_MESSAGE_PLAYER_PORTRAIT: usize = 0;
pub const GUI_MESSAGE_ENEMY_PORTRAIT: usize = 1;
pub const GUI_MESSAGE_TEXT_BOX: usize = 2;
pub const GUI_MESSAGE_TEXT_LINE_0: usize = 3;
pub const GUI_MESSAGE_TEXT_LINE_1: usize = 4;
pub const GUI_MESSAGE_ENEMY_NAME: usize = 5;
pub const GUI_MESSAGE_VM_COUNT: usize = 6;

// Message VM slots are cleared by the whole-object initialization, not by
// six preliminary AnmVmIdView default-constructor stores. Keep the same
// four-byte ID and forward existing VM-id operations to its view.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct GuiMessageVmIdStorageView {
    pub value: i32,
}

impl GuiMessageVmIdStorageView {
    // C++ GuiMessageVmIdStorageView() {}
    pub const fn new() -> Self {
        Self { value: 0 }
    }

    // C++ operator=(AnmVmIdView id)
    pub fn set_id(&mut self, id: AnmVmIdView) {
        self.value = id.value;
    }

    pub fn from_id(id: AnmVmIdView) -> Self {
        Self { value: id.value }
    }

    // C++ operator AnmVmIdView() const
    pub fn as_id(&self) -> AnmVmIdView {
        AnmVmIdView::from_value(self.value)
    }

    // C++ operator&() returns reinterpret_cast<AnmVmIdView *>(this).
    // AnmVmIdView is a single #[repr(C)] 32-bit word, so the overlay is exact.
    pub fn as_id_mut(&mut self) -> &mut AnmVmIdView {
        unsafe { &mut *(&mut self.value as *mut i32 as *mut AnmVmIdView) }
    }

    pub fn as_id_ptr(&mut self) -> *mut AnmVmIdView {
        &mut self.value as *mut i32 as *mut AnmVmIdView
    }

    pub fn SetInterrupt(&mut self, interrupt: i16) {
        self.as_id().SetInterrupt(interrupt);
    }
}

// Target 0x00415B00 constructs this exact 0x90-byte message interpreter.
#[repr(C)]
pub struct GuiMessageVmView {
    pub messageIndex: i32,
    pub lifetimeTimer: AnmVmTimerView,
    pub instructionTimer: AnmVmTimerView,
    pub waitTimer: AnmVmTimerView,
    pub vmIds: [GuiMessageVmIdStorageView; GUI_MESSAGE_VM_COUNT],
    pub unknown58: i32,
    pub currentInstruction: *mut GuiMessageInstructionView,
    pub textPositions: [AnmFloat3View; 2],
    pub inputCooldown: i32,
    pub flags: u32,
    pub alternatingLine: i32,
    pub activeSide: i32,
    pub textColors: [u32; 2],
}

impl GuiMessageVmView {
    // Zeroed storage helper for tests/construction.
    pub fn zeroed() -> Self {
        unsafe { core::mem::MaybeUninit::<GuiMessageVmView>::zeroed().assume_init() }
    }

    // Gui.cpp: GuiMessageVmView::Run (not ported in this batch).
    pub fn Run(message: *mut GuiMessageVmView) -> i32 {
        let _ = message;
        todo!("Gui.cpp: GuiMessageVmView::Run not ported yet")
    }
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct GuiBossGaugeValueView {
    pub value: f32,
    pub color: u32,
}

// Exact-size maintained view of the TH10 stage GUI owner.
#[repr(C)]
pub struct GuiView {
    pub ownerFlags: u32,
    pub unknown04: i32,
    pub updateCallback: *mut c_void,
    pub drawCallback: *mut c_void,
    pub displayVms0: [AnmVmView; 10],
    pub displayVms1: [AnmVmView; 10],
    pub displayVms2: [AnmVmView; 9],
    pub displayVms3: [AnmVmView; 4],
    pub displayVms4: [AnmVmView; 2],
    pub displayVms5: [AnmVmView; 7],
    pub bossPositionVm: AnmVmView,
    pub valueVmIds: [AnmVmIdView; 8],
    pub specialVmId9E14: AnmVmIdView,
    pub specialVmId9E18: AnmVmIdView,
    pub unknown9E1C: i32,
    pub unknown9E20: i32,
    pub bossGaugeVmId: AnmVmIdView,
    pub bossGaugeSegmentVmIds: [AnmVmIdView; 10],
    pub specialVmId9E50: AnmVmIdView,
    pub specialVmId9E54: AnmVmIdView,
    pub specialVmId9E58: AnmVmIdView,
    pub specialVmId9E5C: AnmVmIdView,
    pub frameTimer: AnmVmTimerView,
    pub value9E74: i32,
    pub value9E78: i32,
    pub value9E7C: i32,
    pub stageUiAnm: *mut AnmLoadedView,
    pub bossGaugeDisplayed: f32,
    pub bossGaugeTarget: f32,
    pub bossLife: i32,
    pub bossGaugeSegmentCount: i32,
    pub bossGaugeValues: [GuiBossGaugeValueView; 4],
    pub guiFlags: u32,
    pub message: *mut GuiMessageVmView,
    pub messageFile: *mut c_void,
    pub spellSeconds: i32,
    pub previousSpellSeconds: i32,
    pub frontAnm: *mut AnmLoadedView,
    pub endingCounter: i32,
}

impl GuiView {
    // Zeroed storage matching the memset in the Gui.cpp constructor.
    pub fn zeroed() -> Self {
        unsafe { core::mem::MaybeUninit::<GuiView>::zeroed().assume_init() }
    }

    // Gui.cpp: GuiView::Initialize (not ported in this batch).
    pub fn Initialize(&mut self) -> i32 {
        todo!("Gui.cpp: GuiView::Initialize not ported yet")
    }

    // Gui.cpp: GuiView::LoadData (not ported in this batch).
    pub fn LoadData(&mut self) -> i32 {
        todo!("Gui.cpp: GuiView::LoadData not ported yet")
    }

    // Gui.cpp: GuiView::SetLivesDisplayCount
    pub fn SetLivesDisplayCount(&mut self, count: i32) {
        unsafe {
            GuiSetLivesDisplayCount(self as *mut GuiView, count);
        }
    }

    // Gui.cpp: GuiView::UpdateStageElements (not ported in this batch).
    pub fn UpdateStageElements(gui: *mut GuiView) -> i32 {
        let _ = gui;
        todo!("Gui.cpp: GuiView::UpdateStageElements not ported yet")
    }
}

// Gui.cpp: GuiSetLivesDisplayCount (target 0x00413790-0x004137DC).
pub unsafe fn GuiSetLivesDisplayCount(gui: *mut GuiView, count: i32) {
    let base = (*gui).displayVms2.as_mut_ptr();
    let mut i: i32 = 0;
    while i < count {
        // The target does not clamp count to the nine-element array.
        (*base.add(i as usize)).flags35C |= 2;
        i += 1;
    }
    while i < 9 {
        (*base.add(i as usize)).flags35C &= !2u32;
        i += 1;
    }
}

// Gui.cpp: GuiSetLivesDisplayCountMember
pub unsafe fn GuiSetLivesDisplayCountMember(gui: *mut GuiView, count: i32) {
    (*gui).SetLivesDisplayCount(count);
}

// Gui.hpp declarations from Gui.cpp (not ported in this batch).
pub unsafe fn GuiCleanupResources(gui: *mut GuiView) {
    let _ = gui;
    todo!("Gui.cpp: GuiCleanupResources not ported yet")
}

pub unsafe fn GameResetGui(gui: *mut GuiView) {
    let _ = gui;
    todo!("Gui.cpp: GameResetGui not ported yet")
}

pub static mut g_GuiView: *mut GuiView = null_mut();

// ---------------------------------------------------------------------------
// Gui.cpp extern globals (placeholders until Gui.cpp/GameManager are ported)
// ---------------------------------------------------------------------------

pub static mut g_GuiState4C58: i32 = 0;
pub static mut g_GuiHighScore: i32 = 0;
pub static mut g_GuiPower: i16 = 0;
pub static mut g_GuiCounter4C4C: i32 = 0;
pub static mut g_GuiCharacter: i32 = 0;
pub static mut g_GuiShotType: i32 = 0;
pub static mut g_GuiPowerLevel: i32 = 0;
pub static mut g_GuiDifficulty: i32 = 0;
pub static mut g_GuiStage: i32 = 0;
pub static mut g_GuiMessageState: i32 = 0;
pub static mut g_GuiMessageStateAux: i32 = 0;
pub static mut g_GuiValue4C90: i32 = 0;
pub static mut g_GuiValue4C94: i32 = 0;
pub static mut g_GuiValue4C9C: i32 = 0;
pub static mut g_GuiGameFlags: u32 = 0;
pub static mut g_GuiInputCurrent: u32 = 0;
pub static mut g_GuiInputEdges: u32 = 0;
pub static mut g_GuiSupervisorFlags: u32 = 0;
pub static mut g_GuiGlobalMode: i32 = 0;
pub static mut g_GuiNormalExtendScores: [i32; 5] = [0; 5];
pub static mut g_GuiExtraExtendScores: [i32; 3] = [0; 3];
pub static mut g_GuiPersistentData: *mut u8 = null_mut();
pub static mut g_GuiRetainedMessageFile491BE8: *mut c_void = null_mut();
pub static mut g_ScriptViewerStageRoute: *mut c_void = null_mut();

// GameManager-side globals referenced by the ported GUI code.
pub static mut g_GameFrameRestorePending: i32 = 0;
pub static mut g_GameFrameCounter0: i32 = 0;
pub static mut g_GameFrameCounter1: i32 = 0;
pub static mut g_GameStartupMode: i32 = 0;
pub static mut g_GameStartupValue474C90: i32 = 0;
pub static mut g_GameStartingStage: i32 = 0;
pub static mut g_GameNewSession: i32 = 0;
pub static mut g_GameTransitionState: i32 = 0;
pub static mut g_GameRuntimeFlags: u32 = 0;
pub static mut g_PlayerLivesDisplayCount: i32 = 0;

// ---------------------------------------------------------------------------
// Minimal local views of not-yet-ported external types (TODO: consolidate
// with Player.rs / Enemy.rs / BulletManager.rs / ReplayManager.rs /
// GameStatistics.rs when those modules are ported).
// ---------------------------------------------------------------------------

// Partial Player view (Player.hpp). Only `resource` is consumed by the ported
// GUI message constructor; the remaining layout is not modeled yet.
#[repr(C)]
pub struct Player {
    pub unknown000: [u8; 0x08],
    pub updateCallbackNode: *mut c_void,
    pub drawCallbackNode: *mut c_void,
    pub resource: *mut c_void,
}

pub static mut g_Player: *mut Player = null_mut();

// PlayerFloat3 (Player.hpp) shared by EnemyMotionView.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PlayerFloat3 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

// Partial EnemyMotionView (Enemy.hpp, 0x2C bytes).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct EnemyMotionView {
    pub position: PlayerFloat3,
    pub velocity: PlayerFloat3,
    pub value18: f32,
    pub value1C: f32,
    pub value20: f32,
    pub value24: f32,
    pub flags: u32,
}

// Partial EnemyRuntimeView (Enemy.hpp, 0x14DC bytes). Only the fields read
// by GuiDraw/GuiMessage/GuiScoreDisplay are named; the rest is padding at the
// target offsets.
#[repr(C)]
pub struct EnemyRuntimeView {
    pub previousMotion: EnemyMotionView,
    pub worldMotion: EnemyMotionView,
    pub offsetMotion: EnemyMotionView,
    pub baseMotion: EnemyMotionView,
    pub unknown0B0: [u8; 0x13c0 - 0x0b0],
    pub life: i32,
    pub lifeGaugeReference: i32,
    pub lifeToNextCallback: i32,
    pub unknown13CC: [u8; 0x140c - 0x13cc],
    pub deathEffectScript: i32,
    pub deathEffectResourceIndex: i32,
    pub unknown1414: [u8; 0x1444 - 0x1414],
    pub flags: u32,
    pub unknown1448: [u8; 0x14dc - 0x1448],
}

// Partial EnemyFullObjectView (Enemy.hpp): runtime begins at +0x103C.
#[repr(C)]
pub struct EnemyFullObjectView {
    pub unknown000: [u8; 0x103c],
    pub runtime: EnemyRuntimeView,
}

#[repr(C)]
pub struct EnemyListNodeView {
    pub enemy: *mut EnemyFullObjectView,
    pub next: *mut EnemyListNodeView,
    pub previous: *mut EnemyListNodeView,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EnemyTypedEffectResourcesView {
    pub unknownResource0: *mut c_void,
    pub unknownResource1: *mut c_void,
    pub stageAnimationAnm: *mut AnmLoadedView,
    pub unknownResource3: *mut c_void,
}

// C++ anonymous union of effectResources[4] / loadedAnmResources[4] /
// typedEffectResources.
#[repr(C)]
#[derive(Clone, Copy)]
pub union EnemyEffectResourcesView {
    pub effectResources: [*mut c_void; 4],
    pub loadedAnmResources: [*mut AnmLoadedView; 4],
    pub typedEffectResources: EnemyTypedEffectResourcesView,
}

// Partial EnemyManagerView (Enemy.hpp, 0x68 bytes on the 32-bit target).
#[repr(C)]
pub struct EnemyManagerView {
    pub flags: u32,
    pub unknown004: [u8; 0x04],
    pub updateCallbackNode: *mut c_void,
    pub drawCallbackNode: *mut c_void,
    pub specialEnemySlots: [*mut EnemyFullObjectView; 8],
    pub resources: EnemyEffectResourcesView,
    pub timer: AnmVmTimerView,
    pub scriptDatabase: *mut c_void,
    pub enemyListHead: *mut EnemyListNodeView,
    pub enemyListTail: *mut EnemyListNodeView,
    pub activeEnemyCount: i32,
    pub spawnCounter: i32,
}

pub static mut g_EnemyManager: *mut EnemyManagerView = null_mut();
pub static mut g_EnemyBulletManager: *mut c_void = null_mut();
pub static mut g_EnemyLaserManager: *mut c_void = null_mut();

// Partial BulletRuntimeView (BulletManager.hpp, 0x7F0 bytes). Only `state`
// is read by GuiMessage.cpp; the rest is retained as padding so the 2000-step
// bullet walk uses the native stride.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BulletRuntimeView {
    pub unknown000: [u8; 0x446],
    pub state: u16,
    pub unknown448: [u8; 0x7f0 - 0x448],
}

// Partial BulletManagerView (BulletManager.hpp): bullets begin at +0x60.
#[repr(C)]
pub struct BulletManagerView {
    pub unknown000: [u8; 0x60],
    pub bullets: [BulletRuntimeView; 2001],
    pub bulletAnm: *mut AnmLoadedView,
}

// Partial EnemyEffectWaitNode / EnemyEffectWaitManager (EnemyLaser.hpp).
#[repr(C)]
pub struct EnemyEffectWaitNode {
    pub __vtable: *const c_void,
    pub unknown004: u32,
    pub next: *mut EnemyEffectWaitNode,
    pub state: i32,
    pub unknown010: [u8; 0x40],
    pub flag50: u8,
}

impl EnemyEffectWaitNode {
    // EnemyLaser.cpp: EnemyEffectWaitNode::ApplyClear (virtual; not ported).
    pub fn ApplyClear(&mut self, mode: i32) -> u32 {
        let _ = mode;
        todo!("EnemyLaser.cpp: EnemyEffectWaitNode::ApplyClear not ported yet")
    }
}

#[repr(C)]
pub struct EnemyEffectWaitManager {
    pub unknown000: [u8; 0x18],
    pub head: *mut EnemyEffectWaitNode,
}

// Partial ReplayManager (ReplayManager.hpp): mode lives at +0x10.
#[repr(i32)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReplayManagerMode {
    REPLAY_MANAGER_RECORD = 0,
    REPLAY_MANAGER_PLAYBACK = 1,
    REPLAY_MANAGER_LOAD_ONLY = 2,
}

pub const REPLAY_MANAGER_RECORD: i32 = 0;
pub const REPLAY_MANAGER_PLAYBACK: i32 = 1;
pub const REPLAY_MANAGER_LOAD_ONLY: i32 = 2;

#[repr(C)]
pub struct ReplayManager {
    pub unknown000: [u8; 0x08],
    pub updateChain: *mut c_void,
    pub drawChain: *mut c_void,
    pub mode: i32,
}

pub static mut g_ReplayManager: *mut ReplayManager = null_mut();

// Partial GameStatistics views (GameStatistics.hpp). The spell-history
// records are read by EnemyEndSpell.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct GameStatisticsSpellHistoryEntryView {
    pub name: [u8; 0x80],
    pub captures: i32,
    pub attempts: i32,
    pub spellIndex: i32,
    pub difficulty: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GameStatisticsRankScoreSlot {
    pub score: i32,
    pub active: u8,
    pub status: u8,
    pub playerName: [u8; 9],
    pub reserved0F: u8,
    pub extra: u32,
    pub padding: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GameStatisticsRecord {
    pub magic: u16,
    pub unknown02: u16,
    pub checksum: u32,
    pub unknown08: u32,
    pub recordIndex: u32,
    pub rankScores: [[GameStatisticsRankScoreSlot; 10]; 5],
    pub sessionStarts: i32,
    pub activeFrames: i32,
    pub unknown4C8: [u8; 0x59c - 0x4c8],
    pub spellHistory: [GameStatisticsSpellHistoryEntryView; 110],
    pub paddingAfterSpellHistory: [u8; 0x437c - (0x59c + 0x90 * 110)],
}

impl GameStatisticsRecord {
    pub fn SpellHistoryAt(
        &mut self,
        spellIndex: i32,
    ) -> *mut GameStatisticsSpellHistoryEntryView {
        unsafe { self.spellHistory.as_mut_ptr().add(spellIndex as usize) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GameStatisticsTail {
    pub magic: u16,
    pub unknown002: u16,
    pub checksum: u32,
    pub payload: [u8; 0x440],
}

#[repr(C)]
pub struct GameStatisticsOwner {
    pub header: *mut c_void,
    pub loadedPayload: *mut u8,
    pub records: [GameStatisticsRecord; 7],
    pub tail: GameStatisticsTail,
}

pub static mut g_GameStatisticsRows: *mut GameStatisticsOwner = null_mut();

// Opaque GameManager chain owner aliases (forward-declared in Gui.cpp /
// GuiSpellNotice.cpp).
pub struct GameChainOwnerView;
pub static mut g_GameAnimationSlots: *mut GameChainOwnerView = null_mut();
pub static mut g_GameOwner477830: *mut GameChainOwnerView = null_mut();

// ---------------------------------------------------------------------------
// Stubs for methods owned by modules that are not ported yet. Kept here so
// the GUI files type-check; consolidate when AnmManager.cpp/EnemySoundQueue.cpp/
// MainLifecycle.cpp are ported.
// ---------------------------------------------------------------------------

impl AsciiManagerView {
    // AnmManager.cpp: AsciiManagerView::AddSmallFormatText (variadic; takes a
    // ready string in the port).
    pub fn AddSmallFormatText(&mut self, position: *mut AnmFloat3View, text: &str) {
        let _ = (position, text);
        todo!("AnmManager.cpp: AsciiManagerView::AddSmallFormatText not ported yet")
    }
}

impl AnmRenderManagerView {
    // AnmManager.cpp: AnmRenderManagerView::Draw (not ported in this batch).
    pub fn Draw(&mut self, vm: *mut AnmVmView) -> i32 {
        let _ = vm;
        todo!("AnmManager.cpp: AnmRenderManagerView::Draw not ported yet")
    }
}

impl AnmLoadedView {
    // AnmManager.cpp: AnmLoadedView::CreateVmVariant0
    pub fn CreateVmVariant0(&mut self, scriptIndex: i32, renderLayer: u32) -> AnmVmIdView {
        let _ = (scriptIndex, renderLayer);
        todo!("AnmManager.cpp: AnmLoadedView::CreateVmVariant0 not ported yet")
    }

    // AnmManager.cpp: AnmLoadedView::CreateVmAtWorldVariant0
    pub fn CreateVmAtWorldVariant0(
        &mut self,
        scriptIndex: i32,
        position: *const AnmFloat3View,
    ) -> AnmVmIdView {
        let _ = (scriptIndex, position);
        todo!("AnmManager.cpp: AnmLoadedView::CreateVmAtWorldVariant0 not ported yet")
    }
}

impl EnemySoundQueueView {
    // EnemySoundQueue.cpp: QueueSoundSample (not ported yet).
    pub fn QueueSoundSample(&mut self, soundId: i32, sample: i32) {
        let _ = (soundId, sample);
        todo!("EnemySoundQueue.cpp: QueueSoundSample not ported yet")
    }
}

impl MainSupervisorView {
    // MainLifecycle.cpp: MainSupervisorView::SetNextGameMode (not ported yet).
    pub fn SetNextGameMode(&mut self, mode: i32) {
        let _ = mode;
        todo!("MainLifecycle.cpp: MainSupervisorView::SetNextGameMode not ported yet")
    }
}

// Unused helper to keep ChainElem visible for consumers of Gui globals that
// store callback tasks as void* (cast in Gui.cpp).
pub type GuiCallbackTask = *mut ChainElem;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn message_instruction_helpers() {
        let mut record = [0u8; 16];
        record[0] = 0x34;
        record[1] = 0x12; // time = 0x1234
        record[2] = 14; // opcode
        record[3] = 4; // payload size
        record[4..8].copy_from_slice(&(-123456i32).to_le_bytes());

        let p = record.as_mut_ptr();
        assert_eq!(GuiMessageInstructionTime(p), 0x1234);
        assert_eq!(GuiMessageInstructionOpcode(p), 14);
        assert_eq!(GuiMessageInstructionIntArgument(p), -123456);

        let payload = GuiMessageInstructionPayload(p);
        assert_eq!(payload as usize, p as usize + 4);
        let next = GuiMessageInstructionNext(p);
        assert_eq!(next as usize, p as usize + 8);

        record[3] = 0xff;
        let nextWrap = GuiMessageInstructionNext(p);
        assert_eq!(nextWrap as usize, p as usize + 4 + 0xff);
    }

    #[test]
    fn message_vm_id_storage_overlay() {
        let mut storage = GuiMessageVmIdStorageView::new();
        assert_eq!(storage.value, 0);
        assert_eq!(core::mem::size_of::<GuiMessageVmIdStorageView>(), 4);

        storage.set_id(AnmVmIdView::from_value(0x1234));
        assert_eq!(storage.value, 0x1234);
        assert_eq!(storage.as_id().value, 0x1234);
        {
            let id = storage.as_id_mut();
            id.value = 77;
        }
        assert_eq!(storage.value, 77);

        // SetInterrupt is a no-op with a null render manager, but must not panic.
        unsafe {
            g_AnmRenderManagerView = null_mut();
        }
        storage.SetInterrupt(7);
        assert_eq!(storage.value, 77);
    }

    #[test]
    fn boss_gauge_value_layout() {
        assert_eq!(core::mem::size_of::<GuiBossGaugeValueView>(), 8);
        assert_eq!(
            core::mem::offset_of!(GuiBossGaugeValueView, color),
            4
        );
        let value = GuiBossGaugeValueView {
            value: 0.5,
            color: 0xff00_ff00,
        };
        assert_eq!(value.color, 0xff00_ff00);
    }

    #[test]
    fn lives_display_count_sets_and_clears_flag_two() {
        let mut gui = GuiView::zeroed();
        let ptr = &mut gui as *mut GuiView;
        unsafe {
            GuiSetLivesDisplayCount(ptr, 3);
        }
        for i in 0..9 {
            let flags = gui.displayVms2[i].flags35C & 2;
            if i < 3 {
                assert_eq!(flags, 2, "slot {i} should be visible");
            } else {
                assert_eq!(flags, 0, "slot {i} should be hidden");
            }
        }
        unsafe {
            GuiSetLivesDisplayCountMember(ptr, 0);
        }
        for i in 0..9 {
            assert_eq!(gui.displayVms2[i].flags35C & 2, 0);
        }
        // Other flags are preserved by the clear path.
        gui.displayVms2[4].flags35C = 0xffff_ffff;
        gui.SetLivesDisplayCount(0);
        assert_eq!(gui.displayVms2[4].flags35C, 0xffff_fffd);
    }

    #[cfg(target_pointer_width = "32")]
    #[test]
    fn gui_layout_matches_native_32bit() {
        assert_eq!(core::mem::size_of::<GuiMessageVmView>(), 0x90);
        assert_eq!(
            core::mem::offset_of!(GuiMessageVmView, lifetimeTimer),
            0x04
        );
        assert_eq!(
            core::mem::offset_of!(GuiMessageVmView, instructionTimer),
            0x18
        );
        assert_eq!(core::mem::offset_of!(GuiMessageVmView, waitTimer), 0x2c);
        assert_eq!(core::mem::offset_of!(GuiMessageVmView, vmIds), 0x40);
        assert_eq!(
            core::mem::offset_of!(GuiMessageVmView, currentInstruction),
            0x5c
        );
        assert_eq!(
            core::mem::offset_of!(GuiMessageVmView, textPositions),
            0x60
        );
        assert_eq!(
            core::mem::offset_of!(GuiMessageVmView, inputCooldown),
            0x78
        );
        assert_eq!(core::mem::offset_of!(GuiMessageVmView, flags), 0x7c);
        assert_eq!(
            core::mem::offset_of!(GuiMessageVmView, textColors),
            0x88
        );

        assert_eq!(core::mem::size_of::<GuiView>(), 0x9ed0);
        assert_eq!(core::mem::offset_of!(GuiView, displayVms0), 0x0010);
        assert_eq!(core::mem::offset_of!(GuiView, displayVms1), 0x24c8);
        assert_eq!(core::mem::offset_of!(GuiView, displayVms2), 0x4980);
        assert_eq!(core::mem::offset_of!(GuiView, displayVms3), 0x6a8c);
        assert_eq!(core::mem::offset_of!(GuiView, displayVms4), 0x793c);
        assert_eq!(core::mem::offset_of!(GuiView, displayVms5), 0x8094);
        assert_eq!(core::mem::offset_of!(GuiView, bossPositionVm), 0x9a48);
        assert_eq!(core::mem::offset_of!(GuiView, valueVmIds), 0x9df4);
        assert_eq!(core::mem::offset_of!(GuiView, bossGaugeVmId), 0x9e24);
        assert_eq!(
            core::mem::offset_of!(GuiView, bossGaugeSegmentVmIds),
            0x9e28
        );
        assert_eq!(core::mem::offset_of!(GuiView, frameTimer), 0x9e60);
        assert_eq!(core::mem::offset_of!(GuiView, stageUiAnm), 0x9e80);
        assert_eq!(
            core::mem::offset_of!(GuiView, bossGaugeDisplayed),
            0x9e84
        );
        assert_eq!(core::mem::offset_of!(GuiView, bossGaugeValues), 0x9e94);
        assert_eq!(core::mem::offset_of!(GuiView, guiFlags), 0x9eb4);
        assert_eq!(core::mem::offset_of!(GuiView, message), 0x9eb8);
        assert_eq!(core::mem::offset_of!(GuiView, frontAnm), 0x9ec8);
        assert_eq!(core::mem::offset_of!(GuiView, endingCounter), 0x9ecc);
        assert_eq!(
            core::mem::offset_of!(GuiView, specialVmId9E50),
            0x9e50
        );
        assert_eq!(
            core::mem::offset_of!(GuiView, bossGaugeSegmentCount),
            0x9e90
        );
    }
}
