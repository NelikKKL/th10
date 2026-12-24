// Port of Enemy.hpp (all view types, enums, constants, inline methods,
// aliases and extern globals).
//
// Out-of-line members declared in Enemy.hpp but implemented in Enemy.cpp /
// EnemyEclDispatcher.cpp are intentionally NOT defined here (their bodies are
// ported by later batches):
//   - EnemyMotionView::AdvanceMotion
//   - EnemyRuntimeVectorView::FromAngleMagnitude
//   - EnemyScalarInterpolationView::Evaluate
//   - EnemyEclHostBaseView::EnemyEclHostBaseView / DispatchEclInstruction /
//     ReadIntOperand / ResolveIntOperand / ReadFloatOperand / ResolveFloatOperand /
//     ~EnemyEclHostBaseView / ReleaseEclAllocations / ResetEclState / SetSubroutine
//   - EnemyFullObjectView::EnemyFullObjectView / DispatchEclInstruction /
//     ReadIntOperand / ResolveIntOperand / ReadFloatOperand / ResolveFloatOperand /
//     ~EnemyFullObjectView
//   - EnemyManagerView::EnemyManagerView / ~EnemyManagerView / Initialize /
//     SuspendCallbacks
//   - EnemyRuntimeView::DispatchEclInstruction / ReadIntArgument /
//     ResolveIntArgument / ReadFloatArgument / ResolveFloatArgument /
//     ReadRawIntArgument / ReadRawFloatArgument
//   - EnemyEclContextView::EnemyEclContextView (body in Enemy.cpp; empty, the
//     zero-initialized `new()` here mirrors it)
//   - EnemyBulletPatternView::EnemyBulletPatternView (body in Enemy.cpp;
//     mirrored by `new()`)
//   - Free functions EnemyManagerClear / EnemySpawn / EnemyFinalizeDeath /
//     EnemyManagerUpdate / EnemyManagerUpdateCallback / EnemyManagerDrawCallback /
//     EnemyManagerCreate / EnemyRuntimeUpdate (todo!() stubs below)
//
// Dependencies:
//   - BulletTransform.hpp -> crate::BulletTransform::BulletTransformRecordView.
//   - Player.hpp (PlayerFloat3, PlayerTimerView) is not ported yet ->
//     layout-exact placeholders below with TODO(consolidate with Player.rs).
//   - EnemyEclResourceView / EnemyCallbackNodeView are only forward-declared in
//     Enemy.hpp -> opaque zero-sized types with TODO.

use core::ffi::c_void;
use core::ops::{Add, Mul, Sub};
use core::ptr::null_mut;

use crate::AnmManager::{AnmLoadedView, AnmVmView};
use crate::AnmVmId::AnmVmIdView;
use crate::BulletTransform::BulletTransformRecordView;
use crate::EclVm::{EclVmInstruction, EclVmOperandIndirectMaskView, EclVmScalar, EclVmStackView};

// Enemy.hpp: extern float g_AnmGameSpeed; (defined in AnmManager.cpp/ProductData).
pub use crate::AnmManager::g_AnmGameSpeed;

// ---------------------------------------------------------------------------
// TODO(consolidate with Player.rs): Player.hpp is not ported yet. Enemy.hpp
// embeds PlayerFloat3 and PlayerTimerView by value, so their exact layouts and
// the inline methods used by the header are reproduced here.
// ---------------------------------------------------------------------------

#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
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
}

// Player.hpp: PlayerTimerView. Layout is identical to AnmVmTimerView.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PlayerTimerView {
    pub previous: i32,
    pub current: i32,
    pub subframe: f32,
    pub scale: *mut f32,
    pub flags: u32,
}

impl PlayerTimerView {
    // C++: PlayerTimerView() { flags &= ~1u; } (other fields uninitialized).
    pub const fn new() -> Self {
        Self {
            previous: 0,
            current: 0,
            subframe: 0.0,
            scale: null_mut(),
            flags: 0,
        }
    }

    // __forceinline void Add(float value)
    pub fn Add(&mut self, value: f32) {
        self.subframe += value;
        self.current = self.subframe as i32;
    }

    // void Tick()
    pub fn Tick(&mut self) {
        self.previous = self.current;
        if self.scale.is_null() {
            return;
        }
        let scale = unsafe { *self.scale };
        if scale > 0.99f32 && scale < 1.01f32 {
            self.current = self.current.wrapping_add(1);
            self.subframe += 1.0f32;
        } else {
            self.subframe = scale + self.subframe;
            self.current = self.subframe as i32;
        }
    }

    // bool HasChanged() const
    pub fn HasChanged(&self) -> bool {
        self.current != self.previous
    }

    // void SetCurrent(int value)
    pub fn SetCurrent(&mut self, value: i32) {
        if (self.flags & 1u32) == 0 {
            self.current = 0;
            self.previous = -999999;
            self.subframe = 0.0f32;
            self.scale = unsafe { core::ptr::addr_of_mut!(crate::AnmManager::g_AnmGameSpeed) };
            self.flags |= 1u32;
        }
        self.current = value;
        self.subframe = value as f32;
        self.previous = value.wrapping_sub(1);
    }
}

// ---------------------------------------------------------------------------
// Enemy.hpp small math / storage views
// ---------------------------------------------------------------------------

#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct EnemyFloat2 {
    pub x: f32,
    pub y: f32,
}

impl EnemyFloat2 {
    // C++: EnemyFloat2() {}
    pub const fn new() -> Self {
        Self { x: 0.0, y: 0.0 }
    }

    // C++: EnemyFloat2(float x, float y)
    pub const fn from_xy(x: f32, y: f32) -> Self {
        Self { x, y }
    }
}

impl Sub for EnemyFloat2 {
    type Output = Self;
    fn sub(self, other: Self) -> Self {
        Self::from_xy(self.x - other.x, self.y - other.y)
    }
}

impl Add for EnemyFloat2 {
    type Output = Self;
    fn add(self, other: Self) -> Self {
        Self::from_xy(self.x + other.x, self.y + other.y)
    }
}

impl Mul<f32> for EnemyFloat2 {
    type Output = Self;
    fn mul(self, scale: f32) -> Self {
        Self::from_xy(self.x * scale, self.y * scale)
    }
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct EnemyPositionDwordView {
    pub word: [u32; 3],
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct EnemyMotionView {
    pub position: PlayerFloat3,
    pub velocity: PlayerFloat3,
    pub value18: f32,
    pub value1C: f32,
    // C++ anonymous union { float value20; unsigned int value20Bits; }.
    pub value20: f32,
    // C++ anonymous union { float value24; unsigned int value24Bits; }.
    pub value24: f32,
    pub flags: u32,
}

impl EnemyMotionView {
    pub const fn new() -> Self {
        Self {
            position: PlayerFloat3::new(),
            velocity: PlayerFloat3::new(),
            value18: 0.0,
            value1C: 0.0,
            value20: 0.0,
            value24: 0.0,
            flags: 0,
        }
    }

    pub fn value20Bits(&self) -> u32 {
        self.value20.to_bits()
    }

    pub fn set_value20Bits(&mut self, bits: u32) {
        self.value20 = f32::from_bits(bits);
    }

    pub fn value24Bits(&self) -> u32 {
        self.value24.to_bits()
    }

    pub fn set_value24Bits(&mut self, bits: u32) {
        self.value24 = f32::from_bits(bits);
    }
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct EnemyFloat2NativeBitView {
    pub words: [u32; 2],
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct EnemyRuntimeVectorView {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

impl EnemyRuntimeVectorView {
    pub const fn new() -> Self {
        Self {
            x: 0.0,
            y: 0.0,
            z: 0.0,
        }
    }
}

// ---------------------------------------------------------------------------
// Interpolation timers / records
// ---------------------------------------------------------------------------

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct EnemyInterpolationTimerView {
    pub previous: i32,
    pub current: i32,
    pub subframe: f32,
    pub scale: *mut f32,
    pub flags: u32,
}

impl EnemyInterpolationTimerView {
    // C++: EnemyInterpolationTimerView() { flags &= ~1u; }
    pub const fn new() -> Self {
        Self {
            previous: 0,
            current: 0,
            subframe: 0.0,
            scale: null_mut(),
            flags: 0,
        }
    }

    pub fn Tick(&mut self) {
        self.previous = self.current;
        if self.scale.is_null() {
            return;
        }
        let scale = unsafe { *self.scale };
        if scale > 0.99f32 && scale < 1.01f32 {
            // Original i386 INC stores the wrapped low 32-bit counter word.
            self.current = (self.current as u32).wrapping_add(1) as i32;
            self.subframe += 1.0f32;
        } else {
            self.subframe = scale + self.subframe;
            self.current = self.subframe as i32;
        }
    }

    pub fn SetCurrent(&mut self, value: i32) {
        if (self.flags & 1u32) == 0 {
            self.current = 0;
            self.previous = -999999;
            self.subframe = 0.0f32;
            self.scale = unsafe { core::ptr::addr_of_mut!(crate::AnmManager::g_AnmGameSpeed) };
            self.flags |= 1u32;
        }

        self.current = value;
        self.subframe = value as f32;
        // Native DEC preserves the Win32 counter word even at INT_MIN.
        self.previous = (value as u32).wrapping_sub(1) as i32;
    }
}

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct EnemyPositionInterpolationView {
    pub initial: PlayerFloat3,
    pub r#final: PlayerFloat3,
    pub initialTangent: PlayerFloat3,
    pub finalTangent: PlayerFloat3,
    pub timer: EnemyInterpolationTimerView,
    pub duration: i32,
    pub mode: i32,
}

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct EnemyScalarInterpolationView {
    pub initial: EnemyFloat2,
    pub r#final: EnemyFloat2,
    pub initialTangent: EnemyFloat2,
    pub finalTangent: EnemyFloat2,
    pub timer: EnemyInterpolationTimerView,
    pub duration: i32,
    pub mode: i32,
    // EnemyScalarInterpolationView::Evaluate is implemented in Enemy.cpp.
}

// ---------------------------------------------------------------------------
// Enemy manager list / callback threshold records
// ---------------------------------------------------------------------------

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct EnemyListNodeView {
    pub enemy: *mut EnemyFullObjectView,
    pub next: *mut EnemyListNodeView,
    pub previous: *mut EnemyListNodeView,
}

impl EnemyListNodeView {
    pub const fn new() -> Self {
        Self {
            enemy: null_mut(),
            next: null_mut(),
            previous: null_mut(),
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct EnemyCallbackThresholdView {
    pub lifeThreshold: i32,
    pub timerThreshold: i32,
    pub lifeCallbackName: *const u8,
    pub timerCallbackName: *const u8,
}

impl EnemyCallbackThresholdView {
    pub const fn new() -> Self {
        Self {
            lifeThreshold: 0,
            timerThreshold: 0,
            lifeCallbackName: core::ptr::null(),
            timerCallbackName: core::ptr::null(),
        }
    }
}

// ---------------------------------------------------------------------------
// Bullet pattern records
// ---------------------------------------------------------------------------

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EnemyBulletPatternFieldsView {
    pub spriteId: u16,
    pub spriteVariant: u16,
    pub spawnPositionX: f32,
    pub spawnPositionY: f32,
    pub spawnPositionZ: f32,
    // C++ anonymous union { float angleA; unsigned int angleABits; }.
    pub angleA: f32,
    pub angleB: f32,
    // C++ anonymous union { float speedA; unsigned int speedABits; }.
    pub speedA: f32,
    pub speedB: f32,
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
    pub countA: u16,
    pub countB: u16,
    pub aimMode: u16,
    pub unknown1FA: u16,
    pub transformFlags: u32,
    pub spawnSound: i32,
    pub transformSound: i32,
    pub transformStartIndex: i32,
    pub templateSprites: *mut c_void,
}

impl EnemyBulletPatternFieldsView {
    pub fn angleABits(&self) -> u32 {
        self.angleA.to_bits()
    }

    pub fn set_angleABits(&mut self, bits: u32) {
        self.angleA = f32::from_bits(bits);
    }

    pub fn speedABits(&self) -> u32 {
        self.speedA.to_bits()
    }

    pub fn set_speedABits(&mut self, bits: u32) {
        self.speedA = f32::from_bits(bits);
    }
}

// C++: union EnemyBulletPatternView { unsigned int words[0x84];
//     EnemyBulletPatternFieldsView fields; };
#[repr(C)]
pub union EnemyBulletPatternView {
    pub words: [u32; 0x84],
    pub fields: EnemyBulletPatternFieldsView,
}

impl Copy for EnemyBulletPatternView {}
impl Clone for EnemyBulletPatternView {
    fn clone(&self) -> Self {
        *self
    }
}

impl EnemyBulletPatternView {
    // Enemy.cpp: 0x0040CC70 EnemyBulletPatternView::EnemyBulletPatternView
    pub fn new() -> Self {
        let mut value = Self {
            words: [0u32; 0x84],
        };
        unsafe {
            value.fields.transformSound = -1;
        }
        value
    }
}

impl Default for EnemyBulletPatternView {
    fn default() -> Self {
        Self::new()
    }
}

// ---------------------------------------------------------------------------
// ECL variables, item drop packet, runtime timer
// ---------------------------------------------------------------------------

#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct EnemyEclVariableView {
    pub integers: [i32; 4],
    pub floats: [f32; 4],
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct EnemyItemDropCountRadiusView {
    pub mainItemType: i32,
    pub countsByKind: [i32; 11],
    pub unknown030: i32,
    pub radiusX: f32,
    pub radiusY: f32,
}

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct EnemyRuntimeTimerView {
    pub previous: i32,
    pub current: i32,
    pub subframe: f32,
    // C++: volatile float *scale.
    pub scale: *mut f32,
    pub flags: u32,
}

impl EnemyRuntimeTimerView {
    // C++: EnemyRuntimeTimerView() { flags &= ~1u; }
    pub const fn new() -> Self {
        Self {
            previous: 0,
            current: 0,
            subframe: 0.0,
            scale: null_mut(),
            flags: 0,
        }
    }

    pub fn Tick(&mut self) {
        self.previous = self.current;
        if self.scale.is_null() {
            return;
        }
        let scale = unsafe { *self.scale };
        if scale > 0.99f32 && scale < 1.01f32 {
            self.current = self.current.wrapping_add(1);
            self.subframe += 1.0f32;
        } else {
            self.subframe = scale + self.subframe;
            self.current = self.subframe as i32;
        }
    }

    pub fn SetCurrent(&mut self, value: i32) {
        if (self.flags & 1u32) == 0 {
            self.current = 0;
            self.previous = -999999;
            self.subframe = 0.0f32;
            self.scale = unsafe { core::ptr::addr_of_mut!(crate::AnmManager::g_AnmGameSpeed) };
            self.flags |= 1u32;
        }
        self.current = value;
        self.subframe = value as f32;
        self.previous = value.wrapping_sub(1);
    }
}

// ---------------------------------------------------------------------------
// Managed VM ID slots
// ---------------------------------------------------------------------------

#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct EnemyManagedVmIdSlotView {
    pub value: i32,
}

impl EnemyManagedVmIdSlotView {
    pub const fn new() -> Self {
        Self { value: 0 }
    }

    // C++: operator AnmVmIdView() const { return AnmVmIdView(value); }
    pub fn to_AnmVmIdView(&self) -> AnmVmIdView {
        AnmVmIdView::from_value(self.value)
    }

    // C++: AnmVmView *GetVm() const { return AnmVmIdView(value).GetVm(); }
    pub fn GetVm(&self) -> *mut AnmVmView {
        let mut id = AnmVmIdView::from_value(self.value);
        id.GetVm()
    }
}

impl From<EnemyManagedVmIdSlotView> for AnmVmIdView {
    fn from(slot: EnemyManagedVmIdSlotView) -> Self {
        AnmVmIdView::from_value(slot.value)
    }
}

pub type EnemyAnmResourceIndex = i32;
pub type EnemyAnmScriptIndex = i32;

#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct EnemyAnmScriptStateLayout {
    pub selectedResourceIndex: EnemyAnmResourceIndex,
    pub primaryResourceIndex: EnemyAnmResourceIndex,
    pub primaryScriptIndex: EnemyAnmScriptIndex,
    pub baseScriptIndex: EnemyAnmScriptIndex,
    pub direction: i32,
}

#[repr(i32)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EnemyManagedVmSlotIndex {
    ENEMY_PRIMARY_MANAGED_VM_SLOT = 0,
    ENEMY_MANAGED_VM_SLOT_COUNT = 10,
}

pub const ENEMY_PRIMARY_MANAGED_VM_SLOT: usize = 0;
pub const ENEMY_MANAGED_VM_SLOT_COUNT: usize = 10;

// C++: union EnemyManagedVmIdSlotsView { EnemyManagedVmIdSlotView views[10];
//     unsigned int words[10]; };
#[repr(C)]
pub union EnemyManagedVmIdSlotsView {
    pub views: [EnemyManagedVmIdSlotView; ENEMY_MANAGED_VM_SLOT_COUNT],
    pub words: [u32; ENEMY_MANAGED_VM_SLOT_COUNT],
}

impl Copy for EnemyManagedVmIdSlotsView {}
impl Clone for EnemyManagedVmIdSlotsView {
    fn clone(&self) -> Self {
        *self
    }
}

impl EnemyManagedVmIdSlotsView {
    // C++: EnemyManagedVmIdSlotsView() {}
    pub const fn new() -> Self {
        Self {
            words: [0u32; ENEMY_MANAGED_VM_SLOT_COUNT],
        }
    }
}

impl Default for EnemyManagedVmIdSlotsView {
    fn default() -> Self {
        Self::new()
    }
}

// ---------------------------------------------------------------------------
// EnemyRuntimeView
// ---------------------------------------------------------------------------

const ENEMY_ITEM_DROP_RAW_WORD_COUNT: usize = 0x3c / 4;

#[repr(C)]
pub struct EnemyRuntimeView {
    pub previousMotion: EnemyMotionView,
    pub worldMotion: EnemyMotionView,
    pub offsetMotion: EnemyMotionView,
    pub baseMotion: EnemyMotionView,
    pub damageHitbox: EnemyFloat2,
    pub playerCollisionHitbox: EnemyFloat2,
    pub managedVmIds: EnemyManagedVmIdSlotsView,
    pub selectedAnmResourceIndex: EnemyAnmResourceIndex,
    pub primaryAnmResourceIndex: EnemyAnmResourceIndex,
    pub primaryAnmScriptIndex: EnemyAnmScriptIndex,
    pub animationBaseScript: EnemyAnmScriptIndex,
    pub animationDirection: i32,
    pub eclVariables: EnemyEclVariableView,
    pub updateTimer: EnemyRuntimeTimerView,
    pub listNode: EnemyListNodeView,
    pub positionInterpolation0: EnemyPositionInterpolationView,
    pub positionInterpolation1: EnemyPositionInterpolationView,
    pub scalarInterpolation0: EnemyScalarInterpolationView,
    pub scalarInterpolation1: EnemyScalarInterpolationView,
    pub scalarInterpolation2: EnemyScalarInterpolationView,
    pub scalarInterpolation3: EnemyScalarInterpolationView,
    pub bulletPatterns: [EnemyBulletPatternView; 8],
    pub bulletPatternOffsets: [PlayerFloat3; 8],
    pub visibilityExtentX: f32,
    pub visibilityExtentY: f32,
    pub movementBoundsCenterX: f32,
    pub movementBoundsCenterY: f32,
    pub movementBoundsSizeX: f32,
    pub movementBoundsSizeY: f32,
    pub scoreReward: i32,
    pub life: i32,
    pub lifeGaugeReference: i32,
    pub lifeToNextCallback: i32,
    // C++ anonymous union { EnemyItemDropCountRadiusView itemDrops;
    //     int itemDropRawWords[15]; };
    pub itemDrops: EnemyItemDropCountRadiusView,
    pub deathSoundId: i32,
    pub deathEffectScript: i32,
    pub deathEffectResourceIndex: i32,
    pub damageFlashFrames: i32,
    pub unknown1418: i32,
    pub damageReductionTimer: PlayerTimerView,
    pub playerCollisionTimer: PlayerTimerView,
    pub flags: u32,
    pub animationScriptPrimary: i32,
    pub animationScriptAlternate: i32,
    pub managerSlot: i32,
    pub bulletProtectionRadiusSquared: f32,
    pub callbackThresholds: [EnemyCallbackThresholdView; 8],
    pub owner: *mut EnemyFullObjectView,
}

impl EnemyRuntimeView {
    // Mirrors the compiler-generated EnemyRuntimeView default constructor:
    // zero storage, timers' initialized bit clear, and every bullet pattern
    // restored to the -1 transformSound sentinel.
    pub fn new() -> Self {
        let mut runtime: Self =
            unsafe { core::mem::MaybeUninit::<Self>::zeroed().assume_init() };
        for pattern in runtime.bulletPatterns.iter_mut() {
            *pattern = EnemyBulletPatternView::new();
        }
        runtime
    }

    // C++ anonymous union alias: int itemDropRawWords[15].
    pub fn itemDropRawWords(&mut self) -> &mut [i32; ENEMY_ITEM_DROP_RAW_WORD_COUNT] {
        unsafe {
            &mut *(&mut self.itemDrops as *mut EnemyItemDropCountRadiusView
                as *mut [i32; ENEMY_ITEM_DROP_RAW_WORD_COUNT])
        }
    }

    pub fn itemDropRawWordsConst(&self) -> &[i32; ENEMY_ITEM_DROP_RAW_WORD_COUNT] {
        unsafe {
            &*(&self.itemDrops as *const EnemyItemDropCountRadiusView
                as *const [i32; ENEMY_ITEM_DROP_RAW_WORD_COUNT])
        }
    }
}

// ---------------------------------------------------------------------------
// ECL inline instruction views
// ---------------------------------------------------------------------------

#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct EnemyEclSpellInlineOperandsView {
    pub spellId: i32,
    pub argument1: i32,
    pub argument2: i32,
    pub encryptedNameLength: i32,
    pub encryptedName: [u8; 1],
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct EnemyEclInterruptInlineOperandsView {
    pub callbackSlot: i32,
    pub lifeThreshold: i32,
    pub timerThreshold: i32,
    pub unknownWord3: i32,
    pub callbackName: [u8; 1],
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct EnemyEclTimeoutInlineOperandsView {
    pub callbackSlot: i32,
    pub unknownWord1: i32,
    pub callbackName: [u8; 1],
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct EnemyEclSpawnInlineOperandsView {
    pub inlineNameByteCount: i32,
    pub subroutineName: [u8; 1],
}

#[repr(C)]
pub union EnemyEclInstructionOperandsView {
    pub operands: [i32; 1],
    pub floatOperands: [f32; 1],
    pub scalarOperands: [EclVmScalar; 1],
    pub spawnOperands: EnemyEclSpawnInlineOperandsView,
    pub spellOperands: EnemyEclSpellInlineOperandsView,
    pub interruptOperands: EnemyEclInterruptInlineOperandsView,
    pub timeoutOperands: EnemyEclTimeoutInlineOperandsView,
}

impl Copy for EnemyEclInstructionOperandsView {}
impl Clone for EnemyEclInstructionOperandsView {
    fn clone(&self) -> Self {
        *self
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EnemyEclInstructionView {
    pub time: i32,
    pub opcode: i16,
    pub size: u16,
    // C++ anonymous union { unsigned short operandMask;
    //     EclVmOperandIndirectMaskView indirectOperands; }.
    pub operandMask: u16,
    pub difficultyMask: u8,
    pub operandCount: u8,
    pub unknown00C: [u8; 4],
    pub operands: EnemyEclInstructionOperandsView,
}

impl EnemyEclInstructionView {
    pub fn indirectOperands(&self) -> EclVmOperandIndirectMaskView {
        EclVmOperandIndirectMaskView {
            bits: self.operandMask,
        }
    }

    pub fn set_indirectOperands(&mut self, value: EclVmOperandIndirectMaskView) {
        self.operandMask = value.bits;
    }
}

// ---------------------------------------------------------------------------
// ECL context and host base
// ---------------------------------------------------------------------------

// Enemy.hpp forward declarations (real definitions live in Enemy.cpp).
// TODO(consolidate with Enemy.cpp port): opaque placeholders preserve field
// types without pulling the unported owner layout in.
#[repr(C)]
pub struct EnemyEclResourceView {
    _opaque: [u8; 0],
}

#[repr(C)]
pub struct EnemyCallbackNodeView {
    _opaque: [u8; 0],
}

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct EnemyOwnedAllocationNodeView {
    pub allocation: *mut c_void,
    pub next: *mut EnemyOwnedAllocationNodeView,
}

impl EnemyOwnedAllocationNodeView {
    pub const fn new() -> Self {
        Self {
            allocation: null_mut(),
            next: null_mut(),
        }
    }
}

#[repr(C)]
pub struct EnemyEclContextView {
    // C++ anonymous union { int value00; float currentTime; }.
    pub value00: i32,
    pub currentInstruction: *mut EnemyEclInstructionView,
    pub stack: EclVmStackView,
    pub unknown1010: i32,
    pub operandResolver: *mut EnemyEclHostBaseView,
}

impl EnemyEclContextView {
    // Enemy.cpp: 0x0040C800 EnemyEclContextView::EnemyEclContextView (empty
    // body; the embedded EclVmStackView constructor zeroes stackTop/frameBase).
    pub fn new() -> Self {
        Self {
            value00: 0,
            currentInstruction: null_mut(),
            stack: EclVmStackView::new(),
            unknown1010: 0,
            operandResolver: null_mut(),
        }
    }

    pub fn currentTime(&self) -> f32 {
        f32::from_bits(self.value00 as u32)
    }

    pub fn set_currentTime(&mut self, value: f32) {
        self.value00 = value.to_bits() as i32;
    }
}

// C++: struct EnemyEclHostBaseView (six-slot vtable object, 0x103C bytes).
#[repr(C)]
pub struct EnemyEclHostBaseView {
    // Implicit C++ vptr for the virtual ECL operand interface.
    pub __vtable: *const c_void,
    pub activeEclContext: *mut EnemyEclContextView,
    pub embeddedEclContext: EnemyEclContextView,
    pub value1020: i32,
    pub spawnLayerMask: u8,
    pub unknown1025: [u8; 3],
    pub flags1028: u32,
    pub scriptDatabase: *mut EnemyEclResourceView,
    pub eclContextMirror: *mut EnemyEclContextView,
    pub ownedAllocations: *mut EnemyOwnedAllocationNodeView,
    pub value1038: i32,
}

impl EnemyEclHostBaseView {
    // C++: EnemyEclHostBaseView::EnemyEclHostBaseView() (empty; delegates to
    // the embedded context constructor).
    pub fn new() -> Self {
        Self {
            __vtable: core::ptr::null(),
            activeEclContext: null_mut(),
            embeddedEclContext: EnemyEclContextView::new(),
            value1020: 0,
            spawnLayerMask: 0,
            unknown1025: [0; 3],
            flags1028: 0,
            scriptDatabase: null_mut(),
            eclContextMirror: null_mut(),
            ownedAllocations: null_mut(),
            value1038: 0,
        }
    }
}

// C++: struct EnemyFullObjectView : EnemyEclHostBaseView.
// The base fields are flattened so direct field access and offsets match the
// native header checks; the leading byte layout is identical to
// EnemyEclHostBaseView for pointer casts between the two views.
#[repr(C)]
pub struct EnemyFullObjectView {
    pub __vtable: *const c_void,
    pub activeEclContext: *mut EnemyEclContextView,
    pub embeddedEclContext: EnemyEclContextView,
    pub value1020: i32,
    pub spawnLayerMask: u8,
    pub unknown1025: [u8; 3],
    pub flags1028: u32,
    pub scriptDatabase: *mut EnemyEclResourceView,
    pub eclContextMirror: *mut EnemyEclContextView,
    pub ownedAllocations: *mut EnemyOwnedAllocationNodeView,
    pub value1038: i32,
    pub runtime: EnemyRuntimeView,
}

// ---------------------------------------------------------------------------
// EnemyManagerView and spawn request
// ---------------------------------------------------------------------------

#[repr(C)]
pub struct EnemyManagerView {
    pub flags: u32,
    pub unknown004: [u8; 4],
    pub updateCallbackNode: *mut EnemyCallbackNodeView,
    pub drawCallbackNode: *mut EnemyCallbackNodeView,
    pub specialEnemySlots: [*mut EnemyFullObjectView; 8],
    // C++ anonymous union { void *effectResources[4];
    //     AnmLoadedView *loadedAnmResources[4];
    //     struct { void *unknownResource0; void *unknownResource1;
    //              AnmLoadedView *stageAnimationAnm; void *unknownResource3;
    //     } typedEffectResources; };
    pub effectResources: [*mut c_void; 4],
    pub timer: PlayerTimerView,
    pub scriptDatabase: *mut EnemyEclResourceView,
    pub enemyListHead: *mut EnemyListNodeView,
    pub enemyListTail: *mut EnemyListNodeView,
    pub activeEnemyCount: i32,
    pub spawnCounter: i32,
}

impl EnemyManagerView {
    // C++ anonymous union alias: AnmLoadedView *loadedAnmResources[4].
    pub fn loadedAnmResources(&mut self) -> &mut [*mut AnmLoadedView; 4] {
        unsafe {
            &mut *(&mut self.effectResources as *mut [*mut c_void; 4]
                as *mut [*mut AnmLoadedView; 4])
        }
    }

    // C++ typedEffectResources.stageAnimationAnm (slot two).
    pub fn stageAnimationAnm(&self) -> *mut AnmLoadedView {
        self.effectResources[2] as *mut AnmLoadedView
    }

    pub fn set_stageAnimationAnm(&mut self, value: *mut AnmLoadedView) {
        self.effectResources[2] = value as *mut c_void;
    }
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct EnemySpawnRequestView {
    pub position: PlayerFloat3,
    pub scoreReward: i32,
    pub itemDropType: i32,
    pub life: i32,
    pub setFlag0800: i32,
    pub setFlag40000: i32,
    pub eclVariables: EnemyEclVariableView,
}

// ---------------------------------------------------------------------------
// Out-of-line free function declarations from Enemy.hpp (bodies in Enemy.cpp
// / EnemyEclDispatcher.cpp, ported later).
// ---------------------------------------------------------------------------

pub unsafe fn EnemyManagerClear(manager: *mut EnemyManagerView) {
    let _ = manager;
    todo!("Enemy.cpp: EnemyManagerClear not ported yet")
}

pub unsafe fn EnemySpawn(
    manager: *mut EnemyManagerView,
    eclSubroutineName: *const u8,
    request: *const EnemySpawnRequestView,
) -> *mut EnemyFullObjectView {
    let _ = (manager, eclSubroutineName, request);
    todo!("Enemy.cpp: EnemySpawn not ported yet")
}

pub unsafe fn EnemyFinalizeDeath(enemy: *mut EnemyFullObjectView) -> i32 {
    let _ = enemy;
    todo!("Enemy.cpp: EnemyFinalizeDeath not ported yet")
}

pub unsafe fn EnemyManagerUpdate(manager: *mut EnemyManagerView) -> i32 {
    let _ = manager;
    todo!("Enemy.cpp: EnemyManagerUpdate not ported yet")
}

pub unsafe fn EnemyManagerUpdateCallback(manager: *mut EnemyManagerView) -> i32 {
    let _ = manager;
    todo!("Enemy.cpp: EnemyManagerUpdateCallback not ported yet")
}

pub unsafe fn EnemyManagerDrawCallback(manager: *mut EnemyManagerView) -> i32 {
    let _ = manager;
    todo!("Enemy.cpp: EnemyManagerDrawCallback not ported yet")
}

pub unsafe fn EnemyManagerCreate(eclResourceFilename: *const u8) -> *mut EnemyManagerView {
    let _ = eclResourceFilename;
    todo!("Enemy.cpp: EnemyManagerCreate not ported yet")
}

pub unsafe fn EnemyRuntimeUpdate(enemy: *mut EnemyRuntimeView) -> i32 {
    let _ = enemy;
    todo!("Enemy.cpp: EnemyRuntimeUpdate not ported yet")
}

#[cfg(test)]
mod tests {
    use super::*;
    use core::mem::{offset_of, size_of, MaybeUninit};

    #[test]
    fn small_value_types_layout_and_operators() {
        let a = EnemyFloat2::from_xy(3.0, 4.0);
        let b = EnemyFloat2::from_xy(1.0, 2.0);
        assert_eq!(a - b, EnemyFloat2::from_xy(2.0, 2.0));
        assert_eq!(a + b, EnemyFloat2::from_xy(4.0, 6.0));
        assert_eq!(a * 2.0, EnemyFloat2::from_xy(6.0, 8.0));
        assert_eq!(EnemyFloat2::new(), EnemyFloat2::from_xy(0.0, 0.0));
        assert_eq!(size_of::<EnemyFloat2>(), 0x08);

        assert_eq!(size_of::<EnemyPositionDwordView>(), 0x0c);
        assert_eq!(offset_of!(EnemyPositionDwordView, word), 0);
        assert_eq!(size_of::<EnemyFloat2NativeBitView>(), 0x08);
        assert_eq!(size_of::<EnemyRuntimeVectorView>(), 0x0c);

        assert_eq!(size_of::<EnemyMotionView>(), 0x2c);
        assert_eq!(offset_of!(EnemyMotionView, velocity), 0x0c);
        assert_eq!(offset_of!(EnemyMotionView, value20), 0x20);
        assert_eq!(offset_of!(EnemyMotionView, value24), 0x24);
        assert_eq!(offset_of!(EnemyMotionView, flags), 0x28);

        let mut motion = EnemyMotionView::new();
        motion.set_value20Bits(0x7fc0_1234);
        assert_eq!(motion.value20Bits(), 0x7fc0_1234);
        motion.set_value24Bits(0x8000_0001);
        assert_eq!(motion.value24Bits(), 0x8000_0001);
        assert_eq!(motion.flags, 0);
    }

    #[test]
    fn bullet_transform_record_layout_used_by_enemy() {
        assert_eq!(size_of::<BulletTransformRecordView>(), 0x18);
        assert_eq!(offset_of!(BulletTransformRecordView, kind), 0x10);
        assert_eq!(offset_of!(BulletTransformRecordView, allowWhileActive), 0x14);
        let record = BulletTransformRecordView::zeroed();
        assert_eq!(record.allowWhileActive, 0);
    }

    #[test]
    fn interpolation_timer_inline_methods() {
        let mut timer = EnemyInterpolationTimerView::new();
        timer.SetCurrent(10);
        assert_eq!(timer.flags & 1, 1);
        assert_eq!(timer.current, 10);
        assert_eq!(timer.previous, 9);
        assert_eq!(timer.subframe, 10.0);
        assert_eq!(
            timer.scale,
            unsafe { core::ptr::addr_of_mut!(crate::AnmManager::g_AnmGameSpeed) }
        );

        // INT_MIN previous wraps through the native DEC word.
        timer.SetCurrent(i32::MIN);
        assert_eq!(timer.previous, i32::MAX);
        assert_eq!(timer.current, i32::MIN);

        let mut scale = 1.0f32;
        timer.scale = &mut scale as *mut f32;
        timer.current = i32::MAX;
        timer.previous = 0;
        timer.subframe = 0.0;
        timer.Tick();
        assert_eq!(timer.previous, i32::MAX);
        assert_eq!(timer.current, i32::MIN);
        assert_eq!(timer.subframe, 1.0);

        scale = 0.5;
        timer.current = 2;
        timer.previous = 0;
        timer.subframe = 0.0;
        timer.Tick();
        assert_eq!(timer.previous, 2);
        assert_eq!(timer.subframe, 0.5);
        assert_eq!(timer.current, 0);
    }

    #[test]
    fn runtime_timer_inline_methods() {
        let mut timer = EnemyRuntimeTimerView::new();
        timer.SetCurrent(7);
        assert_eq!(timer.flags & 1, 1);
        assert_eq!(timer.current, 7);
        assert_eq!(timer.previous, 6);
        assert_eq!(timer.subframe, 7.0);
        assert_eq!(
            timer.scale,
            unsafe { core::ptr::addr_of_mut!(crate::AnmManager::g_AnmGameSpeed) }
        );

        let mut scale = 1.0f32;
        timer.scale = &mut scale as *mut f32;
        timer.current = 4;
        timer.previous = 0;
        timer.subframe = 0.0;
        timer.Tick();
        assert_eq!(timer.previous, 4);
        assert_eq!(timer.current, 5);
        assert_eq!(timer.subframe, 1.0);

        scale = 2.0;
        timer.Tick();
        assert_eq!(timer.previous, 5);
        assert_eq!(timer.subframe, 3.0);
        assert_eq!(timer.current, 3);
    }

    #[test]
    fn player_timer_inline_methods() {
        let mut timer = PlayerTimerView::new();
        timer.SetCurrent(3);
        assert_eq!(timer.flags & 1, 1);
        assert_eq!(timer.current, 3);
        assert_eq!(timer.previous, 2);
        assert!(timer.HasChanged());

        let mut scale = 1.0f32;
        timer.scale = &mut scale as *mut f32;
        timer.Add(2.5);
        assert_eq!(timer.subframe, 5.5);
        assert_eq!(timer.current, 5);
        timer.Tick();
        assert_eq!(timer.previous, 5);
        assert_eq!(timer.current, 6);
        assert_eq!(timer.subframe, 6.5);
    }

    #[test]
    fn ecl_variable_item_drop_and_spawn_request_layouts() {
        assert_eq!(size_of::<EnemyEclVariableView>(), 0x20);
        assert_eq!(offset_of!(EnemyEclVariableView, floats), 0x10);

        assert_eq!(size_of::<EnemyItemDropCountRadiusView>(), 0x3c);
        assert_eq!(offset_of!(EnemyItemDropCountRadiusView, countsByKind), 0x04);
        assert_eq!(offset_of!(EnemyItemDropCountRadiusView, radiusX), 0x34);
        assert_eq!(offset_of!(EnemyItemDropCountRadiusView, radiusY), 0x38);

        assert_eq!(size_of::<EnemyAnmScriptStateLayout>(), 0x14);
        assert_eq!(
            offset_of!(EnemyAnmScriptStateLayout, selectedResourceIndex),
            0x00
        );
        assert_eq!(
            offset_of!(EnemyAnmScriptStateLayout, primaryResourceIndex),
            0x04
        );
        assert_eq!(
            offset_of!(EnemyAnmScriptStateLayout, primaryScriptIndex),
            0x08
        );
        assert_eq!(offset_of!(EnemyAnmScriptStateLayout, baseScriptIndex), 0x0c);
        assert_eq!(offset_of!(EnemyAnmScriptStateLayout, direction), 0x10);

        assert_eq!(size_of::<EnemySpawnRequestView>(), 0x40);
        assert_eq!(offset_of!(EnemySpawnRequestView, eclVariables), 0x20);
        let request = EnemySpawnRequestView::default();
        assert_eq!(request.life, 0);
        assert_eq!(request.eclVariables.integers[0], 0);
    }

    #[test]
    fn managed_vm_slots_alias_and_conversion() {
        assert_eq!(size_of::<EnemyManagedVmIdSlotView>(), 4);
        let mut slot = EnemyManagedVmIdSlotView::new();
        assert_eq!(slot.to_AnmVmIdView(), AnmVmIdView::from_value(0));
        slot.value = 0x1234_5678;
        let id: AnmVmIdView = slot.into();
        assert_eq!(id.value, 0x1234_5678);

        let _guard = crate::Platform::g_PlatformTestLock
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        unsafe {
            let previous = crate::AnmManager::g_AnmRenderManagerView;
            crate::AnmManager::g_AnmRenderManagerView = core::ptr::null_mut();
            assert_eq!(slot.GetVm(), core::ptr::null_mut());
            crate::AnmManager::g_AnmRenderManagerView = previous;
        }

        assert_eq!(size_of::<EnemyManagedVmIdSlotsView>(), 0x28);
        let mut slots = EnemyManagedVmIdSlotsView::new();
        unsafe {
            slots.words[3] = 0x0bad_f00d;
            assert_eq!(slots.views[3].value, 0x0bad_f00d);
            slots.views[1].value = 42;
            assert_eq!(slots.words[1], 42);
        }
    }

    #[test]
    fn ecl_inline_operand_and_instruction_offsets() {
        assert_eq!(offset_of!(EnemyEclSpellInlineOperandsView, encryptedNameLength), 0x0c);
        assert_eq!(offset_of!(EnemyEclSpellInlineOperandsView, encryptedName), 0x10);
        assert_eq!(offset_of!(EnemyEclInterruptInlineOperandsView, callbackName), 0x10);
        assert_eq!(offset_of!(EnemyEclTimeoutInlineOperandsView, callbackName), 0x08);
        assert_eq!(offset_of!(EnemyEclSpawnInlineOperandsView, subroutineName), 0x04);

        assert_eq!(offset_of!(EnemyEclInstructionView, opcode), 0x04);
        assert_eq!(offset_of!(EnemyEclInstructionView, size), 0x06);
        assert_eq!(offset_of!(EnemyEclInstructionView, operandMask), 0x08);
        assert_eq!(offset_of!(EnemyEclInstructionView, difficultyMask), 0x0a);
        assert_eq!(offset_of!(EnemyEclInstructionView, operandCount), 0x0b);
        assert_eq!(offset_of!(EnemyEclInstructionView, operands), 0x10);

        // Union members all share the operands base offset (0x10).
        let operandsBase = offset_of!(EnemyEclInstructionView, operands);
        assert_eq!(
            operandsBase + offset_of!(EnemyEclSpellInlineOperandsView, encryptedNameLength),
            0x1c
        );
        assert_eq!(
            operandsBase + offset_of!(EnemyEclSpellInlineOperandsView, encryptedName),
            0x20
        );
        assert_eq!(
            operandsBase + offset_of!(EnemyEclInterruptInlineOperandsView, callbackName),
            0x20
        );
        assert_eq!(
            operandsBase + offset_of!(EnemyEclTimeoutInlineOperandsView, callbackName),
            0x18
        );
        assert_eq!(
            operandsBase + offset_of!(EnemyEclSpawnInlineOperandsView, subroutineName),
            0x14
        );

        let mut instruction = EnemyEclInstructionView {
            time: 0,
            opcode: 0,
            size: 0,
            operandMask: 0,
            difficultyMask: 0,
            operandCount: 0,
            unknown00C: [0; 4],
            operands: EnemyEclInstructionOperandsView { operands: [0] },
        };
        assert_eq!(instruction.indirectOperands().bits, 0);
        instruction.set_indirectOperands(EclVmOperandIndirectMaskView { bits: 0x1234 });
        assert_eq!(instruction.operandMask, 0x1234);
        assert_eq!(instruction.indirectOperands().bits, 0x1234);

        // The generic VM instruction shares the same header byte offsets.
        assert_eq!(offset_of!(EclVmInstruction, time), offset_of!(EnemyEclInstructionView, time));
        assert_eq!(offset_of!(EclVmInstruction, opcode), offset_of!(EnemyEclInstructionView, opcode));
        assert_eq!(offset_of!(EclVmInstruction, size), offset_of!(EnemyEclInstructionView, size));
    }

    #[test]
    fn ecl_context_time_alias_and_construction() {
        let mut context = EnemyEclContextView::new();
        assert_eq!(context.value00, 0);
        assert_eq!(context.currentTime(), 0.0);
        assert_eq!(context.stack.stackTop, 0);
        assert_eq!(context.stack.frameBase, 0);
        context.set_currentTime(2.5);
        assert_eq!(context.value00, 0x4020_0000);
        assert_eq!(context.currentTime(), 2.5);
        context.value00 = 0;
        assert_eq!(context.currentTime(), 0.0);

        let base = EnemyEclHostBaseView::new();
        assert_eq!(base.value1020, 0);
        assert!(base.activeEclContext.is_null());
        assert_eq!(base.embeddedEclContext.stack.stackTop, 0);
    }

    #[test]
    fn bullet_pattern_constructor_and_aliases() {
        let pattern = EnemyBulletPatternView::new();
        unsafe {
            assert_eq!(pattern.fields.transformSound, -1);
            assert_eq!(pattern.fields.spriteId, 0);
            assert_eq!(pattern.fields.spawnPositionX, 0.0);
            assert_eq!(pattern.words[0x81], 0xffff_ffff);
            assert_eq!(pattern.words[0], 0);
        }

        let mut fields = EnemyBulletPatternFieldsView {
            spriteId: 0,
            spriteVariant: 0,
            spawnPositionX: 0.0,
            spawnPositionY: 0.0,
            spawnPositionZ: 0.0,
            angleA: 0.0,
            angleB: 0.0,
            speedA: 0.0,
            speedB: 0.0,
            transforms: [BulletTransformRecordView::zeroed(); 18],
            laserStartOffset: 0.0,
            laserEndOffset: 0.0,
            laserStartLength: 0.0,
            laserWidth: 0.0,
            laserStartTime: 0,
            laserDuration: 0,
            laserDespawnDuration: 0,
            laserHitboxStartTime: 0,
            laserHitboxEndDelay: 0,
            countA: 0,
            countB: 0,
            aimMode: 0,
            unknown1FA: 0,
            transformFlags: 0,
            spawnSound: 0,
            transformSound: 0,
            transformStartIndex: 0,
            templateSprites: null_mut(),
        };
        fields.set_angleABits(0x7fc0_abcd);
        assert_eq!(fields.angleABits(), 0x7fc0_abcd);
        fields.set_speedABits(0x4000_0000);
        assert_eq!(fields.speedABits(), 0x4000_0000);
        assert_eq!(fields.speedA, 2.0);
    }

    #[test]
    fn runtime_view_constructor_and_item_drop_alias() {
        let mut runtime = EnemyRuntimeView::new();
        assert_eq!(runtime.life, 0);
        assert_eq!(runtime.scoreReward, 0);
        unsafe {
            assert_eq!(runtime.bulletPatterns[0].fields.transformSound, -1);
            assert_eq!(runtime.bulletPatterns[7].fields.transformSound, -1);
        }
        runtime.itemDrops.mainItemType = 0x1122_3344;
        runtime.itemDrops.radiusX = 1.5;
        assert_eq!(runtime.itemDropRawWordsConst()[0], 0x1122_3344);
        runtime.itemDropRawWords()[1] = 0x5566_7788;
        assert_eq!(runtime.itemDrops.countsByKind[0], 0x5566_7788);
    }

    #[test]
    fn enemy_manager_effect_resource_aliases() {
        let mut manager: EnemyManagerView =
            unsafe { MaybeUninit::<EnemyManagerView>::zeroed().assume_init() };
        assert!(manager.stageAnimationAnm().is_null());
        let fake = 0x1000usize as *mut AnmLoadedView;
        manager.set_stageAnimationAnm(fake);
        assert_eq!(manager.stageAnimationAnm(), fake);
        assert_eq!(manager.effectResources[2], fake as *mut c_void);
        let fake2 = 0x2000usize as *mut AnmLoadedView;
        manager.loadedAnmResources()[1] = fake2;
        assert_eq!(manager.effectResources[1], fake2 as *mut c_void);
    }

    // Offsets of pointer-free leading members hold on every target.
    #[test]
    fn pointer_free_offsets_match_native() {
        assert_eq!(offset_of!(EnemyPositionInterpolationView, timer), 0x30);
        assert_eq!(offset_of!(EnemyScalarInterpolationView, timer), 0x20);
    }

    #[cfg(target_pointer_width = "32")]
    #[test]
    fn native_32bit_layouts() {
        assert_eq!(size_of::<PlayerFloat3>(), 0x0c);
        assert_eq!(size_of::<PlayerTimerView>(), 0x14);
        assert_eq!(size_of::<EnemyInterpolationTimerView>(), 0x14);
        assert_eq!(size_of::<EnemyPositionInterpolationView>(), 0x4c);
        assert_eq!(size_of::<EnemyScalarInterpolationView>(), 0x3c);
        assert_eq!(size_of::<EnemyListNodeView>(), 0x0c);
        assert_eq!(size_of::<EnemyCallbackThresholdView>(), 0x10);
        assert_eq!(size_of::<EnemyRuntimeTimerView>(), 0x14);
        assert_eq!(size_of::<EnemyOwnedAllocationNodeView>(), 0x08);
        assert_eq!(size_of::<EclVmScalar>(), 4);

        assert_eq!(size_of::<EnemyBulletPatternFieldsView>(), 0x210);
        assert_eq!(offset_of!(EnemyBulletPatternFieldsView, spriteId), 0);
        assert_eq!(offset_of!(EnemyBulletPatternFieldsView, spriteVariant), 2);
        assert_eq!(offset_of!(EnemyBulletPatternFieldsView, spawnPositionX), 4);
        assert_eq!(offset_of!(EnemyBulletPatternFieldsView, spawnPositionY), 8);
        assert_eq!(offset_of!(EnemyBulletPatternFieldsView, spawnPositionZ), 0x0c);
        assert_eq!(offset_of!(EnemyBulletPatternFieldsView, angleA), 0x10);
        assert_eq!(offset_of!(EnemyBulletPatternFieldsView, angleB), 0x14);
        assert_eq!(offset_of!(EnemyBulletPatternFieldsView, speedA), 0x18);
        assert_eq!(offset_of!(EnemyBulletPatternFieldsView, speedB), 0x1c);
        assert_eq!(offset_of!(EnemyBulletPatternFieldsView, transforms), 0x020);
        assert_eq!(size_of::<[BulletTransformRecordView; 18]>(), 0x1b0);
        assert_eq!(offset_of!(EnemyBulletPatternFieldsView, laserStartOffset), 0x1d0);
        assert_eq!(offset_of!(EnemyBulletPatternFieldsView, laserEndOffset), 0x1d4);
        assert_eq!(offset_of!(EnemyBulletPatternFieldsView, laserStartLength), 0x1d8);
        assert_eq!(offset_of!(EnemyBulletPatternFieldsView, laserWidth), 0x1dc);
        assert_eq!(offset_of!(EnemyBulletPatternFieldsView, laserStartTime), 0x1e0);
        assert_eq!(offset_of!(EnemyBulletPatternFieldsView, laserDuration), 0x1e4);
        assert_eq!(offset_of!(EnemyBulletPatternFieldsView, laserDespawnDuration), 0x1e8);
        assert_eq!(offset_of!(EnemyBulletPatternFieldsView, laserHitboxStartTime), 0x1ec);
        assert_eq!(offset_of!(EnemyBulletPatternFieldsView, laserHitboxEndDelay), 0x1f0);
        assert_eq!(offset_of!(EnemyBulletPatternFieldsView, countA), 0x1f4);
        assert_eq!(offset_of!(EnemyBulletPatternFieldsView, countB), 0x1f6);
        assert_eq!(offset_of!(EnemyBulletPatternFieldsView, aimMode), 0x1f8);
        assert_eq!(offset_of!(EnemyBulletPatternFieldsView, transformFlags), 0x1fc);
        assert_eq!(offset_of!(EnemyBulletPatternFieldsView, spawnSound), 0x200);
        assert_eq!(offset_of!(EnemyBulletPatternFieldsView, transformSound), 0x204);
        assert_eq!(offset_of!(EnemyBulletPatternFieldsView, transformStartIndex), 0x208);
        assert_eq!(offset_of!(EnemyBulletPatternFieldsView, templateSprites), 0x20c);
        assert_eq!(size_of::<EnemyBulletPatternView>(), 0x210);

        assert_eq!(size_of::<EnemyEclInstructionView>(), 0x24);
        assert_eq!(size_of::<[EclVmScalar; 1]>(), 4);

        assert_eq!(size_of::<EnemyEclContextView>(), 0x1018);
        assert_eq!(offset_of!(EnemyEclContextView, stack), 0x08);
        assert_eq!(offset_of!(EnemyEclContextView, unknown1010), 0x1010);
        assert_eq!(offset_of!(EnemyEclContextView, operandResolver), 0x1014);
        assert_eq!(size_of::<EnemyOwnedAllocationNodeView>(), 0x08);
        assert_eq!(size_of::<EnemyEclHostBaseView>(), 0x103c);
        assert_eq!(offset_of!(EnemyEclHostBaseView, activeEclContext), 0x004);
        assert_eq!(offset_of!(EnemyEclHostBaseView, embeddedEclContext), 0x008);
        assert_eq!(offset_of!(EnemyEclHostBaseView, ownedAllocations), 0x1034);
        assert_eq!(size_of::<EnemyFullObjectView>(), 0x2518);
        assert_eq!(offset_of!(EnemyFullObjectView, activeEclContext), 0x004);
        assert_eq!(offset_of!(EnemyFullObjectView, embeddedEclContext), 0x008);
        assert_eq!(offset_of!(EnemyFullObjectView, flags1028), 0x1028);
        assert_eq!(offset_of!(EnemyFullObjectView, eclContextMirror), 0x1030);
        assert_eq!(offset_of!(EnemyFullObjectView, ownedAllocations), 0x1034);
        assert_eq!(offset_of!(EnemyFullObjectView, runtime), 0x103c);

        assert_eq!(size_of::<EnemyRuntimeView>(), 0x14dc);
        assert_eq!(offset_of!(EnemyRuntimeView, worldMotion), 0x02c);
        assert_eq!(offset_of!(EnemyRuntimeView, offsetMotion), 0x058);
        assert_eq!(offset_of!(EnemyRuntimeView, baseMotion), 0x084);
        assert_eq!(offset_of!(EnemyRuntimeView, damageHitbox), 0x0b0);
        assert_eq!(offset_of!(EnemyRuntimeView, playerCollisionHitbox), 0x0b8);
        assert_eq!(offset_of!(EnemyRuntimeView, managedVmIds), 0x0c0);
        assert_eq!(offset_of!(EnemyRuntimeView, selectedAnmResourceIndex), 0x0e8);
        assert_eq!(offset_of!(EnemyRuntimeView, primaryAnmResourceIndex), 0x0ec);
        assert_eq!(offset_of!(EnemyRuntimeView, primaryAnmScriptIndex), 0x0f0);
        assert_eq!(offset_of!(EnemyRuntimeView, animationBaseScript), 0x0f4);
        assert_eq!(offset_of!(EnemyRuntimeView, animationDirection), 0x0f8);
        assert_eq!(offset_of!(EnemyRuntimeView, eclVariables), 0x0fc);
        assert_eq!(offset_of!(EnemyRuntimeView, updateTimer), 0x11c);
        assert_eq!(offset_of!(EnemyRuntimeView, listNode), 0x130);
        assert_eq!(offset_of!(EnemyRuntimeView, positionInterpolation0), 0x13c);
        assert_eq!(offset_of!(EnemyRuntimeView, positionInterpolation1), 0x188);
        assert_eq!(offset_of!(EnemyRuntimeView, scalarInterpolation0), 0x1d4);
        assert_eq!(offset_of!(EnemyRuntimeView, scalarInterpolation1), 0x210);
        assert_eq!(offset_of!(EnemyRuntimeView, scalarInterpolation2), 0x24c);
        assert_eq!(offset_of!(EnemyRuntimeView, scalarInterpolation3), 0x288);
        assert_eq!(offset_of!(EnemyRuntimeView, bulletPatterns), 0x2c4);
        assert_eq!(offset_of!(EnemyRuntimeView, bulletPatternOffsets), 0x1344);
        assert_eq!(offset_of!(EnemyRuntimeView, visibilityExtentX), 0x13a4);
        assert_eq!(offset_of!(EnemyRuntimeView, scoreReward), 0x13bc);
        assert_eq!(offset_of!(EnemyRuntimeView, life), 0x13c0);
        assert_eq!(offset_of!(EnemyRuntimeView, lifeGaugeReference), 0x13c4);
        assert_eq!(offset_of!(EnemyRuntimeView, lifeToNextCallback), 0x13c8);
        assert_eq!(offset_of!(EnemyRuntimeView, itemDrops), 0x13cc);
        assert_eq!(offset_of!(EnemyRuntimeView, deathSoundId), 0x1408);
        assert_eq!(offset_of!(EnemyRuntimeView, deathEffectScript), 0x140c);
        assert_eq!(offset_of!(EnemyRuntimeView, damageFlashFrames), 0x1414);
        assert_eq!(offset_of!(EnemyRuntimeView, damageReductionTimer), 0x141c);
        assert_eq!(offset_of!(EnemyRuntimeView, playerCollisionTimer), 0x1430);
        assert_eq!(offset_of!(EnemyRuntimeView, flags), 0x1444);
        assert_eq!(offset_of!(EnemyRuntimeView, managerSlot), 0x1450);
        assert_eq!(offset_of!(EnemyRuntimeView, bulletProtectionRadiusSquared), 0x1454);
        assert_eq!(offset_of!(EnemyRuntimeView, callbackThresholds), 0x1458);
        assert_eq!(offset_of!(EnemyRuntimeView, owner), 0x14d8);

        assert_eq!(size_of::<EnemyManagerView>(), 0x68);
        assert_eq!(offset_of!(EnemyManagerView, effectResources), 0x30);
        assert_eq!(offset_of!(EnemyManagerView, timer), 0x40);
        assert_eq!(offset_of!(EnemyManagerView, scriptDatabase), 0x54);
        assert_eq!(offset_of!(EnemyManagerView, enemyListHead), 0x58);
        assert_eq!(offset_of!(EnemyManagerView, activeEnemyCount), 0x60);
    }
}
