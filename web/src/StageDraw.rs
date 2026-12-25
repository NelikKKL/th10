// Port of StageDraw.cpp.
//
// D3D9 device calls (SetTransform / SetViewport / Clear / SetRenderState) are
// routed through local placeholder shims until Renderer.rs exists; the ANM
// view structures, math and stage draw logic keep their original names and
// call order. D3DX matrix/vector helpers are implemented inline with the
// standard DirectX left-handed formulas (same approach as MainViewport.rs) so
// the module does not depend on D3DX9 or Direct3D types.

use core::ffi::c_void;
use core::ptr::null;

use crate::AnmManager::{
    g_AnmRenderManagerView, g_AnmViewportOwner, AnmColorView, AnmFloat3View, AnmMatrixView,
    AnmRenderManagerView, AnmViewportOwnerView, AnmViewportView,
};
use crate::D3d9View::D3d9ClearRectView;
use crate::Main::g_MainSupervisorView;
use crate::MainViewport::{MainConfigureGameplayViewport, StageDisableSupervisorFog};
use crate::StageCameraDefaults::g_StagePublishedCamera;
use crate::StageScript::{
    StageCameraStateView, StageObjectPrimitiveView, StageObjectView, StageQuadPrimitiveView,
    StageScriptView,
};
use crate::TransitionEffect::StageCreateTransitionEffect;

// ---------------------------------------------------------------------------
// Renderer.rs shims (placeholder for the D3D9 device calls in StageDraw.cpp).
// ---------------------------------------------------------------------------

// StageDraw.cpp: g_Direct3DDevice->vtable->SetTransform(device, state, matrix)
unsafe fn StageRendererSetTransform(state: u32, matrix: *const AnmMatrixView) {
    let device = crate::AnmManager::g_Direct3DDevice;
    if !device.is_null() {
        (*device).SetTransform(state, matrix as *const c_void);
    }
}

// StageDraw.cpp: g_Direct3DDevice->vtable->SetViewport(device, viewport)
unsafe fn StageRendererSetViewport(viewport: *const AnmViewportView) {
    let device = crate::AnmManager::g_Direct3DDevice;
    if !device.is_null() {
        (*device).SetViewport(viewport as *const c_void);
    }
}

// StageDraw.cpp: g_Direct3DDevice->vtable->SetRenderState(device, state, value)
unsafe fn StageRendererSetRenderState(state: u32, value: u32) {
    let device = crate::AnmManager::g_Direct3DDevice;
    if !device.is_null() {
        (*device).SetRenderState(state, value);
    }
}

// StageDraw.cpp: g_MainSupervisorView.d3dDevice->vtable->Clear(...)
unsafe fn StageRendererClear(
    count: u32,
    rectangles: *const D3d9ClearRectView,
    flags: u32,
    color: u32,
    z: f32,
    stencil: u32,
) {
    let device = g_MainSupervisorView.d3dDevice as *mut crate::D3d9View::D3d9DeviceView;
    if !device.is_null() && !(*device).vtable.is_null() {
        if let Some(clear) = (*(*device).vtable).Clear {
            clear(device, count, rectangles, flags, color, z, stencil);
        }
    }
}

// ---------------------------------------------------------------------------
// D3DX9 math helpers (standard D3DX contracts, no host projection substitute).
// ---------------------------------------------------------------------------

// Standard D3DXMatrixLookAtLH (row-major memory order, 16 floats).
pub unsafe fn D3DXMatrixLookAtLH(
    output: *mut AnmMatrixView,
    eye: *const AnmFloat3View,
    at: *const AnmFloat3View,
    up: *const AnmFloat3View,
) -> *mut AnmMatrixView {
    let eyeV = *eye;
    let atV = *at;
    let upV = *up;

    let mut zx = atV.x - eyeV.x;
    let mut zy = atV.y - eyeV.y;
    let mut zz = atV.z - eyeV.z;
    let zlen = (zx * zx + zy * zy + zz * zz).sqrt();
    if zlen != 0.0f32 {
        let inv = 1.0f32 / zlen;
        zx *= inv;
        zy *= inv;
        zz *= inv;
    }

    // xaxis = normalize(cross(up, zaxis))
    let mut xx = upV.y * zz - upV.z * zy;
    let mut xy = upV.z * zx - upV.x * zz;
    let mut xz = upV.x * zy - upV.y * zx;
    let xlen = (xx * xx + xy * xy + xz * xz).sqrt();
    if xlen != 0.0f32 {
        let inv = 1.0f32 / xlen;
        xx *= inv;
        xy *= inv;
        xz *= inv;
    }

    // yaxis = cross(zaxis, xaxis)
    let yx = zy * xz - zz * xy;
    let yy = zz * xx - zx * xz;
    let yz = zx * xy - zy * xx;

    (*output).values = [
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
        -(xx * eyeV.x + xy * eyeV.y + xz * eyeV.z),
        -(yx * eyeV.x + yy * eyeV.y + yz * eyeV.z),
        -(zx * eyeV.x + zy * eyeV.y + zz * eyeV.z),
        1.0f32,
    ];
    output
}

// Standard D3DXMatrixPerspectiveFovLH (row-major memory order, 16 floats).
pub unsafe fn D3DXMatrixPerspectiveFovLH(
    output: *mut AnmMatrixView,
    fieldOfView: f32,
    aspect: f32,
    nearZ: f32,
    farZ: f32,
) -> *mut AnmMatrixView {
    let half = fieldOfView * 0.5f32;
    let height = half.cos() / half.sin();
    let width = height / aspect;
    let mut values = [0.0f32; 16];
    values[0] = width;
    values[5] = height;
    values[10] = farZ / (farZ - nearZ);
    values[11] = 1.0f32;
    values[14] = -nearZ * farZ / (farZ - nearZ);
    (*output).values = values;
    output
}

pub unsafe fn D3DXMatrixTranslation(
    output: *mut AnmMatrixView,
    x: f32,
    y: f32,
    z: f32,
) -> *mut AnmMatrixView {
    (*output).SetIdentity();
    (*output).values[12] = x;
    (*output).values[13] = y;
    (*output).values[14] = z;
    output
}

pub unsafe fn D3DXVec3Normalize(
    output: *mut AnmFloat3View,
    input: *const AnmFloat3View,
) -> *mut AnmFloat3View {
    let value = *input;
    let length = (value.x * value.x + value.y * value.y + value.z * value.z).sqrt();
    let factor = if length != 0.0f32 { 1.0f32 / length } else { 0.0f32 };
    *output = AnmFloat3View::from_xyz(
        value.x * factor,
        value.y * factor,
        value.z * factor,
    );
    output
}

// Row-major D3DXMATRIX multiply: out = a * b.
fn d3dx_matrix_multiply(a: &AnmMatrixView, b: &AnmMatrixView) -> AnmMatrixView {
    let mut out = AnmMatrixView::new();
    let mut row = 0usize;
    while row < 4 {
        let mut col = 0usize;
        while col < 4 {
            out.values[row * 4 + col] = a.values[row * 4 + 0] * b.values[0 * 4 + col]
                + a.values[row * 4 + 1] * b.values[1 * 4 + col]
                + a.values[row * 4 + 2] * b.values[2 * 4 + col]
                + a.values[row * 4 + 3] * b.values[3 * 4 + col];
            col += 1;
        }
        row += 1;
    }
    out
}

// Official D3DX9 D3DXVec3ProjectArray contract (world * view * projection then
// viewport mapping).
pub unsafe fn D3DXVec3ProjectArray(
    output: *mut AnmFloat3View,
    outputStride: u32,
    input: *const AnmFloat3View,
    inputStride: u32,
    viewport: *const AnmViewportView,
    projection: *const AnmMatrixView,
    view: *const AnmMatrixView,
    world: *const AnmMatrixView,
    count: u32,
) -> *mut AnmFloat3View {
    let worldView = d3dx_matrix_multiply(&*world, &*view);
    let combined = d3dx_matrix_multiply(&worldView, &*projection);
    let vp = *viewport;
    let inBase = input as *const u8;
    let outBase = output as *mut u8;

    let mut i: u32 = 0;
    while i < count {
        let inOffset = (i as usize).wrapping_mul(inputStride as usize);
        let p = *(inBase.add(inOffset) as *const AnmFloat3View);
        let px = p.x * combined.values[0]
            + p.y * combined.values[4]
            + p.z * combined.values[8]
            + combined.values[12];
        let py = p.x * combined.values[1]
            + p.y * combined.values[5]
            + p.z * combined.values[9]
            + combined.values[13];
        let pz = p.x * combined.values[2]
            + p.y * combined.values[6]
            + p.z * combined.values[10]
            + combined.values[14];
        let pw = p.x * combined.values[3]
            + p.y * combined.values[7]
            + p.z * combined.values[11]
            + combined.values[15];
        let invW = 1.0f32 / pw;
        let nx = px * invW;
        let ny = py * invW;
        let nz = pz * invW;
        let outX = (1.0f32 + nx) * (vp.width as f32) * 0.5f32 + vp.x as f32;
        let outY = (1.0f32 - ny) * (vp.height as f32) * 0.5f32 + vp.y as f32;
        let outZ = nz * (vp.maxZ - vp.minZ) + vp.minZ;
        let outOffset = (i as usize).wrapping_mul(outputStride as usize);
        *(outBase.add(outOffset) as *mut AnmFloat3View) =
            AnmFloat3View::from_xyz(outX, outY, outZ);
        i += 1;
    }
    output
}

// Alias-safe inline cross product following the D3DX vector contract.
pub unsafe fn StageCrossProduct(
    output: *mut AnmFloat3View,
    first: *const AnmFloat3View,
    second: *const AnmFloat3View,
) -> *mut AnmFloat3View {
    let a = *first;
    let b = *second;
    let value = AnmFloat3View::from_xyz(
        a.y * b.z - a.z * b.y,
        a.z * b.x - a.x * b.z,
        a.x * b.y - a.y * b.x,
    );
    *output = value;
    output
}

// ---------------------------------------------------------------------------
// Camera configuration (target 0x4215A0-0x4216E9)
// ---------------------------------------------------------------------------

impl StageCameraStateView {
    pub unsafe fn ConfigureCamera(&mut self) {
        let this = self as *mut StageCameraStateView;
        let manager = g_AnmRenderManagerView;
        if !manager.is_null() {
            (*manager).FlushVertexBuffer();
        }
        let at = AnmFloat3View::from_xyz(
            (*this).direction.x + (*this).position.x,
            (*this).direction.y + (*this).position.y,
            (*this).direction.z + (*this).position.z,
        );
        let eye = AnmFloat3View::from_xyz(
            (*this).rockingOffset.x + (*this).position.x,
            (*this).rockingOffset.y + (*this).position.y,
            (*this).rockingOffset.z + (*this).position.z,
        );
        D3DXMatrixLookAtLH(
            core::ptr::addr_of_mut!((*this).viewMatrix),
            &eye as *const AnmFloat3View,
            &at as *const AnmFloat3View,
            core::ptr::addr_of!((*this).up),
        );
        D3DXMatrixPerspectiveFovLH(
            core::ptr::addr_of_mut!((*this).projectionMatrix),
            (*this).value048,
            (*this).viewport.width as f32 / (*this).viewport.height as f32,
            30.0f32,
            1800.0f32,
        );
        StageRendererSetTransform(2, core::ptr::addr_of!((*this).viewMatrix));
        StageRendererSetTransform(3, core::ptr::addr_of!((*this).projectionMatrix));
        StageCrossProduct(
            core::ptr::addr_of_mut!((*this).cameraRight),
            core::ptr::addr_of!((*this).direction),
            core::ptr::addr_of!((*this).up),
        );
        D3DXVec3Normalize(
            core::ptr::addr_of_mut!((*this).cameraRight),
            core::ptr::addr_of!((*this).cameraRight),
        );
        // Reload the renderer after external calls, as the target does.
        let manager = g_AnmRenderManagerView;
        if !manager.is_null() {
            (*manager).screenShakeX = (*this).value0E8;
            (*manager).screenShakeY = (*this).value0EC;
        }
    }

    pub unsafe fn InstallViewport(&mut self) {
        let this = self as *mut StageCameraStateView;
        g_AnmViewportOwner = this as *mut AnmViewportOwnerView;
        (*this).ConfigureCamera();
        StageRendererSetViewport(core::ptr::addr_of!((*g_AnmViewportOwner).viewport));
        let supervisor = core::ptr::addr_of_mut!(g_MainSupervisorView);
        (*supervisor).viewportConfigured = 0;
    }
}

// ---------------------------------------------------------------------------
// Bounds culling (target 0x403090-0x40384F)
// ---------------------------------------------------------------------------

impl StageObjectView {
    pub unsafe fn BoundsCulled(
        &self,
        position: *const AnmFloat3View,
        camera: *const StageCameraStateView,
        distanceSquared: f32,
    ) -> i32 {
        let this = self as *const StageObjectView;
        let positionRef = *position;

        // Use the first corner as the translated center/delta for the distance
        // test, then replace every corner before projection.
        let mut delta = (*this).position + positionRef;
        let eye = AnmFloat3View::from_xyz(
            (*camera).position.x + (*camera).rockingOffset.x,
            (*camera).position.y + (*camera).rockingOffset.y,
            (*camera).position.z + (*camera).rockingOffset.z,
        );
        delta = delta - eye;
        // Original XYZ dot accumulation order: Z,Y,X is preserved through the
        // left-to-right expression below.
        if delta.x * delta.x + delta.y * delta.y + delta.z * delta.z > distanceSquared {
            return 1;
        }

        let half = (*this).extent * 0.5f32;
        let p = (*this).position;
        let mut corners = [AnmFloat3View::new(); 8];
        corners[0] = AnmFloat3View::from_xyz(half.x + p.x, half.y + p.y, half.z + p.z);
        corners[1] = AnmFloat3View::from_xyz(half.x + p.x, half.y + p.y, p.z - half.z);
        corners[2] = AnmFloat3View::from_xyz(half.x + p.x, p.y - half.y, half.z + p.z);
        corners[3] = AnmFloat3View::from_xyz(half.x + p.x, p.y - half.y, p.z - half.z);
        corners[4] = AnmFloat3View::from_xyz(p.x - half.x, half.y + p.y, half.z + p.z);
        corners[5] = AnmFloat3View::from_xyz(p.x - half.x, half.y + p.y, p.z - half.z);
        corners[6] = AnmFloat3View::from_xyz(p.x - half.x, p.y - half.y, half.z + p.z);
        corners[7] = AnmFloat3View::from_xyz(p.x - half.x, p.y - half.y, p.z - half.z);

        let mut world = AnmMatrixView::new();
        world.SetIdentity();
        D3DXMatrixTranslation(
            &mut world as *mut AnmMatrixView,
            positionRef.x,
            positionRef.y,
            positionRef.z,
        );
        let mut projected = [AnmFloat3View::new(); 8];
        D3DXVec3ProjectArray(
            projected.as_mut_ptr(),
            core::mem::size_of::<AnmFloat3View>() as u32,
            corners.as_ptr(),
            core::mem::size_of::<AnmFloat3View>() as u32,
            core::ptr::addr_of!((*camera).viewport),
            core::ptr::addr_of!((*camera).projectionMatrix),
            core::ptr::addr_of!((*camera).viewMatrix),
            &world as *const AnmMatrixView,
            8,
        );

        let mut minimumX = 424.0f32;
        let mut maximumX = 24.0f32;
        let mut minimumY = 472.0f32;
        let mut maximumY = 8.0f32;
        for i in 0..8 {
            let value = projected[i];
            if value.z >= 0.0f32 && value.z <= 1.0f32 {
                if value.x < minimumX {
                    minimumX = value.x;
                } else if value.x > maximumX {
                    maximumX = value.x;
                }
                if value.y < minimumY {
                    minimumY = value.y;
                } else if value.y > maximumY {
                    maximumY = value.y;
                }
            }
        }
        if maximumX >= 32.0f32
            && minimumX <= 416.0f32
            && maximumY >= 16.0f32
            && minimumY <= 464.0f32
        {
            0
        } else {
            1
        }
    }
}

// ---------------------------------------------------------------------------
// Instance draw (target 0x403A30-0x403C7F)
// ---------------------------------------------------------------------------

pub unsafe fn StageDrawInstances(stage: *mut StageScriptView, layer: i32) -> i32 {
    let mut instance = (*stage).instances;
    let published = core::ptr::addr_of_mut!(g_StagePublishedCamera);
    (*published).InstallViewport();
    (*g_AnmRenderManagerView).currentCameraMode = 1;

    loop {
        if (*instance).objectIndex < 0 {
            break;
        }
        let object = *(*stage)
            .objects
            .wrapping_offset((*instance).objectIndex as isize);
        if ((*object).layer as i8 as i32) != layer {
            instance = instance.add(1);
            continue;
        }
        let position = (*instance).position;
        if (*object).BoundsCulled(
            &position as *const AnmFloat3View,
            core::ptr::addr_of!(g_StagePublishedCamera),
            (*stage).cullDistanceSquared,
        ) != 0
        {
            (*stage).culledObjectCount += 1;
            instance = instance.add(1);
            continue;
        }
        (*object).flags |= 2u8;

        let mut primitive = core::ptr::addr_of_mut!((*object).firstPrimitive);
        while (*primitive).r#type >= 0 {
            let vm = (*stage)
                .objectVms
                .wrapping_offset((*primitive).vmIndex as isize);
            if (*primitive).r#type == 0 {
                let quad = primitive as *const StageQuadPrimitiveView;
                if ((*vm).flags35C & 0x03c0_0000u32) >= 0x0100_0000u32 {
                    (*vm).positionOffset.x = (*quad).position.x + (*instance).position.x;
                    (*vm).positionOffset.y = (*quad).position.y + (*instance).position.y;
                    (*vm).positionOffset.z = (*quad).position.z + (*instance).position.z;
                    if (*quad).width != 0.0f32 {
                        (*vm).scaleX = (*quad).width / (*(*vm).loadedSprite).width;
                        (*vm).flags35C |= 8u32;
                    }
                    if (*quad).height != 0.0f32 {
                        (*vm).scaleY = (*quad).height / (*(*vm).loadedSprite).height;
                        (*vm).flags35C |= 8u32;
                    }
                }
                let supervisor = core::ptr::addr_of_mut!(g_MainSupervisorView);
                if ((*vm).flags35C & 0x03c0_0000u32) == 0x0200_0000u32 {
                    (*supervisor).SetFogEnabled(1);
                } else {
                    (*supervisor).SetFogEnabled(0);
                }
                let _ = (*g_AnmRenderManagerView).Draw(vm);
                (*stage).drawCount += 1;
            }
            primitive = (primitive as *mut u8)
                .wrapping_offset((*primitive).byteSize as isize)
                as *mut StageObjectPrimitiveView;
        }
        (*stage).visibleObjectCount += 1;
        instance = instance.add(1);
    }
    0
}

// ---------------------------------------------------------------------------
// Render state helpers (target 0x43C8B0 / 0x420CD0)
// ---------------------------------------------------------------------------

// Target 0x43C8B0 takes EBX priority and five stack arguments, RET20.
// Main owns the full-word fog cache at +750 and the device pointer at +8.
unsafe fn StageSetRenderState(state: u32, value: u32) {
    let manager = g_AnmRenderManagerView;
    if !manager.is_null() {
        (*manager).FlushVertexBuffer();
    }
    StageRendererSetRenderState(state, value);
}

unsafe fn StageSetFogState(value: i32) {
    let supervisor = core::ptr::addr_of_mut!(g_MainSupervisorView);
    (*supervisor).SetFogEnabled(value as u32);
}

// Render-state arguments carry the member's raw DWORD, including NaN payloads.
// The target captures that word before Flush; it performs no float operation.
fn StageFloatBits(value: f32) -> u32 {
    value.to_bits()
}

unsafe fn StageRestoreMixColor(stage: *mut StageScriptView) {
    let manager = g_AnmRenderManagerView;
    if manager.is_null() {
        return;
    }
    (*manager).useMixColor = 0;
    (*manager).mixColor = AnmColorView::from_value(0x8080_8080u32);
    if (*stage).auxiliaryActive != 0 {
        (*manager).useMixColor = 1;
        (*manager).mixColor = AnmColorView::from_value(0xff40_4040u32);
    }
}

// ---------------------------------------------------------------------------
// Early draw pass (target 0x402850 / 0x421099)
// ---------------------------------------------------------------------------

pub unsafe fn StageDrawEarly(stage: *mut StageScriptView) -> i32 {
    if ((*stage).flags & 8) != 0 {
        return 1;
    }
    if ((*stage).flags & 4) == 0 || (*stage).transitionTimer.current < 60 {
        (*g_AnmRenderManagerView).FlushVertexBuffer();
        (*stage).camera.value0E8 = g_StagePublishedCamera.value0E8;
        (*stage).camera.value0EC = g_StagePublishedCamera.value0EC;
        g_StagePublishedCamera = (*stage).camera;
        let published = core::ptr::addr_of_mut!(g_StagePublishedCamera);
        (*published).InstallViewport();
        StageSetRenderState(14, 1);
        StageSetRenderState(23, 4);
        StageSetRenderState(34, (*stage).camera.fog.color);
        StageSetRenderState(36, StageFloatBits((*stage).camera.fog.start));
        StageSetRenderState(37, StageFloatBits((*stage).camera.fog.end));
        StageRendererClear(0, null(), 2, 0, 1.0f32, 0);
        if ((*stage).flags & 4) != 0 && (*stage).frame < 34 {
            let rectangle = D3d9ClearRectView {
                left: 32,
                top: 16,
                right: 416,
                bottom: 464,
            };
            StageRendererClear(1, &rectangle as *const D3d9ClearRectView, 1, 0, 1.0f32, 0);
        } else {
            let rectangle = D3d9ClearRectView {
                left: 32,
                top: 16,
                right: 416,
                bottom: 464,
            };
            StageRendererClear(
                1,
                &rectangle as *const D3d9ClearRectView,
                1,
                (*stage).camera.fog.color & 0x00ff_ffffu32,
                1.0f32,
                0,
            );
        }
    }
    if ((*stage).flags & 4) != 0 {
        if (*stage).transitionTimer.current < 30 {
            StageCreateTransitionEffect(15, 3, 30, 0, 0, 0);
            (*stage).flags |= 1u32;
            (*stage).transitionTimer.SetCurrent(1);
        } else {
            let tintBytes = core::ptr::addr_of_mut!((*stage).tint) as *mut u8;
            *tintBytes.add(3) = 0;
            (*stage).flags &= !1u32;
        }
    }
    let tintByte3 = *((core::ptr::addr_of!((*stage).tint) as *const u8).add(3));
    if tintByte3 != 0 {
        let tint = (*stage).tint;
        (*g_AnmRenderManagerView).useMixColor = 1;
        (*g_AnmRenderManagerView).mixColor = AnmColorView::from_value(tint);
    }
    (*stage).visibleObjectCount = 0;
    (*stage).culledObjectCount = 0;
    (*stage).drawCount = 0;
    if ((*stage).flags & 1) != 0 {
        if !(*stage).scriptVms[0].loadedSprite.is_null() {
            let supervisor = core::ptr::addr_of_mut!(g_MainSupervisorView);
            MainConfigureGameplayViewport(supervisor, 0);
            StageDisableSupervisorFog(supervisor);
            (*g_AnmRenderManagerView).FlushVertexBuffer();
            StageSetRenderState(14, 0);
            let scriptVms = (*stage).scriptVms.as_mut_ptr();
            for i in 0..8 {
                if !(*scriptVms.add(i)).loadedSprite.is_null() {
                    let _ = (*g_AnmRenderManagerView).Draw(scriptVms.add(i));
                }
            }
            StageSetRenderState(14, 1);
            let published = core::ptr::addr_of_mut!(g_StagePublishedCamera);
            (*published).InstallViewport();
        }
        StageSetFogState(1);
        for layer in 0..=7 {
            StageDrawInstances(stage, layer);
        }
        (*g_AnmRenderManagerView).FlushVertexBuffer();
        if (*stage).unknown1EE4 != 0 {
            (*stage).unknown1EE4 = (*stage).unknown1EE4.wrapping_add(1);
        }
    }
    StageRestoreMixColor(stage);
    StageSetRenderState(14, 0);
    StageSetRenderState(23, 8);
    1
}

// ---------------------------------------------------------------------------
// Late draw pass (target 0x402CA0 / 0x42929)
// ---------------------------------------------------------------------------

pub unsafe fn StageDrawLate(stage: *mut StageScriptView) -> i32 {
    if ((*stage).flags & 8) != 0 {
        return 1;
    }
    if ((*stage).flags & 4) == 0 || (*stage).transitionTimer.current < 60 {
        (*g_AnmRenderManagerView).FlushVertexBuffer();
        (*stage).camera.value0E8 = g_StagePublishedCamera.value0E8;
        (*stage).camera.value0EC = g_StagePublishedCamera.value0EC;
        g_StagePublishedCamera = (*stage).camera;
        let published = core::ptr::addr_of_mut!(g_StagePublishedCamera);
        (*published).InstallViewport();
        StageSetFogState(1);
        StageSetRenderState(14, 0);
        StageSetRenderState(23, 8);
        let _ = (*g_AnmRenderManagerView).DrawLayer(17);
        StageSetRenderState(23, 4);
        StageSetFogState(0);
        let _ = (*g_AnmRenderManagerView).DrawLayer(18);
        StageSetRenderState(23, 4);
        StageSetRenderState(34, (*stage).camera.fog.color);
        StageSetRenderState(36, StageFloatBits((*stage).camera.fog.start));
        StageSetRenderState(37, StageFloatBits((*stage).camera.fog.end));
    }
    if ((*stage).flags & 4) != 0 && (*stage).transitionTimer.current >= 30 {
        let tintBytes = core::ptr::addr_of_mut!((*stage).tint) as *mut u8;
        *tintBytes.add(3) = 0;
    }
    if ((*stage).flags & 1) != 0 {
        StageSetRenderState(14, 0);
        StageSetFogState(1);
        for layer in 8..=11 {
            StageDrawInstances(stage, layer);
        }
        (*g_AnmRenderManagerView).FlushVertexBuffer();
    }
    StageRestoreMixColor(stage);
    StageSetRenderState(14, 0);
    StageSetRenderState(23, 8);
    if (*stage).transitionTimer.current > 0 {
        (*stage).transitionTimer.Add(-1.0f32);
        if (*stage).transitionTimer.current <= 0 {
            let tintBytes = core::ptr::addr_of_mut!((*stage).tint) as *mut u8;
            *tintBytes.add(3) = 0xff;
            if ((*stage).flags & 2) != 0 {
                (*stage).flags |= 8u32;
            }
            (*stage).tint = 0x00ff_ffffu32;
            (*stage).flags &= !6u32;
        }
    }
    StageSetRenderState(14, 0);
    StageSetRenderState(23, 8);
    StageSetFogState(0);
    1
}

pub unsafe extern "C" fn StageDrawEarlyCallback(arg: *mut c_void) -> i32 {
    StageDrawEarly(arg as *mut StageScriptView)
}

pub unsafe extern "C" fn StageDrawLateCallback(arg: *mut c_void) -> i32 {
    StageDrawLate(arg as *mut StageScriptView)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::StageScript::{StageCameraStateView, StageObjectView};
    use crate::AnmManager::AnmViewportView;

    fn identity_camera() -> StageCameraStateView {
        let mut camera = StageCameraStateView::new();
        camera.viewMatrix.SetIdentity();
        camera.projectionMatrix.SetIdentity();
        camera.viewport = AnmViewportView {
            x: 0,
            y: 0,
            width: 640,
            height: 480,
            minZ: 0.0f32,
            maxZ: 1.0f32,
        };
        camera
    }

    fn test_object() -> StageObjectView {
        StageObjectView {
            id: 0,
            layer: 0,
            flags: 0,
            position: AnmFloat3View::from_xyz(0.0f32, 0.0f32, 0.5f32),
            extent: AnmFloat3View::from_xyz(1.0f32, 1.0f32, 1.0f32),
            firstPrimitive: StageObjectPrimitiveView {
                r#type: -1,
                byteSize: 0,
                unknown004: 0,
                vmIndex: 0,
            },
        }
    }

    #[test]
    fn math_helpers_match_d3dx() {
        let mut output = AnmMatrixView::new();
        unsafe {
            D3DXMatrixTranslation(&mut output, 1.0, 2.0, 3.0);
            assert_eq!(output.values[0], 1.0);
            assert_eq!(output.values[5], 1.0);
            assert_eq!(output.values[10], 1.0);
            assert_eq!(output.values[12], 1.0);
            assert_eq!(output.values[13], 2.0);
            assert_eq!(output.values[14], 3.0);
            assert_eq!(output.values[15], 1.0);
            assert_eq!(output.values[1], 0.0);

            let mut normalized = AnmFloat3View::new();
            let input = AnmFloat3View::from_xyz(3.0, 4.0, 0.0);
            D3DXVec3Normalize(&mut normalized, &input);
            assert!((normalized.x - 0.6).abs() < 1e-6);
            assert!((normalized.y - 0.8).abs() < 1e-6);
            assert_eq!(normalized.z, 0.0);

            // Alias-safe in-place normalization.
            let mut inplace = AnmFloat3View::from_xyz(0.0, 5.0, 0.0);
            D3DXVec3Normalize(&mut inplace, &inplace);
            assert!((inplace.y - 1.0).abs() < 1e-6);

            let mut zero = AnmFloat3View::from_xyz(1.0, 1.0, 1.0);
            let zeroInput = AnmFloat3View::from_xyz(0.0, 0.0, 0.0);
            D3DXVec3Normalize(&mut zero, &zeroInput);
            assert_eq!(zero.x, 0.0);
            assert_eq!(zero.y, 0.0);
            assert_eq!(zero.z, 0.0);

            let mut crossOut = AnmFloat3View::new();
            let a = AnmFloat3View::from_xyz(1.0, 0.0, 0.0);
            let b = AnmFloat3View::from_xyz(0.0, 1.0, 0.0);
            StageCrossProduct(&mut crossOut, &a, &b);
            assert_eq!(crossOut.x, 0.0);
            assert_eq!(crossOut.y, 0.0);
            assert_eq!(crossOut.z, 1.0);

            let mut crossAlias = AnmFloat3View::from_xyz(1.0, 0.0, 0.0);
            let second = AnmFloat3View::from_xyz(0.0, 1.0, 0.0);
            StageCrossProduct(&mut crossAlias, &crossAlias, &second);
            assert_eq!(crossAlias.z, 1.0);
        }
    }

    #[test]
    fn look_at_and_perspective_match_mainviewport() {
        let mut view = AnmMatrixView::new();
        let mut proj = AnmMatrixView::new();
        let eye = AnmFloat3View::from_xyz(0.0, 0.0, -5.0);
        let at = AnmFloat3View::from_xyz(0.0, 0.0, 0.0);
        let up = AnmFloat3View::from_xyz(0.0, 1.0, 0.0);
        unsafe {
            D3DXMatrixLookAtLH(&mut view, &eye, &at, &up);
            assert!((view.values[0] - 1.0).abs() < 1e-5);
            assert!((view.values[5] - 1.0).abs() < 1e-5);
            assert!((view.values[10] - 1.0).abs() < 1e-5);
            assert!((view.values[14] - 5.0).abs() < 1e-5);
            assert_eq!(view.values[15], 1.0);

            D3DXMatrixPerspectiveFovLH(&mut proj, 3.1415927f32 / 10.0f32, 640.0f32 / 480.0f32, 1.0f32, 10000.0f32);
            let half = 3.1415927f32 / 20.0f32;
            let h = half.cos() / half.sin();
            let w = h / (640.0f32 / 480.0f32);
            assert!((proj.values[0] - w).abs() < 1e-4);
            assert!((proj.values[5] - h).abs() < 1e-4);
            assert_eq!(proj.values[11], 1.0);
        }
    }

    #[test]
    fn project_array_maps_identity_to_viewport() {
        let mut view = AnmMatrixView::new();
        let mut proj = AnmMatrixView::new();
        let mut world = AnmMatrixView::new();
        view.SetIdentity();
        proj.SetIdentity();
        world.SetIdentity();
        let viewport = AnmViewportView {
            x: 0,
            y: 0,
            width: 640,
            height: 480,
            minZ: 0.0f32,
            maxZ: 1.0f32,
        };
        let input = [AnmFloat3View::from_xyz(0.0, 0.0, 0.5)];
        let mut output = [AnmFloat3View::new()];
        unsafe {
            D3DXVec3ProjectArray(
                output.as_mut_ptr(),
                core::mem::size_of::<AnmFloat3View>() as u32,
                input.as_ptr(),
                core::mem::size_of::<AnmFloat3View>() as u32,
                &viewport,
                &proj,
                &view,
                &world,
                1,
            );
        }
        assert!((output[0].x - 320.0).abs() < 1e-4);
        assert!((output[0].y - 240.0).abs() < 1e-4);
        assert!((output[0].z - 0.5).abs() < 1e-4);
    }

    #[test]
    fn bounds_culled_distance_and_screen_tests() {
        let camera = identity_camera();
        let object = test_object();
        let position = AnmFloat3View::from_xyz(0.0, 0.0, 0.0);
        unsafe {
            // Centered object inside the viewport is visible.
            assert_eq!(
                object.BoundsCulled(&position, &camera, 9610000.0f32),
                0
            );

            // Far beyond the distance radius is culled before projection.
            let mut farCamera = identity_camera();
            farCamera.position = AnmFloat3View::from_xyz(0.0, 0.0, 1000.0);
            assert_eq!(object.BoundsCulled(&position, &farCamera, 1.0f32), 1);

            // Far off-screen in X is culled by the projected bounds.
            let mut offscreen = test_object();
            offscreen.position = AnmFloat3View::from_xyz(1000.0, 0.0, 0.5);
            assert_eq!(
                offscreen.BoundsCulled(&position, &camera, 1.0e12f32),
                1
            );
        }
    }
}
