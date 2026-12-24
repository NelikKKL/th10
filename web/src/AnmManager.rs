// Port of AnmManager.hpp (types, enums, constants, inline methods and globals)
// plus selected concrete helpers ported from AnmManager.cpp:
// AnmVmTimerView::Initialize/Add, AnmMatrixView::SetIdentity,
// AnmVmLayerNodeView::InsertAfter, AnmRenderManagerView::FindVm and
// MarkVmForDeletion. Interpreter/resource-loading methods (ExecuteScript,
// AnmLoadedView::SetSprite, SetAndExecuteScriptIndex) remain todo!() stubs
// for the next batch.

use core::ffi::c_void;
use core::ops::{Add, AddAssign, Mul, Sub};
use core::ptr::{self, null_mut};

use crate::AnmVmId::AnmVmIdView;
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

impl AnmLoadedView {
    // AnmManager.cpp: AnmLoadedView::SetSprite (not ported in this batch).
    pub fn SetSprite(&mut self, vm: *mut AnmVmView, spriteIndex: i32) -> i32 {
        let _ = (vm, spriteIndex);
        todo!("AnmManager.cpp: AnmLoadedView::SetSprite not ported yet")
    }

    // AnmManager.cpp: AnmLoadedView::SetAndExecuteScriptIndex (not ported in this batch).
    pub fn SetAndExecuteScriptIndex(&mut self, vm: *mut AnmVmView, scriptIndex: i32) {
        let _ = (vm, scriptIndex);
        todo!("AnmManager.cpp: AnmLoadedView::SetAndExecuteScriptIndex not ported yet")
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

    // AnmManager.cpp: AnmRenderManagerView::ExecuteScript (interpreter not ported yet).
    pub fn ExecuteScript(vm: *mut AnmVmView) -> i32 {
        let _ = vm;
        todo!("AnmManager.cpp: AnmRenderManagerView::ExecuteScript not ported yet")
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
        assert_eq!(u.v(), 1.0);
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
}
