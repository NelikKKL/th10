// Port of StageCameraDefaults.cpp.
//
// The original executable publishes two adjacent 0x118-byte camera states.
// Their identities and field positions come from the StageDraw/StageScript
// consumers; their physical TU and allocation ownership remain unknown.

use crate::AnmManager::AnmFloat3View;
use crate::StageScript::StageCameraStateView;

// Native target addresses 0x00491D7C and 0x00491E94. The matching declarations
// live in StageScript.hpp / StageDraw.cpp / StageLifecycle.cpp; StageScript.rs
// and StageDraw.rs re-export these two globals instead of duplicating them.
pub static mut g_StagePublishedCamera: StageCameraStateView = StageCameraStateView::new();
pub static mut g_StageSecondaryCamera: StageCameraStateView = StageCameraStateView::new();

// Original TH10 v1.00a at 0x004216F0. This resets the two published views,
// NOT the stage's per-instance matrix state or the unrelated interpolators.
pub fn StageResetPublishedCameras() {
    unsafe {
        let secondary = core::ptr::addr_of_mut!(g_StageSecondaryCamera);
        (*secondary).position = AnmFloat3View::from_xyz(0.0f32, 0.0f32, 1000.0f32);
        (*secondary).direction = AnmFloat3View::from_xyz(0.0f32, 0.0f32, 0.0f32);
        (*secondary).up = AnmFloat3View::from_xyz(0.0f32, 1.0f32, 0.0f32);
        (*secondary).value048 = 0.5235988f32;
        (*secondary).viewport.x = 0;
        (*secondary).viewport.y = 0;
        (*secondary).viewport.width = 640;
        (*secondary).viewport.height = 480;
        (*secondary).viewport.minZ = 0.0f32;
        (*secondary).viewport.maxZ = 1.0f32;
        (*secondary).unknown0E4 = 1;
        (*secondary).rockingOffset = AnmFloat3View::from_xyz(0.0f32, 0.0f32, 0.0f32);

        let published = core::ptr::addr_of_mut!(g_StagePublishedCamera);
        (*published).position = AnmFloat3View::from_xyz(0.0f32, 0.0f32, 1000.0f32);
        (*published).direction = AnmFloat3View::from_xyz(0.0f32, 0.0f32, 0.0f32);
        (*published).up = AnmFloat3View::from_xyz(0.0f32, 1.0f32, 0.0f32);
        (*published).value048 = 0.5235988f32;
        (*published).viewport.x = 32;
        (*published).viewport.y = 16;
        (*published).viewport.width = 384;
        (*published).viewport.height = 448;
        (*published).viewport.minZ = 0.0f32;
        (*published).viewport.maxZ = 1.0f32;
        (*published).unknown0E4 = 0;
        (*published).rockingOffset = AnmFloat3View::from_xyz(0.0f32, 0.0f32, 0.0f32);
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
    fn camera_state_view_layout() {
        assert_eq!(core::mem::size_of::<StageCameraStateView>(), 0x118);
        assert_eq!(
            core::mem::offset_of!(StageCameraStateView, position),
            0x00
        );
        assert_eq!(
            core::mem::offset_of!(StageCameraStateView, direction),
            0x0c
        );
        assert_eq!(core::mem::offset_of!(StageCameraStateView, up), 0x18);
        assert_eq!(
            core::mem::offset_of!(StageCameraStateView, normalizedDirection),
            0x24
        );
        assert_eq!(
            core::mem::offset_of!(StageCameraStateView, cameraRight),
            0x30
        );
        assert_eq!(
            core::mem::offset_of!(StageCameraStateView, rockingOffset),
            0x3c
        );
        assert_eq!(
            core::mem::offset_of!(StageCameraStateView, value048),
            0x48
        );
        assert_eq!(
            core::mem::offset_of!(StageCameraStateView, viewMatrix),
            0x4c
        );
        assert_eq!(
            core::mem::offset_of!(StageCameraStateView, projectionMatrix),
            0x8c
        );
        assert_eq!(
            core::mem::offset_of!(StageCameraStateView, viewport),
            0xcc
        );
        assert_eq!(
            core::mem::offset_of!(StageCameraStateView, unknown0E4),
            0xe4
        );
        assert_eq!(
            core::mem::offset_of!(StageCameraStateView, value0E8),
            0xe8
        );
        assert_eq!(
            core::mem::offset_of!(StageCameraStateView, value0EC),
            0xec
        );
        assert_eq!(
            core::mem::offset_of!(StageCameraStateView, positionDelta),
            0xf0
        );
        assert_eq!(core::mem::offset_of!(StageCameraStateView, fog), 0xfc);
    }

    #[test]
    fn reset_published_cameras_sets_both_views() {
        let _guard = lock();
        unsafe {
            let previousPublished = g_StagePublishedCamera;
            let previousSecondary = g_StageSecondaryCamera;

            StageResetPublishedCameras();

            let published = g_StagePublishedCamera;
            assert_eq!(published.position.x, 0.0);
            assert_eq!(published.position.y, 0.0);
            assert_eq!(published.position.z, 1000.0);
            assert_eq!(published.direction.x, 0.0);
            assert_eq!(published.direction.y, 0.0);
            assert_eq!(published.direction.z, 0.0);
            assert_eq!(published.up.y, 1.0);
            assert_eq!(published.value048, 0.5235988f32);
            assert_eq!(published.viewport.x, 32);
            assert_eq!(published.viewport.y, 16);
            assert_eq!(published.viewport.width, 384);
            assert_eq!(published.viewport.height, 448);
            assert_eq!(published.viewport.minZ, 0.0);
            assert_eq!(published.viewport.maxZ, 1.0);
            assert_eq!(published.unknown0E4, 0);
            assert_eq!(published.rockingOffset.x, 0.0);
            assert_eq!(published.rockingOffset.y, 0.0);
            assert_eq!(published.rockingOffset.z, 0.0);

            let secondary = g_StageSecondaryCamera;
            assert_eq!(secondary.position.z, 1000.0);
            assert_eq!(secondary.direction.z, 0.0);
            assert_eq!(secondary.up.y, 1.0);
            assert_eq!(secondary.value048, 0.5235988f32);
            assert_eq!(secondary.viewport.x, 0);
            assert_eq!(secondary.viewport.y, 0);
            assert_eq!(secondary.viewport.width, 640);
            assert_eq!(secondary.viewport.height, 480);
            assert_eq!(secondary.viewport.minZ, 0.0);
            assert_eq!(secondary.viewport.maxZ, 1.0);
            assert_eq!(secondary.unknown0E4, 1);
            assert_eq!(secondary.rockingOffset.z, 0.0);

            g_StagePublishedCamera = previousPublished;
            g_StageSecondaryCamera = previousSecondary;
        }
    }
}
