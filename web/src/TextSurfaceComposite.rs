// Port of TextSurfaceComposite.cpp.
//
// Target 0x00437750: blend the GDI bitmap into a locked D3D9 surface.
// The source matches the original format-dependent pixel semantics, including
// its unusual four-bit-alpha channel and saturation operations. On web the
// D3D9 surface vtable is provided later by Renderer.rs; calls are guarded
// against null vtables/slots.

use core::ffi::c_void;
use core::ptr::null_mut;

use crate::D3d9View::{
    D3d9LockedRectView, D3d9RectView, D3d9SurfaceDescriptionView, D3d9SurfaceView,
};
use crate::TextRenderer::TextRenderBufferView;

pub unsafe fn BlendTextBitmapToSurface(
    column: i32,
    buffer: *mut TextRenderBufferView,
    row: i32,
    surface: *mut D3d9SurfaceView,
    pixelWidth: i32,
    rows: i32,
) -> bool {
    if (*buffer).bitmap.is_null() {
        return false;
    }
    if surface.is_null() {
        return false;
    }

    let vtable = (*surface).vtable;
    if vtable.is_null() {
        return false;
    }

    let mut description = D3d9SurfaceDescriptionView {
        format: 0,
        resourceType: 0,
        usage: 0,
        pool: 0,
        multisampleType: 0,
        multisampleQuality: 0,
        width: 0,
        height: 0,
    };
    match (*vtable).GetDesc {
        Some(get_desc) => get_desc(surface, &mut description),
        None => return false,
    };

    let mut rectangle = D3d9RectView {
        left: 0,
        top: 0,
        right: (*buffer).width as i32,
        bottom: (*buffer).height as i32,
    };
    rectangle.left = 0;
    rectangle.top = 0;

    let mut locked = D3d9LockedRectView {
        pitch: 0,
        bits: null_mut(),
    };
    match (*vtable).LockRect {
        Some(lock_rect) => {
            if lock_rect(
                surface,
                &mut locked,
                &rectangle as *const D3d9RectView as *const c_void,
                0,
            ) != 0
            {
                return false;
            }
        }
        None => return false,
    };

    if description.format == (*buffer).format {
        let sourceRow = (*buffer).pixels as *mut u8;
        let sourcePitch = (*buffer).pitch;
        let destPitch = locked.pitch;
        let base = locked.bits as *mut u8;

        match (*buffer).format {
            0x15 => {
                // A8R8G8B8, three channels, preserve destination alpha.
                let destinationRow = base.wrapping_offset(
                    row.wrapping_mul(destPitch)
                        .wrapping_add(column.wrapping_mul(4)) as isize,
                );
                let mut dest = destinationRow;
                let mut src = sourceRow;
                let mut remainingRows = rows;
                while remainingRows > 0 {
                    let mut remainingPixels = pixelWidth;
                    while remainingPixels > 0 {
                        let opacity = *src.add(3) as u32;
                        let d0 = *dest;
                        *dest = d0.wrapping_add(
                            (((*src as u32).wrapping_sub(d0 as u32))
                                .wrapping_mul(opacity)
                                >> 8) as u8,
                        );
                        let d1 = *dest.add(1);
                        *dest.add(1) = d1.wrapping_add(
                            (((*src.add(1) as u32).wrapping_sub(d1 as u32))
                                .wrapping_mul(opacity)
                                >> 8) as u8,
                        );
                        let d2 = *dest.add(2);
                        *dest.add(2) = d2.wrapping_add(
                            (((*src.add(2) as u32).wrapping_sub(d2 as u32))
                                .wrapping_mul(opacity)
                                >> 8) as u8,
                        );
                        remainingPixels -= 1;
                        src = src.add(4);
                        dest = dest.add(4);
                    }
                    src = src.wrapping_offset((sourcePitch - pixelWidth * 4) as isize);
                    dest = dest.wrapping_offset((destPitch - pixelWidth * 4) as isize);
                    remainingRows -= 1;
                }
            }

            0x19 => {
                // A1R5G5B5: copy whole 16-bit pixel only if top bit set.
                let destinationRow = base.wrapping_offset(
                    row.wrapping_mul(destPitch)
                        .wrapping_add(column.wrapping_mul(2)) as isize,
                );
                let mut dest = destinationRow as *mut u16;
                let mut src = sourceRow as *const u16;
                let mut remainingRows = rows;
                while remainingRows > 0 {
                    let mut remainingPixels = pixelWidth;
                    while remainingPixels > 0 {
                        let pixel = *src;
                        if (pixel as i16) < 0 {
                            *dest = pixel;
                        }
                        remainingPixels -= 1;
                        src = src.add(1);
                        dest = dest.add(1);
                    }
                    src = src.wrapping_offset(((sourcePitch - pixelWidth * 2) / 2) as isize);
                    dest = dest.wrapping_offset(((destPitch - pixelWidth * 2) / 2) as isize);
                    remainingRows -= 1;
                }
            }

            0x1A => {
                // A4R4G4B4; reproduce target's byte/nibble operations.
                let destinationRow = base.wrapping_offset(
                    row.wrapping_mul(destPitch)
                        .wrapping_add(column.wrapping_mul(2)) as isize,
                );
                let mut dest = destinationRow;
                let mut src = sourceRow;
                let mut remainingRows = rows;
                while remainingRows > 0 {
                    let mut remainingPixels = pixelWidth;
                    while remainingPixels > 0 {
                        let alpha = (*src.add(1) >> 4) as u32;
                        let sourceHigh = (*src >> 4) as i32;
                        let destHigh = (*dest >> 4) as i32;
                        let high = destHigh
                            + (((sourceHigh - destHigh).wrapping_mul(alpha as i32)) >> 4);
                        // The target stores the new high nibble first; its
                        // subsequent low-nibble expression reads zero from
                        // that intermediate, not the old dest low nibble.
                        *dest = (high << 4) as u8;
                        *dest = (*dest)
                            | (((((*src & 15) as u32).wrapping_mul(alpha)) >> 4) as u8);

                        let originalHighByte = *dest.add(1) as u32;
                        let mut newAlpha = ((originalHighByte >> 2) & 0x3c) + alpha;
                        if newAlpha > 15 {
                            newAlpha = 15;
                        }
                        let priorLow = (originalHighByte & 15) as i32;
                        let replacementLow = priorLow
                            + (((((*src.add(1) & 15) as i32) - priorLow)
                                .wrapping_mul(alpha as i32))
                                >> 4);
                        *dest.add(1) = ((newAlpha << 4) | replacementLow as u32) as u8;

                        remainingPixels -= 1;
                        src = src.add(2);
                        dest = dest.add(2);
                    }
                    src = src.wrapping_offset((sourcePitch - pixelWidth * 2) as isize);
                    dest = dest.wrapping_offset((destPitch - pixelWidth * 2) as isize);
                    remainingRows -= 1;
                }
            }

            _ => {}
        }
    }

    if let Some(unlock_rect) = (*vtable).UnlockRect {
        unlock_rect(surface);
    }
    true
}
