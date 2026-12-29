// Port of Player.hpp + Player.cpp (plus the small Player-owned declarations
// that Player.cpp defines locally).
//
// Consolidation notes (for the parent batch):
//   - `BulletManager.rs` currently owns placeholder `Player`, `PlayerFloat3`
//     and the global `g_Player`.  This module defines the full `Player` /
//     `PlayerFloat3` from Player.hpp.  To avoid a duplicate static, `g_Player`
//     is NOT redefined here: reads/writes go through `crate::BulletManager::g_Player`
//     with an explicit `*mut Player` cast (`GetPlayer` / `SetPlayer` helpers).
//     The two `Player` layouts share the same prefix (drawPosition at +0x3C0),
//     so the pointer cast is layout-compatible on the native 32-bit target.
//   - `GameScoreStateView::DecayFaith` / `AddRank` live in ItemManager.cpp in
//     the original.  Until ItemManager.rs lands they are provided as local
//     helpers `player_score_decay_faith` / `player_score_add_rank`.
//   - `ScriptViewerBombOwnerView` / `g_ScriptViewerBomb` are declared in
//     ScriptViewerOwners.hpp; they are defined locally here because the body of
//     `StartPowerTransition` lives in Player.cpp.  Consolidate when
//     ScriptViewerOwners.rs is ported.
//   - `EnemyMotionView::AdvanceMotion` and `EnemyRuntimeVectorView::FromAngleMagnitude`
//     are implemented in Enemy.cpp (not ported yet); local helpers mirror them.
//   - `ResultMenuPendingThree` / `ResultMenuOpenGameOver`, `ReleaseAnm`,
//     `EnemyEffectWaitManager::ApplyPatternCancel` are local todo!() stubs.
//   - Globals declared `extern` by Player.cpp and owned by ProductData
//     (`crate::GameScoreState::g_GameScoreState.power`, `g_PlayerInputBits`, `g_PlayerDrawGate*`,
//     `g_PlayerUpdateGate*`, callback tables, playfield bounds, ...) are
//     defined here as placeholder statics; see the list at the bottom of this
//     header block.

use core::ffi::c_void;
use core::mem::{size_of, MaybeUninit};
use core::ops::{Add, AddAssign, Div, Mul, Sub, SubAssign};
use core::ptr::{addr_of, addr_of_mut, null_mut, write_bytes};

use crate::AnmLoadedStartScript::StartAnmLoadedScript;
use crate::AnmManager::{
    g_AnmGameSpeed, g_AnmRenderManagerView, AnmFloat3View, AnmLoadedView, AnmRenderManagerView,
    AnmVmTimerView, AnmVmView, PlayerMarkManagedVmPendingWithManager,
};
use crate::AnmVmId::AnmVmIdView;
use crate::AnmVmStartScript::AnmVmStartScript;
use crate::BulletManager::{g_ItemManager, g_Player as g_Player_placeholder};
use crate::Chain::{g_Chain, Chain, ChainElem};
use crate::Enemy::{EnemyFullObjectView, EnemyMotionView, EnemyRuntimeVectorView};
use crate::EnemyCancel::{EnemyApplyBulletClear, EnemyCancelBulletRecord, EnemyCancelManagerView};
use crate::EnemyGameState::g_EnemyGameState;
use crate::EnemyMotion::EnemyWrapAngle;
use crate::EnemyPrimaryResources::g_EnemyPrimaryResourceOwner;
use crate::EnemySoundQueue::EnemySoundQueueView;
use crate::FileSystem;
use crate::GameErrorContext::g_GameErrorContext;
use crate::GameManager::g_GameManager;
use crate::GameScoreState::{g_GameScoreState, g_PlayerTimerScale, GameScoreStateView};
use crate::Gui::{
    g_EnemyLaserManager, g_GameOwner477830, g_GuiView,
    EnemyEffectWaitManager, EnemyEffectWaitNode, GuiSetLivesDisplayCount,
    GuiSetLivesDisplayCountMember,
};
use crate::GuiDraw::{AnmFloatRectView, DrawColoredRectangle};
use crate::Hint::g_GameOwner477814;
use crate::Main::{g_MainSoundOwner, g_MainSupervisorView};
use crate::Platform::{CRITICAL_SECTION, EnterCriticalSection, LeaveCriticalSection};
use crate::ReplayManager::ReplayStageRuntimePair;
use crate::VmIdInterrupt::EnemyMarkPendingInterrupt;

// ---------------------------------------------------------------------------
// Player.hpp types
// ---------------------------------------------------------------------------

#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PlayerPositionPair {
    pub x: i32,
    pub y: i32,
}

impl PlayerPositionPair {
    pub const fn new(x: i32, y: i32) -> Self {
        Self { x, y }
    }

    // PlayerPositionPair &operator=(const ReplayStageRuntimePair &recorded)
    // (body lives in ReplayManager.cpp).
    pub fn assign_replay_stage_runtime_pair(
        &mut self,
        recorded: &ReplayStageRuntimePair,
    ) {
        self.x = recorded.first as i32;
        self.y = recorded.second as i32;
    }

    pub fn from_replay_stage_runtime_pair(recorded: &ReplayStageRuntimePair) -> Self {
        let mut pair = Self { x: 0, y: 0 };
        pair.assign_replay_stage_runtime_pair(recorded);
        pair
    }
}

impl Add for PlayerPositionPair {
    type Output = Self;
    fn add(self, other: Self) -> Self {
        Self {
            x: self.x.wrapping_add(other.x),
            y: self.y.wrapping_add(other.y),
        }
    }
}

impl Sub for PlayerPositionPair {
    type Output = Self;
    fn sub(self, other: Self) -> Self {
        Self {
            x: (self.x as u32).wrapping_sub(other.x as u32) as i32,
            y: (self.y as u32).wrapping_sub(other.y as u32) as i32,
        }
    }
}

impl Mul<i32> for PlayerPositionPair {
    type Output = Self;
    fn mul(self, scale: i32) -> Self {
        Self {
            x: (self.x as u32).wrapping_mul(scale as u32) as i32,
            y: (self.y as u32).wrapping_mul(scale as u32) as i32,
        }
    }
}

impl Div<i32> for PlayerPositionPair {
    type Output = Self;
    fn div(self, divisor: i32) -> Self {
        Self {
            x: self.x / divisor,
            y: self.y / divisor,
        }
    }
}

impl AddAssign for PlayerPositionPair {
    fn add_assign(&mut self, other: Self) {
        self.x = (self.x as u32).wrapping_add(other.x as u32) as i32;
        self.y = (self.y as u32).wrapping_add(other.y as u32) as i32;
    }
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PlayerFloat3 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

// Arithmetic results retain the aggregate storage view used by command unions.
// In Rust a type alias keeps the same storage and the original type name.
pub type PlayerFloat3Value = PlayerFloat3;

impl PlayerFloat3 {
    pub const fn new() -> Self {
        Self {
            x: 0.0,
            y: 0.0,
            z: 0.0,
        }
    }

    pub const fn from_xyz(x: f32, y: f32, z: f32) -> Self {
        Self { x, y, z }
    }

    // PlayerFloat3Value(float xValue, float yValue, float zValue)
    pub const fn new_value(x: f32, y: f32, z: f32) -> PlayerFloat3Value {
        PlayerFloat3Value { x, y, z }
    }

    // Player.cpp: PlayerFloat3::GetPlanarBounds
    pub fn GetPlanarBounds(
        &self,
        minimum: *mut PlayerFloat3,
        maximum: *mut PlayerFloat3,
        extent: *const f32,
    ) {
        unsafe {
            (*minimum).x = self.x - *extent * 0.5f32;
            (*minimum).y = self.y - *extent.add(1) * 0.5f32;
            (*maximum).x = self.x + *extent * 0.5f32;
            (*maximum).y = self.y + *extent.add(1) * 0.5f32;
        }
    }
}

impl Sub for PlayerFloat3 {
    type Output = PlayerFloat3Value;
    fn sub(self, other: Self) -> Self::Output {
        PlayerFloat3Value::new_value(self.x - other.x, self.y - other.y, self.z - other.z)
    }
}

impl Add for PlayerFloat3 {
    type Output = PlayerFloat3Value;
    fn add(self, other: Self) -> Self::Output {
        PlayerFloat3Value::new_value(self.x + other.x, self.y + other.y, self.z + other.z)
    }
}

impl Mul<f32> for PlayerFloat3 {
    type Output = PlayerFloat3Value;
    fn mul(self, scale: f32) -> Self::Output {
        PlayerFloat3Value::new_value(self.x * scale, self.y * scale, self.z * scale)
    }
}

impl SubAssign for PlayerFloat3 {
    fn sub_assign(&mut self, other: Self) {
        self.x -= other.x;
        self.y -= other.y;
        self.z -= other.z;
    }
}

// Maintained timer-shaped view recovered from repeated TH10 Player update
// storage (0x14 bytes on the native 32-bit target).
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct PlayerTimerView {
    pub previous: i32,
    pub current: i32,
    pub subframe: f32,
    pub scale: *mut f32,
    pub flags: u32,
}

impl PlayerTimerView {
    // PlayerTimerView() { flags &= ~1u; }
    // Fields are otherwise uninitialized in C++; zero them here.
    pub const fn new() -> Self {
        Self {
            previous: 0,
            current: 0,
            subframe: 0.0,
            scale: null_mut(),
            flags: 0,
        }
    }

    pub fn Add(&mut self, value: f32) {
        self.subframe += value;
        self.current = self.subframe as i32;
    }

    // Player.cpp: PlayerTimerView::Subtract
    pub fn Subtract(&mut self, value: f32) {
        self.previous = self.current;
        let scale = unsafe { *self.scale };
        if scale > 0.99f32 && scale < 1.01f32 {
            self.subframe -= value;
        } else {
            self.subframe -= value * scale;
        }
        self.current = self.subframe as i32;
    }

    pub fn Tick(&mut self) {
        self.previous = self.current;
        let scale = unsafe { *self.scale };
        if scale > 0.99f32 && scale < 1.01f32 {
            self.current = self.current.wrapping_add(1);
            self.subframe += 1.0f32;
        } else {
            self.subframe = scale + self.subframe;
            self.current = self.subframe as i32;
        }
    }

    pub fn HasChanged(&self) -> bool {
        self.current != self.previous
    }

    pub fn SetCurrent(&mut self, value: i32) {
        if (self.flags & 1u32) == 0 {
            self.current = 0;
            self.previous = -999999;
            self.subframe = 0.0f32;
            self.scale = unsafe { addr_of_mut!(g_AnmGameSpeed) };
            self.flags |= 1u32;
        }

        self.current = value;
        self.subframe = value as f32;
        self.previous = value.wrapping_sub(1);
    }

    // Player.cpp: PlayerTimerView::HasIntervalTick
    pub fn HasIntervalTick(&self, interval: i32) -> i32 {
        if self.current != self.previous && (self.current % interval) == 0 {
            1
        } else {
            0
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PlayerOptionState70 {
    pub unknown00: [u8; 0x10],
    pub flags: u32,
}

impl PlayerOptionState70 {
    // PlayerOptionState70() { flags &= ~1u; }
    pub fn new() -> Self {
        let mut state: Self = unsafe { MaybeUninit::zeroed().assume_init() };
        state.flags &= !1u32;
        state
    }
}

pub type PlayerOptionCallback = Option<unsafe extern "C" fn(option: *mut PlayerOptionRuntime) -> i32>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PlayerOptionRuntime {
    pub state: i32,
    pub unknown004: [u8; 0x30],
    pub replayPair0: PlayerPositionPair,
    pub replayPair1: PlayerPositionPair,
    pub replayPair2: PlayerPositionPair,
    pub replayPair3: PlayerPositionPair,
    pub unknown054: [u8; 0x14],
    pub primaryVmId: u32,
    pub secondaryVmId: u32,
    pub state70: PlayerOptionState70,
    pub previousMode: i32,
    pub optionIndex: i32,
    pub resetFlag: i32,
    pub updateCallback: PlayerOptionCallback,
    pub drawCallback: PlayerOptionCallback,
}

impl PlayerOptionRuntime {
    // PlayerOptionRuntime() {}
    pub fn new() -> Self {
        unsafe { MaybeUninit::zeroed().assume_init() }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PlayerEffectMotionView {
    pub velocity: PlayerFloat3,
    pub angle: f32,
    pub angularStep: f32,
    pub timerStep: f32,
    pub timerStepDelta: f32,
    pub motionFlags: u32,
    pub timer: PlayerTimerView,
    pub damage: i32,
    pub hitAccumulator: i32,
    pub hitCap: i32,
    pub collisionInterval: i32,
    pub activeFlags: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PlayerEffectRowView {
    pub radius: f32,
    pub radiusDelta: f32,
    pub angle: f32,
    pub angleDelta: f32,
    pub extentX: f32,
    pub extentY: f32,
    pub position: PlayerFloat3,
    pub motion: PlayerEffectMotionView,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PlayerOptionDataView {
    pub unknown000: u16,
    pub entryCount: u16,
    pub value04: f32,
    pub value08: f32,
    pub value0C: f32,
    pub axisSpeedMode0: f32,
    pub axisSpeedMode1: f32,
    pub diagonalSpeedMode0: f32,
    pub diagonalSpeedMode1: f32,
}

pub type PlayerShotUpdateCallback =
    Option<unsafe extern "C" fn(player: *mut Player, shot: *mut PlayerShotRuntimeView)>;
pub type PlayerShotCollisionCallback = Option<
    unsafe extern "C" fn(
        player: *mut Player,
        shot: *mut PlayerShotRuntimeView,
        targetPosition: *const PlayerFloat3,
    ) -> i32,
>;
pub type PlayerShotSpawnCallback = Option<
    unsafe extern "C" fn(player: *mut Player, shot: *mut PlayerShotRuntimeView, frame: i32),
>;

// Maintained 0x34-byte view of one loaded .sht shot descriptor.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PlayerShotDescriptorView {
    pub fireInterval: i8,
    pub fireFrame: i8,
    pub damage: i16,
    pub spawnOffsetX: f32,
    pub spawnOffsetY: f32,
    pub hitboxExtentX: f32,
    pub hitboxExtentY: f32,
    pub angle: f32,
    pub speed: f32,
    pub sourceIndex: i8,
    pub r#type: u8,
    pub animationScript: i16,
    pub hitAnimationScript: i16,
    pub soundId: i16,
    pub spawnCallback: *mut c_void,
    pub updateCallback: PlayerShotUpdateCallback,
    pub unknown2C: *mut c_void,
    pub collisionCallback: PlayerShotCollisionCallback,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PlayerShotMotionView {
    pub position: PlayerFloat3,
    pub velocity: PlayerFloat3,
    pub speedOrAngleStep: f32,
    pub angle: f32,
    pub polarMagnitude: f32,
    pub polarMagnitudeDelta: f32,
    pub flags: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PlayerShotRuntimeView {
    pub timer: PlayerTimerView,
    pub motion: PlayerShotMotionView,
    pub state: i32,
    pub primaryVmId: u32,
    pub secondaryVmId: u32,
    pub trackedEnemy: *mut EnemyFullObjectView,
    pub collidedThisFrame: i32,
    pub collisionVmTransitionPending: i32,
    pub descriptor: *const PlayerShotDescriptorView,
}

// ---------------------------------------------------------------------------
// Player.cpp local views (kept verbatim from the maintained source)
// ---------------------------------------------------------------------------

#[repr(C)]
pub struct PlayerVmListNode {
    pub value: *mut PlayerVm,
    pub next: *mut PlayerVmListNode,
    pub previous: *mut PlayerVmListNode,
}

#[repr(C)]
pub struct PlayerVmSpriteView {
    pub unknown000: [u8; 0x30],
    pub extent30: f32,
    pub extent34: f32,
}

#[repr(C)]
pub struct PlayerVm {
    pub id: u32,
    pub unknown004: [u8; 0x10],
    pub children: *mut PlayerVmListNode,
    pub childOwner: i32,
    pub unknown01C: [u8; 0x04],
    pub layer: i32,
    pub unknown024: [u8; 0x08],
    pub angle2C: f32,
    pub unknown030: [u8; 0x0c],
    pub scale3C: f32,
    pub scale40: f32,
    pub unknown044: [u8; 0x2c0],
    pub deleteState: u16,
    pub unknown306: [u8; 0x3a],
    pub position: PlayerFloat3,
    pub unknown34C: [u8; 0x10],
    pub flags: u32,
    pub unknown360: [u8; 0x34],
    pub sprite: *mut PlayerVmSpriteView,
}

// Partial view of the ANM manager used by the option-VM helpers.  The port
// walks the real AnmRenderManagerView list heads instead of reinterpreting the
// whole manager, but the type is kept for name/layout compatibility.
#[repr(C)]
pub struct PlayerVmManager {
    pub unknown000: [u8; 0x3ad08c],
    pub playerCache: *mut c_void,
    pub unknown3AD090: [u8; 0x380a44],
    pub primaryHead: *mut PlayerVmListNode,
    pub primaryTail: *mut PlayerVmListNode,
    pub secondaryHead: *mut PlayerVmListNode,
    pub secondaryTail: *mut PlayerVmListNode,
}

pub type PlayerChainCallback = Option<unsafe extern "C" fn(player: *mut Player) -> i32>;

#[repr(C)]
pub struct PlayerCallbackNodeView {
    pub priority: i32,
    pub flags: u32,
    pub callback: PlayerChainCallback,
    pub unknown00C: [u8; 0x14],
    pub owner: *mut Player,
}

#[repr(C)]
pub struct PlayerDrawGate54 {
    pub unknown000: [u8; 0x54],
    pub value54: i8,
}

#[repr(C)]
pub struct PlayerDrawGate10 {
    pub unknown000: [u8; 0x10],
    pub value10: i32,
    pub unknown014: [u8; 0x4c],
    pub value60: i32,
}

#[repr(C)]
pub struct PlayerDrawGate9EB8 {
    pub unknown000: [u8; 0x9eb8],
    pub value9EB8: i32,
}

#[repr(C)]
pub struct PlayerDrawGate4 {
    pub unknown000: [u8; 0x04],
    pub value4: i32,
}

#[repr(C)]
pub struct PlayerUpdateGate28 {
    pub unknown000: [u8; 0x14],
    pub timer: PlayerTimerView,
    pub value28: i32,
    pub vmId: AnmVmIdView,
    pub position: PlayerFloat3,
    pub radius: f32,
    pub value40: f32,
    pub mode: i32,
}

impl PlayerUpdateGate28 {
    // Player.cpp: PlayerUpdateGate28::GetDamageAtPosition (target 0x4059F0).
    pub unsafe fn GetDamageAtPosition(&mut self, targetPosition: *const PlayerFloat3) -> i32 {
        if self.value28 == 0 {
            return 0;
        }
        let mut damage = 0;
        let dy = (*targetPosition).y - self.position.y;
        let dx = (*targetPosition).x - self.position.x;
        let flags378C = if g_EnemyGameState.is_null() {
            0
        } else {
            (*g_EnemyGameState).flags378C
        };
        let gate10Ptr = PlayerDrawGate10Pointer();
        let gate10 = if gate10Ptr.is_null() {
            0
        } else {
            (*gate10Ptr).value10
        };
        if dx * dx + dy * dy < self.radius * self.radius {
            if self.mode == 0 && (flags378C & 1u32) != 0 {
                damage = 3;
            } else if (flags378C & 1u32) != 0 {
                damage = 38;
            } else if gate10 != 0 {
                damage = 38;
            } else {
                damage = 5;
            }
        } else if (flags378C & 1u32) != 0 {
            if self.mode == 1 {
                damage = if crate::GameScoreState::g_GameScoreState.history.statisticsGroupA != 0 { 23 } else { 26 };
            }
        } else if gate10 != 0 && self.mode == 0 {
            damage = if crate::GameScoreState::g_GameScoreState.history.statisticsGroupA == 0 { 20 } else { 16 };
        }
        damage
    }
}

#[repr(C)]
pub struct PlayerUpdateGate10 {
    pub unknown000: [u8; 0x10],
    pub value10: i32,
}

#[repr(C)]
pub struct PlayerHostileRowView {
    pub unknown000: [u8; 0x04],
    pub value4: i32,
    pub unknown008: [u8; 0x43e],
    pub state446: u16,
    pub unknown448: [u8; 0x3a8],
}

#[repr(C)]
pub struct PlayerHostileManagerView {
    pub unknown000: [u8; 0x60],
    pub rows: [PlayerHostileRowView; 2000],
}

#[repr(C)]
pub struct PlayerOptionPosition {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

#[repr(C)]
pub struct PlayerShotDataEntryBoundaryView {
    pub descriptors: *mut PlayerShotDescriptorView,
    pub unknown04: u32,
}

#[repr(C)]
pub struct PlayerShotBoundsView {
    pub x: f32,
    pub y: f32,
}

impl PlayerShotBoundsView {
    // Player.cpp: PlayerShotBoundsView::IsOutsidePlayfield (target 0x428D70).
    pub fn IsOutsidePlayfield(&mut self, extentX: f32, extentY: f32) -> i32 {
        let minX = g_PlayerShotPlayfieldMinimumX;
        let maxX = g_PlayerShotPlayfieldMaximumX;
        let minY = g_PlayerShotPlayfieldMinimumY;
        let maxY = g_PlayerShotPlayfieldMaximumY;
        if !(self.x + extentX <= minX)
            && !(self.x - extentX >= maxX)
            && !(self.y + extentY <= minY)
            && !(self.y - extentY >= maxY)
        {
            return 0;
        }
        1
    }
}

// Effect-update view overlaid on PlayerEffectRowView (see layout assertion in
// Player.cpp).
#[repr(C)]
pub struct PlayerEffectMovement {
    pub position: PlayerFloat3,
    pub velocity: EnemyRuntimeVectorView,
    pub speed: f32,
    pub angle: f32,
    pub radius: f32,
    pub radiusDelta: f32,
    pub flags: u8,
    pub reserved: [u8; 3],
}

impl PlayerEffectMovement {
    pub unsafe fn UpdateVelocity(&mut self) {
        if (self.flags & 1) == 0 {
            let angle = self.angle;
            let speed = self.speed;
            let v = &mut self.velocity as *mut EnemyRuntimeVectorView as *mut AnmFloat3View;
            (*v).FromAngleMagnitude(angle, speed);
            self.velocity.z = 0.0f32;
        } else {
            self.radius += self.radiusDelta;
            self.angle = EnemyWrapAngle(self.speed + self.angle);
        }
    }

    pub unsafe fn Advance(&mut self) {
        player_advance_enemy_motion(self as *mut PlayerEffectMovement as *mut EnemyMotionView);
    }
}

#[repr(C)]
pub struct PlayerUpdatingEffectRow {
    pub radius: f32,
    pub radiusDelta: f32,
    pub angle: f32,
    pub angleDelta: f32,
    pub extentX: f32,
    pub extentY: f32,
    pub movement: PlayerEffectMovement,
    pub lifetime: PlayerTimerView,
    pub damage: i32,
    pub hitAccumulator: i32,
    pub hitCap: i32,
    pub collisionInterval: i32,
    pub activeFlags: u32,
}

// Partial TH10 player layout (0x4478 bytes on the native 32-bit target).
#[repr(C)]
pub struct Player {
    pub unknown000: [u8; 0x08],
    pub updateCallbackNode: *mut PlayerCallbackNodeView,
    pub drawCallbackNode: *mut PlayerCallbackNodeView,
    pub resource: *mut c_void,
    pub drawVm: AnmVmView,
    pub drawPosition: PlayerFloat3,
    pub positionX: i32,
    pub positionY: i32,
    pub axisSpeedMode0: i32,
    pub axisSpeedMode1: i32,
    pub diagonalSpeedMode0: i32,
    pub diagonalSpeedMode1: i32,
    pub unknown3E4: [u8; 0x0c],
    pub movementDeltaX: i32,
    pub movementDeltaY: i32,
    pub unknown3F8: [u8; 0x0c],
    pub derivedMin0: PlayerFloat3,
    pub derivedMax0: PlayerFloat3,
    pub extent0: PlayerFloat3,
    pub extent1: PlayerFloat3,
    pub extent2: PlayerFloat3,
    pub savedDrawPosition: PlayerFloat3,
    pub previousHorizontalSpeed: i32,
    pub previousVerticalSpeed: i32,
    pub movementDirection: i32,
    pub runtimeState: i32,
    pub optionData: *mut PlayerOptionDataView,
    pub updateTimer0: PlayerTimerView,
    pub updateTimer1: PlayerTimerView,
    pub updateTimer2: PlayerTimerView,
    pub shots: [PlayerShotRuntimeView; 128],
    pub modeVmId: u32,
    pub options: [PlayerOptionRuntime; 4],
    pub optionCount: i32,
    pub trackedEnemy: *mut EnemyFullObjectView,
    pub trackedEnemyValid: u8,
    pub unknown3509: [u8; 0x03],
    pub effectRows: [PlayerEffectRowView; 33],
    pub shotSourceActive: [i32; 4],
    pub optionTransitionFrames: i32,
    pub highlightTimer: PlayerTimerView,
    pub unknown4320: [u8; 0x04],
    pub derivedVectors: [PlayerFloat3; 6],
    pub replayPositionHistory: [PlayerPositionPair; 33],
    pub optionMode: i32,
}

// C++: Player::DamageTargetView (four-byte output slot passed as ECX).
#[repr(C)]
pub struct DamageTargetView {
    pub value: i32,
}

// ---------------------------------------------------------------------------
// Player.cpp constants
// ---------------------------------------------------------------------------

pub const PLAYER_OPTION_ACTIVE: i32 = 2;
pub const PLAYER_VM_LAYER: u32 = 0x0f;
pub const PLAYER_VM_PENDING_FLAG: u32 = 0x04000000;
pub const PLAYER_VM_RUNTIME_FLAG: u32 = 0x40000000;
pub const PLAYER_OPTION_PRIMARY_SCRIPT_0: i32 = 0x11;
pub const PLAYER_OPTION_PRIMARY_SCRIPT_1: i32 = 0x12;
pub const PLAYER_OPTION_PRIMARY_SCRIPT_2: i32 = 0x13;
pub const PLAYER_OPTION_SECONDARY_SCRIPT_0: i32 = 0x14;
pub const PLAYER_OPTION_SECONDARY_SCRIPT_1: i32 = 0x15;
pub const PLAYER_OPTION_SECONDARY_SCRIPT_2: i32 = 0x16;
pub const PLAYER_DIRECTION_NONE: i32 = 0;
pub const PLAYER_DIRECTION_UP: i32 = 1;
pub const PLAYER_DIRECTION_DOWN: i32 = 2;
pub const PLAYER_DIRECTION_LEFT: i32 = 3;
pub const PLAYER_DIRECTION_RIGHT: i32 = 4;
pub const PLAYER_DIRECTION_UP_LEFT: i32 = 5;
pub const PLAYER_DIRECTION_UP_RIGHT: i32 = 6;
pub const PLAYER_DIRECTION_DOWN_LEFT: i32 = 7;
pub const PLAYER_DIRECTION_DOWN_RIGHT: i32 = 8;
pub const PLAYER_MODE_VM_LAYER: u32 = 9;
pub const PLAYER_MODE_VM_SCRIPT: i32 = 0x160;
pub const PLAYER_MAIN_VM_MOVE_LEFT: i32 = 1;
pub const PLAYER_MAIN_VM_STOP_LEFT: i32 = 2;
pub const PLAYER_MAIN_VM_MOVE_RIGHT: i32 = 3;
pub const PLAYER_MAIN_VM_STOP_RIGHT: i32 = 4;
pub const PLAYER_SHOT_INACTIVE: i32 = 0;
pub const PLAYER_SHOT_ACTIVE: i32 = 1;
pub const PLAYER_SHOT_HIT_TRANSITION: i32 = 2;
pub const PLAYER_SHOT_TYPE_3: u8 = 3;
pub const PLAYER_SHOT_POLAR_MOTION: u32 = 1;
pub const PLAYER_VM_SHOT_ANGLE_SOURCE: u32 = 0x08000000;
pub const PLAYER_VM_SHOT_ANGLE_DIRTY: u32 = 4;

// ---------------------------------------------------------------------------
// Globals owned by ProductData / other TUs (placeholder definitions)
// ---------------------------------------------------------------------------

// ProductData.asm alias helpers (the globals occupy shared pointer slots):
//   0x477810 g_PlayerDrawGate54  == g_GameManager
//   0x477704 g_PlayerDrawGate10  == g_EnemyManager
//   0x47770C g_PlayerDrawGate9EB8 == g_GuiView (value9EB8 is GuiView::message)
//   0x477830 g_PlayerDrawGate4   == g_GameOwner477830
//   0x4776EC g_PlayerUpdateGate28 == g_ScriptViewerBomb
//   0x477838 g_PlayerUpdateGate10 == g_ReplayManager
#[inline]
pub unsafe fn PlayerDrawGate54Pointer() -> *mut PlayerDrawGate54 {
    crate::GameManager::g_GameManager as *mut PlayerDrawGate54
}
#[inline]
pub unsafe fn PlayerDrawGate10Pointer() -> *mut PlayerDrawGate10 {
    crate::Gui::g_EnemyManager as *mut PlayerDrawGate10
}
#[inline]
pub unsafe fn PlayerDrawGate9EB8NonZero() -> bool {
    let gui = crate::Gui::g_GuiView;
    !gui.is_null() && !(*gui).message.is_null()
}
#[inline]
pub unsafe fn PlayerDrawGate4Pointer() -> *mut PlayerDrawGate4 {
    crate::Gui::g_GameOwner477830 as *mut PlayerDrawGate4
}
#[inline]
pub unsafe fn PlayerUpdateGate28Pointer() -> *mut PlayerUpdateGate28 {
    g_ScriptViewerBomb as *mut PlayerUpdateGate28
}
#[inline]
pub unsafe fn PlayerUpdateGate10Pointer() -> *mut PlayerUpdateGate10 {
    crate::ReplayManager::g_ReplayManager as *mut PlayerUpdateGate10
}

pub static mut g_PlayerInputBits: u32 = 0;
pub static mut g_PlayerPeriodicCounter: i32 = 0;

pub static mut g_PlayerOptionPositionBase: [i32; 9] = [0, 0, 1, 3, 6, 10, 11, 13, 16];
pub static mut g_PlayerOptionCoordinateScale: f32 = 100.0; // ProductData.asm
pub static mut g_PlayerSharedOptionData: *mut PlayerOptionDataView = null_mut();
pub static mut g_PlayerShotDataFilenames: [&'static str; 6] = [
    "pl00a.sht", "pl00b.sht", "pl00c.sht", "pl01a.sht", "pl01b.sht", "pl01c.sht",
];
pub static mut g_PlayerOptionValue04ByCharacter: [f32; 2] = [2.0, 3.5];
pub static mut g_PlayerOptionValue08ByCharacter: [f32; 2] = [5.0, 7.0];
pub static mut g_PlayerOptionValue0CByCharacter: [f32; 2] = [40.0, 48.0];
pub static mut g_PlayerExtent2ByCharacter: [f32; 2] = [100.0, 118.0];

pub use crate::Gui::g_GameRuntimeFlags as g_PlayerLifecycleFlags;
pub static mut g_PlayerCallbackLockDepth: u8 = 0;
pub static mut g_PlayerCallbackCriticalSection: CRITICAL_SECTION = CRITICAL_SECTION::new();


// Unknown table lengths in ProductData; 128 entries cover every observed index.
pub static mut g_PlayerShotSpawnCallbacks: [*mut c_void; 128] = [null_mut(); 128];
pub static mut g_PlayerShotUpdateCallbacks: [PlayerShotUpdateCallback; 128] = [None; 128];
pub static mut g_PlayerShotUnknown2CCallbacks: [*mut c_void; 128] = [null_mut(); 128];
pub static mut g_PlayerShotCollisionCallbacks: [PlayerShotCollisionCallback; 128] = [None; 128];

// Playfield bounds (target 0x00428D70): 384x448 playfield at (-192, 0).
pub static g_PlayerShotPlayfieldMinimumX: f32 = -192.0;
pub static g_PlayerShotPlayfieldMaximumX: f32 = 192.0;
pub static g_PlayerShotPlayfieldMinimumY: f32 = 0.0;
pub static g_PlayerShotPlayfieldMaximumY: f32 = 448.0;

pub static g_PlayerTimerUnitStep470AFC: f32 = 1.0;

// Backing storage for the loaded .sht option data buffer (C++ free()d it in
// the Player destructor).
static mut g_PlayerOptionDataStorage: Option<Vec<u8>> = None;

// ScriptViewerOwners.hpp declarations (StartPowerTransition body is in
// Player.cpp).  Consolidate when ScriptViewerOwners.rs lands.
#[repr(C)]
pub struct ScriptViewerBombOwnerView {
    pub flags: u32,
    pub unknown004: u32,
    pub updateTask: *mut ChainElem,
    pub drawTask: *mut ChainElem,
    pub unknown010: u32,
    pub timer: AnmVmTimerView,
    pub mode28: i32,
    pub vmId2C: u32,
    pub position30: AnmFloat3View,
    pub collisionRadius: f32,
    pub value40: f32,
    pub damageMode: i32,
}

pub static mut g_ScriptViewerBomb: *mut c_void = null_mut();

// ResultMenu.hpp declarations used by Player.cpp (unported module).
pub use crate::ResultMenu::ResultMenuView;

// ---------------------------------------------------------------------------
// g_Player access (owned by BulletManager.rs until consolidation)
// ---------------------------------------------------------------------------

#[inline]
unsafe fn GetPlayer() -> *mut Player {
    g_Player_placeholder as *mut Player
}

#[inline]
unsafe fn SetPlayer(player: *mut Player) {
    g_Player_placeholder = player as *mut crate::BulletManager::Player;
}

// ---------------------------------------------------------------------------
// Local helpers / stubs for unported modules
// ---------------------------------------------------------------------------

// TODO(consolidate with ItemManager.cpp / GameScoreState.rs)
unsafe fn player_score_decay_faith(state: *mut GameScoreStateView, amount: i32) {
    let nextFaithBits = ((*state).faith as u32).wrapping_sub((amount / 10) as u32);
    (*state).faith = nextFaithBits as i32;
    if (*state).faith < 5000 {
        (*state).faith = 5000;
    }
}

// TODO(consolidate with ItemManager.cpp / GameScoreState.rs)
unsafe fn player_score_add_rank(state: *mut GameScoreStateView, amount: i32) {
    let nextRankBits = ((*state).rank as u32).wrapping_add(amount as u32);
    (*state).rank = nextRankBits as i32;
    if (*state).rank > 0x400 {
        (*state).rank = 0x400;
    } else if (*state).rank < -0x400 {
        (*state).rank = -0x400;
    }
}

// TODO(consolidate with Enemy.cpp: EnemyRuntimeVectorView::FromAngleMagnitude)
#[inline]
unsafe fn player_from_angle_magnitude(vector: *mut PlayerFloat3, angle: f32, magnitude: f32) {
    let v = vector as *mut AnmFloat3View;
    (*v).FromAngleMagnitude(angle, magnitude);
}

// TODO(consolidate with Enemy.cpp: EnemyMotionView::AdvanceMotion)
unsafe fn player_advance_enemy_motion(motion: *mut EnemyMotionView) {
    if ((*motion).flags & 1u32) == 0 {
        let positionX = (*motion).position.x;
        (*motion).position.x = (*motion).velocity.x + positionX;
        (*motion).position.y = (*motion).velocity.y + (*motion).position.y;
        (*motion).position.z = (*motion).velocity.z + (*motion).position.z;
        let x = (*motion).position.x;
        (*motion).position.x = ((x * 100.0f32) as f64).floor() as f32 * 0.01f32;
        let y = (*motion).position.y;
        (*motion).position.y = ((y * 100.0f32) as f64).floor() as f32 * 0.01f32;
    } else {
        let mut polar = EnemyRuntimeVectorView::new();
        let v = &mut polar as *mut EnemyRuntimeVectorView as *mut AnmFloat3View;
        (*v).FromAngleMagnitude((*motion).value1C, (*motion).value20);
        polar.z = 0.0f32;
        // EnemyMotionView uses the BulletManager::PlayerFloat3 placeholder;
        // copy components so both layouts stay decoupled until consolidation.
        (*motion).position.x = polar.x + (*motion).velocity.x;
        (*motion).position.y = polar.y + (*motion).velocity.y;
        (*motion).position.z = polar.z + (*motion).velocity.z;
        let x = (*motion).position.x;
        (*motion).position.x = ((x * 100.0f32) as f64).floor() as f32 * 0.01f32;
        let y = (*motion).position.y;
        (*motion).position.y = ((y * 100.0f32) as f64).floor() as f32 * 0.01f32;
    }
}

// AnmManager.cpp: AnmRenderManagerView::ReleaseAnm (owner: AnmManager.rs).
unsafe fn PlayerReleaseAnm(manager: *mut AnmRenderManagerView, index: i32) {
    if !manager.is_null() {
        (*manager).ReleaseAnm(index);
    }
}

// ResultMenu.cpp functions used by Player.cpp (real bodies in ResultMenu.rs /
// FrontEnd.rs).
pub use crate::FrontEnd::ResultMenuOpenGameOver;
pub use crate::ResultMenu::ResultMenuPendingThree;

// EnemyLaser.cpp: EnemyEffectWaitManager::ApplyPatternCancel (real body in
// EnemyLaserPatternCancel.rs).
pub unsafe fn PlayerEnemyEffectWaitApplyPatternCancel(
    manager: *mut EnemyEffectWaitManager,
    position: *const PlayerFloat3,
    radius: f32,
    mode: i32,
) -> u32 {
    if manager.is_null() {
        return 0;
    }
    (*manager).ApplyPatternCancel(position, radius, mode)
}

#[inline]
unsafe fn as_anm_timer(timer: *mut PlayerTimerView) -> *mut AnmVmTimerView {
    timer as *mut AnmVmTimerView
}

// ---------------------------------------------------------------------------
// Player.cpp functions
// ---------------------------------------------------------------------------

static mut DummyAnchor: u8 = 0;

pub unsafe fn PlayerAngleToPoint(player: *mut Player, point: *const PlayerFloat3) -> f32 {
    let dx = (*point).x - (*player).drawPosition.x;
    let dy = (*point).y - (*player).drawPosition.y;
    if dy == 0.0f32 && dx == 0.0f32 {
        return 1.5707964f32;
    }
    (dy as f64).atan2(dx as f64) as f32
}

// Player.cpp: Player::SpawnEffectRow (target 0x427B50)
impl Player {
    pub fn zeroed() -> Self {
        unsafe { MaybeUninit::<Player>::zeroed().assume_init() }
    }

    // Player::Player() { memset(this, 0, sizeof(*this)); g_Player = this; }
    pub unsafe fn construct_at(this: *mut Player) {
        write_bytes(this as *mut u8, 0, size_of::<Player>());
        SetPlayer(this);
    }

    pub fn new() -> Self {
        let mut player = Player::zeroed();
        unsafe {
            SetPlayer(&mut player as *mut Player);
        }
        player
    }

    // Player::~Player()
    pub unsafe fn destructor(this: *mut Player) {
        RemovePlayerCallbackNode((*this).updateCallbackNode);
        RemovePlayerCallbackNode((*this).drawCallbackNode);
        SetPlayer(null_mut());

        if (g_PlayerLifecycleFlags & 1u32) != 0 {
            if !g_AnmRenderManagerView.is_null() {
                (*g_AnmRenderManagerView)
                    .MarkLoadedVmsForDeletion((*this).resource as *mut AnmLoadedView);
            }
            g_PlayerSharedOptionData = (*this).optionData;
        } else {
            PlayerReleaseAnm(g_AnmRenderManagerView, 8);
            if !(*this).optionData.is_null() {
                g_PlayerOptionDataStorage = None;
                (*this).optionData = null_mut();
            }
            g_PlayerSharedOptionData = null_mut();
        }
    }

    pub fn AngleFromPosition(&self, position: *const PlayerFloat3) -> f32 {
        unsafe {
            let dx = self.drawPosition.x - (*position).x;
            let dy = self.drawPosition.y - (*position).y;
            if dy == 0.0f32 && dx == 0.0f32 {
                1.5707964f32
            } else {
                (dy as f64).atan2(dx as f64) as f32
            }
        }
    }

    // Player::CheckLaserContact lives in LaserLine.rs (implemented there as
    // the PlayerLaserContact trait method, matching LaserLine.cpp).

    pub unsafe fn SpawnEffectRow(
        &mut self,
        position: *const PlayerFloat3,
        radius: f32,
        radiusDelta: f32,
        frames: i32,
        damage: i32,
    ) -> *mut PlayerEffectRowView {
        let mut row = self.effectRows.as_mut_ptr();
        for _ in 0..32 {
            if ((*row).motion.activeFlags & 1u32) != 0 {
                row = row.add(1);
                continue;
            }

            write_bytes(row as *mut u8, 0, size_of::<PlayerEffectRowView>());
            (*row).motion.activeFlags |= 3u32;
            // Preserve the target's second clear before reading possibly
            // overlapping XYZ.
            let rowPosition = &mut (*row).position as *mut PlayerFloat3;
            write_bytes(rowPosition as *mut u8, 0, 0x2c);
            (*rowPosition).x = (*position).x;
            (*rowPosition).y = (*position).y;
            (*rowPosition).z = (*position).z;
            (*row).radius = radius;
            (*row).radiusDelta = radiusDelta;
            (*row).motion.timer.SetCurrent(frames);
            (*row).motion.damage = damage;
            (*row).motion.hitAccumulator = 0;
            (*row).motion.hitCap = 999999;
            (*row).motion.collisionInterval = 4;
            return row;
        }
        row
    }
}

// Player.cpp: PlayerSetShotVmInterrupt2 (target 0x40C480)
pub unsafe fn PlayerSetShotVmInterrupt2(vmId: *mut u32) {
    let manager = g_AnmRenderManagerView;
    if manager.is_null() {
        return;
    }
    let vm = (*manager).FindVm(AnmVmIdView::from_value(*vmId as i32));
    if vm.is_null() {
        return;
    }
    (*vm).pendingInterrupt = 2;
    if !(*vm).layerNode.previous.is_null() {
        return;
    }
    let mut node = (*vm).layerNode.next;
    while !node.is_null() {
        let child = (*node).owner as *mut AnmVmView;
        if !child.is_null() {
            (*child).pendingInterrupt = 2;
        }
        node = (*node).next;
    }
}

pub fn PlayerFloor(value: f32) -> f64 {
    (value as f64).floor()
}

// Player.cpp: PlayerOptionPosition / PlayerOptionState helpers
unsafe fn PlayerNativeHistoryWord(player: *const Player, index: u32) -> *const PlayerPositionPair {
    // Native cursor is the low 32-bit address word; in-bounds indices map
    // identically through ordinary pointer arithmetic on wasm32.
    (*player).replayPositionHistory.as_ptr().add(index as usize)
}

unsafe fn FindPlayerVm(id: u32) -> *mut PlayerVm {
    let manager = g_AnmRenderManagerView;
    if manager.is_null() {
        return null_mut();
    }
    (*manager).FindVm(AnmVmIdView::from_value(id as i32)) as *mut PlayerVm
}

// The shot update's inlined release resolves both VM lists, marks a live root
// and its children, then clears the ID even when its input was already zero.
unsafe fn ReleasePlayerShotVm(id: *mut AnmVmIdView) {
    let key = *id;
    let mut vm: *mut AnmVmView = null_mut();
    let manager = g_AnmRenderManagerView;
    if key.value != 0 && !manager.is_null() {
        let mut entry = (*manager).primaryVmListHead;
        while !entry.is_null() {
            let owner = (*entry).owner as *mut AnmVmView;
            if !owner.is_null() && (*owner).id == key.value {
                break;
            }
            entry = (*entry).next;
        }
        if entry.is_null() {
            entry = (*manager).secondaryVmListHead;
            while !entry.is_null() {
                let owner = (*entry).owner as *mut AnmVmView;
                if !owner.is_null() && (*owner).id == key.value {
                    break;
                }
                entry = (*entry).next;
            }
        }
        if !entry.is_null() {
            vm = (*entry).owner as *mut AnmVmView;
        }
    }
    if !vm.is_null() {
        (*vm).flags35C |= PLAYER_VM_PENDING_FLAG;
        if (*vm).layerNode.previous.is_null() {
            let mut node = (*vm).layerNode.next;
            while !node.is_null() {
                let child = (*node).owner as *mut AnmVmView;
                if !child.is_null() {
                    (*child).flags35C |= PLAYER_VM_PENDING_FLAG;
                }
                node = (*node).next;
            }
        }
    }
    (*id).value = 0;
}

unsafe fn MarkPlayerVmDeleteState(id: u32, state: u16) {
    let vm = FindPlayerVm(id);
    if vm.is_null() {
        return;
    }

    (*vm).deleteState = state;
    if (*vm).childOwner == 0 {
        let mut node = (*vm).children;
        while !node.is_null() {
            if !(*node).value.is_null() {
                (*(*node).value).deleteState = state;
            }
            node = (*node).next;
        }
    }
}

unsafe fn SetPlayerHitEffectPosition(
    position: *mut AnmFloat3View,
    drawPosition: *const PlayerFloat3,
) {
    (*position).x = (*drawPosition).x + 224.0f32;
    (*position).y = (*drawPosition).y + 16.0f32;
    (*position).z = (*drawPosition).z;
}

unsafe fn SpawnPlayerHitEffect(
    loaded: *mut AnmLoadedView,
    scriptIndex: i32,
    position: *const AnmFloat3View,
) {
    if loaded.is_null() || g_AnmRenderManagerView.is_null() {
        return;
    }
    let manager = g_AnmRenderManagerView;
    let vm = (*manager).AllocateVm();
    if vm.is_null() {
        return;
    }
    let flags = (*vm).flags35C;
    (*vm).renderLayer = 0;
    (*vm).flags35C = flags | 0x40000000u32;
    (*loaded).InitializeVm(vm, scriptIndex);
    let effect = (*manager).AddVmVariant0(vm);
    (*manager).SetVmPosition(effect, &*position);
}

// Player.cpp: PlayerHandleCollisionHit
pub unsafe fn PlayerHandleCollisionHit(player: *mut Player) {
    (*player).runtimeState = 4;
    let mut position = AnmFloat3View::new();
    SetPlayerHitEffectPosition(&mut position as *mut AnmFloat3View, &(*player).drawPosition);

    {
        let loaded = if g_EnemyPrimaryResourceOwner.is_null() {
            null_mut()
        } else {
            (*(g_EnemyPrimaryResourceOwner as *mut crate::BulletManager::BulletManagerView))
                .bulletAnm
        };
        SpawnPlayerHitEffect(loaded, 0x162, &position);
    }
    // The resource owner is reread on every iteration in the target.
    for _ in 0..32 {
        let loaded = if g_EnemyPrimaryResourceOwner.is_null() {
            null_mut()
        } else {
            (*(g_EnemyPrimaryResourceOwner as *mut crate::BulletManager::BulletManagerView))
                .bulletAnm
        };
        SpawnPlayerHitEffect(loaded, 0x163, &position);
    }

    (*player).updateTimer1.SetCurrent(0);
    if !g_GameManager.is_null() && ((*g_GameManager).m_Flags & 0x200u32) == 0 {
        let sound = addr_of_mut!(g_MainSoundOwner) as *mut EnemySoundQueueView;
        (*sound).QueueSoundSample(4, 0);
    }
    (*player).highlightTimer.SetCurrent(6);
    StartAnmLoadedScript(
        (*player).resource as *mut AnmLoadedView,
        &mut (*player).drawVm as *mut AnmVmView,
        0,
    );

    if !g_EnemyGameState.is_null() {
        (*g_EnemyGameState).InvalidateSpellBonus();
    }
}

// Player.cpp: PlayerTransitionToState2 (target 0x4269D0)
pub unsafe fn PlayerTransitionToState2(player: *mut Player) {
    let faithLoss = ((g_GameScoreState.faith - 5000) / 3) * 10;
    let lives = crate::GameScoreState::g_GameScoreState.history.selection.unknown030 - 1;
    crate::GameScoreState::g_GameScoreState.history.selection.unknown030 = lives;
    player_score_decay_faith(addr_of_mut!(g_GameScoreState), faithLoss);
    if lives >= 0 && !g_GuiView.is_null() {
        GuiSetLivesDisplayCount(g_GuiView, lives);
    }

    (*player).runtimeState = 2;
    (*player).updateTimer1.SetCurrent(0);
    (*player).highlightTimer.SetCurrent(180);
    StartAnmLoadedScript(
        (*player).resource as *mut AnmLoadedView,
        &mut (*player).drawVm as *mut AnmVmView,
        0,
    );
    for i in 0..4 {
        (*player).options[i].state = 0;
        MarkPlayerVmDeleteState((*player).options[i].primaryVmId, 1);
        MarkPlayerVmDeleteState((*player).options[i].secondaryVmId, 1);
    }
    (*player).optionCount = 0;
    let updateGate10 = PlayerUpdateGate10Pointer();
    let gate10Value = if updateGate10.is_null() {
        0
    } else {
        (*updateGate10).value10
    };
    if gate10Value != 1 && !g_GameOwner477814.is_null() {
        (*g_GameOwner477814).AddCaution(
            b"Caution!\0".as_ptr(),
            &(*player).drawPosition as *const PlayerFloat3
                as *const crate::BulletManager::PlayerFloat3,
        );
    }

    if !g_EnemyGameState.is_null() {
        (*g_EnemyGameState).InvalidateSpellBonus();
    }
    player_score_add_rank(addr_of_mut!(g_GameScoreState), -0x400);
}

// Player.cpp: PlayerOptionTrailCallback / PlayerOptionTrailCallbackBody
pub unsafe extern "C" fn PlayerOptionTrailCallback(option: *mut PlayerOptionRuntime) -> i32 {
    PlayerOptionTrailCallbackBody(option);
    0
}

pub unsafe fn PlayerOptionTrailCallbackBody(option: *mut PlayerOptionRuntime) {
    let player = GetPlayer();
    let optionMode = (*player).optionMode;
    let optionIndex = (*option).optionIndex as u32;

    let currentSample = PlayerNativeHistoryWord(player, optionIndex.wrapping_add(1) << 3);
    let initialX = (*currentSample).x;
    let initialY = (*currentSample).y;
    (*option).replayPair0.x = initialX;
    (*option).replayPair0.y = initialY;
    if optionMode == 0 {
        let x = initialX;
        let y = initialY;
        let positionX = (*player).positionX;
        let positionY = (*player).positionY;
        (*option).replayPair2.x = (x as u32).wrapping_sub(positionX as u32) as i32;
        (*option).replayPair2.y = (y as u32).wrapping_sub(positionY as u32) as i32;
    } else {
        let nextX = ((*player).positionX as u32)
            .wrapping_add((*option).replayPair2.x as u32) as i32;
        let nextY = ((*player).positionY as u32)
            .wrapping_add((*option).replayPair2.y as u32) as i32;
        let destination = PlayerNativeHistoryWord(player, optionIndex.wrapping_add(1) << 3)
            as *mut PlayerPositionPair;
        (*destination).x = nextX;
        (*destination).y = nextY;

        let mut fraction: f32 = 0.125f32;
        let start = (optionIndex << 3).wrapping_add(1);
        let end = (optionIndex << 3).wrapping_add(7);
        let mut i = start;
        while i <= end {
            let sample = PlayerNativeHistoryWord(player, i) as *mut PlayerPositionPair;
            let prev = PlayerNativeHistoryWord(player, optionIndex << 3);
            let next = PlayerNativeHistoryWord(player, optionIndex.wrapping_add(1) << 3);
            let dx = ((*next).x as u32).wrapping_sub((*prev).x as u32) as i32;
            let dy = ((*next).y as u32).wrapping_sub((*prev).y as u32) as i32;
            (*sample).x = (dx as f32 * fraction + (*prev).x as f32) as i32;
            (*sample).y = (dy as f32 * fraction + (*prev).y as f32) as i32;
            fraction += 0.125f32;
            i = i.wrapping_add(1);
        }
    }

    let sumX = ((*player).positionX as u32).wrapping_add((*option).replayPair2.x as u32) as i32;
    let sumY = ((*player).positionY as u32).wrapping_add((*option).replayPair2.y as u32) as i32;
    (*option).replayPair0.x = sumX;
    (*option).replayPair0.y = sumY;
    (*option).previousMode = optionMode;
}

// Player.cpp: PlayerOptionSpecialCallback / PlayerOptionSpecialCallbackBody
pub unsafe extern "C" fn PlayerOptionSpecialCallback(option: *mut PlayerOptionRuntime) -> i32 {
    PlayerOptionSpecialCallbackBody(option);
    0
}

pub unsafe fn PlayerOptionSpecialCallbackBody(option: *mut PlayerOptionRuntime) {
    let player = GetPlayer();
    let optionMode = (*player).optionMode;

    if optionMode == 0 {
        if (*option).previousMode != 0 {
            AnmVmIdView::from_value((*option).primaryVmId as i32).SetInterrupt(6);
        }
        (*option).replayPair3.x = (*option).replayPair1.x;
        (*option).replayPair3.y = (*option).replayPair1.y;
    } else {
        if (*option).previousMode == 0 {
            AnmVmIdView::from_value((*option).primaryVmId as i32).SetInterrupt(3);
        }
        (*option).replayPair0.x = (*option).replayPair3.x;
        (*option).replayPair0.y = (*option).replayPair3.y;
    }

    (*option).previousMode = optionMode;
}

// Player.cpp: PlayerResetRuntimeState
pub unsafe fn PlayerResetRuntimeState(player: *mut Player) {
    (*player).runtimeState = 1;

    if ((*player).updateTimer0.flags & 1u32) == 0 {
        (*player).updateTimer0.current = 0;
        (*player).updateTimer0.previous = 0xfff0bdc1u32 as i32;
        (*player).updateTimer0.subframe = 0.0;
        (*player).updateTimer0.scale = addr_of_mut!(g_PlayerTimerScale);
        (*player).updateTimer0.flags |= 1u32;
    }
    (*player).updateTimer0.current = -1;
    (*player).updateTimer0.subframe = -1.0;
    (*player).updateTimer0.previous = -2;

    if ((*player).updateTimer1.flags & 1u32) == 0 {
        (*player).updateTimer1.current = 0;
        (*player).updateTimer1.previous = 0xfff0bdc1u32 as i32;
        (*player).updateTimer1.subframe = 0.0;
        (*player).updateTimer1.scale = addr_of_mut!(g_PlayerTimerScale);
        (*player).updateTimer1.flags |= 1u32;
    }
    (*player).updateTimer1.current = 0;
    (*player).updateTimer1.subframe = 0.0;
    (*player).updateTimer1.previous = -1;

    if ((*player).updateTimer2.flags & 1u32) == 0 {
        (*player).updateTimer2.current = 0;
        (*player).updateTimer2.previous = 0xfff0bdc1u32 as i32;
        (*player).updateTimer2.subframe = 0.0;
        (*player).updateTimer2.scale = addr_of_mut!(g_PlayerTimerScale);
        (*player).updateTimer2.flags |= 1u32;
    }
    let manager = g_AnmRenderManagerView;
    (*player).updateTimer2.current = 0;
    (*player).updateTimer2.subframe = 0.0;
    (*player).updateTimer2.previous = -1;

    let modeVmId = (*player).modeVmId;
    PlayerMarkManagedVmPendingWithManager(manager, modeVmId);
    (*player).modeVmId = 0;
    (*player).modeVmId = 0;
    if !g_GuiView.is_null() {
        GuiSetLivesDisplayCountMember(g_GuiView, crate::GameScoreState::g_GameScoreState.history.selection.unknown030);
    }
}

unsafe fn RemovePlayerCallbackNode(node: *mut PlayerCallbackNodeView) {
    if node.is_null() {
        return;
    }

    EnterCriticalSection(&mut g_PlayerCallbackCriticalSection);
    g_PlayerCallbackLockDepth = g_PlayerCallbackLockDepth.wrapping_add(1);
    let chain = g_Chain;
    if !chain.is_null() {
        (*chain).UnregisterElem(node as *mut ChainElem);
    }
    LeaveCriticalSection(&mut g_PlayerCallbackCriticalSection);
    g_PlayerCallbackLockDepth = g_PlayerCallbackLockDepth.wrapping_sub(1);
}

// Player.cpp: PlayerCreate
pub unsafe fn PlayerCreate() -> *mut Player {
    let boxed = Box::new(Player::zeroed());
    let player = Box::into_raw(boxed);
    Player::construct_at(player);
    if PlayerInitialize(player) != 0 {
        Player::destructor(player);
        drop(Box::from_raw(player));
        return null_mut();
    }
    player
}

// Player.cpp: PlayerLoadOptionData (target 0x426520)
pub unsafe fn PlayerLoadOptionData(player: *mut Player, filename: &str) -> i32 {
    let data = match FileSystem::OpenFile(filename, None, 0) {
        Some(data) => data,
        None => {
            (*player).optionData = null_mut();
            return -1;
        }
    };
    let mut data = data;
    let base = data.as_mut_ptr();
    g_PlayerOptionDataStorage = Some(data);
    (*player).optionData = base as *mut PlayerOptionDataView;
    if (*player).optionData.is_null() {
        return -1;
    }

    let diagonalScale = (0.7853982f32).sin();
    let optionData = (*player).optionData;
    (*optionData).diagonalSpeedMode0 = diagonalScale * (*optionData).axisSpeedMode0;
    (*optionData).diagonalSpeedMode1 = diagonalScale * (*optionData).axisSpeedMode1;
    // The target repeats both writes, reloading the header pointer between them.
    (*optionData).diagonalSpeedMode0 = diagonalScale * (*optionData).axisSpeedMode0;
    (*optionData).diagonalSpeedMode1 = diagonalScale * (*optionData).axisSpeedMode1;
    let entryCount = (*optionData).entryCount as i32;
    for i in 0..entryCount {
        let entries =
            (optionData as *mut u8).add(0x110) as *mut PlayerShotDataEntryBoundaryView;
        let entry = entries.add(i as usize);
        let relocated = ((*entry).descriptors as usize)
            .wrapping_add(optionData as usize) as *mut PlayerShotDescriptorView;
        (*entry).descriptors = relocated;
        let mut descriptor = (*entry).descriptors;
        while (*descriptor).fireInterval >= 0 {
            let spawnIdx = *(addr_of!((*descriptor).spawnCallback) as *const u32) as usize;
            (*descriptor).spawnCallback = g_PlayerShotSpawnCallbacks[spawnIdx];
            let updateIdx =
                *(addr_of!((*descriptor).updateCallback) as *const u32) as usize;
            (*descriptor).updateCallback = g_PlayerShotUpdateCallbacks[updateIdx];
            let unknownIdx = *(addr_of!((*descriptor).unknown2C) as *const u32) as usize;
            (*descriptor).unknown2C = g_PlayerShotUnknown2CCallbacks[unknownIdx];
            let collisionIdx =
                *(addr_of!((*descriptor).collisionCallback) as *const u32) as usize;
            (*descriptor).collisionCallback = g_PlayerShotCollisionCallbacks[collisionIdx];
            descriptor = descriptor.add(1);
        }
    }
    0
}

unsafe fn PlayerShotDataFilename(character: i32, shotType: i32) -> &'static str {
    g_PlayerShotDataFilenames[(character * 3 + shotType) as usize]
}

unsafe fn AddPlayerPositionExtent(
    extent: &PlayerFloat3,
    position: &PlayerFloat3,
) -> PlayerFloat3 {
    PlayerFloat3 {
        x: extent.x + position.x,
        y: extent.y + position.y,
        z: extent.z + position.z,
    }
}

unsafe extern "C" fn player_shot_acquire_target_cb(
    player: *mut Player,
    shot: *mut PlayerShotRuntimeView,
    frame: i32,
) {
    let _ = crate::PlayerShotTracking::PlayerShotAcquireTarget(player, shot, frame);
}

unsafe extern "C" fn player_shot_track_enemy_cb(
    player: *mut Player,
    shot: *mut PlayerShotRuntimeView,
) {
    let _ = crate::PlayerShotTracking::PlayerShotTrackEnemy(player as *mut c_void, shot);
}

unsafe extern "C" fn player_shot_set_option_origin_cb(
    player: *mut Player,
    shot: *mut PlayerShotRuntimeView,
) {
    let _ = crate::PlayerShotTracking::PlayerShotSetOptionOrigin(player, shot);
}

// ProductData.asm: g_PlayerShotSpawnCallbacks / g_PlayerShotUpdateCallbacks
// hold relocated callback indices (0=null, 1=AcquireTarget/"TrackEnemy",
// 2=SetOptionOrigin).
unsafe fn InitPlayerShotCallbacks() {
    g_PlayerShotSpawnCallbacks[1] = player_shot_acquire_target_cb as usize as *mut c_void;
    g_PlayerShotUpdateCallbacks[1] = Some(player_shot_track_enemy_cb);
    g_PlayerShotUpdateCallbacks[2] = Some(player_shot_set_option_origin_cb);
}

// Player.cpp: PlayerInitialize (target 0x4247F0..0x424D8A)
pub unsafe fn PlayerInitialize(player: *mut Player) -> i32 {
    InitPlayerShotCallbacks();
    let character = g_GameScoreState.history.statisticsGroupA;
    let shotType = g_GameScoreState.history.statisticsGroupB;
    let animationFilename = if character == 0 { "pl00.anm" } else { "pl01.anm" };
    let manager = g_AnmRenderManagerView;
    if manager.is_null() {
        return -1;
    }
    (*player).resource = (*manager).PreloadAnm(8, animationFilename) as *mut c_void;
    if (*player).resource.is_null() {
        g_GameErrorContext.Log(
            "\u{81ea}\u{6a5f}\u{30c7}\u{30fc}\u{30bf}\u{304c}\u{898b}\u{3064}\u{304b}\u{308a}\u{307e}\u{305b}\u{3093}\u{3002}\u{30c7}\u{30fc}\u{30bf}\u{304c}\u{58ca}\u{308c}\u{3066}\u{3044}\u{307e}\u{3059}\r\n",
        );
        return -1;
    }

    if !g_PlayerSharedOptionData.is_null() {
        (*player).optionData = g_PlayerSharedOptionData;
        g_PlayerSharedOptionData = null_mut();
    } else if PlayerLoadOptionData(player, PlayerShotDataFilename(character, shotType)) != 0 {
        g_GameErrorContext.Log(
            "\u{81ea}\u{6a5f}\u{30c7}\u{30fc}\u{30bf}\u{304c}\u{898b}\u{3064}\u{304b}\u{308a}\u{307e}\u{305b}\u{3093}\u{3002}\u{30c7}\u{30fc}\u{30bf}\u{304c}\u{58ca}\u{308c}\u{3066}\u{3044}\u{307e}\u{3059}\r\n",
        );
        return -1;
    }

    let updateNode = Chain::AllocElem(Some(player_update_chain_adapter));
    (*updateNode).arg = player as *mut c_void;
    (*updateNode).flags &= !2u32;
    if !g_Chain.is_null() {
        (*g_Chain).AddToCalcChain(updateNode, 0x10);
    }
    (*player).updateCallbackNode = updateNode as *mut PlayerCallbackNodeView;

    let drawNode = Chain::AllocElem(Some(player_draw_chain_adapter));
    (*drawNode).flags &= !2u32;
    (*drawNode).arg = player as *mut c_void;
    if !g_Chain.is_null() {
        (*g_Chain).AddToDrawChain(drawNode, 0x16);
    }
    (*player).drawCallbackNode = drawNode as *mut PlayerCallbackNodeView;

    AnmVmStartScript(
        (*player).resource as *mut AnmLoadedView,
        &mut (*player).drawVm as *mut AnmVmView,
        0,
    );

    let data = (*player).optionData;
    (*player).drawPosition.x = 0.0;
    (*player).drawPosition.y = 400.0;
    (*player).positionX = 0;
    (*player).positionY = 40000;
    (*player).axisSpeedMode0 = ((*data).axisSpeedMode0 * 100.0) as i32;
    (*player).axisSpeedMode1 = ((*data).axisSpeedMode1 * 100.0) as i32;
    (*player).diagonalSpeedMode0 = ((*data).diagonalSpeedMode0 * 100.0) as i32;
    (*player).diagonalSpeedMode1 = ((*data).diagonalSpeedMode1 * 100.0) as i32;

    for i in 0..33 {
        (*player).replayPositionHistory[i] = PlayerPositionPair {
            x: (*player).positionX,
            y: (*player).positionY,
        };
    }

    if ((*player).updateTimer0.flags & 1u32) == 0 {
        (*player).updateTimer0.current = 0;
        (*player).updateTimer0.previous = 0xfff0bdc1u32 as i32;
        (*player).updateTimer0.subframe = 0.0;
        (*player).updateTimer0.scale = addr_of_mut!(g_PlayerTimerScale);
        (*player).updateTimer0.flags |= 1u32;
    }
    (*player).updateTimer0.subframe = -1.0;
    (*player).updateTimer0.previous = -2;
    (*player).updateTimer0.current = -1;

    let characterIndex = character as usize;
    (*data).value04 = g_PlayerOptionValue04ByCharacter[characterIndex];
    (*data).value0C = g_PlayerOptionValue0CByCharacter[characterIndex];
    (*data).value08 = g_PlayerOptionValue08ByCharacter[characterIndex];

    (*player).extent0.x = (*data).value04 * 0.5;
    (*player).extent0.y = (*player).extent0.x;
    (*player).extent0.z = 5.0;
    (*player).extent1.x = g_PlayerOptionValue0CByCharacter[characterIndex] * 0.5;
    (*player).extent1.y = (*player).extent1.x;
    (*player).extent1.z = 5.0;
    (*player).extent2.x = g_PlayerExtent2ByCharacter[characterIndex] * 0.5;
    (*player).extent2.y = (*player).extent2.x;
    (*player).extent2.z = 5.0;

    let positionValue = (*player).drawPosition;
    let extentValue0 = (*player).extent0;
    let extentValue1 = (*player).extent1;
    let extentValue2 = (*player).extent2;
    (*player).derivedMin0 = positionValue - extentValue0;
    (*player).derivedMax0 = AddPlayerPositionExtent(&extentValue0, &positionValue);
    (*player).derivedVectors[0] = positionValue - extentValue1;
    (*player).derivedVectors[1] = AddPlayerPositionExtent(&extentValue1, &positionValue);
    (*player).derivedVectors[2] = positionValue - extentValue2;
    (*player).derivedVectors[3] = AddPlayerPositionExtent(&extentValue2, &positionValue);
    (*player).derivedVectors[4] = positionValue - extentValue2;
    (*player).derivedVectors[5] = AddPlayerPositionExtent(&extentValue2, &positionValue);

    if ((*player).updateTimer1.flags & 1u32) == 0 {
        (*player).updateTimer1.current = 0;
        (*player).updateTimer1.previous = 0xfff0bdc1u32 as i32;
        (*player).updateTimer1.subframe = 0.0;
        (*player).updateTimer1.scale = addr_of_mut!(g_PlayerTimerScale);
        (*player).updateTimer1.flags |= 1u32;
    }
    (*player).updateTimer1.current = 0;
    (*player).updateTimer1.subframe = 0.0;
    (*player).updateTimer1.previous = -1;

    if ((*player).highlightTimer.flags & 1u32) == 0 {
        (*player).highlightTimer.current = 0;
        (*player).highlightTimer.previous = 0xfff0bdc1u32 as i32;
        (*player).highlightTimer.subframe = 0.0;
        (*player).highlightTimer.scale = addr_of_mut!(g_PlayerTimerScale);
        (*player).highlightTimer.flags |= 1u32;
    }
    (*player).highlightTimer.current = 120;
    (*player).highlightTimer.subframe = 120.0;
    (*player).highlightTimer.previous = 119;
    (*player).optionTransitionFrames = 30;

    RebuildPlayerOptions(player);
    0
}

unsafe fn StartPlayerLeanScript(player: *mut Player, script: i32) {
    StartAnmLoadedScript(
        (*player).resource as *mut AnmLoadedView,
        &mut (*player).drawVm as *mut AnmVmView,
        script,
    );
}

// Player.cpp: PlayerUpdateMovementAndOptions (target 0x4250B0)
pub unsafe fn PlayerUpdateMovementAndOptions(player: *mut Player) -> i32 {
    let heldInput = g_PlayerInputBits;
    let directionInput = (heldInput & 0xff) as u8;
    let mut horizontalSpeed: i32 = 0;
    let mut verticalSpeed: i32 = 0;
    let directionBits = directionInput;

    if (directionBits & 0x50) == 0x50 {
        (*player).movementDirection = PLAYER_DIRECTION_UP_LEFT;
    } else if (directionBits & 0x60) == 0x60 {
        (*player).movementDirection = PLAYER_DIRECTION_DOWN_LEFT;
    } else if (directionBits & 0x90) == 0x90 {
        (*player).movementDirection = PLAYER_DIRECTION_UP_RIGHT;
    } else if (directionBits & 0xa0) == 0xa0 {
        (*player).movementDirection = PLAYER_DIRECTION_DOWN_RIGHT;
    } else if (directionBits & 0x20) != 0 {
        (*player).movementDirection = PLAYER_DIRECTION_DOWN;
    } else if (directionBits & 0x10) != 0 {
        (*player).movementDirection = PLAYER_DIRECTION_UP;
    } else if (directionBits & 0x40) != 0 {
        (*player).movementDirection = PLAYER_DIRECTION_LEFT;
    } else if (directionBits & 0x80) != 0 {
        (*player).movementDirection = PLAYER_DIRECTION_RIGHT;
    } else {
        (*player).movementDirection = PLAYER_DIRECTION_NONE;
    }

    let gate10 = PlayerDrawGate10Pointer();
    if !gate10.is_null()
        && (*gate10).value60 != 0
        && (*player).updateTimer2.current >= 4
    {
        (*player).optionMode = ((heldInput >> 2) & 1) as i32;
        let character = crate::GameScoreState::g_GameScoreState.history.statisticsGroupA;
        let shotType = crate::GameScoreState::g_GameScoreState.history.statisticsGroupB;
        if character * 3 + shotType == 5 {
            if (directionInput & 4) != 0 {
                (*player).optionTransitionFrames = 0;
            } else if (*player).optionTransitionFrames < 30 {
                (*player).optionTransitionFrames += 1;
            }
        }
    } else {
        (*player).optionMode = 0;
        (*player).optionTransitionFrames = 30;
    }

    if (*player).optionMode != 0 {
        if (*player).modeVmId == 0 {
            let loaded = if g_EnemyPrimaryResourceOwner.is_null() {
                null_mut()
            } else {
                (*(g_EnemyPrimaryResourceOwner
                    as *mut crate::BulletManager::BulletManagerView))
                    .bulletAnm
            };
            let manager = g_AnmRenderManagerView;
            let vm = (*manager).AllocateVm();
            let flags = (*vm).flags35C;
            (*vm).renderLayer = PLAYER_MODE_VM_LAYER;
            (*vm).flags35C = flags | PLAYER_VM_RUNTIME_FLAG;
            (*loaded).InitializeVm(vm, PLAYER_MODE_VM_SCRIPT);
            let modeVmId = (*manager).AddVmVariant0(vm);
            (*player).modeVmId = modeVmId.value as u32;
        }

        match (*player).movementDirection {
            PLAYER_DIRECTION_RIGHT => horizontalSpeed = (*player).axisSpeedMode1,
            PLAYER_DIRECTION_LEFT => horizontalSpeed = -(*player).axisSpeedMode1,
            PLAYER_DIRECTION_UP => verticalSpeed = -(*player).axisSpeedMode1,
            PLAYER_DIRECTION_DOWN => verticalSpeed = (*player).axisSpeedMode1,
            PLAYER_DIRECTION_UP_LEFT => {
                horizontalSpeed = -(*player).diagonalSpeedMode1;
                verticalSpeed = horizontalSpeed;
            }
            PLAYER_DIRECTION_DOWN_LEFT => {
                verticalSpeed = (*player).diagonalSpeedMode1;
                horizontalSpeed = -verticalSpeed;
            }
            PLAYER_DIRECTION_UP_RIGHT => {
                horizontalSpeed = (*player).diagonalSpeedMode1;
                verticalSpeed = -horizontalSpeed;
            }
            PLAYER_DIRECTION_DOWN_RIGHT => {
                horizontalSpeed = (*player).diagonalSpeedMode1;
                verticalSpeed = horizontalSpeed;
            }
            _ => {}
        }
    } else {
        let manager = g_AnmRenderManagerView;
        let modeVmIdView = AnmVmIdView::from_value((*player).modeVmId as i32);
        if !manager.is_null() && !(*manager).FindVm(modeVmIdView).is_null() {
            (*manager).SetVmPendingInterrupt(modeVmIdView, 1);
        }
        (*player).modeVmId = 0;

        match (*player).movementDirection {
            PLAYER_DIRECTION_RIGHT => horizontalSpeed = (*player).axisSpeedMode0,
            PLAYER_DIRECTION_LEFT => horizontalSpeed = -(*player).axisSpeedMode0,
            PLAYER_DIRECTION_UP => verticalSpeed = -(*player).axisSpeedMode0,
            PLAYER_DIRECTION_DOWN => verticalSpeed = (*player).axisSpeedMode0,
            PLAYER_DIRECTION_UP_LEFT => {
                horizontalSpeed = -(*player).diagonalSpeedMode0;
                verticalSpeed = horizontalSpeed;
            }
            PLAYER_DIRECTION_DOWN_LEFT => {
                verticalSpeed = (*player).diagonalSpeedMode0;
                horizontalSpeed = -verticalSpeed;
            }
            PLAYER_DIRECTION_UP_RIGHT => {
                horizontalSpeed = (*player).diagonalSpeedMode0;
                verticalSpeed = -horizontalSpeed;
            }
            PLAYER_DIRECTION_DOWN_RIGHT => {
                horizontalSpeed = (*player).diagonalSpeedMode0;
                verticalSpeed = horizontalSpeed;
            }
            _ => {}
        }
    }

    if horizontalSpeed < 0 && (*player).previousHorizontalSpeed >= 0 {
        StartPlayerLeanScript(player, PLAYER_MAIN_VM_MOVE_LEFT);
    } else if horizontalSpeed == 0 && (*player).previousHorizontalSpeed < 0 {
        StartPlayerLeanScript(player, PLAYER_MAIN_VM_STOP_LEFT);
    }
    if horizontalSpeed > 0 && (*player).previousHorizontalSpeed <= 0 {
        StartPlayerLeanScript(player, PLAYER_MAIN_VM_MOVE_RIGHT);
    } else if horizontalSpeed == 0 && (*player).previousHorizontalSpeed > 0 {
        StartPlayerLeanScript(player, PLAYER_MAIN_VM_STOP_RIGHT);
    }

    (*player).previousHorizontalSpeed = horizontalSpeed;
    (*player).previousVerticalSpeed = verticalSpeed;
    (*player).movementDeltaX = (horizontalSpeed as f32 * g_PlayerTimerScale) as i32;
    (*player).movementDeltaY = (verticalSpeed as f32 * g_PlayerTimerScale) as i32;
    (*player).positionX = ((*player).positionX as u32)
        .wrapping_add((*player).movementDeltaX as u32) as i32;
    (*player).positionY = ((*player).positionY as u32)
        .wrapping_add((*player).movementDeltaY as u32) as i32;

    if (*player).positionX < -18400 {
        (*player).positionX = -18400;
    } else if (*player).positionX > 18400 {
        (*player).positionX = 18400;
    }
    if (*player).positionY < 3200 {
        (*player).positionY = 3200;
    } else if (*player).positionY > 43200 {
        (*player).positionY = 43200;
    }

    (*player).drawPosition.x = (*player).positionX as f32 * 0.01f32;
    (*player).drawPosition.y = (*player).positionY as f32 * 0.01f32;

    let manager = g_AnmRenderManagerView;
    let modeVmIdView = AnmVmIdView::from_value((*player).modeVmId as i32);
    if manager.is_null() || (*manager).FindVm(modeVmIdView).is_null() {
        (*player).modeVmId = 0;
    } else {
        let mut position = AnmFloat3View::new();
        position.x = (*player).drawPosition.x + 224.0;
        position.z = (*player).drawPosition.z;
        position.y = (*player).drawPosition.y + 16.0;
        (*manager).SetVmPosition(modeVmIdView, &position);
    }

    if (*player).optionMode == 0 && (verticalSpeed != 0 || horizontalSpeed != 0) {
        let mut historyIndex: i32 = 32;
        let limit = (((*player).optionCount as u32) << 3) as i32;
        while historyIndex > limit {
            *(*player)
                .replayPositionHistory
                .as_mut_ptr()
                .add(historyIndex as usize) =
                *PlayerNativeHistoryWord(player, ((*player).optionCount as u32).wrapping_mul(8));
            historyIndex -= 1;
        }
        while historyIndex > 0 {
            let previous = *(*player)
                .replayPositionHistory
                .as_ptr()
                .add((historyIndex - 1) as usize);
            *(*player)
                .replayPositionHistory
                .as_mut_ptr()
                .add(historyIndex as usize) = previous;
            historyIndex -= 1;
        }
    }
    (*player).replayPositionHistory[0] = PlayerPositionPair {
        x: (*player).positionX,
        y: (*player).positionY,
    };

    for i in 0..4 {
        let option = (*player).options.as_mut_ptr().add(i);
        if (*option).state == 0 {
            continue;
        }

        let offset = if (*player).optionMode != 0 {
            (*option).replayPair3
        } else {
            (*option).replayPair2
        };
        let origin = PlayerPositionPair {
            x: (*player).positionX,
            y: (*player).positionY,
        };
        (*option).replayPair0 = origin + offset;

        if let Some(callback) = (*option).updateCallback {
            callback(option);
        }

        let current = &mut (*option).replayPair1 as *mut PlayerPositionPair;
        let desired = (*option).replayPair0;
        if (*option).resetFlag == 0 {
            if (*player).optionTransitionFrames >= 30 {
                let step = (desired - *current) * (*player).optionTransitionFrames / 100;
                if step != PlayerPositionPair::new(0, 0) {
                    *current += step;
                } else {
                    *current = desired;
                }
            }
        } else {
            (*option).resetFlag = 0;
            *current = desired;
        }

        let mut optionPosition = AnmFloat3View::new();
        optionPosition.x = (*current).x as f32 * 0.01f32;
        optionPosition.y = (*current).y as f32 * 0.01f32;
        optionPosition.z = 0.0f32;
        let manager = g_AnmRenderManagerView;
        if !manager.is_null() {
            (*manager).SetVmWorldPosition(
                AnmVmIdView::from_value((*option).primaryVmId as i32),
                &optionPosition,
            );
            (*manager).SetVmWorldPosition(
                AnmVmIdView::from_value((*option).secondaryVmId as i32),
                &optionPosition,
            );
        }
    }

    0
}

unsafe fn LookupPlayerSpawnedShotVm(id: AnmVmIdView) -> *mut AnmVmView {
    if id.value == 0 {
        return null_mut();
    }
    let manager = g_AnmRenderManagerView;
    if manager.is_null() {
        return null_mut();
    }
    let mut node = (*manager).primaryVmListHead;
    while !node.is_null() {
        let vm = (*node).owner as *mut AnmVmView;
        if !vm.is_null() && (*vm).id == id.value {
            return vm;
        }
        node = (*node).next;
    }
    node = (*manager).secondaryVmListHead;
    while !node.is_null() {
        let vm = (*node).owner as *mut AnmVmView;
        if !vm.is_null() && (*vm).id == id.value {
            return vm;
        }
        node = (*node).next;
    }
    null_mut()
}

unsafe fn FindPlayerSpawnedShotVm(id: *mut AnmVmIdView) -> *mut AnmVmView {
    let vm = LookupPlayerSpawnedShotVm(*id);
    if vm.is_null() {
        (*id).value = 0;
    }
    vm
}

// Native addressing of the shotSourceActive word with unchecked wrap.
unsafe fn PlayerShotSourceActiveSlot(player: *mut Player, sourceIndex: i8) -> *mut i32 {
    let base = &mut (*player).shotSourceActive[0] as *mut i32;
    let offset = ((sourceIndex as i32) as u32)
        .wrapping_sub(1)
        .wrapping_mul(4);
    (base as usize).wrapping_add(offset as usize) as *mut i32
}

// Player.cpp: Player::SpawnShot (target 0x427E90..0x42815C)
impl Player {
    pub unsafe fn SpawnShot(
        &mut self,
        descriptor: *const PlayerShotDescriptorView,
        frame: i32,
    ) -> i32 {
        let player = self as *mut Player;
        if (*descriptor).r#type == PLAYER_SHOT_TYPE_3
            && *PlayerShotSourceActiveSlot(player, (*descriptor).sourceIndex) != 0
        {
            return 0;
        }
        for count in 0..128usize {
            let shot = (*player).shots.as_mut_ptr().add(count);
            if (*shot).state != PLAYER_SHOT_INACTIVE {
                continue;
            }

            (*shot).state = PLAYER_SHOT_ACTIVE;
            (*shot).descriptor = descriptor;
            (*shot).timer.SetCurrent(0);
            if (*descriptor).sourceIndex == 0 {
                (*shot).motion.position = (*player).drawPosition;
            } else {
                let source = &(*player).options[((*descriptor).sourceIndex as i32 - 1) as usize]
                    .replayPair1 as *const PlayerPositionPair;
                let point = PlayerFloat3::from_xyz(
                    (*source).x as f32 * 0.01f32,
                    (*source).y as f32 * 0.01f32,
                    0.0f32,
                );
                (*shot).motion.position = point;
            }
            if (*descriptor).r#type == PLAYER_SHOT_TYPE_3 {
                *PlayerShotSourceActiveSlot(player, (*descriptor).sourceIndex) = 1;
            }
            (*shot).motion.speedOrAngleStep = (*descriptor).speed;
            (*shot).motion.angle = EnemyWrapAngle((*descriptor).angle);
            let motion = &mut (*shot).motion as *mut PlayerShotMotionView;
            if ((*motion).flags & PLAYER_SHOT_POLAR_MOTION) == 0 {
                player_from_angle_magnitude(
                    &mut (*motion).velocity as *mut PlayerFloat3,
                    (*motion).angle,
                    (*motion).speedOrAngleStep,
                );
                (*motion).velocity.z = 0.0f32;
            } else {
                (*motion).polarMagnitude += (*motion).polarMagnitudeDelta;
                (*motion).angle = EnemyWrapAngle(
                    (*motion).speedOrAngleStep + (*motion).angle,
                );
            }
            (*shot).motion.position.x += (*descriptor).spawnOffsetX - (*shot).motion.velocity.x;
            (*shot).motion.position.y += (*descriptor).spawnOffsetY - (*shot).motion.velocity.y;

            // Impact script IDs are serialized native words.
            let scriptBits = ((*descriptor).animationScript as i32 as u32).wrapping_add(5);
            let script = scriptBits as i32;
            let loaded = (*player).resource as *mut AnmLoadedView;
            let manager = g_AnmRenderManagerView;
            let mut vm = (*manager).AllocateVm();
            (*vm).renderLayer = PLAYER_VM_LAYER;
            (*vm).flags35C |= PLAYER_VM_RUNTIME_FLAG;
            (*loaded).InitializeVm(vm, script);
            let id = (*manager).AddVmVariant0(vm);
            (*shot).primaryVmId = id.value as u32;
            vm = FindPlayerSpawnedShotVm(&mut (*shot).primaryVmId as *mut u32 as *mut AnmVmIdView);
            if !vm.is_null() && ((*vm).flags35C & PLAYER_VM_SHOT_ANGLE_SOURCE) != 0 {
                (*(vm as *mut PlayerVm)).angle2C = (*descriptor).angle;
                (*vm).flags35C |= PLAYER_VM_SHOT_ANGLE_DIRTY;
            }
            if (*descriptor).r#type == PLAYER_SHOT_TYPE_3 {
                let loaded = (*player).resource as *mut AnmLoadedView;
                let vm = (*manager).AllocateVm();
                (*vm).renderLayer = PLAYER_VM_LAYER;
                (*vm).flags35C |= PLAYER_VM_RUNTIME_FLAG;
                (*loaded).InitializeVm(vm, 16);
                let secondary = (*manager).AddVmVariant0(vm);
                (*shot).secondaryVmId = secondary.value as u32;
            } else {
                (*shot).secondaryVmId = 0;
            }
            if !(*descriptor).spawnCallback.is_null() {
                let callback: PlayerShotSpawnCallback =
                    core::mem::transmute((*descriptor).spawnCallback);
                if let Some(callback) = callback {
                    callback(player, shot, frame);
                }
            }
            if (*descriptor).soundId >= 0 {
                let sound = addr_of_mut!(g_MainSoundOwner) as *mut EnemySoundQueueView;
                (*sound).QueueSoundCue(
                    (*descriptor).soundId as i32,
                    (*shot).motion.position.x,
                );
            }
            return 0;
        }
        0
    }
}

// Player.cpp: PlayerEmitShotRows (target 0x428160)
pub unsafe fn PlayerEmitShotRows(player: *mut Player, frame: i32) -> i32 {
    let mut index = ((crate::GameScoreState::g_GameScoreState.power as u16) as i32) / 20;
    if index >= 5 {
        index = 4;
    }
    if (*player).optionMode != 0 {
        index += 5;
    }
    let entries = ((*player).optionData as *mut u8).add(0x110)
        as *mut PlayerShotDataEntryBoundaryView;
    let mut row = (*entries.add(index as usize)).descriptors;
    while (*row).fireInterval >= 0 {
        if frame % ((*row).fireInterval as i32) == (*row).fireFrame as i32 {
            (*player).SpawnShot(row, frame);
        }
        row = row.add(1);
    }
    0
}

// Player.cpp: PlayerUpdateInputAction (target 0x4281D0)
pub unsafe fn PlayerUpdateInputAction(player: *mut Player) -> i32 {
    if (*player).runtimeState == 1 {
        if (*player).updateTimer0.current < 0 {
            if (g_PlayerInputBits & 1u32) == 0 {
                return 0;
            }
            (*as_anm_timer(&mut (*player).updateTimer0)).SetCurrent(0);
        }
        if (*player).updateTimer0.HasChanged() {
            PlayerEmitShotRows(player, (*player).updateTimer0.current);
        }
        if (*player).updateTimer0.current >= 15 {
            if (g_PlayerInputBits & 1u32) != 0 {
                (*as_anm_timer(&mut (*player).updateTimer0)).Add(-15.0f32);
                return 0;
            }
            (*as_anm_timer(&mut (*player).updateTimer0)).SetCurrent(-1);
            return 0;
        }
        (*as_anm_timer(&mut (*player).updateTimer0)).Tick();
        return 0;
    }
    (*player).trackedEnemy = null_mut();
    (*player).trackedEnemyValid = 0;
    0
}

// Player.cpp: PlayerUpdateShots (target 0x428280..0x4285EB)
pub unsafe fn PlayerUpdateShots(player: *mut Player) -> i32 {
    for index in 0..128usize {
        let shot = (*player).shots.as_mut_ptr().add(index);
        if (*shot).state == PLAYER_SHOT_INACTIVE {
            continue;
        }

        let mut descriptor = (*shot).descriptor;
        if (*descriptor).r#type == PLAYER_SHOT_TYPE_3
            && (*shot).state == PLAYER_SHOT_ACTIVE
            && ((*player).updateTimer0.current < 0
                || ((*descriptor).sourceIndex as i32) - 1 >= (*player).optionCount)
        {
            EnemyMarkPendingInterrupt(&mut (*shot).primaryVmId as *mut u32 as *mut i32);
            EnemyMarkPendingInterrupt(&mut (*shot).secondaryVmId as *mut u32 as *mut i32);
            descriptor = (*shot).descriptor;
            (*shot).state = PLAYER_SHOT_HIT_TRANSITION;
            *PlayerShotSourceActiveSlot(player, (*descriptor).sourceIndex) = 0;
        }

        descriptor = (*shot).descriptor;
        if (*descriptor).r#type == PLAYER_SHOT_TYPE_3
            && (*shot).state == PLAYER_SHOT_ACTIVE
            && (PlayerDrawGate9EB8NonZero() || PlayerDrawGate10Pointer().is_null())
        {
            (*shot).state = PLAYER_SHOT_HIT_TRANSITION;
            EnemyMarkPendingInterrupt(&mut (*shot).primaryVmId as *mut u32 as *mut i32);
            EnemyMarkPendingInterrupt(&mut (*shot).secondaryVmId as *mut u32 as *mut i32);
            descriptor = (*shot).descriptor;
            *PlayerShotSourceActiveSlot(player, (*descriptor).sourceIndex) = 0;
        }

        descriptor = (*shot).descriptor;
        if (*descriptor).r#type == PLAYER_SHOT_TYPE_3
            && (*shot).collidedThisFrame == 0
            && (*shot).state == PLAYER_SHOT_ACTIVE
            && (*shot).collisionVmTransitionPending == 1
        {
            ResultMenuPendingThree(
                &mut (*shot).primaryVmId as *mut u32 as *mut AnmVmIdView,
            );
            (*shot).collisionVmTransitionPending = 0;
        }
        descriptor = (*shot).descriptor;
        (*shot).collidedThisFrame = 0;

        let updateCallback = (*descriptor).updateCallback;
        if let Some(callback) = updateCallback {
            callback(player, shot);
        }

        let branchMotion = &mut (*shot).motion as *mut PlayerShotMotionView;
        if ((*branchMotion).flags & PLAYER_SHOT_POLAR_MOTION) == 0 {
            player_from_angle_magnitude(
                &mut (*branchMotion).velocity as *mut PlayerFloat3,
                (*branchMotion).angle,
                (*branchMotion).speedOrAngleStep,
            );
            (*branchMotion).velocity.z = 0.0f32;
        } else {
            (*branchMotion).polarMagnitude += (*branchMotion).polarMagnitudeDelta;
            (*branchMotion).angle = EnemyWrapAngle(
                (*branchMotion).speedOrAngleStep + (*branchMotion).angle,
            );
        }

        let motion = &mut (*shot).motion as *mut PlayerShotMotionView;
        player_advance_enemy_motion(motion as *mut EnemyMotionView);

        let manager = g_AnmRenderManagerView;
        let primaryVm = (*manager).FindVm(AnmVmIdView::from_value(
            (*shot).primaryVmId as i32,
        )) as *mut PlayerVm;
        if primaryVm.is_null() {
            (*shot).state = PLAYER_SHOT_INACTIVE;
            ReleasePlayerShotVm(
                &mut (*shot).secondaryVmId as *mut u32 as *mut AnmVmIdView,
            );
            (*shot).primaryVmId = 0;
            (*shot).secondaryVmId = 0;
            continue;
        }

        descriptor = (*shot).descriptor;
        if (*descriptor).r#type != PLAYER_SHOT_TYPE_3 && (*shot).timer.current >= 10 {
            let sprite = (*primaryVm).sprite;
            let extentX = if sprite.is_null() {
                0.0
            } else {
                (*sprite).extent34 * (*primaryVm).scale3C
            };
            let extentY = if sprite.is_null() {
                0.0
            } else {
                (*sprite).extent30 * (*primaryVm).scale40
            };
            let bounds = &mut (*motion).position as *mut PlayerFloat3
                as *mut PlayerShotBoundsView;
            if (*bounds).IsOutsidePlayfield(extentX, extentY) != 0 {
                (*manager).MarkVmForDeletion(AnmVmIdView::from_value(
                    (*shot).primaryVmId as i32,
                ));
                (*shot).primaryVmId = 0;
                (*shot).state = PLAYER_SHOT_INACTIVE;
                continue;
            }
        }

        (*primaryVm).position.x = (*motion).position.x + 224.0f32;
        (*primaryVm).position.y = (*shot).motion.position.y + 16.0f32;
        (*primaryVm).position.z = (*shot).motion.position.z;

        if (*shot).secondaryVmId != 0 {
            let secondaryVm = (*manager).FindVm(AnmVmIdView::from_value(
                (*shot).secondaryVmId as i32,
            )) as *mut PlayerVm;
            if secondaryVm.is_null() {
                (*shot).secondaryVmId = 0;
            } else {
                (*secondaryVm).position.x = (*motion).position.x + 224.0f32;
                (*secondaryVm).position.y = (*shot).motion.position.y + 16.0f32;
                (*secondaryVm).position.z = (*shot).motion.position.z;
            }
        }

        if ((*primaryVm).flags & PLAYER_VM_SHOT_ANGLE_SOURCE) != 0 {
            (*primaryVm).angle2C = (*shot).motion.angle;
            (*primaryVm).flags |= PLAYER_VM_SHOT_ANGLE_DIRTY;
        }

        (*shot).timer.previous = (*shot).timer.current;
        let scale = *(*shot).timer.scale;
        if scale > 0.99f32 && scale < 1.01f32 {
            let nextFrameBits = ((*shot).timer.current as u32).wrapping_add(1);
            (*shot).timer.current = nextFrameBits as i32;
            (*shot).timer.subframe += 1.0f32;
        } else {
            (*shot).timer.subframe += scale;
            (*shot).timer.current = (*shot).timer.subframe as i32;
        }
    }

    0
}

// Player.cpp: Player::DamageTargetView::CalculateDamageToTarget
// (target 0x428630..0x428AC1)
impl DamageTargetView {
    pub unsafe fn CalculateDamageToTarget(
        this: *mut DamageTargetView,
        player: *mut Player,
        targetPosition: *const PlayerFloat3,
        targetSize: *const PlayerFloat3,
    ) -> i32 {
        let mut damage: i32 = 0;

        if (*player).updateTimer1.current == (*player).updateTimer1.previous {
            return 0;
        }

        let mut scratch = PlayerFloat3::new();
        let mut targetMin = PlayerFloat3::new();
        let mut targetMax = PlayerFloat3::new();
        (*targetPosition).GetPlanarBounds(
            &mut targetMin,
            &mut targetMax,
            &(*targetSize).x as *const f32,
        );

        if !this.is_null() {
            (*this).value = 0;
        }

        for index in 0..128usize {
            let shot = (*player).shots.as_mut_ptr().add(index);
            if (*shot).state == PLAYER_SHOT_INACTIVE
                || (*shot).state == PLAYER_SHOT_HIT_TRANSITION
            {
                continue;
            }

            let mut descriptor = (*shot).descriptor;
            let mut shotMin = PlayerFloat3::new();
            (*shot).motion.position.GetPlanarBounds(
                &mut shotMin,
                &mut scratch,
                &(*descriptor).hitboxExtentX as *const f32,
            );

            if shotMin.y > targetMax.y
                || shotMin.x > targetMax.x
                || scratch.y < targetMin.y
                || scratch.x < targetMin.x
            {
                continue;
            }

            if (*descriptor).r#type != PLAYER_SHOT_TYPE_3 && shotMin.y < 0.0f32 {
                continue;
            }
            if (*descriptor).r#type == PLAYER_SHOT_TYPE_3 && targetMax.y < 0.0f32 {
                continue;
            }

            if let Some(callback) = (*descriptor).collisionCallback {
                if callback(player, shot, targetPosition) != 0 {
                    continue;
                }
            }

            if (*shot).collisionVmTransitionPending == 0 {
                PlayerSetShotVmInterrupt2(&mut (*shot).primaryVmId as *mut u32);
                (*shot).collisionVmTransitionPending = 1;
            }
            descriptor = (*shot).descriptor;
            (*shot).collidedThisFrame = 1;
            let collisionType = (*descriptor).r#type;

            if collisionType != PLAYER_SHOT_TYPE_3 || (*shot).timer.HasIntervalTick(4) != 0 {
                let nextDamageBits = (damage as u32)
                    .wrapping_add((*descriptor).damage as i32 as u32);
                damage = nextDamageBits as i32;
            }

            if (*descriptor).r#type != PLAYER_SHOT_TYPE_3 {
                let vmId = &mut (*shot).primaryVmId as *mut u32 as *mut AnmVmIdView;
                let vm = (*vmId).GetVm();
                if !vm.is_null() {
                    let savedAngle = (*vm).rotation.z;
                    (*vmId).Release();

                    let loaded = (*player).resource as *mut AnmLoadedView;
                    let script = ((*(*shot).descriptor).hitAnimationScript as i32 as u32)
                        .wrapping_add(5) as i32;
                    (*shot).primaryVmId =
                        (*loaded).CreateVmVariant0(script, PLAYER_VM_LAYER).value as u32;
                    let hitVm = (*vmId).GetVm();
                    if !hitVm.is_null() {
                        (*hitVm).rotation.z = savedAngle;
                        (*hitVm).flags35C |= PLAYER_VM_SHOT_ANGLE_DIRTY;
                    }
                }

                (*shot).motion.position.z = 0.1f32;
                (*shot).state = PLAYER_SHOT_HIT_TRANSITION;
                (*shot).motion.speedOrAngleStep *= 0.125f32;
            }

            descriptor = (*shot).descriptor;
            if (*descriptor).r#type == 2 {
                (*player).SpawnEffectRow(
                    &mut (*shot).motion.position,
                    32.0f32,
                    1.3999999761581421f32,
                    13,
                    (*descriptor).damage as i32 / 3,
                );
            }
        }

        let gate28 = PlayerUpdateGate28Pointer();
        let gateDamage = if gate28.is_null() {
            0
        } else {
            (*gate28).GetDamageAtPosition(targetPosition)
        };
        damage = (damage as u32).wrapping_add(gateDamage as u32) as i32;

        for index in 0..32usize {
            let row = (*player).effectRows.as_mut_ptr().add(index);
            let motion = &mut (*row).motion as *mut PlayerEffectMotionView;
            if ((*motion).activeFlags & 1u32) == 0 {
                continue;
            }

            if (*motion).timer.current != (*motion).timer.previous
                && (*motion).timer.current % (*motion).collisionInterval == 0
            {
                continue;
            }

            if ((*motion).activeFlags & 2u32) == 0 {
                if (*row).angle == 0.0f32 {
                    let halfExtentX = (*row).extentX * 0.5f32;
                    if (*row).position.x - halfExtentX > targetMax.x
                        || (*row).position.x + halfExtentX < targetMin.x
                    {
                        continue;
                    }
                    let halfExtentY = (*row).extentY * 0.5f32;
                    if (*row).position.y - halfExtentY > targetMax.y
                        || (*row).position.y + halfExtentY < targetMin.y
                    {
                        continue;
                    }
                } else {
                    let dx = (*targetPosition).x - (*row).position.x;
                    let dy = (*targetPosition).y - (*row).position.y;
                    let sine = (-((*row).angle as f64)).sin() as f32;
                    let cosine = (-((*row).angle as f64)).cos() as f32;
                    scratch.x = cosine * dx - sine * dy;
                    scratch.y = sine * dx;
                    scratch.y += cosine * dy;
                    let rotatedTargetHalfX = (*targetSize).x * 0.5f32;
                    if (*row).extentX * -0.5f32 > rotatedTargetHalfX + scratch.x
                        || (*row).extentX * 0.5f32 < scratch.x - rotatedTargetHalfX
                    {
                        continue;
                    }
                    let rotatedTargetHalfY = (*targetSize).y * 0.5f32;
                    if (*row).extentY * -0.5f32 > rotatedTargetHalfY + scratch.y
                        || (*row).extentY * 0.5f32 < scratch.y - rotatedTargetHalfY
                    {
                        continue;
                    }
                }
            } else {
                let radius = (*row).radius;
                let dy = (*row).position.y - (*targetPosition).y;
                let dx = (*row).position.x - (*targetPosition).x;
                if radius * radius < dx * dx + dy * dy {
                    continue;
                }
            }

            let nextDamageBits =
                (damage as u32).wrapping_add((*motion).damage as u32);
            damage = nextDamageBits as i32;
            let nextHitBits = ((*motion).hitAccumulator as u32)
                .wrapping_add((*motion).damage as u32);
            (*motion).hitAccumulator = nextHitBits as i32;
            if (*motion).hitCap > (*motion).hitAccumulator {
                continue;
            }
            (*motion).damage = 0;
        }

        if damage != 0 {
            let nextScoreBits = (crate::GameScoreState::g_GameScoreState.score as u32)
                .wrapping_add(((damage / 10 + 10) / 10) as u32);
            crate::GameScoreState::g_GameScoreState.score = nextScoreBits as i32;
            if crate::GameScoreState::g_GameScoreState.score >= 1000000000 {
                crate::GameScoreState::g_GameScoreState.score = 999999999;
            }
        }

        damage
    }
}

unsafe fn SubtractPlayerTimerStep(timer: *mut PlayerTimerView, step: f32) {
    (*timer).previous = (*timer).current;
    let scale = *(*timer).scale;
    if scale > 0.99f32 && scale < 1.01f32 {
        (*timer).subframe -= step;
    } else {
        let mut scaledStep = scale as f64;
        scaledStep *= step as f64;
        (*timer).subframe -= scaledStep as f32;
    }
    (*timer).current = (*timer).subframe as i32;
}

unsafe fn SubtractPlayerBoundsVector(
    position: &PlayerFloat3,
    extent: &PlayerFloat3,
) -> PlayerFloat3 {
    PlayerFloat3::from_xyz(
        position.x - extent.x,
        position.y - extent.y,
        position.z - extent.z,
    )
}

unsafe fn PlayerUpdateTimerSpeed(timer: &PlayerTimerView) -> f32 {
    *timer.scale
}

unsafe fn TickPlayerUpdateTimer(timer: *mut PlayerTimerView) {
    (*timer).previous = (*timer).current;
    let scale = *(*timer).scale;
    if scale > 0.99f32 && PlayerUpdateTimerSpeed(&*timer) < 1.01f32 {
        (*timer).current = (*timer).current.wrapping_add(1);
        (*timer).subframe += 1.0f32;
    } else {
        (*timer).subframe += scale;
        (*timer).current = (*timer).subframe as i32;
    }
}

unsafe fn UpdatePlayerEffects(player: *mut Player) {
    let table = (*player).effectRows.as_mut_ptr() as *mut PlayerUpdatingEffectRow;
    for i in 0..32usize {
        let effect = table.add(i);
        if ((*effect).activeFlags & 1u32) != 0 {
            (*effect).movement.UpdateVelocity();
            (*effect).movement.Advance();
            (*effect).radius += (*effect).radiusDelta;
            (*effect).angle += (*effect).angleDelta;
            SubtractPlayerTimerStep(
                &mut (*effect).lifetime as *mut PlayerTimerView,
                g_PlayerTimerUnitStep470AFC,
            );
            if (*effect).lifetime.current <= 0 {
                (*effect).activeFlags &= !1u32;
            }
        }
    }
}

unsafe fn PlayerCancelHostileRows(checkValue4: bool) {
    if g_EnemyPrimaryResourceOwner.is_null() {
        return;
    }
    let manager = g_EnemyPrimaryResourceOwner as *mut PlayerHostileManagerView;
    let rows = &mut (*manager).rows as *mut [PlayerHostileRowView; 2000]
        as *mut PlayerHostileRowView;
    for i in 0..2000usize {
        let row = rows.add(i);
        if (*row).state446 != 0
            && (*row).state446 != 3
            && (!checkValue4 || (*row).value4 == 0)
        {
            EnemyCancelBulletRecord(row as *mut u8);
        }
    }
}

unsafe fn PlayerClearEffectWaitNodes() {
    if g_EnemyLaserManager.is_null() {
        return;
    }
    let manager = g_EnemyLaserManager as *mut EnemyEffectWaitManager;
    let mut object = (*manager).head;
    while !object.is_null() {
        let next = (*object).next;
        if (*object).state != 1 {
            (*object).ApplyClear(0);
        }
        object = next;
    }
}

// Player.cpp: PlayerUpdateCallbackBody (target 0x425730..0x426357)
pub unsafe fn PlayerUpdateCallbackBody(player: *mut Player) -> i32 {
    let state = (*player).runtimeState;
    let mut runState1 = false;
    let mut runState2 = false;

    match state {
        0 => {
            let timerBits = ((*player).updateTimer1.current as u32).wrapping_mul(8000);
            (*player).positionY = 48000 - (timerBits as i32) / 60;
            (*player).drawPosition.y = (*player).positionY as f32 * 0.01f32;

            for i in 0..4 {
                (*player).options[i].resetFlag = 1;
            }

            let mut i: i32 = 32;
            let limit = (((*player).optionCount as u32) << 3) as i32;
            while i > limit {
                *(*player)
                    .replayPositionHistory
                    .as_mut_ptr()
                    .add(i as usize) = *PlayerNativeHistoryWord(
                    player,
                    ((*player).optionCount as u32).wrapping_mul(8),
                );
                i -= 1;
            }
            while i > 0 {
                let previous = *(*player)
                    .replayPositionHistory
                    .as_ptr()
                    .add((i - 1) as usize);
                *(*player)
                    .replayPositionHistory
                    .as_mut_ptr()
                    .add(i as usize) = previous;
                i -= 1;
            }
            (*player).replayPositionHistory[0] = PlayerPositionPair {
                x: (*player).positionX,
                y: (*player).positionY,
            };

            if (*player).updateTimer1.current >= 30 {
                PlayerCancelHostileRows(true);
                PlayerClearEffectWaitNodes();
            } else {
                let value =
                    (*player).updateTimer1.current as f32 * 17.066667556762695f32 + 64.0f32;
                if !g_EnemyPrimaryResourceOwner.is_null() {
                    let cancelManager =
                        g_EnemyPrimaryResourceOwner as *mut EnemyCancelManagerView;
                    (*cancelManager).CancelBulletPattern(
                        &(*player).savedDrawPosition as *const PlayerFloat3 as *const c_void,
                        value,
                        0,
                        1,
                    );
                    (*cancelManager).CancelBulletPattern(
                        &(*player).savedDrawPosition as *const PlayerFloat3 as *const c_void,
                        value * 0.25f32,
                        0,
                        0,
                    );
                }
                if !g_EnemyLaserManager.is_null() {
                    PlayerEnemyEffectWaitApplyPatternCancel(
                        g_EnemyLaserManager as *mut EnemyEffectWaitManager,
                        &(*player).savedDrawPosition,
                        value,
                        0,
                    );
                }
            }

            if (*player).updateTimer1.current >= 60 {
                (*player).runtimeState = 1;
                (*player).updateTimer1.SetCurrent(0);
                runState1 = true;
            }
        }
        1 => {
            runState1 = true;
        }
        4 => {
            if (*player).updateTimer1.current >= 8 {
                PlayerTransitionToState2(player);
                runState2 = true;
            } else {
                let bomb = g_ScriptViewerBomb as *mut ScriptViewerBombOwnerView;
                if !bomb.is_null()
                    && (*bomb).mode28 == 0
                    && (((crate::GameScoreState::g_GameScoreState.power as i32) / 20) as i16) != 0
                    && (g_PlayerInputBits & 2u32) != 0
                {
                    (*as_anm_timer(&mut (*player).updateTimer1)).SetCurrent(0x3c);
                    (*as_anm_timer(&mut (*player).highlightTimer)).SetCurrent(200);
                    (*bomb).StartPowerTransition();
                    crate::GameScoreState::g_GameScoreState.power = crate::GameScoreState::g_GameScoreState.power.wrapping_sub(20);
                    RebuildPlayerOptions(player);
                    let power = crate::GameScoreState::g_GameScoreState.power as i32;
                    let powerOwner = crate::ItemPowerDisplay::ItemPowerDisplayOwnerPointer();
                    if !powerOwner.is_null() {
                        (*powerOwner).UpdatePowerDisplay(
                            power / 20,
                            ((power % 20) * 100) / 20,
                        );
                    }
                    (*player).runtimeState = 1;
                }
            }
        }
        2 => {
            runState2 = true;
        }
        3 => {
            if (*player).updateTimer1.current != 4 && (*player).updateTimer1.current == 15 {
                PlayerCancelHostileRows(false);
                EnemyApplyBulletClear(g_EnemyLaserManager, 1);
            }
        }
        _ => {}
    }

    if runState1 {
        let bomb = g_ScriptViewerBomb as *mut ScriptViewerBombOwnerView;
        let guiForBomb = crate::Gui::g_GuiView;
        if !guiForBomb.is_null()
            && (*guiForBomb).message.is_null()
            && !bomb.is_null()
            && (*bomb).mode28 == 0
            && (((crate::GameScoreState::g_GameScoreState.power as i32) / 20) as i16) != 0
            && (g_PlayerInputBits & 2u32) != 0
        {
            (*as_anm_timer(&mut (*player).highlightTimer)).SetCurrent(0x10e);
            (*bomb).StartPowerTransition();
            crate::GameScoreState::g_GameScoreState.power = crate::GameScoreState::g_GameScoreState.power.wrapping_sub(20);
            RebuildPlayerOptions(player);
            let power = crate::GameScoreState::g_GameScoreState.power as i32;
            let powerOwner = crate::ItemPowerDisplay::ItemPowerDisplayOwnerPointer();
            if !powerOwner.is_null() {
                (*powerOwner)
                    .UpdatePowerDisplay(power / 20, ((power % 20) * 100) / 20);
            }
            player_score_decay_faith(addr_of_mut!(g_GameScoreState), 3000);
        }

        if (*player).updateTimer1.current < 30 {
            PlayerCancelHostileRows(true);
            PlayerClearEffectWaitNodes();
        }
        PlayerUpdateMovementAndOptions(player);
    }

    if runState2 {
        if (*player).updateTimer1.current == 3 {
            crate::GameScoreState::g_GameScoreState.power = crate::GameScoreState::g_GameScoreState.power.wrapping_sub(64);
            if crate::GameScoreState::g_GameScoreState.power < 0 {
                crate::GameScoreState::g_GameScoreState.power = 0;
            }
            let power = crate::GameScoreState::g_GameScoreState.power as i32;
            let powerOwner = crate::ItemPowerDisplay::ItemPowerDisplayOwnerPointer();
            if !powerOwner.is_null() {
                (*powerOwner)
                    .UpdatePowerDisplay(power / 20, ((power % 20) * 100) / 20);
            }

            let target = PlayerFloat3::from_xyz(0.0f32, (*player).drawPosition.y - 224.0f32, 0.0f32);
            let angle = PlayerAngleToPoint(player, &target);
            for i in 0..7 {
                let itemAngle =
                    i as f32 * 0.11219973862171173f32 + angle - 0.39269909262657166f32;
                let kind = if i == 1 || i == 3 || i == 5 { 4 } else { 1 };
                if !g_ItemManager.is_null() {
                    (*g_ItemManager).Spawn(
                        &(*player).drawPosition as *const PlayerFloat3 as *const AnmFloat3View,
                        kind,
                        0x00ffffff,
                        itemAngle,
                        3.0f32,
                    );
                }
            }
            RebuildPlayerOptions(player);
        }

        if (*player).updateTimer1.current >= 30 {
            if crate::GameScoreState::g_GameScoreState.history.selection.unknown030 < 0 {
                let updateGate10 = PlayerUpdateGate10Pointer();
                let gate10Value = if updateGate10.is_null() {
                    0
                } else {
                    (*updateGate10).value10
                };
                if gate10Value != 1 {
                    ResultMenuOpenGameOver(g_GameOwner477830 as *mut ResultMenuView);
                } else {
                    (*addr_of_mut!(g_MainSupervisorView)).SetNextGameMode(4);
                }
            } else {
                (*player).runtimeState = 0;
                g_AnmGameSpeed = 1.0f32;
                let spawnPosition = (*player).drawPosition;
                (*player).SpawnEffectRow(&spawnPosition, 32.0f32, 16.0f32, 30, 150);
                (*player).savedDrawPosition = (*player).drawPosition;
                (*player).positionX = 0;
                (*player).positionY = 48000;
                (*player).drawPosition.x = 0.0f32;
                (*player).drawPosition.y = 480.0f32;
                (*as_anm_timer(&mut (*player).highlightTimer)).SetCurrent(0x118);
                (*as_anm_timer(&mut (*player).updateTimer1)).SetCurrent(0);
            }
        }
    }

    UpdatePlayerEffects(player);

    if (*player).highlightTimer.current > 0 {
        SubtractPlayerTimerStep(
            &mut (*player).highlightTimer as *mut PlayerTimerView,
            g_PlayerTimerUnitStep470AFC,
        );

        if (*player).updateTimer1.current != (*player).updateTimer1.previous
            && (*player).updateTimer1.current % 3 == 0
        {
            (*player).drawVm.secondaryColor.value = 0xff0000ffu32;
            (*player).drawVm.flags35C |= 0x8000u32;
        } else {
            (*player).drawVm.flags35C &= !0x8000u32;
        }
    } else {
        (*player).drawVm.flags35C &= !0x8000u32;
    }

    AnmRenderManagerView::ExecuteScript(&mut (*player).drawVm as *mut AnmVmView);

    (*player).derivedMin0 = (*player).drawPosition - (*player).extent0;
    (*player).derivedMax0 = (*player).drawPosition + (*player).extent0;
    (*player).derivedVectors[0] = (*player).drawPosition - (*player).extent1 * 0.5f32;
    (*player).derivedVectors[1] = (*player).drawPosition + (*player).extent1 * 0.5f32;
    (*player).derivedVectors[2] =
        SubtractPlayerBoundsVector(&(*player).drawPosition, &(*player).extent2);
    (*player).derivedVectors[3] = (*player).drawPosition + (*player).extent2;
    (*player).derivedVectors[4] = (*player).drawPosition - (*player).extent1;
    (*player).derivedVectors[5] = (*player).drawPosition + (*player).extent1;

    (*player).updateTimer1.Tick();
    TickPlayerUpdateTimer(&mut (*player).updateTimer2 as *mut PlayerTimerView);

    let gate9eb8Value = if PlayerDrawGate9EB8NonZero() { 1 } else { 0 };
    let gate10Ptr = PlayerDrawGate10Pointer();
    let gate10Active = !gate10Ptr.is_null() && (*gate10Ptr).value60 != 0;

    if gate9eb8Value == 0 && gate10Active && (*player).updateTimer1.current % 60 == 0 {
        player_score_add_rank(addr_of_mut!(g_GameScoreState), 1);
    }

    if gate9eb8Value == 0 && gate10Active {
        PlayerUpdateInputAction(player);
    } else {
        if ((*player).updateTimer0.flags & 1u32) == 0 {
            (*player).updateTimer0.current = 0;
            (*player).updateTimer0.previous = 0xfff0bdc1u32 as i32;
            (*player).updateTimer0.subframe = 0.0;
            (*player).updateTimer0.scale = addr_of_mut!(g_AnmGameSpeed);
            (*player).updateTimer0.flags |= 1u32;
        }
        (*player).updateTimer0.current = -1;
        (*player).updateTimer0.subframe = -1.0;
        (*player).updateTimer0.previous = -2;
        (*player).trackedEnemy = null_mut();
        (*player).trackedEnemyValid = 0;
    }

    PlayerUpdateShots(player);
    1
}

unsafe extern "C" fn player_update_chain_adapter(arg: *mut c_void) -> i32 {
    PlayerUpdateCallback(arg as *mut Player)
}

unsafe extern "C" fn player_draw_chain_adapter(arg: *mut c_void) -> i32 {
    PlayerDrawCallback(arg as *mut Player)
}

// Player.cpp: PlayerUpdateCallback
pub unsafe extern "C" fn PlayerUpdateCallback(player: *mut Player) -> i32 {
    PlayerUpdateCallbackBody(player)
}

unsafe fn SetPlayerScreenDrawPosition(
    destination: *mut AnmFloat3View,
    position: *const PlayerFloat3,
) {
    (*destination).x = (*position).x + 224.0f32;
    (*destination).y = (*position).y + 16.0f32;
    (*destination).z = (*position).z;
}

// Player.cpp: PlayerDrawCallbackBody (target 0x426360..0x4264F8)
pub unsafe fn PlayerDrawCallbackBody(player: *mut Player) -> i32 {
    if (*player).runtimeState != 2 {
        SetPlayerScreenDrawPosition(
            &mut (*player).drawVm.positionOffset as *mut AnmFloat3View,
            &(*player).drawPosition,
        );
        if !g_AnmRenderManagerView.is_null() {
            (*g_AnmRenderManagerView).Draw(&mut (*player).drawVm as *mut AnmVmView);
        }

        for i in 0..4 {
            let option = (*player).options.as_mut_ptr().add(i);
            if let Some(callback) = (*option).drawCallback {
                callback(option);
            }
        }

        let gate54 = PlayerDrawGate54Pointer();
        let gate10 = PlayerDrawGate10Pointer();
        let guiGate = crate::Gui::g_GuiView;
        let gate4 = PlayerDrawGate4Pointer();
        if !gate54.is_null()
            && ((*gate54).value54 as i32 & 0x80) != 0
            && !gate10.is_null()
            && !guiGate.is_null()
            && (*gate10).value10 == 0
            && (*guiGate).message.is_null()
            && !gate4.is_null()
            && (*gate4).value4 == 0
            && crate::GameScoreState::g_GameScoreState.timer.current != 0
        {
            let mut bounds = AnmFloatRectView::new();
            let span = crate::GameScoreState::g_GameScoreState.timer.current;
            bounds.left = PlayerFloor((*player).drawPosition.x + 225.0f32 - 16.0f32) as f32;
            bounds.right = bounds.left + span as f32 * 0.29230770468711853f32;
            bounds.top = PlayerFloor((*player).drawPosition.y + 17.0f32 - 24.0f32) as f32;
            bounds.bottom = bounds.top + 2.0f32;

            DrawColoredRectangle(&mut bounds as *mut AnmFloatRectView, 0x80000000u32);
            bounds.left -= 1.0f32;
            bounds.right -= 1.0f32;
            bounds.top -= 1.0f32;
            bounds.bottom -= 1.0f32;
            DrawColoredRectangle(&mut bounds as *mut AnmFloatRectView, 0xffffffffu32);
        }
    }
    1
}

// Player.cpp: PlayerDrawCallback
pub unsafe extern "C" fn PlayerDrawCallback(player: *mut Player) -> i32 {
    PlayerDrawCallbackBody(player)
}

unsafe fn GetPlayerOptionVmManager() -> *mut AnmRenderManagerView {
    g_AnmRenderManagerView
}

unsafe fn FindPlayerOptionVmNode(
    manager: *mut AnmRenderManagerView,
    id: u32,
) -> *mut PlayerVmListNode {
    if manager.is_null() {
        return null_mut();
    }
    let mut node = (*manager).primaryVmListHead as *mut PlayerVmListNode;
    while !node.is_null() {
        if !(*node).value.is_null() && (*(*node).value).id == id {
            return node;
        }
        node = (*node).next;
    }
    node = (*manager).secondaryVmListHead as *mut PlayerVmListNode;
    while !node.is_null() {
        if !(*node).value.is_null() && (*(*node).value).id == id {
            return node;
        }
        node = (*node).next;
    }
    null_mut()
}

unsafe fn MarkPlayerOptionVm(node: *mut PlayerVmListNode, flag: u32) {
    let vm = (*node).value;
    if vm.is_null() {
        return;
    }
    (*vm).flags |= flag;
    if (*vm).childOwner == 0 {
        let mut child = (*vm).children;
        while !child.is_null() {
            if !(*child).value.is_null() {
                (*(*child).value).flags |= flag;
            }
            child = (*child).next;
        }
    }
}

unsafe fn StopPlayerOptionVm(node: *mut PlayerVmListNode) {
    let vm = (*node).value;
    if vm.is_null() {
        return;
    }
    (*vm).deleteState = 1;
    if (*vm).childOwner == 0 {
        let mut child = (*vm).children;
        while !child.is_null() {
            if !(*child).value.is_null() {
                (*(*child).value).deleteState = 1;
            }
            child = (*child).next;
        }
    }
}

unsafe fn CreatePlayerOptionVm(player: *mut Player, script: i32) -> u32 {
    let loaded = (*player).resource as *mut AnmLoadedView;
    let manager = g_AnmRenderManagerView;
    let vm = (*manager).AllocateVm();
    let flags = (*vm).flags35C;
    (*vm).renderLayer = PLAYER_VM_LAYER;
    (*vm).flags35C = flags | PLAYER_VM_RUNTIME_FLAG;
    (*loaded).InitializeVm(vm, script);
    let id = (*manager).AddVmVariant0(vm);
    id.value as u32
}

unsafe fn GetPlayerOptionPosition(
    data: *const PlayerOptionDataView,
    offset: u32,
    optionCount: i32,
    optionIndex: i32,
) -> *const PlayerOptionPosition {
    let index = g_PlayerOptionPositionBase[optionCount as usize] + optionIndex;
    let base = (data as *const u8).add(offset as usize) as *const PlayerOptionPosition;
    base.offset(index as isize)
}

unsafe fn GetPlayerOptionData(player: *const Player) -> *const PlayerOptionDataView {
    (*player).optionData
}

unsafe fn LoadPlayerOptionPair(
    pair: *mut PlayerPositionPair,
    position: *const PlayerOptionPosition,
) {
    (*pair).x = (g_PlayerOptionCoordinateScale * (*position).x) as i32;
    (*pair).y = (g_PlayerOptionCoordinateScale * (*position).y) as i32;
}

unsafe fn CopyPlayerOptionPair(pair: *mut PlayerPositionPair, source: &PlayerPositionPair) {
    (*pair).x = source.x;
    (*pair).y = source.y;
}

// Player.cpp: RebuildPlayerOptions (target 0x426F70..0x42792D)
pub unsafe fn RebuildPlayerOptions(player: *mut Player) {
    let mut record = (*player).options.as_mut_ptr();
    let removeFlag = PLAYER_VM_PENDING_FLAG;
    let power = g_GameScoreState.power as i32;
    let mut optionCount = power / 20;

    if g_GameScoreState.power >= 100 {
        let mut i = 4;
        while i != 0 {
            let id = (*record).secondaryVmId;
            if id != 0 {
                let node = FindPlayerOptionVmNode(GetPlayerOptionVmManager(), id);
                if !node.is_null() {
                    MarkPlayerOptionVm(node, removeFlag);
                }
            }
            (*record).secondaryVmId = 0;

            let loaded = (*player).resource as *mut AnmLoadedView;
            match g_GameScoreState.history.statisticsGroupA * 3
                + g_GameScoreState.history.statisticsGroupB
            {
                0 => {
                    (*record).secondaryVmId = (*loaded)
                        .CreateVmVariant2(PLAYER_OPTION_SECONDARY_SCRIPT_0, PLAYER_VM_LAYER)
                        .value as u32;
                }
                1 => {
                    (*record).secondaryVmId = (*loaded)
                        .CreateVmVariant2(PLAYER_OPTION_SECONDARY_SCRIPT_1, PLAYER_VM_LAYER)
                        .value as u32;
                }
                2 => {
                    (*record).secondaryVmId = (*loaded)
                        .CreateVmVariant2(PLAYER_OPTION_SECONDARY_SCRIPT_2, PLAYER_VM_LAYER)
                        .value as u32;
                }
                3 => {
                    (*record).secondaryVmId = (*loaded)
                        .CreateVmVariant2(PLAYER_OPTION_SECONDARY_SCRIPT_0, PLAYER_VM_LAYER)
                        .value as u32;
                }
                4 => {
                    (*record).secondaryVmId = (*loaded)
                        .CreateVmVariant2(PLAYER_OPTION_SECONDARY_SCRIPT_1, PLAYER_VM_LAYER)
                        .value as u32;
                }
                5 => {
                    (*record).secondaryVmId = (*loaded)
                        .CreateVmVariant2(PLAYER_OPTION_SECONDARY_SCRIPT_2, PLAYER_VM_LAYER)
                        .value as u32;
                }
                _ => {}
            }
            i -= 1;
            record = record.add(1);
        }
    } else {
        let mut i = 4;
        while i != 0 {
            let id = (*record).secondaryVmId;
            if id != 0 {
                let node = FindPlayerOptionVmNode(GetPlayerOptionVmManager(), id);
                if !node.is_null() {
                    StopPlayerOptionVm(node);
                }
            }
            i -= 1;
            record = record.add(1);
        }
    }

    if optionCount >= 5 {
        optionCount = 4;
    }
    if (*player).optionCount == optionCount {
        return;
    }

    let mut i: i32 = 0;
    while i < optionCount {
        let option = (*player).options.as_mut_ptr().add(i as usize);
        let anchor = PlayerPositionPair {
            x: (*player).positionX,
            y: (*player).positionY,
        };
        CopyPlayerOptionPair(&mut (*option).replayPair1, &anchor);
        let id = (*option).primaryVmId;
        if id != 0 {
            let node = FindPlayerOptionVmNode(GetPlayerOptionVmManager(), id);
            if !node.is_null() {
                MarkPlayerOptionVm(node, removeFlag);
            }
        }
        (*option).primaryVmId = 0;
        (*option).optionIndex = i;

        match g_GameScoreState.history.statisticsGroupA {
            0 => {
                LoadPlayerOptionPair(
                    &mut (*option).replayPair2,
                    GetPlayerOptionPosition((*player).optionData, 0x20, optionCount, i),
                );
                LoadPlayerOptionPair(
                    &mut (*option).replayPair3,
                    GetPlayerOptionPosition((*player).optionData, 0x98, optionCount, i),
                );

                let offset = if (*player).optionMode != 0 {
                    (*option).replayPair3
                } else {
                    (*option).replayPair2
                };
                let position = anchor + offset;
                CopyPlayerOptionPair(&mut (*option).replayPair0, &position);
                CopyPlayerOptionPair(&mut (*option).replayPair1, &position);

                match g_GameScoreState.history.statisticsGroupB {
                    0 => {
                        (*option).primaryVmId =
                            CreatePlayerOptionVm(player, PLAYER_OPTION_PRIMARY_SCRIPT_0);
                    }
                    1 => {
                        (*option).primaryVmId =
                            CreatePlayerOptionVm(player, PLAYER_OPTION_PRIMARY_SCRIPT_1);
                    }
                    2 => {
                        (*option).primaryVmId =
                            CreatePlayerOptionVm(player, PLAYER_OPTION_PRIMARY_SCRIPT_2);
                    }
                    _ => {}
                }
            }
            1 => match g_GameScoreState.history.statisticsGroupB {
                0 => {
                    if (*player).optionMode == 0 {
                        LoadPlayerOptionPair(
                            &mut (*option).replayPair2,
                            GetPlayerOptionPosition(
                                (*player).optionData,
                                0x20,
                                optionCount,
                                i,
                            ),
                        );
                    }
                    LoadPlayerOptionPair(
                        &mut (*option).replayPair3,
                        GetPlayerOptionPosition((*player).optionData, 0x98, optionCount, i),
                    );

                    let gp = GetPlayer();
                    let history = (*gp)
                        .replayPositionHistory
                        .as_ptr()
                        .add(8 + (i as usize) * 8);
                    (*option).replayPair0.x = (*history).x;
                    (*option).replayPair0.y = (*history).y;
                    if (*player).optionMode != 0 && (*option).state == 0 {
                        if i == 0 {
                            LoadPlayerOptionPair(
                                &mut (*option).replayPair2,
                                GetPlayerOptionPosition(
                                    (*player).optionData,
                                    0x98,
                                    optionCount,
                                    i,
                                ),
                            );
                        } else {
                            let previous =
                                (*player).options.as_ptr().add((i - 1) as usize);
                            CopyPlayerOptionPair(
                                &mut (*option).replayPair2,
                                &(*previous).replayPair2,
                            );
                        }
                    }

                    (*option).updateCallback = Some(PlayerOptionTrailCallback);
                    (*option).primaryVmId =
                        CreatePlayerOptionVm(player, PLAYER_OPTION_PRIMARY_SCRIPT_0);
                    (*option).replayPair1.x = (*(*gp)
                        .replayPositionHistory
                        .as_ptr()
                        .add((i as usize) * 8))
                    .x;
                    (*option).replayPair1.y = (*(*gp)
                        .replayPositionHistory
                        .as_ptr()
                        .add((i as usize) * 8))
                    .y;
                }
                1 => {
                    LoadPlayerOptionPair(
                        &mut (*option).replayPair2,
                        GetPlayerOptionPosition((*player).optionData, 0x20, optionCount, i),
                    );
                    LoadPlayerOptionPair(
                        &mut (*option).replayPair3,
                        GetPlayerOptionPosition((*player).optionData, 0x98, optionCount, i),
                    );

                    let offset = if (*player).optionMode != 0 {
                        (*option).replayPair3
                    } else {
                        (*option).replayPair2
                    };
                    let position = PlayerPositionPair::new(
                        offset.x.wrapping_add((*player).positionX),
                        offset.y.wrapping_add((*player).positionY),
                    );
                    (*option).replayPair0 = position;
                    (*option).primaryVmId =
                        CreatePlayerOptionVm(player, PLAYER_OPTION_PRIMARY_SCRIPT_1);
                }
                2 => {
                    LoadPlayerOptionPair(
                        &mut (*option).replayPair2,
                        GetPlayerOptionPosition(
                            GetPlayerOptionData(player),
                            0x20,
                            optionCount,
                            i,
                        ),
                    );
                    if (*player).optionMode == 0 || (*option).state == 0 {
                        let anchor = PlayerPositionPair {
                            x: (*player).positionX,
                            y: (*player).positionY,
                        };
                        let position = (*option).replayPair2 + anchor;
                        CopyPlayerOptionPair(&mut (*option).replayPair0, &position);
                        CopyPlayerOptionPair(&mut (*option).replayPair3, &position);
                    }

                    (*option).primaryVmId =
                        CreatePlayerOptionVm(player, PLAYER_OPTION_PRIMARY_SCRIPT_2);
                    if (*player).optionMode != 0 {
                        AnmVmIdView::from_value((*option).primaryVmId as i32).SetInterrupt(3);
                    }
                    (*option).updateCallback = Some(PlayerOptionSpecialCallback);
                }
                _ => {}
            },
            _ => {}
        }

        (*option).state = PLAYER_OPTION_ACTIVE;
        i += 1;
    }

    while i < 4 {
        let option = (*player).options.as_mut_ptr().add(i as usize);
        let id = (*option).primaryVmId;
        (*option).state = 0;
        if id != 0 {
            let node = FindPlayerOptionVmNode(GetPlayerOptionVmManager(), id);
            if !node.is_null() {
                StopPlayerOptionVm(node);
            }
        }
        i += 1;
    }

    (*player).optionCount = optionCount;
    (*player).options[0].resetFlag = 1;
    (*player).options[1].resetFlag = 1;
    (*player).options[2].resetFlag = 1;
    (*player).options[3].resetFlag = 1;
}

// ScriptViewerOwners.hpp + Player.cpp: ScriptViewerBombOwnerView::StartPowerTransition
// (target 0x405860)
impl ScriptViewerBombOwnerView {
    pub unsafe fn StartPowerTransition(&mut self) -> i32 {
        if self.mode28 != 0 {
            return -1;
        }
        self.mode28 = 1;
        self.timer.SetCurrent(0);
        self.collisionRadius = 32.0f32;
        self.value40 = 4.0f32;
        let gp = GetPlayer();
        if !gp.is_null() {
            self.position30.x = (*gp).drawPosition.x;
            self.position30.y = (*gp).drawPosition.y;
            self.position30.z = (*gp).drawPosition.z;
        }

        let state = g_EnemyGameState;
        let script;
        if !state.is_null()
            && (((*state).flags378C & 1u32) == 0
                || (*state).spellId < 93
                || (*state).spellId > 96)
            && (*state).spellId != 109
        {
            script = if g_GameScoreState.history.statisticsGroupA != 0 {
                407
            } else {
                400
            };
        } else if state.is_null() {
            script = if g_GameScoreState.history.statisticsGroupA != 0 {
                407
            } else {
                400
            };
        } else {
            script = 441;
        }

        let owner = g_EnemyPrimaryResourceOwner;
        if !owner.is_null() {
            let resource = (*owner).bulletAnm;
            if !resource.is_null() {
                let id = (*resource).CreateVmAtWorldVariant0(script, &self.position30);
                self.vmId2C = id.value as u32;
            }
        }

        let sound = addr_of_mut!(g_MainSoundOwner) as *mut EnemySoundQueueView;
        (*sound).QueueSoundCue(38, self.position30.x);
        let power = g_GameScoreState.power as i32;
        let powerOwner = crate::ItemPowerDisplay::ItemPowerDisplayOwnerPointer();
        if !powerOwner.is_null() {
            (*powerOwner)
                .UpdatePowerDisplay(power / 20, ((power % 20) * 100) / 20);
        }
        let panel = g_EnemyGameState;
        if !panel.is_null() {
            (*panel).InvalidateSpellBonus();
            player_score_add_rank(addr_of_mut!(g_GameScoreState), -128);
            if ((*panel).flags378C & 1u32) != 0 && (*panel).spellTimer.current >= 60 {
                self.damageMode = 1;
            } else {
                self.damageMode = 0;
            }
        } else {
            player_score_add_rank(addr_of_mut!(g_GameScoreState), -128);
            self.damageMode = 0;
        }
        0
    }
}

// Silence unused-static marker (kept for parity with local layout anchors).
#[allow(dead_code)]
fn _player_anchor_marker() -> *const u8 {
    addr_of!(DummyAnchor)
}

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;
    use crate::EnemyGameState::EnemyGameStateView;
    use crate::Platform::g_PlatformTestLock;

    fn lock() -> std::sync::MutexGuard<'static, ()> {
        g_PlatformTestLock
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    #[test]
    fn float3_arithmetic_and_bounds() {
        let a = PlayerFloat3::from_xyz(1.0, 2.0, 3.0);
        let b = PlayerFloat3::from_xyz(0.5, 1.0, 0.25);
        let sum = a + b;
        assert_eq!((sum.x, sum.y, sum.z), (1.5, 3.0, 3.25));
        let diff = a - b;
        assert_eq!((diff.x, diff.y, diff.z), (0.5, 1.0, 2.75));
        let scaled = a * 2.0;
        assert_eq!((scaled.x, scaled.y, scaled.z), (2.0, 4.0, 6.0));

        let mut m = a;
        m -= b;
        assert_eq!((m.x, m.y, m.z), (0.5, 1.0, 2.75));

        let mut min = PlayerFloat3::new();
        let mut max = PlayerFloat3::new();
        let extent = [10.0f32, 6.0f32];
        a.GetPlanarBounds(&mut min, &mut max, extent.as_ptr());
        assert_eq!((min.x, min.y), (-4.0, -1.0));
        assert_eq!((max.x, max.y), (6.0, 5.0));
        assert_eq!(min.z, 0.0);
        assert_eq!(max.z, 0.0);
    }

    #[test]
    fn position_pair_arithmetic() {
        let a = PlayerPositionPair::new(10, 20);
        let b = PlayerPositionPair::new(3, 5);
        assert_eq!(a + b, PlayerPositionPair::new(13, 25));
        assert_eq!(a - b, PlayerPositionPair::new(7, 15));
        assert_eq!(b * 3, PlayerPositionPair::new(9, 15));
        assert_eq!(a / 3, PlayerPositionPair::new(3, 6));

        let mut c = a;
        c += b;
        assert_eq!(c, PlayerPositionPair::new(13, 25));
        assert_ne!(a, b);

        // Unsigned wrap semantics from the header operators.
        let extreme = PlayerPositionPair::new(i32::MIN, i32::MAX);
        assert_eq!(
            extreme - PlayerPositionPair::new(1, -1),
            PlayerPositionPair::new(i32::MAX, i32::MIN)
        );
        assert_eq!(
            PlayerPositionPair::new(0x4000_0000, -1) * 4,
            PlayerPositionPair::new(0, -4)
        );

        let recorded = ReplayStageRuntimePair {
            first: 0xffff_ffff,
            second: 2,
        };
        let mut pair = PlayerPositionPair::new(0, 0);
        pair.assign_replay_stage_runtime_pair(&recorded);
        assert_eq!(pair, PlayerPositionPair::new(-1, 2));
        assert_eq!(
            PlayerPositionPair::from_replay_stage_runtime_pair(&recorded),
            pair
        );
    }

    #[test]
    fn timer_view_inline_methods() {
        let mut timer = PlayerTimerView::new();
        assert_eq!(timer.flags & 1, 0);
        let mut scale = 1.0f32;
        timer.scale = &mut scale as *mut f32;

        timer.Add(2.5);
        assert_eq!(timer.current, 2);
        timer.Tick();
        assert_eq!(timer.previous, 2);
        assert_eq!(timer.current, 3);
        assert_eq!(timer.subframe, 3.5);
        assert!(timer.HasChanged());

        timer.SetCurrent(10);
        assert_eq!(timer.current, 10);
        assert_eq!(timer.previous, 9);
        assert_eq!(timer.subframe, 10.0);
        assert_eq!(timer.flags & 1, 1);

        timer.Subtract(2.0);
        assert_eq!(timer.previous, 10);
        assert_eq!(timer.subframe, 8.0);
        assert_eq!(timer.current, 8);

        // Slow scale path. SetCurrent initializes an unflagged timer to
        // g_AnmGameSpeed, so point the timer at the local slow clock again.
        scale = 0.5;
        timer.SetCurrent(0);
        timer.scale = &mut scale as *mut f32;
        timer.Tick();
        assert_eq!(timer.subframe, 0.5);
        assert_eq!(timer.current, 0);
        timer.Tick();
        assert_eq!(timer.subframe, 1.0);
        assert_eq!(timer.current, 1);

        // HasIntervalTick.
        timer.previous = 4;
        timer.current = 4;
        assert_eq!(timer.HasIntervalTick(4), 0);
        timer.current = 8;
        assert_eq!(timer.HasIntervalTick(4), 1);
        timer.current = 9;
        assert_eq!(timer.HasIntervalTick(4), 0);
    }

    #[test]
    fn shot_bounds_playfield_test() {
        let mut inside = PlayerShotBoundsView { x: 0.0, y: 200.0 };
        assert_eq!(inside.IsOutsidePlayfield(10.0, 10.0), 0);
        let mut left = PlayerShotBoundsView { x: -220.0, y: 200.0 };
        assert_eq!(left.IsOutsidePlayfield(10.0, 10.0), 1);
        let mut right = PlayerShotBoundsView { x: 220.0, y: 200.0 };
        assert_eq!(right.IsOutsidePlayfield(10.0, 10.0), 1);
        let mut top = PlayerShotBoundsView { x: 0.0, y: -20.0 };
        assert_eq!(top.IsOutsidePlayfield(10.0, 10.0), 1);
        let mut bottom = PlayerShotBoundsView { x: 0.0, y: 460.0 };
        assert_eq!(bottom.IsOutsidePlayfield(10.0, 10.0), 1);
    }

    #[test]
    fn player_angle_to_point() {
        let mut player = Player::zeroed();
        player.drawPosition = PlayerFloat3::from_xyz(10.0, 20.0, 0.0);
        let same = PlayerFloat3::from_xyz(10.0, 20.0, 0.0);
        let below = PlayerFloat3::from_xyz(10.0, 0.0, 0.0);
        let right = PlayerFloat3::from_xyz(30.0, 20.0, 0.0);
        unsafe {
            assert_eq!(PlayerAngleToPoint(&mut player, &same), 1.5707964);
            let angle = PlayerAngleToPoint(&mut player, &below);
            assert!((angle + core::f32::consts::FRAC_PI_2).abs() < 1e-5);
            assert!(PlayerAngleToPoint(&mut player, &right).abs() < 1e-6);
        }
    }

    #[test]
    fn spawn_effect_row_allocates_first_free_slot() {
        let mut player = Box::new(Player::zeroed());
        let pos = PlayerFloat3::from_xyz(1.0, 2.0, 0.0);
        let row0 = unsafe { player.SpawnEffectRow(&pos, 32.0, 1.5, 13, 40) };
        assert_eq!(row0, &mut player.effectRows[0] as *mut PlayerEffectRowView);
        unsafe {
            assert_eq!((*row0).motion.activeFlags, 3);
            assert_eq!((*row0).radius, 32.0);
            assert_eq!((*row0).radiusDelta, 1.5);
            assert_eq!((*row0).position.x, 1.0);
            assert_eq!((*row0).position.y, 2.0);
            assert_eq!((*row0).motion.damage, 40);
            assert_eq!((*row0).motion.hitAccumulator, 0);
            assert_eq!((*row0).motion.hitCap, 999999);
            assert_eq!((*row0).motion.collisionInterval, 4);
            assert_eq!((*row0).motion.timer.current, 13);
        }

        let row1 = unsafe { player.SpawnEffectRow(&pos, 8.0, 0.0, 5, 1) };
        assert_eq!(row1, &mut player.effectRows[1] as *mut PlayerEffectRowView);

        // Exhaustion returns the 33rd (unused) row unchanged.
        let mut player2 = Box::new(Player::zeroed());
        for i in 0..32 {
            let row = unsafe { player2.SpawnEffectRow(&pos, 1.0, 0.0, 1, 1) };
            assert_eq!(row, &mut player2.effectRows[i] as *mut PlayerEffectRowView);
        }
        let exhausted = unsafe { player2.SpawnEffectRow(&pos, 1.0, 0.0, 1, 1) };
        assert_eq!(
            exhausted,
            &mut player2.effectRows[32] as *mut PlayerEffectRowView
        );
        assert_eq!(player2.effectRows[32].motion.activeFlags, 0);
    }

    #[test]
    fn update_gate28_damage_paths() {
        let _guard = lock();
        unsafe {
            let prevGameState = g_EnemyGameState;
            let prevManager = crate::Gui::g_EnemyManager;
            let prevIndex0 = crate::GameScoreState::g_GameScoreState.history.statisticsGroupA;

            let mut enemyState: EnemyGameStateView = MaybeUninit::zeroed().assume_init();
            let mut gate10: PlayerDrawGate10 = MaybeUninit::zeroed().assume_init();
            g_EnemyGameState = &mut enemyState as *mut EnemyGameStateView;
            crate::Gui::g_EnemyManager =
                &mut gate10 as *mut PlayerDrawGate10 as *mut crate::Gui::EnemyManagerView;
            crate::GameScoreState::g_GameScoreState.history.statisticsGroupA = 0;

            let mut gate: PlayerUpdateGate28 = MaybeUninit::zeroed().assume_init();
            gate.value28 = 1;
            gate.position = PlayerFloat3::from_xyz(0.0, 0.0, 0.0);
            gate.radius = 10.0;
            gate.mode = 0;

            let inside = PlayerFloat3::from_xyz(1.0, 1.0, 0.0);
            let outside = PlayerFloat3::from_xyz(100.0, 100.0, 0.0);

            assert_eq!(gate.GetDamageAtPosition(&inside), 5);
            enemyState.flags378C = 1;
            assert_eq!(gate.GetDamageAtPosition(&inside), 3);
            gate.mode = 1;
            assert_eq!(gate.GetDamageAtPosition(&inside), 38);
            assert_eq!(gate.GetDamageAtPosition(&outside), 26);
            crate::GameScoreState::g_GameScoreState.history.statisticsGroupA = 1;
            assert_eq!(gate.GetDamageAtPosition(&outside), 23);

            enemyState.flags378C = 0;
            crate::GameScoreState::g_GameScoreState.history.statisticsGroupA = 0;
            gate.mode = 0;
            assert_eq!(gate.GetDamageAtPosition(&outside), 0);
            gate10.value10 = 1;
            assert_eq!(gate.GetDamageAtPosition(&outside), 20);
            crate::GameScoreState::g_GameScoreState.history.statisticsGroupA = 1;
            assert_eq!(gate.GetDamageAtPosition(&outside), 16);
            assert_eq!(gate.GetDamageAtPosition(&inside), 38);

            g_EnemyGameState = prevGameState;
            crate::Gui::g_EnemyManager = prevManager;
            crate::GameScoreState::g_GameScoreState.history.statisticsGroupA = prevIndex0;
        }
    }

    #[cfg(target_pointer_width = "32")]
    #[test]
    fn player_layout_matches_native_32bit() {
        assert_eq!(size_of::<PlayerPositionPair>(), 0x08);
        assert_eq!(size_of::<PlayerFloat3>(), 0x0c);
        assert_eq!(size_of::<PlayerTimerView>(), 0x14);
        assert_eq!(size_of::<PlayerOptionState70>(), 0x14);
        assert_eq!(size_of::<PlayerOptionRuntime>(), 0x98);
        assert_eq!(
            core::mem::offset_of!(PlayerOptionRuntime, replayPair0),
            0x34
        );
        assert_eq!(
            core::mem::offset_of!(PlayerOptionRuntime, primaryVmId),
            0x68
        );
        assert_eq!(
            core::mem::offset_of!(PlayerOptionRuntime, secondaryVmId),
            0x6c
        );
        assert_eq!(
            core::mem::offset_of!(PlayerOptionRuntime, state70)
                + core::mem::offset_of!(PlayerOptionState70, flags),
            0x80
        );
        assert_eq!(
            core::mem::offset_of!(PlayerOptionRuntime, previousMode),
            0x84
        );
        assert_eq!(
            core::mem::offset_of!(PlayerOptionRuntime, optionIndex),
            0x88
        );
        assert_eq!(
            core::mem::offset_of!(PlayerOptionRuntime, resetFlag),
            0x8c
        );
        assert_eq!(
            core::mem::offset_of!(PlayerOptionRuntime, updateCallback),
            0x90
        );
        assert_eq!(
            core::mem::offset_of!(PlayerOptionRuntime, drawCallback),
            0x94
        );

        assert_eq!(size_of::<PlayerEffectMotionView>(), 0x48);
        assert_eq!(
            core::mem::offset_of!(PlayerEffectMotionView, timer),
            0x20
        );
        assert_eq!(
            core::mem::offset_of!(PlayerEffectMotionView, damage),
            0x34
        );
        assert_eq!(
            core::mem::offset_of!(PlayerEffectMotionView, collisionInterval),
            0x40
        );
        assert_eq!(
            core::mem::offset_of!(PlayerEffectMotionView, activeFlags),
            0x44
        );
        assert_eq!(size_of::<PlayerEffectRowView>(), 0x6c);
        assert_eq!(core::mem::offset_of!(PlayerEffectRowView, position), 0x18);
        assert_eq!(core::mem::offset_of!(PlayerEffectRowView, motion), 0x24);

        assert_eq!(size_of::<PlayerOptionDataView>(), 0x20);
        assert_eq!(
            core::mem::offset_of!(PlayerOptionDataView, entryCount),
            0x02
        );
        assert_eq!(
            core::mem::offset_of!(PlayerOptionDataView, axisSpeedMode0),
            0x10
        );

        assert_eq!(size_of::<PlayerShotDescriptorView>(), 0x34);
        assert_eq!(
            core::mem::offset_of!(PlayerShotDescriptorView, damage),
            0x02
        );
        assert_eq!(
            core::mem::offset_of!(PlayerShotDescriptorView, angle),
            0x14
        );
        assert_eq!(
            core::mem::offset_of!(PlayerShotDescriptorView, sourceIndex),
            0x1c
        );
        assert_eq!(
            core::mem::offset_of!(PlayerShotDescriptorView, spawnCallback),
            0x24
        );
        assert_eq!(
            core::mem::offset_of!(PlayerShotDescriptorView, updateCallback),
            0x28
        );
        assert_eq!(
            core::mem::offset_of!(PlayerShotDescriptorView, collisionCallback),
            0x30
        );
        assert_eq!(size_of::<PlayerShotMotionView>(), 0x2c);
        assert_eq!(
            core::mem::offset_of!(PlayerShotMotionView, velocity),
            0x0c
        );
        assert_eq!(core::mem::offset_of!(PlayerShotMotionView, angle), 0x1c);
        assert_eq!(core::mem::offset_of!(PlayerShotMotionView, flags), 0x28);
        assert_eq!(size_of::<PlayerShotRuntimeView>(), 0x5c);
        assert_eq!(
            core::mem::offset_of!(PlayerShotRuntimeView, motion),
            0x14
        );
        assert_eq!(
            core::mem::offset_of!(PlayerShotRuntimeView, state),
            0x40
        );
        assert_eq!(
            core::mem::offset_of!(PlayerShotRuntimeView, primaryVmId),
            0x44
        );
        assert_eq!(
            core::mem::offset_of!(PlayerShotRuntimeView, trackedEnemy),
            0x4c
        );
        assert_eq!(
            core::mem::offset_of!(PlayerShotRuntimeView, collidedThisFrame),
            0x50
        );
        assert_eq!(
            core::mem::offset_of!(PlayerShotRuntimeView, descriptor),
            0x58
        );

        assert_eq!(size_of::<Player>(), 0x4478);
        assert_eq!(core::mem::offset_of!(Player, updateCallbackNode), 0x08);
        assert_eq!(core::mem::offset_of!(Player, drawCallbackNode), 0x0c);
        assert_eq!(core::mem::offset_of!(Player, resource), 0x10);
        assert_eq!(core::mem::offset_of!(Player, drawVm), 0x14);
        assert_eq!(core::mem::offset_of!(Player, drawPosition), 0x3c0);
        assert_eq!(core::mem::offset_of!(Player, positionX), 0x3cc);
        assert_eq!(core::mem::offset_of!(Player, axisSpeedMode0), 0x3d4);
        assert_eq!(core::mem::offset_of!(Player, derivedMin0), 0x404);
        assert_eq!(core::mem::offset_of!(Player, extent0), 0x41c);
        assert_eq!(core::mem::offset_of!(Player, savedDrawPosition), 0x440);
        assert_eq!(
            core::mem::offset_of!(Player, previousHorizontalSpeed),
            0x44c
        );
        assert_eq!(core::mem::offset_of!(Player, movementDirection), 0x454);
        assert_eq!(core::mem::offset_of!(Player, runtimeState), 0x458);
        assert_eq!(core::mem::offset_of!(Player, optionData), 0x45c);
        assert_eq!(core::mem::offset_of!(Player, updateTimer0), 0x460);
        assert_eq!(core::mem::offset_of!(Player, updateTimer1), 0x474);
        assert_eq!(core::mem::offset_of!(Player, updateTimer2), 0x488);
        assert_eq!(core::mem::offset_of!(Player, shots), 0x49c);
        assert_eq!(core::mem::offset_of!(Player, modeVmId), 0x329c);
        assert_eq!(core::mem::offset_of!(Player, options), 0x32a0);
        assert_eq!(core::mem::offset_of!(Player, optionCount), 0x3500);
        assert_eq!(core::mem::offset_of!(Player, trackedEnemy), 0x3504);
        assert_eq!(core::mem::offset_of!(Player, effectRows), 0x350c);
        assert_eq!(core::mem::offset_of!(Player, shotSourceActive), 0x42f8);
        assert_eq!(
            core::mem::offset_of!(Player, optionTransitionFrames),
            0x4308
        );
        assert_eq!(core::mem::offset_of!(Player, highlightTimer), 0x430c);
        assert_eq!(core::mem::offset_of!(Player, derivedVectors), 0x4324);
        assert_eq!(
            core::mem::offset_of!(Player, replayPositionHistory),
            0x436c
        );
        assert_eq!(core::mem::offset_of!(Player, optionMode), 0x4474);

        assert_eq!(size_of::<PlayerUpdateGate28>(), 0x48);
        assert_eq!(core::mem::offset_of!(PlayerUpdateGate28, position), 0x30);
        assert_eq!(core::mem::offset_of!(PlayerUpdateGate28, radius), 0x3c);
        assert_eq!(core::mem::offset_of!(PlayerUpdateGate28, mode), 0x44);

        assert_eq!(size_of::<PlayerCallbackNodeView>(), 0x24);
        assert_eq!(
            core::mem::offset_of!(PlayerCallbackNodeView, callback),
            0x08
        );
        assert_eq!(core::mem::offset_of!(PlayerCallbackNodeView, owner), 0x20);

        assert_eq!(size_of::<PlayerHostileRowView>(), 0x7f0);
        assert_eq!(
            core::mem::offset_of!(PlayerHostileRowView, state446),
            0x446
        );

        assert_eq!(core::mem::offset_of!(PlayerVm, children), 0x14);
        assert_eq!(core::mem::offset_of!(PlayerVm, layer), 0x20);
        assert_eq!(core::mem::offset_of!(PlayerVm, angle2C), 0x2c);
        assert_eq!(core::mem::offset_of!(PlayerVm, scale3C), 0x3c);
        assert_eq!(core::mem::offset_of!(PlayerVm, deleteState), 0x304);
        assert_eq!(core::mem::offset_of!(PlayerVm, position), 0x340);
        assert_eq!(core::mem::offset_of!(PlayerVm, flags), 0x35c);
        assert_eq!(core::mem::offset_of!(PlayerVm, sprite), 0x394);

        assert_eq!(size_of::<PlayerShotDataEntryBoundaryView>(), 0x08);
        assert_eq!(size_of::<ScriptViewerBombOwnerView>(), 0x48);
        assert_eq!(
            core::mem::offset_of!(ScriptViewerBombOwnerView, mode28),
            0x28
        );
        assert_eq!(
            core::mem::offset_of!(ScriptViewerBombOwnerView, vmId2C),
            0x2c
        );
        assert_eq!(
            core::mem::offset_of!(ScriptViewerBombOwnerView, position30),
            0x30
        );
        assert_eq!(
            core::mem::offset_of!(ScriptViewerBombOwnerView, collisionRadius),
            0x3c
        );
        assert_eq!(
            core::mem::offset_of!(ScriptViewerBombOwnerView, value40),
            0x40
        );
        assert_eq!(
            core::mem::offset_of!(ScriptViewerBombOwnerView, damageMode),
            0x44
        );
    }
}
