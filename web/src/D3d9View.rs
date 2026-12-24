// Port of D3d9View.hpp.
//
// Opaque Direct3D 9 COM views and the subset of device/vertex-buffer/texture/
// surface vtable slots used by the original binary. No real Direct3D calls are
// made on the web; Renderer.rs will expose equivalent draw commands later.
// The vtable structs are kept with the original field names and slot indices.

use core::ffi::c_void;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct D3d9LockedRectView {
    pub pitch: i32,
    pub bits: *mut c_void,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct D3d9RectView {
    pub left: i32,
    pub top: i32,
    pub right: i32,
    pub bottom: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct D3d9PointView {
    pub x: i32,
    pub y: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct D3d9ImageInfoView {
    pub width: u32,
    pub height: u32,
    pub depth: u32,
    pub mipLevels: u32,
    pub format: u32,
    pub resourceType: u32,
    pub imageFileFormat: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct D3d9SurfaceDescriptionView {
    pub format: u32,
    pub resourceType: u32,
    pub usage: u32,
    pub pool: u32,
    pub multisampleType: u32,
    pub multisampleQuality: u32,
    pub width: u32,
    pub height: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct D3d9ClearRectView {
    pub left: i32,
    pub top: i32,
    pub right: i32,
    pub bottom: i32,
}

// ---------------------------------------------------------------------------
// COM method pointer typedefs (long on Win32 is i32, unsigned long is u32).
// The typedef names are preserved; nullable function pointers use Option so
// they have the same pointer-sized representation as the C++ NULL-able slots.
// ---------------------------------------------------------------------------

pub type D3d9CreateVertexBuffer = Option<
    unsafe extern "system" fn(
        device: *mut D3d9DeviceView,
        length: u32,
        usage: u32,
        fvf: u32,
        pool: u32,
        vertexBuffer: *mut *mut D3d9VertexBufferView,
        sharedHandle: *mut c_void,
    ) -> i32,
>;

pub type D3d9GetBackBuffer = Option<
    unsafe extern "system" fn(
        device: *mut D3d9DeviceView,
        swapChain: u32,
        backBuffer: u32,
        buffer_type: u32,
        surface: *mut *mut D3d9SurfaceView,
    ) -> i32,
>;

pub type D3d9CreateRenderTarget = Option<
    unsafe extern "system" fn(
        device: *mut D3d9DeviceView,
        width: u32,
        height: u32,
        format: u32,
        multisampleType: u32,
        multisampleQuality: u32,
        lockable: i32,
        surface: *mut *mut D3d9SurfaceView,
        sharedHandle: *mut c_void,
    ) -> i32,
>;

pub type D3d9UpdateSurface = Option<
    unsafe extern "system" fn(
        device: *mut D3d9DeviceView,
        sourceSurface: *mut D3d9SurfaceView,
        sourceRect: *const D3d9RectView,
        destinationSurface: *mut D3d9SurfaceView,
        destinationPoint: *const D3d9PointView,
    ) -> i32,
>;

pub type D3d9CreateOffscreenPlainSurface = Option<
    unsafe extern "system" fn(
        device: *mut D3d9DeviceView,
        width: u32,
        height: u32,
        format: u32,
        pool: u32,
        surface: *mut *mut D3d9SurfaceView,
        sharedHandle: *mut c_void,
    ) -> i32,
>;

pub type D3d9SetRenderState = Option<
    unsafe extern "system" fn(device: *mut D3d9DeviceView, state: u32, value: u32) -> i32,
>;

pub type D3d9Clear = Option<
    unsafe extern "system" fn(
        device: *mut D3d9DeviceView,
        count: u32,
        rectangles: *const D3d9ClearRectView,
        flags: u32,
        color: u32,
        z: f32,
        stencil: u32,
    ) -> i32,
>;

pub type D3d9SetViewport = Option<
    unsafe extern "system" fn(device: *mut D3d9DeviceView, viewport: *const c_void) -> i32,
>;

pub type D3d9SetTransform = Option<
    unsafe extern "system" fn(
        device: *mut D3d9DeviceView,
        state: u32,
        matrix: *const c_void,
    ) -> i32,
>;

pub type D3d9SetTexture = Option<
    unsafe extern "system" fn(
        device: *mut D3d9DeviceView,
        stage: u32,
        texture: *mut c_void,
    ) -> i32,
>;

pub type D3d9SetTextureStageState = Option<
    unsafe extern "system" fn(
        device: *mut D3d9DeviceView,
        stage: u32,
        state: u32,
        value: u32,
    ) -> i32,
>;

pub type D3d9SetSamplerState = Option<
    unsafe extern "system" fn(
        device: *mut D3d9DeviceView,
        sampler: u32,
        state: u32,
        value: u32,
    ) -> i32,
>;

pub type D3d9DrawPrimitiveUp = Option<
    unsafe extern "system" fn(
        device: *mut D3d9DeviceView,
        primitiveType: u32,
        primitiveCount: u32,
        vertices: *const c_void,
        stride: u32,
    ) -> i32,
>;

pub type D3d9DrawPrimitive = Option<
    unsafe extern "system" fn(
        device: *mut D3d9DeviceView,
        primitiveType: u32,
        startVertex: u32,
        primitiveCount: u32,
    ) -> i32,
>;

pub type D3d9SetFvf =
    Option<unsafe extern "system" fn(device: *mut D3d9DeviceView, fvf: u32) -> i32>;

pub type D3d9SetVertexShader = Option<
    unsafe extern "system" fn(
        device: *mut D3d9DeviceView,
        vertexShader: *mut c_void,
    ) -> i32,
>;

pub type D3d9SetStreamSource = Option<
    unsafe extern "system" fn(
        device: *mut D3d9DeviceView,
        stream: u32,
        streamData: *mut c_void,
        offsetInBytes: u32,
        stride: u32,
    ) -> i32,
>;

pub type D3d9TextureGetSurfaceLevel = Option<
    unsafe extern "system" fn(
        texture: *mut D3d9TextureView,
        level: u32,
        surface: *mut *mut D3d9SurfaceView,
    ) -> i32,
>;

pub type D3d9TextureRelease =
    Option<unsafe extern "system" fn(texture: *mut D3d9TextureView) -> u32>;

pub type D3d9TextureSetPriority = Option<
    unsafe extern "system" fn(texture: *mut D3d9TextureView, priority: u32) -> u32,
>;

pub type D3d9TexturePreLoad = Option<unsafe extern "system" fn(texture: *mut D3d9TextureView)>;

pub type D3d9TextureGetLevelDescription = Option<
    unsafe extern "system" fn(
        texture: *mut D3d9TextureView,
        level: u32,
        description: *mut D3d9SurfaceDescriptionView,
    ) -> i32,
>;

pub type D3d9VertexBufferLock = Option<
    unsafe extern "system" fn(
        buffer: *mut D3d9VertexBufferView,
        offset: u32,
        size: u32,
        data: *mut *mut c_void,
        flags: u32,
    ) -> i32,
>;

pub type D3d9VertexBufferUnlock =
    Option<unsafe extern "system" fn(buffer: *mut D3d9VertexBufferView) -> i32>;

pub type D3d9SurfaceRelease =
    Option<unsafe extern "system" fn(surface: *mut D3d9SurfaceView) -> u32>;

pub type D3d9SurfaceGetDescription = Option<
    unsafe extern "system" fn(
        surface: *mut D3d9SurfaceView,
        description: *mut D3d9SurfaceDescriptionView,
    ) -> i32,
>;

pub type D3d9SurfaceLockRect = Option<
    unsafe extern "system" fn(
        surface: *mut D3d9SurfaceView,
        locked: *mut D3d9LockedRectView,
        rectangle: *const c_void,
        flags: u32,
    ) -> i32,
>;

pub type D3d9SurfaceUnlockRect =
    Option<unsafe extern "system" fn(surface: *mut D3d9SurfaceView) -> i32>;

// ---------------------------------------------------------------------------
// Vtable views. Slot comments with offsets are kept from D3d9View.hpp.
// ---------------------------------------------------------------------------

#[repr(C)]
#[derive(Clone, Copy)]
pub struct D3d9DeviceVtableView {
    pub slots000To044: [*mut c_void; 18],
    pub GetBackBuffer: D3d9GetBackBuffer, // +0x048
    pub slots04CTo064: [*mut c_void; 7],
    pub CreateVertexBuffer: D3d9CreateVertexBuffer, // +0x068
    pub slot06C: *mut c_void,
    pub CreateRenderTarget: D3d9CreateRenderTarget, // +0x070
    pub slot074: *mut c_void,
    pub UpdateSurface: D3d9UpdateSurface, // +0x078
    pub slots07CTo08C: [*mut c_void; 5],
    pub CreateOffscreenPlainSurface: D3d9CreateOffscreenPlainSurface, // +0x090
    pub slots094To0A8: [*mut c_void; 6],
    pub Clear: D3d9Clear, // +0x0AC
    pub SetTransform: D3d9SetTransform, // +0x0B0
    pub slots0B4To0B8: [*mut c_void; 2],
    pub SetViewport: D3d9SetViewport, // +0x0BC
    pub slots0C0To0E0: [*mut c_void; 9],
    pub SetRenderState: D3d9SetRenderState, // +0x0E4
    pub slots0E8To100: [*mut c_void; 7],
    pub SetTexture: D3d9SetTexture, // +0x104
    pub slot108: *mut c_void,
    pub SetTextureStageState: D3d9SetTextureStageState, // +0x10C
    pub slot110: *mut c_void,
    pub SetSamplerState: D3d9SetSamplerState, // +0x114
    pub slots118To140: [*mut c_void; 11],
    pub DrawPrimitive: D3d9DrawPrimitive, // +0x144
    pub slot148: *mut c_void,
    pub DrawPrimitiveUP: D3d9DrawPrimitiveUp, // +0x14C
    pub slots150To160: [*mut c_void; 5],
    pub SetFVF: D3d9SetFvf, // +0x164
    pub slots168To16C: [*mut c_void; 2],
    pub SetVertexShader: D3d9SetVertexShader, // +0x170
    pub slots174To18C: [*mut c_void; 7],
    pub SetStreamSource: D3d9SetStreamSource, // +0x190
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct D3d9VertexBufferVtableView {
    pub slots000To028: [*mut c_void; 11],
    pub Lock: D3d9VertexBufferLock, // +0x02C
    pub Unlock: D3d9VertexBufferUnlock, // +0x030
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct D3d9VertexBufferView {
    pub vtable: *mut D3d9VertexBufferVtableView,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct D3d9TextureVtableView {
    pub QueryInterface: *mut c_void,
    pub AddRef: *mut c_void,
    pub Release: D3d9TextureRelease, // +0x008
    pub slots00CTo018: [*mut c_void; 4],
    pub SetPriority: D3d9TextureSetPriority, // +0x01C
    pub GetPriority: *mut c_void,
    pub PreLoad: D3d9TexturePreLoad, // +0x024
    pub slots028To040: [*mut c_void; 7],
    pub GetLevelDesc: D3d9TextureGetLevelDescription, // +0x044
    pub GetSurfaceLevel: D3d9TextureGetSurfaceLevel, // +0x048
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct D3d9TextureView {
    pub vtable: *mut D3d9TextureVtableView,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct D3d9SurfaceVtableView {
    pub QueryInterface: *mut c_void,
    pub AddRef: *mut c_void,
    pub Release: D3d9SurfaceRelease, // +0x008
    pub slots00CTo02C: [*mut c_void; 9],
    pub GetDesc: D3d9SurfaceGetDescription, // +0x030
    pub LockRect: D3d9SurfaceLockRect, // +0x034
    pub UnlockRect: D3d9SurfaceUnlockRect, // +0x038
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct D3d9SurfaceView {
    pub vtable: *mut D3d9SurfaceVtableView,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct D3d9DeviceView {
    pub vtable: *mut D3d9DeviceVtableView,
}

impl D3d9DeviceView {
    // D3d9View.hpp: long SetTexture(unsigned int stage, void *texture)
    pub fn SetTexture(&mut self, stage: u32, texture: *mut c_void) -> i32 {
        unsafe {
            if self.vtable.is_null() {
                return -1;
            }
            match (*self.vtable).SetTexture {
                Some(set_texture) => set_texture(self as *mut D3d9DeviceView, stage, texture),
                None => -1,
            }
        }
    }

    // Thin null-safe vtable wrappers used by the AnmManager draw path. They
    // keep the D3D9 call sites readable while preserving the original slots.
    pub fn SetRenderState(&mut self, state: u32, value: u32) -> i32 {
        unsafe {
            if self.vtable.is_null() {
                return -1;
            }
            match (*self.vtable).SetRenderState {
                Some(f) => f(self as *mut D3d9DeviceView, state, value),
                None => -1,
            }
        }
    }

    pub fn SetSamplerState(&mut self, sampler: u32, state: u32, value: u32) -> i32 {
        unsafe {
            if self.vtable.is_null() {
                return -1;
            }
            match (*self.vtable).SetSamplerState {
                Some(f) => f(self as *mut D3d9DeviceView, sampler, state, value),
                None => -1,
            }
        }
    }

    pub fn SetTextureStageState(&mut self, stage: u32, state: u32, value: u32) -> i32 {
        unsafe {
            if self.vtable.is_null() {
                return -1;
            }
            match (*self.vtable).SetTextureStageState {
                Some(f) => f(self as *mut D3d9DeviceView, stage, state, value),
                None => -1,
            }
        }
    }

    pub fn SetFVF(&mut self, fvf: u32) -> i32 {
        unsafe {
            if self.vtable.is_null() {
                return -1;
            }
            match (*self.vtable).SetFVF {
                Some(f) => f(self as *mut D3d9DeviceView, fvf),
                None => -1,
            }
        }
    }

    pub fn SetTransform(&mut self, state: u32, matrix: *const c_void) -> i32 {
        unsafe {
            if self.vtable.is_null() {
                return -1;
            }
            match (*self.vtable).SetTransform {
                Some(f) => f(self as *mut D3d9DeviceView, state, matrix),
                None => -1,
            }
        }
    }

    pub fn DrawPrimitiveUP(
        &mut self,
        primitiveType: u32,
        primitiveCount: u32,
        vertices: *const c_void,
        stride: u32,
    ) -> i32 {
        unsafe {
            if self.vtable.is_null() {
                return -1;
            }
            match (*self.vtable).DrawPrimitiveUP {
                Some(f) => f(
                    self as *mut D3d9DeviceView,
                    primitiveType,
                    primitiveCount,
                    vertices,
                    stride,
                ),
                None => -1,
            }
        }
    }

    pub fn DrawPrimitive(
        &mut self,
        primitiveType: u32,
        startVertex: u32,
        primitiveCount: u32,
    ) -> i32 {
        unsafe {
            if self.vtable.is_null() {
                return -1;
            }
            match (*self.vtable).DrawPrimitive {
                Some(f) => f(
                    self as *mut D3d9DeviceView,
                    primitiveType,
                    startVertex,
                    primitiveCount,
                ),
                None => -1,
            }
        }
    }

    pub fn SetStreamSource(
        &mut self,
        stream: u32,
        streamData: *mut c_void,
        offsetInBytes: u32,
        stride: u32,
    ) -> i32 {
        unsafe {
            if self.vtable.is_null() {
                return -1;
            }
            match (*self.vtable).SetStreamSource {
                Some(f) => f(
                    self as *mut D3d9DeviceView,
                    stream,
                    streamData,
                    offsetInBytes,
                    stride,
                ),
                None => -1,
            }
        }
    }

    pub fn SetVertexShader(&mut self, vertexShader: *mut c_void) -> i32 {
        unsafe {
            if self.vtable.is_null() {
                return -1;
            }
            match (*self.vtable).SetVertexShader {
                Some(f) => f(self as *mut D3d9DeviceView, vertexShader),
                None => -1,
            }
        }
    }

    pub fn SetViewport(&mut self, viewport: *const c_void) -> i32 {
        unsafe {
            if self.vtable.is_null() {
                return -1;
            }
            match (*self.vtable).SetViewport {
                Some(f) => f(self as *mut D3d9DeviceView, viewport),
                None => -1,
            }
        }
    }

    pub fn CreateVertexBuffer(
        &mut self,
        length: u32,
        usage: u32,
        fvf: u32,
        pool: u32,
        vertexBuffer: *mut *mut D3d9VertexBufferView,
        sharedHandle: *mut c_void,
    ) -> i32 {
        unsafe {
            if self.vtable.is_null() {
                return -1;
            }
            match (*self.vtable).CreateVertexBuffer {
                Some(f) => f(
                    self as *mut D3d9DeviceView,
                    length,
                    usage,
                    fvf,
                    pool,
                    vertexBuffer,
                    sharedHandle,
                ),
                None => -1,
            }
        }
    }
}

impl D3d9VertexBufferView {
    pub fn Lock(
        &mut self,
        offset: u32,
        size: u32,
        data: *mut *mut c_void,
        flags: u32,
    ) -> i32 {
        unsafe {
            if self.vtable.is_null() {
                return -1;
            }
            match (*self.vtable).Lock {
                Some(f) => f(self as *mut D3d9VertexBufferView, offset, size, data, flags),
                None => -1,
            }
        }
    }

    pub fn Unlock(&mut self) -> i32 {
        unsafe {
            if self.vtable.is_null() {
                return -1;
            }
            match (*self.vtable).Unlock {
                Some(f) => f(self as *mut D3d9VertexBufferView),
                None => -1,
            }
        }
    }
}

// D3d9ViewConstants / D3D9_VIEW_* constants.
// C++ enum has duplicate values (TEXF_POINT == TEXF_NONE == 1), which a Rust
// enum cannot represent, so the enum name is kept as a namespace struct with
// associated constants and the same constants are also re-exported unqualified.
pub struct D3d9ViewConstants;

impl D3d9ViewConstants {
    pub const D3D9_VIEW_RS_DESTBLEND: u32 = 20;
    pub const D3D9_VIEW_RS_ZWRITEENABLE: u32 = 14;
    pub const D3D9_VIEW_RS_TEXTUREFACTOR: u32 = 60;
    pub const D3D9_VIEW_BLEND_ONE: u32 = 2;
    pub const D3D9_VIEW_BLEND_INVSRCALPHA: u32 = 6;
    pub const D3D9_VIEW_TSS_COLOROP: u32 = 1;
    pub const D3D9_VIEW_TSS_COLORARG1: u32 = 2;
    pub const D3D9_VIEW_TSS_COLORARG2: u32 = 3;
    pub const D3D9_VIEW_TSS_ALPHAOP: u32 = 4;
    pub const D3D9_VIEW_TSS_ALPHAARG1: u32 = 5;
    pub const D3D9_VIEW_TSS_ALPHAARG2: u32 = 6;
    pub const D3D9_VIEW_TA_DIFFUSE: u32 = 0;
    pub const D3D9_VIEW_TA_TEXTURE: u32 = 2;
    pub const D3D9_VIEW_TA_TFACTOR: u32 = 3;
    pub const D3D9_VIEW_TOP_SELECTARG1: u32 = 2;
    pub const D3D9_VIEW_TOP_MODULATE: u32 = 4;
    pub const D3D9_VIEW_SAMP_MAGFILTER: u32 = 5;
    pub const D3D9_VIEW_SAMP_MINFILTER: u32 = 6;
    pub const D3D9_VIEW_TEXF_POINT: u32 = 1;
    pub const D3D9_VIEW_TEXF_LINEAR: u32 = 2;
    pub const D3D9_VIEW_TEXF_NONE: u32 = 1;
    pub const D3D9_VIEW_PT_TRIANGLELIST: u32 = 4;
    pub const D3D9_VIEW_PT_TRIANGLESTRIP: u32 = 5;
    pub const D3D9_VIEW_PT_TRIANGLEFAN: u32 = 6;
    pub const D3D9_VIEW_TS_TEXTURE0: u32 = 16;
    pub const D3D9_VIEW_TS_WORLD: u32 = 256;
    pub const D3D9_VIEW_FVF_XYZ: u32 = 0x002;
    pub const D3D9_VIEW_FVF_XYZRHW: u32 = 0x004;
    pub const D3D9_VIEW_FVF_DIFFUSE: u32 = 0x040;
    pub const D3D9_VIEW_FVF_TEX1: u32 = 0x100;
    pub const D3D9_VIEW_POOL_MANAGED: u32 = 1;
    pub const D3D9_VIEW_FMT_UNKNOWN: u32 = 0;
    pub const D3D9_VIEW_FMT_A8R8G8B8: u32 = 21;
    pub const D3D9_VIEW_FMT_A1R5G5B5: u32 = 25;
    pub const D3D9_VIEW_FMT_A4R4G4B4: u32 = 26;
}

pub const D3D9_VIEW_RS_DESTBLEND: u32 = D3d9ViewConstants::D3D9_VIEW_RS_DESTBLEND;
pub const D3D9_VIEW_RS_ZWRITEENABLE: u32 = D3d9ViewConstants::D3D9_VIEW_RS_ZWRITEENABLE;
pub const D3D9_VIEW_RS_TEXTUREFACTOR: u32 = D3d9ViewConstants::D3D9_VIEW_RS_TEXTUREFACTOR;
pub const D3D9_VIEW_BLEND_ONE: u32 = D3d9ViewConstants::D3D9_VIEW_BLEND_ONE;
pub const D3D9_VIEW_BLEND_INVSRCALPHA: u32 = D3d9ViewConstants::D3D9_VIEW_BLEND_INVSRCALPHA;
pub const D3D9_VIEW_TSS_COLOROP: u32 = D3d9ViewConstants::D3D9_VIEW_TSS_COLOROP;
pub const D3D9_VIEW_TSS_COLORARG1: u32 = D3d9ViewConstants::D3D9_VIEW_TSS_COLORARG1;
pub const D3D9_VIEW_TSS_COLORARG2: u32 = D3d9ViewConstants::D3D9_VIEW_TSS_COLORARG2;
pub const D3D9_VIEW_TSS_ALPHAOP: u32 = D3d9ViewConstants::D3D9_VIEW_TSS_ALPHAOP;
pub const D3D9_VIEW_TSS_ALPHAARG1: u32 = D3d9ViewConstants::D3D9_VIEW_TSS_ALPHAARG1;
pub const D3D9_VIEW_TSS_ALPHAARG2: u32 = D3d9ViewConstants::D3D9_VIEW_TSS_ALPHAARG2;
pub const D3D9_VIEW_TA_DIFFUSE: u32 = D3d9ViewConstants::D3D9_VIEW_TA_DIFFUSE;
pub const D3D9_VIEW_TA_TEXTURE: u32 = D3d9ViewConstants::D3D9_VIEW_TA_TEXTURE;
pub const D3D9_VIEW_TA_TFACTOR: u32 = D3d9ViewConstants::D3D9_VIEW_TA_TFACTOR;
pub const D3D9_VIEW_TOP_SELECTARG1: u32 = D3d9ViewConstants::D3D9_VIEW_TOP_SELECTARG1;
pub const D3D9_VIEW_TOP_MODULATE: u32 = D3d9ViewConstants::D3D9_VIEW_TOP_MODULATE;
pub const D3D9_VIEW_SAMP_MAGFILTER: u32 = D3d9ViewConstants::D3D9_VIEW_SAMP_MAGFILTER;
pub const D3D9_VIEW_SAMP_MINFILTER: u32 = D3d9ViewConstants::D3D9_VIEW_SAMP_MINFILTER;
pub const D3D9_VIEW_TEXF_POINT: u32 = D3d9ViewConstants::D3D9_VIEW_TEXF_POINT;
pub const D3D9_VIEW_TEXF_LINEAR: u32 = D3d9ViewConstants::D3D9_VIEW_TEXF_LINEAR;
pub const D3D9_VIEW_TEXF_NONE: u32 = D3d9ViewConstants::D3D9_VIEW_TEXF_NONE;
pub const D3D9_VIEW_PT_TRIANGLELIST: u32 = D3d9ViewConstants::D3D9_VIEW_PT_TRIANGLELIST;
pub const D3D9_VIEW_PT_TRIANGLESTRIP: u32 = D3d9ViewConstants::D3D9_VIEW_PT_TRIANGLESTRIP;
pub const D3D9_VIEW_PT_TRIANGLEFAN: u32 = D3d9ViewConstants::D3D9_VIEW_PT_TRIANGLEFAN;
pub const D3D9_VIEW_TS_TEXTURE0: u32 = D3d9ViewConstants::D3D9_VIEW_TS_TEXTURE0;
pub const D3D9_VIEW_TS_WORLD: u32 = D3d9ViewConstants::D3D9_VIEW_TS_WORLD;
pub const D3D9_VIEW_FVF_XYZ: u32 = D3d9ViewConstants::D3D9_VIEW_FVF_XYZ;
pub const D3D9_VIEW_FVF_XYZRHW: u32 = D3d9ViewConstants::D3D9_VIEW_FVF_XYZRHW;
pub const D3D9_VIEW_FVF_DIFFUSE: u32 = D3d9ViewConstants::D3D9_VIEW_FVF_DIFFUSE;
pub const D3D9_VIEW_FVF_TEX1: u32 = D3d9ViewConstants::D3D9_VIEW_FVF_TEX1;
pub const D3D9_VIEW_POOL_MANAGED: u32 = D3d9ViewConstants::D3D9_VIEW_POOL_MANAGED;
pub const D3D9_VIEW_FMT_UNKNOWN: u32 = D3d9ViewConstants::D3D9_VIEW_FMT_UNKNOWN;
pub const D3D9_VIEW_FMT_A8R8G8B8: u32 = D3d9ViewConstants::D3D9_VIEW_FMT_A8R8G8B8;
pub const D3D9_VIEW_FMT_A1R5G5B5: u32 = D3d9ViewConstants::D3D9_VIEW_FMT_A1R5G5B5;
pub const D3D9_VIEW_FMT_A4R4G4B4: u32 = D3d9ViewConstants::D3D9_VIEW_FMT_A4R4G4B4;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn d3d9_view_rects_and_constants() {
        assert_eq!(core::mem::size_of::<D3d9ClearRectView>(), 16);
        assert_eq!(core::mem::size_of::<D3d9RectView>(), 16);
        assert_eq!(core::mem::size_of::<D3d9PointView>(), 8);
        assert_eq!(core::mem::size_of::<D3d9ImageInfoView>(), 28);
        assert_eq!(D3D9_VIEW_RS_DESTBLEND, 20);
        assert_eq!(D3D9_VIEW_FVF_TEX1, 0x100);
        assert_eq!(D3D9_VIEW_PT_TRIANGLEFAN, 6);
        assert_eq!(D3d9ViewConstants::D3D9_VIEW_SAMP_MAGFILTER as u32, 5);
    }
}
