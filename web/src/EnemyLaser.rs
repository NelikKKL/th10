// Port of EnemyLaser.hpp + EnemyLaser.cpp.
//
// The C++ file keeps a number of layout views over the single laser manager
// allocation and the two laser allocations. Rust keeps the same views,
// field names and offsets (native 32-bit pointer width is checked by tests)
// and performs the C++ virtual calls through a vtable tag stored in the
// leading `vtable` word, matching the original vtable slots.

use core::ffi::c_void;
use core::mem::{offset_of, size_of, MaybeUninit};
use core::ops::{Add, AddAssign, Mul, MulAssign, Sub};
use core::ptr::{addr_of_mut, null_mut};

use crate::AnmLoadedStartScript::StartAnmLoadedScript;
use crate::AnmManager::{
    g_AnmRenderManagerView, AnmFloat3View, AnmLoadedView, AnmVmTimerView, AnmVmView,
};
use crate::BulletManager::g_ItemManager;
pub use crate::EnemyLaserLine::EnemyLaserLineView;
pub use crate::EnemyLaserType1::EnemyLaserType1View;
use crate::EnemyMotion::EnemyWrapAngle;
use crate::EnemySoundQueue::EnemySoundQueueView;
use crate::Main::g_MainSoundOwner;
use crate::Player::PlayerFloat3;

// EnemyLaser.hpp declares these in this TU; the partial views currently live
// in Gui.rs (consolidate by moving them here once Gui is revised).
pub use crate::Gui::{g_EnemyLaserManager, EnemyEffectWaitManager, EnemyEffectWaitNode};

// ---------------------------------------------------------------------------
// Playfield bounds (ProductData rdata, same 384x448 playfield as bullets)
// ---------------------------------------------------------------------------

pub static g_EnemyLaserPlayfieldMinimumX: f32 = -192.0;
pub static g_EnemyLaserPlayfieldMaximumX: f32 = 192.0;
pub static g_EnemyLaserPlayfieldMinimumY: f32 = 0.0;
pub static g_EnemyLaserPlayfieldMaximumY: f32 = 448.0;

// ---------------------------------------------------------------------------
// Manager lookup views (EnemyLaser.hpp)
// ---------------------------------------------------------------------------

#[repr(C)]
pub struct EnemyLaserNodeView {
    pub unknown000: [u8; 0x08],
    pub next: *mut EnemyLaserNodeView,
    pub unknown00C: [u8; 0x54 - 0x0c],
    pub id: i32,
}

#[repr(C)]
pub struct EnemyLaserManagerView {
    pub unknown000: [u8; 0x18],
    pub head: *mut EnemyLaserNodeView,
}

// EnemyLaser.hpp: EnemyEffectWaitNode / EnemyEffectWaitManager already have
// their leading fields declared in Gui.rs. The manager's cancelPosition sits
// at native +0x440 (EnemyLaser.hpp layout check).
pub const ENEMY_EFFECT_WAIT_CANCEL_POSITION_OFFSET: usize = 0x440;

// ---------------------------------------------------------------------------
// Scalar word / command / pattern views
// ---------------------------------------------------------------------------

#[repr(C)]
pub union EnemyLaserWordView {
    pub scalar: f32,
    pub integer: i32,
    pub bits: u32,
}

impl Copy for EnemyLaserWordView {}
impl Clone for EnemyLaserWordView {
    fn clone(&self) -> Self {
        *self
    }
}

impl EnemyLaserWordView {
    pub const fn zero() -> Self {
        Self { bits: 0 }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EnemyLaserCommandView {
    pub arguments: [EnemyLaserWordView; 4],
    pub opcode: u32,
    pub allowWhileActive: i32,
}

impl EnemyLaserCommandView {
    pub fn zeroed() -> Self {
        Self {
            arguments: [EnemyLaserWordView::zero(); 4],
            opcode: 0,
            allowWhileActive: 0,
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EnemyLaserPatternRecordView {
    pub timer: AnmVmTimerView,
    pub values: [EnemyLaserWordView; 8],
}

impl EnemyLaserPatternRecordView {
    pub fn zeroed() -> Self {
        let mut record: Self = unsafe { MaybeUninit::zeroed().assume_init() };
        record.timer = AnmVmTimerView::new();
        record
    }

    // C++ anonymous union alias unknown014[0x34 - 0x14] over values[8].
    pub fn unknown014(&self) -> &[u8; 0x20] {
        unsafe { &*(&self.values as *const [EnemyLaserWordView; 8] as *const [u8; 0x20]) }
    }

    pub fn unknown014_mut(&mut self) -> &mut [u8; 0x20] {
        unsafe { &mut *(&mut self.values as *mut [EnemyLaserWordView; 8] as *mut [u8; 0x20]) }
    }
}

// ---------------------------------------------------------------------------
// Common storage / construction base views
// ---------------------------------------------------------------------------

#[repr(C)]
pub struct EnemyLaserCommonStorageView {
    pub vtable: *const c_void,
    pub previous: *mut EnemyLaserCommonStorageView,
    pub next: *mut EnemyLaserCommonStorageView,
    pub unknown00C: u32,
    pub timer: AnmVmTimerView,
    pub unknown024: [u8; 0x54 - 0x24],
    pub id: u32,
    pub patterns: [EnemyLaserPatternRecordView; 18],
    pub unknown400: [u8; 0x410 - 0x400],
    pub finalTimer: AnmVmTimerView,
}

impl EnemyLaserCommonStorageView {
    pub fn zeroed() -> Self {
        unsafe { MaybeUninit::<EnemyLaserCommonStorageView>::zeroed().assume_init() }
    }
}

// EnemyLaser.hpp: request vector view shared by the dispatcher and factories.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct EnemyLaserVectorView {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

impl EnemyLaserVectorView {
    pub const fn new() -> Self {
        Self {
            x: 0.0,
            y: 0.0,
            z: 0.0,
        }
    }

    // EnemyLaser.cpp: EnemyLaserVectorView::FromAngleMagnitude
    pub fn FromAngleMagnitude(&mut self, angle: f32, magnitude: f32) {
        self.x = (angle as f64).cos() as f32 * magnitude;
        self.y = (angle as f64).sin() as f32 * magnitude;
    }

    // EnemyLaser.cpp: EnemyLaserVectorView::IsOutsidePlayfield
    pub fn IsOutsidePlayfield(&self, extentX: f32, extentY: f32) -> i32 {
        if !(self.x + extentX <= g_EnemyLaserPlayfieldMinimumX)
            && !(self.x - extentX >= g_EnemyLaserPlayfieldMaximumX)
            && !(self.y + extentY <= g_EnemyLaserPlayfieldMinimumY)
            && !(self.y - extentY >= g_EnemyLaserPlayfieldMaximumY)
        {
            return 0;
        }
        1
    }
}

// EnemyLaser.cpp: EnemyLaserTrimVector : EnemyLaserVectorView
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct EnemyLaserTrimVector {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

impl EnemyLaserTrimVector {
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

    pub fn FromAngleMagnitude(&mut self, angle: f32, magnitude: f32) {
        self.x = (angle as f64).cos() as f32 * magnitude;
        self.y = (angle as f64).sin() as f32 * magnitude;
    }
}

impl Add for EnemyLaserTrimVector {
    type Output = Self;
    fn add(self, other: Self) -> Self {
        Self::from_xyz(self.x + other.x, self.y + other.y, self.z + other.z)
    }
}

impl Sub for EnemyLaserTrimVector {
    type Output = Self;
    fn sub(self, other: Self) -> Self {
        Self::from_xyz(self.x - other.x, self.y - other.y, self.z - other.z)
    }
}

impl Mul<f32> for EnemyLaserTrimVector {
    type Output = Self;
    fn mul(self, scale: f32) -> Self {
        Self::from_xyz(self.x * scale, self.y * scale, self.z * scale)
    }
}

impl AddAssign for EnemyLaserTrimVector {
    fn add_assign(&mut self, other: Self) {
        self.x += other.x;
        self.y += other.y;
        self.z += other.z;
    }
}

impl MulAssign<f32> for EnemyLaserTrimVector {
    fn mul_assign(&mut self, scale: f32) {
        self.x *= scale;
        self.y *= scale;
        self.z *= scale;
    }
}

// ---------------------------------------------------------------------------
// Request views
// ---------------------------------------------------------------------------

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EnemyLaserType0RequestView {
    pub position: EnemyLaserVectorView,
    pub angle: f32,
    pub maximumLength: f32,
    pub initialLength: f32,
    pub terminalDistance: f32,
    pub width: f32,
    pub speed: f32,
    pub r#type: i16,
    pub color: i16,
    pub flags: u32,
    // C++ anonymous union { unsigned int patternWords[0x6c];
    //                       EnemyLaserCommandView commands[18]; }.
    pub commands: [EnemyLaserCommandView; 18],
}

impl EnemyLaserType0RequestView {
    pub fn new() -> Self {
        let mut value: Self = unsafe { MaybeUninit::zeroed().assume_init() };
        for command in value.commands.iter_mut() {
            *command = EnemyLaserCommandView::zeroed();
        }
        value
    }

    pub fn patternWords(&self) -> &[u32; 0x6c] {
        unsafe { &*(&self.commands as *const [EnemyLaserCommandView; 18] as *const [u32; 0x6c]) }
    }

    pub fn patternWords_mut(&mut self) -> &mut [u32; 0x6c] {
        unsafe {
            &mut *(&mut self.commands as *mut [EnemyLaserCommandView; 18] as *mut [u32; 0x6c])
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EnemyLaserType1RequestView {
    pub position: EnemyLaserVectorView,
    // C++ union { unsigned char unknown00C[0x0c]; EnemyLaserVectorView velocity; }.
    pub velocity: EnemyLaserVectorView,
    // C++ union { float value18; float angle; }.
    pub angle: f32,
    // C++ union { float value1C; float angularVelocity; }.
    pub angularVelocity: f32,
    // C++ union { float value20; float maximumLength; }.
    pub maximumLength: f32,
    // C++ union { float value24; float initialLength; }.
    pub initialLength: f32,
    // C++ union { float value28; float width; }.
    pub width: f32,
    // C++ union { float fixed2C; float growSpeed; }.
    pub growSpeed: f32,
    // C++ union { unsigned int value30; int waitFrames; }.
    pub waitFrames: i32,
    // C++ union { unsigned int value34; int growFrames; }.
    pub growFrames: i32,
    // C++ union { unsigned int value38; int holdFrames; }.
    pub holdFrames: i32,
    // C++ union { unsigned int value3C; int shrinkFrames; }.
    pub shrinkFrames: i32,
    // C++ union { short value40; short type; }.
    pub r#type: i16,
    // C++ union { short value42; short color; }.
    pub color: i16,
    pub flags44: u32,
    pub patternWords: [u32; 0x6c],
}

impl EnemyLaserType1RequestView {
    // EnemyLaserType1RequestConstructionView(): memset then fixed2C = 8.0f.
    pub fn new() -> Self {
        let mut value: Self = unsafe { MaybeUninit::zeroed().assume_init() };
        value.growSpeed = 8.0f32;
        value
    }

    // Legacy offset aliases from EnemyLaser.hpp.
    pub fn unknown00C(&self) -> &[u8; 0x0c] {
        unsafe { &*(&self.velocity as *const EnemyLaserVectorView as *const [u8; 0x0c]) }
    }

    pub fn value18(&self) -> f32 {
        self.angle
    }
    pub fn set_value18(&mut self, value: f32) {
        self.angle = value;
    }
    pub fn value1C(&self) -> f32 {
        self.angularVelocity
    }
    pub fn set_value1C(&mut self, value: f32) {
        self.angularVelocity = value;
    }
    pub fn value20(&self) -> f32 {
        self.maximumLength
    }
    pub fn set_value20(&mut self, value: f32) {
        self.maximumLength = value;
    }
    pub fn value24(&self) -> f32 {
        self.initialLength
    }
    pub fn set_value24(&mut self, value: f32) {
        self.initialLength = value;
    }
    pub fn value28(&self) -> f32 {
        self.width
    }
    pub fn set_value28(&mut self, value: f32) {
        self.width = value;
    }
    pub fn fixed2C(&self) -> f32 {
        self.growSpeed
    }
    pub fn set_fixed2C(&mut self, value: f32) {
        self.growSpeed = value;
    }
    pub fn value30(&self) -> u32 {
        self.waitFrames as u32
    }
    pub fn set_value30(&mut self, value: u32) {
        self.waitFrames = value as i32;
    }
    pub fn value34(&self) -> u32 {
        self.growFrames as u32
    }
    pub fn set_value34(&mut self, value: u32) {
        self.growFrames = value as i32;
    }
    pub fn value38(&self) -> u32 {
        self.holdFrames as u32
    }
    pub fn set_value38(&mut self, value: u32) {
        self.holdFrames = value as i32;
    }
    pub fn value3C(&self) -> u32 {
        self.shrinkFrames as u32
    }
    pub fn set_value3C(&mut self, value: u32) {
        self.shrinkFrames = value as i32;
    }
    pub fn value40(&self) -> i16 {
        self.r#type
    }
    pub fn set_value40(&mut self, value: i16) {
        self.r#type = value;
    }
    pub fn value42(&self) -> i16 {
        self.color
    }
    pub fn set_value42(&mut self, value: i16) {
        self.color = value;
    }
}

#[repr(C)]
pub union EnemyLaserRequestScratch {
    pub bytes: [u8; 0x1f8],
    pub words: [u32; 0x7e],
    pub type0: EnemyLaserType0RequestView,
    pub type1: EnemyLaserType1RequestView,
}

impl EnemyLaserRequestScratch {
    pub fn zeroed() -> Self {
        Self { bytes: [0; 0x1f8] }
    }
}

// EnemyLaser.cpp: request construction views are layout aliases.
pub type EnemyLaserType0RequestConstructionView = EnemyLaserType0RequestView;
pub type EnemyLaserType1RequestConstructionView = EnemyLaserType1RequestView;

// ---------------------------------------------------------------------------
// Vtable tag helpers
// ---------------------------------------------------------------------------

static ENEMY_LASER_TYPE0_VTABLE_MARKER: u8 = 0;
static ENEMY_LASER_TYPE1_VTABLE_MARKER: u8 = 0;

pub fn EnemyLaserVtableType0() -> *const c_void {
    core::ptr::addr_of!(ENEMY_LASER_TYPE0_VTABLE_MARKER) as *const c_void
}

pub fn EnemyLaserVtableType1() -> *const c_void {
    core::ptr::addr_of!(ENEMY_LASER_TYPE1_VTABLE_MARKER) as *const c_void
}

// ---------------------------------------------------------------------------
// EnemyLaserConstructionBaseView (EnemyLaser.hpp + ProductBridge.cpp)
// ---------------------------------------------------------------------------

#[repr(C)]
pub struct EnemyLaserConstructionBaseView {
    pub vtable: *const c_void,
    pub previous: *mut EnemyLaserCommonStorageView,
    pub next: *mut EnemyLaserCommonStorageView,
    pub unknown00C: u32,
    pub timer: AnmVmTimerView,
    pub eclPosition: EnemyLaserVectorView,
    pub unknown030: [u8; 0x3c - 0x30],
    pub eclAngle: f32,
    pub unknown040: [u8; 0x44 - 0x40],
    pub eclValue44: f32,
    pub eclValue48: f32,
    pub unknown04c: [u8; 0x50 - 0x4c],
    pub removalPhase: u8,
    pub unknown051: [u8; 3],
    pub id: u32,
    pub patterns: [EnemyLaserPatternRecordView; 18],
    pub unknown400: [u8; 0x410 - 0x400],
    pub finalTimer: AnmVmTimerView,
}

impl EnemyLaserConstructionBaseView {
    pub fn zeroed() -> Self {
        unsafe { MaybeUninit::<EnemyLaserConstructionBaseView>::zeroed().assume_init() }
    }

    // EnemyLaser.hpp: EnemyLaserConstructionBaseView()
    // { memset(this, 0, sizeof(*this)); timer.SetCurrent(0); }
    pub fn new() -> Self {
        let mut value = Self::zeroed();
        value.timer.SetCurrent(0);
        value
    }

    // ProductBridge.cpp: base vtable 0x0046DAB0
    pub unsafe fn RunCommands(&mut self) {
        if self.vtable == EnemyLaserVtableType0() {
            let line = self as *mut Self as *mut EnemyLaserLineView;
            (*line).RunCommands();
        }
    }

    pub unsafe fn ApplyRequest(&mut self, request: *const EnemyLaserRequestScratch) -> i32 {
        if self.vtable == EnemyLaserVtableType0() {
            let line = self as *mut Self as *mut EnemyLaserLineView;
            return (*line).Initialize(request as *const EnemyLaserType0RequestView);
        }
        if self.vtable == EnemyLaserVtableType1() {
            let view = self as *mut Self as *mut EnemyLaserType1View;
            return (*view).Initialize(request as *const EnemyLaserType1RequestView);
        }
        0
    }

    pub unsafe fn Update(&mut self) -> i32 {
        if self.vtable == EnemyLaserVtableType0() {
            let line = self as *mut Self as *mut EnemyLaserLineView;
            return (*line).Update();
        }
        if self.vtable == EnemyLaserVtableType1() {
            let view = self as *mut Self as *mut EnemyLaserType1View;
            return (*view).Update();
        }
        0
    }

    pub unsafe fn Draw(&mut self) -> i32 {
        if self.vtable == EnemyLaserVtableType0() {
            let line = self as *mut Self as *mut EnemyLaserLineView;
            return (*line).Draw();
        }
        if self.vtable == EnemyLaserVtableType1() {
            let view = self as *mut Self as *mut EnemyLaserType1View;
            return (*view).Draw();
        }
        0
    }

    pub unsafe fn Unlink(&mut self) -> i32 {
        if self.vtable == EnemyLaserVtableType0() {
            let line = self as *mut Self as *mut EnemyLaserLineView;
            return (*line).Unlink();
        }
        if self.vtable == EnemyLaserVtableType1() {
            let view = self as *mut Self as *mut EnemyLaserType1StorageView;
            return (*view).Unlink();
        }
        if !self.previous.is_null() {
            (*self.previous).next = self.next;
        }
        if !self.next.is_null() {
            (*self.next).previous = self.previous;
        }
        0
    }

    pub unsafe fn Clear(&mut self, mode: i32) -> i32 {
        if self.vtable == EnemyLaserVtableType0() {
            let line = self as *mut Self as *mut EnemyLaserLineView;
            return (*line).Clear(mode);
        }
        if self.vtable == EnemyLaserVtableType1() {
            let view = self as *mut Self as *mut EnemyLaserType1View;
            return (*view).Clear(mode);
        }
        0
    }

    pub unsafe fn CheckBox(
        &mut self,
        center: *mut EnemyLaserVectorView,
        size: *mut EnemyLaserVectorView,
        mode: i32,
    ) -> i32 {
        if self.vtable == EnemyLaserVtableType0() {
            let collision = self as *mut Self as *mut EnemyLaserType0CollisionView;
            return (*collision).CheckCollisionBox(
                center as *const EnemyLaserTrimVector,
                size as *const EnemyLaserTrimVector,
                mode,
            );
        }
        if self.vtable == EnemyLaserVtableType1() {
            let view = self as *mut Self as *mut EnemyLaserType1View;
            return (*view).CheckCollisionBox(center, size, mode);
        }
        0
    }

    pub unsafe fn CheckCircle(
        &mut self,
        center: *mut EnemyLaserVectorView,
        radius: f32,
        mode: i32,
    ) -> i32 {
        if self.vtable == EnemyLaserVtableType0() {
            let collision = self as *mut Self as *mut EnemyLaserType0CollisionView;
            return (*collision).CheckCollisionCircle(
                center as *const EnemyLaserTrimVector,
                radius,
                mode,
            );
        }
        if self.vtable == EnemyLaserVtableType1() {
            let view = self as *mut Self as *mut EnemyLaserType1View;
            return (*view).CheckCollisionCircle(center, radius, mode);
        }
        0
    }

    pub unsafe fn CheckPoint(&mut self, point: *mut EnemyLaserVectorView, radius: f32) -> i32 {
        if self.vtable == EnemyLaserVtableType0() {
            let line = self as *mut Self as *mut EnemyLaserLineView;
            return (*line).CheckPoint(point, radius);
        }
        if self.vtable == EnemyLaserVtableType1() {
            let view = self as *mut Self as *mut EnemyLaserType1StorageView;
            return (*view).CheckPoint(point, radius);
        }
        0
    }

    pub unsafe fn Motion0001(&mut self) {}
    pub unsafe fn Motion0010(&mut self) {
        if self.vtable == EnemyLaserVtableType0() {
            let line = self as *mut Self as *mut EnemyLaserLineView;
            (*line).Motion0010();
        }
    }
    pub unsafe fn Motion0020(&mut self) {}
    pub unsafe fn Motion0040(&mut self) {
        if self.vtable == EnemyLaserVtableType0() {
            let line = self as *mut Self as *mut EnemyLaserLineView;
            (*line).Motion0040();
        }
    }
    pub unsafe fn Motion0100(&mut self) {}
    pub unsafe fn Motion0080(&mut self) {}
    pub unsafe fn Bounce(&mut self) {
        if self.vtable == EnemyLaserVtableType0() {
            let line = self as *mut Self as *mut EnemyLaserLineView;
            (*line).Bounce();
        }
    }
    pub unsafe fn Motion100000(&mut self) {}
    pub unsafe fn Motion200000(&mut self) {}
    pub unsafe fn Motion4000000(&mut self) {}
}

// ---------------------------------------------------------------------------
// Type-0 collision view (EnemyLaser.cpp, target 0x0041D880)
// ---------------------------------------------------------------------------

#[repr(C)]
pub struct EnemyLaserType0CollisionView {
    pub vtable: *const c_void,
    pub previous: *mut c_void,
    pub next: *mut c_void,
    pub unknown00C: [u8; 0x24 - 0x0c],
    pub position: EnemyLaserTrimVector,
    pub unknown030: [u8; 0x3c - 0x30],
    pub angle: f32,
    pub length: f32,
    pub value44: f32,
    pub value48: f32,
    pub tailOffset: f32,
    pub deletionCounter: u8,
    pub unknown051: [u8; 0x424 - 0x51],
    pub request: EnemyLaserType0RequestView,
}

impl EnemyLaserType0CollisionView {
    // EnemyLaser.cpp: EnemyLaserType0CollisionView::CheckCollisionBox
    pub unsafe fn CheckCollisionBox(
        &mut self,
        center: *const EnemyLaserTrimVector,
        size: *const EnemyLaserTrimVector,
        capture: i32,
    ) -> i32 {
        let originalPosition = self.position;
        let mut hits = [0u8; 256];

        let mut hitCount: i32 = 0;
        let mut sampleCount: usize = 0;
        let mut distance: f32 = 6.0;
        let mut maximum = *size * 0.5f32;
        let mut minimum = *center - maximum;
        maximum = maximum + *center;

        let mut step = EnemyLaserTrimVector::new();
        step.z = 0.0;
        step.FromAngleMagnitude(self.angle, 6.0);
        let mut sample = step + self.position;
        sample.z = 0.0;
        step *= 2.0;

        while distance + 6.0 <= self.length {
            if !(sample.x < minimum.x)
                && !(sample.x > maximum.x)
                && !(sample.y < minimum.y)
                && !(sample.y > maximum.y)
            {
                hits[sampleCount] = 1;
                hitCount += 1;
                let samplePosition = &sample as *const EnemyLaserTrimVector as *const EnemyLaserVectorView;
                if capture != 0 && (*samplePosition).IsOutsidePlayfield(32.0, 32.0) == 0 {
                    let itemManager = g_ItemManager;
                    if !itemManager.is_null() {
                        (*itemManager).Spawn(
                            &sample as *const EnemyLaserTrimVector as *const AnmFloat3View,
                            8,
                            0xffff_ffffu32,
                            -1.5707964f32,
                            0.6f32,
                        );
                    }
                }

                let effectScript = self.request.color as i32 * 2 + 0x11;
                let manager = g_EnemyLaserManager as *mut EnemyLaserManagerResourceView;
                if !manager.is_null() && !(*manager).effectResource.is_null() {
                    (*(*manager).effectResource).CreateVmAtWorldVariant0(
                        effectScript,
                        &sample as *const EnemyLaserTrimVector as *const AnmFloat3View,
                    );
                }
            }

            sample += step;
            distance += 12.0;
            sampleCount += 1;
        }

        if hitCount == 0 {
            return hitCount;
        }
        if hitCount as usize >= sampleCount {
            self.deletionCounter = 1;
            return hitCount;
        }

        let mut sampleIndex: usize = 0;
        while sampleIndex < sampleCount && hits[sampleIndex] != 0 {
            sampleIndex += 1;
        }

        if sampleIndex != 0 {
            self.position += step * (sampleIndex as f32);
            let prefixDistance = sampleIndex as f32 * 12.0;
            self.length -= prefixDistance;
            if self.length > 18.0 {
                self.request.maximumLength = self.length;
                self.tailOffset = prefixDistance;
            } else {
                self.deletionCounter = 1;
                return hitCount;
            }
        }

        let mut firstRun: usize = 0;
        while sampleIndex < sampleCount && hits[sampleIndex] == 0 {
            sampleIndex += 1;
            firstRun += 1;
        }

        if sampleIndex >= sampleCount {
            return hitCount;
        }

        let firstLength = firstRun as f32 * 12.0;
        self.request.maximumLength -= self.length - firstLength;
        self.length = firstLength;
        if firstLength < 18.0 {
            self.deletionCounter = 1;
        }

        while sampleIndex < sampleCount {
            while sampleIndex < sampleCount && hits[sampleIndex] != 0 {
                sampleIndex += 1;
            }
            if sampleIndex >= sampleCount {
                break;
            }

            let mut run: usize = 0;
            let runStart = sampleIndex;
            while sampleIndex < sampleCount && hits[sampleIndex] == 0 {
                sampleIndex += 1;
                run += 1;
            }

            let runLength = run as f32 * 12.0;
            let mut args = self.request;
            args.initialLength = runLength;
            args.maximumLength = runLength;
            if runLength > 18.0 {
                let projected = originalPosition + step * (runStart as f32);
                args.position = EnemyLaserVectorView {
                    x: projected.x,
                    y: projected.y,
                    z: projected.z,
                };
                let manager = g_EnemyLaserManager as *mut EnemyLaserManagerStorageView;
                if !manager.is_null() {
                    (*manager).Spawn(
                        &mut args as *mut EnemyLaserType0RequestView
                            as *mut EnemyLaserRequestScratch,
                        0,
                    );
                }
            }
        }

        hitCount
    }

    // EnemyLaser.cpp: EnemyLaserType0CollisionView::CheckCollisionCircle
    pub unsafe fn CheckCollisionCircle(
        &mut self,
        center: *const EnemyLaserTrimVector,
        radius: f32,
        capture: i32,
    ) -> i32 {
        let mut hitCount: i32 = 0;
        let mut sampleCount: usize = 0;
        let originalPosition = self.position;
        let mut hits = [0u8; 256];

        let mut distance: f32 = 6.0;
        let mut step = EnemyLaserTrimVector::new();
        step.z = 0.0;
        step.FromAngleMagnitude(self.angle, 6.0);
        let mut sample = step + self.position;
        sample.z = 0.0;
        step *= 2.0;
        let radius = radius * radius;

        while distance + 6.0 <= self.length {
            let point = &mut sample as *mut EnemyLaserTrimVector;
            let dy = (*center).y - (*point).y;
            let dx = (*center).x - (*point).x;
            if !(dx * dx + dy * dy > radius) {
                hits[sampleCount] = 1;
                hitCount += 1;
                if capture != 0
                    && !((*point).x + 32.0 <= g_EnemyLaserPlayfieldMinimumX)
                    && !((*point).x - 32.0 >= g_EnemyLaserPlayfieldMaximumX)
                    && !((*point).y + 32.0 <= g_EnemyLaserPlayfieldMinimumY)
                    && !((*point).y - 32.0 >= g_EnemyLaserPlayfieldMaximumY)
                {
                    let itemManager = g_ItemManager;
                    if !itemManager.is_null() {
                        (*itemManager).Spawn(
                            point as *const EnemyLaserTrimVector as *const AnmFloat3View,
                            8,
                            0xffff_ffffu32,
                            -1.5707964f32,
                            0.6f32,
                        );
                    }
                }

                let effectScript = self.request.color as i32 * 2 + 0x11;
                let manager = g_EnemyLaserManager as *mut EnemyLaserManagerResourceView;
                if !manager.is_null() && !(*manager).effectResource.is_null() {
                    let resource = (*manager).effectResource;
                    let renderManager = g_AnmRenderManagerView;
                    if !renderManager.is_null() {
                        let vm = (*renderManager).AllocateVm();
                        if !vm.is_null() {
                            let flags = (*vm).flags35C;
                            (*vm).flags35C = flags | 0x4000_0000u32;
                            (*vm).renderLayer = 0;
                            (*vm).positionOffset.x = (*point).x + 224.0f32;
                            (*vm).positionOffset.z = (*point).z;
                            (*vm).positionOffset.y = (*point).y + 16.0f32;
                            StartAnmLoadedScript(resource, vm, effectScript);
                            (*renderManager).AddVmVariant0(vm);
                        }
                    }
                }
            }

            *point += step;
            distance += 12.0;
            sampleCount += 1;
        }

        if hitCount == 0 {
            return hitCount;
        }
        if hitCount as usize >= sampleCount {
            self.deletionCounter = 1;
            return hitCount;
        }

        let mut sampleIndex: usize = 0;
        while sampleIndex < sampleCount && hits[sampleIndex] != 0 {
            sampleIndex += 1;
        }

        if sampleIndex != 0 {
            self.position += step * (sampleIndex as f32);
            let prefixDistance = sampleIndex as f32 * 12.0;
            self.length -= prefixDistance;
            if self.length > 18.0 {
                self.request.maximumLength = self.length;
                self.tailOffset = prefixDistance;
            } else {
                self.deletionCounter = 1;
                return hitCount;
            }
        }

        let mut firstRun: usize = 0;
        while sampleIndex < sampleCount && hits[sampleIndex] == 0 {
            sampleIndex += 1;
            firstRun += 1;
        }

        if sampleIndex >= sampleCount {
            return hitCount;
        }

        let firstLength = firstRun as f32 * 12.0;
        self.request.maximumLength -= self.length - firstLength;
        self.length = firstLength;
        if firstLength < 18.0 {
            self.deletionCounter = 1;
        }

        while sampleIndex < sampleCount {
            while sampleIndex < sampleCount && hits[sampleIndex] != 0 {
                sampleIndex += 1;
            }
            if sampleIndex >= sampleCount {
                break;
            }

            let mut run: usize = 0;
            let runStart = sampleIndex;
            while sampleIndex < sampleCount && hits[sampleIndex] == 0 {
                sampleIndex += 1;
                run += 1;
            }

            let runLength = run as f32 * 12.0;
            let mut args = self.request;
            args.initialLength = runLength;
            args.maximumLength = runLength;
            if runLength > 18.0 {
                let projected = originalPosition + step * (runStart as f32);
                args.position = EnemyLaserVectorView {
                    x: projected.x,
                    y: projected.y,
                    z: projected.z,
                };
                let manager = g_EnemyLaserManager as *mut EnemyLaserManagerStorageView;
                if !manager.is_null() {
                    (*manager).Spawn(
                        &mut args as *mut EnemyLaserType0RequestView
                            as *mut EnemyLaserRequestScratch,
                        0,
                    );
                }
            }
        }

        hitCount
    }
}

// EnemyLaser.cpp: EnemyLaserType1View::CheckCollisionBox (vtable 46DA10+18)
impl EnemyLaserType1View {
    pub unsafe fn CheckCollisionBox(
        &mut self,
        center: *mut EnemyLaserVectorView,
        size: *mut EnemyLaserVectorView,
        capture: i32,
    ) -> i32 {
        let mut hitCount: i32 = 0;
        let mut sampleCount: usize = 0;
        let originalPosition = AnmFloat3View::from_xyz(
            self.position.x,
            self.position.y,
            self.position.z,
        );
        let mut hits = [0u8; 256];
        let mut distance: f32 = 6.0;

        let centerAnm = AnmFloat3View::from_xyz((*center).x, (*center).y, (*center).z);
        let sizeAnm = AnmFloat3View::from_xyz((*size).x, (*size).y, (*size).z);
        let mut maximum = sizeAnm * 0.5f32;
        let mut minimum = centerAnm - maximum;
        maximum = maximum + centerAnm;

        let mut step = AnmFloat3View::new();
        step.z = 0.0;
        (*(&mut step as *mut AnmFloat3View as *mut EnemyLaserVectorView))
            .FromAngleMagnitude(self.angle, 6.0);
        let mut sample = step
            + AnmFloat3View::from_xyz(self.position.x, self.position.y, self.position.z);
        sample.z = 0.0;
        step += step;

        while distance + 6.0 < self.length {
            if !(sample.x < minimum.x)
                && !(sample.x > maximum.x)
                && !(sample.y < minimum.y)
                && !(sample.y > maximum.y)
            {
                hits[sampleCount] = 1;
                hitCount += 1;
                let samplePosition = &mut sample as *mut AnmFloat3View as *mut EnemyLaserVectorView;
                if capture != 0 && (*samplePosition).IsOutsidePlayfield(32.0, 32.0) == 0 {
                    let itemManager = g_ItemManager;
                    if !itemManager.is_null() {
                        (*itemManager).Spawn(
                            samplePosition as *const EnemyLaserVectorView as *const AnmFloat3View,
                            8,
                            0xffff_ffffu32,
                            -1.5707964f32,
                            0.6f32,
                        );
                    }
                }
                let manager = g_EnemyLaserManager as *mut EnemyLaserManagerResourceView;
                if !manager.is_null() && !(*manager).effectResource.is_null() {
                    (*(*manager).effectResource).CreateVmAtWorldVariant0(
                        self.request.color as i32 * 2 + 0x11,
                        &sample as *const AnmFloat3View,
                    );
                }
            }
            sample += step;
            distance += 12.0;
            sampleCount += 1;
        }

        if hitCount != 0 {
            let mut sampleIndex: usize = 0;
            while sampleIndex < sampleCount && hits[sampleIndex] != 0 {
                sampleIndex += 1;
            }
            if sampleIndex != 0 {
                self.length = 0.0f32;
            } else {
                let mut prefixLength: usize = 0;
                while sampleIndex < sampleCount && hits[sampleIndex] == 0 {
                    sampleIndex += 1;
                    prefixLength += 1;
                }
                if sampleIndex >= sampleCount {
                    return hitCount;
                }
                self.length = prefixLength as f32 * 12.0f32;
            }
            while sampleIndex < sampleCount {
                while sampleIndex < sampleCount && hits[sampleIndex] != 0 {
                    sampleIndex += 1;
                }
                if sampleIndex >= sampleCount {
                    break;
                }
                let mut gapLength: usize = 0;
                let gapStart = sampleIndex;
                while sampleIndex < sampleCount && hits[sampleIndex] == 0 {
                    sampleIndex += 1;
                    gapLength += 1;
                }
                let mut args = EnemyLaserType0RequestView::new();
                args.initialLength = gapLength as f32 * 12.0f32;
                args.maximumLength = args.initialLength;
                args.speed = 8.0f32;
                let projected = originalPosition + step * (gapStart as f32);
                args.position = EnemyLaserVectorView {
                    x: projected.x,
                    y: projected.y,
                    z: projected.z,
                };
                args.angle = self.angle;
                args.width = self.width;
                args.r#type = self.request.r#type;
                args.color = self.request.color;
                args.terminalDistance =
                    self.request.maximumLength - gapStart as f32 * 12.0f32;
                let manager = g_EnemyLaserManager as *mut EnemyLaserManagerStorageView;
                if !manager.is_null() {
                    (*manager).Spawn(
                        &mut args as *mut EnemyLaserType0RequestView
                            as *mut EnemyLaserRequestScratch,
                        0,
                    );
                }
            }
        }
        hitCount
    }

    // EnemyLaser.cpp: EnemyLaserType1View::CheckCollisionCircle (46DA10+1C)
    pub unsafe fn CheckCollisionCircle(
        &mut self,
        center: *mut EnemyLaserVectorView,
        radius: f32,
        capture: i32,
    ) -> i32 {
        let mut hitCount: i32 = 0;
        let mut sampleCount: usize = 0;
        let originalPosition = AnmFloat3View::from_xyz(
            self.position.x,
            self.position.y,
            self.position.z,
        );
        let mut hits = [0u8; 256];
        let mut distance: f32 = 6.0;
        let mut step = AnmFloat3View::new();
        step.z = 0.0;
        (*(&mut step as *mut AnmFloat3View as *mut EnemyLaserVectorView))
            .FromAngleMagnitude(self.angle, 6.0);
        let mut sample = step
            + AnmFloat3View::from_xyz(self.position.x, self.position.y, self.position.z);
        sample.z = 0.0;
        step += step;
        let radius = radius * radius;

        while distance + 6.0 < self.length {
            let samplePosition = &mut sample as *mut AnmFloat3View as *mut EnemyLaserVectorView;
            let dy = (*center).y - (*samplePosition).y;
            let dx = (*center).x - (*samplePosition).x;
            if !(dx * dx + dy * dy > radius) {
                hits[sampleCount] = 1;
                hitCount += 1;
                if capture != 0 && (*samplePosition).IsOutsidePlayfield(32.0, 32.0) == 0 {
                    let itemManager = g_ItemManager;
                    if !itemManager.is_null() {
                        (*itemManager).Spawn(
                            samplePosition as *const EnemyLaserVectorView as *const AnmFloat3View,
                            8,
                            0xffff_ffffu32,
                            -1.5707964f32,
                            0.6f32,
                        );
                    }
                }
                let scriptIndex = self.request.color as i32 * 2 + 0x11;
                let manager = g_EnemyLaserManager as *mut EnemyLaserManagerResourceView;
                if !manager.is_null() && !(*manager).effectResource.is_null() {
                    let resource = (*manager).effectResource;
                    let renderManager = g_AnmRenderManagerView;
                    if !renderManager.is_null() {
                        let vm = (*renderManager).AllocateVm();
                        if !vm.is_null() {
                            let vmFlags = (*vm).flags35C;
                            (*vm).flags35C = vmFlags | 0x4000_0000u32;
                            (*vm).renderLayer = 0;
                            (*vm).positionOffset.x = (*samplePosition).x + 224.0f32;
                            (*vm).positionOffset.z = (*samplePosition).z;
                            (*vm).positionOffset.y = (*samplePosition).y + 16.0f32;
                            StartAnmLoadedScript(resource, vm, scriptIndex);
                            (*renderManager).AddVmVariant0(vm);
                        }
                    }
                }
            }
            sample += step;
            distance += 12.0;
            sampleCount += 1;
        }

        if hitCount != 0 {
            let mut sampleIndex: usize = 0;
            while sampleIndex < sampleCount && hits[sampleIndex] != 0 {
                sampleIndex += 1;
            }
            if sampleIndex != 0 {
                self.length = 0.0f32;
            } else {
                let mut prefixLength: usize = 0;
                while sampleIndex < sampleCount && hits[sampleIndex] == 0 {
                    sampleIndex += 1;
                    prefixLength += 1;
                }
                if sampleIndex >= sampleCount {
                    return hitCount;
                }
                self.length = prefixLength as f32 * 12.0f32;
            }
            while sampleIndex < sampleCount {
                while sampleIndex < sampleCount && hits[sampleIndex] != 0 {
                    sampleIndex += 1;
                }
                if sampleIndex >= sampleCount {
                    break;
                }
                let mut gapLength: usize = 0;
                let gapStart = sampleIndex;
                while sampleIndex < sampleCount && hits[sampleIndex] == 0 {
                    sampleIndex += 1;
                    gapLength += 1;
                }
                let mut args = EnemyLaserType0RequestView::new();
                args.initialLength = gapLength as f32 * 12.0f32;
                args.maximumLength = args.initialLength;
                args.speed = 8.0f32;
                let projected = originalPosition + step * (gapStart as f32);
                args.position = EnemyLaserVectorView {
                    x: projected.x,
                    y: projected.y,
                    z: projected.z,
                };
                args.angle = self.angle;
                args.width = self.width;
                args.r#type = self.request.r#type;
                args.color = self.request.color;
                args.terminalDistance =
                    self.request.maximumLength - gapStart as f32 * 12.0f32;
                let manager = g_EnemyLaserManager as *mut EnemyLaserManagerStorageView;
                if !manager.is_null() {
                    (*manager).Spawn(
                        &mut args as *mut EnemyLaserType0RequestView
                            as *mut EnemyLaserRequestScratch,
                        0,
                    );
                }
            }
        }
        hitCount
    }
}

// ---------------------------------------------------------------------------
// Type-0 / Type-1 construction storage views (EnemyLaser.cpp)
// ---------------------------------------------------------------------------

#[repr(C)]
pub struct EnemyLaserType0StorageView {
    pub vtable: *const c_void,
    pub previous: *mut EnemyLaserCommonStorageView,
    pub next: *mut EnemyLaserCommonStorageView,
    pub unknown00C: u32,
    pub timer: AnmVmTimerView,
    pub eclPosition: EnemyLaserVectorView,
    pub unknown030: [u8; 0x3c - 0x30],
    pub eclAngle: f32,
    pub unknown040: [u8; 0x44 - 0x40],
    pub eclValue44: f32,
    pub eclValue48: f32,
    pub unknown04c: [u8; 0x50 - 0x4c],
    pub removalPhase: u8,
    pub unknown051: [u8; 3],
    pub id: u32,
    pub patterns: [EnemyLaserPatternRecordView; 18],
    pub unknown400: [u8; 0x410 - 0x400],
    pub finalTimer: AnmVmTimerView,
    pub request: EnemyLaserType0RequestView,
    pub primaryVm: AnmVmView,
    pub secondaryVm: AnmVmView,
}

impl EnemyLaserType0StorageView {
    pub fn zeroed() -> Self {
        unsafe { MaybeUninit::<EnemyLaserType0StorageView>::zeroed().assume_init() }
    }

    pub fn new() -> Self {
        let mut storage = Self::zeroed();
        storage.vtable = EnemyLaserVtableType0();
        storage.timer.SetCurrent(0);
        storage.request = EnemyLaserType0RequestView::new();
        storage
    }

    pub unsafe fn RunCommands(&mut self) {
        let line = self as *mut Self as *mut EnemyLaserLineView;
        (*line).RunCommands();
    }

    pub unsafe fn ApplyRequest(&mut self, request: *const EnemyLaserRequestScratch) -> i32 {
        let line = self as *mut Self as *mut EnemyLaserLineView;
        (*line).Initialize(request as *const EnemyLaserType0RequestView)
    }

    pub unsafe fn Update(&mut self) -> i32 {
        let line = self as *mut Self as *mut EnemyLaserLineView;
        (*line).Update()
    }

    pub unsafe fn Draw(&mut self) -> i32 {
        let line = self as *mut Self as *mut EnemyLaserLineView;
        (*line).Draw()
    }

    pub unsafe fn Unlink(&mut self) -> i32 {
        0
    }

    pub unsafe fn Clear(&mut self, mode: i32) -> i32 {
        let line = self as *mut Self as *mut EnemyLaserLineView;
        (*line).Clear(mode)
    }

    pub unsafe fn CheckBox(
        &mut self,
        center: *mut EnemyLaserVectorView,
        size: *mut EnemyLaserVectorView,
        mode: i32,
    ) -> i32 {
        let collision = self as *mut Self as *mut EnemyLaserType0CollisionView;
        (*collision).CheckCollisionBox(
            center as *const EnemyLaserTrimVector,
            size as *const EnemyLaserTrimVector,
            mode,
        )
    }

    pub unsafe fn CheckCircle(
        &mut self,
        center: *mut EnemyLaserVectorView,
        radius: f32,
        mode: i32,
    ) -> i32 {
        let collision = self as *mut Self as *mut EnemyLaserType0CollisionView;
        (*collision).CheckCollisionCircle(center as *const EnemyLaserTrimVector, radius, mode)
    }

    pub unsafe fn CheckPoint(&mut self, point: *mut EnemyLaserVectorView, radius: f32) -> i32 {
        let line = self as *mut Self as *mut EnemyLaserLineView;
        (*line).CheckPoint(point, radius)
    }

    pub unsafe fn Motion0010(&mut self) {
        let line = self as *mut Self as *mut EnemyLaserLineView;
        (*line).Motion0010();
    }

    pub unsafe fn Motion0040(&mut self) {
        let line = self as *mut Self as *mut EnemyLaserLineView;
        (*line).Motion0040();
    }

    pub unsafe fn Bounce(&mut self) {
        let line = self as *mut Self as *mut EnemyLaserLineView;
        (*line).Bounce();
    }
}

#[repr(C)]
pub struct EnemyLaserType1StorageView {
    pub vtable: *const c_void,
    pub previous: *mut EnemyLaserCommonStorageView,
    pub next: *mut EnemyLaserCommonStorageView,
    pub unknown00C: u32,
    pub timer: AnmVmTimerView,
    pub eclPosition: EnemyLaserVectorView,
    pub unknown030: [u8; 0x3c - 0x30],
    pub eclAngle: f32,
    pub unknown040: [u8; 0x44 - 0x40],
    pub eclValue44: f32,
    pub eclValue48: f32,
    pub unknown04c: [u8; 0x50 - 0x4c],
    pub removalPhase: u8,
    pub unknown051: [u8; 3],
    pub id: u32,
    pub patterns: [EnemyLaserPatternRecordView; 18],
    pub unknown400: [u8; 0x410 - 0x400],
    pub finalTimer: AnmVmTimerView,
    pub request: EnemyLaserType1RequestView,
    pub primaryVm: AnmVmView,
    pub secondaryVm: AnmVmView,
}

impl EnemyLaserType1StorageView {
    pub fn zeroed() -> Self {
        unsafe { MaybeUninit::<EnemyLaserType1StorageView>::zeroed().assume_init() }
    }

    pub fn new() -> Self {
        let mut storage = Self::zeroed();
        storage.vtable = EnemyLaserVtableType1();
        storage.timer.SetCurrent(0);
        storage.request = EnemyLaserType1RequestView::new();
        storage
    }

    pub unsafe fn ApplyRequest(&mut self, request: *const EnemyLaserRequestScratch) -> i32 {
        let view = self as *mut Self as *mut EnemyLaserType1View;
        (*view).Initialize(request as *const EnemyLaserType1RequestView)
    }

    pub unsafe fn Update(&mut self) -> i32 {
        let view = self as *mut Self as *mut EnemyLaserType1View;
        (*view).Update()
    }

    pub unsafe fn Draw(&mut self) -> i32 {
        let view = self as *mut Self as *mut EnemyLaserType1View;
        (*view).Draw()
    }

    pub unsafe fn Unlink(&mut self) -> i32 {
        0
    }

    pub unsafe fn Clear(&mut self, mode: i32) -> i32 {
        let view = self as *mut Self as *mut EnemyLaserType1View;
        (*view).Clear(mode)
    }

    pub unsafe fn CheckBox(
        &mut self,
        center: *mut EnemyLaserVectorView,
        size: *mut EnemyLaserVectorView,
        mode: i32,
    ) -> i32 {
        let view = self as *mut Self as *mut EnemyLaserType1View;
        (*view).CheckCollisionBox(center, size, mode)
    }

    pub unsafe fn CheckCircle(
        &mut self,
        center: *mut EnemyLaserVectorView,
        radius: f32,
        mode: i32,
    ) -> i32 {
        let view = self as *mut Self as *mut EnemyLaserType1View;
        (*view).CheckCollisionCircle(center, radius, mode)
    }

    // ProductBridge.cpp: 0x0041F670 rotated local-space point check for Type1.
    pub unsafe fn CheckPoint(&mut self, point: *mut EnemyLaserVectorView, radius: f32) -> i32 {
        let dx = (*point).x - self.eclPosition.x;
        let dy = (*point).y - self.eclPosition.y;
        let negAngle = -self.eclAngle;
        let s = (negAngle as f64).sin() as f32;
        let c = (negAngle as f64).cos() as f32;
        let rx = dx * c - dy * s;
        let ry = dx * s + dy * c;
        let length = *(&self.unknown040 as *const [u8; 4] as *const f32);
        let width = self.eclValue44;
        if rx - radius <= length
            && rx + radius >= 0.0f32
            && ry - radius >= width * -0.5f32
            && ry + radius <= width * 0.5f32
        {
            return 2;
        }
        0
    }
}

// EnemyLaserLineView forwards its Box/Circle virtual slots to the type-0
// collision view (ProductBridge.cpp Type0StorageView::CheckBox/CheckCircle).
impl EnemyLaserLineView {
    pub unsafe fn CheckCollisionBox(
        &mut self,
        center: *mut EnemyLaserVectorView,
        size: *mut EnemyLaserVectorView,
        capture: i32,
    ) -> i32 {
        let collision = self as *mut Self as *mut EnemyLaserType0CollisionView;
        (*collision).CheckCollisionBox(
            center as *const EnemyLaserTrimVector,
            size as *const EnemyLaserTrimVector,
            capture,
        )
    }

    pub unsafe fn CheckCollisionCircle(
        &mut self,
        center: *mut EnemyLaserVectorView,
        radius: f32,
        capture: i32,
    ) -> i32 {
        let collision = self as *mut Self as *mut EnemyLaserType0CollisionView;
        (*collision).CheckCollisionCircle(center as *const EnemyLaserTrimVector, radius, capture)
    }

    // EnemyLaser.cpp: target 0x0041CFD0 (vtable 46DA60 slot 3C).
    pub unsafe fn Bounce(&mut self) {
        let state = self;
        let mut projected = EnemyLaserVectorView::new();
        projected.FromAngleMagnitude(state.angle, state.length);
        projected.x += state.position.x;
        projected.y += state.position.y;
        projected.z = 0.0f32;

        if !(projected.x <= -192.0f32
            || projected.x >= 192.0f32
            || projected.y <= 0.0f32
            || projected.y >= 448.0f32)
        {
            return;
        }

        let mut fired = 0;
        if state.soundId >= 0 {
            let sound = addr_of_mut!(g_MainSoundOwner) as *mut EnemySoundQueueView;
            (*sound).QueueSoundSample(state.soundId, 0);
        }

        if projected.x < -192.0f32 || projected.x >= 192.0f32 {
            state.request.position = projected;
            state.request.angle = EnemyWrapAngle(-state.angle - 3.1415927f32);
            state.request.speed = state.patterns[4].values[0].scalar;
            fired = 1;
            let manager = g_EnemyLaserManager as *mut EnemyLaserManagerStorageView;
            if !manager.is_null() {
                (*manager).Spawn(
                    &mut state.request as *mut EnemyLaserType0RequestView
                        as *mut EnemyLaserRequestScratch,
                    0,
                );
            }
        }

        if (state.flags & 0x0800_0000u32) == 0
            && (projected.y < 0.0f32
                || (projected.y >= 448.0f32 && (state.flags & 0x400u32) != 0))
        {
            state.request.position = projected;
            state.request.angle = -state.angle;
            state.request.speed = state.patterns[4].values[0].scalar;
            let manager = g_EnemyLaserManager as *mut EnemyLaserManagerStorageView;
            if !manager.is_null() {
                (*manager).Spawn(
                    &mut state.request as *mut EnemyLaserType0RequestView
                        as *mut EnemyLaserRequestScratch,
                    0,
                );
            }
        } else if fired == 0 {
            return;
        }

        state.flags &= 0xf7ff_f3ffu32;
    }
}

// ---------------------------------------------------------------------------
// EnemyLaserManagerResourceView (EnemyLaser.cpp local view)
// ---------------------------------------------------------------------------

#[repr(C)]
pub struct EnemyLaserManagerResourceView {
    pub unknown000: [u8; 0x458],
    pub effectResource: *mut AnmLoadedView,
}

// ---------------------------------------------------------------------------
// Manager storage view (EnemyLaser.hpp)
// ---------------------------------------------------------------------------

#[repr(C)]
pub struct EnemyLaserManagerStorageView {
    pub unknown000: [u8; 8],
    pub updateTask: *mut crate::Chain::ChainElem,
    pub drawTask: *mut crate::Chain::ChainElem,
    pub sentinel: EnemyLaserConstructionBaseView,
    pub tail: *mut EnemyLaserCommonStorageView,
    pub count: i32,
    pub nextId: u32,
    pub cancelPosition: PlayerFloat3,
    pub unknown44C: [u8; 0x458 - 0x44c],
    pub effectResource: *mut AnmLoadedView,
}

impl EnemyLaserManagerStorageView {
    pub fn zeroed() -> Self {
        unsafe { MaybeUninit::<EnemyLaserManagerStorageView>::zeroed().assume_init() }
    }

    // EnemyLaser.hpp inline constructor:
    // { memset(this, 0, sizeof(*this)); g_EnemyLaserManager = this; }
    pub unsafe fn construct_at(this: *mut EnemyLaserManagerStorageView) {
        core::ptr::write_bytes(this as *mut u8, 0, size_of::<EnemyLaserManagerStorageView>());
        g_EnemyLaserManager = this as *mut c_void;
    }

    pub unsafe fn Spawn(
        &mut self,
        request: *mut EnemyLaserRequestScratch,
        r#type: i32,
    ) -> u32 {
        let this = self as *mut EnemyLaserManagerStorageView;
        if (*this).count >= 256 {
            return 0;
        }
        (*this).nextId = (*this).nextId.wrapping_add(1);
        if (*this).nextId == 0 {
            (*this).nextId = 1;
        }
        match r#type {
            0 => {
                let storage = Box::into_raw(Box::new(EnemyLaserType0StorageView::new()));
                AppendSpawnedLaser(
                    this,
                    storage as *mut EnemyLaserConstructionBaseView,
                    request as *const EnemyLaserRequestScratch,
                );
            }
            1 => {
                let storage = Box::into_raw(Box::new(EnemyLaserType1StorageView::new()));
                AppendSpawnedLaser(
                    this,
                    storage as *mut EnemyLaserConstructionBaseView,
                    request as *const EnemyLaserRequestScratch,
                );
            }
            _ => {}
        }
        (*this).nextId
    }
}

// EnemyLaser.cpp: AppendSpawnedLaser (target 0x0041C510)
pub unsafe fn AppendSpawnedLaser(
    manager: *mut EnemyLaserManagerStorageView,
    laser: *mut EnemyLaserConstructionBaseView,
    request: *const EnemyLaserRequestScratch,
) {
    (*laser).id = (*manager).nextId;
    let previousTail = (*manager).tail;
    (*laser).previous = previousTail;
    (*previousTail).next = laser as *mut EnemyLaserCommonStorageView;
    (*manager).count += 1;
    (*manager).tail = laser as *mut EnemyLaserCommonStorageView;
    (*laser).ApplyRequest(request);
}

// EnemyLaser.cpp: operator delete over the vtable-selected allocation.
pub unsafe fn EnemyLaserDeleteNode(laser: *mut EnemyLaserConstructionBaseView) {
    if laser.is_null() {
        return;
    }
    let vtable = (*laser).vtable;
    if vtable == EnemyLaserVtableType0() {
        drop(Box::from_raw(laser as *mut EnemyLaserType0StorageView));
    } else if vtable == EnemyLaserVtableType1() {
        drop(Box::from_raw(laser as *mut EnemyLaserType1StorageView));
    }
}

// ---------------------------------------------------------------------------
// Functions from EnemyLaser.cpp
// ---------------------------------------------------------------------------

// EnemyLaser.cpp C++ literal helper: index g_BulletSpriteScriptBase with
// bounds safety for wasm (native target reads the ProductData table directly).
pub fn EnemyLaserBulletSpriteScriptBase(index: i32) -> i32 {
    if index < 0 {
        return 0;
    }
    unsafe {
        crate::BulletManager::g_BulletSpriteScriptBase
            .get(index as usize)
            .copied()
            .unwrap_or(0)
    }
}

// Target 0x0040CF40: EnemyInitializeLaserConfig
pub unsafe fn EnemyInitializeLaserConfig(
    request: *mut EnemyLaserRequestScratch,
) -> *mut EnemyLaserRequestScratch {
    core::ptr::write_bytes(request as *mut u8, 0, size_of::<EnemyLaserRequestScratch>());
    (*request).type1.growSpeed = 8.0f32;
    request
}

// EnemyFireLaser: retain the entry for callers holding opaque manager storage.
pub unsafe fn EnemyFireLaser(
    managerStorage: *mut c_void,
    request: *mut EnemyLaserRequestScratch,
    r#type: i32,
) -> u32 {
    let manager = managerStorage as *mut EnemyLaserManagerStorageView;
    (*manager).Spawn(request, r#type)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn command_layout_matches_header() {
        assert_eq!(size_of::<EnemyLaserCommandView>(), 0x18);
        assert_eq!(offset_of!(EnemyLaserCommandView, opcode), 0x10);
        assert_eq!(offset_of!(EnemyLaserCommandView, allowWhileActive), 0x14);
        assert_eq!(size_of::<EnemyLaserVectorView>(), 0x0c);
    }

    #[test]
    fn request_layout_matches_header() {
        assert_eq!(size_of::<EnemyLaserType0RequestView>(), 0x1dc);
        assert_eq!(offset_of!(EnemyLaserType0RequestView, angle), 0x0c);
        assert_eq!(offset_of!(EnemyLaserType0RequestView, maximumLength), 0x10);
        assert_eq!(offset_of!(EnemyLaserType0RequestView, initialLength), 0x14);
        assert_eq!(offset_of!(EnemyLaserType0RequestView, r#type), 0x24);
        assert_eq!(offset_of!(EnemyLaserType0RequestView, color), 0x26);
        assert_eq!(offset_of!(EnemyLaserType0RequestView, commands), 0x2c);

        assert_eq!(size_of::<EnemyLaserType1RequestView>(), 0x1f8);
        assert_eq!(offset_of!(EnemyLaserType1RequestView, growSpeed), 0x2c);
        assert_eq!(offset_of!(EnemyLaserType1RequestView, r#type), 0x40);
        assert_eq!(offset_of!(EnemyLaserType1RequestView, flags44), 0x44);
        assert_eq!(offset_of!(EnemyLaserType1RequestView, patternWords), 0x48);

        assert_eq!(size_of::<EnemyLaserRequestScratch>(), 0x1f8);
    }

    #[test]
    fn vector_helpers() {
        let mut vector = EnemyLaserVectorView::new();
        vector.FromAngleMagnitude(0.0, 10.0);
        assert!((vector.x - 10.0).abs() < 0.0001);
        assert!(vector.y.abs() < 0.0001);

        let inside = EnemyLaserVectorView {
            x: 0.0,
            y: 100.0,
            z: 0.0,
        };
        assert_eq!(inside.IsOutsidePlayfield(0.0, 0.0), 0);
        let outsideRight = EnemyLaserVectorView {
            x: 200.0,
            y: 100.0,
            z: 0.0,
        };
        assert_eq!(outsideRight.IsOutsidePlayfield(0.0, 0.0), 1);
        let outsideTop = EnemyLaserVectorView {
            x: 0.0,
            y: -10.0,
            z: 0.0,
        };
        assert_eq!(outsideTop.IsOutsidePlayfield(0.0, 0.0), 1);
    }

    #[test]
    fn trim_vector_operators() {
        let a = EnemyLaserTrimVector::from_xyz(1.0, 2.0, 3.0);
        let b = EnemyLaserTrimVector::from_xyz(4.0, 5.0, 6.0);
        let sum = a + b;
        assert_eq!(sum, EnemyLaserTrimVector::from_xyz(5.0, 7.0, 9.0));
        let diff = b - a;
        assert_eq!(diff, EnemyLaserTrimVector::from_xyz(3.0, 3.0, 3.0));
        let scaled = a * 2.0;
        assert_eq!(scaled, EnemyLaserTrimVector::from_xyz(2.0, 4.0, 6.0));
        let mut v = a;
        v *= 3.0;
        v += b;
        assert_eq!(v, EnemyLaserTrimVector::from_xyz(7.0, 11.0, 15.0));
    }

    #[test]
    fn initialize_laser_config_clears_request_and_sets_growth() {
        let mut scratch = EnemyLaserRequestScratch::zeroed();
        unsafe {
            scratch.words[1] = 0xdead_beef;
        }
        let result = unsafe { EnemyInitializeLaserConfig(&mut scratch) };
        assert_eq!(result, &mut scratch as *mut EnemyLaserRequestScratch);
        unsafe {
            assert_eq!(scratch.type1.growSpeed, 8.0);
            assert_eq!(scratch.type1.fixed2C(), 8.0);
            assert_eq!(scratch.type1.flags44, 0);
            assert_eq!(scratch.words[1], 0);
        }
    }

    #[test]
    fn spawn_rejects_when_full_and_counts_unknown_types() {
        let mut manager = EnemyLaserManagerStorageView::zeroed();
        manager.count = 256;
        let mut scratch = EnemyLaserRequestScratch::zeroed();
        unsafe {
            assert_eq!(manager.Spawn(&mut scratch, 0), 0);
            assert_eq!(manager.count, 256);
        }

        let mut manager = EnemyLaserManagerStorageView::zeroed();
        manager.nextId = 5;
        unsafe {
            assert_eq!(manager.Spawn(&mut scratch, 2), 6);
            assert_eq!(manager.nextId, 6);
            assert_eq!(manager.count, 0);
            manager.nextId = 0xffff_ffff;
            assert_eq!(manager.Spawn(&mut scratch, 99), 1);
            assert_eq!(manager.nextId, 1);
        }
    }
}

#[cfg(target_pointer_width = "32")]
#[cfg(test)]
mod layout32_tests {
    use super::*;
    use core::mem::{offset_of, size_of};

    #[test]
    fn manager_lookup_views() {
        assert_eq!(offset_of!(EnemyLaserNodeView, next), 0x08);
        assert_eq!(offset_of!(EnemyLaserNodeView, id), 0x54);
        assert_eq!(offset_of!(EnemyLaserManagerView, head), 0x18);
    }

    #[test]
    fn storage_layouts_match_headers() {
        assert_eq!(size_of::<EnemyLaserPatternRecordView>(), 0x34);
        assert_eq!(size_of::<EnemyLaserCommonStorageView>(), 0x424);
        assert_eq!(offset_of!(EnemyLaserCommonStorageView, id), 0x54);

        assert_eq!(size_of::<EnemyLaserConstructionBaseView>(), 0x424);
        assert_eq!(offset_of!(EnemyLaserConstructionBaseView, timer), 0x10);
        assert_eq!(offset_of!(EnemyLaserConstructionBaseView, id), 0x54);
        assert_eq!(offset_of!(EnemyLaserConstructionBaseView, removalPhase), 0x50);
        assert_eq!(offset_of!(EnemyLaserConstructionBaseView, eclPosition), 0x24);
        assert_eq!(offset_of!(EnemyLaserConstructionBaseView, eclAngle), 0x3c);
        assert_eq!(offset_of!(EnemyLaserConstructionBaseView, eclValue44), 0x44);
        assert_eq!(offset_of!(EnemyLaserConstructionBaseView, eclValue48), 0x48);

        assert_eq!(size_of::<EnemyLaserType0StorageView>(), 0xd58);
        assert_eq!(offset_of!(EnemyLaserType0StorageView, request), 0x424);
        assert_eq!(offset_of!(EnemyLaserType0StorageView, primaryVm), 0x600);
        assert_eq!(offset_of!(EnemyLaserType0StorageView, secondaryVm), 0x9ac);

        assert_eq!(size_of::<EnemyLaserType1StorageView>(), 0xd74);
        assert_eq!(offset_of!(EnemyLaserType1StorageView, request), 0x424);
        assert_eq!(offset_of!(EnemyLaserType1StorageView, primaryVm), 0x61c);
        assert_eq!(offset_of!(EnemyLaserType1StorageView, secondaryVm), 0x9c8);

        assert_eq!(offset_of!(EnemyLaserType0CollisionView, position), 0x24);
        assert_eq!(offset_of!(EnemyLaserType0CollisionView, angle), 0x3c);
        assert_eq!(offset_of!(EnemyLaserType0CollisionView, length), 0x40);
        assert_eq!(offset_of!(EnemyLaserType0CollisionView, tailOffset), 0x4c);
        assert_eq!(offset_of!(EnemyLaserType0CollisionView, deletionCounter), 0x50);
        assert_eq!(offset_of!(EnemyLaserType0CollisionView, request), 0x424);

        assert_eq!(offset_of!(EnemyLaserManagerResourceView, effectResource), 0x458);

        assert_eq!(size_of::<EnemyLaserManagerStorageView>(), 0x45c);
        assert_eq!(offset_of!(EnemyLaserManagerStorageView, sentinel), 0x10);
        assert_eq!(offset_of!(EnemyLaserManagerStorageView, tail), 0x434);
        assert_eq!(offset_of!(EnemyLaserManagerStorageView, count), 0x438);
        assert_eq!(offset_of!(EnemyLaserManagerStorageView, nextId), 0x43c);
        assert_eq!(offset_of!(EnemyLaserManagerStorageView, cancelPosition), 0x440);
        assert_eq!(offset_of!(EnemyLaserManagerStorageView, effectResource), 0x458);
        assert_eq!(
            offset_of!(EnemyLaserManagerStorageView, sentinel)
                + offset_of!(EnemyLaserCommonStorageView, next),
            0x18
        );
    }
}
