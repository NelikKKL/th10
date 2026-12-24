// Port of Enemy.hpp + Enemy.cpp (all view types, enums, constants, inline
// methods, aliases, extern globals and the Enemy.cpp bodies).
//
// Enemy.cpp out-of-line members ported here:
//   - EnemyMotionView::AdvanceMotion
//   - EnemyRuntimeVectorView::FromAngleMagnitude
//   - EnemyScalarInterpolationView::Evaluate
//   - EnemyEclHostBaseView::DispatchEclInstruction / ReadIntOperand /
//     ResolveIntOperand / ReadFloatOperand / ResolveFloatOperand /
//     ReleaseEclAllocations / ResetEclState / SetSubroutine / destructor
//   - EnemyFullObjectView::EnemyFullObjectView (construct_at/new_boxed) /
//     DispatchEclInstruction / ReadIntOperand / ResolveIntOperand /
//     ReadFloatOperand / ResolveFloatOperand / destructor
//   - EnemyManagerView::EnemyManagerView (new/construct_at) / Initialize /
//     SuspendCallbacks / destructor
//   - EnemyEclResourceBaseView / EnemyEclResourceView (LoadPackage/LoadFile/
//     GetScriptData/destructor)
//   - EnemyManagerClear / EnemySpawn / EnemyFinalizeDeath / EnemyManagerUpdate /
//     EnemyManagerUpdateCallback / EnemyManagerDrawCallback / EnemyManagerCreate /
//     EnemyRuntimeUpdate / EnemyAngleFromPlayer / Fn00417800 /
//     EclVmScriptDatabase::CreateHost
//   - EnemyEclContextView::EnemyEclContextView (empty; `new()` mirrors it)
//   - EnemyBulletPatternView::EnemyBulletPatternView (mirrored by `new()`)
//
// Still owned by EnemyEclDispatcher.cpp (not ported here):
//   - EnemyRuntimeView::DispatchEclInstruction (local todo!() stub),
//     EnemyRuntimeView::ReadIntArgument / ResolveIntArgument / ReadFloatArgument /
//     ResolveFloatArgument / ReadRawIntArgument / ReadRawFloatArgument
//
// Dependencies:
//   - BulletTransform.hpp -> crate::BulletTransform::BulletTransformRecordView.
//   - Player.hpp (PlayerFloat3, PlayerTimerView) is still represented by the
//     BulletManager.rs placeholder types; Enemy.cpp Player field accesses use
//     the native Player.hpp offsets via small helpers.
//   - EnemyEclResourceView / EnemyCallbackNodeView now use the real Enemy.cpp
//     layouts.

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

// Canonical PlayerFloat3 (same 12-byte layout and helpers) lives in
// BulletManager.rs; re-exported so both modules share one type.
pub use crate::BulletManager::PlayerFloat3;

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

// Enemy.cpp: EnemyChainCallback typedef.
pub type EnemyChainCallback =
    Option<unsafe extern "C" fn(manager: *mut EnemyManagerView) -> i32>;

// Enemy.cpp: EnemyCallbackNodeView (shared 0x24-byte chain-node view at
// native pointer width; the ChainElem prefix layout).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct EnemyCallbackNodeView {
    pub priority: i32,
    pub flags: u32,
    pub callback: EnemyChainCallback,
    pub unknown00C: *mut c_void,
    pub unknown010: *mut c_void,
    pub self14: *mut EnemyCallbackNodeView,
    pub unknown018: *mut c_void,
    pub unknown01C: *mut c_void,
    pub owner: *mut EnemyManagerView,
}

// Enemy.cpp: EnemyEclResourceBaseView derives EclVmScriptDatabase and keeps
// the same 0x1098-byte layout (only LoadPackage/GetScriptData/destructor added).
#[repr(C)]
pub struct EnemyEclResourceBaseView {
    pub database: crate::EclVm::EclVmScriptDatabase,
}

// Enemy.cpp: EnemyEclResourceView derives EnemyEclResourceBaseView and adds
// LoadPackage/LoadFile; same 0x1098-byte layout. `base` sits at offset zero so
// casts to *mut EclVmScriptDatabase preserve the vtable/prefix shape.
#[repr(C)]
pub struct EnemyEclResourceView {
    pub base: EnemyEclResourceBaseView,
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

// Out-of-line free functions from Enemy.hpp/Enemy.cpp are defined at the end
// of this file (Enemy.cpp port section).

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

// ===========================================================================
// Enemy.cpp port
// ===========================================================================

use crate::AnmManager::{
    g_AnmRenderManagerView, AnmColorView, AnmFloat3View, AnmVmFloat3InterpolationView,
    AnmSetVmScriptIndexAndExecute,
};
use crate::BulletManager::Player;
use crate::Chain::ChainElem;
use crate::EclVm::{EclVmScriptDatabase, EclVmScriptFileHeader, EclVmSubroutineEntry};
use crate::EnemyGameState::g_EnemyGameState;
use crate::EnemyPrimaryResources::g_EnemyPrimaryResourceOwner;

// Enemy.cpp: EnemyEclOperandSelector (negative selectors observed in the
// 0x00411FC0 / 0x00412350 operand readers).
pub type EnemyEclOperandSelector = i32;
pub const ENEMY_ECL_OPERAND_RANDOM_U32: i32 = -10000;
pub const ENEMY_ECL_OPERAND_RANDOM_UNIT: i32 = -9999;
pub const ENEMY_ECL_OPERAND_RANDOM_ANGLE: i32 = -9998;
pub const ENEMY_ECL_OPERAND_WORLD_X_A: i32 = -9997;
pub const ENEMY_ECL_OPERAND_POSITION_Y_A: i32 = -9996;
pub const ENEMY_ECL_OPERAND_OFFSET_X_A: i32 = -9995;
pub const ENEMY_ECL_OPERAND_OFFSET_Y_A: i32 = -9994;
pub const ENEMY_ECL_OPERAND_BASE_X_A: i32 = -9993;
pub const ENEMY_ECL_OPERAND_BASE_Y_A: i32 = -9992;
pub const ENEMY_ECL_OPERAND_PLAYER_X_A: i32 = -9991;
pub const ENEMY_ECL_OPERAND_PLAYER_Y_A: i32 = -9990;
pub const ENEMY_ECL_OPERAND_ANGLE_TO_PLAYER_WORLD: i32 = -9989;
pub const ENEMY_ECL_OPERAND_UPDATE_TIMER: i32 = -9988;
pub const ENEMY_ECL_OPERAND_RANDOM_SIGNED: i32 = -9987;
pub const ENEMY_ECL_OPERAND_FLAG_10000: i32 = -9986;
pub const ENEMY_ECL_OPERAND_INT_0: i32 = -9985;
pub const ENEMY_ECL_OPERAND_INT_1: i32 = -9984;
pub const ENEMY_ECL_OPERAND_INT_2: i32 = -9983;
pub const ENEMY_ECL_OPERAND_INT_3: i32 = -9982;
pub const ENEMY_ECL_OPERAND_FLOAT_0: i32 = -9981;
pub const ENEMY_ECL_OPERAND_FLOAT_1: i32 = -9980;
pub const ENEMY_ECL_OPERAND_FLOAT_2: i32 = -9979;
pub const ENEMY_ECL_OPERAND_FLOAT_3: i32 = -9978;
pub const ENEMY_ECL_OPERAND_WORLD_X_B: i32 = -9977;
pub const ENEMY_ECL_OPERAND_POSITION_Y_B: i32 = -9976;
pub const ENEMY_ECL_OPERAND_OFFSET_X_B: i32 = -9975;
pub const ENEMY_ECL_OPERAND_OFFSET_Y_B: i32 = -9974;
pub const ENEMY_ECL_OPERAND_BASE_X_B: i32 = -9973;
pub const ENEMY_ECL_OPERAND_BASE_Y_B: i32 = -9972;
pub const ENEMY_ECL_OPERAND_OFFSET_VALUE1C: i32 = -9971;
pub const ENEMY_ECL_OPERAND_BASE_VALUE1C: i32 = -9970;
pub const ENEMY_ECL_OPERAND_OFFSET_VALUE18: i32 = -9969;
pub const ENEMY_ECL_OPERAND_BASE_VALUE18: i32 = -9968;
pub const ENEMY_ECL_OPERAND_OFFSET_VALUE20: i32 = -9967;
pub const ENEMY_ECL_OPERAND_BASE_VALUE20: i32 = -9966;
pub const ENEMY_ECL_OPERAND_PLAYER_X_B: i32 = -9965;
pub const ENEMY_ECL_OPERAND_PLAYER_Y_B: i32 = -9964;
pub const ENEMY_ECL_OPERAND_SPECIAL_ENEMY_X: i32 = -9963;
pub const ENEMY_ECL_OPERAND_SPECIAL_ENEMY_Y: i32 = -9962;
pub const ENEMY_ECL_OPERAND_PRIMARY_VM_VALUE38A: i32 = -9961;
pub const ENEMY_ECL_OPERAND_RANK: i32 = -9960;
pub const ENEMY_ECL_OPERAND_DIFFICULTY: i32 = -9959;
pub const ENEMY_ECL_OPERAND_WORLD_VELOCITY_ANGLE: i32 = -9958;
pub const ENEMY_ECL_OPERAND_ONE: i32 = -9957;
pub const ENEMY_ECL_OPERAND_ANGLE_TO_PLAYER_OFFSET: i32 = -9956;
pub const ENEMY_ECL_OPERAND_ANGLE_TO_PLAYER_BASE: i32 = -9955;
pub const ENEMY_ECL_OPERAND_LIFE: i32 = -9954;
pub const ENEMY_ECL_OPERAND_DIFFICULTY_IS_0: i32 = -9953;
pub const ENEMY_ECL_OPERAND_DIFFICULTY_IS_1: i32 = -9952;
pub const ENEMY_ECL_OPERAND_DIFFICULTY_IS_2: i32 = -9951;
pub const ENEMY_ECL_OPERAND_DIFFICULTY_IS_3: i32 = -9950;

// Enemy.cpp: EnemyManagedVmView / EnemyManagedVmListNodeView partial layout
// views over AnmVmView (offsets 0x14 children, 0x300 color, 0x35C flags,
// 0x38A value38A on the 32-bit target).
#[repr(C)]
pub struct EnemyManagedVmListNodeView {
    pub vm: *mut EnemyManagedVmView,
    pub next: *mut EnemyManagedVmListNodeView,
}

#[repr(C)]
pub struct EnemyManagedVmView {
    pub id: u32,
    pub unknown004: [u8; 0x10],
    pub children: *mut EnemyManagedVmListNodeView,
    pub childState: i32,
    pub unknown01C: [u8; 0x2e4],
    pub color: u32,
    pub unknown304: [u8; 0x58],
    pub flags: u32,
    pub unknown360: [u8; 0x2a],
    pub value38A: i16,
}

// Enemy.cpp: EnemyAnimationOwnerView / EnemyPrimaryResourceOwnerView.
#[repr(C)]
pub struct EnemyAnimationOwnerView {
    pub unknown000000: [u8; 0x3ad090],
    pub resourceSlots: [*mut c_void; 4],
}

// Enemy.cpp: EnemyCriticalSectionView (24-byte Win32 CRITICAL_SECTION storage).
#[repr(C)]
pub struct EnemyCriticalSectionView {
    pub storage: [u8; 0x18],
}

impl EnemyCriticalSectionView {
    pub const fn new() -> Self {
        Self { storage: [0; 0x18] }
    }
}

// Enemy.cpp: EnemyAnimationModeView (value28 gates the two animation script
// versions in EnemyRuntimeUpdate).
#[repr(C)]
pub struct EnemyAnimationModeView {
    pub unknown000: [u8; 0x28],
    pub value28: i32,
}

// ---------------------------------------------------------------------------
// Enemy.cpp globals (ProductData.asm initial contents)
// ---------------------------------------------------------------------------

pub static mut g_EnemyPositionOffsetDelta: PlayerFloat3 = PlayerFloat3::new();
pub static mut g_EnemyDamageProcessedFlag: i32 = 0;
pub static mut g_EnemySpawnLayerIndex: i32 = 0;
pub static mut g_EnemyCallbackManager: *mut c_void = null_mut();
pub static mut g_EnemyCallbackCriticalSection: EnemyCriticalSectionView =
    EnemyCriticalSectionView::new();
pub static mut g_EnemyCallbackLockDepth: u8 = 0;
pub static mut g_EnemyAnimationOwner: *mut EnemyAnimationOwnerView = null_mut();
pub static mut g_EnemyEclFilenameBuffer: [u8; 328] = [0; 328];
pub static mut g_EnemyRank: i32 = 0;
pub static mut g_EnemyDifficulty: i32 = 0;
pub static mut g_EnemyAnimationMode: *mut EnemyAnimationModeView = null_mut();

// Shift-JIS "\x83\x66\x81\x5b\x83\x5e\x82\xaa\x89\xf3\x82\xea\x82\xc4\x82\xa2\x82\xdc\x82\xb7\x0d\x0a"
// decoded to UTF-8 ("データが壊れています\r\n"); GameErrorContext::Log takes
// UTF-8 text in the web port.
pub static g_EnemyResourceLoadErrorFormat: &str = "データが壊れています\r\n";

// Side table pairing each leaked ECL file image with its boxed-slice length so
// EnemyManagerView's destructor can reconstruct Box<[u8]> and free it.
static mut g_EnemyEclFileAllocations: Vec<(*mut c_void, usize)> = Vec::new();

unsafe fn enemy_record_ecl_allocation(ptr: *mut c_void, len: usize) {
    let table = &mut *core::ptr::addr_of_mut!(g_EnemyEclFileAllocations);
    table.push((ptr, len));
}

unsafe fn enemy_free_ecl_allocation(ptr: *mut c_void) {
    if ptr.is_null() {
        return;
    }
    let table = &mut *core::ptr::addr_of_mut!(g_EnemyEclFileAllocations);
    let mut found: Option<(*mut c_void, usize)> = None;
    let mut index = 0usize;
    while index < table.len() {
        if table[index].0 == ptr {
            found = Some(table.remove(index));
            break;
        }
        index += 1;
    }
    if let Some((allocation, len)) = found {
        if !allocation.is_null() {
            let slice = core::ptr::slice_from_raw_parts_mut(allocation as *mut u8, len);
            drop(Box::from_raw(slice));
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EnemyFloat3SumView {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

impl Sub<AnmFloat3View> for EnemyFloat3SumView {
    type Output = AnmFloat3View;
    fn sub(self, position: AnmFloat3View) -> AnmFloat3View {
        AnmFloat3View::from_xyz(
            self.x - position.x,
            self.y - position.y,
            self.z - position.z,
        )
    }
}

// C++ Player layout offsets used by Enemy.cpp (Player.hpp).
const PLAYER_RUNTIME_STATE_OFFSET: usize = 0x458;
const PLAYER_SHOTS_OFFSET: usize = 0x49c;
const PLAYER_SHOT_STRIDE: usize = 0x5c;
const PLAYER_SHOT_TRACKED_ENEMY_OFFSET: usize = 0x4c;
const PLAYER_TRACKED_ENEMY_OFFSET: usize = 0x3504;
const PLAYER_TRACKED_ENEMY_VALID_OFFSET: usize = 0x3508;

unsafe fn enemy_player_runtime_state(player: *mut Player) -> i32 {
    *((player as *mut u8).add(PLAYER_RUNTIME_STATE_OFFSET) as *const i32)
}

unsafe fn enemy_player_tracked_enemy_slot(
    player: *mut Player,
) -> *mut *mut EnemyFullObjectView {
    (player as *mut u8).add(PLAYER_TRACKED_ENEMY_OFFSET) as *mut *mut EnemyFullObjectView
}

unsafe fn enemy_player_tracked_enemy_valid(player: *mut Player) -> *mut u8 {
    (player as *mut u8).add(PLAYER_TRACKED_ENEMY_VALID_OFFSET)
}

unsafe fn enemy_player_shot_tracked_enemy_slot(
    player: *mut Player,
    index: usize,
) -> *mut *mut EnemyFullObjectView {
    (player as *mut u8)
        .add(
            PLAYER_SHOTS_OFFSET
                + index.wrapping_mul(PLAYER_SHOT_STRIDE)
                + PLAYER_SHOT_TRACKED_ENEMY_OFFSET,
        ) as *mut *mut EnemyFullObjectView
}

unsafe fn enemy_special_enemy_x() -> f32 {
    let manager = crate::Gui::g_EnemyManager;
    if manager.is_null() {
        return 0.0f32;
    }
    let slot = (*manager).specialEnemySlots[0];
    if slot.is_null() {
        return 0.0f32;
    }
    (*slot).runtime.worldMotion.position.x
}

unsafe fn enemy_special_enemy_y() -> f32 {
    let manager = crate::Gui::g_EnemyManager;
    if manager.is_null() {
        return 0.0f32;
    }
    let slot = (*manager).specialEnemySlots[0];
    if slot.is_null() {
        return 0.0f32;
    }
    (*slot).runtime.worldMotion.position.y
}

unsafe fn enemy_main_sound_queue() -> *mut crate::EnemySoundQueue::EnemySoundQueueView {
    core::ptr::addr_of_mut!(crate::Main::g_MainSoundOwner)
        as *mut crate::EnemySoundQueue::EnemySoundQueueView
}

unsafe fn enemy_cstr_len(s: *const u8) -> usize {
    let mut length = 0usize;
    while *s.add(length) != 0 {
        length += 1;
    }
    length
}

// ---------------------------------------------------------------------------
// Small helpers from Enemy.cpp
// ---------------------------------------------------------------------------

// Enemy.cpp: SnapEnemyMotionToHundredths (static __forceinline)
#[inline]
unsafe fn SnapEnemyMotionToHundredths(motion: *mut EnemyMotionView) {
    let xPosition = (*motion).position.x;
    let xScaled = (xPosition * 100.0f32) as f64;
    (*motion).position.x = (xScaled.floor() * (0.01f32 as f64)) as f32;
    let yFloored = (((*motion).position.y * 100.0f32) as f64).floor() as f32;
    (*motion).position.y = yFloored * 0.01f32;
}

// Enemy.cpp: ResetEnemyManagerTimer (static inline)
unsafe fn ResetEnemyManagerTimer(timer: *mut PlayerTimerView) {
    if ((*timer).flags & 1u32) == 0 {
        (*timer).current = 0;
        (*timer).previous = -999999;
        (*timer).subframe = 0.0f32;
        (*timer).scale =
            core::ptr::addr_of_mut!(crate::GameScoreState::g_PlayerTimerScale);
        (*timer).flags |= 1u32;
    }
    (*timer).current = 0;
    (*timer).subframe = 0.0f32;
    (*timer).previous = -1;
}

// Enemy.cpp: ClearEnemyLifeCounters (static __forceinline)
#[inline]
unsafe fn ClearEnemyLifeCounters(runtime: *mut EnemyRuntimeView) {
    (*runtime).life = 0;
    (*runtime).lifeGaugeReference = 0;
    (*runtime).lifeToNextCallback = 0;
}

// Enemy.cpp: RemoveEnemyCallbackNode (static)
unsafe fn RemoveEnemyCallbackNode(node: *mut EnemyCallbackNodeView) {
    let chain = crate::Chain::g_Chain;
    if node.is_null() {
        return;
    }
    let criticalSection = core::ptr::addr_of_mut!(g_EnemyCallbackCriticalSection)
        as *mut crate::Platform::CRITICAL_SECTION;
    crate::Platform::EnterCriticalSection(&mut *criticalSection);
    g_EnemyCallbackLockDepth = g_EnemyCallbackLockDepth.wrapping_add(1);
    if !chain.is_null() {
        (*chain).UnregisterElem(node as *mut ChainElem);
    }
    crate::Platform::LeaveCriticalSection(&mut *criticalSection);
    g_EnemyCallbackLockDepth = g_EnemyCallbackLockDepth.wrapping_sub(1);
}

impl EnemyRuntimeVectorView {
    // Enemy.cpp: 0x0044C5D0 EnemyRuntimeVectorView::FromAngleMagnitude
    pub fn FromAngleMagnitude(&mut self, angle: f32, magnitude: f32) {
        self.x = (angle as f64).cos() as f32 * magnitude;
        self.y = (angle as f64).sin() as f32 * magnitude;
    }
}

impl EnemyScalarInterpolationView {
    // Enemy.cpp: 0x00412AC0 EnemyScalarInterpolationView::Evaluate
    pub fn Evaluate(&mut self, output: *mut EnemyFloat2) -> *mut EnemyFloat2 {
        unsafe {
            if self.duration > 0 {
                self.timer.Tick();
                if self.timer.current >= self.duration {
                    self.timer.SetCurrent(self.duration);
                    self.duration = 0;
                    if self.mode != crate::AnmManager::ANM_INTERPOLATION_ADD {
                        *output = self.r#final;
                        return output;
                    }
                    *output = self.initial;
                    return output;
                }
            }

            if self.mode == crate::AnmManager::ANM_INTERPOLATION_ADD {
                let initialValue = self.initial;
                self.initial = initialValue + self.r#final;
                *output = self.initial;
                return output;
            }

            if self.mode == crate::AnmManager::ANM_INTERPOLATION_ACCELERATE {
                let initialValue = self.initial;
                self.initial = initialValue + self.finalTangent;
                self.finalTangent = self.finalTangent + self.r#final;
                *output = self.initial;
                return output;
            }

            if self.mode == crate::AnmManager::ANM_INTERPOLATION_HERMITE {
                let value = self.timer.subframe / self.duration as f32;
                let twiceValue = value + value;
                let minusOne = value - 1.0f32;
                let initialWeight = (1.0f32 + twiceValue) * minusOne * minusOne;
                let finalWeight = (3.0f32 - twiceValue) * value * value;
                let initialTangentWeight =
                    (1.0f32 - value) * (1.0f32 - value) * value;
                let finalTangentWeight = minusOne * value * value;
                *output = self.initial * initialWeight
                    + self.r#final * finalWeight
                    + self.initialTangent * initialTangentWeight
                    + self.finalTangent * finalTangentWeight;
                return output;
            }

            let value = crate::AnmManager::CalculateAnmInterpolation(
                self.mode,
                self.timer.subframe,
                self.duration as f32,
            );
            *output = (self.r#final - self.initial) * value + self.initial;
            output
        }
    }
}

impl EnemyMotionView {
    // Enemy.cpp: 0x0044C2A0 EnemyMotionView::AdvanceMotion
    pub fn AdvanceMotion(&mut self) {
        unsafe {
            if (self.flags & 1u32) == 0 {
                let positionX = self.position.x;
                self.position.x = self.velocity.x + positionX;
                self.position.y = self.velocity.y + self.position.y;
                self.position.z = self.velocity.z + self.position.z;
                SnapEnemyMotionToHundredths(self as *mut EnemyMotionView);
                return;
            } else {
                let mut polar = EnemyRuntimeVectorView::new();
                polar.FromAngleMagnitude(self.value1C, self.value20);
                polar.z = 0.0f32;
                self.position.x = polar.x + self.velocity.x;
                self.position.y = polar.y + self.velocity.y;
                self.position.z = polar.z + self.velocity.z;
            }
            SnapEnemyMotionToHundredths(self as *mut EnemyMotionView);
        }
    }
}

impl EnemyEclHostBaseView {
    // Enemy.cpp: 0x00450700 EnemyEclHostBaseView::SetSubroutine
    pub unsafe fn SetSubroutine(&mut self, name: *const u8) -> i32 {
        let database = self.scriptDatabase as *mut EclVmScriptDatabase;
        let context = self.activeEclContext;
        if database.is_null() || context.is_null() {
            return 0;
        }
        let instruction = (*database).FindSubroutine(name);
        (*context).currentInstruction = instruction as *mut EnemyEclInstructionView;
        (*context).set_currentTime(0.0f32);
        0
    }

    // Enemy.cpp: 0x0040C6E0 EnemyEclHostBaseView::ReleaseEclAllocations
    pub unsafe fn ReleaseEclAllocations(&mut self) {
        let mut node = self.ownedAllocations;
        while !node.is_null() {
            let next = (*node).next;
            // Original: ::operator delete(node->allocation);
            //           ::operator delete(node);
            // The payload allocation layout is not established yet (no source
            // writer in Enemy.cpp); node itself is a Rust Box allocation.
            if !(*node).allocation.is_null() {
                let _ = (*node).allocation;
            }
            drop(Box::from_raw(node));
            node = next;
        }
    }

    // Enemy.cpp: 0x0040C730 EnemyEclHostBaseView::ResetEclState
    pub unsafe fn ResetEclState(&mut self) {
        let context = core::ptr::addr_of_mut!(self.embeddedEclContext);
        (*context).set_currentTime(0.0f32);
        let mut flags = self.flags1028;
        flags &= !1u32;
        self.flags1028 = flags;
        (*context).currentInstruction = null_mut();
        (*context).operandResolver = self as *mut EnemyEclHostBaseView;
        (*context).unknown1010 = -1;
        self.value1020 = 0;
        self.activeEclContext = context;
        self.eclContextMirror = context;
        self.ownedAllocations = null_mut();
        self.value1038 = 0;
    }

    // Enemy.cpp: EnemyEclHostBaseView::DispatchEclInstruction / operand defaults.
    pub fn DispatchEclInstruction(&mut self) -> i32 {
        0
    }

    pub fn ReadIntOperand(&mut self, operand: i32) -> i32 {
        let _ = operand;
        0
    }

    pub fn ResolveIntOperand(&mut self, operand: i32) -> *mut i32 {
        let _ = operand;
        null_mut()
    }

    pub fn ReadFloatOperand(&mut self, operand: i32) -> f32 {
        let _ = operand;
        0.0f32
    }

    pub fn ResolveFloatOperand(&mut self, operand: i32) -> *mut f32 {
        let _ = operand;
        null_mut()
    }
}

impl Drop for EnemyEclHostBaseView {
    fn drop(&mut self) {
        unsafe {
            self.ReleaseEclAllocations();
        }
    }
}

impl EnemyRuntimeView {
    // EnemyEclDispatcher.cpp: EnemyRuntimeView::DispatchEclInstruction
    // (target 0x0040E770) is not ported yet; EnemyFullObjectView forwards here.
    pub fn DispatchEclInstruction(&mut self) -> i32 {
        todo!("EnemyEclDispatcher.cpp: EnemyRuntimeView::DispatchEclInstruction not ported yet")
    }
}

impl EnemyFullObjectView {
    // Enemy.cpp: 0x0040D830 EnemyFullObjectView::EnemyFullObjectView
    pub unsafe fn construct_at(
        this: *mut EnemyFullObjectView,
        eclSubroutineName: *const u8,
    ) {
        core::ptr::write_bytes(
            this as *mut u8,
            0,
            core::mem::size_of::<EnemyFullObjectView>(),
        );
        let retainedFlags = (*this).flags1028;
        let embedded = core::ptr::addr_of_mut!((*this).embeddedEclContext);
        (*embedded).set_currentTime(0.0f32);
        (*embedded).currentInstruction = null_mut();
        (*embedded).operandResolver = this as *mut EnemyEclHostBaseView;
        (*this).flags1028 = retainedFlags & !1u32;
        (*this).value1020 = 0;
        (*this).activeEclContext = embedded;
        (*embedded).unknown1010 = -1;
        (*this).eclContextMirror = embedded;
        (*this).ownedAllocations = null_mut();
        (*this).value1038 = 0;

        (*this).runtime.owner = this;

        (*this).runtime.positionInterpolation0.duration = 0;
        (*this).runtime.positionInterpolation1.duration = 0;
        (*this).runtime.scalarInterpolation0.duration = 0;
        (*this).runtime.scalarInterpolation1.duration = 0;
        (*this).runtime.scalarInterpolation2.duration = 0;
        (*this).runtime.scalarInterpolation3.duration = 0;

        (*this).runtime.damageHitbox.x = 24.0f32;
        (*this).runtime.damageHitbox.y = 24.0f32;
        (*this).runtime.playerCollisionHitbox.x = 24.0f32;
        (*this).runtime.playerCollisionHitbox.y = 24.0f32;

        (*this).runtime.managerSlot = -1;

        let listNode = core::ptr::addr_of_mut!((*this).runtime.listNode);
        (*listNode).enemy = this;
        (*listNode).next = null_mut();
        (*listNode).previous = null_mut();

        (*this).runtime.itemDrops.radiusY = 32.0f32;
        (*this).runtime.itemDrops.radiusX = 32.0f32;

        (*this).runtime.updateTimer.SetCurrent(0);
        (*this).runtime.damageReductionTimer.SetCurrent(0);
        (*this).runtime.playerCollisionTimer.SetCurrent(0);

        let manager = crate::Gui::g_EnemyManager;
        if !manager.is_null() {
            (*this).scriptDatabase = (*manager).scriptDatabase;
            let database = (*this).scriptDatabase as *mut EclVmScriptDatabase;
            if !database.is_null() {
                let instruction = (*database).FindSubroutine(eclSubroutineName);
                let context = (*this).activeEclContext;
                if !context.is_null() {
                    (*context).currentInstruction =
                        instruction as *mut EnemyEclInstructionView;
                    (*context).set_currentTime(0.0f32);
                }
            }
        }

        ClearEnemyLifeCounters(core::ptr::addr_of_mut!((*this).runtime));

        for index in 0..8usize {
            (*this).runtime.callbackThresholds[index].lifeThreshold = -1;
            (*this).runtime.callbackThresholds[index].timerThreshold = -1;
            (*this).runtime.callbackThresholds[index].lifeCallbackName =
                core::ptr::null();
        }
    }

    pub unsafe fn new_boxed(eclSubroutineName: *const u8) -> *mut EnemyFullObjectView {
        let mut uninit = Box::<EnemyFullObjectView>::new_uninit();
        let raw = uninit.as_mut_ptr() as *mut EnemyFullObjectView;
        EnemyFullObjectView::construct_at(raw, eclSubroutineName);
        Box::into_raw(uninit.assume_init())
    }

    // Enemy.cpp: 0x0040E760 EnemyFullObjectView::DispatchEclInstruction
    pub fn DispatchEclInstruction(&mut self) -> i32 {
        self.runtime.DispatchEclInstruction()
    }

    // Enemy.cpp: EnemyFullObjectView::ReadIntOperand
    pub fn ReadIntOperand(&mut self, operand: i32) -> i32 {
        unsafe {
            match operand {
                ENEMY_ECL_OPERAND_RANDOM_U32 => {
                    (*core::ptr::addr_of_mut!(crate::Rng::g_RngView))
                        .GetRandomU32() as i32
                }
                ENEMY_ECL_OPERAND_RANDOM_UNIT => {
                    (*core::ptr::addr_of_mut!(crate::Rng::g_RngView))
                        .GetRandomF32() as i32
                }
                ENEMY_ECL_OPERAND_RANDOM_SIGNED => {
                    (*core::ptr::addr_of_mut!(crate::Rng::g_RngView))
                        .GetRandomF32Signed() as i32
                }
                ENEMY_ECL_OPERAND_PLAYER_X_A
                | ENEMY_ECL_OPERAND_PLAYER_X_B => {
                    let player = crate::BulletManager::g_Player;
                    if player.is_null() {
                        0
                    } else {
                        (*player).drawPosition.x as i32
                    }
                }
                ENEMY_ECL_OPERAND_PLAYER_Y_A
                | ENEMY_ECL_OPERAND_PLAYER_Y_B => {
                    let player = crate::BulletManager::g_Player;
                    if player.is_null() {
                        0
                    } else {
                        (*player).drawPosition.y as i32
                    }
                }
                ENEMY_ECL_OPERAND_UPDATE_TIMER => self.runtime.updateTimer.current,
                ENEMY_ECL_OPERAND_FLAG_10000 => ((self.runtime.flags >> 16) & 1) as i32,
                ENEMY_ECL_OPERAND_INT_0 => self.runtime.eclVariables.integers[0],
                ENEMY_ECL_OPERAND_INT_1 => self.runtime.eclVariables.integers[1],
                ENEMY_ECL_OPERAND_INT_2 => self.runtime.eclVariables.integers[2],
                ENEMY_ECL_OPERAND_INT_3 => self.runtime.eclVariables.integers[3],
                ENEMY_ECL_OPERAND_FLOAT_0 => self.runtime.eclVariables.floats[0] as i32,
                ENEMY_ECL_OPERAND_FLOAT_1 => self.runtime.eclVariables.floats[1] as i32,
                ENEMY_ECL_OPERAND_FLOAT_2 => self.runtime.eclVariables.floats[2] as i32,
                ENEMY_ECL_OPERAND_FLOAT_3 => self.runtime.eclVariables.floats[3] as i32,
                ENEMY_ECL_OPERAND_WORLD_X_A | ENEMY_ECL_OPERAND_WORLD_X_B => {
                    self.runtime.worldMotion.position.x as i32
                }
                ENEMY_ECL_OPERAND_POSITION_Y_A
                | ENEMY_ECL_OPERAND_POSITION_Y_B => {
                    self.runtime.worldMotion.position.y as i32
                }
                ENEMY_ECL_OPERAND_OFFSET_X_A | ENEMY_ECL_OPERAND_OFFSET_X_B => {
                    self.runtime.offsetMotion.position.x as i32
                }
                ENEMY_ECL_OPERAND_OFFSET_Y_A | ENEMY_ECL_OPERAND_OFFSET_Y_B => {
                    self.runtime.offsetMotion.position.y as i32
                }
                ENEMY_ECL_OPERAND_BASE_X_A | ENEMY_ECL_OPERAND_BASE_X_B => {
                    self.runtime.baseMotion.position.x as i32
                }
                ENEMY_ECL_OPERAND_BASE_Y_A | ENEMY_ECL_OPERAND_BASE_Y_B => {
                    self.runtime.baseMotion.position.y as i32
                }
                ENEMY_ECL_OPERAND_OFFSET_VALUE1C => self.runtime.offsetMotion.value1C as i32,
                ENEMY_ECL_OPERAND_BASE_VALUE1C => self.runtime.baseMotion.value1C as i32,
                ENEMY_ECL_OPERAND_WORLD_VELOCITY_ANGLE => {
                    (self.runtime.worldMotion.velocity.y as f64)
                        .atan2(self.runtime.worldMotion.velocity.x as f64)
                        as i32
                }
                ENEMY_ECL_OPERAND_OFFSET_VALUE18 => self.runtime.offsetMotion.value18 as i32,
                ENEMY_ECL_OPERAND_BASE_VALUE18 => self.runtime.baseMotion.value18 as i32,
                ENEMY_ECL_OPERAND_OFFSET_VALUE20 => self.runtime.offsetMotion.value20 as i32,
                ENEMY_ECL_OPERAND_BASE_VALUE20 => self.runtime.baseMotion.value20 as i32,
                ENEMY_ECL_OPERAND_SPECIAL_ENEMY_X => enemy_special_enemy_x() as i32,
                ENEMY_ECL_OPERAND_SPECIAL_ENEMY_Y => enemy_special_enemy_y() as i32,
                ENEMY_ECL_OPERAND_PRIMARY_VM_VALUE38A => {
                    let slot = &mut self.runtime.managedVmIds.views[0];
                    let vm = slot.GetVm();
                    if vm.is_null() {
                        0
                    } else {
                        let value38A = *(*vm).ScriptIndex();
                        value38A as i32
                    }
                }
                ENEMY_ECL_OPERAND_RANK => g_EnemyRank,
                ENEMY_ECL_OPERAND_DIFFICULTY => g_EnemyDifficulty,
                ENEMY_ECL_OPERAND_LIFE => self.runtime.life,
                ENEMY_ECL_OPERAND_DIFFICULTY_IS_0 => (g_EnemyDifficulty == 0) as i32,
                ENEMY_ECL_OPERAND_DIFFICULTY_IS_1 => (g_EnemyDifficulty == 1) as i32,
                ENEMY_ECL_OPERAND_DIFFICULTY_IS_2 => (g_EnemyDifficulty == 2) as i32,
                ENEMY_ECL_OPERAND_DIFFICULTY_IS_3 => (g_EnemyDifficulty == 3) as i32,
                ENEMY_ECL_OPERAND_ONE => 1,
                _ => 0,
            }
        }
    }

    // Enemy.cpp: EnemyFullObjectView::ResolveIntOperand
    pub fn ResolveIntOperand(&mut self, operand: i32) -> *mut i32 {
        unsafe {
            match operand {
                ENEMY_ECL_OPERAND_INT_0 => {
                    &mut self.runtime.eclVariables.integers[0] as *mut i32
                }
                ENEMY_ECL_OPERAND_INT_1 => {
                    &mut self.runtime.eclVariables.integers[1] as *mut i32
                }
                ENEMY_ECL_OPERAND_INT_2 => {
                    &mut self.runtime.eclVariables.integers[2] as *mut i32
                }
                ENEMY_ECL_OPERAND_INT_3 => {
                    &mut self.runtime.eclVariables.integers[3] as *mut i32
                }
                _ => null_mut(),
            }
        }
    }

    // Enemy.cpp: EnemyFullObjectView::ReadFloatOperand
    pub fn ReadFloatOperand(&mut self, operand: i32) -> f32 {
        unsafe {
            match operand {
                ENEMY_ECL_OPERAND_RANDOM_U32 => {
                    (*core::ptr::addr_of_mut!(crate::Rng::g_RngView))
                        .GetRandomU32() as f32
                }
                ENEMY_ECL_OPERAND_RANDOM_UNIT => {
                    (*core::ptr::addr_of_mut!(crate::Rng::g_RngView))
                        .GetRandomF32()
                }
                ENEMY_ECL_OPERAND_RANDOM_SIGNED => {
                    (*core::ptr::addr_of_mut!(crate::Rng::g_RngView))
                        .GetRandomF32Signed()
                }
                ENEMY_ECL_OPERAND_RANDOM_ANGLE => {
                    (*core::ptr::addr_of_mut!(crate::Rng::g_RngView))
                        .GetRandomF32Signed()
                        * 3.1415927f32
                }
                ENEMY_ECL_OPERAND_PLAYER_X_A
                | ENEMY_ECL_OPERAND_PLAYER_X_B => {
                    let player = crate::BulletManager::g_Player;
                    if player.is_null() {
                        0.0f32
                    } else {
                        (*player).drawPosition.x
                    }
                }
                ENEMY_ECL_OPERAND_PLAYER_Y_A
                | ENEMY_ECL_OPERAND_PLAYER_Y_B => {
                    let player = crate::BulletManager::g_Player;
                    if player.is_null() {
                        0.0f32
                    } else {
                        (*player).drawPosition.y
                    }
                }
                ENEMY_ECL_OPERAND_ANGLE_TO_PLAYER_WORLD => EnemyAngleFromPlayer(
                    crate::BulletManager::g_Player,
                    core::ptr::addr_of!(self.runtime.worldMotion.position),
                ),
                ENEMY_ECL_OPERAND_UPDATE_TIMER => self.runtime.updateTimer.subframe,
                ENEMY_ECL_OPERAND_FLAG_10000 => {
                    ((self.runtime.flags >> 16) & 1) as f32
                }
                ENEMY_ECL_OPERAND_INT_0 => self.runtime.eclVariables.integers[0] as f32,
                ENEMY_ECL_OPERAND_INT_1 => self.runtime.eclVariables.integers[1] as f32,
                ENEMY_ECL_OPERAND_INT_2 => self.runtime.eclVariables.integers[2] as f32,
                ENEMY_ECL_OPERAND_INT_3 => self.runtime.eclVariables.integers[3] as f32,
                ENEMY_ECL_OPERAND_FLOAT_0 => self.runtime.eclVariables.floats[0],
                ENEMY_ECL_OPERAND_FLOAT_1 => self.runtime.eclVariables.floats[1],
                ENEMY_ECL_OPERAND_FLOAT_2 => self.runtime.eclVariables.floats[2],
                ENEMY_ECL_OPERAND_FLOAT_3 => self.runtime.eclVariables.floats[3],
                ENEMY_ECL_OPERAND_WORLD_X_A | ENEMY_ECL_OPERAND_WORLD_X_B => {
                    self.runtime.worldMotion.position.x
                }
                ENEMY_ECL_OPERAND_POSITION_Y_A
                | ENEMY_ECL_OPERAND_POSITION_Y_B => {
                    self.runtime.worldMotion.position.y
                }
                ENEMY_ECL_OPERAND_OFFSET_X_A | ENEMY_ECL_OPERAND_OFFSET_X_B => {
                    self.runtime.offsetMotion.position.x
                }
                ENEMY_ECL_OPERAND_OFFSET_Y_A | ENEMY_ECL_OPERAND_OFFSET_Y_B => {
                    self.runtime.offsetMotion.position.y
                }
                ENEMY_ECL_OPERAND_BASE_X_A | ENEMY_ECL_OPERAND_BASE_X_B => {
                    self.runtime.baseMotion.position.x
                }
                ENEMY_ECL_OPERAND_BASE_Y_A | ENEMY_ECL_OPERAND_BASE_Y_B => {
                    self.runtime.baseMotion.position.y
                }
                ENEMY_ECL_OPERAND_OFFSET_VALUE1C => self.runtime.offsetMotion.value1C,
                ENEMY_ECL_OPERAND_BASE_VALUE1C => self.runtime.baseMotion.value1C,
                ENEMY_ECL_OPERAND_WORLD_VELOCITY_ANGLE => {
                    (self.runtime.worldMotion.velocity.y as f64)
                        .atan2(self.runtime.worldMotion.velocity.x as f64)
                        as f32
                }
                ENEMY_ECL_OPERAND_OFFSET_VALUE18 => self.runtime.offsetMotion.value18,
                ENEMY_ECL_OPERAND_BASE_VALUE18 => self.runtime.baseMotion.value18,
                ENEMY_ECL_OPERAND_OFFSET_VALUE20 => self.runtime.offsetMotion.value20,
                ENEMY_ECL_OPERAND_BASE_VALUE20 => self.runtime.baseMotion.value20,
                ENEMY_ECL_OPERAND_SPECIAL_ENEMY_X => enemy_special_enemy_x(),
                ENEMY_ECL_OPERAND_SPECIAL_ENEMY_Y => enemy_special_enemy_y(),
                ENEMY_ECL_OPERAND_RANK => g_EnemyRank as f32,
                ENEMY_ECL_OPERAND_DIFFICULTY => g_EnemyDifficulty as f32,
                ENEMY_ECL_OPERAND_ONE => 1.0f32,
                ENEMY_ECL_OPERAND_ANGLE_TO_PLAYER_OFFSET => EnemyAngleFromPlayer(
                    crate::BulletManager::g_Player,
                    core::ptr::addr_of!(self.runtime.offsetMotion.position),
                ),
                ENEMY_ECL_OPERAND_ANGLE_TO_PLAYER_BASE => EnemyAngleFromPlayer(
                    crate::BulletManager::g_Player,
                    core::ptr::addr_of!(self.runtime.baseMotion.position),
                ),
                ENEMY_ECL_OPERAND_LIFE => self.runtime.life as f32,
                ENEMY_ECL_OPERAND_DIFFICULTY_IS_0 => {
                    if g_EnemyDifficulty as f32 == 0.0f32 { 1.0f32 } else { 0.0f32 }
                }
                ENEMY_ECL_OPERAND_DIFFICULTY_IS_1 => {
                    if g_EnemyDifficulty as f32 == 1.0f32 { 1.0f32 } else { 0.0f32 }
                }
                ENEMY_ECL_OPERAND_DIFFICULTY_IS_2 => {
                    if g_EnemyDifficulty as f32 == 2.0f32 { 1.0f32 } else { 0.0f32 }
                }
                ENEMY_ECL_OPERAND_DIFFICULTY_IS_3 => {
                    if g_EnemyDifficulty as f32 == 3.0f32 { 1.0f32 } else { 0.0f32 }
                }
                _ => 0.0f32,
            }
        }
    }

    // Enemy.cpp: EnemyFullObjectView::ResolveFloatOperand
    pub fn ResolveFloatOperand(&mut self, operand: i32) -> *mut f32 {
        unsafe {
            match operand {
                ENEMY_ECL_OPERAND_FLOAT_0 => {
                    &mut self.runtime.eclVariables.floats[0] as *mut f32
                }
                ENEMY_ECL_OPERAND_FLOAT_1 => {
                    &mut self.runtime.eclVariables.floats[1] as *mut f32
                }
                ENEMY_ECL_OPERAND_FLOAT_2 => {
                    &mut self.runtime.eclVariables.floats[2] as *mut f32
                }
                ENEMY_ECL_OPERAND_FLOAT_3 => {
                    &mut self.runtime.eclVariables.floats[3] as *mut f32
                }
                _ => null_mut(),
            }
        }
    }

    // Base EnemyEclHostBaseView non-virtual methods reached through the
    // derived EnemyFullObjectView (flat base prefix at offset zero).
    pub unsafe fn ReleaseEclAllocations(&mut self) {
        let base = self as *mut EnemyFullObjectView as *mut EnemyEclHostBaseView;
        (*base).ReleaseEclAllocations();
    }

    pub unsafe fn ResetEclState(&mut self) {
        let base = self as *mut EnemyFullObjectView as *mut EnemyEclHostBaseView;
        (*base).ResetEclState();
    }

    pub unsafe fn SetSubroutine(&mut self, name: *const u8) -> i32 {
        let base = self as *mut EnemyFullObjectView as *mut EnemyEclHostBaseView;
        (*base).SetSubroutine(name)
    }
}

impl Drop for EnemyFullObjectView {
    fn drop(&mut self) {
        let this = self as *mut EnemyFullObjectView;
        unsafe {
            if (*this).runtime.owner == this || (*this).runtime.listNode.enemy == this {
                let enemy = this;
                let manager = crate::Gui::g_EnemyManager;
                let listNode = core::ptr::addr_of_mut!((*enemy).runtime.listNode);

                if !manager.is_null() {
                    if (*manager).enemyListHead == listNode {
                        (*manager).enemyListHead = (*enemy).runtime.listNode.next;
                    }
                    if (*manager).enemyListTail == listNode {
                        (*manager).enemyListTail = (*enemy).runtime.listNode.previous;
                    }
                    if !(*listNode).next.is_null() {
                        (*(*listNode).next).previous = (*listNode).previous;
                    }
                    if !(*listNode).previous.is_null() {
                        (*(*listNode).previous).next = (*listNode).next;
                    }
                    (*listNode).next = null_mut();
                    (*listNode).previous = null_mut();
                    (*manager).activeEnemyCount =
                        ((*manager).activeEnemyCount as u32).wrapping_sub(1u32) as i32;

                    if ((*enemy).runtime.flags & 0x8000u32) != 0 {
                        let slotIndex =
                            (*enemy).runtime.managerSlot as u32 as usize;
                        let base = core::ptr::addr_of_mut!((*manager).specialEnemySlots)
                            as *mut *mut EnemyFullObjectView;
                        *base.add(slotIndex) = null_mut();
                    }
                }

                let anmManager = g_AnmRenderManagerView;
                if !anmManager.is_null() {
                    for index in 0..10usize {
                        let vmId = (*enemy).runtime.managedVmIds.words[index];
                        if vmId != 0 {
                            let mut found: *mut AnmVmView = null_mut();
                            let mut vmNode = (*anmManager).primaryVmListHead;
                            while !vmNode.is_null() {
                                let owner = (*vmNode).owner as *mut AnmVmView;
                                if !owner.is_null()
                                    && (*owner).id as u32 == vmId
                                {
                                    found = owner;
                                    break;
                                }
                                vmNode = (*vmNode).next;
                            }
                            if found.is_null() {
                                vmNode = (*anmManager).secondaryVmListHead;
                                while !vmNode.is_null() {
                                    let owner = (*vmNode).owner as *mut AnmVmView;
                                    if !owner.is_null()
                                        && (*owner).id as u32 == vmId
                                    {
                                        found = owner;
                                        break;
                                    }
                                    vmNode = (*vmNode).next;
                                }
                            }
                            if !found.is_null() {
                                (*found).flags35C |= 0x4000000u32;
                                if (*found).layerNode.previous.is_null() {
                                    let mut child = (*found).layerNode.next;
                                    while !child.is_null() {
                                        let childVm =
                                            (*child).owner as *mut AnmVmView;
                                        if !childVm.is_null() {
                                            (*childVm).flags35C |= 0x4000000u32;
                                        }
                                        child = (*child).next;
                                    }
                                }
                            }
                        }
                        (*enemy).runtime.managedVmIds.words[index] = 0;
                    }
                } else {
                    for index in 0..10usize {
                        (*enemy).runtime.managedVmIds.words[index] = 0;
                    }
                }

                let player = crate::BulletManager::g_Player;
                if !player.is_null() {
                    let trackedSlot = enemy_player_tracked_enemy_slot(player);
                    if *trackedSlot == enemy {
                        *trackedSlot = null_mut();
                        *enemy_player_tracked_enemy_valid(player) = 0;
                    }
                    for index in 0..128usize {
                        let shotSlot =
                            enemy_player_shot_tracked_enemy_slot(player, index);
                        if *shotSlot == enemy {
                            *shotSlot = null_mut();
                        }
                    }
                }
            }

            let base = this as *mut EnemyEclHostBaseView;
            (*base).ReleaseEclAllocations();
        }
    }
}

impl EnemyEclResourceBaseView {
    pub fn new() -> Self {
        Self {
            database: unsafe {
                core::mem::MaybeUninit::<EclVmScriptDatabase>::zeroed().assume_init()
            },
        }
    }

    // Enemy.cpp: 0x0040C800 EnemyEclResourceBaseView::LoadPackage (base default)
    pub fn LoadPackage(&mut self, packageData: *const u8) -> i32 {
        let _ = packageData;
        0
    }

    // Enemy.cpp: 0x0040C820 EnemyEclResourceBaseView::GetScriptData
    pub unsafe fn GetScriptData(&mut self, index: i32) -> *mut c_void {
        let files = core::ptr::addr_of_mut!(self.database.files)
            as *mut *mut EclVmScriptFileHeader;
        *files.wrapping_offset(index as isize) as *mut c_void
    }
}

impl Drop for EnemyEclResourceBaseView {
    fn drop(&mut self) {
        unsafe {
            let subroutines = self.database.subroutines;
            if !subroutines.is_null() {
                let count = self.database.subroutineCount;
                if count > 0 {
                    if let Ok(layout) =
                        std::alloc::Layout::array::<EclVmSubroutineEntry>(count as usize)
                    {
                        std::alloc::dealloc(subroutines as *mut u8, layout);
                    }
                }
                self.database.subroutines = null_mut();
            }
        }
    }
}

impl EnemyEclResourceView {
    pub fn new() -> Self {
        Self {
            base: EnemyEclResourceBaseView::new(),
        }
    }

    pub unsafe fn GetScriptData(&mut self, index: i32) -> *mut c_void {
        self.base.GetScriptData(index)
    }

    // Enemy.cpp: 0x0040CD20 EnemyEclResourceView::LoadFile
    pub unsafe fn LoadFile(&mut self, filename: *const u8) -> i32 {
        if filename.is_null() {
            return -1;
        }
        let buffer = core::ptr::addr_of_mut!(g_EnemyEclFilenameBuffer) as *mut u8;
        let capacity = 328usize;
        let mut copied = 0usize;
        while copied + 1 < capacity {
            let ch = *filename.add(copied);
            *buffer.add(copied) = ch;
            if ch == 0 {
                break;
            }
            copied += 1;
        }
        if copied + 1 >= capacity {
            *buffer.add(capacity - 1) = 0;
            copied = capacity - 1;
        }

        let pathBytes = core::slice::from_raw_parts(buffer, copied);
        let path = match core::str::from_utf8(pathBytes) {
            Ok(value) => value,
            Err(_) => return -1,
        };
        let data = match crate::FileSystem::OpenFile(path, None, 0) {
            Some(value) => value,
            None => return -1,
        };
        let mut boxed: Box<[u8]> = data.into_boxed_slice();
        let len = boxed.len();
        let raw = boxed.as_mut_ptr();
        core::mem::forget(boxed);
        let scriptData = raw as *mut c_void;
        let database = self as *mut EnemyEclResourceView as *mut EclVmScriptDatabase;
        let result = (*database).AddScriptData(scriptData);
        if result < 0 {
            let slice = core::ptr::slice_from_raw_parts_mut(raw, len);
            drop(Box::from_raw(slice));
            return -1;
        }
        enemy_record_ecl_allocation(scriptData, len);
        0
    }

    // Enemy.cpp: 0x0040D400 EnemyEclResourceView::LoadPackage
    pub unsafe fn LoadPackage(&mut self, packageData: *const u8) -> i32 {
        if packageData.is_null() {
            return 0;
        }
        const ANIM_MAGIC: u32 = 0x4d494e41u32;
        const ECLI_MAGIC: u32 = 0x494c4345u32;
        let header = packageData as *const u32;
        if core::ptr::read_unaligned(header) != ANIM_MAGIC {
            return 0;
        }
        let animationCount = core::ptr::read_unaligned(header.add(1));

        let mut cursor = packageData.wrapping_add(8);
        let mut index: u32 = 0;
        while index < animationCount {
            let loaded = EnemyLoadAnimationResource(
                (index.wrapping_add(9)) as i32,
                g_EnemyAnimationOwner,
                cursor,
            );
            let manager = crate::Gui::g_EnemyManager;
            if !manager.is_null() {
                let slots = core::ptr::addr_of_mut!((*manager).effectResources)
                    as *mut *mut c_void;
                *slots.add(index as usize + 1) = loaded;
            }
            if loaded.is_null() {
                (*core::ptr::addr_of_mut!(crate::GameErrorContext::g_GameErrorContext))
                    .Log(g_EnemyResourceLoadErrorFormat);
                return -1;
            }
            cursor = cursor.wrapping_add(enemy_cstr_len(cursor) + 1);
            index += 1;
        }

        let offset = cursor as usize - packageData as usize;
        if offset % 4 != 0 {
            cursor = cursor.wrapping_add(4 - offset % 4);
        }

        let ecliHeader = cursor as *const u32;
        if core::ptr::read_unaligned(ecliHeader) == ECLI_MAGIC {
            let ecliCount = core::ptr::read_unaligned(ecliHeader.add(1));
            cursor = cursor.wrapping_add(8);
            let mut fileIndex: u32 = 0;
            while fileIndex < ecliCount {
                let _ = (*self).LoadFile(cursor);
                cursor = cursor.wrapping_add(enemy_cstr_len(cursor) + 1);
                fileIndex += 1;
            }
        }
        0
    }
}

// Enemy.cpp: 0x0040D260 EnemyManagerView::EnemyManagerView / Create
impl EnemyManagerView {
    pub fn new() -> Self {
        let mut value: Self =
            unsafe { core::mem::MaybeUninit::<Self>::zeroed().assume_init() };
        value.flags |= 2u32;
        value
    }

    pub unsafe fn construct_at(this: *mut EnemyManagerView) {
        core::ptr::write_bytes(
            this as *mut u8,
            0,
            core::mem::size_of::<EnemyManagerView>(),
        );
        (*this).flags |= 2u32;
        crate::Gui::g_EnemyManager = this;
    }

    // Enemy.cpp: 0x0040D280 EnemyManagerView::Initialize
    pub unsafe fn Initialize(&mut self, eclResourceFilename: *const u8) -> i32 {
        let manager = self as *mut EnemyManagerView;
        let primaryOwner = g_EnemyPrimaryResourceOwner;
        if !primaryOwner.is_null() {
            (*manager).effectResources[0] =
                (*primaryOwner).primaryEnemyResource as *mut c_void;
        }

        let resource = Box::into_raw(Box::new(EnemyEclResourceView::new()));
        (*manager).scriptDatabase = resource;
        let _ = (*resource).LoadFile(eclResourceFilename);

        let chain = crate::Chain::g_Chain;
        let task = crate::Chain::Chain::AllocElem(Some(
            EnemyManagerUpdateTaskCallback,
        ));
        (*task).arg = manager as *mut c_void;
        if !chain.is_null() {
            (*chain).AddToCalcChain(task, 0x12);
        }
        (*manager).updateCallbackNode = task as *mut EnemyCallbackNodeView;

        let task = crate::Chain::Chain::AllocElem(Some(
            EnemyManagerDrawTaskCallback,
        ));
        (*task).arg = manager as *mut c_void;
        if !chain.is_null() {
            (*chain).AddToDrawChain(task, 0x14);
        }
        (*manager).drawCallbackNode = task as *mut EnemyCallbackNodeView;

        ResetEnemyManagerTimer(core::ptr::addr_of_mut!((*manager).timer));
        0
    }

    // Enemy.cpp: 0x40D510 EnemyManagerView::SuspendCallbacks
    pub fn SuspendCallbacks(&mut self) {
        unsafe {
            if !self.updateCallbackNode.is_null() {
                (*self.updateCallbackNode).flags |= 2u32;
            }
            if !self.drawCallbackNode.is_null() {
                (*self.drawCallbackNode).flags |= 2u32;
            }
        }
    }
}

impl Drop for EnemyManagerView {
    fn drop(&mut self) {
        let this = self as *mut EnemyManagerView;
        unsafe {
            if crate::Gui::g_EnemyManager != this {
                return;
            }
            EnemyManagerClear(this);

            RemoveEnemyCallbackNode((*this).updateCallbackNode);
            RemoveEnemyCallbackNode((*this).drawCallbackNode);

            let resource = (*this).scriptDatabase;
            if !resource.is_null() {
                let files = core::ptr::addr_of_mut!((*resource).base.database.files)
                    as *mut *mut EclVmScriptFileHeader;
                for index in 0..32usize {
                    let file = *files.add(index);
                    if !file.is_null() {
                        enemy_free_ecl_allocation(file as *mut c_void);
                        *files.add(index) = null_mut();
                    }
                }
                drop(Box::from_raw(resource));
            }
            (*this).scriptDatabase = null_mut();

            let startup = core::ptr::addr_of!(crate::GameScoreState::g_GameStartupState);
            if ((*startup).runtimeFlags & 9u32) == 0 {
                let anm = g_AnmRenderManagerView;
                if !anm.is_null() {
                    for index in 0..4 {
                        (*anm).ReleaseAnm(index + 9);
                    }
                }
            }
            crate::Gui::g_EnemyManager = null_mut();
        }
    }
}

// Enemy.cpp: 0x00409F90 EnemyManagerClear
pub unsafe fn EnemyManagerClear(manager: *mut EnemyManagerView) {
    let anm = g_AnmRenderManagerView;
    if !anm.is_null() {
        for slot in 9..13usize {
            let loaded = (*anm).loadedAnms[slot];
            (*anm).MarkLoadedVmsForDeletion(loaded);
        }
    }

    let mut node = (*manager).enemyListHead;
    while !node.is_null() {
        let next = (*node).next;
        let enemy = (*node).enemy;
        if !enemy.is_null() {
            drop(Box::from_raw(enemy));
        }
        node = next;
    }
    (*manager).spawnCounter = 0;
    (*manager).specialEnemySlots[0] = null_mut();
    if !(*manager).updateCallbackNode.is_null() {
        (*(*manager).updateCallbackNode).flags &= !2u32;
    }
    if !(*manager).drawCallbackNode.is_null() {
        (*(*manager).drawCallbackNode).flags &= !2u32;
    }
}

// Enemy.cpp: 0x0040DC80 EnemyRuntimeUpdate
pub unsafe fn EnemyRuntimeUpdate(enemy: *mut EnemyRuntimeView) -> i32 {
    if ((*enemy).flags & 0x400u32) != 0 {
        return 0;
    }
    (*enemy).flags |= 0x400u32;
    (*enemy).previousMotion = (*enemy).worldMotion;

    let mut interpolation = EnemyFloat2::new();
    if (*enemy).scalarInterpolation0.duration != 0 {
        (*enemy).scalarInterpolation0
            .Evaluate(core::ptr::addr_of_mut!(interpolation));
        (*enemy).offsetMotion.value1C =
            crate::EnemyMotion::EnemyWrapAngle(interpolation.x);
        (*enemy).offsetMotion.value18 = interpolation.y;
    }
    if (*enemy).scalarInterpolation2.duration != 0 {
        (*enemy).scalarInterpolation2
            .Evaluate(core::ptr::addr_of_mut!(interpolation));
        (*enemy).offsetMotion.value20 = interpolation.x;
        (*enemy).offsetMotion.value24 = interpolation.y;
    }
    if (*enemy).scalarInterpolation1.duration != 0 {
        (*enemy).scalarInterpolation1
            .Evaluate(core::ptr::addr_of_mut!(interpolation));
        (*enemy).baseMotion.value1C =
            crate::EnemyMotion::EnemyWrapAngle(interpolation.x);
        (*enemy).baseMotion.value18 = interpolation.y;
    }
    if (*enemy).scalarInterpolation3.duration != 0 {
        (*enemy).scalarInterpolation3
            .Evaluate(core::ptr::addr_of_mut!(interpolation));
        (*enemy).baseMotion.value20 = interpolation.x;
        (*enemy).baseMotion.value24 = interpolation.y;
    }

    if (*enemy).positionInterpolation0.duration != 0 {
        let mut output = AnmFloat3View::new();
        let interp = core::ptr::addr_of_mut!((*enemy).positionInterpolation0)
            as *mut AnmVmFloat3InterpolationView;
        let target = (*interp).Evaluate(core::ptr::addr_of_mut!(output));
        let targetValue = *target;
        let position = *(core::ptr::addr_of!((*enemy).offsetMotion.position)
            as *const AnmFloat3View);
        let velocity = targetValue - position;
        *(core::ptr::addr_of_mut!((*enemy).offsetMotion.velocity)
            as *mut AnmFloat3View) = velocity;
    } else {
        if ((*enemy).offsetMotion.flags & 1u32) == 0 {
            let velocity = core::ptr::addr_of_mut!((*enemy).offsetMotion.velocity)
                as *mut EnemyRuntimeVectorView;
            (*velocity).FromAngleMagnitude(
                (*enemy).offsetMotion.value1C,
                (*enemy).offsetMotion.value18,
            );
            (*enemy).offsetMotion.velocity.z = 0.0f32;
        } else {
            (*enemy).offsetMotion.value20 += (*enemy).offsetMotion.value24;
            (*enemy).offsetMotion.value1C = crate::EnemyMotion::EnemyWrapAngle(
                (*enemy).offsetMotion.value1C + (*enemy).offsetMotion.value18,
            );
        }
    }

    let baseMotion = core::ptr::addr_of_mut!((*enemy).baseMotion);
    if (*enemy).positionInterpolation1.duration != 0 {
        let mut output = AnmFloat3View::new();
        let interp = core::ptr::addr_of_mut!((*enemy).positionInterpolation1)
            as *mut AnmVmFloat3InterpolationView;
        let target = (*interp).Evaluate(core::ptr::addr_of_mut!(output));
        let targetValue = *target;
        let position =
            *(core::ptr::addr_of!((*baseMotion).position) as *const AnmFloat3View);
        let velocity = targetValue - position;
        *(core::ptr::addr_of_mut!((*baseMotion).velocity)
            as *mut AnmFloat3View) = velocity;
    } else {
        if ((*baseMotion).flags & 1u32) == 0 {
            let velocity = core::ptr::addr_of_mut!((*baseMotion).velocity)
                as *mut EnemyRuntimeVectorView;
            (*velocity).FromAngleMagnitude((*baseMotion).value1C, (*baseMotion).value18);
            (*baseMotion).velocity.z = 0.0f32;
        } else {
            (*baseMotion).value20 += (*baseMotion).value24;
            (*baseMotion).value1C = crate::EnemyMotion::EnemyWrapAngle(
                (*baseMotion).value1C + (*baseMotion).value18,
            );
        }
    }

    (*enemy).offsetMotion.AdvanceMotion();
    if ((*enemy).flags & 0x40000u32) != 0 {
        let delta = g_EnemyPositionOffsetDelta;
        (*baseMotion).position.x += delta.x;
        (*baseMotion).position.y += delta.y;
        (*baseMotion).position.z += delta.z;
    }
    (*baseMotion).AdvanceMotion();

    let baseX = (*baseMotion).position.x;
    let baseY = (*baseMotion).position.y;
    let baseZ = (*baseMotion).position.z;
    let offsetPosition = *(core::ptr::addr_of!((*enemy).offsetMotion.position)
        as *const AnmFloat3View);
    let worldPosition = *(core::ptr::addr_of!((*enemy).worldMotion.position)
        as *const AnmFloat3View);
    let sum = EnemyFloat3SumView {
        x: baseX + offsetPosition.x,
        y: baseY + offsetPosition.y,
        z: baseZ + offsetPosition.z,
    };
    let worldVelocity = sum - worldPosition;
    *(core::ptr::addr_of_mut!((*enemy).worldMotion.velocity) as *mut AnmFloat3View) =
        worldVelocity;
    (*enemy).worldMotion.AdvanceMotion();

    if ((*enemy).flags & 0x200u32) != 0 {
        let mut halfSize = (*enemy).movementBoundsSizeX * 0.5f32;
        if (*enemy).movementBoundsCenterX - halfSize
            > (*enemy).worldMotion.position.x
        {
            (*enemy).worldMotion.position.x =
                (*enemy).movementBoundsCenterX - halfSize;
        } else if (*enemy).movementBoundsCenterX + halfSize
            < (*enemy).worldMotion.position.x
        {
            (*enemy).worldMotion.position.x =
                (*enemy).movementBoundsCenterX + halfSize;
        }

        halfSize = (*enemy).movementBoundsSizeY * 0.5f32;
        if (*enemy).movementBoundsCenterY - halfSize
            > (*enemy).worldMotion.position.y
        {
            (*enemy).worldMotion.position.y =
                (*enemy).movementBoundsCenterY - halfSize;
        } else if (*enemy).movementBoundsCenterY + halfSize
            < (*enemy).worldMotion.position.y
        {
            (*enemy).worldMotion.position.y =
                (*enemy).movementBoundsCenterY + halfSize;
        }

        let worldPosition = *(core::ptr::addr_of!((*enemy).worldMotion.position)
            as *const AnmFloat3View);
        let basePosition =
            *(core::ptr::addr_of!((*baseMotion).position) as *const AnmFloat3View);
        *(core::ptr::addr_of_mut!((*enemy).offsetMotion.position)
            as *mut AnmFloat3View) = worldPosition - basePosition;
    }

    let visibilityHalfWidth = (*enemy).visibilityExtentX * 0.5f32;
    if (*enemy).worldMotion.position.x + visibilityHalfWidth < -192.0f32
        || (*enemy).worldMotion.position.x - visibilityHalfWidth > 192.0f32
        || (*enemy).worldMotion.position.y + ((*enemy).visibilityExtentY * 0.5f32) < 0.0f32
        || (*enemy).worldMotion.position.y - ((*enemy).visibilityExtentY * 0.5f32) > 448.0f32
    {
        if ((*enemy).flags & 0x100u32) != 0 && ((*enemy).flags & 4u32) == 0 {
            return -1;
        }
    } else {
        (*enemy).flags |= 0x100u32;
    }

    if ((*enemy).flags & 0x100000u32) != 0 {
        let animationMode = g_EnemyAnimationMode;
        let modeValue = if animationMode.is_null() {
            0
        } else {
            (*animationMode).value28
        };
        let vmWords = core::ptr::addr_of_mut!((*enemy).managedVmIds) as *const u32;
        if modeValue != 0 && ((*enemy).flags & 0x200000u32) == 0 {
            (*enemy).animationBaseScript = (*enemy).animationScriptPrimary;
            AnmSetVmScriptIndexAndExecute(vmWords, (*enemy).animationScriptPrimary);
            (*enemy).flags |= 0x200001u32;
        } else if modeValue == 0 && ((*enemy).flags & 0x200000u32) != 0 {
            (*enemy).animationBaseScript = (*enemy).animationScriptAlternate;
            AnmSetVmScriptIndexAndExecute(vmWords, (*enemy).animationScriptAlternate);
            (*enemy).flags &= 0xffdffffeu32;
        }
    }

    let timerScalePtr = (*enemy).updateTimer.scale;
    let timerScale = if timerScalePtr.is_null() {
        1.0f32
    } else {
        *timerScalePtr
    };
    let eclResult = crate::EclVm::EnemyRunEcl((*enemy).owner, timerScale);
    if eclResult != 0 {
        return -1;
    }

    (*enemy).flags &= !0x2000u32;
    if ((*enemy).flags & 0x11u32) == 0 {
        let player = crate::BulletManager::g_Player;
        let damage = DamageTargetView::CalculateDamageToTarget(
            core::ptr::null_mut(),
            player,
            core::ptr::addr_of!((*enemy).worldMotion.position) as *const PlayerFloat3,
            core::ptr::addr_of!((*enemy).damageHitbox) as *const PlayerFloat3,
        );
        let mut damage = damage;
        if !player.is_null() {
            let runtimeState = enemy_player_runtime_state(player);
            if runtimeState == 2 || runtimeState == 0 {
                damage /= 5;
            }
        }

        if damage != 0 {
            let gameState = g_EnemyGameState;
            if !gameState.is_null()
                && ((*gameState).flags378C & 1u32) != 0
                && ((*enemy).flags & 0x8000u32) != 0
            {
                damage /= 5;
                if damage <= 0 {
                    damage = 1;
                }
            }

            if ((*enemy).flags & 8u32) == 0
                && (*enemy).damageReductionTimer.current <= 0
            {
                let nativeLife =
                    ((*enemy).life as u32).wrapping_sub(damage as u32);
                (*enemy).life = nativeLife as i32;
            }

            let callback =
                crate::EnemyCallback::EnemyResolveRuntimeCallback((*enemy).owner);
            if !callback.is_null() {
                let owner = (*enemy).owner;
                if !owner.is_null() {
                    (*owner).ReleaseEclAllocations();
                    (*owner).ResetEclState();
                    (*owner).SetSubroutine(callback);
                    let scalePtr = (*enemy).updateTimer.scale;
                    let scale = if scalePtr.is_null() { 1.0f32 } else { *scalePtr };
                    if crate::EclVm::EnemyRunEcl((*enemy).owner, scale) != 0 {
                        return -1;
                    }
                }
            }

            if (*enemy).life <= 0 && ((*enemy).flags & 0x40u32) == 0 {
                (*core::ptr::addr_of_mut!(crate::GuiScore::g_GuiScore))
                    .Add((*enemy).scoreReward);
                if EnemyFinalizeDeath((*enemy).owner) != 0 {
                    return 1;
                }
            }
            (*enemy).flags |= 0x2000u32;
        }
        g_EnemyDamageProcessedFlag = 1;
    }

    let callback = crate::EnemyCallback::EnemyResolveRuntimeCallback((*enemy).owner);
    if !callback.is_null() {
        let owner = (*enemy).owner;
        if !owner.is_null() {
            (*owner).ReleaseEclAllocations();
            (*owner).ResetEclState();
            (*owner).SetSubroutine(callback);
        }
    }

    if ((*enemy).flags & 0x12u32) == 0 && (*enemy).playerCollisionTimer.current <= 0 {
        let player = crate::BulletManager::g_Player;
        let positionView = &*(core::ptr::addr_of!((*enemy).worldMotion.position)
            as *const crate::BulletRuntime::PlayerCollisionPositionView);
        positionView.CheckPlayerCollision(
            player as *mut c_void,
            core::ptr::addr_of!((*enemy).playerCollisionHitbox.x) as *const f32,
        );
    }

    if ((*enemy).flags & 0x1000u32) != 0 {
        let direction: i32;
        if (*enemy).worldMotion.velocity.x < -0.1f32 {
            direction = -1;
        } else if (*enemy).worldMotion.velocity.x > 0.1f32 {
            direction = 1;
        } else {
            direction = 0;
        }

        let previousDirection = (*enemy).animationDirection;
        if previousDirection != direction {
            let scriptOffset: i32 = match previousDirection {
                -1 => {
                    if direction == 0 { 3 } else { 2 }
                }
                0 => {
                    if direction != -1 { 2 } else { 1 }
                }
                1 => {
                    if direction == 0 { 4 } else { 1 }
                }
                _ => 0,
            };

            (*enemy).animationDirection = direction;
            let vmWords =
                core::ptr::addr_of_mut!((*enemy).managedVmIds) as *const u32;
            let script = ((*enemy).animationBaseScript as u32)
                .wrapping_add(scriptOffset as u32) as i32;
            AnmSetVmScriptIndexAndExecute(vmWords, script);
        }
    }

    let mut remaining = if eclResult == 0 { 8 } else { 0 };
    let mut vmIndex = 0usize;
    let manager = g_AnmRenderManagerView;
    let worldPosition = &*(core::ptr::addr_of!((*enemy).worldMotion.position)
        as *const AnmFloat3View);
    if ((*enemy).flags & 0x40000u32) == 0 {
        while remaining != 0 {
            let vmId =
                AnmVmIdView::from_value((*enemy).managedVmIds.views[vmIndex].value);
            if !manager.is_null() {
                (*manager).SetVmWorldPosition(vmId, worldPosition);
            }
            remaining -= 1;
            vmIndex += 1;
        }
    } else {
        while remaining != 0 {
            let vmId =
                AnmVmIdView::from_value((*enemy).managedVmIds.views[vmIndex].value);
            if !manager.is_null() {
                (*manager).SetVmPosition(vmId, worldPosition);
            }
            remaining -= 1;
            vmIndex += 1;
        }
    }

    if ((*enemy).flags & 0x11u32) == 0 && ((*enemy).flags & 0xc0000u32) == 0 {
        let player = crate::BulletManager::g_Player;
        if !player.is_null() {
            let trackedSlot = enemy_player_tracked_enemy_slot(player);
            let tracked = *trackedSlot;
            let playerX = (*player).drawPosition.x;
            let enemyDx = (*enemy).worldMotion.position.x - playerX;
            let mut takeTrack = tracked.is_null();
            if !tracked.is_null() {
                let trackedDx = (*tracked).runtime.worldMotion.position.x - playerX;
                if ((trackedDx as f64).abs() as f32)
                    < ((enemyDx as f64).abs() as f32)
                {
                    takeTrack = true;
                }
            }
            if takeTrack {
                if *enemy_player_tracked_enemy_valid(player) == 0 {
                    *trackedSlot = (*enemy).owner;
                }
                *enemy_player_tracked_enemy_valid(player) = 1;
            }
        }
    }

    let mut primaryVm: *mut AnmVmView = null_mut();
    if !manager.is_null() {
        let firstVmId =
            AnmVmIdView::from_value((*enemy).managedVmIds.words[0] as i32);
        primaryVm = (*manager).FindVm(firstVmId);
    }
    if primaryVm.is_null() {
        (*enemy).managedVmIds.words[0] = 0;
    }

    if (*enemy).damageFlashFrames == 0 {
        if ((*enemy).flags & 0x2000u32) != 0 {
            if !primaryVm.is_null() {
                (*primaryVm).secondaryColor =
                    AnmColorView::from_value(0xff0000ffu32);
                (*primaryVm).flags35C |= 0x8000u32;
            }
            (*enemy).damageFlashFrames = 4;

            let mut lowLifeCue = false;
            if ((*enemy).flags & 0x8000u32) != 0 {
                let gameState = g_EnemyGameState;
                if !gameState.is_null() {
                    let gameFlags = (*gameState).flags378C;
                    if ((gameFlags & 1u32) == 0 || (gameFlags & 8u32) == 0)
                        && ((((gameFlags & 1u32) != 0)
                            && ((*enemy).lifeToNextCallback < 300))
                            || (((gameFlags & 1u32) == 0)
                                && ((*enemy).lifeToNextCallback < 900)))
                    {
                        lowLifeCue = true;
                    }
                }
            }
            let soundQueue = enemy_main_sound_queue();
            if lowLifeCue {
                (*soundQueue).QueueSoundCue(0x23, (*enemy).worldMotion.position.x);
            } else {
                (*soundQueue).QueueSoundCue(0x13, (*enemy).worldMotion.position.x);
            }
        }
    } else {
        if !primaryVm.is_null() {
            (*primaryVm).flags35C &= !0x8000u32;
        }
        if ((*enemy).flags & 0x8000u32) != 0 {
            let gui = crate::Gui::g_GuiView;
            if !gui.is_null() {
                (*gui).bossPositionVm.flags35C &= !0x8000u32;
            }
        }
        let nativeFlash = ((*enemy).damageFlashFrames as u32).wrapping_sub(1u32);
        (*enemy).damageFlashFrames = nativeFlash as i32;
    }

    if (*enemy).damageReductionTimer.current > 0 {
        (*enemy).damageReductionTimer.Add(-1.0f32);
    }
    if (*enemy).playerCollisionTimer.current > 0 {
        (*enemy).playerCollisionTimer.Add(-1.0f32);
    }

    (*enemy).updateTimer.Tick();

    0
}

// Enemy.cpp: 0x0040CFB0 EnemySpawn
pub unsafe fn EnemySpawn(
    manager: *mut EnemyManagerView,
    eclSubroutineName: *const u8,
    request: *const EnemySpawnRequestView,
) -> *mut EnemyFullObjectView {
    let enemy = EnemyFullObjectView::new_boxed(eclSubroutineName);

    (*enemy).runtime.offsetMotion.position = (*request).position;
    (*enemy).runtime.scoreReward = (*request).scoreReward;
    (*enemy).runtime.life = (*request).life;
    (*enemy).runtime.itemDrops.mainItemType = (*request).itemDropType;

    (*enemy).runtime.flags = ((*enemy).runtime.flags & !0x800u32)
        | ((((*request).setFlag0800 as u32) & 1u32) << 11);
    core::sync::atomic::compiler_fence(core::sync::atomic::Ordering::SeqCst);
    (*enemy).spawnLayerMask =
        (1u32.wrapping_shl(g_EnemySpawnLayerIndex as u32) as u8);
    (*enemy).runtime.eclVariables = (*request).eclVariables;
    core::sync::atomic::compiler_fence(core::sync::atomic::Ordering::SeqCst);

    if ((*enemy).runtime.damageReductionTimer.flags & 1u32) == 0 {
        (*enemy).runtime.damageReductionTimer.current = 0;
        (*enemy).runtime.damageReductionTimer.previous = -999999;
        (*enemy).runtime.damageReductionTimer.subframe = 0.0f32;
        (*enemy).runtime.damageReductionTimer.scale =
            core::ptr::addr_of_mut!(crate::GameScoreState::g_PlayerTimerScale);
        (*enemy).runtime.damageReductionTimer.flags |= 1u32;
    }
    (*enemy).runtime.damageReductionTimer.current = 2;
    (*enemy).runtime.damageReductionTimer.subframe = 2.0f32;
    core::ptr::write_volatile(
        core::ptr::addr_of_mut!((*enemy).runtime.damageReductionTimer.previous),
        1,
    );
    core::sync::atomic::compiler_fence(core::sync::atomic::Ordering::SeqCst);

    (*enemy).runtime.flags = ((*enemy).runtime.flags & !0x40000u32)
        | ((((*request).setFlag40000 as u32) & 1u32) << 18);

    let _ = EnemyRuntimeUpdate(core::ptr::addr_of_mut!((*enemy).runtime));

    if ((*enemy).runtime.flags & 0x8000u32) != 0 {
        let mut itemDropType = (*enemy).runtime.itemDrops.mainItemType;
        if itemDropType == 1 {
            itemDropType = 10;
        } else if itemDropType == 4 {
            itemDropType = 11;
        }
        (*enemy).runtime.itemDrops.mainItemType = itemDropType;
    }

    (*enemy).runtime.deathSoundId = ((*manager).spawnCounter & 1) + 2;
    (*enemy).runtime.deathEffectScript = 0x167;
    if (*enemy).runtime.primaryAnmResourceIndex == 1 {
        match (*enemy).runtime.primaryAnmScriptIndex {
            0 | 20 | 49 => (*enemy).runtime.deathEffectScript = 0x167,
            5 | 25 | 50 => (*enemy).runtime.deathEffectScript = 0x164,
            15 | 35 | 52 => (*enemy).runtime.deathEffectScript = 0x16d,
            10 | 30 | 51 => (*enemy).runtime.deathEffectScript = 0x16a,
            _ => {}
        }
    }
    (*enemy).runtime.deathEffectResourceIndex = 0;

    let node = core::ptr::addr_of_mut!((*enemy).runtime.listNode);
    if (*manager).enemyListHead.is_null() {
        (*manager).enemyListHead = node;
    } else {
        let tail = (*manager).enemyListTail;
        if !tail.is_null() {
            if !(*tail).next.is_null() {
                (*node).next = (*tail).next;
                (*(*tail).next).previous = node;
            }
            (*tail).next = node;
            (*node).previous = tail;
        }
    }
    (*manager).enemyListTail = node;
    (*manager).activeEnemyCount =
        ((*manager).activeEnemyCount as u32).wrapping_add(1u32) as i32;
    (*manager).spawnCounter =
        ((*manager).spawnCounter as u32).wrapping_add(1u32) as i32;
    enemy
}

// Enemy.cpp: 0x0040D750 EnemyManagerUpdate
pub unsafe fn EnemyManagerUpdate(manager: *mut EnemyManagerView) -> i32 {
    let mut node = (*manager).enemyListHead;
    while !node.is_null() {
        let next = (*node).next;
        let enemy = (*node).enemy;
        if !enemy.is_null() {
            if ((*enemy).runtime.flags & 0x20000u32) != 0
                || EnemyRuntimeUpdate(core::ptr::addr_of_mut!((*enemy).runtime)) != 0
            {
                drop(Box::from_raw(enemy));
            } else {
                (*enemy).runtime.flags &= !0x400u32;
            }
        }
        node = next;
    }

    let timer = core::ptr::addr_of_mut!((*manager).timer);
    (*timer).previous = (*timer).current;
    let scalePtr = (*timer).scale;
    let scale = if scalePtr.is_null() { 1.0f32 } else { *scalePtr };
    if scale > 0.9900000095367432f32 && scale < 1.0099999904632568f32 {
        (*timer).current = ((*timer).current as u32).wrapping_add(1u32) as i32;
        (*timer).subframe += 1.0f32;
    } else {
        (*timer).Add(scale);
    }
    1
}

// Enemy.cpp: 0x0040D810 EnemyManagerUpdateCallback
pub unsafe extern "C" fn EnemyManagerUpdateCallback(
    manager: *mut EnemyManagerView,
) -> i32 {
    EnemyManagerUpdate(manager)
}

// Enemy.cpp: EnemyManagerDrawCallback
pub unsafe extern "C" fn EnemyManagerDrawCallback(
    manager: *mut EnemyManagerView,
) -> i32 {
    let _ = manager;
    1
}

unsafe extern "C" fn EnemyManagerUpdateTaskCallback(arg: *mut c_void) -> i32 {
    EnemyManagerUpdateCallback(arg as *mut EnemyManagerView)
}

unsafe extern "C" fn EnemyManagerDrawTaskCallback(arg: *mut c_void) -> i32 {
    EnemyManagerDrawCallback(arg as *mut EnemyManagerView)
}

// Enemy.cpp: 0x0040D6B0 EnemyManagerCreate
pub unsafe fn EnemyManagerCreate(
    eclResourceFilename: *const u8,
) -> *mut EnemyManagerView {
    let mut uninit = Box::<EnemyManagerView>::new_uninit();
    let raw = uninit.as_mut_ptr() as *mut EnemyManagerView;
    EnemyManagerView::construct_at(raw);
    let manager = Box::into_raw(uninit.assume_init());
    if (*manager).Initialize(eclResourceFilename) != 0 {
        drop(Box::from_raw(manager));
        return null_mut();
    }
    manager
}

// Enemy.cpp: 0x0040E5F0 EnemyFinalizeDeath
pub unsafe fn EnemyFinalizeDeath(enemy: *mut EnemyFullObjectView) -> i32 {
    let runtime = core::ptr::addr_of_mut!((*enemy).runtime);

    if (*runtime).deathSoundId >= 0 {
        let soundQueue = enemy_main_sound_queue();
        (*soundQueue).QueueSoundCue(
            (*runtime).deathSoundId,
            (*runtime).worldMotion.position.x,
        );
    }

    if (*runtime).deathEffectScript >= 0 {
        let manager = crate::Gui::g_EnemyManager;
        if !manager.is_null() {
            let slots = core::ptr::addr_of_mut!((*manager).effectResources)
                as *mut *mut c_void;
            let resourceIndex = (*runtime).deathEffectResourceIndex as u32 as usize;
            let resource = *slots.add(resourceIndex) as *mut AnmLoadedView;
            if !resource.is_null() {
                (*resource).CreateVmAtWorldVariant0(
                    (*runtime).deathEffectScript,
                    core::ptr::addr_of!((*runtime).worldMotion.position)
                        as *const AnmFloat3View,
                );
            }
        }
    }

    let position = core::ptr::addr_of!((*runtime).worldMotion.position);
    let itemDropBlock =
        core::ptr::addr_of_mut!((*runtime).itemDrops.mainItemType);
    if *itemDropBlock > 0 {
        let itemManager = crate::BulletManager::g_ItemManager;
        if !itemManager.is_null() {
            (*itemManager).Spawn(
                position as *const AnmFloat3View,
                *itemDropBlock,
                u32::MAX,
                -1.5707964f32,
                2.2f32,
            );
        }
    }

    EnemyDropItemCountsCore(position, itemDropBlock);
    *itemDropBlock = 0;
    (*core::ptr::addr_of_mut!(crate::GameScoreState::g_GameScoreState))
        .ExtendFaithTimer(10);
    1
}

// Enemy.cpp: EnemyAngleFromPlayer
pub unsafe fn EnemyAngleFromPlayer(
    player: *mut Player,
    position: *const PlayerFloat3,
) -> f32 {
    if player.is_null() {
        return 0.0f32;
    }
    (*player).AngleFromPosition(position)
}

// Enemy.cpp: th10::leaf::Fn00417800
pub unsafe fn Fn00417800(owner: *mut u8) -> u32 {
    let manager = owner as *mut EnemyManagerView;
    if ((*manager).timer.flags & 1u32) == 0 {
        (*manager).timer.current = 0;
        (*manager).timer.previous = -999999;
        (*manager).timer.subframe = 0.0f32;
        (*manager).timer.scale =
            core::ptr::addr_of_mut!(crate::GameScoreState::g_PlayerTimerScale);
        (*manager).timer.flags |= 1u32;
    }
    (*manager).timer.current = 0;
    (*manager).timer.subframe = 0.0f32;
    (*manager).timer.previous = -1;
    (*manager).enemyListHead = null_mut();
    (*manager).enemyListTail = null_mut();
    0
}

// Enemy.cpp: EclVmScriptDatabase::CreateHost (target 0x00450500)
impl EclVmScriptDatabase {
    pub unsafe fn CreateHost(&mut self, name: *const u8) -> *mut EnemyEclHostBaseView {
        let mut uninit = Box::<EnemyEclHostBaseView>::new_uninit();
        let hostPtr = uninit.as_mut_ptr() as *mut EnemyEclHostBaseView;
        core::ptr::write_bytes(
            hostPtr as *mut u8,
            0,
            core::mem::size_of::<EnemyEclHostBaseView>(),
        );
        let host = Box::into_raw(uninit.assume_init());
        (*host).scriptDatabase = self as *mut EclVmScriptDatabase
            as *mut EnemyEclResourceView;
        let embedded = core::ptr::addr_of_mut!((*host).embeddedEclContext);
        (*embedded).set_currentTime(0.0f32);
        (*embedded).operandResolver = host;
        (*embedded).unknown1010 = -1;
        (*host).activeEclContext = embedded;
        (*host).eclContextMirror = embedded;
        (*host).ownedAllocations = null_mut();
        (*host).value1020 = 0;
        (*host).value1038 = 0;
        let instruction = self.FindSubroutine(name);
        (*embedded).currentInstruction =
            instruction as *mut EnemyEclInstructionView;
        (*embedded).set_currentTime(0.0f32);
        host
    }
}

// ---------------------------------------------------------------------------
// Unported dependency stubs (owned by other translation units)
// ---------------------------------------------------------------------------

// TODO(EnemyEclDispatcher.cpp): EnemyDropItemCountsCore is defined there.
pub unsafe fn EnemyDropItemCountsCore(
    position: *const PlayerFloat3,
    itemDropBlock: *mut i32,
) {
    let _ = (position, itemDropBlock);
    todo!("EnemyEclDispatcher.cpp: EnemyDropItemCountsCore not ported yet")
}

// TODO(ProductBridge.cpp): EnemyLoadAnimationResource forwards to
// AnmRenderManagerView::PreloadAnm in the real ProductBridge TU.
pub unsafe fn EnemyLoadAnimationResource(
    resourceIndex: i32,
    owner: *mut EnemyAnimationOwnerView,
    filename: *const u8,
) -> *mut c_void {
    let _ = (resourceIndex, owner, filename);
    todo!("ProductBridge.cpp: EnemyLoadAnimationResource not ported yet")
}

// C++: Player::DamageTargetView (Player.cpp 0x00428630).
#[repr(C)]
pub struct DamageTargetView {
    pub value: i32,
}

impl DamageTargetView {
    // C++: Player::DamageTargetView::CalculateDamageToTarget
    pub unsafe fn CalculateDamageToTarget(
        this: *mut DamageTargetView,
        player: *mut Player,
        targetPosition: *const PlayerFloat3,
        targetSize: *const PlayerFloat3,
    ) -> i32 {
        let _ = (this, player, targetPosition, targetSize);
        todo!("Player.cpp: Player::DamageTargetView::CalculateDamageToTarget not ported yet")
    }
}

// TODO(ItemManager.cpp): GameScoreStateView::ExtendFaithTimer is defined in
// ItemManager.cpp (target 0x418930); local extension-trait stub until then.
trait EnemyGameScoreStateExtendFaithTimerStub {
    fn ExtendFaithTimer(&mut self, amount: i32);
}

impl EnemyGameScoreStateExtendFaithTimerStub
    for crate::GameScoreState::GameScoreStateView
{
    fn ExtendFaithTimer(&mut self, amount: i32) {
        let _ = amount;
        todo!("ItemManager.cpp: GameScoreStateView::ExtendFaithTimer not ported yet")
    }
}

#[cfg(test)]
mod enemy_cpp_tests {
    use super::*;
    use crate::AnmManager::{CalculateAnmInterpolation, ANM_INTERPOLATION_LINEAR};
    use crate::Platform::g_PlatformTestLock;

    fn approx(a: f32, b: f32) -> bool {
        (a - b).abs() < 1e-4f32
    }

    #[test]
    fn operand_selector_constants_match_target_order() {
        assert_eq!(ENEMY_ECL_OPERAND_RANDOM_U32, -10000);
        assert_eq!(ENEMY_ECL_OPERAND_RANDOM_UNIT, -9999);
        assert_eq!(ENEMY_ECL_OPERAND_LIFE, -9954);
        assert_eq!(ENEMY_ECL_OPERAND_DIFFICULTY_IS_3, -9950);
        // All selectors are distinct.
        let values = [
            ENEMY_ECL_OPERAND_RANDOM_U32,
            ENEMY_ECL_OPERAND_RANDOM_UNIT,
            ENEMY_ECL_OPERAND_LIFE,
            ENEMY_ECL_OPERAND_DIFFICULTY_IS_3,
        ];
        for i in 0..values.len() {
            for j in (i + 1)..values.len() {
                assert_ne!(values[i], values[j]);
            }
        }
    }

    #[test]
    fn runtime_vector_from_angle_magnitude() {
        let mut vector = EnemyRuntimeVectorView::new();
        vector.FromAngleMagnitude(0.0f32, 2.0f32);
        assert!(approx(vector.x, 2.0));
        assert!(approx(vector.y, 0.0));
        vector.FromAngleMagnitude(std::f32::consts::FRAC_PI_2, 3.0f32);
        assert!(approx(vector.x, 0.0));
        assert!(approx(vector.y, 3.0));
    }

    #[test]
    fn scalar_interpolation_linear_final_add_accelerate() {
        let mut scale = 1.0f32;
        let mut interp: EnemyScalarInterpolationView = unsafe {
            core::mem::MaybeUninit::<EnemyScalarInterpolationView>::zeroed().assume_init()
        };
        interp.initial = EnemyFloat2::from_xy(0.0, 0.0);
        interp.r#final = EnemyFloat2::from_xy(10.0, 20.0);
        interp.duration = 2;
        interp.mode = ANM_INTERPOLATION_LINEAR;
        interp.timer.SetCurrent(0);
        interp.timer.scale = &mut scale as *mut f32;
        let mut out = EnemyFloat2::new();
        interp.Evaluate(&mut out as *mut EnemyFloat2);
        let expectedValue = CalculateAnmInterpolation(ANM_INTERPOLATION_LINEAR, 1.0, 2.0);
        assert!(approx(out.x, 10.0 * expectedValue));
        assert!(approx(out.y, 20.0 * expectedValue));
        assert_eq!(interp.timer.current, 1);

        interp.Evaluate(&mut out as *mut EnemyFloat2);
        assert!(approx(out.x, 10.0));
        assert!(approx(out.y, 20.0));
        assert_eq!(interp.duration, 0);
        assert_eq!(interp.timer.current, 2);

        // ADD mode accumulates initial += final.
        let mut add: EnemyScalarInterpolationView = unsafe {
            core::mem::MaybeUninit::<EnemyScalarInterpolationView>::zeroed().assume_init()
        };
        add.initial = EnemyFloat2::from_xy(1.0, 2.0);
        add.r#final = EnemyFloat2::from_xy(3.0, 4.0);
        add.mode = crate::AnmManager::ANM_INTERPOLATION_ADD;
        add.Evaluate(&mut out as *mut EnemyFloat2);
        assert_eq!(out, EnemyFloat2::from_xy(4.0, 6.0));
        assert_eq!(add.initial, EnemyFloat2::from_xy(4.0, 6.0));

        // ACCELERATE mode advances initial by finalTangent, then finalTangent
        // by final.
        let mut accel: EnemyScalarInterpolationView = unsafe {
            core::mem::MaybeUninit::<EnemyScalarInterpolationView>::zeroed().assume_init()
        };
        accel.initial = EnemyFloat2::from_xy(0.0, 0.0);
        accel.r#final = EnemyFloat2::from_xy(1.0, 1.0);
        accel.finalTangent = EnemyFloat2::from_xy(0.5, 0.25);
        accel.mode = crate::AnmManager::ANM_INTERPOLATION_ACCELERATE;
        accel.Evaluate(&mut out as *mut EnemyFloat2);
        assert_eq!(out, EnemyFloat2::from_xy(0.5, 0.25));
        assert_eq!(accel.finalTangent, EnemyFloat2::from_xy(1.5, 1.25));
    }

    #[test]
    fn advance_motion_cartesian_and_polar_quantize() {
        let mut motion = EnemyMotionView::new();
        motion.position = PlayerFloat3::from_xyz(0.0, 0.0, 0.0);
        motion.velocity = PlayerFloat3::from_xyz(1.239, 2.349, 0.0);
        motion.AdvanceMotion();
        assert!(approx(motion.position.x, 1.23));
        assert!(approx(motion.position.y, 2.34));

        // Negative values floor toward -infinity: -1.005 -> -1.01.
        let mut negative = EnemyMotionView::new();
        negative.position = PlayerFloat3::from_xyz(0.0, 0.0, 0.0);
        negative.velocity = PlayerFloat3::from_xyz(-1.005, -0.104, 0.0);
        negative.AdvanceMotion();
        assert!(approx(negative.position.x, -1.01));
        assert!(approx(negative.position.y, -0.11));

        // Polar mode replaces position with (angle, magnitude) + velocity.
        let mut polar = EnemyMotionView::new();
        polar.flags = 1;
        polar.value1C = 0.0f32;
        polar.value20 = 2.0f32;
        polar.velocity = PlayerFloat3::from_xyz(0.5, 0.25, 0.0);
        polar.AdvanceMotion();
        assert!(approx(polar.position.x, 2.5));
        assert!(approx(polar.position.y, 0.25));
        assert!(approx(polar.position.z, 0.0));
    }

    #[test]
    fn ecl_host_base_defaults_and_reset_state() {
        let mut host = EnemyEclHostBaseView::new();
        assert_eq!(host.DispatchEclInstruction(), 0);
        assert_eq!(host.ReadIntOperand(123), 0);
        assert!(host.ResolveIntOperand(123).is_null());
        assert_eq!(host.ReadFloatOperand(123), 0.0);
        assert!(host.ResolveFloatOperand(123).is_null());

        host.flags1028 = 0xffff_ffffu32;
        host.embeddedEclContext.set_currentTime(4.5);
        host.embeddedEclContext.currentInstruction = 0x1000usize as *mut _;
        host.value1020 = 9;
        host.ownedAllocations = 0x2000usize as *mut _;
        host.value1038 = 7;

        unsafe {
            host.ResetEclState();
        }
        let hostAddress = &mut host as *mut EnemyEclHostBaseView;
        let contextAddress = core::ptr::addr_of_mut!(host.embeddedEclContext);
        let operandResolver = host.embeddedEclContext.operandResolver;
        let activeContext = host.activeEclContext;
        let contextMirror = host.eclContextMirror;
        assert_eq!(host.flags1028, 0xffff_fffeu32);
        assert_eq!(host.embeddedEclContext.currentTime(), 0.0);
        assert!(host.embeddedEclContext.currentInstruction.is_null());
        assert_eq!(operandResolver, hostAddress);
        assert_eq!(host.embeddedEclContext.unknown1010, -1);
        assert_eq!(host.value1020, 0);
        assert_eq!(activeContext, contextAddress);
        assert_eq!(contextMirror, activeContext);
        assert!(host.ownedAllocations.is_null());
        assert_eq!(host.value1038, 0);
    }

    #[test]
    fn ecl_resource_view_layout_and_script_data_lookup() {
        let mut resource = EnemyEclResourceView::new();
        unsafe {
            assert!(resource.GetScriptData(0).is_null());
            assert!(resource.GetScriptData(31).is_null());
            resource.base.database.files[3] =
                0x1234usize as *mut EclVmScriptFileHeader;
            assert_eq!(
                resource.GetScriptData(3),
                0x1234usize as *mut c_void
            );
        }
        #[cfg(target_pointer_width = "32")]
        {
            assert_eq!(core::mem::size_of::<EnemyEclResourceView>(), 0x1098);
            assert_eq!(core::mem::size_of::<EnemyCallbackNodeView>(), 0x24);
            assert_eq!(
                core::mem::offset_of!(EnemyCallbackNodeView, callback),
                0x08
            );
            assert_eq!(core::mem::offset_of!(EnemyCallbackNodeView, self14), 0x14);
            assert_eq!(core::mem::offset_of!(EnemyCallbackNodeView, owner), 0x20);
            assert_eq!(core::mem::size_of::<EnemyCriticalSectionView>(), 0x18);
            assert_eq!(core::mem::offset_of!(EnemyManagedVmView, children), 0x14);
            assert_eq!(core::mem::offset_of!(EnemyManagedVmView, color), 0x300);
            assert_eq!(core::mem::offset_of!(EnemyManagedVmView, flags), 0x35c);
            assert_eq!(core::mem::offset_of!(EnemyManagedVmView, value38A), 0x38a);
            assert_eq!(
                core::mem::offset_of!(EnemyAnimationOwnerView, resourceSlots),
                0x3ad090
            );
        }
    }

    #[test]
    fn ecl_resource_load_package_rejects_non_anim_header() {
        let mut resource = EnemyEclResourceView::new();
        let data: [u8; 8] = [0, 0, 0, 0, 4, 0, 0, 0];
        unsafe {
            assert_eq!(
                resource.LoadPackage(data.as_ptr()),
                0
            );
        }
        // ANIM magic with zero animations and no ECLI header returns 0.
        let mut anim: [u8; 12] = [0; 12];
        anim[0..4].copy_from_slice(&0x4d494e41u32.to_le_bytes());
        anim[4..8].copy_from_slice(&0u32.to_le_bytes());
        unsafe {
            assert_eq!(resource.LoadPackage(anim.as_ptr()), 0);
        }
    }

    #[test]
    fn manager_constructor_timer_reset_and_suspend() {
        let _guard = g_PlatformTestLock
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        unsafe {
            let previousManager = crate::Gui::g_EnemyManager;
            let previousAnm = g_AnmRenderManagerView;
            g_AnmRenderManagerView = null_mut();
            let mut uninit = Box::<EnemyManagerView>::new_uninit();
            let raw = uninit.as_mut_ptr() as *mut EnemyManagerView;
            EnemyManagerView::construct_at(raw);
            let manager = Box::into_raw(uninit.assume_init());
            assert_eq!(crate::Gui::g_EnemyManager, manager);
            assert_eq!((*manager).flags & 2, 2);

            let mut updateNode: EnemyCallbackNodeView = core::mem::zeroed();
            let mut drawNode: EnemyCallbackNodeView = core::mem::zeroed();
            (*manager).updateCallbackNode = &mut updateNode;
            (*manager).drawCallbackNode = &mut drawNode;
            (*manager).SuspendCallbacks();
            assert_eq!(updateNode.flags & 2, 2);
            assert_eq!(drawNode.flags & 2, 2);
            // Clear before drop so local stack nodes are not passed to Chain.
            (*manager).updateCallbackNode = null_mut();
            (*manager).drawCallbackNode = null_mut();

            // Fn00417800 resets manager timer and list cursors.
            (*manager).timer.flags = 0;
            (*manager).timer.current = 5;
            (*manager).timer.subframe = 5.0;
            (*manager).timer.previous = 4;
            (*manager).timer.scale = null_mut();
            Fn00417800(manager as *mut u8);
            assert_eq!((*manager).timer.current, 0);
            assert_eq!((*manager).timer.previous, -1);
            assert_eq!((*manager).timer.subframe, 0.0);
            assert_eq!((*manager).timer.flags & 1, 1);
            assert_eq!(
                (*manager).timer.scale,
                core::ptr::addr_of_mut!(crate::GameScoreState::g_PlayerTimerScale)
            );
            assert!((*manager).enemyListHead.is_null());
            assert!((*manager).enemyListTail.is_null());

            drop(Box::from_raw(manager));
            assert!(crate::Gui::g_EnemyManager.is_null());
            crate::Gui::g_EnemyManager = previousManager;
            g_AnmRenderManagerView = previousAnm;
        }
    }

    #[test]
    fn manager_update_advances_timer_with_empty_list() {
        let mut manager = EnemyManagerView::new();
        let mut scale = 1.0f32;
        manager.timer.scale = &mut scale as *mut f32;
        manager.timer.current = 5;
        manager.timer.previous = 0;
        manager.timer.subframe = 5.0;
        unsafe {
            assert_eq!(EnemyManagerUpdate(&mut manager), 1);
        }
        assert_eq!(manager.timer.previous, 5);
        assert_eq!(manager.timer.current, 6);
        assert_eq!(manager.timer.subframe, 6.0);

        scale = 2.0;
        manager.timer.current = 6;
        manager.timer.previous = 0;
        manager.timer.subframe = 0.0;
        unsafe {
            assert_eq!(EnemyManagerUpdate(&mut manager), 1);
        }
        assert_eq!(manager.timer.previous, 6);
        assert_eq!(manager.timer.subframe, 2.0);
        assert_eq!(manager.timer.current, 2);
    }

    #[test]
    fn full_object_operand_accessors() {
        let mut owner = Box::<EnemyFullObjectView>::new_uninit();
        unsafe {
            let raw = owner.as_mut_ptr() as *mut EnemyFullObjectView;
            core::ptr::write_bytes(
                raw as *mut u8,
                0,
                core::mem::size_of::<EnemyFullObjectView>(),
            );
            let enemy = &mut *raw;
            enemy.runtime.life = 77;
            enemy.runtime.flags = 0x1_0000;
            enemy.runtime.eclVariables.integers = [1, 2, 3, 4];
            enemy.runtime.eclVariables.floats = [1.5, 2.5, 3.5, 4.5];
            enemy.runtime.worldMotion.position = PlayerFloat3::from_xyz(10.0, 20.0, 0.0);
            enemy.runtime.worldMotion.velocity = PlayerFloat3::from_xyz(1.0, 1.0, 0.0);
            enemy.runtime.updateTimer.current = 9;
            enemy.runtime.updateTimer.subframe = 9.5;
            enemy.runtime.managedVmIds.views[0].value = 0;

            assert_eq!(enemy.ReadIntOperand(ENEMY_ECL_OPERAND_LIFE), 77);
            assert_eq!(enemy.ReadIntOperand(ENEMY_ECL_OPERAND_INT_2), 3);
            assert_eq!(enemy.ReadIntOperand(ENEMY_ECL_OPERAND_FLOAT_1), 2);
            assert_eq!(enemy.ReadIntOperand(ENEMY_ECL_OPERAND_WORLD_X_A), 10);
            assert_eq!(enemy.ReadIntOperand(ENEMY_ECL_OPERAND_POSITION_Y_B), 20);
            assert_eq!(enemy.ReadIntOperand(ENEMY_ECL_OPERAND_FLAG_10000), 1);
            assert_eq!(enemy.ReadIntOperand(ENEMY_ECL_OPERAND_UPDATE_TIMER), 9);
            assert_eq!(enemy.ReadIntOperand(ENEMY_ECL_OPERAND_ONE), 1);
            assert_eq!(enemy.ReadIntOperand(ENEMY_ECL_OPERAND_RANK), g_EnemyRank);
            assert_eq!(
                enemy.ReadFloatOperand(ENEMY_ECL_OPERAND_LIFE),
                77.0
            );
            assert!((enemy.ReadFloatOperand(ENEMY_ECL_OPERAND_WORLD_VELOCITY_ANGLE)
                - std::f32::consts::FRAC_PI_4)
                .abs()
                < 1e-4);
            assert_eq!(
                enemy.ReadFloatOperand(ENEMY_ECL_OPERAND_DIFFICULTY_IS_0),
                if g_EnemyDifficulty == 0 { 1.0 } else { 0.0 }
            );
            assert_eq!(
                enemy.ReadFloatOperand(ENEMY_ECL_OPERAND_UPDATE_TIMER),
                9.5
            );

            let intPtr = enemy.ResolveIntOperand(ENEMY_ECL_OPERAND_INT_2);
            assert_eq!(intPtr, &mut enemy.runtime.eclVariables.integers[2] as *mut i32);
            *intPtr = 33;
            assert_eq!(enemy.runtime.eclVariables.integers[2], 33);
            assert!(enemy.ResolveIntOperand(0).is_null());

            let floatPtr = enemy.ResolveFloatOperand(ENEMY_ECL_OPERAND_FLOAT_1);
            assert_eq!(
                floatPtr,
                &mut enemy.runtime.eclVariables.floats[1] as *mut f32
            );
            *floatPtr = 7.25;
            assert_eq!(enemy.runtime.eclVariables.floats[1], 7.25);
            assert!(enemy.ResolveFloatOperand(0).is_null());

            drop(owner.assume_init());
        }
    }

    #[test]
    fn enemy_angle_from_player_uses_player_angle_method() {
        let mut player: Player = unsafe {
            core::mem::MaybeUninit::<Player>::zeroed().assume_init()
        };
        player.drawPosition = PlayerFloat3::from_xyz(10.0, 10.0, 0.0);
        let position = PlayerFloat3::from_xyz(10.0, 0.0, 0.0);
        let angle = unsafe {
            EnemyAngleFromPlayer(&mut player as *mut Player, &position)
        };
        assert!((angle - std::f32::consts::FRAC_PI_2).abs() < 1e-4);
        let same = PlayerFloat3::from_xyz(10.0, 10.0, 0.0);
        let degenerate = unsafe {
            EnemyAngleFromPlayer(&mut player as *mut Player, &same)
        };
        assert!((degenerate - 1.5707964).abs() < 1e-6);
    }

    #[test]
    fn full_object_constructor_defaults_without_manager() {
        let _guard = g_PlatformTestLock
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        unsafe {
            let previousManager = crate::Gui::g_EnemyManager;
            let previousPlayer = crate::BulletManager::g_Player;
            let previousAnm = g_AnmRenderManagerView;
            crate::Gui::g_EnemyManager = null_mut();
            crate::BulletManager::g_Player = null_mut();
            g_AnmRenderManagerView = null_mut();
            let mut uninit = Box::<EnemyFullObjectView>::new_uninit();
            let raw = uninit.as_mut_ptr() as *mut EnemyFullObjectView;
            EnemyFullObjectView::construct_at(raw, core::ptr::null());
            let enemy = &*raw;
            assert_eq!(enemy.runtime.owner, raw);
            assert_eq!(enemy.runtime.damageHitbox.x, 24.0);
            assert_eq!(enemy.runtime.damageHitbox.y, 24.0);
            assert_eq!(enemy.runtime.playerCollisionHitbox.x, 24.0);
            assert_eq!(enemy.runtime.playerCollisionHitbox.y, 24.0);
            assert_eq!(enemy.runtime.managerSlot, -1);
            assert_eq!((&enemy.runtime.listNode as *const _ as *const u8)
                .wrapping_offset(0) as *const EnemyListNodeView,
                core::ptr::addr_of!(enemy.runtime.listNode));
            assert_eq!(enemy.runtime.listNode.enemy, raw);
            assert_eq!(enemy.runtime.itemDrops.radiusX, 32.0);
            assert_eq!(enemy.runtime.itemDrops.radiusY, 32.0);
            assert_eq!(enemy.runtime.updateTimer.flags & 1, 1);
            assert_eq!(enemy.runtime.updateTimer.previous, -1);
            assert_eq!(enemy.runtime.damageReductionTimer.flags & 1, 1);
            assert_eq!(enemy.runtime.playerCollisionTimer.flags & 1, 1);
            for index in 0..8 {
                assert_eq!(enemy.runtime.callbackThresholds[index].lifeThreshold, -1);
                assert_eq!(enemy.runtime.callbackThresholds[index].timerThreshold, -1);
                assert!(enemy.runtime.callbackThresholds[index].lifeCallbackName.is_null());
            }
            assert!(enemy.scriptDatabase.is_null());
            assert!(
                enemy.activeEclContext as *const EnemyEclContextView
                    == core::ptr::addr_of!(enemy.embeddedEclContext)
            );
            assert!(enemy.ownedAllocations.is_null());
            assert_eq!(enemy.flags1028 & 1, 0);
            assert_eq!(enemy.embeddedEclContext.unknown1010, -1);
            drop(uninit.assume_init());
            crate::Gui::g_EnemyManager = previousManager;
            crate::BulletManager::g_Player = previousPlayer;
            g_AnmRenderManagerView = previousAnm;
        }
    }
}
