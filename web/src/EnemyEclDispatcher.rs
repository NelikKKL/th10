// Port of EnemyEclDispatcher.cpp.
//
// Contains:
//   - EnemyConfigureViewportOwner / EnemyPrepareProjection
//   - EnemyInitializePositionInterpolation / EnemyInitializeScalarInterpolation
//   - EnemyCancelManagerView::CancelAllBullets / CancelBulletPattern
//   - EnemyBulletPositionView::IsOutsidePlayfield / EnemyCancelBulletRecord
//   - EnemyEnableBombShield
//   - EnemyConfigureInterrupt / EnemySetChapter / EnemyReadDialog
//   - EnemyWaitForEffect / EnemyEffectWaitManager::ApplyPatternCancel /
//     EnemyApplyBulletClear
//   - EnemySoundQueueView::QueueSoundCue / QueueSoundSample
//   - EnemyWrapAngle / EnemyDropItemCountsCore / EnemyDropItemCounts
//   - EnemyRuntimeView::Read*Argument / Resolve*Argument /
//     DispatchEclInstruction (all enemy-specific ECL opcodes 0x100..0x1B4)
//
// Unported dependencies (EnemyLaser.cpp / EnemyLaserManager.cpp /
// EnemyLaserPatternCancel.cpp / EnemyCancel.cpp helpers / EnemyGameState.cpp /
// ProductData tables) are modelled as local todo!() stubs or placeholder
// globals with comments; each is listed at its declaration site.

use core::ffi::c_void;
use core::ptr::{addr_of, addr_of_mut, null_mut};

use crate::AnmManager::{
    g_AnmGameSpeed, g_AnmRenderManagerView, AnmColorView, AnmFloat3View, AnmLoadedView,
    AnmMatrixView, AnmVmView, AnmViewportOwnerView, AnmViewportView,
};
use crate::AnmVmId::AnmVmIdView;
use crate::BulletManager::{
    g_EnemyBulletManager, g_ItemManager, g_Player, BulletManagerView, BulletRuntimeView,
    BulletSpawnDescriptorView, PlayerFloat3, SpawnBulletPattern,
};
use crate::BulletTransform::BulletTransformRecordView;
use crate::EclVm::{EclVmContext, EclVmHost, EclVmScalar};
use crate::Enemy::{
    g_EnemyDifficulty, EnemyBulletPatternView, EnemyCallbackThresholdView,
    EnemyEclInstructionView, EnemyFloat2, EnemyFullObjectView, EnemyInterpolationTimerView,
    EnemyItemDropCountRadiusView, EnemyManagedVmIdSlotView, EnemyManagedVmIdSlotsView,
    EnemyManagerView, EnemyMotionView, EnemyPositionInterpolationView, EnemyRuntimeView,
    EnemyScalarInterpolationView, EnemySpawnRequestView,
};
use crate::EnemyCancel::EnemyCancelManagerView;
use crate::EnemyGameState::{
    g_EnemyChapterState, g_EnemyGameState, EnemyChapterStateView, EnemyGameStateView,
};
use crate::EnemyLaser::{
    EnemyInitializeLaserConfig, EnemyLaserManagerStorageView, EnemyLaserManagerView,
    EnemyLaserNodeView, EnemyLaserRequestScratch,
};
use crate::EnemyMotion::EnemySetMotionAngle;
use crate::EnemySoundQueue::EnemySoundQueueView;
use crate::Gui::{
    g_EnemyManager, g_EnemyLaserManager, g_GuiView, EnemyEffectWaitManager,
    GuiBossGaugeValueView, GuiMessageVmView, GuiView,
};
use crate::Main::{
    g_MainSoundOwner, g_MainSupervisorView, MainCameraRecordView, MainD3d9DeviceView,
    MainSupervisorView,
};
use crate::StageScript::StageCameraStateView;

// ===========================================================================
// ProductData / extern globals
// ===========================================================================

// TODO(ProductData): these globals live in the original ProductData.asm image.
// Placeholder storage with the native shapes so the dispatcher links; the
// real initial values belong to the data image loader.
pub static mut g_EnemyInterpolationOrigin: PlayerFloat3 = PlayerFloat3::new();
pub static mut g_EnemyInterpolationBasis: EnemyFloat2 = EnemyFloat2::new();
// ProductData.asm: identity. A zero matrix sends every projected 3D spawn
// (stage 4 divers and their fairies) to garbage coordinates.
pub static mut g_EnemyWorldMatrix: AnmMatrixView = AnmMatrixView {
    values: [
        1.0, 0.0, 0.0, 0.0,
        0.0, 1.0, 0.0, 0.0,
        0.0, 0.0, 1.0, 0.0,
        0.0, 0.0, 0.0, 1.0,
    ],
};

pub static mut g_EnemyCancelHalfScale: f32 = 0.5;
// ProductData.asm 0x474804..0x47481C: the Min/Max names are swapped
// relative to their values: MaxX = -192 (left bound), MinX = 192 (right),
// MaxY = 0 (top), MinY = 448 (bottom).
pub static mut g_EnemyPlayfieldMinX: f32 = 192.0;
pub static mut g_EnemyPlayfieldMaxX: f32 = -192.0;
pub static mut g_EnemyPlayfieldMinY: f32 = 448.0;
pub static mut g_EnemyPlayfieldMaxY: f32 = 0.0;
pub static mut g_EnemyCancelHighThreshold: f32 = 64.0;
pub static mut g_EnemyCancelUpperThreshold: f32 = 32.0;
pub static mut g_EnemyCancelColorHigh: [u32; 16] = [
    0xffff1010, 0xff1010ff, 0xff10ff10, 0xff808010,
    0xffffffff, 0xffffffff, 0xffffffff, 0xffffffff,
    0xffffffff, 0xffffffff, 0xffffffff, 0xffffffff,
    0xffffffff, 0xffffffff, 0xffffffff, 0xffffffff,
];
pub static mut g_EnemyCancelColorMid: [u32; 16] = [
    0xff808080, 0xffff1010, 0xff801080, 0xff1010ff,
    0xff108080, 0xff10ff10, 0xff808010, 0xff808080,
    0xffffffff, 0xffffffff, 0xffffffff, 0xffffffff,
    0xffffffff, 0xffffffff, 0xffffffff, 0xffffffff,
];
pub static mut g_EnemyCancelColorLow: [u32; 16] = [
    0xff808080, 0xffff1010, 0xffff1010, 0xff801080,
    0xff801080, 0xff1010ff, 0xff1010ff, 0xff108080,
    0xff108080, 0xff10ff10, 0xff10ff10, 0xff10ff10,
    0xff808010, 0xff808010, 0xff808010, 0xff808080,
];

// ProductData rank interpolation midpoint (rank range -1024..+1024 maps via
// (rank + midpoint) / 2048 -> 0..1).
pub static g_EnemyRankMidpoint: f32 = 1024.0;

// Gui/GameState dialog state globals (declared extern in EnemyEclDispatcher.cpp).
// ProductData.asm aliases crate::GameScoreState::g_GameScoreState.dialogIndex / crate::GameScoreState::g_GameScoreState.dialogState with
// GameScoreState.dialogIndex / dialogState (0x474C84 / 0x474C8C).

// Sound cue metadata table (ProductData; 8-byte records, cueValue at +0x06).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct EnemySoundCueMetadataView {
    pub unknown000: i32,
    pub unknown004: u16,
    pub cueValue: i16,
}

pub static mut g_EnemySoundCueMetadata: [EnemySoundCueMetadataView; 256] = [
    EnemySoundCueMetadataView {
        unknown000: 0,
        unknown004: 0,
        cueValue: 0,
    };
    256
];

// ===========================================================================
// Local layout views / parameter records from EnemyEclDispatcher.cpp
// ===========================================================================

#[repr(C)]
pub struct EnemyBulletPositionView {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

impl EnemyBulletPositionView {
    // EnemyEclDispatcher.cpp: EnemyBulletPositionView::IsOutsidePlayfield
    pub fn IsOutsidePlayfield(&self, marginX: f32, marginY: f32) -> i32 {
        unsafe {
            if !(self.x + marginX <= g_EnemyPlayfieldMaxX)
                && !(self.x - marginX >= g_EnemyPlayfieldMinX)
                && !(self.y + marginY <= g_EnemyPlayfieldMaxY)
                && !(self.y - marginY >= g_EnemyPlayfieldMinY)
            {
                return 0;
            }
            1
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EnemyCircleDisplacementView {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

// Narrow storage view: 12-byte destination at laser object +0x430.
#[repr(C)]
pub struct EnemyLaserPositionAt430View {
    pub unknown000: [u8; 0x430],
    pub position430: PlayerFloat3,
}

// ECL SET_LASER_SOUND writes a binary32 value at laser receiver +0x440.
#[repr(C)]
pub struct EnemyLaserControlFloatAt440View {
    pub unknown000: [u8; 0x440],
    pub value440: f32,
}

// Local overlay for EnemyLaserCommonStorageView / type-0 command writes.
#[repr(C)]
pub struct Laser {
    pub unknown_000: [u8; 0x24],
    pub f24: PlayerFloat3,
    pub unknown_030: [u8; 0xC],
    pub f3c: f32,
    pub unknown_040: [u8; 4],
    pub f44: f32,
    pub f48: f32,
    pub unknown_04c: [u8; 0x430 - 0x4C],
    pub f430: PlayerFloat3,
    pub unknown_43c: [u8; 4],
    pub f440: f32,
}

#[repr(C)]
pub struct LaserParams {
    pub position: PlayerFloat3,
}

#[repr(C)]
pub struct LineLaserParams {
    pub position: PlayerFloat3,
    pub f0c: f32,
    pub f10: f32,
    pub f14: f32,
    pub f18: f32,
    pub f1c: f32,
    pub f20: f32,
    pub r#type: i16,
    pub color: i16,
    pub flags: u32,
    pub ex: [BulletTransformRecordView; 18],
}

#[repr(C)]
pub struct BeamLaserParams {
    pub position: PlayerFloat3,
    pub f0c: f32,
    pub f10: f32,
    pub f14: f32,
    pub f18: f32,
    pub f1c: f32,
    pub f20: f32,
    pub f24: f32,
    pub f28: f32,
    pub f2c: f32,
    pub f30: i32,
    pub f34: i32,
    pub f38: i32,
    pub f3c: i32,
    pub r#type: i16,
    pub color: i16,
    pub flags: u32,
    pub ex: [BulletTransformRecordView; 18],
}

impl BeamLaserParams {
    // __forceinline BeamLaserParams() { memset(this, 0, sizeof(*this)); f2c = 8.0f; }
    pub fn new() -> Self {
        let mut params: Self = unsafe { core::mem::zeroed() };
        params.f2c = 8.0f32;
        params
    }
}

// Dialog file index table record (8 bytes, content offset at +4).
#[repr(C)]
pub struct EnemyDialogFileIndexEntryView {
    pub unknown000: u32,
    pub contentOffset: i32,
}

// Drop scatter offset vector.
#[repr(C)]
pub struct EnemyDropVectorView {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

impl EnemyDropVectorView {
    // EnemyEclDispatcher.cpp: EnemyDropVectorView::FromAngleRadii
    pub fn FromAngleRadii(&mut self, angle: f32, radiusX: f32, radiusY: f32) {
        self.x = (angle as f64).cos() as f32 * radiusX;
        self.y = (angle as f64).sin() as f32 * radiusY;
    }
}

// ===========================================================================
// Stubs for unported modules
// ===========================================================================

// ProductBridge.cpp: cancel-effect helpers (ported in ProductBridge.rs).
unsafe fn EnemySpawnCancelEffect(
    position: *mut f32,
    kind: i32,
    color: i32,
    angle: f32,
    scale: f32,
) {
    crate::ProductBridge::EnemySpawnCancelEffect(position, kind, color, angle, scale)
}

// ProductBridge.cpp: EnemyCreateCancelVm.
unsafe fn EnemyCreateCancelVm(resource: *mut c_void) -> *mut i32 {
    crate::ProductBridge::EnemyCreateCancelVm(resource)
}

// ProductBridge.cpp: EnemyResolveCancelVm.
unsafe fn EnemyResolveCancelVm(id: i32) -> i32 {
    crate::ProductBridge::EnemyResolveCancelVm(id)
}

// EnemyInitializeLaserConfig / EnemyLaserManagerStorageView::Spawn are
// implemented in EnemyLaser.rs; EnemyEffectWaitManager::ApplyPatternCancel /
// EnemyEffectWaitNode::ApplyPatternCancel in EnemyLaserPatternCancel.rs;
// EnemyGameStateView::StartSpell in PlayerHudStartSpell.rs.

// ===========================================================================
// D3DXVec3Project (extern in the original TU; standard D3DX9 math)
// ===========================================================================

fn EnemyVec3TransformCoord(v: &PlayerFloat3, m: &AnmMatrixView) -> PlayerFloat3 {
    let x = v.x;
    let y = v.y;
    let z = v.z;
    let w = x * m.values[3] + y * m.values[7] + z * m.values[11] + m.values[15];
    PlayerFloat3::from_xyz(
        (x * m.values[0] + y * m.values[4] + z * m.values[8] + m.values[12]) / w,
        (x * m.values[1] + y * m.values[5] + z * m.values[9] + m.values[13]) / w,
        (x * m.values[2] + y * m.values[6] + z * m.values[10] + m.values[14]) / w,
    )
}

pub unsafe fn D3DXVec3Project(
    output: *mut PlayerFloat3,
    input: *const PlayerFloat3,
    viewport: *const AnmViewportView,
    projection: *const AnmMatrixView,
    view: *const AnmMatrixView,
    world: *const AnmMatrixView,
) -> *mut PlayerFloat3 {
    let mut v = EnemyVec3TransformCoord(&*input, &*world);
    v = EnemyVec3TransformCoord(&v, &*view);
    v = EnemyVec3TransformCoord(&v, &*projection);
    let vp = &*viewport;
    *output = PlayerFloat3::from_xyz(
        (v.x + 1.0f32) * (vp.width as f32) / 2.0f32 + vp.x as f32,
        (-v.y + 1.0f32) * (vp.height as f32) / 2.0f32 + vp.y as f32,
        v.z * (vp.maxZ - vp.minZ) + vp.minZ,
    );
    output
}

// ===========================================================================
// Viewport / projection setup
// ===========================================================================

#[inline]
unsafe fn EnemyDeviceSetTransform(
    device: *mut MainD3d9DeviceView,
    state: u32,
    matrix: *const AnmMatrixView,
) {
    if device.is_null() {
        return;
    }
    let vtable = (*device).vtable;
    if vtable.is_null() {
        return;
    }
    if let Some(set_transform) = (*vtable).SetTransform {
        set_transform(device, state, matrix as *const c_void);
    }
}

// EnemyEclDispatcher.cpp: EnemyConfigureViewportOwner
pub unsafe fn EnemyConfigureViewportOwner(viewport: *mut AnmViewportOwnerView) {
    let anm = g_AnmRenderManagerView;
    if !anm.is_null() {
        (*anm).FlushVertexBuffer();
    }

    // The target's viewport prefix aliases the 0x118-byte
    // StageCameraStateView in the real stage/camera owner.
    let camera = viewport as *mut StageCameraStateView;
    let cam = &*camera;
    let camPosition = cam.position;
    let camDirection = cam.direction;
    let camRocking = cam.rockingOffset;
    let camUp = cam.up;
    let camFov = cam.value048;
    let camShakeX = cam.value0E8;
    let camShakeY = cam.value0EC;

    let at = AnmFloat3View::from_xyz(
        camDirection.x + camPosition.x,
        camDirection.y + camPosition.y,
        camDirection.z + camPosition.z,
    );
    let eye = AnmFloat3View::from_xyz(
        camPosition.x + camRocking.x,
        camPosition.y + camRocking.y,
        camPosition.z + camRocking.z,
    );

    crate::Main::D3DXMatrixLookAtLH(&mut (*viewport).viewMatrix, &eye, &at, &camUp);

    let width = (*viewport).viewport.width;
    let height = (*viewport).viewport.height;
    crate::Main::D3DXMatrixPerspectiveFovLH(
        &mut (*viewport).projectionMatrix,
        camFov,
        width as f32 / height as f32,
        30.0f32,
        1800.0f32,
    );

    let supervisor = addr_of_mut!(g_MainSupervisorView);
    let device = (*supervisor).d3dDevice;
    EnemyDeviceSetTransform(
        device,
        2,
        addr_of_mut!((*viewport).viewMatrix) as *const AnmMatrixView,
    );
    EnemyDeviceSetTransform(
        device,
        3,
        addr_of_mut!((*viewport).projectionMatrix) as *const AnmMatrixView,
    );

    let mut cross = AnmFloat3View::from_xyz(
        camUp.z * camDirection.y - camUp.y * camDirection.z,
        camUp.x * camDirection.z - camUp.z * camDirection.x,
        camUp.y * camDirection.x - camUp.x * camDirection.y,
    );
    let crossPtr = &mut cross as *mut AnmFloat3View;
    crate::StageDraw::D3DXVec3Normalize(crossPtr, crossPtr as *const AnmFloat3View);
    (*viewport).cameraRight = cross;

    if !anm.is_null() {
        (*anm).screenShakeX = camShakeX;
        (*anm).screenShakeY = camShakeY;
    }
}

// EnemyEclDispatcher.cpp: EnemyPrepareProjection
pub unsafe fn EnemyPrepareProjection(supervisor: *mut MainSupervisorView, viewportIndex: i32) {
    let record = (*supervisor)
        .cameraRecords
        .as_mut_ptr()
        .wrapping_offset(viewportIndex as isize);
    let viewport = addr_of_mut!((*record).prefix);
    (*supervisor).activeViewport = viewport;
    EnemyConfigureViewportOwner(viewport);

    let device = (*supervisor).d3dDevice;
    if !device.is_null() {
        let vtable = (*device).vtable;
        if !vtable.is_null() {
            if let Some(set_viewport) = (*vtable).SetViewport {
                let active = (*supervisor).activeViewport;
                set_viewport(device, addr_of!((*active).viewport));
            }
        }
    }
    (*supervisor).viewportConfigured = viewportIndex;
}

// ===========================================================================
// Interpolation initialization
// ===========================================================================

// EnemyEclDispatcher.cpp: EnemyInitializePositionInterpolation
pub unsafe fn EnemyInitializePositionInterpolation(
    interpolation: *mut EnemyPositionInterpolationView,
) {
    let timer = addr_of_mut!((*interpolation).timer);
    let mut flags = (*timer).flags;
    if (flags & 1) == 0 {
        flags |= 1;
        (*timer).current = 0;
        (*timer).previous = -999999;
        (*timer).subframe = 0.0f32;
        (*timer).scale = addr_of_mut!(g_AnmGameSpeed);
        (*timer).flags = flags;
    }
    (*timer).current = 0;
    (*timer).subframe = 0.0f32;
    (*timer).previous = -1;
}

// EnemyEclDispatcher.cpp: EnemyInitializeScalarInterpolation
pub unsafe fn EnemyInitializeScalarInterpolation(
    interpolation: *mut EnemyScalarInterpolationView,
) {
    let timer = addr_of_mut!((*interpolation).timer);
    let mut flags = (*timer).flags;
    if (flags & 1) == 0 {
        flags |= 1;
        (*timer).current = 0;
        (*timer).previous = -999999;
        (*timer).subframe = 0.0f32;
        (*timer).scale = addr_of_mut!(g_AnmGameSpeed);
        (*timer).flags = flags;
    }
    (*timer).current = 0;
    (*timer).subframe = 0.0f32;
    (*timer).previous = -1;
}

// ===========================================================================
// Bullet cancellation (EnemyCancelManagerView methods + helpers)
// ===========================================================================

impl EnemyCancelManagerView {
    // EnemyEclDispatcher.cpp: EnemyCancelManagerView::CancelAllBullets
    pub fn CancelAllBullets(&mut self, mode: i32) -> u32 {
        unsafe {
            let halfScale = g_EnemyCancelHalfScale;
            let halfSize = self.cancelSize * halfScale;
            let minimum = self.cancelCenter - halfSize;
            let maximum = self.cancelCenter + halfSize;
            let base = self.bulletStorage.as_mut_ptr() as *mut BulletRuntimeView;
            for index in 0..2000usize {
                let record = base.add(index);
                let state = (*record).state;
                if state == 0 || state == 3 {
                    continue;
                }

                let position = addr_of!((*record).position) as *mut f32;
                let radiusX = (*record).collisionWidth * g_EnemyCancelHalfScale;
                let radiusY = (*record).collisionHeight * g_EnemyCancelHalfScale;
                let px = (*position.add(0));
                let py = (*position.add(1));
                if minimum.x <= px + radiusX
                    && px - radiusX <= maximum.x
                    && minimum.y <= py + radiusY
                    && py - radiusY <= maximum.y
                {
                    (*record).flags |= 8u32;
                    if mode != 0 {
                        EnemySpawnCancelEffect(position, 8, -1, -1.5707964f32, 0.6f32);
                    }

                    let vmId = EnemyCreateCancelVm(self.primaryEnemyResource);
                    let vm = EnemyResolveCancelVm(*vmId);
                    let colorOwner = (*record).vm.loadedSprite;
                    if !colorOwner.is_null() {
                        let value = (*colorOwner).width;
                        let colorIndex = (*record).color;
                        let palette: *const u32 = if value > g_EnemyCancelHighThreshold {
                            g_EnemyCancelColorHigh.as_ptr()
                        } else if value > g_EnemyCancelUpperThreshold {
                            g_EnemyCancelColorMid.as_ptr()
                        } else {
                            g_EnemyCancelColorLow.as_ptr()
                        };
                        let color = *palette.wrapping_offset(colorIndex as isize);
                        let vmPtr = vm as u32 as usize as *mut AnmVmView;
                        (*vmPtr).primaryColor = AnmColorView::from_value(color);
                    }
                    (*record).unknown450 = 0;
                }
            }
            0
        }
    }

    // EnemyEclDispatcher.cpp: EnemyCancelManagerView::CancelBulletPattern
    pub fn CancelBulletPattern(
        &mut self,
        position: *const c_void,
        radius: f32,
        mode: i32,
        flags: i32,
    ) -> u32 {
        unsafe {
            let position = position as *const PlayerFloat3;
            let base = self.bulletStorage.as_mut_ptr() as *mut BulletRuntimeView;
            for index in 0..2000usize {
                let bullet = base.add(index);
                let state = (*bullet).state;
                if state == 0 || state == 3 {
                    continue;
                }
                if flags != 0 && (*bullet).cancelBehavior != 0 {
                    continue;
                }

                let bulletPos = (*bullet).position;
                let displacement = EnemyCircleDisplacementView {
                    x: bulletPos.x - (*position).x,
                    y: bulletPos.y - (*position).y,
                    z: bulletPos.z - (*position).z,
                };
                let effectiveRadius = (*bullet).collisionWidth * 0.5f32 + radius;
                if !(displacement.x * displacement.x + displacement.y * displacement.y
                    > effectiveRadius * effectiveRadius)
                {
                    EnemyCancelBulletRecord(bullet as *mut u8);
                    let bp = EnemyBulletPositionView {
                        x: (*bullet).position.x,
                        y: (*bullet).position.y,
                        z: (*bullet).position.z,
                    };
                    if bp.IsOutsidePlayfield(2.0f32, 2.0f32) == 0 && mode != 0 {
                        let itemManager = g_ItemManager;
                        if !itemManager.is_null() {
                            (*itemManager).Spawn(
                                addr_of!(bp) as *const AnmFloat3View,
                                8,
                                u32::MAX,
                                -1.5707964f32,
                                0.6f32,
                            );
                        }
                    }
                }
            }
            0
        }
    }
}

// EnemyEclDispatcher.cpp: EnemyCancelBulletRecord
pub fn EnemyCancelBulletRecord(bullet: *mut u8) -> u32 {
    unsafe {
        let record = bullet as *mut BulletRuntimeView;
        let state = (*record).state;
        if state != 2 && state != 1 {
            return 0;
        }

        let position = EnemyBulletPositionView {
            x: (*record).position.x,
            y: (*record).position.y,
            z: (*record).position.z,
        };
        if position.IsOutsidePlayfield(8.0f32, 8.0f32) == 0 {
            (*record).state = 3;
            (*record).vm.pendingInterrupt = 1;
            let effectScript = (*record).effectScript;
            if effectScript >= 0 {
                let owner = crate::EnemyPrimaryResources::g_EnemyPrimaryResourceOwner;
                if !owner.is_null() {
                    let primary = (*owner).bulletAnm;
                    if !primary.is_null() {
                        (*primary).CreateVmAtWorldVariant0(
                            effectScript,
                            addr_of!((*record).position) as *const AnmFloat3View,
                        );
                    }
                }
            }

            let timer = addr_of_mut!((*record).stateTimer);
            let timerFlagValue = (*timer).flags;
            if (timerFlagValue & 1u32) == 0 {
                (*timer).flags = timerFlagValue | 1u32;
                (*timer).current = 0;
                (*timer).previous = -999999;
                (*timer).subframe = 0.0f32;
                (*timer).scale = addr_of_mut!(g_AnmGameSpeed);
            }
            (*timer).current = 0;
            (*timer).subframe = 0.0f32;
            (*timer).previous = -1;
            return 1;
        }
        (*record).state = 3;
        (*record).vm.pendingInterrupt = 1;
        (*record).flags |= 8u32;
        1
    }
}

// ===========================================================================
// Spell / bomb shield / interrupts / chapter / dialog
// ===========================================================================

// EnemyEclDispatcher.cpp: EnemyEnableBombShield
pub unsafe fn EnemyEnableBombShield(gameState: *mut EnemyGameStateView) {
    if gameState.is_null() {
        return;
    }
    (*gameState).flags378C |= 0x10u32;
    let anm = g_AnmRenderManagerView;
    let id = AnmVmIdView::from_value((*gameState).managedVmId);
    if !anm.is_null() {
        (*anm).MarkVmForDeletion(id);
    }
    (*gameState).managedVmId = 0;
}

// EnemyEclDispatcher.cpp: EnemySetLaserPosition
unsafe fn EnemySetLaserPosition(laser: *mut EnemyLaserNodeView, position: *const PlayerFloat3) {
    let view = laser as *mut EnemyLaserPositionAt430View;
    (*view).position430 = *position;
}

// EnemyEclDispatcher.cpp: EnemyFindLaser
unsafe fn EnemyFindLaser(
    manager: *mut EnemyLaserManagerView,
    id: i32,
) -> *mut EnemyLaserNodeView {
    if manager.is_null() {
        return null_mut();
    }
    let mut laser = (*manager).head;
    while !laser.is_null() {
        if (*laser).id == id {
            return laser;
        }
        laser = (*laser).next;
    }
    null_mut()
}

// EnemyEclDispatcher.cpp: EnemyConfigureInterrupt
unsafe fn EnemyConfigureInterrupt(
    owner: *mut EnemyFullObjectView,
    slot: i32,
    lifeThreshold: i32,
    timerThreshold: i32,
    callbackName: *const u8,
) {
    let record = (addr_of_mut!((*owner).runtime.callbackThresholds[0])
        as *mut EnemyCallbackThresholdView)
        .wrapping_offset(slot as isize);
    (*record).lifeThreshold = lifeThreshold;
    if lifeThreshold >= 0 {
        (*record).timerThreshold = timerThreshold;
        (*record).lifeCallbackName = callbackName;
        (*record).timerCallbackName = callbackName;
    }
}

// EnemyEclDispatcher.cpp: EnemySetChapter
unsafe fn EnemySetChapter(state: *mut EnemyChapterStateView, chapter: i32) {
    if (*state).chapter == chapter {
        (*state).chapter = chapter;
        return;
    }
    (*state).chapter = chapter;
    (*state).chapterTimer = 0;
}

// EnemyEclDispatcher.cpp: EnemyReadDialog
unsafe fn EnemyReadDialog(gui: *mut GuiView, index: i32) {
    if gui.is_null() {
        return;
    }
    let messageFile = (*gui).messageFile;
    let entry = (messageFile as *const u8)
        .wrapping_add((index as u32 as usize).wrapping_mul(8))
        as *const EnemyDialogFileIndexEntryView;
    let record = (messageFile as *const u8)
        .wrapping_offset((*entry).contentOffset as isize);
    let message = GuiMessageVmView::new(record);
    let dialog = Box::into_raw(Box::new(message));
    (*gui).message = dialog;
    (*dialog).messageIndex = index;
    let nextIndex = (index as u32).wrapping_add(1u32) as i32;
    let previousIndex = crate::GameScoreState::g_GameScoreState.dialogIndex;
    crate::GameScoreState::g_GameScoreState.dialogIndex = nextIndex;
    if previousIndex != nextIndex {
        crate::GameScoreState::g_GameScoreState.dialogState = 0;
    }
}

// EnemyEclDispatcher.cpp: EnemyWaitForEffect
unsafe fn EnemyWaitForEffect(manager: *mut EnemyEffectWaitManager) -> u32 {
    if manager.is_null() {
        return 0;
    }
    let mut node = (*manager).head;
    while !node.is_null() {
        let next = (*node).next;
        let flag = (*node).flag50;
        if (*node).state != 1 && flag == 0 {
            (*node).flag50 = 1;
        }
        node = next;
    }
    0
}

// EnemyEffectWaitManager::ApplyPatternCancel lives in EnemyLaserPatternCancel.rs.

// EnemyEclDispatcher.cpp: EnemyApplyBulletClear
pub fn EnemyApplyBulletClear(manager: *mut c_void, mode: i32) -> u32 {
    unsafe {
        if manager.is_null() {
            return 1;
        }
        let manager = manager as *mut EnemyEffectWaitManager;
        let mut node = (*manager).head;
        while !node.is_null() {
            let next = (*node).next;
            if (*node).state != 1 {
                (*node).ApplyClear(mode);
            }
            node = next;
        }
        1
    }
}

// ===========================================================================
// Sound queue
// ===========================================================================

unsafe fn EnemySoundCueValue(soundId: i32) -> i32 {
    let entry = (addr_of_mut!(g_EnemySoundCueMetadata) as *mut EnemySoundCueMetadataView)
        .wrapping_offset(soundId as isize);
    (*entry).cueValue as i32
}

impl EnemySoundQueueView {
    // EnemyEclDispatcher.cpp: EnemySoundQueueView::QueueSoundCue
    pub fn QueueSoundCue(&mut self, soundId: i32, positionX: f32) {
        unsafe {
            let scaledPosition = positionX * 5.208333492279053f32;
            let cueValue = EnemySoundCueValue(soundId);
            let sample = scaledPosition as i32;
            let mut slot: usize = 0;
            while slot < 12 {
                let activeId = self.activeSoundIds[slot];
                if activeId < 0 {
                    break;
                }
                if activeId == soundId {
                    let count = self.sampleCounts[slot];
                    if count >= 128 {
                        return;
                    }
                    *self.samples[slot]
                        .as_mut_ptr()
                        .wrapping_offset(count as isize) = sample;
                    self.sampleCounts[slot] = self.sampleCounts[slot].wrapping_add(1);
                    return;
                }
                slot += 1;
            }
            if slot < 12 {
                self.activeSoundIds[slot] = soundId;
                *self.cueValues.as_mut_ptr().wrapping_offset(soundId as isize) =
                    cueValue;
                self.samples[slot][0] = sample;
                let nextCountBits = (self.sampleCounts[slot] as u32).wrapping_add(1u32);
                self.sampleCounts[slot] = nextCountBits as i32;
            }
        }
    }

    // EnemyEclDispatcher.cpp: EnemySoundQueueView::QueueSoundSample
    pub fn QueueSoundSample(&mut self, soundId: i32, sample: i32) {
        unsafe {
            let cueValue = EnemySoundCueValue(soundId);
            let mut slot: usize = 0;
            while slot < 12 {
                let activeId = self.activeSoundIds[slot];
                if activeId < 0 {
                    break;
                }
                if activeId == soundId {
                    let count = self.sampleCounts[slot];
                    if count >= 128 {
                        return;
                    }
                    *self.samples[slot]
                        .as_mut_ptr()
                        .wrapping_offset(count as isize) = sample;
                    self.sampleCounts[slot] = self.sampleCounts[slot].wrapping_add(1);
                    return;
                }
                slot += 1;
            }
            if slot < 12 {
                self.activeSoundIds[slot] = soundId;
                *self.cueValues.as_mut_ptr().wrapping_offset(soundId as isize) =
                    cueValue;
                self.samples[slot][0] = sample;
                let nextCountBits = (self.sampleCounts[slot] as u32).wrapping_add(1u32);
                self.sampleCounts[slot] = nextCountBits as i32;
            }
        }
    }
}

// ===========================================================================
// Drop items and angle helper
// ===========================================================================

// EnemyEclDispatcher.cpp: EnemyDropItemCountsCore
pub unsafe fn EnemyDropItemCountsCore(
    position: *const PlayerFloat3,
    itemDropBlock: *mut i32,
) {
    let scatter = itemDropBlock as *mut EnemyItemDropCountRadiusView;
    let rng = addr_of_mut!(crate::Rng::g_RngView);
    let mut angle = (*rng).GetRandomF32Signed() * 3.1415927f32;

    for itemIndex in 0..11usize {
        let count = (*scatter).countsByKind[itemIndex];
        let mut i: i32 = 0;
        while i < count {
            let mut offset = EnemyDropVectorView {
                x: 0.0,
                y: 0.0,
                z: 0.0,
            };
            offset.FromAngleRadii(angle, (*scatter).radiusX, (*scatter).radiusY);

            let radiusBits = (*rng).GetRandomU32();
            let mut radiusScale = radiusBits as f32;
            let height = (*position).z;
            radiusScale = radiusScale * 1.1641532182693481e-10f32 + 0.5f32;

            offset.x *= radiusScale;
            offset.y *= radiusScale;
            offset.x += (*position).x;
            offset.y += (*position).y;
            offset.z = height;

            let itemManager = g_ItemManager;
            if !itemManager.is_null() {
                (*itemManager).Spawn(
                    addr_of!(offset) as *const AnmFloat3View,
                    itemIndex as i32 + 1,
                    0xffffffffu32,
                    -1.5707964f32,
                    2.2f32,
                );
            }

            let angleBits = (*rng).GetRandomU32();
            let mut angleRandom = angleBits as f32;
            angleRandom = angleRandom * 4.656612873077393e-10f32 - 1.0f32;
            angle = EnemyWrapAngle(angleRandom * 0.7853982f32 + angle + 1.5707964f32);

            i += 1;
        }
    }

    // Clear the eleven counts and the following opaque word, not the radii.
    core::ptr::write_bytes((*scatter).countsByKind.as_mut_ptr(), 0, 11);
    (*scatter).unknown030 = 0;
}

// EnemyEclDispatcher.cpp: EnemyDropItemCounts (static)
unsafe fn EnemyDropItemCounts(itemDropBlock: *mut i32, position: *const PlayerFloat3) {
    let scatter = itemDropBlock as *mut EnemyItemDropCountRadiusView;
    if (*scatter).mainItemType > 0 {
        let itemManager = g_ItemManager;
        if !itemManager.is_null() {
            (*itemManager).Spawn(
                position as *const AnmFloat3View,
                (*scatter).mainItemType,
                u32::MAX,
                -1.5707964f32,
                2.2f32,
            );
        }
    }
    EnemyDropItemCountsCore(position, itemDropBlock);
    (*scatter).mainItemType = 0;
}

// EnemyEclDispatcher.cpp: EnemyAbsoluteFloat (static)
#[allow(dead_code)]
fn EnemyAbsoluteFloat(value: f32) -> f32 {
    if value < 0.0f32 {
        -value
    } else {
        value
    }
}

// Target 0x0044BC70-0x0044BCCD wraps one angle into the signed-pi interval.
pub fn EnemyWrapAngle(angle: f32) -> f32 {
    let mut angle = angle;
    let mut i: i32 = 0;
    while angle > 3.1415927f32 {
        angle -= 6.2831855f32;
        let old = i;
        i += 1;
        if old > 32 {
            break;
        }
    }
    while angle < -3.1415927f32 {
        angle += 6.2831855f32;
        let old = i;
        i += 1;
        if old > 32 {
            break;
        }
    }
    angle
}

// ===========================================================================
// EnemyRuntimeView ECL argument helpers
// ===========================================================================

impl EnemyRuntimeView {
    // EnemyEclDispatcher.cpp: EnemyRuntimeView::ReadIntArgument
    pub fn ReadIntArgument(&mut self, index: i32) -> i32 {
        unsafe {
            let host = self.owner as *mut EclVmHost;
            if host.is_null() {
                return 0;
            }
            let context = (*host).activeContext;
            if context.is_null() {
                return 0;
            }
            (*context).ReadInt(index as u32)
        }
    }

    // EnemyEclDispatcher.cpp: EnemyRuntimeView::ResolveIntArgument
    pub fn ResolveIntArgument(&mut self, index: i32) -> *mut i32 {
        unsafe {
            let owner = self.owner;
            if owner.is_null() {
                return null_mut();
            }
            let context = (*owner).activeEclContext as *mut EclVmContext;
            if context.is_null() {
                return null_mut();
            }
            (*context).ResolveInt(index as u32)
        }
    }

    // EnemyEclDispatcher.cpp: EnemyRuntimeView::ReadFloatArgument
    pub fn ReadFloatArgument(&mut self, index: i32) -> f32 {
        unsafe {
            let host = self.owner as *mut EclVmHost;
            if host.is_null() {
                return 0.0f32;
            }
            let context = (*host).activeContext;
            if context.is_null() {
                return 0.0f32;
            }
            (*context).ReadFloat(index as u32)
        }
    }

    // EnemyEclDispatcher.cpp: EnemyRuntimeView::ResolveFloatArgument
    pub fn ResolveFloatArgument(&mut self, index: i32) -> *mut f32 {
        unsafe {
            let host = self.owner as *mut EclVmHost;
            if host.is_null() {
                return null_mut();
            }
            let context = (*host).activeContext;
            if context.is_null() {
                return null_mut();
            }
            (*context).ResolveFloat(index as u32)
        }
    }

    // EnemyEclDispatcher.cpp: EnemyRuntimeView::ReadRawIntArgument
    pub fn ReadRawIntArgument(&mut self, index: i32, rawValue: i32) -> i32 {
        unsafe {
            let host = self.owner as *mut EclVmHost;
            if host.is_null() {
                return rawValue;
            }
            let context = (*host).activeContext;
            if context.is_null() {
                return rawValue;
            }
            (*context).ReadIntValue(index as u32, rawValue)
        }
    }

    // EnemyEclDispatcher.cpp: EnemyRuntimeView::ReadRawFloatArgument
    pub fn ReadRawFloatArgument(&mut self, index: i32, rawValue: f32) -> f32 {
        unsafe {
            let host = self.owner as *mut EclVmHost;
            if host.is_null() {
                return rawValue;
            }
            let context = (*host).activeContext;
            if context.is_null() {
                return rawValue;
            }
            EclVmContext::ReadFloatValue(context, index as u32, rawValue)
        }
    }
}

// ===========================================================================
// Dispatcher scaffolding (opcodes, helpers)
// ===========================================================================

// Enemy-specific ECL opcodes (0x100..0x1B4) dispatched from EclVm::Run.
pub const ECL_ENEMY_CREATE: i16 = 0x100;
pub const ECL_ENEMY_CREATE_ABS: i16 = 0x101;
pub const ECL_ANM_SELECT: i16 = 0x102;
pub const ECL_ANM_SET_SLOT: i16 = 0x103;
pub const ECL_ENEMY_CREATE_MIRRORED: i16 = 0x104;
pub const ECL_ENEMY_CREATE_ABS_MIRRORED: i16 = 0x105;
pub const ECL_ANM_SET_MAIN: i16 = 0x106;
pub const ECL_ANM_SPAWN_FRONT_AT: i16 = 0x107;
pub const ECL_ANM_SPAWN_FRONT: i16 = 0x108;
pub const ECL_ENEMY_CREATE_NO_BOSS: i16 = 0x109;
pub const ECL_ENEMY_CREATE_ABS_NO_BOSS: i16 = 0x10a;
pub const ECL_ENEMY_CREATE_MIRRORED_NO_BOSS: i16 = 0x10b;
pub const ECL_ENEMY_CREATE_ABS_MIRRORED_NO_BOSS: i16 = 0x10c;
pub const ECL_ANM_SET_SLOT_ALT: i16 = 0x10d;
pub const ECL_ENEMY_CREATE_3D: i16 = 0x10e;
pub const ECL_ENEMY_CREATE_3D_NO_BOSS: i16 = 0x10f;
pub const ECL_ANM_SPAWN_BACK_AT: i16 = 0x110;
pub const ECL_ANM_SPAWN_FRONT_ROTATED: i16 = 0x111;

pub const ECL_MOVE_POS_ABS: i16 = 0x118;
pub const ECL_MOVE_POS_TIME_ABS: i16 = 0x119;
pub const ECL_MOVE_POS_REL: i16 = 0x11a;
pub const ECL_MOVE_POS_TIME_REL: i16 = 0x11b;
pub const ECL_MOVE_VEL_ABS: i16 = 0x11c;
pub const ECL_MOVE_VEL_TIME_ABS: i16 = 0x11d;
pub const ECL_MOVE_VEL_REL: i16 = 0x11e;
pub const ECL_MOVE_VEL_TIME_REL: i16 = 0x11f;
pub const ECL_MOVE_ORBIT_ABS: i16 = 0x120;
pub const ECL_MOVE_ORBIT_TIME_ABS: i16 = 0x121;
pub const ECL_MOVE_ORBIT_REL: i16 = 0x122;
pub const ECL_MOVE_ORBIT_TIME_REL: i16 = 0x123;
pub const ECL_MOVE_RAND_ABS: i16 = 0x124;
pub const ECL_MOVE_RAND_REL: i16 = 0x125;
pub const ECL_MOVE_TO_BOSS_ABS: i16 = 0x126;
pub const ECL_MOVE_TO_BOSS_REL: i16 = 0x127;
pub const ECL_MOVE_ADD_ABS: i16 = 0x128;
pub const ECL_MOVE_ADD_REL: i16 = 0x129;
pub const ECL_MOVE_ORIGIN_ABS: i16 = 0x12a;
pub const ECL_MOVE_ORIGIN_REL: i16 = 0x12b;

pub const ECL_SET_HITBOX: i16 = 0x140;
pub const ECL_SET_CONTACT_BOX: i16 = 0x141;
pub const ECL_FLAGS_SET: i16 = 0x142;
pub const ECL_FLAGS_CLEAR: i16 = 0x143;
pub const ECL_SET_BOUNDS: i16 = 0x144;
pub const ECL_CLEAR_BOUNDS: i16 = 0x145;
pub const ECL_DROP_CLEAR_EXTRA: i16 = 0x146;
pub const ECL_DROP_ADD_EXTRA: i16 = 0x147;
pub const ECL_DROP_SET_SPREAD: i16 = 0x148;
pub const ECL_DROP_FLUSH: i16 = 0x149;
pub const ECL_DROP_SET_MAIN: i16 = 0x14a;
pub const ECL_SET_LIFE: i16 = 0x14b;
pub const ECL_SET_BOSS: i16 = 0x14c;
pub const ECL_RESET_TIMER: i16 = 0x14d;
pub const ECL_BIND_INTERRUPT: i16 = 0x14e;
pub const ECL_SET_INVULN_TIMER: i16 = 0x14f;
pub const ECL_PLAY_SOUND: i16 = 0x150;
pub const ECL_SCREEN_EFFECT: i16 = 0x151;
pub const ECL_STAGE_CLEAR_BONUS: i16 = 0x152;
pub const ECL_WAIT_DIALOGUE: i16 = 0x153;
pub const ECL_WAIT_BOSS_CLEAR: i16 = 0x154;
pub const ECL_SET_INTERRUPT_CURSOR: i16 = 0x155;
pub const ECL_SPELL_START: i16 = 0x156;
pub const ECL_SPELL_END: i16 = 0x157;
pub const ECL_SCORE_SET_MODE: i16 = 0x158;
pub const ECL_KILL_ALL_ENEMIES: i16 = 0x159;
pub const ECL_SET_SHOOT_RANGE: i16 = 0x15a;
pub const ECL_SET_LIFE_MARKER: i16 = 0x15b;
pub const ECL_SPELL_START_ALT: i16 = 0x15c;
pub const ECL_RANK_SELECT_F3: i16 = 0x15d;
pub const ECL_RANK_SELECT_F5: i16 = 0x15e;
pub const ECL_RANK_LERP_F: i16 = 0x15f;
pub const ECL_RANK_SELECT_I3: i16 = 0x160;
pub const ECL_RANK_SELECT_I5: i16 = 0x161;
pub const ECL_RANK_LERP_I: i16 = 0x162;
pub const ECL_DIFF_SELECT_I: i16 = 0x163;
pub const ECL_DIFF_SELECT_F: i16 = 0x164;
pub const ECL_SPELL_START_DIFF: i16 = 0x165;
pub const ECL_SPELL_START_DIFF_M1: i16 = 0x166;
pub const ECL_SPELL_START_DIFF_M2: i16 = 0x167;
pub const ECL_FRONT_SET_STATE: i16 = 0x168;
pub const ECL_SET_CONTACT_TIMER: i16 = 0x169;
pub const ECL_SPELL_MARK_FLAG: i16 = 0x16a;
pub const ECL_SPELL_STOP_ANIM: i16 = 0x16b;
pub const ECL_SET_FLAG_19: i16 = 0x16c;
pub const ECL_LASER_MARK_ELIGIBLE: i16 = 0x16d;
pub const ECL_SET_COVERED_SCRIPT: i16 = 0x16e;
pub const ECL_SET_GAME_SPEED: i16 = 0x16f;
pub const ECL_WAIT_BY_DIFF: i16 = 0x170;

pub const ECL_SHOOTER_RESET: i16 = 0x190;
pub const ECL_SHOOTER_FIRE: i16 = 0x191;
pub const ECL_SHOOTER_TYPE: i16 = 0x192;
pub const ECL_SHOOTER_OFFSET: i16 = 0x193;
pub const ECL_SHOOTER_ANGLE: i16 = 0x194;
pub const ECL_SHOOTER_SPEED: i16 = 0x195;
pub const ECL_SHOOTER_COUNT: i16 = 0x196;
pub const ECL_SHOOTER_AIM: i16 = 0x197;
pub const ECL_SHOOTER_SOUND: i16 = 0x198;
pub const ECL_SHOOTER_EX: i16 = 0x199;
pub const ECL_CLEAR_BULLETS_TO_ITEMS: i16 = 0x19a;
pub const ECL_SHOOTER_COPY: i16 = 0x19b;
pub const ECL_LASER_LINE: i16 = 0x19c;
pub const ECL_LASER_BEAM: i16 = 0x19d;
pub const ECL_LASER_SET_POS: i16 = 0x19e;
pub const ECL_LASER_SET_VEC: i16 = 0x19f;
pub const ECL_LASER_SET_F48: i16 = 0x1a0;
pub const ECL_LASER_SET_F44: i16 = 0x1a1;
pub const ECL_LASER_SET_F3C: i16 = 0x1a2;
pub const ECL_LASER_SET_F440: i16 = 0x1a3;
pub const ECL_CLEAR_RADIUS_ITEMS: i16 = 0x1a4;
pub const ECL_CLEAR_RADIUS: i16 = 0x1a5;
pub const ECL_SHOOTER_SPEED_RANK3: i16 = 0x1a6;
pub const ECL_SHOOTER_SPEED_RANK5: i16 = 0x1a7;
pub const ECL_SHOOTER_SPEED_RANK_LERP: i16 = 0x1a8;
pub const ECL_SHOOTER_COUNT_RANK3: i16 = 0x1a9;
pub const ECL_SHOOTER_COUNT_RANK5: i16 = 0x1aa;
pub const ECL_SHOOTER_COUNT_RANK_LERP: i16 = 0x1ab;
pub const ECL_LASER_LINE_UNFLAGGED: i16 = 0x1ac;
pub const ECL_LASER_BEAM_UNFLAGGED: i16 = 0x1ad;
pub const ECL_ANGLE_TO_PLAYER: i16 = 0x1ae;
pub const ECL_LASER_LINE_EX: i16 = 0x1af;
pub const ECL_LASER_BEAM_EX: i16 = 0x1b0;
pub const ECL_LASER_LINE_EX_UNFLAGGED: i16 = 0x1b1;
pub const ECL_LASER_BEAM_EX_UNFLAGGED: i16 = 0x1b2;
pub const ECL_SHOOTER_SPEED_DIFF: i16 = 0x1b3;
pub const ECL_SHOOTER_COUNT_DIFF: i16 = 0x1b4;

// EnemyRuntimeView flags read or changed by these ECL commands.
pub const ENEMY_FLAG_INTANGIBLE: u32 = 0x10;
pub const ENEMY_FLAG_LIMITED: u32 = 0x200;
pub const ENEMY_FLAG_MIRRORED: u32 = 0x800;
pub const ENEMY_FLAG_FACES: u32 = 0x1000;
pub const ENEMY_FLAG_BOSS: u32 = 0x8000;
pub const ENEMY_FLAG_UNSCROLLED: u32 = 0x40000;

// Keep the double literal: motion operands use a strict greater-than test.
const UNSET_MOTION_COMPONENT: f64 = -999999.0;

#[inline]
unsafe fn EnemyPatternAtRuntimeIndex(
    runtime: *mut EnemyRuntimeView,
    patternIndex: i32,
) -> *mut EnemyBulletPatternView {
    (*runtime)
        .bulletPatterns
        .as_mut_ptr()
        .wrapping_offset(patternIndex as isize)
}

#[inline]
unsafe fn EnemyPatternFieldsAt(
    runtime: *mut EnemyRuntimeView,
    patternIndex: i32,
) -> *mut crate::Enemy::EnemyBulletPatternFieldsView {
    let pattern = EnemyPatternAtRuntimeIndex(runtime, patternIndex);
    addr_of_mut!((*pattern).fields)
}

#[inline]
unsafe fn EnemyPatternOffsetAtRuntimeIndex(
    runtime: *mut EnemyRuntimeView,
    patternIndex: i32,
) -> *mut PlayerFloat3 {
    (*runtime)
        .bulletPatternOffsets
        .as_mut_ptr()
        .wrapping_offset(patternIndex as isize)
}

#[inline]
unsafe fn EnemyManagedVmIdAt(
    slots: *mut EnemyManagedVmIdSlotsView,
    index: i32,
) -> *mut AnmVmIdView {
    let base = addr_of_mut!((*slots).views) as *mut EnemyManagedVmIdSlotView;
    base.wrapping_offset(index as isize) as *mut AnmVmIdView
}

#[inline]
unsafe fn EnemySpawnScalarWordAt(
    instruction: *const EnemyEclInstructionView,
    index: i32,
) -> *const EclVmScalar {
    (instruction as *const u8)
        .wrapping_add(0x10)
        .wrapping_add((index as u32 as usize).wrapping_mul(4))
        as *const EclVmScalar
}

#[inline]
unsafe fn GetDispatcherAnimation(file: i32) -> *mut AnmLoadedView {
    let manager = g_EnemyManager;
    if manager.is_null() {
        return null_mut();
    }
    let slots = addr_of_mut!((*manager).effectResources) as *mut *mut AnmLoadedView;
    *slots.wrapping_offset(file as isize)
}

#[inline]
unsafe fn SetDispatcherDropSpread(
    drops: &mut EnemyItemDropCountRadiusView,
    width: f32,
    height: f32,
) {
    drops.radiusX = width;
    drops.radiusY = height;
}

#[inline]
unsafe fn ReadDispatchHostInt(host: *mut EclVmHost, index: i32) -> i32 {
    if host.is_null() {
        return 0;
    }
    let context = (*host).activeContext;
    if context.is_null() {
        return 0;
    }
    (*context).ReadInt(index as u32)
}

#[inline]
unsafe fn ReadDispatcherInt(runtime: *mut EnemyRuntimeView, index: i32) -> i32 {
    (*runtime).ReadIntArgument(index)
}

#[inline]
unsafe fn SetDispatcherGaugeMarker(
    gui: *mut GuiView,
    index: i32,
    full: i32,
    amount: f32,
    color: i32,
) {
    if gui.is_null() {
        return;
    }
    let marker = (*gui)
        .bossGaugeValues
        .as_mut_ptr()
        .wrapping_offset(index as isize) as *mut GuiBossGaugeValueView;
    (*marker).color = color as u32;
    (*marker).value = amount / (full as f32);
}

#[inline]
unsafe fn ApplyDispatcherLaserVector(laser: *mut Laser, value: PlayerFloat3) {
    EnemySetLaserPosition(laser as *mut EnemyLaserNodeView, &value as *const PlayerFloat3);
}

#[inline]
unsafe fn EnemyStoreResolvedInt(runtime: *mut EnemyRuntimeView, index: i32, value: i32) {
    let destination = (*runtime).ResolveIntArgument(index);
    if !destination.is_null() {
        *destination = value;
    }
}

#[inline]
unsafe fn EnemyStoreResolvedFloat(runtime: *mut EnemyRuntimeView, index: i32, value: f32) {
    let destination = (*runtime).ResolveFloatArgument(index);
    if !destination.is_null() {
        *destination = value;
    }
}

#[inline]
unsafe fn EnemyWorldPositionAnm(runtime: *mut EnemyRuntimeView) -> AnmFloat3View {
    let p = &(*runtime).worldMotion.position;
    AnmFloat3View::from_xyz(p.x, p.y, p.z)
}

#[inline]
unsafe fn EnemyWorldPositionPtr(runtime: *mut EnemyRuntimeView) -> *const AnmFloat3View {
    addr_of!((*runtime).worldMotion.position) as *const AnmFloat3View
}

#[inline]
unsafe fn EnemySpecialBossPosition() -> *const PlayerFloat3 {
    let manager = g_EnemyManager;
    if manager.is_null() {
        return core::ptr::null();
    }
    let slot = (*manager).specialEnemySlots[0];
    if slot.is_null() {
        return core::ptr::null();
    }
    addr_of!((*slot).runtime.worldMotion.position)
}

#[inline]
unsafe fn SubtractWait(owner: *mut EnemyFullObjectView, wait: f32) {
    if owner.is_null() {
        return;
    }
    let context = (*owner).activeEclContext;
    if context.is_null() {
        return;
    }
    let time = (*context).currentTime() - wait;
    (*context).set_currentTime(time);
}

#[inline]
fn OperandRange(low: f32, high: f32) -> f32 {
    high - low
}

#[inline]
fn SquaredLength(x: f32, y: f32) -> f32 {
    x * x + y * y
}

#[inline]
fn DistanceSquared(a: &PlayerFloat3, b: &PlayerFloat3) -> f32 {
    SquaredLength(a.x - b.x, a.y - b.y)
}

#[inline]
unsafe fn EnemyManagerSpecialBossPresent() -> bool {
    let manager = g_EnemyManager;
    !manager.is_null() && !(*manager).specialEnemySlots[0].is_null()
}

// ===========================================================================
// EnemyRuntimeView::DispatchEclInstruction (target 0x0040E770)
// ===========================================================================

impl EnemyRuntimeView {
    pub fn DispatchEclInstruction(&mut self) -> i32 {
        unsafe {
            let this = self as *mut EnemyRuntimeView;
            let owner = (*this).owner;
            if owner.is_null() {
                return 0;
            }
            let context = (*owner).activeEclContext;
            if context.is_null() {
                return 0;
            }
            let instruction = (*context).currentInstruction;
            if instruction.is_null() {
                return 0;
            }
            let opcode = (*instruction).opcode;
            let runtimeFlags = addr_of_mut!((*this).flags);

            match opcode {
                // ---------------------------------------------------------
                // Enemy spawning (0x100..0x10f)
                // ---------------------------------------------------------
                ECL_ENEMY_CREATE_NO_BOSS | ECL_ENEMY_CREATE => {
                    if opcode == ECL_ENEMY_CREATE_NO_BOSS && EnemyManagerSpecialBossPresent() {
                        return 0;
                    }
                    let spawnOps = addr_of!((*instruction).operands.spawnOperands);
                    let first_numeric_word = ((((*spawnOps).inlineNameByteCount as u32)
                        .wrapping_add(4u32)) as i32)
                        / 4;
                    let mut spawn = EnemySpawnRequestView::default();
                    if ((*this).flags & ENEMY_FLAG_UNSCROLLED) == 0 {
                        let x = (*this).worldMotion.position.x;
                        let vx = (*this).ReadRawFloatArgument(
                            1,
                            (*EnemySpawnScalarWordAt(instruction, first_numeric_word)).real,
                        );
                        spawn.position.x = x + vx;
                        let y = (*this).worldMotion.position.y;
                        let vy = (*this).ReadRawFloatArgument(
                            2,
                            (*EnemySpawnScalarWordAt(instruction, first_numeric_word + 1)).real,
                        );
                        spawn.position.y = y + vy;
                    } else {
                        let x = (*this).worldMotion.position.x;
                        let mut world = PlayerFloat3::new();
                        let vx = (*this).ReadRawFloatArgument(
                            1,
                            (*EnemySpawnScalarWordAt(instruction, first_numeric_word)).real,
                        );
                        world.x = x + vx;
                        let y = (*this).worldMotion.position.y;
                        let vy = (*this).ReadRawFloatArgument(
                            2,
                            (*EnemySpawnScalarWordAt(instruction, first_numeric_word + 1)).real,
                        );
                        world.y = y + vy;
                        world.z = (*this).worldMotion.position.z;
                        EnemyPrepareProjection(addr_of_mut!(g_MainSupervisorView), 0);
                        D3DXVec3Project(
                            &mut spawn.position as *mut PlayerFloat3,
                            &world as *const PlayerFloat3,
                            core::ptr::addr_of!(crate::StageCameraDefaults::g_StagePublishedCamera.viewport),
                            core::ptr::addr_of!(crate::StageCameraDefaults::g_StagePublishedCamera.projectionMatrix),
                            core::ptr::addr_of!(crate::StageCameraDefaults::g_StagePublishedCamera.viewMatrix),
                            addr_of!(g_EnemyWorldMatrix),
                        );
                        spawn.position.x -= 224.0f32;
                        spawn.position.z = 0.0f32;
                        spawn.position.y -= 16.0f32;
                    }
                    spawn.life = (*this).ReadRawIntArgument(
                        3,
                        (*EnemySpawnScalarWordAt(instruction, first_numeric_word + 2)).integer,
                    );
                    spawn.scoreReward = (*this).ReadRawIntArgument(
                        4,
                        (*EnemySpawnScalarWordAt(instruction, first_numeric_word + 3)).integer,
                    );
                    spawn.itemDropType = (*this).ReadRawIntArgument(
                        5,
                        (*EnemySpawnScalarWordAt(instruction, first_numeric_word + 4)).integer,
                    );
                    spawn.eclVariables = (*this).eclVariables;
                    crate::Enemy::EnemySpawn(
                        g_EnemyManager,
                        addr_of!((*spawnOps).subroutineName) as *const u8,
                        &spawn as *const EnemySpawnRequestView,
                    );
                    return 0;
                }
                ECL_ENEMY_CREATE_ABS_NO_BOSS | ECL_ENEMY_CREATE_ABS => {
                    if opcode == ECL_ENEMY_CREATE_ABS_NO_BOSS && EnemyManagerSpecialBossPresent()
                    {
                        return 0;
                    }
                    let spawnOps = addr_of!((*instruction).operands.spawnOperands);
                    let first_numeric_word = ((((*spawnOps).inlineNameByteCount as u32)
                        .wrapping_add(4u32)) as i32)
                        / 4;
                    let mut spawn = EnemySpawnRequestView::default();
                    spawn.position.x = (*this).ReadRawFloatArgument(
                        1,
                        (*EnemySpawnScalarWordAt(instruction, first_numeric_word)).real,
                    );
                    spawn.position.y = (*this).ReadRawFloatArgument(
                        2,
                        (*EnemySpawnScalarWordAt(instruction, first_numeric_word + 1)).real,
                    );
                    spawn.life = (*this).ReadRawIntArgument(
                        3,
                        (*EnemySpawnScalarWordAt(instruction, first_numeric_word + 2)).integer,
                    );
                    spawn.scoreReward = (*this).ReadRawIntArgument(
                        4,
                        (*EnemySpawnScalarWordAt(instruction, first_numeric_word + 3)).integer,
                    );
                    spawn.itemDropType = (*this).ReadRawIntArgument(
                        5,
                        (*EnemySpawnScalarWordAt(instruction, first_numeric_word + 4)).integer,
                    );
                    spawn.eclVariables = (*this).eclVariables;
                    crate::Enemy::EnemySpawn(
                        g_EnemyManager,
                        addr_of!((*spawnOps).subroutineName) as *const u8,
                        &spawn as *const EnemySpawnRequestView,
                    );
                    return 0;
                }
                ECL_ENEMY_CREATE_3D_NO_BOSS | ECL_ENEMY_CREATE_3D => {
                    if opcode == ECL_ENEMY_CREATE_3D_NO_BOSS && EnemyManagerSpecialBossPresent() {
                        return 0;
                    }
                    let spawnOps = addr_of!((*instruction).operands.spawnOperands);
                    let first_numeric_word = ((((*spawnOps).inlineNameByteCount as u32)
                        .wrapping_add(4u32)) as i32)
                        / 4;
                    let mut spawn = EnemySpawnRequestView::default();
                    let publishedPos = crate::StageCameraDefaults::g_StagePublishedCamera.position;
        let globalOffset = PlayerFloat3::from_xyz(publishedPos.x, publishedPos.y, publishedPos.z);
                    spawn.position.x = (*this).ReadRawFloatArgument(
                        1,
                        (*EnemySpawnScalarWordAt(instruction, first_numeric_word)).real,
                    ) + globalOffset.x;
                    spawn.position.y = (*this).ReadRawFloatArgument(
                        2,
                        (*EnemySpawnScalarWordAt(instruction, first_numeric_word + 1)).real,
                    ) + globalOffset.y;
                    spawn.position.z = (*this).ReadRawFloatArgument(
                        3,
                        (*EnemySpawnScalarWordAt(instruction, first_numeric_word + 2)).real,
                    );
                    spawn.life = (*this).ReadRawIntArgument(
                        4,
                        (*EnemySpawnScalarWordAt(instruction, first_numeric_word + 3)).integer,
                    );
                    spawn.scoreReward = (*this).ReadRawIntArgument(
                        5,
                        (*EnemySpawnScalarWordAt(instruction, first_numeric_word + 4)).integer,
                    );
                    spawn.itemDropType = (*this).ReadRawIntArgument(
                        6,
                        (*EnemySpawnScalarWordAt(instruction, first_numeric_word + 5)).integer,
                    );
                    spawn.eclVariables = (*this).eclVariables;
                    spawn.setFlag40000 |= 1;
                    crate::Enemy::EnemySpawn(
                        g_EnemyManager,
                        addr_of!((*spawnOps).subroutineName) as *const u8,
                        &spawn as *const EnemySpawnRequestView,
                    );
                    return 0;
                }
                ECL_ENEMY_CREATE_MIRRORED_NO_BOSS | ECL_ENEMY_CREATE_MIRRORED => {
                    if opcode == ECL_ENEMY_CREATE_MIRRORED_NO_BOSS
                        && EnemyManagerSpecialBossPresent()
                    {
                        return 0;
                    }
                    let spawnOps = addr_of!((*instruction).operands.spawnOperands);
                    let first_numeric_word = ((((*spawnOps).inlineNameByteCount as u32)
                        .wrapping_add(4u32)) as i32)
                        / 4;
                    let mut spawn = EnemySpawnRequestView::default();
                    let x = (*this).worldMotion.position.x;
                    let vx = (*this).ReadRawFloatArgument(
                        1,
                        (*EnemySpawnScalarWordAt(instruction, first_numeric_word)).real,
                    );
                    spawn.position.x = x + vx;
                    let y = (*this).worldMotion.position.y;
                    let vy = (*this).ReadRawFloatArgument(
                        2,
                        (*EnemySpawnScalarWordAt(instruction, first_numeric_word + 1)).real,
                    );
                    spawn.position.y = y + vy;
                    spawn.life = (*this).ReadRawIntArgument(
                        3,
                        (*EnemySpawnScalarWordAt(instruction, first_numeric_word + 2)).integer,
                    );
                    spawn.scoreReward = (*this).ReadRawIntArgument(
                        4,
                        (*EnemySpawnScalarWordAt(instruction, first_numeric_word + 3)).integer,
                    );
                    spawn.itemDropType = (*this).ReadRawIntArgument(
                        5,
                        (*EnemySpawnScalarWordAt(instruction, first_numeric_word + 4)).integer,
                    );
                    spawn.eclVariables = (*this).eclVariables;
                    spawn.setFlag0800 = 1;
                    crate::Enemy::EnemySpawn(
                        g_EnemyManager,
                        addr_of!((*spawnOps).subroutineName) as *const u8,
                        &spawn as *const EnemySpawnRequestView,
                    );
                    return 0;
                }
                ECL_ENEMY_CREATE_ABS_MIRRORED_NO_BOSS | ECL_ENEMY_CREATE_ABS_MIRRORED => {
                    if opcode == ECL_ENEMY_CREATE_ABS_MIRRORED_NO_BOSS
                        && EnemyManagerSpecialBossPresent()
                    {
                        return 0;
                    }
                    let spawnOps = addr_of!((*instruction).operands.spawnOperands);
                    let first_numeric_word = ((((*spawnOps).inlineNameByteCount as u32)
                        .wrapping_add(4u32)) as i32)
                        / 4;
                    let mut spawn = EnemySpawnRequestView::default();
                    spawn.position.x = (*this).ReadRawFloatArgument(
                        1,
                        (*EnemySpawnScalarWordAt(instruction, first_numeric_word)).real,
                    );
                    spawn.position.y = (*this).ReadRawFloatArgument(
                        2,
                        (*EnemySpawnScalarWordAt(instruction, first_numeric_word + 1)).real,
                    );
                    spawn.life = (*this).ReadRawIntArgument(
                        3,
                        (*EnemySpawnScalarWordAt(instruction, first_numeric_word + 2)).integer,
                    );
                    spawn.scoreReward = (*this).ReadRawIntArgument(
                        4,
                        (*EnemySpawnScalarWordAt(instruction, first_numeric_word + 3)).integer,
                    );
                    spawn.itemDropType = (*this).ReadRawIntArgument(
                        5,
                        (*EnemySpawnScalarWordAt(instruction, first_numeric_word + 4)).integer,
                    );
                    spawn.eclVariables = (*this).eclVariables;
                    spawn.setFlag0800 = 1;
                    crate::Enemy::EnemySpawn(
                        g_EnemyManager,
                        addr_of!((*spawnOps).subroutineName) as *const u8,
                        &spawn as *const EnemySpawnRequestView,
                    );
                    return 0;
                }

                // ---------------------------------------------------------
                // Animations & visual effects (0x102..0x111)
                // ---------------------------------------------------------
                ECL_ANM_SELECT => {
                    (*this).selectedAnmResourceIndex = ReadDispatcherInt(this, 0);
                    return 0;
                }
                ECL_ANM_SET_SLOT => {
                    let slot = ReadDispatcherInt(this, 0);
                    let script = ReadDispatcherInt(this, 1);
                    let slots = addr_of_mut!((*this).managedVmIds);
                    (*EnemyManagedVmIdAt(slots, slot)).Release();
                    if script < 0 {
                        return 0;
                    }
                    let resource = GetDispatcherAnimation((*this).selectedAnmResourceIndex);
                    if resource.is_null() {
                        return 0;
                    }
                    *EnemyManagedVmIdAt(slots, slot) =
                        (*resource).CreateVmVariant2(ReadDispatcherInt(this, 1), 5);
                    if slot == 0 {
                        (*this).primaryAnmScriptIndex = ReadDispatcherInt(this, 1);
                        (*this).primaryAnmResourceIndex = (*this).selectedAnmResourceIndex;
                    }
                    let vm = (*EnemyManagedVmIdAt(slots, slot)).GetVm();
                    if slot == 0 && !vm.is_null() {
                        (*this).visibilityExtentX = (*vm).spriteHeight * (*vm).scaleY;
                        (*this).visibilityExtentY = (*vm).spriteWidth * (*vm).scaleX;
                    }
                    if ((*this).flags & ENEMY_FLAG_INTANGIBLE) != 0 {
                        (*EnemyManagedVmIdAt(slots, slot)).ClearFlag2();
                    }
                    return 0;
                }
                ECL_ANM_SPAWN_FRONT_AT => {
                    let file = ReadDispatcherInt(this, 0);
                    let resource = GetDispatcherAnimation(file);
                    if resource.is_null() {
                        return 0;
                    }
                    let mut handle = (*resource).CreateVmVariant2(ReadDispatcherInt(this, 1), 6);
                    let vm = handle.GetVm();
                    if !vm.is_null() {
                        if ((*this).flags & ENEMY_FLAG_UNSCROLLED) == 0 {
                            let published = crate::EclWorldAnchor::PublishEclWorldAnchor(
                                EnemyWorldPositionPtr(this),
                            );
                            (*vm).positionOffset = *published;
                        } else {
                            (*vm).positionOffset = EnemyWorldPositionAnm(this);
                        }
                    }
                    return 0;
                }
                ECL_ANM_SPAWN_BACK_AT => {
                    let file = ReadDispatcherInt(this, 0);
                    let resource = GetDispatcherAnimation(file);
                    if resource.is_null() {
                        return 0;
                    }
                    let mut handle = (*resource).CreateVmVariant0(ReadDispatcherInt(this, 1), 6);
                    let vm = handle.GetVm();
                    if !vm.is_null() {
                        if ((*this).flags & ENEMY_FLAG_UNSCROLLED) == 0 {
                            let published = crate::EclWorldAnchor::PublishEclWorldAnchor(
                                EnemyWorldPositionPtr(this),
                            );
                            (*vm).positionOffset = *published;
                        } else {
                            (*vm).positionOffset = EnemyWorldPositionAnm(this);
                        }
                    }
                    return 0;
                }
                ECL_ANM_SPAWN_FRONT => {
                    let file = ReadDispatcherInt(this, 0);
                    let resource = GetDispatcherAnimation(file);
                    if !resource.is_null() {
                        (*resource).CreateVmVariant2(ReadDispatcherInt(this, 1), 6);
                    }
                    return 0;
                }
                ECL_ANM_SPAWN_FRONT_ROTATED => {
                    let file = ReadDispatcherInt(this, 0);
                    let resource = GetDispatcherAnimation(file);
                    if resource.is_null() {
                        return 0;
                    }
                    let mut handle = (*resource).CreateVmVariant2(ReadDispatcherInt(this, 1), 6);
                    let vm = handle.GetVm();
                    if !vm.is_null() {
                        if ((*this).flags & ENEMY_FLAG_UNSCROLLED) == 0 {
                            let published = crate::EclWorldAnchor::PublishEclWorldAnchor(
                                EnemyWorldPositionPtr(this),
                            );
                            (*vm).positionOffset = *published;
                        } else {
                            (*vm).positionOffset = EnemyWorldPositionAnm(this);
                        }
                        (*vm).rotation.z = (*this).ReadFloatArgument(2);
                        (*vm).flags35C |= 4u32;
                    }
                    return 0;
                }
                ECL_ANM_SET_MAIN => {
                    let slot = ReadDispatcherInt(this, 0);
                    let script = ReadDispatcherInt(this, 1);
                    let slots = addr_of_mut!((*this).managedVmIds);
                    (*EnemyManagedVmIdAt(slots, slot)).Release();
                    let resource = GetDispatcherAnimation((*this).selectedAnmResourceIndex);
                    if resource.is_null() {
                        return 0;
                    }
                    *EnemyManagedVmIdAt(slots, slot) =
                        (*resource).CreateVmVariant2(script, 5);
                    let vm = (*EnemyManagedVmIdAt(slots, slot)).GetVm();
                    if slot == 0 && !vm.is_null() {
                        (*this).visibilityExtentX = (*vm).spriteHeight * (*vm).scaleY;
                        (*this).visibilityExtentY = (*vm).spriteWidth * (*vm).scaleX;
                    }
                    if ((*this).flags & ENEMY_FLAG_INTANGIBLE) != 0 {
                        (*EnemyManagedVmIdAt(slots, slot)).ClearFlag2();
                    }
                    if slot == 0 {
                        (*this).flags |= ENEMY_FLAG_FACES;
                        (*this).animationBaseScript = script;
                        (*this).primaryAnmScriptIndex = script;
                        (*this).animationDirection = 0;
                        (*this).primaryAnmResourceIndex = (*this).selectedAnmResourceIndex;
                    }
                    return 0;
                }
                ECL_ANM_SET_SLOT_ALT => {
                    let slot = ReadDispatcherInt(this, 0);
                    let slots = addr_of_mut!((*this).managedVmIds);
                    (*EnemyManagedVmIdAt(slots, slot)).Release();
                    let resource = GetDispatcherAnimation((*this).selectedAnmResourceIndex);
                    if resource.is_null() {
                        return 0;
                    }
                    *EnemyManagedVmIdAt(slots, slot) = (*resource).CreateVmVariant2(
                        (*this).animationBaseScript.wrapping_add(5),
                        5,
                    );
                    let vm = (*EnemyManagedVmIdAt(slots, slot)).GetVm();
                    if slot == 0 && !vm.is_null() {
                        (*this).visibilityExtentX = (*vm).spriteHeight * (*vm).scaleY;
                        (*this).visibilityExtentY = (*vm).spriteWidth * (*vm).scaleX;
                    }
                    if ((*this).flags & ENEMY_FLAG_INTANGIBLE) != 0 {
                        (*EnemyManagedVmIdAt(slots, slot)).ClearFlag2();
                    }
                    return 0;
                }

                // ---------------------------------------------------------
                // Motion & trajectories (0x118..0x12b)
                // ---------------------------------------------------------
                ECL_MOVE_POS_ABS | ECL_MOVE_POS_REL => {
                    let abs = opcode == ECL_MOVE_POS_ABS;
                    let motion = if abs {
                        addr_of_mut!((*this).offsetMotion)
                    } else {
                        addr_of_mut!((*this).baseMotion)
                    };
                    let x = (*this).ReadFloatArgument(0);
                    let y = (*this).ReadFloatArgument(1);
                    if (x as f64) > UNSET_MOTION_COMPONENT {
                        (*motion).position.x = x;
                    }
                    if (y as f64) > UNSET_MOTION_COMPONENT {
                        (*motion).position.y = y;
                    }
                    (*motion).flags &= !1u32;
                    (*this).worldMotion.position.x =
                        (*this).baseMotion.position.x + (*this).offsetMotion.position.x;
                    (*this).worldMotion.position.y =
                        (*this).baseMotion.position.y + (*this).offsetMotion.position.y;
                    (*this).worldMotion.position.z =
                        (*this).baseMotion.position.z + (*this).offsetMotion.position.z;
                    return 0;
                }
                ECL_MOVE_ADD_ABS | ECL_MOVE_ADD_REL => {
                    let abs = opcode == ECL_MOVE_ADD_ABS;
                    let motion = if abs {
                        addr_of_mut!((*this).offsetMotion)
                    } else {
                        addr_of_mut!((*this).baseMotion)
                    };
                    let x = (*this).ReadFloatArgument(0);
                    let y = (*this).ReadFloatArgument(1);
                    let z = (*this).ReadFloatArgument(2);
                    (*motion).position.x += x;
                    (*motion).position.y += y;
                    (*motion).position.z += z;
                    return 0;
                }
                ECL_MOVE_POS_TIME_ABS | ECL_MOVE_POS_TIME_REL => {
                    let abs = opcode == ECL_MOVE_POS_TIME_ABS;
                    let motion = if abs {
                        addr_of_mut!((*this).offsetMotion)
                    } else {
                        addr_of_mut!((*this).baseMotion)
                    };
                    let interp = if abs {
                        addr_of_mut!((*this).positionInterpolation0)
                    } else {
                        addr_of_mut!((*this).positionInterpolation1)
                    };
                    let x = (*this).ReadFloatArgument(2);
                    let y = (*this).ReadFloatArgument(3);
                    (*interp).duration = ReadDispatcherInt(this, 0);
                    let origin = g_EnemyInterpolationOrigin;
                    (*interp).initialTangent = origin;
                    (*interp).finalTangent = origin;
                    (*interp).mode = ReadDispatcherInt(this, 1);
                    (*interp).initial = (*motion).position;
                    let goalX = if (x as f64) > UNSET_MOTION_COMPONENT {
                        x
                    } else {
                        (*motion).position.x
                    };
                    let goalY = if (y as f64) > UNSET_MOTION_COMPONENT {
                        y
                    } else {
                        (*motion).position.y
                    };
                    (*interp).r#final = PlayerFloat3::from_xyz(goalX, goalY, 0.0f32);
                    EnemyInitializePositionInterpolation(interp);
                    (*motion).flags &= !1u32;
                    return 0;
                }
                ECL_MOVE_VEL_ABS | ECL_MOVE_VEL_REL => {
                    let abs = opcode == ECL_MOVE_VEL_ABS;
                    let motion = if abs {
                        addr_of_mut!((*this).offsetMotion)
                    } else {
                        addr_of_mut!((*this).baseMotion)
                    };
                    let mut angle = (*this).ReadFloatArgument(0);
                    let speed = (*this).ReadFloatArgument(1);
                    if (angle as f64) > UNSET_MOTION_COMPONENT {
                        if ((*this).flags & ENEMY_FLAG_MIRRORED) != 0 {
                            angle = EnemyWrapAngle(
                                1.5707964f32 - EnemyWrapAngle(angle - 1.5707964f32),
                            );
                        }
                        EnemySetMotionAngle(motion, angle);
                    }
                    if (speed as f64) > UNSET_MOTION_COMPONENT {
                        (*motion).value18 = speed;
                    }
                    (*motion).flags &= !1u32;
                    return 0;
                }
                ECL_MOVE_VEL_TIME_ABS | ECL_MOVE_VEL_TIME_REL => {
                    let abs = opcode == ECL_MOVE_VEL_TIME_ABS;
                    let motion = if abs {
                        addr_of_mut!((*this).offsetMotion)
                    } else {
                        addr_of_mut!((*this).baseMotion)
                    };
                    let interp = if abs {
                        addr_of_mut!((*this).scalarInterpolation0)
                    } else {
                        addr_of_mut!((*this).scalarInterpolation1)
                    };
                    let angle = (*this).ReadFloatArgument(2);
                    let speed = (*this).ReadFloatArgument(3);
                    (*interp).mode = ReadDispatcherInt(this, 1);
                    let mut goal = EnemyFloat2::new();
                    if (*interp).mode != 7 {
                        let goalAngle = if (angle as f64) > UNSET_MOTION_COMPONENT {
                            if ((*this).flags & ENEMY_FLAG_MIRRORED) != 0 {
                                EnemyWrapAngle(
                                    1.5707964f32 - EnemyWrapAngle(angle - 1.5707964f32),
                                )
                            } else {
                                angle
                            }
                        } else {
                            (*motion).value1C
                        };
                        goal.x = goalAngle;
                        let goalSpeed = if (speed as f64) > UNSET_MOTION_COMPONENT {
                            speed
                        } else {
                            (*motion).value18
                        };
                        goal.y = goalSpeed;
                    } else {
                        goal.x = if (angle as f64) > UNSET_MOTION_COMPONENT {
                            angle
                        } else {
                            0.0f32
                        };
                        goal.y = if (speed as f64) > UNSET_MOTION_COMPONENT {
                            speed
                        } else {
                            0.0f32
                        };
                    }
                    let mut initial =
                        EnemyFloat2::from_xy((*motion).value1C, (*motion).value18);
                    if (initial.x - goal.x).abs() >= 3.1415927f32 {
                        if initial.x < goal.x {
                            initial.x += 6.2831855f32;
                        } else {
                            goal.x += 6.2831855f32;
                        }
                    }
                    (*interp).duration = ReadDispatcherInt(this, 0);
                    let basis = g_EnemyInterpolationBasis;
                    (*interp).initialTangent = basis;
                    (*interp).finalTangent = basis;
                    (*interp).initial = initial;
                    (*interp).r#final = goal;
                    EnemyInitializeScalarInterpolation(interp);
                    (*motion).flags &= !1u32;
                    return 0;
                }
                ECL_MOVE_ORBIT_ABS | ECL_MOVE_ORBIT_REL => {
                    let abs = opcode == ECL_MOVE_ORBIT_ABS;
                    let motion = if abs {
                        addr_of_mut!((*this).offsetMotion)
                    } else {
                        addr_of_mut!((*this).baseMotion)
                    };
                    let angle = (*this).ReadFloatArgument(0);
                    let speed = (*this).ReadFloatArgument(1);
                    let radial = (*this).ReadFloatArgument(2);
                    let angular = (*this).ReadFloatArgument(3);
                    if ((*motion).flags & 1u32) == 0 {
                        (*motion).velocity = (*motion).position;
                    }
                    if (angle as f64) > UNSET_MOTION_COMPONENT {
                        EnemySetMotionAngle(motion, angle);
                    }
                    if (speed as f64) > UNSET_MOTION_COMPONENT {
                        (*motion).value18 = speed;
                    }
                    if (radial as f64) > UNSET_MOTION_COMPONENT {
                        (*motion).value20 = radial;
                    }
                    if (angular as f64) > UNSET_MOTION_COMPONENT {
                        (*motion).value24 = angular;
                    }
                    (*motion).flags |= 1u32;
                    return 0;
                }
                ECL_MOVE_ORBIT_TIME_ABS | ECL_MOVE_ORBIT_TIME_REL => {
                    let abs = opcode == ECL_MOVE_ORBIT_TIME_ABS;
                    let motion = if abs {
                        addr_of_mut!((*this).offsetMotion)
                    } else {
                        addr_of_mut!((*this).baseMotion)
                    };
                    let direction = if abs {
                        addr_of_mut!((*this).scalarInterpolation0)
                    } else {
                        addr_of_mut!((*this).scalarInterpolation1)
                    };
                    let orbit = if abs {
                        addr_of_mut!((*this).scalarInterpolation2)
                    } else {
                        addr_of_mut!((*this).scalarInterpolation3)
                    };
                    let angle = (*this).ReadFloatArgument(2);
                    let speed = (*this).ReadFloatArgument(3);
                    let radial = (*this).ReadFloatArgument(4);
                    let angular = (*this).ReadFloatArgument(5);
                    let goal = EnemyFloat2::from_xy(
                        if (angle as f64) > UNSET_MOTION_COMPONENT {
                            angle
                        } else {
                            (*motion).value1C
                        },
                        if (speed as f64) > UNSET_MOTION_COMPONENT {
                            speed
                        } else {
                            (*motion).value18
                        },
                    );
                    let initial = EnemyFloat2::from_xy((*motion).value1C, (*motion).value18);
                    let orbitGoal = EnemyFloat2::from_xy(
                        if (radial as f64) > UNSET_MOTION_COMPONENT {
                            radial
                        } else {
                            (*motion).value20
                        },
                        if (angular as f64) > UNSET_MOTION_COMPONENT {
                            angular
                        } else {
                            (*motion).value24
                        },
                    );
                    let orbitInitial =
                        EnemyFloat2::from_xy((*motion).value20, (*motion).value24);
                    let end_time = ReadDispatcherInt(this, 0);
                    let mode = ReadDispatcherInt(this, 1);
                    let basis = g_EnemyInterpolationBasis;
                    (*direction).duration = end_time;
                    (*direction).initialTangent = basis;
                    (*direction).finalTangent = basis;
                    (*direction).mode = mode;
                    (*direction).initial = initial;
                    (*direction).r#final = goal;
                    EnemyInitializeScalarInterpolation(direction);
                    (*orbit).duration = end_time;
                    (*orbit).initialTangent = basis;
                    (*orbit).finalTangent = basis;
                    (*orbit).mode = mode;
                    (*orbit).initial = orbitInitial;
                    (*orbit).r#final = orbitGoal;
                    EnemyInitializeScalarInterpolation(orbit);
                    (*motion).velocity = (*motion).position;
                    (*motion).flags |= 1u32;
                    return 0;
                }
                ECL_MOVE_ORIGIN_ABS | ECL_MOVE_ORIGIN_REL => {
                    let abs = opcode == ECL_MOVE_ORIGIN_ABS;
                    let motion = if abs {
                        addr_of_mut!((*this).offsetMotion)
                    } else {
                        addr_of_mut!((*this).baseMotion)
                    };
                    let x = (*this).ReadFloatArgument(0);
                    let y = (*this).ReadFloatArgument(1);
                    if (x as f64) > UNSET_MOTION_COMPONENT {
                        (*motion).velocity.x = x;
                    }
                    if (y as f64) > UNSET_MOTION_COMPONENT {
                        (*motion).velocity.y = y;
                    }
                    // Fall through to ECL_MOVE_TO_BOSS_ABS: the selected
                    // position is copied from boss slot zero in both cases.
                    let source = EnemySpecialBossPosition();
                    if !source.is_null() {
                        (*this).offsetMotion.position = *source;
                    }
                    return 0;
                }
                ECL_MOVE_TO_BOSS_ABS => {
                    let source = EnemySpecialBossPosition();
                    if !source.is_null() {
                        (*this).offsetMotion.position = *source;
                    }
                    return 0;
                }
                ECL_MOVE_TO_BOSS_REL => {
                    let source = EnemySpecialBossPosition();
                    if !source.is_null() {
                        (*this).baseMotion.position = *source;
                    }
                    return 0;
                }
                ECL_SET_BOUNDS => {
                    (*this).flags |= ENEMY_FLAG_LIMITED;
                    (*this).movementBoundsCenterX = (*this).ReadFloatArgument(0);
                    (*this).movementBoundsCenterY = (*this).ReadFloatArgument(1);
                    (*this).movementBoundsSizeX = (*this).ReadFloatArgument(2);
                    (*this).movementBoundsSizeY = (*this).ReadFloatArgument(3);
                    return 0;
                }
                ECL_CLEAR_BOUNDS => {
                    (*this).flags &= !ENEMY_FLAG_LIMITED;
                    return 0;
                }
                ECL_SET_SHOOT_RANGE => {
                    let range = (*this).ReadFloatArgument(0);
                    (*this).bulletProtectionRadiusSquared = range * range;
                    return 0;
                }
                ECL_MOVE_RAND_ABS | ECL_MOVE_RAND_REL => {
                    let abs = opcode == ECL_MOVE_RAND_ABS;
                    let motion = if abs {
                        addr_of_mut!((*this).offsetMotion)
                    } else {
                        addr_of_mut!((*this).baseMotion)
                    };
                    let interp = if abs {
                        addr_of_mut!((*this).scalarInterpolation0)
                    } else {
                        addr_of_mut!((*this).scalarInterpolation1)
                    };
                    let rng = addr_of_mut!(crate::Rng::g_RngView);
                    let worldX = (*this).worldMotion.position.x;
                    let worldY = (*this).worldMotion.position.y;
                    let centerX = (*this).movementBoundsCenterX;
                    let centerY = (*this).movementBoundsCenterY;
                    let sizeX = (*this).movementBoundsSizeX;
                    let sizeY = (*this).movementBoundsSizeY;
                    let mut angle: f32;
                    if centerX - sizeX * 0.25f32 > worldX {
                        angle = (*rng).GetRandomF32Signed() * (3.1415927f32 / 3.0f32);
                    } else if sizeX * 0.25f32 + centerX < worldX {
                        angle = EnemyWrapAngle(
                            ((*rng).GetRandomF32Signed() * 3.1415927f32) * 0.33333334f32
                                + 3.1415927f32,
                        );
                    } else {
                        let player = g_Player;
                        let playerX = if player.is_null() {
                            0.0f32
                        } else {
                            (*player).drawPosition.x
                        };
                        if worldX < playerX {
                            angle =
                                (*rng).GetRandomF32Signed() * (3.1415927f32 / 2.0f32);
                        } else {
                            angle = EnemyWrapAngle(
                                ((*rng).GetRandomF32Signed() * 3.1415927f32) * 0.5f32
                                    + 3.1415927f32,
                            );
                        }
                    }
                    if centerY - sizeY * 0.25f32 > worldY {
                        angle = angle.abs();
                    } else if sizeY * 0.25f32 + centerY < worldY {
                        angle = -angle.abs();
                    }
                    (*interp).mode = ReadDispatcherInt(this, 1);
                    let goal = EnemyFloat2::from_xy(angle, 0.0f32);
                    let initial =
                        EnemyFloat2::from_xy(angle, (*this).ReadFloatArgument(2));
                    (*interp).duration = ReadDispatcherInt(this, 0);
                    let basis = g_EnemyInterpolationBasis;
                    (*interp).initialTangent = basis;
                    (*interp).finalTangent = basis;
                    (*interp).initial = initial;
                    (*interp).r#final = goal;
                    EnemyInitializeScalarInterpolation(interp);
                    (*motion).flags &= !1u32;
                    return 0;
                }

                // ---------------------------------------------------------
                // Hitboxes, bounds, drops, boss/spell state & difficulty
                // ---------------------------------------------------------
                ECL_SET_LIFE_MARKER => {
                    let color = ReadDispatcherInt(this, 2);
                    let value = (*this).ReadFloatArgument(1);
                    let full = (*this).lifeGaugeReference;
                    let marker = ReadDispatcherInt(this, 0);
                    SetDispatcherGaugeMarker(g_GuiView, marker, full, value, color);
                    return 0;
                }
                ECL_SET_HITBOX => {
                    (*this).damageHitbox.x = (*this).ReadFloatArgument(0);
                    (*this).damageHitbox.y = (*this).ReadFloatArgument(1);
                    return 0;
                }
                ECL_SET_CONTACT_BOX => {
                    (*this).playerCollisionHitbox.x = (*this).ReadFloatArgument(0);
                    (*this).playerCollisionHitbox.y = (*this).ReadFloatArgument(1);
                    return 0;
                }
                ECL_FLAGS_SET => {
                    (*this).flags |= ReadDispatcherInt(this, 0) as u32;
                    if ((*this).flags & ENEMY_FLAG_INTANGIBLE) != 0 {
                        let slots = addr_of_mut!((*this).managedVmIds);
                        for i in 0..10i32 {
                            (*EnemyManagedVmIdAt(slots, i)).ClearFlag2();
                        }
                    }
                    return 0;
                }
                ECL_FLAGS_CLEAR => {
                    let value = ReadDispatcherInt(this, 0) as u32;
                    (*this).flags &= !value;
                    if ((*this).flags & ENEMY_FLAG_INTANGIBLE) == 0 {
                        let slots = addr_of_mut!((*this).managedVmIds);
                        for i in 0..10i32 {
                            (*EnemyManagedVmIdAt(slots, i)).SetFlag2();
                        }
                    }
                    return 0;
                }
                ECL_DROP_CLEAR_EXTRA => {
                    let words = addr_of_mut!((*this).itemDrops) as *mut i32;
                    core::ptr::write_bytes(words.add(1), 0, 12);
                    return 0;
                }
                ECL_DROP_ADD_EXTRA => {
                    let mut kind = ReadDispatcherInt(this, 0);
                    if ((*this).flags & ENEMY_FLAG_BOSS) != 0 {
                        if kind == 1 {
                            kind = 10;
                        } else if kind == 4 {
                            kind = 11;
                        }
                    }
                    let value = ReadDispatcherInt(this, 1);
                    let words = addr_of_mut!((*this).itemDrops) as *mut i32;
                    *words.wrapping_offset(kind as isize) = value;
                    return 0;
                }
                ECL_DROP_SET_SPREAD => {
                    let height = (*this).ReadFloatArgument(1);
                    let width = (*this).ReadFloatArgument(0);
                    SetDispatcherDropSpread(&mut (*this).itemDrops, width, height);
                    return 0;
                }
                ECL_DROP_FLUSH => {
                    EnemyDropItemCounts(
                        addr_of_mut!((*this).itemDrops.mainItemType),
                        addr_of!((*this).worldMotion.position),
                    );
                    return 0;
                }
                ECL_DROP_SET_MAIN => {
                    let mut kind = ReadDispatcherInt(this, 0);
                    if ((*this).flags & ENEMY_FLAG_BOSS) != 0 {
                        if kind == 1 {
                            kind = 10;
                        } else if kind == 4 {
                            kind = 11;
                        }
                    }
                    let words = addr_of_mut!((*this).itemDrops) as *mut i32;
                    *words = kind;
                    return 0;
                }
                ECL_SET_LIFE => {
                    (*this).life = ReadDispatcherInt(this, 0);
                    (*this).lifeGaugeReference = (*this).life;
                    if !g_GuiView.is_null() {
                        for i in 0..4usize {
                            (*g_GuiView).bossGaugeValues[i].value = 0.0f32;
                            (*g_GuiView).bossGaugeValues[i].color = 0;
                        }
                    }
                    (*this).lifeToNextCallback = (*this).life;
                    return 0;
                }
                ECL_SET_BOSS => {
                    let index = ReadDispatcherInt(this, 0);
                    if index < 0 {
                        if ((*this).flags & ENEMY_FLAG_BOSS) != 0 {
                            let manager = g_EnemyManager;
                            if !manager.is_null() {
                                let slots = addr_of_mut!((*manager).specialEnemySlots)
                                    as *mut *mut EnemyFullObjectView;
                                *slots.wrapping_offset((*this).managerSlot as isize) =
                                    null_mut();
                            }
                        }
                        (*this).flags &= !ENEMY_FLAG_BOSS;
                    } else {
                        (*this).flags |= ENEMY_FLAG_BOSS;
                        let manager = g_EnemyManager;
                        if !manager.is_null() {
                            let slots = addr_of_mut!((*manager).specialEnemySlots)
                                as *mut *mut EnemyFullObjectView;
                            *slots.wrapping_offset(index as isize) = owner;
                        }
                        (*this).managerSlot = index;
                    }
                    return 0;
                }
                ECL_SET_INVULN_TIMER => {
                    let value = ReadDispatcherInt(this, 0);
                    (*this).damageReductionTimer.SetCurrent(value);
                    return 0;
                }
                ECL_SET_CONTACT_TIMER => {
                    let value = ReadDispatcherInt(this, 0);
                    (*this).playerCollisionTimer.SetCurrent(value);
                    return 0;
                }
                ECL_KILL_ALL_ENEMIES => {
                    let manager = g_EnemyManager;
                    if !manager.is_null() {
                        crate::GuiMessage::EnemyKillAll(manager);
                    }
                    return 0;
                }
                ECL_DIFF_SELECT_I => {
                    let value = match g_EnemyDifficulty {
                        0 => ReadDispatcherInt(this, 1),
                        1 => ReadDispatcherInt(this, 2),
                        2 => ReadDispatcherInt(this, 3),
                        3 | 4 => ReadDispatcherInt(this, 4),
                        _ => return 0,
                    };
                    EnemyStoreResolvedInt(this, 0, value);
                    return 0;
                }
                ECL_DIFF_SELECT_F => {
                    let value = match g_EnemyDifficulty {
                        0 => (*this).ReadFloatArgument(1),
                        1 => (*this).ReadFloatArgument(2),
                        2 => (*this).ReadFloatArgument(3),
                        3 => (*this).ReadFloatArgument(4),
                        4 => (*this).ReadFloatArgument(4),
                        _ => return 0,
                    };
                    EnemyStoreResolvedFloat(this, 0, value);
                    return 0;
                }

                // ---------------------------------------------------------
                // Bullet patterns and lasers (0x190..0x1B4)
                // ---------------------------------------------------------
                ECL_SHOOTER_RESET => {
                    let index = ReadDispatcherInt(this, 0);
                    let pattern = EnemyPatternAtRuntimeIndex(this, index);
                    core::ptr::write_bytes(
                        pattern as *mut u8,
                        0,
                        core::mem::size_of::<EnemyBulletPatternView>(),
                    );
                    let p = EnemyPatternFieldsAt(this, index);
                    (*p).angleA = 0.0f32;
                    (*p).countA = 1;
                    (*p).countB = 1;
                    (*p).speedA = 2.0f32;
                    (*p).spawnSound = 7;
                    (*p).transformSound = 0x18;
                    (*p).transformFlags = 0x203u32;
                    let offset = EnemyPatternOffsetAtRuntimeIndex(this, index);
                    (*offset).x = 0.0f32;
                    (*offset).y = 0.0f32;
                    return 0;
                }
                ECL_SHOOTER_COPY => {
                    let destination = EnemyPatternAtRuntimeIndex(this, ReadDispatcherInt(this, 0));
                    let source = EnemyPatternAtRuntimeIndex(this, ReadDispatcherInt(this, 1));
                    core::ptr::copy_nonoverlapping(
                        source as *const u8,
                        destination as *mut u8,
                        core::mem::size_of::<EnemyBulletPatternView>(),
                    );
                    return 0;
                }
                ECL_SHOOTER_FIRE => {
                    let index = ReadDispatcherInt(this, 0);
                    let p = EnemyPatternFieldsAt(this, index);
                    let offset = EnemyPatternOffsetAtRuntimeIndex(this, index);
                    (*p).spawnPositionX = (*offset).x + (*this).worldMotion.position.x;
                    (*p).spawnPositionY = (*offset).y + (*this).worldMotion.position.y;
                    (*p).spawnPositionZ = (*offset).z + (*this).worldMotion.position.z;
                    if (*this).bulletProtectionRadiusSquared != 0.0f32 {
                        let player = g_Player;
                        let playerPos = if player.is_null() {
                            PlayerFloat3::new()
                        } else {
                            (*player).drawPosition
                        };
                        let patternPos = PlayerFloat3::from_xyz(
                            (*p).spawnPositionX,
                            (*p).spawnPositionY,
                            (*p).spawnPositionZ,
                        );
                        if !((*this).bulletProtectionRadiusSquared
                            <= DistanceSquared(&patternPos, &playerPos))
                        {
                            return 0;
                        }
                    }
                    let manager = g_EnemyBulletManager as *mut BulletManagerView;
                    if !manager.is_null() {
                        crate::Diag::hit(&crate::Diag::SHOTS);
                        SpawnBulletPattern(
                            manager,
                            p as *mut BulletSpawnDescriptorView,
                        );
                    }
                    return 0;
                }
                ECL_SHOOTER_TYPE => {
                    let index = ReadDispatcherInt(this, 0);
                    let p = EnemyPatternFieldsAt(this, index);
                    (*p).spriteId = ReadDispatcherInt(this, 1) as u16;
                    (*p).spriteVariant = ReadDispatcherInt(this, 2) as u16;
                    return 0;
                }
                ECL_SHOOTER_OFFSET => {
                    let index = ReadDispatcherInt(this, 0);
                    let offset = EnemyPatternOffsetAtRuntimeIndex(this, index);
                    (*offset).x = (*this).ReadFloatArgument(1);
                    (*offset).y = (*this).ReadFloatArgument(2);
                    return 0;
                }
                ECL_SHOOTER_ANGLE => {
                    let index = ReadDispatcherInt(this, 0);
                    let p = EnemyPatternFieldsAt(this, index);
                    (*p).angleA = (*this).ReadFloatArgument(1);
                    (*p).angleB = (*this).ReadFloatArgument(2);
                    return 0;
                }
                ECL_SHOOTER_SPEED => {
                    let index = ReadDispatcherInt(this, 0);
                    let p = EnemyPatternFieldsAt(this, index);
                    (*p).speedA = (*this).ReadFloatArgument(1);
                    (*p).speedB = (*this).ReadFloatArgument(2);
                    return 0;
                }
                ECL_SHOOTER_COUNT => {
                    let index = ReadDispatcherInt(this, 0);
                    let p = EnemyPatternFieldsAt(this, index);
                    (*p).countA = ReadDispatcherInt(this, 1) as u16;
                    (*p).countB = ReadDispatcherInt(this, 2) as u16;
                    return 0;
                }
                ECL_SHOOTER_SPEED_DIFF => {
                    let index = ReadDispatcherInt(this, 0);
                    let difficulty = g_EnemyDifficulty;
                    let mut value = if difficulty == 0 {
                        (*this).ReadFloatArgument(1)
                    } else if difficulty == 1 {
                        (*this).ReadFloatArgument(2)
                    } else if difficulty == 2 {
                        (*this).ReadFloatArgument(3)
                    } else {
                        (*this).ReadFloatArgument(4)
                    };
                    let p = EnemyPatternFieldsAt(this, index);
                    (*p).speedA = value;
                    value = if difficulty == 0 {
                        (*this).ReadFloatArgument(5)
                    } else if difficulty == 1 {
                        (*this).ReadFloatArgument(6)
                    } else if difficulty == 2 {
                        (*this).ReadFloatArgument(7)
                    } else {
                        (*this).ReadFloatArgument(8)
                    };
                    (*p).speedB = value;
                    return 0;
                }
                ECL_SHOOTER_COUNT_DIFF => {
                    let index = ReadDispatcherInt(this, 0);
                    let difficulty = g_EnemyDifficulty;
                    let mut value = if difficulty == 0 {
                        ReadDispatcherInt(this, 1)
                    } else if difficulty == 1 {
                        ReadDispatcherInt(this, 2)
                    } else if difficulty == 2 {
                        ReadDispatcherInt(this, 3)
                    } else {
                        ReadDispatcherInt(this, 4)
                    };
                    let p = EnemyPatternFieldsAt(this, index);
                    (*p).countA = value as u16;
                    value = if difficulty == 0 {
                        ReadDispatcherInt(this, 5)
                    } else if difficulty == 1 {
                        ReadDispatcherInt(this, 6)
                    } else if difficulty == 2 {
                        ReadDispatcherInt(this, 7)
                    } else {
                        ReadDispatcherInt(this, 8)
                    };
                    (*p).countB = value as u16;
                    return 0;
                }
                ECL_SHOOTER_SPEED_RANK3 => {
                    let index = ReadDispatcherInt(this, 0);
                    let rank = (*g_EnemyChapterState()).rank;
                    let p = EnemyPatternFieldsAt(this, index);
                    if rank >= 0x200 {
                        (*p).speedA = (*this).ReadFloatArgument(5);
                        (*p).speedB = (*this).ReadFloatArgument(6);
                        return 0;
                    }
                    if rank >= -0x200 {
                        (*p).speedA = (*this).ReadFloatArgument(3);
                        (*p).speedB = (*this).ReadFloatArgument(4);
                        return 0;
                    }
                    (*p).speedA = (*this).ReadFloatArgument(1);
                    (*p).speedB = (*this).ReadFloatArgument(2);
                    return 0;
                }
                ECL_SHOOTER_SPEED_RANK5 => {
                    let index = ReadDispatcherInt(this, 0);
                    let rank = (*g_EnemyChapterState()).rank;
                    let p = EnemyPatternFieldsAt(this, index);
                    if rank >= 600 {
                        (*p).speedA = (*this).ReadFloatArgument(9);
                        (*p).speedB = (*this).ReadFloatArgument(10);
                        return 0;
                    }
                    if rank >= 200 {
                        (*p).speedA = (*this).ReadFloatArgument(7);
                        (*p).speedB = (*this).ReadFloatArgument(8);
                        return 0;
                    }
                    if rank >= -200 {
                        (*p).speedA = (*this).ReadFloatArgument(5);
                        (*p).speedB = (*this).ReadFloatArgument(6);
                        return 0;
                    }
                    if rank >= -600 {
                        (*p).speedA = (*this).ReadFloatArgument(3);
                        (*p).speedB = (*this).ReadFloatArgument(4);
                        return 0;
                    }
                    (*p).speedA = (*this).ReadFloatArgument(1);
                    (*p).speedB = (*this).ReadFloatArgument(2);
                    return 0;
                }
                ECL_SHOOTER_SPEED_RANK_LERP => {
                    let index = ReadDispatcherInt(this, 0);
                    let low_1 = (*this).ReadFloatArgument(1);
                    let low_2 = (*this).ReadFloatArgument(2);
                    let high_1 = (*this).ReadFloatArgument(3);
                    let high_2 = (*this).ReadFloatArgument(4);
                    let p = EnemyPatternFieldsAt(this, index);
                    let rankValue = (*g_EnemyChapterState()).rank as f32 + g_EnemyRankMidpoint;
                    (*p).speedA = rankValue * (high_1 - low_1) / 2048.0f32 + low_1;
                    (*p).speedB =
                        rankValue * OperandRange(low_2, high_2) / 2048.0f32 + low_2;
                    return 0;
                }
                ECL_SHOOTER_COUNT_RANK3 => {
                    let index = ReadDispatcherInt(this, 0);
                    let rank = (*g_EnemyChapterState()).rank;
                    let p = EnemyPatternFieldsAt(this, index);
                    if rank >= 0x200 {
                        (*p).countA = ReadDispatcherInt(this, 5) as u16;
                        (*p).countB = ReadDispatcherInt(this, 6) as u16;
                        return 0;
                    }
                    if rank >= -0x200 {
                        (*p).countA = ReadDispatcherInt(this, 3) as u16;
                        (*p).countB = ReadDispatcherInt(this, 4) as u16;
                        return 0;
                    }
                    (*p).countA = ReadDispatcherInt(this, 1) as u16;
                    (*p).countB = ReadDispatcherInt(this, 2) as u16;
                    return 0;
                }
                ECL_SHOOTER_COUNT_RANK5 => {
                    let index = ReadDispatcherInt(this, 0);
                    let rank = (*g_EnemyChapterState()).rank;
                    let p = EnemyPatternFieldsAt(this, index);
                    if rank >= 600 {
                        (*p).countA = ReadDispatcherInt(this, 9) as u16;
                        (*p).countB = ReadDispatcherInt(this, 10) as u16;
                        return 0;
                    }
                    if rank >= 200 {
                        (*p).countA = ReadDispatcherInt(this, 7) as u16;
                        (*p).countB = ReadDispatcherInt(this, 8) as u16;
                        return 0;
                    }
                    if rank >= -200 {
                        (*p).countA = ReadDispatcherInt(this, 5) as u16;
                        (*p).countB = ReadDispatcherInt(this, 6) as u16;
                        return 0;
                    }
                    if rank >= -600 {
                        (*p).countA = ReadDispatcherInt(this, 3) as u16;
                        (*p).countB = ReadDispatcherInt(this, 4) as u16;
                        return 0;
                    }
                    (*p).countA = ReadDispatcherInt(this, 1) as u16;
                    (*p).countB = ReadDispatcherInt(this, 2) as u16;
                    return 0;
                }
                ECL_SHOOTER_COUNT_RANK_LERP => {
                    let index = ReadDispatcherInt(this, 0);
                    let low_1 = ReadDispatcherInt(this, 1);
                    let low_2 = ReadDispatcherInt(this, 2);
                    let high_1 = ReadDispatcherInt(this, 3);
                    let high_2 = ReadDispatcherInt(this, 4);
                    let p = EnemyPatternFieldsAt(this, index);
                    let rank = (*g_EnemyChapterState()).rank;
                    (*p).countA = ((high_1.wrapping_sub(low_1))
                        .wrapping_mul(rank.wrapping_add(1024))
                        / 2048
                        + low_1) as u16;
                    (*p).countB = ((high_2.wrapping_sub(low_2))
                        .wrapping_mul(rank.wrapping_add(1024))
                        / 2048
                        + low_2) as u16;
                    return 0;
                }
                ECL_SHOOTER_AIM => {
                    let index = ReadDispatcherInt(this, 0);
                    let p = EnemyPatternFieldsAt(this, index);
                    (*p).aimMode = ReadDispatcherInt(this, 1) as u16;
                    return 0;
                }
                ECL_SHOOTER_SOUND => {
                    let index = ReadDispatcherInt(this, 0);
                    let p = EnemyPatternFieldsAt(this, index);
                    (*p).spawnSound = ReadDispatcherInt(this, 1);
                    (*p).transformSound = ReadDispatcherInt(this, 2);
                    return 0;
                }
                ECL_SHOOTER_EX => {
                    let index = ReadDispatcherInt(this, 0);
                    let entry = ReadDispatcherInt(this, 1);
                    let p = EnemyPatternFieldsAt(this, index);
                    let record = (*p)
                        .transforms
                        .as_mut_ptr()
                        .wrapping_offset(entry as isize);
                    (*record).allowWhileActive = ReadDispatcherInt(this, 2);
                    let kind = ReadDispatcherInt(this, 3) as u32;
                    *(addr_of_mut!((*record).kind) as *mut u32) = kind;
                    (*record).payload.int0 = ReadDispatcherInt(this, 4);
                    (*record).payload.int1 = ReadDispatcherInt(this, 5);
                    (*record).payload.float0 = (*this).ReadFloatArgument(6);
                    (*record).payload.float1 = (*this).ReadFloatArgument(7);
                    return 0;
                }
                ECL_RESET_TIMER => {
                    (*this).updateTimer.SetCurrent(0);
                    return 0;
                }
                ECL_BIND_INTERRUPT => {
                    let slot = ReadDispatcherInt(this, 0);
                    let lifeThreshold = ReadDispatcherInt(this, 1);
                    let timerThreshold = ReadDispatcherInt(this, 2);
                    let callbackName =
                        addr_of!((*instruction).operands.interruptOperands.callbackName)
                            as *const u8;
                    EnemyConfigureInterrupt(
                        owner,
                        slot,
                        lifeThreshold,
                        timerThreshold,
                        callbackName,
                    );
                    return 0;
                }
                ECL_SET_INTERRUPT_CURSOR => {
                    let index = ReadDispatcherInt(this, 0);
                    let callbackName =
                        addr_of!((*instruction).operands.timeoutOperands.callbackName)
                            as *const u8;
                    let targetOwner = (*this).owner;
                    if !targetOwner.is_null() {
                        let record = (addr_of_mut!(
                            (*targetOwner).runtime.callbackThresholds[0]
                        ) as *mut EnemyCallbackThresholdView)
                            .wrapping_offset(index as isize);
                        (*record).timerCallbackName = callbackName;
                    }
                    return 0;
                }
                ECL_CLEAR_BULLETS_TO_ITEMS => {
                    let manager = g_EnemyBulletManager as *mut BulletManagerView;
                    if !manager.is_null() {
                        (*manager).CancelBulletsInArea(1);
                    }
                    let laserManager =
                        g_EnemyLaserManager as *mut EnemyEffectWaitManager;
                    EnemyApplyBulletClear(laserManager as *mut c_void, 1);
                    return 0;
                }
                ECL_PLAY_SOUND => {
                    let soundId = ReadDispatcherInt(this, 0);
                    let sound = addr_of_mut!(g_MainSoundOwner) as *mut EnemySoundQueueView;
                    if !sound.is_null() {
                        (*sound).QueueSoundCue(soundId, (*this).worldMotion.position.x);
                    }
                    return 0;
                }
                ECL_SCREEN_EFFECT => {
                    let frames = ReadDispatcherInt(this, 0);
                    let value0 = ReadDispatcherInt(this, 1) as u32;
                    let value1 = ReadDispatcherInt(this, 2) as u32;
                    crate::TransitionEffect::StageCreateTransitionEffect(
                        0x31, 1, frames, value0, value1, 0,
                    );
                    return 0;
                }
                ECL_STAGE_CLEAR_BONUS => {
                    let index = ReadDispatcherInt(this, 0);
                    EnemyReadDialog(g_GuiView, index);
                    let manager = g_EnemyBulletManager as *mut BulletManagerView;
                    if !manager.is_null() {
                        (*manager).CancelBulletsInArea(0);
                    }
                    let laserManager =
                        g_EnemyLaserManager as *mut EnemyEffectWaitManager;
                    EnemyApplyBulletClear(laserManager as *mut c_void, 0);
                    let enemyManager = g_EnemyManager;
                    if !enemyManager.is_null() {
                        crate::GuiMessage::EnemyKillAll(enemyManager);
                    }
                    return 0;
                }
                ECL_WAIT_DIALOGUE => {
                    let gui = g_GuiView;
                    if !gui.is_null() {
                        let message = (*gui).message;
                        if !message.is_null() && (*message).inputCooldown == 0 {
                            return -1;
                        }
                    }
                    return 0;
                }
                ECL_WAIT_BOSS_CLEAR => {
                    if EnemyManagerSpecialBossPresent() {
                        return -1;
                    }
                    return 0;
                }
                ECL_SPELL_START
                | ECL_SPELL_START_ALT
                | ECL_SPELL_START_DIFF
                | ECL_SPELL_START_DIFF_M1
                | ECL_SPELL_START_DIFF_M2 => {
                    let spell = addr_of!((*instruction).operands.spellOperands);
                    let text = addr_of!((*spell).encryptedName) as *const u8;
                    let length = (*spell).encryptedNameLength;
                    let mut name = [0u8; 128];
                    let mut key: u8 = 0x77;
                    let mut step: u8 = 7;
                    let mut i: i32 = 0;
                    while i < length {
                        if (i as usize) < name.len() {
                            name[i as usize] = (*text.offset(i as isize)) ^ key;
                        }
                        key = key.wrapping_add(step);
                        step = step.wrapping_add(0x10);
                        i += 1;
                    }
                    let mut id = ReadDispatcherInt(this, 0);
                    match opcode {
                        ECL_SPELL_START_DIFF => id += g_EnemyDifficulty,
                        ECL_SPELL_START_DIFF_M1 => id += g_EnemyDifficulty - 1,
                        ECL_SPELL_START_DIFF_M2 => id += g_EnemyDifficulty - 2,
                        _ => {}
                    }
                    let duration = ReadDispatcherInt(this, 1);
                    let argument = ReadDispatcherInt(this, 2);
                    let gameState = g_EnemyGameState;
                    if !gameState.is_null() {
                        (*gameState).StartSpell(id, name.as_ptr(), duration, argument);
                    }
                    return 0;
                }
                ECL_SPELL_END => {
                    let gameState = g_EnemyGameState;
                    if !gameState.is_null() {
                        crate::GuiSpellNotice::EnemyEndSpell(gameState);
                    }
                    return 0;
                }
                ECL_SPELL_MARK_FLAG => {
                    let gameState = g_EnemyGameState;
                    if !gameState.is_null() {
                        (*gameState).flags378C |= 8u32;
                    }
                    return 0;
                }
                ECL_SPELL_STOP_ANIM => {
                    EnemyEnableBombShield(g_EnemyGameState);
                    return 0;
                }
                ECL_SET_FLAG_19 => {
                    let bit = (ReadDispatcherInt(this, 0) as u32) & 1u32;
                    let oldFlags = *runtimeFlags;
                    *runtimeFlags = (oldFlags & !(1u32 << 19)) | (bit << 19);
                    return 0;
                }

                // Laser creation.
                ECL_LASER_LINE | ECL_LASER_LINE_EX => {
                    let mut params: LineLaserParams = core::mem::zeroed();
                    if opcode == ECL_LASER_LINE_EX {
                        let pattern = EnemyPatternFieldsAt(this, 0);
                        params.ex = (*pattern).transforms;
                    }
                    let offset = EnemyPatternOffsetAtRuntimeIndex(this, 0);
                    params.position = PlayerFloat3::from_xyz(
                        (*offset).x + (*this).worldMotion.position.x,
                        (*offset).y + (*this).worldMotion.position.y,
                        (*offset).z + (*this).worldMotion.position.z,
                    );
                    params.r#type = ReadDispatcherInt(this, 0) as i16;
                    params.color = ReadDispatcherInt(this, 1) as i16;
                    params.f0c = (*this).ReadFloatArgument(2);
                    params.f20 = (*this).ReadFloatArgument(3);
                    params.f14 = (*this).ReadFloatArgument(4);
                    params.f10 = (*this).ReadFloatArgument(5);
                    params.f18 = (*this).ReadFloatArgument(6);
                    params.f1c = (*this).ReadFloatArgument(7);
                    params.flags |= 1u32;
                    let manager =
                        g_EnemyLaserManager as *mut EnemyLaserManagerStorageView;
                    if !manager.is_null() {
                        (*manager).Spawn(
                            &mut params as *mut LineLaserParams
                                as *mut EnemyLaserRequestScratch,
                            0,
                        );
                    }
                    return 0;
                }
                ECL_LASER_BEAM | ECL_LASER_BEAM_EX => {
                    let mut params = BeamLaserParams::new();
                    let result = (*this).ResolveIntArgument(0);
                    if opcode == ECL_LASER_BEAM_EX {
                        let pattern = EnemyPatternFieldsAt(this, 0);
                        params.ex = (*pattern).transforms;
                    }
                    let offset = EnemyPatternOffsetAtRuntimeIndex(this, 0);
                    params.position = PlayerFloat3::from_xyz(
                        (*offset).x + (*this).worldMotion.position.x,
                        (*offset).y + (*this).worldMotion.position.y,
                        (*offset).z + (*this).worldMotion.position.z,
                    );
                    params.r#type = ReadDispatcherInt(this, 1) as i16;
                    params.color = ReadDispatcherInt(this, 2) as i16;
                    params.f18 = (*this).ReadFloatArgument(3);
                    params.f24 = (*this).ReadFloatArgument(4);
                    params.f20 = (*this).ReadFloatArgument(5);
                    params.f30 = ReadDispatcherInt(this, 6);
                    params.f34 = ReadDispatcherInt(this, 7);
                    params.f38 = ReadDispatcherInt(this, 8);
                    params.f3c = ReadDispatcherInt(this, 9);
                    params.f28 = (*this).ReadFloatArgument(10);
                    params.flags = (ReadDispatcherInt(this, 11) as u32) | 2u32;
                    let manager =
                        g_EnemyLaserManager as *mut EnemyLaserManagerStorageView;
                    let id = if manager.is_null() {
                        0u32
                    } else {
                        (*manager).Spawn(
                            &mut params as *mut BeamLaserParams
                                as *mut EnemyLaserRequestScratch,
                            1,
                        )
                    };
                    if !result.is_null() {
                        *result = id as i32;
                    }
                    return 0;
                }
                ECL_LASER_LINE_UNFLAGGED | ECL_LASER_LINE_EX_UNFLAGGED => {
                    let mut params: LineLaserParams = core::mem::zeroed();
                    if opcode == ECL_LASER_LINE_EX_UNFLAGGED {
                        let pattern = EnemyPatternFieldsAt(this, 0);
                        params.ex = (*pattern).transforms;
                    }
                    let offset = EnemyPatternOffsetAtRuntimeIndex(this, 0);
                    params.position = PlayerFloat3::from_xyz(
                        (*offset).x + (*this).worldMotion.position.x,
                        (*offset).y + (*this).worldMotion.position.y,
                        (*offset).z + (*this).worldMotion.position.z,
                    );
                    params.r#type = (*this).ReadIntArgument(0) as i16;
                    params.color = (*this).ReadIntArgument(1) as i16;
                    params.f0c = (*this).ReadFloatArgument(2);
                    params.f20 = (*this).ReadFloatArgument(3);
                    params.f14 = (*this).ReadFloatArgument(4);
                    params.f10 = (*this).ReadFloatArgument(5);
                    params.f18 = (*this).ReadFloatArgument(6);
                    params.f1c = (*this).ReadFloatArgument(7);
                    params.flags &= !1u32;
                    let manager =
                        g_EnemyLaserManager as *mut EnemyLaserManagerStorageView;
                    if !manager.is_null() {
                        (*manager).Spawn(
                            &mut params as *mut LineLaserParams
                                as *mut EnemyLaserRequestScratch,
                            0,
                        );
                    }
                    return 0;
                }
                ECL_LASER_BEAM_UNFLAGGED | ECL_LASER_BEAM_EX_UNFLAGGED => {
                    let mut params: BeamLaserParams = core::mem::zeroed();
                    let _ = EnemyInitializeLaserConfig(
                        &mut params as *mut BeamLaserParams as *mut EnemyLaserRequestScratch,
                    );
                    let result = (*this).ResolveIntArgument(0);
                    if opcode == ECL_LASER_BEAM_EX_UNFLAGGED {
                        let pattern = EnemyPatternFieldsAt(this, 0);
                        params.ex = (*pattern).transforms;
                    }
                    let offset = EnemyPatternOffsetAtRuntimeIndex(this, 0);
                    params.position = PlayerFloat3::from_xyz(
                        (*offset).x + (*this).worldMotion.position.x,
                        (*offset).y + (*this).worldMotion.position.y,
                        (*offset).z + (*this).worldMotion.position.z,
                    );
                    params.r#type = (*this).ReadIntArgument(1) as i16;
                    params.color = (*this).ReadIntArgument(2) as i16;
                    params.f18 = (*this).ReadFloatArgument(3);
                    params.f24 = (*this).ReadFloatArgument(4);
                    params.f20 = (*this).ReadFloatArgument(5);
                    params.f30 = (*this).ReadIntArgument(6);
                    params.f34 = (*this).ReadIntArgument(7);
                    params.f38 = (*this).ReadIntArgument(8);
                    params.f3c = (*this).ReadIntArgument(9);
                    params.f28 = (*this).ReadFloatArgument(10);
                    params.flags = ((*this).ReadIntArgument(11) as u32) & !2u32;
                    let manager =
                        g_EnemyLaserManager as *mut EnemyLaserManagerStorageView;
                    let id = if manager.is_null() {
                        0u32
                    } else {
                        (*manager).Spawn(
                            &mut params as *mut BeamLaserParams
                                as *mut EnemyLaserRequestScratch,
                            1,
                        )
                    };
                    if !result.is_null() {
                        *result = id as i32;
                    }
                    return 0;
                }
                ECL_LASER_SET_POS => {
                    let manager = g_EnemyLaserManager as *mut EnemyLaserManagerView;
                    let laser = EnemyFindLaser(manager, (*this).ReadIntArgument(0))
                        as *mut Laser;
                    if !laser.is_null() {
                        let y = (*this).ReadFloatArgument(2);
                        let x = (*this).ReadFloatArgument(1);
                        (*laser).f24 = PlayerFloat3::from_xyz(x, y, 0.0f32);
                    }
                    return 0;
                }
                ECL_LASER_SET_VEC => {
                    let manager = g_EnemyLaserManager as *mut EnemyLaserManagerView;
                    let laser = EnemyFindLaser(manager, (*this).ReadIntArgument(0))
                        as *mut Laser;
                    if !laser.is_null() {
                        let y = (*this).ReadFloatArgument(2);
                        let x = (*this).ReadFloatArgument(1);
                        let value = PlayerFloat3::from_xyz(x, y, 0.0f32);
                        ApplyDispatcherLaserVector(laser, value);
                    }
                    return 0;
                }
                ECL_LASER_SET_F48 => {
                    let manager = g_EnemyLaserManager as *mut EnemyLaserManagerView;
                    let laser = EnemyFindLaser(manager, (*this).ReadIntArgument(0))
                        as *mut Laser;
                    if !laser.is_null() {
                        (*laser).f48 = (*this).ReadFloatArgument(1);
                    }
                    return 0;
                }
                ECL_LASER_SET_F44 => {
                    let manager = g_EnemyLaserManager as *mut EnemyLaserManagerView;
                    let laser = EnemyFindLaser(manager, (*this).ReadIntArgument(0))
                        as *mut Laser;
                    if !laser.is_null() {
                        (*laser).f44 = (*this).ReadFloatArgument(1);
                    }
                    return 0;
                }
                ECL_LASER_SET_F3C => {
                    let manager = g_EnemyLaserManager as *mut EnemyLaserManagerView;
                    let laser = EnemyFindLaser(manager, (*this).ReadIntArgument(0))
                        as *mut Laser;
                    if !laser.is_null() {
                        (*laser).f3c = (*this).ReadFloatArgument(1);
                    }
                    return 0;
                }
                ECL_LASER_SET_F440 => {
                    let manager = g_EnemyLaserManager as *mut EnemyLaserManagerView;
                    let laser = EnemyFindLaser(manager, (*this).ReadIntArgument(0))
                        as *mut Laser;
                    if !laser.is_null() {
                        (*laser).f440 = (*this).ReadFloatArgument(1);
                    }
                    return 0;
                }
                ECL_CLEAR_RADIUS_ITEMS | ECL_CLEAR_RADIUS => {
                    let mode = if opcode == ECL_CLEAR_RADIUS_ITEMS { 1 } else { 0 };
                    let radius = (*this).ReadFloatArgument(0);
                    let bulletManager =
                        g_EnemyBulletManager as *mut EnemyCancelManagerView;
                    if !bulletManager.is_null() {
                        (*bulletManager).CancelBulletPattern(
                            addr_of!((*this).worldMotion.position) as *const c_void,
                            radius,
                            mode,
                            0,
                        );
                    }
                    let laserManager =
                        g_EnemyLaserManager as *mut EnemyEffectWaitManager;
                    if !laserManager.is_null() {
                        (*laserManager).ApplyPatternCancel(
                            addr_of!((*this).worldMotion.position)
                                as *const crate::Player::PlayerFloat3,
                            radius,
                            mode,
                        );
                    }
                    return 0;
                }
                ECL_SCORE_SET_MODE => {
                    let chapter = (*this).ReadIntArgument(0);
                    EnemySetChapter(
                        g_EnemyChapterState(),
                        chapter,
                    );
                    return 0;
                }
                ECL_RANK_SELECT_F3 => {
                    let rank = (*g_EnemyChapterState()).rank;
                    let value = if rank >= 0x200 {
                        (*this).ReadFloatArgument(2)
                    } else {
                        (*this).ReadFloatArgument(0)
                    };
                    EnemyStoreResolvedFloat(this, 0, value);
                    return 0;
                }
                ECL_RANK_SELECT_F5 => {
                    let rank = (*g_EnemyChapterState()).rank;
                    let value = if rank >= 600 {
                        (*this).ReadFloatArgument(4)
                    } else if rank >= 200 {
                        (*this).ReadFloatArgument(3)
                    } else if rank >= -200 {
                        (*this).ReadFloatArgument(2)
                    } else if rank >= -400 {
                        (*this).ReadFloatArgument(1)
                    } else {
                        (*this).ReadFloatArgument(0)
                    };
                    EnemyStoreResolvedFloat(this, 0, value);
                    return 0;
                }
                ECL_RANK_LERP_F => {
                    let low = (*this).ReadFloatArgument(1);
                    let high = (*this).ReadFloatArgument(2);
                    let value = (((*g_EnemyChapterState()).rank as f32 + g_EnemyRankMidpoint)
                        * OperandRange(low, high))
                        / 2048.0f32
                        + low;
                    EnemyStoreResolvedFloat(this, 0, value);
                    return 0;
                }
                ECL_RANK_SELECT_I3 => {
                    let rank = (*g_EnemyChapterState()).rank;
                    let value = if rank >= 0x200 {
                        (*this).ReadIntArgument(2)
                    } else {
                        (*this).ReadIntArgument(0)
                    };
                    EnemyStoreResolvedInt(this, 0, value);
                    return 0;
                }
                ECL_RANK_SELECT_I5 => {
                    let rank = (*g_EnemyChapterState()).rank;
                    let value = if rank >= 600 {
                        (*this).ReadIntArgument(4)
                    } else if rank >= 200 {
                        (*this).ReadIntArgument(3)
                    } else if rank >= -200 {
                        (*this).ReadIntArgument(2)
                    } else if rank >= -400 {
                        (*this).ReadIntArgument(1)
                    } else {
                        (*this).ReadIntArgument(0)
                    };
                    EnemyStoreResolvedInt(this, 0, value);
                    return 0;
                }
                ECL_RANK_LERP_I => {
                    let low = (*this).ReadIntArgument(1);
                    let high = (*this).ReadIntArgument(2);
                    let rank = (*g_EnemyChapterState()).rank;
                    let value = high
                        .wrapping_sub(low)
                        .wrapping_mul(rank.wrapping_add(1024))
                        / 2048
                        + low;
                    EnemyStoreResolvedInt(this, 0, value);
                    return 0;
                }
                ECL_FRONT_SET_STATE => {
                    let value = (*this).ReadIntArgument(0);
                    let gui = g_GuiView;
                    if !gui.is_null() {
                        (*gui).bossGaugeSegmentCount = value;
                    }
                    return 0;
                }
                ECL_LASER_MARK_ELIGIBLE => {
                    EnemyWaitForEffect(g_EnemyLaserManager as *mut EnemyEffectWaitManager);
                    return 0;
                }
                ECL_SET_COVERED_SCRIPT => {
                    let value = (*this).ReadIntArgument(0) as u32;
                    // Sets (not toggles) bit 20 to the low bit of `value`.
                    let newFlags = ((value << 20) ^ (*this).flags) & 0x100000u32;
                    (*this).flags ^= newFlags;
                    (*this).animationScriptPrimary = (*this).ReadIntArgument(1);
                    (*this).flags &= !0x200000u32;
                    (*this).animationScriptAlternate = (*this).animationBaseScript;
                    return 0;
                }
                ECL_SET_GAME_SPEED => {
                    g_AnmGameSpeed = (*this).ReadFloatArgument(0);
                    return 0;
                }
                ECL_ANGLE_TO_PLAYER => {
                    // Operand evaluation separates the two reads of the global
                    // player pointer.
                    let playerForX = g_Player;
                    let originX = (*this).ReadFloatArgument(1);
                    let playerForY = g_Player;
                    let py = if playerForY.is_null() {
                        0.0f32
                    } else {
                        (*playerForY).drawPosition.y
                    };
                    let arg2 = (*this).ReadFloatArgument(2);
                    let pyMinus = py - arg2;
                    let px = if playerForX.is_null() {
                        0.0f32
                    } else {
                        (*playerForX).drawPosition.x
                    };
                    let value = (pyMinus as f64).atan2((px - originX) as f64) as f32;
                    EnemyStoreResolvedFloat(this, 0, value);
                    return 0;
                }
                ECL_WAIT_BY_DIFF => {
                    let wait = if g_EnemyDifficulty == 0 {
                        (*this).ReadIntArgument(0) as f32
                    } else if g_EnemyDifficulty == 1 {
                        (*this).ReadIntArgument(1) as f32
                    } else if g_EnemyDifficulty == 2 {
                        (*this).ReadIntArgument(2) as f32
                    } else {
                        (*this).ReadIntArgument(3) as f32
                    };
                    SubtractWait(owner, wait);
                    return 0;
                }
                _ => {
                    return 0;
                }
            }
        }
    }
}

// Keep a couple of helper names from the original TU visible to tests.
#[allow(dead_code)]
unsafe fn _EnemyReadDispatchHostInt(host: *mut EclVmHost, index: i32) -> i32 {
    ReadDispatchHostInt(host, index)
}

// ===========================================================================
// Tests
// ===========================================================================

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Platform::g_PlatformTestLock;

    fn lock() -> std::sync::MutexGuard<'static, ()> {
        g_PlatformTestLock
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    fn approx(a: f32, b: f32) -> bool {
        (a - b).abs() < 1e-4f32
    }

    #[test]
    fn enemy_wrap_angle_wraps_into_signed_pi() {
        assert!(approx(EnemyWrapAngle(0.0f32), 0.0f32));
        assert!(approx(EnemyWrapAngle(3.1415927f32), 3.1415927f32));
        assert!(approx(EnemyWrapAngle(-3.1415927f32), -3.1415927f32));
        // 4.5 - 2*pi = -1.7831855
        assert!(approx(EnemyWrapAngle(4.5f32), -1.7831855f32));
        // -4.5 + 2*pi = 1.7831855
        assert!(approx(EnemyWrapAngle(-4.5f32), 1.7831855f32));
        // 10 - 4*pi = -2.5663705 (still within the i<=32 guard)
        assert!(approx(EnemyWrapAngle(10.0f32), -2.5663705f32));
    }

    #[test]
    fn enemy_wrap_angle_iteration_guard_breaks() {
        // The guard increments i with post-increment and stops once i > 32.
        // 33 subtractions of 2*pi happen before the first break.
        let start = 1000.0f32;
        let result = EnemyWrapAngle(start);
        // i starts at 0 and breaks when the post-incremented old value is 33,
        // i.e. after the 34th subtraction. Allow for accumulated f32 rounding
        // from the repeated subtractions (about 6e-4 at magnitude 786).
        let expected = start - 34.0f32 * 6.2831855f32;
        assert!((result - expected).abs() < 0.01f32);
        let negative = EnemyWrapAngle(-1000.0f32);
        assert!((negative + expected).abs() < 0.01f32);
    }

    #[test]
    fn bullet_position_outside_playfield() {
        let _guard = lock();
        unsafe {
            let oldMinX = g_EnemyPlayfieldMinX;
            let oldMaxX = g_EnemyPlayfieldMaxX;
            let oldMinY = g_EnemyPlayfieldMinY;
            let oldMaxY = g_EnemyPlayfieldMaxY;
            g_EnemyPlayfieldMinX = 192.0;
            g_EnemyPlayfieldMaxX = -192.0;
            g_EnemyPlayfieldMinY = 448.0;
            g_EnemyPlayfieldMaxY = 0.0;

            let inside = EnemyBulletPositionView {
                x: 0.0,
                y: 224.0,
                z: 0.0,
            };
            assert_eq!(inside.IsOutsidePlayfield(8.0, 8.0), 0);

            let outsideLeft = EnemyBulletPositionView {
                x: -200.0,
                y: 224.0,
                z: 0.0,
            };
            assert_eq!(outsideLeft.IsOutsidePlayfield(8.0, 8.0), 1);

            let edgeInside = EnemyBulletPositionView {
                x: 8.0,
                y: 8.0,
                z: 0.0,
            };
            // x - 8 >= 0 and y - 8 >= 0 keeps the bullet inside.
            assert_eq!(edgeInside.IsOutsidePlayfield(8.0, 8.0), 0);

            g_EnemyPlayfieldMinX = oldMinX;
            g_EnemyPlayfieldMaxX = oldMaxX;
            g_EnemyPlayfieldMinY = oldMinY;
            g_EnemyPlayfieldMaxY = oldMaxY;
        }
    }

    #[test]
    fn initialize_interpolation_timers_match_target() {
        unsafe {
            let mut position: EnemyPositionInterpolationView =
                core::mem::MaybeUninit::zeroed().assume_init();
            position.timer.flags = 0;
            position.timer.current = 77;
            position.timer.previous = 55;
            position.timer.subframe = 1.5;
            position.timer.scale = core::ptr::null_mut();
            EnemyInitializePositionInterpolation(&mut position);
            assert_eq!(position.timer.flags & 1, 1);
            assert_eq!(position.timer.current, 0);
            assert_eq!(position.timer.subframe, 0.0);
            assert_eq!(position.timer.previous, -1);
            assert_eq!(position.timer.scale, addr_of_mut!(g_AnmGameSpeed));

            let mut scalar: EnemyScalarInterpolationView =
                core::mem::MaybeUninit::zeroed().assume_init();
            scalar.timer.flags = 1;
            scalar.timer.current = 9;
            scalar.timer.previous = 8;
            scalar.timer.subframe = 2.0;
            EnemyInitializeScalarInterpolation(&mut scalar);
            assert_eq!(scalar.timer.flags, 1);
            assert_eq!(scalar.timer.current, 0);
            assert_eq!(scalar.timer.subframe, 0.0);
            assert_eq!(scalar.timer.previous, -1);
        }
    }

    #[test]
    fn set_chapter_only_resets_timer_on_change() {
        unsafe {
            let mut state = EnemyChapterStateView::new();
            state.chapter = 3;
            state.chapterTimer = 45;
            EnemySetChapter(&mut state, 3);
            assert_eq!(state.chapter, 3);
            assert_eq!(state.chapterTimer, 45);
            EnemySetChapter(&mut state, 4);
            assert_eq!(state.chapter, 4);
            assert_eq!(state.chapterTimer, 0);
        }
    }

    #[test]
    fn drop_counts_core_clears_counts_and_opaque_word() {
        let _guard = lock();
        unsafe {
            let savedRng = crate::Rng::g_RngView;
            let mut scatter = EnemyItemDropCountRadiusView::default();
            scatter.mainItemType = 0;
            scatter.unknown030 = 0x1234_5678;
            scatter.countsByKind[3] = 0;
            scatter.radiusX = 32.0;
            scatter.radiusY = 32.0;
            let position = PlayerFloat3::from_xyz(100.0, 200.0, 5.0);
            EnemyDropItemCountsCore(
                &position as *const PlayerFloat3,
                addr_of_mut!(scatter.mainItemType),
            );
            assert_eq!(scatter.countsByKind, [0; 11]);
            assert_eq!(scatter.unknown030, 0);
            // Radius words are not cleared.
            assert_eq!(scatter.radiusX, 32.0);
            assert_eq!(scatter.radiusY, 32.0);
            crate::Rng::g_RngView = savedRng;
        }
    }

    #[test]
    fn sound_queue_cue_writes_first_free_slot() {
        let _guard = lock();
        unsafe {
            let mut queue = EnemySoundQueueView::new();
            for slot in 0..12usize {
                queue.activeSoundIds[slot] = -1;
            }
            queue.QueueSoundCue(5, 1.0f32);
            assert_eq!(queue.activeSoundIds[0], 5);
            assert_eq!(queue.samples[0][0], 5);
            assert_eq!(queue.sampleCounts[0], 1);

            // A second sample for the same id appends to the same slot.
            queue.QueueSoundCue(5, 2.0f32);
            assert_eq!(queue.activeSoundIds[0], 5);
            assert_eq!(queue.sampleCounts[0], 2);
            assert_eq!(queue.samples[0][1], 10);

            // QueueSoundSample appends a raw sample value.
            queue.QueueSoundSample(5, 77);
            assert_eq!(queue.sampleCounts[0], 3);
            assert_eq!(queue.samples[0][2], 77);
        }
    }

    #[test]
    fn drop_vector_from_angle_radii() {
        let mut vector = EnemyDropVectorView {
            x: 0.0,
            y: 0.0,
            z: 0.0,
        };
        vector.FromAngleRadii(0.0f32, 4.0f32, 8.0f32);
        assert!(approx(vector.x, 4.0));
        assert!(approx(vector.y, 0.0));
        vector.FromAngleRadii(core::f32::consts::FRAC_PI_2, 4.0f32, 8.0f32);
        assert!(approx(vector.x, 0.0));
        assert!(approx(vector.y, 8.0));
    }
}
