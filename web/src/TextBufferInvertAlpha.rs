// Port of TextBufferInvertAlpha.cpp.
//
// Target 0x00437160 (157-byte owner): invert GDI bitmap alpha for the three
// supported pixel formats. The A1R5G5B5 path also clears the 15-bit color
// whenever the new alpha becomes zero; the other formats keep RGB.

use core::ffi::c_void;

use crate::TextRenderer::TextRenderBufferView;

// D3DFMT_A1R5G5B5 pixel: the high bit is alpha; the low 15 bits are color.
// C++: unsigned short colors : 15; unsigned short alpha : 1;
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TextPixel1555 {
    pub raw: u16,
}

impl TextPixel1555 {
    pub fn colors(&self) -> u16 {
        self.raw & 0x7fff
    }

    pub fn set_colors(&mut self, value: u16) {
        self.raw = (self.raw & 0x8000) | (value & 0x7fff);
    }

    pub fn alpha(&self) -> u16 {
        (self.raw >> 15) & 1
    }

    pub fn set_alpha(&mut self, value: u16) {
        self.raw = (self.raw & 0x7fff) | ((value & 1) << 15);
    }
}

impl TextRenderBufferView {
    pub unsafe fn InvertAlpha(&mut self, processedRows: i32) -> bool {
        let byteCount = self.pitch.wrapping_mul(processedRows);
        let bytes = self.pixels as *mut u8;

        match self.format {
            0x1a => {
                // A4R4G4B4: flip the alpha nibble of every pixel.
                let mut index: i32 = 1;
                while index < byteCount {
                    *bytes.add(index as usize) ^= 0xf0;
                    index += 2;
                }
            }
            0x19 => {
                // A1R5G5B5: toggle alpha; clear color when it becomes 0.
                if byteCount <= 0 {
                    return true;
                }
                let mut index: i32 = 0;
                let mut cursor = bytes as *mut TextPixel1555;
                while index < byteCount {
                    let mut pixel = *cursor;
                    if pixel.alpha() != 0 {
                        pixel.set_alpha(0);
                        pixel.set_colors(0);
                    } else {
                        pixel.set_alpha(1);
                    }
                    *cursor = pixel;
                    index += 2;
                    cursor = cursor.add(1);
                }
            }
            0x15 => {
                // A8R8G8B8: invert the alpha byte.
                let mut index: i32 = 3;
                while index < byteCount {
                    let p = bytes.add(index as usize);
                    *p = !*p;
                    index += 4;
                }
            }
            _ => return false,
        }
        true
    }
}

// Keeps `c_void` import referenced for downstream signatures/tests without
// depending on std.
#[allow(dead_code)]
type TextInvertAlphaPixelPointer = *mut c_void;

#[cfg(test)]
mod tests {
    use super::*;
    use core::ffi::c_void;
    use core::ptr::null_mut;

    fn make_buffer(
        format: u32,
        width: u32,
        height: u32,
        imageSize: u32,
        pitch: i32,
        pixels: *mut c_void,
    ) -> TextRenderBufferView {
        let mut buffer = TextRenderBufferView::new();
        buffer.format = format;
        buffer.width = width;
        buffer.height = height;
        buffer.imageSize = imageSize;
        buffer.pitch = pitch;
        buffer.pixels = pixels;
        buffer.deviceContext = null_mut();
        buffer.previousBitmap = null_mut();
        buffer.bitmap = null_mut();
        buffer
    }

    #[test]
    fn pixel1555_layout_and_accessors() {
        assert_eq!(core::mem::size_of::<TextPixel1555>(), 2);
        let mut p = TextPixel1555 { raw: 0x7fff };
        assert_eq!(p.alpha(), 0);
        assert_eq!(p.colors(), 0x7fff);
        p.set_alpha(1);
        assert_eq!(p.raw, 0xffff);
        p.set_alpha(0);
        assert_eq!(p.raw, 0x7fff);
        p.set_colors(0x1234);
        assert_eq!(p.raw, 0x1234);
    }

    #[test]
    fn invert_alpha_a4r4g4b4_flips_high_nibbles() {
        // 2x2 A4R4G4B4 (pitch 4).
        let mut data: Vec<u8> = vec![
            0x21, 0xa3, 0x45, 0x0f, // row 0
            0x89, 0x7e, 0x0c, 0x00, // row 1
        ];
        let mut buffer = make_buffer(
            0x1a,
            2,
            2,
            8,
            4,
            data.as_mut_ptr() as *mut c_void,
        );
        unsafe {
            assert!(buffer.InvertAlpha(2));
        }
        assert_eq!(
            data,
            vec![
                0x21, 0x53, 0x45, 0xff,
                0x89, 0x8e, 0x0c, 0xf0,
            ]
        );
    }

    #[test]
    fn invert_alpha_a1r5g5b5_toggles_alpha_and_clears_zero_alpha_color() {
        // 4x1 A1R5G5B5 (pitch 8).
        let mut data: Vec<u16> = vec![0x8001, 0x7fff, 0x0000, 0x8000];
        let mut buffer = make_buffer(
            0x19,
            4,
            1,
            8,
            8,
            data.as_mut_ptr() as *mut c_void,
        );
        unsafe {
            assert!(buffer.InvertAlpha(1));
        }
        assert_eq!(
            data,
            vec![0x0000, 0xffff, 0x8000, 0x0000]
        );
    }

    #[test]
    fn invert_alpha_a8r8g8b8_inverts_alpha_bytes_only() {
        // 4x1 A8R8G8B8 (pitch 16).
        let mut data: Vec<u8> = vec![
            0x10, 0x20, 0x30, 0x00, // alpha 0x00 -> 0xff
            0x11, 0x22, 0x33, 0xff, // alpha 0xff -> 0x00
            0x44, 0x55, 0x66, 0x7f, // alpha 0x7f -> 0x80
            0x77, 0x88, 0x99, 0x80, // alpha 0x80 -> 0x7f
        ];
        let mut buffer = make_buffer(
            0x15,
            4,
            1,
            16,
            16,
            data.as_mut_ptr() as *mut c_void,
        );
        unsafe {
            assert!(buffer.InvertAlpha(1));
        }
        assert_eq!(
            data,
            vec![
                0x10, 0x20, 0x30, 0xff,
                0x11, 0x22, 0x33, 0x00,
                0x44, 0x55, 0x66, 0x80,
                0x77, 0x88, 0x99, 0x7f,
            ]
        );
    }

    #[test]
    fn invert_alpha_rejects_unsupported_format() {
        let mut data: Vec<u8> = vec![1, 2, 3, 4];
        let mut buffer = make_buffer(
            0x18,
            1,
            1,
            4,
            4,
            data.as_mut_ptr() as *mut c_void,
        );
        unsafe {
            assert!(!buffer.InvertAlpha(1));
        }
        assert_eq!(data, vec![1, 2, 3, 4]);
    }

    #[test]
    fn invert_alpha_zero_rows_leaves_data_untouched() {
        let mut data: Vec<u16> = vec![0x8001, 0x7fff];
        let mut buffer = make_buffer(
            0x19,
            2,
            1,
            4,
            4,
            data.as_mut_ptr() as *mut c_void,
        );
        unsafe {
            assert!(buffer.InvertAlpha(0));
        }
        assert_eq!(data, vec![0x8001, 0x7fff]);
    }
}
