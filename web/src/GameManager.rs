// Port of GameManager.hpp + GameManager.cpp.
//
// The constructor body (full memset) lives in GameManagerLifecycle.cpp and is
// ported in GameManagerLifecycle.rs as GameManager::new.
//
// Cross-TU globals that are aliases in ProductData.asm are re-exported from
// their canonical owners (the target places several symbol names at the same
// address):
//   0x4776E4 g_GameMenu            == g_StageSecondary
//   0x4776E8 g_GameAnimationSlots  == g_StagePrimary
//   0x4776EC g_GameOwner4776EC     == g_ScriptViewerBomb (loader owner)
//   0x4776F0 g_GameOwner4776F0     == g_ScriptViewerBullets (BulletManagerView)
//   0x4776F4 g_GameOwner4776F4     == g_EnemyGameState (EnemyGameStateView)
//   0x477818 g_GameOwner477818     == g_ItemManager (ItemManagerView)
//   0x4776FC g_GameOwner4776FC     is owned here (GameOwner40AF90View)
//   0x477840 g_GameOwner477840     is owned here (unported ScriptViewerPopup)
// Note: Gui.rs still declares a separate placeholder g_GameAnimationSlots
// (0x4776E8 view). This module uses the StageLifecycle g_StagePrimary storage
// (the real owner set by StageScriptView::Initialize) under the original name.

use core::ffi::c_void;
use core::ptr::{addr_of_mut, null_mut};

use crate::AnmManager::{
    g_AnmRenderManagerView, g_AsciiManagerView, AnmFloat3View, AnmLoadedView,
    AnmRenderManagerView, AnmVmTimerView, AsciiManagerView,
};
use crate::Chain::{g_Chain, Chain, ChainElem};
use crate::Enemy::{
    EnemyManagerClear, EnemyManagerCreate, EnemyManagerView, EnemySpawn, EnemySpawnRequestView,
    Fn00417800,
};
use crate::GameConfiguration::GameConfigurationView;
use crate::GameErrorContext::g_GameErrorContext;
use crate::GameScoreState::{g_GameStartupState, g_PlayerTimerScale, GameScoreStateView};
use crate::GameStageDescriptor::g_GameStageUpdate;
use crate::Gui::{
    g_EnemyLaserManager, g_EnemyManager, g_GameFrameCounter0, g_GameFrameCounter1,
    g_GameOwner477830, g_GameRuntimeFlags, g_GameStatisticsRows, g_GameTransitionState,
    g_GuiView, g_PlayerLivesDisplayCount, GameResetGui, GuiView,
};
use crate::Hint::{
    CleanupHintOwner, CreateHintOwner, g_GameOwner477814, HintOwnerView,
};
use crate::Main::{g_MainSoundOwner, g_MainSupervisorView};
use crate::Platform;
use crate::Player::{PlayerCreate, PlayerResetRuntimeState, RebuildPlayerOptions};
use crate::ReplayManager::{g_ReplayManager, ReplayManager, REPLAY_MANAGER_PLAYBACK};
use crate::ReplayTimingSource::g_ReplayTimingSource;
use crate::ScriptViewerWorker::ScriptViewerWorkerView;
use crate::StageAnimationSlots::{
    GameEnterMenuState, GameMenuView as StageAnimationSlotsMenuView,
    GamePrepareAnimationSlots,
};
use crate::StageScript::StageScriptView;

// ---------------------------------------------------------------------------
// ProductData.asm alias globals (one storage slot per target address)
// ---------------------------------------------------------------------------

pub use crate::BulletManager::g_ScriptViewerBullets as g_GameOwner4776F0;
pub use crate::EnemyGameState::g_EnemyGameState as g_GameOwner4776F4;
pub use crate::ItemManager::g_ItemManager as g_GameOwner477818;
pub use crate::Player::g_ScriptViewerBomb as g_GameOwner4776EC;
pub use crate::StageLifecycle::{
    g_StagePrimary as g_GameAnimationSlots, g_StageSecondary as g_GameMenu,
};

// ---------------------------------------------------------------------------
// ProductData.asm globals owned/declared by GameManager.cpp
// ---------------------------------------------------------------------------

pub static mut g_GameOwner4776FC: *mut GameChainOwnerView = null_mut();
pub static mut g_GameOwner477840: *mut GameChainOwnerView = null_mut();
pub static mut g_GameWorkerState: ScriptViewerWorkerView = ScriptViewerWorkerView::new();
pub static mut g_GameSoundState: [u8; 32] = [0; 32];
pub static mut g_GameConfigurationFlags: u32 = 0;
pub static mut g_GameConfigurationFlags491D78: u32 = 0;
pub static mut g_GameInputBits: u32 = 0;
pub static mut g_GameStatisticsIndex1: i32 = 0;
pub static mut g_GameStageState: GameScoreStateView = GameScoreStateView::new();
// rdata_00046D278: "main\0" (0x46D278).
pub static g_GameInitialEclName: [u8; 5] = *b"main\0";
pub static mut g_GameConfigurationSnapshot: [u32; 13] = [0; 13];
pub static mut g_GameStartupValue474C94: i32 = 0;
pub static mut g_GameLivesOverride: i32 = 0;
pub static mut g_GameRankResetCounter: i32 = 0;
pub static mut g_GameShotStartupValue: i32 = 0;
// 256-byte default replay path buffer (0x477710).
pub static g_GameDefaultReplayPath: [u8; 256] = [0; 256];
pub static mut g_GameLoaderPending: i32 = 0;
pub static mut g_GameWorkerReady: i32 = 0;
pub static mut g_GameWorkerCancelled: i32 = 0;
pub static mut g_StageScriptGlobal4923A8: i32 = 0;
pub static mut g_GameComparison474C80: i32 = 0;

// rdata_00046CF74: Shift-JIS error string decoded to UTF-8 text.
pub static g_GameOwnerUiAnmErrorMessage: &str =
    "画面構成データが見つかりません。データが壊れています\r\n";

// ---------------------------------------------------------------------------
// GameManager (GameManager.hpp)
// ---------------------------------------------------------------------------

#[repr(C)]
pub struct GameManager {
    pub unknown000: u32,
    pub stageResourceIndex: i32,
    pub updateChain: *mut GameChainElementView,
    pub drawChain: *mut GameChainElementView,
    pub stageTimer: AnmVmTimerView,
    pub configuration: GameConfigurationView,
    pub m_Flags: u32,
    pub initializationMode: i32,
}

// Original storage is the pointer global at 0x474F58.
pub static mut g_GameManager: *mut GameManager = null_mut();

// ---------------------------------------------------------------------------
// Chain owner / element views (GameManager.cpp local structs)
// ---------------------------------------------------------------------------

// Layout matches ChainElem's prefix: unknown00 = prio, flags at +4,
// unknown008 covers +8..+0x20, owner = arg at +0x20.
#[repr(C)]
pub struct GameChainElementView {
    pub unknown00: u32,
    pub flags: u32,
    pub unknown008: [u8; 0x18],
    pub owner: *mut GameManager,
}

#[repr(C)]
pub struct GameChainOwnerView {
    pub unknown00: [u8; 8],
    pub updateChain: *mut GameChainElementView,
    pub drawChain: *mut GameChainElementView,
}

// flags2A18 overlays StageScriptView::flags at +0x2a18.
#[repr(C)]
pub struct GameMenuView {
    pub unknown000: [u8; 0x2a18],
    pub flags2A18: u8,
}

// 0x37ac = chains (0x10) + unknown0010 (0x379c).
#[repr(C)]
pub struct GameAdditionalChainView {
    pub chains: GameChainOwnerView,
    pub unknown0010: [u8; 0x379c],
    pub extraChain: *mut GameChainElementView,
}

// GameManager.cpp local resource owner (target 0x0040AF90).
#[repr(C)]
pub struct GameOwner40AF90View {
    pub flags: u32,
    pub reserved04: u32,
    pub updateChain: *mut ChainElem,
    pub drawChain: *mut ChainElem,
    pub bulletAnm: *mut AnmLoadedView,
    pub reserved14: u32,
}

// ---------------------------------------------------------------------------
// Temporary views / stubs for unported modules
// ---------------------------------------------------------------------------

// Sound.hpp: SoundPlayerView is not ported yet (Sound.cpp/Audio.rs later).
// Minimal view over g_MainSoundOwner's storage for QueueCommand.
#[repr(C)]
pub struct SoundPlayerView {
    pub unknown000: [u8; 0x52d0],
}

impl SoundPlayerView {
    pub unsafe fn QueueCommand(&mut self, _path: &str, _opcode: i32, _argument: i32) {
        todo!("Sound.cpp: SoundPlayerView::QueueCommand not ported yet")
    }
}

// FrontEnd.cpp: FrontEndPlayMusic / FrontEndLoadMusic / FrontEndQueueSoundCommand.
pub unsafe fn FrontEndPlayMusic(_channel: i32, _musicIndex: i32) -> i32 {
    todo!("FrontEnd.cpp: FrontEndPlayMusic not ported yet")
}

pub unsafe fn FrontEndLoadMusic(_slot: i32, _path: &str) -> i32 {
    todo!("FrontEnd.cpp: FrontEndLoadMusic not ported yet")
}

pub unsafe fn FrontEndQueueSoundCommand(_path: &str, _opcode: i32, _argument: i32) {
    todo!("Sound.cpp: FrontEndQueueSoundCommand not ported yet")
}

// ProductBridge.cpp: GameStartSoundState / GameStopSoundState forward to
// GameUiVmInterrupts.cpp (GameUiSendVmInterrupt1/2, not ported yet).
pub unsafe fn GameStartSoundState(_sound: *mut u8) {
    todo!("ProductBridge.cpp: GameStartSoundState not ported yet")
}

pub unsafe fn GameStopSoundState(_sound: *mut u8) {
    todo!("ProductBridge.cpp: GameStopSoundState not ported yet")
}

// Gui.cpp: ScriptViewerCreateGui (not ported yet).
pub unsafe fn ScriptViewerCreateGui() -> *mut c_void {
    todo!("Gui.cpp: ScriptViewerCreateGui not ported yet")
}

// ProductBridge.cpp: GameCreateProjectilePool forwards to CreateBulletManager.
pub unsafe fn GameCreateProjectilePool() -> *mut c_void {
    crate::BulletPoolCreation::CreateBulletManager() as *mut c_void
}

// ProductBridge.cpp: GameCreateOwner408C90 forwards to CreateEnemyGameState.
pub unsafe fn GameCreateOwner408C90() -> *mut c_void {
    crate::EnemyGameStateLifecycle::CreateEnemyGameState() as *mut c_void
}

// ResultMenuLifecycle.cpp / ScriptViewerPopupCreate.cpp / ScriptViewerBombCreate.cpp
// (unported modules).
pub unsafe fn GameCreateController() -> *mut c_void {
    todo!("ResultMenuLifecycle.cpp: GameCreateController not ported yet")
}

pub unsafe fn GameCreateOwner42B660() -> *mut c_void {
    todo!("ScriptViewerPopupCreate.cpp: GameCreateOwner42B660 not ported yet")
}

pub unsafe fn GameCreateLoaderOwner() -> *mut c_void {
    todo!("ScriptViewerBombCreate.cpp: GameCreateLoaderOwner not ported yet")
}

// ResultMenuCleanup.cpp / ScriptViewerPopupCleanup / ScriptViewerBombCleanup
// (unported modules).
pub unsafe fn GameCleanupController422220(_owner: *mut GameChainOwnerView) {
    todo!("ResultMenuCleanup.cpp: GameCleanupController422220 not ported yet")
}

pub unsafe fn GameCleanupOwner42B570(_owner: *mut GameChainOwnerView) {
    todo!("ScriptViewerPopupCleanup.cpp: GameCleanupOwner42B570 not ported yet")
}

pub unsafe fn GameCleanupLoader405620(_owner: *mut GameChainOwnerView) {
    todo!("ScriptViewerBombCleanup.cpp: GameCleanupLoader405620 not ported yet")
}

// Gui.cpp: GamePrepareGuiReuse414570 (not ported yet).
pub unsafe fn GamePrepareGuiReuse414570(_gui: *mut GuiView) {
    todo!("Gui.cpp: GamePrepareGuiReuse414570 not ported yet")
}

// ---------------------------------------------------------------------------
// Extension stubs for methods owned by unported files
// ---------------------------------------------------------------------------

// FrontEnd.cpp: AsciiManagerView::EnsureSelectionVm (not ported yet).
trait AsciiManagerEnsureSelectionVmStub {
    fn EnsureSelectionVm(&mut self, x: f32, y: f32) -> i32;
}

impl AsciiManagerEnsureSelectionVmStub for AsciiManagerView {
    fn EnsureSelectionVm(&mut self, _x: f32, _y: f32) -> i32 {
        todo!("FrontEnd.cpp: AsciiManagerView::EnsureSelectionVm not ported yet")
    }
}

// ScriptViewerWorker.cpp: ScriptViewerWorkerView::Stop. The original only
// acts when `thread` is non-null; the single-threaded web port never creates
// the thread, so Stop is a no-op there. (Kept as an extension trait so a
// future inherent Stop in ScriptViewerWorker.rs takes precedence.)
trait ScriptViewerWorkerViewStopStub {
    fn Stop(&mut self);
}

impl ScriptViewerWorkerViewStopStub for ScriptViewerWorkerView {
    fn Stop(&mut self) {
        if !self.thread.is_null() {
            self.stopRequested = 1;
            self.running = 0;
            self.thread = null_mut();
            self.entry018 = null_mut();
        }
    }
}

// ---------------------------------------------------------------------------
// th10::leaf helpers defined in GameManager.cpp
// ---------------------------------------------------------------------------

pub mod leaf {
    use super::*;

    // DecomphelpLeafAccessors.cpp: Fn0040B050 / Fn0040B060 return 1.
    pub unsafe extern "C" fn Fn0040B050() -> i32 {
        1
    }

    pub unsafe extern "C" fn Fn0040B060() -> i32 {
        1
    }

    // Target 0x00418A90: increment the observed value50 (unknown44 + 12)
    // with a cap of 9.
    pub unsafe fn Fn00418A90(owner: *mut u8) -> *mut u8 {
        let state = owner as *mut GameScoreStateView;
        let value50 = (core::ptr::addr_of_mut!((*state).unknown44) as *mut u8).add(12)
            as *mut u32;
        let value = core::ptr::read_unaligned(value50).wrapping_add(1);
        core::ptr::write_unaligned(value50, value);
        if (value as i32) >= 10 {
            core::ptr::write_unaligned(value50, 9);
        }
        owner
    }
}

unsafe extern "C" fn fn0040b050_callback(_arg: *mut c_void) -> i32 {
    leaf::Fn0040B050()
}

unsafe extern "C" fn fn0040b060_callback(_arg: *mut c_void) -> i32 {
    leaf::Fn0040B060()
}

// ---------------------------------------------------------------------------
// unknown44 byte-offset helpers (C++ writes ints into unsigned char[0x14])
// ---------------------------------------------------------------------------

unsafe fn unknown44_read_i32(score: *mut GameScoreStateView, offset: usize) -> i32 {
    let base = core::ptr::addr_of_mut!((*score).unknown44) as *mut u8;
    core::ptr::read_unaligned(base.add(offset) as *const i32)
}

unsafe fn unknown44_write_i32(score: *mut GameScoreStateView, offset: usize, value: i32) {
    let base = core::ptr::addr_of_mut!((*score).unknown44) as *mut u8;
    core::ptr::write_unaligned(base.add(offset) as *mut i32, value);
}

// ---------------------------------------------------------------------------
// GameManager methods and free functions from GameManager.cpp
// ---------------------------------------------------------------------------

impl GameManager {
    // Target 0x004187A0 (GameManager::OnDraw): reset the per-frame ANM
    // counters through g_AnmManagerPtr (0x491C10, alias of
    // g_AnmRenderManagerView) unless initialization is still pending.
    pub unsafe fn OnDraw(&mut self) -> u32 {
        let this = self as *mut GameManager;
        if ((*this).m_Flags & 4) == 0 {
            let pAnm = g_AnmRenderManagerView;
            if !pAnm.is_null() {
                (*pAnm).scriptsStartedThisFrame = 0;
                (*pAnm).unknown050 = [0; 4];
                (*pAnm).renderStateChangesThisFrame = 0;
                (*pAnm).flushesThisFrame = 0;
            }
        }
        1
    }

    // static unsigned int __fastcall OnUpdate(GameManager *manager)
    pub unsafe fn OnUpdate(manager: *mut GameManager) -> u32 {
        GameManagerUpdateBody(manager)
    }
}

unsafe extern "C" fn game_manager_on_update_callback(arg: *mut c_void) -> i32 {
    GameManager::OnUpdate(arg as *mut GameManager) as i32
}

unsafe extern "C" fn game_manager_on_draw_callback(arg: *mut c_void) -> i32 {
    if arg.is_null() {
        return 1;
    }
    (*(arg as *mut GameManager)).OnDraw() as i32
}

// Target 0x418190..418A00: GameManager update core.
pub unsafe fn GameManagerUpdateBody(manager: *mut GameManager) -> u32 {
    if manager.is_null() {
        return 1;
    }

    if (*manager).stageTimer.current == 0 {
        if ((*manager).m_Flags & 8) != 0 {
            (*core::ptr::addr_of_mut!(g_GameWorkerState)).Stop();
            let flag = ((!(g_GameConfigurationFlags >> 12)) & 1) as i32;
            g_GameTransitionState = flag | 2;
            return 1;
        }
        GamePrepareAnimationSlots(g_GameAnimationSlots as *mut crate::Gui::GameChainOwnerView);
        if !g_GameMenu.is_null() {
            GameEnterMenuState(g_GameMenu as *mut StageAnimationSlotsMenuView);
            GameResetAnimationSlots(g_GameAnimationSlots as *mut GameChainOwnerView);
            (*manager).m_Flags |= 0x800;
            let gui = g_GuiView;
            if !gui.is_null() {
                crate::VmIdInterrupt::EnemyMarkPendingInterrupt(
                    &mut (*gui).specialVmId9E14.value,
                );
            }
        } else {
            (*manager).m_Flags &= !0x800u32;
            ResetGameStage();
            if (g_GameRuntimeFlags & 0x20) == 0 {
                if !g_GameStageUpdate.is_null() {
                    FrontEndPlayMusic(0, (*g_GameStageUpdate).musicIndex);
                }
            }
            let effect = crate::GameEffectUpdate::g_GameEffectUpdate;
            if !effect.is_null() {
                crate::VmIdInterrupt::EnemyMarkPendingInterrupt(&mut (*effect).firstVmId);
                crate::VmIdInterrupt::EnemyMarkPendingInterrupt(&mut (*effect).secondVmId);
                (*effect).secondVmId = 0;
            }
        }
    } else if (*manager).stageTimer.current == 30 && ((*manager).m_Flags & 0x800) != 0 {
        (*manager).m_Flags &= !0x800u32;
        ResetGameStage();
        let sound = core::ptr::addr_of_mut!(g_MainSoundOwner) as *mut SoundPlayerView;
        if (g_GameConfigurationFlags491D78 & 0x10) != 0 {
            (*sound).QueueCommand("dummy", 4, 0);
        } else {
            (*sound).QueueCommand("dummy", 3, 0);
        }
        if !g_GameStageUpdate.is_null() {
            FrontEndPlayMusic(0, (*g_GameStageUpdate).musicIndex);
        }
        let effect = crate::GameEffectUpdate::g_GameEffectUpdate;
        if !effect.is_null() {
            let secondVmId = &mut (*effect).secondVmId as *mut i32;
            crate::VmIdInterrupt::EnemyMarkPendingInterrupt(secondVmId);
            *secondVmId = 0;
        }
        (*manager).stageTimer.SetCurrent(0);
    }

    if !g_GameMenu.is_null() {
        let menu = g_GameMenu as *mut GameMenuView;
        if ((*menu).flags2A18 & 8) != 0 {
            let stage = g_GameMenu;
            if !stage.is_null() {
                // menu->~StageScriptView(); ::operator delete(menu);
                drop(Box::from_raw(stage));
            }
        }
    }

    if ((*manager).m_Flags & 4) != 0 {
        (*manager).m_Flags |= 0x80;
        return 1;
    }

    (*core::ptr::addr_of_mut!(g_GameWorkerState)).Stop();
    if (g_GameRuntimeFlags & 0x20) != 0 {
        if (g_GameInputBits & 0x160b) != 0 || ((*manager).m_Flags & 0x70) != 0 {
            g_GameTransitionState = if (g_GameConfigurationFlags & 0x1000) != 0 {
                2
            } else {
                4
            };
        }
        let elapsed = (*manager).stageTimer.current;
        if elapsed == 2940 {
            crate::TransitionEffect::StageCreateTransitionEffect(43, 5, 60, 0, 0, 0);
        } else if elapsed == 3000 {
            let supervisor = core::ptr::addr_of_mut!(g_MainSupervisorView);
            (*supervisor).SetNextGameMode(4);
        }
    }

    if !g_GuiView.is_null() {
        crate::GuiScoreDisplay::GameUpdateGui(g_GuiView);
    }
    let finalFlags = (*manager).m_Flags;
    if (finalFlags & 0x10) != 0 {
        return 3;
    }
    if (finalFlags & 0x20) != 0 {
        return 3;
    }
    if (finalFlags & 0x40) != 0 {
        return 3;
    }

    let replay = g_ReplayManager;
    if !replay.is_null() && (*replay).mode != REPLAY_MANAGER_PLAYBACK {
        let recordIndex = (g_GameStatisticsIndex1 as u32)
            .wrapping_add((crate::Player::g_GameStatisticsIndex0 as u32).wrapping_mul(3));
        let rows = g_GameStatisticsRows;
        if !rows.is_null() && (recordIndex as usize) < (*rows).records.len() {
            let frames = &mut (*rows).records[recordIndex as usize].activeFrames;
            if *frames < 215999999 {
                *frames = frames.wrapping_add(1);
            }
        }
    }

    let enemy = g_EnemyManager;
    let gui = g_GuiView;
    if !enemy.is_null()
        && (*enemy).specialEnemySlots[0].is_null()
        && !gui.is_null()
        && (*gui).message.is_null()
        && (*manager).stageTimer.current >= 90
    {
        GameUpdateFaithDecay(core::ptr::addr_of_mut!(g_GameStageState) as *mut u8);
    }
    GameAdvanceFrameWord(&mut *core::ptr::addr_of_mut!(g_GameFrameCounter0));
    GameAdvanceFrameWord(&mut *core::ptr::addr_of_mut!(g_GameFrameCounter1));
    (*manager).stageTimer.Tick();
    1
}

// Target 0x00418A00: update the shared score timer before allowing faith decay.
pub unsafe fn GameUpdateFaithDecay(state: *mut u8) {
    let score = state as *mut GameScoreStateView;
    if (*score).timer.current > 0 {
        let sharedTimer =
            core::ptr::addr_of_mut!((*score).timer) as *mut AnmVmTimerView;
        (*sharedTimer).Add(-1.0f32);
        return;
    }
    if (*score).faith > 5000 {
        (*score).faith = (*score).faith.wrapping_sub((*score).unknown10);
        if (*score).unknown10 < 18 {
            (*score).unknown10 = 18;
        }
        if (*score).faith < 5000 {
            (*score).faith = 5000;
        }
    }
}

// Target 0x004045B0: start the primary stage's 60-frame transition.
pub unsafe fn GameResetAnimationSlots(owner: *mut GameChainOwnerView) {
    let stage = owner as *mut StageScriptView;
    if stage.is_null() {
        return;
    }
    (*stage).transitionTimer.SetCurrent(60);
    (*stage).flags |= 4u32;
}

// static inline void MarkGameChains(GameChainOwnerView *owner)
unsafe fn MarkGameChains(owner: *mut GameChainOwnerView) {
    if owner.is_null() {
        return;
    }
    let updateChain = (*owner).updateChain;
    if !updateChain.is_null() {
        (*updateChain).flags |= 2u32;
    }
    let drawChain = (*owner).drawChain;
    if !drawChain.is_null() {
        (*drawChain).flags |= 2u32;
    }
}

// Target 0x0041822E/41842E: complete stage pool reset.
unsafe fn ResetGameStage() {
    let bullets = g_GameOwner4776F0;
    if !bullets.is_null() {
        (*bullets).ResetPool();
    }
    // g_Player is currently stored through BulletManager::g_Player (typed as
    // the minimal BulletManager::Player view); the real owner is Player::Player.
    let player = crate::BulletManager::g_Player as *mut crate::Player::Player;
    if !player.is_null() {
        PlayerResetRuntimeState(player);
    }
    let items = g_GameOwner477818;
    if !items.is_null() {
        // memset(reinterpret_cast<u8 *>(g_GameOwner477818) + 0x14, 0, 0x21cea0)
        core::ptr::write_bytes(
            core::ptr::addr_of_mut!((*items).items) as *mut u8,
            0,
            0x21cea0,
        );
    }
    let enemy = g_EnemyManager;
    if !enemy.is_null() {
        EnemyManagerClear(enemy);
    }
    crate::GameObjectReset::GameClearLinkedObjects(
        g_EnemyLaserManager as *mut crate::Gui::GameChainOwnerView,
    );
    g_GameFrameCounter0 = 0;
    g_GameFrameCounter1 = 0;
    let replay = g_ReplayManager;
    if !replay.is_null() {
        (*replay).BeginStage();
    }
    let request: EnemySpawnRequestView = core::mem::zeroed();
    if !enemy.is_null() {
        EnemySpawn(enemy, g_GameInitialEclName.as_ptr(), &request);
    }
    if !g_GuiView.is_null() {
        GameResetGui(g_GuiView);
    }
    MarkGameChains(g_GameOwner477830 as *mut GameChainOwnerView);
    if !player.is_null() {
        let playerChains = player as *mut GameChainOwnerView;
        let update = (*playerChains).updateChain;
        if !update.is_null() {
            (*update).flags |= 2u32;
        }
        let draw = (*playerChains).drawChain;
        if !draw.is_null() {
            (*draw).flags |= 2u32;
        }
        RebuildPlayerOptions(player);
    }
    MarkGameChains(bullets as *mut GameChainOwnerView);
    MarkGameChains(enemy as *mut GameChainOwnerView);
    MarkGameChains(items as *mut GameChainOwnerView);
    MarkGameChains(g_EnemyLaserManager as *mut GameChainOwnerView);
    let owner6FC = g_GameOwner4776FC;
    if !owner6FC.is_null() {
        let update = (*owner6FC).updateChain;
        if !update.is_null() {
            (*update).flags |= 2u32;
        }
        let draw = (*owner6FC).drawChain;
        if !draw.is_null() {
            (*draw).flags |= 2u32;
        }
    }
    MarkGameChains(g_GameOwner4776EC as *mut GameChainOwnerView);
    let owner840 = g_GameOwner477840;
    if !owner840.is_null() {
        let update = (*owner840).updateChain;
        if !update.is_null() {
            (*update).flags |= 2u32;
        }
        let draw = (*owner840).drawChain;
        if !draw.is_null() {
            (*draw).flags |= 2u32;
        }
    }
    let owner6F4 = g_GameOwner4776F4;
    if !owner6F4.is_null() {
        MarkGameChains(owner6F4 as *mut GameChainOwnerView);
        let extraChain = (*owner6F4).auxiliaryDrawTask as *mut GameChainElementView;
        if !extraChain.is_null() {
            (*extraChain).flags |= 2u32;
        }
    }
    let hint = g_GameOwner477814;
    if !hint.is_null() {
        let update = (*hint).updateChain;
        if !update.is_null() {
            (*update).flags |= 2u32;
        }
        let draw = (*hint).drawChain;
        if !draw.is_null() {
            (*draw).flags |= 2u32;
        }
    }
}

// static __forceinline void GameAdvanceFrameWord(int &counter)
unsafe fn GameAdvanceFrameWord(counter: &mut i32) {
    let bits = (*counter as u32).wrapping_add(1);
    *counter = bits as i32;
}

// Target 0x00420C00: queue the selected dummy command and return 0.
pub unsafe fn GamePrepareDummyMusic() -> i32 {
    let sound = core::ptr::addr_of_mut!(g_MainSoundOwner) as *mut SoundPlayerView;
    if (g_GameConfigurationFlags491D78 & 0x10) != 0 {
        (*sound).QueueCommand("dummy", 4, 0);
    } else {
        (*sound).QueueCommand("dummy", 3, 0);
    }
    0
}

// ---------------------------------------------------------------------------
// GameOwner40AF90View (target 0x0040AF90 owner)
// ---------------------------------------------------------------------------

impl GameOwner40AF90View {
    pub fn zeroed() -> Self {
        Self {
            flags: 0,
            reserved04: 0,
            updateChain: null_mut(),
            drawChain: null_mut(),
            bulletAnm: null_mut(),
            reserved14: 0,
        }
    }

    // Target 0x0040AE70: preload bullet.anm and register two chain callbacks.
    pub unsafe fn Initialize(&mut self) -> i32 {
        let this = self as *mut GameOwner40AF90View;
        let manager = g_AnmRenderManagerView;
        let bulletAnm = if manager.is_null() {
            null_mut()
        } else {
            (*manager).PreloadAnm(7, "bullet.anm")
        };
        (*this).bulletAnm = bulletAnm;
        if bulletAnm.is_null() {
            (*core::ptr::addr_of_mut!(g_GameErrorContext))
                .Log(g_GameOwnerUiAnmErrorMessage);
            return -1;
        }
        let task = Chain::AllocElem(Some(fn0040b050_callback));
        (*task).flags &= !2u32;
        (*task).arg = this as *mut c_void;
        (*g_Chain).AddToCalcChain(task, 23);
        (*this).updateChain = task;
        let task = Chain::AllocElem(Some(fn0040b060_callback));
        (*task).flags &= !2u32;
        (*task).arg = this as *mut c_void;
        (*g_Chain).AddToDrawChain(task, 32);
        (*this).drawChain = task;
        0
    }
}

// Target 0x0040AF90: create the owner and tear it down on init failure.
pub unsafe fn GameCreateOwner40AF90() -> *mut c_void {
    let owner = Box::into_raw(Box::new(GameOwner40AF90View::zeroed()));
    let initializedOwner = if !owner.is_null() {
        core::sync::atomic::compiler_fence(core::sync::atomic::Ordering::SeqCst);
        (*owner).flags |= 2u32;
        g_GameOwner4776FC = owner as *mut GameChainOwnerView;
        owner
    } else {
        null_mut()
    };
    if !initializedOwner.is_null() && (*initializedOwner).Initialize() != 0 {
        GameCleanupOwner40AF00(initializedOwner as *mut GameChainOwnerView);
        drop(Box::from_raw(initializedOwner));
        return null_mut();
    }
    initializedOwner as *mut c_void
}

// Target 0x0040AF00: unregister the two callbacks for owner 0x4776FC.
pub unsafe fn GameCleanupOwner40AF00(owner: *mut GameChainOwnerView) {
    if owner.is_null() {
        return;
    }
    let supervisor = core::ptr::addr_of_mut!(g_MainSupervisorView);
    let mut task = (*owner).updateChain;
    if !task.is_null() {
        Platform::EnterCriticalSection(&mut (*supervisor).criticalSections[0]);
        (*supervisor).criticalSectionLockCounts[0] =
            (*supervisor).criticalSectionLockCounts[0].wrapping_add(1);
        let chain = g_Chain;
        if !chain.is_null() {
            (*chain).UnregisterElem(task as *mut ChainElem);
        }
        Platform::LeaveCriticalSection(&mut (*supervisor).criticalSections[0]);
        (*supervisor).criticalSectionLockCounts[0] =
            (*supervisor).criticalSectionLockCounts[0].wrapping_sub(1);
    }
    task = (*owner).drawChain;
    if !task.is_null() {
        Platform::EnterCriticalSection(&mut (*supervisor).criticalSections[0]);
        (*supervisor).criticalSectionLockCounts[0] =
            (*supervisor).criticalSectionLockCounts[0].wrapping_add(1);
        let chain = g_Chain;
        if !chain.is_null() {
            (*chain).UnregisterElem(task as *mut ChainElem);
        }
        Platform::LeaveCriticalSection(&mut (*supervisor).criticalSections[0]);
        (*supervisor).criticalSectionLockCounts[0] =
            (*supervisor).criticalSectionLockCounts[0].wrapping_sub(1);
    }
    g_GameOwner4776FC = null_mut();
}

// ---------------------------------------------------------------------------
// GameManagerInitialize (target 0x00417870)
// ---------------------------------------------------------------------------

unsafe fn default_replay_path_str() -> &'static str {
    let bytes = &g_GameDefaultReplayPath;
    let len = bytes.iter().position(|&b| b == 0).unwrap_or(bytes.len());
    core::str::from_utf8(&bytes[..len]).unwrap_or("")
}

unsafe fn game_manager_initialize_failed(manager: *mut GameManager) -> i32 {
    (*manager).m_Flags |= 8u32;
    GameStopSoundState(core::ptr::addr_of_mut!(g_MainSupervisorView) as *mut u8);
    let supervisor = core::ptr::addr_of_mut!(g_MainSupervisorView);
    (*supervisor).modeWorker.running = 0;
    (*supervisor).modeWorker.stopRequested = 1;
    MarkGameChains(manager as *mut GameChainOwnerView);
    -1
}

pub unsafe fn GameManagerInitialize(manager: *mut GameManager) -> i32 {
    if manager.is_null() {
        return -1;
    }
    (*manager).m_Flags |= 4u32;

    // Wait while the ANM capture state is pending.
    loop {
        let anm = g_AnmRenderManagerView;
        if anm.is_null() {
            break;
        }
        if (*anm).captureAnmIndex < 0 && (*anm).captureSurfaceIndex < 0 {
            break;
        }
        if (g_MainSupervisorView.flags & 0x80) != 0 {
            return game_manager_initialize_failed(manager);
        }
        crate::Main::Sleep(1);
    }

    g_PlayerTimerScale = 1.0f32;
    let startup = core::ptr::addr_of_mut!(g_GameStartupState);
    let score = core::ptr::addr_of_mut!((*startup).score);
    unknown44_write_i32(score, 4, 0);
    unknown44_write_i32(score, 8, 0);

    let supervisor = core::ptr::addr_of_mut!(g_MainSupervisorView);
    if (*supervisor).newGameSession != 0 {
        if (*score).selectedStage == 7 {
            (*score).history.selection.difficulty = 4;
        }
        let statistics = g_GameStatisticsRows;
        let group = (*score)
            .history
            .statisticsGroupB
            .wrapping_add((*score).history.statisticsGroupA.wrapping_mul(3));
        // C++ names this startingStage; it indexes the per-difficulty 0xf0
        // record block and comes from unknown28+12 (selection.difficulty).
        let startingStage = (*score).history.selection.difficulty;
        if !statistics.is_null() {
            let record = (*statistics)
                .records
                .as_mut_ptr()
                .wrapping_offset(group as isize);
            // Record-relative +0x10/+0x15 == owner+group*437C+stage*F0+18/1D.
            (*score).unknown00 = (*record).StageInitialScore(startingStage);
            unknown44_write_i32(
                score,
                16,
                (*record).StageStartupValue(startingStage) as i32,
            );
        }
        if ((*startup).runtimeFlags & 8) == 0 {
            unknown44_write_i32(score, 12, 0);
        }
        (*score).score = 0;
        (*score).SetFaith(50000);
        if ((*startup).runtimeFlags & 0x10) == 0 {
            g_PlayerLivesDisplayCount = 2;
        } else if g_GameLivesOverride == 0 {
            g_PlayerLivesDisplayCount = 9;
        } else {
            g_PlayerLivesDisplayCount = g_GameLivesOverride.wrapping_sub(1);
        }
        (*score).power = if (*score).selectedStage != 1 { 80 } else { 0 };
        (*startup).runtimeFlags &= !4u32;
        if (*manager).initializationMode == 0 && !statistics.is_null() {
            let sessionStarts =
                &mut (*statistics).records[group as usize].sessionStarts;
            if *sessionStarts < 99999 {
                *sessionStarts += 1;
            }
        }
        (*startup).rankResetCounter = 0;
        (*score).rank = if (((*startup).runtimeFlags as u8) & 8) != 0 {
            -512
        } else {
            0
        };
    } else if (*score).score > (*score).unknown00 {
        (*score).unknown00 = (*score).score;
    }

    (*score).unknown10 = 9;

    let chain = g_Chain;
    let element = Chain::AllocElem(Some(game_manager_on_update_callback));
    (*element).arg = manager as *mut c_void;
    (*element).flags &= !2u32;
    if !chain.is_null() {
        (*chain).AddToCalcChain(element, 10);
    }
    (*manager).updateChain = element as *mut GameChainElementView;

    let element = Chain::AllocElem(Some(game_manager_on_draw_callback));
    (*element).flags &= !2u32;
    (*element).arg = manager as *mut c_void;
    if !chain.is_null() {
        (*chain).AddToDrawChain(element, 4);
    }
    (*manager).drawChain = element as *mut GameChainElementView;

    (*manager).configuration = (*supervisor).configuration;
    (*manager).stageResourceIndex = if !g_GameStageUpdate.is_null() {
        (*g_GameStageUpdate).resourceIndex
    } else {
        0
    };

    let mut creationResult: *mut c_void = null_mut();
    let mut failed = false;
    if ((*startup).runtimeFlags & 2) == 0 {
        let replay = ReplayManager::Create(
            (*manager).initializationMode,
            default_replay_path_str(),
        );
        if replay.is_null() {
            failed = true;
        } else {
            let menu_path = if !g_GameStageUpdate.is_null() {
                (*g_GameStageUpdate).menuPath.as_deref().unwrap_or("")
            } else {
                ""
            };
            if crate::StageLifecycle::StageCreate(menu_path, 0).is_null() {
                failed = true;
            } else if ScriptViewerCreateGui().is_null() {
                failed = true;
            } else if PlayerCreate().is_null() {
                failed = true;
            } else if GameCreateProjectilePool().is_null() {
                failed = true;
            } else if crate::ItemManager::GameCreateItemManager().is_null() {
                failed = true;
            } else if crate::EnemyLaserManager::GameCreateOwner41C290().is_null() {
                failed = true;
            } else if GameCreateController().is_null() {
                failed = true;
            } else if CreateHintOwner().is_null() {
                failed = true;
            } else {
                creationResult = GameCreateOwner42B660();
            }
        }
    } else {
        crate::ReplayStageRestore::GameRestoreReplayState(g_ReplayManager);
        if !g_GuiView.is_null() {
            (*g_GuiView).LoadData();
        }
        let menu_path = if !g_GameStageUpdate.is_null() {
            (*g_GameStageUpdate).menuPath.as_deref().unwrap_or("")
        } else {
            ""
        };
        creationResult = crate::StageLifecycle::StageCreate(menu_path, 0) as *mut c_void;
    }
    if failed || creationResult.is_null() {
        return game_manager_initialize_failed(manager);
    }

    if ((*startup).runtimeFlags & 9) == 0 {
        let enemy_path = if !g_GameStageUpdate.is_null() {
            (*g_GameStageUpdate)
                .enemyPath
                .clone()
                .unwrap_or_default()
        } else {
            String::new()
        };
        let mut enemy_path_bytes = enemy_path.into_bytes();
        enemy_path_bytes.push(0);
        if EnemyManagerCreate(enemy_path_bytes.as_ptr()).is_null() {
            return game_manager_initialize_failed(manager);
        }
    } else {
        Fn00417800(g_EnemyManager as *mut u8);
    }

    if GameCreateOwner40AF90().is_null()
        || GameCreateLoaderOwner().is_null()
        || GameCreateOwner408C90().is_null()
    {
        return game_manager_initialize_failed(manager);
    }

    if ((*startup).runtimeFlags & 0x20) == 0 {
        GamePrepareDummyMusic();
        if !g_GameStageUpdate.is_null() {
            let paths = &(*g_GameStageUpdate).musicPaths;
            FrontEndLoadMusic(0, paths[0].as_deref().unwrap_or(""));
            FrontEndLoadMusic(1, paths[1].as_deref().unwrap_or(""));
        }
    }

    let timing = g_ReplayTimingSource;
    if !timing.is_null() {
        (*timing).lagDenominator = 0.0;
        (*timing).lagNumerator = 0.0;
    }
    (*manager).stageTimer.SetCurrent(0);
    while g_GameLoaderPending != 0 {
        // Single-threaded web port: no loader thread exists; pending stays 0
        // unless an unported loader sets it.
        crate::Main::Sleep(16);
    }
    if unknown44_read_i32(score, 0) != 0 {
        unknown44_write_i32(score, 8, 0);
    }
    unknown44_write_i32(score, 0, 0);

    GameStartSoundState(core::ptr::addr_of_mut!(g_MainSupervisorView) as *mut u8);
    (*manager).m_Flags &= !4u32;
    (*startup).runtimeFlags &= !0xbu32;
    (*supervisor).modeWorker.running = 0;
    (*supervisor).modeWorker.stopRequested = 1;
    crate::TransitionEffect::g_GameStartupCounter = 0;
    MarkGameChains(manager as *mut GameChainOwnerView);
    0
}

// ---------------------------------------------------------------------------
// GameManagerCleanup (target 0x00417C80)
// ---------------------------------------------------------------------------

pub unsafe fn GameManagerCleanup(manager: *mut GameManager) {
    if manager.is_null() {
        return;
    }

    let statistics = g_GameStatisticsRows;
    if !statistics.is_null() {
        crate::GameStatistics::GameFinalizeStatistics42B1E0(statistics);
    }
    let startup = core::ptr::addr_of_mut!(g_GameStartupState);
    (*startup).runtimeFlags &= !3u32;
    g_PlayerTimerScale = 1.0f32;
    let replayModeFlag: u8 = 2;
    let supervisor = core::ptr::addr_of_mut!(g_MainSupervisorView);
    let nextMode = (*supervisor).nextGameMode;
    let score = core::ptr::addr_of_mut!((*startup).score);

    if nextMode == 10 {
        let ascii = g_AsciiManagerView;
        if !ascii.is_null() {
            let vmId = &mut (*ascii).auxiliaryVm89A4;
            let position = AnmFloat3View::from_xyz(480.0f32, 392.0f32, 0.0f32);
            if *vmId == 0 {
                let resource = (*ascii).asciiAnm;
                if !resource.is_null() {
                    *vmId = (*resource)
                        .CreateVmAtScreenVariant0(6, &position)
                        .value;
                }
            }
        }
        if (*score).nextStage == (*score).selectedStage {
            (*startup).runtimeFlags |= 1u32;
        }
    } else if nextMode == 11 {
        let ascii = g_AsciiManagerView;
        if !ascii.is_null() {
            (*ascii).EnsureSelectionVm(224.0f32, 416.0f32);
        }
        (*startup).runtimeFlags |= replayModeFlag as u32;
    } else if nextMode == 4 {
        let ascii = g_AsciiManagerView;
        if !ascii.is_null() {
            (*ascii).EnsureSelectionVm(480.0f32, 392.0f32);
        }
    } else if nextMode == 15 {
        let ascii = g_AsciiManagerView;
        if !ascii.is_null() {
            (*ascii).EnsureSelectionVm(480.0f32, 392.0f32);
        }
    } else if nextMode == 13 {
        let ascii = g_AsciiManagerView;
        if !ascii.is_null() {
            (*ascii).EnsureSelectionVm(480.0f32, 392.0f32);
        }
        if (*score).nextStage != (*score).selectedStage {
            leaf::Fn00418A90(core::ptr::addr_of_mut!(g_GameStageState) as *mut u8);
            (*startup).runtimeFlags |= 8u32;
        }
        (*startup).runtimeFlags |= 1u32;
    }

    if ((*startup).runtimeFlags & (replayModeFlag as u32)) == 0 {
        if nextMode != 14 && nextMode != 15 {
            let replay = g_ReplayManager;
            if !replay.is_null() {
                drop(Box::from_raw(replay));
            }
        }
        let stage = g_GameAnimationSlots;
        if !stage.is_null() {
            drop(Box::from_raw(stage));
        }
        let stage = g_GameMenu;
        if !stage.is_null() {
            drop(Box::from_raw(stage));
        }
        let controller = g_GameOwner477830 as *mut GameChainOwnerView;
        if !controller.is_null() {
            GameCleanupController422220(controller);
            // ::operator delete(controller): ResultMenuView not ported yet.
        }
        let gui = g_GuiView;
        if !gui.is_null() {
            // gui->~GuiView() body (GuiCleanupResources/chain unregister) is
            // not ported yet; free the Box allocation.
            drop(Box::from_raw(gui));
        }
        let player = crate::BulletManager::g_Player as *mut crate::Player::Player;
        if !player.is_null() {
            crate::Player::Player::destructor(player);
            drop(Box::from_raw(player));
        }
        let animation = g_GameOwner4776F0;
        if !animation.is_null() {
            // GameCleanupAnimation405F70 + ::operator delete: the
            // BulletManagerView destructor is folded into its Drop impl.
            drop(Box::from_raw(animation));
        }
        let items = g_GameOwner477818;
        if !items.is_null() {
            drop(Box::from_raw(items));
        }
        let linked = g_EnemyLaserManager as *mut crate::Gui::GameChainOwnerView;
        if !linked.is_null() {
            crate::EnemyLaserManager::GameCleanupLinked41C1C0(linked);
            drop(Box::from_raw(
                linked as *mut crate::EnemyLaser::EnemyLaserManagerStorageView,
            ));
        }
        let hint = g_GameOwner477814;
        if !hint.is_null() {
            CleanupHintOwner(hint);
            drop(Box::from_raw(hint));
        }
        let owner42B570 = g_GameOwner477840;
        if !owner42B570.is_null() {
            GameCleanupOwner42B570(owner42B570);
            // ::operator delete(owner42B570): ScriptViewerPopupOwnerView is
            // not ported yet.
        }
    } else {
        GamePrepareGuiReuse414570(g_GuiView);
        let stage = g_GameMenu;
        if !stage.is_null() {
            drop(Box::from_raw(stage));
        }
        g_GameMenu = g_GameAnimationSlots;
        let controller = g_GameOwner477830 as *mut GameChainOwnerView;
        if !controller.is_null() {
            let update = (*controller).updateChain;
            if !update.is_null() {
                (*update).flags &= !2u32;
            }
            let draw = (*controller).drawChain;
            if !draw.is_null() {
                (*draw).flags &= !2u32;
            }
        }
        let animation = g_GameOwner4776F0 as *mut GameChainOwnerView;
        if !animation.is_null() {
            let update = (*animation).updateChain;
            if !update.is_null() {
                (*update).flags &= !2u32;
            }
            let draw = (*animation).drawChain;
            if !draw.is_null() {
                (*draw).flags &= !2u32;
            }
        }
        let replay = g_ReplayManager;
        if !replay.is_null() {
            if !(*replay).playbackChain.is_null() {
                (*(*replay).playbackChain).set_unknownFlag1(false);
            }
            if !(*replay).drawChain.is_null() {
                (*(*replay).drawChain).set_unknownFlag1(false);
            }
        }
        let items = g_GameOwner477818;
        if !items.is_null() {
            core::ptr::write_bytes(
                core::ptr::addr_of_mut!((*items).items) as *mut u8,
                0,
                0x21cea0,
            );
        }
    }

    if ((*startup).runtimeFlags & 9u32) == 0 {
        let enemy = g_EnemyManager;
        if !enemy.is_null() {
            drop(Box::from_raw(enemy));
        }
    } else {
        crate::Enemy::EnemyManagerClear(g_EnemyManager);
    }

    let owner40AF00 = g_GameOwner4776FC;
    if !owner40AF00.is_null() {
        GameCleanupOwner40AF00(owner40AF00);
        drop(Box::from_raw(owner40AF00 as *mut GameOwner40AF90View));
    }

    let loader = g_GameOwner4776EC as *mut GameChainOwnerView;
    if !loader.is_null() {
        GameCleanupLoader405620(loader);
        // ::operator delete(loader): ScriptViewerBombOwnerView not ported.
    }

    let owner408AF0 = g_GameOwner4776F4;
    if !owner408AF0.is_null() {
        // GameCleanupOwner408AF0 + ::operator delete: EnemyGameStateView Drop.
        drop(Box::from_raw(owner408AF0));
    }

    let chain = g_Chain;
    let mut element = (*manager).updateChain;
    if !element.is_null() {
        Platform::EnterCriticalSection(&mut (*supervisor).criticalSections[0]);
        (*supervisor).criticalSectionLockCounts[0] =
            (*supervisor).criticalSectionLockCounts[0].wrapping_add(1);
        if !chain.is_null() {
            (*chain).UnregisterElem(element as *mut ChainElem);
        }
        Platform::LeaveCriticalSection(&mut (*supervisor).criticalSections[0]);
        (*supervisor).criticalSectionLockCounts[0] =
            (*supervisor).criticalSectionLockCounts[0].wrapping_sub(1);
    }
    element = (*manager).drawChain;
    if !element.is_null() {
        Platform::EnterCriticalSection(&mut (*supervisor).criticalSections[0]);
        (*supervisor).criticalSectionLockCounts[0] =
            (*supervisor).criticalSectionLockCounts[0].wrapping_add(1);
        if !chain.is_null() {
            (*chain).UnregisterElem(element as *mut ChainElem);
        }
        Platform::LeaveCriticalSection(&mut (*supervisor).criticalSections[0]);
        (*supervisor).criticalSectionLockCounts[0] =
            (*supervisor).criticalSectionLockCounts[0].wrapping_sub(1);
    }
    g_GameManager = null_mut();
    if ((*startup).runtimeFlags & 0x22u32) == 0 {
        if (g_GameConfigurationFlags491D78 & 0x10u32) != 0 {
            FrontEndQueueSoundCommand("dummy", 4, 0);
        } else {
            FrontEndQueueSoundCommand("dummy", 3, 0);
        }
    }
    let finalFlags = (*startup).runtimeFlags;
    crate::TransitionEffect::g_GameStartupCounter = 1;
    g_StageScriptGlobal4923A8 = if (finalFlags & 1u32) != 0 {
        0
    } else {
        0xff000000u32 as i32
    };
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Platform::g_PlatformTestLock;

    fn lock() -> std::sync::MutexGuard<'static, ()> {
        g_PlatformTestLock
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    // The layout depends on the pointer width (updateChain/drawChain/stageTimer
    // contain pointers), so the original offsets are checked on 32-bit only.
    #[cfg(target_pointer_width = "32")]
    #[test]
    fn game_manager_layout() {
        assert_eq!(
            core::mem::offset_of!(GameManager, initializationMode),
            0x5c
        );
        assert_eq!(core::mem::size_of::<GameManager>(), 0x60);
        assert_eq!(core::mem::offset_of!(GameChainElementView, flags), 0x04);
        assert_eq!(core::mem::offset_of!(GameChainElementView, owner), 0x20);
        assert_eq!(core::mem::size_of::<GameChainOwnerView>(), 0x10);
        assert_eq!(core::mem::offset_of!(GameMenuView, flags2A18), 0x2a18);
        assert_eq!(
            core::mem::offset_of!(GameAdditionalChainView, extraChain),
            0x37ac
        );
        assert_eq!(core::mem::size_of::<GameOwner40AF90View>(), 0x18);
    }

    #[test]
    fn game_update_faith_decay_timer_branch() {
        unsafe {
            let mut state = GameScoreStateView::new();
            let mut scale = 1.0f32;
            state.timer.current = 5;
            state.timer.subframe = 5.0;
            state.timer.scale = &mut scale as *mut f32;
            state.faith = 6000;
            state.unknown10 = 10;
            GameUpdateFaithDecay(&mut state as *mut GameScoreStateView as *mut u8);
            assert_eq!(state.timer.previous, 5);
            assert_eq!(state.timer.subframe, 4.0);
            assert_eq!(state.timer.current, 4);
            // Faith decay is skipped while the shared timer is running.
            assert_eq!(state.faith, 6000);
            assert_eq!(state.unknown10, 10);
        }
    }

    #[test]
    fn game_update_faith_decay_faith_branch() {
        unsafe {
            let mut state = GameScoreStateView::new();
            state.timer.current = 0;
            state.faith = 6000;
            state.unknown10 = 10;
            GameUpdateFaithDecay(&mut state as *mut GameScoreStateView as *mut u8);
            assert_eq!(state.faith, 5990);
            assert_eq!(state.unknown10, 18);

            state.faith = 5010;
            state.unknown10 = 18;
            GameUpdateFaithDecay(&mut state as *mut GameScoreStateView as *mut u8);
            assert_eq!(state.faith, 5000);

            // Faith at the floor is untouched.
            state.faith = 5000;
            GameUpdateFaithDecay(&mut state as *mut GameScoreStateView as *mut u8);
            assert_eq!(state.faith, 5000);
        }
    }

    #[test]
    fn game_reset_animation_slots_sets_transition() {
        unsafe {
            let mut stage = StageScriptView::new();
            stage.flags = 0;
            GameResetAnimationSlots(
                &mut stage as *mut StageScriptView as *mut GameChainOwnerView,
            );
            assert_eq!(stage.transitionTimer.current, 60);
            assert_eq!(stage.transitionTimer.previous, 59);
            assert_eq!(stage.transitionTimer.subframe, 60.0);
            assert_eq!(stage.flags & 4, 4);
            core::mem::forget(stage);
        }
    }

    #[test]
    fn mark_game_chains_sets_flags_and_skips_nulls() {
        unsafe {
            let mut update = GameChainElementView {
                unknown00: 0,
                flags: 0,
                unknown008: [0; 0x18],
                owner: null_mut(),
            };
            let mut draw = GameChainElementView {
                unknown00: 0,
                flags: 0,
                unknown008: [0; 0x18],
                owner: null_mut(),
            };
            let mut owner = GameChainOwnerView {
                unknown00: [0; 8],
                updateChain: &mut update as *mut GameChainElementView,
                drawChain: &mut draw as *mut GameChainElementView,
            };
            MarkGameChains(&mut owner as *mut GameChainOwnerView);
            assert_eq!(update.flags & 2, 2);
            assert_eq!(draw.flags & 2, 2);

            owner.updateChain = null_mut();
            draw.flags = 0;
            MarkGameChains(&mut owner as *mut GameChainOwnerView);
            assert_eq!(draw.flags & 2, 2);
            MarkGameChains(null_mut());
        }
    }

    #[test]
    fn game_advance_frame_word_wraps_like_i386_add() {
        unsafe {
            let mut counter = 0i32;
            GameAdvanceFrameWord(&mut counter);
            assert_eq!(counter, 1);
            counter = -1;
            GameAdvanceFrameWord(&mut counter);
            assert_eq!(counter, 0);
            counter = i32::MAX;
            GameAdvanceFrameWord(&mut counter);
            assert_eq!(counter, i32::MIN);
        }
    }

    #[test]
    fn leaf_fn00418a90_increments_and_caps_at_nine() {
        unsafe {
            let mut state = GameScoreStateView::new();
            let owner = &mut state as *mut GameScoreStateView as *mut u8;
            assert_eq!(leaf::Fn00418A90(owner), owner);
            assert_eq!(unknown44_read_i32(&mut state, 12), 1);
            for expected in 2..=9 {
                leaf::Fn00418A90(owner);
                assert_eq!(unknown44_read_i32(&mut state, 12), expected);
            }
            // 9 + 1 = 10 -> clamped to 9.
            leaf::Fn00418A90(owner);
            assert_eq!(unknown44_read_i32(&mut state, 12), 9);
        }
    }

    #[test]
    fn game_cleanup_owner40af00_unregisters_and_clears_global() {
        let _guard = lock();
        unsafe {
            let previousChain = g_Chain;
            let previousOwner = g_GameOwner4776FC;
            let chain = Box::into_raw(Box::new(Chain::new()));
            g_Chain = chain;

            let updateElem = Chain::AllocElem(None);
            (*chain).AddToCalcChain(updateElem, 1);
            let drawElem = Chain::AllocElem(None);
            (*chain).AddToDrawChain(drawElem, 2);

            let mut owner = GameChainOwnerView {
                unknown00: [0; 8],
                updateChain: updateElem as *mut GameChainElementView,
                drawChain: drawElem as *mut GameChainElementView,
            };
            g_GameOwner4776FC = &mut owner as *mut GameChainOwnerView;
            GameCleanupOwner40AF00(&mut owner as *mut GameChainOwnerView);
            assert!(g_GameOwner4776FC.is_null());
            assert!((*(*chain).CalcList()).next.is_null());
            assert!((*(*chain).DrawList()).next.is_null());
            assert_eq!(
                g_MainSupervisorView.criticalSectionLockCounts[0],
                0
            );

            drop(Box::from_raw(chain));
            g_Chain = previousChain;
            g_GameOwner4776FC = previousOwner;
        }
    }

    #[test]
    fn game_manager_update_pending_init_returns_with_flag80() {
        let _guard = lock();
        unsafe {
            let previousMenu = g_GameMenu;
            g_GameMenu = null_mut();
            let mut manager = GameManager::new();
            manager.m_Flags = 4;
            manager.stageTimer.current = 5;
            let result = GameManager::OnUpdate(&mut manager as *mut GameManager);
            assert_eq!(result, 1);
            assert_eq!(manager.m_Flags & 0x80, 0x80);
            g_GameMenu = previousMenu;
        }
    }
}
