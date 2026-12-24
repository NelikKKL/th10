// Port of AnmRectangle.hpp + AnmRectangle.cpp.
//
// AnmFloatRectView (16-byte screen rectangle) and the two untextured
// rectangle renderers (DrawColoredRectangle / AnmFloatRectView::DrawGradient).
// D3D9 calls go through the D3d9View vtable and are guarded for a null device.

use crate::AnmManager::{
    g_AnmRenderManagerView, g_Direct3DDevice, AnmUntexturedVertexView,
};
use crate::D3d9View::{
    D3D9_VIEW_BLEND_INVSRCALPHA, D3D9_VIEW_FVF_DIFFUSE, D3D9_VIEW_FVF_XYZRHW,
    D3D9_VIEW_PT_TRIANGLESTRIP, D3D9_VIEW_RS_DESTBLEND, D3D9_VIEW_TA_DIFFUSE,
    D3D9_VIEW_TA_TEXTURE, D3D9_VIEW_TOP_MODULATE, D3D9_VIEW_TOP_SELECTARG1,
    D3D9_VIEW_TSS_ALPHAARG1, D3D9_VIEW_TSS_ALPHAOP, D3D9_VIEW_TSS_COLORARG1,
    D3D9_VIEW_TSS_COLOROP,
};

// Four floating screen bounds consumed by the untextured rectangle renderer.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct AnmFloatRectView {
    pub left: f32,
    pub top: f32,
    pub right: f32,
    pub bottom: f32,
}

impl AnmFloatRectView {
    pub const fn new() -> Self {
        Self {
            left: 0.0,
            top: 0.0,
            right: 0.0,
            bottom: 0.0,
        }
    }

    // Target 0x0043BFA0: DrawGradient (four independently supplied per-corner
    // colors). Shares the pipeline/state sequence with DrawColoredRectangle.
    pub fn DrawGradient(&mut self, color0: u32, color1: u32, color2: u32, color3: u32) {
        unsafe {
            let manager = g_AnmRenderManagerView;
            if !manager.is_null() {
                (*manager).FlushVertexBuffer();
            }

            let mut vertices = [AnmUntexturedVertexView::ZERO; 4];
            vertices[0].x = self.left;
            vertices[0].y = self.top;
            vertices[0].z = 0.0f32;
            vertices[1].x = self.right;
            vertices[1].y = self.top;
            vertices[1].z = 0.0f32;
            vertices[2].x = self.left;
            vertices[2].y = self.bottom;
            vertices[2].z = 0.0f32;
            vertices[3].x = self.right;
            vertices[3].y = self.bottom;
            vertices[3].z = 0.0f32;
            for i in 0..4 {
                vertices[i].set_w(1.0f32);
            }
            vertices[0].set_color(color0);
            vertices[1].set_color(color1);
            vertices[2].set_color(color2);
            vertices[3].set_color(color3);

            let device = g_Direct3DDevice;
            if !device.is_null() {
                (*device).SetTextureStageState(
                    0,
                    D3D9_VIEW_TSS_ALPHAOP,
                    D3D9_VIEW_TOP_SELECTARG1,
                );
                (*device).SetTextureStageState(
                    0,
                    D3D9_VIEW_TSS_COLOROP,
                    D3D9_VIEW_TOP_SELECTARG1,
                );
                (*device).SetTextureStageState(
                    0,
                    D3D9_VIEW_TSS_ALPHAARG1,
                    D3D9_VIEW_TA_DIFFUSE,
                );
                (*device).SetTextureStageState(
                    0,
                    D3D9_VIEW_TSS_COLORARG1,
                    D3D9_VIEW_TA_DIFFUSE,
                );
                (*device).SetRenderState(
                    D3D9_VIEW_RS_DESTBLEND,
                    D3D9_VIEW_BLEND_INVSRCALPHA,
                );
                (*device).SetFVF(D3D9_VIEW_FVF_XYZRHW | D3D9_VIEW_FVF_DIFFUSE);
                (*device).DrawPrimitiveUP(
                    D3D9_VIEW_PT_TRIANGLESTRIP,
                    2,
                    vertices.as_ptr() as *const core::ffi::c_void,
                    core::mem::size_of::<AnmUntexturedVertexView>() as u32,
                );
            }

            if !manager.is_null() {
                (*manager).currentVertexShader = 0xff;
                (*manager).currentSprite = core::ptr::null_mut();
                (*manager).currentTexture = core::ptr::null_mut();
                (*manager).currentColorOperation = 0xff;
                (*manager).currentBlendMode = 3;
                (*manager).currentZWrite = 0xff;
            }

            if !device.is_null() {
                (*device).SetTextureStageState(
                    0,
                    D3D9_VIEW_TSS_ALPHAOP,
                    D3D9_VIEW_TOP_MODULATE,
                );
                (*device).SetTextureStageState(
                    0,
                    D3D9_VIEW_TSS_COLOROP,
                    D3D9_VIEW_TOP_MODULATE,
                );
                (*device).SetTextureStageState(
                    0,
                    D3D9_VIEW_TSS_ALPHAARG1,
                    D3D9_VIEW_TA_TEXTURE,
                );
                (*device).SetTextureStageState(
                    0,
                    D3D9_VIEW_TSS_COLORARG1,
                    D3D9_VIEW_TA_TEXTURE,
                );
            }
        }
    }
}

// Target 0x0043BDA0: DrawColoredRectangle.
pub unsafe fn DrawColoredRectangle(rectangle: *mut AnmFloatRectView, color: u32) {
    if rectangle.is_null() {
        return;
    }

    let manager = g_AnmRenderManagerView;
    if !manager.is_null() {
        (*manager).FlushVertexBuffer();
    }

    let mut vertices = [AnmUntexturedVertexView::ZERO; 4];
    vertices[0].x = (*rectangle).left;
    vertices[0].y = (*rectangle).top;
    vertices[0].z = 0.0f32;
    vertices[1].x = (*rectangle).right;
    vertices[1].y = (*rectangle).top;
    vertices[1].z = 0.0f32;
    vertices[2].x = (*rectangle).left;
    vertices[2].y = (*rectangle).bottom;
    vertices[2].z = 0.0f32;
    vertices[3].x = (*rectangle).right;
    vertices[3].y = (*rectangle).bottom;
    vertices[3].z = 0.0f32;
    for i in 0..4 {
        vertices[i].set_w(1.0f32);
        vertices[i].set_color(color);
    }

    let device = g_Direct3DDevice;
    if !device.is_null() {
        (*device).SetTextureStageState(0, D3D9_VIEW_TSS_ALPHAOP, D3D9_VIEW_TOP_SELECTARG1);
        (*device).SetTextureStageState(0, D3D9_VIEW_TSS_COLOROP, D3D9_VIEW_TOP_SELECTARG1);
        (*device).SetTextureStageState(0, D3D9_VIEW_TSS_ALPHAARG1, D3D9_VIEW_TA_DIFFUSE);
        (*device).SetTextureStageState(0, D3D9_VIEW_TSS_COLORARG1, D3D9_VIEW_TA_DIFFUSE);
        (*device).SetRenderState(D3D9_VIEW_RS_DESTBLEND, D3D9_VIEW_BLEND_INVSRCALPHA);
        (*device).SetFVF(D3D9_VIEW_FVF_XYZRHW | D3D9_VIEW_FVF_DIFFUSE);
        (*device).DrawPrimitiveUP(
            D3D9_VIEW_PT_TRIANGLESTRIP,
            2,
            vertices.as_ptr() as *const core::ffi::c_void,
            core::mem::size_of::<AnmUntexturedVertexView>() as u32,
        );
    }

    if !manager.is_null() {
        (*manager).currentVertexShader = 0xff;
        (*manager).currentSprite = core::ptr::null_mut();
        (*manager).currentTexture = core::ptr::null_mut();
        (*manager).currentColorOperation = 0xff;
        (*manager).currentBlendMode = 3;
        (*manager).currentZWrite = 0xff;
    }

    if !device.is_null() {
        (*device).SetTextureStageState(0, D3D9_VIEW_TSS_ALPHAOP, D3D9_VIEW_TOP_MODULATE);
        (*device).SetTextureStageState(0, D3D9_VIEW_TSS_COLOROP, D3D9_VIEW_TOP_MODULATE);
        (*device).SetTextureStageState(0, D3D9_VIEW_TSS_ALPHAARG1, D3D9_VIEW_TA_TEXTURE);
        (*device).SetTextureStageState(0, D3D9_VIEW_TSS_COLORARG1, D3D9_VIEW_TA_TEXTURE);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn float_rect_layout() {
        assert_eq!(core::mem::size_of::<AnmFloatRectView>(), 0x10);
        assert_eq!(core::mem::offset_of!(AnmFloatRectView, left), 0);
        assert_eq!(core::mem::offset_of!(AnmFloatRectView, top), 4);
        assert_eq!(core::mem::offset_of!(AnmFloatRectView, right), 8);
        assert_eq!(core::mem::offset_of!(AnmFloatRectView, bottom), 12);
        let rect = AnmFloatRectView::new();
        assert_eq!(rect.left, 0.0);
        assert_eq!(rect.bottom, 0.0);
    }

    #[test]
    fn draw_colored_rectangle_updates_manager_caches_without_device() {
        let _guard = crate::Platform::g_PlatformTestLock
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        unsafe {
            let prev_manager = g_AnmRenderManagerView;
            let prev_device = g_Direct3DDevice;
            g_Direct3DDevice = core::ptr::null_mut();
            // AnmRenderManagerView is ~7.3 MB; keep the test copy on the heap.
            let layout = std::alloc::Layout::new::<crate::AnmManager::AnmRenderManagerView>();
            let manager_ptr =
                std::alloc::alloc_zeroed(layout) as *mut crate::AnmManager::AnmRenderManagerView;
            assert!(!manager_ptr.is_null());
            (*manager_ptr).currentVertexShader = 1;
            (*manager_ptr).currentSprite = 0x10 as *mut crate::AnmManager::AnmSpriteView;
            (*manager_ptr).currentTexture = 0x20 as *mut core::ffi::c_void;
            (*manager_ptr).currentBlendMode = 0;
            g_AnmRenderManagerView = manager_ptr;

            let mut rect = AnmFloatRectView::new();
            DrawColoredRectangle(&mut rect, 0x1122_3344);
            assert_eq!((*manager_ptr).currentVertexShader, 0xff);
            assert!((*manager_ptr).currentSprite.is_null());
            assert!((*manager_ptr).currentTexture.is_null());
            assert_eq!((*manager_ptr).currentColorOperation, 0xff);
            assert_eq!((*manager_ptr).currentBlendMode, 3);
            assert_eq!((*manager_ptr).currentZWrite, 0xff);

            g_AnmRenderManagerView = prev_manager;
            g_Direct3DDevice = prev_device;
            std::alloc::dealloc(manager_ptr as *mut u8, layout);
        }
    }
}
