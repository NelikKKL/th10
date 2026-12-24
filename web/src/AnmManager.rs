// Port of AnmManager.hpp (types, enums, constants, inline methods and globals)
// plus concrete helpers ported from AnmManager.cpp:
// AnmRandomU32InRange, AddNormalizeAngle, CalculateAnmInterpolation,
// AnmVmView::GetFloatVar/GetIntVar/GetFloatVarPtr/GetIntVarPtr and the
// Start*Interpolation installers, AnmFloat3View::FromAngleMagnitude, the
// AnmVm*InterpolationView evaluators, AnmRenderManagerView VM list/update/
// allocation/removal helpers, AnmLoadedView::SetSprite,
// SetAndExecuteScriptIndex, SetAndExecuteScriptIdx, AnmVmTimerView::Initialize/
// Add, AnmMatrixView::SetIdentity, AnmVmLayerNodeView::InsertAfter and
// AnmRenderManagerView::FindVm/MarkVmForDeletion. The interpreter
// (ExecuteScript), draw path and ANM resource loading remain todo!() stubs
// for the next batch.

use core::ffi::c_void;
use core::ops::{Add, AddAssign, Mul, Sub};
use core::ptr::{self, null_mut};

use crate::AnmVmId::AnmVmIdView;
use crate::Rng::{g_AlternateRngView, g_RngView, RngView};
use crate::D3d9View::{
    D3d9DeviceView, D3d9ImageInfoView, D3d9SurfaceView, D3d9TextureView, D3d9VertexBufferView,
};

// ---------------------------------------------------------------------------
// Small math / color helpers
// ---------------------------------------------------------------------------

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AnmFloat3View {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

impl AnmFloat3View {
    pub const fn new() -> Self {
        Self {
            x: 0.0,
            y: 0.0,
            z: 0.0,
        }
    }

    // AnmFloat3View(float x, float y, float z)
    pub const fn from_xyz(x: f32, y: f32, z: f32) -> Self {
        Self { x, y, z }
    }

    // AnmManager.cpp: AnmFloat3View::FromAngleMagnitude
    // Polar vector helper used by generated radial trails: x = cos*m, y = sin*m.
    pub fn FromAngleMagnitude(&mut self, angle: f32, magnitude: f32) {
        self.x = angle.cos() * magnitude;
        self.y = angle.sin() * magnitude;
    }
}

impl Sub for AnmFloat3View {
    type Output = Self;
    fn sub(self, other: Self) -> Self {
        Self::from_xyz(self.x - other.x, self.y - other.y, self.z - other.z)
    }
}

impl Add for AnmFloat3View {
    type Output = Self;
    fn add(self, other: Self) -> Self {
        Self::from_xyz(self.x + other.x, self.y + other.y, self.z + other.z)
    }
}

impl Mul<f32> for AnmFloat3View {
    type Output = Self;
    fn mul(self, scale: f32) -> Self {
        Self::from_xyz(self.x * scale, self.y * scale, self.z * scale)
    }
}

impl AddAssign for AnmFloat3View {
    fn add_assign(&mut self, other: Self) {
        self.x += other.x;
        self.y += other.y;
        self.z += other.z;
    }
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AnmFloat4View {
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub w: f32,
}

impl AnmFloat4View {
    pub const fn new() -> Self {
        Self {
            x: 0.0,
            y: 0.0,
            z: 0.0,
            w: 0.0,
        }
    }

    pub const fn from_xyzw(x: f32, y: f32, z: f32, w: f32) -> Self {
        Self { x, y, z, w }
    }
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AnmFloat2View {
    pub x: f32,
    pub y: f32,
}

impl AnmFloat2View {
    pub const fn new() -> Self {
        Self { x: 0.0, y: 0.0 }
    }

    // AnmFloat2View(float x, float y)
    pub const fn from_xy(x: f32, y: f32) -> Self {
        Self { x, y }
    }
}

impl Sub for AnmFloat2View {
    type Output = Self;
    fn sub(self, other: Self) -> Self {
        Self::from_xy(self.x - other.x, self.y - other.y)
    }
}

impl Add for AnmFloat2View {
    type Output = Self;
    fn add(self, other: Self) -> Self {
        Self::from_xy(self.x + other.x, self.y + other.y)
    }
}

impl Mul<f32> for AnmFloat2View {
    type Output = Self;
    fn mul(self, scale: f32) -> Self {
        Self::from_xy(self.x * scale, self.y * scale)
    }
}

impl AddAssign for AnmFloat2View {
    fn add_assign(&mut self, other: Self) {
        self.x += other.x;
        self.y += other.y;
    }
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct AnmColorChannelsView {
    pub blue: u8,
    pub green: u8,
    pub red: u8,
    pub alpha: u8,
}

// C++: union AnmColorView { unsigned int value; struct { blue; green; red; alpha; }; };
#[repr(C)]
pub union AnmColorView {
    pub value: u32,
    pub bytes: AnmColorChannelsView,
}

impl Copy for AnmColorView {}
impl Clone for AnmColorView {
    fn clone(&self) -> Self {
        *self
    }
}

impl AnmColorView {
    pub const ZERO: Self = Self { value: 0 };

    pub const fn from_value(value: u32) -> Self {
        Self { value }
    }

    pub const fn from_channels(blue: u8, green: u8, red: u8, alpha: u8) -> Self {
        Self {
            bytes: AnmColorChannelsView {
                blue,
                green,
                red,
                alpha,
            },
        }
    }

    pub fn raw(self) -> u32 {
        unsafe { self.value }
    }

    pub fn blue(self) -> u8 {
        unsafe { self.bytes.blue }
    }

    pub fn green(self) -> u8 {
        unsafe { self.bytes.green }
    }

    pub fn red(self) -> u8 {
        unsafe { self.bytes.red }
    }

    pub fn alpha(self) -> u8 {
        unsafe { self.bytes.alpha }
    }

    pub fn set_blue(&mut self, value: u8) {
        unsafe {
            self.bytes.blue = value;
        }
    }

    pub fn set_green(&mut self, value: u8) {
        unsafe {
            self.bytes.green = value;
        }
    }

    pub fn set_red(&mut self, value: u8) {
        unsafe {
            self.bytes.red = value;
        }
    }

    pub fn set_alpha(&mut self, value: u8) {
        unsafe {
            self.bytes.alpha = value;
        }
    }
}

// ---------------------------------------------------------------------------
// ANM bytecode enums / constants
// ---------------------------------------------------------------------------

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum AnmOpcodeView {
    ANM_OP_END = -1,
    ANM_OP_NOP = 0,
    ANM_OP_DELETE = 1,
    ANM_OP_STATIC = 2,
    ANM_OP_SPRITE = 3,
    ANM_OP_JUMP = 4,
    ANM_OP_JUMP_DEC = 5,
    ANM_OP_I_SET = 6,
    ANM_OP_F_SET = 7,
    ANM_OP_I_ADD = 8,
    ANM_OP_F_ADD = 9,
    ANM_OP_I_SUB = 10,
    ANM_OP_F_SUB = 11,
    ANM_OP_I_MUL = 12,
    ANM_OP_F_MUL = 13,
    ANM_OP_I_DIV = 14,
    ANM_OP_F_DIV = 15,
    ANM_OP_I_MOD = 16,
    ANM_OP_F_MOD = 17,
    ANM_OP_I_SET_ADD = 18,
    ANM_OP_F_SET_ADD = 19,
    ANM_OP_I_SET_SUB = 20,
    ANM_OP_F_SET_SUB = 21,
    ANM_OP_I_SET_MUL = 22,
    ANM_OP_F_SET_MUL = 23,
    ANM_OP_I_SET_DIV = 24,
    ANM_OP_F_SET_DIV = 25,
    ANM_OP_I_SET_MOD = 26,
    ANM_OP_F_SET_MOD = 27,
    ANM_OP_I_JUMP_EQ = 28,
    ANM_OP_F_JUMP_EQ = 29,
    ANM_OP_I_JUMP_NE = 30,
    ANM_OP_F_JUMP_NE = 31,
    ANM_OP_I_JUMP_LT = 32,
    ANM_OP_F_JUMP_LT = 33,
    ANM_OP_I_JUMP_LE = 34,
    ANM_OP_F_JUMP_LE = 35,
    ANM_OP_I_JUMP_GT = 36,
    ANM_OP_F_JUMP_GT = 37,
    ANM_OP_I_JUMP_GE = 38,
    ANM_OP_F_JUMP_GE = 39,
    ANM_OP_I_SET_RANDOM = 40,
    ANM_OP_F_SET_RANDOM = 41,
    ANM_OP_F_SIN = 42,
    ANM_OP_F_COS = 43,
    ANM_OP_F_TAN = 44,
    ANM_OP_F_ACOS = 45,
    ANM_OP_F_ATAN = 46,
    ANM_OP_NORMALIZE_ANGLE = 47,
    ANM_OP_POSITION = 48,
    ANM_OP_ROTATION = 49,
    ANM_OP_SCALE = 50,
    ANM_OP_ALPHA1 = 51,
    ANM_OP_COLOR1 = 52,
    ANM_OP_ANGULAR_VELOCITY = 53,
    ANM_OP_SCALE_GROWTH = 54,
    ANM_OP_ALPHA1_TIME_LINEAR = 55,
    ANM_OP_POSITION_TIME = 56,
    ANM_OP_COLOR1_TIME = 57,
    ANM_OP_ALPHA1_TIME = 58,
    ANM_OP_ROTATION_TIME = 59,
    ANM_OP_SCALE_TIME = 60,
    ANM_OP_FLIP_X = 61,
    ANM_OP_FLIP_Y = 62,
    ANM_OP_STOP = 63,
    ANM_OP_INTERRUPT_LABEL = 64,
    ANM_OP_RENDER_STATE = 65,
    ANM_OP_BLEND_MODE = 66,
    ANM_OP_RENDER_MODE = 67,
    ANM_OP_RENDER_LAYER = 68,
    ANM_OP_STOP_HIDE = 69,
    ANM_OP_U_SCROLL = 70,
    ANM_OP_V_SCROLL = 71,
    ANM_OP_VISIBLE = 72,
    ANM_OP_Z_WRITE_DISABLE = 73,
    ANM_OP_FLAG13 = 74,
    ANM_OP_WAIT = 75,
    ANM_OP_COLOR2 = 76,
    ANM_OP_ALPHA2 = 77,
    ANM_OP_COLOR2_TIME = 78,
    ANM_OP_ALPHA2_TIME = 79,
    ANM_OP_USE_SECONDARY_COLOR = 80,
    ANM_OP_RETURN = 81,
    ANM_OP_FLAG27 = 82,
    ANM_OP_COMMIT_POSITION = 83,
    ANM_OP_ALLOC_VERTICES = 84,
    ANM_OP_FLAG28 = 85,
    ANM_OP_UNIT_SPEED = 86,
    ANM_OP_ALTERNATE_RNG = 87,
    ANM_OP_CREATE_CHILD_88 = 88,
    ANM_OP_POINT_TEXTURE_FILTER = 89,
    ANM_OP_CREATE_CHILD_90 = 90,
    ANM_OP_CREATE_CHILD_91 = 91,
    ANM_OP_CREATE_CHILD_92 = 92,
}

// Unqualified i16 constants for comparing/matching AnmRawInstructionView.opcode.
pub const ANM_OP_END: i16 = AnmOpcodeView::ANM_OP_END as i16;
pub const ANM_OP_NOP: i16 = AnmOpcodeView::ANM_OP_NOP as i16;
pub const ANM_OP_DELETE: i16 = AnmOpcodeView::ANM_OP_DELETE as i16;
pub const ANM_OP_STATIC: i16 = AnmOpcodeView::ANM_OP_STATIC as i16;
pub const ANM_OP_SPRITE: i16 = AnmOpcodeView::ANM_OP_SPRITE as i16;
pub const ANM_OP_JUMP: i16 = AnmOpcodeView::ANM_OP_JUMP as i16;
pub const ANM_OP_JUMP_DEC: i16 = AnmOpcodeView::ANM_OP_JUMP_DEC as i16;
pub const ANM_OP_I_SET: i16 = AnmOpcodeView::ANM_OP_I_SET as i16;
pub const ANM_OP_F_SET: i16 = AnmOpcodeView::ANM_OP_F_SET as i16;
pub const ANM_OP_I_ADD: i16 = AnmOpcodeView::ANM_OP_I_ADD as i16;
pub const ANM_OP_F_ADD: i16 = AnmOpcodeView::ANM_OP_F_ADD as i16;
pub const ANM_OP_I_SUB: i16 = AnmOpcodeView::ANM_OP_I_SUB as i16;
pub const ANM_OP_F_SUB: i16 = AnmOpcodeView::ANM_OP_F_SUB as i16;
pub const ANM_OP_I_MUL: i16 = AnmOpcodeView::ANM_OP_I_MUL as i16;
pub const ANM_OP_F_MUL: i16 = AnmOpcodeView::ANM_OP_F_MUL as i16;
pub const ANM_OP_I_DIV: i16 = AnmOpcodeView::ANM_OP_I_DIV as i16;
pub const ANM_OP_F_DIV: i16 = AnmOpcodeView::ANM_OP_F_DIV as i16;
pub const ANM_OP_I_MOD: i16 = AnmOpcodeView::ANM_OP_I_MOD as i16;
pub const ANM_OP_F_MOD: i16 = AnmOpcodeView::ANM_OP_F_MOD as i16;
pub const ANM_OP_I_SET_ADD: i16 = AnmOpcodeView::ANM_OP_I_SET_ADD as i16;
pub const ANM_OP_F_SET_ADD: i16 = AnmOpcodeView::ANM_OP_F_SET_ADD as i16;
pub const ANM_OP_I_SET_SUB: i16 = AnmOpcodeView::ANM_OP_I_SET_SUB as i16;
pub const ANM_OP_F_SET_SUB: i16 = AnmOpcodeView::ANM_OP_F_SET_SUB as i16;
pub const ANM_OP_I_SET_MUL: i16 = AnmOpcodeView::ANM_OP_I_SET_MUL as i16;
pub const ANM_OP_F_SET_MUL: i16 = AnmOpcodeView::ANM_OP_F_SET_MUL as i16;
pub const ANM_OP_I_SET_DIV: i16 = AnmOpcodeView::ANM_OP_I_SET_DIV as i16;
pub const ANM_OP_F_SET_DIV: i16 = AnmOpcodeView::ANM_OP_F_SET_DIV as i16;
pub const ANM_OP_I_SET_MOD: i16 = AnmOpcodeView::ANM_OP_I_SET_MOD as i16;
pub const ANM_OP_F_SET_MOD: i16 = AnmOpcodeView::ANM_OP_F_SET_MOD as i16;
pub const ANM_OP_I_JUMP_EQ: i16 = AnmOpcodeView::ANM_OP_I_JUMP_EQ as i16;
pub const ANM_OP_F_JUMP_EQ: i16 = AnmOpcodeView::ANM_OP_F_JUMP_EQ as i16;
pub const ANM_OP_I_JUMP_NE: i16 = AnmOpcodeView::ANM_OP_I_JUMP_NE as i16;
pub const ANM_OP_F_JUMP_NE: i16 = AnmOpcodeView::ANM_OP_F_JUMP_NE as i16;
pub const ANM_OP_I_JUMP_LT: i16 = AnmOpcodeView::ANM_OP_I_JUMP_LT as i16;
pub const ANM_OP_F_JUMP_LT: i16 = AnmOpcodeView::ANM_OP_F_JUMP_LT as i16;
pub const ANM_OP_I_JUMP_LE: i16 = AnmOpcodeView::ANM_OP_I_JUMP_LE as i16;
pub const ANM_OP_F_JUMP_LE: i16 = AnmOpcodeView::ANM_OP_F_JUMP_LE as i16;
pub const ANM_OP_I_JUMP_GT: i16 = AnmOpcodeView::ANM_OP_I_JUMP_GT as i16;
pub const ANM_OP_F_JUMP_GT: i16 = AnmOpcodeView::ANM_OP_F_JUMP_GT as i16;
pub const ANM_OP_I_JUMP_GE: i16 = AnmOpcodeView::ANM_OP_I_JUMP_GE as i16;
pub const ANM_OP_F_JUMP_GE: i16 = AnmOpcodeView::ANM_OP_F_JUMP_GE as i16;
pub const ANM_OP_I_SET_RANDOM: i16 = AnmOpcodeView::ANM_OP_I_SET_RANDOM as i16;
pub const ANM_OP_F_SET_RANDOM: i16 = AnmOpcodeView::ANM_OP_F_SET_RANDOM as i16;
pub const ANM_OP_F_SIN: i16 = AnmOpcodeView::ANM_OP_F_SIN as i16;
pub const ANM_OP_F_COS: i16 = AnmOpcodeView::ANM_OP_F_COS as i16;
pub const ANM_OP_F_TAN: i16 = AnmOpcodeView::ANM_OP_F_TAN as i16;
pub const ANM_OP_F_ACOS: i16 = AnmOpcodeView::ANM_OP_F_ACOS as i16;
pub const ANM_OP_F_ATAN: i16 = AnmOpcodeView::ANM_OP_F_ATAN as i16;
pub const ANM_OP_NORMALIZE_ANGLE: i16 = AnmOpcodeView::ANM_OP_NORMALIZE_ANGLE as i16;
pub const ANM_OP_POSITION: i16 = AnmOpcodeView::ANM_OP_POSITION as i16;
pub const ANM_OP_ROTATION: i16 = AnmOpcodeView::ANM_OP_ROTATION as i16;
pub const ANM_OP_SCALE: i16 = AnmOpcodeView::ANM_OP_SCALE as i16;
pub const ANM_OP_ALPHA1: i16 = AnmOpcodeView::ANM_OP_ALPHA1 as i16;
pub const ANM_OP_COLOR1: i16 = AnmOpcodeView::ANM_OP_COLOR1 as i16;
pub const ANM_OP_ANGULAR_VELOCITY: i16 = AnmOpcodeView::ANM_OP_ANGULAR_VELOCITY as i16;
pub const ANM_OP_SCALE_GROWTH: i16 = AnmOpcodeView::ANM_OP_SCALE_GROWTH as i16;
pub const ANM_OP_ALPHA1_TIME_LINEAR: i16 = AnmOpcodeView::ANM_OP_ALPHA1_TIME_LINEAR as i16;
pub const ANM_OP_POSITION_TIME: i16 = AnmOpcodeView::ANM_OP_POSITION_TIME as i16;
pub const ANM_OP_COLOR1_TIME: i16 = AnmOpcodeView::ANM_OP_COLOR1_TIME as i16;
pub const ANM_OP_ALPHA1_TIME: i16 = AnmOpcodeView::ANM_OP_ALPHA1_TIME as i16;
pub const ANM_OP_ROTATION_TIME: i16 = AnmOpcodeView::ANM_OP_ROTATION_TIME as i16;
pub const ANM_OP_SCALE_TIME: i16 = AnmOpcodeView::ANM_OP_SCALE_TIME as i16;
pub const ANM_OP_FLIP_X: i16 = AnmOpcodeView::ANM_OP_FLIP_X as i16;
pub const ANM_OP_FLIP_Y: i16 = AnmOpcodeView::ANM_OP_FLIP_Y as i16;
pub const ANM_OP_STOP: i16 = AnmOpcodeView::ANM_OP_STOP as i16;
pub const ANM_OP_INTERRUPT_LABEL: i16 = AnmOpcodeView::ANM_OP_INTERRUPT_LABEL as i16;
pub const ANM_OP_RENDER_STATE: i16 = AnmOpcodeView::ANM_OP_RENDER_STATE as i16;
pub const ANM_OP_BLEND_MODE: i16 = AnmOpcodeView::ANM_OP_BLEND_MODE as i16;
pub const ANM_OP_RENDER_MODE: i16 = AnmOpcodeView::ANM_OP_RENDER_MODE as i16;
pub const ANM_OP_RENDER_LAYER: i16 = AnmOpcodeView::ANM_OP_RENDER_LAYER as i16;
pub const ANM_OP_STOP_HIDE: i16 = AnmOpcodeView::ANM_OP_STOP_HIDE as i16;
pub const ANM_OP_U_SCROLL: i16 = AnmOpcodeView::ANM_OP_U_SCROLL as i16;
pub const ANM_OP_V_SCROLL: i16 = AnmOpcodeView::ANM_OP_V_SCROLL as i16;
pub const ANM_OP_VISIBLE: i16 = AnmOpcodeView::ANM_OP_VISIBLE as i16;
pub const ANM_OP_Z_WRITE_DISABLE: i16 = AnmOpcodeView::ANM_OP_Z_WRITE_DISABLE as i16;
pub const ANM_OP_FLAG13: i16 = AnmOpcodeView::ANM_OP_FLAG13 as i16;
pub const ANM_OP_WAIT: i16 = AnmOpcodeView::ANM_OP_WAIT as i16;
pub const ANM_OP_COLOR2: i16 = AnmOpcodeView::ANM_OP_COLOR2 as i16;
pub const ANM_OP_ALPHA2: i16 = AnmOpcodeView::ANM_OP_ALPHA2 as i16;
pub const ANM_OP_COLOR2_TIME: i16 = AnmOpcodeView::ANM_OP_COLOR2_TIME as i16;
pub const ANM_OP_ALPHA2_TIME: i16 = AnmOpcodeView::ANM_OP_ALPHA2_TIME as i16;
pub const ANM_OP_USE_SECONDARY_COLOR: i16 = AnmOpcodeView::ANM_OP_USE_SECONDARY_COLOR as i16;
pub const ANM_OP_RETURN: i16 = AnmOpcodeView::ANM_OP_RETURN as i16;
pub const ANM_OP_FLAG27: i16 = AnmOpcodeView::ANM_OP_FLAG27 as i16;
pub const ANM_OP_COMMIT_POSITION: i16 = AnmOpcodeView::ANM_OP_COMMIT_POSITION as i16;
pub const ANM_OP_ALLOC_VERTICES: i16 = AnmOpcodeView::ANM_OP_ALLOC_VERTICES as i16;
pub const ANM_OP_FLAG28: i16 = AnmOpcodeView::ANM_OP_FLAG28 as i16;
pub const ANM_OP_UNIT_SPEED: i16 = AnmOpcodeView::ANM_OP_UNIT_SPEED as i16;
pub const ANM_OP_ALTERNATE_RNG: i16 = AnmOpcodeView::ANM_OP_ALTERNATE_RNG as i16;
pub const ANM_OP_CREATE_CHILD_88: i16 = AnmOpcodeView::ANM_OP_CREATE_CHILD_88 as i16;
pub const ANM_OP_POINT_TEXTURE_FILTER: i16 =
    AnmOpcodeView::ANM_OP_POINT_TEXTURE_FILTER as i16;
pub const ANM_OP_CREATE_CHILD_90: i16 = AnmOpcodeView::ANM_OP_CREATE_CHILD_90 as i16;
pub const ANM_OP_CREATE_CHILD_91: i16 = AnmOpcodeView::ANM_OP_CREATE_CHILD_91 as i16;
pub const ANM_OP_CREATE_CHILD_92: i16 = AnmOpcodeView::ANM_OP_CREATE_CHILD_92 as i16;

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum AnmInterpolationModeView {
    ANM_INTERPOLATION_LINEAR = 0,
    ANM_INTERPOLATION_EASE_IN = 1,
    ANM_INTERPOLATION_EASE_IN_CUBIC = 2,
    ANM_INTERPOLATION_EASE_IN_QUARTIC = 3,
    ANM_INTERPOLATION_EASE_OUT = 4,
    ANM_INTERPOLATION_EASE_OUT_CUBIC = 5,
    ANM_INTERPOLATION_EASE_OUT_QUARTIC = 6,
    ANM_INTERPOLATION_ADD = 7,
    ANM_INTERPOLATION_HERMITE = 8,
    ANM_INTERPOLATION_EASE_IN_OUT = 9,
    ANM_INTERPOLATION_EASE_IN_OUT_CUBIC = 10,
    ANM_INTERPOLATION_EASE_IN_OUT_QUARTIC = 11,
    ANM_INTERPOLATION_EASE_OUT_IN = 12,
    ANM_INTERPOLATION_EASE_OUT_IN_CUBIC = 13,
    ANM_INTERPOLATION_EASE_OUT_IN_QUARTIC = 14,
    ANM_INTERPOLATION_CONSTANT_ZERO = 15,
    ANM_INTERPOLATION_CONSTANT_ONE = 16,
    ANM_INTERPOLATION_ACCELERATE = 17,
}

pub const ANM_INTERPOLATION_LINEAR: i32 =
    AnmInterpolationModeView::ANM_INTERPOLATION_LINEAR as i32;
pub const ANM_INTERPOLATION_EASE_IN: i32 =
    AnmInterpolationModeView::ANM_INTERPOLATION_EASE_IN as i32;
pub const ANM_INTERPOLATION_EASE_IN_CUBIC: i32 =
    AnmInterpolationModeView::ANM_INTERPOLATION_EASE_IN_CUBIC as i32;
pub const ANM_INTERPOLATION_EASE_IN_QUARTIC: i32 =
    AnmInterpolationModeView::ANM_INTERPOLATION_EASE_IN_QUARTIC as i32;
pub const ANM_INTERPOLATION_EASE_OUT: i32 =
    AnmInterpolationModeView::ANM_INTERPOLATION_EASE_OUT as i32;
pub const ANM_INTERPOLATION_EASE_OUT_CUBIC: i32 =
    AnmInterpolationModeView::ANM_INTERPOLATION_EASE_OUT_CUBIC as i32;
pub const ANM_INTERPOLATION_EASE_OUT_QUARTIC: i32 =
    AnmInterpolationModeView::ANM_INTERPOLATION_EASE_OUT_QUARTIC as i32;
pub const ANM_INTERPOLATION_ADD: i32 =
    AnmInterpolationModeView::ANM_INTERPOLATION_ADD as i32;
pub const ANM_INTERPOLATION_HERMITE: i32 =
    AnmInterpolationModeView::ANM_INTERPOLATION_HERMITE as i32;
pub const ANM_INTERPOLATION_EASE_IN_OUT: i32 =
    AnmInterpolationModeView::ANM_INTERPOLATION_EASE_IN_OUT as i32;
pub const ANM_INTERPOLATION_EASE_IN_OUT_CUBIC: i32 =
    AnmInterpolationModeView::ANM_INTERPOLATION_EASE_IN_OUT_CUBIC as i32;
pub const ANM_INTERPOLATION_EASE_IN_OUT_QUARTIC: i32 =
    AnmInterpolationModeView::ANM_INTERPOLATION_EASE_IN_OUT_QUARTIC as i32;
pub const ANM_INTERPOLATION_EASE_OUT_IN: i32 =
    AnmInterpolationModeView::ANM_INTERPOLATION_EASE_OUT_IN as i32;
pub const ANM_INTERPOLATION_EASE_OUT_IN_CUBIC: i32 =
    AnmInterpolationModeView::ANM_INTERPOLATION_EASE_OUT_IN_CUBIC as i32;
pub const ANM_INTERPOLATION_EASE_OUT_IN_QUARTIC: i32 =
    AnmInterpolationModeView::ANM_INTERPOLATION_EASE_OUT_IN_QUARTIC as i32;
pub const ANM_INTERPOLATION_CONSTANT_ZERO: i32 =
    AnmInterpolationModeView::ANM_INTERPOLATION_CONSTANT_ZERO as i32;
pub const ANM_INTERPOLATION_CONSTANT_ONE: i32 =
    AnmInterpolationModeView::ANM_INTERPOLATION_CONSTANT_ONE as i32;
pub const ANM_INTERPOLATION_ACCELERATE: i32 =
    AnmInterpolationModeView::ANM_INTERPOLATION_ACCELERATE as i32;

// ---------------------------------------------------------------------------
// AnmVariableView (AnmManager.cpp enum) and small math helpers
// ---------------------------------------------------------------------------

pub const ANM_VAR_I0: i32 = 10000;
pub const ANM_VAR_I1: i32 = 10001;
pub const ANM_VAR_I2: i32 = 10002;
pub const ANM_VAR_I3: i32 = 10003;
pub const ANM_VAR_F0: i32 = 10004;
pub const ANM_VAR_F1: i32 = 10005;
pub const ANM_VAR_F2: i32 = 10006;
pub const ANM_VAR_F3: i32 = 10007;
pub const ANM_VAR_IC0: i32 = 10008;
pub const ANM_VAR_IC1: i32 = 10009;
pub const ANM_VAR_RANDOM_ANGLE: i32 = 10010;
pub const ANM_VAR_RANDOM: i32 = 10011;
pub const ANM_VAR_RANDOM_SIGNED: i32 = 10012;
pub const ANM_VAR_POSITION_X: i32 = 10013;
pub const ANM_VAR_POSITION_Y: i32 = 10014;
pub const ANM_VAR_POSITION_Z: i32 = 10015;
pub const ANM_VAR_GLOBAL_491D7C_X: i32 = 10016;
pub const ANM_VAR_GLOBAL_491D7C_Y: i32 = 10017;
pub const ANM_VAR_GLOBAL_491D7C_Z: i32 = 10018;
pub const ANM_VAR_GLOBAL_491DA0_X: i32 = 10019;
pub const ANM_VAR_GLOBAL_491DA0_Y: i32 = 10020;
pub const ANM_VAR_GLOBAL_491DA0_Z: i32 = 10021;

// AnmManager.cpp: AnmRandomU32InRange
// The upper 16 bits come from the FIRST GetRandomU16 call, the lower bits
// from the second one.
pub fn AnmRandomU32InRange(rng: &mut RngView, range: u32) -> u32 {
    if range == 0 {
        return 0;
    }

    let upper = rng.GetRandomU16();
    let lower = rng.GetRandomU16();

    (((upper as u32) << 16) | (lower as u32)) % range
}

// AnmManager.cpp: AddNormalizeAngle
// Adds an angular delta and bounds the result to the signed-pi interval.
// The 32-iteration cap is part of the target body and is preserved.
pub fn AddNormalizeAngle(angle: f32, delta: f32) -> f32 {
    let mut angle = angle;
    let mut i: i32 = 0;

    angle += delta;
    while angle > 3.1415927f32 {
        angle -= 6.2831855f32;
        if i > 32 {
            break;
        }
        i += 1;
    }
    while angle < -3.1415927f32 {
        angle += 6.2831855f32;
        if i > 32 {
            break;
        }
        i += 1;
    }
    angle
}

// AnmManager.cpp: CalculateAnmInterpolation
// Normalized interpolation progress. Modes ADD(7), HERMITE(8) and
// ACCELERATE(17) are handled by the evaluators and fall into the default.
pub fn CalculateAnmInterpolation(mode: i32, current: f32, duration: f32) -> f32 {
    let mut value = current / duration;

    match mode {
        ANM_INTERPOLATION_EASE_IN => value * value,
        ANM_INTERPOLATION_EASE_OUT => 1.0f32 - (1.0f32 - value) * (1.0f32 - value),
        ANM_INTERPOLATION_EASE_IN_CUBIC => value * value * value,
        ANM_INTERPOLATION_EASE_OUT_CUBIC => {
            1.0f32 - (1.0f32 - value) * (1.0f32 - value) * (1.0f32 - value)
        }
        ANM_INTERPOLATION_EASE_IN_QUARTIC => value * value * value * value,
        ANM_INTERPOLATION_EASE_OUT_QUARTIC => {
            1.0f32
                - (1.0f32 - value)
                    * (1.0f32 - value)
                    * (1.0f32 - value)
                    * (1.0f32 - value)
        }
        ANM_INTERPOLATION_EASE_IN_OUT => {
            value += value;
            if value < 1.0f32 {
                value * value * 0.5f32
            } else {
                (2.0f32 - (2.0f32 - value) * (2.0f32 - value)) * 0.5f32
            }
        }
        ANM_INTERPOLATION_EASE_OUT_IN => {
            value += value;
            if value < 1.0f32 {
                0.5f32 - (1.0f32 - value) * (1.0f32 - value) * 0.5f32
            } else {
                value -= 1.0f32;
                value * value * 0.5f32 + 0.5f32
            }
        }
        ANM_INTERPOLATION_EASE_IN_OUT_CUBIC => {
            value += value;
            if value < 1.0f32 {
                value * value * value * 0.5f32
            } else {
                (2.0f32
                    - (2.0f32 - value) * (2.0f32 - value) * (2.0f32 - value))
                    * 0.5f32
            }
        }
        ANM_INTERPOLATION_EASE_OUT_IN_CUBIC => {
            value += value;
            if value < 1.0f32 {
                0.5f32
                    - (1.0f32 - value) * (1.0f32 - value) * (1.0f32 - value) * 0.5f32
            } else {
                (value - 1.0f32)
                    * (value - 1.0f32)
                    * (value - 1.0f32)
                    * 0.5f32
                    + 0.5f32
            }
        }
        ANM_INTERPOLATION_EASE_IN_OUT_QUARTIC => {
            value += value;
            if value < 1.0f32 {
                value * value * value * value * 0.5f32
            } else {
                (2.0f32
                    - (2.0f32 - value)
                        * (2.0f32 - value)
                        * (2.0f32 - value)
                        * (2.0f32 - value))
                    * 0.5f32
            }
        }
        ANM_INTERPOLATION_EASE_OUT_IN_QUARTIC => {
            value += value;
            if value < 1.0f32 {
                0.5f32
                    - (1.0f32 - value)
                        * (1.0f32 - value)
                        * (1.0f32 - value)
                        * (1.0f32 - value)
                        * 0.5f32
            } else {
                (value - 1.0f32)
                    * (value - 1.0f32)
                    * (value - 1.0f32)
                    * (value - 1.0f32)
                    * 0.5f32
                    + 0.5f32
            }
        }
        ANM_INTERPOLATION_CONSTANT_ZERO => 0.0f32,
        ANM_INTERPOLATION_CONSTANT_ONE => 1.0f32,
        _ => value,
    }
}

// ---------------------------------------------------------------------------
// Wire layouts of ANM instruction payloads
// ---------------------------------------------------------------------------

#[repr(C)]
pub struct AnmVariableArgumentMaskView {
    pub bits: u16,
}

impl AnmVariableArgumentMaskView {
    pub fn SelectsVariable(&self, argumentNumber: u32) -> bool {
        if argumentNumber >= 32 {
            return false;
        }
        ((self.bits as u32) & (1u32 << argumentNumber)) != 0
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AnmJumpOperandsView {
    pub scriptByteOffset: i32,
    pub targetTime: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AnmDecrementJumpOperandsView {
    pub counterOperand: i32,
    pub scriptByteOffset: i32,
    pub targetTime: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AnmConditionalJumpOperandsView {
    pub compareLhs: i32,
    pub compareRhs: i32,
    pub scriptByteOffset: i32,
    pub targetTime: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AnmRenderStateOperandPairView {
    pub stateA: u16,
    pub stateB: u16,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AnmTimedInterpolationOperandsView {
    pub durationOperand: i32,
    pub interpolationMode: u8,
    pub unknown005: [u8; 3],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AnmInterruptLabelOperandsView {
    pub labelId: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AnmByteStateOperandView {
    pub value: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AnmDwordStateOperandView {
    pub value: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AnmTimedVectorModeOperandsView {
    pub durationOperand: i32,
    pub interpolationMode: i32,
}

#[repr(C)]
pub union AnmOperandScalarWordView {
    pub integer: i32,
    pub real: f32,
    pub rawBits: u32,
}

impl Copy for AnmOperandScalarWordView {}
impl Clone for AnmOperandScalarWordView {
    fn clone(&self) -> Self {
        *self
    }
}

impl AnmOperandScalarWordView {
    pub const ZERO: Self = Self { rawBits: 0 };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AnmTimedVector3TargetOperandsView {
    pub durationOperand: i32,
    pub interpolationMode: i32,
    pub target: [AnmOperandScalarWordView; 3],
}

// Anonymous union from AnmRawInstructionView: one 40-byte operand payload.
#[repr(C)]
pub union AnmRawInstructionArgsView {
    pub intArgs: [i32; 10],
    pub floatArgs: [f32; 10],
    pub scalarArgs: [AnmOperandScalarWordView; 10],
    pub shortArgs: [u16; 20],
    pub byteArgs: [u8; 40],
    pub jump: AnmJumpOperandsView,
    pub decrementJump: AnmDecrementJumpOperandsView,
    pub conditionalJump: AnmConditionalJumpOperandsView,
    pub interruptLabel: AnmInterruptLabelOperandsView,
    pub byteState: AnmByteStateOperandView,
    pub dwordState: AnmDwordStateOperandView,
    pub timedVectorMode: AnmTimedVectorModeOperandsView,
    pub timedVectorTarget: AnmTimedVector3TargetOperandsView,
    pub renderStateWords: AnmRenderStateOperandPairView,
    pub timedInterpolation: AnmTimedInterpolationOperandsView,
}

impl Copy for AnmRawInstructionArgsView {}
impl Clone for AnmRawInstructionArgsView {
    fn clone(&self) -> Self {
        *self
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AnmRawInstructionView {
    pub opcode: i16,
    pub size: u16,
    pub time: i16,
    pub variableMask: u16,
    pub args: AnmRawInstructionArgsView,
}

impl AnmRawInstructionView {
    pub fn variableArgs(&self) -> AnmVariableArgumentMaskView {
        AnmVariableArgumentMaskView {
            bits: self.variableMask,
        }
    }

    pub fn set_variableArgs(&mut self, value: AnmVariableArgumentMaskView) {
        self.variableMask = value.bits;
    }

    // The ANM instruction stream uses byte sizes, not sizeof(record).
    pub fn Next(&mut self) -> *mut AnmRawInstructionView {
        let size = self.size as usize;
        let bytePtr = self as *mut AnmRawInstructionView as *mut u8;
        bytePtr.wrapping_add(size) as *mut AnmRawInstructionView
    }

    pub fn AtByteOffset(&mut self, offset: i32) -> *mut AnmRawInstructionView {
        let bytePtr = self as *mut AnmRawInstructionView as *mut u8;
        bytePtr.wrapping_offset(offset as isize) as *mut AnmRawInstructionView
    }
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AnmInt3View {
    pub x: i32,
    pub y: i32,
    pub z: i32,
}

impl AnmInt3View {
    pub const fn new() -> Self {
        Self { x: 0, y: 0, z: 0 }
    }

    // AnmInt3View(int x, int z, int y) { this->x = x; this->y = y; this->z = z; }
    pub const fn from_xzy(x: i32, z: i32, y: i32) -> Self {
        Self { x, y, z }
    }

    pub fn Scale(&self, scale: f32) -> Self {
        let scaledX = (self.x as f32 * scale) as i32;
        let scaledY = (self.y as f32 * scale) as i32;
        let scaledZ = (self.z as f32 * scale) as i32;
        // AnmInt3View(scaledX, scaledZ, scaledY)
        Self::from_xzy(scaledX, scaledZ, scaledY)
    }
}

impl Add for AnmInt3View {
    type Output = Self;
    fn add(self, other: Self) -> Self {
        Self {
            x: self.x.wrapping_add(other.x),
            y: self.y.wrapping_add(other.y),
            z: self.z.wrapping_add(other.z),
        }
    }
}

impl Sub for AnmInt3View {
    type Output = Self;
    fn sub(self, other: Self) -> Self {
        Self {
            x: self.x.wrapping_sub(other.x),
            y: self.y.wrapping_sub(other.y),
            z: self.z.wrapping_sub(other.z),
        }
    }
}

// ---------------------------------------------------------------------------
// VM timer and interpolation views
// ---------------------------------------------------------------------------

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AnmVmTimerView {
    pub previous: i32,
    pub current: i32,
    pub subframe: f32,
    pub scale: *mut f32,
    pub flags: u32,
}

impl AnmVmTimerView {
    // C++: AnmVmTimerView() { flags &= ~1u; }
    // Fields are otherwise uninitialized in C++; we zero them.
    pub const fn new() -> Self {
        Self {
            previous: 0,
            current: 0,
            subframe: 0.0,
            scale: null_mut(),
            flags: 0,
        }
    }

    // AnmManager.cpp: AnmVmTimerView::Initialize
    pub fn Initialize(&mut self) {
        self.current = 0;
        self.previous = -999999;
        self.subframe = 0.0f32;
    }

    // AnmManager.cpp: AnmVmTimerView::Add
    pub fn Add(&mut self, value: f32) {
        self.previous = self.current;
        if self.scale.is_null() {
            return;
        }
        let scale = unsafe { *self.scale };
        if scale > 0.99f32 && scale < 1.01f32 {
            self.subframe += value;
        } else {
            self.subframe += value * scale;
        }
        self.current = self.subframe as i32;
    }

    pub fn Decrement(&mut self, value: i32) {
        self.Add(value.wrapping_neg() as f32);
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
            self.scale = unsafe { core::ptr::addr_of_mut!(g_AnmGameSpeed) };
            self.flags |= 1u32;
        }

        self.current = value;
        self.subframe = value as f32;
        self.previous = value.wrapping_sub(1);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AnmVmFloat3InterpolationView {
    pub initial: AnmFloat3View,
    pub r#final: AnmFloat3View,
    pub initialTangent: AnmFloat3View,
    pub finalTangent: AnmFloat3View,
    pub timer: AnmVmTimerView,
    pub duration: i32,
    pub mode: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AnmVmColorInterpolationView {
    pub initial: AnmInt3View,
    pub r#final: AnmInt3View,
    pub initialTangent: AnmInt3View,
    pub finalTangent: AnmInt3View,
    pub timer: AnmVmTimerView,
    pub duration: i32,
    pub mode: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AnmVmAlphaInterpolationView {
    pub initial: i32,
    pub r#final: i32,
    pub initialTangent: i32,
    pub finalTangent: i32,
    pub timer: AnmVmTimerView,
    pub duration: i32,
    pub mode: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AnmVmFloat2InterpolationView {
    pub initial: AnmFloat2View,
    pub r#final: AnmFloat2View,
    pub initialTangent: AnmFloat2View,
    pub finalTangent: AnmFloat2View,
    pub timer: AnmVmTimerView,
    pub duration: i32,
    pub mode: i32,
}

impl AnmVmFloat3InterpolationView {
    // AnmManager.cpp: AnmVmFloat3InterpolationView::ResetTimer
    pub fn ResetTimer(&mut self) {
        self.timer.SetCurrent(0);
    }

    // AnmManager.cpp: AnmVmFloat3InterpolationView::Evaluate
    pub fn Evaluate(&mut self, output: *mut AnmFloat3View) -> *mut AnmFloat3View {
        unsafe {
            if self.duration > 0 {
                self.timer.Tick();
                if self.timer.current >= self.duration {
                    self.timer.SetCurrent(self.duration);
                    self.duration = 0;
                    if self.mode != ANM_INTERPOLATION_ADD {
                        *output = self.r#final;
                        return output;
                    }
                    *output = self.initial;
                    return output;
                }
            }

            if self.mode == ANM_INTERPOLATION_ADD {
                let initialValue = self.initial;
                self.initial = initialValue + self.r#final;
                *output = self.initial;
                return output;
            }

            if self.mode == ANM_INTERPOLATION_ACCELERATE {
                let initialValue = self.initial;
                self.initial = initialValue + self.finalTangent;
                self.finalTangent = self.finalTangent + self.r#final;
                *output = self.initial;
                return output;
            }

            if self.mode == ANM_INTERPOLATION_HERMITE {
                let value = self.timer.subframe / self.duration as f32;
                let twiceValue = value + value;
                let minusOne = value - 1.0f32;
                let initialWeight = (1.0f32 + twiceValue) * minusOne * minusOne;
                let finalWeight = (3.0f32 - twiceValue) * value * value;
                let initialTangentWeight = (1.0f32 - value) * (1.0f32 - value) * value;
                let finalTangentWeight = minusOne * value * value;

                *output = self.initial * initialWeight
                    + self.r#final * finalWeight
                    + self.initialTangent * initialTangentWeight
                    + self.finalTangent * finalTangentWeight;
                return output;
            }

            let value = CalculateAnmInterpolation(
                self.mode,
                self.timer.subframe,
                self.duration as f32,
            );
            *output = (self.r#final - self.initial) * value + self.initial;
            output
        }
    }
}

impl AnmVmColorInterpolationView {
    // AnmManager.cpp: AnmVmColorInterpolationView::Evaluate
    // Integer-triplet counterpart used by the two RGB slots. Hermite mode
    // truncates each weighted triplet before summing it (via Mul<f32>).
    pub fn Evaluate(&mut self) -> AnmInt3View {
        if self.duration > 0 {
            self.timer.Tick();
            if self.timer.current >= self.duration {
                self.timer.SetCurrent(self.duration);
                self.duration = 0;
                if self.mode != ANM_INTERPOLATION_ADD {
                    return self.r#final;
                }
                return self.initial;
            }
        }

        if self.mode == ANM_INTERPOLATION_ADD {
            let initialValue = self.initial;
            self.initial = initialValue + self.r#final;
            return self.initial;
        }

        if self.mode == ANM_INTERPOLATION_ACCELERATE {
            let initialValue = self.initial;
            self.initial = initialValue + self.finalTangent;
            self.finalTangent = self.finalTangent + self.r#final;
            return self.initial;
        }

        if self.mode == ANM_INTERPOLATION_HERMITE {
            let value = self.timer.subframe / self.duration as f32;
            let twiceValue = value + value;
            let initialWeight = (1.0f32 + twiceValue) * (value - 1.0f32) * (value - 1.0f32);
            let finalWeight = (3.0f32 - twiceValue) * value * value;
            let initialTangentWeight = (1.0f32 - value) * (1.0f32 - value) * value;
            let finalTangentWeight = (value - 1.0f32) * value * value;

            let result = self.initial * initialWeight
                + self.r#final * finalWeight
                + self.initialTangent * initialTangentWeight
                + self.finalTangent * finalTangentWeight;
            return result;
        }

        let value = CalculateAnmInterpolation(
            self.mode,
            self.timer.subframe,
            self.duration as f32,
        );
        (self.r#final - self.initial).Scale(value) + self.initial
    }
}

impl AnmVmAlphaInterpolationView {
    // AnmManager.cpp: AnmVmAlphaInterpolationView::Evaluate
    // Evaluates either primary or secondary alpha through the scalar slot.
    pub fn Evaluate(&mut self) -> i32 {
        if self.duration > 0 {
            self.timer.Tick();
            if self.timer.current >= self.duration {
                self.timer.SetCurrent(self.duration);
                self.duration = 0;
                return if self.mode == ANM_INTERPOLATION_ADD {
                    self.initial
                } else {
                    self.r#final
                };
            }
        }

        if self.mode == ANM_INTERPOLATION_ADD {
            self.initial = self.initial.wrapping_add(self.r#final);
            return self.initial;
        }

        if self.mode == ANM_INTERPOLATION_ACCELERATE {
            self.initial = self.initial.wrapping_add(self.initialTangent);
            self.finalTangent = self.finalTangent.wrapping_add(self.r#final);
            return self.initial;
        }

        if self.mode == ANM_INTERPOLATION_HERMITE {
            let value = self.timer.subframe / self.duration as f32;
            let twiceValue = value + value;
            let minusOne = value - 1.0f32;
            let initialWeight = (1.0f32 + twiceValue) * minusOne * minusOne;
            let finalWeight = (3.0f32 - twiceValue) * value * value;
            let initialTangentWeight = (1.0f32 - value) * (1.0f32 - value) * value;
            let finalTangentWeight = minusOne * value * value;
            let mut result = finalWeight * self.r#final as f32;
            result += finalTangentWeight * self.finalTangent as f32;
            result += initialTangentWeight * self.initialTangent as f32;
            result += initialWeight * self.initial as f32;
            return result as i32;
        }

        let initialValue = self.initial;
        let value = CalculateAnmInterpolation(
            self.mode,
            self.timer.subframe,
            self.duration as f32,
        );
        ((self.r#final.wrapping_sub(initialValue) as f32) * value + initialValue as f32) as i32
    }
}

impl AnmVmFloat2InterpolationView {
    // AnmManager.cpp: AnmVmFloat2InterpolationView::Evaluate
    // Evaluates the 0x3c-byte scale slot.
    pub fn Evaluate(&mut self, output: *mut AnmFloat2View) -> *mut AnmFloat2View {
        unsafe {
            if self.duration > 0 {
                self.timer.Tick();
                if self.timer.current >= self.duration {
                    self.timer.SetCurrent(self.duration);
                    self.duration = 0;
                    if self.mode != ANM_INTERPOLATION_ADD {
                        *output = self.r#final;
                        return output;
                    }
                    *output = self.initial;
                    return output;
                }
            }

            if self.mode == ANM_INTERPOLATION_ADD {
                let initialValue = self.initial;
                self.initial = initialValue + self.r#final;
                *output = self.initial;
                return output;
            }

            if self.mode == ANM_INTERPOLATION_ACCELERATE {
                let initialValue = self.initial;
                self.initial = initialValue + self.finalTangent;
                self.finalTangent = self.finalTangent + self.r#final;
                *output = self.initial;
                return output;
            }

            if self.mode == ANM_INTERPOLATION_HERMITE {
                let value = self.timer.subframe / self.duration as f32;
                let twiceValue = value + value;
                let minusOne = value - 1.0f32;
                let initialWeight = (1.0f32 + twiceValue) * minusOne * minusOne;
                let finalWeight = (3.0f32 - twiceValue) * value * value;
                let initialTangentWeight = (1.0f32 - value) * (1.0f32 - value) * value;
                let finalTangentWeight = minusOne * value * value;
                *output = self.initial * initialWeight
                    + self.r#final * finalWeight
                    + self.initialTangent * initialTangentWeight
                    + self.finalTangent * finalTangentWeight;
                return output;
            }

            let value = CalculateAnmInterpolation(
                self.mode,
                self.timer.subframe,
                self.duration as f32,
            );
            *output = (self.r#final - self.initial) * value + self.initial;
            output
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AnmMatrixView {
    pub values: [f32; 16],
}

impl AnmMatrixView {
    pub const fn new() -> Self {
        Self { values: [0.0; 16] }
    }

    // AnmManager.cpp: AnmMatrixView::SetIdentity
    pub fn SetIdentity(&mut self) {
        self.values[1] = 0.0f32;
        self.values[2] = 0.0f32;
        self.values[3] = 0.0f32;
        self.values[4] = 0.0f32;
        self.values[6] = 0.0f32;
        self.values[7] = 0.0f32;
        self.values[8] = 0.0f32;
        self.values[9] = 0.0f32;
        self.values[11] = 0.0f32;
        self.values[12] = 0.0f32;
        self.values[13] = 0.0f32;
        self.values[14] = 0.0f32;
        self.values[0] = 1.0f32;
        self.values[5] = 1.0f32;
        self.values[10] = 1.0f32;
        self.values[15] = 1.0f32;
    }
}

// ---------------------------------------------------------------------------
// VM instance and list nodes
// ---------------------------------------------------------------------------

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AnmVmLayerNodeView {
    pub owner: *mut c_void,
    pub next: *mut AnmVmLayerNodeView,
    pub previous: *mut AnmVmLayerNodeView,
}

impl AnmVmLayerNodeView {
    // AnmManager.cpp: AnmVmLayerNodeView::InsertAfter
    pub fn InsertAfter(&mut self, node: *mut AnmVmLayerNodeView) {
        unsafe {
            if !self.next.is_null() {
                (*node).next = self.next;
                (*self.next).previous = node;
            }
            self.next = node;
            (*node).previous = self as *mut AnmVmLayerNodeView;
        }
    }
}

pub type AnmVmCallback = Option<unsafe extern "system" fn(vm: *mut AnmVmView) -> i32>;

#[repr(C)]
pub struct AnmVmView {
    pub id: i32,
    pub managerNode: AnmVmLayerNodeView,
    pub layerNode: AnmVmLayerNodeView,
    pub nextInDrawLayer: *mut AnmVmView,
    pub renderLayer: u32,
    pub rotation: AnmFloat3View,
    pub angularVelocity: AnmFloat3View,
    pub scaleX: f32,
    pub scaleY: f32,
    pub scaleGrowth: AnmFloat2View,
    pub spriteWidth: f32,
    pub spriteHeight: f32,
    pub uvScrollX: f32,
    pub uvScrollY: f32,
    pub scriptTimer: AnmVmTimerView,
    pub positionInterpolation: AnmVmFloat3InterpolationView,
    pub primaryColorInterpolation: AnmVmColorInterpolationView,
    pub primaryAlphaInterpolation: AnmVmAlphaInterpolationView,
    pub rotationInterpolation: AnmVmFloat3InterpolationView,
    pub scaleInterpolation: AnmVmFloat2InterpolationView,
    pub secondaryColorInterpolation: AnmVmColorInterpolationView,
    pub secondaryAlphaInterpolation: AnmVmAlphaInterpolationView,
    pub uvScrollVelocityX: f32,
    pub uvScrollVelocityY: f32,
    pub matrix23C: AnmMatrixView,
    pub matrix27C: AnmMatrixView,
    pub textureMatrix2BC: AnmMatrixView,
    pub primaryColor: AnmColorView,
    pub secondaryColor: AnmColorView,
    pub pendingInterrupt: i16,
    pub unknown306: i16,
    pub anmFile: *mut AnmLoadedView,
    // C++ anonymous union: intVar0 / generatedVertexCount.
    pub intVar0: i32,
    pub intVar1: i32,
    pub intVar2: i32,
    pub intVar3: i32,
    pub floatVar0: f32,
    pub floatVar1: f32,
    pub floatVar2: f32,
    pub floatVar3: f32,
    pub counterVar0: i32,
    pub counterVar1: i32,
    pub position: AnmFloat3View,
    pub positionOffset: AnmFloat3View,
    pub alternatePosition: AnmFloat3View,
    pub generatedVertices: *mut c_void,
    // C++ anonymous union: flags35C / flagsLow16+flagsHigh16 / bitfields.
    // Bitfield names are preserved as accessor methods below.
    pub flags35C: u32,
    pub textFlags360: u32,
    pub unknown364: [u8; 0x004],
    pub interruptReturnTimer: AnmVmTimerView,
    pub interruptReturnInstruction: *mut AnmRawInstructionView,
    pub timeOfLastSpriteSet: i32,
    pub activeSpriteIndex: i16,
    pub anmFileIndex: i16,
    pub baseSpriteIndex: i16,
    pub scriptIndex: i16,
    pub beginningOfScript: *mut AnmRawInstructionView,
    pub currentInstruction: *mut AnmRawInstructionView,
    pub loadedSprite: *mut AnmSpriteView,
    pub positionCallback: AnmVmCallback,
    pub drawCallback: AnmVmCallback,
    pub glyphWidth: u8,
    pub glyphHeight: u8,
    pub unknown3A2: [u8; 0x00a],
}

impl AnmVmView {
    // Inline from AnmVmInitialize.inl.
    pub fn Initialize(&mut self) {
        let savedPosition = self.positionOffset;
        let savedLayer = self.renderLayer;
        let vm = self as *mut AnmVmView;
        unsafe {
            ptr::write_bytes(vm, 0, 1);

            (*vm).renderLayer = savedLayer;
            (*vm).positionOffset = savedPosition;

            (*vm).primaryColor = AnmColorView::from_value(0xffff_ffff);
            (*vm).scaleX = 1.0f32;
            (*vm).scaleY = 1.0f32;
            (*vm).matrix23C.SetIdentity();
            (*vm).set_flagsLow16(7);
            (*vm).scriptTimer.Initialize();

            (*vm).positionInterpolation.duration = 0;
            (*vm).primaryColorInterpolation.duration = 0;
            (*vm).primaryAlphaInterpolation.duration = 0;
            (*vm).rotationInterpolation.duration = 0;
            (*vm).scaleInterpolation.duration = 0;
            (*vm).secondaryColorInterpolation.duration = 0;
            (*vm).secondaryAlphaInterpolation.duration = 0;

            let managerNode = &mut (*vm).managerNode as *mut AnmVmLayerNodeView;
            (*managerNode).owner = vm as *mut c_void;
            (*managerNode).next = null_mut();
            (*managerNode).previous = null_mut();
            let layerNode = &mut (*vm).layerNode as *mut AnmVmLayerNodeView;
            (*layerNode).owner = vm as *mut c_void;
            (*layerNode).next = null_mut();
            (*layerNode).previous = null_mut();
        }
    }

    // Script-loader accessors preserve the original Entity view's lvalue
    // aliases at the target's independently observed byte offsets.

    pub fn AnimationFlags(&mut self) -> &mut u32 {
        unsafe {
            let base = self as *mut AnmVmView as *mut u8;
            &mut *(base.add(0x35c) as *mut u32)
        }
    }

    pub fn ScriptResourceId(&mut self) -> &mut u16 {
        unsafe {
            let base = self as *mut AnmVmView as *mut u8;
            &mut *(base.add(0x386) as *mut u16)
        }
    }

    pub fn ScriptIndex(&mut self) -> &mut i16 {
        unsafe {
            let base = self as *mut AnmVmView as *mut u8;
            &mut *(base.add(0x38a) as *mut i16)
        }
    }

    pub fn ScriptResource(&mut self) -> &mut *mut c_void {
        unsafe {
            let base = self as *mut AnmVmView as *mut u8;
            &mut *(base.add(0x308) as *mut *mut c_void)
        }
    }

    pub fn ScriptBase(&mut self) -> &mut *mut c_void {
        unsafe {
            let base = self as *mut AnmVmView as *mut u8;
            &mut *(base.add(0x38c) as *mut *mut c_void)
        }
    }

    pub fn ScriptCursor(&mut self) -> &mut *mut c_void {
        unsafe {
            let base = self as *mut AnmVmView as *mut u8;
            &mut *(base.add(0x390) as *mut *mut c_void)
        }
    }

    // --- flags35C bitfield accessors (Rust has no stable C bitfields) ---

    pub fn flagsLow16(&self) -> u16 {
        self.flags35C as u16
    }

    pub fn set_flagsLow16(&mut self, value: u16) {
        self.flags35C = (self.flags35C & 0xffff_0000) | value as u32;
    }

    pub fn flagsHigh16(&self) -> u16 {
        (self.flags35C >> 16) as u16
    }

    pub fn set_flagsHigh16(&mut self, value: u16) {
        self.flags35C = (self.flags35C & 0x0000_ffff) | ((value as u32) << 16);
    }

    pub fn visible(&self) -> u32 {
        self.flags35C & 1
    }
    pub fn set_visible(&mut self, value: u32) {
        self.flags35C = (self.flags35C & !1) | (value & 1);
    }

    pub fn drawEnabled(&self) -> u32 {
        (self.flags35C >> 1) & 1
    }
    pub fn set_drawEnabled(&mut self, value: u32) {
        self.flags35C = (self.flags35C & !(1 << 1)) | ((value & 1) << 1);
    }

    pub fn updateRotation(&self) -> u32 {
        (self.flags35C >> 2) & 1
    }
    pub fn set_updateRotation(&mut self, value: u32) {
        self.flags35C = (self.flags35C & !(1 << 2)) | ((value & 1) << 2);
    }

    pub fn updateScale(&self) -> u32 {
        (self.flags35C >> 3) & 1
    }
    pub fn set_updateScale(&mut self, value: u32) {
        self.flags35C = (self.flags35C & !(1 << 3)) | ((value & 1) << 3);
    }

    pub fn blendMode(&self) -> u32 {
        (self.flags35C >> 4) & 0x3
    }
    pub fn set_blendMode(&mut self, value: u32) {
        self.flags35C = (self.flags35C & !(0x3 << 4)) | ((value & 0x3) << 4);
    }

    pub fn unknownFlags06(&self) -> u32 {
        (self.flags35C >> 6) & 0x3
    }
    pub fn set_unknownFlags06(&mut self, value: u32) {
        self.flags35C = (self.flags35C & !(0x3 << 6)) | ((value & 0x3) << 6);
    }

    pub fn useAlternatePosition(&self) -> u32 {
        (self.flags35C >> 8) & 1
    }
    pub fn set_useAlternatePosition(&mut self, value: u32) {
        self.flags35C = (self.flags35C & !(1 << 8)) | ((value & 1) << 8);
    }

    pub fn flipX(&self) -> u32 {
        (self.flags35C >> 9) & 1
    }
    pub fn set_flipX(&mut self, value: u32) {
        self.flags35C = (self.flags35C & !(1 << 9)) | ((value & 1) << 9);
    }

    pub fn flipY(&self) -> u32 {
        (self.flags35C >> 10) & 1
    }
    pub fn set_flipY(&mut self, value: u32) {
        self.flags35C = (self.flags35C & !(1 << 10)) | ((value & 1) << 10);
    }

    pub fn zWriteDisabled(&self) -> u32 {
        (self.flags35C >> 11) & 1
    }
    pub fn set_zWriteDisabled(&mut self, value: u32) {
        self.flags35C = (self.flags35C & !(1 << 11)) | ((value & 1) << 11);
    }

    pub fn stopped(&self) -> u32 {
        (self.flags35C >> 12) & 1
    }
    pub fn set_stopped(&mut self, value: u32) {
        self.flags35C = (self.flags35C & !(1 << 12)) | ((value & 1) << 12);
    }

    pub fn flag13(&self) -> u32 {
        (self.flags35C >> 13) & 1
    }
    pub fn set_flag13(&mut self, value: u32) {
        self.flags35C = (self.flags35C & !(1 << 13)) | ((value & 1) << 13);
    }

    pub fn useStaticMatrix(&self) -> u32 {
        (self.flags35C >> 14) & 1
    }
    pub fn set_useStaticMatrix(&mut self, value: u32) {
        self.flags35C = (self.flags35C & !(1 << 14)) | ((value & 1) << 14);
    }

    pub fn useSecondaryColor(&self) -> u32 {
        (self.flags35C >> 15) & 1
    }
    pub fn set_useSecondaryColor(&mut self, value: u32) {
        self.flags35C = (self.flags35C & !(1 << 15)) | ((value & 1) << 15);
    }

    pub fn unknownFlag16(&self) -> u32 {
        (self.flags35C >> 16) & 1
    }
    pub fn set_unknownFlag16(&mut self, value: u32) {
        self.flags35C = (self.flags35C & !(1 << 16)) | ((value & 1) << 16);
    }

    pub fn scriptDisabled(&self) -> u32 {
        (self.flags35C >> 17) & 1
    }
    pub fn set_scriptDisabled(&mut self, value: u32) {
        self.flags35C = (self.flags35C & !(1 << 17)) | ((value & 1) << 17);
    }

    pub fn renderStateA(&self) -> u32 {
        (self.flags35C >> 18) & 0x3
    }
    pub fn set_renderStateA(&mut self, value: u32) {
        self.flags35C = (self.flags35C & !(0x3 << 18)) | ((value & 0x3) << 18);
    }

    pub fn renderStateB(&self) -> u32 {
        (self.flags35C >> 20) & 0x3
    }
    pub fn set_renderStateB(&mut self, value: u32) {
        self.flags35C = (self.flags35C & !(0x3 << 20)) | ((value & 0x3) << 20);
    }

    pub fn renderMode(&self) -> u32 {
        (self.flags35C >> 22) & 0xf
    }
    pub fn set_renderMode(&mut self, value: u32) {
        self.flags35C = (self.flags35C & !(0xf << 22)) | ((value & 0xf) << 22);
    }

    pub fn unknownFlag26(&self) -> u32 {
        (self.flags35C >> 26) & 1
    }
    pub fn set_unknownFlag26(&mut self, value: u32) {
        self.flags35C = (self.flags35C & !(1 << 26)) | ((value & 1) << 26);
    }

    pub fn flag27(&self) -> u32 {
        (self.flags35C >> 27) & 1
    }
    pub fn set_flag27(&mut self, value: u32) {
        self.flags35C = (self.flags35C & !(1 << 27)) | ((value & 1) << 27);
    }

    pub fn flag28(&self) -> u32 {
        (self.flags35C >> 28) & 1
    }
    pub fn set_flag28(&mut self, value: u32) {
        self.flags35C = (self.flags35C & !(1 << 28)) | ((value & 1) << 28);
    }

    pub fn useUnitSpeed(&self) -> u32 {
        (self.flags35C >> 29) & 1
    }
    pub fn set_useUnitSpeed(&mut self, value: u32) {
        self.flags35C = (self.flags35C & !(1 << 29)) | ((value & 1) << 29);
    }

    pub fn useAlternateRng(&self) -> u32 {
        (self.flags35C >> 30) & 1
    }
    pub fn set_useAlternateRng(&mut self, value: u32) {
        self.flags35C = (self.flags35C & !(1 << 30)) | ((value & 1) << 30);
    }

    pub fn usePointTextureFilter(&self) -> u32 {
        (self.flags35C >> 31) & 1
    }
    pub fn set_usePointTextureFilter(&mut self, value: u32) {
        self.flags35C = (self.flags35C & !(1u32 << 31)) | ((value & 1) << 31);
    }

    // C++ anonymous union member alias: generatedVertexCount / intVar0.
    pub fn generatedVertexCount(&self) -> i32 {
        self.intVar0
    }
    pub fn set_generatedVertexCount(&mut self, value: i32) {
        self.intVar0 = value;
    }

    // AnmManager.cpp: AnmVmView::GetFloatVar
    // Resolves the float-valued script variables (VM locals, RNG sources,
    // positions and the two global Float3 sources).
    pub fn GetFloatVar(&mut self, variable: f32) -> f32 {
        match variable as i32 {
            ANM_VAR_I0 => self.intVar0 as f32,
            ANM_VAR_I1 => self.intVar1 as f32,
            ANM_VAR_I2 => self.intVar2 as f32,
            ANM_VAR_I3 => self.intVar3 as f32,
            ANM_VAR_F0 => self.floatVar0,
            ANM_VAR_F1 => self.floatVar1,
            ANM_VAR_F2 => self.floatVar2,
            ANM_VAR_F3 => self.floatVar3,
            ANM_VAR_IC0 => self.counterVar0 as f32,
            ANM_VAR_IC1 => self.counterVar1 as f32,
            ANM_VAR_RANDOM => {
                if (self.flags35C & 0x4000_0000u32) != 0 {
                    unsafe { (*core::ptr::addr_of_mut!(g_AlternateRngView)).GetRandomF32() }
                } else {
                    unsafe { (*core::ptr::addr_of_mut!(g_RngView)).GetRandomF32() }
                }
            }
            ANM_VAR_RANDOM_SIGNED => {
                if (self.flags35C & 0x4000_0000u32) != 0 {
                    unsafe {
                        (*core::ptr::addr_of_mut!(g_AlternateRngView)).GetRandomF32Signed()
                    }
                } else {
                    unsafe { (*core::ptr::addr_of_mut!(g_RngView)).GetRandomF32Signed() }
                }
            }
            ANM_VAR_RANDOM_ANGLE => {
                if (self.flags35C & 0x4000_0000u32) != 0 {
                    unsafe {
                        (*core::ptr::addr_of_mut!(g_AlternateRngView)).GetRandomF32Signed()
                            * 3.1415927f32
                    }
                } else {
                    unsafe {
                        (*core::ptr::addr_of_mut!(g_RngView)).GetRandomF32Signed() * 3.1415927f32
                    }
                }
            }
            ANM_VAR_POSITION_X => self.position.x,
            ANM_VAR_POSITION_Y => self.position.y,
            ANM_VAR_POSITION_Z => self.position.z,
            ANM_VAR_GLOBAL_491D7C_X => unsafe { g_AnmBackgroundCameraPosition.x },
            ANM_VAR_GLOBAL_491D7C_Y => unsafe { g_AnmBackgroundCameraPosition.y },
            ANM_VAR_GLOBAL_491D7C_Z => unsafe { g_AnmBackgroundCameraPosition.z },
            ANM_VAR_GLOBAL_491DA0_X => unsafe { g_AnmPosition491DA0.x },
            ANM_VAR_GLOBAL_491DA0_Y => unsafe { g_AnmPosition491DA0.y },
            ANM_VAR_GLOBAL_491DA0_Z => unsafe { g_AnmPosition491DA0.z },
            _ => variable,
        }
    }

    // AnmManager.cpp: AnmVmView::GetIntVar
    // Converts the four float locals through static_cast<int> and directly
    // returns the integer/counter locals.
    pub fn GetIntVar(&mut self, variable: i32) -> i32 {
        match variable {
            ANM_VAR_I0 => self.intVar0,
            ANM_VAR_I1 => self.intVar1,
            ANM_VAR_I2 => self.intVar2,
            ANM_VAR_I3 => self.intVar3,
            ANM_VAR_F0 => self.floatVar0 as i32,
            ANM_VAR_F1 => self.floatVar1 as i32,
            ANM_VAR_F2 => self.floatVar2 as i32,
            ANM_VAR_F3 => self.floatVar3 as i32,
            ANM_VAR_IC0 => self.counterVar0,
            ANM_VAR_IC1 => self.counterVar1,
            _ => variable,
        }
    }

    // AnmManager.cpp: AnmVmView::GetFloatVarPtr
    // Redirects a masked float instruction argument to one of the VM's
    // writable float or position slots.
    pub fn GetFloatVarPtr(
        &mut self,
        value: *mut f32,
        variableMask: u16,
        argumentNumber: u32,
    ) -> *mut f32 {
        let mask = AnmVariableArgumentMaskView {
            bits: variableMask,
        };
        if !mask.SelectsVariable(argumentNumber) {
            return value;
        }
        if value.is_null() {
            return value;
        }

        unsafe {
            match *value as i32 {
                ANM_VAR_F0 => core::ptr::addr_of_mut!(self.floatVar0),
                ANM_VAR_F1 => core::ptr::addr_of_mut!(self.floatVar1),
                ANM_VAR_F2 => core::ptr::addr_of_mut!(self.floatVar2),
                ANM_VAR_F3 => core::ptr::addr_of_mut!(self.floatVar3),
                ANM_VAR_POSITION_X => core::ptr::addr_of_mut!(self.position.x),
                ANM_VAR_POSITION_Y => core::ptr::addr_of_mut!(self.position.y),
                ANM_VAR_POSITION_Z => core::ptr::addr_of_mut!(self.position.z),
                _ => value,
            }
        }
    }

    // AnmManager.cpp: AnmVmView::GetIntVarPtr
    // Integer counterpart: only the integer locals and the two counters are
    // legal writable destinations.
    pub fn GetIntVarPtr(
        &mut self,
        value: *mut i32,
        variableMask: u16,
        argumentNumber: u32,
    ) -> *mut i32 {
        let mask = AnmVariableArgumentMaskView {
            bits: variableMask,
        };
        if !mask.SelectsVariable(argumentNumber) {
            return value;
        }
        if value.is_null() {
            return value;
        }

        unsafe {
            match *value {
                ANM_VAR_I0 => core::ptr::addr_of_mut!(self.intVar0),
                ANM_VAR_I1 => core::ptr::addr_of_mut!(self.intVar1),
                ANM_VAR_I2 => core::ptr::addr_of_mut!(self.intVar2),
                ANM_VAR_I3 => core::ptr::addr_of_mut!(self.intVar3),
                ANM_VAR_IC0 => core::ptr::addr_of_mut!(self.counterVar0),
                ANM_VAR_IC1 => core::ptr::addr_of_mut!(self.counterVar1),
                _ => value,
            }
        }
    }

    // AnmManager.cpp: AnmVmView::StartScaleInterpolation
    // (C++ parameter `final` is renamed `finalValue`: `final` is reserved in Rust.)
    pub fn StartScaleInterpolation(
        &mut self,
        duration: i32,
        mode: u8,
        initial: &AnmFloat2View,
        finalValue: &AnmFloat2View,
    ) {
        self.scaleInterpolation.duration = duration;
        self.scaleInterpolation.mode = mode as i32;
        self.scaleInterpolation.initial = *initial;
        self.scaleInterpolation.r#final = *finalValue;
        self.scaleInterpolation.timer.SetCurrent(0);
    }

    // AnmManager.cpp: AnmVmView::StartSecondaryColorInterpolation
    // Converts the packed secondary BGRA endpoints into the integer triplets
    // consumed by the color interpolator (x=blue, y=green, z=red).
    pub fn StartSecondaryColorInterpolation(
        &mut self,
        initial: &AnmColorView,
        finalColor: &AnmColorView,
        duration: i32,
        mode: u8,
    ) {
        self.secondaryColorInterpolation.duration = duration;
        self.secondaryColorInterpolation.initialTangent = AnmInt3View::new();
        self.secondaryColorInterpolation.finalTangent = AnmInt3View::new();
        self.secondaryColorInterpolation.mode = mode as i32;

        let initialValue = AnmInt3View {
            x: initial.blue() as i32,
            y: initial.green() as i32,
            z: initial.red() as i32,
        };
        let finalValue = AnmInt3View {
            x: finalColor.blue() as i32,
            y: finalColor.green() as i32,
            z: finalColor.red() as i32,
        };
        self.secondaryColorInterpolation.initial = initialValue;
        self.secondaryColorInterpolation.r#final = finalValue;
        self.secondaryColorInterpolation.timer.SetCurrent(0);
    }

    // AnmManager.cpp: AnmVmView::StartSecondaryAlphaInterpolation
    pub fn StartSecondaryAlphaInterpolation(
        &mut self,
        duration: i32,
        mode: u8,
        initial: u8,
        finalValue: u8,
    ) {
        self.secondaryAlphaInterpolation.duration = duration;
        self.secondaryAlphaInterpolation.mode = mode as i32;
        self.secondaryAlphaInterpolation.initial = initial as i32;
        self.secondaryAlphaInterpolation.r#final = finalValue as i32;
        self.secondaryAlphaInterpolation.timer.SetCurrent(0);
    }

    // AnmManager.cpp: AnmVmView::StartPrimaryColorInterpolation
    // Primary-color counterpart of StartSecondaryColorInterpolation.
    pub fn StartPrimaryColorInterpolation(
        &mut self,
        initial: &AnmColorView,
        finalColor: &AnmColorView,
        duration: i32,
        mode: u8,
    ) {
        self.primaryColorInterpolation.duration = duration;
        self.primaryColorInterpolation.initialTangent = AnmInt3View::new();
        self.primaryColorInterpolation.finalTangent = AnmInt3View::new();
        self.primaryColorInterpolation.mode = mode as i32;

        let initialValue = AnmInt3View {
            x: initial.blue() as i32,
            y: initial.green() as i32,
            z: initial.red() as i32,
        };
        let finalValue = AnmInt3View {
            x: finalColor.blue() as i32,
            y: finalColor.green() as i32,
            z: finalColor.red() as i32,
        };
        self.primaryColorInterpolation.initial = initialValue;
        self.primaryColorInterpolation.r#final = finalValue;
        self.primaryColorInterpolation.timer.SetCurrent(0);
    }

    // AnmManager.cpp: AnmVmView::StartPrimaryAlphaInterpolation
    pub fn StartPrimaryAlphaInterpolation(
        &mut self,
        duration: i32,
        mode: u8,
        initial: u8,
        finalValue: u8,
    ) {
        self.primaryAlphaInterpolation.initialTangent = 0;
        self.primaryAlphaInterpolation.finalTangent = 0;
        self.primaryAlphaInterpolation.duration = duration;
        self.primaryAlphaInterpolation.mode = mode as i32;
        self.primaryAlphaInterpolation.initial = initial as i32;
        self.primaryAlphaInterpolation.r#final = finalValue as i32;
        self.primaryAlphaInterpolation.timer.SetCurrent(0);
    }
}

// Inline destructor from the bottom of AnmManager.hpp. The original calls
// CRT free() on generatedVertices; the allocation is not ported yet, so the
// pointer is only cleared for now (the AnmManager.cpp batch will own it).
impl Drop for AnmVmView {
    fn drop(&mut self) {
        if !self.generatedVertices.is_null() {
            // TODO(AnmManager.cpp): free generatedVertices once the vertex
            // allocation/ownership is ported (malloc/free -> Vec/Box).
        }
        self.generatedVertices = null_mut();
    }
}

// ---------------------------------------------------------------------------
// Sprite / ANM resource views
// ---------------------------------------------------------------------------

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AnmSpriteView {
    pub anmFileIndex: i32,
    pub texture: *mut D3d9TextureView,
    pub sourceX: f32,
    pub sourceY: f32,
    pub sourceRight: f32,
    pub sourceBottom: f32,
    pub textureHeight: f32,
    pub textureWidth: f32,
    pub uStart: f32,
    pub vStart: f32,
    pub uEnd: f32,
    pub vEnd: f32,
    pub height: f32,
    pub width: f32,
    pub horizontalScale: f32,
    pub verticalScale: f32,
    pub unknown040: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AnmRawEntryView {
    pub numSprites: i32,
    pub numScripts: i32,
    pub textureIndex: u32,
    pub width: i32,
    pub height: i32,
    pub format: i32,
    pub colorKey: u32,
    pub nameOffset: u32,
    pub spriteIndexOffset: u32,
    pub mipmapNameOffset: u32,
    pub version: u32,
    pub priority: u32,
    pub textureOffset: u32,
    pub hasData: u8,
    pub padding035: [u8; 3],
    pub nextOffset: u32,
    pub reserved03C: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AnmRawSpriteView {
    pub id: u32,
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AnmTextureHeaderView {
    pub magic: [u8; 4],
    pub reserved004: u16,
    pub format: i16,
    pub width: i16,
    pub height: i16,
    pub reserved00C: u16,
    pub reserved00E: u16,
}

#[repr(C)]
pub struct AnmLoadedView {
    pub anmFileIndex: i32,
    pub path: [u8; 0x104],
    pub rawData: *mut c_void,
    pub totalEntries: i32,
    pub totalScripts: i32,
    pub totalSprites: i32,
    pub sprites: *mut AnmSpriteView,
    pub scripts: *mut *mut AnmRawInstructionView,
    pub textures: *mut AnmTextureEntryView,
    pub pendingLoadCount: i32,
    pub releasePending: i32,
    pub mapData: *mut c_void,
}

// AnmManager.cpp: AnmScriptAtWord (static helper)
// TH10 looks up script slots through a flat 32-bit table. Script indices come
// from VM instructions and are not range-checked by these entrypoints; form
// the native word offset instead of an out-of-bounds C++ array pointer.
fn AnmScriptAtWord(
    scripts: *mut *mut AnmRawInstructionView,
    index: i32,
) -> *mut AnmRawInstructionView {
    unsafe { *scripts.wrapping_offset(index as isize) }
}

impl AnmLoadedView {
    // AnmManager.cpp: AnmLoadedView::SetSprite
    // Binds one loaded sprite to a VM and rebuilds the two texture-space
    // matrices derived from its dimensions.
    pub fn SetSprite(&mut self, vm: *mut AnmVmView, spriteIndex: i32) -> i32 {
        if vm.is_null() {
            return -1;
        }
        let this: *mut AnmLoadedView = core::ptr::from_mut(self);
        unsafe {
            if (*this).rawData.is_null() || (*this).pendingLoadCount != 0 {
                return -1;
            }

            (*vm).activeSpriteIndex = spriteIndex as u16 as i16;
            (*vm).anmFile = this;
            let sprite = (*this).sprites.wrapping_offset(spriteIndex as isize);
            (*vm).loadedSprite = sprite;
            (*vm).spriteWidth = (*sprite).width;
            (*vm).spriteHeight = (*sprite).height;

            (*vm).matrix23C.SetIdentity();
            (*vm).textureMatrix2BC.SetIdentity();
            (*vm).matrix23C.values[0] = (*vm).spriteWidth * (1.0f32 / 256.0f32);
            (*vm).matrix23C.values[5] = (*vm).spriteHeight * (1.0f32 / 256.0f32);
            (*vm).textureMatrix2BC.values[0] = (*sprite).horizontalScale
                / (*sprite).textureWidth
                * (*vm).spriteWidth;
            (*vm).textureMatrix2BC.values[5] = (*sprite).verticalScale
                / (*sprite).textureHeight
                * (*vm).spriteHeight;
            (*vm).matrix27C = (*vm).matrix23C;
            0
        }
    }

    // AnmManager.cpp: AnmLoadedView::SetAndExecuteScriptIndex
    // Invalid or still-loading entries clear the whole VM; a valid entry
    // resets the script timer, executes frame zero and accounts for the
    // newly started script.
    pub fn SetAndExecuteScriptIndex(&mut self, vm: *mut AnmVmView, scriptIndex: i32) {
        if vm.is_null() {
            return;
        }
        let this: *mut AnmLoadedView = core::ptr::from_mut(self);
        unsafe {
            let beginningOfScript = AnmScriptAtWord((*this).scripts, scriptIndex);

            if beginningOfScript.is_null() || (*this).pendingLoadCount != 0 {
                ptr::write_bytes(vm as *mut u8, 0, core::mem::size_of::<AnmVmView>());
            } else {
                (*vm).scriptIndex = scriptIndex as i16;
                (*vm).anmFileIndex = (*this).anmFileIndex as i16;
                let mut flags = (*vm).flags35C;
                flags &= !0x600u32;
                (*vm).anmFile = this;
                (*vm).flags35C = flags;
                (*vm).beginningOfScript = AnmScriptAtWord((*this).scripts, scriptIndex);
                (*vm).currentInstruction = (*vm).beginningOfScript;
                (*vm).scriptTimer.SetCurrent(0);
                (*vm).set_visible(0);
                let _ = AnmRenderManagerView::ExecuteScript(vm);
                let manager = g_AnmRenderManagerView;
                if !manager.is_null() {
                    (*manager).scriptsStartedThisFrame =
                        (*manager).scriptsStartedThisFrame.wrapping_add(1);
                }
            }
        }
    }

    // AnmManager.cpp: AnmLoadedView::SetAndExecuteScriptIdx
    // Switches an existing VM to another script while retaining its placement
    // and list identity. The script-local timer, color, interpolation state and
    // flip transform are rebuilt before frame zero executes.
    pub fn SetAndExecuteScriptIdx(&mut self, vm: *mut AnmVmView, scriptIndex: i32) {
        if vm.is_null() {
            return;
        }
        let this: *mut AnmLoadedView = core::ptr::from_mut(self);
        unsafe {
            // Capture both script positions before the VM reset.
            let beginningOfScript = AnmScriptAtWord((*this).scripts, scriptIndex);
            let currentInstruction = AnmScriptAtWord((*this).scripts, scriptIndex);
            if beginningOfScript.is_null() || currentInstruction.is_null() {
                return;
            }
            if (*this).pendingLoadCount != 0 {
                return;
            }

            (*vm).scriptIndex = scriptIndex as i16;
            let mut flags = (*vm).flags35C;
            (*vm).anmFile = this;
            if (flags & 0x200u32) != 0 {
                flags |= 8u32;
                (*vm).scaleX *= -1.0f32;
                flags ^= 0x200u32;
                (*vm).flags35C = flags;
            }

            (*vm).set_flagsLow16(7);
            (*vm).primaryColor = AnmColorView::from_value(0xffff_ffffu32);
            (*vm).scriptTimer.Initialize();
            (*vm).positionInterpolation.duration = 0;
            (*vm).primaryColorInterpolation.duration = 0;
            (*vm).primaryAlphaInterpolation.duration = 0;
            (*vm).rotationInterpolation.duration = 0;
            (*vm).scaleInterpolation.duration = 0;
            (*vm).secondaryColorInterpolation.duration = 0;
            (*vm).secondaryAlphaInterpolation.duration = 0;

            (*vm).anmFileIndex = (*this).anmFileIndex as i16;
            flags = (*vm).flags35C;
            flags &= !0x600u32;
            (*vm).anmFile = this;
            (*vm).flags35C = flags;
            (*vm).beginningOfScript = beginningOfScript;
            (*vm).currentInstruction = currentInstruction;

            let timer = &mut (*vm).scriptTimer;
            if (timer.flags & 1u32) == 0 {
                timer.current = 0;
                timer.previous = -999999;
                timer.subframe = 0.0f32;
                timer.scale = core::ptr::addr_of_mut!(g_AnmGameSpeed);
                timer.flags |= 1u32;
            }
            timer.current = 0;
            timer.subframe = 0.0f32;
            timer.previous = -1;

            (*vm).set_visible(0);
            let _ = AnmRenderManagerView::ExecuteScript(vm);
            let manager = g_AnmRenderManagerView;
            if !manager.is_null() {
                (*manager).scriptsStartedThisFrame =
                    (*manager).scriptsStartedThisFrame.wrapping_add(1);
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AnmTextureEntryView {
    pub texture: *mut D3d9TextureView,
    pub rawData: *mut u8,
    pub rawDataSize: i32,
    pub bytesPerPixel: i32,
}

// ---------------------------------------------------------------------------
// ASCII manager views (owned by the text/UI port; types live in this header)
// ---------------------------------------------------------------------------

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsciiManagerStringView {
    pub text: [u8; 64],
    pub position: AnmFloat3View,
    pub color: u32,
    pub scaleX: f32,
    pub scaleY: f32,
    pub unknown058: i32,
    pub viewportIndex: i32,
    pub smallFont: i32,
    pub drawShadow: i32,
}

#[repr(C)]
pub struct AsciiManagerView {
    // Implicit C++ vptr from virtual size_t GetSize(); unnamed in the header.
    // Kept explicitly so 32-bit field offsets match the original layout.
    pub __vtable: *const c_void,
    pub flags004: u32,
    pub unknown008: i32,
    pub calcChainElement: *mut c_void,
    pub drawChainElement0: *mut c_void,
    pub primaryVm014: AnmVmView,
    pub secondaryVm3C0: AnmVmView,
    pub strings: [AsciiManagerStringView; 256],
    pub guiStrings: [AsciiManagerStringView; 64],
    pub numStrings: i32,
    pub numGuiStrings: i32,
    pub color: u32,
    pub scaleX: f32,
    pub scaleY: f32,
    pub viewportIndex: i32,
    pub unknown8984: i32,
    pub drawShadow: i32,
    pub spaceWidth: i32,
    pub frameCounter: i32,
    pub asciiAnm: *mut AnmLoadedView,
    pub captureAnm: *mut AnmLoadedView,
    pub textAnm: *mut AnmLoadedView,
    pub unknown89A0: i32,
    pub auxiliaryVm89A4: i32,
    pub drawChainElement: *mut c_void,
}

pub type AnmChainCallback =
    Option<unsafe extern "system" fn(manager: *mut AsciiManagerView) -> i32>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AnmChainElementView {
    pub unknown000: *mut c_void,
    pub flags: u32,
    pub unknown008: [u8; 0x018],
    pub argument: *mut c_void,
}

// ---------------------------------------------------------------------------
// Vertex / render manager views
// ---------------------------------------------------------------------------

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AnmTextureUvView {
    pub x: f32,
    pub y: f32,
}

impl AnmTextureUvView {
    pub const ZERO: Self = Self { x: 0.0, y: 0.0 };
}

// C++ union members "diffuse"/"color" and "uv"/anonymous {u,v} are modelled
// with the first member as a field plus accessor methods for the aliases.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AnmRenderVertexView {
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub rhw: f32,
    pub diffuse: AnmColorView,
    pub uv: AnmTextureUvView,
}

impl AnmRenderVertexView {
    pub const ZERO: Self = Self {
        x: 0.0,
        y: 0.0,
        z: 0.0,
        rhw: 0.0,
        diffuse: AnmColorView::ZERO,
        uv: AnmTextureUvView::ZERO,
    };

    pub fn color(&self) -> u32 {
        unsafe { self.diffuse.value }
    }

    pub fn set_color(&mut self, value: u32) {
        self.diffuse = AnmColorView::from_value(value);
    }

    pub fn u(&self) -> f32 {
        self.uv.x
    }

    pub fn v(&self) -> f32 {
        self.uv.y
    }

    pub fn set_u(&mut self, value: f32) {
        self.uv.x = value;
    }

    pub fn set_v(&mut self, value: f32) {
        self.uv.y = value;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AnmGeneratedVertexPairView {
    pub first: AnmRenderVertexView,
    pub second: AnmRenderVertexView,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PulsingRadialTrailDataView {
    pub vertices: [AnmRenderVertexView; 33],
    pub radii: [f32; 33],
    pub radialVelocities: [f32; 33],
    pub uvVelocity: AnmFloat2View,
    pub unknown4AC: u32,
}

impl PulsingRadialTrailDataView {
    pub const fn new() -> Self {
        Self {
            vertices: [AnmRenderVertexView::ZERO; 33],
            radii: [0.0; 33],
            radialVelocities: [0.0; 33],
            uvVelocity: AnmFloat2View::new(),
            unknown4AC: 0,
        }
    }
}

// C++ union aliases: w/u (both float) and color/v (u32/float bits).
// Fields keep u and v direct (the heavily used accessors); w/color are methods.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AnmUntexturedVertexView {
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub u: f32,
    pub v: f32,
}

impl AnmUntexturedVertexView {
    pub const ZERO: Self = Self {
        x: 0.0,
        y: 0.0,
        z: 0.0,
        u: 0.0,
        v: 0.0,
    };

    pub fn w(&self) -> f32 {
        self.u
    }

    pub fn set_w(&mut self, value: f32) {
        self.u = value;
    }

    pub fn color(&self) -> u32 {
        self.v.to_bits()
    }

    pub fn set_color(&mut self, value: u32) {
        self.v = f32::from_bits(value);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AnmRenderVertexNoDiffuseView {
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub rhw: f32,
    pub u: f32,
    pub v: f32,
}

impl AnmRenderVertexNoDiffuseView {
    pub const fn new() -> Self {
        Self {
            x: 0.0,
            y: 0.0,
            z: 0.0,
            rhw: 0.0,
            u: 0.0,
            v: 0.0,
        }
    }
}

#[repr(C)]
pub struct AnmRenderManagerView {
    pub captureAnmIndex: i32,
    pub captureSurfaceIndex: i32,
    pub captureDestinationX: i32,
    pub captureDestinationY: i32,
    pub captureDestinationWidth: i32,
    pub captureDestinationHeight: i32,
    pub captureSourceX: i32,
    pub captureSourceY: i32,
    pub captureSourceWidth: i32,
    pub captureSourceHeight: i32,
    pub captureRequestState: i32,
    pub transitionViewportUnknown2C: i32,
    pub transitionViewportUnknown30: i32,
    pub transitionViewportWidth: i32,
    pub transitionViewportHeight: i32,
    pub transitionViewportUnknown3C: i32,
    pub transitionViewportUnknown40: i32,
    pub transitionViewportWidth2: i32,
    pub transitionViewportHeight2: i32,
    pub scriptsStartedThisFrame: u32,
    pub unknown050: [u8; 0x004],
    pub renderStateChangesThisFrame: u32,
    pub flushesThisFrame: u32,
    pub screenShakeX: f32,
    pub screenShakeY: f32,
    pub vmsProcessedThisFrame: u32,
    pub vmPool: [AnmVmView; 0x1000],
    pub vmPoolUsed: [u8; 0x1000],
    pub nextVmPoolIndex: i32,
    pub loadedAnms: [*mut AnmLoadedView; 33],
    pub cachedWorldMatrix: AnmMatrixView,
    pub primaryVm: AnmVmView,
    pub unknown3AD4DC: [u8; 0x004],
    pub surfaces: [*mut D3d9SurfaceView; 32],
    pub secondarySurfaces: [*mut D3d9SurfaceView; 32],
    pub surfaceData: [*mut u8; 32],
    pub surfaceDataSizes: [i32; 32],
    pub surfaceInfo: [D3d9ImageInfoView; 32],
    pub currentTextureFactor: u32,
    pub currentTexture: *mut c_void,
    pub currentBlendMode: u8,
    pub currentColorOperation: u8,
    pub currentVertexShader: u8,
    pub currentZWrite: u8,
    pub currentCameraMode: u8,
    pub unknown3ADA6D: u8,
    pub currentTextureFilter: u8,
    pub unknown3ADA6F: u8,
    pub currentSprite: *mut AnmSpriteView,
    pub quadVertexBuffer: *mut D3d9VertexBufferView,
    pub untexturedVertices: [AnmUntexturedVertexView; 4],
    pub spritesToDraw: u32,
    pub vertexBuffer: [AnmRenderVertexView; 0x20000],
    pub vertexBufferEnd: *mut AnmRenderVertexView,
    pub vertexBufferStart: *mut AnmRenderVertexView,
    pub primaryVmListHead: *mut AnmVmLayerNodeView,
    pub primaryVmListTail: *mut AnmVmLayerNodeView,
    pub secondaryVmListHead: *mut AnmVmLayerNodeView,
    pub secondaryVmListTail: *mut AnmVmLayerNodeView,
    pub drawLayerSentinels: [AnmVmView; 20],
    pub nextVmId: AnmVmIdView,
    pub mixColor: AnmColorView,
    pub useMixColor: i32,
}

impl AnmRenderManagerView {
    // AnmManager.cpp: AnmRenderManagerView::FindVm
    pub fn FindVm(&self, id: AnmVmIdView) -> *mut AnmVmView {
        if id.value == 0 {
            return null_mut();
        }
        unsafe {
            let mut node = self.primaryVmListHead;
            while !node.is_null() {
                let owner = (*node).owner as *mut AnmVmView;
                if !owner.is_null() && (*owner).id == id.value {
                    return owner;
                }
                node = (*node).next;
            }

            node = self.secondaryVmListHead;
            while !node.is_null() {
                let owner = (*node).owner as *mut AnmVmView;
                if !owner.is_null() && (*owner).id == id.value {
                    return owner;
                }
                node = (*node).next;
            }
        }
        null_mut()
    }

    // AnmManager.cpp: AnmRenderManagerView::MarkVmForDeletion
    pub fn MarkVmForDeletion(&mut self, id: AnmVmIdView) {
        let vm = self.FindVm(id);
        if vm.is_null() {
            return;
        }

        const deletionFlag: u32 = 0x0400_0000u32;
        unsafe {
            (*vm).flags35C |= deletionFlag;
            if !(*vm).layerNode.previous.is_null() {
                return;
            }

            let mut node = (*vm).layerNode.next;
            while !node.is_null() {
                let child = (*node).owner as *mut AnmVmView;
                if !child.is_null() {
                    (*child).flags35C |= deletionFlag;
                }
                node = (*node).next;
            }
        }
    }

    // AnmManager.cpp: AnmRenderManagerView::ExecuteScript (target 0x0043EE30).
    // TH10's complete variable-length ANM instruction interpreter.
    pub fn ExecuteScript(vm: *mut AnmVmView) -> i32 {
        if vm.is_null() {
            return 1;
        }
        unsafe {
            if (*vm).currentInstruction.is_null() {
                return 1;
            }
            if (*vm).scriptDisabled() != 0 {
                return 0;
            }

            let savedGameSpeed = g_AnmGameSpeed;
            if (*vm).useUnitSpeed() != 0 {
                g_AnmGameSpeed = 1.0f32;
            }

            'outer: loop {
                if (*vm).pendingInterrupt != 0 {
                    if !anm_handle_interrupt(vm) {
                        break 'outer;
                    }
                    continue 'outer;
                }

                let ci = (*vm).currentInstruction;
                if ci.is_null() {
                    break 'outer;
                }
                if ((*ci).time as i32) > (*vm).scriptTimer.current {
                    break 'outer;
                }

                let opcode = (*ci).opcode;
                match opcode {
                    ANM_OP_END | ANM_OP_DELETE | ANM_OP_STATIC => {
                        if opcode == ANM_OP_END || opcode == ANM_OP_DELETE {
                            (*vm).set_visible(0);
                        }
                        (*vm).currentInstruction = null_mut();
                        g_AnmGameSpeed = savedGameSpeed;
                        return 1;
                    }
                    ANM_OP_UNIT_SPEED => {
                        let value = anm_get_int_var(vm, ci, 0);
                        (*vm).set_useUnitSpeed(value as u32);
                    }
                    ANM_OP_CREATE_CHILD_88 => {
                        let scriptIndex = anm_get_int_var(vm, ci, 0);
                        let layer = (*vm).renderLayer;
                        let anm = (*vm).anmFile;
                        if !anm.is_null() {
                            let mut childId = (*anm).CreateVmVariant0(scriptIndex, layer);
                            anm_attach_script_child(vm, &mut childId);
                        }
                    }
                    ANM_OP_CREATE_CHILD_91 => {
                        let scriptIndex = anm_get_int_var(vm, ci, 0);
                        let layer = (*vm).renderLayer;
                        let anm = (*vm).anmFile;
                        if !anm.is_null() {
                            let mut childId = (*anm).CreateVmVariant2(scriptIndex, layer);
                            anm_attach_script_child(vm, &mut childId);
                        }
                    }
                    ANM_OP_CREATE_CHILD_90 => {
                        let scriptIndex = anm_get_int_var(vm, ci, 0);
                        let layer = (*vm).renderLayer;
                        let anm = (*vm).anmFile;
                        if !anm.is_null() {
                            let mut childId = (*anm).CreateVmVariant1(scriptIndex, layer);
                            anm_attach_script_child(vm, &mut childId);
                        }
                    }
                    ANM_OP_CREATE_CHILD_92 => {
                        let scriptIndex = anm_get_int_var(vm, ci, 0);
                        let layer = (*vm).renderLayer;
                        let anm = (*vm).anmFile;
                        if !anm.is_null() {
                            let mut childId = (*anm).CreateVmVariant3(scriptIndex, layer);
                            anm_attach_script_child(vm, &mut childId);
                        }
                    }
                    ANM_OP_SPRITE => {
                        (*vm).set_visible(1);
                        let anm = (*vm).anmFile;
                        if !anm.is_null() {
                            let spriteIndex = anm_get_int_var(vm, ci, 0);
                            (*anm).SetSprite(vm, spriteIndex);
                        }
                        (*vm).timeOfLastSpriteSet = (*vm).scriptTimer.current;
                    }
                    ANM_OP_SCALE => {
                        let x = anm_get_float_var(vm, ci, 0);
                        let y = anm_get_float_var(vm, ci, 1);
                        (*vm).scaleX = x;
                        (*vm).scaleY = y;
                        (*vm).set_updateScale(1);
                    }
                    ANM_OP_ALPHA1 => {
                        let value = anm_get_int_var(vm, ci, 0) as u8;
                        (*vm).primaryColor.set_alpha(value);
                    }
                    ANM_OP_COLOR1 => {
                        let red = anm_get_int_var(vm, ci, 0) as u8;
                        let green = anm_get_int_var(vm, ci, 1) as u8;
                        let blue = anm_get_int_var(vm, ci, 2) as u8;
                        (*vm).primaryColor.set_red(red);
                        (*vm).primaryColor.set_green(green);
                        (*vm).primaryColor.set_blue(blue);
                    }
                    ANM_OP_ALPHA2 => {
                        let value = anm_get_int_var(vm, ci, 0) as u8;
                        (*vm).secondaryColor.set_alpha(value);
                    }
                    ANM_OP_COLOR2 => {
                        let red = anm_get_int_var(vm, ci, 0) as u8;
                        let green = anm_get_int_var(vm, ci, 1) as u8;
                        let blue = anm_get_int_var(vm, ci, 2) as u8;
                        (*vm).secondaryColor.set_red(red);
                        (*vm).secondaryColor.set_green(green);
                        (*vm).secondaryColor.set_blue(blue);
                    }
                    ANM_OP_JUMP => {
                        let targetTime = (*ci).args.jump.targetTime;
                        let offset = (*ci).args.jump.scriptByteOffset;
                        (*vm).scriptTimer.SetCurrent(targetTime);
                        (*vm).currentInstruction = (*(*vm).beginningOfScript).AtByteOffset(offset);
                        continue 'outer;
                    }
                    ANM_OP_JUMP_DEC => {
                        let targetWord = anm_get_int_var_ptr(vm, ci, 0);
                        *targetWord = (*targetWord as u32).wrapping_sub(1) as i32;
                        if anm_get_int_var(vm, ci, 0) > 0 {
                            let targetTime = (*ci).args.decrementJump.targetTime;
                            let offset = (*ci).args.decrementJump.scriptByteOffset;
                            (*vm).scriptTimer.SetCurrent(targetTime);
                            (*vm).currentInstruction =
                                (*(*vm).beginningOfScript).AtByteOffset(offset);
                            continue 'outer;
                        }
                    }
                    ANM_OP_FLIP_X => {
                        let raw = (*vm).flags35C ^ (1u32 << 9);
                        (*vm).flags35C = raw | 8u32;
                        (*vm).scaleX *= -1.0f32;
                    }
                    ANM_OP_FLIP_Y => {
                        let raw = (*vm).flags35C ^ (1u32 << 10);
                        (*vm).flags35C = raw | 8u32;
                        (*vm).scaleY *= -1.0f32;
                    }
                    ANM_OP_ROTATION => {
                        let x = anm_get_float_var(vm, ci, 0);
                        let y = anm_get_float_var(vm, ci, 1);
                        let z = anm_get_float_var(vm, ci, 2);
                        (*vm).rotation.x = x;
                        (*vm).rotation.y = y;
                        (*vm).rotation.z = z;
                        (*vm).set_updateRotation(1);
                    }
                    ANM_OP_ANGULAR_VELOCITY => {
                        let x = anm_get_float_var(vm, ci, 0);
                        let y = anm_get_float_var(vm, ci, 1);
                        let z = anm_get_float_var(vm, ci, 2);
                        (*vm).angularVelocity.x = x;
                        (*vm).angularVelocity.y = y;
                        (*vm).angularVelocity.z = z;
                        (*vm).set_updateRotation(1);
                    }
                    ANM_OP_SCALE_GROWTH => {
                        let x = anm_get_float_var(vm, ci, 0);
                        let y = anm_get_float_var(vm, ci, 1);
                        (*vm).scaleGrowth.x = x;
                        (*vm).scaleGrowth.y = y;
                    }
                    ANM_OP_ALPHA1_TIME_LINEAR => {
                        let duration = anm_get_int_var(vm, ci, 1);
                        let finalAlpha = (*ci).args.dwordState.value as u8;
                        let initialAlpha = (*vm).primaryColor.alpha();
                        (*vm).StartPrimaryAlphaInterpolation(
                            duration,
                            ANM_INTERPOLATION_LINEAR as u8,
                            initialAlpha,
                            finalAlpha,
                        );
                    }
                    ANM_OP_BLEND_MODE => {
                        let value = (*ci).args.dwordState.value as u32;
                        (*vm).set_blendMode(value);
                    }
                    ANM_OP_POSITION => {
                        let x = anm_get_float_var(vm, ci, 0);
                        let y = anm_get_float_var(vm, ci, 1);
                        let z = anm_get_float_var(vm, ci, 2);
                        if (*vm).useAlternatePosition() == 0 {
                            (*vm).position = AnmFloat3View::from_xyz(x, y, z);
                        } else {
                            (*vm).alternatePosition = AnmFloat3View::from_xyz(x, y, z);
                        }
                    }
                    ANM_OP_NOP | ANM_OP_INTERRUPT_LABEL => {}
                    ANM_OP_WAIT => {
                        let value = anm_get_int_var(vm, ci, 0);
                        (*vm).scriptTimer.Decrement(value);
                    }
                    ANM_OP_STOP_HIDE | ANM_OP_STOP => {
                        if opcode == ANM_OP_STOP_HIDE {
                            (*vm).set_visible(0);
                        }
                        if (*vm).pendingInterrupt == 0 {
                            (*vm).set_stopped(1);
                            (*vm).scriptTimer.Add(-1.0f32);
                            break 'outer;
                        }
                        // Fall through to the interrupt handler at the loop top.
                        continue 'outer;
                    }
                    ANM_OP_RETURN => {
                        (*vm).scriptTimer = (*vm).interruptReturnTimer;
                        (*vm).currentInstruction = (*vm).interruptReturnInstruction;
                        continue 'outer;
                    }
                    ANM_OP_VISIBLE => {
                        let value = (*ci).args.dwordState.value as u32;
                        (*vm).set_visible(value);
                    }
                    ANM_OP_RENDER_STATE => {
                        let a = (*ci).args.renderStateWords.stateA as u32;
                        let b = (*ci).args.renderStateWords.stateB as u32;
                        (*vm).set_renderStateA(a);
                        (*vm).set_renderStateB(b);
                    }
                    ANM_OP_U_SCROLL => {
                        let value = anm_get_float_var(vm, ci, 0);
                        (*vm).uvScrollVelocityX = value;
                    }
                    ANM_OP_V_SCROLL => {
                        let value = anm_get_float_var(vm, ci, 0);
                        (*vm).uvScrollVelocityY = value;
                    }
                    ANM_OP_Z_WRITE_DISABLE => {
                        let value = (*ci).args.dwordState.value as u32;
                        (*vm).set_zWriteDisabled(value);
                    }
                    ANM_OP_FLAG13 => {
                        let value = (*ci).args.dwordState.value as u32;
                        (*vm).set_flag13(value);
                    }
                    ANM_OP_POINT_TEXTURE_FILTER => {
                        let value = (*ci).args.dwordState.value as u32;
                        (*vm).set_usePointTextureFilter(value);
                    }
                    ANM_OP_POSITION_TIME => {
                        let duration = anm_get_int_var(vm, ci, 0);
                        (*vm).positionInterpolation.duration = duration;
                        (*vm).positionInterpolation.initialTangent = g_AnmZeroVector491C14;
                        (*vm).positionInterpolation.finalTangent = g_AnmZeroVector491C14;
                        (*vm).positionInterpolation.mode =
                            (*ci).args.timedVectorMode.interpolationMode;
                        if (*vm).useAlternatePosition() == 0 {
                            (*vm).positionInterpolation.initial = (*vm).position;
                        } else {
                            (*vm).positionInterpolation.initial = (*vm).alternatePosition;
                        }
                        let fx = anm_get_timed_vector_float_var(vm, ci, 2);
                        let fy = anm_get_timed_vector_float_var(vm, ci, 3);
                        let fz = anm_get_timed_vector_float_var(vm, ci, 4);
                        (*vm).positionInterpolation.r#final = AnmFloat3View::from_xyz(fx, fy, fz);
                        (*vm).positionInterpolation.ResetTimer();
                    }
                    ANM_OP_COLOR1_TIME => {
                        let initialColor = AnmColorView::from_channels(
                            (*vm).primaryColor.blue(),
                            (*vm).primaryColor.green(),
                            (*vm).primaryColor.red(),
                            0,
                        );
                        let finalBlue = anm_get_int_var(vm, ci, 4) as u8;
                        let finalGreen = anm_get_int_var(vm, ci, 3) as u8;
                        let finalRed = anm_get_int_var(vm, ci, 2) as u8;
                        let finalColor =
                            AnmColorView::from_channels(finalBlue, finalGreen, finalRed, 0);
                        let duration = anm_get_int_var(vm, ci, 0);
                        let mode = (*ci).args.timedInterpolation.interpolationMode;
                        (*vm).StartPrimaryColorInterpolation(
                            &initialColor,
                            &finalColor,
                            duration,
                            mode,
                        );
                    }
                    ANM_OP_ALPHA1_TIME => {
                        let duration = anm_get_int_var(vm, ci, 0);
                        let mode = (*ci).args.timedInterpolation.interpolationMode;
                        let initialAlpha = (*vm).primaryColor.alpha();
                        let finalAlpha = anm_get_int_var(vm, ci, 2) as u8;
                        (*vm).StartPrimaryAlphaInterpolation(
                            duration,
                            mode,
                            initialAlpha,
                            finalAlpha,
                        );
                    }
                    ANM_OP_COLOR2_TIME => {
                        let initialColor = AnmColorView::from_channels(
                            (*vm).secondaryColor.blue(),
                            (*vm).secondaryColor.green(),
                            (*vm).secondaryColor.red(),
                            0,
                        );
                        let finalBlue = anm_get_int_var(vm, ci, 4) as u8;
                        let finalGreen = anm_get_int_var(vm, ci, 3) as u8;
                        let finalRed = anm_get_int_var(vm, ci, 2) as u8;
                        let finalColor =
                            AnmColorView::from_channels(finalBlue, finalGreen, finalRed, 0);
                        let duration = anm_get_int_var(vm, ci, 0);
                        let mode = (*ci).args.timedInterpolation.interpolationMode;
                        (*vm).StartSecondaryColorInterpolation(
                            &initialColor,
                            &finalColor,
                            duration,
                            mode,
                        );
                    }
                    ANM_OP_ALPHA2_TIME => {
                        let duration = anm_get_int_var(vm, ci, 0);
                        let mode = (*ci).args.timedInterpolation.interpolationMode;
                        let initialAlpha = (*vm).secondaryColor.alpha();
                        let finalAlpha = anm_get_int_var(vm, ci, 2) as u8;
                        (*vm).StartSecondaryAlphaInterpolation(
                            duration,
                            mode,
                            initialAlpha,
                            finalAlpha,
                        );
                    }
                    ANM_OP_ROTATION_TIME => {
                        let fx = anm_get_timed_vector_float_var(vm, ci, 2);
                        let fy = anm_get_timed_vector_float_var(vm, ci, 3);
                        let fz = anm_get_timed_vector_float_var(vm, ci, 4);
                        let finalRotation = AnmFloat3View::from_xyz(fx, fy, fz);
                        let duration = anm_get_int_var(vm, ci, 0);
                        (*vm).rotationInterpolation.duration = duration;
                        (*vm).rotationInterpolation.initialTangent = g_AnmZeroVector491C14;
                        (*vm).rotationInterpolation.finalTangent = g_AnmZeroVector491C14;
                        (*vm).rotationInterpolation.mode =
                            (*ci).args.timedVectorMode.interpolationMode;
                        (*vm).rotationInterpolation.initial = (*vm).rotation;
                        (*vm).rotationInterpolation.r#final = finalRotation;
                        (*vm).rotationInterpolation.ResetTimer();
                        (*vm).set_updateRotation(1);
                    }
                    ANM_OP_SCALE_TIME => {
                        let fx = anm_get_float_var(vm, ci, 2);
                        let fy = anm_get_float_var(vm, ci, 3);
                        let finalScale = AnmFloat2View::from_xy(fx, fy);
                        let initialScale = AnmFloat2View::from_xy((*vm).scaleX, (*vm).scaleY);
                        let duration = anm_get_int_var(vm, ci, 0);
                        let mode = (*ci).args.timedInterpolation.interpolationMode;
                        (*vm).StartScaleInterpolation(duration, mode, &initialScale, &finalScale);
                        (*vm).set_updateScale(1);
                    }
                    ANM_OP_RENDER_MODE => {
                        let value = (*ci).args.dwordState.value as u32;
                        (*vm).set_renderMode(value);
                        if (*vm).renderMode() == 10 {
                            (*vm).InitializePulsingRadialTrail();
                        }
                    }
                    ANM_OP_COMMIT_POSITION => {
                        (*vm).position = (*vm).positionOffset;
                        (*vm).positionOffset.x = 0.0f32;
                        (*vm).positionOffset.y = 0.0f32;
                        (*vm).positionOffset.z = 0.0f32;
                    }
                    ANM_OP_ALLOC_VERTICES => {
                        (*vm).set_renderMode(9);
                        let count = anm_get_int_var(vm, ci, 0);
                        let size = (count as u32 as usize)
                            .wrapping_mul(core::mem::size_of::<AnmGeneratedVertexPairView>());
                        let ptr = if size == 0 {
                            null_mut()
                        } else {
                            let layout =
                                std::alloc::Layout::from_size_align(size, 8).unwrap();
                            std::alloc::alloc(layout) as *mut c_void
                        };
                        (*vm).generatedVertices = ptr;
                    }
                    ANM_OP_I_SET => {
                        let p = anm_get_int_var_ptr(vm, ci, 0);
                        let value = anm_get_int_var(vm, ci, 1);
                        *p = value;
                    }
                    ANM_OP_F_SET => {
                        let p = anm_get_float_var_ptr(vm, ci, 0);
                        let value = anm_get_float_var(vm, ci, 1);
                        *p = value;
                    }
                    ANM_OP_I_SET_ADD => {
                        let p = anm_get_int_var_ptr(vm, ci, 0);
                        let a = anm_get_int_var(vm, ci, 1);
                        let b = anm_get_int_var(vm, ci, 2);
                        *p = (a as u32).wrapping_add(b as u32) as i32;
                    }
                    ANM_OP_F_SET_ADD => {
                        let p = anm_get_float_var_ptr(vm, ci, 0);
                        let a = anm_get_float_var(vm, ci, 1);
                        let b = anm_get_float_var(vm, ci, 2);
                        *p = a + b;
                    }
                    ANM_OP_I_SET_SUB => {
                        let p = anm_get_int_var_ptr(vm, ci, 0);
                        let a = anm_get_int_var(vm, ci, 1);
                        let b = anm_get_int_var(vm, ci, 2);
                        *p = (a as u32).wrapping_sub(b as u32) as i32;
                    }
                    ANM_OP_F_SET_SUB => {
                        let p = anm_get_float_var_ptr(vm, ci, 0);
                        let a = anm_get_float_var(vm, ci, 1);
                        let b = anm_get_float_var(vm, ci, 2);
                        *p = a - b;
                    }
                    ANM_OP_I_SET_MUL => {
                        let p = anm_get_int_var_ptr(vm, ci, 0);
                        let a = anm_get_int_var(vm, ci, 1);
                        let b = anm_get_int_var(vm, ci, 2);
                        *p = (a as u32).wrapping_mul(b as u32) as i32;
                    }
                    ANM_OP_F_SET_MUL => {
                        let p = anm_get_float_var_ptr(vm, ci, 0);
                        let a = anm_get_float_var(vm, ci, 1);
                        let b = anm_get_float_var(vm, ci, 2);
                        *p = a * b;
                    }
                    ANM_OP_I_SET_DIV => {
                        let p = anm_get_int_var_ptr(vm, ci, 0);
                        let a = anm_get_int_var(vm, ci, 1);
                        let b = anm_get_int_var(vm, ci, 2);
                        *p = a / b;
                    }
                    ANM_OP_F_SET_DIV => {
                        let p = anm_get_float_var_ptr(vm, ci, 0);
                        let a = anm_get_float_var(vm, ci, 1);
                        let b = anm_get_float_var(vm, ci, 2);
                        *p = a / b;
                    }
                    ANM_OP_I_SET_MOD => {
                        let p = anm_get_int_var_ptr(vm, ci, 0);
                        let a = anm_get_int_var(vm, ci, 1);
                        let b = anm_get_int_var(vm, ci, 2);
                        *p = a % b;
                    }
                    ANM_OP_F_SET_MOD => {
                        let p = anm_get_float_var_ptr(vm, ci, 0);
                        let a = anm_get_float_var(vm, ci, 1);
                        let b = anm_get_float_var(vm, ci, 2);
                        *p = a % b;
                    }
                    ANM_OP_I_ADD => {
                        let p = anm_get_int_var_ptr(vm, ci, 0);
                        let rhs = anm_get_int_var(vm, ci, 1);
                        *p = (*p as u32).wrapping_add(rhs as u32) as i32;
                    }
                    ANM_OP_F_ADD => {
                        let p = anm_get_float_var_ptr(vm, ci, 0);
                        *p += anm_get_float_var(vm, ci, 1);
                    }
                    ANM_OP_I_SUB => {
                        let p = anm_get_int_var_ptr(vm, ci, 0);
                        let rhs = anm_get_int_var(vm, ci, 1);
                        *p = (*p as u32).wrapping_sub(rhs as u32) as i32;
                    }
                    ANM_OP_F_SUB => {
                        let p = anm_get_float_var_ptr(vm, ci, 0);
                        *p -= anm_get_float_var(vm, ci, 1);
                    }
                    ANM_OP_I_MUL => {
                        let p = anm_get_int_var_ptr(vm, ci, 0);
                        let rhs = anm_get_int_var(vm, ci, 1);
                        *p = (*p as u32).wrapping_mul(rhs as u32) as i32;
                    }
                    ANM_OP_F_MUL => {
                        let p = anm_get_float_var_ptr(vm, ci, 0);
                        *p *= anm_get_float_var(vm, ci, 1);
                    }
                    ANM_OP_I_DIV => {
                        let p = anm_get_int_var_ptr(vm, ci, 0);
                        *p /= anm_get_int_var(vm, ci, 1);
                    }
                    ANM_OP_F_DIV => {
                        let p = anm_get_float_var_ptr(vm, ci, 0);
                        *p /= anm_get_float_var(vm, ci, 1);
                    }
                    ANM_OP_I_MOD => {
                        let p = anm_get_int_var_ptr(vm, ci, 0);
                        *p %= anm_get_int_var(vm, ci, 1);
                    }
                    ANM_OP_F_MOD => {
                        let p = anm_get_float_var_ptr(vm, ci, 0);
                        let a = anm_get_float_var(vm, ci, 0);
                        let b = anm_get_float_var(vm, ci, 1);
                        *p = a % b;
                    }
                    ANM_OP_I_SET_RANDOM => {
                        let p = anm_get_int_var_ptr(vm, ci, 0);
                        let range = anm_get_int_var(vm, ci, 1) as u32;
                        let value = if (*vm).useAlternateRng() != 0 {
                            AnmRandomU32InRange(&mut crate::Rng::g_AlternateRngView, range)
                        } else {
                            AnmRandomU32InRange(&mut crate::Rng::g_RngView, range)
                        };
                        *p = value as i32;
                    }
                    ANM_OP_F_SET_RANDOM => {
                        let base = anm_get_float_var(vm, ci, 1);
                        let randomValue = if (*vm).useAlternateRng() != 0 {
                            base * crate::Rng::g_AlternateRngView.GetRandomF32()
                        } else {
                            base * crate::Rng::g_RngView.GetRandomF32()
                        };
                        let p = anm_get_float_var_ptr(vm, ci, 0);
                        *p = randomValue;
                    }
                    ANM_OP_F_SIN => {
                        let value = anm_get_float_var(vm, ci, 1);
                        let p = anm_get_float_var_ptr(vm, ci, 0);
                        *p = value.sin();
                    }
                    ANM_OP_F_COS => {
                        let value = anm_get_float_var(vm, ci, 1);
                        let p = anm_get_float_var_ptr(vm, ci, 0);
                        *p = value.cos();
                    }
                    ANM_OP_F_TAN => {
                        let value = anm_get_float_var(vm, ci, 1);
                        let p = anm_get_float_var_ptr(vm, ci, 0);
                        *p = value.tan();
                    }
                    ANM_OP_F_ACOS => {
                        let value = anm_get_float_var(vm, ci, 1);
                        let p = anm_get_float_var_ptr(vm, ci, 0);
                        *p = value.acos();
                    }
                    ANM_OP_F_ATAN => {
                        let value = anm_get_float_var(vm, ci, 1);
                        let p = anm_get_float_var_ptr(vm, ci, 0);
                        *p = value.atan();
                    }
                    ANM_OP_NORMALIZE_ANGLE => {
                        let value = anm_get_float_var(vm, ci, 0);
                        let p = anm_get_float_var_ptr(vm, ci, 0);
                        *p = AddNormalizeAngle(value, 0.0f32);
                    }
                    ANM_OP_FLAG28 => {
                        let value = (*ci).args.byteState.value as u32;
                        (*vm).set_flag28(value);
                    }
                    ANM_OP_RENDER_LAYER => {
                        (*vm).renderLayer = (*ci).args.byteState.value as u32;
                    }
                    ANM_OP_USE_SECONDARY_COLOR => {
                        let value = (*ci).args.byteState.value as u32;
                        (*vm).set_useSecondaryColor(value);
                    }
                    ANM_OP_FLAG27 => {
                        let value = (*ci).args.byteState.value as u32;
                        (*vm).set_flag27(value);
                    }
                    ANM_OP_ALTERNATE_RNG => {
                        let value = (*ci).args.byteState.value as u32;
                        (*vm).set_useAlternateRng(value);
                    }
                    ANM_OP_I_JUMP_EQ | ANM_OP_F_JUMP_EQ | ANM_OP_I_JUMP_NE
                    | ANM_OP_F_JUMP_NE | ANM_OP_I_JUMP_LT | ANM_OP_F_JUMP_LT
                    | ANM_OP_I_JUMP_LE | ANM_OP_F_JUMP_LE | ANM_OP_I_JUMP_GT
                    | ANM_OP_F_JUMP_GT | ANM_OP_I_JUMP_GE | ANM_OP_F_JUMP_GE => {
                        let take = match opcode {
                            ANM_OP_I_JUMP_EQ => {
                                anm_get_int_var(vm, ci, 0) == anm_get_int_var(vm, ci, 1)
                            }
                            ANM_OP_F_JUMP_EQ => {
                                anm_get_float_var(vm, ci, 0) == anm_get_float_var(vm, ci, 1)
                            }
                            ANM_OP_I_JUMP_NE => {
                                anm_get_int_var(vm, ci, 0) != anm_get_int_var(vm, ci, 1)
                            }
                            ANM_OP_F_JUMP_NE => {
                                anm_get_float_var(vm, ci, 0) != anm_get_float_var(vm, ci, 1)
                            }
                            ANM_OP_I_JUMP_LT => {
                                anm_get_int_var(vm, ci, 0) < anm_get_int_var(vm, ci, 1)
                            }
                            ANM_OP_F_JUMP_LT => {
                                anm_get_float_var(vm, ci, 0) < anm_get_float_var(vm, ci, 1)
                            }
                            ANM_OP_I_JUMP_LE => {
                                anm_get_int_var(vm, ci, 0) <= anm_get_int_var(vm, ci, 1)
                            }
                            ANM_OP_F_JUMP_LE => {
                                anm_get_float_var(vm, ci, 0) <= anm_get_float_var(vm, ci, 1)
                            }
                            ANM_OP_I_JUMP_GT => {
                                anm_get_int_var(vm, ci, 0) > anm_get_int_var(vm, ci, 1)
                            }
                            ANM_OP_F_JUMP_GT => {
                                anm_get_float_var(vm, ci, 0) > anm_get_float_var(vm, ci, 1)
                            }
                            ANM_OP_I_JUMP_GE => {
                                anm_get_int_var(vm, ci, 0) >= anm_get_int_var(vm, ci, 1)
                            }
                            ANM_OP_F_JUMP_GE => {
                                anm_get_float_var(vm, ci, 0) >= anm_get_float_var(vm, ci, 1)
                            }
                            _ => false,
                        };
                        if take {
                            let targetTime = (*ci).args.conditionalJump.targetTime;
                            let offset = (*ci).args.conditionalJump.scriptByteOffset;
                            (*vm).scriptTimer.SetCurrent(targetTime);
                            (*vm).currentInstruction =
                                (*(*vm).beginningOfScript).AtByteOffset(offset);
                            continue 'outer;
                        }
                    }
                    _ => {}
                }

                (*vm).currentInstruction = (*ci).Next();
            }

            // stop: frame-end updates (angular velocity, scale growth, UV scroll,
            // flag13 offset, interpolations, generated radial vertices).
            if (*vm).angularVelocity.x != 0.0f32 {
                (*vm).rotation.x = AddNormalizeAngle(
                    (*vm).rotation.x,
                    g_AnmGameSpeed * (*vm).angularVelocity.x,
                );
                (*vm).set_updateRotation(1);
            }
            if (*vm).angularVelocity.y != 0.0f32 {
                (*vm).rotation.y = AddNormalizeAngle(
                    (*vm).rotation.y,
                    g_AnmGameSpeed * (*vm).angularVelocity.y,
                );
                (*vm).set_updateRotation(1);
            }
            if (*vm).angularVelocity.z != 0.0f32 {
                (*vm).rotation.z = AddNormalizeAngle(
                    (*vm).rotation.z,
                    g_AnmGameSpeed * (*vm).angularVelocity.z,
                );
                (*vm).set_updateRotation(1);
            }

            if (*vm).scaleGrowth.y != 0.0f32 {
                (*vm).scaleY += g_AnmGameSpeed * (*vm).scaleGrowth.y;
                (*vm).set_updateScale(1);
            }
            if (*vm).scaleGrowth.x != 0.0f32 {
                (*vm).scaleX += g_AnmGameSpeed * (*vm).scaleGrowth.x;
                (*vm).set_updateScale(1);
                (*vm).set_updateRotation(1);
            }

            (*vm).uvScrollX += g_AnmGameSpeed * (*vm).uvScrollVelocityX;
            if (*vm).uvScrollX >= 1.0f32 {
                (*vm).uvScrollX -= 1.0f32;
            } else if (*vm).uvScrollX < 0.0f32 {
                (*vm).uvScrollX += 1.0f32;
            }
            (*vm).uvScrollY += g_AnmGameSpeed * (*vm).uvScrollVelocityY;
            if (*vm).uvScrollY >= 1.0f32 {
                (*vm).uvScrollY -= 1.0f32;
            } else if (*vm).uvScrollY < 0.0f32 {
                (*vm).uvScrollY += 1.0f32;
            }

            if (*vm).flag13() != 0 {
                (*vm).positionOffset += g_AnmPositionOffsetDelta;
            }

            if (*vm).positionInterpolation.duration != 0 {
                let mut value = AnmFloat3View::new();
                let evaluated = (*vm).positionInterpolation.Evaluate(&mut value);
                if (*vm).useAlternatePosition() == 0 {
                    (*vm).position = *evaluated;
                } else {
                    (*vm).alternatePosition = *evaluated;
                }
            }
            if (*vm).primaryColorInterpolation.duration != 0 {
                let value = (*vm).primaryColorInterpolation.Evaluate();
                (*vm).primaryColor.set_red(value.z as u8);
                (*vm).primaryColor.set_green(value.y as u8);
                (*vm).primaryColor.set_blue(value.x as u8);
            }
            if (*vm).primaryAlphaInterpolation.duration != 0 {
                let value = (*vm).primaryAlphaInterpolation.Evaluate() as u8;
                (*vm).primaryColor.set_alpha(value);
            }
            if (*vm).scaleInterpolation.duration != 0 {
                let mut value = AnmFloat2View::new();
                let evaluated = (*vm).scaleInterpolation.Evaluate(&mut value);
                (*vm).scaleX = (*evaluated).x;
                (*vm).scaleY = (*evaluated).y;
                (*vm).set_updateScale(1);
            }
            if (*vm).rotationInterpolation.duration != 0 {
                let mut value = AnmFloat3View::new();
                let evaluated = (*vm).rotationInterpolation.Evaluate(&mut value);
                (*vm).rotation = *evaluated;
                (*vm).set_updateRotation(1);
            }
            if (*vm).secondaryColorInterpolation.duration != 0 {
                let value = (*vm).secondaryColorInterpolation.Evaluate();
                (*vm).secondaryColor.set_red(value.z as u8);
                (*vm).secondaryColor.set_green(value.y as u8);
                (*vm).secondaryColor.set_blue(value.x as u8);
            }
            if (*vm).secondaryAlphaInterpolation.duration != 0 {
                let value = (*vm).secondaryAlphaInterpolation.Evaluate() as u8;
                (*vm).secondaryColor.set_alpha(value);
            }

            if (*vm).renderMode() == 9
                && !(*vm).generatedVertices.is_null()
                && !(*vm).loadedSprite.is_null()
            {
                let vertexCount = (*vm).intVar0;
                let mut angleValue = (*vm).rotation.z;
                let countMinusOne = anm_signed_count_minus_one(vertexCount);
                let angle = 6.2831855f32 / countMinusOne as f32;
                let verticesBase = (*vm).generatedVertices as *mut AnmRenderVertexView;
                let mut vertex = verticesBase;
                let mut textureV = 0.0f32;
                let textureStep = (*vm).intVar1 as f32 / countMinusOne as f32;

                let mut vertexIndex: i32 = 0;
                while vertexIndex < countMinusOne {
                    (*vertex).rhw = 1.0f32;
                    (*vertex).set_color((*vm).primaryColor.raw());
                    (*vertex).set_u((*(*vm).loadedSprite).uStart + (*vm).uvScrollX);
                    (*vertex).set_v(textureV + (*vm).uvScrollY);
                    anm_script_vector_from_angle_magnitude(
                        vertex,
                        angleValue,
                        (*vm).scaleX * 0.5f32 + (*vm).scaleY,
                    );
                    (*vertex).z = 0.0f32;
                    (*vertex).x += (*vm).position.x + (*vm).positionOffset.x;
                    (*vertex).y += (*vm).position.y + (*vm).positionOffset.y;
                    (*vertex).z += (*vm).position.z + (*vm).positionOffset.z;
                    vertex = vertex.add(1);

                    (*vertex).rhw = 1.0f32;
                    (*vertex).set_color((*vm).primaryColor.raw());
                    (*vertex).set_u((*(*vm).loadedSprite).uEnd + (*vm).uvScrollX);
                    (*vertex).set_v(textureV + (*vm).uvScrollY);
                    anm_script_vector_from_angle_magnitude(
                        vertex,
                        angleValue,
                        (*vm).scaleY - (*vm).scaleX * 0.5f32,
                    );
                    (*vertex).z = 0.0f32;
                    let translation = AnmFloat3View::from_xyz(
                        (*vm).position.x + (*vm).positionOffset.x,
                        (*vm).position.y + (*vm).positionOffset.y,
                        (*vm).position.z + (*vm).positionOffset.z,
                    );
                    (*vertex).x += translation.x;
                    (*vertex).y += translation.y;
                    (*vertex).z += translation.z;
                    vertex = vertex.add(1);

                    textureV += textureStep;
                    angleValue = AddNormalizeAngle(angleValue, angle);
                    vertexIndex = (vertexIndex as u32).wrapping_add(1) as i32;
                }

                *vertex = *verticesBase;
                (*vertex).set_v(textureV + (*vm).uvScrollY);
                let secondDestination = anm_vertex_at_word(vertex, 1u32);
                let secondSource = anm_vertex_at_word(verticesBase, 1u32);
                *secondDestination = *secondSource;
                (*secondDestination).set_v(textureV + (*vm).uvScrollY);
            }

            (*vm).scriptTimer.Tick();
            g_AnmGameSpeed = savedGameSpeed;
            0
        }
    }
}

// ---------------------------------------------------------------------------
// AnmManager.cpp: ExecuteScript helpers (target 0x0043EE30)
// ---------------------------------------------------------------------------

#[inline]
fn anm_signed_count_minus_one(count: i32) -> i32 {
    (count as u32).wrapping_sub(1) as i32
}

#[inline]
fn anm_vertex_at_word(base: *mut AnmRenderVertexView, index: u32) -> *mut AnmRenderVertexView {
    let stride = core::mem::size_of::<AnmRenderVertexView>() as u32;
    (base as *mut u8).wrapping_add(index.wrapping_mul(stride) as usize)
        as *mut AnmRenderVertexView
}

#[inline]
unsafe fn anm_script_vector_from_angle_magnitude(
    vertex: *mut AnmRenderVertexView,
    angle: f32,
    magnitude: f32,
) {
    (*vertex).x = angle.cos() * magnitude;
    (*vertex).y = angle.sin() * magnitude;
}

#[inline]
unsafe fn anm_get_int_var(
    vm: *mut AnmVmView,
    ci: *mut AnmRawInstructionView,
    arg: usize,
) -> i32 {
    let raw = (*ci).args.scalarArgs[arg].integer;
    if ((*ci).variableMask as u32 & (1u32 << arg)) != 0 {
        (*vm).GetIntVar(raw)
    } else {
        raw
    }
}

#[inline]
unsafe fn anm_get_float_var(
    vm: *mut AnmVmView,
    ci: *mut AnmRawInstructionView,
    arg: usize,
) -> f32 {
    let raw = (*ci).args.scalarArgs[arg].real;
    if ((*ci).variableMask as u32 & (1u32 << arg)) != 0 {
        (*vm).GetFloatVar(raw)
    } else {
        raw
    }
}

#[inline]
unsafe fn anm_get_timed_vector_float_var(
    vm: *mut AnmVmView,
    ci: *mut AnmRawInstructionView,
    arg: usize,
) -> f32 {
    let raw = (*ci).args.timedVectorTarget.target[arg - 2].real;
    if ((*ci).variableMask as u32 & (1u32 << arg)) != 0 {
        (*vm).GetFloatVar(raw)
    } else {
        raw
    }
}

#[inline]
unsafe fn anm_get_int_var_ptr(
    vm: *mut AnmVmView,
    ci: *mut AnmRawInstructionView,
    arg: usize,
) -> *mut i32 {
    let base = core::ptr::addr_of_mut!((*ci).args) as *mut u8;
    let word = base.add(arg * 4) as *mut i32;
    (*vm).GetIntVarPtr(word, (*ci).variableMask, arg as u32)
}

#[inline]
unsafe fn anm_get_float_var_ptr(
    vm: *mut AnmVmView,
    ci: *mut AnmRawInstructionView,
    arg: usize,
) -> *mut f32 {
    let base = core::ptr::addr_of_mut!((*ci).args) as *mut u8;
    let word = base.add(arg * 4) as *mut f32;
    (*vm).GetFloatVarPtr(word, (*ci).variableMask, arg as u32)
}

unsafe fn anm_handle_interrupt(vm: *mut AnmVmView) -> bool {
    let mut cursor = (*vm).beginningOfScript;
    let mut fallback: *mut AnmRawInstructionView = null_mut();
    loop {
        if (*cursor).opcode == ANM_OP_INTERRUPT_LABEL
            && (*vm).pendingInterrupt as i32 == (*cursor).args.interruptLabel.labelId
        {
            break;
        }
        if (*cursor).opcode == ANM_OP_END {
            break;
        }
        if (*cursor).opcode == ANM_OP_INTERRUPT_LABEL
            && (*cursor).args.interruptLabel.labelId == -1
        {
            fallback = cursor;
        }
        cursor = (*cursor).Next();
    }
    (*vm).pendingInterrupt = 0;
    (*vm).set_stopped(0);
    if (*cursor).opcode != ANM_OP_INTERRUPT_LABEL {
        if fallback.is_null() {
            (*vm).scriptTimer.Add(-1.0f32);
            return false;
        }
        cursor = fallback;
    }
    (*vm).interruptReturnTimer = (*vm).scriptTimer;
    (*vm).interruptReturnInstruction = (*vm).currentInstruction;
    (*vm).scriptTimer.SetCurrent((*cursor).time as i32);
    (*vm).currentInstruction = (*cursor).Next();
    (*vm).set_visible(1);
    true
}

unsafe fn anm_attach_script_child(vm: *mut AnmVmView, child_id: &mut AnmVmIdView) {
    let child = child_id.GetVm();
    if child.is_null() {
        return;
    }
    let child_node = core::ptr::addr_of_mut!((*child).layerNode);
    (*vm).layerNode.InsertAfter(child_node);
    (*child).alternatePosition = (*vm).position;
    (*child).positionOffset = (*vm).positionOffset;
}

// ---------------------------------------------------------------------------
// AnmManager.cpp: AnmLoadedView::CreateVm* factories and pulsing radial stub
// ---------------------------------------------------------------------------

unsafe fn anm_load_primary_back_vm(
    resource: *mut AnmLoadedView,
    scriptIndex: i32,
    renderLayer: u32,
) -> *mut AnmVmView {
    let manager = g_AnmRenderManagerView;
    if manager.is_null() {
        return null_mut();
    }
    let vm = (*manager).AllocateVm();
    if vm.is_null() {
        return null_mut();
    }
    (*vm).renderLayer = renderLayer;
    (*vm).flags35C |= 0x4000_0000u32;
    (*resource).InitializeVm(vm, scriptIndex);
    vm
}

impl AnmLoadedView {
    pub fn CreateVmVariant0(&mut self, scriptIndex: i32, renderLayer: u32) -> AnmVmIdView {
        unsafe {
            let vm = anm_load_primary_back_vm(core::ptr::from_mut(self), scriptIndex, renderLayer);
            let manager = g_AnmRenderManagerView;
            if manager.is_null() || vm.is_null() {
                return AnmVmIdView::new();
            }
            (*manager).AddVmVariant0(vm)
        }
    }

    pub fn CreateVmVariant1(&mut self, scriptIndex: i32, renderLayer: u32) -> AnmVmIdView {
        unsafe {
            let manager = g_AnmRenderManagerView;
            if manager.is_null() {
                return AnmVmIdView::new();
            }
            let vm = (*manager).AllocateVm();
            if vm.is_null() {
                return AnmVmIdView::new();
            }
            (*vm).renderLayer = renderLayer;
            (*vm).flags35C |= 0x4000_0000u32;
            self.InitializeVm(vm, scriptIndex);
            (*manager).AddVmVariant1(vm)
        }
    }

    pub fn CreateVmVariant2(&mut self, scriptIndex: i32, renderLayer: u32) -> AnmVmIdView {
        unsafe {
            let manager = g_AnmRenderManagerView;
            if manager.is_null() {
                return AnmVmIdView::new();
            }
            let vm = (*manager).AllocateVm();
            if vm.is_null() {
                return AnmVmIdView::new();
            }
            (*vm).renderLayer = renderLayer;
            (*vm).flags35C |= 0x4000_0000u32;
            self.InitializeVm(vm, scriptIndex);
            (*manager).AddVmVariant2(vm)
        }
    }

    pub fn CreateVmVariant3(&mut self, scriptIndex: i32, renderLayer: u32) -> AnmVmIdView {
        unsafe {
            let manager = g_AnmRenderManagerView;
            if manager.is_null() {
                return AnmVmIdView::new();
            }
            let vm = (*manager).AllocateVm();
            if vm.is_null() {
                return AnmVmIdView::new();
            }
            (*vm).renderLayer = renderLayer;
            (*vm).flags35C |= 0x4000_0000u32;
            self.InitializeVm(vm, scriptIndex);
            (*manager).AddVmVariant3(vm)
        }
    }

    pub fn CreateVmAtScreenVariant0(
        &mut self,
        scriptIndex: i32,
        position: *const AnmFloat3View,
    ) -> AnmVmIdView {
        unsafe {
            let manager = g_AnmRenderManagerView;
            if manager.is_null() {
                return AnmVmIdView::new();
            }
            let vm = (*manager).AllocateVm();
            if vm.is_null() {
                return AnmVmIdView::new();
            }
            (*vm).flags35C |= 0x4000_0000u32;
            (*vm).renderLayer = 0;
            (*vm).positionOffset = *position;
            crate::AnmLoadedStartScript::StartAnmLoadedScript(
                core::ptr::from_mut(self),
                vm,
                scriptIndex,
            );
            (*manager).AddVmVariant0(vm)
        }
    }

    pub fn CreateVmAtWorldVariant0(
        &mut self,
        scriptIndex: i32,
        position: *const AnmFloat3View,
    ) -> AnmVmIdView {
        unsafe {
            let manager = g_AnmRenderManagerView;
            if manager.is_null() {
                return AnmVmIdView::new();
            }
            let vm = (*manager).AllocateVm();
            if vm.is_null() {
                return AnmVmIdView::new();
            }
            let flags = (*vm).flags35C;
            (*vm).renderLayer = 0;
            (*vm).flags35C = flags | 0x4000_0000u32;
            (*vm).positionOffset.x = (*position).x + 224.0f32;
            (*vm).positionOffset.y = (*position).y + 16.0f32;
            (*vm).positionOffset.z = (*position).z;
            crate::AnmLoadedStartScript::StartAnmLoadedScript(
                core::ptr::from_mut(self),
                vm,
                scriptIndex,
            );
            (*manager).AddVmVariant0(vm)
        }
    }

    pub fn CreateVmAtScreenVariant1(
        &mut self,
        scriptIndex: i32,
        position: *const AnmFloat3View,
    ) -> AnmVmIdView {
        unsafe {
            let manager = g_AnmRenderManagerView;
            if manager.is_null() {
                return AnmVmIdView::new();
            }
            let vm = (*manager).AllocateVm();
            if vm.is_null() {
                return AnmVmIdView::new();
            }
            (*vm).flags35C |= 0x4000_0000u32;
            (*vm).renderLayer = 0;
            (*vm).positionOffset = *position;
            crate::AnmLoadedStartScript::StartAnmLoadedScript(
                core::ptr::from_mut(self),
                vm,
                scriptIndex,
            );
            (*manager).AddVmVariant1(vm)
        }
    }

    pub fn CreateVmAtWorldVariant1(
        &mut self,
        scriptIndex: i32,
        position: *const AnmFloat3View,
    ) -> AnmVmIdView {
        unsafe {
            let manager = g_AnmRenderManagerView;
            if manager.is_null() {
                return AnmVmIdView::new();
            }
            let vm = (*manager).AllocateVm();
            if vm.is_null() {
                return AnmVmIdView::new();
            }
            let flags = (*vm).flags35C;
            (*vm).renderLayer = 0;
            (*vm).flags35C = flags | 0x4000_0000u32;
            (*vm).positionOffset.x = (*position).x + 224.0f32;
            (*vm).positionOffset.y = (*position).y + 16.0f32;
            (*vm).positionOffset.z = (*position).z;
            crate::AnmLoadedStartScript::StartAnmLoadedScript(
                core::ptr::from_mut(self),
                vm,
                scriptIndex,
            );
            (*manager).AddVmVariant1(vm)
        }
    }

    pub fn CreateVmAtScreenVariant2(
        &mut self,
        scriptIndex: i32,
        position: *const AnmFloat3View,
    ) -> AnmVmIdView {
        unsafe {
            let manager = g_AnmRenderManagerView;
            if manager.is_null() {
                return AnmVmIdView::new();
            }
            let vm = (*manager).AllocateVm();
            if vm.is_null() {
                return AnmVmIdView::new();
            }
            (*vm).flags35C |= 0x4000_0000u32;
            (*vm).renderLayer = 0;
            (*vm).positionOffset = *position;
            crate::AnmLoadedStartScript::StartAnmLoadedScript(
                core::ptr::from_mut(self),
                vm,
                scriptIndex,
            );
            (*manager).AddVmVariant2(vm)
        }
    }

    pub fn CreateVmAtWorldVariant2(
        &mut self,
        scriptIndex: i32,
        position: *const AnmFloat3View,
    ) -> AnmVmIdView {
        unsafe {
            let manager = g_AnmRenderManagerView;
            if manager.is_null() {
                return AnmVmIdView::new();
            }
            let vm = (*manager).AllocateVm();
            if vm.is_null() {
                return AnmVmIdView::new();
            }
            let flags = (*vm).flags35C;
            (*vm).renderLayer = 0;
            (*vm).flags35C = flags | 0x4000_0000u32;
            (*vm).positionOffset.x = (*position).x + 224.0f32;
            (*vm).positionOffset.y = (*position).y + 16.0f32;
            (*vm).positionOffset.z = (*position).z;
            crate::AnmLoadedStartScript::StartAnmLoadedScript(
                core::ptr::from_mut(self),
                vm,
                scriptIndex,
            );
            (*manager).AddVmVariant2(vm)
        }
    }

    pub fn CreateVmAtScreenVariant3(
        &mut self,
        scriptIndex: i32,
        position: *const AnmFloat3View,
    ) -> AnmVmIdView {
        unsafe {
            let manager = g_AnmRenderManagerView;
            if manager.is_null() {
                return AnmVmIdView::new();
            }
            let vm = (*manager).AllocateVm();
            if vm.is_null() {
                return AnmVmIdView::new();
            }
            (*vm).flags35C |= 0x4000_0000u32;
            (*vm).renderLayer = 0;
            (*vm).positionOffset = *position;
            crate::AnmLoadedStartScript::StartAnmLoadedScript(
                core::ptr::from_mut(self),
                vm,
                scriptIndex,
            );
            (*manager).AddVmVariant3(vm)
        }
    }

    pub fn CreateVmAtWorldVariant3(
        &mut self,
        scriptIndex: i32,
        position: *const AnmFloat3View,
    ) -> AnmVmIdView {
        unsafe {
            let manager = g_AnmRenderManagerView;
            if manager.is_null() {
                return AnmVmIdView::new();
            }
            let vm = (*manager).AllocateVm();
            if vm.is_null() {
                return AnmVmIdView::new();
            }
            let flags = (*vm).flags35C;
            (*vm).renderLayer = 0;
            (*vm).flags35C = flags | 0x4000_0000u32;
            (*vm).positionOffset.x = (*position).x + 224.0f32;
            (*vm).positionOffset.y = (*position).y + 16.0f32;
            (*vm).positionOffset.z = (*position).z;
            crate::AnmLoadedStartScript::StartAnmLoadedScript(
                core::ptr::from_mut(self),
                vm,
                scriptIndex,
            );
            (*manager).AddVmVariant3(vm)
        }
    }
}

impl AnmVmView {
    // AnmManager.cpp: AnmVmView::InitializePulsingRadialTrail (not ported yet;
    // called only by ANM_OP_RENDER_MODE == 10).
    pub fn InitializePulsingRadialTrail(&mut self) -> i32 {
        todo!("AnmManager.cpp: AnmVmView::InitializePulsingRadialTrail not ported yet")
    }
}

// VM tree/list management, lifecycle and update helpers from AnmManager.cpp.
impl AnmRenderManagerView {
    // AnmManager.cpp: AnmRenderManagerView::SetVmPendingInterrupt
    // Sends one interrupt to a VM and, for a root VM, to every following node
    // in its child layer chain.
    pub fn SetVmPendingInterrupt(&mut self, id: AnmVmIdView, interrupt: i16) {
        let vm = self.FindVm(id);
        if vm.is_null() {
            return;
        }
        unsafe {
            (*vm).pendingInterrupt = interrupt;
            if !(*vm).layerNode.previous.is_null() {
                return;
            }

            let mut node = (*vm).layerNode.next;
            while !node.is_null() {
                let child = (*node).owner as *mut AnmVmView;
                if !child.is_null() {
                    (*child).pendingInterrupt = interrupt;
                }
                node = (*node).next;
            }
        }
    }

    // AnmManager.cpp: AnmRenderManagerView::SetVmPendingInterruptAndExecute
    // Same propagation, then advances each affected VM through the executor
    // (ExecuteScript is still a todo!() stub).
    pub fn SetVmPendingInterruptAndExecute(&mut self, id: AnmVmIdView, interrupt: i16) {
        let vm = self.FindVm(id);
        if vm.is_null() {
            return;
        }
        unsafe {
            (*vm).pendingInterrupt = interrupt;
            let _ = AnmRenderManagerView::ExecuteScript(vm);
            if !(*vm).layerNode.previous.is_null() {
                return;
            }

            let mut node = (*vm).layerNode.next;
            while !node.is_null() {
                let child = (*node).owner as *mut AnmVmView;
                if !child.is_null() {
                    (*child).pendingInterrupt = interrupt;
                    let _ = AnmRenderManagerView::ExecuteScript(child);
                }
                node = (*node).next;
            }
        }
    }

    // AnmManager.cpp: AnmRenderManagerView::SetVmPosition
    // Updates the screen-space offset of a VM tree.
    pub fn SetVmPosition(&mut self, id: AnmVmIdView, position: &AnmFloat3View) {
        let vm = self.FindVm(id);
        if vm.is_null() {
            return;
        }
        unsafe {
            (*vm).positionOffset = *position;
            if !(*vm).layerNode.previous.is_null() {
                return;
            }

            let mut node = (*vm).layerNode.next;
            while !node.is_null() {
                let child = (*node).owner as *mut AnmVmView;
                if !child.is_null() {
                    (*child).positionOffset = *position;
                }
                node = (*node).next;
            }
        }
    }

    // AnmManager.cpp: AnmRenderManagerView::SetVmWorldPosition
    // Applies TH10's playfield origin (+224, +16) before propagating the
    // position through the same VM tree.
    pub fn SetVmWorldPosition(&mut self, id: AnmVmIdView, position: &AnmFloat3View) {
        let vm = self.FindVm(id);
        if vm.is_null() {
            return;
        }
        unsafe {
            (*vm).positionOffset.x = position.x + 224.0f32;
            (*vm).positionOffset.y = position.y + 16.0f32;
            (*vm).positionOffset.z = position.z;
            if !(*vm).layerNode.previous.is_null() {
                return;
            }

            let mut node = (*vm).layerNode.next;
            while !node.is_null() {
                let child = (*node).owner as *mut AnmVmView;
                if !child.is_null() {
                    (*child).positionOffset.x = position.x + 224.0f32;
                    (*child).positionOffset.y = position.y + 16.0f32;
                    (*child).positionOffset.z = position.z;
                }
                node = (*node).next;
            }
        }
    }

    // AnmManager.cpp: AnmRenderManagerView::GetVmPosition
    pub fn GetVmPosition(&mut self, id: AnmVmIdView) -> *mut AnmFloat3View {
        let vm = self.FindVm(id);
        if vm.is_null() {
            return null_mut();
        }
        unsafe { core::ptr::addr_of_mut!((*vm).positionOffset) }
    }

    // AnmManager.cpp: AnmRenderManagerView::MarkLoadedVmsForDeletion
    // Scans both manager-order lists and marks every VM backed by the selected
    // loaded ANM resource.
    pub fn MarkLoadedVmsForDeletion(&mut self, loaded: *mut AnmLoadedView) {
        const deletionFlag: u32 = 0x0400_0000u32;
        unsafe {
            let mut node = self.primaryVmListHead;
            while !node.is_null() {
                let nextNode = (*node).next;
                let vm = (*node).owner as *mut AnmVmView;
                if !vm.is_null() && (*vm).anmFile == loaded {
                    (*vm).flags35C |= deletionFlag;
                }
                node = nextNode;
            }

            node = self.secondaryVmListHead;
            while !node.is_null() {
                let nextNode = (*node).next;
                let vm = (*node).owner as *mut AnmVmView;
                if !vm.is_null() && (*vm).anmFile == loaded {
                    (*vm).flags35C |= deletionFlag;
                }
                node = nextNode;
            }
        }
    }

    // AnmManager.cpp: AnmRenderManagerView::AllocateVm
    // Tries the current 4096-VM inline pool slot, then the next slot, and
    // falls back to a separately allocated (Box) VM when both are occupied.
    pub fn AllocateVm(&mut self) -> *mut AnmVmView {
        unsafe {
            let this: *mut AnmRenderManagerView = core::ptr::from_mut(self);
            let mut index = ((*this).nextVmPoolIndex as u32 % 0x1000u32) as usize;
            let mut vm: *mut AnmVmView = core::ptr::addr_of_mut!((*this).vmPool[index]);

            if (*this).vmPoolUsed[index] != 0 {
                index = (index + 1) % 0x1000;
                (*this).nextVmPoolIndex = index as i32;
                vm = core::ptr::addr_of_mut!((*this).vmPool[index]);
                if (*this).vmPoolUsed[index] != 0 {
                    let raw = Box::into_raw(Box::new(core::mem::zeroed::<AnmVmView>()));
                    (*raw).Initialize();
                    vm = raw;
                } else {
                    (*this).vmPoolUsed[index] = 1;
                }
            } else {
                (*this).vmPoolUsed[index] = 1;
            }

            (*this).nextVmPoolIndex =
                ((((*this).nextVmPoolIndex as u32 % 0x1000u32) + 1) % 0x1000u32) as i32;
            vm
        }
    }

    // AnmManager.cpp: AnmRenderManagerView::AddVmVariant0
    // Appends to the primary VM list back.
    pub fn AddVmVariant0(&mut self, vm: *mut AnmVmView) -> AnmVmIdView {
        *AddVmToPrimaryBack(self, vm)
    }

    // Shared id assignment for AddVmVariant1/2/3: post-increment nextVmId,
    // skip zero, store into vm->id and return the id.
    fn AdvanceNextVmId(&mut self, vm: *mut AnmVmView) -> AnmVmIdView {
        self.nextVmId.post_increment();
        if self.nextVmId == AnmVmIdView::new() {
            self.nextVmId.post_increment();
        }
        unsafe {
            if !vm.is_null() {
                (*vm).id = self.nextVmId.value;
            }
        }
        self.nextVmId
    }

    // AnmManager.cpp: AnmRenderManagerView::AddVmVariant1
    // Appends to the secondary VM list back.
    pub fn AddVmVariant1(&mut self, vm: *mut AnmVmView) -> AnmVmIdView {
        if vm.is_null() {
            return self.nextVmId;
        }
        unsafe {
            let node = core::ptr::addr_of_mut!((*vm).managerNode);
            (*node).owner = vm as *mut c_void;
            (*node).next = null_mut();
            (*node).previous = null_mut();

            if self.secondaryVmListHead.is_null() {
                self.secondaryVmListHead = node;
            } else {
                let tail = self.secondaryVmListTail;
                (*tail).InsertAfter(node);
            }
            self.secondaryVmListTail = node;
        }
        self.AdvanceNextVmId(vm)
    }

    // AnmManager.cpp: AnmRenderManagerView::AddVmVariant2
    // Inserts at the primary VM list head.
    pub fn AddVmVariant2(&mut self, vm: *mut AnmVmView) -> AnmVmIdView {
        if vm.is_null() {
            return self.nextVmId;
        }
        unsafe {
            let node = core::ptr::addr_of_mut!((*vm).managerNode);
            (*node).owner = vm as *mut c_void;
            (*node).next = null_mut();
            (*node).previous = null_mut();

            if self.primaryVmListHead.is_null() {
                self.primaryVmListTail = node;
            } else {
                (*node).InsertAfter(self.primaryVmListHead);
            }
            self.primaryVmListHead = node;
        }
        self.AdvanceNextVmId(vm)
    }

    // AnmManager.cpp: AnmRenderManagerView::AddVmVariant3
    // Inserts at the secondary VM list head.
    pub fn AddVmVariant3(&mut self, vm: *mut AnmVmView) -> AnmVmIdView {
        if vm.is_null() {
            return self.nextVmId;
        }
        unsafe {
            let node = core::ptr::addr_of_mut!((*vm).managerNode);
            (*node).owner = vm as *mut c_void;
            (*node).next = null_mut();
            (*node).previous = null_mut();

            if self.secondaryVmListHead.is_null() {
                self.secondaryVmListTail = node;
            } else {
                (*node).InsertAfter(self.secondaryVmListHead);
            }
            self.secondaryVmListHead = node;
        }
        self.AdvanceNextVmId(vm)
    }

    // AnmManager.cpp: AnmRenderManagerView::UpdatePrimaryVms
    // Rebuilds draw layers 0 through 18 from the primary VM ordering. Deleted
    // VMs are removed immediately; surviving VMs are appended to the transient
    // draw chain selected by renderLayer. ExecuteScript is still a stub.
    pub fn UpdatePrimaryVms(&mut self) -> i32 {
        unsafe {
            let mut drawLayerTails: [*mut AnmVmView; 20] = [null_mut(); 20];
            let mut layer: usize = 0;
            let mut sentinel: *mut AnmVmView = self.drawLayerSentinels.as_mut_ptr();

            loop {
                drawLayerTails[layer] = sentinel;
                (*sentinel).nextInDrawLayer = null_mut();
                layer += 1;
                sentinel = sentinel.add(1);
                if layer >= 19 {
                    break;
                }
            }

            let mut node = self.primaryVmListHead;
            while !node.is_null() {
                let vm = (*node).owner as *mut AnmVmView;
                let next = (*node).next;

                if ((*vm).flags35C & 0x0400_0000u32) != 0 {
                    self.RemoveVm(vm);
                } else {
                    if let Some(callback) = (*vm).positionCallback {
                        let _ = callback(vm);
                    }

                    if AnmRenderManagerView::ExecuteScript(vm) != 0 {
                        self.RemoveVm(vm);
                    } else {
                        let renderLayer = (*vm).renderLayer as usize;
                        let tail = drawLayerTails[renderLayer];
                        (*tail).nextInDrawLayer = vm;
                        drawLayerTails[renderLayer] = vm;
                        (*vm).nextInDrawLayer = null_mut();
                    }
                }

                self.vmsProcessedThisFrame = self.vmsProcessedThisFrame.wrapping_add(1);
                node = next;
            }
        }
        1
    }

    // AnmManager.cpp: AnmRenderManagerView::UpdateSecondaryVms
    // Rebuilds the secondary manager list into reserved draw layer 19 and
    // resets the shared processed count before visiting VMs.
    pub fn UpdateSecondaryVms(&mut self) -> i32 {
        unsafe {
            let sentinel = core::ptr::addr_of_mut!(self.drawLayerSentinels[19]);
            (*sentinel).nextInDrawLayer = null_mut();
            let mut tail = sentinel;
            self.vmsProcessedThisFrame = 0;

            let mut node = self.secondaryVmListHead;
            while !node.is_null() {
                let vm = (*node).owner as *mut AnmVmView;
                let next = (*node).next;

                if ((*vm).flags35C & 0x0400_0000u32) != 0 {
                    self.RemoveVm(vm);
                } else {
                    if let Some(callback) = (*vm).positionCallback {
                        let _ = callback(vm);
                    }

                    if AnmRenderManagerView::ExecuteScript(vm) != 0 {
                        self.RemoveVm(vm);
                    } else {
                        (*tail).nextInDrawLayer = vm;
                        tail = vm;
                        (*vm).nextInDrawLayer = null_mut();
                    }
                }

                self.vmsProcessedThisFrame = self.vmsProcessedThisFrame.wrapping_add(1);
                node = next;
            }
        }
        1
    }

    // AnmManager.cpp: AnmRenderManagerView::RemoveVm
    // Unlinks both intrusive VM nodes. Inline-pool VMs are reset in place and
    // made available to AllocateVm; heap fallbacks (Box) are freed.
    pub fn RemoveVm(&mut self, vm: *mut AnmVmView) -> i32 {
        if vm.is_null() {
            return 0;
        }
        unsafe {
            let node = core::ptr::addr_of_mut!((*vm).managerNode);

            if node == self.primaryVmListTail {
                self.primaryVmListTail = (*node).previous;
            }
            if node == self.primaryVmListHead {
                self.primaryVmListHead = (*node).next;
            }
            if node == self.secondaryVmListTail {
                self.secondaryVmListTail = (*node).previous;
            }
            if node == self.secondaryVmListHead {
                self.secondaryVmListHead = (*node).next;
            }

            if !(*node).next.is_null() {
                (*(*node).next).previous = (*node).previous;
            }
            if !(*node).previous.is_null() {
                (*(*node).previous).next = (*node).next;
            }
            (*node).next = null_mut();
            (*node).previous = null_mut();

            let node = core::ptr::addr_of_mut!((*vm).layerNode);
            if !(*node).next.is_null() {
                (*(*node).next).previous = (*node).previous;
            }
            if !(*node).previous.is_null() {
                (*(*node).previous).next = (*node).next;
            }
            (*node).next = null_mut();
            (*node).previous = null_mut();

            let poolStart = self.vmPool.as_mut_ptr();
            let poolEnd = poolStart.add(0x1000);
            if vm >= poolStart && vm < poolEnd {
                // offset_from is only evaluated once vm is known to lie inside
                // the vmPool allocation.
                let index = vm.offset_from(poolStart) as usize;
                self.vmPoolUsed[index] = 0;
                if !(*vm).generatedVertices.is_null() {
                    // TODO(AnmManager.cpp): free(vm->generatedVertices) once the
                    // generated-vertex allocation/ownership is ported
                    // (malloc/free -> Vec/Box).
                }
                (*vm).generatedVertices = null_mut();
                (*vm).Initialize();
            } else {
                // Heap fallback VMs are created in AllocateVm via Box::into_raw.
                drop(Box::from_raw(vm));
            }
        }
        0
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AnmViewportView {
    pub x: u32,
    pub y: u32,
    pub width: u32,
    pub height: u32,
    pub minZ: f32,
    pub maxZ: f32,
}

impl AnmViewportView {
    pub const fn new() -> Self {
        Self {
            x: 0,
            y: 0,
            width: 0,
            height: 0,
            minZ: 0.0,
            maxZ: 0.0,
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AnmViewportOwnerView {
    pub unknown000: [u8; 0x030],
    pub cameraRight: AnmFloat3View,
    pub unknown03C: [u8; 0x010],
    pub viewMatrix: AnmMatrixView,
    pub projectionMatrix: AnmMatrixView,
    pub viewport: AnmViewportView,
}

impl AnmViewportOwnerView {
    pub const fn new() -> Self {
        Self {
            unknown000: [0; 0x030],
            cameraRight: AnmFloat3View::new(),
            unknown03C: [0; 0x010],
            viewMatrix: AnmMatrixView::new(),
            projectionMatrix: AnmMatrixView::new(),
            viewport: AnmViewportView::new(),
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AnmPhotoBlendView {
    pub nearDistance: f32,
    pub farDistance: f32,
    pub blue: f32,
    pub green: f32,
    pub red: f32,
    pub unknown14: f32,
    pub farColor: AnmColorView,
}

impl AnmPhotoBlendView {
    pub const fn new() -> Self {
        Self {
            nearDistance: 0.0,
            farDistance: 0.0,
            blue: 0.0,
            green: 0.0,
            red: 0.0,
            unknown14: 0.0,
            farColor: AnmColorView::ZERO,
        }
    }
}

pub struct AnmErrorLoggerView;

// ---------------------------------------------------------------------------
// Header-declared globals (placeholder zero/null initialization only; real
// owners/initialization belong to AnmManager.cpp / ProductData / Main ports).
// ---------------------------------------------------------------------------

pub static mut g_AnmGameSpeed: f32 = 1.0;

pub static mut g_AsciiManagerView: *mut AsciiManagerView = null_mut();

pub static mut g_AnmRenderManagerView: *mut AnmRenderManagerView = null_mut();

pub static mut g_Direct3DDevice: *mut D3d9DeviceView = null_mut();

pub static mut g_AnmQuadVertices: [AnmRenderVertexView; 4] = [AnmRenderVertexView::ZERO; 4];
pub static mut g_AnmQuadVerticesNoDiffuse: [AnmRenderVertexNoDiffuseView; 4] =
    [AnmRenderVertexNoDiffuseView::new(); 4];
pub static mut g_AnmBackgroundQuadVertices: [AnmRenderVertexNoDiffuseView; 4] =
    [AnmRenderVertexNoDiffuseView::new(); 4];

pub static mut g_AnmViewportOwner: *mut AnmViewportOwnerView = null_mut();
pub static mut g_AnmBackgroundCameraPosition: AnmFloat3View = AnmFloat3View::new();
pub static mut g_AnmZeroVector491C14: AnmFloat3View = AnmFloat3View::new();
pub static mut g_AnmPosition491DA0: AnmFloat3View = AnmFloat3View::new();
pub static mut g_AnmPositionOffsetDelta: AnmFloat3View = AnmFloat3View::new();
pub static mut g_AnmPhotoBlend: AnmPhotoBlendView = AnmPhotoBlendView::new();

pub static mut g_AnmFileSystemView: *mut c_void = null_mut();
pub static mut g_AnmPreloadStopRequested: i8 = 0;
pub static mut g_AnmHardwareFlags: u8 = 0;

// Real format/bytes-per-pixel tables are initialized by the AnmManager.cpp /
// ProductData port; zero placeholders for now.
pub static g_AnmTextureFormats: [u32; 6] = [0; 6];
pub static g_AnmTextureBytesPerPixel: [u32; 6] = [0; 6];

pub static mut g_AnmBackbufferFormat: u32 = 0;
pub static mut g_AnmChainView: *mut c_void = null_mut();
pub static mut g_AnmErrorLoggerView: AnmErrorLoggerView = AnmErrorLoggerView;

// Original type is `unsigned char g_AnmChainCriticalSection[];` (incomplete
// array, complete definition in a .cpp). 24 bytes matches the x86 Win32
// CRITICAL_SECTION; the Chain/Platform port may replace this storage later.
pub static mut g_AnmChainCriticalSection: [u8; 24] = [0; 24];
pub static mut g_AnmChainMutationDepth: u8 = 0;

// ---------------------------------------------------------------------------
// Header inline helper
// ---------------------------------------------------------------------------

// static __forceinline AnmVmIdView &AddVmToPrimaryBack(
//     AnmRenderManagerView &manager, AnmVmView *vm)
pub fn AddVmToPrimaryBack(
    manager: &mut AnmRenderManagerView,
    vm: *mut AnmVmView,
) -> &mut AnmVmIdView {
    unsafe {
        let node = &mut (*vm).managerNode as *mut AnmVmLayerNodeView;
        (*node).owner = vm as *mut c_void;
        (*node).next = null_mut();
        (*node).previous = null_mut();

        if manager.primaryVmListHead.is_null() {
            manager.primaryVmListHead = node;
        } else {
            (*manager.primaryVmListTail).InsertAfter(node);
        }
        manager.primaryVmListTail = node;

        manager.nextVmId.post_increment();
        if manager.nextVmId == AnmVmIdView::new() {
            manager.nextVmId.post_increment();
        }
        (*vm).id = manager.nextVmId.value;
        &mut manager.nextVmId
    }
}

// AnmManager.cpp: AnmSetVmScriptIndexAndExecute
// Resolves an existing VM ID through the shared manager, selects its new
// loaded-ANM script and immediately executes that script.
pub fn AnmSetVmScriptIndexAndExecute(vmId: *const u32, scriptIndex: i32) {
    if vmId.is_null() {
        return;
    }
    let manager = unsafe { g_AnmRenderManagerView };
    if manager.is_null() {
        return;
    }
    let id = AnmVmIdView::from_value(unsafe { *vmId } as i32);
    let vm = unsafe { (*manager).FindVm(id) };
    if vm.is_null() {
        return;
    }
    unsafe {
        let anm = (*vm).anmFile;
        if !anm.is_null() {
            (*anm).SetAndExecuteScriptIdx(vm, scriptIndex);
        }
    }
}

// AnmManager.cpp: PlayerMarkManagedVmPending
// Owner-local bridge to the shared manager's MarkVmForDeletion.
pub fn PlayerMarkManagedVmPending(vmId: u32) {
    let manager = unsafe { g_AnmRenderManagerView };
    if manager.is_null() {
        return;
    }
    unsafe {
        (*manager).MarkVmForDeletion(AnmVmIdView::from_value(vmId as i32));
    }
}

// AnmManager.cpp: PlayerMarkManagedVmPendingWithManager
pub fn PlayerMarkManagedVmPendingWithManager(manager: *mut AnmRenderManagerView, vmId: u32) {
    if manager.is_null() {
        return;
    }
    unsafe {
        (*manager).MarkVmForDeletion(AnmVmIdView::from_value(vmId as i32));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn float3_and_float2_arithmetic() {
        let a = AnmFloat3View::from_xyz(1.0, 2.0, 3.0);
        let b = AnmFloat3View::from_xyz(0.5, 0.5, 0.5);
        assert_eq!(a - b, AnmFloat3View::from_xyz(0.5, 1.5, 2.5));
        assert_eq!(a + b, AnmFloat3View::from_xyz(1.5, 2.5, 3.5));
        assert_eq!(a * 2.0, AnmFloat3View::from_xyz(2.0, 4.0, 6.0));
        let mut c = a;
        c += b;
        assert_eq!(c, AnmFloat3View::from_xyz(1.5, 2.5, 3.5));

        let p = AnmFloat2View::from_xy(3.0, -2.0);
        let q = AnmFloat2View::from_xy(1.0, 2.0);
        assert_eq!(p - q, AnmFloat2View::from_xy(2.0, -4.0));
        assert_eq!(p + q, AnmFloat2View::from_xy(4.0, 0.0));
        assert_eq!(p * 0.5, AnmFloat2View::from_xy(1.5, -1.0));
        let mut r = p;
        r += q;
        assert_eq!(r, AnmFloat2View::from_xy(4.0, 0.0));
    }

    #[test]
    fn int3_operators_and_scale_slot_order() {
        // Ctor argument order is (x, z, y).
        let v = AnmInt3View::from_xzy(1, 2, 3);
        assert_eq!((v.x, v.y, v.z), (1, 3, 2));

        let a = AnmInt3View::from_xzy(10, -20, 30); // x=10, y=30, z=-20
        assert_eq!((a.x, a.y, a.z), (10, 30, -20));
        let scaled = a.Scale(0.5);
        assert_eq!((scaled.x, scaled.y, scaled.z), (5, 15, -10));

        let sum = AnmInt3View { x: 1, y: 2, z: 3 } + AnmInt3View {
            x: 10,
            y: 20,
            z: 30,
        };
        assert_eq!((sum.x, sum.y, sum.z), (11, 22, 33));
        let diff = AnmInt3View { x: 1, y: 2, z: 3 } - AnmInt3View {
            x: 10,
            y: 20,
            z: 30,
        };
        assert_eq!((diff.x, diff.y, diff.z), (-9, -18, -27));

        let wrap = AnmInt3View::from_xzy(i32::MAX, 0, 0) + AnmInt3View::from_xzy(1, 0, 0);
        assert_eq!(wrap.x, i32::MIN);
    }

    #[test]
    fn color_view_channels() {
        let c = AnmColorView::from_channels(0x11, 0x22, 0x33, 0x44);
        assert_eq!(c.blue(), 0x11);
        assert_eq!(c.green(), 0x22);
        assert_eq!(c.red(), 0x33);
        assert_eq!(c.alpha(), 0x44);
        assert_eq!(c.raw(), 0x4433_2211);

        let mut d = AnmColorView::from_value(0);
        d.set_alpha(0xaa);
        d.set_red(0x12);
        assert_eq!(d.alpha(), 0xaa);
        assert_eq!(d.red(), 0x12);
        assert_eq!(d.blue(), 0);
    }

    #[test]
    fn variable_argument_mask() {
        let mask = AnmVariableArgumentMaskView { bits: 0b1010 };
        assert!(!mask.SelectsVariable(0));
        assert!(mask.SelectsVariable(1));
        assert!(!mask.SelectsVariable(2));
        assert!(mask.SelectsVariable(3));
        assert!(!mask.SelectsVariable(4));
        assert!(!mask.SelectsVariable(32));
        assert_eq!(core::mem::size_of::<AnmVariableArgumentMaskView>(), 2);
    }

    #[test]
    fn vm_timer_tick_and_set_current() {
        let mut timer = AnmVmTimerView::new();
        let mut scale: f32 = 1.0;
        timer.scale = &mut scale as *mut f32;
        timer.current = 5;
        timer.previous = 0;
        timer.subframe = 5.0;
        timer.Tick();
        assert_eq!(timer.previous, 5);
        assert_eq!(timer.current, 6);
        assert_eq!(timer.subframe, 6.0);

        let mut slow = AnmVmTimerView::new();
        let mut half: f32 = 0.5;
        slow.scale = &mut half as *mut f32;
        slow.current = 0;
        slow.subframe = 0.0;
        slow.Tick();
        assert_eq!(slow.previous, 0);
        assert_eq!(slow.current, 0);
        assert_eq!(slow.subframe, 0.5);
        slow.Tick();
        assert_eq!(slow.previous, 0);
        assert_eq!(slow.current, 1);
        assert_eq!(slow.subframe, 1.0);

        let mut fresh = AnmVmTimerView::new();
        fresh.SetCurrent(10);
        assert_eq!(fresh.flags & 1, 1);
        assert_eq!(fresh.current, 10);
        assert_eq!(fresh.subframe, 10.0);
        assert_eq!(fresh.previous, 9);
        assert_eq!(
            fresh.scale,
            unsafe { core::ptr::addr_of_mut!(g_AnmGameSpeed) }
        );
    }

    #[test]
    fn raw_instruction_layout_and_cursor() {
        assert_eq!(core::mem::size_of::<AnmRawInstructionView>(), 48);
        assert_eq!(core::mem::offset_of!(AnmRawInstructionView, opcode), 0x00);
        assert_eq!(core::mem::offset_of!(AnmRawInstructionView, size), 0x02);
        assert_eq!(core::mem::offset_of!(AnmRawInstructionView, time), 0x04);
        assert_eq!(
            core::mem::offset_of!(AnmRawInstructionView, variableMask),
            0x06
        );
        assert_eq!(core::mem::offset_of!(AnmRawInstructionView, args), 0x08);
        assert_eq!(core::mem::size_of::<AnmRawInstructionArgsView>(), 40);
        assert_eq!(core::mem::size_of::<AnmTimedVector3TargetOperandsView>(), 0x14);
        assert_eq!(core::mem::offset_of!(AnmTimedVector3TargetOperandsView, target), 0x08);
        assert_eq!(core::mem::size_of::<AnmJumpOperandsView>(), 8);
        assert_eq!(core::mem::size_of::<AnmDecrementJumpOperandsView>(), 12);
        assert_eq!(core::mem::size_of::<AnmConditionalJumpOperandsView>(), 0x10);
        assert_eq!(core::mem::size_of::<AnmRenderStateOperandPairView>(), 4);
        assert_eq!(core::mem::offset_of!(AnmRenderStateOperandPairView, stateB), 2);
        assert_eq!(core::mem::size_of::<AnmTimedInterpolationOperandsView>(), 8);
        assert_eq!(
            core::mem::offset_of!(AnmTimedInterpolationOperandsView, interpolationMode),
            4
        );

        let mut inst = AnmRawInstructionView {
            opcode: ANM_OP_NOP,
            size: 4,
            time: 0,
            variableMask: 0,
            args: AnmRawInstructionArgsView {
                intArgs: [0; 10],
            },
        };
        assert_eq!(inst.variableArgs().bits, 0);
        assert_eq!(inst.opcode, 0);

        let mut buffer = [0u32; 16];
        unsafe {
            let base = buffer.as_mut_ptr() as *mut AnmRawInstructionView;
            (*base).size = 4;
            let next = (*base).Next();
            assert_eq!(next as usize, base as usize + 4);
            let back = (*base).AtByteOffset(-4);
            assert_eq!(back as usize, base as usize - 4);
        }
    }

    #[test]
    fn key_struct_sizes_and_offsets() {
        assert_eq!(core::mem::size_of::<AnmFloat3View>(), 0x0c);
        assert_eq!(core::mem::size_of::<AnmFloat4View>(), 0x10);
        assert_eq!(core::mem::size_of::<AnmFloat2View>(), 0x08);
        assert_eq!(core::mem::size_of::<AnmColorView>(), 0x04);
        assert_eq!(core::mem::size_of::<AnmInt3View>(), 0x0c);
        assert_eq!(core::mem::size_of::<AnmMatrixView>(), 0x40);
        // AnmVmTimerView and interpolation views contain a pointer, so their
        // native 32-bit layout is checked in the cfg(target_pointer_width="32")
        // test below.
        assert_eq!(core::mem::size_of::<AnmRawEntryView>(), 0x40);
        assert_eq!(core::mem::offset_of!(AnmRawEntryView, nextOffset), 0x38);
        assert_eq!(core::mem::size_of::<AnmRawSpriteView>(), 0x14);
        assert_eq!(core::mem::size_of::<AnmTextureHeaderView>(), 0x10);
        assert_eq!(core::mem::size_of::<AsciiManagerStringView>(), 0x68);
        assert_eq!(core::mem::size_of::<AnmTextureUvView>(), 0x08);
        assert_eq!(core::mem::size_of::<AnmRenderVertexView>(), 0x1c);
        assert_eq!(core::mem::offset_of!(AnmRenderVertexView, diffuse), 0x10);
        assert_eq!(core::mem::offset_of!(AnmRenderVertexView, uv), 0x14);
        assert_eq!(core::mem::size_of::<AnmGeneratedVertexPairView>(), 0x38);
        assert_eq!(core::mem::offset_of!(AnmGeneratedVertexPairView, second), 0x1c);
        assert_eq!(core::mem::size_of::<PulsingRadialTrailDataView>(), 0x4b0);
        assert_eq!(core::mem::size_of::<AnmUntexturedVertexView>(), 0x14);
        assert_eq!(core::mem::size_of::<AnmRenderVertexNoDiffuseView>(), 0x18);
        assert_eq!(core::mem::size_of::<AnmViewportView>(), 0x18);
        assert_eq!(core::mem::size_of::<AnmViewportOwnerView>(), 0xe4);
        assert_eq!(
            core::mem::offset_of!(AnmViewportOwnerView, cameraRight),
            0x030
        );
        assert_eq!(core::mem::offset_of!(AnmViewportOwnerView, viewMatrix), 0x04c);
        assert_eq!(
            core::mem::offset_of!(AnmViewportOwnerView, projectionMatrix),
            0x08c
        );
        assert_eq!(core::mem::offset_of!(AnmViewportOwnerView, viewport), 0x0cc);
        assert_eq!(core::mem::size_of::<AnmPhotoBlendView>(), 0x1c);
        assert_eq!(core::mem::offset_of!(AnmPhotoBlendView, farColor), 0x18);
        assert_eq!(core::mem::size_of::<AnmVmIdView>(), 0x04);
    }

    #[test]
    fn vertex_alias_accessors() {
        let mut v = AnmRenderVertexView::ZERO;
        v.set_color(0x1122_3344);
        assert_eq!(v.color(), 0x1122_3344);
        assert_eq!(unsafe { v.diffuse.value }, 0x1122_3344);
        v.set_u(0.25);
        v.set_v(0.75);
        assert_eq!(v.u(), 0.25);
        assert_eq!(v.v(), 0.75);
        assert_eq!(v.uv.x, 0.25);
        assert_eq!(v.uv.y, 0.75);

        let mut u = AnmUntexturedVertexView::ZERO;
        u.set_w(2.0);
        assert_eq!(u.u, 2.0);
        assert_eq!(u.w(), 2.0);
        u.set_color(0x3f80_0000); // 1.0f bits
        assert_eq!(u.v, 1.0);
        assert_eq!(u.color(), 0x3f80_0000);
    }

    #[cfg(target_pointer_width = "32")]
    #[test]
    fn anm_layout_matches_native_32bit() {
        assert_eq!(core::mem::size_of::<AnmVmTimerView>(), 0x14);
        assert_eq!(core::mem::size_of::<AnmVmFloat3InterpolationView>(), 0x4c);
        assert_eq!(core::mem::size_of::<AnmVmColorInterpolationView>(), 0x4c);
        assert_eq!(core::mem::size_of::<AnmVmAlphaInterpolationView>(), 0x2c);
        assert_eq!(core::mem::size_of::<AnmVmFloat2InterpolationView>(), 0x3c);

        assert_eq!(core::mem::size_of::<AnmVmView>(), 0x3ac);
        assert_eq!(core::mem::offset_of!(AnmVmView, managerNode), 0x004);
        assert_eq!(core::mem::offset_of!(AnmVmView, layerNode), 0x010);
        assert_eq!(core::mem::offset_of!(AnmVmView, nextInDrawLayer), 0x01c);
        assert_eq!(core::mem::offset_of!(AnmVmView, rotation), 0x024);
        assert_eq!(
            core::mem::offset_of!(AnmVmView, positionInterpolation),
            0x070
        );
        assert_eq!(core::mem::offset_of!(AnmVmView, position), 0x334);
        assert_eq!(core::mem::offset_of!(AnmVmView, generatedVertices), 0x358);
        assert_eq!(core::mem::offset_of!(AnmVmView, flags35C), 0x35c);
        assert_eq!(core::mem::offset_of!(AnmVmView, activeSpriteIndex), 0x384);
        assert_eq!(core::mem::offset_of!(AnmVmView, glyphWidth), 0x3a0);
        assert_eq!(core::mem::offset_of!(AnmVmView, glyphHeight), 0x3a1);

        assert_eq!(core::mem::size_of::<AnmSpriteView>(), 0x44);
        assert_eq!(core::mem::offset_of!(AnmSpriteView, uStart), 0x20);
        assert_eq!(core::mem::offset_of!(AnmSpriteView, vEnd), 0x2c);
        assert_eq!(core::mem::size_of::<AnmLoadedView>(), 0x130);
        assert_eq!(core::mem::offset_of!(AnmLoadedView, rawData), 0x108);
        assert_eq!(core::mem::offset_of!(AnmLoadedView, mapData), 0x12c);
        assert_eq!(core::mem::size_of::<AnmTextureEntryView>(), 0x10);
        assert_eq!(core::mem::size_of::<AsciiManagerView>(), 0x89ac);
        assert_eq!(core::mem::offset_of!(AsciiManagerView, primaryVm014), 0x014);
        assert_eq!(core::mem::offset_of!(AsciiManagerView, secondaryVm3C0), 0x3c0);
        assert_eq!(core::mem::offset_of!(AsciiManagerView, strings), 0x76c);
        assert_eq!(core::mem::offset_of!(AsciiManagerView, guiStrings), 0x6f6c);
        assert_eq!(
            core::mem::offset_of!(AsciiManagerView, numStrings),
            0x896c
        );

        assert_eq!(core::mem::size_of::<AnmRenderManagerView>(), 0x732460);
        assert_eq!(
            core::mem::offset_of!(AnmRenderManagerView, vmPool),
            0x068
        );
        assert_eq!(
            core::mem::offset_of!(AnmRenderManagerView, nextVmPoolIndex),
            0x3ad068
        );
        assert_eq!(
            core::mem::offset_of!(AnmRenderManagerView, primaryVm),
            0x3ad130
        );
        assert_eq!(
            core::mem::offset_of!(AnmRenderManagerView, vertexBuffer),
            0x3adacc
        );
        assert_eq!(
            core::mem::offset_of!(AnmRenderManagerView, nextVmId),
            0x732454
        );
        assert_eq!(
            core::mem::offset_of!(AnmRenderManagerView, useMixColor),
            0x73245c
        );
    }

    #[test]
    fn vm_timer_initialize_and_add() {
        let mut timer = AnmVmTimerView::new();
        let mut scale: f32 = 1.0;
        timer.scale = &mut scale as *mut f32;
        timer.flags = 5;
        timer.current = 9;
        timer.previous = 9;
        timer.subframe = 9.0;
        timer.Initialize();
        assert_eq!(timer.current, 0);
        assert_eq!(timer.previous, -999999);
        assert_eq!(timer.subframe, 0.0);
        assert_eq!(timer.flags, 5);
        assert_eq!(timer.scale, &mut scale as *mut f32);

        timer.current = 5;
        timer.previous = 0;
        timer.subframe = 5.0;
        timer.Add(0.5);
        assert_eq!(timer.previous, 5);
        assert_eq!(timer.current, 5);
        assert!((timer.subframe - 5.5).abs() < 0.0001);

        timer.Add(0.75);
        assert_eq!(timer.previous, 5);
        assert_eq!(timer.current, 6);
        assert!((timer.subframe - 6.25).abs() < 0.0001);

        let mut slow = AnmVmTimerView::new();
        let mut half: f32 = 0.5;
        slow.scale = &mut half as *mut f32;
        slow.current = 0;
        slow.previous = 0;
        slow.subframe = 0.0;
        slow.Add(4.0);
        assert_eq!(slow.previous, 0);
        assert_eq!(slow.current, 2);
        assert_eq!(slow.subframe, 2.0);

        // Decrement goes through Add with a negated value.
        slow.current = 2;
        slow.previous = 0;
        slow.subframe = 2.0;
        slow.Decrement(4);
        assert_eq!(slow.previous, 2);
        assert_eq!(slow.current, 0);
        assert_eq!(slow.subframe, 0.0);
    }

    #[test]
    fn matrix_set_identity_and_layer_insert_after() {
        let mut matrix = AnmMatrixView::new();
        matrix.values = [3.0; 16];
        matrix.SetIdentity();
        for i in 0..16 {
            let expected = if (i % 5) == 0 { 1.0 } else { 0.0 };
            assert_eq!(matrix.values[i], expected);
        }

        let mut a = AnmVmLayerNodeView {
            owner: null_mut(),
            next: null_mut(),
            previous: null_mut(),
        };
        let mut b = AnmVmLayerNodeView {
            owner: null_mut(),
            next: null_mut(),
            previous: null_mut(),
        };
        let mut c = AnmVmLayerNodeView {
            owner: null_mut(),
            next: null_mut(),
            previous: null_mut(),
        };
        let mut d = AnmVmLayerNodeView {
            owner: null_mut(),
            next: null_mut(),
            previous: null_mut(),
        };
        unsafe {
            let ap = &mut a as *mut AnmVmLayerNodeView;
            let bp = &mut b as *mut AnmVmLayerNodeView;
            let cp = &mut c as *mut AnmVmLayerNodeView;
            let dp = &mut d as *mut AnmVmLayerNodeView;

            (*ap).InsertAfter(bp);
            assert_eq!((*ap).next, bp);
            assert_eq!((*bp).previous, ap);
            assert!((*bp).next.is_null());

            // Inserting after a node with a successor splices it in between.
            (*ap).InsertAfter(cp);
            assert_eq!((*ap).next, cp);
            assert_eq!((*cp).previous, ap);
            assert_eq!((*cp).next, bp);
            assert_eq!((*bp).previous, cp);

            // Inserting after a tail node (next == NULL) just appends.
            (*bp).InsertAfter(dp);
            assert_eq!((*bp).next, dp);
            assert_eq!((*dp).previous, bp);
            assert!((*dp).next.is_null());
            assert_eq!((*cp).next, bp);
        }
    }

    #[test]
    fn vm_initialize_uses_real_helpers() {
        let mut vm: AnmVmView = unsafe { core::mem::MaybeUninit::zeroed().assume_init() };
        let saved_pos = AnmFloat3View::from_xyz(12.0, 34.0, 56.0);
        vm.positionOffset = saved_pos;
        vm.renderLayer = 7;
        vm.flags35C = 0xffff_ffff;
        vm.scaleX = 5.0;
        vm.scaleY = 6.0;
        vm.primaryColor = AnmColorView::from_value(0);
        vm.scriptTimer.current = 99;
        vm.scriptTimer.previous = 99;
        vm.scriptTimer.subframe = 3.5;

        vm.Initialize();

        assert_eq!(vm.positionOffset, saved_pos);
        assert_eq!(vm.renderLayer, 7);
        assert_eq!(vm.flagsLow16(), 7);
        assert_eq!(vm.scaleX, 1.0);
        assert_eq!(vm.scaleY, 1.0);
        assert_eq!(unsafe { vm.primaryColor.value }, 0xffff_ffff);
        assert_eq!(vm.scriptTimer.current, 0);
        assert_eq!(vm.scriptTimer.previous, -999999);
        assert_eq!(vm.scriptTimer.subframe, 0.0);
        assert_eq!(vm.matrix23C.values[0], 1.0);
        assert_eq!(vm.matrix23C.values[5], 1.0);
        assert_eq!(vm.matrix23C.values[10], 1.0);
        assert_eq!(vm.matrix23C.values[15], 1.0);
        assert_eq!(vm.matrix23C.values[1], 0.0);
        assert_eq!(vm.matrix23C.values[14], 0.0);

        let vm_ptr = &mut vm as *mut AnmVmView as *mut c_void;
        assert_eq!(vm.managerNode.owner, vm_ptr);
        assert_eq!(vm.layerNode.owner, vm_ptr);
        assert!(vm.managerNode.next.is_null());
        assert!(vm.managerNode.previous.is_null());
        assert!(vm.layerNode.next.is_null());
        assert!(vm.layerNode.previous.is_null());
    }

    use crate::Platform::g_PlatformTestLock;

    fn zeroed_vm() -> AnmVmView {
        unsafe { core::mem::MaybeUninit::zeroed().assume_init() }
    }

    fn approx_eq(a: f32, b: f32, eps: f32) {
        assert!(
            (a - b).abs() <= eps,
            "approx_eq failed: {} vs {} (eps {})",
            a,
            b,
            eps
        );
    }

    #[test]
    fn add_normalize_angle_wraps_to_signed_pi() {
        approx_eq(AddNormalizeAngle(0.1, 0.2), 0.3, 1e-6);

        let wrapped = AddNormalizeAngle(0.0, 3.5);
        approx_eq(wrapped, 3.5 - 6.2831855, 1e-5);
        assert!(wrapped > -core::f32::consts::PI && wrapped <= core::f32::consts::PI);

        let wrapped_neg = AddNormalizeAngle(-3.0, -0.5);
        approx_eq(wrapped_neg, -3.5 + 6.2831855, 1e-5);
        assert!(wrapped_neg > -core::f32::consts::PI && wrapped_neg <= core::f32::consts::PI);

        // Large delta: the 32-iteration cap of the target body limits the loop.
        let mut expected = 1000.0f32;
        for _ in 0..34 {
            expected -= 6.2831855f32;
        }
        assert_eq!(AddNormalizeAngle(0.0, 1000.0), expected);
    }

    #[test]
    fn calculate_anm_interpolation_all_modes() {
        let d = 10.0f32;

        // value = 0.5 (current = 5).
        let mid = [
            (ANM_INTERPOLATION_LINEAR, 0.5f32),
            (ANM_INTERPOLATION_EASE_IN, 0.25),
            (ANM_INTERPOLATION_EASE_IN_CUBIC, 0.125),
            (ANM_INTERPOLATION_EASE_IN_QUARTIC, 0.0625),
            (ANM_INTERPOLATION_EASE_OUT, 0.75),
            (ANM_INTERPOLATION_EASE_OUT_CUBIC, 0.875),
            (ANM_INTERPOLATION_EASE_OUT_QUARTIC, 0.9375),
            (ANM_INTERPOLATION_ADD, 0.5),
            (ANM_INTERPOLATION_HERMITE, 0.5),
            (ANM_INTERPOLATION_ACCELERATE, 0.5),
            (ANM_INTERPOLATION_EASE_IN_OUT, 0.5),
            (ANM_INTERPOLATION_EASE_IN_OUT_CUBIC, 0.5),
            (ANM_INTERPOLATION_EASE_IN_OUT_QUARTIC, 0.5),
            (ANM_INTERPOLATION_EASE_OUT_IN, 0.5),
            (ANM_INTERPOLATION_EASE_OUT_IN_CUBIC, 0.5),
            (ANM_INTERPOLATION_EASE_OUT_IN_QUARTIC, 0.5),
            (ANM_INTERPOLATION_CONSTANT_ZERO, 0.0),
            (ANM_INTERPOLATION_CONSTANT_ONE, 1.0),
        ];
        for (mode, expected) in mid {
            approx_eq(CalculateAnmInterpolation(mode, 5.0, d), expected, 1e-6);
        }

        // value = 0.25 (current = 2.5): low half of the in/out families.
        let low = [
            (ANM_INTERPOLATION_EASE_IN_OUT, 0.125f32),
            (ANM_INTERPOLATION_EASE_OUT_IN, 0.375),
            (ANM_INTERPOLATION_EASE_IN_OUT_CUBIC, 0.0625),
            (ANM_INTERPOLATION_EASE_OUT_IN_CUBIC, 0.4375),
            (ANM_INTERPOLATION_EASE_IN_OUT_QUARTIC, 0.03125),
            (ANM_INTERPOLATION_EASE_OUT_IN_QUARTIC, 0.46875),
        ];
        for (mode, expected) in low {
            approx_eq(CalculateAnmInterpolation(mode, 2.5, d), expected, 1e-6);
        }

        // value = 0.75 (current = 7.5): high half of the in/out families.
        let high = [
            (ANM_INTERPOLATION_EASE_IN_OUT, 0.875f32),
            (ANM_INTERPOLATION_EASE_OUT_IN, 0.625),
            (ANM_INTERPOLATION_EASE_IN_OUT_CUBIC, 0.9375),
            (ANM_INTERPOLATION_EASE_OUT_IN_CUBIC, 0.5625),
            (ANM_INTERPOLATION_EASE_IN_OUT_QUARTIC, 0.96875),
            (ANM_INTERPOLATION_EASE_OUT_IN_QUARTIC, 0.53125),
        ];
        for (mode, expected) in high {
            approx_eq(CalculateAnmInterpolation(mode, 7.5, d), expected, 1e-6);
        }

        // Constant modes ignore the progress value.
        assert_eq!(CalculateAnmInterpolation(ANM_INTERPOLATION_CONSTANT_ZERO, 0.0, d), 0.0);
        assert_eq!(CalculateAnmInterpolation(ANM_INTERPOLATION_CONSTANT_ONE, 0.0, d), 1.0);
    }

    #[test]
    fn anm_random_u32_in_range_uses_upper_then_lower_word() {
        let mut zeroRange = RngView::new();
        zeroRange.seed = 0x1234;
        let before = zeroRange;
        assert_eq!(AnmRandomU32InRange(&mut zeroRange, 0), 0);
        assert_eq!(zeroRange.seed, before.seed);
        assert_eq!(zeroRange.generationCount, before.generationCount);

        let mut rng = RngView::new();
        rng.seed = 0x1234;
        let mut probe = RngView::new();
        probe.seed = 0x1234;
        let upper = probe.GetRandomU16();
        let lower = probe.GetRandomU16();
        let expected = (((upper as u32) << 16) | (lower as u32)) % 7;
        assert_eq!(AnmRandomU32InRange(&mut rng, 7), expected);
        assert_eq!(rng.seed, probe.seed);
        assert_eq!(rng.generationCount, probe.generationCount);
    }

    #[test]
    fn get_float_and_int_vars() {
        let mut vm = zeroed_vm();
        vm.intVar0 = 7;
        vm.intVar1 = -3;
        vm.intVar2 = 4;
        vm.intVar3 = 5;
        vm.floatVar0 = 1.5;
        vm.floatVar1 = -2.75;
        vm.floatVar2 = 0.0;
        vm.floatVar3 = 3.0;
        vm.counterVar0 = 11;
        vm.counterVar1 = 12;
        vm.position = AnmFloat3View::from_xyz(1.0, 2.0, 3.0);

        assert_eq!(vm.GetFloatVar(ANM_VAR_I0 as f32), 7.0);
        assert_eq!(vm.GetFloatVar(ANM_VAR_I1 as f32), -3.0);
        assert_eq!(vm.GetFloatVar(ANM_VAR_I2 as f32), 4.0);
        assert_eq!(vm.GetFloatVar(ANM_VAR_I3 as f32), 5.0);
        assert_eq!(vm.GetFloatVar(ANM_VAR_F0 as f32), 1.5);
        assert_eq!(vm.GetFloatVar(ANM_VAR_F1 as f32), -2.75);
        assert_eq!(vm.GetFloatVar(ANM_VAR_F2 as f32), 0.0);
        assert_eq!(vm.GetFloatVar(ANM_VAR_F3 as f32), 3.0);
        assert_eq!(vm.GetFloatVar(ANM_VAR_IC0 as f32), 11.0);
        assert_eq!(vm.GetFloatVar(ANM_VAR_IC1 as f32), 12.0);
        assert_eq!(vm.GetFloatVar(ANM_VAR_POSITION_X as f32), 1.0);
        assert_eq!(vm.GetFloatVar(ANM_VAR_POSITION_Y as f32), 2.0);
        assert_eq!(vm.GetFloatVar(ANM_VAR_POSITION_Z as f32), 3.0);
        assert_eq!(vm.GetFloatVar(123.5), 123.5);

        assert_eq!(vm.GetIntVar(ANM_VAR_I0), 7);
        assert_eq!(vm.GetIntVar(ANM_VAR_I1), -3);
        assert_eq!(vm.GetIntVar(ANM_VAR_I2), 4);
        assert_eq!(vm.GetIntVar(ANM_VAR_I3), 5);
        assert_eq!(vm.GetIntVar(ANM_VAR_F0), 1); // 1.5 truncates to 1
        assert_eq!(vm.GetIntVar(ANM_VAR_F1), -2); // -2.75 truncates toward zero
        assert_eq!(vm.GetIntVar(ANM_VAR_F2), 0);
        assert_eq!(vm.GetIntVar(ANM_VAR_F3), 3);
        assert_eq!(vm.GetIntVar(ANM_VAR_IC0), 11);
        assert_eq!(vm.GetIntVar(ANM_VAR_IC1), 12);
        assert_eq!(vm.GetIntVar(12345), 12345);
    }

    #[test]
    fn get_float_var_globals_and_rng_sources() {
        let _guard = g_PlatformTestLock
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        unsafe {
            let savedBg = g_AnmBackgroundCameraPosition;
            let savedPos = g_AnmPosition491DA0;
            let savedRng = g_RngView;
            let savedAlt = g_AlternateRngView;

            g_AnmBackgroundCameraPosition = AnmFloat3View::from_xyz(4.0, 5.0, 6.0);
            g_AnmPosition491DA0 = AnmFloat3View::from_xyz(7.0, 8.0, 9.0);
            g_RngView = RngView::new();
            g_RngView.seed = 0x1234;
            g_AlternateRngView = RngView::new();
            g_AlternateRngView.seed = 0x4321;

            let mut vm = zeroed_vm();
            assert_eq!(vm.GetFloatVar(ANM_VAR_GLOBAL_491D7C_X as f32), 4.0);
            assert_eq!(vm.GetFloatVar(ANM_VAR_GLOBAL_491D7C_Y as f32), 5.0);
            assert_eq!(vm.GetFloatVar(ANM_VAR_GLOBAL_491D7C_Z as f32), 6.0);
            assert_eq!(vm.GetFloatVar(ANM_VAR_GLOBAL_491DA0_X as f32), 7.0);
            assert_eq!(vm.GetFloatVar(ANM_VAR_GLOBAL_491DA0_Y as f32), 8.0);
            assert_eq!(vm.GetFloatVar(ANM_VAR_GLOBAL_491DA0_Z as f32), 9.0);

            // ANM_VAR_RANDOM consumes g_RngView when bit 30 is clear.
            let mut probe = g_RngView;
            let expected = probe.GetRandomF32();
            let actual = vm.GetFloatVar(ANM_VAR_RANDOM as f32);
            approx_eq(actual, expected, 1e-6);
            assert_eq!(g_RngView.seed, probe.seed);
            assert_eq!(g_RngView.generationCount, probe.generationCount);

            // With bit 30 set the alternate RNG feeds all three random vars.
            vm.flags35C = 0x4000_0000u32;
            let mut probeAlt = g_AlternateRngView;
            let expectedSigned = probeAlt.GetRandomF32Signed();
            approx_eq(
                vm.GetFloatVar(ANM_VAR_RANDOM_SIGNED as f32),
                expectedSigned,
                1e-6,
            );
            let expectedAngle = probeAlt.GetRandomF32Signed() * 3.1415927f32;
            approx_eq(
                vm.GetFloatVar(ANM_VAR_RANDOM_ANGLE as f32),
                expectedAngle,
                1e-5,
            );
            assert_eq!(g_RngView.seed, probe.seed);
            assert_eq!(g_AlternateRngView.seed, probeAlt.seed);

            // Clear bit 30 again: RANDOM_SIGNED falls back to g_RngView.
            vm.flags35C = 0;
            let expectedSignedPrimary = probe.GetRandomF32Signed();
            approx_eq(
                vm.GetFloatVar(ANM_VAR_RANDOM_SIGNED as f32),
                expectedSignedPrimary,
                1e-6,
            );
            assert_eq!(g_RngView.seed, probe.seed);

            g_AnmBackgroundCameraPosition = savedBg;
            g_AnmPosition491DA0 = savedPos;
            g_RngView = savedRng;
            g_AlternateRngView = savedAlt;
        }
    }

    #[test]
    fn var_pointer_redirection() {
        let mut vm = zeroed_vm();
        vm.floatVar2 = 3.5;
        vm.position = AnmFloat3View::from_xyz(1.0, 2.0, 3.0);
        vm.counterVar1 = 77;

        // Mask bit 0 not set: returns the original instruction argument pointer.
        let mut argFloat: f32 = ANM_VAR_F2 as f32;
        let original = &mut argFloat as *mut f32;
        assert_eq!(vm.GetFloatVarPtr(original, 0, 0), original);
        assert_eq!(vm.GetFloatVarPtr(original, 1, 1), original);

        // Mask bit 0 set: redirects to floatVar2.
        let target = vm.GetFloatVarPtr(original, 1, 0);
        assert_eq!(target, core::ptr::addr_of_mut!(vm.floatVar2));
        unsafe {
            *target = 9.25;
        }
        assert_eq!(vm.floatVar2, 9.25);

        // Position slots redirect as well.
        let mut argPosY: f32 = ANM_VAR_POSITION_Y as f32;
        let targetY = vm.GetFloatVarPtr(&mut argPosY as *mut f32, 0b10, 1);
        assert_eq!(targetY, core::ptr::addr_of_mut!(vm.position.y));
        unsafe {
            *targetY = 4.5;
        }
        assert_eq!(vm.position.y, 4.5);

        // Unknown variables return the argument pointer.
        let mut argPlain: f32 = 42.0;
        let plain = &mut argPlain as *mut f32;
        assert_eq!(vm.GetFloatVarPtr(plain, 1, 0), plain);

        // Integer variant.
        let mut argInt: i32 = ANM_VAR_IC1;
        let originalInt = &mut argInt as *mut i32;
        assert_eq!(vm.GetIntVarPtr(originalInt, 0, 0), originalInt);
        let targetInt = vm.GetIntVarPtr(originalInt, 1, 0);
        assert_eq!(targetInt, core::ptr::addr_of_mut!(vm.counterVar1));
        unsafe {
            *targetInt = 88;
        }
        assert_eq!(vm.counterVar1, 88);

        let mut argPlainInt: i32 = 5;
        let plainInt = &mut argPlainInt as *mut i32;
        assert_eq!(vm.GetIntVarPtr(plainInt, 1, 0), plainInt);
    }

    #[test]
    fn float3_from_angle_magnitude() {
        let mut v = AnmFloat3View::from_xyz(9.0, 9.0, 9.0);
        v.FromAngleMagnitude(0.0, 5.0);
        approx_eq(v.x, 5.0, 1e-6);
        approx_eq(v.y, 0.0, 1e-6);
        assert_eq!(v.z, 9.0); // z untouched

        v.FromAngleMagnitude(core::f32::consts::FRAC_PI_2, 2.0);
        approx_eq(v.x, 0.0, 1e-6);
        approx_eq(v.y, 2.0, 1e-6);
    }

    #[test]
    fn float3_interpolation_evaluate_modes() {
        // Linear: 4-frame ramp from (0,0,0) to (8,4,12).
        let mut scale = 1.0f32;
        let mut linear: AnmVmFloat3InterpolationView =
            unsafe { core::mem::MaybeUninit::zeroed().assume_init() };
        linear.duration = 4;
        linear.mode = ANM_INTERPOLATION_LINEAR;
        linear.initial = AnmFloat3View::from_xyz(0.0, 0.0, 0.0);
        linear.r#final = AnmFloat3View::from_xyz(8.0, 4.0, 12.0);
        linear.timer.scale = &mut scale as *mut f32;
        let mut out = AnmFloat3View::new();
        let ret = linear.Evaluate(&mut out as *mut AnmFloat3View);
        assert_eq!(ret, &mut out as *mut AnmFloat3View);
        assert_eq!(out, AnmFloat3View::from_xyz(2.0, 1.0, 3.0));
        assert_eq!(linear.timer.current, 1);
        assert_eq!(linear.duration, 4);

        // Three more ticks complete the interpolation on frame 4.
        for _ in 0..3 {
            linear.Evaluate(&mut out as *mut AnmFloat3View);
        }
        assert_eq!(out, AnmFloat3View::from_xyz(8.0, 4.0, 12.0));
        assert_eq!(linear.duration, 0);
        assert_eq!(linear.timer.current, 4);
        assert_eq!(linear.timer.subframe, 4.0);

        // ADD accumulates initial += final each tick; completion returns initial.
        let mut scale_add = 1.0f32;
        let mut add: AnmVmFloat3InterpolationView =
            unsafe { core::mem::MaybeUninit::zeroed().assume_init() };
        add.duration = 2;
        add.mode = ANM_INTERPOLATION_ADD;
        add.initial = AnmFloat3View::from_xyz(1.0, 1.0, 1.0);
        add.r#final = AnmFloat3View::from_xyz(2.0, 0.0, -1.0);
        add.timer.scale = &mut scale_add as *mut f32;
        let mut out = AnmFloat3View::new();
        add.Evaluate(&mut out as *mut AnmFloat3View);
        assert_eq!(out, AnmFloat3View::from_xyz(3.0, 1.0, 0.0));
        add.Evaluate(&mut out as *mut AnmFloat3View);
        assert_eq!(out, AnmFloat3View::from_xyz(3.0, 1.0, 0.0)); // initial on ADD completion
        assert_eq!(add.duration, 0);

        // ACCELERATE integrates initialTangent into initial and final into the tangent.
        let mut scale_acc = 1.0f32;
        let mut accel: AnmVmFloat3InterpolationView =
            unsafe { core::mem::MaybeUninit::zeroed().assume_init() };
        accel.duration = 10;
        accel.mode = ANM_INTERPOLATION_ACCELERATE;
        accel.initial = AnmFloat3View::from_xyz(1.0, 1.0, 1.0);
        accel.r#final = AnmFloat3View::from_xyz(2.0, 2.0, 2.0);
        accel.initialTangent = AnmFloat3View::from_xyz(10.0, 10.0, 10.0);
        accel.finalTangent = AnmFloat3View::from_xyz(3.0, 3.0, 3.0);
        accel.timer.scale = &mut scale_acc as *mut f32;
        let mut out = AnmFloat3View::new();
        accel.Evaluate(&mut out as *mut AnmFloat3View);
        assert_eq!(out, AnmFloat3View::from_xyz(11.0, 11.0, 11.0));
        assert_eq!(accel.finalTangent, AnmFloat3View::from_xyz(5.0, 5.0, 5.0));
        accel.Evaluate(&mut out as *mut AnmFloat3View);
        assert_eq!(out, AnmFloat3View::from_xyz(16.0, 16.0, 16.0));
        assert_eq!(accel.finalTangent, AnmFloat3View::from_xyz(7.0, 7.0, 7.0));

        // HERMITE weights at value = 0.5: 0.5 / 0.5 / 0.125 / -0.125.
        let mut scale_h = 1.0f32;
        let mut hermite: AnmVmFloat3InterpolationView =
            unsafe { core::mem::MaybeUninit::zeroed().assume_init() };
        hermite.duration = 10;
        hermite.mode = ANM_INTERPOLATION_HERMITE;
        hermite.initial = AnmFloat3View::from_xyz(0.0, 0.0, 0.0);
        hermite.r#final = AnmFloat3View::from_xyz(10.0, 10.0, 10.0);
        hermite.initialTangent = AnmFloat3View::from_xyz(4.0, 4.0, 4.0);
        hermite.finalTangent = AnmFloat3View::from_xyz(-2.0, -2.0, -2.0);
        hermite.timer.scale = &mut scale_h as *mut f32;
        let mut out = AnmFloat3View::new();
        for _ in 0..5 {
            hermite.Evaluate(&mut out as *mut AnmFloat3View);
        }
        // 0*0.5 + 10*0.5 + 4*0.125 + (-2)*(-0.125) = 5.75
        approx_eq(out.x, 5.75, 1e-5);
        approx_eq(out.y, 5.75, 1e-5);
        approx_eq(out.z, 5.75, 1e-5);
        assert_eq!(hermite.timer.current, 5);

        // CONSTANT_ZERO / CONSTANT_ONE through the generic evaluator path.
        let mut scale_c = 1.0f32;
        let mut zeroInterp: AnmVmFloat3InterpolationView =
            unsafe { core::mem::MaybeUninit::zeroed().assume_init() };
        zeroInterp.duration = 10;
        zeroInterp.mode = ANM_INTERPOLATION_CONSTANT_ZERO;
        zeroInterp.initial = AnmFloat3View::from_xyz(3.0, 3.0, 3.0);
        zeroInterp.r#final = AnmFloat3View::from_xyz(9.0, 9.0, 9.0);
        zeroInterp.timer.scale = &mut scale_c as *mut f32;
        let mut out = AnmFloat3View::new();
        zeroInterp.Evaluate(&mut out as *mut AnmFloat3View);
        assert_eq!(out, AnmFloat3View::from_xyz(3.0, 3.0, 3.0));

        let mut oneInterp = zeroInterp;
        oneInterp.mode = ANM_INTERPOLATION_CONSTANT_ONE;
        oneInterp.Evaluate(&mut out as *mut AnmFloat3View);
        assert_eq!(out, AnmFloat3View::from_xyz(9.0, 9.0, 9.0));

        // ResetTimer resets the timer to current=0, previous=-1, subframe=0.
        let mut reset: AnmVmFloat3InterpolationView =
            unsafe { core::mem::MaybeUninit::zeroed().assume_init() };
        reset.timer.flags = 1;
        reset.timer.current = 5;
        reset.timer.previous = 4;
        reset.timer.subframe = 5.0;
        reset.ResetTimer();
        assert_eq!(reset.timer.current, 0);
        assert_eq!(reset.timer.previous, -1);
        assert_eq!(reset.timer.subframe, 0.0);
    }

    #[test]
    fn color_interpolation_evaluate_modes() {
        let zeroed_color = || -> AnmVmColorInterpolationView {
            unsafe { core::mem::MaybeUninit::zeroed().assume_init() }
        };

        // Completion on a non-ADD mode returns final and zeroes duration.
        let mut scale_done = 1.0f32;
        let mut done = zeroed_color();
        done.duration = 1;
        done.mode = ANM_INTERPOLATION_LINEAR;
        done.initial = AnmInt3View { x: 1, y: 1, z: 1 };
        done.r#final = AnmInt3View { x: 9, y: 8, z: 7 };
        done.timer.scale = &mut scale_done as *mut f32;
        assert_eq!(done.Evaluate(), AnmInt3View { x: 9, y: 8, z: 7 });
        assert_eq!(done.duration, 0);
        assert_eq!(done.timer.current, 1);

        // Linear 4-frame ramp: first tick gives 25% of the delta.
        let mut scale_lin = 1.0f32;
        let mut lin = zeroed_color();
        lin.duration = 4;
        lin.mode = ANM_INTERPOLATION_LINEAR;
        lin.initial = AnmInt3View { x: 0, y: 0, z: 0 };
        lin.r#final = AnmInt3View { x: 40, y: 20, z: 80 };
        lin.timer.scale = &mut scale_lin as *mut f32;
        assert_eq!(lin.Evaluate(), AnmInt3View { x: 10, y: 5, z: 20 });

        // ADD completion returns initial without accumulating.
        let mut scale_add_done = 1.0f32;
        let mut add_done = zeroed_color();
        add_done.duration = 1;
        add_done.mode = ANM_INTERPOLATION_ADD;
        add_done.initial = AnmInt3View { x: 1, y: 2, z: 3 };
        add_done.r#final = AnmInt3View { x: 4, y: 5, z: 6 };
        add_done.timer.scale = &mut scale_add_done as *mut f32;
        assert_eq!(add_done.Evaluate(), AnmInt3View { x: 1, y: 2, z: 3 });
        assert_eq!(add_done.duration, 0);

        // ADD accumulates each tick.
        let mut scale_add = 1.0f32;
        let mut add = zeroed_color();
        add.duration = 10;
        add.mode = ANM_INTERPOLATION_ADD;
        add.initial = AnmInt3View { x: 1, y: 2, z: 3 };
        add.r#final = AnmInt3View { x: 4, y: 5, z: 6 };
        add.timer.scale = &mut scale_add as *mut f32;
        assert_eq!(add.Evaluate(), AnmInt3View { x: 5, y: 7, z: 9 });
        assert_eq!(add.initial, AnmInt3View { x: 5, y: 7, z: 9 });

        // ACCELERATE.
        let mut scale_acc = 1.0f32;
        let mut acc = zeroed_color();
        acc.duration = 10;
        acc.mode = ANM_INTERPOLATION_ACCELERATE;
        acc.initial = AnmInt3View { x: 1, y: 1, z: 1 };
        acc.r#final = AnmInt3View { x: 2, y: 2, z: 2 };
        acc.initialTangent = AnmInt3View { x: 10, y: 10, z: 10 };
        acc.finalTangent = AnmInt3View { x: 3, y: 3, z: 3 };
        acc.timer.scale = &mut scale_acc as *mut f32;
        assert_eq!(acc.Evaluate(), AnmInt3View { x: 11, y: 11, z: 11 });
        assert_eq!(acc.finalTangent, AnmInt3View { x: 5, y: 5, z: 5 });

        // HERMITE truncates each weighted triplet before summing. At value 0.5:
        // weights 0.5 / 0.5 / 0.125 / -0.125; 4*0.125 -> 0 and -2*-0.125 -> 0
        // truncate, leaving final*0.5 = 5.
        let mut scale_h = 1.0f32;
        let mut h = zeroed_color();
        h.duration = 10;
        h.mode = ANM_INTERPOLATION_HERMITE;
        h.initial = AnmInt3View { x: 0, y: 0, z: 0 };
        h.r#final = AnmInt3View { x: 10, y: 10, z: 10 };
        h.initialTangent = AnmInt3View { x: 4, y: 4, z: 4 };
        h.finalTangent = AnmInt3View { x: -2, y: -2, z: -2 };
        h.timer.scale = &mut scale_h as *mut f32;
        let mut r = AnmInt3View::new();
        for _ in 0..5 {
            r = h.Evaluate();
        }
        assert_eq!(r, AnmInt3View { x: 5, y: 5, z: 5 });
        assert_eq!(h.timer.current, 5);
    }

    #[test]
    fn alpha_interpolation_evaluate_modes() {
        let zeroed_alpha = || -> AnmVmAlphaInterpolationView {
            unsafe { core::mem::MaybeUninit::zeroed().assume_init() }
        };

        // Linear: 25% on the first of four ticks.
        let mut scale = 1.0f32;
        let mut lin = zeroed_alpha();
        lin.duration = 4;
        lin.mode = ANM_INTERPOLATION_LINEAR;
        lin.initial = 0;
        lin.r#final = 100;
        lin.timer.scale = &mut scale as *mut f32;
        assert_eq!(lin.Evaluate(), 25);

        // Ease-in over 10 frames: 5 ticks -> progress 0.5 -> value^2 = 0.25.
        let mut scale_ease = 1.0f32;
        let mut ease = zeroed_alpha();
        ease.duration = 10;
        ease.mode = ANM_INTERPOLATION_EASE_IN;
        ease.initial = 0;
        ease.r#final = 100;
        ease.timer.scale = &mut scale_ease as *mut f32;
        let mut last = 0;
        for _ in 0..5 {
            last = ease.Evaluate();
        }
        assert_eq!(last, 25);

        // Completion on a non-ADD mode returns final.
        let mut scale_done = 1.0f32;
        let mut done = zeroed_alpha();
        done.duration = 1;
        done.mode = ANM_INTERPOLATION_LINEAR;
        done.initial = 10;
        done.r#final = 200;
        done.timer.scale = &mut scale_done as *mut f32;
        assert_eq!(done.Evaluate(), 200);
        assert_eq!(done.duration, 0);

        // Completion on ADD returns initial (no extra accumulation).
        let mut scale_add_done = 1.0f32;
        let mut add_done = zeroed_alpha();
        add_done.duration = 1;
        add_done.mode = ANM_INTERPOLATION_ADD;
        add_done.initial = 10;
        add_done.r#final = 5;
        add_done.timer.scale = &mut scale_add_done as *mut f32;
        assert_eq!(add_done.Evaluate(), 10);
        assert_eq!(add_done.initial, 10);

        // ADD running accumulates initial += final.
        let mut scale_add = 1.0f32;
        let mut add = zeroed_alpha();
        add.duration = 10;
        add.mode = ANM_INTERPOLATION_ADD;
        add.initial = 10;
        add.r#final = 5;
        add.timer.scale = &mut scale_add as *mut f32;
        assert_eq!(add.Evaluate(), 15);
        assert_eq!(add.Evaluate(), 20);

        // ACCELERATE.
        let mut scale_acc = 1.0f32;
        let mut acc = zeroed_alpha();
        acc.duration = 10;
        acc.mode = ANM_INTERPOLATION_ACCELERATE;
        acc.initial = 10;
        acc.r#final = 5;
        acc.initialTangent = 2;
        acc.finalTangent = 3;
        acc.timer.scale = &mut scale_acc as *mut f32;
        assert_eq!(acc.Evaluate(), 12);
        assert_eq!(acc.finalTangent, 8);
        assert_eq!(acc.Evaluate(), 20);
        assert_eq!(acc.finalTangent, 13);

        // HERMITE at value 0.5: 0.5*100 = 50.
        let mut scale_h = 1.0f32;
        let mut h = zeroed_alpha();
        h.duration = 10;
        h.mode = ANM_INTERPOLATION_HERMITE;
        h.initial = 0;
        h.r#final = 100;
        h.initialTangent = 0;
        h.finalTangent = 0;
        h.timer.scale = &mut scale_h as *mut f32;
        let mut last = 0;
        for _ in 0..5 {
            last = h.Evaluate();
        }
        assert_eq!(last, 50);
    }

    #[test]
    fn float2_interpolation_evaluate_modes() {
        let zeroed_f2 = || -> AnmVmFloat2InterpolationView {
            unsafe { core::mem::MaybeUninit::zeroed().assume_init() }
        };

        // Linear: 4-frame ramp from (0,0) to (8,4).
        let mut scale = 1.0f32;
        let mut lin = zeroed_f2();
        lin.duration = 4;
        lin.mode = ANM_INTERPOLATION_LINEAR;
        lin.initial = AnmFloat2View::from_xy(0.0, 0.0);
        lin.r#final = AnmFloat2View::from_xy(8.0, 4.0);
        lin.timer.scale = &mut scale as *mut f32;
        let mut out = AnmFloat2View::new();
        let ret = lin.Evaluate(&mut out as *mut AnmFloat2View);
        assert_eq!(ret, &mut out as *mut AnmFloat2View);
        assert_eq!(out, AnmFloat2View::from_xy(2.0, 1.0));

        // Completion on non-ADD returns final.
        let mut scale_done = 1.0f32;
        let mut done = zeroed_f2();
        done.duration = 1;
        done.mode = ANM_INTERPOLATION_LINEAR;
        done.initial = AnmFloat2View::from_xy(0.0, 0.0);
        done.r#final = AnmFloat2View::from_xy(8.0, 4.0);
        done.timer.scale = &mut scale_done as *mut f32;
        let mut out = AnmFloat2View::new();
        done.Evaluate(&mut out as *mut AnmFloat2View);
        assert_eq!(out, AnmFloat2View::from_xy(8.0, 4.0));
        assert_eq!(done.duration, 0);

        // Completion on ADD returns initial.
        let mut scale_add_done = 1.0f32;
        let mut add_done = zeroed_f2();
        add_done.duration = 1;
        add_done.mode = ANM_INTERPOLATION_ADD;
        add_done.initial = AnmFloat2View::from_xy(1.0, 1.0);
        add_done.r#final = AnmFloat2View::from_xy(2.0, 2.0);
        add_done.timer.scale = &mut scale_add_done as *mut f32;
        let mut out = AnmFloat2View::new();
        add_done.Evaluate(&mut out as *mut AnmFloat2View);
        assert_eq!(out, AnmFloat2View::from_xy(1.0, 1.0));

        // ADD running.
        let mut scale_add = 1.0f32;
        let mut add = zeroed_f2();
        add.duration = 10;
        add.mode = ANM_INTERPOLATION_ADD;
        add.initial = AnmFloat2View::from_xy(1.0, 1.0);
        add.r#final = AnmFloat2View::from_xy(2.0, 2.0);
        add.timer.scale = &mut scale_add as *mut f32;
        let mut out = AnmFloat2View::new();
        add.Evaluate(&mut out as *mut AnmFloat2View);
        assert_eq!(out, AnmFloat2View::from_xy(3.0, 3.0));

        // ACCELERATE.
        let mut scale_acc = 1.0f32;
        let mut acc = zeroed_f2();
        acc.duration = 10;
        acc.mode = ANM_INTERPOLATION_ACCELERATE;
        acc.initial = AnmFloat2View::from_xy(1.0, 1.0);
        acc.r#final = AnmFloat2View::from_xy(2.0, 2.0);
        acc.initialTangent = AnmFloat2View::from_xy(10.0, 10.0);
        acc.finalTangent = AnmFloat2View::from_xy(3.0, 3.0);
        acc.timer.scale = &mut scale_acc as *mut f32;
        let mut out = AnmFloat2View::new();
        acc.Evaluate(&mut out as *mut AnmFloat2View);
        assert_eq!(out, AnmFloat2View::from_xy(11.0, 11.0));
        assert_eq!(acc.finalTangent, AnmFloat2View::from_xy(5.0, 5.0));

        // HERMITE at value 0.5 with weights 0.5 / 0.5 / 0.125 / -0.125.
        let mut scale_h = 1.0f32;
        let mut h = zeroed_f2();
        h.duration = 10;
        h.mode = ANM_INTERPOLATION_HERMITE;
        h.initial = AnmFloat2View::from_xy(0.0, 0.0);
        h.r#final = AnmFloat2View::from_xy(10.0, 20.0);
        h.initialTangent = AnmFloat2View::from_xy(4.0, 4.0);
        h.finalTangent = AnmFloat2View::from_xy(-2.0, -4.0);
        h.timer.scale = &mut scale_h as *mut f32;
        let mut out = AnmFloat2View::new();
        for _ in 0..5 {
            h.Evaluate(&mut out as *mut AnmFloat2View);
        }
        // x: 10*0.5 + 4*0.125 + (-2)*(-0.125) = 5.75
        // y: 20*0.5 + 4*0.125 + (-4)*(-0.125) = 11.0
        approx_eq(out.x, 5.75, 1e-5);
        approx_eq(out.y, 11.0, 1e-5);
    }

    #[test]
    fn start_interpolation_installers() {
        let mut vm = zeroed_vm();

        let init2 = AnmFloat2View::from_xy(1.0, 2.0);
        let final2 = AnmFloat2View::from_xy(3.0, 4.0);
        vm.scaleInterpolation.timer.current = 9;
        vm.scaleInterpolation.timer.previous = 8;
        vm.scaleInterpolation.timer.subframe = 9.0;
        vm.StartScaleInterpolation(5, 2, &init2, &final2);
        assert_eq!(vm.scaleInterpolation.duration, 5);
        assert_eq!(vm.scaleInterpolation.mode, 2);
        assert_eq!(vm.scaleInterpolation.initial, init2);
        assert_eq!(vm.scaleInterpolation.r#final, final2);
        assert_eq!(vm.scaleInterpolation.timer.current, 0);
        assert_eq!(vm.scaleInterpolation.timer.previous, -1);
        assert_eq!(vm.scaleInterpolation.timer.subframe, 0.0);

        let colorInit = AnmColorView::from_channels(0x11, 0x22, 0x33, 0x44);
        let colorFinal = AnmColorView::from_channels(0x55, 0x66, 0x77, 0x88);
        let expectedInitial = AnmInt3View {
            x: 0x11,
            y: 0x22,
            z: 0x33,
        };
        let expectedFinal = AnmInt3View {
            x: 0x55,
            y: 0x66,
            z: 0x77,
        };

        vm.secondaryColorInterpolation.initialTangent = AnmInt3View { x: 7, y: 7, z: 7 };
        vm.secondaryColorInterpolation.finalTangent = AnmInt3View { x: 7, y: 7, z: 7 };
        vm.StartSecondaryColorInterpolation(&colorInit, &colorFinal, 7, 1);
        assert_eq!(vm.secondaryColorInterpolation.duration, 7);
        assert_eq!(vm.secondaryColorInterpolation.mode, 1);
        assert_eq!(vm.secondaryColorInterpolation.initialTangent, AnmInt3View::new());
        assert_eq!(vm.secondaryColorInterpolation.finalTangent, AnmInt3View::new());
        assert_eq!(vm.secondaryColorInterpolation.initial, expectedInitial);
        assert_eq!(vm.secondaryColorInterpolation.r#final, expectedFinal);
        assert_eq!(vm.secondaryColorInterpolation.timer.current, 0);

        vm.StartSecondaryAlphaInterpolation(3, 1, 10, 200);
        assert_eq!(vm.secondaryAlphaInterpolation.duration, 3);
        assert_eq!(vm.secondaryAlphaInterpolation.mode, 1);
        assert_eq!(vm.secondaryAlphaInterpolation.initial, 10);
        assert_eq!(vm.secondaryAlphaInterpolation.r#final, 200);
        assert_eq!(vm.secondaryAlphaInterpolation.timer.current, 0);
        assert_eq!(vm.secondaryAlphaInterpolation.timer.previous, -1);
        assert_eq!(vm.secondaryAlphaInterpolation.timer.subframe, 0.0);

        vm.primaryColorInterpolation.initialTangent = AnmInt3View { x: 7, y: 7, z: 7 };
        vm.primaryColorInterpolation.finalTangent = AnmInt3View { x: 7, y: 7, z: 7 };
        vm.StartPrimaryColorInterpolation(&colorInit, &colorFinal, 7, 1);
        assert_eq!(vm.primaryColorInterpolation.duration, 7);
        assert_eq!(vm.primaryColorInterpolation.mode, 1);
        assert_eq!(vm.primaryColorInterpolation.initialTangent, AnmInt3View::new());
        assert_eq!(vm.primaryColorInterpolation.finalTangent, AnmInt3View::new());
        assert_eq!(vm.primaryColorInterpolation.initial, expectedInitial);
        assert_eq!(vm.primaryColorInterpolation.r#final, expectedFinal);
        assert_eq!(vm.primaryColorInterpolation.timer.current, 0);

        vm.primaryAlphaInterpolation.initialTangent = 9;
        vm.primaryAlphaInterpolation.finalTangent = 9;
        vm.StartPrimaryAlphaInterpolation(3, 1, 10, 200);
        assert_eq!(vm.primaryAlphaInterpolation.initialTangent, 0);
        assert_eq!(vm.primaryAlphaInterpolation.finalTangent, 0);
        assert_eq!(vm.primaryAlphaInterpolation.duration, 3);
        assert_eq!(vm.primaryAlphaInterpolation.mode, 1);
        assert_eq!(vm.primaryAlphaInterpolation.initial, 10);
        assert_eq!(vm.primaryAlphaInterpolation.r#final, 200);
        assert_eq!(vm.primaryAlphaInterpolation.timer.current, 0);
        assert_eq!(vm.primaryAlphaInterpolation.timer.previous, -1);
        assert_eq!(vm.primaryAlphaInterpolation.timer.subframe, 0.0);
    }

    #[test]
    fn loaded_set_sprite_binds_sprite_and_matrices() {
        let mut loaded: AnmLoadedView =
            unsafe { core::mem::MaybeUninit::zeroed().assume_init() };
        let mut vm = zeroed_vm();
        assert_eq!(loaded.SetSprite(&mut vm as *mut AnmVmView, 0), -1);

        let mut sprites: [AnmSpriteView; 2] =
            unsafe { core::mem::MaybeUninit::zeroed().assume_init() };
        sprites[1].width = 32.0;
        sprites[1].height = 16.0;
        sprites[1].textureWidth = 256.0;
        sprites[1].textureHeight = 128.0;
        sprites[1].horizontalScale = 2.0;
        sprites[1].verticalScale = 0.5;
        loaded.rawData = 1usize as *mut c_void;
        loaded.sprites = sprites.as_mut_ptr();
        loaded.pendingLoadCount = 0;

        let loadedPtr = &mut loaded as *mut AnmLoadedView;
        assert_eq!(loaded.SetSprite(&mut vm as *mut AnmVmView, 1), 0);
        assert_eq!(vm.activeSpriteIndex, 1);
        assert_eq!(vm.anmFile, loadedPtr);
        assert_eq!(vm.loadedSprite, sprites.as_mut_ptr().wrapping_add(1));
        assert_eq!(vm.spriteWidth, 32.0);
        assert_eq!(vm.spriteHeight, 16.0);
        approx_eq(vm.matrix23C.values[0], 32.0 / 256.0, 1e-6);
        approx_eq(vm.matrix23C.values[5], 16.0 / 256.0, 1e-6);
        assert_eq!(vm.matrix23C.values[10], 1.0);
        assert_eq!(vm.matrix23C.values[15], 1.0);
        approx_eq(vm.textureMatrix2BC.values[0], 2.0 / 256.0 * 32.0, 1e-6);
        approx_eq(vm.textureMatrix2BC.values[5], 0.5 / 128.0 * 16.0, 1e-6);
        assert_eq!(vm.matrix27C.values, vm.matrix23C.values);
    }

    #[test]
    fn allocate_and_remove_vm_pool_and_heap() {
        let _guard = g_PlatformTestLock
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        let manager: Box<AnmRenderManagerView> = unsafe { Box::new(core::mem::zeroed()) };
        let m: *mut AnmRenderManagerView = &*manager as *const _ as *mut _;
        unsafe {
            let vm0 = (*m).AllocateVm();
            let pool = (*m).vmPool.as_mut_ptr();
            assert_eq!(vm0, pool);
            assert_eq!((*m).vmPoolUsed[0], 1);
            assert_eq!((*m).nextVmPoolIndex, 1);

            let vm1 = (*m).AllocateVm();
            assert_eq!(vm1, pool.add(1));
            assert_eq!((*m).vmPoolUsed[1], 1);
            assert_eq!((*m).nextVmPoolIndex, 2);

            // Removing a pool VM resets it in place and clears its occupancy byte.
            (*vm0).id = 55;
            assert_eq!((*m).RemoveVm(vm0), 0);
            assert_eq!((*m).vmPoolUsed[0], 0);
            assert_eq!((*vm0).id, 0);
            assert_eq!((*vm0).flagsLow16(), 7);

            // Two occupied slots force the heap fallback.
            (*m).vmPoolUsed[0] = 1;
            (*m).vmPoolUsed[1] = 1;
            (*m).nextVmPoolIndex = 0;
            let heapVm = (*m).AllocateVm();
            assert!(heapVm < pool || heapVm >= pool.add(0x1000));
            assert_eq!((*m).nextVmPoolIndex, 2);
            assert_eq!((*m).vmPoolUsed[0], 1);
            assert_eq!((*m).vmPoolUsed[1], 1);

            // Attach the heap VM to the primary list and release it (Box::from_raw path).
            let id = (*m).AddVmVariant0(heapVm);
            assert_eq!(id.value, 1);
            assert_eq!((*heapVm).id, 1);
            assert_eq!((*m).primaryVmListHead, core::ptr::addr_of_mut!((*heapVm).managerNode));
            assert_eq!((*m).primaryVmListTail, core::ptr::addr_of_mut!((*heapVm).managerNode));

            assert_eq!((*m).RemoveVm(heapVm), 0);
            assert!((*m).primaryVmListHead.is_null());
            assert!((*m).primaryVmListTail.is_null());
        }
    }

    #[test]
    fn add_vm_variants_list_order_and_ids() {
        let _guard = g_PlatformTestLock
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        let manager: Box<AnmRenderManagerView> = unsafe { Box::new(core::mem::zeroed()) };
        let m: *mut AnmRenderManagerView = &*manager as *const _ as *mut _;
        unsafe {
            let a = (*m).AllocateVm();
            let b = (*m).AllocateVm();
            let c = (*m).AllocateVm();
            let d = (*m).AllocateVm();
            let e = (*m).AllocateVm();
            let f = (*m).AllocateVm();

            // Variant2 inserts at the primary head.
            let ida = (*m).AddVmVariant2(a);
            assert_eq!(ida.value, 1);
            let idb = (*m).AddVmVariant2(b);
            assert_eq!(idb.value, 2);
            assert_eq!((*a).id, 1);
            assert_eq!((*b).id, 2);
            assert_eq!((*m).primaryVmListHead, core::ptr::addr_of_mut!((*b).managerNode));
            assert_eq!((*m).primaryVmListTail, core::ptr::addr_of_mut!((*a).managerNode));
            assert_eq!((*b).managerNode.next, core::ptr::addr_of_mut!((*a).managerNode));
            assert_eq!((*a).managerNode.previous, core::ptr::addr_of_mut!((*b).managerNode));

            // Variant0 appends to the primary back.
            let idf = (*m).AddVmVariant0(f);
            assert_eq!(idf.value, 3);
            assert_eq!((*f).id, 3);
            assert_eq!((*m).primaryVmListTail, core::ptr::addr_of_mut!((*f).managerNode));
            assert_eq!((*a).managerNode.next, core::ptr::addr_of_mut!((*f).managerNode));
            assert_eq!((*f).managerNode.previous, core::ptr::addr_of_mut!((*a).managerNode));

            // Variant1 appends to the secondary back.
            let idc = (*m).AddVmVariant1(c);
            assert_eq!(idc.value, 4);
            let idd = (*m).AddVmVariant1(d);
            assert_eq!(idd.value, 5);
            assert_eq!((*m).secondaryVmListHead, core::ptr::addr_of_mut!((*c).managerNode));
            assert_eq!((*m).secondaryVmListTail, core::ptr::addr_of_mut!((*d).managerNode));
            assert_eq!((*c).managerNode.next, core::ptr::addr_of_mut!((*d).managerNode));
            assert_eq!((*d).managerNode.previous, core::ptr::addr_of_mut!((*c).managerNode));

            // Variant3 inserts at the secondary head.
            let ide = (*m).AddVmVariant3(e);
            assert_eq!(ide.value, 6);
            assert_eq!((*m).secondaryVmListHead, core::ptr::addr_of_mut!((*e).managerNode));
            assert_eq!((*e).managerNode.next, core::ptr::addr_of_mut!((*c).managerNode));
            assert_eq!((*c).managerNode.previous, core::ptr::addr_of_mut!((*e).managerNode));
            assert_eq!((*m).secondaryVmListTail, core::ptr::addr_of_mut!((*d).managerNode));
            assert_eq!((*m).nextVmId.value, 6);

            // FindVm resolves both lists.
            assert_eq!((*m).FindVm(AnmVmIdView::from_value(1)), a);
            assert_eq!((*m).FindVm(AnmVmIdView::from_value(5)), d);
            assert!((*m).FindVm(AnmVmIdView::from_value(0)).is_null());
            assert!((*m).FindVm(AnmVmIdView::from_value(99)).is_null());

            // Unlink everything in mixed order.
            assert_eq!((*m).RemoveVm(b), 0);
            assert_eq!((*m).RemoveVm(a), 0);
            assert_eq!((*m).RemoveVm(f), 0);
            assert!((*m).primaryVmListHead.is_null());
            assert!((*m).primaryVmListTail.is_null());
            assert_eq!((*m).RemoveVm(e), 0);
            assert_eq!((*m).RemoveVm(d), 0);
            assert_eq!((*m).RemoveVm(c), 0);
            assert!((*m).secondaryVmListHead.is_null());
            assert!((*m).secondaryVmListTail.is_null());
        }
    }

    #[test]
    fn update_vms_empty_and_deletion_marked() {
        let _guard = g_PlatformTestLock
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        let manager: Box<AnmRenderManagerView> = unsafe { Box::new(core::mem::zeroed()) };
        let m: *mut AnmRenderManagerView = &*manager as *const _ as *mut _;

        unsafe {
            // Empty lists: both passes succeed and rebuild the sentinel chains.
            // UpdatePrimaryVms does not reset the shared processed counter.
            (*m).vmsProcessedThisFrame = 5;
            assert_eq!((*m).UpdatePrimaryVms(), 1);
            assert_eq!((*m).vmsProcessedThisFrame, 5);
            for layer in 0..19 {
                assert_eq!((*m).drawLayerSentinels[layer].nextInDrawLayer, null_mut());
            }

            (*m).vmsProcessedThisFrame = 7;
            assert_eq!((*m).UpdateSecondaryVms(), 1);
            assert_eq!((*m).vmsProcessedThisFrame, 0);
            assert_eq!((*m).drawLayerSentinels[19].nextInDrawLayer, null_mut());

            // Delete-marked primary VMs are removed without calling ExecuteScript.
            let vm = (*m).AllocateVm();
            let id = (*m).AddVmVariant2(vm);
            assert_eq!(id.value, 1);
            (*vm).flags35C |= 0x0400_0000u32;
            assert_eq!((*m).UpdatePrimaryVms(), 1);
            assert_eq!((*m).vmsProcessedThisFrame, 1);
            assert!((*m).primaryVmListHead.is_null());
            assert!((*m).primaryVmListTail.is_null());
            assert_eq!((*m).vmPoolUsed[0], 0);
            assert_eq!((*vm).id, 0);
            assert_eq!((*vm).flagsLow16(), 7);

            // Delete-marked secondary VMs are removed as well.
            let vm2 = (*m).AllocateVm();
            let _id2 = (*m).AddVmVariant1(vm2);
            (*vm2).flags35C |= 0x0400_0000u32;
            assert_eq!((*m).UpdateSecondaryVms(), 1);
            assert_eq!((*m).vmsProcessedThisFrame, 1);
            assert!((*m).secondaryVmListHead.is_null());
            assert!((*m).secondaryVmListTail.is_null());
            assert_eq!((*m).vmPoolUsed[1], 0);
        }
    }

    #[test]
    fn manager_marking_and_position_propagation() {
        let _guard = g_PlatformTestLock
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        let manager: Box<AnmRenderManagerView> = unsafe { Box::new(core::mem::zeroed()) };
        let m: *mut AnmRenderManagerView = &*manager as *const _ as *mut _;

        let mut loadedA: AnmLoadedView =
            unsafe { core::mem::MaybeUninit::zeroed().assume_init() };
        let mut loadedB: AnmLoadedView =
            unsafe { core::mem::MaybeUninit::zeroed().assume_init() };
        let loadedAPtr = &mut loadedA as *mut AnmLoadedView;
        let loadedBPtr = &mut loadedB as *mut AnmLoadedView;

        unsafe {
            let root = (*m).AllocateVm();
            let other = (*m).AllocateVm();
            let idRoot = (*m).AddVmVariant2(root);
            let idOther = (*m).AddVmVariant2(other);
            assert_eq!(idRoot.value, 1);
            assert_eq!(idOther.value, 2);

            (*root).anmFile = loadedAPtr;
            (*other).anmFile = loadedBPtr;

            // MarkLoadedVmsForDeletion only marks VMs backed by the given resource.
            (*m).MarkLoadedVmsForDeletion(loadedAPtr);
            assert_eq!((*root).flags35C & 0x0400_0000u32, 0x0400_0000u32);
            assert_eq!((*other).flags35C & 0x0400_0000u32, 0);
            (*root).flags35C &= !0x0400_0000u32;

            // Layer child linked through layerNode receives propagated updates.
            let mut child = zeroed_vm();
            let childPtr = &mut child as *mut AnmVmView;
            (*childPtr).layerNode.owner = childPtr as *mut c_void;
            (*childPtr).layerNode.previous = core::ptr::addr_of_mut!((*root).layerNode);
            (*root).layerNode.next = core::ptr::addr_of_mut!((*childPtr).layerNode);

            (*m).SetVmPendingInterrupt(idRoot, 42);
            assert_eq!((*root).pendingInterrupt, 42);
            assert_eq!((*childPtr).pendingInterrupt, 42);

            let pos = AnmFloat3View::from_xyz(10.0, 20.0, 30.0);
            (*m).SetVmPosition(idRoot, &pos);
            assert_eq!((*root).positionOffset, pos);
            assert_eq!((*childPtr).positionOffset, pos);

            let world = AnmFloat3View::from_xyz(-224.0, -16.0, 5.0);
            (*m).SetVmWorldPosition(idRoot, &world);
            assert_eq!((*root).positionOffset, AnmFloat3View::from_xyz(0.0, 0.0, 5.0));
            assert_eq!(
                (*childPtr).positionOffset,
                AnmFloat3View::from_xyz(0.0, 0.0, 5.0)
            );

            let got = (*m).GetVmPosition(idRoot);
            assert_eq!(got, core::ptr::addr_of_mut!((*root).positionOffset));
            assert!((*m).GetVmPosition(AnmVmIdView::from_value(99)).is_null());

            // Unlink the layer child, then remove both managed VMs.
            (*root).layerNode.next = null_mut();
            (*childPtr).layerNode.previous = null_mut();
            assert_eq!((*m).RemoveVm(root), 0);
            assert_eq!((*m).RemoveVm(other), 0);
            assert!((*m).primaryVmListHead.is_null());
            assert!((*m).primaryVmListTail.is_null());
        }
    }

    #[test]
    fn player_mark_managed_vm_pending_bridges() {
        let _guard = g_PlatformTestLock
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        let manager: Box<AnmRenderManagerView> = unsafe { Box::new(core::mem::zeroed()) };
        let m: *mut AnmRenderManagerView = &*manager as *const _ as *mut _;
        unsafe {
            let saved = g_AnmRenderManagerView;
            let vm = (*m).AllocateVm();
            let id = (*m).AddVmVariant2(vm);
            assert_eq!(id.value, 1);

            // Null global manager is guarded.
            g_AnmRenderManagerView = null_mut();
            PlayerMarkManagedVmPending(1);
            assert_eq!((*vm).flags35C & 0x0400_0000u32, 0);

            g_AnmRenderManagerView = m;
            PlayerMarkManagedVmPending(1);
            assert_eq!((*vm).flags35C & 0x0400_0000u32, 0x0400_0000u32);
            (*vm).flags35C &= !0x0400_0000u32;

            PlayerMarkManagedVmPendingWithManager(null_mut(), 1);
            assert_eq!((*vm).flags35C & 0x0400_0000u32, 0);
            PlayerMarkManagedVmPendingWithManager(m, 1);
            assert_eq!((*vm).flags35C & 0x0400_0000u32, 0x0400_0000u32);
            (*vm).flags35C &= !0x0400_0000u32;

            // AnmSetVmScriptIndexAndExecute with unknown id or null manager is a no-op
            // (never reaches the ExecuteScript todo!()).
            let unknownId: u32 = 12345;
            AnmSetVmScriptIndexAndExecute(&unknownId, 0);
            g_AnmRenderManagerView = null_mut();
            AnmSetVmScriptIndexAndExecute(&unknownId, 0);
            AnmSetVmScriptIndexAndExecute(core::ptr::null(), 0);
            assert_eq!((*vm).flags35C & 0x0400_0000u32, 0);

            g_AnmRenderManagerView = saved;
            assert_eq!((*m).RemoveVm(vm), 0);
        }
    }
}

#[cfg(test)]
mod executescript_tests {
    use super::*;
    use crate::Platform::g_PlatformTestLock;

    fn make_instr(
        opcode: i16,
        size: u16,
        time: i16,
        variableMask: u16,
        words: [i32; 10],
    ) -> AnmRawInstructionView {
        AnmRawInstructionView {
            opcode,
            size,
            time,
            variableMask,
            args: AnmRawInstructionArgsView { intArgs: words },
        }
    }

    fn zeroed_vm() -> AnmVmView {
        unsafe { core::mem::zeroed() }
    }

    fn setup_vm(vm: &mut AnmVmView, script: *mut AnmRawInstructionView) {
        vm.beginningOfScript = script;
        vm.currentInstruction = script;
        vm.scriptTimer.current = 0;
        vm.scriptTimer.previous = 0;
        vm.scriptTimer.subframe = 0.0;
        vm.scriptTimer.scale = unsafe { core::ptr::addr_of_mut!(g_AnmGameSpeed) };
        vm.scriptTimer.flags = 1;
    }

    #[test]
    fn i_set_variable_then_end() {
        let _guard = g_PlatformTestLock
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        let mut instrs = [
            make_instr(
                ANM_OP_I_SET,
                12,
                0,
                0b0001,
                [ANM_VAR_I0, 7, 0, 0, 0, 0, 0, 0, 0, 0],
            ),
            make_instr(ANM_OP_END, 4, 1, 0, [0; 10]),
        ];
        let mut vm = zeroed_vm();
        setup_vm(&mut vm, instrs.as_mut_ptr());
        let script = instrs.as_mut_ptr();

        // First call executes I_SET, stops before END (time 1 > current 0),
        // then ticks the script timer to current=1.
        assert_eq!(AnmRenderManagerView::ExecuteScript(&mut vm), 0);
        assert_eq!(vm.intVar0, 7);
        assert_eq!(vm.scriptTimer.current, 1);
        assert_eq!(vm.currentInstruction, unsafe { script.add(1) });

        // Second call executes END: visible cleared, instruction pointer nulled.
        assert_eq!(AnmRenderManagerView::ExecuteScript(&mut vm), 1);
        assert_eq!(vm.visible(), 0);
        assert!(vm.currentInstruction.is_null());
    }

    #[test]
    fn position_scale_and_wait_ops() {
        let _guard = g_PlatformTestLock
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        let mut instrs = [
            // ANM_OP_POSITION: x=10.0, y=20.0, z=30.0 (literal floats).
            make_instr(
                ANM_OP_POSITION,
                16,
                0,
                0,
                [
                    10.0f32.to_bits() as i32,
                    20.0f32.to_bits() as i32,
                    30.0f32.to_bits() as i32,
                    0,
                    0,
                    0,
                    0,
                    0,
                    0,
                    0,
                ],
            ),
            make_instr(
                ANM_OP_SCALE,
                12,
                0,
                0,
                [2.0f32.to_bits() as i32, 4.0f32.to_bits() as i32, 0, 0, 0, 0, 0, 0, 0, 0],
            ),
            make_instr(ANM_OP_WAIT, 8, 0, 0, [2, 0, 0, 0, 0, 0, 0, 0, 0, 0]),
            make_instr(ANM_OP_END, 4, 0, 0, [0; 10]),
        ];
        let mut vm = zeroed_vm();
        setup_vm(&mut vm, instrs.as_mut_ptr());
        let script = instrs.as_mut_ptr();

        // POSITION, SCALE run at time 0, WAIT decrements the timer by 2 and
        // loops until the timer reaches the following instructions' time 0.
        assert_eq!(AnmRenderManagerView::ExecuteScript(&mut vm), 0);
        assert_eq!(vm.position.x, 10.0);
        assert_eq!(vm.position.y, 20.0);
        assert_eq!(vm.position.z, 30.0);
        assert_eq!(vm.scaleX, 2.0);
        assert_eq!(vm.scaleY, 4.0);
        assert_eq!(vm.updateScale(), 1);
        assert_eq!(vm.currentInstruction, unsafe { script.add(3) });

        // WAIT moved the timer to -2; the end-of-frame Tick advances it by one.
        // A second call only ticks to 0 and still does not execute END (0 > -1).
        assert_eq!(AnmRenderManagerView::ExecuteScript(&mut vm), 0);
        assert_eq!(vm.currentInstruction, unsafe { script.add(3) });

        // Third call: timer is 0, END executes.
        assert_eq!(AnmRenderManagerView::ExecuteScript(&mut vm), 1);
        assert!(vm.currentInstruction.is_null());
    }

    #[test]
    fn stop_sets_stopped_and_ticks_velocity() {
        let _guard = g_PlatformTestLock
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        let mut instrs = [
            make_instr(ANM_OP_STOP, 4, 0, 0, [0; 10]),
        ];
        let mut vm = zeroed_vm();
        setup_vm(&mut vm, instrs.as_mut_ptr());
        vm.angularVelocity.x = 0.5;
        vm.scaleGrowth.y = 2.0;
        vm.scaleY = 1.0;

        assert_eq!(AnmRenderManagerView::ExecuteScript(&mut vm), 0);
        assert_eq!(vm.stopped(), 1);
        assert_eq!(vm.updateRotation(), 1);
        assert_eq!(vm.rotation.x, 0.5); // AddNormalizeAngle(0, 1.0 * 0.5)
        assert_eq!(vm.updateScale(), 1);
        assert_eq!(vm.scaleY, 3.0);
    }

    #[test]
    fn create_vm_variant0_uses_pool_and_primary_list() {
        let _guard = g_PlatformTestLock
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        unsafe {
            let previous_manager = g_AnmRenderManagerView;
            // Allocate the 7.3 MB manager on the heap without a stack temporary.
            let layout = std::alloc::Layout::new::<AnmRenderManagerView>();
            let manager_ptr =
                std::alloc::alloc_zeroed(layout) as *mut AnmRenderManagerView;
            assert!(!manager_ptr.is_null());
            g_AnmRenderManagerView = manager_ptr;

            let mut scripts = [core::ptr::null_mut::<AnmRawInstructionView>(); 4];
            let mut resource: AnmLoadedView = core::mem::zeroed();
            resource.scripts = scripts.as_mut_ptr();
            resource.pendingLoadCount = 0;

            let id = resource.CreateVmVariant0(0, 3);
            assert_ne!(id.value, 0);
            assert!(!(*manager_ptr).primaryVmListHead.is_null());
            assert_eq!((*manager_ptr).vmPoolUsed[0], 1);
            assert_eq!((*manager_ptr).nextVmPoolIndex, 1);

            g_AnmRenderManagerView = previous_manager;
            // Release the heap block directly (zeroed storage has no owned data).
            std::alloc::dealloc(manager_ptr as *mut u8, layout);
        }
    }
}
