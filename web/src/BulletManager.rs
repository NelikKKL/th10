// Port of BulletManager.hpp (types, structs, globals, method declarations)
// plus the bodies from BulletManager.cpp (Deactivate, the transform updaters,
// UpdateBullets, BulletManagerUpdateCallback, SpawnSingleBullet and
// SpawnBulletPattern).
//
// Cross-module placeholders (see report for consolidation):
//   - Player / PlayerFloat3 / g_Player: Player.hpp is ported by another batch.
//     PlayerFloat3 is a layout-compatible 12-byte placeholder; Player is a
//     minimal view carrying only drawPosition (+0x3c0) used by bullet aiming.
//     Enemy.rs and Gui.rs currently carry their own partial copies.
//   - ItemManagerView / g_ItemManager: opaque placeholder with Spawn().
//   - AnmRenderManagerView::PreloadAnm and EnemySoundQueueView::QueueSoundCue
//     are added as new impl blocks here (AnmManager.rs/Gui.rs/Startup.rs do
//     not expose inherent versions yet). AnmFloat3View::FromAngleMagnitude,
//     AddNormalizeAngle, MarkLoadedVmsForDeletion, AllocateVm/AddVmVariant0,
//     Draw, CreateVmAtWorldVariant0 and QueueSoundSample now come from
//     AnmManager.rs / Gui.rs and are reused rather than duplicated.

use core::ffi::c_void;
use core::mem::MaybeUninit;
use core::ptr::{self, null_mut};

use crate::AnmManager::{
    g_AnmGameSpeed, g_AnmRenderManagerView, AddNormalizeAngle, AnmFloat3View, AnmLoadedView,
    AnmRenderManagerView, AnmVmTimerView, AnmVmView,
};
use crate::AnmVmId::AnmVmIdView;
use crate::AnmVmStartScript::AnmVmStartScript;
use crate::BulletRuntime::BulletUpdateRuntime;
use crate::BulletTransform::{
    BulletTransformKindView, BulletTransformPayloadView, BulletTransformRecordView,
    BULLET_TRANSFORM_ACCELERATE_POLAR, BULLET_TRANSFORM_ACCELERATE_VECTOR,
    BULLET_TRANSFORM_BOUNCE_ALL_EDGES, BULLET_TRANSFORM_BOUNCE_EXCEPT_BOTTOM,
    BULLET_TRANSFORM_BOUNCE_HORIZONTAL_ONLY, BULLET_TRANSFORM_CHANGE_DIRECTION_ABSOLUTE,
    BULLET_TRANSFORM_CHANGE_DIRECTION_AIMED, BULLET_TRANSFORM_CHANGE_DIRECTION_RELATIVE,
    BULLET_TRANSFORM_DECELERATE, BULLET_TRANSFORM_HOMING, BULLET_TRANSFORM_WRAP_X,
    BULLET_TRANSFORM_WRAP_Y,
};
use crate::Chain::{g_Chain, Chain, ChainElem};
use crate::EnemySoundQueue::EnemySoundQueueView;
use crate::GameErrorContext::g_GameErrorContext;
use crate::Rng::g_RngView;

// ---------------------------------------------------------------------------
// Player.hpp placeholders (Player.rs is another agent's batch)
// ---------------------------------------------------------------------------

// TODO(Player.hpp): PlayerFloat3 is defined in Player.hpp. Layout-compatible
// placeholder so bullet position/velocity keep their 12-byte storage; replace
// with crate::Player::PlayerFloat3 once Player.rs exists.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct PlayerFloat3 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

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

    // C++: AnmOpcodeVectorView::FromAngleMagnitude (identical polar helper
    // reused through reinterpret_cast on bullet velocity words).
    pub fn FromAngleMagnitude(&mut self, angle: f32, magnitude: f32) {
        self.x = (angle as f64).cos() as f32 * magnitude;
        self.y = (angle as f64).sin() as f32 * magnitude;
    }
}

// C++: struct PlayerFloat3Value : PlayerFloat3 (arithmetic result view).
pub type PlayerFloat3Value = PlayerFloat3;

impl core::ops::Sub for PlayerFloat3 {
    type Output = PlayerFloat3Value;
    fn sub(self, other: Self) -> Self::Output {
        PlayerFloat3::from_xyz(self.x - other.x, self.y - other.y, self.z - other.z)
    }
}

impl core::ops::Add for PlayerFloat3 {
    type Output = PlayerFloat3Value;
    fn add(self, other: Self) -> Self::Output {
        PlayerFloat3::from_xyz(self.x + other.x, self.y + other.y, self.z + other.z)
    }
}

impl core::ops::Mul<f32> for PlayerFloat3 {
    type Output = PlayerFloat3Value;
    fn mul(self, scale: f32) -> Self::Output {
        PlayerFloat3::from_xyz(self.x * scale, self.y * scale, self.z * scale)
    }
}

impl core::ops::SubAssign for PlayerFloat3 {
    fn sub_assign(&mut self, other: Self) {
        self.x -= other.x;
        self.y -= other.y;
        self.z -= other.z;
    }
}

// TODO(Player.hpp): minimal opaque Player view (Player.rs not ported yet).
// Only the drawPosition field (+0x3c0) read by bullet aiming is modelled; the
// leading bytes preserve the native offset of drawPosition.
#[repr(C)]
pub struct Player {
    pub unknown000: [u8; 0x3c0],
    pub drawPosition: PlayerFloat3,
}

impl Player {
    // Enemy.cpp 0x00426660: Player::AngleFromPosition.
    pub fn AngleFromPosition(&self, position: *const PlayerFloat3) -> f32 {
        let position = unsafe { &*position };
        let dx = self.drawPosition.x - position.x;
        let dy = self.drawPosition.y - position.y;
        if dy == 0.0f32 && dx == 0.0f32 {
            1.5707964f32
        } else {
            (dy as f64).atan2(dx as f64) as f32
        }
    }
}

pub static mut g_Player: *mut Player = null_mut();

// TODO(ItemManager.hpp): ItemManagerView is ported in a later gameplay batch.
// Opaque placeholder exposing the Spawn signature used by BulletCancelArea.cpp.
pub struct ItemManagerView;

impl ItemManagerView {
    pub fn Spawn(
        &mut self,
        position: *const AnmFloat3View,
        kind: i32,
        color: u32,
        angle: f32,
        magnitude: f32,
    ) -> i32 {
        let _ = (position, kind, color, angle, magnitude);
        todo!("ItemManager.cpp: ItemManagerView::Spawn not ported yet")
    }
}

pub static mut g_ItemManager: *mut ItemManagerView = null_mut();

// ---------------------------------------------------------------------------
// ProductData / extern globals used by the bullet code
// ---------------------------------------------------------------------------

// Real table contents decoded from ProductData.asm.
// 27 bullet types (indices 0..26); tables are padded with a trailing zero.
pub static mut g_BulletSpriteScriptBase: [i32; 28] = [
    0x00, 0x40, 0x50, 0x60, 0x70, 0x80, 0x90, 0xA0, 0xB0, 0xC0, 0xD0, 0xE0, 0x113, 0x11B,
    0x123, 0x12B, 0x133, 0x15B, 0x175, 0x13B, 0x143, 0x14B, 0x153, 0xF0, 0x30, 0x176, 0xF3,
    0x00,
];

pub static mut g_BulletCollisionSize: [f32; 28] = [
    4.0, 6.0, 6.0, 4.0, 4.0, 4.0, 4.0, 4.0, 4.0, 0.0, 4.0, 6.0, 10.0, 8.0, 8.0, 8.0, 8.0,
    28.0, 6.0, 10.0, 8.0, 8.0, 8.0, 6.0, 4.0, 6.0, 4.0, 0.0,
];

pub static mut g_BulletDrawBucket: [i32; 28] = [
    5, 3, 3, 4, 4, 4, 3, 4, 4, 4, 4, 3, 1, 2, 2, 2, 2, 0, 2, 2, 2, 1, 2, 3, 5, 2, 4, 0,
];

pub static mut g_BulletEffectMode: [i32; 27] = [
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 1, 1, 1, 2, 3, 1, 1, 1, 1, 0, 0, 4, 0,
];

pub static mut g_BulletEffectScriptByColor: [i32; 9] =
    [0x11, 0x15, 0x19, 0x1D, 0x21, 0x25, 0x29, 0x2F, 0x00];

pub static mut g_BulletCancelPaletteSmall: [u32; 16] = [
    0xFF808080, 0xFFFF1010, 0xFFFF1010, 0xFF801080, 0xFF801080, 0xFF1010FF, 0xFF1010FF,
    0xFF108080, 0xFF108080, 0xFF10FF10, 0xFF10FF10, 0xFF10FF10, 0xFF808010, 0xFF808010,
    0xFF808010, 0xFF808080,
];

pub static mut g_BulletCancelPaletteMedium: [u32; 8] = [
    0xFF808080, 0xFFFF1010, 0xFF801080, 0xFF1010FF, 0xFF108080, 0xFF10FF10, 0xFF808010,
    0xFF808080,
];

pub static mut g_BulletCancelPaletteLarge: [u32; 4] =
    [0xFFFF1010, 0xFF1010FF, 0xFF10FF10, 0xFF808010];

pub static mut g_BulletDrawWorldOffsetX: f32 = 224.0;
pub static mut g_BulletDrawWorldOffsetY: f32 = 16.0;
pub static mut g_BulletCullLeft: f32 = -192.0;
pub static mut g_BulletCullRight: f32 = 192.0;
pub static mut g_BulletCullTop: f32 = -64.0;
pub static mut g_BulletCullBottom: f32 = 448.0;

#[repr(C)]
pub struct BulletUpdateGateView {
    pub unknown000: [u8; 0x58],
    pub flags58: u32,
}

pub static mut g_BulletUpdateGate: *mut BulletUpdateGateView = null_mut();

// `extern void *g_EnemyBulletManager;` (ProductData).
pub static mut g_EnemyBulletManager: *mut c_void = null_mut();

// `extern BulletManagerView *g_ScriptViewerBullets;` (ProductData).
pub static mut g_ScriptViewerBullets: *mut BulletManagerView = null_mut();

// ProductData rdata_00046CF74 (Shift-JIS, decoded to UTF-8; C string was
// 0x47..0x0D 0x0A 0x00).
pub static g_GameOwnerBulletAnmErrorMessage: &str =
    "\u{6575}\u{5f3e}\u{30c7}\u{30fc}\u{30bf}\u{304c}\u{898b}\u{3064}\u{304b}\u{308a}\u{307e}\u{305b}\u{3093}\u{3002}\u{30c7}\u{30fc}\u{30bf}\u{304c}\u{58ca}\u{308c}\u{3066}\u{3044}\u{307e}\u{3059}\r\n";

// ---------------------------------------------------------------------------
// Header structs
// ---------------------------------------------------------------------------

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BulletExStateView {
    pub timer: AnmVmTimerView,
    pub value0: f32,
    // C++ anonymous union { float value1; int value1Bits; }; value1 is the
    // storage field, the bit alias is exposed through accessors.
    pub value1: f32,
    pub vector: AnmFloat3View,
    pub int0: i32,
    pub int1: i32,
    pub int2: i32,
}

impl BulletExStateView {
    pub fn new() -> Self {
        unsafe { MaybeUninit::zeroed().assume_init() }
    }

    pub fn value1Bits(&self) -> i32 {
        self.value1.to_bits() as i32
    }

    pub fn set_value1Bits(&mut self, value: i32) {
        self.value1 = f32::from_bits(value as u32);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BulletHomingStateView {
    pub timer: AnmVmTimerView,
    pub turnFactor: f32,
    pub targetAngleOffset: f32,
    pub unknown01C: [u8; 0x0c],
    pub durationFrames: i32,
    pub unknown02C: [u8; 0x08],
}

impl BulletHomingStateView {
    pub fn new() -> Self {
        unsafe { MaybeUninit::zeroed().assume_init() }
    }
}

#[repr(C)]
pub struct BulletSpawnDescriptorView {
    pub bulletType: i16,
    pub color: i16,
    pub position: PlayerFloat3,
    pub angle: f32,
    pub angleStep: f32,
    pub speed1: f32,
    pub speed2: f32,
    pub transforms: [BulletTransformRecordView; 18],
    pub laserStartOffset: f32,
    pub laserEndOffset: f32,
    pub laserStartLength: f32,
    pub laserWidth: f32,
    pub laserStartTime: i32,
    pub laserDuration: i32,
    pub laserDespawnDuration: i32,
    pub laserHitboxStartTime: i32,
    pub laserHitboxEndDelay: i32,
    pub count1: i16,
    pub count2: i16,
    pub aimMode: u16,
    pub unknown1FA: u16,
    pub transformFlags: u32,
    pub spawnSound: i32,
    pub transformSound: i32,
    pub transformStartIndex: i32,
    pub templateSprites: *mut c_void,
}

#[repr(C)]
pub struct BulletRuntimeView {
    pub flags: u32,
    pub cancelBehavior: i32,
    pub vm: AnmVmView,
    pub position: PlayerFloat3,
    pub velocity: PlayerFloat3,
    pub unknown3CC: [u8; 0x0c],
    pub speed: f32,
    pub unknown3DC: [u8; 0x08],
    // C++ anonymous union { float angle; int angleBits; }; angle is the
    // storage field, angleBits is exposed through accessors.
    pub angle: f32,
    pub unknown3E8: [u8; 0x08],
    pub collisionWidth: f32,
    pub collisionHeight: f32,
    pub stateTimer: AnmVmTimerView,
    pub activeTimer: AnmVmTimerView,
    pub ownerTag: i32,
    pub unknown424: [u8; 0x10],
    pub offscreenCullDelayFrames: i32,
    pub effectScript: i32,
    pub activeTransformFlags: u32,
    pub transformFlags: u32,
    pub unknown444: u16,
    pub state: u16,
    pub unknown448: [u8; 0x04],
    pub nextInDrawBucket: *mut BulletRuntimeView,
    pub unknown450: u32,
    pub value454: i32,
    pub transformSound: i32,
    pub transformIndex: i32,
    pub drawBucketIndex: i32,
    pub transforms: [BulletTransformRecordView; 18],
    pub exStates: [BulletExStateView; 9],
    pub unknown7E8: [u8; 0x02],
    pub bulletType: i16,
    pub color: i16,
    pub unknown7EE: [u8; 0x02],
}

impl BulletRuntimeView {
    pub fn angleBits(&self) -> i32 {
        self.angle.to_bits() as i32
    }

    pub fn set_angleBits(&mut self, value: i32) {
        self.angle = f32::from_bits(value as u32);
    }
}

#[repr(C)]
pub struct BulletManagerView {
    pub unknown000: [u8; 8],
    pub updateTask: *mut ChainElem,
    pub drawTask: *mut ChainElem,
    pub bulletCursor: *mut BulletRuntimeView,
    pub drawBucketHeads: [*mut BulletRuntimeView; 6],
    pub drawBucketTails: [*mut BulletRuntimeView; 6],
    pub cancelAreaCenter: AnmFloat3View,
    pub cancelAreaSize: AnmFloat3View,
    pub activeBulletCount: i32,
    pub bullets: [BulletRuntimeView; 2001],
    pub bulletAnm: *mut AnmLoadedView,
}

// Destructor body lives in ScriptViewerLifecycle.cpp; ported here because it
// belongs to the BulletManagerView type. Null guards keep headless tests safe.
impl Drop for BulletManagerView {
    fn drop(&mut self) {
        unsafe {
            let chain = g_Chain;
            let task = self.updateTask;
            if !task.is_null() && !chain.is_null() {
                let supervisor =
                    core::ptr::addr_of_mut!(crate::Main::g_MainSupervisorView);
                crate::Platform::EnterCriticalSection(&mut (*supervisor).criticalSections[0]);
                (*supervisor).criticalSectionLockCounts[0] =
                    (*supervisor).criticalSectionLockCounts[0].wrapping_add(1);
                (*chain).UnregisterElem(task);
                crate::Platform::LeaveCriticalSection(&mut (*supervisor).criticalSections[0]);
                (*supervisor).criticalSectionLockCounts[0] =
                    (*supervisor).criticalSectionLockCounts[0].wrapping_sub(1);
            }
            let task = self.drawTask;
            if !task.is_null() && !chain.is_null() {
                let supervisor =
                    core::ptr::addr_of_mut!(crate::Main::g_MainSupervisorView);
                crate::Platform::EnterCriticalSection(&mut (*supervisor).criticalSections[0]);
                (*supervisor).criticalSectionLockCounts[0] =
                    (*supervisor).criticalSectionLockCounts[0].wrapping_add(1);
                (*chain).UnregisterElem(task);
                crate::Platform::LeaveCriticalSection(&mut (*supervisor).criticalSections[0]);
                (*supervisor).criticalSectionLockCounts[0] =
                    (*supervisor).criticalSectionLockCounts[0].wrapping_sub(1);
            }
            if !g_AnmRenderManagerView.is_null() {
                (*g_AnmRenderManagerView).MarkLoadedVmsForDeletion(self.bulletAnm);
            }
            g_ScriptViewerBullets = null_mut();
        }
    }
}

// ---------------------------------------------------------------------------
// New impl blocks on types owned by other batches (see report for the list)
// ---------------------------------------------------------------------------

impl AnmRenderManagerView {
    // AnmManager.cpp: AnmRenderManagerView::PreloadAnm (not ported yet).
    // Startup.rs defines the same name through a local trait; this inherent
    // stub keeps `g_AnmRenderManagerView->PreloadAnm(...)` calls in the bullet
    // modules resolvable without importing that trait.
    pub fn PreloadAnm(&mut self, index: i32, path: &str) -> *mut AnmLoadedView {
        let _ = (index, path);
        todo!("AnmManager.cpp: AnmRenderManagerView::PreloadAnm not ported yet")
    }
}

impl EnemySoundQueueView {
    // EnemyEclDispatcher.cpp: EnemySoundQueueView::QueueSoundCue (not ported).
    // QueueSoundSample is provided by Gui.rs's shared placeholder impl.
    pub fn QueueSoundCue(&mut self, soundId: i32, positionX: f32) {
        let _ = (soundId, positionX);
        todo!("EnemyEclDispatcher.cpp: EnemySoundQueueView::QueueSoundCue not ported yet")
    }
}

// ---------------------------------------------------------------------------
// Math helpers (AnmManager.cpp: AddNormalizeAngle / BulletManager.cpp)
// ---------------------------------------------------------------------------

// AddNormalizeAngle is imported from crate::AnmManager (AnmManager.cpp
// 0x0044BC10), which is already ported there.

// Target 0x00408660. Returns the shortest signed angular difference between
// two already-normalized angles.
pub fn BulletAngleDifference(angle: f32, reference: f32) -> f32 {
    let mut difference = angle - reference;
    if difference > 3.1415927f32 {
        return angle - (reference + 6.2831855f32);
    }
    if reference - angle > 3.1415927f32 {
        difference = angle - (reference - 6.2831855f32);
    }
    difference
}

#[repr(C)]
pub struct BulletPositionView {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

impl BulletPositionView {
    // 0x00406160.
    pub fn IsOutsidePlayfield(&self, width: f32, height: f32) -> i32 {
        unsafe {
            let halfWidth = width * 0.5f32;
            if !(self.x + halfWidth <= g_BulletCullLeft)
                && !(self.x - halfWidth >= g_BulletCullRight)
            {
                let halfHeight = height * 0.5f32;
                if !(self.y + halfHeight <= g_BulletCullTop)
                    && !(self.y - halfHeight >= g_BulletCullBottom)
                {
                    return 0;
                }
            }
            1
        }
    }
}

#[repr(C)]
pub struct BulletWrapPositionView {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

impl BulletWrapPositionView {
    // Target 0x004061D0. Wrap transforms use the visible playfield top (Y=0)
    // rather than the wider -64 culling margin used by 0x00406160.
    pub fn IsOutsidePlayfield(&self, width: f32, height: f32) -> i32 {
        unsafe {
            let halfWidth = width * 0.5f32;
            if !(self.x + halfWidth <= g_BulletCullLeft)
                && !(self.x - halfWidth >= g_BulletCullRight)
            {
                let halfHeight = height * 0.5f32;
                if !(self.y + halfHeight <= 0.0f32)
                    && !(self.y - halfHeight >= g_BulletCullBottom)
                {
                    return 0;
                }
            }
            1
        }
    }
}

// ---------------------------------------------------------------------------
// BulletManager.cpp bodies
// ---------------------------------------------------------------------------

unsafe fn PlayerDrawPosition() -> PlayerFloat3 {
    if g_Player.is_null() {
        // TODO(Player.hpp): g_Player is created by the Player batch; zero
        // fallback keeps headless paths from dereferencing null.
        return PlayerFloat3::default();
    }
    (*g_Player).drawPosition
}

unsafe fn MainSoundQueue() -> *mut EnemySoundQueueView {
    core::ptr::addr_of_mut!(crate::Main::g_MainSoundOwner) as *mut EnemySoundQueueView
}

fn LookupI32(table: &[i32], index: i32) -> i32 {
    if index < 0 {
        return 0;
    }
    table.get(index as usize).copied().unwrap_or(0)
}

fn LookupF32(table: &[f32], index: i32) -> f32 {
    if index < 0 {
        return 0.0;
    }
    table.get(index as usize).copied().unwrap_or(0.0)
}

// Target 0x00405BE0. The retail helper receives the bullet in private EAX.
impl BulletRuntimeView {
    pub fn Deactivate(&mut self) {
        self.state = 0;
        self.stateTimer.SetCurrent(0);
        self.activeTimer.SetCurrent(0);
    }

    pub fn UpdateDeceleration(&mut self) {
        unsafe {
            let this = self as *mut BulletRuntimeView;
            let state = &mut (*this).exStates[0];
            if state.timer.current <= 16 {
                (*this).velocity.FromAngleMagnitude(
                    (*this).angle,
                    (5.0f32 - state.timer.subframe * 0.3125f32) + (*this).speed,
                );
            } else {
                (*this).activeTransformFlags ^= BULLET_TRANSFORM_DECELERATE;
            }
            state.timer.Tick();
        }
    }

    pub fn UpdateVectorAcceleration(&mut self) {
        unsafe {
            let this = self as *mut BulletRuntimeView;
            let state = &mut (*this).exStates[1];
            if state.timer.current >= state.int0 {
                (*this).activeTransformFlags &= !BULLET_TRANSFORM_ACCELERATE_VECTOR;
            } else {
                (*this).speed += g_AnmGameSpeed * state.value0;
                let acceleration = AnmFloat3View {
                    x: g_AnmGameSpeed * state.vector.x,
                    y: g_AnmGameSpeed * state.vector.y,
                    z: g_AnmGameSpeed * state.vector.z,
                };
                AddVectorAcceleration(&mut (*this).velocity, &acceleration);
                if (*this).velocity.x.abs() > 0.0001f32
                    || (*this).velocity.y.abs() > 0.0001f32
                {
                    (*this).angle = ((*this).velocity.y as f64)
                        .atan2((*this).velocity.x as f64) as f32;
                }
            }
            state.timer.Tick();
        }
    }

    pub fn UpdatePolarAcceleration(&mut self) {
        unsafe {
            let this = self as *mut BulletRuntimeView;
            let state = &mut (*this).exStates[2];
            if state.timer.current >= state.int0 {
                (*this).activeTransformFlags &= !BULLET_TRANSFORM_ACCELERATE_POLAR;
            } else {
                (*this).angle =
                    AddNormalizeAngle((*this).angle, g_AnmGameSpeed * state.value1);
                (*this).speed += g_AnmGameSpeed * state.value0;
                (*this)
                    .velocity
                    .FromAngleMagnitude((*this).angle, (*this).speed);
            }
            state.timer.Tick();
        }
    }

    // Targets 0x00407780 and 0x004078E0. Both operate on transform state 3.
    pub fn UpdateRelativeDirectionChange(&mut self) {
        unsafe {
            let this = self as *mut BulletRuntimeView;
            let state = &mut (*this).exStates[3];
            let mut nextSpeed: f32;

            if state.timer.current >= state.int0 {
                if (*this).transformSound >= 0 {
                    (*MainSoundQueue()).QueueSoundSample((*this).transformSound, 0);
                }
                state.int2 = state.int2.wrapping_add(1);
                if state.int2 >= state.int1 {
                    (*this).activeTransformFlags &=
                        !BULLET_TRANSFORM_CHANGE_DIRECTION_RELATIVE;
                }
                (*this).angle += state.value1;
                (*this).speed = state.value0;
                nextSpeed = (*this).speed;
                state.timer.SetCurrent(0);
            } else {
                nextSpeed = (*this).speed;
                nextSpeed -= (nextSpeed * state.timer.subframe) / (state.int0 as f32);
            }

            (*this)
                .velocity
                .FromAngleMagnitude((*this).angle, nextSpeed);
            state.timer.Tick();
        }
    }

    pub fn UpdateAbsoluteDirectionChange(&mut self) {
        unsafe {
            let this = self as *mut BulletRuntimeView;
            let state = &mut (*this).exStates[3];
            let duration = state.int0;
            let magnitude: f32;

            if state.timer.current >= duration {
                if (*this).transformSound >= 0 {
                    (*MainSoundQueue()).QueueSoundSample((*this).transformSound, 0);
                }
                // Preserve the native word wrap before the signed limit comparison.
                state.int2 = (state.int2 as u32).wrapping_add(1) as i32;
                if state.int2 >= state.int1 {
                    (*this).activeTransformFlags &=
                        !BULLET_TRANSFORM_CHANGE_DIRECTION_ABSOLUTE;
                }
                (*this).angle = state.value1;
                let nextSpeed = state.value0;
                (*this).speed = nextSpeed;
                let initialFlags = state.timer.flags;
                magnitude = nextSpeed;
                if (initialFlags & 1u32) == 0 {
                    state.timer.current = 0;
                    state.timer.previous = -999999;
                    state.timer.subframe = 0.0f32;
                    state.timer.scale =
                        core::ptr::addr_of_mut!(crate::AnmManager::g_AnmGameSpeed);
                    state.timer.flags = initialFlags | 1u32;
                }
                state.timer.current = 0;
                state.timer.subframe = 0.0f32;
                state.timer.previous = -1;
            } else {
                let initialSpeed = (*this).speed;
                magnitude = initialSpeed - initialSpeed * state.timer.subframe / (duration as f32);
            }
            (*this).velocity.FromAngleMagnitude((*this).angle, magnitude);
            state.timer.Tick();
        }
    }

    pub fn UpdateAimedDirectionChange(&mut self) {
        unsafe {
            let this = self as *mut BulletRuntimeView;
            let state = &mut (*this).exStates[3];
            let mut nextSpeed: f32;

            if state.timer.current >= state.int0 {
                if (*this).transformSound >= 0 {
                    (*MainSoundQueue()).QueueSoundSample((*this).transformSound, 0);
                }
                state.int2 = state.int2.wrapping_add(1);
                if state.int2 >= state.int1 {
                    (*this).activeTransformFlags &= !BULLET_TRANSFORM_CHANGE_DIRECTION_AIMED;
                }

                let playerPosition = PlayerDrawPosition();
                let dx = playerPosition.x - (*this).position.x;
                let dy = playerPosition.y - (*this).position.y;
                let aimedAngle = if dy == 0.0f32 && dx == 0.0f32 {
                    1.5707964f32
                } else {
                    (dy as f64).atan2(dx as f64) as f32
                };

                (*this).angle = AddNormalizeAngle(aimedAngle, state.value1);
                (*this).speed = state.value0;
                nextSpeed = (*this).speed;
                state.timer.SetCurrent(0);
            } else {
                nextSpeed = (*this).speed;
                nextSpeed -= (nextSpeed * state.timer.subframe) / (state.int0 as f32);
            }

            (*this)
                .velocity
                .FromAngleMagnitude((*this).angle, nextSpeed);
            state.timer.Tick();
        }
    }

    // Target 0x00407BE0.
    pub fn UpdateBoundaryBounce(&mut self) {
        unsafe {
            let this = self as *mut BulletRuntimeView;
            let state = &mut (*this).exStates[4];

            if (*this).position.x <= g_BulletCullLeft
                || (*this).position.x >= g_BulletCullRight
                || (*this).position.y <= 0.0f32
                || (*this).position.y >= g_BulletCullBottom
            {
                let soundId = (*this).transformSound;
                let mut bounced: i32 = 0;

                if soundId >= 0 {
                    (*MainSoundQueue()).QueueSoundSample(soundId, 0);
                }

                if (*this).position.x < g_BulletCullLeft
                    || (*this).position.x >= g_BulletCullRight
                {
                    (*this).angle = AddNormalizeAngle(-(*this).angle - 3.1415927f32, 0.0f32);
                    bounced = 1;
                    if (*this).position.x < g_BulletCullLeft {
                        (*this).position.x = -384.0f32 - (*this).position.x;
                    } else {
                        (*this).position.x = 384.0f32 - (*this).position.x;
                    }
                }

                if ((*this).activeTransformFlags & BULLET_TRANSFORM_BOUNCE_HORIZONTAL_ONLY)
                    == 0
                    && ((*this).position.y < 0.0f32
                        || ((*this).position.y >= g_BulletCullBottom
                            && ((*this).activeTransformFlags
                                & BULLET_TRANSFORM_BOUNCE_ALL_EDGES)
                                != 0))
                {
                    bounced = 1;
                    (*this).angle = -(*this).angle;
                    if (*this).position.y < 0.0f32 {
                        (*this).position.y = -(*this).position.y;
                    } else {
                        (*this).position.y =
                            (g_BulletCullBottom - (*this).position.y) + g_BulletCullBottom;
                    }
                }

                if state.value0 > -990.0f32 {
                    (*this).speed = state.value0;
                }

                (*this)
                    .velocity
                    .FromAngleMagnitude((*this).angle, (*this).speed);

                if bounced != 0 {
                    state.int0 = state.int0.wrapping_add(1);
                }
                if state.int0 >= state.int1 {
                    (*this).activeTransformFlags &= !(BULLET_TRANSFORM_BOUNCE_ALL_EDGES
                        | BULLET_TRANSFORM_BOUNCE_EXCEPT_BOTTOM
                        | BULLET_TRANSFORM_BOUNCE_HORIZONTAL_ONLY);
                }
            }
        }
    }

    // Target 0x00407DA0.
    pub fn UpdateHorizontalWrap(&mut self) {
        unsafe {
            let this = self as *mut BulletRuntimeView;
            let sprite = (*this).vm.loadedSprite;
            if sprite.is_null() {
                // C++ dereferences sprite->width/height here; caller only
                // invokes this when vm.loadedSprite != NULL.
                return;
            }
            let outside = (*(&(*this).position as *const PlayerFloat3
                as *const BulletWrapPositionView))
                .IsOutsidePlayfield((*sprite).width, (*sprite).height);
            if outside == 0 {
                return;
            }

            if (*this).position.x < g_BulletCullLeft {
                (*this).position.x += (*sprite).width + 384.0f32;
                (*this).exStates[6].timer.Add(-1.0f32);
                if (*this).transformSound >= 0 {
                    (*MainSoundQueue()).QueueSoundSample((*this).transformSound, 0);
                }
            } else if (*this).position.x > g_BulletCullRight {
                (*this).position.x -= (*sprite).width + 384.0f32;
                (*this).exStates[6].timer.Add(-1.0f32);
                if (*this).transformSound >= 0 {
                    (*MainSoundQueue()).QueueSoundSample((*this).transformSound, 0);
                }
            }

            if (*this).exStates[6].timer.current <= 0 {
                (*this).activeTransformFlags ^= BULLET_TRANSFORM_WRAP_X;
            }
        }
    }

    // Target 0x00407E40.
    pub fn UpdateVerticalWrap(&mut self) {
        unsafe {
            let this = self as *mut BulletRuntimeView;
            let sprite = (*this).vm.loadedSprite;
            if sprite.is_null() {
                return;
            }
            let outside = (*(&(*this).position as *const PlayerFloat3
                as *const BulletWrapPositionView))
                .IsOutsidePlayfield((*sprite).width, (*sprite).height);
            if outside == 0 {
                return;
            }

            let y = (*this).position.y;
            if y < 0.0f32 {
                (*this).position.y += (*sprite).height + g_BulletCullBottom;
                (*this).exStates[7].timer.Add(-1.0f32);
                if (*this).transformSound >= 0 {
                    (*MainSoundQueue()).QueueSoundSample((*this).transformSound, 0);
                }
            } else if y > g_BulletCullBottom {
                (*this).position.y -= (*sprite).height + g_BulletCullBottom;
                (*this).exStates[7].timer.Add(-1.0f32);
                if (*this).transformSound >= 0 {
                    (*MainSoundQueue()).QueueSoundSample((*this).transformSound, 0);
                }
            }

            if (*this).exStates[7].timer.current <= 0 {
                (*this).activeTransformFlags ^= BULLET_TRANSFORM_WRAP_Y;
            }
        }
    }

    // Target 0x00407EF0.
    pub fn UpdateHoming(&mut self) {
        unsafe {
            let this = self as *mut BulletRuntimeView;
            let state = &mut *(&mut (*this).exStates[8] as *mut BulletExStateView
                as *mut BulletHomingStateView);

            if state.timer.current >= state.durationFrames {
                (*this).activeTransformFlags &= !BULLET_TRANSFORM_HOMING;
            } else {
                let playerPosition = PlayerDrawPosition();
                let dx = playerPosition.x - (*this).position.x;
                let dy = playerPosition.y - (*this).position.y;
                let aimedAngle = if dy == 0.0f32 && dx == 0.0f32 {
                    1.5707964f32
                } else {
                    (dy as f64).atan2(dx as f64) as f32
                };

                (*this).angle = AddNormalizeAngle(
                    (*this).angle,
                    BulletAngleDifference(
                        AddNormalizeAngle(state.targetAngleOffset, aimedAngle),
                        (*this).angle,
                    ) * state.turnFactor
                        * g_AnmGameSpeed,
                );
                (*this)
                    .velocity
                    .FromAngleMagnitude((*this).angle, (*this).speed);
            }

            state.timer.Tick();
        }
    }
}

fn AddVectorAcceleration<'a>(
    velocity: &'a mut PlayerFloat3,
    acceleration: &AnmFloat3View,
) -> &'a mut PlayerFloat3 {
    velocity.x += acceleration.x;
    velocity.y += acceleration.y;
    velocity.z += acceleration.z;
    velocity
}

// Target 0x004065C0.
impl BulletManagerView {
    pub fn UpdateBullets(&mut self) -> i32 {
        unsafe {
            let this = self as *mut BulletManagerView;
            (*this).activeBulletCount = 0;
            for bucket in 0..6 {
                (*this).drawBucketHeads[bucket] = null_mut();
                (*this).drawBucketTails[bucket] = null_mut();
            }

            let base = (*this).bullets.as_mut_ptr();
            for i in 0..2000 {
                let bullet = base.add(i);
                if (*bullet).state == 0 {
                    continue;
                }

                let updateGate = g_BulletUpdateGate;
                if updateGate.is_null()
                    || ((*updateGate).flags58 & 0x00000002u32) == 0
                    || ((*updateGate).flags58 & 0x00000400u32) == 0
                {
                    if BulletUpdateRuntime(bullet) != 0 {
                        continue;
                    }
                }

                let bucket = (*bullet).drawBucketIndex;
                if bucket < 0 || bucket >= 6 {
                    // Native indexes the bucket arrays unchecked; guard the
                    // script-derived bucket index to keep Rust memory-safe.
                    continue;
                }
                let bucket = bucket as usize;
                if !(*this).drawBucketHeads[bucket].is_null() {
                    (*(*this).drawBucketTails[bucket]).nextInDrawBucket = bullet;
                } else {
                    (*this).drawBucketHeads[bucket] = bullet;
                }
                (*this).drawBucketTails[bucket] = bullet;
                (*bullet).nextInDrawBucket = null_mut();
                (*this).activeBulletCount += 1;

                // Original stateTimer increment is a native 32-bit word, even
                // when the signed counter reaches INT_MAX.
                let timer = &mut (*bullet).stateTimer;
                timer.previous = timer.current;
                let scale = if timer.scale.is_null() {
                    1.0f32
                } else {
                    *timer.scale
                };
                if scale > 0.99f32 && scale < 1.01f32 {
                    timer.current = timer.current.wrapping_add(1);
                    timer.subframe += 1.0f32;
                } else {
                    let nextSubframe = timer.subframe + scale;
                    timer.subframe = nextSubframe;
                    timer.current = nextSubframe as i32;
                }
            }
            1
        }
    }
}

// Target 0x00406770. Registered as the BulletManager calc-chain callback.
pub unsafe extern "C" fn BulletManagerUpdateCallback(arg: *mut c_void) -> i32 {
    let manager = arg as *mut BulletManagerView;
    let updateGate = g_BulletUpdateGate;
    if !updateGate.is_null() {
        let flags = (*updateGate).flags58;
        if (((flags >> 2) | flags) & 1u32) != 0 {
            return 1;
        }
    }
    if manager.is_null() {
        return 1;
    }
    (*manager).UpdateBullets()
}

// ---------------------------------------------------------------------------
// SpawnSingleBullet / SpawnBulletPattern (BulletManager.cpp)
// ---------------------------------------------------------------------------

impl BulletSpawnDescriptorView {
    pub unsafe fn SpawnSingleBullet(
        &mut self,
        manager: *mut BulletManagerView,
        index1: i32,
        index2: i32,
        angleToPlayer: f32,
    ) -> i32 {
        if manager.is_null() {
            return 1;
        }
        let bulletsBase = (*manager).bullets.as_mut_ptr();
        let mut bullet = (*manager).bulletCursor;
        if bullet.is_null() {
            bullet = bulletsBase;
        }
        let mut scanned: i32 = 0;
        while scanned < 2000 {
            if (*bullet).state == 0 {
                break;
            }
            bullet = bullet.add(1);
            if (*bullet).state == 5 {
                bullet = bulletsBase;
            }
            scanned += 1;
        }
        if scanned >= 2000 {
            return 1;
        }

        let mut angle = 0.0f32;
        let mut speed: f32;
        if self.count2 > 1 {
            speed = self.speed1
                - (self.speed1 - self.speed2) * (index2 as f32) / (self.count2 as f32);
        } else {
            speed = self.speed1;
        }

        match self.aimMode {
            0 | 1 => {
                // Retail LEA EAX,[ECX+1] uses the low 32-bit word before the
                // original signed rounding/division of an odd spawn index.
                if (self.count1 & 1) != 0 {
                    let nextIndexBits = (index1 as u32).wrapping_add(1u32);
                    let nextIndex = nextIndexBits as i32;
                    angle += ((nextIndex / 2) as f32) * self.angleStep;
                } else {
                    angle += ((index1 / 2) as f32) * self.angleStep
                        + self.angleStep * 0.5f32;
                }
                if (index1 & 1) != 0 {
                    angle *= -1.0f32;
                }
                if self.aimMode == 0 {
                    angle += angleToPlayer;
                }
                angle += self.angle;
            }

            2 => {
                angle = angleToPlayer;
                angle += (index1 as f32) * 6.2831855f32 / (self.count1 as f32);
                angle += (index2 as f32) * self.angleStep + self.angle;
            }

            3 => {
                angle += (index1 as f32) * 6.2831855f32 / (self.count1 as f32);
                angle += (index2 as f32) * self.angleStep + self.angle;
            }

            4 => {
                angle = angleToPlayer;
                angle += 3.1415927f32 / (self.count1 as f32);
                angle += (index1 as f32) * 6.2831855f32 / (self.count1 as f32);
                angle += (index2 as f32) * self.angleStep;
                angle += self.angle;
            }

            5 => {
                angle += 3.1415927f32 / (self.count1 as f32);
                angle += (index1 as f32) * 6.2831855f32 / (self.count1 as f32);
                angle += (index2 as f32) * self.angleStep;
                angle += self.angle;
            }

            6 => {
                angle = self.angle - self.angleStep;
                angle *= (*core::ptr::addr_of_mut!(g_RngView)).GetRandomF32();
                angle += self.angleStep;
            }

            7 => {
                speed = self.speed1 - self.speed2;
                speed *= (*core::ptr::addr_of_mut!(g_RngView)).GetRandomF32();
                speed += self.speed2;
                angle += (index1 as f32) * 6.2831855f32 / (self.count1 as f32);
                angle += (index2 as f32) * self.angleStep + self.angle;
            }

            8 => {
                angle = self.angle - self.angleStep;
                angle *= (*core::ptr::addr_of_mut!(g_RngView)).GetRandomF32();
                angle += self.angleStep;
                speed = self.speed1 - self.speed2;
                speed *= (*core::ptr::addr_of_mut!(g_RngView)).GetRandomF32();
                speed += self.speed2;
            }

            _ => {}
        }

        (*bullet).flags |= 1u32;
        (*bullet).state = 1;
        (*bullet).stateTimer.SetCurrent(0);
        (*bullet).activeTimer.SetCurrent(0);
        (*bullet).speed = speed;
        (*bullet).angle = AddNormalizeAngle(angle, 0.0f32);
        (*bullet).position = self.position;
        (*bullet).position.z = 0.1f32;
        (*bullet)
            .velocity
            .FromAngleMagnitude(angle, speed);

        (*bullet).activeTransformFlags = self.transformFlags;
        (*bullet).color = self.color;
        (*bullet).bulletType = self.bulletType;
        (*bullet).flags = ((*bullet).flags & !0x0cu32) | 2u32;
        (*bullet).value454 = 0;

        let bulletType = self.bulletType as i32;
        let color = self.color as i32;
        let spriteScript = LookupI32(&g_BulletSpriteScriptBase, bulletType)
            .wrapping_add(color);
        AnmVmStartScript(
            (*manager).bulletAnm,
            &mut (*bullet).vm as *mut AnmVmView,
            spriteScript,
        );

        match LookupI32(&g_BulletEffectMode, bulletType) {
            0 => (*bullet).effectScript = color * 2 + 0x11,
            1 => {
                (*bullet).effectScript = LookupI32(&g_BulletEffectScriptByColor, color);
            }
            2 => (*bullet).effectScript = -1,
            3 => (*bullet).effectScript = 0x1d,
            4 => (*bullet).effectScript = 0x13,
            _ => {}
        }

        (*bullet).drawBucketIndex = LookupI32(&g_BulletDrawBucket, bulletType);
        (*bullet).transformSound = self.transformSound;
        (*bullet).offscreenCullDelayFrames = 10;
        (*bullet).collisionHeight = LookupF32(&g_BulletCollisionSize, bulletType);
        (*bullet).collisionWidth = (*bullet).collisionHeight;

        let transformFlags = self.transformFlags;
        if (transformFlags & 2u32) != 0 {
            (*bullet).vm.pendingInterrupt = 7;
            (*bullet).state = 2;
            (*bullet).position = (*bullet).position - (*bullet).velocity * 4.0f32;
        } else if (transformFlags & 4u32) != 0 {
            (*bullet).vm.pendingInterrupt = 8;
            (*bullet).state = 2;
            (*bullet).position = (*bullet).position - (*bullet).velocity * 4.0f32;
        } else if (transformFlags & 8u32) != 0 {
            (*bullet).vm.pendingInterrupt = 9;
            (*bullet).state = 2;
            (*bullet).position = (*bullet).position - (*bullet).velocity * 4.0f32;
        } else {
            (*bullet).vm.pendingInterrupt = 2;
        }

        (*bullet).transforms = self.transforms;
        (*bullet).transformFlags = self.transformFlags;
        (*bullet).activeTransformFlags = 0;
        (*bullet).transformIndex = self.transformStartIndex;
        (*bullet).AdvanceTransformProgram();
        let _ = crate::AnmManager::AnmRenderManagerView::ExecuteScript(
            &mut (*bullet).vm as *mut AnmVmView,
        );

        // Advance the cursor past the new bullet, wrapping to the first slot
        // when the next one is the end-of-pool sentinel.
        bullet = bullet.add(1);
        if (*bullet).state == 5 {
            (*manager).bulletCursor = bulletsBase;
        } else {
            (*manager).bulletCursor = bullet;
        }
        0
    }
}

pub unsafe fn SpawnBulletPattern(
    manager: *mut BulletManagerView,
    descriptor: *mut BulletSpawnDescriptorView,
) -> i32 {
    if manager.is_null() || descriptor.is_null() {
        return 0;
    }
    let playerPosition = PlayerDrawPosition();
    let dx = playerPosition.x - (*descriptor).position.x;
    let dy = playerPosition.y - (*descriptor).position.y;

    let angleToPlayer = if dy == 0.0f32 && dx == 0.0f32 {
        1.5707964f32
    } else {
        (dy as f64).atan2(dx as f64) as f32
    };

    let count2 = (*descriptor).count2;
    let count1 = (*descriptor).count1;
    'doneSpawning: for index2 in 0..count2 {
        for index1 in 0..count1 {
            if (*descriptor).SpawnSingleBullet(manager, index1 as i32, index2 as i32, angleToPlayer)
                != 0
            {
                break 'doneSpawning;
            }
        }
    }

    if ((*descriptor).transformFlags & 0x200u32) != 0 {
        (*MainSoundQueue())
            .QueueSoundCue((*descriptor).spawnSound, (*descriptor).position.x);
    }
    0
}

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn player_float3_arithmetic_and_polar() {
        assert_eq!(core::mem::size_of::<PlayerFloat3>(), 0x0c);
        let a = PlayerFloat3::from_xyz(1.0, 2.0, 3.0);
        let b = PlayerFloat3::from_xyz(0.5, 0.5, 0.5);
        assert_eq!(a - b, PlayerFloat3::from_xyz(0.5, 1.5, 2.5));
        assert_eq!(a + b, PlayerFloat3::from_xyz(1.5, 2.5, 3.5));
        assert_eq!(a * 2.0, PlayerFloat3::from_xyz(2.0, 4.0, 6.0));
        let mut c = a;
        c -= b;
        assert_eq!(c, PlayerFloat3::from_xyz(0.5, 1.5, 2.5));

        let mut v = PlayerFloat3::from_xyz(0.0, 0.0, 7.0);
        v.FromAngleMagnitude(0.0, 2.0);
        assert!((v.x - 2.0).abs() < 1e-5);
        assert!(v.y.abs() < 1e-5);
        assert_eq!(v.z, 7.0);
        v.FromAngleMagnitude(core::f32::consts::FRAC_PI_2, 3.0);
        assert!(v.x.abs() < 1e-5);
        assert!((v.y - 3.0).abs() < 1e-5);
    }

    #[test]
    fn anm_float3_from_angle_magnitude() {
        let mut v = AnmFloat3View::from_xyz(0.0, 0.0, 5.0);
        v.FromAngleMagnitude(core::f32::consts::PI, 2.0);
        assert!((v.x + 2.0).abs() < 1e-5);
        assert!(v.y.abs() < 1e-5);
        assert_eq!(v.z, 5.0);
    }

    #[test]
    fn add_normalize_angle_wraps_into_pi_interval() {
        let a = AddNormalizeAngle(0.0, 4.0);
        assert!((a - (4.0 - 6.2831855)).abs() < 1e-5);
        let b = AddNormalizeAngle(0.0, -4.0);
        assert!((b - (-4.0 + 6.2831855)).abs() < 1e-5);
        assert_eq!(AddNormalizeAngle(0.5, 0.25), 0.75);
        // Large wrap still lands inside [-pi, pi].
        let c = AddNormalizeAngle(0.0, 100.0);
        assert!(c >= -3.1415927 && c <= 3.1415927);
    }

    #[test]
    fn angle_difference_shortest_signed() {
        assert!((BulletAngleDifference(0.5, 0.25) - 0.25).abs() < 1e-6);
        let d = BulletAngleDifference(3.0, -3.0);
        assert!((d - (3.0 - (-3.0 + 6.2831855))).abs() < 1e-5);
        let e = BulletAngleDifference(-3.0, 3.0);
        assert!((e - (-3.0 - (3.0 - 6.2831855))).abs() < 1e-5);
    }

    #[test]
    fn bullet_views_layout_and_accessors() {
        let mut ex = BulletExStateView::new();
        ex.value1 = 1.0f32;
        assert_eq!(ex.value1Bits(), 0x3f80_0000);
        ex.set_value1Bits(0x4000_0000);
        assert_eq!(ex.value1, 2.0);

        let mut bullet: BulletRuntimeView = unsafe { MaybeUninit::zeroed().assume_init() };
        bullet.angle = 1.0f32;
        assert_eq!(bullet.angleBits(), 0x3f80_0000);
        bullet.set_angleBits(0x4040_0000);
        assert_eq!(bullet.angle, 3.0);

        assert_eq!(core::mem::size_of::<BulletUpdateGateView>(), 0x5c);
        assert_eq!(core::mem::offset_of!(BulletUpdateGateView, flags58), 0x58);
    }

    #[test]
    fn bullet_tables_match_product_data() {
        unsafe {
            assert_eq!(g_BulletSpriteScriptBase.len(), 28);
            assert_eq!(g_BulletSpriteScriptBase[0], 0);
            assert_eq!(g_BulletSpriteScriptBase[1], 0x40);
            assert_eq!(g_BulletSpriteScriptBase[12], 0x113);
            assert_eq!(g_BulletSpriteScriptBase[18], 0x175);
            assert_eq!(g_BulletSpriteScriptBase[26], 0xF3);

            assert_eq!(g_BulletCollisionSize[0], 4.0);
            assert_eq!(g_BulletCollisionSize[1], 6.0);
            assert_eq!(g_BulletCollisionSize[17], 28.0);
            assert_eq!(g_BulletCollisionSize[26], 4.0);

            assert_eq!(g_BulletDrawBucket[0], 5);
            assert_eq!(g_BulletDrawBucket[17], 0);
            assert_eq!(g_BulletDrawBucket[26], 4);

            assert_eq!(g_BulletEffectMode[0], 0);
            assert_eq!(g_BulletEffectMode[12], 1);
            assert_eq!(g_BulletEffectMode[17], 2);
            assert_eq!(g_BulletEffectMode[18], 3);
            assert_eq!(g_BulletEffectMode[25], 4);
            assert_eq!(g_BulletEffectMode[26], 0);

            assert_eq!(g_BulletEffectScriptByColor[0], 0x11);
            assert_eq!(g_BulletEffectScriptByColor[7], 0x2F);

            assert_eq!(g_BulletCancelPaletteSmall[0], 0xFF808080);
            assert_eq!(g_BulletCancelPaletteMedium.len(), 8);
            assert_eq!(g_BulletCancelPaletteLarge[0], 0xFFFF1010);

            assert_eq!(g_BulletDrawWorldOffsetX, 224.0);
            assert_eq!(g_BulletDrawWorldOffsetY, 16.0);
            assert_eq!(g_BulletCullLeft, -192.0);
            assert_eq!(g_BulletCullRight, 192.0);
            assert_eq!(g_BulletCullTop, -64.0);
            assert_eq!(g_BulletCullBottom, 448.0);
        }
    }

    #[test]
    fn outside_playfield_views() {
        let pos = BulletPositionView {
            x: 0.0,
            y: 100.0,
            z: 0.0,
        };
        assert_eq!(pos.IsOutsidePlayfield(8.0, 8.0), 0);
        let far = BulletPositionView {
            x: 500.0,
            y: 100.0,
            z: 0.0,
        };
        assert_eq!(far.IsOutsidePlayfield(8.0, 8.0), 1);
        let above = BulletWrapPositionView {
            x: 0.0,
            y: -100.0,
            z: 0.0,
        };
        assert_eq!(above.IsOutsidePlayfield(8.0, 8.0), 1);
    }

    #[cfg(target_pointer_width = "32")]
    #[test]
    fn bullet_struct_layout_matches_native_32bit() {
        assert_eq!(core::mem::size_of::<BulletExStateView>(), 0x34);
        assert_eq!(core::mem::offset_of!(BulletExStateView, value0), 0x14);
        assert_eq!(core::mem::offset_of!(BulletExStateView, value1), 0x18);
        assert_eq!(core::mem::offset_of!(BulletExStateView, vector), 0x1c);
        assert_eq!(core::mem::offset_of!(BulletExStateView, int0), 0x28);

        assert_eq!(core::mem::size_of::<BulletHomingStateView>(), 0x34);
        assert_eq!(core::mem::offset_of!(BulletHomingStateView, turnFactor), 0x14);
        assert_eq!(
            core::mem::offset_of!(BulletHomingStateView, targetAngleOffset),
            0x18
        );
        assert_eq!(
            core::mem::offset_of!(BulletHomingStateView, durationFrames),
            0x28
        );

        assert_eq!(core::mem::size_of::<BulletSpawnDescriptorView>(), 0x210);
        assert_eq!(
            core::mem::offset_of!(BulletSpawnDescriptorView, transforms),
            0x20
        );
        assert_eq!(
            core::mem::offset_of!(BulletSpawnDescriptorView, count1),
            0x1f4
        );
        assert_eq!(
            core::mem::offset_of!(BulletSpawnDescriptorView, transformFlags),
            0x1fc
        );
        assert_eq!(
            core::mem::offset_of!(BulletSpawnDescriptorView, transformStartIndex),
            0x208
        );

        assert_eq!(core::mem::size_of::<BulletRuntimeView>(), 0x7f0);
        assert_eq!(core::mem::offset_of!(BulletRuntimeView, vm), 0x008);
        assert_eq!(core::mem::offset_of!(BulletRuntimeView, position), 0x3b4);
        assert_eq!(core::mem::offset_of!(BulletRuntimeView, velocity), 0x3c0);
        assert_eq!(core::mem::offset_of!(BulletRuntimeView, speed), 0x3d8);
        assert_eq!(core::mem::offset_of!(BulletRuntimeView, angle), 0x3e4);
        assert_eq!(
            core::mem::offset_of!(BulletRuntimeView, collisionWidth),
            0x3f0
        );
        assert_eq!(
            core::mem::offset_of!(BulletRuntimeView, collisionHeight),
            0x3f4
        );
        assert_eq!(core::mem::offset_of!(BulletRuntimeView, stateTimer), 0x3f8);
        assert_eq!(core::mem::offset_of!(BulletRuntimeView, activeTimer), 0x40c);
        assert_eq!(core::mem::offset_of!(BulletRuntimeView, ownerTag), 0x420);
        assert_eq!(
            core::mem::offset_of!(BulletRuntimeView, offscreenCullDelayFrames),
            0x434
        );
        assert_eq!(
            core::mem::offset_of!(BulletRuntimeView, effectScript),
            0x438
        );
        assert_eq!(
            core::mem::offset_of!(BulletRuntimeView, activeTransformFlags),
            0x43c
        );
        assert_eq!(
            core::mem::offset_of!(BulletRuntimeView, transformFlags),
            0x440
        );
        assert_eq!(
            core::mem::offset_of!(BulletRuntimeView, nextInDrawBucket),
            0x44c
        );
        assert_eq!(core::mem::offset_of!(BulletRuntimeView, state), 0x446);
        assert_eq!(
            core::mem::offset_of!(BulletRuntimeView, transformSound),
            0x458
        );
        assert_eq!(
            core::mem::offset_of!(BulletRuntimeView, transformIndex),
            0x45c
        );
        assert_eq!(
            core::mem::offset_of!(BulletRuntimeView, drawBucketIndex),
            0x460
        );
        assert_eq!(
            core::mem::offset_of!(BulletRuntimeView, transforms),
            0x464
        );
        assert_eq!(core::mem::offset_of!(BulletRuntimeView, exStates), 0x614);
        assert_eq!(
            core::mem::offset_of!(BulletRuntimeView, bulletType),
            0x7ea
        );
        assert_eq!(core::mem::offset_of!(BulletRuntimeView, color), 0x7ec);

        assert_eq!(core::mem::size_of::<BulletManagerView>(), 0x3e0b54);
        assert_eq!(core::mem::offset_of!(BulletManagerView, bulletCursor), 0x10);
        assert_eq!(
            core::mem::offset_of!(BulletManagerView, drawBucketHeads),
            0x14
        );
        assert_eq!(
            core::mem::offset_of!(BulletManagerView, drawBucketTails),
            0x2c
        );
        assert_eq!(
            core::mem::offset_of!(BulletManagerView, cancelAreaCenter),
            0x44
        );
        assert_eq!(
            core::mem::offset_of!(BulletManagerView, cancelAreaSize),
            0x50
        );
        assert_eq!(
            core::mem::offset_of!(BulletManagerView, activeBulletCount),
            0x5c
        );
        assert_eq!(core::mem::offset_of!(BulletManagerView, bullets), 0x60);
        assert_eq!(
            core::mem::offset_of!(BulletManagerView, bulletAnm),
            0x3e0b50
        );
    }
}
