// Port of AnmManager.hpp (types, enums, constants, inline methods and globals)
// plus concrete helpers ported from AnmManager.cpp:
// AnmRandomU32InRange, AddNormalizeAngle, CalculateAnmInterpolation,
// AnmVmView::GetFloatVar/GetIntVar/GetFloatVarPtr/GetIntVarPtr and the
// Start*Interpolation installers, AnmFloat3View::FromAngleMagnitude, the
// AnmVm*InterpolationView evaluators, AnmRenderManagerView VM list/update/
// allocation/removal helpers, AnmLoadedView::SetSprite,
// SetAndExecuteScriptIndex, SetAndExecuteScriptIdx, AnmVmTimerView::Initialize/
// Add, AnmMatrixView::SetIdentity, AnmVmLayerNodeView::InsertAfter,
// AnmRenderManagerView::FindVm/MarkVmForDeletion, the complete ANM interpreter
// (ExecuteScript), draw path (Draw/DrawInner/Draw2D/Draw3D/DrawMode6/7/...,
// FlushVertexBuffer/SetupVertexBuffer, D3DX math), PulsingRadialTrail callbacks,
// AsciiManagerView (initialize/queues/string draw) and the ANM loader
// (constructors/destructor, ReadAnmEntries/LoadAnm/PreloadAnm/PostloadAnmEntry/
// LoadTextureData/LoadExternalTextureData/ServicePreloadedAnms/ReleaseAnm,
// AnmLoadedView::Release/LoadSprite, texture helpers with Renderer stubs,
// surface staging/capture helpers, DrawText*).

use core::ffi::c_void;
use core::ops::{Add, AddAssign, Mul, Sub};
use core::ptr::{self, null_mut};

use crate::AnmVmId::AnmVmIdView;
use crate::Rng::{g_AlternateRngView, g_RngView, RngView};
use crate::D3d9View::{
    D3d9DeviceView, D3d9ImageInfoView, D3d9LockedRectView, D3d9PointView, D3d9RectView,
    D3d9SurfaceDescriptionView, D3d9SurfaceView, D3d9TextureView, D3d9VertexBufferView,
    D3D9_VIEW_BLEND_INVSRCALPHA, D3D9_VIEW_BLEND_ONE, D3D9_VIEW_FMT_A1R5G5B5,
    D3D9_VIEW_FMT_A4R4G4B4, D3D9_VIEW_FMT_A8R8G8B8, D3D9_VIEW_FMT_UNKNOWN, D3D9_VIEW_FVF_DIFFUSE,
    D3D9_VIEW_FVF_TEX1, D3D9_VIEW_FVF_XYZ, D3D9_VIEW_FVF_XYZRHW, D3D9_VIEW_POOL_MANAGED,
    D3D9_VIEW_PT_TRIANGLEFAN, D3D9_VIEW_PT_TRIANGLELIST, D3D9_VIEW_PT_TRIANGLESTRIP,
    D3D9_VIEW_RS_DESTBLEND, D3D9_VIEW_RS_TEXTUREFACTOR, D3D9_VIEW_RS_ZWRITEENABLE,
    D3D9_VIEW_SAMP_MAGFILTER, D3D9_VIEW_SAMP_MINFILTER, D3D9_VIEW_TEXF_LINEAR,
    D3D9_VIEW_TEXF_NONE, D3D9_VIEW_TEXF_POINT, D3D9_VIEW_TOP_MODULATE, D3D9_VIEW_TOP_SELECTARG1,
    D3D9_VIEW_TA_DIFFUSE, D3D9_VIEW_TA_TEXTURE, D3D9_VIEW_TA_TFACTOR, D3D9_VIEW_TS_TEXTURE0,
    D3D9_VIEW_TS_WORLD, D3D9_VIEW_TSS_ALPHAARG1, D3D9_VIEW_TSS_ALPHAARG2,
    D3D9_VIEW_TSS_ALPHAOP, D3D9_VIEW_TSS_COLORARG1, D3D9_VIEW_TSS_COLORARG2,
    D3D9_VIEW_TSS_COLOROP,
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
    // AnmManager.cpp: AnmVmView::InitializePulsingRadialTrail (target 0x004452F0).
    // Allocates the 33-vertex radial fan payload and installs its update/draw
    // callbacks. Called only by ANM_OP_RENDER_MODE == 10.
    pub fn InitializePulsingRadialTrail(&mut self) -> i32 {
        unsafe {
            if !self.generatedVertices.is_null() {
                // TODO(AnmManager.cpp): free(generatedVertices) with the layout
                // matching the allocation site (ANM_OP_ALLOC_VERTICES uses a
                // size derived from generatedVertexCount).
                self.generatedVertices = null_mut();
            }

            let layout = std::alloc::Layout::new::<PulsingRadialTrailDataView>();
            let ptr = std::alloc::alloc_zeroed(layout) as *mut PulsingRadialTrailDataView;
            self.generatedVertices = ptr as *mut c_void;
            self.positionCallback = Some(UpdatePulsingRadialTrail);
            self.drawCallback = Some(DrawPulsingRadialTrail);

            let data = &mut *ptr;
            data.uvVelocity.x = (*core::ptr::addr_of_mut!(g_RngView))
                .GetRandomF32Signed()
                * (1.0f32 / 120.0f32);
            data.uvVelocity.y = (*core::ptr::addr_of_mut!(g_RngView))
                .GetRandomF32Signed()
                * (1.0f32 / 120.0f32);

            let mut angle = -3.1415927f32;
            let mut vertex = data.vertices.as_mut_ptr();
            let start = self.position + self.positionOffset;
            (*vertex).x = start.x;
            (*vertex).y = start.y;
            (*vertex).z = start.z;
            (*vertex).rhw = 1.0f32;
            (*vertex).uv.x = 0.5f32;
            (*vertex).uv.y = 0.5f32;
            vertex = vertex.add(1);

            let mut radialVelocity = (*core::ptr::addr_of_mut!(g_RngView))
                .GetRandomF32Signed()
                * (1.0f32 / 15.0f32);
            let mut i = 1;
            while i < 32 {
                if angle >= 3.1415927f32 {
                    angle -= 6.2831855f32;
                }

                (*vertex).rhw = 1.0f32;
                let mut direction = AnmFloat3View::new();
                direction.FromAngleMagnitude(angle, 0.5f32);
                (*vertex).z = 0.0f32;
                (*vertex).uv.x = direction.x + 0.5f32;
                (*vertex).uv.y = direction.y + 0.5f32;

                data.radii[i] = (*core::ptr::addr_of_mut!(g_RngView))
                    .GetRandomF32Signed()
                    * 8.0f32
                    + 80.0f32;
                data.radialVelocities[i] = radialVelocity;
                radialVelocity += (*core::ptr::addr_of_mut!(g_RngView))
                    .GetRandomF32Signed()
                    * (1.0f32 / 30.0f32);
                if radialVelocity < -(1.0f32 / 15.0f32) {
                    radialVelocity = -(1.0f32 / 15.0f32);
                } else if radialVelocity > (1.0f32 / 15.0f32) {
                    radialVelocity = 1.0f32 / 15.0f32;
                }

                let mut position = AnmFloat3View::new();
                position.FromAngleMagnitude(angle, data.radii[i]);
                let position = position + (self.position + self.positionOffset);
                (*vertex).x = position.x;
                (*vertex).y = position.y;
                (*vertex).z = position.z;
                vertex = vertex.add(1);
                angle += 0.2026834041f32;
                i += 1;
            }

            0
        }
    }
}

// AnmManager.cpp: UpdatePulsingRadialTrail (target 0x00445620).
// Advances the ring radii and scrolls its UVs. TH10 uses the X velocity for
// both U and V, including the center vertex.
pub unsafe extern "system" fn UpdatePulsingRadialTrail(vm: *mut AnmVmView) -> i32 {
    if vm.is_null() {
        return 0;
    }
    let data = (*vm).generatedVertices as *mut PulsingRadialTrailDataView;
    if data.is_null() {
        return 0;
    }
    let angleStep = 0.2026834041f32;
    let mut angle = -3.1415927f32;
    let add = (*vm).position + (*vm).positionOffset;
    let vertex = (*data).vertices.as_mut_ptr();

    (*vertex).x = add.x;
    (*vertex).y = add.y;
    (*vertex).z = add.z;

    (*vertex).uv.x += (*data).uvVelocity.x;
    if (*vertex).uv.x < 0.0f32 {
        for j in 0..33 {
            (*data).vertices[j].uv.x += 1.0f32;
        }
    }
    (*vertex).uv.y += (*data).uvVelocity.x;
    if (*vertex).uv.y < 0.0f32 {
        for j in 0..33 {
            (*data).vertices[j].uv.y += 1.0f32;
        }
    }
    (*vertex).set_color((*vm).primaryColor.raw());
    let mut v = vertex.add(1);

    let mut i = 1;
    while i < 32 {
        (*v).uv.x += (*data).uvVelocity.x;
        if (*v).uv.x < 0.0f32 {
            for j in 0..33 {
                (*data).vertices[j].uv.x += 1.0f32;
            }
        }
        (*v).uv.y += (*data).uvVelocity.x;
        if (*v).uv.y < 0.0f32 {
            for j in 0..33 {
                (*data).vertices[j].uv.y += 1.0f32;
            }
        }

        (*v).set_color((*vm).primaryColor.raw());
        (*v).diffuse.set_alpha(0);
        (*data).radii[i] += (*data).radialVelocities[i];
        let mut polar = AnmFloat3View::new();
        polar.FromAngleMagnitude(angle, (*data).radii[i]);
        // FromAngleMagnitude writes only X/Y; the original += on the vertex's
        // Float3 view adds the position Z to the existing vertex Z as well.
        (*v).x = polar.x;
        (*v).y = polar.y;
        (*v).x += add.x;
        (*v).y += add.y;
        (*v).z += add.z;
        v = v.add(1);
        angle += angleStep;
        i += 1;
    }

    *v = (*data).vertices[1];
    0
}

// AnmManager.cpp: DrawPulsingRadialTrail (target 0x00445880).
// Submits the generated fan as 31 triangles.
pub unsafe extern "system" fn DrawPulsingRadialTrail(vm: *mut AnmVmView) -> i32 {
    if !vm.is_null() {
        let data = (*vm).generatedVertices as *mut PulsingRadialTrailDataView;
        let manager = g_AnmRenderManagerView;
        if !manager.is_null() && !data.is_null() {
            (*manager).DrawTexturedTriangleFan(vm, (*data).vertices.as_mut_ptr(), 33);
        }
    }
    0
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

// ProductData.asm: g_AnmTextureFormats / g_AnmTextureBytesPerPixel
// (rdata_00046F288 / rdata_00046F2A0).
pub static g_AnmTextureFormats: [u32; 6] = [0, 21, 25, 23, 20, 26];
pub static g_AnmTextureBytesPerPixel: [u32; 6] = [4, 4, 2, 2, 3, 2];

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

// ---------------------------------------------------------------------------
// AnmManager.cpp: draw path (targets 0x004423C0..0x0044526C), thumbnails of
// the D3DX math and the AsciiManagerView text queue/string renderer.
// D3D9 calls go through the D3d9View vtables (guarded for a null device so
// offline tests do not invoke Direct3D).
// ---------------------------------------------------------------------------

pub const g_AnmHalfPixel: f32 = 0.5f32;

// AnmManager.cpp: MixAnmColor (target 0x004423C0).
// Multiplies two color channels with 7-bit normalization and saturates to one
// byte.
pub fn MixAnmColor(source: u8, multiplier: u8) -> u8 {
    let mut mixed = (source as u32 * multiplier as u32) / 128u32;
    if mixed >= 256u32 {
        mixed = 255u32;
    }
    mixed as u8
}

#[inline]
fn anm_set_render_state(state: u32, value: u32) {
    unsafe {
        let device = g_Direct3DDevice;
        if !device.is_null() {
            (*device).SetRenderState(state, value);
        }
    }
}

#[inline]
fn anm_set_sampler_state(sampler: u32, state: u32, value: u32) {
    unsafe {
        let device = g_Direct3DDevice;
        if !device.is_null() {
            (*device).SetSamplerState(sampler, state, value);
        }
    }
}

#[inline]
fn anm_set_tss(stage: u32, state: u32, value: u32) {
    unsafe {
        let device = g_Direct3DDevice;
        if !device.is_null() {
            (*device).SetTextureStageState(stage, state, value);
        }
    }
}

#[inline]
fn anm_set_fvf(fvf: u32) {
    unsafe {
        let device = g_Direct3DDevice;
        if !device.is_null() {
            (*device).SetFVF(fvf);
        }
    }
}

#[inline]
fn anm_set_transform(state: u32, matrix: *const c_void) {
    unsafe {
        let device = g_Direct3DDevice;
        if !device.is_null() {
            (*device).SetTransform(state, matrix);
        }
    }
}

#[inline]
fn anm_draw_primitive_up(
    primitiveType: u32,
    primitiveCount: u32,
    vertices: *const c_void,
    stride: u32,
) {
    unsafe {
        let device = g_Direct3DDevice;
        if !device.is_null() {
            (*device).DrawPrimitiveUP(primitiveType, primitiveCount, vertices, stride);
        }
    }
}

#[inline]
fn anm_draw_primitive(primitiveType: u32, startVertex: u32, primitiveCount: u32) {
    unsafe {
        let device = g_Direct3DDevice;
        if !device.is_null() {
            (*device).DrawPrimitive(primitiveType, startVertex, primitiveCount);
        }
    }
}

#[inline]
fn anm_set_stream_source(stream: u32, data: *mut c_void, offset: u32, stride: u32) {
    unsafe {
        let device = g_Direct3DDevice;
        if !device.is_null() {
            (*device).SetStreamSource(stream, data, offset, stride);
        }
    }
}

#[inline]
fn anm_set_texture(stage: u32, texture: *mut c_void) {
    unsafe {
        let device = g_Direct3DDevice;
        if !device.is_null() {
            (*device).SetTexture(stage, texture);
        }
    }
}

// Standard D3DX9 row-major matrix / vector helpers (no D3DX dependency).
fn d3dx_matrix_rotation_x(angle: f32) -> AnmMatrixView {
    let sine = (angle as f64).sin() as f32;
    let cosine = (angle as f64).cos() as f32;
    let mut m = AnmMatrixView::new();
    m.values[0] = 1.0f32;
    m.values[5] = cosine;
    m.values[6] = sine;
    m.values[9] = -sine;
    m.values[10] = cosine;
    m.values[15] = 1.0f32;
    m
}

fn d3dx_matrix_rotation_y(angle: f32) -> AnmMatrixView {
    let sine = (angle as f64).sin() as f32;
    let cosine = (angle as f64).cos() as f32;
    let mut m = AnmMatrixView::new();
    m.values[0] = cosine;
    m.values[2] = -sine;
    m.values[5] = 1.0f32;
    m.values[8] = sine;
    m.values[10] = cosine;
    m.values[15] = 1.0f32;
    m
}

fn d3dx_matrix_rotation_z(angle: f32) -> AnmMatrixView {
    let sine = (angle as f64).sin() as f32;
    let cosine = (angle as f64).cos() as f32;
    let mut m = AnmMatrixView::new();
    m.values[0] = cosine;
    m.values[1] = sine;
    m.values[4] = -sine;
    m.values[5] = cosine;
    m.values[10] = 1.0f32;
    m.values[15] = 1.0f32;
    m
}

// D3DXMatrixMultiply (out = a * b, row-major storage).
fn d3dx_matrix_multiply(a: &AnmMatrixView, b: &AnmMatrixView) -> AnmMatrixView {
    let mut out = AnmMatrixView::new();
    let mut row = 0usize;
    while row < 4 {
        let mut col = 0usize;
        while col < 4 {
            out.values[row * 4 + col] = a.values[row * 4] * b.values[col]
                + a.values[row * 4 + 1] * b.values[4 + col]
                + a.values[row * 4 + 2] * b.values[8 + col]
                + a.values[row * 4 + 3] * b.values[12 + col];
            col += 1;
        }
        row += 1;
    }
    out
}

// D3DXVec3TransformCoord.
fn d3dx_vec3_transform_coord(v: &AnmFloat3View, m: &AnmMatrixView) -> AnmFloat3View {
    let x = v.x;
    let y = v.y;
    let z = v.z;
    let w = x * m.values[3] + y * m.values[7] + z * m.values[11] + m.values[15];
    AnmFloat3View::from_xyz(
        (x * m.values[0] + y * m.values[4] + z * m.values[8] + m.values[12]) / w,
        (x * m.values[1] + y * m.values[5] + z * m.values[9] + m.values[13]) / w,
        (x * m.values[2] + y * m.values[6] + z * m.values[10] + m.values[14]) / w,
    )
}

// D3DXVec3Project.
fn d3dx_vec3_project(
    p: &AnmFloat3View,
    viewport: &AnmViewportView,
    proj: &AnmMatrixView,
    view: &AnmMatrixView,
    world: &AnmMatrixView,
) -> AnmFloat3View {
    let mut v = d3dx_vec3_transform_coord(p, world);
    v = d3dx_vec3_transform_coord(&v, view);
    v = d3dx_vec3_transform_coord(&v, proj);
    AnmFloat3View::from_xyz(
        (v.x + 1.0f32) * (viewport.width as f32) / 2.0f32 + viewport.x as f32,
        (-v.y + 1.0f32) * (viewport.height as f32) / 2.0f32 + viewport.y as f32,
        v.z * (viewport.maxZ - viewport.minZ) + viewport.minZ,
    )
}

// D3DXVec4Transform.
fn d3dx_vec4_transform(v: &AnmFloat4View, m: &AnmMatrixView) -> AnmFloat4View {
    AnmFloat4View::from_xyzw(
        v.x * m.values[0] + v.y * m.values[4] + v.z * m.values[8] + v.w * m.values[12],
        v.x * m.values[1] + v.y * m.values[5] + v.z * m.values[9] + v.w * m.values[13],
        v.x * m.values[2] + v.y * m.values[6] + v.z * m.values[10] + v.w * m.values[14],
        v.x * m.values[3] + v.y * m.values[7] + v.z * m.values[11] + v.w * m.values[15],
    )
}

// AnmManager.cpp: static __forceinline float AnmFloat3Length(...)
fn AnmFloat3Length(value: &AnmFloat3View) -> f32 {
    let sum = value.x * value.x + value.y * value.y + value.z * value.z;
    (sum as f64).sqrt() as f32
}

// AnmManager.cpp: AnmRenderManagerView::TranslateRotation (target 0x00443680).
// Applies the renderer's 2D rotation and translation to one shared vertex.
pub fn TranslateRotation(
    vertex: &mut AnmRenderVertexView,
    x: f32,
    y: f32,
    sine: f32,
    cosine: f32,
    xOffset: f32,
    yOffset: f32,
) {
    vertex.x = x * cosine - y * sine + xOffset;
    vertex.y = x * sine + y * cosine + yOffset;
}

impl AnmRenderManagerView {
    // AnmManager.cpp: AnmRenderManagerView::ReleaseAnm (target 0x004477D0)
    // Validates a 33-slot index, releases the loaded owner, and deletes the
    // 0x130-byte allocation.
    pub fn ReleaseAnm(&mut self, index: i32) {
        if index < 0 || index >= self.loadedAnms.len() as i32 {
            return;
        }
        let loaded = self.loadedAnms[index as usize];
        if !loaded.is_null() {
            unsafe {
                (*loaded).Release();
                drop(Box::from_raw(loaded));
            }
            self.loadedAnms[index as usize] = null_mut();
        }
    }

    // AnmManager.cpp: AnmRenderManagerView::SetupVertexBuffer (target 0x004462F0)
    // Builds the fixed -128..+128 XYZ/UV quad, mirrors it to the background
    // quad storage, uploads it into a managed vertex buffer and binds the
    // stream with a 0x14-byte stride.
    pub fn SetupVertexBuffer(&mut self) {
        unsafe {
            let q = self.untexturedVertices.as_mut_ptr();
            (*q.add(0)).x = -128.0f32;
            (*q.add(2)).x = -128.0f32;
            (*q.add(3)).x = 128.0f32;
            (*q.add(1)).x = 128.0f32;
            (*q.add(0)).y = -128.0f32;
            (*q.add(1)).y = -128.0f32;
            (*q.add(3)).y = 128.0f32;
            (*q.add(2)).y = 128.0f32;
            (*q.add(3)).z = 0.0f32;
            (*q.add(2)).z = 0.0f32;
            (*q.add(1)).z = 0.0f32;
            (*q.add(0)).z = 0.0f32;
            (*q.add(2)).u = 0.0f32;
            (*q.add(0)).u = 0.0f32;
            (*q.add(3)).u = 1.0f32;
            (*q.add(1)).u = 1.0f32;
            (*q.add(1)).v = 0.0f32;
            (*q.add(0)).v = 0.0f32;
            (*q.add(3)).v = 1.0f32;
            (*q.add(2)).v = 1.0f32;

            let bg = g_AnmBackgroundQuadVertices.as_mut_ptr();
            for i in 0..4 {
                (*bg.add(i)).x = (*q.add(i)).x;
                (*bg.add(i)).y = (*q.add(i)).y;
                (*bg.add(i)).z = (*q.add(i)).z;
                (*bg.add(i)).u = (*q.add(i)).u;
                (*bg.add(i)).v = (*q.add(i)).v;
            }

            let bytes = core::mem::size_of::<[AnmUntexturedVertexView; 4]>() as u32;
            let device = g_Direct3DDevice;
            if !device.is_null() {
                (*device).CreateVertexBuffer(
                    bytes,
                    0,
                    D3D9_VIEW_FVF_XYZ | D3D9_VIEW_FVF_TEX1,
                    D3D9_VIEW_POOL_MANAGED,
                    &mut self.quadVertexBuffer,
                    null_mut(),
                );
                let vb = self.quadVertexBuffer;
                if !vb.is_null() {
                    let mut locked: *mut c_void = null_mut();
                    (*vb).Lock(0, 0, &mut locked, 0);
                    if !locked.is_null() {
                        ptr::copy_nonoverlapping(
                            self.untexturedVertices.as_ptr() as *const u8,
                            locked as *mut u8,
                            bytes as usize,
                        );
                    }
                    (*vb).Unlock();
                }
                (*device).SetStreamSource(
                    0,
                    self.quadVertexBuffer as *mut c_void,
                    0,
                    core::mem::size_of::<AnmUntexturedVertexView>() as u32,
                );
            }
        }
    }

    // AnmManager.cpp: AnmRenderManagerView::DrawLayer (target 0x00448980)
    // Walks one transient layer. Removal-marked VMs are not drawn; each
    // surviving VM may update its generated draw payload first.
    pub fn DrawLayer(&mut self, layer: i32) -> i32 {
        unsafe {
            let mut vm = self.drawLayerSentinels[layer as usize].nextInDrawLayer;
            while !vm.is_null() {
                if ((*vm).flags35C & 0x0400_0000u32) == 0 {
                    if let Some(drawCallback) = (*vm).drawCallback {
                        drawCallback(vm);
                    }
                    self.Draw(vm);
                }
                vm = (*vm).nextInDrawLayer;
            }
        }
        1
    }

    // AnmManager.cpp: AnmRenderManagerView::SetRenderStateForVm3D (0x004423E0)
    pub fn SetRenderStateForVm3D(&mut self, vm: *mut AnmVmView) {
        if vm.is_null() {
            return;
        }
        unsafe {
            if self.currentBlendMode as u32 != (*vm).blendMode() {
                self.FlushVertexBuffer();
                self.currentBlendMode = (*vm).blendMode() as u8;
                match self.currentBlendMode {
                    0 => anm_set_render_state(
                        D3D9_VIEW_RS_DESTBLEND,
                        D3D9_VIEW_BLEND_INVSRCALPHA,
                    ),
                    1 => anm_set_render_state(
                        D3D9_VIEW_RS_DESTBLEND,
                        D3D9_VIEW_BLEND_ONE,
                    ),
                    2 => anm_set_render_state(
                        D3D9_VIEW_RS_DESTBLEND,
                        D3D9_VIEW_BLEND_ONE,
                    ),
                    _ => {}
                }
            }

            let mut color = if (*vm).useSecondaryColor() != 0 {
                (*vm).secondaryColor
            } else {
                (*vm).primaryColor
            };
            if self.useMixColor != 0 {
                let mix = self.mixColor;
                let red = color.red();
                let green = color.green();
                let blue = color.blue();
                let alpha = color.alpha();
                color.set_red(MixAnmColor(red, mix.red()));
                color.set_green(MixAnmColor(green, mix.green()));
                color.set_blue(MixAnmColor(blue, mix.blue()));
                color.set_alpha(MixAnmColor(alpha, mix.alpha()));
            }

            if self.currentTextureFactor != color.raw() {
                self.FlushVertexBuffer();
                self.currentTextureFactor = color.raw();
                anm_set_render_state(D3D9_VIEW_RS_TEXTUREFACTOR, self.currentTextureFactor);
            }

            if self.currentTextureFilter as u32 != (*vm).usePointTextureFilter() {
                self.FlushVertexBuffer();
                self.currentTextureFilter = (*vm).usePointTextureFilter() as u8;

                if self.currentTextureFilter == 0 {
                    anm_set_sampler_state(
                        0,
                        D3D9_VIEW_SAMP_MAGFILTER,
                        D3D9_VIEW_TEXF_LINEAR,
                    );
                    anm_set_sampler_state(
                        0,
                        D3D9_VIEW_SAMP_MINFILTER,
                        D3D9_VIEW_TEXF_LINEAR,
                    );
                } else {
                    anm_set_sampler_state(
                        0,
                        D3D9_VIEW_SAMP_MAGFILTER,
                        D3D9_VIEW_TEXF_POINT,
                    );
                    anm_set_sampler_state(
                        0,
                        D3D9_VIEW_SAMP_MINFILTER,
                        D3D9_VIEW_TEXF_POINT,
                    );
                }
            }

            self.renderStateChangesThisFrame = self.renderStateChangesThisFrame.wrapping_add(1);
        }
    }

    // AnmManager.cpp: AnmRenderManagerView::SetRenderStateForVm (0x004425A0)
    pub fn SetRenderStateForVm(&mut self, vm: *mut AnmVmView) {
        if vm.is_null() {
            return;
        }
        unsafe {
            if self.currentBlendMode as u32 != (*vm).blendMode() {
                self.FlushVertexBuffer();
                self.currentBlendMode = (*vm).blendMode() as u8;
                match self.currentBlendMode {
                    0 => anm_set_render_state(
                        D3D9_VIEW_RS_DESTBLEND,
                        D3D9_VIEW_BLEND_INVSRCALPHA,
                    ),
                    1 => anm_set_render_state(
                        D3D9_VIEW_RS_DESTBLEND,
                        D3D9_VIEW_BLEND_ONE,
                    ),
                    _ => {}
                }
            }

            if self.currentTextureFilter as u32 != (*vm).usePointTextureFilter() {
                self.FlushVertexBuffer();
                self.currentTextureFilter = (*vm).usePointTextureFilter() as u8;

                if self.currentTextureFilter == 0 {
                    anm_set_sampler_state(
                        0,
                        D3D9_VIEW_SAMP_MAGFILTER,
                        D3D9_VIEW_TEXF_LINEAR,
                    );
                    anm_set_sampler_state(
                        0,
                        D3D9_VIEW_SAMP_MINFILTER,
                        D3D9_VIEW_TEXF_LINEAR,
                    );
                } else {
                    anm_set_sampler_state(
                        0,
                        D3D9_VIEW_SAMP_MAGFILTER,
                        D3D9_VIEW_TEXF_POINT,
                    );
                    anm_set_sampler_state(
                        0,
                        D3D9_VIEW_SAMP_MINFILTER,
                        D3D9_VIEW_TEXF_POINT,
                    );
                }
            }

            self.renderStateChangesThisFrame = self.renderStateChangesThisFrame.wrapping_add(1);
        }
    }

    // AnmManager.cpp: AnmRenderManagerView::DrawInner (target 0x00442670)
    pub fn DrawInner(&mut self, vm: *mut AnmVmView, flags: i32) -> i32 {
        if vm.is_null() {
            return 0;
        }
        unsafe {
            let q = g_AnmQuadVertices.as_mut_ptr();
            let shakeX = self.screenShakeX;
            let shakeY = self.screenShakeY;
            for i in 0..4 {
                (*q.add(i)).x += shakeX;
                (*q.add(i)).y += shakeY;
            }

            if (flags & 1) != 0 {
                // Non-x86 branch of the original inline block (the x87 asm
                // path is target-specific FRNDINT/fsub, equivalent to
                // floor(x + 0.5) - 0.5 for the values used here).
                let maxX = ((*q.add(0)).x + 0.5f32).floor() - g_AnmHalfPixel;
                let minX = ((*q.add(1)).x + 0.5f32).floor() - g_AnmHalfPixel;
                let maxY = ((*q.add(0)).y + 0.5f32).floor() - g_AnmHalfPixel;
                let minY = ((*q.add(2)).y + 0.5f32).floor() - g_AnmHalfPixel;
                (*q.add(2)).y = minY;
                (*q.add(3)).y = minY;
                (*q.add(0)).y = maxY;
                (*q.add(1)).y = maxY;
                (*q.add(1)).x = minX;
                (*q.add(3)).x = minX;
                (*q.add(0)).x = maxX;
                (*q.add(2)).x = maxX;
            }

            let sprite = (*vm).loadedSprite;
            if sprite.is_null() {
                return 0;
            }
            let uStart = (*sprite).uStart + (*vm).uvScrollX;
            let uEnd = (*sprite).uEnd + (*vm).uvScrollX;
            let vStart = (*sprite).vStart + (*vm).uvScrollY;
            let vEnd = (*sprite).vEnd + (*vm).uvScrollY;
            (*q.add(0)).uv.x = uStart;
            (*q.add(2)).uv.x = uStart;
            (*q.add(1)).uv.x = uEnd;
            (*q.add(3)).uv.x = uEnd;
            (*q.add(0)).uv.y = vStart;
            (*q.add(1)).uv.y = vStart;
            (*q.add(2)).uv.y = vEnd;
            (*q.add(3)).uv.y = vEnd;

            let mut maxX = if (*q.add(0)).x > (*q.add(1)).x {
                (*q.add(0)).x
            } else {
                (*q.add(1)).x
            };
            let v2x = (*q.add(2)).x;
            if v2x > maxX {
                maxX = v2x;
            }
            let v3x = (*q.add(3)).x;
            if v3x > maxX {
                maxX = v3x;
            }

            let mut maxY = if (*q.add(0)).y > (*q.add(1)).y {
                (*q.add(0)).y
            } else {
                (*q.add(1)).y
            };
            let v2y = (*q.add(2)).y;
            if v2y > maxY {
                maxY = v2y;
            }
            let v3y = (*q.add(3)).y;
            if v3y > maxY {
                maxY = v3y;
            }

            let mut minX = if (*q.add(0)).x < (*q.add(1)).x {
                (*q.add(0)).x
            } else {
                (*q.add(1)).x
            };
            if v2x < minX {
                minX = v2x;
            }
            if v3x < minX {
                minX = v3x;
            }

            let mut minY = if (*q.add(0)).y < (*q.add(1)).y {
                (*q.add(0)).y
            } else {
                (*q.add(1)).y
            };
            if v2y < minY {
                minY = v2y;
            }
            if v3y < minY {
                minY = v3y;
            }

            let viewportOwner = g_AnmViewportOwner;
            if !viewportOwner.is_null() {
                let vp = (*viewportOwner).viewport;
                if maxX < vp.x as f32
                    || maxY < vp.y as f32
                    || minX > vp.x.wrapping_add(vp.width) as f32
                    || minY > vp.y.wrapping_add(vp.height) as f32
                {
                    return 0;
                }
            }

            let texture = (*sprite).texture as *mut c_void;
            if self.currentTexture != texture {
                self.currentTexture = texture;
                self.FlushVertexBuffer();
                anm_set_texture(0, self.currentTexture);
            }

            if self.currentVertexShader != 1 {
                self.FlushVertexBuffer();
                self.currentVertexShader = 1;
            }

            if (flags & 2) == 0 {
                let mut color = if (*vm).useSecondaryColor() != 0 {
                    (*vm).secondaryColor
                } else {
                    (*vm).primaryColor
                };
                if self.useMixColor != 0 {
                    let mix = self.mixColor;
                    let red = color.red();
                    let green = color.green();
                    let blue = color.blue();
                    let alpha = color.alpha();
                    color.set_red(MixAnmColor(red, mix.red()));
                    color.set_green(MixAnmColor(green, mix.green()));
                    color.set_blue(MixAnmColor(blue, mix.blue()));
                    color.set_alpha(MixAnmColor(alpha, mix.alpha()));
                }
                for i in 0..4 {
                    (*q.add(i)).set_color(color.raw());
                }
            }

            self.SetRenderStateForVm(vm);
            self.AddSpriteToDrawBuffer(q);
            0
        }
    }

    // AnmManager.cpp: AnmRenderManagerView::ClearVertexBuffer (0x00442F30)
    pub fn ClearVertexBuffer(&mut self) {
        self.spritesToDraw = 0;
        let base = self.vertexBuffer.as_mut_ptr();
        self.vertexBufferStart = base;
        self.vertexBufferEnd = base;
    }

    // AnmManager.cpp: AnmRenderManagerView::FlushVertexBuffer (0x00442F50)
    pub fn FlushVertexBuffer(&mut self) {
        if self.spritesToDraw == 0 {
            return;
        }
        anm_set_tss(0, D3D9_VIEW_TSS_ALPHAARG2, D3D9_VIEW_TA_DIFFUSE);
        anm_set_tss(0, D3D9_VIEW_TSS_COLORARG2, D3D9_VIEW_TA_DIFFUSE);
        anm_set_fvf(D3D9_VIEW_FVF_XYZRHW | D3D9_VIEW_FVF_DIFFUSE | D3D9_VIEW_FVF_TEX1);
        anm_draw_primitive_up(
            D3D9_VIEW_PT_TRIANGLELIST,
            self.spritesToDraw.wrapping_mul(2),
            self.vertexBufferStart as *const c_void,
            core::mem::size_of::<AnmRenderVertexView>() as u32,
        );
        self.vertexBufferStart = self.vertexBufferEnd;
        self.spritesToDraw = 0;
        self.flushesThisFrame = self.flushesThisFrame.wrapping_add(1);
    }

    // AnmManager.cpp: AnmRenderManagerView::AddSpriteToDrawBuffer (0x00442FE0)
    pub fn AddSpriteToDrawBuffer(&mut self, vertices: *mut AnmRenderVertexView) -> i32 {
        if vertices.is_null() {
            return 0;
        }
        unsafe {
            let end = self.vertexBufferEnd;
            if end.is_null() {
                return 0;
            }
            *end.add(0) = *vertices.add(0);
            *end.add(1) = *vertices.add(1);
            *end.add(2) = *vertices.add(2);
            *end.add(3) = *vertices.add(1);
            *end.add(4) = *vertices.add(2);
            *end.add(5) = *vertices.add(3);
            self.vertexBufferEnd = end.add(6);
            self.spritesToDraw = self.spritesToDraw.wrapping_add(1);
        }
        0
    }

    // AnmManager.cpp: AnmRenderManagerView::DrawNoRotation (target 0x00443080)
    pub fn DrawNoRotation(&mut self, vm: *mut AnmVmView) -> i32 {
        if vm.is_null() {
            return -1;
        }
        unsafe {
            let q = g_AnmQuadVertices.as_mut_ptr();
            let spriteWidth = (*vm).spriteWidth * (*vm).scaleX;
            let spriteHeight = (*vm).spriteHeight * (*vm).scaleY;
            let spriteHalfHeight = spriteHeight * 0.5f32;

            match (*vm).renderStateA() {
                1 => {
                    (*q.add(0)).x = (*vm).position.x
                        + (*vm).positionOffset.x
                        + (*vm).alternatePosition.x;
                    (*q.add(2)).x = (*q.add(0)).x;
                    (*q.add(1)).x = (*vm).position.x
                        + (*vm).positionOffset.x
                        + (*vm).alternatePosition.x
                        + spriteWidth;
                    (*q.add(3)).x = (*q.add(1)).x;
                }
                0 => {
                    let x = ((*vm).position.x
                        + (*vm).positionOffset.x
                        + (*vm).alternatePosition.x
                        - spriteWidth * 0.5f32)
                        .floor();
                    (*q.add(0)).x = x;
                    (*q.add(2)).x = x;
                    (*q.add(1)).x = x + spriteWidth;
                    (*q.add(3)).x = x + spriteWidth;
                }
                2 => {
                    (*q.add(0)).x = (*vm).position.x
                        + (*vm).positionOffset.x
                        + (*vm).alternatePosition.x
                        - spriteWidth;
                    (*q.add(2)).x = (*q.add(0)).x;
                    (*q.add(1)).x = (*vm).position.x
                        + (*vm).positionOffset.x
                        + (*vm).alternatePosition.x;
                    (*q.add(3)).x = (*q.add(1)).x;
                }
                _ => {}
            }

            match (*vm).renderStateB() {
                1 => {
                    (*q.add(0)).y = (*vm).position.y
                        + (*vm).positionOffset.y
                        + (*vm).alternatePosition.y;
                    (*q.add(1)).y = (*q.add(0)).y;
                    (*q.add(2)).y = (*vm).position.y
                        + (*vm).positionOffset.y
                        + (*vm).alternatePosition.y
                        + spriteHeight;
                    (*q.add(3)).y = (*q.add(2)).y;
                }
                0 => {
                    let y = ((*vm).position.y
                        + (*vm).positionOffset.y
                        + (*vm).alternatePosition.y
                        - spriteHalfHeight)
                        .floor();
                    (*q.add(0)).y = y;
                    (*q.add(1)).y = y;
                    (*q.add(2)).y = y + spriteHeight;
                    (*q.add(3)).y = y + spriteHeight;
                }
                2 => {
                    (*q.add(0)).y = (*vm).position.y
                        + (*vm).positionOffset.y
                        + (*vm).alternatePosition.y
                        - spriteHeight;
                    (*q.add(1)).y = (*q.add(0)).y;
                    (*q.add(2)).y = (*vm).position.y
                        + (*vm).positionOffset.y
                        + (*vm).alternatePosition.y;
                    (*q.add(3)).y = (*q.add(2)).y;
                }
                _ => {}
            }

            let z = (*vm).alternatePosition.z + (*vm).positionOffset.z + (*vm).position.z;
            (*q.add(0)).z = z;
            (*q.add(1)).z = z;
            (*q.add(2)).z = z;
            (*q.add(3)).z = z;
            self.DrawInner(vm, 1)
        }
    }

    // AnmManager.cpp: AnmRenderManagerView::DrawNoRotationNoRound (0x00443290)
    pub fn DrawNoRotationNoRound(&mut self, vm: *mut AnmVmView) -> i32 {
        if vm.is_null() {
            return -1;
        }
        unsafe {
            let q = g_AnmQuadVertices.as_mut_ptr();
            let spriteWidth = (*vm).spriteWidth * (*vm).scaleX;
            let spriteHeight = (*vm).spriteHeight * (*vm).scaleY;
            let spriteHalfHeight = spriteHeight * 0.5f32;

            match (*vm).renderStateA() {
                1 => {
                    (*q.add(0)).x = (*vm).position.x
                        + (*vm).positionOffset.x
                        + (*vm).alternatePosition.x;
                    (*q.add(2)).x = (*q.add(0)).x;
                    (*q.add(1)).x = (*vm).position.x
                        + (*vm).positionOffset.x
                        + (*vm).alternatePosition.x
                        + spriteWidth;
                    (*q.add(3)).x = (*q.add(1)).x;
                }
                0 => {
                    (*q.add(0)).x = (*vm).position.x
                        + (*vm).positionOffset.x
                        + (*vm).alternatePosition.x
                        - spriteWidth * 0.5f32;
                    (*q.add(2)).x = (*q.add(0)).x;
                    (*q.add(1)).x = (*q.add(0)).x + spriteWidth;
                    (*q.add(3)).x = (*q.add(1)).x;
                }
                2 => {
                    (*q.add(0)).x = (*vm).position.x
                        + (*vm).positionOffset.x
                        + (*vm).alternatePosition.x
                        - spriteWidth;
                    (*q.add(2)).x = (*q.add(0)).x;
                    (*q.add(1)).x = (*vm).position.x
                        + (*vm).positionOffset.x
                        + (*vm).alternatePosition.x;
                    (*q.add(3)).x = (*q.add(1)).x;
                }
                _ => {}
            }

            match (*vm).renderStateB() {
                1 => {
                    let mut y = (*vm).alternatePosition.y;
                    y += (*vm).position.y;
                    y += (*vm).positionOffset.y;
                    (*q.add(0)).y = y;
                    (*q.add(1)).y = y;
                    let mut y = (*vm).alternatePosition.y;
                    y += (*vm).position.y;
                    y += spriteHeight;
                    y += (*vm).positionOffset.y;
                    (*q.add(2)).y = y;
                    (*q.add(3)).y = y;
                }
                0 => {
                    let y = (*vm).position.y
                        + (*vm).positionOffset.y
                        + (*vm).alternatePosition.y
                        - spriteHalfHeight;
                    (*q.add(0)).y = y;
                    (*q.add(1)).y = y;
                    (*q.add(2)).y = y + spriteHeight;
                    (*q.add(3)).y = y + spriteHeight;
                }
                2 => {
                    let mut y = (*vm).alternatePosition.y;
                    y += (*vm).position.y;
                    y += (*vm).positionOffset.y;
                    y -= spriteHeight;
                    (*q.add(0)).y = y;
                    (*q.add(1)).y = y;
                    let mut y = (*vm).alternatePosition.y;
                    y += (*vm).position.y;
                    y += (*vm).positionOffset.y;
                    (*q.add(2)).y = y;
                    (*q.add(3)).y = y;
                }
                _ => {}
            }

            // TH10's no-round path intentionally reads alternatePosition.y
            // here; the rounded sibling above reads alternatePosition.z.
            let z = (*vm).alternatePosition.y + (*vm).positionOffset.z + (*vm).position.z;
            (*q.add(0)).z = z;
            (*q.add(1)).z = z;
            (*q.add(2)).z = z;
            (*q.add(3)).z = z;
            self.DrawInner(vm, 0)
        }
    }

    // AnmManager.cpp: AnmRenderManagerView::Draw2D (target 0x004436C0)
    pub fn Draw2D(&mut self, vm: *mut AnmVmView) -> i32 {
        if vm.is_null() {
            return -1;
        }
        unsafe {
            if (*vm).rotation.z == 0.0f32 {
                return self.DrawNoRotationNoRound(vm);
            }

            let rotation = (*vm).rotation.z;
            let cosine = (rotation as f64).cos() as f32;
            let sine = (rotation as f64).sin() as f32;

            let xOffset = (*vm).alternatePosition.x
                + (*vm).positionOffset.x
                + (*vm).position.x;
            let yOffset = (*vm).alternatePosition.y
                + (*vm).positionOffset.y
                + (*vm).position.y;
            let spriteWidth = (*vm).spriteWidth * (*vm).scaleX;
            let spriteHeight = (*vm).spriteHeight * (*vm).scaleY;

            let mut vertexX = [0.0f32; 4];
            let mut vertexY = [0.0f32; 4];
            match (*vm).renderStateA() {
                1 => {
                    vertexX[0] = 0.0f32;
                    vertexX[2] = 0.0f32;
                    vertexX[1] = spriteWidth;
                    vertexX[3] = spriteWidth;
                }
                0 => {
                    vertexX[0] = -spriteWidth * 0.5f32;
                    vertexX[2] = -spriteWidth * 0.5f32;
                    vertexX[1] = spriteWidth * 0.5f32;
                    vertexX[3] = spriteWidth * 0.5f32;
                }
                2 => {
                    vertexX[0] = -spriteWidth;
                    vertexX[2] = -spriteWidth;
                    vertexX[1] = 0.0f32;
                    vertexX[3] = 0.0f32;
                }
                _ => {}
            }
            match (*vm).renderStateB() {
                1 => {
                    vertexY[0] = 0.0f32;
                    vertexY[1] = 0.0f32;
                    vertexY[2] = spriteHeight;
                    vertexY[3] = spriteHeight;
                }
                0 => {
                    vertexY[0] = -spriteHeight * 0.5f32;
                    vertexY[1] = -spriteHeight * 0.5f32;
                    vertexY[2] = spriteHeight * 0.5f32;
                    vertexY[3] = spriteHeight * 0.5f32;
                }
                2 => {
                    vertexY[0] = -spriteHeight;
                    vertexY[1] = -spriteHeight;
                    vertexY[2] = 0.0f32;
                    vertexY[3] = 0.0f32;
                }
                _ => {}
            }

            let q = g_AnmQuadVertices.as_mut_ptr();
            for i in 0..4 {
                TranslateRotation(
                    &mut *q.add(i),
                    vertexX[i],
                    vertexY[i],
                    sine,
                    cosine,
                    xOffset,
                    yOffset,
                );
            }

            let z = (*vm).alternatePosition.z + (*vm).positionOffset.z + (*vm).position.z;
            (*q.add(0)).z = z;
            (*q.add(1)).z = z;
            (*q.add(2)).z = z;
            (*q.add(3)).z = z;
            self.DrawInner(vm, 0)
        }
    }

    // AnmManager.cpp: AnmRenderManagerView::Draw2DRotatedOrAxisAligned
    // (target 0x00443910). Instruction-identical to Draw2D in the original.
    pub fn Draw2DRotatedOrAxisAligned(&mut self, vm: *mut AnmVmView) -> i32 {
        if vm.is_null() {
            return -1;
        }
        unsafe {
            if (*vm).rotation.z == 0.0f32 {
                return self.DrawNoRotationNoRound(vm);
            }

            let rotation = (*vm).rotation.z;
            let cosine = (rotation as f64).cos() as f32;
            let sine = (rotation as f64).sin() as f32;

            let xOffset = (*vm).alternatePosition.x
                + (*vm).positionOffset.x
                + (*vm).position.x;
            let yOffset = (*vm).alternatePosition.y
                + (*vm).positionOffset.y
                + (*vm).position.y;
            let spriteWidth = (*vm).spriteWidth * (*vm).scaleX;
            let spriteHeight = (*vm).spriteHeight * (*vm).scaleY;

            let mut vertexX = [0.0f32; 4];
            let mut vertexY = [0.0f32; 4];
            match (*vm).renderStateA() {
                1 => {
                    vertexX[0] = 0.0f32;
                    vertexX[2] = 0.0f32;
                    vertexX[1] = spriteWidth;
                    vertexX[3] = spriteWidth;
                }
                0 => {
                    vertexX[0] = -spriteWidth * 0.5f32;
                    vertexX[2] = -spriteWidth * 0.5f32;
                    vertexX[1] = spriteWidth * 0.5f32;
                    vertexX[3] = spriteWidth * 0.5f32;
                }
                2 => {
                    vertexX[0] = -spriteWidth;
                    vertexX[2] = -spriteWidth;
                    vertexX[1] = 0.0f32;
                    vertexX[3] = 0.0f32;
                }
                _ => {}
            }
            match (*vm).renderStateB() {
                1 => {
                    vertexY[0] = 0.0f32;
                    vertexY[1] = 0.0f32;
                    vertexY[2] = spriteHeight;
                    vertexY[3] = spriteHeight;
                }
                0 => {
                    vertexY[0] = -spriteHeight * 0.5f32;
                    vertexY[1] = -spriteHeight * 0.5f32;
                    vertexY[2] = spriteHeight * 0.5f32;
                    vertexY[3] = spriteHeight * 0.5f32;
                }
                2 => {
                    vertexY[0] = -spriteHeight;
                    vertexY[1] = -spriteHeight;
                    vertexY[2] = 0.0f32;
                    vertexY[3] = 0.0f32;
                }
                _ => {}
            }

            let q = g_AnmQuadVertices.as_mut_ptr();
            for i in 0..4 {
                TranslateRotation(
                    &mut *q.add(i),
                    vertexX[i],
                    vertexY[i],
                    sine,
                    cosine,
                    xOffset,
                    yOffset,
                );
            }

            let z = (*vm).alternatePosition.z + (*vm).positionOffset.z + (*vm).position.z;
            (*q.add(0)).z = z;
            (*q.add(1)).z = z;
            (*q.add(2)).z = z;
            (*q.add(3)).z = z;
            self.DrawInner(vm, 0)
        }
    }

    // AnmManager.cpp: AnmRenderManagerView::ProjectCameraFacingQuad
    // (target 0x00443B60)
    pub fn ProjectCameraFacingQuad(&mut self, vm: *mut AnmVmView) -> i32 {
        if vm.is_null() {
            return -1;
        }
        unsafe {
            let viewportOwner = g_AnmViewportOwner;
            if viewportOwner.is_null() {
                return -1;
            }

            let rotation = (*vm).rotation.z;
            let mut cosine = (rotation as f64).cos() as f32;
            let mut sine = (rotation as f64).sin() as f32;

            let projectedReference = AnmFloat3View::new();
            let mut worldMatrix = AnmMatrixView::new();
            worldMatrix.SetIdentity();
            worldMatrix.values[12] = (*vm).alternatePosition.x
                + (*vm).positionOffset.x
                + (*vm).position.x;
            worldMatrix.values[13] = (*vm).alternatePosition.y
                + (*vm).positionOffset.y
                + (*vm).position.y;
            worldMatrix.values[14] = (*vm).alternatePosition.z
                + (*vm).positionOffset.z
                + (*vm).position.z;

            let vp = (*viewportOwner).viewport;
            let proj = (*viewportOwner).projectionMatrix;
            let view = (*viewportOwner).viewMatrix;
            let projectedPosition =
                d3dx_vec3_project(&projectedReference, &vp, &proj, &view, &worldMatrix);
            if projectedPosition.z < 0.0f32 || projectedPosition.z > 1.0f32 {
                return -1;
            }

            let cameraRight = (*viewportOwner).cameraRight;
            let origin = d3dx_vec3_project(&cameraRight, &vp, &proj, &view, &worldMatrix);

            let delta = origin - projectedPosition;
            let mut xOffset = AnmFloat3Length(&delta) * 0.5f32;
            let spriteWidth = (*vm).spriteWidth * (*vm).scaleX * xOffset;
            let spriteHeight = (*vm).spriteHeight * (*vm).scaleY * xOffset;
            xOffset = projectedPosition.x;
            let yOffset = projectedPosition.y;
            let q = g_AnmQuadVertices.as_mut_ptr();
            (*q.add(0)).z = projectedPosition.z;
            (*q.add(1)).z = projectedPosition.z;
            (*q.add(2)).z = projectedPosition.z;
            (*q.add(3)).z = projectedPosition.z;

            cosine = (rotation as f64).cos() as f32;
            sine = (rotation as f64).sin() as f32;

            let mut vertexX = [0.0f32; 4];
            let mut vertexY = [0.0f32; 4];
            match (*vm).renderStateA() {
                1 => {
                    vertexX[0] = 0.0f32;
                    vertexX[2] = 0.0f32;
                    vertexX[1] = spriteWidth;
                    vertexX[3] = spriteWidth;
                }
                0 => {
                    vertexX[0] = -spriteWidth * 0.5f32;
                    vertexX[2] = -spriteWidth * 0.5f32;
                    vertexX[1] = spriteWidth * 0.5f32;
                    vertexX[3] = spriteWidth * 0.5f32;
                }
                2 => {
                    vertexX[0] = -spriteWidth;
                    vertexX[2] = -spriteWidth;
                    vertexX[1] = 0.0f32;
                    vertexX[3] = 0.0f32;
                }
                _ => {}
            }
            match (*vm).renderStateB() {
                1 => {
                    vertexY[0] = 0.0f32;
                    vertexY[1] = 0.0f32;
                    vertexY[2] = spriteHeight;
                    vertexY[3] = spriteHeight;
                }
                0 => {
                    vertexY[0] = -spriteHeight * 0.5f32;
                    vertexY[1] = -spriteHeight * 0.5f32;
                    vertexY[2] = spriteHeight * 0.5f32;
                    vertexY[3] = spriteHeight * 0.5f32;
                }
                2 => {
                    vertexY[0] = -spriteHeight;
                    vertexY[1] = -spriteHeight;
                    vertexY[2] = 0.0f32;
                    vertexY[3] = 0.0f32;
                }
                _ => {}
            }

            for i in 0..4 {
                TranslateRotation(
                    &mut *q.add(i),
                    vertexX[i],
                    vertexY[i],
                    sine,
                    cosine,
                    xOffset,
                    yOffset,
                );
            }
            0
        }
    }

    // AnmManager.cpp: AnmRenderManagerView::DrawCameraFacingQuad (0x00443F80)
    pub fn DrawCameraFacingQuad(&mut self, vm: *mut AnmVmView) -> i32 {
        if self.ProjectCameraFacingQuad(vm) != 0 {
            return -1;
        }
        self.DrawInner(vm, 0)
    }

    // AnmManager.cpp: AnmRenderManagerView::DrawMode6 (target 0x00443FB0)
    pub fn DrawMode6(&mut self, vm: *mut AnmVmView) -> i32 {
        if vm.is_null() {
            return -1;
        }
        if self.ProjectCameraFacingQuad(vm) != 0 {
            return -1;
        }
        unsafe {
            let distanceRange = g_AnmPhotoBlend.nearDistance - g_AnmPhotoBlend.farDistance;
            let mut color = if (*vm).useSecondaryColor() != 0 {
                (*vm).secondaryColor
            } else {
                (*vm).primaryColor
            };
            let cameraDelta = (*vm).position + (*vm).positionOffset
                + (*vm).alternatePosition
                - g_AnmBackgroundCameraPosition;
            let mut distance = AnmFloat3Length(&cameraDelta);

            if self.useMixColor != 0 {
                let mix = self.mixColor;
                let red = color.red();
                let green = color.green();
                let blue = color.blue();
                let alpha = color.alpha();
                color.set_red(MixAnmColor(red, mix.red()));
                color.set_green(MixAnmColor(green, mix.green()));
                color.set_blue(MixAnmColor(blue, mix.blue()));
                color.set_alpha(MixAnmColor(alpha, mix.alpha()));
            }

            let q = g_AnmQuadVertices.as_mut_ptr();
            if g_AnmPhotoBlend.nearDistance < distance {
                distance = (g_AnmPhotoBlend.nearDistance - distance) / distanceRange;
                if distance >= 1.0f32 {
                    return -1;
                }

                let blue = color.blue();
                let sub = ((blue as i32 - g_AnmPhotoBlend.blue as i32) as f32 * distance) as u8;
                (*q.add(0)).diffuse.set_blue(blue.wrapping_sub(sub));
                let green = color.green();
                let sub = ((green as i32 - g_AnmPhotoBlend.green as i32) as f32 * distance) as u8;
                (*q.add(0)).diffuse.set_green(green.wrapping_sub(sub));
                let red = color.red();
                let sub = ((red as i32 - g_AnmPhotoBlend.red as i32) as f32 * distance) as u8;
                (*q.add(0)).diffuse.set_red(red.wrapping_sub(sub));
                let alpha = (color.alpha() as f32 * (1.0f32 - distance)) as u8;
                (*q.add(0)).diffuse.set_alpha(alpha);
            } else {
                (*q.add(0)).set_color(color.raw());
            }

            (*q.add(1)).set_color((*q.add(0)).diffuse.raw());
            (*q.add(2)).set_color((*q.add(0)).diffuse.raw());
            (*q.add(3)).set_color((*q.add(0)).diffuse.raw());
            self.DrawInner(vm, 2)
        }
    }

    // AnmManager.cpp: AnmRenderManagerView::Project3DQuad (target 0x00444240)
    pub fn Project3DQuad(&mut self, vm: *mut AnmVmView) -> i32 {
        if vm.is_null() {
            return -1;
        }
        unsafe {
            let vmref = &mut *vm;
            if vmref.useStaticMatrix() == 0
                && (vmref.updateScale() != 0 || vmref.updateRotation() != 0)
            {
                vmref.matrix27C = vmref.matrix23C;
                vmref.matrix27C.values[0] *= vmref.scaleX;
                vmref.matrix27C.values[5] *= vmref.scaleY;
                vmref.set_updateScale(0);

                if vmref.rotation.x != 0.0 {
                    let rotationMatrix = d3dx_matrix_rotation_x(vmref.rotation.x);
                    let current = vmref.matrix27C;
                    vmref.matrix27C = d3dx_matrix_multiply(&current, &rotationMatrix);
                }
                if vmref.rotation.y != 0.0 {
                    let rotationMatrix = d3dx_matrix_rotation_y(vmref.rotation.y);
                    let current = vmref.matrix27C;
                    vmref.matrix27C = d3dx_matrix_multiply(&current, &rotationMatrix);
                }
                if vmref.rotation.z != 0.0 {
                    let rotationMatrix = d3dx_matrix_rotation_z(vmref.rotation.z);
                    let current = vmref.matrix27C;
                    vmref.matrix27C = d3dx_matrix_multiply(&current, &rotationMatrix);
                }
                vmref.set_updateRotation(0);
            }

            let mut worldMatrix = vmref.matrix27C;
            worldMatrix.values[12] += vmref.alternatePosition.x
                + vmref.positionOffset.x
                + vmref.position.x;
            worldMatrix.values[13] += vmref.alternatePosition.y
                + vmref.positionOffset.y
                + vmref.position.y;
            worldMatrix.values[14] = vmref.alternatePosition.z
                + vmref.positionOffset.z
                + vmref.position.z;

            let mut vertices = [AnmFloat3View::new(); 4];
            match vmref.renderStateA() {
                1 => {
                    vertices[0].x = 0.0f32;
                    vertices[2].x = 0.0f32;
                    vertices[1].x = 256.0f32;
                    vertices[3].x = 256.0f32;
                }
                0 => {
                    vertices[0].x = -128.0f32;
                    vertices[2].x = -128.0f32;
                    vertices[1].x = 128.0f32;
                    vertices[3].x = 128.0f32;
                }
                2 => {
                    vertices[0].x = -256.0f32;
                    vertices[2].x = -256.0f32;
                    vertices[1].x = 0.0f32;
                    vertices[3].x = 0.0f32;
                }
                _ => {}
            }
            match vmref.renderStateB() {
                1 => {
                    vertices[0].y = 0.0f32;
                    vertices[1].y = 0.0f32;
                    vertices[2].y = 256.0f32;
                    vertices[3].y = 256.0f32;
                }
                0 => {
                    vertices[0].y = -128.0f32;
                    vertices[1].y = -128.0f32;
                    vertices[2].y = 128.0f32;
                    vertices[3].y = 128.0f32;
                }
                2 => {
                    vertices[0].y = -256.0f32;
                    vertices[1].y = -256.0f32;
                    vertices[2].y = 0.0f32;
                    vertices[3].y = 0.0f32;
                }
                _ => {}
            }
            for i in 0..4 {
                vertices[i].z = 0.0f32;
            }

            if !g_AnmViewportOwner.is_null() {
                let vp = (*g_AnmViewportOwner).viewport;
                let proj = (*g_AnmViewportOwner).projectionMatrix;
                let view = (*g_AnmViewportOwner).viewMatrix;
                let q = g_AnmQuadVertices.as_mut_ptr();
                for i in 0..4 {
                    let projected = d3dx_vec3_project(&vertices[i], &vp, &proj, &view, &worldMatrix);
                    (*q.add(i)).x = projected.x;
                    (*q.add(i)).y = projected.y;
                    (*q.add(i)).z = projected.z;
                }
            }

            self.cachedWorldMatrix = worldMatrix;
            0
        }
    }

    // AnmManager.cpp: AnmRenderManagerView::DrawProjected3DQuad (0x00444580)
    pub fn DrawProjected3DQuad(&mut self, vm: *mut AnmVmView) -> i32 {
        self.Project3DQuad(vm);
        let result = self.DrawInner(vm, 0);
        unsafe {
            let q = g_AnmQuadVertices.as_mut_ptr();
            (*q.add(0)).rhw = 1.0f32;
            (*q.add(1)).rhw = 1.0f32;
            (*q.add(2)).rhw = 1.0f32;
            (*q.add(3)).rhw = 1.0f32;
        }
        result
    }

    // AnmManager.cpp: AnmRenderManagerView::DrawMode7 (target 0x004445C0)
    pub fn DrawMode7(&mut self, vm: *mut AnmVmView) -> i32 {
        if vm.is_null() {
            return -1;
        }
        self.Project3DQuad(vm);
        unsafe {
            let mut transformedVertices = [AnmFloat4View::new(); 4];
            let distanceRange = g_AnmPhotoBlend.nearDistance - g_AnmPhotoBlend.farDistance;
            let color = if (*vm).useSecondaryColor() != 0 {
                (*vm).secondaryColor
            } else {
                (*vm).primaryColor
            };
            let q = g_AnmQuadVertices.as_mut_ptr();
            let mut i = 0usize;
            while i < 4 {
                let v = self.untexturedVertices[i];
                let v4 = AnmFloat4View::from_xyzw(v.x, v.y, v.z, v.u);
                let transformed = d3dx_vec4_transform(&v4, &self.cachedWorldMatrix);
                transformedVertices[i] = transformed;
                let cameraDelta = AnmFloat3View::from_xyz(
                    transformed.x - g_AnmBackgroundCameraPosition.x,
                    transformed.y - g_AnmBackgroundCameraPosition.y,
                    transformed.z - g_AnmBackgroundCameraPosition.z,
                );
                let mut distance = AnmFloat3Length(&cameraDelta);
                if g_AnmPhotoBlend.nearDistance < distance {
                    distance = (g_AnmPhotoBlend.nearDistance - distance) / distanceRange;
                    if distance >= 1.0f32 {
                        (*q.add(i)).set_color(g_AnmPhotoBlend.farColor.raw());
                        (*q.add(i)).diffuse.set_alpha(color.alpha());
                    } else {
                        let blue = color.blue();
                        let sub = ((blue as f32) - g_AnmPhotoBlend.blue) * distance;
                        (*q.add(i)).diffuse.set_blue(blue.wrapping_sub(sub as u8));

                        let green = color.green();
                        let sub = ((green as f32) - g_AnmPhotoBlend.green) * distance;
                        (*q.add(i)).diffuse.set_green(green.wrapping_sub(sub as u8));

                        let redAlpha: u16 =
                            (color.red() as u16) | ((color.alpha() as u16) << 8);
                        let red = color.red();
                        let sub = ((red as f32) - g_AnmPhotoBlend.red) * distance;
                        (*q.add(i))
                            .diffuse
                            .set_red((redAlpha as u8).wrapping_sub(sub as u8));
                        (*q.add(i)).diffuse.set_alpha((redAlpha >> 8) as u8);
                    }
                } else {
                    (*q.add(i)).set_color(color.raw());
                }
                i += 1;
            }
            let result = self.DrawInner(vm, 2);
            for j in 0..4 {
                (*q.add(j)).rhw = 1.0f32;
            }
            result
        }
    }

    // AnmManager.cpp: AnmRenderManagerView::Draw3D (target 0x00444760)
    pub fn Draw3D(&mut self, vm: *mut AnmVmView) -> i32 {
        if vm.is_null() {
            return -1;
        }
        unsafe {
            if (*vm).visible() == 0 {
                return -1;
            }
            if (*vm).drawEnabled() == 0 {
                return -1;
            }
            if (*vm).primaryColor.alpha() == 0 {
                return -1;
            }

            if self.spritesToDraw != 0 {
                self.FlushVertexBuffer();
            }

            let vmref = &mut *vm;
            if vmref.useStaticMatrix() == 0
                && (vmref.updateScale() != 0 || vmref.updateRotation() != 0)
            {
                vmref.matrix27C = vmref.matrix23C;
                vmref.matrix27C.values[0] *= vmref.scaleX;
                vmref.matrix27C.values[5] *= vmref.scaleY;
                vmref.set_updateScale(0);

                if vmref.rotation.x != 0.0 {
                    let rotationMatrix = d3dx_matrix_rotation_x(vmref.rotation.x);
                    let current = vmref.matrix27C;
                    vmref.matrix27C = d3dx_matrix_multiply(&current, &rotationMatrix);
                }
                if vmref.rotation.y != 0.0 {
                    let rotationMatrix = d3dx_matrix_rotation_y(vmref.rotation.y);
                    let current = vmref.matrix27C;
                    vmref.matrix27C = d3dx_matrix_multiply(&current, &rotationMatrix);
                }
                if vmref.rotation.z != 0.0 {
                    let rotationMatrix = d3dx_matrix_rotation_z(vmref.rotation.z);
                    let current = vmref.matrix27C;
                    vmref.matrix27C = d3dx_matrix_multiply(&current, &rotationMatrix);
                }
                vmref.set_updateRotation(0);
            }

            let mut worldMatrix = vmref.matrix27C;
            match vmref.renderStateA() {
                1 => {
                    worldMatrix.values[12] = vmref.alternatePosition.x
                        + vmref.positionOffset.x
                        + vmref.position.x
                        - (vmref.spriteWidth * vmref.scaleX * 0.5f32).abs();
                }
                0 => {
                    worldMatrix.values[12] = vmref.alternatePosition.x
                        + vmref.positionOffset.x
                        + vmref.position.x;
                }
                2 => {
                    worldMatrix.values[12] = (vmref.spriteWidth * vmref.scaleX * 0.5f32).abs()
                        + vmref.alternatePosition.x
                        + vmref.positionOffset.x
                        + vmref.position.x;
                }
                _ => {}
            }

            match vmref.renderStateB() {
                1 => {
                    worldMatrix.values[13] = vmref.alternatePosition.y
                        + vmref.positionOffset.y
                        + vmref.position.y
                        - (vmref.spriteHeight * vmref.scaleY * 0.5f32).abs();
                }
                0 => {
                    worldMatrix.values[13] = vmref.alternatePosition.y
                        + vmref.positionOffset.y
                        + vmref.position.y;
                }
                2 => {
                    worldMatrix.values[13] = (vmref.spriteHeight * vmref.scaleY * 0.5f32).abs()
                        + vmref.alternatePosition.y
                        + vmref.positionOffset.y
                        + vmref.position.y;
                }
                _ => {}
            }

            worldMatrix.values[14] = vmref.position.z + vmref.positionOffset.z;
            self.SetRenderStateForVm3D(vm);
            worldMatrix.values[14] = vmref.alternatePosition.z
                + vmref.position.z
                + vmref.positionOffset.z;
            anm_set_transform(D3D9_VIEW_TS_WORLD, &worldMatrix as *const AnmMatrixView as *const c_void);

            let sprite = vmref.loadedSprite;
            if sprite.is_null() {
                return 0;
            }
            let texture = (*sprite).texture as *mut c_void;
            if self.currentTexture != texture {
                self.currentTexture = texture;
                anm_set_texture(0, self.currentTexture);
            }

            if self.currentSprite != sprite || vmref.uvScrollX != 0.0f32 || vmref.uvScrollX != 0.0f32
            {
                self.currentSprite = sprite;
                let mut textureMatrix = vmref.textureMatrix2BC;
                textureMatrix.values[8] = (*sprite).uStart + vmref.uvScrollX;
                textureMatrix.values[9] = (*sprite).vStart + vmref.uvScrollY;
                anm_set_transform(
                    D3D9_VIEW_TS_TEXTURE0,
                    &textureMatrix as *const AnmMatrixView as *const c_void,
                );
            }

            if self.currentVertexShader != 2 {
                anm_set_stream_source(
                    0,
                    self.quadVertexBuffer as *mut c_void,
                    0,
                    core::mem::size_of::<AnmUntexturedVertexView>() as u32,
                );
                anm_set_fvf(D3D9_VIEW_FVF_XYZ | D3D9_VIEW_FVF_TEX1);
                anm_set_tss(0, D3D9_VIEW_TSS_ALPHAARG2, D3D9_VIEW_TA_TFACTOR);
                anm_set_tss(0, D3D9_VIEW_TSS_COLORARG2, D3D9_VIEW_TA_TFACTOR);
                self.currentVertexShader = 2;
            }

            anm_draw_primitive(D3D9_VIEW_PT_TRIANGLESTRIP, 0, 2);
            0
        }
    }

    // AnmManager.cpp: AnmRenderManagerView::InitializeHorizontalTextureStrip
    // (target 0x00444B10). Alternating top and bottom rows across a horizontal
    // generated-vertex strip.
    pub fn InitializeHorizontalTextureStrip(
        &mut self,
        vm: *mut AnmVmView,
        vertices: *mut AnmRenderVertexView,
        vertexCount: i32,
    ) -> i32 {
        if vm.is_null() || vertices.is_null() || vertexCount < 3 {
            return -1;
        }
        unsafe {
            let sprite = (*vm).loadedSprite;
            if sprite.is_null() {
                return -1;
            }
            let x = (*sprite).uEnd + (*vm).uvScrollX;
            let xSpan = (*sprite).uEnd - (*sprite).uStart;
            let y = (*sprite).vStart + (*vm).uvScrollY;
            let step = xSpan / (((vertexCount + 1) / 2 - 1) as f32);

            let mut vertex = vertices;
            let mut currentX = x;
            let mut i = 0;
            while i < vertexCount {
                (*vertex).uv.x = currentX;
                (*vertex).uv.y = y;
                (*vertex).set_color((*vm).primaryColor.raw());
                (*vertex).rhw = 1.0f32;
                i += 2;
                vertex = vertex.add(2);
                currentX -= step;
            }

            let y2 = (*sprite).vEnd + (*vm).uvScrollY;
            let mut vertex = vertices.add(1);
            let mut currentX = x;
            let mut i = 1;
            while i < vertexCount {
                (*vertex).uv.x = currentX;
                (*vertex).uv.y = y2;
                (*vertex).set_color((*vm).primaryColor.raw());
                (*vertex).rhw = 1.0f32;
                i += 2;
                vertex = vertex.add(2);
                currentX -= step;
            }
        }
        0
    }

    // AnmManager.cpp: AnmRenderManagerView::InitializeVerticalTextureStrip
    // (target 0x00444BE0).
    pub fn InitializeVerticalTextureStrip(
        &mut self,
        vm: *mut AnmVmView,
        vertices: *mut AnmRenderVertexView,
        vertexCount: i32,
    ) -> i32 {
        if vm.is_null() || vertices.is_null() || vertexCount < 3 {
            return -1;
        }
        unsafe {
            let sprite = (*vm).loadedSprite;
            if sprite.is_null() {
                return -1;
            }
            let y = (*sprite).vEnd + (*vm).uvScrollY;
            let ySpan = (*sprite).vEnd - (*sprite).vStart;
            let x = (*sprite).uStart + (*vm).uvScrollX;
            let step = ySpan / (((vertexCount + 1) / 2 - 1) as f32);

            let mut vertex = vertices;
            let mut currentY = y;
            let mut i = 0;
            while i < vertexCount {
                (*vertex).uv.y = currentY;
                (*vertex).uv.x = x;
                (*vertex).set_color((*vm).primaryColor.raw());
                (*vertex).rhw = 1.0f32;
                i += 2;
                vertex = vertex.add(2);
                currentY -= step;
            }

            let x2 = (*sprite).uEnd + (*vm).uvScrollX;
            let mut vertex = vertices.add(1);
            let mut currentY = y;
            let mut i = 1;
            while i < vertexCount {
                (*vertex).uv.y = currentY;
                (*vertex).uv.x = x2;
                (*vertex).set_color((*vm).primaryColor.raw());
                (*vertex).rhw = 1.0f32;
                i += 2;
                vertex = vertex.add(2);
                currentY -= step;
            }
        }
        0
    }

    // AnmManager.cpp: AnmRenderManagerView::SetGeneratedVertexColor
    // (target 0x00444CB0).
    pub fn SetGeneratedVertexColor(
        &mut self,
        vm: *mut AnmVmView,
        mut vertices: *mut AnmRenderVertexView,
        mut vertexCount: i32,
    ) -> i32 {
        if vm.is_null() || vertices.is_null() {
            return 0;
        }
        unsafe {
            while vertexCount > 0 {
                (*vertices).set_color((*vm).primaryColor.raw());
                vertices = vertices.add(1);
                vertexCount -= 1;
            }
        }
        0
    }

    // AnmManager.cpp: AnmRenderManagerView::DrawGeneratedVertices
    // (target 0x00444CE0).
    pub fn DrawGeneratedVertices(
        &mut self,
        vm: *mut AnmVmView,
        vertices: *mut AnmRenderVertexView,
        vertexCount: i32,
    ) -> i32 {
        if vm.is_null() {
            return -1;
        }
        unsafe {
            if (*vm).visible() == 0 {
                return -1;
            }
            if (*vm).drawEnabled() == 0 {
                return -1;
            }
            if (*vm).primaryColor.alpha() == 0 {
                return -1;
            }

            if self.spritesToDraw != 0 {
                self.FlushVertexBuffer();
            }

            let sprite = (*vm).loadedSprite;
            if sprite.is_null() {
                return -1;
            }
            let texture = (*sprite).texture as *mut c_void;
            if self.currentTexture != texture {
                self.currentTexture = texture;
                anm_set_texture(0, self.currentTexture);
            }

            if self.currentVertexShader != 3 {
                anm_set_fvf(
                    D3D9_VIEW_FVF_XYZRHW | D3D9_VIEW_FVF_DIFFUSE | D3D9_VIEW_FVF_TEX1,
                );
                self.currentVertexShader = 3;
            }

            self.SetRenderStateForVm(vm);
            anm_set_tss(0, D3D9_VIEW_TSS_ALPHAARG2, D3D9_VIEW_TA_DIFFUSE);
            anm_set_tss(0, D3D9_VIEW_TSS_COLORARG2, D3D9_VIEW_TA_DIFFUSE);
            anm_draw_primitive_up(
                D3D9_VIEW_PT_TRIANGLESTRIP,
                (vertexCount - 2) as u32,
                vertices as *const c_void,
                core::mem::size_of::<AnmRenderVertexView>() as u32,
            );
        }
        0
    }

    // AnmManager.cpp: AnmRenderManagerView::QueueSpriteQuad (0x00444DC0)
    pub fn QueueSpriteQuad(
        &mut self,
        vm: *mut AnmVmView,
        vertices: *mut AnmRenderVertexView,
    ) -> i32 {
        if vm.is_null() {
            return -1;
        }
        unsafe {
            if (*vm).visible() == 0 {
                return -1;
            }
            if (*vm).drawEnabled() == 0 {
                return -1;
            }
            if (*vm).primaryColor.alpha() == 0 {
                return -1;
            }

            let sprite = (*vm).loadedSprite;
            if sprite.is_null() {
                return -1;
            }
            let texture = (*sprite).texture as *mut c_void;
            if self.currentTexture != texture {
                self.currentTexture = texture;
                self.FlushVertexBuffer();
                anm_set_texture(0, self.currentTexture);
            }

            if self.currentVertexShader != 1 {
                self.FlushVertexBuffer();
                self.currentVertexShader = 1;
            }

            self.SetRenderStateForVm(vm);
            self.AddSpriteToDrawBuffer(vertices);
        }
        0
    }

    // AnmManager.cpp: AnmRenderManagerView::DrawUntexturedTriangleStrip
    // (target 0x00444E60).
    pub fn DrawUntexturedTriangleStrip(
        &mut self,
        vm: *mut AnmVmView,
        vertices: *mut AnmUntexturedVertexView,
        vertexCount: i32,
    ) -> i32 {
        if self.spritesToDraw != 0 {
            self.FlushVertexBuffer();
        }
        if self.currentVertexShader != 4 {
            anm_set_fvf(D3D9_VIEW_FVF_XYZRHW | D3D9_VIEW_FVF_DIFFUSE);
            self.currentVertexShader = 4;
        }
        self.SetRenderStateForVm(vm);
        anm_set_tss(0, D3D9_VIEW_TSS_ALPHAOP, D3D9_VIEW_TOP_SELECTARG1);
        anm_set_tss(0, D3D9_VIEW_TSS_COLOROP, D3D9_VIEW_TOP_SELECTARG1);
        anm_set_tss(0, D3D9_VIEW_TSS_ALPHAARG1, D3D9_VIEW_TA_DIFFUSE);
        anm_set_tss(0, D3D9_VIEW_TSS_COLORARG1, D3D9_VIEW_TA_DIFFUSE);

        self.FlushVertexBuffer();
        anm_set_render_state(D3D9_VIEW_RS_ZWRITEENABLE, 0);
        anm_draw_primitive_up(
            D3D9_VIEW_PT_TRIANGLESTRIP,
            (vertexCount - 2) as u32,
            vertices as *const c_void,
            core::mem::size_of::<AnmUntexturedVertexView>() as u32,
        );

        self.currentVertexShader = 0xff;
        self.currentColorOperation = 0xff;
        self.currentBlendMode = 3;
        self.currentZWrite = 0xff;
        anm_set_tss(0, D3D9_VIEW_TSS_ALPHAOP, D3D9_VIEW_TOP_MODULATE);
        anm_set_tss(0, D3D9_VIEW_TSS_COLOROP, D3D9_VIEW_TOP_MODULATE);
        anm_set_tss(0, D3D9_VIEW_TSS_ALPHAARG1, D3D9_VIEW_TA_TEXTURE);
        anm_set_tss(0, D3D9_VIEW_TSS_COLORARG1, D3D9_VIEW_TA_TEXTURE);
        0
    }

    // AnmManager.cpp: AnmRenderManagerView::DrawUntexturedTriangleFan
    // (target 0x00444FA0).
    pub fn DrawUntexturedTriangleFan(
        &mut self,
        vm: *mut AnmVmView,
        vertices: *mut AnmUntexturedVertexView,
        vertexCount: i32,
    ) -> i32 {
        if self.spritesToDraw != 0 {
            self.FlushVertexBuffer();
        }
        if self.currentVertexShader != 4 {
            anm_set_fvf(D3D9_VIEW_FVF_XYZRHW | D3D9_VIEW_FVF_DIFFUSE);
            self.currentVertexShader = 4;
        }
        self.SetRenderStateForVm(vm);
        anm_set_tss(0, D3D9_VIEW_TSS_ALPHAOP, D3D9_VIEW_TOP_SELECTARG1);
        anm_set_tss(0, D3D9_VIEW_TSS_COLOROP, D3D9_VIEW_TOP_SELECTARG1);
        anm_set_tss(0, D3D9_VIEW_TSS_ALPHAARG1, D3D9_VIEW_TA_DIFFUSE);
        anm_set_tss(0, D3D9_VIEW_TSS_COLORARG1, D3D9_VIEW_TA_DIFFUSE);

        self.FlushVertexBuffer();
        anm_set_render_state(D3D9_VIEW_RS_ZWRITEENABLE, 0);
        anm_draw_primitive_up(
            D3D9_VIEW_PT_TRIANGLEFAN,
            (vertexCount - 2) as u32,
            vertices as *const c_void,
            core::mem::size_of::<AnmUntexturedVertexView>() as u32,
        );

        self.currentVertexShader = 0xff;
        self.currentColorOperation = 0xff;
        self.currentBlendMode = 3;
        self.currentZWrite = 0xff;
        anm_set_tss(0, D3D9_VIEW_TSS_ALPHAOP, D3D9_VIEW_TOP_MODULATE);
        anm_set_tss(0, D3D9_VIEW_TSS_COLOROP, D3D9_VIEW_TOP_MODULATE);
        anm_set_tss(0, D3D9_VIEW_TSS_ALPHAARG1, D3D9_VIEW_TA_TEXTURE);
        anm_set_tss(0, D3D9_VIEW_TSS_COLORARG1, D3D9_VIEW_TA_TEXTURE);
        0
    }

    // AnmManager.cpp: AnmRenderManagerView::DrawTexturedTriangleFan
    // (target 0x004450E0). Used by the 33-vertex generated trail callback.
    pub fn DrawTexturedTriangleFan(
        &mut self,
        vm: *mut AnmVmView,
        vertices: *mut AnmRenderVertexView,
        vertexCount: i32,
    ) -> i32 {
        if self.spritesToDraw != 0 {
            self.FlushVertexBuffer();
        }
        if self.currentVertexShader != 3 {
            anm_set_fvf(
                D3D9_VIEW_FVF_XYZRHW | D3D9_VIEW_FVF_DIFFUSE | D3D9_VIEW_FVF_TEX1,
            );
            self.currentVertexShader = 3;
        }
        self.SetRenderStateForVm(vm);

        if !vm.is_null() {
            unsafe {
                let sprite = (*vm).loadedSprite;
                if !sprite.is_null() {
                    let texture = (*sprite).texture as *mut c_void;
                    if self.currentTexture != texture {
                        self.currentTexture = texture;
                        anm_set_texture(0, self.currentTexture);
                    }
                }
            }
        }

        self.FlushVertexBuffer();
        anm_set_render_state(D3D9_VIEW_RS_ZWRITEENABLE, 0);
        anm_set_tss(0, D3D9_VIEW_TSS_ALPHAARG2, D3D9_VIEW_TA_DIFFUSE);
        anm_set_tss(0, D3D9_VIEW_TSS_COLORARG2, D3D9_VIEW_TA_DIFFUSE);
        anm_draw_primitive_up(
            D3D9_VIEW_PT_TRIANGLEFAN,
            (vertexCount - 2) as u32,
            vertices as *const c_void,
            core::mem::size_of::<AnmRenderVertexView>() as u32,
        );
        0
    }

    // AnmManager.cpp: AnmRenderManagerView::Draw (target 0x004451C0)
    pub fn Draw(&mut self, vm: *mut AnmVmView) -> i32 {
        if vm.is_null() {
            return -1;
        }
        unsafe {
            if (*vm).visible() == 0 {
                return -1;
            }
            if (*vm).drawEnabled() == 0 {
                return -1;
            }
            if (*vm).primaryColor.alpha() == 0 {
                return -1;
            }

            match (*vm).renderMode() {
                0 => self.DrawNoRotation(vm),
                1 => self.Draw2D(vm),
                4 => self.DrawCameraFacingQuad(vm),
                5 => self.DrawProjected3DQuad(vm),
                6 => self.DrawMode6(vm),
                7 => self.DrawMode7(vm),
                8 => self.Draw3D(vm),
                9 => {
                    let vertices = (*vm).generatedVertices as *mut AnmRenderVertexView;
                    let vertexCount = (*vm).generatedVertexCount() * 2;
                    self.DrawGeneratedVertices(vm, vertices, vertexCount)
                }
                2 => self.DrawNoRotationNoRound(vm),
                3 => self.Draw2DRotatedOrAxisAligned(vm),
                _ => 0,
            }
        }
    }
}

// ---------------------------------------------------------------------------
// AnmManager.cpp: ANM resource loading (targets 0x00445900..0x00447940)
//
// The loader parses raw version-4 ANM entries, allocates the aggregate
// texture/sprite/script tables, publishes normalized sprites and resolves
// script pointers. D3D9/D3DX calls go through null-guarded vtable helpers or
// TODO(Renderer) stubs; the pure parsing/allocation path works without a
// device.
// ---------------------------------------------------------------------------

// C++ stores malloc() pointers (rawData, external texture buffers, staged
// surface bytes) and frees them without sizes. Rust's allocator needs the
// layout, so every buffer allocated by the loader is registered here with its
// size (fixed 8-byte alignment, enough for every ANM wire struct). Pointers
// not in this table (e.g. synthetic test pointers) are left untouched.
static mut g_AnmOwnedBuffers: Option<Vec<(usize, usize)>> = None;
const ANM_OWNED_BUFFER_ALIGN: usize = 8;

unsafe fn anm_alloc_owned_buffer(bytes: &[u8]) -> *mut u8 {
    let size = if bytes.is_empty() { 1 } else { bytes.len() };
    let layout = match std::alloc::Layout::from_size_align(size, ANM_OWNED_BUFFER_ALIGN) {
        Ok(layout) => layout,
        Err(_) => return null_mut(),
    };
    let ptr = std::alloc::alloc_zeroed(layout);
    if ptr.is_null() {
        std::alloc::handle_alloc_error(layout);
    }
    if !bytes.is_empty() {
        ptr::copy_nonoverlapping(bytes.as_ptr(), ptr, bytes.len());
    }
    let table = (*core::ptr::addr_of_mut!(g_AnmOwnedBuffers)).get_or_insert_with(Vec::new);
    table.push((ptr as usize, size));
    ptr
}

unsafe fn anm_owned_buffer_size(ptr: *const u8) -> Option<usize> {
    if ptr.is_null() {
        return None;
    }
    let table = (*core::ptr::addr_of_mut!(g_AnmOwnedBuffers)).as_ref()?;
    for (p, size) in table.iter() {
        if *p == ptr as usize {
            return Some(*size);
        }
    }
    None
}

unsafe fn anm_free_owned_buffer(ptr: *mut c_void) {
    if ptr.is_null() {
        return;
    }
    let mut found: Option<usize> = None;
    if let Some(entries) = (*core::ptr::addr_of_mut!(g_AnmOwnedBuffers)).as_mut() {
        if let Some(index) = entries.iter().position(|(p, _)| *p == ptr as usize) {
            let (_, size) = entries.remove(index);
            found = Some(size);
        }
    }
    if let Some(size) = found {
        if let Ok(layout) =
            std::alloc::Layout::from_size_align(size, ANM_OWNED_BUFFER_ALIGN)
        {
            std::alloc::dealloc(ptr as *mut u8, layout);
        }
    }
}

unsafe fn anm_alloc_zeroed_array<T>(count: usize) -> *mut T {
    if count == 0 {
        return null_mut();
    }
    let layout = match std::alloc::Layout::array::<T>(count) {
        Ok(layout) => layout,
        Err(_) => return null_mut(),
    };
    let ptr = std::alloc::alloc_zeroed(layout);
    if ptr.is_null() {
        std::alloc::handle_alloc_error(layout);
    }
    ptr as *mut T
}

unsafe fn anm_free_array<T>(ptr: *mut T, count: usize) {
    if ptr.is_null() || count == 0 {
        return;
    }
    if let Ok(layout) = std::alloc::Layout::array::<T>(count) {
        std::alloc::dealloc(ptr as *mut u8, layout);
    }
}

unsafe fn anm_fatal(message: &str) {
    (*core::ptr::addr_of_mut!(crate::GameErrorContext::g_GameErrorContext)).Fatal(message);
}

// Bounded C-string scan; returns the bytes up to (not including) the NUL.
unsafe fn anm_cstr_bytes<'a>(ptr: *const u8, maxLen: usize) -> &'a [u8] {
    if ptr.is_null() {
        return &[];
    }
    let mut len = 0usize;
    while len < maxLen && *ptr.add(len) != 0 {
        len += 1;
    }
    core::slice::from_raw_parts(ptr, len)
}

// ---------------------------------------------------------------------------
// Null-safe D3D9 vtable helpers and TODO(Renderer) D3DX stubs
// ---------------------------------------------------------------------------

unsafe fn anm_texture_get_surface_level(
    texture: *mut D3d9TextureView,
    level: u32,
) -> *mut D3d9SurfaceView {
    if texture.is_null() {
        return null_mut();
    }
    let vtable = (*texture).vtable;
    if vtable.is_null() {
        return null_mut();
    }
    let mut surface: *mut D3d9SurfaceView = null_mut();
    match (*vtable).GetSurfaceLevel {
        Some(f) => {
            let _ = f(texture, level, &mut surface);
        }
        None => return null_mut(),
    }
    surface
}

unsafe fn anm_texture_release(texture: *mut D3d9TextureView) {
    if texture.is_null() {
        return;
    }
    let vtable = (*texture).vtable;
    if vtable.is_null() {
        return;
    }
    if let Some(f) = (*vtable).Release {
        let _ = f(texture);
    }
}

unsafe fn anm_texture_set_priority(texture: *mut D3d9TextureView, priority: u32) {
    if texture.is_null() {
        return;
    }
    let vtable = (*texture).vtable;
    if vtable.is_null() {
        return;
    }
    if let Some(f) = (*vtable).SetPriority {
        let _ = f(texture, priority);
    }
}

unsafe fn anm_texture_preload(texture: *mut D3d9TextureView) {
    if texture.is_null() {
        return;
    }
    let vtable = (*texture).vtable;
    if vtable.is_null() {
        return;
    }
    if let Some(f) = (*vtable).PreLoad {
        f(texture);
    }
}

unsafe fn anm_texture_get_level_desc(
    texture: *mut D3d9TextureView,
    level: u32,
    description: *mut D3d9SurfaceDescriptionView,
) -> i32 {
    if texture.is_null() || description.is_null() {
        return -1;
    }
    let vtable = (*texture).vtable;
    if vtable.is_null() {
        return -1;
    }
    match (*vtable).GetLevelDesc {
        Some(f) => f(texture, level, description),
        None => -1,
    }
}

unsafe fn anm_surface_release(surface: *mut D3d9SurfaceView) {
    if surface.is_null() {
        return;
    }
    let vtable = (*surface).vtable;
    if vtable.is_null() {
        return;
    }
    if let Some(f) = (*vtable).Release {
        let _ = f(surface);
    }
}

unsafe fn anm_surface_get_desc(
    surface: *mut D3d9SurfaceView,
    description: *mut D3d9SurfaceDescriptionView,
) -> i32 {
    if surface.is_null() || description.is_null() {
        return -1;
    }
    let vtable = (*surface).vtable;
    if vtable.is_null() {
        return -1;
    }
    match (*vtable).GetDesc {
        Some(f) => f(surface, description),
        None => -1,
    }
}

unsafe fn anm_surface_lock_rect(
    surface: *mut D3d9SurfaceView,
    locked: *mut D3d9LockedRectView,
    rectangle: *const c_void,
    flags: u32,
) -> i32 {
    if surface.is_null() || locked.is_null() {
        return -1;
    }
    let vtable = (*surface).vtable;
    if vtable.is_null() {
        return -1;
    }
    match (*vtable).LockRect {
        Some(f) => f(surface, locked, rectangle, flags),
        None => -1,
    }
}

unsafe fn anm_surface_unlock_rect(surface: *mut D3d9SurfaceView) -> i32 {
    if surface.is_null() {
        return -1;
    }
    let vtable = (*surface).vtable;
    if vtable.is_null() {
        return -1;
    }
    match (*vtable).UnlockRect {
        Some(f) => f(surface),
        None => -1,
    }
}

unsafe fn anm_device_get_back_buffer(device: *mut D3d9DeviceView) -> *mut D3d9SurfaceView {
    if device.is_null() {
        return null_mut();
    }
    let vtable = (*device).vtable;
    if vtable.is_null() {
        return null_mut();
    }
    let mut backbuffer: *mut D3d9SurfaceView = null_mut();
    match (*vtable).GetBackBuffer {
        Some(f) => {
            if f(device, 0, 0, 0, &mut backbuffer) != 0 {
                return null_mut();
            }
        }
        None => return null_mut(),
    }
    backbuffer
}

unsafe fn anm_device_create_render_target(
    device: *mut D3d9DeviceView,
    width: u32,
    height: u32,
    format: u32,
    multisampleType: u32,
    multisampleQuality: u32,
    lockable: i32,
    surface: *mut *mut D3d9SurfaceView,
) -> i32 {
    if device.is_null() || surface.is_null() {
        return -1;
    }
    let vtable = (*device).vtable;
    if vtable.is_null() {
        return -1;
    }
    match (*vtable).CreateRenderTarget {
        Some(f) => f(
            device,
            width,
            height,
            format,
            multisampleType,
            multisampleQuality,
            lockable,
            surface,
            null_mut(),
        ),
        None => -1,
    }
}

unsafe fn anm_device_create_offscreen_plain_surface(
    device: *mut D3d9DeviceView,
    width: u32,
    height: u32,
    format: u32,
    pool: u32,
    surface: *mut *mut D3d9SurfaceView,
) -> i32 {
    if device.is_null() || surface.is_null() {
        return -1;
    }
    let vtable = (*device).vtable;
    if vtable.is_null() {
        return -1;
    }
    match (*vtable).CreateOffscreenPlainSurface {
        Some(f) => f(device, width, height, format, pool, surface, null_mut()),
        None => -1,
    }
}

unsafe fn anm_device_update_surface(
    device: *mut D3d9DeviceView,
    sourceSurface: *mut D3d9SurfaceView,
    sourceRect: *const D3d9RectView,
    destinationSurface: *mut D3d9SurfaceView,
    destinationPoint: *const D3d9PointView,
) -> i32 {
    if device.is_null() {
        return -1;
    }
    let vtable = (*device).vtable;
    if vtable.is_null() {
        return -1;
    }
    match (*vtable).UpdateSurface {
        Some(f) => f(
            device,
            sourceSurface,
            sourceRect,
            destinationSurface,
            destinationPoint,
        ),
        None => -1,
    }
}

// D3DX9 helpers forwarded to the Renderer.rs implementation (CPU/WebGL2
// compatible textures and surfaces).
unsafe fn anm_d3dx_create_texture(
    device: *mut D3d9DeviceView,
    width: u32,
    height: u32,
    levels: u32,
    usage: u32,
    format: u32,
    pool: u32,
    texture: *mut *mut D3d9TextureView,
) -> i32 {
    crate::Renderer::D3DXCreateTexture(
        device, width, height, levels, usage, format, pool, texture,
    )
}

unsafe fn anm_d3dx_create_texture_from_file_in_memory_ex(
    device: *mut D3d9DeviceView,
    sourceData: *const c_void,
    sourceDataSize: u32,
    width: u32,
    height: u32,
    levels: u32,
    usage: u32,
    format: u32,
    pool: u32,
    filter: u32,
    mipFilter: u32,
    colorKey: u32,
    sourceInfo: *mut c_void,
    palette: *mut c_void,
    texture: *mut *mut D3d9TextureView,
) -> i32 {
    crate::Renderer::D3DXCreateTextureFromFileInMemoryEx(
        device, sourceData, sourceDataSize, width, height, levels, usage, format, pool,
        filter, mipFilter, colorKey, sourceInfo, palette, texture,
    )
}

unsafe fn anm_d3dx_load_surface_from_file_in_memory(
    destinationSurface: *mut D3d9SurfaceView,
    destinationPalette: *const c_void,
    destinationRect: *const D3d9RectView,
    sourceData: *const c_void,
    sourceDataSize: u32,
    sourceRect: *const D3d9RectView,
    filter: u32,
    colorKey: u32,
    sourceInfo: *mut c_void,
) -> i32 {
    crate::Renderer::D3DXLoadSurfaceFromFileInMemory(
        destinationSurface, destinationPalette, destinationRect, sourceData,
        sourceDataSize, sourceRect, filter, colorKey, sourceInfo,
    )
}

unsafe fn anm_d3dx_load_surface_from_surface(
    destinationSurface: *mut D3d9SurfaceView,
    destinationPalette: *const c_void,
    destinationRect: *const D3d9RectView,
    sourceSurface: *mut D3d9SurfaceView,
    sourcePalette: *const c_void,
    sourceRect: *const D3d9RectView,
    filter: u32,
    colorKey: u32,
) -> i32 {
    crate::Renderer::D3DXLoadSurfaceFromSurface(
        destinationSurface, destinationPalette, destinationRect, sourceSurface,
        sourcePalette, sourceRect, filter, colorKey,
    )
}

// ---------------------------------------------------------------------------
// AnmRenderManagerView constructor / destructor
// ---------------------------------------------------------------------------

unsafe fn anm_register_anm_chain_element(
    callback: crate::Chain::ChainCallback,
    arg: *mut c_void,
    prio: i32,
    drawChain: bool,
) {
    let chain = crate::Chain::g_Chain;
    if chain.is_null() {
        return;
    }
    let element = crate::Chain::Chain::AllocElem(callback);
    (*element).addedCallback = None;
    (*element).deletedCallback = None;
    (*element).arg = arg;
    (*element).flags |= 3u32;
    if drawChain {
        let _ = (*chain).AddToDrawChain(element, prio);
    } else {
        let _ = (*chain).AddToCalcChain(element, prio);
    }
}

impl AnmRenderManagerView {
    // AnmManager.cpp: AnmRenderManagerView::AnmRenderManagerView()
    // (target 0x00445900). Constructs the 4096-entry VM pool, initializes the
    // quad vertex defaults and registers the calc/draw chain callbacks.
    pub unsafe fn construct_at(this: *mut AnmRenderManagerView) {
        if this.is_null() {
            return;
        }
        ptr::write_bytes(
            this as *mut u8,
            0,
            core::mem::size_of::<AnmRenderManagerView>(),
        );

        {
            let q = core::ptr::addr_of_mut!(g_AnmQuadVerticesNoDiffuse)
                as *mut AnmRenderVertexNoDiffuseView;
            for i in 0..4 {
                (*q.add(i)).rhw = 1.0f32;
            }
            (*q.add(0)).u = 0.0f32;
            (*q.add(0)).v = 0.0f32;
            (*q.add(1)).u = 1.0f32;
            (*q.add(1)).v = 0.0f32;
            (*q.add(2)).u = 0.0f32;
            (*q.add(2)).v = 1.0f32;
            (*q.add(3)).u = 1.0f32;
            (*q.add(3)).v = 1.0f32;

            let q = core::ptr::addr_of_mut!(g_AnmQuadVertices) as *mut AnmRenderVertexView;
            for i in 0..4 {
                (*q.add(i)).rhw = 1.0f32;
            }
            (*q.add(0)).uv.x = 0.0f32;
            (*q.add(0)).uv.y = 0.0f32;
            (*q.add(1)).uv.x = 1.0f32;
            (*q.add(1)).uv.y = 0.0f32;
            (*q.add(2)).uv.x = 0.0f32;
            (*q.add(2)).uv.y = 1.0f32;
            (*q.add(3)).uv.x = 1.0f32;
            (*q.add(3)).uv.y = 1.0f32;
        }

        (*this).quadVertexBuffer = null_mut();
        (*this).currentTexture = null_mut();
        (*this).currentBlendMode = 0;
        (*this).currentColorOperation = 0;
        (*this).currentTextureFactor = 1;
        (*this).currentVertexShader = 0;
        (*this).currentCameraMode = 0xff;
        (*this).currentZWrite = 0;
        (*this).captureSurfaceIndex = -1;
        (*this).captureAnmIndex = -1;

        let pool = (*this).vmPool.as_mut_ptr();
        for i in 0..0x1000usize {
            (*pool.add(i)).Initialize();
        }

        let managerArg = this as *mut c_void;
        anm_register_anm_chain_element(
            Some(crate::AnmDrawCallbacks::OnUpdatePrimary),
            managerArg,
            0x1a,
            false,
        );
        anm_register_anm_chain_element(
            Some(crate::AnmDrawCallbacks::OnUpdateSecondary),
            managerArg,
            0x08,
            false,
        );
        anm_register_anm_chain_element(
            Some(crate::AnmDrawCallbacks::DrawLayer0),
            managerArg,
            0x09,
            true,
        );
        anm_register_anm_chain_element(
            Some(crate::AnmDrawCallbacks::DrawLayer1),
            managerArg,
            0x0b,
            true,
        );
        anm_register_anm_chain_element(
            Some(crate::AnmDrawCallbacks::DrawLayer2),
            managerArg,
            0x0d,
            true,
        );
        anm_register_anm_chain_element(
            Some(crate::AnmDrawCallbacks::DrawLayer3),
            managerArg,
            0x0f,
            true,
        );
        anm_register_anm_chain_element(
            Some(crate::AnmDrawCallbacks::DrawLayer4),
            managerArg,
            0x10,
            true,
        );
        anm_register_anm_chain_element(
            Some(crate::AnmDrawCallbacks::DrawLayer5),
            managerArg,
            0x11,
            true,
        );
        anm_register_anm_chain_element(
            Some(crate::AnmDrawCallbacks::DrawLayer6),
            managerArg,
            0x12,
            true,
        );
        anm_register_anm_chain_element(
            Some(crate::AnmDrawCallbacks::DrawLayer7),
            managerArg,
            0x13,
            true,
        );
        anm_register_anm_chain_element(
            Some(crate::AnmDrawCallbacks::DrawLayer8),
            managerArg,
            0x15,
            true,
        );
        anm_register_anm_chain_element(
            Some(crate::AnmDrawCallbacks::DrawLayer9),
            managerArg,
            0x17,
            true,
        );
        anm_register_anm_chain_element(
            Some(crate::AnmDrawCallbacks::DrawLayer10),
            managerArg,
            0x18,
            true,
        );
        anm_register_anm_chain_element(
            Some(crate::AnmDrawCallbacks::DrawLayer11),
            managerArg,
            0x1a,
            true,
        );
        anm_register_anm_chain_element(
            Some(crate::AnmDrawCallbacks::DrawLayer12),
            managerArg,
            0x1c,
            true,
        );
        anm_register_anm_chain_element(
            Some(crate::AnmDrawCallbacks::DrawLayer13),
            managerArg,
            0x21,
            true,
        );
        anm_register_anm_chain_element(
            Some(crate::AnmDrawCallbacks::DrawLayer14),
            managerArg,
            0x24,
            true,
        );
        anm_register_anm_chain_element(
            Some(crate::AnmDrawCallbacks::DrawLayer15),
            managerArg,
            0x29,
            true,
        );
        anm_register_anm_chain_element(
            Some(crate::AnmDrawCallbacks::DrawLayer16),
            managerArg,
            0x2a,
            true,
        );
        anm_register_anm_chain_element(
            Some(crate::AnmDrawCallbacks::DrawLayer19),
            managerArg,
            0x2d,
            true,
        );

        let device = g_Direct3DDevice;
        if !device.is_null() {
            (*device).SetVertexShader(null_mut());
        }
    }

    // Heap allocation for the 0x732460-byte manager. Use Box::from_raw on the
    // returned pointer to run the destructor and release the allocation.
    pub unsafe fn new() -> *mut AnmRenderManagerView {
        let layout = std::alloc::Layout::new::<AnmRenderManagerView>();
        let ptr = std::alloc::alloc_zeroed(layout) as *mut AnmRenderManagerView;
        if ptr.is_null() {
            std::alloc::handle_alloc_error(layout);
        }
        AnmRenderManagerView::construct_at(ptr);
        ptr
    }
}

// AnmManager.cpp: AnmRenderManagerView::~AnmRenderManagerView()
// (target 0x00446220). Drains both manager-order lists; member destruction
// then releases the 20 sentinels, primaryVm and the 4096 pool VMs.
impl Drop for AnmRenderManagerView {
    fn drop(&mut self) {
        unsafe {
            let mut node = self.primaryVmListHead;
            while !node.is_null() {
                let next = (*node).next;
                let vm = (*node).owner as *mut AnmVmView;
                let _ = self.RemoveVm(vm);
                node = next;
            }
            node = self.secondaryVmListHead;
            while !node.is_null() {
                let next = (*node).next;
                let vm = (*node).owner as *mut AnmVmView;
                let _ = self.RemoveVm(vm);
                node = next;
            }
        }
    }
}

// ---------------------------------------------------------------------------
// AnmLoadedView constructor and loader helpers
// ---------------------------------------------------------------------------

impl AnmLoadedView {
    // AnmManager.cpp: AnmLoadedView::AnmLoadedView()
    pub fn new() -> Self {
        unsafe { core::mem::MaybeUninit::<AnmLoadedView>::zeroed().assume_init() }
    }

    pub unsafe fn construct_at(this: *mut AnmLoadedView) {
        if !this.is_null() {
            ptr::write_bytes(
                this as *mut u8,
                0,
                core::mem::size_of::<AnmLoadedView>(),
            );
        }
    }

    // AnmManager.cpp: AnmLoadedView::Release (target 0x00447810)
    // Tears down every allocation owned by one loaded ANM. Raw image buffers
    // belong to their texture entry; the parsed ANM blob is freed only after
    // the aggregate tables and optional map data.
    pub fn Release(&mut self) {
        unsafe {
            let this: *mut AnmLoadedView = core::ptr::from_mut(self);
            if (*this).rawData.is_null() {
                return;
            }

            let manager = g_AnmRenderManagerView;
            if !manager.is_null() {
                (*manager).MarkLoadedVmsForDeletion(this);
            }

            if !(*this).textures.is_null() {
                let count = if (*this).totalEntries > 0 {
                    (*this).totalEntries
                } else {
                    0
                };
                for i in 0..count {
                    let entry = (*this).textures.offset(i as isize);
                    if !(*entry).texture.is_null() {
                        anm_texture_release((*entry).texture);
                        (*entry).texture = null_mut();
                    }
                    if !(*entry).rawData.is_null() {
                        anm_free_owned_buffer((*entry).rawData as *mut c_void);
                        (*entry).rawData = null_mut();
                    }
                }
            }

            let entries = if (*this).totalEntries > 0 {
                (*this).totalEntries as usize
            } else {
                0
            };
            anm_free_array((*this).textures, entries);
            (*this).textures = null_mut();

            let sprites = if (*this).totalSprites > 0 {
                (*this).totalSprites as usize
            } else {
                0
            };
            anm_free_array((*this).sprites, sprites);
            (*this).sprites = null_mut();

            let scripts = if (*this).totalScripts > 0 {
                (*this).totalScripts as usize
            } else {
                0
            };
            anm_free_array((*this).scripts, scripts);
            (*this).scripts = null_mut();

            if !(*this).mapData.is_null() {
                anm_free_owned_buffer((*this).mapData);
                (*this).mapData = null_mut();
            }
            if !(*this).rawData.is_null() {
                anm_free_owned_buffer((*this).rawData);
                (*this).rawData = null_mut();
            }
        }
    }

    // AnmManager.cpp: AnmLoadedView::LoadSprite (target 0x00447940)
    // Publishes one 0x44-byte sprite and derives normalized UV coordinates
    // plus the unscaled pixel dimensions used by ANM VMs.
    pub fn LoadSprite(&mut self, spriteIndex: i32, sprite: *const AnmSpriteView) {
        if sprite.is_null() || self.sprites.is_null() {
            return;
        }
        unsafe {
            let dst = self.sprites.offset(spriteIndex as isize);
            *dst = *sprite;
            (*dst).uStart = (*dst).sourceX / (*dst).textureWidth;
            (*dst).uEnd = (*dst).sourceRight / (*dst).textureWidth;
            (*dst).vStart = (*dst).sourceY / (*dst).textureHeight;
            (*dst).vEnd = (*dst).sourceBottom / (*dst).textureHeight;
            (*dst).width = ((*dst).sourceRight - (*dst).sourceX) / (*sprite).horizontalScale;
            (*dst).height =
                ((*dst).sourceBottom - (*dst).sourceY) / (*sprite).verticalScale;
        }
    }
}

// AnmManager.cpp: NormalizeAnmTextureFormat (static, target 0x00446B? region)
fn NormalizeAnmTextureFormat(format: i32) -> i32 {
    unsafe {
        let mut format = format;
        if (g_AnmHardwareFlags & 1) != 0 {
            let deviceFormat = g_AnmTextureFormats
                .get(format as usize)
                .copied()
                .unwrap_or(0);
            if deviceFormat == D3D9_VIEW_FMT_A8R8G8B8
                || deviceFormat == D3D9_VIEW_FMT_UNKNOWN
            {
                format = 5;
            } else if deviceFormat == 20 {
                format = 3;
            }
        }
        format
    }
}

impl AnmRenderManagerView {
    // AnmManager.cpp: AnmRenderManagerView::ReadAnmEntries (target 0x004470C0)
    // Reads and inventories all linked version-four raw ANM entries, then
    // allocates the three aggregate tables consumed by postload.
    pub fn ReadAnmEntries(&mut self, index: i32, path: &str) -> *mut AnmLoadedView {
        if index < 0 || index >= 33 {
            unsafe {
                anm_fatal("テクスチャ格納先が足りません\r\n");
            }
            return null_mut();
        }

        let filePath = String::from(path);
        let opened = crate::FileSystem::OpenFile(&filePath, None, 0);
        let loaded = unsafe { Box::into_raw(Box::new(AnmLoadedView::new())) };
        self.loadedAnms[index as usize] = loaded;

        let rawData = match opened {
            None => return null_mut(),
            Some(data) => unsafe {
                let ptr = anm_alloc_owned_buffer(&data);
                if ptr.is_null() {
                    return null_mut();
                }
                (*loaded).rawData = ptr as *mut c_void;
                ptr
            },
        };

        unsafe {
            (*loaded).anmFileIndex = index;
            let pathBytes = path.as_bytes();
            let n = pathBytes.len().min(0x103);
            let pathDst = &mut (*loaded).path;
            pathDst[..n].copy_from_slice(&pathBytes[..n]);
            pathDst[n] = 0;

            let bufferSize = anm_owned_buffer_size(rawData).unwrap_or(0);
            let rawBase = rawData as usize;

            let mut totalEntries: i32 = 0;
            let mut totalScripts: i32 = 0;
            let mut totalSprites: i32 = 0;

            let mut entry = rawData as *mut AnmRawEntryView;
            loop {
                totalEntries = totalEntries.wrapping_add(1);
                totalScripts = totalScripts.wrapping_add((*entry).numScripts);
                totalSprites = totalSprites.wrapping_add((*entry).numSprites);
                let nextOffset = (*entry).nextOffset;
                if nextOffset == 0 {
                    break;
                }
                let nextPtr = (entry as *mut u8).wrapping_add(nextOffset as usize);
                if bufferSize != 0
                    && (nextPtr as usize) >= rawBase.wrapping_add(bufferSize)
                {
                    break;
                }
                entry = nextPtr as *mut AnmRawEntryView;
            }

            (*loaded).totalEntries = totalEntries;
            let entryCount = if totalEntries > 0 {
                totalEntries as usize
            } else {
                0
            };
            let spriteCount = if totalSprites > 0 {
                totalSprites as usize
            } else {
                0
            };
            let scriptCount = if totalScripts > 0 {
                totalScripts as usize
            } else {
                0
            };
            (*loaded).textures =
                anm_alloc_zeroed_array::<AnmTextureEntryView>(entryCount);
            (*loaded).sprites = anm_alloc_zeroed_array::<AnmSpriteView>(spriteCount);
            (*loaded).scripts =
                anm_alloc_zeroed_array::<*mut AnmRawInstructionView>(scriptCount);
            (*loaded).totalScripts = totalScripts;
            (*loaded).totalSprites = totalSprites;

            let mut entryNumber: i32 = 0;
            let mut entry = rawData as *mut AnmRawEntryView;
            loop {
                if self.LoadExternalTextureData(
                    loaded,
                    entryNumber,
                    core::ptr::addr_of_mut!(totalSprites),
                    core::ptr::addr_of_mut!(totalScripts),
                    entry,
                ) < 0
                {
                    return null_mut();
                }
                entryNumber = entryNumber.wrapping_add(1);
                let nextOffset = (*entry).nextOffset;
                if nextOffset == 0 {
                    break;
                }
                let nextPtr = (entry as *mut u8).wrapping_add(nextOffset as usize);
                if bufferSize != 0
                    && (nextPtr as usize) >= rawBase.wrapping_add(bufferSize)
                {
                    break;
                }
                entry = nextPtr as *mut AnmRawEntryView;
            }
        }

        loaded
    }

    // AnmManager.cpp: AnmRenderManagerView::LoadAnm (target 0x00447080)
    // Synchronous form of the two-phase ANM load.
    pub fn LoadAnm(&mut self, index: i32, path: &str) -> *mut AnmLoadedView {
        #[cfg(test)]
        eprintln!("[anmtest] LoadAnm: before ReadAnmEntries");
        let mut loaded = self.ReadAnmEntries(index, path);
        #[cfg(test)]
        eprintln!("[anmtest] LoadAnm: after ReadAnmEntries loaded={:?}", loaded);
        if !loaded.is_null() {
            unsafe {
                (*loaded).pendingLoadCount = 1;
                while (*loaded).pendingLoadCount != 0 {
                    #[cfg(test)]
                    eprintln!("[anmtest] LoadAnm: before PostloadAnmEntry");
                    loaded = self.PostloadAnmEntry(loaded);
                    #[cfg(test)]
                    eprintln!("[anmtest] LoadAnm: after PostloadAnmEntry loaded={:?}", loaded);
                    if loaded.is_null() {
                        break;
                    }
                }
            }
        }
        loaded
    }

    // AnmManager.cpp: AnmRenderManagerView::PreloadAnm (target 0x00447280)
    // Existing slots are returned immediately. The native body publishes one
    // pending entry and waits for ServicePreloadedAnms on the main thread;
    // the web port is single-threaded, so the same postload step is advanced
    // inline (equivalent to LoadAnm's drain / repeated service ticks).
    pub fn PreloadAnm(&mut self, index: i32, path: &str) -> *mut AnmLoadedView {
        if index < 0 || index >= self.loadedAnms.len() as i32 {
            return self.ReadAnmEntries(index, path);
        }
        let existing = self.loadedAnms[index as usize];
        if !existing.is_null() {
            return existing;
        }

        let mut loaded = self.ReadAnmEntries(index, path);
        if loaded.is_null() {
            return null_mut();
        }

        unsafe {
            (*loaded).pendingLoadCount = 1;
            loop {
                if (g_AnmPreloadStopRequested as u8 & 0x80) != 0 {
                    break;
                }
                if (*loaded).pendingLoadCount == 0 {
                    break;
                }
                let next = self.PostloadAnmEntry(loaded);
                if next.is_null() {
                    return null_mut();
                }
                loaded = next;
            }
        }
        loaded
    }

    // AnmManager.cpp: AnmRenderManagerView::LoadExternalTextureData
    // (target 0x004472E0). Acquires external image data during the read phase.
    pub fn LoadExternalTextureData(
        &mut self,
        loaded: *mut AnmLoadedView,
        entryNumber: i32,
        _spriteCount: *mut i32,
        _scriptCount: *mut i32,
        rawEntry: *mut AnmRawEntryView,
    ) -> i32 {
        unsafe {
            if rawEntry.is_null() {
                anm_fatal(
                    "アニメが読み込めません。データが失われてるか壊れています\r\n",
                );
                return -1;
            }
            if (*rawEntry).version != 4 {
                anm_fatal("アニメのバージョンが違います\r\n");
                return -1;
            }
            if loaded.is_null() {
                return -1;
            }

            if (*rawEntry).hasData == 0 {
                let texturePathPtr =
                    (rawEntry as *const u8).add((*rawEntry).nameOffset as usize);
                if *texturePathPtr != b'@' {
                    let texturePath = String::from_utf8_lossy(anm_cstr_bytes(
                        texturePathPtr,
                        1024,
                    ))
                    .into_owned();
                    // C++ sprintf(filePath, "%s", texturePath) into char[260].
                    let filePath = String::from_utf8_lossy(anm_cstr_bytes(
                        texturePathPtr,
                        259,
                    ))
                    .into_owned();
                    let mut fileSize: i32 = 0;
                    let opened = crate::FileSystem::OpenFile(
                        &filePath,
                        Some(&mut fileSize),
                        1,
                    );
                    let fileData = match opened {
                        Some(data) => data,
                        None => {
                            let message = format!(
                                "テクスチャ {} が読み込めません。データが失われてるか壊れています\r\n",
                                texturePath
                            );
                            anm_fatal(&message);
                            return -1;
                        }
                    };
                    if (*loaded).textures.is_null()
                        || entryNumber < 0
                        || entryNumber >= (*loaded).totalEntries
                    {
                        return -1;
                    }
                    let ptr = anm_alloc_owned_buffer(&fileData);
                    if ptr.is_null() {
                        return -1;
                    }
                    let entry = (*loaded).textures.offset(entryNumber as isize);
                    (*entry).rawDataSize = fileSize;
                    (*entry).rawData = ptr;
                }
            }
        }
        1
    }

    // AnmManager.cpp: AnmRenderManagerView::PostloadAnmEntry (target 0x004473C0)
    // Advances the two-phase loader by exactly one raw entry.
    pub fn PostloadAnmEntry(
        &mut self,
        loaded: *mut AnmLoadedView,
    ) -> *mut AnmLoadedView {
        if loaded.is_null() {
            return null_mut();
        }
        unsafe {
            let rawData = (*loaded).rawData;
            if rawData.is_null() {
                (*loaded).pendingLoadCount = 0;
                return loaded;
            }

            let rawBase = rawData as *mut u8;
            let bufferSize = anm_owned_buffer_size(rawBase).unwrap_or(0);
            let baseAddr = rawBase as usize;
            let mut rawEntry = rawData as *mut AnmRawEntryView;
            let mut entryLoadNumber: i32 = 0;
            let mut currentScripts: i32 = 0;
            let mut currentSprites: i32 = 0;
            let mut entryNumber: i32 = 0;
            let mut loadedOne: i32 = 0;

            loop {
                if entryLoadNumber == (*loaded).pendingLoadCount - 1 {
                    #[cfg(test)]
                    eprintln!("[anmtest] Postload: before LoadTextureData entryNumber={} rawEntry={:?}", entryNumber, rawEntry);
                    if self.LoadTextureData(
                        loaded,
                        entryNumber,
                        currentSprites,
                        currentScripts,
                        rawEntry,
                    ) < 0
                    {
                        (*loaded).pendingLoadCount = 0;
                        return null_mut();
                    }
                    loadedOne = 1;
                }

                currentSprites = currentSprites.wrapping_add((*rawEntry).numSprites);
                currentScripts = currentScripts.wrapping_add((*rawEntry).numScripts);
                entryNumber = entryNumber.wrapping_add(1);
                let nextOffset = (*rawEntry).nextOffset;
                if nextOffset == 0 {
                    break;
                }
                let nextPtr =
                    (rawEntry as *mut u8).wrapping_add(nextOffset as usize);
                if bufferSize != 0
                    && (nextPtr as usize) >= baseAddr.wrapping_add(bufferSize)
                {
                    break;
                }
                rawEntry = nextPtr as *mut AnmRawEntryView;
                entryLoadNumber = entryLoadNumber.wrapping_add(1);
                if entryLoadNumber == (*loaded).pendingLoadCount || loadedOne != 0 {
                    (*loaded).pendingLoadCount =
                        (*loaded).pendingLoadCount.wrapping_add(1);
                    return loaded;
                }
            }

            (*loaded).pendingLoadCount = 0;
            loaded
        }
    }

    // AnmManager.cpp: AnmRenderManagerView::LoadTextureData (target 0x00447470)
    // Creates one entry texture, publishes all of its sprites, and records the
    // instruction pointers for all scripts following the sprite offset table.
    pub fn LoadTextureData(
        &mut self,
        loaded: *mut AnmLoadedView,
        entryNumber: i32,
        spriteCount: i32,
        scriptCount: i32,
        rawEntry: *mut AnmRawEntryView,
    ) -> i32 {
        if loaded.is_null() {
            return -1;
        }
        #[cfg(test)]
        eprintln!("[anmtest] LoadTextureData: start entryNumber={} rawEntry={:?}", entryNumber, rawEntry);
        unsafe {
            if rawEntry.is_null() {
                anm_fatal(
                    "アニメが読み込めません。データが失われてるか壊れています\r\n",
                );
                return -1;
            }
            if (*rawEntry).version != 4 {
                anm_fatal("アニメのバージョンが違います\r\n");
                return -1;
            }
            if (*loaded).textures.is_null()
                || entryNumber < 0
                || entryNumber >= (*loaded).totalEntries
            {
                return -1;
            }
            let entry = (*loaded).textures.offset(entryNumber as isize);

            if (*rawEntry).hasData == 0 {
                let texturePathPtr =
                    (rawEntry as *const u8).add((*rawEntry).nameOffset as usize);
                if *texturePathPtr == b'@' {
                    self.CreateEmptyTexture(
                        core::ptr::addr_of_mut!((*entry).texture),
                        (*rawEntry).width,
                        (*rawEntry).height,
                        (*rawEntry).format,
                    );
                } else if self.CreateTextureFromFile(
                    entry,
                    (*rawEntry).format,
                    (*rawEntry).colorKey,
                    (*rawEntry).width,
                    (*rawEntry).height,
                ) != 0
                {
                    let texturePath = String::from_utf8_lossy(anm_cstr_bytes(
                        texturePathPtr,
                        1024,
                    ))
                    .into_owned();
                    let message = format!(
                        "テクスチャ {} が作成できません。データが失われてるか壊れています\r\n",
                        texturePath
                    );
                    anm_fatal(&message);
                    return -1;
                }
            } else {
                let textureData = (rawEntry as *mut u8)
                    .add((*rawEntry).textureOffset as usize)
                    as *mut c_void;
                if self.CreateTextureFromAnm(
                    core::ptr::addr_of_mut!((*entry).texture),
                    textureData,
                    (*rawEntry).format,
                    (*rawEntry).width,
                    (*rawEntry).height,
                ) != 0
                {
                    anm_fatal(
                        "テクスチャが読み込めません。データが失われてるか壊れています\r\n",
                    );
                    return -1;
                }
            }

            #[cfg(test)]
            eprintln!("[anmtest] LoadTextureData: after texture creation texture={:?}", (*entry).texture);
            let mut description: D3d9SurfaceDescriptionView = core::mem::zeroed();
            let texture = (*entry).texture;
            if !texture.is_null() {
                #[cfg(test)]
                eprintln!("[anmtest] LoadTextureData: set_priority");
                anm_texture_set_priority(texture, (*rawEntry).priority);
                #[cfg(test)]
                eprintln!("[anmtest] LoadTextureData: preload");
                anm_texture_preload(texture);
                #[cfg(test)]
                eprintln!("[anmtest] LoadTextureData: get_level_desc");
                anm_texture_get_level_desc(texture, 0, &mut description);
                #[cfg(test)]
                eprintln!("[anmtest] LoadTextureData: get_level_desc done");
            } else {
                // TODO(Renderer): texture creation is stubbed until
                // Renderer.rs exists; use the raw entry dimensions so the
                // sprite/script tables still populate.
                description.width = (*rawEntry).width as u32;
                description.height = (*rawEntry).height as u32;
                description.format = g_AnmTextureFormats
                    .get((*rawEntry).format as usize)
                    .copied()
                    .unwrap_or(0);
            }

            #[cfg(test)]
            eprintln!("[anmtest] LoadTextureData: before sprite loop");
            let mut offset = (rawEntry as *const u8)
                .add(core::mem::size_of::<AnmRawEntryView>())
                as *const u32;
            let mut sprite = core::mem::zeroed::<AnmSpriteView>();
            let mut spriteIndex = spriteCount;
            for _ in 0..(*rawEntry).numSprites {
                let rawSprite =
                    ((rawEntry as *const u8).add(*offset as usize))
                        as *const AnmRawSpriteView;
                sprite.anmFileIndex = (*loaded).anmFileIndex;
                sprite.texture = (*entry).texture;
                sprite.horizontalScale =
                    description.width as f32 / (*rawEntry).width as f32;
                sprite.verticalScale =
                    description.height as f32 / (*rawEntry).height as f32;
                sprite.sourceX = (*rawSprite).x * sprite.horizontalScale;
                sprite.sourceY = (*rawSprite).y * sprite.verticalScale;
                sprite.sourceRight =
                    ((*rawSprite).x + (*rawSprite).width) * sprite.horizontalScale;
                sprite.sourceBottom =
                    ((*rawSprite).y + (*rawSprite).height) * sprite.verticalScale;
                sprite.textureWidth = description.width as f32;
                sprite.textureHeight = description.height as f32;
                (*loaded).LoadSprite(spriteIndex, &sprite);
                spriteIndex = spriteIndex.wrapping_add(1);
                offset = offset.add(1);
            }

            #[cfg(test)]
            eprintln!("[anmtest] LoadTextureData: after sprite loop, before script loop");
            let mut scriptIndex = scriptCount;
            for _ in 0..(*rawEntry).numScripts {
                let scriptOffset = *offset.add(1);
                let scriptPtr = (rawEntry as *const u8)
                    .add(scriptOffset as usize)
                    as *mut AnmRawInstructionView;
                if !(*loaded).scripts.is_null() {
                    *(*loaded).scripts.offset(scriptIndex as isize) = scriptPtr;
                }
                scriptIndex = scriptIndex.wrapping_add(1);
                offset = offset.add(2);
            }
        }
        1
    }
}

// AnmManager.cpp: AnmRenderManagerView::ServicePreloadedAnms
// (target 0x00447700). Services one pending entry per tick; the release
// branch clears the slot and then writes through that cleared slot (observed
// target bug, guarded here against the null dereference).
//
// NOTE: SupervisorModes.rs currently defines an inherent stub with this name
// (`(*manager).ServicePreloadedAnms()`). Because only AnmManager.rs may be
// edited by this batch, the real body is exposed as a module-level function
// until that stub is consolidated away.
pub fn ServicePreloadedAnms(manager: &mut AnmRenderManagerView) -> i32 {
    for i in 0..33usize {
        let loaded = manager.loadedAnms[i];
        if loaded.is_null() {
            continue;
        }
        unsafe {
            if (*loaded).releasePending != 0 {
                if i < 33 {
                    (*loaded).Release();
                    drop(Box::from_raw(manager.loadedAnms[i]));
                    manager.loadedAnms[i] = null_mut();
                }
                // Target writes loadedAnms[i]->releasePending = 0 through the
                // just-cleared slot; guard the null.
                if !manager.loadedAnms[i].is_null() {
                    (*manager.loadedAnms[i]).releasePending = 0;
                }
            } else if (*loaded).pendingLoadCount != 0 {
                let result = manager.PostloadAnmEntry(manager.loadedAnms[i]);
                return if result.is_null() { -1 } else { 0 };
            }
        }
    }
    0
}

// ---------------------------------------------------------------------------
// AnmManager.cpp: texture helpers (targets 0x004465B0..0x00447080)
// ---------------------------------------------------------------------------

// C++ AnmArgb1555PixelView bitfield layout (little-endian, MSVC):
//   blue : 5 low bits, green : 5, red : 5, alpha : 1 high bit.
// C++ AnmArgb4444PixelView:
//   blue : 4 low bits, green : 4, red : 4, alpha : 4 high bits.
unsafe fn AccumulateArgb8888Neighbor(
    sums: &mut [u32; 3],
    pixel: *mut u8,
    count: &mut u32,
) {
    if *pixel.add(3) != 0 {
        sums[0] = sums[0].wrapping_add(*pixel.add(2) as u32);
        sums[1] = sums[1].wrapping_add(*pixel.add(1) as u32);
        sums[2] = sums[2].wrapping_add(*pixel.add(0) as u32);
        *count = (*count).wrapping_add(1);
    }
}

unsafe fn AccumulateArgb1555Neighbor(
    sums: &mut [u32; 3],
    pixel: *mut u16,
    count: &mut u32,
) {
    let value = *pixel;
    if ((value >> 15) & 1) != 0 {
        sums[0] = sums[0].wrapping_add(((value >> 10) & 0x1f) as u32);
        sums[1] = sums[1].wrapping_add(((value >> 5) & 0x1f) as u32);
        sums[2] = sums[2].wrapping_add((value & 0x1f) as u32);
        *count = (*count).wrapping_add(1);
    }
}

unsafe fn AccumulateArgb4444Neighbor(
    sums: &mut [u32; 3],
    pixel: *mut u16,
    count: &mut u32,
) {
    let value = *pixel;
    if ((value >> 12) & 0xf) != 0 {
        sums[0] = sums[0].wrapping_add(((value >> 8) & 0xf) as u32);
        sums[1] = sums[1].wrapping_add(((value >> 4) & 0xf) as u32);
        sums[2] = sums[2].wrapping_add((value & 0xf) as u32);
        *count = (*count).wrapping_add(1);
    }
}

impl AnmRenderManagerView {
    // AnmManager.cpp: AnmRenderManagerView::ApplyTextureAlphaBleed
    // (target 0x004465B0). Fills the RGB channels of transparent texels from
    // their nontransparent orthogonal neighbors.
    pub fn ApplyTextureAlphaBleed(&mut self, entry: *mut AnmTextureEntryView) {
        if entry.is_null() {
            return;
        }
        unsafe {
            let texture = (*entry).texture;
            if texture.is_null() {
                return;
            }
            let surface = anm_texture_get_surface_level(texture, 0);
            if surface.is_null() {
                return;
            }

            let mut description: D3d9SurfaceDescriptionView = core::mem::zeroed();
            let _ = anm_surface_get_desc(surface, &mut description);
            let mut locked: D3d9LockedRectView = core::mem::zeroed();
            let lockedOk = anm_surface_lock_rect(surface, &mut locked, null_mut(), 0) == 0
                && !locked.bits.is_null();

            if lockedOk {
                let width = description.width;
                let height = description.height;
                match description.format {
                    D3D9_VIEW_FMT_UNKNOWN | D3D9_VIEW_FMT_A8R8G8B8 => {
                        for y in 0..height {
                            let rowOffset =
                                (locked.pitch as u32).wrapping_mul(y) as usize;
                            let mut pixel = (locked.bits as *mut u8).add(rowOffset)
                                as *mut u32;
                            for x in 0..width {
                                let components = pixel as *mut u8;
                                if *components.add(3) == 0 {
                                    let mut sums = [0u32; 3];
                                    let mut neighborCount: u32 = 0;
                                    if x > 0 {
                                        AccumulateArgb8888Neighbor(
                                            &mut sums,
                                            pixel.offset(-1) as *mut u8,
                                            &mut neighborCount,
                                        );
                                    }
                                    if x < width - 1 {
                                        AccumulateArgb8888Neighbor(
                                            &mut sums,
                                            pixel.add(1) as *mut u8,
                                            &mut neighborCount,
                                        );
                                    }
                                    if y > 0 {
                                        let up = pixel.offset(-((locked.pitch / 4) as isize));
                                        AccumulateArgb8888Neighbor(
                                            &mut sums,
                                            up as *mut u8,
                                            &mut neighborCount,
                                        );
                                    }
                                    if y < height - 1 {
                                        let down =
                                            pixel.offset((locked.pitch / 4) as isize);
                                        AccumulateArgb8888Neighbor(
                                            &mut sums,
                                            down as *mut u8,
                                            &mut neighborCount,
                                        );
                                    }
                                    if neighborCount > 1 {
                                        sums[0] /= neighborCount;
                                        sums[1] /= neighborCount;
                                        sums[2] /= neighborCount;
                                    }
                                    *components.add(2) = sums[0] as u8;
                                    *components.add(1) = sums[1] as u8;
                                    *components.add(0) = sums[2] as u8;
                                }
                                pixel = pixel.add(1);
                            }
                        }
                    }
                    D3D9_VIEW_FMT_A1R5G5B5 => {
                        for y in 0..height {
                            let rowOffset =
                                (locked.pitch as u32).wrapping_mul(y) as usize;
                            let mut pixel = (locked.bits as *mut u8).add(rowOffset)
                                as *mut u16;
                            for x in 0..width {
                                let value = *pixel;
                                if ((value >> 15) & 1) == 0 {
                                    let mut sums = [0u32; 3];
                                    let mut neighborCount: u32 = 0;
                                    if x > 0 {
                                        AccumulateArgb1555Neighbor(
                                            &mut sums,
                                            pixel.offset(-1),
                                            &mut neighborCount,
                                        );
                                    }
                                    if x < width - 1 {
                                        AccumulateArgb1555Neighbor(
                                            &mut sums,
                                            pixel.add(1),
                                            &mut neighborCount,
                                        );
                                    }
                                    if y > 0 {
                                        let up = pixel.offset(-((locked.pitch / 2) as isize));
                                        AccumulateArgb1555Neighbor(
                                            &mut sums,
                                            up,
                                            &mut neighborCount,
                                        );
                                    }
                                    if y < height - 1 {
                                        let down =
                                            pixel.offset((locked.pitch / 2) as isize);
                                        AccumulateArgb1555Neighbor(
                                            &mut sums,
                                            down,
                                            &mut neighborCount,
                                        );
                                    }
                                    if neighborCount > 1 {
                                        sums[0] /= neighborCount;
                                        sums[1] /= neighborCount;
                                        sums[2] /= neighborCount;
                                    }
                                    let mut out = *pixel;
                                    out = (out & !(0x1f << 10))
                                        | ((((sums[0] as u8) as u16) & 0x1f) << 10);
                                    out = (out & !(0x1f << 5))
                                        | ((((sums[1] as u8) as u16) & 0x1f) << 5);
                                    out = (out & !0x1f)
                                        | (((sums[2] as u8) as u16) & 0x1f);
                                    *pixel = out;
                                }
                                pixel = pixel.add(1);
                            }
                        }
                    }
                    D3D9_VIEW_FMT_A4R4G4B4 => {
                        for y in 0..height {
                            let rowOffset =
                                (locked.pitch as u32).wrapping_mul(y) as usize;
                            let mut pixel = (locked.bits as *mut u8).add(rowOffset)
                                as *mut u16;
                            for x in 0..width {
                                let value = *pixel;
                                if ((value >> 12) & 0xf) == 0 {
                                    let mut sums = [0u32; 3];
                                    let mut neighborCount: u32 = 0;
                                    if x > 0 {
                                        AccumulateArgb4444Neighbor(
                                            &mut sums,
                                            pixel.offset(-1),
                                            &mut neighborCount,
                                        );
                                    }
                                    if x < width - 1 {
                                        AccumulateArgb4444Neighbor(
                                            &mut sums,
                                            pixel.add(1),
                                            &mut neighborCount,
                                        );
                                    }
                                    if y > 0 {
                                        let up = pixel.offset(-((locked.pitch / 2) as isize));
                                        AccumulateArgb4444Neighbor(
                                            &mut sums,
                                            up,
                                            &mut neighborCount,
                                        );
                                    }
                                    if y < height - 1 {
                                        let down =
                                            pixel.offset((locked.pitch / 2) as isize);
                                        AccumulateArgb4444Neighbor(
                                            &mut sums,
                                            down,
                                            &mut neighborCount,
                                        );
                                    }
                                    if neighborCount > 1 {
                                        sums[0] /= neighborCount;
                                        sums[1] /= neighborCount;
                                        sums[2] /= neighborCount;
                                    }
                                    let mut out = *pixel;
                                    out = (out & !(0xf << 8))
                                        | ((((sums[0] as u8) as u16) & 0xf) << 8);
                                    out = (out & !(0xf << 4))
                                        | ((((sums[1] as u8) as u16) & 0xf) << 4);
                                    out = (out & !0xf)
                                        | (((sums[2] as u8) as u16) & 0xf);
                                    *pixel = out;
                                }
                                pixel = pixel.add(1);
                            }
                        }
                    }
                    _ => {}
                }
            }

            let _ = anm_surface_unlock_rect(surface);
            anm_surface_release(surface);
        }
    }

    // AnmManager.cpp: AnmRenderManagerView::LoadTexture (target 0x00446C70)
    pub fn LoadTexture(
        &mut self,
        entry: *mut AnmTextureEntryView,
        data: *mut u8,
        size: i32,
        format: i32,
        _unused: i32,
        hasData: i32,
    ) -> i32 {
        if entry.is_null() {
            return -1;
        }
        unsafe {
            let format = NormalizeAnmTextureFormat(format);
            (*entry).rawDataSize = size;
            let surface = anm_texture_get_surface_level((*entry).texture, 0);

            if hasData == 0 {
                let _ = anm_d3dx_load_surface_from_file_in_memory(
                    surface,
                    null_mut(),
                    null_mut(),
                    data as *const c_void,
                    size as u32,
                    null_mut(),
                    D3D9_VIEW_TEXF_NONE,
                    0,
                    null_mut(),
                );
            } else {
                if data.is_null() {
                    anm_surface_release(surface);
                    return -1;
                }
                let rawEntry = data as *mut AnmRawEntryView;
                let header = data.add((*rawEntry).textureOffset as usize)
                    as *const AnmTextureHeaderView;
                let sourceRect = D3d9RectView {
                    left: 0,
                    top: 0,
                    right: (*header).width as i32,
                    bottom: (*header).height as i32,
                };
                let headerFormat = (*header).format;
                let sourceFormat = g_AnmTextureFormats
                    .get(headerFormat as usize)
                    .copied()
                    .unwrap_or(0);
                let bytesPerPixel = g_AnmTextureBytesPerPixel
                    .get(headerFormat as usize)
                    .copied()
                    .unwrap_or(0);
                let sourceMemory = (header as *const u8)
                    .add(core::mem::size_of::<AnmTextureHeaderView>())
                    as *const c_void;
                let _ = crate::TextRenderer::D3DXLoadSurfaceFromMemory(
                    surface,
                    null_mut(),
                    null_mut(),
                    sourceMemory,
                    sourceFormat,
                    bytesPerPixel.wrapping_mul((*header).width as i32 as u32),
                    null_mut(),
                    &sourceRect,
                    D3D9_VIEW_TEXF_NONE,
                    0,
                );
            }

            anm_surface_release(surface);
            self.ApplyTextureAlphaBleed(entry);
            (*entry).bytesPerPixel = g_AnmTextureBytesPerPixel
                .get(format as usize)
                .copied()
                .unwrap_or(0) as i32;
        }
        0
    }

    // AnmManager.cpp: AnmRenderManagerView::LoadTextureRegion
    // (target 0x00446D70). Vertically-offset form used when several source
    // images share one destination texture.
    pub fn LoadTextureRegion(
        &mut self,
        entry: *mut AnmTextureEntryView,
        data: *mut u8,
        size: i32,
        format: i32,
        _unused: i32,
        hasData: i32,
        top: i32,
    ) -> i32 {
        if entry.is_null() {
            return -1;
        }
        unsafe {
            let format = NormalizeAnmTextureFormat(format);
            (*entry).rawDataSize = size;
            let surface = anm_texture_get_surface_level((*entry).texture, 0);

            if hasData == 0 {
                let mut description: D3d9SurfaceDescriptionView = core::mem::zeroed();
                let _ = anm_surface_get_desc(surface, &mut description);
                let fileDestinationRect = D3d9RectView {
                    left: 0,
                    top,
                    right: description.width as i32,
                    bottom: description.height as i32,
                };
                let _ = anm_d3dx_load_surface_from_file_in_memory(
                    surface,
                    null_mut(),
                    &fileDestinationRect,
                    data as *const c_void,
                    size as u32,
                    null_mut(),
                    D3D9_VIEW_TEXF_NONE,
                    0,
                    null_mut(),
                );
            } else {
                if data.is_null() {
                    anm_surface_release(surface);
                    return -1;
                }
                let rawEntry = data as *mut AnmRawEntryView;
                let header = data.add((*rawEntry).textureOffset as usize)
                    as *const AnmTextureHeaderView;
                let sourceRect = D3d9RectView {
                    left: 0,
                    top: 0,
                    right: (*header).width as i32,
                    bottom: (*header).height as i32,
                };
                let dataDestinationRect = D3d9RectView {
                    left: 0,
                    top,
                    right: (*header).width as i32,
                    bottom: (*header).height as i32 + top,
                };
                let headerFormat = (*header).format;
                let sourceFormat = g_AnmTextureFormats
                    .get(headerFormat as usize)
                    .copied()
                    .unwrap_or(0);
                let bytesPerPixel = g_AnmTextureBytesPerPixel
                    .get(headerFormat as usize)
                    .copied()
                    .unwrap_or(0);
                let sourceMemory = (header as *const u8)
                    .add(core::mem::size_of::<AnmTextureHeaderView>())
                    as *const c_void;
                let _ = crate::TextRenderer::D3DXLoadSurfaceFromMemory(
                    surface,
                    null_mut(),
                    &dataDestinationRect,
                    sourceMemory,
                    sourceFormat,
                    bytesPerPixel.wrapping_mul((*header).width as i32 as u32),
                    null_mut(),
                    &sourceRect,
                    D3D9_VIEW_TEXF_NONE,
                    0,
                );
            }

            anm_surface_release(surface);
            self.ApplyTextureAlphaBleed(entry);
            (*entry).bytesPerPixel = g_AnmTextureBytesPerPixel
                .get(format as usize)
                .copied()
                .unwrap_or(0) as i32;
        }
        0
    }

    // AnmManager.cpp: AnmRenderManagerView::CreateTextureFromFile
    // (target 0x00446EB0)
    pub fn CreateTextureFromFile(
        &mut self,
        entry: *mut AnmTextureEntryView,
        format: i32,
        colorKey: u32,
        width: i32,
        height: i32,
    ) -> i32 {
        if entry.is_null() {
            return -1;
        }
        unsafe {
            let format = NormalizeAnmTextureFormat(format);
            let deviceFormat = g_AnmTextureFormats
                .get(format as usize)
                .copied()
                .unwrap_or(0);
            if anm_d3dx_create_texture_from_file_in_memory_ex(
                g_Direct3DDevice,
                (*entry).rawData as *const c_void,
                (*entry).rawDataSize as u32,
                width as u32,
                height as u32,
                0,
                0,
                deviceFormat,
                D3D9_VIEW_POOL_MANAGED,
                D3D9_VIEW_TEXF_NONE,
                0xffff_ffffu32,
                colorKey,
                null_mut(),
                null_mut(),
                core::ptr::addr_of_mut!((*entry).texture),
            ) != 0
            {
                return -1;
            }

            self.ApplyTextureAlphaBleed(entry);
            (*entry).bytesPerPixel = g_AnmTextureBytesPerPixel
                .get(format as usize)
                .copied()
                .unwrap_or(0) as i32;
        }
        0
    }

    // AnmManager.cpp: AnmRenderManagerView::CreateTextureFromAnm
    // (target 0x00446F40)
    pub fn CreateTextureFromAnm(
        &mut self,
        texture: *mut *mut D3d9TextureView,
        textureData: *mut c_void,
        format: i32,
        width: i32,
        height: i32,
    ) -> i32 {
        if texture.is_null() {
            return -1;
        }
        unsafe {
            #[cfg(test)]
            eprintln!("[anmtest] CreateTextureFromAnm: start");
            let format = NormalizeAnmTextureFormat(format);
            if textureData.is_null() {
                return -1;
            }
            let header = textureData as *const AnmTextureHeaderView;
            let sourceRect = D3d9RectView {
                left: 0,
                top: 0,
                right: (*header).width as i32,
                bottom: (*header).height as i32,
            };
            let deviceFormat = g_AnmTextureFormats
                .get(format as usize)
                .copied()
                .unwrap_or(0);
            if anm_d3dx_create_texture(
                g_Direct3DDevice,
                width as u32,
                height as u32,
                1,
                0,
                deviceFormat,
                D3D9_VIEW_POOL_MANAGED,
                texture,
            ) != 0
            {
                return -1;
            }

            let created = *texture;
            if !created.is_null() {
                let surface = anm_texture_get_surface_level(created, 0);
                if !surface.is_null() {
                    let headerFormat = (*header).format;
                    let sourceFormat = g_AnmTextureFormats
                        .get(headerFormat as usize)
                        .copied()
                        .unwrap_or(0);
                    let bytesPerPixel = g_AnmTextureBytesPerPixel
                        .get(headerFormat as usize)
                        .copied()
                        .unwrap_or(0);
                    let sourceMemory = (header as *const u8)
                        .add(core::mem::size_of::<AnmTextureHeaderView>())
                        as *const c_void;
                    let _ = crate::TextRenderer::D3DXLoadSurfaceFromMemory(
                        surface,
                        null_mut(),
                        &sourceRect,
                        sourceMemory,
                        sourceFormat,
                        bytesPerPixel.wrapping_mul((*header).width as i32 as u32),
                        null_mut(),
                        &sourceRect,
                        D3D9_VIEW_TEXF_NONE,
                        0,
                    );
                    anm_surface_release(surface);
                }
            }
            // C++ reinterpret_cast<AnmTextureEntryView *>(texture): texture is
            // &entry->texture, the first member of AnmTextureEntryView.
            let entry = texture as *mut AnmTextureEntryView;
            (*entry).bytesPerPixel = g_AnmTextureBytesPerPixel
                .get(format as usize)
                .copied()
                .unwrap_or(0) as i32;
        }
        0
    }

    // AnmManager.cpp: AnmRenderManagerView::CreateEmptyTexture
    // (target 0x00447050)
    pub fn CreateEmptyTexture(
        &mut self,
        texture: *mut *mut D3d9TextureView,
        width: i32,
        height: i32,
        format: i32,
    ) -> i32 {
        unsafe {
            #[cfg(test)]
            eprintln!("[anmtest] CreateEmptyTexture: start w={} h={} fmt={} device={:?}", width, height, format, g_Direct3DDevice);
            let deviceFormat = g_AnmTextureFormats
                .get(format as usize)
                .copied()
                .unwrap_or(0);
            let _ = anm_d3dx_create_texture(
                g_Direct3DDevice,
                width as u32,
                height as u32,
                1,
                0,
                deviceFormat,
                D3D9_VIEW_POOL_MANAGED,
                texture,
            );
            #[cfg(test)]
            eprintln!("[anmtest] CreateEmptyTexture: after d3dx create texture={:?}", *texture);
            if !texture.is_null() {
                let entry = texture as *mut AnmTextureEntryView;
                (*entry).bytesPerPixel = g_AnmTextureBytesPerPixel
                    .get(format as usize)
                    .copied()
                    .unwrap_or(0) as i32;
            }
        }
        0
    }
}

// ---------------------------------------------------------------------------
// AnmManager.cpp: surface staging / capture helpers (targets 0x00447C80..0x00448450)
// ---------------------------------------------------------------------------

impl AnmRenderManagerView {
    // AnmManager.cpp: AnmRenderManagerView::LoadSurface (target 0x00447C80)
    pub fn LoadSurface(&mut self, surfaceIndex: i32, path: &str) -> i32 {
        if surfaceIndex < 0 || surfaceIndex >= 32 {
            return -1;
        }
        let idx = surfaceIndex as usize;
        unsafe {
            let this = self as *mut AnmRenderManagerView;
            if !(*this).surfaces[idx].is_null() {
                self.ReleaseSurface(surfaceIndex);
            }

            let fileData: *mut u8;
            let mut fileSize: i32 = 0;
            if (*this).surfaceData[idx].is_null() {
                let filePath = String::from(path);
                let opened =
                    crate::FileSystem::OpenFile(&filePath, Some(&mut fileSize), 0);
                let data = match opened {
                    Some(data) => data,
                    None => {
                        let message = format!("{}が読み込めないです。\r\n", path);
                        anm_fatal(&message);
                        return -1;
                    }
                };
                let ptr = anm_alloc_owned_buffer(&data);
                if ptr.is_null() {
                    return -1;
                }
                fileData = ptr;
            } else {
                fileData = (*this).surfaceData[idx];
                fileSize = (*this).surfaceDataSizes[idx];
                (*this).surfaceData[idx] = null_mut();
            }

            let mut surface: *mut D3d9SurfaceView = null_mut();
            if anm_device_create_offscreen_plain_surface(
                g_Direct3DDevice,
                640,
                1024,
                g_AnmBackbufferFormat,
                3,
                &mut surface,
            ) != 0
                || surface.is_null()
            {
                anm_free_owned_buffer(fileData as *mut c_void);
                return -1;
            }

            if anm_d3dx_load_surface_from_file_in_memory(
                surface,
                null_mut(),
                null_mut(),
                fileData as *const c_void,
                fileSize as u32,
                null_mut(),
                1,
                0,
                core::ptr::addr_of_mut!((*this).surfaceInfo[idx]) as *mut c_void,
            ) != 0
            {
                anm_surface_release(surface);
                anm_free_owned_buffer(fileData as *mut c_void);
                return -1;
            }

            let infoWidth = (*this).surfaceInfo[idx].width;
            let infoHeight = (*this).surfaceInfo[idx].height;
            if anm_device_create_render_target(
                g_Direct3DDevice,
                infoWidth,
                infoHeight,
                g_AnmBackbufferFormat,
                0,
                0,
                1,
                core::ptr::addr_of_mut!((*this).surfaces[idx]),
            ) != 0
            {
                if anm_device_create_offscreen_plain_surface(
                    g_Direct3DDevice,
                    infoWidth,
                    infoHeight,
                    g_AnmBackbufferFormat,
                    3,
                    core::ptr::addr_of_mut!((*this).surfaces[idx]),
                ) != 0
                {
                    anm_surface_release(surface);
                    anm_free_owned_buffer(fileData as *mut c_void);
                    return -1;
                }
            }

            if anm_device_create_offscreen_plain_surface(
                g_Direct3DDevice,
                infoWidth,
                infoHeight,
                g_AnmBackbufferFormat,
                3,
                core::ptr::addr_of_mut!((*this).secondarySurfaces[idx]),
            ) != 0
            {
                anm_surface_release(surface);
                anm_free_owned_buffer(fileData as *mut c_void);
                return -1;
            }

            if anm_d3dx_load_surface_from_surface(
                (*this).surfaces[idx],
                null_mut(),
                null_mut(),
                surface,
                null_mut(),
                null_mut(),
                1,
                0,
            ) != 0
            {
                anm_surface_release(surface);
                anm_free_owned_buffer(fileData as *mut c_void);
                return -1;
            }
            if anm_d3dx_load_surface_from_surface(
                (*this).secondarySurfaces[idx],
                null_mut(),
                null_mut(),
                surface,
                null_mut(),
                null_mut(),
                1,
                0,
            ) != 0
            {
                anm_surface_release(surface);
                anm_free_owned_buffer(fileData as *mut c_void);
                return -1;
            }

            anm_surface_release(surface);
            anm_free_owned_buffer(fileData as *mut c_void);
        }
        0
    }

    // AnmManager.cpp: AnmRenderManagerView::PreloadSurface (target 0x00447EC0)
    // Stages raw surface bytes for a later LoadSurface call.
    pub fn PreloadSurface(&mut self, surfaceIndex: i32, path: &str) -> i32 {
        if surfaceIndex < 0 || surfaceIndex >= 32 {
            return -1;
        }
        let idx = surfaceIndex as usize;
        unsafe {
            let this = self as *mut AnmRenderManagerView;
            if !(*this).surfaces[idx].is_null() {
                self.ReleaseSurface(surfaceIndex);
            }

            let filePath = String::from(path);
            let mut fileSize: i32 = 0;
            let opened = crate::FileSystem::OpenFile(&filePath, Some(&mut fileSize), 0);
            let data = match opened {
                Some(data) => data,
                None => {
                    let message = format!("{}が読み込めないです。\r\n", path);
                    anm_fatal(&message);
                    return -1;
                }
            };
            let ptr = anm_alloc_owned_buffer(&data);
            if ptr.is_null() {
                return -1;
            }
            (*this).surfaceData[idx] = ptr;
            (*this).surfaceDataSizes[idx] = fileSize;
        }
        0
    }

    // AnmManager.cpp: AnmRenderManagerView::ReleaseSurface (target 0x00447F70)
    // Releases the live pair and any still-staged file buffer.
    pub fn ReleaseSurface(&mut self, surfaceIndex: i32) {
        if surfaceIndex < 0 || surfaceIndex >= 32 {
            return;
        }
        let idx = surfaceIndex as usize;
        unsafe {
            if !self.surfaces[idx].is_null() {
                anm_surface_release(self.surfaces[idx]);
                self.surfaces[idx] = null_mut();
            }
            if !self.secondarySurfaces[idx].is_null() {
                anm_surface_release(self.secondarySurfaces[idx]);
                self.secondarySurfaces[idx] = null_mut();
            }
            if !self.surfaceData[idx].is_null() {
                anm_free_owned_buffer(self.surfaceData[idx] as *mut c_void);
                self.surfaceData[idx] = null_mut();
            }
            self.surfaceData[idx] = null_mut();
        }
    }

    // AnmManager.cpp: AnmRenderManagerView::CopySurfaceToBackbuffer
    // (target 0x00447FD0)
    pub fn CopySurfaceToBackbuffer(
        &mut self,
        surfaceIndex: i32,
        left: i32,
        top: i32,
        x: i32,
        y: i32,
    ) {
        if surfaceIndex < 0 || surfaceIndex >= 32 {
            return;
        }
        let idx = surfaceIndex as usize;
        unsafe {
            let this = self as *mut AnmRenderManagerView;
            if (*this).secondarySurfaces[idx].is_null() {
                return;
            }
            let device = g_Direct3DDevice;
            let backbuffer = anm_device_get_back_buffer(device);
            if backbuffer.is_null() {
                return;
            }

            if (*this).surfaces[idx].is_null() {
                let infoWidth = (*this).surfaceInfo[idx].width;
                let infoHeight = (*this).surfaceInfo[idx].height;
                if anm_device_create_render_target(
                    device,
                    infoWidth,
                    infoHeight,
                    g_AnmBackbufferFormat,
                    0,
                    0,
                    1,
                    core::ptr::addr_of_mut!((*this).surfaces[idx]),
                ) != 0
                {
                    if anm_device_create_offscreen_plain_surface(
                        device,
                        infoWidth,
                        infoHeight,
                        g_AnmBackbufferFormat,
                        3,
                        core::ptr::addr_of_mut!((*this).surfaces[idx]),
                    ) != 0
                    {
                        anm_surface_release(backbuffer);
                        return;
                    }
                }
                if anm_d3dx_load_surface_from_surface(
                    (*this).surfaces[idx],
                    null_mut(),
                    null_mut(),
                    (*this).secondarySurfaces[idx],
                    null_mut(),
                    null_mut(),
                    1,
                    0,
                ) != 0
                {
                    anm_surface_release(backbuffer);
                    return;
                }
            }

            let sourceRect = D3d9RectView {
                left,
                top,
                right: (*this).surfaceInfo[idx].width as i32,
                bottom: (*this).surfaceInfo[idx].height as i32,
            };
            let destinationPoint = D3d9PointView { x, y };
            let _ = anm_device_update_surface(
                device,
                (*this).surfaces[idx],
                &sourceRect,
                backbuffer,
                &destinationPoint,
            );
            anm_surface_release(backbuffer);
        }
    }

    // AnmManager.cpp: AnmRenderManagerView::CopySurfaceToBackbuffer2
    // (target 0x00448120)
    pub fn CopySurfaceToBackbuffer2(
        &mut self,
        surfaceIndex: i32,
        destinationX: i32,
        destinationY: i32,
        sourceX: i32,
        sourceY: i32,
        width: i32,
        height: i32,
    ) {
        if surfaceIndex < 0 || surfaceIndex >= 32 {
            return;
        }
        let idx = surfaceIndex as usize;
        unsafe {
            let this = self as *mut AnmRenderManagerView;
            if (*this).secondarySurfaces[idx].is_null() {
                return;
            }
            let device = g_Direct3DDevice;
            let backbuffer = anm_device_get_back_buffer(device);
            if backbuffer.is_null() {
                return;
            }

            if (*this).surfaces[idx].is_null() {
                let infoWidth = (*this).surfaceInfo[idx].width;
                let infoHeight = (*this).surfaceInfo[idx].height;
                if anm_device_create_render_target(
                    device,
                    infoWidth,
                    infoHeight,
                    g_AnmBackbufferFormat,
                    0,
                    0,
                    1,
                    core::ptr::addr_of_mut!((*this).surfaces[idx]),
                ) != 0
                {
                    if anm_device_create_offscreen_plain_surface(
                        device,
                        infoWidth,
                        infoHeight,
                        g_AnmBackbufferFormat,
                        3,
                        core::ptr::addr_of_mut!((*this).surfaces[idx]),
                    ) != 0
                    {
                        anm_surface_release(backbuffer);
                        return;
                    }
                }
                if anm_d3dx_load_surface_from_surface(
                    (*this).surfaces[idx],
                    null_mut(),
                    null_mut(),
                    (*this).secondarySurfaces[idx],
                    null_mut(),
                    null_mut(),
                    1,
                    0,
                ) != 0
                {
                    anm_surface_release(backbuffer);
                    return;
                }
            }

            let sourceRect = D3d9RectView {
                left: sourceX,
                top: sourceY,
                right: sourceX + width,
                bottom: sourceY + height,
            };
            let destinationPoint = D3d9PointView {
                x: destinationX,
                y: destinationY,
            };
            let _ = anm_device_update_surface(
                device,
                (*this).surfaces[idx],
                &sourceRect,
                backbuffer,
                &destinationPoint,
            );
            anm_surface_release(backbuffer);
        }
    }

    // AnmManager.cpp: AnmRenderManagerView::CaptureToTexture
    // (target 0x00448270)
    pub fn CaptureToTexture(
        &mut self,
        anmIndex: i32,
        entryIndex: i32,
        sourceX: i32,
        sourceY: i32,
        sourceWidth: i32,
        sourceHeight: i32,
        destinationX: i32,
        destinationY: i32,
        destinationWidth: i32,
        destinationHeight: i32,
    ) {
        if anmIndex < 0 || anmIndex >= 33 {
            return;
        }
        unsafe {
            let loaded = self.loadedAnms[anmIndex as usize];
            if loaded.is_null() || (*loaded).textures.is_null() {
                return;
            }
            if entryIndex < 0 || entryIndex >= (*loaded).totalEntries {
                return;
            }
            let entry = (*loaded).textures.offset(entryIndex as isize);
            if (*entry).texture.is_null() {
                return;
            }
            self.FlushVertexBuffer();
            let backbuffer = anm_device_get_back_buffer(g_Direct3DDevice);
            if backbuffer.is_null() {
                return;
            }
            // Flush/GetBackBuffer can change the loaded texture; target reloads it.
            let texture = (*entry).texture;
            let textureSurface = anm_texture_get_surface_level(texture, 0);
            if textureSurface.is_null() {
                anm_surface_release(backbuffer);
                return;
            }

            let sourceRect = D3d9RectView {
                left: sourceX,
                top: sourceY,
                right: sourceX + sourceWidth,
                bottom: sourceY + sourceHeight,
            };
            let destinationRect = D3d9RectView {
                left: destinationX,
                top: destinationY,
                right: destinationX + destinationWidth,
                bottom: destinationY + destinationHeight,
            };
            if anm_d3dx_load_surface_from_surface(
                textureSurface,
                null_mut(),
                &destinationRect,
                backbuffer,
                null_mut(),
                &sourceRect,
                2,
                0,
            ) != 0
            {
                anm_surface_release(textureSurface);
                anm_surface_release(backbuffer);
                return;
            }
            anm_surface_release(textureSurface);
            anm_surface_release(backbuffer);
        }
    }

    // AnmManager.cpp: AnmRenderManagerView::CopyTextureRect
    // (target 0x00448360)
    pub fn CopyTextureRect(
        &mut self,
        destinationAnmIndex: i32,
        destinationEntryIndex: i32,
        sourceAnmIndex: i32,
        sourceEntryIndex: i32,
        destinationRect: *mut D3d9RectView,
        sourceRect: *mut D3d9RectView,
    ) {
        if destinationAnmIndex < 0 || destinationAnmIndex >= 33 {
            return;
        }
        if sourceAnmIndex < 0 || sourceAnmIndex >= 33 {
            return;
        }
        unsafe {
            let destinationLoaded = self.loadedAnms[destinationAnmIndex as usize];
            let sourceLoaded = self.loadedAnms[sourceAnmIndex as usize];
            if destinationLoaded.is_null() || sourceLoaded.is_null() {
                return;
            }
            if (*destinationLoaded).textures.is_null() || (*sourceLoaded).textures.is_null() {
                return;
            }
            if destinationEntryIndex < 0
                || destinationEntryIndex >= (*destinationLoaded).totalEntries
                || sourceEntryIndex < 0
                || sourceEntryIndex >= (*sourceLoaded).totalEntries
            {
                return;
            }
            let destinationEntry = (*destinationLoaded)
                .textures
                .offset(destinationEntryIndex as isize);
            let sourceEntry =
                (*sourceLoaded).textures.offset(sourceEntryIndex as isize);
            if (*destinationEntry).texture.is_null() || (*sourceEntry).texture.is_null() {
                return;
            }
            self.FlushVertexBuffer();

            let destinationTexture = (*destinationEntry).texture;
            let destinationSurface =
                anm_texture_get_surface_level(destinationTexture, 0);
            if destinationSurface.is_null() {
                return;
            }
            let sourceTexture = (*sourceEntry).texture;
            let sourceSurface = anm_texture_get_surface_level(sourceTexture, 0);
            if sourceSurface.is_null() {
                anm_surface_release(destinationSurface);
                return;
            }

            if anm_d3dx_load_surface_from_surface(
                destinationSurface,
                null_mut(),
                destinationRect,
                sourceSurface,
                null_mut(),
                sourceRect,
                0xffff_ffffu32,
                0,
            ) != 0
            {
                anm_surface_release(destinationSurface);
                anm_surface_release(sourceSurface);
                return;
            }
            anm_surface_release(destinationSurface);
            anm_surface_release(sourceSurface);
        }
    }

    // AnmManager.cpp: AnmRenderManagerView::CaptureToSurface
    // (target 0x00448450)
    pub fn CaptureToSurface(
        &mut self,
        surfaceIndex: i32,
        sourceX: i32,
        sourceY: i32,
        sourceWidth: i32,
        sourceHeight: i32,
        destinationX: i32,
        destinationY: i32,
        destinationWidth: i32,
        destinationHeight: i32,
    ) {
        if surfaceIndex < 0 || surfaceIndex >= 32 {
            return;
        }
        let idx = surfaceIndex as usize;
        unsafe {
            let this = self as *mut AnmRenderManagerView;
            self.FlushVertexBuffer();
            if !(*this).surfaces[idx].is_null() {
                self.ReleaseSurface(surfaceIndex);
            }

            let sourceRect = D3d9RectView {
                left: sourceX,
                top: sourceY,
                right: sourceX + sourceWidth,
                bottom: sourceY + sourceHeight,
            };
            let destinationRect = D3d9RectView {
                left: destinationX,
                top: destinationY,
                right: destinationX + destinationWidth,
                bottom: destinationY + destinationHeight,
            };

            let supervisor =
                core::ptr::addr_of_mut!(crate::Main::g_MainSupervisorView);
            let device = (*supervisor).d3dDevice as *mut D3d9DeviceView;
            let backbufferFormat = (*supervisor).presentParameters.backBufferFormat;
            let backbuffer = anm_device_get_back_buffer(device);
            if backbuffer.is_null() {
                return;
            }

            (*this).surfaceInfo[idx].width = destinationWidth as u32;
            (*this).surfaceInfo[idx].height = destinationHeight as u32;
            if anm_device_create_render_target(
                device,
                (*this).surfaceInfo[idx].width,
                (*this).surfaceInfo[idx].height,
                backbufferFormat,
                0,
                0,
                1,
                core::ptr::addr_of_mut!((*this).surfaces[idx]),
            ) != 0
            {
                if anm_device_create_offscreen_plain_surface(
                    device,
                    (*this).surfaceInfo[idx].width,
                    (*this).surfaceInfo[idx].height,
                    backbufferFormat,
                    3,
                    core::ptr::addr_of_mut!((*this).surfaces[idx]),
                ) != 0
                {
                    anm_surface_release(backbuffer);
                    return;
                }
            }

            if anm_device_create_offscreen_plain_surface(
                device,
                (*this).surfaceInfo[idx].width,
                (*this).surfaceInfo[idx].height,
                backbufferFormat,
                3,
                core::ptr::addr_of_mut!((*this).secondarySurfaces[idx]),
            ) != 0
            {
                anm_surface_release(backbuffer);
                return;
            }

            if anm_d3dx_load_surface_from_surface(
                (*this).surfaces[idx],
                null_mut(),
                &destinationRect,
                backbuffer,
                null_mut(),
                &sourceRect,
                0xffff_ffffu32,
                0,
            ) != 0
            {
                anm_surface_release(backbuffer);
                return;
            }
            let _ = anm_d3dx_load_surface_from_surface(
                (*this).secondarySurfaces[idx],
                null_mut(),
                null_mut(),
                (*this).surfaces[idx],
                null_mut(),
                null_mut(),
                0xffff_ffffu32,
                0,
            );
            anm_surface_release(backbuffer);
        }
    }

    // AnmManager.cpp: AnmRenderManagerView::DrawTextInner (target 0x004479D0)
    pub fn DrawTextInner(
        &mut self,
        texture: *mut D3d9TextureView,
        sprite: *mut AnmSpriteView,
        x: i32,
        mut textGlyphWidth: i32,
        color: u32,
        text: *const u8,
        useAlternateRenderer: i32,
    ) {
        if sprite.is_null() {
            return;
        }
        if textGlyphWidth <= 0 {
            textGlyphWidth = 17;
        } else if textGlyphWidth <= 8 {
            return;
        }
        unsafe {
            let rectangle = D3d9RectView {
                left: (*sprite).sourceX as i32,
                top: (*sprite).sourceY as i32,
                right: (*sprite).sourceRight as i32,
                bottom: (*sprite).sourceBottom as i32,
            };
            if useAlternateRenderer == 0 {
                crate::TextRenderer::TextHelperView::RenderTextToTexture(
                    &rectangle,
                    x,
                    textGlyphWidth,
                    color,
                    text,
                    texture,
                );
            } else {
                crate::TextRenderer::TextHelperView::RenderTextToTextureAlternate(
                    &rectangle,
                    x,
                    textGlyphWidth,
                    color,
                    text,
                    texture,
                );
            }
        }
    }

    // AnmManager.cpp: AnmRenderManagerView::DrawTextLeft (target 0x00447A50).
    // Variadic C++ format parameters are passed as a ready string.
    pub fn DrawTextLeft(&mut self, vm: *mut AnmVmView, color: u32, text: &str) {
        if vm.is_null() {
            return;
        }
        unsafe {
            let sprite = (*vm).loadedSprite;
            if sprite.is_null() {
                return;
            }
            let textGlyphWidth = (*vm).glyphWidth as i32;
            let mut bytes = text.as_bytes().to_vec();
            bytes.push(0);
            self.DrawTextInner(
                (*sprite).texture,
                sprite,
                0,
                textGlyphWidth,
                color,
                bytes.as_ptr(),
                (((*vm).textFlags360 >> 1) & 1) as i32,
            );
            (*vm).flags35C |= 1u32;
        }
    }

    // AnmManager.cpp: AnmRenderManagerView::DrawTextRight (target 0x00447AE0)
    pub fn DrawTextRight(&mut self, vm: *mut AnmVmView, color: u32, text: &str) {
        if vm.is_null() {
            return;
        }
        unsafe {
            let sprite = (*vm).loadedSprite;
            if sprite.is_null() {
                return;
            }
            let mut textGlyphWidth = (*vm).glyphWidth as i32;
            if textGlyphWidth <= 0 {
                textGlyphWidth = 17;
            }
            let len = text.as_bytes().len() as i32;
            let textX = ((*sprite).width
                - ((len * (textGlyphWidth - 1)) / 2) as f32) as i32;
            let mut bytes = text.as_bytes().to_vec();
            bytes.push(0);
            self.DrawTextInner(
                (*sprite).texture,
                sprite,
                textX,
                textGlyphWidth,
                color,
                bytes.as_ptr(),
                (((*vm).textFlags360 >> 1) & 1) as i32,
            );
            (*vm).flags35C |= 1u32;
        }
    }

    // AnmManager.cpp: AnmRenderManagerView::DrawTextCentered (target 0x00447BB0)
    pub fn DrawTextCentered(&mut self, vm: *mut AnmVmView, color: u32, text: &str) {
        if vm.is_null() {
            return;
        }
        unsafe {
            let sprite = (*vm).loadedSprite;
            if sprite.is_null() {
                return;
            }
            let textGlyphWidth = if (*vm).glyphWidth <= 0 {
                17
            } else {
                (*vm).glyphWidth as i32
            };
            let len = text.as_bytes().len() as i32;
            let textX = ((*sprite).width as i32) / 2
                - (len * (textGlyphWidth - 1)) / 4;
            let mut bytes = text.as_bytes().to_vec();
            bytes.push(0);
            self.DrawTextInner(
                (*sprite).texture,
                sprite,
                textX,
                textGlyphWidth,
                color,
                bytes.as_ptr(),
                (((*vm).textFlags360 >> 1) & 1) as i32,
            );
            (*vm).flags35C |= 1u32;
        }
    }
}

// ---------------------------------------------------------------------------
// AsciiManagerView (AnmManager.cpp targets 0x00401000..0x00401C90)
// ---------------------------------------------------------------------------

fn ascii_copy_text(dst: &mut [u8; 64], text: &str) {
    dst.fill(0);
    let bytes = text.as_bytes();
    let n = if bytes.len() < 64 { bytes.len() } else { 63 };
    dst[..n].copy_from_slice(&bytes[..n]);
}

unsafe fn AsciiManagerInitializeFail() -> i32 {
    // CP932: "data is corrupted" followed by CRLF (decoded to UTF-8).
    (*core::ptr::addr_of_mut!(crate::GameErrorContext::g_GameErrorContext))
        .Log("データが壊れています\r\n");
    -1
}

unsafe fn RemoveAnmChainElement(element: *mut crate::Chain::ChainElem) {
    if element.is_null() {
        return;
    }
    let chain = crate::Chain::g_Chain;
    if chain.is_null() {
        return;
    }
    let supervisor = core::ptr::addr_of_mut!(crate::Main::g_MainSupervisorView);
    crate::Platform::EnterCriticalSection(&mut (*supervisor).criticalSections[0]);
    (*supervisor).criticalSectionLockCounts[0] =
        (*supervisor).criticalSectionLockCounts[0].wrapping_add(1);
    (*chain).UnregisterElem(element);
    crate::Platform::LeaveCriticalSection(&mut (*supervisor).criticalSections[0]);
    (*supervisor).criticalSectionLockCounts[0] =
        (*supervisor).criticalSectionLockCounts[0].wrapping_sub(1);
}

unsafe extern "C" fn ascii_on_update_chain(arg: *mut c_void) -> i32 {
    AsciiManagerView::OnUpdate(arg as *mut AsciiManagerView)
}

unsafe extern "C" fn ascii_on_draw_low_priority_chain(arg: *mut c_void) -> i32 {
    AsciiManagerView::OnDrawLowPriority(arg as *mut AsciiManagerView)
}

unsafe extern "C" fn ascii_on_draw_high_priority_chain(arg: *mut c_void) -> i32 {
    AsciiManagerView::OnDrawHighPriority(arg as *mut AsciiManagerView)
}

// AnmManager.cpp: static __forceinline SetAsciiGlyphScale (0x00401760 region)
unsafe fn SetAsciiGlyphScale(glyph: *mut AnmVmView, x: f32, y: f32) {
    (*glyph).scaleX = x;
    (*glyph).scaleY = y;
    (*glyph).flags35C |= 8u32;
}

// AnmManager.cpp: static __forceinline SetAsciiGlyphSize
unsafe fn SetAsciiGlyphSize(glyph: *mut AnmVmView, width: f32, height: f32) {
    (*glyph).spriteWidth = width;
    (*glyph).spriteHeight = height;
    (*glyph).flags35C |= 8u32;
}

// AnmManager.cpp: static __forceinline SetAsciiViewport (CONFIGURE_ASCII_VIEWPORT)
unsafe fn SetAsciiViewport(index: i32) {
    // viewportIndex != 0 selects Main's first screen camera (backgroundCamera),
    // viewportIndex == 0 selects the gameplay camera; this is exactly
    // MainConfigureGameplayViewport(supervisor, cameraIndex).
    let cameraIndex = if index != 0 { 0 } else { 1 };
    crate::MainViewport::MainConfigureGameplayViewport(
        core::ptr::addr_of_mut!(crate::Main::g_MainSupervisorView),
        cameraIndex,
    );
}

impl AsciiManagerView {
    // AnmManager.cpp: AsciiManagerView::AsciiManagerView (target 0x00401000).
    // Mirrors the C++ construction over raw storage (memset + field setup).
    pub unsafe fn construct_at(this: *mut AsciiManagerView) {
        ptr::write_bytes(this as *mut u8, 0, core::mem::size_of::<AsciiManagerView>());
        (*this).flags004 |= 2u32;
        g_AsciiManagerView = this;
        (*this).color = 0xffff_ffffu32;
        (*this).scaleX = 1.0f32;
        (*this).scaleY = 1.0f32;
        (*this).unknown8984 = 0;
        (*this).spaceWidth = 9;
    }

    // AnmManager.cpp: AsciiManagerView::GetSize (target 0x00401C90)
    pub fn GetSize(&self) -> usize {
        core::mem::size_of::<AsciiManagerView>()
    }

    // AnmManager.cpp: AsciiManagerView::Initialize (target 0x00401440 region)
    pub fn Initialize(&mut self) -> i32 {
        unsafe {
            let this = self as *mut AsciiManagerView;
            let manager = g_AnmRenderManagerView;
            if manager.is_null() {
                return AsciiManagerInitializeFail();
            }

            (*this).asciiAnm = (*manager).PreloadAnm(2, "ascii.anm");
            if (*this).asciiAnm.is_null() {
                return AsciiManagerInitializeFail();
            }
            (*this).textAnm = (*manager).PreloadAnm(0, "text.anm");
            if (*this).textAnm.is_null() {
                return AsciiManagerInitializeFail();
            }
            (*this).captureAnm = (*manager).PreloadAnm(3, "capture.anm");
            if (*this).captureAnm.is_null() {
                return AsciiManagerInitializeFail();
            }

            let chain = crate::Chain::g_Chain;
            if !chain.is_null() {
                let element = crate::Chain::Chain::AllocElem(Some(ascii_on_update_chain));
                (*element).flags &= !2u32;
                (*element).arg = this as *mut c_void;
                (*chain).AddToCalcChain(element, 4);
                (*this).calcChainElement = element as *mut c_void;

                let element =
                    crate::Chain::Chain::AllocElem(Some(ascii_on_draw_low_priority_chain));
                (*element).arg = this as *mut c_void;
                (*element).flags &= !2u32;
                (*chain).AddToDrawChain(element, 0x30);
                (*this).drawChainElement0 = element as *mut c_void;

                let element =
                    crate::Chain::Chain::AllocElem(Some(ascii_on_draw_high_priority_chain));
                (*element).arg = this as *mut c_void;
                (*element).flags &= !2u32;
                (*chain).AddToDrawChain(element, 0x26);
                (*this).drawChainElement = element as *mut c_void;
            }

            let loaded = (*this).asciiAnm;
            let primary = &mut (*this).primaryVm014 as *mut AnmVmView;
            (*primary).Initialize();
            (*primary).anmFile = loaded;
            if !loaded.is_null() {
                (*loaded).SetSprite(primary, 0);
            }

            let secondary = &mut (*this).secondaryVm3C0 as *mut AnmVmView;
            (*secondary).Initialize();
            (*secondary).anmFile = loaded;
            if !loaded.is_null() {
                (*loaded).SetSprite(secondary, 0x62);
            }
            0
        }
    }

    // AnmManager.cpp: AsciiManagerView::ResetStrings (target 0x004014D0)
    pub fn ResetStrings(&mut self) -> i32 {
        self.numStrings = 0;
        self.numGuiStrings = 0;
        // The ASCII update counter advances as one native 32-bit word.
        let nextFrameBits = (self.frameCounter as u32).wrapping_add(1u32);
        self.frameCounter = nextFrameBits as i32;
        1
    }

    // AnmManager.cpp: AsciiManagerView::OnUpdate (target 0x004014F0)
    pub unsafe extern "system" fn OnUpdate(manager: *mut AsciiManagerView) -> i32 {
        if manager.is_null() {
            return 1;
        }
        (*manager).numStrings = 0;
        (*manager).numGuiStrings = 0;
        let nextFrameBits = ((*manager).frameCounter as u32).wrapping_add(1u32);
        (*manager).frameCounter = nextFrameBits as i32;
        1
    }

    // AnmManager.cpp: AsciiManagerView::OnDrawLowPriority (0x00401510)
    pub unsafe extern "system" fn OnDrawLowPriority(manager: *mut AsciiManagerView) -> i32 {
        AsciiManagerDrawStrings(manager)
    }

    // AnmManager.cpp: AsciiManagerView::OnDrawHighPriority (0x00401520)
    pub unsafe extern "system" fn OnDrawHighPriority(manager: *mut AsciiManagerView) -> i32 {
        AsciiManagerDrawGuiStrings(manager)
    }

    // AnmManager.cpp: AsciiManagerView::AddString (target 0x00401530)
    pub fn AddString(&mut self, position: *mut AnmFloat3View, text: &str) {
        if self.numStrings >= 256 {
            return;
        }
        let index = self.numStrings as usize;
        self.numStrings += 1;
        let nextString = &mut self.strings[index];
        ascii_copy_text(&mut nextString.text, text);
        nextString.position = if position.is_null() {
            AnmFloat3View::new()
        } else {
            unsafe { *position }
        };
        nextString.color = self.color;
        nextString.scaleX = self.scaleX;
        nextString.scaleY = self.scaleY;
        nextString.viewportIndex = self.viewportIndex;
        nextString.smallFont = 0;
        nextString.drawShadow = self.drawShadow;
    }

    // AnmManager.cpp: AsciiManagerView::AddGuiString (target 0x004015C0)
    pub fn AddGuiString(&mut self, position: *mut AnmFloat3View, text: &str) {
        if self.numGuiStrings >= 64 {
            return;
        }
        let index = self.numGuiStrings as usize;
        self.numGuiStrings += 1;
        let nextString = &mut self.guiStrings[index];
        ascii_copy_text(&mut nextString.text, text);
        nextString.position = if position.is_null() {
            AnmFloat3View::new()
        } else {
            unsafe { *position }
        };
        nextString.color = self.color;
        nextString.scaleX = self.scaleX;
        nextString.scaleY = self.scaleY;
        nextString.viewportIndex = self.viewportIndex;
        nextString.smallFont = 0;
    }

    // AnmManager.cpp: AsciiManagerView::AddFormatText (target 0x00401630).
    // Variadic formatter in C++; the Rust port receives the ready string.
    pub fn AddFormatText(&mut self, position: *mut AnmFloat3View, text: &str) {
        self.AddString(position, text);
    }

    // AnmManager.cpp: AsciiManagerView::AddSmallFormatText (0x00401690).
    pub fn AddSmallFormatText(&mut self, position: *mut AnmFloat3View, text: &str) {
        self.AddString(position, text);
        let index = self.numStrings.wrapping_sub(1);
        if index >= 0 && index < 256 {
            self.strings[index as usize].smallFont = 1;
        }
    }

    // AnmManager.cpp: AsciiManagerView::AddGuiFormatText (0x00401700).
    pub fn AddGuiFormatText(&mut self, position: *mut AnmFloat3View, text: &str) -> i32 {
        self.AddGuiString(position, text);
        text.len() as i32
    }
}

// AnmManager.cpp: AsciiManagerView::~AsciiManagerView (target 0x004010xxx)
impl Drop for AsciiManagerView {
    fn drop(&mut self) {
        unsafe {
            RemoveAnmChainElement(self.calcChainElement as *mut crate::Chain::ChainElem);
            RemoveAnmChainElement(self.drawChainElement0 as *mut crate::Chain::ChainElem);
            RemoveAnmChainElement(self.drawChainElement as *mut crate::Chain::ChainElem);

            let manager = g_AnmRenderManagerView;
            if !manager.is_null() {
                (*manager).ReleaseAnm(2);
                (*manager).ReleaseAnm(0);
                (*manager).ReleaseAnm(3);
            }
            g_AsciiManagerView = null_mut();
        }
    }
}

// AnmManager.cpp: AsciiManagerDrawStrings (target 0x00401760)
pub unsafe fn AsciiManagerDrawStrings(manager: *mut AsciiManagerView) -> i32 {
    if manager.is_null() {
        return 1;
    }
    let m = manager;
    let mut currentViewport = 1;
    (*m).primaryVm014.flags35C =
        ((*m).primaryVm014.flags35C & 0xffd7_ffffu32) | 0x0014_0001u32;

    let primary = &mut (*m).primaryVm014 as *mut AnmVmView;
    let mut index = 0i32;
    while index < (*m).numStrings {
        let string = &mut (*m).strings[index as usize] as *mut AsciiManagerStringView;
        (*primary).position = (*string).position;
        SetAsciiGlyphScale(primary, (*string).scaleX, (*string).scaleY);

        let mut spaceWidth: f32;
        let mut lineHeight: f32;
        if (*string).smallFont == 1 {
            spaceWidth = 7.0f32;
            lineHeight = 9.0f32;
        } else {
            spaceWidth = (*m).spaceWidth as f32 * (*string).scaleX;
            lineHeight = 14.0f32;
        }

        if currentViewport != (*string).viewportIndex {
            currentViewport = (*string).viewportIndex;
            let rm = g_AnmRenderManagerView;
            if !rm.is_null() {
                (*rm).FlushVertexBuffer();
            }
            SetAsciiViewport(currentViewport);
        }

        let mut ti = 0usize;
        while ti < 64 {
            let ch = (*string).text[ti];
            if ch == 0 {
                break;
            }
            if ch == b'\n' {
                (*primary).position.y += lineHeight * (*string).scaleY;
                (*primary).position.x = (*string).position.x;
                ti += 1;
                continue;
            }
            if ch == b' ' {
                (*primary).position.x += spaceWidth;
            } else {
                let spriteIndex =
                    (*string).smallFont * 0x62 + (ch as i32) - (b' ' as i32);
                let asciiAnm = (*m).asciiAnm;
                if !asciiAnm.is_null() {
                    let sprite = (*asciiAnm).sprites.wrapping_offset(spriteIndex as isize);
                    (*primary).loadedSprite = sprite;
                    SetAsciiGlyphSize(primary, (*sprite).width, (*sprite).height);
                }
                if (*string).drawShadow != 0 {
                    let color = (*string).color;
                    (*primary).primaryColor = AnmColorView::from_value(color & 0xff00_0000u32);
                    (*primary).primaryColor.set_alpha(((color >> 24) as u8) / 2);
                    (*primary).position.x += 2.0f32;
                    (*primary).position.y += 2.0f32;
                    let rm = g_AnmRenderManagerView;
                    if !rm.is_null() {
                        (*rm).DrawNoRotation(primary);
                    }
                    (*primary).position.x -= 2.0f32;
                    (*primary).position.y -= 2.0f32;
                }
                (*primary).primaryColor = AnmColorView::from_value((*string).color);
                let rm = g_AnmRenderManagerView;
                if !rm.is_null() {
                    (*rm).DrawNoRotation(primary);
                }
                (*primary).position.x += spaceWidth;
            }
            ti += 1;
        }
        index += 1;
    }

    if currentViewport != 0 {
        let rm = g_AnmRenderManagerView;
        if !rm.is_null() {
            (*rm).FlushVertexBuffer();
        }
        SetAsciiViewport(0);
    }
    1
}

// AnmManager.cpp: AsciiManagerDrawGuiStrings (target 0x00401A50)
pub unsafe fn AsciiManagerDrawGuiStrings(manager: *mut AsciiManagerView) -> i32 {
    if manager.is_null() {
        return 1;
    }
    let m = manager;
    let mut currentViewport = 1;
    (*m).primaryVm014.flags35C =
        ((*m).primaryVm014.flags35C & 0xffd7_ffffu32) | 0x0014_0001u32;

    let primary = &mut (*m).primaryVm014 as *mut AnmVmView;
    let mut index = 0i32;
    while index < (*m).numGuiStrings {
        let string = &mut (*m).guiStrings[index as usize] as *mut AsciiManagerStringView;
        (*primary).position = (*string).position;
        SetAsciiGlyphScale(primary, (*string).scaleX, (*string).scaleY);
        let spaceWidth = (*m).spaceWidth as f32 * (*string).scaleX;

        if currentViewport != (*string).viewportIndex {
            currentViewport = (*string).viewportIndex;
            let rm = g_AnmRenderManagerView;
            if !rm.is_null() {
                (*rm).FlushVertexBuffer();
            }
            SetAsciiViewport(currentViewport);
        }

        let mut ti = 0usize;
        while ti < 64 {
            let ch = (*string).text[ti];
            if ch == 0 {
                break;
            }
            if ch == b'\n' {
                (*primary).position.y += (*string).scaleY * 14.0f32;
                (*primary).position.x = (*string).position.x;
                ti += 1;
                continue;
            }
            if ch == b' ' {
                (*primary).position.x += spaceWidth;
            } else {
                let spriteIndex = (ch as i32) - (b' ' as i32);
                let asciiAnm = (*m).asciiAnm;
                if !asciiAnm.is_null() {
                    let sprite = (*asciiAnm).sprites.wrapping_offset(spriteIndex as isize);
                    (*primary).loadedSprite = sprite;
                }
                (*primary).primaryColor = AnmColorView::from_value((*string).color);
                let rm = g_AnmRenderManagerView;
                if !rm.is_null() {
                    if (*primary).scaleX != 1.0f32 {
                        (*rm).DrawNoRotationNoRound(primary);
                    } else {
                        (*rm).DrawNoRotation(primary);
                    }
                }
                (*primary).position.x += spaceWidth;
            }
            ti += 1;
        }
        index += 1;
    }

    if currentViewport != 0 {
        let rm = g_AnmRenderManagerView;
        if !rm.is_null() {
            (*rm).FlushVertexBuffer();
        }
        SetAsciiViewport(0);
    }
    1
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

#[cfg(test)]
mod draw_path_tests {
    use super::*;
    use crate::Platform::g_PlatformTestLock;

    fn lock() -> std::sync::MutexGuard<'static, ()> {
        g_PlatformTestLock
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    #[test]
    fn mix_color_and_translate_rotation() {
        assert_eq!(MixAnmColor(0, 0), 0);
        assert_eq!(MixAnmColor(128, 64), 64);
        assert_eq!(MixAnmColor(127, 128), 127);
        // Saturates at 255 when the 7-bit normalized product overflows a byte.
        assert_eq!(MixAnmColor(255, 255), 255);

        let mut vertex = AnmRenderVertexView::ZERO;
        TranslateRotation(&mut vertex, 1.0, 0.0, 0.0, 1.0, 10.0, 20.0);
        assert_eq!(vertex.x, 11.0);
        assert_eq!(vertex.y, 20.0);
        let mut vertex = AnmRenderVertexView::ZERO;
        TranslateRotation(&mut vertex, 0.0, 1.0, 1.0, 0.0, 5.0, 7.0);
        assert_eq!(vertex.x, 4.0); // 0*0 - 1*1 + 5
        assert_eq!(vertex.y, 7.0);
    }

    #[test]
    fn d3dx_math_helpers_match_standard_formulas() {
        let halfPi = core::f32::consts::FRAC_PI_2;
        let rz = d3dx_matrix_rotation_z(halfPi);
        assert!(rz.values[0].abs() < 1e-6);
        assert!((rz.values[1] - 1.0).abs() < 1e-6);
        assert!((rz.values[4] + 1.0).abs() < 1e-6);
        assert!(rz.values[5].abs() < 1e-6);
        assert_eq!(rz.values[10], 1.0);
        assert_eq!(rz.values[15], 1.0);

        let rx = d3dx_matrix_rotation_x(halfPi);
        assert_eq!(rx.values[0], 1.0);
        assert!((rx.values[6] - 1.0).abs() < 1e-6);
        assert!((rx.values[9] + 1.0).abs() < 1e-6);
        assert!(rx.values[5].abs() < 1e-6);
        assert!(rx.values[10].abs() < 1e-6);

        let ry = d3dx_matrix_rotation_y(halfPi);
        assert!(ry.values[0].abs() < 1e-6);
        assert!((ry.values[2] + 1.0).abs() < 1e-6);
        assert!((ry.values[8] - 1.0).abs() < 1e-6);
        assert!(ry.values[10].abs() < 1e-6);
        assert_eq!(ry.values[5], 1.0);

        let mut identity = AnmMatrixView::new();
        identity.SetIdentity();
        let product = d3dx_matrix_multiply(&identity, &rz);
        for i in 0..16 {
            assert!((product.values[i] - rz.values[i]).abs() < 1e-6);
        }

        let v = AnmFloat4View::from_xyzw(1.0, 0.0, 0.0, 0.0);
        let t = d3dx_vec4_transform(&v, &rz);
        assert!(t.x.abs() < 1e-6);
        assert!((t.y - 1.0).abs() < 1e-6);
        assert_eq!(t.z, 0.0);
        assert_eq!(t.w, 0.0);

        let viewport = AnmViewportView {
            x: 10,
            y: 20,
            width: 100,
            height: 200,
            minZ: 0.0,
            maxZ: 1.0,
        };
        let p = AnmFloat3View::from_xyz(0.0, 0.0, 0.5);
        let projected = d3dx_vec3_project(&p, &viewport, &identity, &identity, &identity);
        assert_eq!(projected.x, 60.0);
        assert_eq!(projected.y, 120.0);
        assert_eq!(projected.z, 0.5);
    }

    #[test]
    fn draw_no_rotation_rounds_quad_and_queues_sprite_without_device() {
        let _guard = lock();
        unsafe {
            let prev_manager = g_AnmRenderManagerView;
            let prev_device = g_Direct3DDevice;
            let prev_viewport = g_AnmViewportOwner;
            let prev_quad = g_AnmQuadVertices;
            g_Direct3DDevice = null_mut();
            g_AnmViewportOwner = null_mut();

            let layout = std::alloc::Layout::new::<AnmRenderManagerView>();
            let manager_ptr =
                std::alloc::alloc_zeroed(layout) as *mut AnmRenderManagerView;
            assert!(!manager_ptr.is_null());
            (*manager_ptr).ClearVertexBuffer();
            g_AnmRenderManagerView = manager_ptr;

            let mut vm: AnmVmView = core::mem::zeroed();
            vm.activeSpriteIndex = -1;
            vm.flags35C = 1 | 2; // visible, drawEnabled; renderMode 0
            vm.set_renderStateB(1);
            vm.position = AnmFloat3View::from_xyz(100.0, 50.0, 0.0);
            vm.spriteWidth = 10.0;
            vm.spriteHeight = 20.0;
            vm.scaleX = 1.0;
            vm.scaleY = 1.0;
            vm.primaryColor = AnmColorView::from_value(0xff11_2233);
            vm.uvScrollX = 0.01;
            vm.uvScrollY = 0.02;

            let mut sprite: AnmSpriteView = core::mem::zeroed();
            sprite.uStart = 0.25;
            sprite.uEnd = 0.75;
            sprite.vStart = 0.10;
            sprite.vEnd = 0.60;
            sprite.width = 10.0;
            sprite.height = 20.0;
            vm.loadedSprite = &mut sprite as *mut AnmSpriteView;

            let result = (*manager_ptr).Draw(&mut vm as *mut AnmVmView);
            assert_eq!(result, 0);

            let q = g_AnmQuadVertices.as_ptr();
            assert_eq!((*q.add(0)).x, 104.5);
            assert_eq!((*q.add(0)).y, 49.5);
            assert_eq!((*q.add(1)).x, 94.5);
            assert_eq!((*q.add(2)).y, 69.5);
            assert!(((*q.add(0)).uv.x - 0.26).abs() < 1e-6);
            assert!(((*q.add(1)).uv.x - 0.76).abs() < 1e-6);
            assert!(((*q.add(0)).uv.y - 0.12).abs() < 1e-6);
            assert!(((*q.add(2)).uv.y - 0.62).abs() < 1e-6);
            assert_eq!((*q.add(0)).diffuse.raw(), 0xff11_2233);
            assert_eq!((*q.add(3)).diffuse.raw(), 0xff11_2233);

            assert_eq!((*manager_ptr).spritesToDraw, 1);
            assert_eq!((*manager_ptr).currentVertexShader, 1);
            let base = (*manager_ptr).vertexBuffer.as_mut_ptr();
            assert_eq!((*manager_ptr).vertexBufferEnd, base.add(6));
            assert_eq!((*base).x, 104.5);
            assert_eq!((*base.add(1)).x, 94.5);
            assert_eq!((*base.add(2)).x, 104.5);
            assert_eq!((*base.add(3)).x, 94.5);
            assert_eq!((*base.add(4)).x, 104.5);
            assert_eq!((*base.add(5)).x, 94.5);
            assert_eq!((*base.add(5)).y, 69.5);

            g_AnmRenderManagerView = prev_manager;
            g_Direct3DDevice = prev_device;
            g_AnmViewportOwner = prev_viewport;
            g_AnmQuadVertices = prev_quad;
            std::alloc::dealloc(manager_ptr as *mut u8, layout);
        }
    }

    #[test]
    fn draw_rejects_invisible_disabled_and_transparent_vms() {
        let _guard = lock();
        unsafe {
            let layout = std::alloc::Layout::new::<AnmRenderManagerView>();
            let manager_ptr =
                std::alloc::alloc_zeroed(layout) as *mut AnmRenderManagerView;
            assert!(!manager_ptr.is_null());
            let mut vm: AnmVmView = core::mem::zeroed();
            vm.activeSpriteIndex = -1;

            // visible == 0
            vm.flags35C = 0;
            assert_eq!((*manager_ptr).Draw(&mut vm as *mut AnmVmView), -1);
            // visible == 1, drawEnabled == 0
            vm.flags35C = 1;
            assert_eq!((*manager_ptr).Draw(&mut vm as *mut AnmVmView), -1);
            // visible + drawEnabled, primaryColor alpha == 0
            vm.flags35C = 3;
            vm.primaryColor = AnmColorView::from_value(0x00ff_ffff);
            assert_eq!((*manager_ptr).Draw(&mut vm as *mut AnmVmView), -1);

            std::alloc::dealloc(manager_ptr as *mut u8, layout);
        }
    }
}

#[cfg(test)]
mod anm_loading_tests {
    use super::*;
    use crate::PbgArchive::{
        g_MainPbgArchive, g_PbgDecryptProfiles, PbgArchive, PbgArchiveEntry,
    };
    use crate::PbgFile::IPbgFile;
    use crate::Platform::g_PlatformTestLock;
    use crate::ResFile::CMemoryPbgFile;

    fn lock() -> std::sync::MutexGuard<'static, ()> {
        g_PlatformTestLock
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    fn put_i32(buf: &mut [u8], offset: usize, value: i32) {
        buf[offset..offset + 4].copy_from_slice(&value.to_le_bytes());
    }

    fn put_u32(buf: &mut [u8], offset: usize, value: u32) {
        buf[offset..offset + 4].copy_from_slice(&value.to_le_bytes());
    }

    fn put_f32(buf: &mut [u8], offset: usize, value: f32) {
        buf[offset..offset + 4].copy_from_slice(&value.to_le_bytes());
    }

    // One version-4 raw ANM entry with an embedded-style "@gen" texture name,
    // one 32x32 sprite and one END script.
    fn build_synthetic_anm() -> Vec<u8> {
        let mut buf = vec![0u8; 0xA0];
        put_i32(&mut buf, 0x00, 1); // numSprites
        put_i32(&mut buf, 0x04, 1); // numScripts
        put_u32(&mut buf, 0x08, 0); // textureIndex
        put_i32(&mut buf, 0x0C, 32); // width
        put_i32(&mut buf, 0x10, 32); // height
        put_i32(&mut buf, 0x14, 0); // format
        put_u32(&mut buf, 0x18, 0); // colorKey
        put_u32(&mut buf, 0x1C, 0x4C); // nameOffset
        put_u32(&mut buf, 0x20, 0); // spriteIndexOffset
        put_u32(&mut buf, 0x24, 0); // mipmapNameOffset
        put_u32(&mut buf, 0x28, 4); // version
        put_u32(&mut buf, 0x2C, 0); // priority
        put_u32(&mut buf, 0x30, 0); // textureOffset
        buf[0x34] = 0; // hasData
        put_u32(&mut buf, 0x38, 0); // nextOffset
        put_u32(&mut buf, 0x3C, 0); // reserved
        put_u32(&mut buf, 0x40, 0x80); // sprite offset table[0]
        put_u32(&mut buf, 0x44, 0); // script pair[0]
        put_u32(&mut buf, 0x48, 0x94); // script pair[1] (script offset)
        buf[0x4C..0x51].copy_from_slice(b"@gen\0");
        // AnmRawSpriteView at 0x80.
        put_u32(&mut buf, 0x80, 0); // id
        put_f32(&mut buf, 0x84, 0.0); // x
        put_f32(&mut buf, 0x88, 0.0); // y
        put_f32(&mut buf, 0x8C, 32.0); // width
        put_f32(&mut buf, 0x90, 32.0); // height
        // AnmRawInstructionView at 0x94 (ANM_OP_END).
        buf[0x94..0x96].copy_from_slice(&(-1i16).to_le_bytes());
        buf[0x96..0x98].copy_from_slice(&8u16.to_le_bytes());
        buf[0x98..0x9A].copy_from_slice(&0i16.to_le_bytes());
        buf[0x9A..0x9C].copy_from_slice(&0u16.to_le_bytes());
        buf
    }

    #[test]
    fn normalize_anm_texture_format_table_and_hardware_override() {
        let _guard = lock();
        unsafe {
            assert_eq!(g_AnmTextureFormats, [0, 21, 25, 23, 20, 26]);
            assert_eq!(g_AnmTextureBytesPerPixel, [4, 4, 2, 2, 3, 2]);
            let saved = g_AnmHardwareFlags;
            g_AnmHardwareFlags = 0;
            assert_eq!(NormalizeAnmTextureFormat(0), 0);
            assert_eq!(NormalizeAnmTextureFormat(4), 4);
            g_AnmHardwareFlags = 1;
            assert_eq!(NormalizeAnmTextureFormat(0), 5); // FMT_UNKNOWN
            assert_eq!(NormalizeAnmTextureFormat(1), 5); // FMT_A8R8G8B8
            assert_eq!(NormalizeAnmTextureFormat(2), 2); // FMT_A1R5G5B5
            assert_eq!(NormalizeAnmTextureFormat(3), 3);
            assert_eq!(NormalizeAnmTextureFormat(4), 3); // device format 20
            assert_eq!(NormalizeAnmTextureFormat(5), 5);
            g_AnmHardwareFlags = saved;
        }
    }

    #[test]
    fn loaded_view_ctor_and_load_sprite_uvs() {
        let mut loaded = AnmLoadedView::new();
        assert_eq!(loaded.anmFileIndex, 0);
        assert!(loaded.rawData.is_null());
        assert_eq!(loaded.totalEntries, 0);
        assert!(loaded.sprites.is_null());

        let mut sprites: [AnmSpriteView; 2] = unsafe { core::mem::zeroed() };
        loaded.sprites = sprites.as_mut_ptr();
        loaded.totalSprites = 2;
        let mut sprite: AnmSpriteView = unsafe { core::mem::zeroed() };
        sprite.horizontalScale = 2.0;
        sprite.verticalScale = 0.5;
        sprite.sourceX = 4.0;
        sprite.sourceY = 8.0;
        sprite.sourceRight = 36.0;
        sprite.sourceBottom = 24.0;
        sprite.textureWidth = 256.0;
        sprite.textureHeight = 128.0;

        loaded.LoadSprite(1, &sprite);
        let s = &sprites[1];
        assert_eq!(s.sourceX, 4.0);
        assert_eq!(s.sourceRight, 36.0);
        assert_eq!(s.uStart, 4.0 / 256.0);
        assert_eq!(s.uEnd, 36.0 / 256.0);
        assert_eq!(s.vStart, 8.0 / 128.0);
        assert_eq!(s.vEnd, 24.0 / 128.0);
        assert_eq!(s.width, 16.0);
        assert_eq!(s.height, 32.0);
        assert_eq!(s.textureWidth, 256.0);
        assert_eq!(s.textureHeight, 128.0);
    }

    #[test]
    fn manager_constructor_initializes_fields_and_pool() {
        let _guard = lock();
        unsafe {
            let savedManager = g_AnmRenderManagerView;
            let savedDevice = g_Direct3DDevice;
            let savedChain = crate::Chain::g_Chain;
            let savedQuad = g_AnmQuadVertices;
            let savedNoDiffuse = g_AnmQuadVerticesNoDiffuse;
            let savedBackground = g_AnmBackgroundQuadVertices;

            g_AnmRenderManagerView = null_mut();
            g_Direct3DDevice = null_mut();
            crate::Chain::g_Chain = null_mut();

            let manager = AnmRenderManagerView::new();
            assert!(!manager.is_null());
            assert_eq!((*manager).captureSurfaceIndex, -1);
            assert_eq!((*manager).captureAnmIndex, -1);
            assert_eq!((*manager).currentTextureFactor, 1);
            assert_eq!((*manager).currentCameraMode, 0xff);
            assert_eq!((*manager).currentBlendMode, 0);
            assert!((*manager).quadVertexBuffer.is_null());
            assert!((*manager).primaryVmListHead.is_null());
            assert_eq!((*manager).nextVmId.value, 0);
            assert_eq!((*manager).vmPool[0].flagsLow16(), 7);
            assert_eq!((*manager).vmPool[0].scaleX, 1.0);
            assert_eq!((*manager).vmPool[0x0fff].flagsLow16(), 7);
            assert_eq!(g_AnmQuadVertices[0].rhw, 1.0);
            assert_eq!(g_AnmQuadVertices[3].uv.x, 1.0);
            assert_eq!(g_AnmQuadVertices[2].uv.y, 1.0);
            assert_eq!(g_AnmQuadVerticesNoDiffuse[0].rhw, 1.0);
            assert_eq!(g_AnmQuadVerticesNoDiffuse[2].v, 1.0);

            drop(Box::from_raw(manager));

            g_AnmQuadVertices = savedQuad;
            g_AnmQuadVerticesNoDiffuse = savedNoDiffuse;
            g_AnmBackgroundQuadVertices = savedBackground;
            crate::Chain::g_Chain = savedChain;
            g_Direct3DDevice = savedDevice;
            g_AnmRenderManagerView = savedManager;
        }
    }

    #[test]
    fn synthetic_anm_load_parses_tables_and_releases() {
        let _guard = lock();
        unsafe {
            let savedArchive = core::mem::replace(
                &mut *core::ptr::addr_of_mut!(g_MainPbgArchive),
                PbgArchive::new(),
            );
            let savedManager = g_AnmRenderManagerView;
            let savedDevice = g_Direct3DDevice;
            let savedHardware = g_AnmHardwareFlags;
            let savedStop = g_AnmPreloadStopRequested;
            let savedFatal = crate::GameErrorContext::g_GameErrorContext.m_Fatal;

            let plain = build_synthetic_anm();
            let len = plain.len();
            let mut checksum: u32 = 0;
            for b in b"test.anm" {
                checksum = checksum.wrapping_add(*b as u32);
            }
            let profile = g_PbgDecryptProfiles[(checksum % 8) as usize];
            let mut encrypted = plain.clone();
            crate::FileSystem::Encrypt(
                &mut encrypted,
                len as i32,
                profile.xorValue,
                profile.xorValueIncrement,
                profile.chunkSize,
                profile.maxBytes,
            );
            let mut archive = PbgArchive::new();
            archive.m_Entries = Some(vec![
                PbgArchiveEntry {
                    filename: Some("test.anm".to_string()),
                    dataOffset: 0,
                    decompressedSize: len as u32,
                    unconsumedMetadata: 0,
                },
                PbgArchiveEntry {
                    filename: None,
                    dataOffset: len as u32,
                    decompressedSize: 0,
                    unconsumedMetadata: 0,
                },
            ]);
            archive.m_NumOfEntries = 1;
            archive.m_FileAbstraction = Some(Box::new(CMemoryPbgFile {
                m_Size: len as u32,
                m_Current: 0,
                m_Data: Some(encrypted),
            }));
            *core::ptr::addr_of_mut!(g_MainPbgArchive) = archive;

            g_Direct3DDevice = null_mut();
            g_AnmHardwareFlags = 0;
            g_AnmPreloadStopRequested = 0;

            let layout = std::alloc::Layout::new::<AnmRenderManagerView>();
            let manager_ptr =
                std::alloc::alloc_zeroed(layout) as *mut AnmRenderManagerView;
            assert!(!manager_ptr.is_null());
            g_AnmRenderManagerView = manager_ptr;
            eprintln!("[anmtest] marker 1 before LoadAnm(5)");

            let loaded = (*manager_ptr).LoadAnm(5, "test.anm");
            eprintln!("[anmtest] marker 2 after LoadAnm(5)");
            assert!(!loaded.is_null());
            assert_eq!((*manager_ptr).loadedAnms[5], loaded);
            assert_eq!((*loaded).anmFileIndex, 5);
            let loadedPath = &(*loaded).path;
            assert_eq!(&loadedPath[..8], &b"test.anm"[..]);
            assert_eq!(loadedPath[8], 0);
            assert_eq!((*loaded).totalEntries, 1);
            assert_eq!((*loaded).totalSprites, 1);
            assert_eq!((*loaded).totalScripts, 1);
            assert_eq!((*loaded).pendingLoadCount, 0);
            assert!(!(*loaded).rawData.is_null());
            assert!(!(*loaded).textures.is_null());
            assert!(!(*loaded).sprites.is_null());
            assert!(!(*loaded).scripts.is_null());

            let entry = (*loaded).textures;
            assert!((*entry).texture.is_null());
            assert_eq!((*entry).bytesPerPixel, 4);
            let sprite = (*loaded).sprites;
            assert_eq!((*sprite).anmFileIndex, 5);
            assert_eq!((*sprite).horizontalScale, 1.0);
            assert_eq!((*sprite).verticalScale, 1.0);
            assert_eq!((*sprite).sourceX, 0.0);
            assert_eq!((*sprite).sourceRight, 32.0);
            assert_eq!((*sprite).uStart, 0.0);
            assert_eq!((*sprite).uEnd, 1.0);
            assert_eq!((*sprite).vStart, 0.0);
            assert_eq!((*sprite).vEnd, 1.0);
            assert_eq!((*sprite).width, 32.0);
            assert_eq!((*sprite).height, 32.0);
            let script = *(*loaded).scripts;
            let expectedScript =
                ((*loaded).rawData as *const u8).add(0x94) as *mut AnmRawInstructionView;
            assert_eq!(script, expectedScript);

            // PreloadAnm returns an existing slot immediately.
            eprintln!("[anmtest] marker 3 before PreloadAnm(5)");
            assert_eq!((*manager_ptr).PreloadAnm(5, "ignored.anm"), loaded);
            eprintln!("[anmtest] marker 4 before PreloadAnm(7)");

            // PreloadAnm on a free slot runs the synchronous web drain.
            let preloaded = (*manager_ptr).PreloadAnm(7, "test.anm");
            eprintln!("[anmtest] marker 5 after PreloadAnm(7)");
            assert!(!preloaded.is_null());
            assert_eq!((*preloaded).pendingLoadCount, 0);
            assert_eq!((*preloaded).totalSprites, 1);
            eprintln!("[anmtest] marker 6 before ReleaseAnm(7)");
            (*manager_ptr).ReleaseAnm(7);
            eprintln!("[anmtest] marker 7 after ReleaseAnm(7)");
            assert!((*manager_ptr).loadedAnms[7].is_null());

            // AnmLoadedView::Release clears its owned tables.
            let toRelease = (*manager_ptr).LoadAnm(6, "test.anm");
            eprintln!("[anmtest] marker 8 after LoadAnm(6)");
            assert!(!toRelease.is_null());
            (*toRelease).Release();
            eprintln!("[anmtest] marker 9 after toRelease.Release");
            assert!((*toRelease).rawData.is_null());
            assert!((*toRelease).textures.is_null());
            assert!((*toRelease).sprites.is_null());
            assert!((*toRelease).scripts.is_null());
            (*manager_ptr).loadedAnms[6] = null_mut();
            eprintln!("[anmtest] marker 10 before drop(toRelease)");
            drop(Box::from_raw(toRelease));
            eprintln!("[anmtest] marker 11 before ReleaseAnm(5)");

            (*manager_ptr).ReleaseAnm(5);
            eprintln!("[anmtest] marker 12 after ReleaseAnm(5)");
            assert!((*manager_ptr).loadedAnms[5].is_null());

            // ServicePreloadedAnms release branch null-guards the observed
            // target write through the cleared slot.
            let pending = Box::into_raw(Box::new(AnmLoadedView::new()));
            (*pending).releasePending = 1;
            (*manager_ptr).loadedAnms[3] = pending;
            eprintln!("[anmtest] marker 13 before ServicePreloadedAnms");
            assert_eq!(ServicePreloadedAnms(&mut *manager_ptr), 0);
            eprintln!("[anmtest] marker 14 after ServicePreloadedAnms");
            assert!((*manager_ptr).loadedAnms[3].is_null());

            // Null-safe surface/texture helpers on an empty manager.
            eprintln!("[anmtest] marker 15 before ReleaseSurface");
            (*manager_ptr).ReleaseSurface(0);
            eprintln!("[anmtest] marker 16 before ApplyTextureAlphaBleed");
            (*manager_ptr).ApplyTextureAlphaBleed(null_mut());
            eprintln!("[anmtest] marker 17 done");

            g_AnmRenderManagerView = savedManager;
            g_Direct3DDevice = savedDevice;
            g_AnmHardwareFlags = savedHardware;
            g_AnmPreloadStopRequested = savedStop;
            crate::GameErrorContext::g_GameErrorContext.m_Fatal = savedFatal;
            *core::ptr::addr_of_mut!(g_MainPbgArchive) = savedArchive;
            std::alloc::dealloc(manager_ptr as *mut u8, layout);
        }
    }
}
