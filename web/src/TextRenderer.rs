// Port of TextRenderer.hpp + TextRenderer.cpp.
//
// Web notes:
// - GDI is not available in the browser, so the Win32 text calls used by the
//   original path (CreateDIBSection, CreateCompatibleDC, SelectObject,
//   CreateFontA, SetBkMode, SetTextColor, TextOutA, DeleteDC, DeleteObject) are
//   implemented by a small in-memory GDI object table below. The buffer
//   bookkeeping, alpha-bleed pass and control flow are preserved verbatim.
// - TextOutA rasterizes CP932 text through `rasterize_text_mask`: on wasm32 it
//   calls `th10Platform.rasterizeText` (offscreen canvas in th10Platform.js),
//   on native builds a tiny built-in ASCII 5x7 font is used so unit tests can
//   exercise the pixel/format code. The coverage mask is blended into the DIB
//   with GDI semantics (text color mixed with the existing pixel, alpha = 0;
//   the surrounding InvertAlpha turns that into the final alpha channel).
// - `TextHelperView` is implemented as a module (C++ namespace). The existing
//   stub `TextHelperView::CreateTextBuffer()` in GameStartupRuntime.rs cannot be
//   duplicated here (E0592); remove it there and call
//   `crate::TextRenderer::TextHelperView::CreateTextBuffer()` instead.
// - `g_TextRenderBuffer` is owned by this module; TextFontRelease.rs imports it.

use std::collections::HashMap;
use std::sync::{Mutex, MutexGuard, OnceLock};

use core::ffi::c_void;
use core::ptr::null_mut;

use wasm_bindgen::prelude::wasm_bindgen;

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
// Minimal Win32 GDI emulation (web: no GDI/D3D9)
// ---------------------------------------------------------------------------
//
// TH10's text pipeline is written against GDI:
//   CreateDIBSection + CreateCompatibleDC + SelectObject(font/bitmap) +
//   SetBkMode + SetTextColor + TextOutA (+ DeleteDC/DeleteObject in
//   TextFontRelease.rs). On web there is no GDI, so this module keeps the same
//   API and implements a small in-memory object table:
//   * DCs hold the selected font, selected bitmap, text color and background
//     mode (per-DC state, exactly like GDI).
//   * Bitmaps wrap the pixel storage allocated by CreateDIBSection together
//     with width/height/pitch/format.
//   * Fonts record the requested lfHeight and CP932 face name bytes.
// Handles are tagged integer tokens `(id << 4) | tag`, not heap pointers, so
// DeleteObject/DeleteDC are idempotent and cannot double free. Unknown or
// legacy dummy handles are ignored safely.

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

const GDI_HANDLE_TAG_MASK: usize = 0x0f;
const GDI_HANDLE_TAG_DC: usize = 0x1;
const GDI_HANDLE_TAG_BITMAP: usize = 0x2;
const GDI_HANDLE_TAG_FONT: usize = 0x3;

// Extra rows allocated after the requested DIB rows. TH10's InvertAlpha and
// alpha-bleed walk `glyphWidth * 2 + 6` rows, which can exceed the 64 requested
// rows (e.g. Hint glyphSize 30 -> 66 rows). The extra storage keeps that
// arithmetic in bounds; it is never uploaded to the texture (sourceRect only
// covers the requested rows).
const GDI_DIB_GUARD_ROWS: usize = 16;

pub struct GdiBitmap {
    pub pixels: *mut u8,
    pub width: u32,
    pub height: u32,
    pub pitch: i32,
    pub format: u32,
    pub topDown: bool,
    pub allocSize: usize,
}

// Raw pixel pointers live inside the global table; wasm is single-threaded
// and native tests only guard the table with the mutex below.
unsafe impl Send for GdiBitmap {}

pub struct GdiFont {
    pub height: i32,
    pub face: Vec<u8>,
    pub weight: i32,
    pub italic: i32,
    pub underline: i32,
    pub strikeOut: i32,
    pub charSet: u32,
    pub quality: u32,
    pub pitchAndFamily: u32,
}

pub struct GdiDc {
    pub font: HFONT,
    pub bitmap: HBITMAP,
    pub textColor: u32,
    pub bkMode: i32,
    pub bkColor: u32,
}

unsafe impl Send for GdiDc {}

pub struct GdiState {
    pub nextHandle: u32,
    pub dcs: HashMap<usize, GdiDc>,
    pub bitmaps: HashMap<usize, GdiBitmap>,
    pub fonts: HashMap<usize, GdiFont>,
}

impl GdiState {
    fn new() -> Self {
        Self {
            nextHandle: 1,
            dcs: HashMap::new(),
            bitmaps: HashMap::new(),
            fonts: HashMap::new(),
        }
    }

    fn alloc_handle(&mut self, tag: usize) -> usize {
        let id = self.nextHandle;
        self.nextHandle = self.nextHandle.wrapping_add(1);
        if self.nextHandle == 0 {
            self.nextHandle = 1;
        }
        let raw = id.wrapping_shl(4) | ((tag as u32) & (GDI_HANDLE_TAG_MASK as u32));
        raw as usize
    }
}

fn gdi_state() -> MutexGuard<'static, GdiState> {
    static GDI: OnceLock<Mutex<GdiState>> = OnceLock::new();
    let mutex = GDI.get_or_init(|| Mutex::new(GdiState::new()));
    match mutex.lock() {
        Ok(guard) => guard,
        Err(poisoned) => poisoned.into_inner(),
    }
}

// Maps a BITMAPV4HEADER back to the D3DFMT-like code used by
// g_TextRenderFormats / RenderTextToTexture. Returns 0 when unknown.
fn TextRenderFormatFromHeader(info: &BITMAPV4HEADER) -> u32 {
    let bitCount = info.bV4BitCount as u32;
    if info.bV4V4Compression == BI_BITFIELDS {
        let tableLen = unsafe { g_TextRenderFormats.len() };
        let mut index: usize = 0;
        while index < tableLen {
            let entry = unsafe { &*core::ptr::addr_of!(g_TextRenderFormats[index]) };
            if entry.format == -1 {
                break;
            }
            if entry.bitCount as u32 == bitCount
                && entry.alphaMask == info.bV4AlphaMask
                && entry.redMask == info.bV4RedMask
                && entry.greenMask == info.bV4GreenMask
                && entry.blueMask == info.bV4BlueMask
            {
                return entry.format as u32;
            }
            index += 1;
        }
    }
    match bitCount {
        16 => 0x18, // R5G6B5 without bit fields
        32 => 0x16, // X8R8G8B8
        _ => 0,
    }
}

#[inline]
fn MixTextChannel(text: u32, old: u32, coverage: u32) -> u32 {
    (text * coverage + old * (255 - coverage) + 127) / 255
}

// ---------------------------------------------------------------------------
// Glyph rasterization (alpha coverage mask, 8 bits per pixel)
// ---------------------------------------------------------------------------

#[cfg(target_arch = "wasm32")]
#[wasm_bindgen]
extern "C" {
    // `text` and `face` are CP932 byte strings; JS decodes them with
    // TextDecoder('shift_jis'). Returns a `maxWidth * maxHeight` alpha mask
    // (row-major, 1 byte per pixel). JS returns a Uint8Array which wasm-bindgen
    // copies into the returned Vec<u8>.
    #[wasm_bindgen(js_namespace = th10Platform, js_name = rasterizeText)]
    fn js_rasterize_text(
        text: &[u8],
        pixelHeight: u32,
        face: &[u8],
        maxWidth: u32,
        maxHeight: u32,
    ) -> Vec<u8>;
}

#[cfg(not(target_arch = "wasm32"))]
fn NativeGlyph5x7(ch: u8) -> [u8; 7] {
    let upper = if ch >= b'a' && ch <= b'z' { ch - 32 } else { ch };
    match upper {
        b'0' => [0x0E, 0x11, 0x13, 0x15, 0x19, 0x11, 0x0E],
        b'1' => [0x04, 0x0C, 0x04, 0x04, 0x04, 0x04, 0x0E],
        b'2' => [0x0E, 0x11, 0x01, 0x02, 0x04, 0x08, 0x1F],
        b'3' => [0x1F, 0x02, 0x04, 0x02, 0x01, 0x11, 0x0E],
        b'4' => [0x02, 0x06, 0x0A, 0x12, 0x1F, 0x02, 0x02],
        b'5' => [0x1F, 0x10, 0x1E, 0x01, 0x01, 0x11, 0x0E],
        b'6' => [0x06, 0x08, 0x10, 0x1E, 0x11, 0x11, 0x0E],
        b'7' => [0x1F, 0x01, 0x02, 0x04, 0x08, 0x08, 0x08],
        b'8' => [0x0E, 0x11, 0x11, 0x0E, 0x11, 0x11, 0x0E],
        b'9' => [0x0E, 0x11, 0x11, 0x0F, 0x01, 0x02, 0x0C],
        b'A' => [0x0E, 0x11, 0x11, 0x1F, 0x11, 0x11, 0x11],
        b'B' => [0x1E, 0x11, 0x11, 0x1E, 0x11, 0x11, 0x1E],
        b'C' => [0x0E, 0x11, 0x10, 0x10, 0x10, 0x11, 0x0E],
        b'D' => [0x1C, 0x12, 0x11, 0x11, 0x11, 0x12, 0x1C],
        b'E' => [0x1F, 0x10, 0x10, 0x1E, 0x10, 0x10, 0x1F],
        b'F' => [0x1F, 0x10, 0x10, 0x1E, 0x10, 0x10, 0x10],
        b'G' => [0x0E, 0x11, 0x10, 0x17, 0x11, 0x11, 0x0F],
        b'H' => [0x11, 0x11, 0x11, 0x1F, 0x11, 0x11, 0x11],
        b'I' => [0x0E, 0x04, 0x04, 0x04, 0x04, 0x04, 0x0E],
        b'J' => [0x07, 0x02, 0x02, 0x02, 0x02, 0x12, 0x0C],
        b'K' => [0x11, 0x12, 0x14, 0x18, 0x14, 0x12, 0x11],
        b'L' => [0x10, 0x10, 0x10, 0x10, 0x10, 0x10, 0x1F],
        b'M' => [0x11, 0x1B, 0x15, 0x15, 0x11, 0x11, 0x11],
        b'N' => [0x11, 0x11, 0x19, 0x15, 0x13, 0x11, 0x11],
        b'O' => [0x0E, 0x11, 0x11, 0x11, 0x11, 0x11, 0x0E],
        b'P' => [0x1E, 0x11, 0x11, 0x1E, 0x10, 0x10, 0x10],
        b'Q' => [0x0E, 0x11, 0x11, 0x11, 0x15, 0x12, 0x0D],
        b'R' => [0x1E, 0x11, 0x11, 0x1E, 0x14, 0x12, 0x11],
        b'S' => [0x0F, 0x10, 0x10, 0x0E, 0x01, 0x01, 0x1E],
        b'T' => [0x1F, 0x04, 0x04, 0x04, 0x04, 0x04, 0x04],
        b'U' => [0x11, 0x11, 0x11, 0x11, 0x11, 0x11, 0x0E],
        b'V' => [0x11, 0x11, 0x11, 0x11, 0x11, 0x0A, 0x04],
        b'W' => [0x11, 0x11, 0x11, 0x15, 0x15, 0x15, 0x0A],
        b'X' => [0x11, 0x11, 0x0A, 0x04, 0x0A, 0x11, 0x11],
        b'Y' => [0x11, 0x11, 0x0A, 0x04, 0x04, 0x04, 0x04],
        b'Z' => [0x1F, 0x01, 0x02, 0x04, 0x08, 0x10, 0x1F],
        b' ' => [0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00],
        _ => [0x1F, 0x11, 0x11, 0x11, 0x11, 0x11, 0x1F],
    }
}

// Native fallback rasterizer: scaled 5x7 ASCII font, halfwidth cells for
// ASCII, fullwidth placeholder boxes for CP932 lead-byte pairs. Coverage is
// 0 or 255. Used by native unit tests (the game itself only runs on wasm32).
#[cfg(not(target_arch = "wasm32"))]
fn RasterizeTextMaskNative(
    text: &[u8],
    pixel_height: u32,
    max_w: u32,
    max_h: u32,
) -> Vec<u8> {
    let width = max_w as usize;
    let height = max_h as usize;
    let mut mask = vec![0u8; width.saturating_mul(height)];
    if width == 0 || height == 0 || text.is_empty() {
        return mask;
    }
    let cell_height = if pixel_height == 0 { 16 } else { pixel_height as usize };
    let box_glyph = [0x1F, 0x11, 0x11, 0x11, 0x11, 0x11, 0x1F];
    let mut cursor_x: isize = 0;
    let mut index: usize = 0;
    while index < text.len() {
        if cursor_x >= width as isize {
            break;
        }
        let byte = text[index];
        let (glyph, advance) = if byte < 0x80 {
            index += 1;
            (NativeGlyph5x7(byte), (cell_height / 2).max(1))
        } else if ((byte >= 0x81 && byte <= 0x9F) || (byte >= 0xE0 && byte <= 0xFC))
            && index + 1 < text.len()
        {
            index += 2;
            (box_glyph, cell_height.max(1))
        } else {
            index += 1;
            (box_glyph, (cell_height / 2).max(1))
        };
        let cell_w = advance.max(1);
        let max_scale_w = cell_w.saturating_sub(1) / 5;
        let max_scale_h = cell_height.saturating_sub(2) / 7;
        let scale = max_scale_w.min(max_scale_h).max(1);
        let glyph_w = 5 * scale;
        let glyph_h = 7 * scale;
        let base_x = cursor_x + (cell_w.saturating_sub(glyph_w) / 2) as isize;
        let base_y = cell_height.saturating_sub(glyph_h) / 2;
        for (row, bits) in glyph.iter().enumerate() {
            for col in 0..5usize {
                if (bits & (0x10 >> col)) == 0 {
                    continue;
                }
                for sy in 0..scale {
                    let py = base_y + row * scale + sy;
                    if py >= height {
                        continue;
                    }
                    for sx in 0..scale {
                        let px = base_x + (col * scale + sx) as isize;
                        if px < 0 || px >= width as isize {
                            continue;
                        }
                        mask[py * width + px as usize] = 255;
                    }
                }
            }
        }
        cursor_x += cell_w as isize;
    }
    mask
}

fn RasterizeTextMask(
    text: &[u8],
    pixel_height: u32,
    face: &[u8],
    max_w: u32,
    max_h: u32,
) -> Vec<u8> {
    #[cfg(target_arch = "wasm32")]
    {
        js_rasterize_text(text, pixel_height, face, max_w, max_h)
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let _ = face;
        RasterizeTextMaskNative(text, pixel_height, max_w, max_h)
    }
}

// ---------------------------------------------------------------------------
// GDI entry points
// ---------------------------------------------------------------------------

pub unsafe fn CreateCompatibleDC(_hdc: HDC) -> HDC {
    let mut state = gdi_state();
    let handle = state.alloc_handle(GDI_HANDLE_TAG_DC);
    state.dcs.insert(
        handle,
        GdiDc {
            font: null_mut(),
            bitmap: null_mut(),
            textColor: 0,
            bkMode: 2, // OPAQUE
            bkColor: 0x00ff_ffff,
        },
    );
    handle as HDC
}

pub unsafe fn DeleteDC(hdc: HDC) {
    if hdc.is_null() {
        return;
    }
    let key = hdc as usize;
    if key & GDI_HANDLE_TAG_MASK != GDI_HANDLE_TAG_DC {
        return;
    }
    let mut state = gdi_state();
    state.dcs.remove(&key);
}

pub unsafe fn CreateDIBSection(
    _hdc: HDC,
    info: *const BITMAPV4HEADER,
    _usage: u32,
    bits: *mut *mut c_void,
    _section: *mut c_void,
    _offset: u32,
) -> HBITMAP {
    if info.is_null() || bits.is_null() {
        return null_mut();
    }
    let header = &*info;
    let imageSize = header.bV4SizeImage as usize;
    let width = header.bV4Width;
    let bitCount = header.bV4BitCount as u32;
    if imageSize == 0 || width <= 0 || bitCount == 0 {
        return null_mut();
    }
    let width = width as u32;
    let rowPitch = ((width.wrapping_mul(bitCount) / 8 + 3) / 4) * 4;
    if rowPitch == 0 {
        return null_mut();
    }
    let heightField = header.bV4Height;
    let topDown = heightField < 0;
    let mut height = imageSize / rowPitch as usize;
    if height == 0 {
        let absHeight = if heightField < 0 {
            (-(heightField as i64)) as usize
        } else {
            heightField as usize
        };
        height = if topDown {
            absHeight.saturating_sub(1)
        } else {
            absHeight
        };
    }
    let height = height as u32;
    let guardBytes = rowPitch as usize * GDI_DIB_GUARD_ROWS;
    let allocSize = (imageSize + guardBytes + 15) & !15usize;
    let layout = match core::alloc::Layout::from_size_align(allocSize, 16) {
        Ok(layout) => layout,
        Err(_) => return null_mut(),
    };
    let ptr = std::alloc::alloc_zeroed(layout);
    if ptr.is_null() {
        return null_mut();
    }
    let format = TextRenderFormatFromHeader(header);
    let mut state = gdi_state();
    let handle = state.alloc_handle(GDI_HANDLE_TAG_BITMAP);
    state.bitmaps.insert(
        handle,
        GdiBitmap {
            pixels: ptr,
            width,
            height,
            pitch: rowPitch as i32,
            format,
            topDown,
            allocSize,
        },
    );
    *bits = ptr as *mut c_void;
    handle as HBITMAP
}

pub unsafe fn SelectObject(hdc: HDC, object: HGDIOBJ) -> HGDIOBJ {
    let hdc_key = hdc as usize;
    let object_key = object as usize;
    if hdc_key == 0 || object_key == 0 {
        return null_mut();
    }
    let mut state = gdi_state();
    match object_key & GDI_HANDLE_TAG_MASK {
        GDI_HANDLE_TAG_BITMAP => {
            if !state.bitmaps.contains_key(&object_key) {
                return null_mut();
            }
            match state.dcs.get_mut(&hdc_key) {
                Some(dc) => {
                    let previous = dc.bitmap;
                    dc.bitmap = object as HBITMAP;
                    previous as HGDIOBJ
                }
                None => null_mut(),
            }
        }
        GDI_HANDLE_TAG_FONT => {
            if !state.fonts.contains_key(&object_key) {
                return null_mut();
            }
            match state.dcs.get_mut(&hdc_key) {
                Some(dc) => {
                    let previous = dc.font;
                    dc.font = object as HFONT;
                    previous as HGDIOBJ
                }
                None => null_mut(),
            }
        }
        _ => null_mut(),
    }
}

pub unsafe fn DeleteObject(hobject: HGDIOBJ) -> i32 {
    if hobject.is_null() {
        return 1;
    }
    let key = hobject as usize;
    let mut state = gdi_state();
    match key & GDI_HANDLE_TAG_MASK {
        GDI_HANDLE_TAG_BITMAP => {
            if let Some(bitmap) = state.bitmaps.remove(&key) {
                for dc in state.dcs.values_mut() {
                    if dc.bitmap as usize == key {
                        dc.bitmap = null_mut();
                    }
                }
                if !bitmap.pixels.is_null() && bitmap.allocSize > 0 {
                    if let Ok(layout) =
                        core::alloc::Layout::from_size_align(bitmap.allocSize, 16)
                    {
                        std::alloc::dealloc(bitmap.pixels, layout);
                    }
                }
            }
            1
        }
        GDI_HANDLE_TAG_FONT => {
            state.fonts.remove(&key);
            for dc in state.dcs.values_mut() {
                if dc.font as usize == key {
                    dc.font = null_mut();
                }
            }
            1
        }
        // Legacy dummy handles / stock objects / already deleted handles:
        // deleting them is a harmless no-op (GDI also returns TRUE for some).
        _ => 1,
    }
}

pub unsafe fn SetBkMode(hdc: HDC, mode: i32) -> i32 {
    let mut state = gdi_state();
    match state.dcs.get_mut(&(hdc as usize)) {
        Some(dc) => {
            let previous = dc.bkMode;
            dc.bkMode = mode;
            previous
        }
        None => 0,
    }
}

pub unsafe fn SetTextColor(hdc: HDC, color: u32) -> u32 {
    let mut state = gdi_state();
    match state.dcs.get_mut(&(hdc as usize)) {
        Some(dc) => {
            let previous = dc.textColor;
            dc.textColor = color;
            previous
        }
        None => 0,
    }
}

pub unsafe fn CreateFontA(
    height: i32,
    _width: i32,
    _escapement: i32,
    _orientation: i32,
    weight: i32,
    italic: i32,
    underline: i32,
    strike_out: i32,
    char_set: u32,
    _out_precision: u32,
    _clip_precision: u32,
    quality: u32,
    pitch_and_family: u32,
    face_name: *const u8,
) -> HFONT {
    let face = if face_name.is_null() {
        Vec::new()
    } else {
        let mut len = 0usize;
        while len < 256 && *face_name.add(len) != 0 {
            len += 1;
        }
        core::slice::from_raw_parts(face_name, len).to_vec()
    };
    let pixel_height = if height == 0 { 16 } else { height.unsigned_abs() as i32 };
    let mut state = gdi_state();
    let handle = state.alloc_handle(GDI_HANDLE_TAG_FONT);
    state.fonts.insert(
        handle,
        GdiFont {
            height: pixel_height,
            face,
            weight,
            italic,
            underline,
            strikeOut: strike_out,
            charSet: char_set,
            quality,
            pitchAndFamily: pitch_and_family,
        },
    );
    handle as HFONT
}

// GDI TextOutA emulation. `text`/`length` are the raw CP932 bytes passed by
// the caller (strlen length, no NUL). Rasterizes the string into an 8-bit
// coverage mask sized like the selected bitmap and blends it at (x, y):
//   * 0x1a (A4R4G4B4): RGB = text color mixed with the current pixel per
//     coverage; alpha nibble written as 0 (InvertAlpha later flips it to 0xf).
//   * 0x15 (A8R8G8B8): RGB mixed the same way; alpha byte written as 0.
//   * 0x16 (X8R8G8B8): RGB mixed, x byte left untouched.
// Pixels with zero coverage are not touched; out-of-bitmap pixels are clipped.
pub unsafe fn TextOutA(
    hdc: HDC,
    x: i32,
    y: i32,
    text: *const u8,
    length: i32,
) -> i32 {
    if hdc.is_null() || text.is_null() || length <= 0 {
        return 0;
    }
    let hdc_key = hdc as usize;
    if hdc_key & GDI_HANDLE_TAG_MASK != GDI_HANDLE_TAG_DC {
        return 0;
    }
    let text_bytes = core::slice::from_raw_parts(text, length as usize);
    let mut state = gdi_state();
    let (
        bitmap_key,
        text_color,
        font_height,
        font_face,
        bitmap_ptr,
        bitmap_w,
        bitmap_h,
        bitmap_pitch,
        bitmap_format,
    ) = {
        let dc = match state.dcs.get(&hdc_key) {
            Some(dc) => dc,
            None => return 0,
        };
        let bitmap_key = dc.bitmap as usize;
        let bitmap = match state.bitmaps.get(&bitmap_key) {
            Some(bitmap) => bitmap,
            None => return 0,
        };
        let (font_height, font_face) = match state.fonts.get(&(dc.font as usize)) {
            Some(font) => (font.height, font.face.clone()),
            None => (
                16,
                TEXT_FONT_FACE_CP932[..TEXT_FONT_FACE_CP932.len() - 1].to_vec(),
            ),
        };
        (
            bitmap_key,
            dc.textColor,
            font_height,
            font_face,
            bitmap.pixels,
            bitmap.width,
            bitmap.height,
            bitmap.pitch,
            bitmap.format,
        )
    };
    if bitmap_ptr.is_null() || bitmap_pitch <= 0 {
        return 0;
    }
    match bitmap_format {
        0x1a | 0x15 | 0x16 => {}
        _ => return 0,
    }
    let pixel_height = if font_height > 0 { font_height as u32 } else { 16 };
    let mask = RasterizeTextMask(
        text_bytes,
        pixel_height,
        &font_face,
        bitmap_w,
        bitmap_h,
    );
    let mask_w = bitmap_w as usize;
    let mask_h = bitmap_h as usize;
    if mask.len() < mask_w.saturating_mul(mask_h) {
        return 0;
    }
    let bitmap = match state.bitmaps.get(&bitmap_key) {
        Some(bitmap) => bitmap,
        None => return 0,
    };
    let width = bitmap.width as i32;
    let height = bitmap.height as i32;
    let pitch = bitmap.pitch as isize;
    let pixels = bitmap.pixels;
    let top_down = bitmap.topDown;
    let text_r = (text_color >> 16) & 0xff;
    let text_g = (text_color >> 8) & 0xff;
    let text_b = text_color & 0xff;
    let text_r4 = (text_color >> 20) & 0x0f;
    let text_g4 = (text_color >> 12) & 0x0f;
    let text_b4 = (text_color >> 4) & 0x0f;
    for my in 0..mask_h {
        let dy = y + my as i32;
        if dy < 0 || dy >= height {
            continue;
        }
        let row_index = if top_down { dy } else { height - 1 - dy };
        let row = pixels.offset(pitch * row_index as isize);
        let mask_row = &mask[my * mask_w..(my + 1) * mask_w];
        for mx in 0..mask_w {
            let coverage = mask_row[mx] as u32;
            if coverage == 0 {
                continue;
            }
            let dx = x + mx as i32;
            if dx < 0 || dx >= width {
                continue;
            }
            match bitmap_format {
                0x1a => {
                    let pixel = row.add((dx as usize) * 2) as *mut u16;
                    let raw = core::ptr::read_unaligned(pixel);
                    let old_b = (raw & 0x000f) as u32;
                    let old_g = ((raw >> 4) & 0x000f) as u32;
                    let old_r = ((raw >> 8) & 0x000f) as u32;
                    let new_r = MixTextChannel(text_r4, old_r, coverage);
                    let new_g = MixTextChannel(text_g4, old_g, coverage);
                    let new_b = MixTextChannel(text_b4, old_b, coverage);
                    // GDI writes alpha 0; InvertAlpha flips it to 0xf.
                    let value = ((new_r as u16) << 8)
                        | ((new_g as u16) << 4)
                        | (new_b as u16);
                    core::ptr::write_unaligned(pixel, value);
                }
                0x15 => {
                    let pixel = row.add((dx as usize) * 4);
                    let old_b = *pixel as u32;
                    let old_g = *pixel.add(1) as u32;
                    let old_r = *pixel.add(2) as u32;
                    *pixel = MixTextChannel(text_b, old_b, coverage) as u8;
                    *pixel.add(1) = MixTextChannel(text_g, old_g, coverage) as u8;
                    *pixel.add(2) = MixTextChannel(text_r, old_r, coverage) as u8;
                    *pixel.add(3) = 0;
                }
                0x16 => {
                    let pixel = row.add((dx as usize) * 4);
                    let old_b = *pixel as u32;
                    let old_g = *pixel.add(1) as u32;
                    let old_r = *pixel.add(2) as u32;
                    *pixel = MixTextChannel(text_b, old_b, coverage) as u8;
                    *pixel.add(1) = MixTextChannel(text_g, old_g, coverage) as u8;
                    *pixel.add(2) = MixTextChannel(text_r, old_r, coverage) as u8;
                }
                _ => {}
            }
        }
    }
    1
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

    unsafe fn TestCreateFont(height: i32) -> HFONT {
        CreateFontA(
            height,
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
        )
    }

    #[test]
    fn gdi_textout_draws_into_4444_dib() {
        unsafe {
            let mut buffer = TextRenderBufferView::new();
            assert!(buffer.TryAllocateBuffer(64, 16, 0x1a));
            assert!(!buffer.deviceContext.is_null());
            assert!(!buffer.bitmap.is_null());
            assert!(!buffer.pixels.is_null());
            assert_eq!(buffer.width, 64);
            assert_eq!(buffer.height, 16);
            assert_eq!(buffer.pitch, 128);
            assert_eq!(buffer.format, 0x1a);

            let font = TestCreateFont(16);
            assert!(!font.is_null());
            let previousFont = SelectObject(buffer.deviceContext, font);
            assert!(previousFont.is_null());
            assert_eq!(SetBkMode(buffer.deviceContext, TRANSPARENT), 2);
            assert_eq!(SetTextColor(buffer.deviceContext, 0xff00_ff00), 0);

            // RenderTextToTexture order: invert, paint, invert, bleed.
            assert!(buffer.InvertAlpha(16));
            let text = b"A\0";
            assert_eq!(
                TextOutA(buffer.deviceContext, 2, 1, text.as_ptr(), 1),
                1
            );

            let pixelCount = (buffer.imageSize / 2) as usize;
            let pixels = core::slice::from_raw_parts(
                buffer.pixels as *const u16,
                pixelCount,
            );
            let mut covered = 0usize;
            let mut untouched = 0usize;
            for &raw in pixels {
                let view = TextArgb4444PixelView::from_raw(raw);
                if view.red() == 0 && view.green() == 0 && view.blue() == 0 {
                    // Untouched background keeps alpha 0xf from the first invert.
                    assert_eq!(view.alpha(), 0xf);
                    untouched += 1;
                } else {
                    // Covered pixels get alpha 0 from GDI and the green text color.
                    assert_eq!(view.alpha(), 0);
                    assert!(view.green() > 0);
                    assert_eq!(view.red(), 0);
                    assert_eq!(view.blue(), 0);
                    covered += 1;
                }
            }
            assert!(covered > 0, "TextOutA must paint covered pixels");
            assert!(untouched > 0, "some background must stay untouched");

            assert!(buffer.InvertAlpha(16));
            let pixels = core::slice::from_raw_parts(
                buffer.pixels as *const u16,
                pixelCount,
            );
            let opaque = pixels
                .iter()
                .filter(|raw| TextArgb4444PixelView::from_raw(**raw).alpha() == 0xf)
                .count();
            let transparent = pixels
                .iter()
                .filter(|raw| TextArgb4444PixelView::from_raw(**raw).alpha() == 0)
                .count();
            assert_eq!(opaque, covered);
            assert_eq!(transparent, untouched);
            assert!(TextRenderBufferApplyAlphaBleed(
                core::ptr::addr_of_mut!(buffer),
                16,
            ));

            SelectObject(buffer.deviceContext, previousFont);
            assert!(buffer.ReleaseBuffer());
            assert!(!buffer.ReleaseBuffer());
            assert_eq!(DeleteObject(font as HGDIOBJ), 1);
            assert_eq!(DeleteObject(font as HGDIOBJ), 1);
        }
    }

    #[test]
    fn gdi_textout_draws_into_8888_dib() {
        unsafe {
            let mut buffer = TextRenderBufferView::new();
            assert!(buffer.TryAllocateBuffer(64, 16, 0x15));
            assert_eq!(buffer.format, 0x15);
            assert_eq!(buffer.pitch, 256);

            let font = TestCreateFont(16);
            let previousFont = SelectObject(buffer.deviceContext, font);
            assert!(previousFont.is_null());
            assert_eq!(SetBkMode(buffer.deviceContext, TRANSPARENT), 2);
            assert_eq!(SetTextColor(buffer.deviceContext, 0xff11_2233), 0);

            assert!(buffer.InvertAlpha(16));
            let text = b"Hi\0";
            assert_eq!(
                TextOutA(buffer.deviceContext, 2, 1, text.as_ptr(), 2),
                1
            );

            let pixelCount = (buffer.imageSize / 4) as usize;
            let bytes = core::slice::from_raw_parts(
                buffer.pixels as *const u8,
                pixelCount * 4,
            );
            let mut covered = 0usize;
            let mut untouched = 0usize;
            for index in 0..pixelCount {
                let b = bytes[index * 4] as u32;
                let g = bytes[index * 4 + 1] as u32;
                let r = bytes[index * 4 + 2] as u32;
                let a = bytes[index * 4 + 3];
                if r == 0 && g == 0 && b == 0 {
                    assert_eq!(a, 0xff);
                    untouched += 1;
                } else {
                    // Native fallback coverage is 255, so the color is exact.
                    assert_eq!(a, 0);
                    assert_eq!(r, 0x11);
                    assert_eq!(g, 0x22);
                    assert_eq!(b, 0x33);
                    covered += 1;
                }
            }
            assert!(covered > 0);
            assert!(untouched > 0);

            assert!(buffer.InvertAlpha(16));
            let bytes = core::slice::from_raw_parts(
                buffer.pixels as *const u8,
                pixelCount * 4,
            );
            let opaque = (0..pixelCount)
                .filter(|index| bytes[index * 4 + 3] == 0xff)
                .count();
            assert_eq!(opaque, covered);
            assert!(TextRenderBufferApplyAlphaBleed(
                core::ptr::addr_of_mut!(buffer),
                16,
            ));

            SelectObject(buffer.deviceContext, previousFont);
            assert!(buffer.ReleaseBuffer());
            assert_eq!(DeleteObject(font as HGDIOBJ), 1);
        }
    }

    #[test]
    fn gdi_dc_and_object_table_lifecycle() {
        unsafe {
            let hdc = CreateCompatibleDC(null_mut());
            assert!(!hdc.is_null());
            let f1 = TestCreateFont(20);
            let f2 = TestCreateFont(24);
            assert!(!f1.is_null());
            assert!(!f2.is_null());
            assert_ne!(f1, f2);
            assert!(SelectObject(hdc, f1).is_null());
            assert_eq!(SelectObject(hdc, f2), f1);
            assert_eq!(SetBkMode(hdc, TRANSPARENT), 2);
            assert_eq!(SetBkMode(hdc, 1), TRANSPARENT);
            assert_eq!(SetTextColor(hdc, 0xffaa_bbcc), 0);
            assert_eq!(SetTextColor(hdc, 0x1122_3344), 0xffaa_bbcc);

            // Deleting selected fonts / DCs must be safe and idempotent.
            assert_eq!(DeleteObject(f1 as HGDIOBJ), 1);
            assert_eq!(DeleteObject(f2 as HGDIOBJ), 1);
            assert_eq!(DeleteObject(f2 as HGDIOBJ), 1);
            DeleteDC(hdc);
            DeleteDC(hdc);
            assert_eq!(DeleteObject(null_mut()), 1);
            // Legacy dummy font handle from the old stub (1usize as HFONT).
            assert_eq!(DeleteObject(1usize as HGDIOBJ), 1);
            // Selecting into a deleted DC is a harmless no-op.
            assert!(SelectObject(hdc, f1).is_null());
        }
    }

    #[test]
    fn gdi_textout_clips_to_bitmap_bounds() {
        unsafe {
            let mut buffer = TextRenderBufferView::new();
            assert!(buffer.TryAllocateBuffer(16, 8, 0x1a));
            assert!(buffer.InvertAlpha(8));
            let font = TestCreateFont(16);
            assert!(SelectObject(buffer.deviceContext, font).is_null());
            assert_eq!(SetTextColor(buffer.deviceContext, 0xffff_ffff), 0);
            let text = b"AAAAAAAAAAAAAAAA\0";
            assert_eq!(
                TextOutA(buffer.deviceContext, -4, -2, text.as_ptr(), 16),
                1
            );
            assert_eq!(
                TextOutA(buffer.deviceContext, 14, 6, text.as_ptr(), 16),
                1
            );
            // TextOutA with no text / no bitmap must not draw.
            assert_eq!(
                TextOutA(buffer.deviceContext, 0, 0, text.as_ptr(), 0),
                0
            );
            assert_eq!(TextOutA(null_mut(), 0, 0, text.as_ptr(), 4), 0);
            assert!(buffer.ReleaseBuffer());
            assert_eq!(DeleteObject(font as HGDIOBJ), 1);
        }
    }

    #[test]
    fn gdi_processed_rows_beyond_requested_rows_stay_in_bounds() {
        unsafe {
            // Hint glyphSize 30 selects the 58px font and processedRows = 66
            // for a 64-row buffer; the guard allocation must absorb it.
            let mut buffer = TextRenderBufferView::new();
            assert!(buffer.TryAllocateBuffer(1024, 64, 0x1a));
            let font = TestCreateFont(58);
            assert!(SelectObject(buffer.deviceContext, font).is_null());
            assert_eq!(SetBkMode(buffer.deviceContext, TRANSPARENT), 2);
            assert_eq!(SetTextColor(buffer.deviceContext, 0xffff_ffff), 0);
            assert!(buffer.InvertAlpha(66));
            let text = b"A\0";
            assert_eq!(TextOutA(buffer.deviceContext, 0, 0, text.as_ptr(), 1), 1);
            assert!(buffer.InvertAlpha(66));
            assert!(TextRenderBufferApplyAlphaBleed(
                core::ptr::addr_of_mut!(buffer),
                66,
            ));
            assert!(buffer.ReleaseBuffer());
            assert_eq!(DeleteObject(font as HGDIOBJ), 1);
        }
    }
}
