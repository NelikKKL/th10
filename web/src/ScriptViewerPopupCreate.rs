// Port of ScriptViewerPopupCreate.cpp.
//
// ScriptViewerPopupOwnerView / ScriptViewerPopupRecord types and
// g_ScriptViewerPopups live in ScriptViewerOwners.rs; the destructor is in
// ScriptViewerLifecycle.rs as in the original translation units.

use core::ffi::c_void;
use core::mem::{size_of, MaybeUninit};
use core::ptr::{null_mut, write_bytes};

use crate::AnmManager::{
    g_AnmGameSpeed, g_AnmHardwareFlags, g_AnmRenderManagerView, g_AsciiManagerView,
    g_Direct3DDevice, AnmColorView, AnmFloat3View, AnmVmView,
};
use crate::BulletManager::g_Player;
use crate::Chain::{g_Chain, Chain, ChainElem};
use crate::Main::g_MainSupervisorView;
use crate::ScriptViewerOwners::{
    g_ScriptViewerPopups, ScriptViewerPopupOwnerView,
};

impl ScriptViewerPopupOwnerView {
    pub fn zeroed() -> Self {
        unsafe { MaybeUninit::<ScriptViewerPopupOwnerView>::zeroed().assume_init() }
    }

    // Original 0x42B430: the allocation is 0xB884 bytes and the embedded
    // ANM machine is constructed before the full object is zeroed.
    // The original pre-loop clears timer.flags bit 0 for each of the 723
    // records and is immediately followed by the full memset, so the resulting
    // bytes are the same zeroed state.
    pub unsafe fn construct_at(this: *mut ScriptViewerPopupOwnerView) {
        write_bytes(this as *mut u8, 0, size_of::<ScriptViewerPopupOwnerView>());
        *(this as *mut u32) |= 2u32;
        g_ScriptViewerPopups = this as *mut c_void;
    }

    pub unsafe fn new_boxed() -> *mut ScriptViewerPopupOwnerView {
        // Target-sized allocation (~0xB884 bytes); avoid a large stack temporary.
        let layout = core::alloc::Layout::new::<ScriptViewerPopupOwnerView>();
        let ptr = std::alloc::alloc_zeroed(layout) as *mut ScriptViewerPopupOwnerView;
        if ptr.is_null() {
            return null_mut();
        }
        Self::construct_at(ptr);
        ptr
    }

    // Complete 0x42B6F0 behavior: active record fading and timer expiry.
    pub unsafe fn Update(&mut self) -> i32 {
        let records = self.PopupRecords();
        for index in 0..723usize {
            let record = records.add(index);
            if (*record).active != 0 {
                (*record).position.y -= g_AnmGameSpeed * 0.5f32;
                (*record).timer.Tick();
                if (*record).timer.current > 60 {
                    (*record).active = 0;
                }
            }
        }
        1
    }

    // Target 0x42B780: full 723-record digit popup renderer, preserving the
    // target's fog transition and loop-internal player refresh.
    pub unsafe fn Draw(&mut self) -> i32 {
        let records = self.PopupRecords();
        if (g_AnmHardwareFlags & 4) == 0 && g_MainSupervisorView.cachedFogEnabled != 0 {
            let renderer = g_AnmRenderManagerView;
            if !renderer.is_null() {
                (*renderer).FlushVertexBuffer();
            }
            g_MainSupervisorView.cachedFogEnabled = 0;
            let device = g_Direct3DDevice;
            if !device.is_null() {
                (*device).SetRenderState(28, 0);
            }
        }
        let mut player = g_Player;
        let this = self as *mut ScriptViewerPopupOwnerView;
        for index in 0..723usize {
            let record = records.add(index);
            if (*record).active == 0 {
                continue;
            }
            let spacing = if (*record).timer.current < 8 {
                8.0f32 / (*record).timer.subframe
            } else {
                8.0f32
            };
            let vm = &mut (*this).vm as *mut AnmVmView;
            (*vm).positionOffset.x =
                (*record).position.x - ((*record).digitCount as i32) as f32 * spacing * 0.5f32
                    + 224.0f32;
            (*vm).positionOffset.y = (*record).position.y + 16.0f32;
            (*vm).primaryColor = AnmColorView::from_value((*record).color);
            let mut dx = 0.0f32;
            let mut dy = 0.0f32;
            if !player.is_null() {
                dx = (*player).drawPosition.x - (*record).position.x;
                dy = (*player).drawPosition.y - (*record).position.y;
            }
            let distance = (dy * dy + dx * dx) as i32;
            let alpha: i32 = if distance > 4096 {
                208
            } else if distance > 1024 {
                80 + ((distance - 1024) << 7) / 3072
            } else {
                80
            };
            let count = (*record).digitCount;
            let digitBase = core::ptr::addr_of_mut!((*record).digits) as *mut u8;
            let mut digit = digitBase.wrapping_add((count as u32).wrapping_sub(1) as usize);
            if count > 0 {
                let mut activeDigits = count as i32;
                loop {
                    let loaded = (*this).loadedDigitAnm;
                    let spriteIndex = if (*record).timer.current >= 52 && *digit != 10 {
                        if (*record).timer.current < 56 {
                            *digit as usize + 207
                        } else {
                            *digit as usize + 217
                        }
                    } else {
                        *digit as usize + 196
                    };
                    let sprite = if loaded.is_null() {
                        null_mut()
                    } else {
                        (*loaded).sprites.add(spriteIndex)
                    };
                    (*vm).loadedSprite = sprite;
                    (*vm).primaryColor.set_alpha(alpha as u8);
                    if !sprite.is_null() {
                        (*vm).spriteWidth = (*sprite).width;
                    }
                    (*vm).flags35C |= 8;
                    let renderer = g_AnmRenderManagerView;
                    if !renderer.is_null() {
                        (*renderer).DrawNoRotation(vm);
                    }
                    let nextX = spacing + (*vm).positionOffset.x;
                    digit = digit.wrapping_sub(1);
                    (*vm).positionOffset.x = nextX;
                    activeDigits -= 1;
                    if activeDigits == 0 {
                        break;
                    }
                }
                player = g_Player;
            }
        }
        1
    }

    // Target 0x42B9C0 is called from ItemManager with this same 0x477840 owner.
    // Popup row insertions wrap at 720, while Update/Draw iterate all 723 rows.
    // Preserve that observed distinction and the original timer initialization.
    pub unsafe fn EmitValuePopup(
        &mut self,
        position: *const AnmFloat3View,
        value: i32,
        color: u32,
    ) {
        if self.nextPopupIndex >= 0x2d0 {
            self.nextPopupIndex = 0;
        }
        let row = self.PopupRecords().add(self.nextPopupIndex as usize);
        let mut count = 0usize;
        (*row).active = 1;
        if value >= 0 {
            let mut value = value;
            while value != 0 {
                (*row).digits[count] = (value % 10) as u8;
                count += 1;
                value /= 10;
            }
        } else {
            (*row).digits[0] = 10;
            count = 1;
        }
        if count == 0 {
            (*row).digits[0] = 0;
            count = 1;
        }
        (*row).digitCount = count as u8;
        (*row).color = color;
        (*row).timer.SetCurrent(0);
        (*row).position = *position;
        self.nextPopupIndex += 1;
    }

    // Original 0x42B4D0: connect update/draw tasks and initialize the shared VM.
    pub unsafe fn Initialize(&mut self) -> i32 {
        let ascii = g_AsciiManagerView;
        self.loadedDigitAnm = if ascii.is_null() {
            null_mut()
        } else {
            (*ascii).asciiAnm
        };
        let task: *mut ChainElem = Chain::AllocElem(Some(ScriptViewerPopupUpdate42B9A0));
        (*task).arg = self as *mut ScriptViewerPopupOwnerView as *mut c_void;
        (*task).flags &= !2u32;
        if !g_Chain.is_null() {
            (*g_Chain).AddToCalcChain(task, 15);
        }
        self.updateTask = task;

        let task: *mut ChainElem = Chain::AllocElem(Some(ScriptViewerPopupDraw42B9B0));
        (*task).arg = self as *mut ScriptViewerPopupOwnerView as *mut c_void;
        (*task).flags &= !2u32;
        if !g_Chain.is_null() {
            (*g_Chain).AddToDrawChain(task, 35);
        }
        self.drawTask = task;

        let popupVm = &mut self.vm as *mut AnmVmView;
        let loaded = self.loadedDigitAnm;
        (*popupVm).Initialize();
        (*popupVm).anmFile = loaded;
        if !loaded.is_null() {
            (*loaded).SetSprite(popupVm, 196);
        }
        0
    }
}

// Original update callback 0x42B9A0 receives its record owner in ECX.
pub unsafe extern "C" fn ScriptViewerPopupUpdate42B9A0(owner: *mut c_void) -> i32 {
    if owner.is_null() {
        return 0;
    }
    (*(owner as *mut ScriptViewerPopupOwnerView)).Update()
}

// Target 0x42B9B0: the draw scheduler's independent callback adapter.
pub unsafe extern "C" fn ScriptViewerPopupDraw42B9B0(owner: *mut c_void) -> i32 {
    if owner.is_null() {
        return 0;
    }
    (*(owner as *mut ScriptViewerPopupOwnerView)).Draw()
}

// Original 0x42B660: full target-sized allocation, real outlined constructor,
// registration, destructor, and scalar free on initialization failure.
pub unsafe fn GameCreateOwner42B660() -> *mut ScriptViewerPopupOwnerView {
    let owner = ScriptViewerPopupOwnerView::new_boxed();
    if owner.is_null() {
        return null_mut();
    }
    if (*owner).Initialize() != 0 {
        if !owner.is_null() {
            drop(Box::from_raw(owner));
        }
        return null_mut();
    }
    owner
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
    fn emit_value_popup_digits_zero_negative_and_wrap() {
        let _guard = lock();
        unsafe {
            let prevGlobal = g_ScriptViewerPopups;
            let prevSpeed = g_AnmGameSpeed;
            g_AnmGameSpeed = 1.0f32;

            let owner = ScriptViewerPopupOwnerView::new_boxed();
            assert!(!owner.is_null());
            assert_eq!((*owner).unknown000[0] & 2, 2);
            assert_eq!(g_ScriptViewerPopups, owner as *mut c_void);
            assert_eq!((*owner).nextPopupIndex, 0);

            let pos = AnmFloat3View::from_xyz(10.0, -20.0, 3.0);
            (*owner).EmitValuePopup(&pos, 12345, 0x1234_5678);
            let row = (*owner).PopupRecords();
            assert_eq!((*row).active, 1);
            assert_eq!((*row).digitCount, 5);
            assert_eq!((*row).digits[0], 5);
            assert_eq!((*row).digits[1], 4);
            assert_eq!((*row).digits[2], 3);
            assert_eq!((*row).digits[3], 2);
            assert_eq!((*row).digits[4], 1);
            assert_eq!((*row).color, 0x1234_5678);
            assert_eq!((*row).timer.current, 0);
            assert_eq!((*row).position.x, 10.0);
            assert_eq!((*owner).nextPopupIndex, 1);

            // Zero encodes a single digit 0.
            (*owner).EmitValuePopup(&pos, 0, 0xffff_ffff);
            let row = (*owner).PopupRecords().add(1);
            assert_eq!((*row).digitCount, 1);
            assert_eq!((*row).digits[0], 0);

            // Negative values encode digit 10.
            (*owner).EmitValuePopup(&pos, -7, 0);
            let row = (*owner).PopupRecords().add(2);
            assert_eq!((*row).digitCount, 1);
            assert_eq!((*row).digits[0], 10);

            // Ring cursor wraps at 0x2d0 (720) even though 723 rows exist.
            (*owner).nextPopupIndex = 0x2d0;
            (*owner).EmitValuePopup(&pos, 7, 0);
            assert_eq!((*owner).nextPopupIndex, 1);
            let row = (*owner).PopupRecords();
            assert_eq!((*row).digits[0], 7);
            assert_eq!((*row).digitCount, 1);

            drop(Box::from_raw(owner));
            assert!(g_ScriptViewerPopups.is_null());
            g_ScriptViewerPopups = prevGlobal;
            g_AnmGameSpeed = prevSpeed;
        }
    }

    #[test]
    fn popup_update_fades_and_expires_records() {
        let _guard = lock();
        unsafe {
            let prevGlobal = g_ScriptViewerPopups;
            let prevSpeed = g_AnmGameSpeed;
            g_AnmGameSpeed = 1.0f32;

            let owner = ScriptViewerPopupOwnerView::new_boxed();
            let records = (*owner).PopupRecords();

            (*records).active = 1;
            (*records).position = AnmFloat3View::from_xyz(0.0, 100.0, 0.0);
            (*records).timer.SetCurrent(0);

            let inactive = records.add(1);
            (*inactive).active = 0;
            (*inactive).position = AnmFloat3View::from_xyz(0.0, 50.0, 0.0);

            assert_eq!((*owner).Update(), 1);
            assert!(((*records).position.y - 99.5).abs() < 1e-5);
            assert_eq!((*records).timer.current, 1);
            assert_eq!((*inactive).position.y, 50.0);

            // Row expires when timer.current > 60 after Tick.
            (*records).timer.SetCurrent(60);
            assert_eq!((*owner).Update(), 1);
            assert_eq!((*records).timer.current, 61);
            assert_eq!((*records).active, 0);

            drop(Box::from_raw(owner));
            g_ScriptViewerPopups = prevGlobal;
            g_AnmGameSpeed = prevSpeed;
        }
    }

    #[cfg(target_pointer_width = "32")]
    #[test]
    fn popup_layout_matches_native_32bit() {
        use core::mem::{offset_of, size_of};
        assert_eq!(size_of::<crate::ScriptViewerOwners::ScriptViewerPopupRecord>(), 0x40);
        assert_eq!(
            offset_of!(crate::ScriptViewerOwners::ScriptViewerPopupRecord, timer),
            0x1c
        );
        assert_eq!(size_of::<ScriptViewerPopupOwnerView>(), 0xb884);
        assert_eq!(offset_of!(ScriptViewerPopupOwnerView, loadedDigitAnm), 0x10);
        assert_eq!(offset_of!(ScriptViewerPopupOwnerView, vm), 0x18);
        assert_eq!(offset_of!(ScriptViewerPopupOwnerView, opaque3C4), 0x3c4);
        assert_eq!(
            offset_of!(ScriptViewerPopupOwnerView, vm)
                + offset_of!(AnmVmView, generatedVertices),
            0x370
        );
    }
}
