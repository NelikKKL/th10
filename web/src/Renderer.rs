// Renderer.rs — self-contained software (CPU) D3D9-compatible renderer.
//
// Replaces the Direct3D 9 device used by the original binary with a 640x480
// RGBA8 backbuffer (top-down, row 0 = top) plus COM-like objects whose vtable
// layout matches `D3d9View.hpp` and `Main.hpp`:
//   - IDirect3D9 factory (`Renderer::create_interface`, `Renderer::Direct3DCreate9`)
//   - IDirect3DDevice9 (the union of the D3d9View + Main device vtables)
//   - IDirect3DVertexBuffer9
//   - IDirect3DTexture9 / IDirect3DSurface9
//
// Rendering is fixed-function D3D9: FVF XYZ / XYZRHW, world/view/projection
// transforms (row-vector * row-major matrix, as in D3DX), viewport, clip,
// z-buffer, perspective-correct texturing with wrap/clamp/mirror addressing,
// point/linear filtering, texture stage state 0 (modulate / selectarg1 and a
// generic fallback), alpha test, fog, alpha blending (src alpha / inv src
// alpha, src alpha / one additive, generic factor fallback), scissor.
//
// Present forwards the backbuffer to `crate::Platform::present_frame` (native
// builds: no-op). D3DX texture/surface helpers (D3DXCreateTexture,
// D3DXCreateTextureFromFileInMemoryEx, D3DXLoadSurfaceFromMemory,
// D3DXLoadSurfaceFromFileInMemory, D3DXLoadSurfaceFromSurface) are implemented
// here and can be wired into AnmManager.rs / TextRenderer.rs by the caller.

use core::ffi::c_void;
use core::ptr::{null_mut, read_unaligned};

use crate::D3d9View::{
    D3d9Clear, D3d9ClearRectView, D3d9CreateOffscreenPlainSurface, D3d9CreateRenderTarget,
    D3d9CreateVertexBuffer, D3d9DeviceView, D3d9DrawPrimitive, D3d9DrawPrimitiveUp,
    D3d9GetBackBuffer, D3d9ImageInfoView, D3d9LockedRectView, D3d9PointView, D3d9RectView,
    D3d9SetFvf, D3d9SetRenderState, D3d9SetSamplerState, D3d9SetStreamSource, D3d9SetTexture,
    D3d9SetTextureStageState, D3d9SetTransform, D3d9SetVertexShader, D3d9SetViewport,
    D3d9SurfaceDescriptionView, D3d9SurfaceView, D3d9SurfaceVtableView, D3d9TextureView,
    D3d9TextureVtableView, D3d9UpdateSurface, D3d9VertexBufferView, D3d9VertexBufferVtableView,
};
use crate::Main::{
    MainD3d9DeviceView, MainD3d9DisplayModeView, MainD3d9InterfaceView,
    MainD3d9InterfaceVtableView, MainD3d9PresentParametersView,
};

const NULL_PTR: *mut c_void = core::ptr::null_mut();

// ---------------------------------------------------------------------------
// D3D9 constants (local; the view header carries only the subset TH10 called
// directly).
// ---------------------------------------------------------------------------

const D3DFMT_UNKNOWN: u32 = 0;
const D3DFMT_R8G8B8: u32 = 20;
const D3DFMT_A8R8G8B8: u32 = 21;
const D3DFMT_X8R8G8B8: u32 = 22;
const D3DFMT_R5G6B5: u32 = 23;
const D3DFMT_X1R5G5B5: u32 = 24;
const D3DFMT_A1R5G5B5: u32 = 25;
const D3DFMT_A4R4G4B4: u32 = 26;
const D3DFMT_R3G3B2: u32 = 27;
const D3DFMT_A8: u32 = 28;
const D3DFMT_A8R3G3B2: u32 = 29;
const D3DFMT_X4R4G4B4: u32 = 30;

// Render states (D3DRENDERSTATETYPE)
const RS_ZENABLE: u32 = 7;
const RS_FILLMODE: u32 = 8;
const RS_SHADEMODE: u32 = 9;
const RS_ZWRITEENABLE: u32 = 14;
const RS_ALPHATESTENABLE: u32 = 15;
const RS_LASTPIXEL: u32 = 16;
const RS_SRCBLEND: u32 = 19;
const RS_DESTBLEND: u32 = 20;
const RS_CULLMODE: u32 = 22;
const RS_ZFUNC: u32 = 23;
const RS_ALPHAREF: u32 = 24;
const RS_ALPHAFUNC: u32 = 25;
const RS_DITHERENABLE: u32 = 26;
const RS_ALPHABLENDENABLE: u32 = 27;
const RS_FOGENABLE: u32 = 28;
const RS_SPECULARENABLE: u32 = 29;
const RS_FOGCOLOR: u32 = 34;
const RS_FOGTABLEMODE: u32 = 35;
const RS_FOGSTART: u32 = 36;
const RS_FOGEND: u32 = 37;
const RS_FOGDENSITY: u32 = 38;
const RS_STENCILENABLE: u32 = 52;
const RS_TEXTUREFACTOR: u32 = 60;
const RS_CLIPPING: u32 = 136;
const RS_LIGHTING: u32 = 137;
const RS_AMBIENT: u32 = 139;
const RS_FOGVERTEXMODE: u32 = 140;
const RS_COLORVERTEX: u32 = 141;
const RS_CLIPPLANEENABLE: u32 = 152;
const RS_POINTSIZE: u32 = 154;
const RS_POINTSPRITEENABLE: u32 = 156;
const RS_POINTSCALEENABLE: u32 = 157;
const RS_MULTISAMPLEANTIALIAS: u32 = 161;
const RS_COLORWRITEENABLE: u32 = 168;
const RS_BLENDOP: u32 = 171;
const RS_SCISSORTESTENABLE: u32 = 174;
const RS_SRGBWRITEENABLE: u32 = 194;
const RS_SEPARATEALPHABLENDENABLE: u32 = 206;
const RS_SRCBLENDALPHA: u32 = 207;
const RS_DESTBLENDALPHA: u32 = 208;
const RS_BLENDOPALPHA: u32 = 209;

// Blend factors / ops / comparisons
const BLEND_ZERO: u32 = 1;
const BLEND_ONE: u32 = 2;
const BLEND_SRCCOLOR: u32 = 3;
const BLEND_INVSRCCOLOR: u32 = 4;
const BLEND_SRCALPHA: u32 = 5;
const BLEND_INVSRCALPHA: u32 = 6;
const BLEND_DESTALPHA: u32 = 7;
const BLEND_INVDESTALPHA: u32 = 8;
const BLEND_DESTCOLOR: u32 = 9;
const BLEND_INVDESTCOLOR: u32 = 10;
const BLEND_SRCALPHASAT: u32 = 11;
const BLEND_BOTHSRCALPHA: u32 = 12;
const BLEND_BOTHINVSRCALPHA: u32 = 13;
const BLEND_BLENDFACTOR: u32 = 14;
const BLEND_INVBLENDFACTOR: u32 = 15;

const BLENDOP_ADD: u32 = 1;
const BLENDOP_SUBTRACT: u32 = 2;
const BLENDOP_REVSUBTRACT: u32 = 3;
const BLENDOP_MIN: u32 = 4;
const BLENDOP_MAX: u32 = 5;

const CMP_NEVER: u32 = 1;
const CMP_LESS: u32 = 2;
const CMP_EQUAL: u32 = 3;
const CMP_LESSEQUAL: u32 = 4;
const CMP_GREATER: u32 = 5;
const CMP_NOTEQUAL: u32 = 6;
const CMP_GREATEREQUAL: u32 = 7;

const CULL_NONE: u32 = 1;
const CULL_CW: u32 = 2;
const CULL_CCW: u32 = 3;

// Texture stage states
const TSS_COLOROP: u32 = 1;
const TSS_COLORARG1: u32 = 2;
const TSS_COLORARG2: u32 = 3;
const TSS_ALPHAOP: u32 = 4;
const TSS_ALPHAARG1: u32 = 5;
const TSS_ALPHAARG2: u32 = 6;
const TSS_TEXCOORDINDEX: u32 = 11;
const TSS_TEXTURETRANSFORMFLAGS: u32 = 24;
const TSS_COLORARG0: u32 = 26;
const TSS_ALPHAARG0: u32 = 27;
const TSS_RESULTARG: u32 = 28;

// Texture ops
const TOP_DISABLE: u32 = 1;
const TOP_SELECTARG1: u32 = 2;
const TOP_SELECTARG2: u32 = 3;
const TOP_MODULATE: u32 = 4;
const TOP_MODULATE2X: u32 = 5;
const TOP_MODULATE4X: u32 = 6;
const TOP_ADD: u32 = 7;
const TOP_ADDSIGNED: u32 = 8;
const TOP_ADDSIGNED2X: u32 = 9;
const TOP_SUBTRACT: u32 = 10;
const TOP_ADDSMOOTH: u32 = 11;
const TOP_BLENDDIFFUSEALPHA: u32 = 12;
const TOP_BLENDTEXTUREALPHA: u32 = 13;
const TOP_BLENDFACTORALPHA: u32 = 14;
const TOP_BLENDTEXTUREALPHAPM: u32 = 15;
const TOP_BLENDCURRENTALPHA: u32 = 16;

const TA_DIFFUSE: u32 = 0;
const TA_CURRENT: u32 = 1;
const TA_TEXTURE: u32 = 2;
const TA_TFACTOR: u32 = 3;
const TA_SPECULAR: u32 = 4;
const TA_TEMP: u32 = 5;
const TA_CONSTANT: u32 = 6;
const TA_COMPLEMENT: u32 = 0x10;
const TA_ALPHA: u32 = 0x20;
const TA_ALPHAREPLICATE: u32 = 0x40;

// Sampler states / texture address / filters
const SAMP_ADDRESSU: u32 = 1;
const SAMP_ADDRESSV: u32 = 2;
const SAMP_ADDRESSW: u32 = 3;
const SAMP_MAGFILTER: u32 = 5;
const SAMP_MINFILTER: u32 = 6;
const SAMP_MIPFILTER: u32 = 7;

const TADDR_WRAP: u32 = 1;
const TADDR_MIRROR: u32 = 2;
const TADDR_CLAMP: u32 = 3;
const TADDR_BORDER: u32 = 4;
const TADDR_MIRRORONCE: u32 = 5;

// Transforms
const TS_VIEW: u32 = 2;
const TS_PROJECTION: u32 = 3;
const TS_TEXTURE0: u32 = 16;
const TS_WORLD: u32 = 256;

// Clear flags
const CLEAR_TARGET: u32 = 1;
const CLEAR_ZBUFFER: u32 = 2;

// Primitive types
const PT_POINTLIST: u32 = 1;
const PT_LINELIST: u32 = 2;
const PT_LINESTRIP: u32 = 3;
const PT_TRIANGLELIST: u32 = 4;
const PT_TRIANGLESTRIP: u32 = 5;
const PT_TRIANGLEFAN: u32 = 6;

// FVF bits
const FVF_XYZ: u32 = 0x002;
const FVF_XYZRHW: u32 = 0x004;
const FVF_NORMAL: u32 = 0x010;
const FVF_PSIZE: u32 = 0x020;
const FVF_DIFFUSE: u32 = 0x040;
const FVF_SPECULAR: u32 = 0x080;

// D3DX filter bits
const D3DX_FILTER_LINEAR: u32 = 4;
const D3DX_FILTER_TRIANGLE: u32 = 8;
const D3DX_FILTER_BOX: u32 = 16;

// ---------------------------------------------------------------------------
// Sync wrapper for static vtables (raw pointers inside are immutable).
// ---------------------------------------------------------------------------

#[repr(transparent)]
pub struct VtableCell<T>(pub T);
unsafe impl<T> Sync for VtableCell<T> {}

// ---------------------------------------------------------------------------
// Fixed-size matrix helpers (row-major, vector * matrix convention).
// ---------------------------------------------------------------------------

type Mat4 = [f32; 16];

const MAT4_IDENTITY: Mat4 = [
    1.0, 0.0, 0.0, 0.0, //
    0.0, 1.0, 0.0, 0.0, //
    0.0, 0.0, 1.0, 0.0, //
    0.0, 0.0, 0.0, 1.0,
];

fn mat4_mul(a: &Mat4, b: &Mat4) -> Mat4 {
    let mut out = [0.0f32; 16];
    let mut r = 0usize;
    while r < 4 {
        let mut c = 0usize;
        while c < 4 {
            out[r * 4 + c] = a[r * 4] * b[c]
                + a[r * 4 + 1] * b[4 + c]
                + a[r * 4 + 2] * b[8 + c]
                + a[r * 4 + 3] * b[12 + c];
            c += 1;
        }
        r += 1;
    }
    out
}

#[inline]
fn read_f32_unaligned(base: *const u8, offset: usize) -> f32 {
    unsafe { read_unaligned(base.add(offset) as *const f32) }
}

#[inline]
fn read_u32_unaligned(base: *const u8, offset: usize) -> u32 {
    unsafe { read_unaligned(base.add(offset) as *const u32) }
}

// ---------------------------------------------------------------------------
// Renderer state
// ---------------------------------------------------------------------------

#[derive(Clone, Copy)]
pub struct RenderState {
    pub zenable: u32,
    pub fillmode: u32,
    pub zwriteenable: u32,
    pub alphatestenable: u32,
    pub srcblend: u32,
    pub destblend: u32,
    pub cullmode: u32,
    pub zfunc: u32,
    pub alpharef: u32,
    pub alphafunc: u32,
    pub alphablendenable: u32,
    pub fogenable: u32,
    pub fogcolor: u32,
    pub fogtablemode: u32,
    pub fogstart: f32,
    pub fogend: f32,
    pub fogdensity: f32,
    pub fogvertexmode: u32,
    pub lighting: u32,
    pub colorwriteenable: u32,
    pub scissortestenable: u32,
    pub blendop: u32,
    pub separatealphablendenable: u32,
    pub srcblendalpha: u32,
    pub destblendalpha: u32,
    pub blendopalpha: u32,
    pub texturefactor: u32,
    pub pointsize: f32,
}

impl RenderState {
    pub const fn new() -> Self {
        Self {
            zenable: 0,
            fillmode: 3, // SOLID
            zwriteenable: 1,
            alphatestenable: 0,
            srcblend: BLEND_ONE,
            destblend: BLEND_ZERO,
            cullmode: CULL_CCW,
            zfunc: CMP_LESSEQUAL,
            alpharef: 0,
            alphafunc: 8, // ALWAYS
            alphablendenable: 0,
            fogenable: 0,
            fogcolor: 0,
            fogtablemode: 0,
            fogstart: 0.0,
            fogend: 1.0,
            fogdensity: 1.0,
            fogvertexmode: 0,
            lighting: 1,
            colorwriteenable: 0xF,
            scissortestenable: 0,
            blendop: BLENDOP_ADD,
            separatealphablendenable: 0,
            srcblendalpha: BLEND_ONE,
            destblendalpha: BLEND_ZERO,
            blendopalpha: BLENDOP_ADD,
            texturefactor: 0xFFFF_FFFF,
            pointsize: 1.0,
        }
    }
}

#[derive(Clone, Copy)]
pub struct TextureStageState {
    pub colorop: u32,
    pub colorarg1: u32,
    pub colorarg2: u32,
    pub alphaop: u32,
    pub alphaarg1: u32,
    pub alphaarg2: u32,
    pub texcoordindex: u32,
    pub texturetransformflags: u32,
    pub colorarg0: u32,
    pub alphaarg0: u32,
    pub resultarg: u32,
}

impl TextureStageState {
    pub const fn new() -> Self {
        Self {
            colorop: TOP_MODULATE,
            colorarg1: TA_TEXTURE,
            colorarg2: TA_CURRENT,
            alphaop: TOP_SELECTARG1,
            alphaarg1: TA_TEXTURE,
            alphaarg2: TA_CURRENT,
            texcoordindex: 0,
            texturetransformflags: 0,
            colorarg0: TA_CURRENT,
            alphaarg0: TA_CURRENT,
            resultarg: TA_CURRENT,
        }
    }
}

#[derive(Clone, Copy)]
pub struct SamplerState {
    pub address_u: u32,
    pub address_v: u32,
    pub address_w: u32,
    pub magfilter: u32,
    pub minfilter: u32,
    pub mipfilter: u32,
}

impl SamplerState {
    pub const fn new() -> Self {
        Self {
            address_u: TADDR_WRAP,
            address_v: TADDR_WRAP,
            address_w: TADDR_WRAP,
            magfilter: 2, // LINEAR
            minfilter: 2,
            mipfilter: 0, // NONE
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RendererViewport {
    pub x: u32,
    pub y: u32,
    pub width: u32,
    pub height: u32,
    pub min_z: f32,
    pub max_z: f32,
}

impl RendererViewport {
    pub const fn new(width: u32, height: u32) -> Self {
        Self {
            x: 0,
            y: 0,
            width,
            height,
            min_z: 0.0,
            max_z: 1.0,
        }
    }
}

// ---------------------------------------------------------------------------
// Heap objects with vtable pointer at offset 0 (COM-view compatible).
// ---------------------------------------------------------------------------

#[derive(Clone, Copy)]
pub enum SurfaceStorage {
    Owned,
    Backbuffer,
}

#[repr(C)]
pub struct RendererSurface {
    pub vtable: *mut D3d9SurfaceVtableView,
    pub refcount: u32,
    pub format: u32,
    pub width: u32,
    pub height: u32,
    pub pitch: i32,
    pub pool: u32,
    pub usage: u32,
    pub resource_type: u32,
    pub is_render_target: bool,
    pub owned_by_texture: bool,
    pub storage: SurfaceStorage,
    pub data: Vec<u8>,
    pub lock_data: Vec<u8>,
    pub locked: bool,
}

#[repr(C)]
pub struct RendererTexture {
    pub view: D3d9TextureView,
    pub refcount: u32,
    pub width: u32,
    pub height: u32,
    pub format: u32,
    pub levels: u32,
    pub pool: u32,
    pub priority: u32,
    pub surface: RendererSurface,
}

#[repr(C)]
pub struct RendererVertexBuffer {
    pub view: D3d9VertexBufferView,
    pub fvf: u32,
    pub data: Vec<u8>,
    pub locked: bool,
}

#[repr(C)]
pub struct RendererDevice {
    pub vtable: *mut RendererDeviceVtable,
    pub refcount: u32,
    pub backbuffer: *mut RendererSurface,
    pub in_scene: bool,
}

#[repr(C)]
pub struct RendererD3dInterface {
    pub view: MainD3d9InterfaceView,
    pub refcount: u32,
}

// ---------------------------------------------------------------------------
// Unified device vtable: exact D3D9 vtable slot layout so it is layout
// compatible with both `D3d9DeviceVtableView` and `MainD3d9DeviceVtableView`.
// ---------------------------------------------------------------------------

type DeviceFnVoid = Option<unsafe extern "system" fn(*mut D3d9DeviceView) -> i32>;
type DeviceFnCaps =
    Option<unsafe extern "system" fn(*mut D3d9DeviceView, *mut c_void) -> i32>;
type DeviceFnReset = Option<
    unsafe extern "system" fn(
        *mut D3d9DeviceView,
        *mut MainD3d9PresentParametersView,
    ) -> i32,
>;
type DeviceFnPresent = Option<
    unsafe extern "system" fn(
        *mut D3d9DeviceView,
        *const c_void,
        *const c_void,
        usize,
        *const c_void,
    ) -> i32,
>;
type DeviceFnGetViewport =
    Option<unsafe extern "system" fn(*mut D3d9DeviceView, *mut c_void) -> i32>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RendererDeviceVtable {
    pub QueryInterface: *mut c_void,                                          // 0x00
    pub AddRef: *mut c_void,                                                  // 0x04
    pub Release: Option<unsafe extern "system" fn(*mut c_void) -> u32>,       // 0x08
    pub TestCooperativeLevel: DeviceFnVoid,                                   // 0x0C
    pub slot010: *mut c_void,                                                 // 0x10
    pub Call014: DeviceFnVoid,                                                // 0x14
    pub slot018: *mut c_void,                                                 // 0x18
    pub GetDeviceCaps: DeviceFnCaps,                                          // 0x1C
    pub slots020To03C: [*mut c_void; 8],                                      // 0x20..0x3C
    pub Reset: DeviceFnReset,                                                 // 0x40
    pub Present: DeviceFnPresent,                                             // 0x44
    pub GetBackBuffer: D3d9GetBackBuffer,                                     // 0x48
    pub slots04CTo064: [*mut c_void; 7],                                      // 0x4C..0x64
    pub CreateVertexBuffer: D3d9CreateVertexBuffer,                           // 0x68
    pub slot06C: *mut c_void,                                                 // 0x6C
    pub CreateRenderTarget: D3d9CreateRenderTarget,                           // 0x70
    pub slot074: *mut c_void,                                                 // 0x74
    pub UpdateSurface: D3d9UpdateSurface,                                     // 0x78
    pub slots07CTo08C: [*mut c_void; 5],                                      // 0x7C..0x8C
    pub CreateOffscreenPlainSurface: D3d9CreateOffscreenPlainSurface,         // 0x90
    pub slots094To0A0: [*mut c_void; 4],                                      // 0x94..0xA0
    pub BeginScene: DeviceFnVoid,                                             // 0xA4
    pub EndScene: DeviceFnVoid,                                               // 0xA8
    pub Clear: D3d9Clear,                                                     // 0xAC
    pub SetTransform: D3d9SetTransform,                                       // 0xB0
    pub slots0B4To0B8: [*mut c_void; 2],                                      // 0xB4, 0xB8
    pub SetViewport: D3d9SetViewport,                                         // 0xBC
    pub GetViewport: DeviceFnGetViewport,                                     // 0xC0
    pub slots0C4To0E0: [*mut c_void; 8],                                      // 0xC4..0xE0
    pub SetRenderState: D3d9SetRenderState,                                   // 0xE4
    pub slots0E8To100: [*mut c_void; 7],                                      // 0xE8..0x100
    pub SetTexture: D3d9SetTexture,                                           // 0x104
    pub slot108: *mut c_void,                                                 // 0x108
    pub SetTextureStageState: D3d9SetTextureStageState,                       // 0x10C
    pub slot110: *mut c_void,                                                 // 0x110
    pub SetSamplerState: D3d9SetSamplerState,                                 // 0x114
    pub slots118To140: [*mut c_void; 11],                                     // 0x118..0x140
    pub DrawPrimitive: D3d9DrawPrimitive,                                     // 0x144
    pub slot148: *mut c_void,                                                 // 0x148
    pub DrawPrimitiveUP: D3d9DrawPrimitiveUp,                                 // 0x14C
    pub slots150To160: [*mut c_void; 5],                                      // 0x150..0x160
    pub SetFVF: D3d9SetFvf,                                                   // 0x164
    pub slots168To16C: [*mut c_void; 2],                                      // 0x168, 0x16C
    pub SetVertexShader: D3d9SetVertexShader,                                 // 0x170
    pub slots174To18C: [*mut c_void; 7],                                      // 0x174..0x18C
    pub SetStreamSource: D3d9SetStreamSource,                                 // 0x190
}

// ---------------------------------------------------------------------------
// Vertex/pixel pipeline helper types
// ---------------------------------------------------------------------------

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DrawVert {
    cx: f32,
    cy: f32,
    cz: f32,
    cw: f32,
    sx: f32,
    sy: f32,
    depth: f32,
    inv_w: f32,
    u: f32,
    v: f32,
    r: f32,
    g: f32,
    b: f32,
    a: f32,
    fog: f32,
}

impl DrawVert {
    const ZERO: Self = Self {
        cx: 0.0,
        cy: 0.0,
        cz: 0.0,
        cw: 0.0,
        sx: 0.0,
        sy: 0.0,
        depth: 0.0,
        inv_w: 1.0,
        u: 0.0,
        v: 0.0,
        r: 255.0,
        g: 255.0,
        b: 255.0,
        a: 255.0,
        fog: 1.0,
    };
}

#[derive(Clone, Copy)]
struct TriVert {
    x: f32,
    y: f32,
    depth: f32,
    u: f32,
    v: f32,
    r: f32,
    g: f32,
    b: f32,
    a: f32,
    fog: f32,
    inv_w: f32,
}

#[derive(Clone, Copy)]
struct TexSampler {
    data: *const u8,
    width: i32,
    height: i32,
    pitch: usize,
    format: u32,
    addr_u: u32,
    addr_v: u32,
    linear: bool,
}

#[derive(Clone, Copy, PartialEq)]
enum ShadeKind {
    DiffuseOnly,
    TexModDiffuse,
    TexModTFactor,
    TexOnly,
    Generic,
}

#[derive(Clone, Copy)]
struct ShaderConfig {
    kind: ShadeKind,
    needs_texture: bool,
    colorop: u32,
    colorarg1: u32,
    colorarg2: u32,
    alphaop: u32,
    alphaarg1: u32,
    alphaarg2: u32,
    tf: [u8; 4],
}

#[derive(Clone, Copy)]
struct RasterConfig {
    rs: RenderState,
    shader: ShaderConfig,
    tex: Option<TexSampler>,
    clip_x0: i32,
    clip_y0: i32,
    clip_x1: i32,
    clip_y1: i32,
    has_alpha: bool,
    fog_r: f32,
    fog_g: f32,
    fog_b: f32,
    viewport: RendererViewport,
}

// ---------------------------------------------------------------------------
// Format helpers
// ---------------------------------------------------------------------------

fn normalize_format(format: u32) -> u32 {
    if format == D3DFMT_UNKNOWN {
        D3DFMT_A8R8G8B8
    } else {
        format
    }
}

fn format_bytes_per_pixel(format: u32) -> u32 {
    match format {
        D3DFMT_R8G8B8 => 3,
        D3DFMT_R5G6B5
        | D3DFMT_X1R5G5B5
        | D3DFMT_A1R5G5B5
        | D3DFMT_A4R4G4B4
        | D3DFMT_R3G3B2
        | D3DFMT_A8R3G3B2
        | D3DFMT_X4R4G4B4 => 2,
        D3DFMT_A8 => 1,
        _ => 4,
    }
}

#[inline]
fn expand5(v: u32) -> u8 {
    let x = v & 0x1f;
    ((x << 3) | (x >> 2)) as u8
}

#[inline]
fn expand6(v: u32) -> u8 {
    let x = v & 0x3f;
    ((x << 2) | (x >> 4)) as u8
}

#[inline]
fn expand4(v: u32) -> u8 {
    let x = v & 0xf;
    ((x << 4) | x) as u8
}

#[inline]
fn expand3(v: u32) -> u8 {
    let x = v & 0x7;
    ((x << 5) | (x << 2) | (x >> 1)) as u8
}

#[inline]
fn expand2(v: u32) -> u8 {
    let x = v & 0x3;
    ((x << 6) | (x << 4) | (x << 2) | x) as u8
}

// Decode one native pixel in `format` into [R, G, B, A].
#[inline]
fn decode_pixel(bytes: &[u8], format: u32) -> [u8; 4] {
    match format {
        D3DFMT_A8R8G8B8 | D3DFMT_UNKNOWN => {
            if bytes.len() < 4 {
                return [0, 0, 0, 0];
            }
            [bytes[2], bytes[1], bytes[0], bytes[3]]
        }
        D3DFMT_X8R8G8B8 => {
            if bytes.len() < 4 {
                return [0, 0, 0, 0];
            }
            [bytes[2], bytes[1], bytes[0], 255]
        }
        D3DFMT_R8G8B8 => {
            if bytes.len() < 3 {
                return [0, 0, 0, 0];
            }
            [bytes[2], bytes[1], bytes[0], 255]
        }
        D3DFMT_R5G6B5 => {
            if bytes.len() < 2 {
                return [0, 0, 0, 0];
            }
            let v = u16::from_le_bytes([bytes[0], bytes[1]]) as u32;
            [expand5(v >> 11), expand6(v >> 5), expand5(v), 255]
        }
        D3DFMT_X1R5G5B5 => {
            if bytes.len() < 2 {
                return [0, 0, 0, 0];
            }
            let v = u16::from_le_bytes([bytes[0], bytes[1]]) as u32;
            [expand5(v >> 10), expand5(v >> 5), expand5(v), 255]
        }
        D3DFMT_A1R5G5B5 => {
            if bytes.len() < 2 {
                return [0, 0, 0, 0];
            }
            let v = u16::from_le_bytes([bytes[0], bytes[1]]) as u32;
            let a = if (v >> 15) & 1 != 0 { 255 } else { 0 };
            [expand5(v >> 10), expand5(v >> 5), expand5(v), a]
        }
        D3DFMT_A4R4G4B4 => {
            if bytes.len() < 2 {
                return [0, 0, 0, 0];
            }
            let v = u16::from_le_bytes([bytes[0], bytes[1]]) as u32;
            [expand4(v >> 8), expand4(v >> 4), expand4(v), expand4(v >> 12)]
        }
        D3DFMT_R3G3B2 => {
            if bytes.len() < 2 {
                return [0, 0, 0, 0];
            }
            let v = u16::from_le_bytes([bytes[0], bytes[1]]) as u32;
            [expand3(v >> 5), expand3(v >> 2), expand2(v), 255]
        }
        D3DFMT_A8R3G3B2 => {
            if bytes.len() < 2 {
                return [0, 0, 0, 0];
            }
            let v = u16::from_le_bytes([bytes[0], bytes[1]]) as u32;
            [expand3(v >> 5), expand3(v >> 2), expand2(v), (v >> 8) as u8]
        }
        D3DFMT_A8 => {
            if bytes.is_empty() {
                return [0, 0, 0, 0];
            }
            [0, 0, 0, bytes[0]]
        }
        _ => {
            if bytes.len() < 4 {
                return [0, 0, 0, 0];
            }
            [bytes[2], bytes[1], bytes[0], bytes[3]]
        }
    }
}

#[inline]
fn encode_pixel(rgba: [u8; 4], format: u32, out: &mut [u8]) {
    let [r, g, b, a] = rgba;
    match format {
        D3DFMT_R8G8B8 => {
            if out.len() >= 3 {
                out[0] = b;
                out[1] = g;
                out[2] = r;
            }
        }
        D3DFMT_R5G6B5 => {
            if out.len() >= 2 {
                let v = (((r as u16) >> 3) << 11)
                    | (((g as u16) >> 2) << 5)
                    | ((b as u16) >> 3);
                let bytes = v.to_le_bytes();
                out[0] = bytes[0];
                out[1] = bytes[1];
            }
        }
        D3DFMT_X1R5G5B5 => {
            if out.len() >= 2 {
                let v = (((r as u16) >> 3) << 10)
                    | (((g as u16) >> 3) << 5)
                    | ((b as u16) >> 3);
                let bytes = v.to_le_bytes();
                out[0] = bytes[0];
                out[1] = bytes[1];
            }
        }
        D3DFMT_A1R5G5B5 => {
            if out.len() >= 2 {
                let al = if a >= 128 { 1u16 } else { 0u16 };
                let v = (al << 15)
                    | (((r as u16) >> 3) << 10)
                    | (((g as u16) >> 3) << 5)
                    | ((b as u16) >> 3);
                let bytes = v.to_le_bytes();
                out[0] = bytes[0];
                out[1] = bytes[1];
            }
        }
        D3DFMT_A4R4G4B4 => {
            if out.len() >= 2 {
                let v = (((a as u16) >> 4) << 12)
                    | (((r as u16) >> 4) << 8)
                    | (((g as u16) >> 4) << 4)
                    | ((b as u16) >> 4);
                let bytes = v.to_le_bytes();
                out[0] = bytes[0];
                out[1] = bytes[1];
            }
        }
        D3DFMT_R3G3B2 => {
            if out.len() >= 2 {
                let v = (((r as u16) >> 5) << 5)
                    | (((g as u16) >> 5) << 2)
                    | ((b as u16) >> 6);
                let bytes = v.to_le_bytes();
                out[0] = bytes[0];
                out[1] = bytes[1];
            }
        }
        D3DFMT_A8R3G3B2 => {
            if out.len() >= 2 {
                let v = ((a as u16) << 8)
                    | (((r as u16) >> 5) << 5)
                    | (((g as u16) >> 5) << 2)
                    | ((b as u16) >> 6);
                let bytes = v.to_le_bytes();
                out[0] = bytes[0];
                out[1] = bytes[1];
            }
        }
        D3DFMT_A8 => {
            if !out.is_empty() {
                out[0] = a;
            }
        }
        _ => {
            if out.len() >= 4 {
                out[0] = b;
                out[1] = g;
                out[2] = r;
                out[3] = if format == D3DFMT_X8R8G8B8 { 255 } else { a };
            }
        }
    }
}

// ---------------------------------------------------------------------------
// Renderer singleton
// ---------------------------------------------------------------------------

pub struct Renderer {
    pub width: u32,
    pub height: u32,
    pub pixels: Vec<u8>, // RGBA8, top-down, row 0 = top
    pub depth: Vec<f32>,
    pub backbuffer_format: u32,
    pub backbuffer_has_alpha: bool,
    pub backbuffer_surface: *mut RendererSurface,
    pub device: *mut RendererDevice,
    pub render_state: RenderState,
    pub stages: [TextureStageState; 8],
    pub samplers: [SamplerState; 8],
    pub world: Mat4,
    pub view: Mat4,
    pub projection: Mat4,
    pub texture_matrices: [Mat4; 8],
    pub viewport: RendererViewport,
    pub scissor: D3d9RectView,
    pub fvf: u32,
    pub bound_texture: *mut RendererTexture,
    pub stream_vb: *mut RendererVertexBuffer,
    pub stream_offset: u32,
    pub stream_stride: u32,
    pub scratch_verts: Vec<DrawVert>,
    // WebGL mode. `pixels` is then only a mirror for direct backbuffer access.
    pub gpu: bool,
    cpu_fresh: bool,
    cpu_dirty: bool,
    // Surfaces whose GPU texture is up to date (keyed by address).
    gpu_textures: std::collections::BTreeSet<usize>,
}

pub static mut g_Renderer: Renderer = Renderer::new();

impl Renderer {
    pub const fn new() -> Self {
        Self {
            width: 640,
            height: 480,
            pixels: Vec::new(),
            depth: Vec::new(),
            backbuffer_format: D3DFMT_X8R8G8B8,
            backbuffer_has_alpha: false,
            backbuffer_surface: null_mut(),
            device: null_mut(),
            render_state: RenderState::new(),
            stages: [TextureStageState::new(); 8],
            samplers: [SamplerState::new(); 8],
            world: MAT4_IDENTITY,
            view: MAT4_IDENTITY,
            projection: MAT4_IDENTITY,
            texture_matrices: [MAT4_IDENTITY; 8],
            viewport: RendererViewport::new(640, 480),
            scissor: D3d9RectView {
                left: 0,
                top: 0,
                right: 640,
                bottom: 480,
            },
            fvf: 0,
            bound_texture: null_mut(),
            stream_vb: null_mut(),
            stream_offset: 0,
            stream_stride: 0,
            scratch_verts: Vec::new(),
            gpu: false,
            cpu_fresh: false,
            cpu_dirty: false,
            gpu_textures: std::collections::BTreeSet::new(),
        }
    }

    pub fn global() -> &'static mut Renderer {
        unsafe { &mut *core::ptr::addr_of_mut!(g_Renderer) }
    }

    // Reset all device state (render states, transforms, viewport, bindings).
    pub fn reset_state_only(&mut self) {
        self.render_state = RenderState::new();
        for stage in self.stages.iter_mut() {
            *stage = TextureStageState::new();
        }
        for sampler in self.samplers.iter_mut() {
            *sampler = SamplerState::new();
        }
        self.world = MAT4_IDENTITY;
        self.view = MAT4_IDENTITY;
        self.projection = MAT4_IDENTITY;
        self.texture_matrices = [MAT4_IDENTITY; 8];
        self.viewport = RendererViewport::new(self.width, self.height);
        self.scissor = D3d9RectView {
            left: 0,
            top: 0,
            right: self.width as i32,
            bottom: self.height as i32,
        };
        self.fvf = 0;
        self.bound_texture = null_mut();
        self.stream_vb = null_mut();
        self.stream_offset = 0;
        self.stream_stride = 0;
    }

    // Mirrors GameWindowView::ResetRenderState (the state values TH10 applies
    // after device creation / reset). Useful for tests and for callers that do
    // not drive the Main.rs ladder.
    pub fn reset_render_state(&mut self) {
        let rs = &mut self.render_state;
        rs.zenable = 1;
        rs.lighting = 0;
        rs.cullmode = CULL_NONE;
        rs.alphablendenable = 1;
        rs.srcblend = BLEND_SRCALPHA;
        rs.destblend = BLEND_INVSRCALPHA;
        rs.zfunc = 8; // ALWAYS
        rs.alphatestenable = 1;
        rs.alpharef = 1;
        rs.alphafunc = CMP_GREATEREQUAL;
        rs.fogenable = 1;
        rs.fogdensity = 1.0;
        rs.fogtablemode = 0;
        rs.fogvertexmode = 3; // LINEAR
        rs.fogcolor = 0xffa0a0a0;
        rs.fogstart = 1000.0;
        rs.fogend = 5000.0;
        rs.texturefactor = 0xffa0a0a0;
        rs.zwriteenable = 1;
        rs.colorwriteenable = 0xF;
        rs.scissortestenable = 0;
        rs.blendop = BLENDOP_ADD;
        rs.separatealphablendenable = 0;

        let stage = &mut self.stages[0];
        stage.alphaop = TOP_MODULATE;
        stage.alphaarg1 = TA_TEXTURE;
        stage.alphaarg2 = TA_TFACTOR;
        stage.colorop = TOP_MODULATE;
        stage.colorarg1 = TA_TEXTURE;
        stage.colorarg2 = TA_TFACTOR;
        stage.texturetransformflags = 2; // D3DTTFF_COUNT2
        stage.texcoordindex = 0;

        let sampler = &mut self.samplers[0];
        sampler.mipfilter = 0;
        sampler.magfilter = 2;
        sampler.minfilter = 2;
        sampler.address_w = TADDR_CLAMP;
        sampler.address_u = TADDR_WRAP;
        sampler.address_v = TADDR_WRAP;
    }

    fn reset_for_device(&mut self, width: u32, height: u32, format: u32) {
        let w = if width == 0 { 640 } else { width };
        let h = if height == 0 { 480 } else { height };
        self.width = w;
        self.height = h;
        let raw_fmt = if format == D3DFMT_UNKNOWN {
            D3DFMT_X8R8G8B8
        } else {
            format
        };
        self.backbuffer_format = raw_fmt;
        self.backbuffer_has_alpha = raw_fmt == D3DFMT_A8R8G8B8;
        self.pixels.clear();
        self.pixels.resize((w as usize) * (h as usize) * 4, 0);
        self.gpu = crate::GpuBackend::init(w, h);
        self.cpu_fresh = false;
        self.cpu_dirty = false;
        self.gpu_textures.clear();
        self.depth.clear();
        self.depth.resize((w as usize) * (h as usize), 1.0);
        self.reset_state_only();
        self.scratch_verts.clear();

        if !self.backbuffer_surface.is_null() {
            let old = self.backbuffer_surface;
            self.backbuffer_surface = null_mut();
            unsafe {
                drop(Box::from_raw(old));
            }
        }
        let surf_fmt = if raw_fmt == D3DFMT_A8R8G8B8 {
            D3DFMT_A8R8G8B8
        } else {
            D3DFMT_X8R8G8B8
        };
        let bpp = format_bytes_per_pixel(surf_fmt);
        let pitch = w.saturating_mul(bpp);
        let surface = Box::new(RendererSurface {
            vtable: surface_vtable(),
            refcount: 1,
            format: surf_fmt,
            width: w,
            height: h,
            pitch: pitch as i32,
            pool: 0,
            usage: 0,
            resource_type: 1,
            is_render_target: true,
            owned_by_texture: false,
            storage: SurfaceStorage::Backbuffer,
            data: Vec::new(),
            lock_data: Vec::new(),
            locked: false,
        });
        self.backbuffer_surface = Box::into_raw(surface);
    }

    pub fn read_backbuffer_rgba(&self) -> &[u8] {
        &self.pixels
    }

    pub fn pixel_rgba(&self, x: u32, y: u32) -> [u8; 4] {
        if x >= self.width || y >= self.height {
            return [0, 0, 0, 0];
        }
        let idx = ((y * self.width + x) * 4) as usize;
        if idx + 3 < self.pixels.len() {
            [
                self.pixels[idx],
                self.pixels[idx + 1],
                self.pixels[idx + 2],
                self.pixels[idx + 3],
            ]
        } else {
            [0, 0, 0, 0]
        }
    }

    pub fn present(&mut self) {
        if self.gpu {
            self.sync_gpu();
            crate::GpuBackend::present();
            return;
        }
        if self.pixels.len() == (self.width as usize) * (self.height as usize) * 4 {
            crate::Platform::present_frame(&self.pixels, self.width, self.height);
        }
    }

    // Public interface factory (wired into Main::Direct3DCreate9 by the caller).
    pub unsafe fn create_interface() -> *mut MainD3d9InterfaceView {
        let iface = Box::new(RendererD3dInterface {
            view: MainD3d9InterfaceView {
                vtable: &RENDERER_INTERFACE_VTABLE.0 as *const MainD3d9InterfaceVtableView
                    as *mut MainD3d9InterfaceVtableView,
            },
            refcount: 1,
        });
        Box::into_raw(iface) as *mut MainD3d9InterfaceView
    }

    pub unsafe fn Direct3DCreate9(_sdk_version: u32) -> *mut MainD3d9InterfaceView {
        Self::create_interface()
    }

    // ---- Clear / draw public entry points --------------------------------

    pub fn clear_screen(
        &mut self,
        count: u32,
        rectangles: *const D3d9ClearRectView,
        flags: u32,
        color: u32,
        z: f32,
        _stencil: u32,
    ) {
        let cr = (color >> 16 & 0xff) as u8;
        let cg = (color >> 8 & 0xff) as u8;
        let cb = (color & 0xff) as u8;
        let ca = if self.backbuffer_has_alpha {
            (color >> 24 & 0xff) as u8
        } else {
            0xFF
        };
        let default_rect = D3d9ClearRectView {
            left: 0,
            top: 0,
            right: self.width as i32,
            bottom: self.height as i32,
        };
        let use_rects: &[D3d9ClearRectView] = if rectangles.is_null() || count == 0 {
            core::slice::from_ref(&default_rect)
        } else {
            unsafe { core::slice::from_raw_parts(rectangles, count as usize) }
        };
        let w = self.width as i32;
        let h = self.height as i32;
        if self.gpu {
            self.sync_gpu();
            self.cpu_fresh = false;
        }
        for r in use_rects {
            let x0 = r.left.max(0).min(w);
            let y0 = r.top.max(0).min(h);
            let x1 = r.right.max(0).min(w);
            let y1 = r.bottom.max(0).min(h);
            if x0 >= x1 || y0 >= y1 {
                continue;
            }
            if self.gpu {
                let rgba = u32::from_le_bytes([cr, cg, cb, ca]);
                crate::GpuBackend::clear(flags, rgba, z, &[x0, y0, x1, y1]);
                continue;
            }
            if (flags & CLEAR_TARGET) != 0 {
                for y in y0..y1 {
                    let row = (y as usize) * (self.width as usize);
                    let range = (row + x0 as usize) * 4..(row + x1 as usize) * 4;
                    if let Some(span) = self.pixels.get_mut(range) {
                        for px in span.chunks_exact_mut(4) {
                            px.copy_from_slice(&[cr, cg, cb, ca]);
                        }
                    }
                }
            }
            if (flags & CLEAR_ZBUFFER) != 0 {
                for y in y0..y1 {
                    let row = (y as usize) * (self.width as usize);
                    if let Some(span) = self.depth.get_mut(row + x0 as usize..row + x1 as usize) {
                        span.fill(z);
                    }
                }
            }
        }
    }

    pub fn set_transform_matrix(&mut self, state: u32, matrix: *const c_void) {
        if matrix.is_null() {
            return;
        }
        let m = unsafe { core::ptr::read_unaligned(matrix as *const Mat4) };
        match state {
            TS_VIEW => self.view = m,
            TS_PROJECTION => self.projection = m,
            TS_WORLD | 257 | 258 | 259 => self.world = m,
            16..=23 => {
                let stage = (state - 16) as usize;
                if stage < 8 {
                    self.texture_matrices[stage] = m;
                }
            }
            _ => {}
        }
    }

    pub fn draw_vertices(
        &mut self,
        primitive_type: u32,
        base: *const u8,
        stride: u32,
        vertex_count: u32,
        fvf: u32,
    ) {
        if base.is_null() || stride == 0 || vertex_count == 0 {
            return;
        }
        let is_xyzrhw = (fvf & 0x00E) == FVF_XYZRHW;
        if (fvf & 0x00E) == 0 {
            return;
        }

        // Snapshot state (avoids borrowing self while filling the vertex list).
        let rs = self.render_state;
        let stage = self.stages[0];
        let sampler = self.samplers[0];
        let world = self.world;
        let view = self.view;
        let projection = self.projection;
        let texture_matrix = self.texture_matrices[0];
        let combined = mat4_mul(&mat4_mul(&world, &view), &projection);
        let world_view = mat4_mul(&world, &view);
        let vp = self.viewport;

        // Clip rect: framebuffer ∩ viewport ∩ (scissor if enabled).
        let fw = self.width as i32;
        let fh = self.height as i32;
        let mut cx0 = 0i32;
        let mut cy0 = 0i32;
        let mut cx1 = fw;
        let mut cy1 = fh;
        let vx0 = vp.x as i32;
        let vy0 = vp.y as i32;
        let vx1 = vx0.saturating_add(vp.width as i32);
        let vy1 = vy0.saturating_add(vp.height as i32);
        if vx0 > cx0 {
            cx0 = vx0;
        }
        if vy0 > cy0 {
            cy0 = vy0;
        }
        if vx1 < cx1 {
            cx1 = vx1;
        }
        if vy1 < cy1 {
            cy1 = vy1;
        }
        if rs.scissortestenable != 0 {
            let sc = self.scissor;
            if sc.left > cx0 {
                cx0 = sc.left;
            }
            if sc.top > cy0 {
                cy0 = sc.top;
            }
            if sc.right < cx1 {
                cx1 = sc.right;
            }
            if sc.bottom < cy1 {
                cy1 = sc.bottom;
            }
        }
        if cx0 < 0 {
            cx0 = 0;
        }
        if cy0 < 0 {
            cy0 = 0;
        }
        if cx1 > fw {
            cx1 = fw;
        }
        if cy1 > fh {
            cy1 = fh;
        }
        if cx0 >= cx1 || cy0 >= cy1 {
            return;
        }

        // Build transformed vertex list in reusable scratch storage.
        let mut verts = core::mem::take(&mut self.scratch_verts);
        verts.clear();
        if verts.capacity() < vertex_count as usize {
            verts.reserve(vertex_count as usize - verts.capacity());
        }
        let fog_active = rs.fogenable != 0 && rs.fogvertexmode >= 1 && rs.fogvertexmode <= 3;
        let tex_transform = (stage.texturetransformflags & 0xF) == 2;
        let stride = stride as usize;
        for i in 0..vertex_count as usize {
            let p = base.wrapping_add(i * stride);
            let mut off = 0usize;
            let (x, y, z, rhw);
            if is_xyzrhw {
                x = read_f32_unaligned(p, 0);
                y = read_f32_unaligned(p, 4);
                z = read_f32_unaligned(p, 8);
                rhw = read_f32_unaligned(p, 12);
                off += 16;
            } else {
                x = read_f32_unaligned(p, 0);
                y = read_f32_unaligned(p, 4);
                z = read_f32_unaligned(p, 8);
                rhw = 1.0;
                off += 12;
            }
            if (fvf & FVF_NORMAL) != 0 {
                off += 12;
            }
            if (fvf & FVF_PSIZE) != 0 {
                off += 4;
            }
            let diffuse = if (fvf & FVF_DIFFUSE) != 0 {
                let d = read_u32_unaligned(p, off);
                off += 4;
                d
            } else {
                0xFFFF_FFFF
            };
            if (fvf & FVF_SPECULAR) != 0 {
                off += 4;
            }
            let mut u = 0.0f32;
            let mut v = 0.0f32;
            let tex_count = (fvf >> 8) & 0xF;
            if tex_count >= 1 {
                u = read_f32_unaligned(p, off);
                v = read_f32_unaligned(p, off + 4);
            }
            let r = ((diffuse >> 16) & 0xff) as f32;
            let g = ((diffuse >> 8) & 0xff) as f32;
            let b = (diffuse & 0xff) as f32;
            let a = ((diffuse >> 24) & 0xff) as f32;

            if is_xyzrhw {
                let iw = if rhw != 0.0 && rhw.is_finite() { rhw } else { 1.0 };
                let depth = if z < 0.0 {
                    0.0
                } else if z > 1.0 {
                    1.0
                } else {
                    z
                };
                verts.push(DrawVert {
                    cx: 0.0,
                    cy: 0.0,
                    cz: 0.0,
                    cw: 0.0,
                    sx: x,
                    sy: y,
                    depth,
                    inv_w: iw,
                    u,
                    v,
                    r,
                    g,
                    b,
                    a,
                    fog: 1.0,
                });
            } else {
                if tex_transform {
                    let tm = &texture_matrix;
                    let uu = u * tm[0] + v * tm[4] + tm[8];
                    let vv = u * tm[1] + v * tm[5] + tm[9];
                    u = uu;
                    v = vv;
                }
                let cx = x * combined[0] + y * combined[4] + z * combined[8] + combined[12];
                let cy = x * combined[1] + y * combined[5] + z * combined[9] + combined[13];
                let cz = x * combined[2] + y * combined[6] + z * combined[10] + combined[14];
                let cw = x * combined[3] + y * combined[7] + z * combined[11] + combined[15];
                let fog = if fog_active {
                    let zview =
                        x * world_view[2] + y * world_view[6] + z * world_view[10] + world_view[14];
                    compute_fog(&rs, zview)
                } else {
                    1.0
                };
                verts.push(DrawVert {
                    cx,
                    cy,
                    cz,
                    cw,
                    sx: 0.0,
                    sy: 0.0,
                    depth: 0.0,
                    inv_w: 1.0,
                    u,
                    v,
                    r,
                    g,
                    b,
                    a,
                    fog,
                });
            }
        }

        // Shader + texture configuration for this draw.
        let tf_u32 = rs.texturefactor;
        let tf = [
            ((tf_u32 >> 16) & 0xff) as u8,
            ((tf_u32 >> 8) & 0xff) as u8,
            (tf_u32 & 0xff) as u8,
            ((tf_u32 >> 24) & 0xff) as u8,
        ];
        let shader = ShaderConfig::from_state(&rs, &stage);
        let tex = if shader.needs_texture {
            make_tex_sampler(self.bound_texture, &sampler)
        } else {
            None
        };
        let cfg = RasterConfig {
            rs,
            shader,
            tex,
            clip_x0: cx0,
            clip_y0: cy0,
            clip_x1: cx1,
            clip_y1: cy1,
            has_alpha: self.backbuffer_has_alpha,
            fog_r: ((rs.fogcolor >> 16) & 0xff) as f32,
            fog_g: ((rs.fogcolor >> 8) & 0xff) as f32,
            fog_b: (rs.fogcolor & 0xff) as f32,
            viewport: vp,
        };

        let n = verts.len() as u32;
        let transformed = !is_xyzrhw;
        if self.gpu {
            self.gpu_draw(primitive_type, &verts, &cfg, sampler, transformed);
            self.scratch_verts = verts;
            return;
        }
        match primitive_type {
            PT_POINTLIST => {
                for i in 0..n {
                    self.draw_point(verts[i as usize], &cfg);
                }
            }
            PT_LINELIST => {
                let mut i = 0u32;
                while i + 1 < n {
                    self.draw_line(verts[i as usize], verts[(i + 1) as usize], &cfg);
                    i += 2;
                }
            }
            PT_LINESTRIP => {
                if n >= 2 {
                    for i in 0..n - 1 {
                        self.draw_line(verts[i as usize], verts[(i + 1) as usize], &cfg);
                    }
                }
            }
            PT_TRIANGLELIST => {
                let tris = n / 3;
                for t in 0..tris {
                    let i = (t * 3) as usize;
                    self.emit_triangle(
                        verts[i],
                        verts[i + 1],
                        verts[i + 2],
                        transformed,
                        &cfg,
                    );
                }
            }
            PT_TRIANGLESTRIP => {
                if n >= 3 {
                    for i in 0..n - 2 {
                        let (a, b, c) = if (i & 1) == 0 {
                            (verts[i as usize], verts[(i + 1) as usize], verts[(i + 2) as usize])
                        } else {
                            (verts[(i + 1) as usize], verts[i as usize], verts[(i + 2) as usize])
                        };
                        self.emit_triangle(a, b, c, transformed, &cfg);
                    }
                }
            }
            PT_TRIANGLEFAN => {
                if n >= 3 {
                    for i in 0..n - 2 {
                        self.emit_triangle(
                            verts[0],
                            verts[(i + 1) as usize],
                            verts[(i + 2) as usize],
                            transformed,
                            &cfg,
                        );
                    }
                }
            }
            _ => {}
        }

        self.scratch_verts = verts;
    }

    fn emit_triangle(
        &mut self,
        a: DrawVert,
        b: DrawVert,
        c: DrawVert,
        transformed: bool,
        cfg: &RasterConfig,
    ) {
        if !transformed {
            self.raster_triangle_screen(a, b, c, cfg);
            return;
        }
        // Clip in homogeneous space against near (z >= 0) and far (z <= w).
        let mut poly = [DrawVert::ZERO; 16];
        poly[0] = a;
        poly[1] = b;
        poly[2] = c;
        let mut count = 3usize;
        let mut plane = 0u8;
        while plane < 2 && count > 0 {
            let mut out = [DrawVert::ZERO; 16];
            let mut oc = 0usize;
            let mut prev = poly[count - 1];
            let mut prev_d = clip_distance(&prev, plane);
            for i in 0..count {
                let cur = poly[i];
                let cur_d = clip_distance(&cur, plane);
                if cur_d >= 0.0 {
                    if prev_d < 0.0 {
                        let t = prev_d / (prev_d - cur_d);
                        if oc < 16 {
                            out[oc] = lerp_draw_vert(&prev, &cur, t);
                            oc += 1;
                        }
                    }
                    if oc < 16 {
                        out[oc] = cur;
                        oc += 1;
                    }
                } else if prev_d >= 0.0 {
                    let t = prev_d / (prev_d - cur_d);
                    if oc < 16 {
                        out[oc] = lerp_draw_vert(&prev, &cur, t);
                        oc += 1;
                    }
                }
                prev = cur;
                prev_d = cur_d;
            }
            poly = out;
            count = oc;
            plane += 1;
        }
        if count < 3 {
            return;
        }
        for i in 0..count {
            if !project_to_screen(&mut poly[i], &cfg.viewport) {
                return;
            }
        }
        for i in 1..count - 1 {
            self.raster_triangle_screen(poly[0], poly[i], poly[i + 1], cfg);
        }
    }

    fn draw_point(&mut self, v: DrawVert, cfg: &RasterConfig) {
        let x = (v.sx.floor() as i32).max(cfg.clip_x0).min(cfg.clip_x1 - 1);
        let y = (v.sy.floor() as i32).max(cfg.clip_y0).min(cfg.clip_y1 - 1);
        if x >= cfg.clip_x0 && x < cfg.clip_x1 && y >= cfg.clip_y0 && y < cfg.clip_y1 {
            shade_pixel_core(
                &mut self.pixels,
                &mut self.depth,
                self.width,
                x,
                y,
                v.depth,
                v.u,
                v.v,
                v.r,
                v.g,
                v.b,
                v.a,
                v.fog,
                cfg,
            );
        }
    }

    fn draw_line(&mut self, a: DrawVert, b: DrawVert, cfg: &RasterConfig) {
        // Liang-Barsky clip of the screen-space segment to the clip rect.
        let xmin = cfg.clip_x0 as f32;
        let xmax = cfg.clip_x1 as f32;
        let ymin = cfg.clip_y0 as f32;
        let ymax = cfg.clip_y1 as f32;
        let dx = b.sx - a.sx;
        let dy = b.sy - a.sy;
        let mut t0 = 0.0f32;
        let mut t1 = 1.0f32;
        let checks = [
            (-dx, a.sx - xmin),
            (dx, xmax - a.sx),
            (-dy, a.sy - ymin),
            (dy, ymax - a.sy),
        ];
        for (p, q) in checks {
            if p == 0.0 {
                if q < 0.0 {
                    return;
                }
            } else {
                let r = q / p;
                if p < 0.0 {
                    if r > t1 {
                        return;
                    }
                    if r > t0 {
                        t0 = r;
                    }
                } else {
                    if r < t0 {
                        return;
                    }
                    if r < t1 {
                        t1 = r;
                    }
                }
            }
        }
        let clamp_t = |t: f32| if t < 0.0 { 0.0 } else if t > 1.0 { 1.0 } else { t };
        let t0 = clamp_t(t0);
        let t1 = clamp_t(t1);
        if t1 < t0 {
            return;
        }
        let lerp = |a0: f32, b0: f32, t: f32| a0 + (b0 - a0) * t;
        let sx0 = lerp(a.sx, b.sx, t0);
        let sy0 = lerp(a.sy, b.sy, t0);
        let sx1 = lerp(a.sx, b.sx, t1);
        let sy1 = lerp(a.sy, b.sy, t1);
        let steps = ((sx1 - sx0).abs().max((sy1 - sy0).abs()).ceil() as i32).max(0);
        for s in 0..=steps {
            let t = if steps == 0 {
                t0
            } else {
                t0 + (t1 - t0) * (s as f32 / steps as f32)
            };
            let x = (lerp(a.sx, b.sx, t).floor()) as i32;
            let y = (lerp(a.sy, b.sy, t).floor()) as i32;
            if x < cfg.clip_x0 || x >= cfg.clip_x1 || y < cfg.clip_y0 || y >= cfg.clip_y1 {
                continue;
            }
            shade_pixel_core(
                &mut self.pixels,
                &mut self.depth,
                self.width,
                x,
                y,
                lerp(a.depth, b.depth, t),
                lerp(a.u, b.u, t),
                lerp(a.v, b.v, t),
                lerp(a.r, b.r, t),
                lerp(a.g, b.g, t),
                lerp(a.b, b.b, t),
                lerp(a.a, b.a, t),
                lerp(a.fog, b.fog, t),
                cfg,
            );
        }
    }

    fn raster_triangle_screen(
        &mut self,
        v0: DrawVert,
        v1: DrawVert,
        v2: DrawVert,
        cfg: &RasterConfig,
    ) {
        let mut a = v0;
        let mut b = v1;
        let mut c = v2;
        let mut area = edge_fn(a.sx, a.sy, b.sx, b.sy, c.sx, c.sy);
        if !(area != 0.0) || !area.is_finite() {
            return;
        }
        let cull = cfg.rs.cullmode;
        if cull == CULL_CW && area > 0.0 {
            return;
        }
        if cull == CULL_CCW && area < 0.0 {
            return;
        }
        if area < 0.0 {
            core::mem::swap(&mut b, &mut c);
            area = -area;
        }
        if !area.is_finite() || area <= 0.0 {
            return;
        }

        let persp = (a.inv_w - 1.0).abs() > 1e-5
            || (b.inv_w - 1.0).abs() > 1e-5
            || (c.inv_w - 1.0).abs() > 1e-5;
        let t0 = make_tri_vert(a, persp);
        let t1 = make_tri_vert(b, persp);
        let t2 = make_tri_vert(c, persp);

        let min_x_f = t0.x.min(t1.x).min(t2.x);
        let max_x_f = t0.x.max(t1.x).max(t2.x);
        let min_y_f = t0.y.min(t1.y).min(t2.y);
        let max_y_f = t0.y.max(t1.y).max(t2.y);
        if !min_x_f.is_finite()
            || !max_x_f.is_finite()
            || !min_y_f.is_finite()
            || !max_y_f.is_finite()
        {
            return;
        }
        let start_x = (min_x_f.floor() as i32).max(cfg.clip_x0);
        let end_x = (max_x_f.ceil() as i32).min(cfg.clip_x1);
        let start_y = (min_y_f.floor() as i32).max(cfg.clip_y0);
        let end_y = (max_y_f.ceil() as i32).min(cfg.clip_y1);
        if start_x >= end_x || start_y >= end_y {
            return;
        }

        // Edge equations: e0 = edge(v1->v2) (weight of v0), e1 = edge(v2->v0),
        // e2 = edge(v0->v1). Positive area => inside is e >= 0.
        let (a0, b0, c0) = edge_coeff(t1.x, t1.y, t2.x, t2.y);
        let (a1, b1, c1) = edge_coeff(t2.x, t2.y, t0.x, t0.y);
        let (a2, b2, c2) = edge_coeff(t0.x, t0.y, t1.x, t1.y);
        let tl0 = is_top_left(t2.x - t1.x, t2.y - t1.y);
        let tl1 = is_top_left(t0.x - t2.x, t0.y - t2.y);
        let tl2 = is_top_left(t1.x - t0.x, t1.y - t0.y);
        let inv_area = 1.0 / area;

        let px0 = start_x as f32 + 0.5;
        let py0 = start_y as f32 + 0.5;
        let mut row_e0 = a0 * px0 + b0 * py0 + c0;
        let mut row_e1 = a1 * px0 + b1 * py0 + c1;
        let mut row_e2 = a2 * px0 + b2 * py0 + c2;

        let width = self.width;
        let pixels = &mut self.pixels;
        let depth_buf = &mut self.depth;

        let mut y = start_y;
        while y < end_y {
            // Conservative span of this row, so the empty part of the bounding
            // box is not walked. The exact inside test below still applies.
            let mut lo = 0.0f32;
            let mut hi = (end_x - start_x) as f32;
            for (e, a) in [(row_e0, a0), (row_e1, a1), (row_e2, a2)] {
                if a > 0.0 {
                    lo = lo.max(-e / a - 1.0);
                } else if a < 0.0 {
                    hi = hi.min(-e / a + 2.0);
                } else if e < 0.0 {
                    hi = 0.0;
                }
            }
            let first = lo as i32;
            let mut x = start_x.saturating_add(first);
            let row_end = start_x.saturating_add(hi.ceil() as i32).min(end_x);
            let mut e0 = row_e0 + a0 * first as f32;
            let mut e1 = row_e1 + a1 * first as f32;
            let mut e2 = row_e2 + a2 * first as f32;
            while x < row_end {
                let in0 = e0 > 0.0 || (e0 == 0.0 && tl0);
                let in1 = e1 > 0.0 || (e1 == 0.0 && tl1);
                let in2 = e2 > 0.0 || (e2 == 0.0 && tl2);
                if in0 && in1 && in2 {
                    let l0 = e0 * inv_area;
                    let l1 = e1 * inv_area;
                    let l2 = e2 * inv_area;
                    let depth = l0 * t0.depth + l1 * t1.depth + l2 * t2.depth;
                    let fog = l0 * t0.fog + l1 * t1.fog + l2 * t2.fog;
                    if persp {
                        let iw = l0 * t0.inv_w + l1 * t1.inv_w + l2 * t2.inv_w;
                        if iw > 0.0 {
                            let k = 1.0 / iw;
                            let u = (l0 * t0.u + l1 * t1.u + l2 * t2.u) * k;
                            let v = (l0 * t0.v + l1 * t1.v + l2 * t2.v) * k;
                            let r = (l0 * t0.r + l1 * t1.r + l2 * t2.r) * k;
                            let g = (l0 * t0.g + l1 * t1.g + l2 * t2.g) * k;
                            let b = (l0 * t0.b + l1 * t1.b + l2 * t2.b) * k;
                            let a = (l0 * t0.a + l1 * t1.a + l2 * t2.a) * k;
                            shade_pixel_core(
                                pixels, depth_buf, width, x, y, depth, u, v, r, g, b, a,
                                fog, cfg,
                            );
                        }
                    } else {
                        let u = l0 * t0.u + l1 * t1.u + l2 * t2.u;
                        let v = l0 * t0.v + l1 * t1.v + l2 * t2.v;
                        let r = l0 * t0.r + l1 * t1.r + l2 * t2.r;
                        let g = l0 * t0.g + l1 * t1.g + l2 * t2.g;
                        let b = l0 * t0.b + l1 * t1.b + l2 * t2.b;
                        let a = l0 * t0.a + l1 * t1.a + l2 * t2.a;
                        shade_pixel_core(
                            pixels, depth_buf, width, x, y, depth, u, v, r, g, b, a, fog, cfg,
                        );
                    }
                }
                e0 += a0;
                e1 += a1;
                e2 += a2;
                x += 1;
            }
            row_e0 += b0;
            row_e1 += b1;
            row_e2 += b2;
            y += 1;
        }
    }
}

// ---------------------------------------------------------------------------
// Raster / shading helpers (free functions for speed and borrow simplicity)
// ---------------------------------------------------------------------------

impl ShaderConfig {
    fn from_state(rs: &RenderState, stage: &TextureStageState) -> Self {
        let tf_u32 = rs.texturefactor;
        let tf = [
            ((tf_u32 >> 16) & 0xff) as u8,
            ((tf_u32 >> 8) & 0xff) as u8,
            (tf_u32 & 0xff) as u8,
            ((tf_u32 >> 24) & 0xff) as u8,
        ];
        let colorop = stage.colorop;
        let colorarg1 = stage.colorarg1;
        let colorarg2 = stage.colorarg2;
        let alphaop = stage.alphaop;
        let alphaarg1 = stage.alphaarg1;
        let alphaarg2 = stage.alphaarg2;
        let kind = if (colorop == TOP_SELECTARG1 || colorop == TOP_DISABLE)
            && colorarg1 == TA_DIFFUSE
            && alphaop == TOP_SELECTARG1
            && alphaarg1 == TA_DIFFUSE
        {
            ShadeKind::DiffuseOnly
        } else if colorop == TOP_MODULATE
            && alphaop == TOP_MODULATE
            && colorarg1 == TA_TEXTURE
            && alphaarg1 == TA_TEXTURE
            && colorarg2 == TA_DIFFUSE
            && alphaarg2 == TA_DIFFUSE
        {
            ShadeKind::TexModDiffuse
        } else if colorop == TOP_MODULATE
            && alphaop == TOP_MODULATE
            && colorarg1 == TA_TEXTURE
            && alphaarg1 == TA_TEXTURE
            && colorarg2 == TA_TFACTOR
            && alphaarg2 == TA_TFACTOR
        {
            ShadeKind::TexModTFactor
        } else if colorop == TOP_SELECTARG1
            && alphaop == TOP_SELECTARG1
            && colorarg1 == TA_TEXTURE
            && alphaarg1 == TA_TEXTURE
        {
            ShadeKind::TexOnly
        } else {
            ShadeKind::Generic
        };
        Self {
            kind,
            needs_texture: kind != ShadeKind::DiffuseOnly,
            colorop,
            colorarg1,
            colorarg2,
            alphaop,
            alphaarg1,
            alphaarg2,
            tf,
        }
    }
}

#[inline]
fn edge_fn(ax: f32, ay: f32, bx: f32, by: f32, cx: f32, cy: f32) -> f32 {
    (bx - ax) * (cy - ay) - (by - ay) * (cx - ax)
}

#[inline]
fn edge_coeff(ax: f32, ay: f32, bx: f32, by: f32) -> (f32, f32, f32) {
    let dx = bx - ax;
    let dy = by - ay;
    (-dy, dx, dy * ax - dx * ay)
}

#[inline]
fn is_top_left(dx: f32, dy: f32) -> bool {
    (dy == 0.0 && dx > 0.0) || dy < 0.0
}

#[inline]
fn make_tri_vert(v: DrawVert, persp: bool) -> TriVert {
    if persp {
        let iw = if v.inv_w > 0.0 && v.inv_w.is_finite() {
            v.inv_w
        } else {
            1.0
        };
        TriVert {
            x: v.sx,
            y: v.sy,
            depth: v.depth,
            u: v.u * iw,
            v: v.v * iw,
            r: v.r * iw,
            g: v.g * iw,
            b: v.b * iw,
            a: v.a * iw,
            fog: v.fog,
            inv_w: iw,
        }
    } else {
        TriVert {
            x: v.sx,
            y: v.sy,
            depth: v.depth,
            u: v.u,
            v: v.v,
            r: v.r,
            g: v.g,
            b: v.b,
            a: v.a,
            fog: v.fog,
            inv_w: 1.0,
        }
    }
}

#[inline]
fn clip_distance(v: &DrawVert, plane: u8) -> f32 {
    if plane == 0 {
        v.cz // near: z >= 0
    } else {
        v.cw - v.cz // far: z <= w
    }
}

#[inline]
fn lerp_draw_vert(a: &DrawVert, b: &DrawVert, t: f32) -> DrawVert {
    let l = |x: f32, y: f32| x + (y - x) * t;
    DrawVert {
        cx: l(a.cx, b.cx),
        cy: l(a.cy, b.cy),
        cz: l(a.cz, b.cz),
        cw: l(a.cw, b.cw),
        sx: 0.0,
        sy: 0.0,
        depth: 0.0,
        inv_w: 1.0,
        u: l(a.u, b.u),
        v: l(a.v, b.v),
        r: l(a.r, b.r),
        g: l(a.g, b.g),
        b: l(a.b, b.b),
        a: l(a.a, b.a),
        fog: l(a.fog, b.fog),
    }
}

fn project_to_screen(v: &mut DrawVert, vp: &RendererViewport) -> bool {
    if !(v.cw > 1e-6) || !v.cw.is_finite() {
        return false;
    }
    let inv_w = 1.0 / v.cw;
    let ndc_x = v.cx * inv_w;
    let ndc_y = v.cy * inv_w;
    let ndc_z = v.cz * inv_w;
    v.sx = (ndc_x + 1.0) * 0.5 * vp.width as f32 + vp.x as f32;
    v.sy = (1.0 - ndc_y) * 0.5 * vp.height as f32 + vp.y as f32;
    let z = ndc_z * (vp.max_z - vp.min_z) + vp.min_z;
    v.depth = if z < 0.0 {
        0.0
    } else if z > 1.0 {
        1.0
    } else {
        z
    };
    v.inv_w = inv_w;
    true
}

fn compute_fog(rs: &RenderState, zview: f32) -> f32 {
    let z = if zview < 0.0 { 0.0 } else { zview };
    match rs.fogvertexmode {
        3 => {
            let denom = rs.fogend - rs.fogstart;
            if denom.abs() < 1e-9 {
                if z >= rs.fogend {
                    0.0
                } else {
                    1.0
                }
            } else {
                ((rs.fogend - z) / denom).clamp(0.0, 1.0)
            }
        }
        1 => {
            let d = (rs.fogdensity * z).max(0.0);
            (-d).exp()
        }
        2 => {
            let d = rs.fogdensity * z;
            (-(d * d)).exp()
        }
        _ => 1.0,
    }
}

#[inline]
fn to_u8_clamped(v: f32) -> u8 {
    if v <= 0.0 {
        0
    } else if v >= 255.0 {
        255
    } else {
        (v + 0.5) as u8
    }
}

#[inline]
fn mul8(a: u32, b: u32) -> u32 {
    (a * b + 127) / 255
}

#[inline]
fn mul4(a: [u8; 4], b: [u8; 4]) -> [u8; 4] {
    [
        mul8(a[0] as u32, b[0] as u32) as u8,
        mul8(a[1] as u32, b[1] as u32) as u8,
        mul8(a[2] as u32, b[2] as u32) as u8,
        mul8(a[3] as u32, b[3] as u32) as u8,
    ]
}

fn z_compare(func: u32, a: f32, b: f32) -> bool {
    match func {
        CMP_NEVER => false,
        CMP_LESS => a < b,
        CMP_EQUAL => a == b,
        CMP_LESSEQUAL => a <= b,
        CMP_GREATER => a > b,
        CMP_NOTEQUAL => a != b,
        CMP_GREATEREQUAL => a >= b,
        _ => true, // ALWAYS
    }
}

fn alpha_pass(func: u32, aref: u32, alpha: u8) -> bool {
    let a = alpha as u32;
    let r = aref & 0xff;
    match func {
        CMP_NEVER => false,
        CMP_LESS => a < r,
        CMP_EQUAL => a == r,
        CMP_LESSEQUAL => a <= r,
        CMP_GREATER => a > r,
        CMP_NOTEQUAL => a != r,
        CMP_GREATEREQUAL => a >= r,
        _ => true,
    }
}

#[inline]
fn blend_factor(
    f: u32,
    src: [u8; 4],
    dst: [u8; 4],
    tf: u32,
    ch: usize,
    is_alpha: bool,
) -> u32 {
    let src_ch = if is_alpha { src[3] } else { src[ch] } as u32;
    let dst_ch = if is_alpha { dst[3] } else { dst[ch] } as u32;
    let sa = src[3] as u32;
    let da = dst[3] as u32;
    match f {
        BLEND_ZERO => 0,
        BLEND_ONE => 255,
        BLEND_SRCCOLOR => src_ch,
        BLEND_INVSRCCOLOR => 255 - src_ch,
        BLEND_SRCALPHA => sa,
        BLEND_INVSRCALPHA => 255 - sa,
        BLEND_DESTALPHA => da,
        BLEND_INVDESTALPHA => 255 - da,
        BLEND_DESTCOLOR => dst_ch,
        BLEND_INVDESTCOLOR => 255 - dst_ch,
        BLEND_SRCALPHASAT => sa.min(255 - da),
        BLEND_BOTHSRCALPHA => sa,
        BLEND_BOTHINVSRCALPHA => 255 - sa,
        BLEND_BLENDFACTOR => (tf >> 24) & 0xff,
        BLEND_INVBLENDFACTOR => 255 - ((tf >> 24) & 0xff),
        _ => 255,
    }
}

#[inline]
fn write_pixel(dst: &mut [u8], src: [u8; 4], rs: &RenderState, tf: u32, has_alpha: bool) {
    let mask = rs.colorwriteenable;
    if mask == 0 {
        return;
    }
    let out = if rs.alphablendenable == 0 {
        [
            src[0],
            src[1],
            src[2],
            if has_alpha { src[3] } else { 255 },
        ]
    } else {
        blend_color(src, [dst[0], dst[1], dst[2], dst[3]], rs, tf, has_alpha)
    };
    if mask == 0xF {
        dst[0] = out[0];
        dst[1] = out[1];
        dst[2] = out[2];
        dst[3] = out[3];
    } else {
        if (mask & 1) != 0 {
            dst[0] = out[0];
        }
        if (mask & 2) != 0 {
            dst[1] = out[1];
        }
        if (mask & 4) != 0 {
            dst[2] = out[2];
        }
        if (mask & 8) != 0 {
            dst[3] = out[3];
        }
    }
}

fn blend_color(
    src: [u8; 4],
    dst: [u8; 4],
    rs: &RenderState,
    tf: u32,
    has_alpha: bool,
) -> [u8; 4] {
    let op = rs.blendop;
    let sa = src[3] as u32;
    let da = dst[3] as u32;
    let inv = 255 - sa;
    if rs.separatealphablendenable == 0 && op == BLENDOP_ADD {
        if rs.srcblend == BLEND_SRCALPHA && rs.destblend == BLEND_INVSRCALPHA {
            let mut out = [0u8; 4];
            let mut i = 0usize;
            while i < 3 {
                out[i] = ((src[i] as u32 * sa + dst[i] as u32 * inv + 127) / 255) as u8;
                i += 1;
            }
            out[3] = if has_alpha {
                ((sa * sa + da * inv + 127) / 255) as u8
            } else {
                255
            };
            return out;
        }
        if rs.srcblend == BLEND_SRCALPHA && rs.destblend == BLEND_ONE {
            let mut out = [0u8; 4];
            let mut i = 0usize;
            while i < 3 {
                let v = (src[i] as u32 * sa + 127) / 255 + dst[i] as u32;
                out[i] = if v > 255 { 255 } else { v as u8 };
                i += 1;
            }
            let av = (sa * sa + 127) / 255 + da;
            out[3] = if has_alpha {
                if av > 255 {
                    255
                } else {
                    av as u8
                }
            } else {
                255
            };
            return out;
        }
        if rs.srcblend == BLEND_ONE && rs.destblend == BLEND_ONE {
            let mut out = [0u8; 4];
            let mut i = 0usize;
            while i < 4 {
                let v = src[i] as u32 + dst[i] as u32;
                out[i] = if v > 255 { 255 } else { v as u8 };
                i += 1;
            }
            if !has_alpha {
                out[3] = 255;
            }
            return out;
        }
        if rs.srcblend == BLEND_SRCALPHA && rs.destblend == BLEND_ZERO {
            let mut out = [0u8; 4];
            let mut i = 0usize;
            while i < 3 {
                out[i] = ((src[i] as u32 * sa + 127) / 255) as u8;
                i += 1;
            }
            out[3] = if has_alpha {
                ((sa * sa + 127) / 255) as u8
            } else {
                255
            };
            return out;
        }
    }

    let mut out = [0u8; 4];
    let mut ch = 0usize;
    while ch < 4 {
        let is_alpha = ch == 3;
        let (src_op, dst_op, bop) = if is_alpha && rs.separatealphablendenable != 0 {
            (rs.srcblendalpha, rs.destblendalpha, rs.blendopalpha)
        } else {
            (rs.srcblend, rs.destblend, op)
        };
        let sf = blend_factor(src_op, src, dst, tf, ch, is_alpha) as u32;
        let df = blend_factor(dst_op, src, dst, tf, ch, is_alpha) as u32;
        let s_term = src[ch] as u32 * sf;
        let d_term = dst[ch] as u32 * df;
        let val: u8 = match bop {
            BLENDOP_SUBTRACT => {
                let v = s_term as i64 - d_term as i64;
                if v <= 0 {
                    0
                } else if v >= 255 * 255 {
                    255
                } else {
                    ((v + 127) / 255) as u8
                }
            }
            BLENDOP_REVSUBTRACT => {
                let v = d_term as i64 - s_term as i64;
                if v <= 0 {
                    0
                } else if v >= 255 * 255 {
                    255
                } else {
                    ((v + 127) / 255) as u8
                }
            }
            BLENDOP_MIN => (s_term.min(d_term) / 255) as u8,
            BLENDOP_MAX => (s_term.max(d_term) / 255) as u8,
            _ => {
                let v = (s_term + d_term + 127) / 255;
                if v > 255 {
                    255
                } else {
                    v as u8
                }
            }
        };
        out[ch] = if is_alpha && !has_alpha { 255 } else { val };
        ch += 1;
    }
    out
}

#[inline]
fn address_coord(c: f32, mode: u32) -> f32 {
    match mode {
        TADDR_WRAP => c - c.floor(),
        TADDR_MIRROR | TADDR_MIRRORONCE => {
            let f = c.floor();
            let t = c - f;
            if ((f as i32) & 1) != 0 {
                1.0 - t
            } else {
                t
            }
        }
        TADDR_CLAMP | TADDR_BORDER => {
            if c < 0.0 {
                0.0
            } else if c > 1.0 {
                1.0
            } else {
                c
            }
        }
        _ => c - c.floor(),
    }
}

#[inline]
fn tex_index(i: i32, size: i32, mode: u32) -> i32 {
    if size <= 0 {
        return 0;
    }
    // In-range fast path: avoids an integer division per texel.
    if i >= 0 && i < size {
        return i;
    }
    if mode == TADDR_WRAP || mode == TADDR_MIRROR || mode == TADDR_MIRRORONCE {
        let r = i % size;
        if r < 0 {
            r + size
        } else {
            r
        }
    } else if i < 0 {
        0
    } else if i >= size {
        size - 1
    } else {
        i
    }
}

impl TexSampler {
    #[inline]
    fn texel(&self, x: i32, y: i32) -> [u8; 4] {
        let off = (y as usize) * self.pitch + (x as usize) * 4;
        // Caller guarantees the coordinates are in range for the active format.
        let fmt = self.format;
        if fmt == D3DFMT_A8R8G8B8 || fmt == D3DFMT_X8R8G8B8 || fmt == D3DFMT_UNKNOWN {
            unsafe {
                let p = self.data.add(off);
                let b = *p;
                let g = *p.add(1);
                let r = *p.add(2);
                let a = if fmt == D3DFMT_X8R8G8B8 { 255 } else { *p.add(3) };
                [r, g, b, a]
            }
        } else {
            let bpp = format_bytes_per_pixel(fmt) as usize;
            let off = (y as usize) * self.pitch + (x as usize) * bpp;
            unsafe {
                let s = core::slice::from_raw_parts(self.data.add(off), bpp);
                decode_pixel(s, fmt)
            }
        }
    }

    #[inline]
    fn texel_16(&self, x: i32, y: i32) -> [u8; 4] {
        let bpp = format_bytes_per_pixel(self.format) as usize;
        let off = (y as usize) * self.pitch + (x as usize) * bpp;
        unsafe {
            let s = core::slice::from_raw_parts(self.data.add(off), bpp);
            decode_pixel(s, self.format)
        }
    }

    #[inline]
    fn fetch(&self, x: i32, y: i32) -> [u8; 4] {
        let fmt = self.format;
        if fmt == D3DFMT_A8R8G8B8 || fmt == D3DFMT_X8R8G8B8 || fmt == D3DFMT_UNKNOWN {
            let off = (y as usize) * self.pitch + (x as usize) * 4;
            unsafe {
                let p = self.data.add(off);
                [
                    *p.add(2),
                    *p.add(1),
                    *p,
                    if fmt == D3DFMT_X8R8G8B8 { 255 } else { *p.add(3) },
                ]
            }
        } else {
            self.texel_16(x, y)
        }
    }

    #[inline]
    fn sample(&self, u: f32, v: f32) -> [u8; 4] {
        if u.is_nan() || v.is_nan() {
            return [0, 0, 0, 0];
        }
        if (self.addr_u == TADDR_BORDER && (u < 0.0 || u > 1.0))
            || (self.addr_v == TADDR_BORDER && (v < 0.0 || v > 1.0))
        {
            return [0, 0, 0, 0];
        }
        let w = self.width;
        let h = self.height;
        let uu = address_coord(u, self.addr_u);
        let vv = address_coord(v, self.addr_v);
        if !self.linear {
            let x = (uu * w as f32) as i32;
            let y = (vv * h as f32) as i32;
            let ix = if x < 0 {
                0
            } else if x >= w {
                w - 1
            } else {
                x
            };
            let iy = if y < 0 {
                0
            } else if y >= h {
                h - 1
            } else {
                y
            };
            return self.fetch(ix, iy);
        }
        let tx = uu * w as f32 - 0.5;
        let ty = vv * h as f32 - 0.5;
        let x0f = tx.floor();
        let y0f = ty.floor();
        let fx = tx - x0f;
        let fy = ty - y0f;
        let x0 = x0f as i32;
        let y0 = y0f as i32;
        let ix0 = tex_index(x0, w, self.addr_u);
        let ix1 = tex_index(x0 + 1, w, self.addr_u);
        let iy0 = tex_index(y0, h, self.addr_v);
        let iy1 = tex_index(y0 + 1, h, self.addr_v);
        let fx8 = (fx * 256.0) as i32;
        let fy8 = (fy * 256.0) as i32;
        // Pixel-aligned sprite: the filter reduces to a single texel.
        if fx8 == 0 && fy8 == 0 {
            return self.fetch(ix0, iy0);
        }
        let p00 = self.fetch(ix0, iy0);
        let p10 = self.fetch(ix1, iy0);
        let p01 = self.fetch(ix0, iy1);
        let p11 = self.fetch(ix1, iy1);
        let invx = 256 - fx8;
        let invy = 256 - fy8;
        let mut out = [0u8; 4];
        let mut i = 0usize;
        while i < 4 {
            let top = p00[i] as i32 * invx + p10[i] as i32 * fx8;
            let bot = p01[i] as i32 * invx + p11[i] as i32 * fx8;
            let val = (top * invy + bot * fy8) >> 16;
            out[i] = if val < 0 {
                0
            } else if val > 255 {
                255
            } else {
                val as u8
            };
            i += 1;
        }
        out
    }
}

fn make_tex_sampler(tex: *mut RendererTexture, sampler: &SamplerState) -> Option<TexSampler> {
    if tex.is_null() {
        return None;
    }
    unsafe {
        let s = &(*tex).surface;
        if s.data.is_empty() || s.width == 0 || s.height == 0 {
            return None;
        }
        let linear = sampler.magfilter >= 2 || sampler.minfilter >= 2;
        Some(TexSampler {
            data: s.data.as_ptr(),
            width: s.width as i32,
            height: s.height as i32,
            pitch: s.pitch.max(0) as usize,
            format: s.format,
            addr_u: sampler.address_u,
            addr_v: sampler.address_v,
            linear,
        })
    }
}

#[inline]
fn arg_base(
    arg: u32,
    diffuse: &[u8; 4],
    tex: &[u8; 4],
    tf: &[u8; 4],
    current: &[u8; 4],
) -> [u8; 4] {
    match arg & 0xF {
        TA_DIFFUSE => *diffuse,
        TA_CURRENT => *current,
        TA_TEXTURE => *tex,
        TA_TFACTOR => *tf,
        TA_SPECULAR => *diffuse,
        TA_TEMP => [0, 0, 0, 0],
        TA_CONSTANT => *tf,
        _ => *diffuse,
    }
}

#[inline]
fn eval_color_arg(
    arg: u32,
    diffuse: &[u8; 4],
    tex: &[u8; 4],
    tf: &[u8; 4],
    current: &[u8; 4],
) -> [u8; 4] {
    let mut c = arg_base(arg, diffuse, tex, tf, current);
    if (arg & TA_ALPHA) != 0 {
        let a = c[3];
        c = [a, a, a, c[3]];
    }
    if (arg & TA_COMPLEMENT) != 0 {
        c = [255 - c[0], 255 - c[1], 255 - c[2], 255 - c[3]];
    }
    if (arg & TA_ALPHAREPLICATE) != 0 {
        let a = c[3];
        c = [a, a, a, c[3]];
    }
    c
}

#[inline]
fn eval_alpha_arg(
    arg: u32,
    diffuse: &[u8; 4],
    tex: &[u8; 4],
    tf: &[u8; 4],
    current: &[u8; 4],
) -> u32 {
    let c = arg_base(arg, diffuse, tex, tf, current);
    let mut a = if (arg & TA_ALPHA) != 0 {
        // Use the color channel average? D3DTA_ALPHA on an alpha arg selects
        // the color; keep the base alpha as the closest approximation.
        c[3]
    } else {
        c[3]
    } as u32;
    if (arg & TA_COMPLEMENT) != 0 {
        a = 255 - a;
    }
    a
}

#[inline]
fn op_channel(op: u32, a: u32, b: u32, blend_alpha: u32) -> u32 {
    match op {
        TOP_DISABLE | TOP_SELECTARG1 => a,
        TOP_SELECTARG2 => b,
        TOP_MODULATE => mul8(a, b),
        TOP_MODULATE2X => (mul8(a, b) * 2).min(255),
        TOP_MODULATE4X => (mul8(a, b) * 4).min(255),
        TOP_ADD => (a + b).min(255),
        TOP_ADDSIGNED => {
            let v = a as i32 + b as i32 - 128;
            if v < 0 {
                0
            } else if v > 255 {
                255
            } else {
                v as u32
            }
        }
        TOP_ADDSIGNED2X => {
            let v = (a as i32 + b as i32 - 128) * 2;
            if v < 0 {
                0
            } else if v > 255 {
                255
            } else {
                v as u32
            }
        }
        TOP_SUBTRACT => a.saturating_sub(b),
        TOP_ADDSMOOTH => (a + b).saturating_sub(mul8(a, b)).min(255),
        TOP_BLENDDIFFUSEALPHA
        | TOP_BLENDTEXTUREALPHA
        | TOP_BLENDFACTORALPHA
        | TOP_BLENDCURRENTALPHA
        | TOP_BLENDTEXTUREALPHAPM => {
            let ba = blend_alpha.min(255) as u32;
            mul8(a, ba) + mul8(b, 255 - ba)
        }
        _ => mul8(a, b),
    }
}

fn shade_generic(
    cfg: &ShaderConfig,
    diffuse: &[u8; 4],
    tex: &[u8; 4],
) -> [u8; 4] {
    let tf = &cfg.tf;
    let current = *diffuse;
    let a1 = eval_color_arg(cfg.colorarg1, diffuse, tex, tf, &current);
    let a2 = eval_color_arg(cfg.colorarg2, diffuse, tex, tf, &current);
    let blend_alpha = match cfg.colorop {
        TOP_BLENDDIFFUSEALPHA => diffuse[3] as u32,
        TOP_BLENDTEXTUREALPHA => tex[3] as u32,
        TOP_BLENDFACTORALPHA => tf[3] as u32,
        TOP_BLENDCURRENTALPHA => current[3] as u32,
        TOP_BLENDTEXTUREALPHAPM => tex[3] as u32,
        _ => 128,
    };
    let r = op_channel(cfg.colorop, a1[0] as u32, a2[0] as u32, blend_alpha) as u8;
    let g = op_channel(cfg.colorop, a1[1] as u32, a2[1] as u32, blend_alpha) as u8;
    let b = op_channel(cfg.colorop, a1[2] as u32, a2[2] as u32, blend_alpha) as u8;

    let aa1 = eval_alpha_arg(cfg.alphaarg1, diffuse, tex, tf, &current);
    let aa2 = eval_alpha_arg(cfg.alphaarg2, diffuse, tex, tf, &current);
    let alpha_blend = match cfg.alphaop {
        TOP_BLENDDIFFUSEALPHA => diffuse[3] as u32,
        TOP_BLENDTEXTUREALPHA => tex[3] as u32,
        TOP_BLENDFACTORALPHA => tf[3] as u32,
        TOP_BLENDCURRENTALPHA => current[3] as u32,
        _ => 128,
    };
    let al = op_channel(cfg.alphaop, aa1, aa2, alpha_blend) as u8;
    [r, g, b, al]
}

fn shade_pixel_core(
    pixels: &mut [u8],
    depth_buf: &mut [f32],
    width: u32,
    x: i32,
    y: i32,
    depth: f32,
    u: f32,
    v: f32,
    r: f32,
    g: f32,
    b: f32,
    a: f32,
    fog: f32,
    cfg: &RasterConfig,
) {
    let idx = (y as u32).wrapping_mul(width).wrapping_add(x as u32) as usize;
    let p = idx.wrapping_mul(4);
    if p + 3 >= pixels.len() || idx >= depth_buf.len() {
        return;
    }
    let rs = &cfg.rs;
    if rs.zenable != 0 && !z_compare(rs.zfunc, depth, depth_buf[idx]) {
        return;
    }
    let diffuse = [
        to_u8_clamped(r),
        to_u8_clamped(g),
        to_u8_clamped(b),
        to_u8_clamped(a),
    ];
    let white = [255u8, 255, 255, 255];
    let tex = if cfg.shader.needs_texture {
        match &cfg.tex {
            Some(s) => s.sample(u, v),
            None => white,
        }
    } else {
        white
    };
    let mut src = match cfg.shader.kind {
        ShadeKind::DiffuseOnly => diffuse,
        ShadeKind::TexOnly => tex,
        ShadeKind::TexModDiffuse => mul4(tex, diffuse),
        ShadeKind::TexModTFactor => mul4(tex, cfg.shader.tf),
        ShadeKind::Generic => shade_generic(&cfg.shader, &diffuse, &tex),
    };
    if rs.fogenable != 0 && fog < 1.0 {
        let f = if fog > 0.0 { fog } else { 0.0 };
        let inv = 1.0 - f;
        src[0] = to_u8_clamped(src[0] as f32 * f + cfg.fog_r * inv);
        src[1] = to_u8_clamped(src[1] as f32 * f + cfg.fog_g * inv);
        src[2] = to_u8_clamped(src[2] as f32 * f + cfg.fog_b * inv);
    }
    if rs.alphatestenable != 0 && !alpha_pass(rs.alphafunc, rs.alpharef, src[3]) {
        return;
    }
    if rs.zenable != 0 && rs.zwriteenable != 0 {
        depth_buf[idx] = depth;
    }
    // A fully transparent source leaves RGB(A) as is under these blend modes.
    if src[3] == 0
        && rs.alphablendenable != 0
        && rs.separatealphablendenable == 0
        && rs.blendop == BLENDOP_ADD
        && rs.srcblend == BLEND_SRCALPHA
        && (rs.destblend == BLEND_INVSRCALPHA || rs.destblend == BLEND_ONE)
    {
        if !cfg.has_alpha && (rs.colorwriteenable & 8) != 0 {
            pixels[p + 3] = 255;
        }
        return;
    }
    write_pixel(&mut pixels[p..p + 4], src, rs, rs.texturefactor, cfg.has_alpha);
}

// ---------------------------------------------------------------------------
// Surface / texture / vertex-buffer vtables and functions
// ---------------------------------------------------------------------------

fn surface_vtable() -> *mut D3d9SurfaceVtableView {
    &RENDERER_SURFACE_VTABLE.0 as *const D3d9SurfaceVtableView as *mut D3d9SurfaceVtableView
}

fn texture_vtable() -> *mut D3d9TextureVtableView {
    &RENDERER_TEXTURE_VTABLE.0 as *const D3d9TextureVtableView as *mut D3d9TextureVtableView
}

fn vertex_buffer_vtable() -> *mut D3d9VertexBufferVtableView {
    &RENDERER_VERTEX_BUFFER_VTABLE.0 as *const D3d9VertexBufferVtableView
        as *mut D3d9VertexBufferVtableView
}

unsafe extern "system" fn renderer_surface_release(surface: *mut D3d9SurfaceView) -> u32 {
    if surface.is_null() {
        return 0;
    }
    let s = surface as *mut RendererSurface;
    if (*s).refcount > 0 {
        (*s).refcount -= 1;
    }
    if (*s).refcount == 0 {
        if !(*s).owned_by_texture && !matches!((*s).storage, SurfaceStorage::Backbuffer) {
            drop(Box::from_raw(s));
        }
    }
    0
}

unsafe extern "system" fn renderer_surface_get_desc(
    surface: *mut D3d9SurfaceView,
    description: *mut D3d9SurfaceDescriptionView,
) -> i32 {
    if surface.is_null() || description.is_null() {
        return -1;
    }
    let s = surface as *mut RendererSurface;
    (*description).format = (*s).format;
    (*description).resourceType = (*s).resource_type;
    (*description).usage = (*s).usage;
    (*description).pool = (*s).pool;
    (*description).multisampleType = 0;
    (*description).multisampleQuality = 0;
    (*description).width = (*s).width;
    (*description).height = (*s).height;
    0
}

unsafe extern "system" fn renderer_surface_lock_rect(
    surface: *mut D3d9SurfaceView,
    locked: *mut D3d9LockedRectView,
    rectangle: *const c_void,
    _flags: u32,
) -> i32 {
    if surface.is_null() || locked.is_null() {
        return -1;
    }
    let s = surface as *mut RendererSurface;
    let w = (*s).width as i32;
    let h = (*s).height as i32;
    let (left, top, right, bottom) = if rectangle.is_null() {
        (0, 0, w, h)
    } else {
        let r = &*(rectangle as *const D3d9RectView);
        (
            r.left.max(0),
            r.top.max(0),
            r.right.min(w),
            r.bottom.min(h),
        )
    };
    if left >= right || top >= bottom {
        return -1;
    }
    let bpp = format_bytes_per_pixel((*s).format) as usize;
    let pitch = (*s).pitch as usize;
    if matches!((*s).storage, SurfaceStorage::Backbuffer) {
        let need = pitch.saturating_mul((*s).height as usize);
        if (*s).lock_data.len() != need {
            (*s).lock_data.resize(need, 0);
        }
        let r = Renderer::global();
        r.sync_cpu();
        let bw = r.width as i32;
        let bh = r.height as i32;
        for y in 0..h {
            for x in 0..w {
                let px = if x < bw && y < bh {
                    let idx = ((y as u32) * r.width + x as u32) as usize * 4;
                    if idx + 3 < r.pixels.len() {
                        [
                            r.pixels[idx],
                            r.pixels[idx + 1],
                            r.pixels[idx + 2],
                            r.pixels[idx + 3],
                        ]
                    } else {
                        [0, 0, 0, 0]
                    }
                } else {
                    [0, 0, 0, 0]
                };
                let off = (y as usize) * pitch + (x as usize) * bpp;
                let lock_vec: &mut Vec<u8> = &mut (*s).lock_data;
                if off + bpp <= lock_vec.len() {
                    encode_pixel(px, (*s).format, &mut lock_vec[off..off + bpp]);
                }
            }
        }
        (*s).locked = true;
        (*locked).pitch = (*s).pitch;
        (*locked).bits = (*s)
            .lock_data
            .as_mut_ptr()
            .add((top as usize) * pitch + (left as usize) * bpp) as *mut c_void;
        return 0;
    }
    if (*s).data.is_empty() {
        return -1;
    }
    (*s).locked = true;
    (*locked).pitch = (*s).pitch;
    (*locked).bits = (*s)
        .data
        .as_mut_ptr()
        .add((top as usize) * pitch + (left as usize) * bpp) as *mut c_void;
    0
}

unsafe extern "system" fn renderer_surface_unlock_rect(
    surface: *mut D3d9SurfaceView,
) -> i32 {
    if surface.is_null() {
        return -1;
    }
    let s = surface as *mut RendererSurface;
    if matches!((*s).storage, SurfaceStorage::Backbuffer) && (*s).locked {
        let w = (*s).width as i32;
        let h = (*s).height as i32;
        let bpp = format_bytes_per_pixel((*s).format) as usize;
        let pitch = (*s).pitch.max(0) as usize;
        let r = Renderer::global();
        for y in 0..h {
            for x in 0..w {
                if (x as u32) >= r.width || (y as u32) >= r.height {
                    continue;
                }
                let off = (y as usize) * pitch + (x as usize) * bpp;
                let lock_vec: &Vec<u8> = &(*s).lock_data;
                if off + bpp <= lock_vec.len() {
                    let px = decode_pixel(&lock_vec[off..off + bpp], (*s).format);
                    let idx = ((y as u32) * r.width + x as u32) as usize * 4;
                    if idx + 3 < r.pixels.len() {
                        r.pixels[idx] = px[0];
                        r.pixels[idx + 1] = px[1];
                        r.pixels[idx + 2] = px[2];
                        r.pixels[idx + 3] = if r.backbuffer_has_alpha { px[3] } else { 255 };
                    }
                }
            }
        }
    }
    if matches!((*s).storage, SurfaceStorage::Backbuffer) {
        let r = Renderer::global();
        r.cpu_dirty = r.gpu;
    } else {
        Renderer::global().gpu_textures.remove(&(s as usize));
    }
    (*s).locked = false;
    0
}

const RENDERER_SURFACE_VTABLE: VtableCell<D3d9SurfaceVtableView> =
    VtableCell(D3d9SurfaceVtableView {
        QueryInterface: NULL_PTR,
        AddRef: NULL_PTR,
        Release: Some(renderer_surface_release),
        slots00CTo02C: [NULL_PTR; 9],
        GetDesc: Some(renderer_surface_get_desc),
        LockRect: Some(renderer_surface_lock_rect),
        UnlockRect: Some(renderer_surface_unlock_rect),
    });

unsafe extern "system" fn renderer_texture_release(texture: *mut D3d9TextureView) -> u32 {
    if texture.is_null() {
        return 0;
    }
    let tex = texture as *mut RendererTexture;
    if (*tex).refcount > 0 {
        (*tex).refcount -= 1;
    }
    if (*tex).refcount == 0 {
        let r = Renderer::global();
        if r.bound_texture == tex {
            r.bound_texture = null_mut();
        }
        let key = &(*tex).surface as *const RendererSurface as usize;
        r.gpu_textures.remove(&key);
        if r.gpu {
            crate::GpuBackend::free(key as u32);
        }
        drop(Box::from_raw(tex));
    }
    0
}

unsafe extern "system" fn renderer_texture_set_priority(
    texture: *mut D3d9TextureView,
    priority: u32,
) -> u32 {
    if texture.is_null() {
        return 0;
    }
    let tex = texture as *mut RendererTexture;
    let old = (*tex).priority;
    (*tex).priority = priority;
    old
}

unsafe extern "system" fn renderer_texture_preload(_texture: *mut D3d9TextureView) {}

unsafe extern "system" fn renderer_texture_get_level_desc(
    texture: *mut D3d9TextureView,
    level: u32,
    description: *mut D3d9SurfaceDescriptionView,
) -> i32 {
    if texture.is_null() || description.is_null() {
        return -1;
    }
    let tex = texture as *mut RendererTexture;
    if level >= (*tex).levels {
        return -1;
    }
    (*description).format = (*tex).format;
    (*description).resourceType = 3; // D3DRTYPE_TEXTURE
    (*description).usage = 0;
    (*description).pool = (*tex).pool;
    (*description).multisampleType = 0;
    (*description).multisampleQuality = 0;
    (*description).width = (*tex).width;
    (*description).height = (*tex).height;
    0
}

unsafe extern "system" fn renderer_texture_get_surface_level(
    texture: *mut D3d9TextureView,
    level: u32,
    surface: *mut *mut D3d9SurfaceView,
) -> i32 {
    if texture.is_null() || surface.is_null() {
        return -1;
    }
    *surface = null_mut();
    let tex = texture as *mut RendererTexture;
    if level >= (*tex).levels {
        return -1;
    }
    let surf: *mut RendererSurface = &mut (*tex).surface;
    (*surf).refcount += 1;
    *surface = surf as *mut D3d9SurfaceView;
    0
}

const RENDERER_TEXTURE_VTABLE: VtableCell<D3d9TextureVtableView> =
    VtableCell(D3d9TextureVtableView {
        QueryInterface: NULL_PTR,
        AddRef: NULL_PTR,
        Release: Some(renderer_texture_release),
        slots00CTo018: [NULL_PTR; 4],
        SetPriority: Some(renderer_texture_set_priority),
        GetPriority: NULL_PTR,
        PreLoad: Some(renderer_texture_preload),
        slots028To040: [NULL_PTR; 7],
        GetLevelDesc: Some(renderer_texture_get_level_desc),
        GetSurfaceLevel: Some(renderer_texture_get_surface_level),
    });

unsafe extern "system" fn renderer_vb_lock(
    buffer: *mut D3d9VertexBufferView,
    offset: u32,
    size: u32,
    data: *mut *mut c_void,
    _flags: u32,
) -> i32 {
    if buffer.is_null() || data.is_null() {
        return -1;
    }
    let vb = buffer as *mut RendererVertexBuffer;
    let len = (*vb).data.len();
    let offset = offset as usize;
    if offset > len {
        return -1;
    }
    let remaining = len - offset;
    let lock_size = if size == 0 {
        remaining
    } else {
        (size as usize).min(remaining)
    };
    *data = (*vb).data.as_mut_ptr().add(offset) as *mut c_void;
    let _ = lock_size;
    (*vb).locked = true;
    0
}

unsafe extern "system" fn renderer_vb_unlock(buffer: *mut D3d9VertexBufferView) -> i32 {
    if buffer.is_null() {
        return -1;
    }
    let vb = buffer as *mut RendererVertexBuffer;
    (*vb).locked = false;
    0
}

const RENDERER_VERTEX_BUFFER_VTABLE: VtableCell<D3d9VertexBufferVtableView> =
    VtableCell(D3d9VertexBufferVtableView {
        slots000To028: [NULL_PTR; 11],
        Lock: Some(renderer_vb_lock),
        Unlock: Some(renderer_vb_unlock),
    });

// ---------------------------------------------------------------------------
// Object allocation helpers
// ---------------------------------------------------------------------------

unsafe fn create_texture_object(
    width: u32,
    height: u32,
    format: u32,
    pool: u32,
    levels: u32,
) -> *mut RendererTexture {
    if width == 0 || height == 0 {
        return null_mut();
    }
    let fmt = normalize_format(format);
    let bpp = format_bytes_per_pixel(fmt);
    let pitch = width.saturating_mul(bpp);
    let size = (pitch as usize).saturating_mul(height as usize);
    let levels = if levels == 0 { 1 } else { levels.max(1) };
    let tex = Box::new(RendererTexture {
        view: D3d9TextureView {
            vtable: texture_vtable(),
        },
        refcount: 1,
        width,
        height,
        format: fmt,
        levels,
        pool,
        priority: 0,
        surface: RendererSurface {
            vtable: surface_vtable(),
            refcount: 1,
            format: fmt,
            width,
            height,
            pitch: pitch as i32,
            pool,
            usage: 0,
            resource_type: 1,
            is_render_target: false,
            owned_by_texture: true,
            storage: SurfaceStorage::Owned,
            data: vec![0u8; size],
            lock_data: Vec::new(),
            locked: false,
        },
    });
    Box::into_raw(tex)
}

unsafe fn alloc_surface(
    width: u32,
    height: u32,
    format: u32,
    pool: u32,
    is_render_target: bool,
) -> *mut RendererSurface {
    if width == 0 || height == 0 {
        return null_mut();
    }
    let fmt = normalize_format(format);
    let bpp = format_bytes_per_pixel(fmt);
    let pitch = width.saturating_mul(bpp);
    let size = (pitch as usize).saturating_mul(height as usize);
    Box::into_raw(Box::new(RendererSurface {
        vtable: surface_vtable(),
        refcount: 1,
        format: fmt,
        width,
        height,
        pitch: pitch as i32,
        pool,
        usage: 0,
        resource_type: 1,
        is_render_target,
        owned_by_texture: false,
        storage: SurfaceStorage::Owned,
        data: vec![0u8; size],
        lock_data: Vec::new(),
        locked: false,
    }))
}

// ---------------------------------------------------------------------------
// Surface read/write and blitting
// ---------------------------------------------------------------------------

unsafe fn surface_read_pixel(s: *mut RendererSurface, x: i32, y: i32) -> [u8; 4] {
    if s.is_null() || x < 0 || y < 0 || x >= (*s).width as i32 || y >= (*s).height as i32 {
        return [0, 0, 0, 0];
    }
    if matches!((*s).storage, SurfaceStorage::Backbuffer) {
        let r = Renderer::global();
        r.sync_cpu();
        let idx = ((y as u32) * r.width + x as u32) as usize * 4;
        if idx + 3 < r.pixels.len() {
            return [
                r.pixels[idx],
                r.pixels[idx + 1],
                r.pixels[idx + 2],
                r.pixels[idx + 3],
            ];
        }
        return [0, 0, 0, 0];
    }
    let bpp = format_bytes_per_pixel((*s).format) as usize;
    let off = (y as usize) * ((*s).pitch.max(0) as usize) + (x as usize) * bpp;
    let data: &Vec<u8> = &(*s).data;
    if off + bpp <= data.len() {
        decode_pixel(&data[off..off + bpp], (*s).format)
    } else {
        [0, 0, 0, 0]
    }
}

unsafe fn surface_write_pixel(s: *mut RendererSurface, x: i32, y: i32, rgba: [u8; 4]) {
    if s.is_null() || x < 0 || y < 0 || x >= (*s).width as i32 || y >= (*s).height as i32 {
        return;
    }
    if matches!((*s).storage, SurfaceStorage::Backbuffer) {
        let r = Renderer::global();
        r.sync_cpu();
        r.cpu_dirty = r.gpu;
        if (x as u32) < r.width && (y as u32) < r.height {
            let idx = ((y as u32) * r.width + x as u32) as usize * 4;
            if idx + 3 < r.pixels.len() {
                r.pixels[idx] = rgba[0];
                r.pixels[idx + 1] = rgba[1];
                r.pixels[idx + 2] = rgba[2];
                r.pixels[idx + 3] = if r.backbuffer_has_alpha { rgba[3] } else { 255 };
            }
        }
        return;
    }
    let bpp = format_bytes_per_pixel((*s).format) as usize;
    let off = (y as usize) * ((*s).pitch.max(0) as usize) + (x as usize) * bpp;
    Renderer::global().gpu_textures.remove(&(s as usize));
    let data: &mut Vec<u8> = &mut (*s).data;
    if off + bpp <= data.len() {
        encode_pixel(rgba, (*s).format, &mut data[off..off + bpp]);
    }
}

#[inline]
fn rgba_at(rgba: &[u8], w: i32, h: i32, x: i32, y: i32) -> [u8; 4] {
    if x < 0 || y < 0 || x >= w || y >= h {
        return [0, 0, 0, 0];
    }
    let o = ((y * w + x) as usize) * 4;
    if o + 3 < rgba.len() {
        [rgba[o], rgba[o + 1], rgba[o + 2], rgba[o + 3]]
    } else {
        [0, 0, 0, 0]
    }
}

#[inline]
fn apply_color_key(px: [u8; 4], color_key: u32) -> [u8; 4] {
    if color_key == 0 {
        return px;
    }
    let kr = ((color_key >> 16) & 0xff) as u8;
    let kg = ((color_key >> 8) & 0xff) as u8;
    let kb = (color_key & 0xff) as u8;
    let ka = ((color_key >> 24) & 0xff) as u8;
    if px[0] == kr && px[1] == kg && px[2] == kb && (ka == 0 || px[3] == ka || px[3] == 255) {
        [0, 0, 0, 0]
    } else {
        px
    }
}

fn filter_is_linear(filter: u32) -> bool {
    if filter == 0xFFFF_FFFF || filter == 0 {
        return true;
    }
    (filter & (D3DX_FILTER_LINEAR | D3DX_FILTER_TRIANGLE | D3DX_FILTER_BOX)) != 0
}

unsafe fn load_rgba_into_surface(
    dst: *mut RendererSurface,
    dst_rect: D3d9RectView,
    rgba: &[u8],
    src_w: i32,
    src_h: i32,
    src_rect: D3d9RectView,
    linear: bool,
    color_key: u32,
) -> i32 {
    if dst.is_null() {
        return -1;
    }
    let dw = dst_rect.right - dst_rect.left;
    let dh = dst_rect.bottom - dst_rect.top;
    let sw = src_rect.right - src_rect.left;
    let sh = src_rect.bottom - src_rect.top;
    if dw <= 0 || dh <= 0 || sw <= 0 || sh <= 0 {
        return -1;
    }
    let surf_w = (*dst).width as i32;
    let surf_h = (*dst).height as i32;
    let dx0 = dst_rect.left.max(0);
    let dy0 = dst_rect.top.max(0);
    let dx1 = dst_rect.right.min(surf_w);
    let dy1 = dst_rect.bottom.min(surf_h);
    if dx0 >= dx1 || dy0 >= dy1 {
        return 0;
    }
    let same_size = dw == sw && dh == sh;
    let x_min = src_rect.left;
    let x_max = src_rect.right - 1;
    let y_min = src_rect.top;
    let y_max = src_rect.bottom - 1;
    let mut y = dy0;
    while y < dy1 {
        let oy = y - dst_rect.top;
        let mut x = dx0;
        while x < dx1 {
            let ox = x - dst_rect.left;
            let mut px: [u8; 4];
            if same_size {
                let sx = src_rect.left + ox;
                let sy = src_rect.top + oy;
                px = rgba_at(rgba, src_w, src_h, sx, sy);
            } else if linear {
                let fx = ((ox as f32 + 0.5) * sw as f32 / dw as f32) - 0.5
                    + src_rect.left as f32;
                let fy = ((oy as f32 + 0.5) * sh as f32 / dh as f32) - 0.5
                    + src_rect.top as f32;
                let x0 = fx.floor() as i32;
                let y0 = fy.floor() as i32;
                let tx = fx - x0 as f32;
                let ty = fy - y0 as f32;
                let cx0 = x0.clamp(x_min, x_max);
                let cx1 = (x0 + 1).clamp(x_min, x_max);
                let cy0 = y0.clamp(y_min, y_max);
                let cy1 = (y0 + 1).clamp(y_min, y_max);
                let p00 = rgba_at(rgba, src_w, src_h, cx0, cy0);
                let p10 = rgba_at(rgba, src_w, src_h, cx1, cy0);
                let p01 = rgba_at(rgba, src_w, src_h, cx0, cy1);
                let p11 = rgba_at(rgba, src_w, src_h, cx1, cy1);
                px = [0; 4];
                let mut c = 0usize;
                while c < 4 {
                    let top = p00[c] as f32 * (1.0 - tx) + p10[c] as f32 * tx;
                    let bot = p01[c] as f32 * (1.0 - tx) + p11[c] as f32 * tx;
                    px[c] = (top * (1.0 - ty) + bot * ty + 0.5) as u8;
                    c += 1;
                }
            } else {
                let sx = src_rect.left + (ox * sw) / dw;
                let sy = src_rect.top + (oy * sh) / dh;
                px = rgba_at(rgba, src_w, src_h, sx, sy);
            }
            if color_key != 0 {
                px = apply_color_key(px, color_key);
            }
            surface_write_pixel(dst, x, y, px);
            x += 1;
        }
        y += 1;
    }
    0
}

unsafe fn blit_surface_to_surface(
    dst: *mut RendererSurface,
    dst_rect: D3d9RectView,
    src: *mut RendererSurface,
    src_rect: D3d9RectView,
    linear: bool,
    color_key: u32,
) -> i32 {
    if dst.is_null() || src.is_null() {
        return -1;
    }
    let sl = src_rect.left.max(0);
    let st = src_rect.top.max(0);
    let sr = src_rect.right.min((*src).width as i32);
    let sb = src_rect.bottom.min((*src).height as i32);
    if sl >= sr || st >= sb {
        return -1;
    }
    let cw = sr - sl;
    let ch = sb - st;
    let mut rgba = vec![0u8; (cw as usize) * (ch as usize) * 4];
    let mut y = 0i32;
    while y < ch {
        let mut x = 0i32;
        while x < cw {
            let p = surface_read_pixel(src, sl + x, st + y);
            let o = ((y * cw + x) as usize) * 4;
            rgba[o] = p[0];
            rgba[o + 1] = p[1];
            rgba[o + 2] = p[2];
            rgba[o + 3] = p[3];
            x += 1;
        }
        y += 1;
    }
    let src_full = D3d9RectView {
        left: 0,
        top: 0,
        right: cw,
        bottom: ch,
    };
    load_rgba_into_surface(dst, dst_rect, &rgba, cw, ch, src_full, linear, color_key)
}

// ---------------------------------------------------------------------------
// Image file decoding (BMP, TGA, uncompressed DDS)
// ---------------------------------------------------------------------------

struct DecodedImage {
    width: u32,
    height: u32,
    rgba: Vec<u8>,
}

fn rd_u16(data: &[u8], off: usize) -> Option<u16> {
    if off + 2 > data.len() {
        return None;
    }
    Some(u16::from_le_bytes([data[off], data[off + 1]]))
}

fn rd_u32(data: &[u8], off: usize) -> Option<u32> {
    if off + 4 > data.len() {
        return None;
    }
    Some(u32::from_le_bytes([
        data[off],
        data[off + 1],
        data[off + 2],
        data[off + 3],
    ]))
}

fn rd_i32(data: &[u8], off: usize) -> Option<i32> {
    rd_u32(data, off).map(|v| v as i32)
}

fn decode_bmp(data: &[u8]) -> Option<DecodedImage> {
    if data.len() < 54 || &data[0..2] != b"BM" {
        return None;
    }
    let pixel_offset = rd_u32(data, 10)? as usize;
    let dib_size = rd_u32(data, 14)?;
    if dib_size < 40 {
        return None;
    }
    let width = rd_i32(data, 18)?;
    let height_raw = rd_i32(data, 22)?;
    let planes = rd_u16(data, 26)?;
    let bpp = rd_u16(data, 28)?;
    let compression = rd_u32(data, 30)?;
    if planes != 1 || width <= 0 || height_raw == 0 {
        return None;
    }
    let top_down = height_raw < 0;
    let height = height_raw.unsigned_abs();
    let w = width as usize;
    let h = height as usize;
    if !(compression == 0 || (compression == 3 && bpp == 32)) {
        return None;
    }
    if bpp != 24 && bpp != 32 && bpp != 8 {
        return None;
    }
    let palette_offset = 14usize + dib_size as usize;
    let mut palette: Vec<[u8; 4]> = Vec::new();
    if bpp == 8 {
        let colors = rd_u32(data, 46).unwrap_or(256) as usize;
        let count = if colors == 0 { 256 } else { colors };
        if palette_offset + count * 4 > data.len() {
            return None;
        }
        let mut i = 0usize;
        while i < count {
            let p = palette_offset + i * 4;
            palette.push([data[p + 2], data[p + 1], data[p], 255]);
            i += 1;
        }
    }
    let bpp_bytes = (bpp / 8) as usize;
    let row_size = ((w * bpp_bytes + 3) / 4) * 4;
    if pixel_offset + row_size * h > data.len() {
        return None;
    }
    let mut rgba = vec![0u8; w * h * 4];
    let mut y = 0usize;
    while y < h {
        let src_y = if top_down { y } else { h - 1 - y };
        let row = pixel_offset + src_y * row_size;
        let mut x = 0usize;
        while x < w {
            let p = row + x * bpp_bytes;
            let px = match bpp {
                24 => [data[p + 2], data[p + 1], data[p], 255],
                32 => [data[p + 2], data[p + 1], data[p], data[p + 3]],
                8 => {
                    let idx = data[p] as usize;
                    *palette.get(idx).unwrap_or(&[0, 0, 0, 255])
                }
                _ => [0, 0, 0, 255],
            };
            let o = (y * w + x) * 4;
            rgba[o] = px[0];
            rgba[o + 1] = px[1];
            rgba[o + 2] = px[2];
            rgba[o + 3] = px[3];
            x += 1;
        }
        y += 1;
    }
    Some(DecodedImage {
        width: w as u32,
        height: h as u32,
        rgba,
    })
}

fn decode_tga(data: &[u8]) -> Option<DecodedImage> {
    if data.len() < 18 {
        return None;
    }
    let cmap_type = data[1];
    let image_type = data[2];
    let w = rd_u16(data, 12).unwrap_or(0) as i32;
    let h = rd_u16(data, 14).unwrap_or(0) as i32;
    let bpp = data[16];
    let descriptor = data[17];
    if cmap_type != 0 || w <= 0 || h <= 0 {
        return None;
    }
    if !(image_type == 2 || image_type == 10) || (bpp != 24 && bpp != 32) {
        return None;
    }
    let bpp_bytes = (bpp / 8) as usize;
    let total = (w as usize) * (h as usize);
    if total == 0 {
        return None;
    }
    let top_origin = (descriptor & 0x20) != 0;
    let right_to_left = (descriptor & 0x10) != 0;
    let mut pixels = vec![0u8; total * 4];
    let mut pos = 18usize;
    let mut index = 0usize;
    let mut put_pixel = |index: usize, b: u8, g: u8, r: u8, a: u8| {
        let col = index % w as usize;
        let row = index / w as usize;
        let x = if right_to_left { w as usize - 1 - col } else { col };
        let y = if top_origin { row } else { h as usize - 1 - row };
        let o = (y * w as usize + x) * 4;
        pixels[o] = r;
        pixels[o + 1] = g;
        pixels[o + 2] = b;
        pixels[o + 3] = a;
    };
    if image_type == 2 {
        if pos + total * bpp_bytes > data.len() {
            return None;
        }
        while index < total {
            let p = pos + index * bpp_bytes;
            let b = data[p];
            let g = data[p + 1];
            let r = data[p + 2];
            let a = if bpp_bytes == 4 { data[p + 3] } else { 255 };
            put_pixel(index, b, g, r, a);
            index += 1;
        }
    } else {
        while index < total {
            if pos >= data.len() {
                return None;
            }
            let header = data[pos];
            pos += 1;
            let count = ((header & 0x7f) as usize) + 1;
            if (header & 0x80) != 0 {
                if pos + bpp_bytes > data.len() {
                    return None;
                }
                let b = data[pos];
                let g = data[pos + 1];
                let r = data[pos + 2];
                let a = if bpp_bytes == 4 { data[pos + 3] } else { 255 };
                pos += bpp_bytes;
                let mut k = 0usize;
                while k < count && index < total {
                    put_pixel(index, b, g, r, a);
                    index += 1;
                    k += 1;
                }
            } else {
                if pos + count * bpp_bytes > data.len() {
                    return None;
                }
                let mut k = 0usize;
                while k < count && index < total {
                    let p = pos + k * bpp_bytes;
                    let b = data[p];
                    let g = data[p + 1];
                    let r = data[p + 2];
                    let a = if bpp_bytes == 4 { data[p + 3] } else { 255 };
                    put_pixel(index, b, g, r, a);
                    index += 1;
                    k += 1;
                }
                pos += count * bpp_bytes;
            }
        }
    }
    Some(DecodedImage {
        width: w as u32,
        height: h as u32,
        rgba: pixels,
    })
}

fn extract_mask(v: u32, mask: u32) -> u8 {
    if mask == 0 {
        return 0;
    }
    let shift = mask.trailing_zeros();
    let bits = mask.count_ones();
    let raw = if bits >= 32 {
        v >> shift
    } else {
        (v >> shift) & ((1u32 << bits) - 1)
    };
    if bits >= 8 {
        (raw >> (bits - 8)) as u8
    } else {
        let max = (1u32 << bits) - 1;
        ((raw * 255 + max / 2) / max) as u8
    }
}

fn decode_dds(data: &[u8]) -> Option<DecodedImage> {
    if data.len() < 128 || &data[0..4] != b"DDS " {
        return None;
    }
    let height = rd_u32(data, 12)? as usize;
    let width = rd_u32(data, 16)? as usize;
    let fourcc = &data[84..88];
    let rgb_bits = rd_u32(data, 88)?;
    let rmask = rd_u32(data, 92)?;
    let gmask = rd_u32(data, 96)?;
    let bmask = rd_u32(data, 100)?;
    let amask = rd_u32(data, 104)?;
    if width == 0 || height == 0 {
        return None;
    }
    if fourcc != [0, 0, 0, 0] {
        return None; // compressed DXT unsupported
    }
    if rgb_bits != 24 && rgb_bits != 32 {
        return None;
    }
    let bpp = (rgb_bits / 8) as usize;
    let row_bytes = width.checked_mul(bpp)?;
    let total = row_bytes.checked_mul(height)?;
    if 128 + total > data.len() {
        return None;
    }
    let mut rgba = vec![0u8; width * height * 4];
    let mut y = 0usize;
    while y < height {
        let mut x = 0usize;
        while x < width {
            let p = 128 + y * row_bytes + x * bpp;
            let v = if bpp == 4 {
                u32::from_le_bytes([data[p], data[p + 1], data[p + 2], data[p + 3]])
            } else {
                (data[p] as u32) | ((data[p + 1] as u32) << 8) | ((data[p + 2] as u32) << 16)
            };
            let r = extract_mask(v, rmask);
            let g = extract_mask(v, gmask);
            let b = extract_mask(v, bmask);
            let a = if amask != 0 { extract_mask(v, amask) } else { 255 };
            let o = (y * width + x) * 4;
            rgba[o] = r;
            rgba[o + 1] = g;
            rgba[o + 2] = b;
            rgba[o + 3] = a;
            x += 1;
        }
        y += 1;
    }
    Some(DecodedImage {
        width: width as u32,
        height: height as u32,
        rgba,
    })
}

fn decode_image(data: &[u8]) -> Option<DecodedImage> {
    if data.is_empty() {
        return None;
    }
    if data.len() >= 4 && &data[0..4] == b"DDS " {
        return decode_dds(data);
    }
    if data.len() >= 2 && &data[0..2] == b"BM" {
        return decode_bmp(data);
    }
    decode_tga(data)
}

// ---------------------------------------------------------------------------
// D3DX helpers (public: wire into AnmManager.rs / TextRenderer.rs)
// ---------------------------------------------------------------------------

unsafe fn write_image_info(info: *mut c_void, img: &DecodedImage) {
    if info.is_null() {
        return;
    }
    let out = info as *mut D3d9ImageInfoView;
    (*out).width = img.width;
    (*out).height = img.height;
    (*out).depth = 32;
    (*out).mipLevels = 1;
    (*out).format = D3DFMT_A8R8G8B8;
    (*out).resourceType = 3; // D3DRTYPE_TEXTURE
    (*out).imageFileFormat = 0;
}

// D3DXCreateTexture
pub unsafe fn D3DXCreateTexture(
    _device: *mut D3d9DeviceView,
    width: u32,
    height: u32,
    levels: u32,
    _usage: u32,
    format: u32,
    pool: u32,
    texture: *mut *mut D3d9TextureView,
) -> i32 {
    if texture.is_null() || width == 0 || height == 0 {
        return -1;
    }
    let tex = create_texture_object(width, height, format, pool, levels);
    if tex.is_null() {
        return -1;
    }
    *texture = tex as *mut D3d9TextureView;
    0
}

// D3DXCreateTextureFromFileInMemoryEx
pub unsafe fn D3DXCreateTextureFromFileInMemoryEx(
    _device: *mut D3d9DeviceView,
    source_data: *const c_void,
    source_data_size: u32,
    width: u32,
    height: u32,
    levels: u32,
    _usage: u32,
    format: u32,
    pool: u32,
    filter: u32,
    _mip_filter: u32,
    color_key: u32,
    source_info: *mut c_void,
    _palette: *mut c_void,
    texture: *mut *mut D3d9TextureView,
) -> i32 {
    if source_data.is_null() || source_data_size == 0 || texture.is_null() {
        return -1;
    }
    let data = core::slice::from_raw_parts(source_data as *const u8, source_data_size as usize);
    let img = match decode_image(data) {
        Some(i) => i,
        None => return -1,
    };
    write_image_info(source_info, &img);
    let w = if width == 0 { img.width } else { width };
    let h = if height == 0 { img.height } else { height };
    if w == 0 || h == 0 {
        return -1;
    }
    let tex = create_texture_object(w, h, format, pool, levels);
    if tex.is_null() {
        return -1;
    }
    let surf: *mut RendererSurface = &mut (*tex).surface;
    let dst_rect = D3d9RectView {
        left: 0,
        top: 0,
        right: w as i32,
        bottom: h as i32,
    };
    let src_rect = D3d9RectView {
        left: 0,
        top: 0,
        right: img.width as i32,
        bottom: img.height as i32,
    };
    let _ = load_rgba_into_surface(
        surf,
        dst_rect,
        &img.rgba,
        img.width as i32,
        img.height as i32,
        src_rect,
        filter_is_linear(filter),
        color_key,
    );
    *texture = tex as *mut D3d9TextureView;
    0
}

// D3DXLoadSurfaceFromMemory
pub unsafe fn D3DXLoadSurfaceFromMemory(
    destination_surface: *mut D3d9SurfaceView,
    _destination_palette: *const c_void,
    destination_rect: *const D3d9RectView,
    source_memory: *const c_void,
    source_format: u32,
    source_pitch: u32,
    _source_palette: *const c_void,
    source_rect: *const D3d9RectView,
    filter: u32,
    color_key: u32,
) -> i32 {
    if destination_surface.is_null() || source_memory.is_null() {
        return -1;
    }
    let dst = destination_surface as *mut RendererSurface;
    if (*dst).width == 0 || (*dst).height == 0 {
        return -1;
    }
    let dst_rect = if destination_rect.is_null() {
        D3d9RectView {
            left: 0,
            top: 0,
            right: (*dst).width as i32,
            bottom: (*dst).height as i32,
        }
    } else {
        *destination_rect
    };
    let src_rect = if source_rect.is_null() {
        D3d9RectView {
            left: 0,
            top: 0,
            right: dst_rect.right - dst_rect.left,
            bottom: dst_rect.bottom - dst_rect.top,
        }
    } else {
        *source_rect
    };
    let sw = src_rect.right - src_rect.left;
    let sh = src_rect.bottom - src_rect.top;
    if sw <= 0 || sh <= 0 {
        return -1;
    }
    let fmt = normalize_format(source_format);
    let bpp = format_bytes_per_pixel(fmt) as usize;
    let pitch = if source_pitch == 0 {
        (sw as usize) * bpp
    } else {
        source_pitch as usize
    };
    let src = source_memory as *const u8;
    let mut rgba = vec![0u8; (sw as usize) * (sh as usize) * 4];
    let mut y = 0i32;
    while y < sh {
        let mut x = 0i32;
        while x < sw {
            let off = (src_rect.top + y) as usize * pitch + (src_rect.left + x) as usize * bpp;
            let px = {
                let slice = core::slice::from_raw_parts(src.add(off), bpp);
                decode_pixel(slice, fmt)
            };
            let o = ((y * sw + x) as usize) * 4;
            rgba[o] = px[0];
            rgba[o + 1] = px[1];
            rgba[o + 2] = px[2];
            rgba[o + 3] = px[3];
            x += 1;
        }
        y += 1;
    }
    let src_full = D3d9RectView {
        left: 0,
        top: 0,
        right: sw,
        bottom: sh,
    };
    load_rgba_into_surface(
        dst,
        dst_rect,
        &rgba,
        sw,
        sh,
        src_full,
        filter_is_linear(filter),
        color_key,
    )
}

// D3DXLoadSurfaceFromFileInMemory
pub unsafe fn D3DXLoadSurfaceFromFileInMemory(
    destination_surface: *mut D3d9SurfaceView,
    _destination_palette: *const c_void,
    destination_rect: *const D3d9RectView,
    source_data: *const c_void,
    source_data_size: u32,
    source_rect: *const D3d9RectView,
    filter: u32,
    color_key: u32,
    source_info: *mut c_void,
) -> i32 {
    if destination_surface.is_null() || source_data.is_null() || source_data_size == 0 {
        return -1;
    }
    let data = core::slice::from_raw_parts(source_data as *const u8, source_data_size as usize);
    let img = match decode_image(data) {
        Some(i) => i,
        None => return -1,
    };
    write_image_info(source_info, &img);
    let dst = destination_surface as *mut RendererSurface;
    let dst_rect = if destination_rect.is_null() {
        D3d9RectView {
            left: 0,
            top: 0,
            right: (*dst).width as i32,
            bottom: (*dst).height as i32,
        }
    } else {
        *destination_rect
    };
    let src_rect = if source_rect.is_null() {
        D3d9RectView {
            left: 0,
            top: 0,
            right: img.width as i32,
            bottom: img.height as i32,
        }
    } else {
        *source_rect
    };
    load_rgba_into_surface(
        dst,
        dst_rect,
        &img.rgba,
        img.width as i32,
        img.height as i32,
        src_rect,
        filter_is_linear(filter),
        color_key,
    )
}

// D3DXLoadSurfaceFromSurface
pub unsafe fn D3DXLoadSurfaceFromSurface(
    destination_surface: *mut D3d9SurfaceView,
    _destination_palette: *const c_void,
    destination_rect: *const D3d9RectView,
    source_surface: *mut D3d9SurfaceView,
    _source_palette: *const c_void,
    source_rect: *const D3d9RectView,
    filter: u32,
    color_key: u32,
) -> i32 {
    if destination_surface.is_null() || source_surface.is_null() {
        return -1;
    }
    let dst = destination_surface as *mut RendererSurface;
    let src = source_surface as *mut RendererSurface;
    if dst == src {
        return 0;
    }
    let dst_rect = if destination_rect.is_null() {
        D3d9RectView {
            left: 0,
            top: 0,
            right: (*dst).width as i32,
            bottom: (*dst).height as i32,
        }
    } else {
        *destination_rect
    };
    let src_rect = if source_rect.is_null() {
        D3d9RectView {
            left: 0,
            top: 0,
            right: (*src).width as i32,
            bottom: (*src).height as i32,
        }
    } else {
        *source_rect
    };
    blit_surface_to_surface(
        dst,
        dst_rect,
        src,
        src_rect,
        filter_is_linear(filter),
        color_key,
    )
}

// ---------------------------------------------------------------------------
// Convenience helpers (public; used by tests and by callers outside D3DX)
// ---------------------------------------------------------------------------

// Create an uninitialized texture in the given D3D format (native layout).
pub unsafe fn create_texture(width: u32, height: u32, format: u32) -> *mut D3d9TextureView {
    let tex = create_texture_object(width, height, format, 1, 1);
    if tex.is_null() {
        null_mut()
    } else {
        tex as *mut D3d9TextureView
    }
}

// Create a texture filled from RGBA8 pixels (row 0 = top), converting into the
// texture's native format.
pub unsafe fn create_texture_from_rgba(
    width: u32,
    height: u32,
    format: u32,
    rgba: &[u8],
) -> *mut D3d9TextureView {
    let tex = create_texture_object(width, height, format, 1, 1);
    if tex.is_null() {
        return null_mut();
    }
    let surf: *mut RendererSurface = &mut (*tex).surface;
    let rect = D3d9RectView {
        left: 0,
        top: 0,
        right: width as i32,
        bottom: height as i32,
    };
    if rgba.len() >= (width as usize) * (height as usize) * 4 {
        let _ = load_rgba_into_surface(
            surf,
            rect,
            rgba,
            width as i32,
            height as i32,
            rect,
            false,
            0,
        );
    }
    tex as *mut D3d9TextureView
}

// Create a texture whose surface bytes are copied verbatim (native format).
pub unsafe fn create_texture_from_native(
    width: u32,
    height: u32,
    format: u32,
    bytes: &[u8],
) -> *mut D3d9TextureView {
    let tex = create_texture_object(width, height, format, 1, 1);
    if tex.is_null() {
        return null_mut();
    }
    let surf = &mut (*tex).surface;
    let n = bytes.len().min(surf.data.len());
    surf.data[..n].copy_from_slice(&bytes[..n]);
    tex as *mut D3d9TextureView
}

pub unsafe fn texture_surface_level0(texture: *mut D3d9TextureView) -> *mut D3d9SurfaceView {
    if texture.is_null() {
        return null_mut();
    }
    let tex = texture as *mut RendererTexture;
    &mut (*tex).surface as *mut RendererSurface as *mut D3d9SurfaceView
}

pub unsafe fn backbuffer_surface_view() -> *mut D3d9SurfaceView {
    let r = Renderer::global();
    r.backbuffer_surface as *mut D3d9SurfaceView
}

// Bind the renderer device into the ANM global (CreateDevice does this
// automatically; exposed for manual wiring).
pub unsafe fn bind_anm_device(device: *mut MainD3d9DeviceView) {
    crate::AnmManager::g_Direct3DDevice = device as *mut D3d9DeviceView;
}

// ---------------------------------------------------------------------------
// D3D9 interface factory functions (IDirect3D9)
// ---------------------------------------------------------------------------

unsafe extern "system" fn renderer_interface_release(ptr: *mut c_void) -> u32 {
    if ptr.is_null() {
        return 0;
    }
    let iface = ptr as *mut RendererD3dInterface;
    if (*iface).refcount > 0 {
        (*iface).refcount -= 1;
    }
    if (*iface).refcount == 0 {
        drop(Box::from_raw(iface));
    }
    0
}

unsafe extern "system" fn renderer_get_adapter_display_mode(
    _d3d: *mut MainD3d9InterfaceView,
    _adapter: u32,
    display_mode: *mut MainD3d9DisplayModeView,
) -> i32 {
    if display_mode.is_null() {
        return -1;
    }
    (*display_mode).width = 640;
    (*display_mode).height = 480;
    (*display_mode).refreshRate = 60;
    (*display_mode).format = D3DFMT_X8R8G8B8;
    0
}

unsafe extern "system" fn renderer_check_device_format(
    _d3d: *mut MainD3d9InterfaceView,
    _adapter: u32,
    _device_type: u32,
    _adapter_format: u32,
    _usage: u32,
    _resource_type: u32,
    check_format: u32,
) -> i32 {
    match check_format {
        D3DFMT_UNKNOWN
        | D3DFMT_R8G8B8
        | D3DFMT_A8R8G8B8
        | D3DFMT_X8R8G8B8
        | D3DFMT_R5G6B5
        | D3DFMT_X1R5G5B5
        | D3DFMT_A1R5G5B5
        | D3DFMT_A4R4G4B4
        | D3DFMT_R3G3B2
        | D3DFMT_A8
        | D3DFMT_A8R3G3B2
        | 0x50 // D3DFMT_D16
        | 0x51 // D3DFMT_D24S8
        | 0x4B // D3DFMT_D24X8
        => 0,
        _ => -1,
    }
}

unsafe extern "system" fn renderer_create_device(
    _d3d: *mut MainD3d9InterfaceView,
    _adapter: u32,
    _device_type: u32,
    _focus_window: usize,
    _behavior_flags: u32,
    present_parameters: *mut MainD3d9PresentParametersView,
    device_out: *mut *mut MainD3d9DeviceView,
) -> i32 {
    if device_out.is_null() {
        return -1;
    }
    let (width, height, format) = if present_parameters.is_null() {
        (640u32, 480u32, D3DFMT_X8R8G8B8)
    } else {
        let pp = &*present_parameters;
        let w = if pp.backBufferWidth == 0 {
            640
        } else {
            pp.backBufferWidth
        };
        let h = if pp.backBufferHeight == 0 {
            480
        } else {
            pp.backBufferHeight
        };
        let f = if pp.backBufferFormat == 0 {
            D3DFMT_X8R8G8B8
        } else {
            pp.backBufferFormat
        };
        (w, h, f)
    };

    let r = Renderer::global();
    r.reset_for_device(width, height, format);
    let bb = r.backbuffer_surface;

    let dev = Box::into_raw(Box::new(RendererDevice {
        vtable: &RENDERER_DEVICE_VTABLE.0 as *const RendererDeviceVtable
            as *mut RendererDeviceVtable,
        refcount: 1,
        backbuffer: bb,
        in_scene: false,
    }));
    r.device = dev;
    *device_out = dev as *mut MainD3d9DeviceView;
    crate::AnmManager::g_Direct3DDevice = dev as *mut D3d9DeviceView;
    crate::AnmManager::g_AnmBackbufferFormat = if format == D3DFMT_A8R8G8B8 {
        D3DFMT_A8R8G8B8
    } else {
        D3DFMT_X8R8G8B8
    };
    0
}

const RENDERER_INTERFACE_VTABLE: VtableCell<MainD3d9InterfaceVtableView> =
    VtableCell(MainD3d9InterfaceVtableView {
        QueryInterface: NULL_PTR,
        AddRef: NULL_PTR,
        Release: Some(renderer_interface_release),
        slots0CTo1C: [NULL_PTR; 5],
        GetAdapterDisplayMode: Some(renderer_get_adapter_display_mode),
        slot24: NULL_PTR,
        CheckDeviceFormat: Some(renderer_check_device_format),
        slots2CTo3C: [NULL_PTR; 5],
        CreateDevice: Some(renderer_create_device),
    });

// ---------------------------------------------------------------------------
// Device vtable functions
// ---------------------------------------------------------------------------

#[inline]
unsafe fn device_release_impl(device: *mut c_void) -> u32 {
    if device.is_null() {
        return 0;
    }
    let dev = device as *mut RendererDevice;
    if (*dev).refcount > 0 {
        (*dev).refcount -= 1;
    }
    if (*dev).refcount == 0 {
        let bb = (*dev).backbuffer;
        let r = Renderer::global();
        if !bb.is_null() {
            if r.backbuffer_surface == bb {
                r.backbuffer_surface = null_mut();
            }
            drop(Box::from_raw(bb));
        }
        if r.device == dev {
            r.device = null_mut();
        }
        r.bound_texture = null_mut();
        r.stream_vb = null_mut();
        if crate::AnmManager::g_Direct3DDevice == dev as *mut D3d9DeviceView {
            crate::AnmManager::g_Direct3DDevice = null_mut();
        }
        drop(Box::from_raw(dev));
    }
    0
}

unsafe extern "system" fn renderer_device_release(device: *mut c_void) -> u32 {
    device_release_impl(device)
}

unsafe extern "system" fn renderer_device_test_cooperative_level(
    _device: *mut D3d9DeviceView,
) -> i32 {
    0
}

unsafe extern "system" fn renderer_device_call014(_device: *mut D3d9DeviceView) -> i32 {
    0
}

unsafe extern "system" fn renderer_device_get_caps(
    _device: *mut D3d9DeviceView,
    caps: *mut c_void,
) -> i32 {
    if caps.is_null() {
        return -1;
    }
    let p = caps as *mut u8;
    core::ptr::write_bytes(p, 0, 0x130);
    let write_u32 =
        |off: usize, v: u32| core::ptr::write_unaligned(p.add(off) as *mut u32, v);
    write_u32(0x00, 1); // DeviceType = D3DDEVTYPE_HAL
    write_u32(0x04, 0); // AdapterOrdinal
    write_u32(0x08, 0x0000_0001); // Caps
    write_u32(0x58, 1024); // MaxTextureWidth
    write_u32(0x5C, 1024); // MaxTextureHeight
    write_u32(0x64, 1024); // MaxTextureRepeat
    write_u32(0x68, 1024); // MaxTextureAspectRatio
    write_u32(0x6C, 1); // MaxAnisotropy
    write_u32(0x90, 0x0000_0040); // FVFCaps (satisfies Main's capability probe)
    0
}

unsafe extern "system" fn renderer_device_reset(
    _device: *mut D3d9DeviceView,
    _present_parameters: *mut MainD3d9PresentParametersView,
) -> i32 {
    0
}

unsafe extern "system" fn renderer_device_present(
    _device: *mut D3d9DeviceView,
    _source_rect: *const c_void,
    _dest_rect: *const c_void,
    _dest_window: usize,
    _dirty_region: *const c_void,
) -> i32 {
    Renderer::global().present();
    0
}

unsafe extern "system" fn renderer_device_begin_scene(device: *mut D3d9DeviceView) -> i32 {
    if !device.is_null() {
        (device as *mut RendererDevice).as_mut().map(|d| d.in_scene = true);
    }
    0
}

unsafe extern "system" fn renderer_device_end_scene(device: *mut D3d9DeviceView) -> i32 {
    if !device.is_null() {
        (device as *mut RendererDevice).as_mut().map(|d| d.in_scene = false);
    }
    0
}

unsafe extern "system" fn renderer_device_get_back_buffer(
    _device: *mut D3d9DeviceView,
    swap_chain: u32,
    back_buffer: u32,
    _buffer_type: u32,
    surface: *mut *mut D3d9SurfaceView,
) -> i32 {
    if surface.is_null() {
        return -1;
    }
    *surface = null_mut();
    if swap_chain != 0 || back_buffer != 0 {
        return -1;
    }
    let r = Renderer::global();
    let bb = r.backbuffer_surface;
    if bb.is_null() {
        return -1;
    }
    (*bb).refcount += 1;
    *surface = bb as *mut D3d9SurfaceView;
    0
}

unsafe extern "system" fn renderer_device_create_vertex_buffer(
    _device: *mut D3d9DeviceView,
    length: u32,
    _usage: u32,
    fvf: u32,
    _pool: u32,
    vertex_buffer: *mut *mut D3d9VertexBufferView,
    _shared_handle: *mut c_void,
) -> i32 {
    if vertex_buffer.is_null() {
        return -1;
    }
    let vb = Box::new(RendererVertexBuffer {
        view: D3d9VertexBufferView {
            vtable: vertex_buffer_vtable(),
        },
        fvf,
        data: vec![0u8; length as usize],
        locked: false,
    });
    *vertex_buffer = Box::into_raw(vb) as *mut D3d9VertexBufferView;
    0
}

unsafe extern "system" fn renderer_device_create_render_target(
    _device: *mut D3d9DeviceView,
    width: u32,
    height: u32,
    format: u32,
    _multisample_type: u32,
    _multisample_quality: u32,
    _lockable: i32,
    surface: *mut *mut D3d9SurfaceView,
    _shared_handle: *mut c_void,
) -> i32 {
    if surface.is_null() {
        return -1;
    }
    let s = alloc_surface(width, height, format, 0, true);
    if s.is_null() {
        return -1;
    }
    *surface = s as *mut D3d9SurfaceView;
    0
}

unsafe extern "system" fn renderer_device_update_surface(
    _device: *mut D3d9DeviceView,
    source_surface: *mut D3d9SurfaceView,
    source_rect: *const D3d9RectView,
    destination_surface: *mut D3d9SurfaceView,
    destination_point: *const D3d9PointView,
) -> i32 {
    if source_surface.is_null() || destination_surface.is_null() {
        return -1;
    }
    let src = source_surface as *mut RendererSurface;
    let dst = destination_surface as *mut RendererSurface;
    let src_rect = if source_rect.is_null() {
        D3d9RectView {
            left: 0,
            top: 0,
            right: (*src).width as i32,
            bottom: (*src).height as i32,
        }
    } else {
        *source_rect
    };
    let (px, py) = if destination_point.is_null() {
        (0, 0)
    } else {
        ((*destination_point).x, (*destination_point).y)
    };
    let dw = src_rect.right - src_rect.left;
    let dh = src_rect.bottom - src_rect.top;
    if dw <= 0 || dh <= 0 {
        return -1;
    }
    let dst_rect = D3d9RectView {
        left: px,
        top: py,
        right: px + dw,
        bottom: py + dh,
    };
    blit_surface_to_surface(dst, dst_rect, src, src_rect, false, 0)
}

unsafe extern "system" fn renderer_device_create_offscreen_plain_surface(
    _device: *mut D3d9DeviceView,
    width: u32,
    height: u32,
    format: u32,
    pool: u32,
    surface: *mut *mut D3d9SurfaceView,
    _shared_handle: *mut c_void,
) -> i32 {
    if surface.is_null() {
        return -1;
    }
    let s = alloc_surface(width, height, format, pool, false);
    if s.is_null() {
        return -1;
    }
    *surface = s as *mut D3d9SurfaceView;
    0
}

unsafe extern "system" fn renderer_device_clear(
    _device: *mut D3d9DeviceView,
    count: u32,
    rectangles: *const D3d9ClearRectView,
    flags: u32,
    color: u32,
    z: f32,
    stencil: u32,
) -> i32 {
    Renderer::global().clear_screen(count, rectangles, flags, color, z, stencil);
    0
}

unsafe extern "system" fn renderer_device_set_transform(
    _device: *mut D3d9DeviceView,
    state: u32,
    matrix: *const c_void,
) -> i32 {
    Renderer::global().set_transform_matrix(state, matrix);
    0
}

unsafe extern "system" fn renderer_device_set_viewport(
    _device: *mut D3d9DeviceView,
    viewport: *const c_void,
) -> i32 {
    if viewport.is_null() {
        return -1;
    }
    let vp = read_unaligned(viewport as *const RendererViewport);
    Renderer::global().viewport = vp;
    0
}

unsafe extern "system" fn renderer_device_get_viewport(
    _device: *mut D3d9DeviceView,
    viewport: *mut c_void,
) -> i32 {
    if viewport.is_null() {
        return -1;
    }
    let vp = Renderer::global().viewport;
    core::ptr::write_unaligned(viewport as *mut RendererViewport, vp);
    0
}

unsafe extern "system" fn renderer_device_set_render_state(
    _device: *mut D3d9DeviceView,
    state: u32,
    value: u32,
) -> i32 {
    let rs = &mut Renderer::global().render_state;
    match state {
        RS_ZENABLE => rs.zenable = value,
        RS_FILLMODE => rs.fillmode = value,
        RS_ZWRITEENABLE => rs.zwriteenable = value,
        RS_ALPHATESTENABLE => rs.alphatestenable = value,
        RS_SRCBLEND => rs.srcblend = value,
        RS_DESTBLEND => rs.destblend = value,
        RS_CULLMODE => rs.cullmode = value,
        RS_ZFUNC => rs.zfunc = value,
        RS_ALPHAREF => rs.alpharef = value,
        RS_ALPHAFUNC => rs.alphafunc = value,
        RS_ALPHABLENDENABLE => rs.alphablendenable = value,
        RS_FOGENABLE => rs.fogenable = value,
        RS_FOGCOLOR => rs.fogcolor = value,
        RS_FOGTABLEMODE => rs.fogtablemode = value,
        RS_FOGSTART => rs.fogstart = f32::from_bits(value),
        RS_FOGEND => rs.fogend = f32::from_bits(value),
        RS_FOGDENSITY => rs.fogdensity = f32::from_bits(value),
        RS_FOGVERTEXMODE => rs.fogvertexmode = value,
        RS_LIGHTING => rs.lighting = value,
        RS_COLORWRITEENABLE => rs.colorwriteenable = value & 0xF,
        RS_SCISSORTESTENABLE => rs.scissortestenable = value,
        RS_BLENDOP => rs.blendop = value,
        RS_SEPARATEALPHABLENDENABLE => rs.separatealphablendenable = value,
        RS_SRCBLENDALPHA => rs.srcblendalpha = value,
        RS_DESTBLENDALPHA => rs.destblendalpha = value,
        RS_BLENDOPALPHA => rs.blendopalpha = value,
        RS_TEXTUREFACTOR => rs.texturefactor = value,
        RS_POINTSIZE => rs.pointsize = f32::from_bits(value),
        _ => {}
    }
    0
}

unsafe extern "system" fn renderer_device_set_texture(
    _device: *mut D3d9DeviceView,
    stage: u32,
    texture: *mut c_void,
) -> i32 {
    if stage == 0 {
        Renderer::global().bound_texture = texture as *mut RendererTexture;
    }
    0
}

unsafe extern "system" fn renderer_device_set_texture_stage_state(
    _device: *mut D3d9DeviceView,
    stage: u32,
    state: u32,
    value: u32,
) -> i32 {
    if stage as usize >= 8 {
        return 0;
    }
    let st = &mut Renderer::global().stages[stage as usize];
    match state {
        TSS_COLOROP => st.colorop = value,
        TSS_COLORARG1 => st.colorarg1 = value,
        TSS_COLORARG2 => st.colorarg2 = value,
        TSS_ALPHAOP => st.alphaop = value,
        TSS_ALPHAARG1 => st.alphaarg1 = value,
        TSS_ALPHAARG2 => st.alphaarg2 = value,
        TSS_TEXCOORDINDEX => st.texcoordindex = value,
        TSS_TEXTURETRANSFORMFLAGS => st.texturetransformflags = value,
        TSS_COLORARG0 => st.colorarg0 = value,
        TSS_ALPHAARG0 => st.alphaarg0 = value,
        TSS_RESULTARG => st.resultarg = value,
        _ => {}
    }
    0
}

unsafe extern "system" fn renderer_device_set_sampler_state(
    _device: *mut D3d9DeviceView,
    sampler: u32,
    state: u32,
    value: u32,
) -> i32 {
    // TH10 only uses sampler 0; allow stage index for stages that share it.
    if sampler as usize >= 8 {
        return 0;
    }
    let ss = &mut Renderer::global().samplers[sampler as usize];
    match state {
        SAMP_ADDRESSU => ss.address_u = value,
        SAMP_ADDRESSV => ss.address_v = value,
        SAMP_ADDRESSW => ss.address_w = value,
        SAMP_MAGFILTER => ss.magfilter = value,
        SAMP_MINFILTER => ss.minfilter = value,
        SAMP_MIPFILTER => ss.mipfilter = value,
        _ => {}
    }
    0
}

unsafe extern "system" fn renderer_device_set_fvf(
    _device: *mut D3d9DeviceView,
    fvf: u32,
) -> i32 {
    Renderer::global().fvf = fvf;
    0
}

unsafe extern "system" fn renderer_device_set_vertex_shader(
    _device: *mut D3d9DeviceView,
    _vertex_shader: *mut c_void,
) -> i32 {
    0
}

unsafe extern "system" fn renderer_device_set_stream_source(
    _device: *mut D3d9DeviceView,
    stream: u32,
    stream_data: *mut c_void,
    offset_in_bytes: u32,
    stride: u32,
) -> i32 {
    if stream != 0 {
        return 0;
    }
    let r = Renderer::global();
    if stream_data.is_null() {
        r.stream_vb = null_mut();
        r.stream_offset = 0;
        r.stream_stride = 0;
    } else {
        r.stream_vb = stream_data as *mut RendererVertexBuffer;
        r.stream_offset = offset_in_bytes;
        r.stream_stride = stride;
    }
    0
}

fn primitive_vertex_count(primitive_type: u32, primitive_count: u32) -> Option<u32> {
    match primitive_type {
        PT_POINTLIST => Some(primitive_count),
        PT_LINELIST => Some(primitive_count.saturating_mul(2)),
        PT_LINESTRIP => Some(primitive_count.saturating_add(1)),
        PT_TRIANGLELIST => Some(primitive_count.saturating_mul(3)),
        PT_TRIANGLESTRIP => Some(primitive_count.saturating_add(2)),
        PT_TRIANGLEFAN => Some(primitive_count.saturating_add(2)),
        _ => None,
    }
}

unsafe extern "system" fn renderer_device_draw_primitive(
    _device: *mut D3d9DeviceView,
    primitive_type: u32,
    start_vertex: u32,
    primitive_count: u32,
) -> i32 {
    let r = Renderer::global();
    let vb = r.stream_vb;
    let stride = r.stream_stride;
    if vb.is_null() || stride == 0 {
        return -1;
    }
    let vb_ref = &*vb;
    let vcount = match primitive_vertex_count(primitive_type, primitive_count) {
        Some(v) => v,
        None => return -1,
    };
    if vcount == 0 {
        return 0;
    }
    let len = vb_ref.data.len();
    let start_byte = r.stream_offset as usize + (start_vertex as usize) * (stride as usize);
    let need = start_byte + (vcount as usize) * (stride as usize);
    if need > len {
        return -1;
    }
    let base = vb_ref.data.as_ptr().add(start_byte);
    let fvf = r.fvf;
    r.draw_vertices(primitive_type, base, stride, vcount, fvf);
    0
}

unsafe extern "system" fn renderer_device_draw_primitive_up(
    _device: *mut D3d9DeviceView,
    primitive_type: u32,
    primitive_count: u32,
    vertices: *const c_void,
    stride: u32,
) -> i32 {
    if vertices.is_null() || stride == 0 {
        return -1;
    }
    let vcount = match primitive_vertex_count(primitive_type, primitive_count) {
        Some(v) => v,
        None => return -1,
    };
    if vcount == 0 {
        return 0;
    }
    let r = Renderer::global();
    let fvf = r.fvf;
    r.draw_vertices(primitive_type, vertices as *const u8, stride, vcount, fvf);
    0
}

const RENDERER_DEVICE_VTABLE: VtableCell<RendererDeviceVtable> =
    VtableCell(RendererDeviceVtable {
        QueryInterface: NULL_PTR,
        AddRef: NULL_PTR,
        Release: Some(renderer_device_release),
        TestCooperativeLevel: Some(renderer_device_test_cooperative_level),
        slot010: NULL_PTR,
        Call014: Some(renderer_device_call014),
        slot018: NULL_PTR,
        GetDeviceCaps: Some(renderer_device_get_caps),
        slots020To03C: [NULL_PTR; 8],
        Reset: Some(renderer_device_reset),
        Present: Some(renderer_device_present),
        GetBackBuffer: Some(renderer_device_get_back_buffer),
        slots04CTo064: [NULL_PTR; 7],
        CreateVertexBuffer: Some(renderer_device_create_vertex_buffer),
        slot06C: NULL_PTR,
        CreateRenderTarget: Some(renderer_device_create_render_target),
        slot074: NULL_PTR,
        UpdateSurface: Some(renderer_device_update_surface),
        slots07CTo08C: [NULL_PTR; 5],
        CreateOffscreenPlainSurface: Some(renderer_device_create_offscreen_plain_surface),
        slots094To0A0: [NULL_PTR; 4],
        BeginScene: Some(renderer_device_begin_scene),
        EndScene: Some(renderer_device_end_scene),
        Clear: Some(renderer_device_clear),
        SetTransform: Some(renderer_device_set_transform),
        slots0B4To0B8: [NULL_PTR; 2],
        SetViewport: Some(renderer_device_set_viewport),
        GetViewport: Some(renderer_device_get_viewport),
        slots0C4To0E0: [NULL_PTR; 8],
        SetRenderState: Some(renderer_device_set_render_state),
        slots0E8To100: [NULL_PTR; 7],
        SetTexture: Some(renderer_device_set_texture),
        slot108: NULL_PTR,
        SetTextureStageState: Some(renderer_device_set_texture_stage_state),
        slot110: NULL_PTR,
        SetSamplerState: Some(renderer_device_set_sampler_state),
        slots118To140: [NULL_PTR; 11],
        DrawPrimitive: Some(renderer_device_draw_primitive),
        slot148: NULL_PTR,
        DrawPrimitiveUP: Some(renderer_device_draw_primitive_up),
        slots150To160: [NULL_PTR; 5],
        SetFVF: Some(renderer_device_set_fvf),
        slots168To16C: [NULL_PTR; 2],
        SetVertexShader: Some(renderer_device_set_vertex_shader),
        slots174To18C: [NULL_PTR; 7],
        SetStreamSource: Some(renderer_device_set_stream_source),
    });

// ---------------------------------------------------------------------------
// Module-level factory aliases (for the caller wiring Main::Direct3DCreate9)
// ---------------------------------------------------------------------------

pub unsafe fn create_d3d9_interface() -> *mut MainD3d9InterfaceView {
    Renderer::create_interface()
}

pub unsafe fn create_interface() -> *mut MainD3d9InterfaceView {
    Renderer::create_interface()
}

// ---------------------------------------------------------------------------
// Tests (native; run with `cargo test`, only typechecked by check_rust_online)
// ---------------------------------------------------------------------------

impl Renderer {
    // GPU -> CPU copy, only when game code reads or edits the backbuffer.
    fn sync_cpu(&mut self) {
        if self.gpu && !self.cpu_fresh {
            crate::GpuBackend::read(&mut self.pixels);
            self.cpu_fresh = true;
        }
    }

    fn sync_gpu(&mut self) {
        if self.cpu_dirty {
            crate::GpuBackend::write(&self.pixels);
            self.cpu_dirty = false;
        }
    }

    // Uploads the texture if it changed and returns its id (0 = none).
    unsafe fn gpu_upload(&mut self, tex: *mut RendererTexture) -> u32 {
        if tex.is_null() {
            return 0;
        }
        let s = &(*tex).surface;
        if s.data.is_empty() || s.width == 0 || s.height == 0 {
            return 0;
        }
        let key = s as *const RendererSurface as usize;
        if self.gpu_textures.insert(key) {
            let bpp = format_bytes_per_pixel(s.format) as usize;
            let mut rgba = Vec::with_capacity((s.width * s.height) as usize * 4);
            for y in 0..s.height as usize {
                for x in 0..s.width as usize {
                    let off = y * s.pitch as usize + x * bpp;
                    let px = match s.data.get(off..off + bpp) {
                        Some(p) => decode_pixel(p, s.format),
                        None => [0; 4],
                    };
                    rgba.extend_from_slice(&px);
                }
            }
            crate::GpuBackend::texture(key as u32, s.width, s.height, &rgba);
        }
        key as u32
    }

    fn gpu_draw(
        &mut self,
        primitive: u32,
        verts: &[DrawVert],
        cfg: &RasterConfig,
        sampler: SamplerState,
        transformed: bool,
    ) {
        self.sync_gpu();
        self.cpu_fresh = false;
        let tex = if cfg.shader.needs_texture {
            unsafe { self.gpu_upload(self.bound_texture) }
        } else {
            0
        };
        let rs = &cfg.rs;
        let sh = &cfg.shader;
        let vp = &cfg.viewport;
        let linear = sampler.magfilter >= 2 || sampler.minfilter >= 2;
        // Order must match the destructuring in th10Gpu.js.
        let state: [u32; 36] = [
            primitive, rs.zenable, rs.zwriteenable, rs.zfunc, rs.alphablendenable,
            rs.srcblend, rs.destblend, rs.blendop, rs.separatealphablendenable,
            rs.srcblendalpha, rs.destblendalpha, rs.blendopalpha, rs.cullmode,
            rs.alphatestenable, rs.alphafunc, rs.alpharef, rs.colorwriteenable,
            rs.fogenable, rs.fogcolor, rs.texturefactor,
            sh.colorop, sh.colorarg1, sh.colorarg2, sh.alphaop, sh.alphaarg1, sh.alphaarg2,
            tex, sampler.address_u, sampler.address_v, linear as u32,
            cfg.clip_x0 as u32, cfg.clip_y0 as u32, cfg.clip_x1 as u32, cfg.clip_y1 as u32,
            transformed as u32, cfg.has_alpha as u32,
        ];
        let view = [
            vp.x as f32, vp.y as f32, vp.width as f32, vp.height as f32, vp.min_z, vp.max_z,
        ];
        // DrawVert is repr(C) and consists of 15 f32 fields.
        let floats = unsafe {
            core::slice::from_raw_parts(verts.as_ptr() as *const f32, verts.len() * 15)
        };
        crate::GpuBackend::draw(floats, &state, &view);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::AnmManager::{
        AnmColorView, AnmRenderVertexView, AnmTextureUvView, AnmUntexturedVertexView,
        AnmViewportView,
    };
    use crate::D3d9View::{
        D3d9CreateVertexBuffer, D3d9DeviceVtableView, D3d9GetBackBuffer, D3d9SurfaceView,
        D3d9TextureView, D3d9VertexBufferView,
    };
    use crate::Main::MainD3d9DeviceVtableView;

    fn lock() -> std::sync::MutexGuard<'static, ()> {
        crate::Platform::g_PlatformTestLock
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    unsafe fn create_test_device() -> (*mut MainD3d9InterfaceView, *mut MainD3d9DeviceView) {
        let iface = Renderer::create_interface();
        let mut pp = MainD3d9PresentParametersView::new();
        pp.backBufferWidth = 640;
        pp.backBufferHeight = 480;
        pp.backBufferFormat = D3DFMT_X8R8G8B8;
        let mut dev: *mut MainD3d9DeviceView = null_mut();
        let create = (*(*iface).vtable).CreateDevice.unwrap();
        assert_eq!(create(iface, 0, 1, 0, 0, &mut pp, &mut dev), 0);
        assert!(!dev.is_null());
        Renderer::global().reset_render_state();
        (iface, dev)
    }

    unsafe fn destroy_test_device(
        iface: *mut MainD3d9InterfaceView,
        dev: *mut MainD3d9DeviceView,
    ) {
        let rel = (*(*dev).vtable).Release.unwrap();
        rel(dev as *mut c_void);
        let irel = (*(*iface).vtable).Release.unwrap();
        irel(iface as *mut c_void);
        crate::AnmManager::g_Direct3DDevice = null_mut();
    }

    unsafe fn d9(dev: *mut MainD3d9DeviceView) -> *mut D3d9DeviceView {
        dev as *mut D3d9DeviceView
    }

    unsafe fn clear(dev: *mut MainD3d9DeviceView, color: u32) {
        let f = (*(*dev).vtable).Clear.unwrap();
        assert_eq!(f(dev, 0, core::ptr::null(), 3, color, 1.0, 0), 0);
    }

    unsafe fn set_tss(dev: *mut MainD3d9DeviceView, state: u32, value: u32) {
        (*d9(dev)).SetTextureStageState(0, state, value);
    }

    #[test]
    fn vtable_layout_matches_views() {
        // Relative field offsets must match the D3d9View device vtable on any
        // pointer width.
        assert_eq!(
            core::mem::offset_of!(RendererDeviceVtable, GetBackBuffer),
            core::mem::offset_of!(D3d9DeviceVtableView, GetBackBuffer)
        );
        assert_eq!(
            core::mem::offset_of!(RendererDeviceVtable, CreateVertexBuffer),
            core::mem::offset_of!(D3d9DeviceVtableView, CreateVertexBuffer)
        );
        assert_eq!(
            core::mem::offset_of!(RendererDeviceVtable, CreateRenderTarget),
            core::mem::offset_of!(D3d9DeviceVtableView, CreateRenderTarget)
        );
        assert_eq!(
            core::mem::offset_of!(RendererDeviceVtable, UpdateSurface),
            core::mem::offset_of!(D3d9DeviceVtableView, UpdateSurface)
        );
        assert_eq!(
            core::mem::offset_of!(RendererDeviceVtable, CreateOffscreenPlainSurface),
            core::mem::offset_of!(D3d9DeviceVtableView, CreateOffscreenPlainSurface)
        );
        assert_eq!(
            core::mem::offset_of!(RendererDeviceVtable, Clear),
            core::mem::offset_of!(D3d9DeviceVtableView, Clear)
        );
        assert_eq!(
            core::mem::offset_of!(RendererDeviceVtable, SetTransform),
            core::mem::offset_of!(D3d9DeviceVtableView, SetTransform)
        );
        assert_eq!(
            core::mem::offset_of!(RendererDeviceVtable, SetViewport),
            core::mem::offset_of!(D3d9DeviceVtableView, SetViewport)
        );
        assert_eq!(
            core::mem::offset_of!(RendererDeviceVtable, SetRenderState),
            core::mem::offset_of!(D3d9DeviceVtableView, SetRenderState)
        );
        assert_eq!(
            core::mem::offset_of!(RendererDeviceVtable, SetTexture),
            core::mem::offset_of!(D3d9DeviceVtableView, SetTexture)
        );
        assert_eq!(
            core::mem::offset_of!(RendererDeviceVtable, SetTextureStageState),
            core::mem::offset_of!(D3d9DeviceVtableView, SetTextureStageState)
        );
        assert_eq!(
            core::mem::offset_of!(RendererDeviceVtable, SetSamplerState),
            core::mem::offset_of!(D3d9DeviceVtableView, SetSamplerState)
        );
        assert_eq!(
            core::mem::offset_of!(RendererDeviceVtable, DrawPrimitive),
            core::mem::offset_of!(D3d9DeviceVtableView, DrawPrimitive)
        );
        assert_eq!(
            core::mem::offset_of!(RendererDeviceVtable, DrawPrimitiveUP),
            core::mem::offset_of!(D3d9DeviceVtableView, DrawPrimitiveUP)
        );
        assert_eq!(
            core::mem::offset_of!(RendererDeviceVtable, SetFVF),
            core::mem::offset_of!(D3d9DeviceVtableView, SetFVF)
        );
        assert_eq!(
            core::mem::offset_of!(RendererDeviceVtable, SetVertexShader),
            core::mem::offset_of!(D3d9DeviceVtableView, SetVertexShader)
        );
        assert_eq!(
            core::mem::offset_of!(RendererDeviceVtable, SetStreamSource),
            core::mem::offset_of!(D3d9DeviceVtableView, SetStreamSource)
        );

        // MainD3d9DeviceVtableView shares the common prefix (through
        // SetSamplerState).
        assert_eq!(
            core::mem::offset_of!(RendererDeviceVtable, Release),
            core::mem::offset_of!(MainD3d9DeviceVtableView, Release)
        );
        assert_eq!(
            core::mem::offset_of!(RendererDeviceVtable, TestCooperativeLevel),
            core::mem::offset_of!(MainD3d9DeviceVtableView, TestCooperativeLevel)
        );
        assert_eq!(
            core::mem::offset_of!(RendererDeviceVtable, GetDeviceCaps),
            core::mem::offset_of!(MainD3d9DeviceVtableView, GetDeviceCaps)
        );
        assert_eq!(
            core::mem::offset_of!(RendererDeviceVtable, Reset),
            core::mem::offset_of!(MainD3d9DeviceVtableView, Reset)
        );
        assert_eq!(
            core::mem::offset_of!(RendererDeviceVtable, Present),
            core::mem::offset_of!(MainD3d9DeviceVtableView, Present)
        );
        assert_eq!(
            core::mem::offset_of!(RendererDeviceVtable, BeginScene),
            core::mem::offset_of!(MainD3d9DeviceVtableView, BeginScene)
        );
        assert_eq!(
            core::mem::offset_of!(RendererDeviceVtable, EndScene),
            core::mem::offset_of!(MainD3d9DeviceVtableView, EndScene)
        );
        assert_eq!(
            core::mem::offset_of!(RendererDeviceVtable, Clear),
            core::mem::offset_of!(MainD3d9DeviceVtableView, Clear)
        );
        assert_eq!(
            core::mem::offset_of!(RendererDeviceVtable, SetViewport),
            core::mem::offset_of!(MainD3d9DeviceVtableView, SetViewport)
        );
        assert_eq!(
            core::mem::offset_of!(RendererDeviceVtable, GetViewport),
            core::mem::offset_of!(MainD3d9DeviceVtableView, GetViewport)
        );
        assert_eq!(
            core::mem::offset_of!(RendererDeviceVtable, SetSamplerState),
            core::mem::offset_of!(MainD3d9DeviceVtableView, SetSamplerState)
        );

        // 32-bit (wasm32) absolute slot offsets from D3d9View.hpp.
        #[cfg(target_pointer_width = "32")]
        {
            assert_eq!(core::mem::offset_of!(RendererDeviceVtable, GetBackBuffer), 0x48);
            assert_eq!(core::mem::offset_of!(RendererDeviceVtable, CreateVertexBuffer), 0x68);
            assert_eq!(core::mem::offset_of!(RendererDeviceVtable, CreateRenderTarget), 0x70);
            assert_eq!(core::mem::offset_of!(RendererDeviceVtable, UpdateSurface), 0x78);
            assert_eq!(
                core::mem::offset_of!(RendererDeviceVtable, CreateOffscreenPlainSurface),
                0x90
            );
            assert_eq!(core::mem::offset_of!(RendererDeviceVtable, Clear), 0xAC);
            assert_eq!(core::mem::offset_of!(RendererDeviceVtable, SetTransform), 0xB0);
            assert_eq!(core::mem::offset_of!(RendererDeviceVtable, SetViewport), 0xBC);
            assert_eq!(core::mem::offset_of!(RendererDeviceVtable, SetRenderState), 0xE4);
            assert_eq!(core::mem::offset_of!(RendererDeviceVtable, SetTexture), 0x104);
            assert_eq!(
                core::mem::offset_of!(RendererDeviceVtable, SetTextureStageState),
                0x10C
            );
            assert_eq!(
                core::mem::offset_of!(RendererDeviceVtable, SetSamplerState),
                0x114
            );
            assert_eq!(core::mem::offset_of!(RendererDeviceVtable, DrawPrimitive), 0x144);
            assert_eq!(core::mem::offset_of!(RendererDeviceVtable, DrawPrimitiveUP), 0x14C);
            assert_eq!(core::mem::offset_of!(RendererDeviceVtable, SetFVF), 0x164);
            assert_eq!(core::mem::offset_of!(RendererDeviceVtable, SetVertexShader), 0x170);
            assert_eq!(core::mem::offset_of!(RendererDeviceVtable, SetStreamSource), 0x190);
            assert_eq!(core::mem::offset_of!(RendererDeviceVtable, Present), 0x44);
            assert_eq!(core::mem::offset_of!(RendererDeviceVtable, Reset), 0x40);
            assert_eq!(core::mem::offset_of!(RendererDeviceVtable, BeginScene), 0xA4);
            assert_eq!(core::mem::offset_of!(RendererDeviceVtable, EndScene), 0xA8);
            assert_eq!(core::mem::offset_of!(RendererDeviceVtable, GetViewport), 0xC0);
        }
    }

    #[test]
    fn interface_device_and_clear() {
        let _guard = lock();
        unsafe {
            let (iface, dev) = create_test_device();
            assert!(!crate::AnmManager::g_Direct3DDevice.is_null());
            clear(dev, 0xFF11_2233);
            let r = Renderer::global();
            let p = r.pixel_rgba(0, 0);
            assert_eq!(p, [0x11, 0x22, 0x33, 0xFF]);
            assert_eq!(r.pixel_rgba(639, 479), [0x11, 0x22, 0x33, 0xFF]);

            // Backbuffer surface lock returns ARGB (BGRA in memory) pixel data.
            let mut bb: *mut D3d9SurfaceView = null_mut();
            let get_bb = (*(*d9(dev)).vtable).GetBackBuffer.unwrap();
            assert_eq!(get_bb(d9(dev), 0, 0, 0, &mut bb), 0);
            assert!(!bb.is_null());
            let mut locked = D3d9LockedRectView {
                pitch: 0,
                bits: null_mut(),
            };
            let lock_rect = (*(*bb).vtable).LockRect.unwrap();
            assert_eq!(lock_rect(bb, &mut locked, core::ptr::null(), 0), 0);
            assert_eq!(locked.pitch, 640 * 4);
            let bytes = locked.bits as *const u8;
            assert_eq!(*bytes.add(0), 0x33);
            assert_eq!(*bytes.add(1), 0x22);
            assert_eq!(*bytes.add(2), 0x11);
            assert_eq!(*bytes.add(3), 0xFF);
            let unlock = (*(*bb).vtable).UnlockRect.unwrap();
            assert_eq!(unlock(bb), 0);
            (*(*bb).vtable).Release.unwrap()(bb);

            destroy_test_device(iface, dev);
        }
    }

    #[test]
    fn clear_rect_and_scissor() {
        let _guard = lock();
        unsafe {
            let (iface, dev) = create_test_device();
            clear(dev, 0xFF00_0000);
            let rect = D3d9ClearRectView {
                left: 2,
                top: 3,
                right: 5,
                bottom: 7,
            };
            let f = (*(*dev).vtable).Clear.unwrap();
            assert_eq!(f(dev, 1, &rect, 1, 0xFFFF_FFFF, 1.0, 0), 0);
            let r = Renderer::global();
            assert_eq!(r.pixel_rgba(1, 3), [0, 0, 0, 0xFF]);
            assert_eq!(r.pixel_rgba(2, 3), [255, 255, 255, 0xFF]);
            assert_eq!(r.pixel_rgba(4, 6), [255, 255, 255, 0xFF]);
            assert_eq!(r.pixel_rgba(5, 6), [0, 0, 0, 0xFF]);
            destroy_test_device(iface, dev);
        }
    }

    #[test]
    fn untextured_triangle_xyzrhw() {
        let _guard = lock();
        unsafe {
            let (iface, dev) = create_test_device();
            let d = d9(dev);
            clear(dev, 0xFF00_0000);
            (*d).SetRenderState(RS_ALPHABLENDENABLE, 0);
            (*d).SetRenderState(RS_ALPHATESTENABLE, 0);
            (*d).SetRenderState(RS_ZENABLE, 0);
            set_tss(dev, TSS_COLOROP, TOP_SELECTARG1);
            set_tss(dev, TSS_COLORARG1, TA_DIFFUSE);
            set_tss(dev, TSS_ALPHAOP, TOP_SELECTARG1);
            set_tss(dev, TSS_ALPHAARG1, TA_DIFFUSE);
            (*d).SetFVF(FVF_XYZRHW | FVF_DIFFUSE);

            let mut verts = [AnmUntexturedVertexView::ZERO; 3];
            verts[0].x = 10.0;
            verts[0].y = 10.0;
            verts[1].x = 50.0;
            verts[1].y = 10.0;
            verts[2].x = 10.0;
            verts[2].y = 50.0;
            for v in verts.iter_mut() {
                v.set_w(1.0);
                v.set_color(0xFFFF_0000);
            }
            assert_eq!(
                (*d).DrawPrimitiveUP(
                    PT_TRIANGLELIST,
                    1,
                    verts.as_ptr() as *const c_void,
                    core::mem::size_of::<AnmUntexturedVertexView>() as u32,
                ),
                0
            );
            let r = Renderer::global();
            assert_eq!(r.pixel_rgba(15, 15), [255, 0, 0, 255]);
            assert_eq!(r.pixel_rgba(45, 45), [0, 0, 0, 255]); // outside hypotenuse
            assert_eq!(r.pixel_rgba(5, 5), [0, 0, 0, 255]);
            destroy_test_device(iface, dev);
        }
    }

    #[test]
    fn textured_quad_point_filter_and_uv() {
        let _guard = lock();
        unsafe {
            let (iface, dev) = create_test_device();
            let d = d9(dev);
            clear(dev, 0xFF00_0000);
            let px: [u8; 16] = [
                255, 0, 0, 255, // (0,0) red
                0, 255, 0, 255, // (1,0) green
                0, 0, 255, 255, // (0,1) blue
                255, 255, 255, 255, // (1,1) white
            ];
            let tex = create_texture_from_rgba(2, 2, D3DFMT_A8R8G8B8, &px);
            assert!(!tex.is_null());
            (*d).SetTexture(0, tex as *mut c_void);
            (*d).SetRenderState(RS_ALPHABLENDENABLE, 0);
            (*d).SetRenderState(RS_ALPHATESTENABLE, 0);
            (*d).SetRenderState(RS_ZENABLE, 0);
            set_tss(dev, TSS_COLOROP, TOP_MODULATE);
            set_tss(dev, TSS_COLORARG1, TA_TEXTURE);
            set_tss(dev, TSS_COLORARG2, TA_DIFFUSE);
            set_tss(dev, TSS_ALPHAOP, TOP_MODULATE);
            set_tss(dev, TSS_ALPHAARG1, TA_TEXTURE);
            set_tss(dev, TSS_ALPHAARG2, TA_DIFFUSE);
            (*d).SetSamplerState(0, SAMP_MAGFILTER, 1); // POINT
            (*d).SetSamplerState(0, SAMP_MINFILTER, 1);
            (*d).SetFVF(FVF_XYZRHW | FVF_DIFFUSE | 0x100);

            let mut verts = [AnmRenderVertexView::ZERO; 6];
            let mut v = |x: f32, y: f32, u: f32, vv: f32| -> AnmRenderVertexView {
                let mut r = AnmRenderVertexView::ZERO;
                r.x = x;
                r.y = y;
                r.z = 0.0;
                r.rhw = 1.0;
                r.set_color(0xFFFF_FFFF);
                r.uv = AnmTextureUvView { x: u, y: vv };
                r
            };
            // Two triangles covering (0..4, 0..4)
            verts[0] = v(0.0, 0.0, 0.0, 0.0);
            verts[1] = v(4.0, 0.0, 1.0, 0.0);
            verts[2] = v(0.0, 4.0, 0.0, 1.0);
            verts[3] = v(4.0, 0.0, 1.0, 0.0);
            verts[4] = v(4.0, 4.0, 1.0, 1.0);
            verts[5] = v(0.0, 4.0, 0.0, 1.0);
            assert_eq!(
                (*d).DrawPrimitiveUP(
                    PT_TRIANGLELIST,
                    2,
                    verts.as_ptr() as *const c_void,
                    core::mem::size_of::<AnmRenderVertexView>() as u32,
                ),
                0
            );
            let r = Renderer::global();
            assert_eq!(r.pixel_rgba(0, 0), [255, 0, 0, 255]);
            assert_eq!(r.pixel_rgba(3, 0), [0, 255, 0, 255]);
            assert_eq!(r.pixel_rgba(0, 3), [0, 0, 255, 255]);
            assert_eq!(r.pixel_rgba(3, 3), [255, 255, 255, 255]);
            assert_eq!(r.pixel_rgba(4, 4), [0, 0, 0, 255]);

            // Texture modulation with diffuse green scales channels.
            verts[0].set_color(0xFF00_FF00);
            verts[1].set_color(0xFF00_FF00);
            verts[2].set_color(0xFF00_FF00);
            verts[3].set_color(0xFF00_FF00);
            verts[4].set_color(0xFF00_FF00);
            verts[5].set_color(0xFF00_FF00);
            (*d).DrawPrimitiveUP(
                PT_TRIANGLELIST,
                2,
                verts.as_ptr() as *const c_void,
                core::mem::size_of::<AnmRenderVertexView>() as u32,
            );
            assert_eq!(Renderer::global().pixel_rgba(0, 0), [0, 0, 0, 255]); // red * green
            assert_eq!(Renderer::global().pixel_rgba(3, 3), [0, 255, 0, 255]); // white * green

            let rel = (*(*tex).vtable).Release.unwrap();
            rel(tex);
            destroy_test_device(iface, dev);
        }
    }

    #[test]
    fn blend_alpha_and_additive() {
        let _guard = lock();
        unsafe {
            let (iface, dev) = create_test_device();
            let d = d9(dev);
            clear(dev, 0xFF00_0000);
            (*d).SetRenderState(RS_ALPHABLENDENABLE, 1);
            (*d).SetRenderState(RS_SRCBLEND, BLEND_SRCALPHA);
            (*d).SetRenderState(RS_DESTBLEND, BLEND_INVSRCALPHA);
            (*d).SetRenderState(RS_ALPHATESTENABLE, 0);
            (*d).SetRenderState(RS_ZENABLE, 0);
            set_tss(dev, TSS_COLOROP, TOP_SELECTARG1);
            set_tss(dev, TSS_COLORARG1, TA_DIFFUSE);
            set_tss(dev, TSS_ALPHAOP, TOP_SELECTARG1);
            set_tss(dev, TSS_ALPHAARG1, TA_DIFFUSE);
            (*d).SetFVF(FVF_XYZRHW | FVF_DIFFUSE);

            let mut quad = [AnmUntexturedVertexView::ZERO; 4];
            for (i, q) in quad.iter_mut().enumerate() {
                q.x = if i == 0 || i == 2 { 0.0 } else { 10.0 };
                q.y = if i < 2 { 0.0 } else { 10.0 };
                q.set_w(1.0);
                q.set_color(0x80FF_FFFF); // white, alpha 128
            }
            let strip_draw = |d: *mut D3d9DeviceView, verts: &[AnmUntexturedVertexView]| {
                (*d).DrawPrimitiveUP(
                    PT_TRIANGLESTRIP,
                    2,
                    verts.as_ptr() as *const c_void,
                    core::mem::size_of::<AnmUntexturedVertexView>() as u32,
                );
            };
            strip_draw(d, &quad);
            let r = Renderer::global();
            let p = r.pixel_rgba(2, 2);
            assert!(p[0] >= 127 && p[0] <= 129, "blended red = {}", p[0]);
            assert_eq!(p[3], 255);

            // Additive: dest = dest + src*alpha
            clear(dev, 0xFF10_1000);
            (*d).SetRenderState(RS_DESTBLEND, BLEND_ONE);
            for q in quad.iter_mut() {
                q.set_color(0xFFFF_0000);
            }
            strip_draw(d, &quad);
            let p = Renderer::global().pixel_rgba(2, 2);
            assert_eq!(p[0], 255);
            assert_eq!(p[1], 0x10);
            assert_eq!(p[2], 0x00);

            destroy_test_device(iface, dev);
        }
    }

    #[test]
    fn alpha_test_and_zbuffer() {
        let _guard = lock();
        unsafe {
            let (iface, dev) = create_test_device();
            let d = d9(dev);
            clear(dev, 0xFF00_0000);
            (*d).SetRenderState(RS_ALPHABLENDENABLE, 0);
            (*d).SetRenderState(RS_ALPHATESTENABLE, 1);
            (*d).SetRenderState(RS_ALPHAREF, 1);
            (*d).SetRenderState(RS_ALPHAFUNC, CMP_GREATEREQUAL);
            (*d).SetRenderState(RS_ZENABLE, 0);
            set_tss(dev, TSS_COLOROP, TOP_SELECTARG1);
            set_tss(dev, TSS_COLORARG1, TA_DIFFUSE);
            set_tss(dev, TSS_ALPHAOP, TOP_SELECTARG1);
            set_tss(dev, TSS_ALPHAARG1, TA_DIFFUSE);
            (*d).SetFVF(FVF_XYZRHW | FVF_DIFFUSE);
            let mut verts = [AnmUntexturedVertexView::ZERO; 3];
            verts[0].x = 0.0;
            verts[0].y = 0.0;
            verts[1].x = 20.0;
            verts[1].y = 0.0;
            verts[2].x = 0.0;
            verts[2].y = 20.0;
            for v in verts.iter_mut() {
                v.set_w(1.0);
                v.set_color(0x00FF_0000); // alpha 0 -> rejected by alpha test
            }
            (*d).DrawPrimitiveUP(
                PT_TRIANGLELIST,
                1,
                verts.as_ptr() as *const c_void,
                core::mem::size_of::<AnmUntexturedVertexView>() as u32,
            );
            let r = Renderer::global();
            assert_eq!(r.pixel_rgba(2, 2), [0, 0, 0, 255]);

            // Z test: far quad then near quad; zfunc LESSEQUAL.
            (*d).SetRenderState(RS_ALPHATESTENABLE, 0);
            (*d).SetRenderState(RS_ZENABLE, 1);
            (*d).SetRenderState(RS_ZWRITEENABLE, 1);
            (*d).SetRenderState(RS_ZFUNC, CMP_LESSEQUAL);
            let f = (*(*dev).vtable).Clear.unwrap();
            f(dev, 0, core::ptr::null(), 3, 0xFF00_0000, 1.0, 0);
            let mut far = [AnmUntexturedVertexView::ZERO; 3];
            let mut near = [AnmUntexturedVertexView::ZERO; 3];
            for i in 0..3 {
                far[i] = verts[i];
                near[i] = verts[i];
            }
            for v in far.iter_mut() {
                v.z = 0.8;
                v.set_color(0xFF00_FF00);
            }
            for v in near.iter_mut() {
                v.z = 0.2;
                v.set_color(0xFFFF_0000);
            }
            (*d).DrawPrimitiveUP(
                PT_TRIANGLELIST,
                1,
                far.as_ptr() as *const c_void,
                core::mem::size_of::<AnmUntexturedVertexView>() as u32,
            );
            assert_eq!(Renderer::global().pixel_rgba(2, 2), [0, 255, 0, 255]);
            // Far again with greater z must be rejected.
            (*d).DrawPrimitiveUP(
                PT_TRIANGLELIST,
                1,
                far.as_ptr() as *const c_void,
                core::mem::size_of::<AnmUntexturedVertexView>() as u32,
            );
            assert_eq!(Renderer::global().pixel_rgba(2, 2), [0, 255, 0, 255]);
            (*d).DrawPrimitiveUP(
                PT_TRIANGLELIST,
                1,
                near.as_ptr() as *const c_void,
                core::mem::size_of::<AnmUntexturedVertexView>() as u32,
            );
            assert_eq!(Renderer::global().pixel_rgba(2, 2), [255, 0, 0, 255]);
            destroy_test_device(iface, dev);
        }
    }

    #[test]
    fn vertex_buffer_and_draw_primitive() {
        let _guard = lock();
        unsafe {
            let (iface, dev) = create_test_device();
            let d = d9(dev);
            clear(dev, 0xFF00_0000);
            (*d).SetRenderState(RS_ALPHABLENDENABLE, 0);
            (*d).SetRenderState(RS_ALPHATESTENABLE, 0);
            (*d).SetRenderState(RS_ZENABLE, 0);
            set_tss(dev, TSS_COLOROP, TOP_SELECTARG1);
            set_tss(dev, TSS_COLORARG1, TA_DIFFUSE);
            set_tss(dev, TSS_ALPHAOP, TOP_SELECTARG1);
            set_tss(dev, TSS_ALPHAARG1, TA_DIFFUSE);

            let stride = core::mem::size_of::<AnmUntexturedVertexView>() as u32;
            let bytes = stride * 4;
            let mut vb: *mut D3d9VertexBufferView = null_mut();
            assert_eq!(
                (*d).CreateVertexBuffer(
                    bytes,
                    0,
                    FVF_XYZRHW | FVF_DIFFUSE,
                    1,
                    &mut vb,
                    null_mut()
                ),
                0
            );
            assert!(!vb.is_null());
            let mut data: *mut c_void = null_mut();
            assert_eq!((*vb).Lock(0, 0, &mut data, 0), 0);
            let verts = data as *mut AnmUntexturedVertexView;
            let pts = [(10.0f32, 10.0f32), (30.0, 10.0), (10.0, 30.0), (30.0, 30.0)];
            for (i, (x, y)) in pts.iter().enumerate() {
                let v = &mut *verts.add(i);
                v.x = *x;
                v.y = *y;
                v.z = 0.0;
                v.set_w(1.0);
                v.set_color(0xFF00_FF00);
            }
            assert_eq!((*vb).Unlock(), 0);
            assert_eq!(
                (*d).SetStreamSource(0, vb as *mut c_void, 0, stride),
                0
            );
            (*d).SetFVF(FVF_XYZRHW | FVF_DIFFUSE);
            // Triangle fan from a strip: draw two triangles as strip.
            assert_eq!((*d).DrawPrimitive(PT_TRIANGLESTRIP, 0, 2), 0);
            let r = Renderer::global();
            assert_eq!(r.pixel_rgba(15, 15), [0, 255, 0, 255]);
            assert_eq!(r.pixel_rgba(25, 25), [0, 255, 0, 255]);
            assert_eq!(r.pixel_rgba(5, 5), [0, 0, 0, 255]);
            destroy_test_device(iface, dev);
        }
    }

    #[test]
    fn transform_3d_and_texture_stage_tfactor() {
        let _guard = lock();
        unsafe {
            let (iface, dev) = create_test_device();
            let d = d9(dev);
            clear(dev, 0xFF00_0000);
            (*d).SetRenderState(RS_ALPHABLENDENABLE, 0);
            (*d).SetRenderState(RS_ALPHATESTENABLE, 0);
            (*d).SetRenderState(RS_ZENABLE, 0);
            (*d).SetRenderState(RS_TEXTUREFACTOR, 0xFF00_00FF);
            // Texture stage modulate texture * TFACTOR.
            set_tss(dev, TSS_COLOROP, TOP_MODULATE);
            set_tss(dev, TSS_COLORARG1, TA_TEXTURE);
            set_tss(dev, TSS_COLORARG2, TA_TFACTOR);
            set_tss(dev, TSS_ALPHAOP, TOP_MODULATE);
            set_tss(dev, TSS_ALPHAARG1, TA_TEXTURE);
            set_tss(dev, TSS_ALPHAARG2, TA_TFACTOR);
            (*d).SetSamplerState(0, SAMP_MAGFILTER, 1);
            (*d).SetSamplerState(0, SAMP_MINFILTER, 1);
            let tex_px = [255u8, 255, 255, 255].repeat(4); // 2x2 white
            let tex = create_texture_from_rgba(2, 2, D3DFMT_A8R8G8B8, &tex_px);
            (*d).SetTexture(0, tex as *mut c_void);

            // World translation by -0.5 in X (ndc): screen x in 160..480.
            let mut world = MAT4_IDENTITY;
            world[12] = -0.5;
            (*d).SetTransform(TS_WORLD, world.as_ptr() as *const c_void);
            (*d).SetFVF(FVF_XYZ | FVF_DIFFUSE | 0x100);

            // FVF_XYZ|DIFFUSE|TEX1 layout: x,y,z,diffuse,u,v.
            #[repr(C)]
            struct V {
                x: f32,
                y: f32,
                z: f32,
                color: u32,
                u: f32,
                v: f32,
            }
            let mut raw = [
                V { x: -1.0, y: 1.0, z: 0.5, color: 0xFFFF_FFFF, u: 0.0, v: 0.0 },
                V { x: 1.0, y: 1.0, z: 0.5, color: 0xFFFF_FFFF, u: 1.0, v: 0.0 },
                V { x: -1.0, y: -1.0, z: 0.5, color: 0xFFFF_FFFF, u: 0.0, v: 1.0 },
                V { x: 1.0, y: 1.0, z: 0.5, color: 0xFFFF_FFFF, u: 1.0, v: 0.0 },
                V { x: 1.0, y: -1.0, z: 0.5, color: 0xFFFF_FFFF, u: 1.0, v: 1.0 },
                V { x: -1.0, y: -1.0, z: 0.5, color: 0xFFFF_FFFF, u: 0.0, v: 1.0 },
            ];
            assert_eq!(
                (*d).DrawPrimitiveUP(
                    PT_TRIANGLELIST,
                    2,
                    raw.as_mut_ptr() as *const c_void,
                    core::mem::size_of::<V>() as u32
                ),
                0
            );
            let r = Renderer::global();
            // Shifted quad covers screen x 0..480 (ndc -1.5..0.5 -> clip).
            assert_eq!(r.pixel_rgba(100, 100), [0, 0, 255, 255]); // inside: white * blue tfactor
            assert_eq!(r.pixel_rgba(500, 200), [0, 0, 0, 255]); // right of shifted quad

            // Restore world identity for the next test device.
            (*d).SetTransform(TS_WORLD, MAT4_IDENTITY.as_ptr() as *const c_void);
            (*(*tex).vtable).Release.unwrap()(tex);
            destroy_test_device(iface, dev);
        }
    }

    #[test]
    fn texture_transform_3d() {
        let _guard = lock();
        unsafe {
            let (iface, dev) = create_test_device();
            let d = d9(dev);
            clear(dev, 0xFF00_0000);
            (*d).SetRenderState(RS_ALPHABLENDENABLE, 0);
            (*d).SetRenderState(RS_ALPHATESTENABLE, 0);
            (*d).SetRenderState(RS_ZENABLE, 0);
            set_tss(dev, TSS_COLOROP, TOP_SELECTARG1);
            set_tss(dev, TSS_COLORARG1, TA_TEXTURE);
            set_tss(dev, TSS_ALPHAOP, TOP_SELECTARG1);
            set_tss(dev, TSS_ALPHAARG1, TA_TEXTURE);
            set_tss(dev, TSS_TEXTURETRANSFORMFLAGS, 2); // COUNT2
            (*d).SetSamplerState(0, SAMP_MAGFILTER, 1);
            (*d).SetSamplerState(0, SAMP_MINFILTER, 1);

            // 2x2 texture: (0,0) red, (1,0) green, (0,1) blue, (1,1) white.
            let px: [u8; 16] = [
                255, 0, 0, 255, 0, 255, 0, 255, 0, 0, 255, 255, 255, 255, 255, 255,
            ];
            let tex = create_texture_from_rgba(2, 2, D3DFMT_A8R8G8B8, &px);
            (*d).SetTexture(0, tex as *mut c_void);

            // World scale 2/256 maps the setup quad (-128..128) to ndc -1..1.
            let mut world = MAT4_IDENTITY;
            world[0] = 2.0 / 256.0;
            world[5] = 2.0 / 256.0;
            (*d).SetTransform(TS_WORLD, world.as_ptr() as *const c_void);
            // Texture matrix: scale 0.5 + translate (0.5, 0.5) => UV 0.5..1.0.
            let mut tmat = MAT4_IDENTITY;
            tmat[0] = 0.5;
            tmat[5] = 0.5;
            tmat[8] = 0.5;
            tmat[9] = 0.5;
            (*d).SetTransform(TS_TEXTURE0, tmat.as_ptr() as *const c_void);
            (*d).SetFVF(FVF_XYZ | 0x100);

            // Quad from AnmManager::SetupVertexBuffer layout: x,y,z,u,v.
            let quad = [
                AnmUntexturedVertexView { x: -128.0, y: -128.0, z: 0.0, u: 0.0, v: 0.0 },
                AnmUntexturedVertexView { x: 128.0, y: -128.0, z: 0.0, u: 1.0, v: 0.0 },
                AnmUntexturedVertexView { x: -128.0, y: 128.0, z: 0.0, u: 0.0, v: 1.0 },
                AnmUntexturedVertexView { x: 128.0, y: 128.0, z: 0.0, u: 1.0, v: 1.0 },
            ];
            assert_eq!(
                (*d).DrawPrimitiveUP(
                    PT_TRIANGLESTRIP,
                    2,
                    quad.as_ptr() as *const c_void,
                    core::mem::size_of::<AnmUntexturedVertexView>() as u32
                ),
                0
            );
            let r = Renderer::global();
            // Transformed UVs land in the bottom-right white texel.
            assert_eq!(r.pixel_rgba(320, 240), [255, 255, 255, 255]);
            assert_eq!(r.pixel_rgba(10, 10), [255, 255, 255, 255]);

            (*d).SetTransform(TS_WORLD, MAT4_IDENTITY.as_ptr() as *const c_void);
            (*(*tex).vtable).Release.unwrap()(tex);
            destroy_test_device(iface, dev);
        }
    }

    #[test]
    fn surface_memory_copy_dds_bmp_and_formats() {
        let _guard = lock();
        unsafe {
            let (iface, dev) = create_test_device();
            let d = d9(dev);
            clear(dev, 0xFF00_0000);

            // CreateRenderTarget 2x2 A8R8G8B8.
            let mut s1: *mut D3d9SurfaceView = null_mut();
            let create_rt = (*(*d).vtable).CreateRenderTarget.unwrap();
            assert_eq!(
                create_rt(d, 2, 2, D3DFMT_A8R8G8B8, 0, 0, 1, &mut s1, null_mut()),
                0
            );
            assert!(!s1.is_null());
            let mut desc = D3d9SurfaceDescriptionView {
                format: 0, resourceType: 0, usage: 0, pool: 0, multisampleType: 0,
                multisampleQuality: 0, width: 0, height: 0,
            };
            assert_eq!((*(*s1).vtable).GetDesc.unwrap()(s1, &mut desc), 0);
            assert_eq!(desc.width, 2);
            assert_eq!(desc.height, 2);
            assert_eq!(desc.format, D3DFMT_A8R8G8B8);

            // D3DXLoadSurfaceFromMemory from A8R8G8B8 (BGRA) source memory.
            let src_mem: [u8; 8] = [0, 0, 255, 255, 255, 255, 255, 255]; // red, white
            let src_rect = D3d9RectView { left: 0, top: 0, right: 2, bottom: 1 };
            let dst_rect = D3d9RectView { left: 0, top: 0, right: 2, bottom: 1 };
            assert_eq!(
                D3DXLoadSurfaceFromMemory(
                    s1,
                    core::ptr::null(),
                    &dst_rect,
                    src_mem.as_ptr() as *const c_void,
                    D3DFMT_A8R8G8B8,
                    8,
                    core::ptr::null(),
                    &src_rect,
                    1,
                    0
                ),
                0
            );
            let (r, g, b, a) = {
                let p = surface_read_pixel(s1 as *mut RendererSurface, 0, 0);
                (p[0], p[1], p[2], p[3])
            };
            assert_eq!((r, g, b, a), (255, 0, 0, 255));

            // Copy surface -> backbuffer through UpdateSurface at (10, 10).
            let mut bb: *mut D3d9SurfaceView = null_mut();
            let get_bb = (*(*d).vtable).GetBackBuffer.unwrap();
            assert_eq!(get_bb(d, 0, 0, 0, &mut bb), 0);
            let point = D3d9PointView { x: 10, y: 10 };
            let update = (*(*d).vtable).UpdateSurface.unwrap();
            assert_eq!(
                update(d, s1, core::ptr::null(), bb, &point),
                0
            );
            assert_eq!(Renderer::global().pixel_rgba(10, 10), [255, 0, 0, 255]);
            assert_eq!(Renderer::global().pixel_rgba(11, 10), [255, 255, 255, 255]);
            (*(*bb).vtable).Release.unwrap()(bb);

            // 2x2 24-bit BMP (bottom-up).
            let mut bmp: Vec<u8> = Vec::new();
            bmp.extend_from_slice(b"BM");
            bmp.extend_from_slice(&(54u32 + 2 * 8).to_le_bytes());
            bmp.extend_from_slice(&0u32.to_le_bytes());
            bmp.extend_from_slice(&54u32.to_le_bytes());
            bmp.extend_from_slice(&40u32.to_le_bytes());
            bmp.extend_from_slice(&2i32.to_le_bytes());
            bmp.extend_from_slice(&2i32.to_le_bytes());
            bmp.extend_from_slice(&1u16.to_le_bytes());
            bmp.extend_from_slice(&24u16.to_le_bytes());
            bmp.extend_from_slice(&0u32.to_le_bytes());
            bmp.extend_from_slice(&16u32.to_le_bytes());
            bmp.extend_from_slice(&2835i32.to_le_bytes());
            bmp.extend_from_slice(&2835i32.to_le_bytes());
            bmp.extend_from_slice(&0u32.to_le_bytes());
            bmp.extend_from_slice(&0u32.to_le_bytes());
            // bottom row (y=1): blue, white; top row (y=0): red, green
            bmp.extend_from_slice(&[255, 0, 0, 255, 255, 255, 0, 0]);
            bmp.extend_from_slice(&[0, 0, 255, 0, 255, 0, 0, 0]);

            let mut s2: *mut D3d9SurfaceView = null_mut();
            let create_off = (*(*d).vtable).CreateOffscreenPlainSurface.unwrap();
            assert_eq!(
                create_off(d, 2, 2, D3DFMT_A8R8G8B8, 3, &mut s2, null_mut()),
                0
            );
            let mut info: D3d9ImageInfoView = core::mem::zeroed();
            assert_eq!(
                D3DXLoadSurfaceFromFileInMemory(
                    s2,
                    core::ptr::null(),
                    core::ptr::null(),
                    bmp.as_ptr() as *const c_void,
                    bmp.len() as u32,
                    core::ptr::null(),
                    1,
                    0,
                    &mut info as *mut D3d9ImageInfoView as *mut c_void
                ),
                0
            );
            assert_eq!(info.width, 2);
            assert_eq!(info.height, 2);
            let tl = surface_read_pixel(s2 as *mut RendererSurface, 0, 0);
            assert_eq!(tl, [255, 0, 0, 255]);
            let tr = surface_read_pixel(s2 as *mut RendererSurface, 1, 0);
            assert_eq!(tr, [0, 255, 0, 255]);
            let bl = surface_read_pixel(s2 as *mut RendererSurface, 0, 1);
            assert_eq!(bl, [0, 0, 255, 255]);
            let br = surface_read_pixel(s2 as *mut RendererSurface, 1, 1);
            assert_eq!(br, [255, 255, 255, 255]);

            // Copy s2 -> s1 through D3DXLoadSurfaceFromSurface.
            assert_eq!(
                D3DXLoadSurfaceFromSurface(
                    s1,
                    core::ptr::null(),
                    core::ptr::null(),
                    s2,
                    core::ptr::null(),
                    core::ptr::null(),
                    1,
                    0
                ),
                0
            );
            assert_eq!(surface_read_pixel(s1 as *mut RendererSurface, 1, 1), [255, 255, 255, 255]);

            (*(*s1).vtable).Release.unwrap()(s1);
            (*(*s2).vtable).Release.unwrap()(s2);
            destroy_test_device(iface, dev);
        }
    }

    #[test]
    fn texture_formats_a4r4g4b4_and_a1r5g5b5() {
        let _guard = lock();
        unsafe {
            let (iface, dev) = create_test_device();
            let d = d9(dev);

            // A4R4G4B4 texture loaded from A8R8G8B8 memory.
            let mut tex: *mut D3d9TextureView = null_mut();
            assert_eq!(
                D3DXCreateTexture(
                    d,
                    2,
                    1,
                    1,
                    0,
                    D3DFMT_A4R4G4B4,
                    1,
                    &mut tex
                ),
                0
            );
            assert!(!tex.is_null());
            let mut desc = D3d9SurfaceDescriptionView {
                format: 0, resourceType: 0, usage: 0, pool: 0, multisampleType: 0,
                multisampleQuality: 0, width: 0, height: 0,
            };
            assert_eq!((*(*tex).vtable).GetLevelDesc.unwrap()(tex, 0, &mut desc), 0);
            assert_eq!(desc.format, D3DFMT_A4R4G4B4);
            assert_eq!(desc.width, 2);
            assert_eq!(desc.height, 1);

            let mut surf: *mut D3d9SurfaceView = null_mut();
            let gsl = (*(*tex).vtable).GetSurfaceLevel.unwrap();
            assert_eq!(gsl(tex, 0, &mut surf), 0);
            assert!(!surf.is_null());
            let src_mem: [u8; 8] = [
                0, 0, 255, 255, // red opaque
                255, 255, 255, 128, // white, alpha 128 -> nibble 8
            ];
            let src_rect = D3d9RectView { left: 0, top: 0, right: 2, bottom: 1 };
            assert_eq!(
                D3DXLoadSurfaceFromMemory(
                    surf,
                    core::ptr::null(),
                    &src_rect,
                    src_mem.as_ptr() as *const c_void,
                    D3DFMT_A8R8G8B8,
                    8,
                    core::ptr::null(),
                    &src_rect,
                    1,
                    0
                ),
                0
            );
            let mut locked = D3d9LockedRectView { pitch: 0, bits: null_mut() };
            assert_eq!((*(*surf).vtable).LockRect.unwrap()(surf, &mut locked, core::ptr::null(), 0), 0);
            assert_eq!(locked.pitch, 4);
            let p = locked.bits as *const u8;
            assert_eq!(*p.add(0), 0x00);
            assert_eq!(*p.add(1), 0xFF); // alpha f, r f, g 0, b 0 => 0xFF00
            assert_eq!(*p.add(2), 0xFF);
            assert_eq!(*p.add(3), 0x8F); // alpha 8, r f, g f, b f => 0x8FFF
            (*(*surf).vtable).UnlockRect.unwrap()(surf);
            (*(*surf).vtable).Release.unwrap()(surf);

            // A1R5G5B5 via D3DXCreateTextureFromFileInMemoryEx (TGA input).
            // TGA header + 2x1 32-bit BGRA pixels.
            let mut tga: Vec<u8> = Vec::new();
            tga.extend_from_slice(&[0, 0, 2, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
            tga.extend_from_slice(&2u16.to_le_bytes());
            tga.extend_from_slice(&1u16.to_le_bytes());
            tga.push(32);
            tga.push(0x28); // top-left origin, 8 alpha bits
            tga.extend_from_slice(&[0, 0, 255, 255, 255, 255, 255, 0]); // red opaque, white alpha 0
            let mut tex2: *mut D3d9TextureView = null_mut();
            assert_eq!(
                D3DXCreateTextureFromFileInMemoryEx(
                    d,
                    tga.as_ptr() as *const c_void,
                    tga.len() as u32,
                    0,
                    0,
                    1,
                    0,
                    D3DFMT_A1R5G5B5,
                    1,
                    1,
                    0xFFFF_FFFF,
                    0,
                    null_mut(),
                    null_mut(),
                    &mut tex2
                ),
                0
            );
            assert!(!tex2.is_null());
            let mut surf2 = texture_surface_level0(tex2);
            assert!(!surf2.is_null());
            let mut locked2 = D3d9LockedRectView { pitch: 0, bits: null_mut() };
            assert_eq!((*(*surf2).vtable).LockRect.unwrap()(surf2, &mut locked2, core::ptr::null(), 0), 0);
            assert_eq!(locked2.pitch, 4);
            let q = locked2.bits as *const u8;
            // red opaque: a=1, r=31(0xF800), g=0, b=0 -> 0xFC00 (5-bit r=31<<10)
            let v0 = u16::from_le_bytes([*q.add(0), *q.add(1)]);
            assert_eq!(v0, 0xFC00);
            // white alpha 0 -> a bit = 0, r/g/b = 31 -> 0x7FFF
            let v1 = u16::from_le_bytes([*q.add(2), *q.add(3)]);
            assert_eq!(v1, 0x7FFF);
            (*(*surf2).vtable).UnlockRect.unwrap()(surf2);
            // Do not release the embedded texture surface's refcount twice; release via texture.
            (*(*surf2).vtable).Release.unwrap()(surf2);
            (*(*tex2).vtable).Release.unwrap()(tex2);
            (*(*tex).vtable).Release.unwrap()(tex);
            // destroy_test_device resets state and (if needed) releases the device.
            destroy_test_device(iface, dev);
        }
    }

    #[test]
    fn present_and_viewport_clip() {
        let _guard = lock();
        unsafe {
            let (iface, dev) = create_test_device();
            let d = d9(dev);
            clear(dev, 0xFF00_0000);
            let vp = RendererViewport {
                x: 10,
                y: 10,
                width: 20,
                height: 20,
                min_z: 0.0,
                max_z: 1.0,
            };
            assert_eq!(
                (*d).SetViewport(&vp as *const RendererViewport as *const c_void),
                0
            );
            let mut got = RendererViewport::new(0, 0);
            let get_vp = (*(*dev).vtable).GetViewport.unwrap();
            assert_eq!(
                get_vp(
                    dev,
                    &mut got as *mut RendererViewport as *mut AnmViewportView
                ),
                0
            );
            assert_eq!(got.x, 10);
            assert_eq!(got.width, 20);

            (*d).SetRenderState(RS_ALPHABLENDENABLE, 0);
            (*d).SetRenderState(RS_ALPHATESTENABLE, 0);
            (*d).SetRenderState(RS_ZENABLE, 0);
            set_tss(dev, TSS_COLOROP, TOP_SELECTARG1);
            set_tss(dev, TSS_COLORARG1, TA_DIFFUSE);
            set_tss(dev, TSS_ALPHAOP, TOP_SELECTARG1);
            set_tss(dev, TSS_ALPHAARG1, TA_DIFFUSE);
            (*d).SetFVF(FVF_XYZRHW | FVF_DIFFUSE);
            let mut verts = [AnmUntexturedVertexView::ZERO; 3];
            verts[0].x = 0.0;
            verts[0].y = 0.0;
            verts[1].x = 640.0;
            verts[1].y = 0.0;
            verts[2].x = 0.0;
            verts[2].y = 480.0;
            for v in verts.iter_mut() {
                v.set_w(1.0);
                v.set_color(0xFFFF_FFFF);
            }
            (*d).DrawPrimitiveUP(
                PT_TRIANGLELIST,
                1,
                verts.as_ptr() as *const c_void,
                core::mem::size_of::<AnmUntexturedVertexView>() as u32,
            );
            let r = Renderer::global();
            assert_eq!(r.pixel_rgba(5, 5), [0, 0, 0, 255]);
            assert_eq!(r.pixel_rgba(15, 15), [255, 255, 255, 255]);
            assert_eq!(r.pixel_rgba(35, 35), [0, 0, 0, 255]);

            // Present is a no-op on native (Platform::present_frame).
            let present = (*(*dev).vtable).Present.unwrap();
            assert_eq!(
                present(dev, core::ptr::null(), core::ptr::null(), 0, core::ptr::null()),
                0
            );
            destroy_test_device(iface, dev);
        }
    }
}
