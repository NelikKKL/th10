// Port of TextRenderer.hpp + TextRenderer.cpp.
//
// Web notes:
// - All GDI/D3D9 entry points used by the original text path are unavailable in
//   the browser. They are replaced by minimal local stubs below (clearly marked
//   with TODO(Renderer)); the buffer bookkeeping, alpha-bleed pass and control
//   flow are preserved.
// - `TextHelperView` is implemented as a module (C++ namespace). The existing
//   stub `TextHelperView::CreateTextBuffer()` in GameStartupRuntime.rs cannot be
//   duplicated here (E0592); remove it there and call
//   `crate::TextRenderer::TextHelperView::CreateTextBuffer()` instead.
// - `g_TextRenderBuffer` is owned by this module; TextFontRelease.rs imports it.

use core::ffi::c_void;
use core::ptr::null_mut;

use crate::D3d9View::{D3d9RectView, D3d9SurfaceView, D3d9TextureView};

// Win32 GDI handle aliases (opaque pointers on the original 32-bit target).
pub type HDC = *mut c_void;
pub type HGDIOBJ = *mut c_void;
pub type HBITMAP = *mut c_void;
pub type HFONT = *mut c_void;

// Win32/GDI constants used by the text renderer.
pub const FW_NORMAL: i32 = 400;
pub const FALSE: i32 = 0;
pub const SHIFTJIS_CHARSET: u32 = 128;
pub const OUT_DEFAULT_PRECIS: u32 = 0;
pub const CLIP_DEFAULT_PRECIS: u32 = 0;
pub const ANTIALIASED_QUALITY: u32 = 4;
pub const FIXED_PITCH: u32 = 1;
pub const FF_ROMAN: u32 = 16;
pub const TRANSPARENT: i32 = 1;
pub const BI_BITFIELDS: u32 = 3;
pub const DIB_RGB_COLORS: u32 = 0;

// CreateFontA expects the target's CP932 face name: fullwidth MS Gothic.
pub const TEXT_FONT_FACE_CP932: &[u8] =
    b"\x82\x6c\x82\x72 \x83\x53\x83\x56\x83\x62\x83\x4e\0";

// Partial view of the TH10 text bitmap owner (TextRenderer.hpp).
#[repr(C)]
pub struct TextRenderBufferView {
    pub unknown000: [u8; 0x100],
    pub format: u32,
    pub width: u32,
    pub height: u32,
    pub imageSize: u32,
    pub pitch: i32,
    pub deviceContext: HDC,
    pub previousBitmap: HGDIOBJ,
    pub bitmap: HBITMAP,
    pub pixels: *mut c_void,
}

impl TextRenderBufferView {
    // ProductData.asm initial bytes: 0x100 zeros, then format = 0xFFFFFFFF,
    // remaining fields zeroed.
    pub const fn new() -> Self {
        Self {
            unknown000: [0u8; 0x100],
            format: u32::MAX,
            width: 0,
            height: 0,
            imageSize: 0,
            pitch: 0,
            deviceContext: null_mut(),
            previousBitmap: null_mut(),
            bitmap: null_mut(),
            pixels: null_mut(),
        }
    }

    // Target 0x00436A30.
    pub unsafe fn ReleaseBuffer(&mut self) -> bool {
        if !self.deviceContext.is_null() {
            SelectObject(self.deviceContext, self.previousBitmap);
            DeleteDC(self.deviceContext);
            crate::TextFontRelease::DeleteObject(self.bitmap);
            self.width = 0;
            self.height = 0;
            self.deviceContext = null_mut();
            self.bitmap = null_mut();
            self.previousBitmap = null_mut();
            self.pixels = null_mut();
            self.format = u32::MAX; // static_cast<unsigned int>(-1)
            return true;
        }
        false
    }

    // Target 0x00436AF0. The 108-byte scratch object is the SDK's real V4 DIB
    // header, not a padded BITMAPINFO. Signed divisions and the extra DIB row
    // are observed target behavior; only the requested rows are cleared.
    pub unsafe fn TryAllocateBuffer(
        &mut self,
        requestedWidth: i32,
        requestedHeight: i32,
        requestedFormat: i32,
    ) -> bool {
        self.ReleaseBuffer();
        let mut info: BITMAPV4HEADER = core::mem::zeroed();
        let formatInfo = FindTextRenderFormat(requestedFormat);
        if formatInfo.is_null() {
            return false;
        }

        let rowPitch = (((((requestedWidth as u32)
            .wrapping_mul((*formatInfo).bitCount as u32)) as i32)
            / 8
            + 3)
            / 4)
            * 4;
        info.bV4Size = core::mem::size_of::<BITMAPV4HEADER>() as u32;
        info.bV4Width = requestedWidth;
        info.bV4Height = (0u32.wrapping_sub((requestedHeight as u32).wrapping_add(1u32))) as i32;
        info.bV4Planes = 1;
        info.bV4BitCount = (*formatInfo).bitCount as u16;
        info.bV4SizeImage =
            (rowPitch as u32).wrapping_mul(requestedHeight as u32);
        if requestedFormat != 0x18 && requestedFormat != 0x16 {
            info.bV4V4Compression = BI_BITFIELDS;
            info.bV4RedMask = (*formatInfo).redMask;
            info.bV4GreenMask = (*formatInfo).greenMask;
            info.bV4BlueMask = (*formatInfo).blueMask;
            info.bV4AlphaMask = (*formatInfo).alphaMask;
        }

        let mut newPixels: *mut c_void = null_mut();
        let newBitmap = CreateDIBSection(
            null_mut(),
            &info,
            DIB_RGB_COLORS,
            &mut newPixels,
            null_mut(),
            0,
        );
        if newBitmap.is_null() {
            return false;
        }
        if !newPixels.is_null() && info.bV4SizeImage != 0 {
            core::ptr::write_bytes(newPixels as *mut u8, 0, info.bV4SizeImage as usize);
        }
        let newContext = CreateCompatibleDC(null_mut());
        let oldBitmap = SelectObject(newContext, newBitmap);
        self.deviceContext = newContext;
        self.bitmap = newBitmap;
        self.pixels = newPixels;
        self.imageSize = info.bV4SizeImage;
        self.previousBitmap = oldBitmap;
        self.width = requestedWidth as u32;
        self.height = requestedHeight as u32;
        self.format = requestedFormat as u32;
        self.pitch = rowPitch;
        true
    }

    // Natural member; target's ESI owner/ECX color is private LTCG lowering.
    pub unsafe fn FillColor(&mut self, color: u32) {
        let value: u16 = ((((color >> 20 & 15) << 4 | (color >> 12 & 15)) << 4)
            | (color >> 4 & 15)) as u16;
        let mut pixel = self.pixels as *mut u16;
        let mut i: i32 = 0;
        while i < self.imageSize as i32 {
            *pixel = value;
            i += 2;
            pixel = pixel.add(1);
        }
    }
}

// ProductData.asm global 0x00474918+0x80? Owned here; TextFontRelease.rs uses
// this exact static.
pub static mut g_TextRenderBuffer: TextRenderBufferView = TextRenderBufferView::new();

// ---------------------------------------------------------------------------
// Pixel helper views
// ---------------------------------------------------------------------------

// unsigned short blue:4, green:4, red:4, alpha:4 (little-endian bitfields).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TextArgb4444PixelView {
    pub raw: u16,
}

impl TextArgb4444PixelView {
    pub const fn from_raw(raw: u16) -> Self {
        Self { raw }
    }

    pub fn blue(&self) -> u8 {
        (self.raw & 0x000f) as u8
    }

    pub fn green(&self) -> u8 {
        ((self.raw >> 4) & 0x000f) as u8
    }

    pub fn red(&self) -> u8 {
        ((self.raw >> 8) & 0x000f) as u8
    }

    pub fn alpha(&self) -> u8 {
        ((self.raw >> 12) & 0x000f) as u8
    }

    pub fn set_blue(&mut self, value: u8) {
        self.raw = (self.raw & !0x000fu16) | ((value as u16) & 0x000f);
    }

    pub fn set_green(&mut self, value: u8) {
        self.raw = (self.raw & !0x00f0u16) | (((value as u16) & 0x000f) << 4);
    }

    pub fn set_red(&mut self, value: u8) {
        self.raw = (self.raw & !0x0f00u16) | (((value as u16) & 0x000f) << 8);
    }

    pub fn set_alpha(&mut self, value: u8) {
        self.raw = (self.raw & !0xf000u16) | (((value as u16) & 0x000f) << 12);
    }
}

// Native TH10 bitmap pixels are walked as low-32-bit address words. On wasm32
// usize is 32 bits, so `wrapping_offset` matches the original arithmetic; on a
// 64-bit test host it preserves the same in-bounds behavior without truncating
// the host address.
#[inline]
unsafe fn TextNativePixelAt<T>(pixel: *mut T, delta: isize) -> *mut T {
    pixel.wrapping_offset(delta)
}

unsafe fn AccumulateTextArgb8888Neighbor(
    sums: &mut [u32; 3],
    pixel: *const u8,
    count: &mut u32,
) {
    if *pixel.add(3) != 0 {
        sums[0] = sums[0].wrapping_add(*pixel.add(2) as u32);
        sums[1] = sums[1].wrapping_add(*pixel.add(1) as u32);
        sums[2] = sums[2].wrapping_add(*pixel.add(0) as u32);
        *count = count.wrapping_add(1);
    }
}

unsafe fn AccumulateTextArgb4444Neighbor(
    sums: &mut [u32; 3],
    pixel: *const TextArgb4444PixelView,
    count: &mut u32,
) {
    let p = &*pixel;
    if p.alpha() != 0 {
        sums[0] = sums[0].wrapping_add(p.red() as u32);
        sums[1] = sums[1].wrapping_add(p.green() as u32);
        sums[2] = sums[2].wrapping_add(p.blue() as u32);
        *count = count.wrapping_add(1);
    }
}

// Target 0x00436DA0, complete 946-byte owner. Unlike texture-surface bleed,
// the cursor continues across rows. Vertical neighbors use signed pitch
// divided by the pixel size with truncation toward zero. Only transparent
// destinations are written, and all sampled neighbors have nonzero alpha.
pub unsafe fn TextRenderBufferApplyAlphaBleed(
    buffer: *mut TextRenderBufferView,
    processedRows: u32,
) -> bool {
    match (*buffer).format {
        0x15 => {
            let mut pixel = (*buffer).pixels as *mut u32;
            let width = (*buffer).width;
            let height = (*buffer).height;
            let pitch = (*buffer).pitch;
            let mut y: u32 = 0;
            while y < processedRows {
                let mut x: u32 = 0;
                while x < width {
                    let components = pixel as *mut u8;
                    if *components.add(3) == 0 {
                        let mut sums = [0u32; 3];
                        let mut count: u32 = 0;
                        if x > 0 {
                            AccumulateTextArgb8888Neighbor(
                                &mut sums,
                                TextNativePixelAt(pixel, -1) as *const u8,
                                &mut count,
                            );
                        }
                        if x < width.wrapping_sub(1) {
                            AccumulateTextArgb8888Neighbor(
                                &mut sums,
                                TextNativePixelAt(pixel, 1) as *const u8,
                                &mut count,
                            );
                        }
                        if y > 0 {
                            let delta = -((pitch / 4) as isize);
                            AccumulateTextArgb8888Neighbor(
                                &mut sums,
                                TextNativePixelAt(pixel, delta) as *const u8,
                                &mut count,
                            );
                        }
                        if y < height.wrapping_sub(1) {
                            let delta = (pitch / 4) as isize;
                            AccumulateTextArgb8888Neighbor(
                                &mut sums,
                                TextNativePixelAt(pixel, delta) as *const u8,
                                &mut count,
                            );
                        }
                        if count > 1 {
                            sums[0] /= count;
                            sums[1] /= count;
                            sums[2] /= count;
                        }
                        *components.add(2) = sums[0] as u8;
                        *components.add(1) = sums[1] as u8;
                        *components.add(0) = sums[2] as u8;
                    }
                    pixel = TextNativePixelAt(pixel, 1);
                    x += 1;
                }
                y += 1;
            }
        }
        0x1a => {
            let mut pixel = (*buffer).pixels as *mut TextArgb4444PixelView;
            let width = (*buffer).width;
            let height = (*buffer).height;
            let pitch = (*buffer).pitch;
            let mut y: u32 = 0;
            while y < processedRows {
                let mut x: u32 = 0;
                while x < width {
                    if (*pixel).alpha() == 0 {
                        let mut sums = [0u32; 3];
                        let mut count: u32 = 0;
                        if x > 0 {
                            AccumulateTextArgb4444Neighbor(
                                &mut sums,
                                TextNativePixelAt(pixel, -1),
                                &mut count,
                            );
                        }
                        if x < width.wrapping_sub(1) {
                            AccumulateTextArgb4444Neighbor(
                                &mut sums,
                                TextNativePixelAt(pixel, 1),
                                &mut count,
                            );
                        }
                        if y > 0 {
                            let delta = -((pitch / 2) as isize);
                            AccumulateTextArgb4444Neighbor(
                                &mut sums,
                                TextNativePixelAt(pixel, delta),
                                &mut count,
                            );
                        }
                        if y < height.wrapping_sub(1) {
                            let delta = (pitch / 2) as isize;
                            AccumulateTextArgb4444Neighbor(
                                &mut sums,
                                TextNativePixelAt(pixel, delta),
                                &mut count,
                            );
                        }
                        if count > 1 {
                            sums[0] /= count;
                            sums[1] /= count;
                            sums[2] /= count;
                        }
                        // TH10 halves each averaged four-bit channel here.
                        sums[0] >>= 1;
                        sums[1] >>= 1;
                        sums[2] >>= 1;
                        (*pixel).set_red(sums[0] as u8);
                        (*pixel).set_green(sums[1] as u8);
                        (*pixel).set_blue(sums[2] as u8);
                    }
                    pixel = TextNativePixelAt(pixel, 1);
                    x += 1;
                }
                y += 1;
            }
        }
        _ => {}
    }
    true
}

// ---------------------------------------------------------------------------
// Format table (ProductData.asm 0x00474918) and lookup
// ---------------------------------------------------------------------------

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TextRenderFormatInfo {
    pub format: i32,
    pub bitCount: i32,
    pub alphaMask: u32,
    pub redMask: u32,
    pub greenMask: u32,
    pub blueMask: u32,
}

impl TextRenderFormatInfo {
    pub const fn new(
        format: i32,
        bitCount: i32,
        alphaMask: u32,
        redMask: u32,
        greenMask: u32,
        blueMask: u32,
    ) -> Self {
        Self {
            format,
            bitCount,
            alphaMask,
            redMask,
            greenMask,
            blueMask,
        }
    }
}

// ProductData.asm 0x00474918: six D3D formats followed by the { -1, ... }
// sentinel record (24 bytes each).
pub static mut g_TextRenderFormats: [TextRenderFormatInfo; 7] = [
    TextRenderFormatInfo::new(0x16, 32, 0x0000_0000, 0x00ff_0000, 0x0000_ff00, 0x0000_00ff),
    TextRenderFormatInfo::new(0x15, 32, 0xff00_0000, 0x00ff_0000, 0x0000_ff00, 0x0000_00ff),
    TextRenderFormatInfo::new(0x18, 16, 0x0000_0000, 0x0000_7c00, 0x0000_03e0, 0x0000_001f),
    TextRenderFormatInfo::new(0x17, 16, 0x0000_0000, 0x0000_f800, 0x0000_07e0, 0x0000_001f),
    TextRenderFormatInfo::new(0x19, 16, 0x0000_8000, 0x0000_7c00, 0x0000_03e0, 0x0000_001f),
    TextRenderFormatInfo::new(0x1a, 16, 0x0000_f000, 0x0000_0f00, 0x0000_00f0, 0x0000_000f),
    TextRenderFormatInfo::new(-1, 0, 0, 0, 0, 0),
];

fn FindTextRenderFormat(format: i32) -> *mut TextRenderFormatInfo {
    let mut index: usize = 0;
    unsafe {
        loop {
            let entry = core::ptr::addr_of_mut!(g_TextRenderFormats[index]);
            let f = (*entry).format;
            if f == -1 || f == format {
                // TH10 rejects an explicit -1 request, but otherwise returns
                // the row reached by the search, including the sentinel.
                if format == -1 {
                    return null_mut();
                }
                return entry;
            }
            index += 1;
        }
    }
}

// ---------------------------------------------------------------------------
// Minimal Win32 GDI shims (web: no GDI/D3D9)
// ---------------------------------------------------------------------------

#[repr(C)]
pub struct BITMAPV4HEADER {
    pub bV4Size: u32,
    pub bV4Width: i32,
    pub bV4Height: i32,
    pub bV4Planes: u16,
    pub bV4BitCount: u16,
    pub bV4V4Compression: u32,
    pub bV4SizeImage: u32,
    pub bV4XPelsPerMeter: i32,
    pub bV4YPelsPerMeter: i32,
    pub bV4ClrUsed: u32,
    pub bV4ClrImportant: u32,
    pub bV4RedMask: u32,
    pub bV4GreenMask: u32,
    pub bV4BlueMask: u32,
    pub bV4AlphaMask: u32,
    pub bV4CSType: u32,
    pub bV4Endpoints: [i32; 9],
    pub bV4GammaRed: u32,
    pub bV4GammaGreen: u32,
    pub bV4GammaBlue: u32,
}

pub unsafe fn SelectObject(_hdc: HDC, _object: HGDIOBJ) -> HGDIOBJ {
    // TODO(Renderer): GDI object selection is unavailable on web.
    null_mut()
}

pub unsafe fn CreateCompatibleDC(_hdc: HDC) -> HDC {
    // TODO(Renderer): no GDI device context on web. Return a unique dummy
    // non-null token so `deviceContext != NULL` stays meaningful.
    Box::into_raw(Box::new(0u8)) as HDC
}

pub unsafe fn DeleteDC(hdc: HDC) {
    // TODO(Renderer): frees the dummy token allocated by CreateCompatibleDC.
    if !hdc.is_null() {
        drop(Box::from_raw(hdc as *mut u8));
    }
}

pub unsafe fn CreateDIBSection(
    _hdc: HDC,
    info: *const BITMAPV4HEADER,
    _usage: u32,
    bits: *mut *mut c_void,
    _section: *mut c_void,
    _offset: u32,
) -> HBITMAP {
    // TODO(Renderer): no GDI DIB section on web; allocate the pixel storage
    // with the Rust global allocator and return its pointer as the handle.
    // DeleteObject is a no-op stub, so the allocation is intentionally leaked
    // (one buffer for the lifetime of the process / until a Renderer owner
    // replaces this path).
    let imageSize = (*info).bV4SizeImage as usize;
    if imageSize == 0 || bits.is_null() {
        return null_mut();
    }
    let layout = match core::alloc::Layout::from_size_align(imageSize, 16) {
        Ok(layout) => layout,
        Err(_) => return null_mut(),
    };
    let ptr = std::alloc::alloc_zeroed(layout);
    if ptr.is_null() {
        return null_mut();
    }
    *bits = ptr as *mut c_void;
    ptr as HBITMAP
}

pub unsafe fn SetBkMode(_hdc: HDC, _mode: i32) -> i32 {
    // TODO(Renderer): GDI text state unavailable on web.
    0
}

pub unsafe fn SetTextColor(_hdc: HDC, _color: u32) -> u32 {
    // TODO(Renderer): GDI text state unavailable on web.
    0
}

pub unsafe fn TextOutA(
    _hdc: HDC,
    _x: i32,
    _y: i32,
    _text: *const u8,
    _length: i32,
) -> i32 {
    // TODO(Renderer): glyph rasterization needs the Renderer/font backend on
    // web; the original GDI TextOutA pass is a no-op until then.
    0
}

pub unsafe fn CreateFontA(
    _height: i32,
    _width: i32,
    _escapement: i32,
    _orientation: i32,
    _weight: i32,
    _italic: i32,
    _underline: i32,
    _strike_out: i32,
    _char_set: u32,
    _out_precision: u32,
    _clip_precision: u32,
    _quality: u32,
    _pitch_and_family: u32,
    _face_name: *const u8,
) -> HFONT {
    // TODO(Renderer): GDI font creation unavailable on web. Return a dummy
    // non-null handle; DeleteObject is a no-op stub.
    1usize as HFONT
}

pub unsafe extern "C" fn D3DXLoadSurfaceFromMemory(
    destinationSurface: *mut D3d9SurfaceView,
    destinationPalette: *const c_void,
    destinationRect: *const D3d9RectView,
    sourceMemory: *const c_void,
    sourceFormat: u32,
    sourcePitch: u32,
    sourcePalette: *const c_void,
    sourceRect: *const D3d9RectView,
    filter: u32,
    colorKey: u32,
) -> i32 {
    crate::Renderer::D3DXLoadSurfaceFromMemory(
        destinationSurface, destinationPalette, destinationRect, sourceMemory,
        sourceFormat, sourcePitch, sourcePalette, sourceRect, filter, colorKey,
    )
}

// ---------------------------------------------------------------------------
// TextHelperView namespace
// ---------------------------------------------------------------------------

pub mod TextHelperView {
    use super::{
        g_TextRenderBuffer, CreateDIBSection, CreateFontA, CreateCompatibleDC,
        D3DXLoadSurfaceFromMemory, SelectObject, SetBkMode, SetTextColor, TextOutA,
        TextRenderBufferApplyAlphaBleed, ANTIALIASED_QUALITY, CLIP_DEFAULT_PRECIS,
        FALSE, FF_ROMAN, FIXED_PITCH, FW_NORMAL, OUT_DEFAULT_PRECIS, SHIFTJIS_CHARSET,
        TEXT_FONT_FACE_CP932, TRANSPARENT,
    };
    use core::ffi::{c_void, CStr};
    use core::ptr::null_mut;

    use crate::D3d9View::{D3d9RectView, D3d9SurfaceView, D3d9TextureView};

    // Target 0x00437DB0. The two old-font restores around the second inversion
    // and bleed are both present in TH10. HRESULTs are intentionally unchecked.
    // Both rendering paths use the source i386 low 32 bits for screen-space
    // coordinates and upload rectangles, without signed-overflow UB.
    pub unsafe fn RenderTextToTexture(
        rectangle: *const D3d9RectView,
        x: i32,
        glyphWidth: i32,
        color: u32,
        text: *const u8,
        texture: *mut D3d9TextureView,
    ) {
        let mut glyphWidth = glyphWidth;
        let font;
        if glyphWidth <= 17 {
            font = crate::TextFontRelease::g_TextFont17;
        } else if glyphWidth <= 18 {
            font = crate::TextFontRelease::g_TextFont18;
        } else if glyphWidth <= 19 {
            font = crate::TextFontRelease::g_TextFont19;
        } else if glyphWidth <= 20 {
            font = crate::TextFontRelease::g_TextFont20;
        } else if glyphWidth <= 21 {
            font = crate::TextFontRelease::g_TextFont21;
        } else if glyphWidth <= 22 {
            font = crate::TextFontRelease::g_TextFont22;
        } else if glyphWidth <= 23 {
            font = crate::TextFontRelease::g_TextFont23;
        } else if glyphWidth <= 24 {
            font = crate::TextFontRelease::g_TextFont24;
        } else if glyphWidth <= 25 {
            font = crate::TextFontRelease::g_TextFont25;
        } else if glyphWidth <= 26 {
            font = crate::TextFontRelease::g_TextFont26;
        } else if glyphWidth <= 27 {
            font = crate::TextFontRelease::g_TextFont27;
        } else if glyphWidth <= 28 {
            font = crate::TextFontRelease::g_TextFont28;
        } else if glyphWidth <= 29 {
            font = crate::TextFontRelease::g_TextFont29;
        } else if glyphWidth <= 30 {
            font = crate::TextFontRelease::g_TextFont30;
        } else {
            font = crate::TextFontRelease::g_TextFont31;
        }

        if glyphWidth < 17 {
            glyphWidth = 17;
        }

        let buffer = core::ptr::addr_of_mut!(g_TextRenderBuffer);
        if !(*buffer).pixels.is_null() && (*buffer).imageSize != 0 {
            core::ptr::write_bytes(
                (*buffer).pixels as *mut u8,
                0,
                (*buffer).imageSize as usize,
            );
        }
        let hdc = (*buffer).deviceContext;
        let previousFont = SelectObject(hdc, font);
        let processedRows = ((glyphWidth as u32).wrapping_mul(2u32).wrapping_add(6u32)) as i32;
        (*buffer).InvertAlpha(processedRows);
        SetBkMode(hdc, TRANSPARENT);
        let textLength = if text.is_null() {
            0
        } else {
            CStr::from_ptr(text as *const core::ffi::c_char).to_bytes().len() as i32
        };
        SetTextColor(hdc, 0);
        TextOutA(
            hdc,
            ((x as u32).wrapping_mul(2u32).wrapping_add(2u32)) as i32,
            2,
            text,
            textLength,
        );
        SetTextColor(hdc, color);
        TextOutA(hdc, ((x as u32).wrapping_mul(2u32)) as i32, 0, text, textLength);
        SelectObject(hdc, previousFont);
        (*buffer).InvertAlpha(processedRows);
        TextRenderBufferApplyAlphaBleed(buffer, processedRows as u32);
        SelectObject(hdc, previousFont);

        {
            let mut sourceRect = D3d9RectView {
                left: 0,
                top: 0,
                right: 0,
                bottom: 0,
            };
            sourceRect.left = 0;
            sourceRect.top = 0;
            sourceRect.right = ((*rectangle).right as u32)
                .wrapping_sub((*rectangle).left as u32)
                .wrapping_mul(2u32)
                .wrapping_add(22u32) as i32;
            sourceRect.bottom = ((glyphWidth as u32).wrapping_mul(2u32).wrapping_add(2u32)) as i32;
            if sourceRect.right > 1024 {
                sourceRect.right = 1024;
            }
            if !texture.is_null() {
                let vtable = (*texture).vtable;
                if !vtable.is_null() {
                    if let Some(get_surface_level) = (*vtable).GetSurfaceLevel {
                        let mut surface: *mut D3d9SurfaceView = null_mut();
                        get_surface_level(texture, 0, &mut surface);
                        D3DXLoadSurfaceFromMemory(
                            surface,
                            null_mut(),
                            rectangle,
                            (*buffer).pixels,
                            (*buffer).format,
                            (*buffer).pitch as u32,
                            null_mut(),
                            &sourceRect,
                            4,
                            0,
                        );
                        if !surface.is_null() {
                            let surfaceVtable = (*surface).vtable;
                            if !surfaceVtable.is_null() {
                                if let Some(release) = (*surfaceVtable).Release {
                                    release(surface);
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    // Target 0x00437FE0. The alternate path fills the bitmap with a 4:4:4
    // version of the requested color and draws one foreground pass (no shadow).
    // The same font restoration and bleed steps are retained as the main path.
    pub unsafe fn RenderTextToTextureAlternate(
        rectangle: *const D3d9RectView,
        x: i32,
        glyphWidth: i32,
        color: u32,
        text: *const u8,
        texture: *mut D3d9TextureView,
    ) {
        let mut glyphWidth = glyphWidth;
        let font;
        if glyphWidth <= 17 {
            font = crate::TextFontRelease::g_TextFont17;
        } else if glyphWidth <= 18 {
            font = crate::TextFontRelease::g_TextFont18;
        } else if glyphWidth <= 19 {
            font = crate::TextFontRelease::g_TextFont19;
        } else if glyphWidth <= 20 {
            font = crate::TextFontRelease::g_TextFont20;
        } else if glyphWidth <= 21 {
            font = crate::TextFontRelease::g_TextFont21;
        } else if glyphWidth <= 22 {
            font = crate::TextFontRelease::g_TextFont22;
        } else if glyphWidth <= 23 {
            font = crate::TextFontRelease::g_TextFont23;
        } else if glyphWidth <= 24 {
            font = crate::TextFontRelease::g_TextFont24;
        } else if glyphWidth <= 25 {
            font = crate::TextFontRelease::g_TextFont25;
        } else if glyphWidth <= 26 {
            font = crate::TextFontRelease::g_TextFont26;
        } else if glyphWidth <= 27 {
            font = crate::TextFontRelease::g_TextFont27;
        } else if glyphWidth <= 28 {
            font = crate::TextFontRelease::g_TextFont28;
        } else if glyphWidth <= 29 {
            font = crate::TextFontRelease::g_TextFont29;
        } else if glyphWidth <= 30 {
            font = crate::TextFontRelease::g_TextFont30;
        } else {
            font = crate::TextFontRelease::g_TextFont31;
        }

        if glyphWidth < 17 {
            glyphWidth = 17;
        }

        let buffer = core::ptr::addr_of_mut!(g_TextRenderBuffer);
        (*buffer).FillColor(color);
        let hdc = (*buffer).deviceContext;
        let previousFont = SelectObject(hdc, font);
        let processedRows = ((glyphWidth as u32).wrapping_mul(2u32).wrapping_add(6u32)) as i32;
        (*buffer).InvertAlpha(processedRows);
        SetBkMode(hdc, TRANSPARENT);
        let textLength = if text.is_null() {
            0
        } else {
            CStr::from_ptr(text as *const core::ffi::c_char).to_bytes().len() as i32
        };
        SetTextColor(hdc, color);
        TextOutA(hdc, ((x as u32).wrapping_mul(2u32)) as i32, 0, text, textLength);
        SelectObject(hdc, previousFont);
        (*buffer).InvertAlpha(processedRows);
        TextRenderBufferApplyAlphaBleed(buffer, processedRows as u32);
        SelectObject(hdc, previousFont);

        {
            let mut sourceRect = D3d9RectView {
                left: 0,
                top: 0,
                right: 0,
                bottom: 0,
            };
            sourceRect.left = 0;
            sourceRect.top = 0;
            sourceRect.right = ((*rectangle).right as u32)
                .wrapping_sub((*rectangle).left as u32)
                .wrapping_mul(2u32)
                .wrapping_add(22u32) as i32;
            sourceRect.bottom = ((glyphWidth as u32).wrapping_mul(2u32).wrapping_add(2u32)) as i32;
            if sourceRect.right > 1024 {
                sourceRect.right = 1024;
            }
            if !texture.is_null() {
                let vtable = (*texture).vtable;
                if !vtable.is_null() {
                    if let Some(get_surface_level) = (*vtable).GetSurfaceLevel {
                        let mut surface: *mut D3d9SurfaceView = null_mut();
                        get_surface_level(texture, 0, &mut surface);
                        D3DXLoadSurfaceFromMemory(
                            surface,
                            null_mut(),
                            rectangle,
                            (*buffer).pixels,
                            (*buffer).format,
                            (*buffer).pitch as u32,
                            null_mut(),
                            &sourceRect,
                            4,
                            0,
                        );
                        if !surface.is_null() {
                            let surfaceVtable = (*surface).vtable;
                            if !surfaceVtable.is_null() {
                                if let Some(release) = (*surfaceVtable).Release {
                                    release(surface);
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    // Target 0x00437A00. Failure of both DIB attempts does not skip the
    // observed RNG-prefix initialization or the fifteen individual font
    // creations.
    pub unsafe fn CreateTextBuffer() {
        if !g_TextRenderBuffer.TryAllocateBuffer(1024, 64, 0x1a) {
            g_TextRenderBuffer.TryAllocateBuffer(1024, 64, 0x15);
        }
        let rng = core::ptr::addr_of_mut!(crate::Rng::g_RngView);
        let mut i: u32 = 0;
        while i < 256 {
            g_TextRenderBuffer.unknown000[i as usize] =
                ((*rng).GetRandomU16() >> 9) as u8;
            i += 1;
        }
        crate::TextFontRelease::g_TextFont17 = CreateFontA(
            32,
            0,
            0,
            0,
            FW_NORMAL,
            FALSE,
            FALSE,
            FALSE,
            SHIFTJIS_CHARSET,
            OUT_DEFAULT_PRECIS,
            CLIP_DEFAULT_PRECIS,
            ANTIALIASED_QUALITY,
            FIXED_PITCH | FF_ROMAN,
            TEXT_FONT_FACE_CP932.as_ptr(),
        );
        crate::TextFontRelease::g_TextFont18 = CreateFontA(
            34,
            0,
            0,
            0,
            FW_NORMAL,
            FALSE,
            FALSE,
            FALSE,
            SHIFTJIS_CHARSET,
            OUT_DEFAULT_PRECIS,
            CLIP_DEFAULT_PRECIS,
            ANTIALIASED_QUALITY,
            FIXED_PITCH | FF_ROMAN,
            TEXT_FONT_FACE_CP932.as_ptr(),
        );
        crate::TextFontRelease::g_TextFont19 = CreateFontA(
            36,
            0,
            0,
            0,
            FW_NORMAL,
            FALSE,
            FALSE,
            FALSE,
            SHIFTJIS_CHARSET,
            OUT_DEFAULT_PRECIS,
            CLIP_DEFAULT_PRECIS,
            ANTIALIASED_QUALITY,
            FIXED_PITCH | FF_ROMAN,
            TEXT_FONT_FACE_CP932.as_ptr(),
        );
        crate::TextFontRelease::g_TextFont20 = CreateFontA(
            38,
            0,
            0,
            0,
            FW_NORMAL,
            FALSE,
            FALSE,
            FALSE,
            SHIFTJIS_CHARSET,
            OUT_DEFAULT_PRECIS,
            CLIP_DEFAULT_PRECIS,
            ANTIALIASED_QUALITY,
            FIXED_PITCH | FF_ROMAN,
            TEXT_FONT_FACE_CP932.as_ptr(),
        );
        crate::TextFontRelease::g_TextFont21 = CreateFontA(
            40,
            0,
            0,
            0,
            FW_NORMAL,
            FALSE,
            FALSE,
            FALSE,
            SHIFTJIS_CHARSET,
            OUT_DEFAULT_PRECIS,
            CLIP_DEFAULT_PRECIS,
            ANTIALIASED_QUALITY,
            FIXED_PITCH | FF_ROMAN,
            TEXT_FONT_FACE_CP932.as_ptr(),
        );
        crate::TextFontRelease::g_TextFont22 = CreateFontA(
            42,
            0,
            0,
            0,
            FW_NORMAL,
            FALSE,
            FALSE,
            FALSE,
            SHIFTJIS_CHARSET,
            OUT_DEFAULT_PRECIS,
            CLIP_DEFAULT_PRECIS,
            ANTIALIASED_QUALITY,
            FIXED_PITCH | FF_ROMAN,
            TEXT_FONT_FACE_CP932.as_ptr(),
        );
        crate::TextFontRelease::g_TextFont23 = CreateFontA(
            44,
            0,
            0,
            0,
            FW_NORMAL,
            FALSE,
            FALSE,
            FALSE,
            SHIFTJIS_CHARSET,
            OUT_DEFAULT_PRECIS,
            CLIP_DEFAULT_PRECIS,
            ANTIALIASED_QUALITY,
            FIXED_PITCH | FF_ROMAN,
            TEXT_FONT_FACE_CP932.as_ptr(),
        );
        crate::TextFontRelease::g_TextFont24 = CreateFontA(
            46,
            0,
            0,
            0,
            FW_NORMAL,
            FALSE,
            FALSE,
            FALSE,
            SHIFTJIS_CHARSET,
            OUT_DEFAULT_PRECIS,
            CLIP_DEFAULT_PRECIS,
            ANTIALIASED_QUALITY,
            FIXED_PITCH | FF_ROMAN,
            TEXT_FONT_FACE_CP932.as_ptr(),
        );
        crate::TextFontRelease::g_TextFont25 = CreateFontA(
            48,
            0,
            0,
            0,
            FW_NORMAL,
            FALSE,
            FALSE,
            FALSE,
            SHIFTJIS_CHARSET,
            OUT_DEFAULT_PRECIS,
            CLIP_DEFAULT_PRECIS,
            ANTIALIASED_QUALITY,
            FIXED_PITCH | FF_ROMAN,
            TEXT_FONT_FACE_CP932.as_ptr(),
        );
        crate::TextFontRelease::g_TextFont26 = CreateFontA(
            50,
            0,
            0,
            0,
            FW_NORMAL,
            FALSE,
            FALSE,
            FALSE,
            SHIFTJIS_CHARSET,
            OUT_DEFAULT_PRECIS,
            CLIP_DEFAULT_PRECIS,
            ANTIALIASED_QUALITY,
            FIXED_PITCH | FF_ROMAN,
            TEXT_FONT_FACE_CP932.as_ptr(),
        );
        crate::TextFontRelease::g_TextFont27 = CreateFontA(
            52,
            0,
            0,
            0,
            FW_NORMAL,
            FALSE,
            FALSE,
            FALSE,
            SHIFTJIS_CHARSET,
            OUT_DEFAULT_PRECIS,
            CLIP_DEFAULT_PRECIS,
            ANTIALIASED_QUALITY,
            FIXED_PITCH | FF_ROMAN,
            TEXT_FONT_FACE_CP932.as_ptr(),
        );
        crate::TextFontRelease::g_TextFont28 = CreateFontA(
            54,
            0,
            0,
            0,
            FW_NORMAL,
            FALSE,
            FALSE,
            FALSE,
            SHIFTJIS_CHARSET,
            OUT_DEFAULT_PRECIS,
            CLIP_DEFAULT_PRECIS,
            ANTIALIASED_QUALITY,
            FIXED_PITCH | FF_ROMAN,
            TEXT_FONT_FACE_CP932.as_ptr(),
        );
        crate::TextFontRelease::g_TextFont29 = CreateFontA(
            56,
            0,
            0,
            0,
            FW_NORMAL,
            FALSE,
            FALSE,
            FALSE,
            SHIFTJIS_CHARSET,
            OUT_DEFAULT_PRECIS,
            CLIP_DEFAULT_PRECIS,
            ANTIALIASED_QUALITY,
            FIXED_PITCH | FF_ROMAN,
            TEXT_FONT_FACE_CP932.as_ptr(),
        );
        crate::TextFontRelease::g_TextFont30 = CreateFontA(
            58,
            0,
            0,
            0,
            FW_NORMAL,
            FALSE,
            FALSE,
            FALSE,
            SHIFTJIS_CHARSET,
            OUT_DEFAULT_PRECIS,
            CLIP_DEFAULT_PRECIS,
            ANTIALIASED_QUALITY,
            FIXED_PITCH | FF_ROMAN,
            TEXT_FONT_FACE_CP932.as_ptr(),
        );
        crate::TextFontRelease::g_TextFont31 = CreateFontA(
            60,
            0,
            0,
            0,
            FW_NORMAL,
            FALSE,
            FALSE,
            FALSE,
            SHIFTJIS_CHARSET,
            OUT_DEFAULT_PRECIS,
            CLIP_DEFAULT_PRECIS,
            ANTIALIASED_QUALITY,
            FIXED_PITCH | FF_ROMAN,
            TEXT_FONT_FACE_CP932.as_ptr(),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use core::ffi::c_void;

    #[test]
    fn render_buffer_view_defaults() {
        let buffer = TextRenderBufferView::new();
        assert_eq!(buffer.format, u32::MAX);
        assert_eq!(buffer.width, 0);
        assert_eq!(buffer.height, 0);
        assert_eq!(buffer.imageSize, 0);
        assert_eq!(buffer.pitch, 0);
        assert!(buffer.deviceContext.is_null());
        assert!(buffer.previousBitmap.is_null());
        assert!(buffer.bitmap.is_null());
        assert!(buffer.pixels.is_null());
        assert_eq!(buffer.unknown000.len(), 0x100);
    }

    #[test]
    fn format_info_size_and_offsets() {
        assert_eq!(core::mem::size_of::<TextRenderFormatInfo>(), 0x18);
        assert_eq!(
            core::mem::offset_of!(TextRenderFormatInfo, redMask),
            12
        );
        assert_eq!(
            core::mem::offset_of!(TextRenderFormatInfo, blueMask),
            20
        );
        assert_eq!(core::mem::size_of::<TextArgb4444PixelView>(), 2);
        assert_eq!(core::mem::offset_of!(TextRenderBufferView, format), 0x100);
        assert_eq!(core::mem::offset_of!(TextRenderBufferView, width), 0x104);
        assert_eq!(core::mem::offset_of!(TextRenderBufferView, height), 0x108);
        assert_eq!(core::mem::offset_of!(TextRenderBufferView, imageSize), 0x10c);
        assert_eq!(core::mem::offset_of!(TextRenderBufferView, pitch), 0x110);
    }

    #[cfg(target_pointer_width = "32")]
    #[test]
    fn render_buffer_layout_matches_header_32bit() {
        assert_eq!(core::mem::offset_of!(TextRenderBufferView, deviceContext), 0x114);
        assert_eq!(core::mem::offset_of!(TextRenderBufferView, previousBitmap), 0x118);
        assert_eq!(core::mem::offset_of!(TextRenderBufferView, bitmap), 0x11c);
        assert_eq!(core::mem::offset_of!(TextRenderBufferView, pixels), 0x120);
        assert_eq!(core::mem::size_of::<TextRenderBufferView>(), 0x124);
    }

    #[test]
    fn format_table_lookup() {
        unsafe {
            let entry = FindTextRenderFormat(0x1a);
            assert!(!entry.is_null());
            assert_eq!((*entry).format, 0x1a);
            assert_eq!((*entry).bitCount, 16);
            assert_eq!((*entry).alphaMask, 0x0000_f000);
            assert_eq!((*entry).redMask, 0x0000_0f00);
            assert_eq!((*entry).greenMask, 0x0000_00f0);
            assert_eq!((*entry).blueMask, 0x0000_000f);

            assert!(FindTextRenderFormat(-1).is_null());
            let sentinel = FindTextRenderFormat(0x1234);
            assert!(!sentinel.is_null());
            assert_eq!((*sentinel).format, -1);
        }
    }

    #[test]
    fn argb4444_pixel_accessors() {
        let mut p = TextArgb4444PixelView::from_raw(0);
        p.set_blue(0x3);
        p.set_green(0x5);
        p.set_red(0xa);
        p.set_alpha(0xc);
        assert_eq!(p.raw, 0xca53);
        assert_eq!(p.blue(), 3);
        assert_eq!(p.green(), 5);
        assert_eq!(p.red(), 0xa);
        assert_eq!(p.alpha(), 0xc);
    }

    #[test]
    fn fill_color_packs_444_channels() {
        let mut data: Vec<u16> = vec![0; 4];
        let mut buffer = TextRenderBufferView::new();
        buffer.format = 0x1a;
        buffer.imageSize = (data.len() * 2) as u32;
        buffer.pixels = data.as_mut_ptr() as *mut c_void;
        unsafe {
            buffer.FillColor(0xffa0_b0c0);
        }
        // R high nibble = 0xa, G = 0xb, B = 0xc; alpha nibble stays 0.
        assert_eq!(data, vec![0x0abc, 0x0abc, 0x0abc, 0x0abc]);
    }
}
