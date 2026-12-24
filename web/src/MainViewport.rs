// Port of MainViewport.hpp + MainViewport.cpp.
//
// D3DXMatrixLookAtLH / D3DXMatrixPerspectiveFovLH are implemented inline with
// the standard DirectX left-handed formulas so the port does not depend on
// D3DX9. Device calls go through the Main.rs D3D9 vtable views.

use core::ffi::c_void;

use crate::AnmManager::{
    AnmFloat3View, AnmMatrixView, AnmRenderManagerView, AnmViewportOwnerView,
};
use crate::Main::{MainCameraRecordView, MainSupervisorView};

// Temporary bridge for AnmRenderManagerView::FlushVertexBuffer, which is
// implemented in AnmManager.cpp and not yet present in AnmManager.rs (owned by
// the ANM agent). Mirrors the private stub in Main.rs; if AnmManager.rs later
// gains the inherent method, Rust method resolution prefers it and this stub
// can be removed.
trait AnmRenderManagerFlushVertexBufferStub {
    fn FlushVertexBuffer(&mut self);
}

impl AnmRenderManagerFlushVertexBufferStub for AnmRenderManagerView {
    fn FlushVertexBuffer(&mut self) {
        todo!("AnmManager.cpp: AnmRenderManagerView::FlushVertexBuffer not ported yet")
    }
}

// Standard D3DXMatrixLookAtLH (row-major memory order, 16 floats).
fn d3dx_matrix_look_at_lh(
    output: &mut AnmMatrixView,
    eye: &AnmFloat3View,
    at: &AnmFloat3View,
    up: &AnmFloat3View,
) {
    let mut zx = at.x - eye.x;
    let mut zy = at.y - eye.y;
    let mut zz = at.z - eye.z;
    let zlen = (zx * zx + zy * zy + zz * zz).sqrt();
    if zlen != 0.0 {
        let inv = 1.0f32 / zlen;
        zx *= inv;
        zy *= inv;
        zz *= inv;
    }

    // xaxis = normalize(cross(up, zaxis))
    let mut xx = up.y * zz - up.z * zy;
    let mut xy = up.z * zx - up.x * zz;
    let mut xz = up.x * zy - up.y * zx;
    let xlen = (xx * xx + xy * xy + xz * xz).sqrt();
    if xlen != 0.0 {
        let inv = 1.0f32 / xlen;
        xx *= inv;
        xy *= inv;
        xz *= inv;
    }

    // yaxis = cross(zaxis, xaxis)
    let yx = zy * xz - zz * xy;
    let yy = zz * xx - zx * xz;
    let yz = zx * xy - zy * xx;

    output.values = [
        xx,
        yx,
        zx,
        0.0f32,
        xy,
        yy,
        zy,
        0.0f32,
        xz,
        yz,
        zz,
        0.0f32,
        -(xx * eye.x + xy * eye.y + xz * eye.z),
        -(yx * eye.x + yy * eye.y + yz * eye.z),
        -(zx * eye.x + zy * eye.y + zz * eye.z),
        1.0f32,
    ];
}

// Standard D3DXMatrixPerspectiveFovLH (row-major memory order, 16 floats).
fn d3dx_matrix_perspective_fov_lh(
    output: &mut AnmMatrixView,
    field_of_view: f32,
    aspect: f32,
    near_z: f32,
    far_z: f32,
) {
    let half = field_of_view * 0.5f32;
    let height = half.cos() / half.sin();
    let width = height / aspect;
    let mut values = [0.0f32; 16];
    values[0] = width;
    values[5] = height;
    values[10] = far_z / (far_z - near_z);
    values[11] = 1.0f32;
    values[14] = -near_z * far_z / (far_z - near_z);
    output.values = values;
}

// Target 421480/287: positive screen coordinates and downward up vector.
// Width/height convert separately before the aspect division.
pub fn MainConfigureCamera(camera: *mut AnmViewportOwnerView) {
    unsafe {
        let manager = crate::AnmManager::g_AnmRenderManagerView;
        if !manager.is_null() {
            (*manager).FlushVertexBuffer();
        }
        let width = (*camera).viewport.width as f32;
        let height = (*camera).viewport.height as f32;
        let half_width = width * 0.5f32;
        let half_height = height * 0.5f32;
        // The C++ stores aspect through a volatile float to keep the divide
        // order; plain f32 division has the same value here.
        let aspect = width / height;
        let eye = AnmFloat3View::from_xyz(
            half_width,
            half_height,
            half_height / (3.1415927f32 / 20.0f32).tan(),
        );
        let at = AnmFloat3View::from_xyz(half_width, half_height, 0.0f32);
        let up = AnmFloat3View::from_xyz(0.0f32, -1.0f32, 0.0f32);
        d3dx_matrix_look_at_lh(&mut (*camera).viewMatrix, &eye, &at, &up);
        d3dx_matrix_perspective_fov_lh(
            &mut (*camera).projectionMatrix,
            3.1415927f32 / 10.0f32,
            aspect,
            1.0f32,
            10000.0f32,
        );

        let supervisor = core::ptr::addr_of_mut!(crate::Main::g_MainSupervisorView);
        let device = (*supervisor).d3dDevice;
        if !device.is_null() {
            let vtable = (*device).vtable;
            if !vtable.is_null() {
                if let Some(set_transform) = (*vtable).SetTransform {
                    set_transform(
                        device,
                        2,
                        core::ptr::addr_of_mut!((*camera).viewMatrix) as *const c_void,
                    );
                    set_transform(
                        device,
                        3,
                        core::ptr::addr_of_mut!((*camera).projectionMatrix) as *const c_void,
                    );
                }
            }
        }

        if !manager.is_null() {
            let record = camera as *const MainCameraRecordView;
            (*manager).screenShakeX = (*record).screenShakeX;
            (*manager).screenShakeY = (*record).screenShakeY;
        }
    }
}

// Target 405300/60. No index check is added; target callers use 0/1.
pub fn MainConfigureGameplayViewport(supervisor: *mut MainSupervisorView, index: i32) {
    unsafe {
        let camera =
            core::ptr::addr_of_mut!((*supervisor).cameraRecords[index as usize].prefix);
        (*supervisor).activeViewport = camera;
        MainConfigureCamera(camera);
        let device = (*supervisor).d3dDevice;
        if !device.is_null() {
            let vtable = (*device).vtable;
            if !vtable.is_null() {
                if let Some(set_viewport) = (*vtable).SetViewport {
                    let active = (*supervisor).activeViewport;
                    set_viewport(device, core::ptr::addr_of!((*active).viewport));
                }
            }
        }
        (*supervisor).viewportConfigured = index;
    }
}

// Target 420CD0/53. The full cache word is tested and cleared. Main's
// per-frame invalidation at 4394C2 also writes a complete DWORD.
pub fn StageDisableSupervisorFog(supervisor: *mut MainSupervisorView) -> i32 {
    unsafe {
        if (*supervisor).cachedFogEnabled != 0 {
            let manager = crate::AnmManager::g_AnmRenderManagerView;
            if !manager.is_null() {
                (*manager).FlushVertexBuffer();
            }
            (*supervisor).cachedFogEnabled = 0;
            let device = (*supervisor).d3dDevice;
            if !device.is_null() {
                let vtable = (*device).vtable;
                if !vtable.is_null() {
                    if let Some(set_render_state) = (*vtable).SetRenderState {
                        return set_render_state(device, 28, 0);
                    }
                }
            }
            return 0;
        }
        0
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Platform::g_PlatformTestLock;

    fn lock() -> std::sync::MutexGuard<'static, ()> {
        g_PlatformTestLock
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    #[test]
    fn stage_disable_fog_cache_clear_returns_zero() {
        let mut supervisor = MainSupervisorView::zeroed();
        supervisor.cachedFogEnabled = 0;
        assert_eq!(StageDisableSupervisorFog(&mut supervisor), 0);
        assert_eq!(supervisor.cachedFogEnabled, 0);
    }

    #[test]
    fn stage_disable_fog_clears_cache_with_null_device() {
        let _guard = lock();
        unsafe {
            let prev_manager = crate::AnmManager::g_AnmRenderManagerView;
            crate::AnmManager::g_AnmRenderManagerView = core::ptr::null_mut();

            let mut supervisor = MainSupervisorView::zeroed();
            supervisor.cachedFogEnabled = 1;
            assert_eq!(StageDisableSupervisorFog(&mut supervisor), 0);
            assert_eq!(supervisor.cachedFogEnabled, 0);

            crate::AnmManager::g_AnmRenderManagerView = prev_manager;
        }
    }

    #[test]
    fn configure_gameplay_viewport_sets_camera_and_matrices() {
        let _guard = lock();
        unsafe {
            let prev_manager = crate::AnmManager::g_AnmRenderManagerView;
            crate::AnmManager::g_AnmRenderManagerView = core::ptr::null_mut();

            let mut supervisor = MainSupervisorView::zeroed();
            supervisor.cameraRecords[1].prefix.viewport.width = 640;
            supervisor.cameraRecords[1].prefix.viewport.height = 480;
            MainConfigureGameplayViewport(&mut supervisor, 1);

            let expected_camera =
                core::ptr::addr_of_mut!(supervisor.cameraRecords[1].prefix);
            assert_eq!(supervisor.activeViewport, expected_camera);
            assert_eq!(supervisor.viewportConfigured, 1);

            let pi = 3.1415927f32;
            let width = 640.0f32;
            let height = 480.0f32;
            let half_width = width * 0.5f32;
            let half_height = height * 0.5f32;
            let aspect = width / height;
            let h = (pi / 20.0f32).cos() / (pi / 20.0f32).sin();
            let w = h / aspect;

            let proj = supervisor.cameraRecords[1].prefix.projectionMatrix.values;
            assert!((proj[0] - w).abs() < 1e-4);
            assert!((proj[5] - h).abs() < 1e-4);
            assert!((proj[10] - 10000.0f32 / 9999.0f32).abs() < 1e-5);
            assert_eq!(proj[11], 1.0f32);
            assert!((proj[14] - (-10000.0f32 / 9999.0f32)).abs() < 1e-5);
            assert_eq!(proj[15], 0.0f32);

            let view = supervisor.cameraRecords[1].prefix.viewMatrix.values;
            assert!((view[0] - 1.0f32).abs() < 1e-5);
            assert!((view[5] - (-1.0f32)).abs() < 1e-5);
            assert!((view[10] - (-1.0f32)).abs() < 1e-5);
            assert!((view[12] - (-half_width)).abs() < 1e-4);
            assert!((view[13] - half_height).abs() < 1e-4);
            let eye_z = half_height / (pi / 20.0f32).tan();
            assert!((view[14] - eye_z).abs() < 1e-3);
            assert_eq!(view[15], 1.0f32);

            crate::AnmManager::g_AnmRenderManagerView = prev_manager;
        }
    }
}
