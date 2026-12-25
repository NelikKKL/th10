// Port of AnmSpecialVmCreate.cpp.
//
// The native 0x00474430 descriptor table is indexed at 16 bytes per record.
// ProductData.asm contains one record: scriptIndex 0x0160, setup callback
// InstallAnmVmVertexBuffer, null position/draw callbacks.

use crate::AnmManager::{
    g_AnmRenderManagerView, AnmLoadedView, AnmVmCallback, AnmVmView,
};
use crate::AnmVmId::AnmVmIdView;
use crate::AnmVmVertexBuffer::InstallAnmVmVertexBuffer;

pub type AnmSpecialSetupCallback =
    Option<unsafe extern "system" fn(vm: *mut AnmVmView, argument: i32)>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AnmSpecialVmDescriptorView {
    pub scriptIndex: i16,
    pub reserved02: u16,
    pub setupCallback: AnmSpecialSetupCallback,
    pub positionCallback: AnmVmCallback,
    pub drawCallback: AnmVmCallback,
}

// C++ table stores InstallAnmVmVertexBuffer (int __fastcall(AnmVmView*,
// const unsigned int*)) in the setupCallback slot whose natural type takes an
// int second argument. This trampoline keeps the ABI typed in Rust.
unsafe extern "system" fn anm_special_setup_install_vertex_buffer(
    vm: *mut AnmVmView,
    argument: i32,
) {
    InstallAnmVmVertexBuffer(vm, argument as usize as *const u32);
}

// ProductData.asm: g_AnmSpecialVmDescriptors.
// DB 060h,001h,000h,000h ; DD OFFSET InstallAnmVmVertexBuffer ; 8 zero bytes
pub static g_AnmSpecialVmDescriptors: [AnmSpecialVmDescriptorView; 1] =
    [AnmSpecialVmDescriptorView {
        scriptIndex: 0x0160,
        reserved02: 0,
        setupCallback: Some(anm_special_setup_install_vertex_buffer),
        positionCallback: None,
        drawCallback: None,
    }];

// Target 0x0040B110: complete 148-byte specialized ANM VM factory.
pub unsafe fn CreateConfiguredAnmVm(
    descriptorIndex: i32,
    loaded: *mut AnmLoadedView,
    setupArgument: i32,
) -> AnmVmIdView {
    let entry = &g_AnmSpecialVmDescriptors[descriptorIndex as usize];
    let scriptIndex = entry.scriptIndex as i32;
    let manager = g_AnmRenderManagerView;
    if manager.is_null() {
        return AnmVmIdView::new();
    }
    let vm = (*manager).AllocateVm();
    if vm.is_null() {
        return AnmVmIdView::new();
    }
    (*vm).renderLayer = 15;
    (*vm).flags35C |= 0x4000_0000u32;
    if !loaded.is_null() {
        (*loaded).InitializeVm(vm, scriptIndex);
    }

    let manager = g_AnmRenderManagerView;
    if manager.is_null() {
        return AnmVmIdView::new();
    }
    let mut id = (*manager).AddVmVariant0(vm);
    let created = (*manager).FindVm(id);
    if created.is_null() {
        id.value = 0;
    }
    if let Some(setupCallback) = entry.setupCallback {
        setupCallback(created, setupArgument);
    }
    if !created.is_null() {
        (*created).positionCallback = entry.positionCallback;
        (*created).drawCallback = entry.drawCallback;
    }
    id
}

// Target 0x0040B070: owner wrapper. The owner's loaded ANM is at +0x10.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AnmSpecialVmOwnerView {
    pub unknown000: [u8; 0x10],
    pub loaded: *mut AnmLoadedView,
}

pub unsafe fn CreateConfiguredAnmVmFromOwner(
    descriptorIndex: i32,
    owner: *mut AnmSpecialVmOwnerView,
    result: *mut AnmVmIdView,
    setupArgument: i32,
) {
    let entry = &g_AnmSpecialVmDescriptors[descriptorIndex as usize];
    let loaded = if owner.is_null() {
        core::ptr::null_mut()
    } else {
        (*owner).loaded
    };
    let manager = g_AnmRenderManagerView;
    if manager.is_null() {
        return;
    }
    let vm = (*manager).AllocateVm();
    if vm.is_null() {
        return;
    }
    (*vm).renderLayer = 15;
    (*vm).flags35C |= 0x4000_0000u32;
    if !loaded.is_null() {
        (*loaded).InitializeVm(vm, entry.scriptIndex as i32);
    }

    let manager = g_AnmRenderManagerView;
    if manager.is_null() {
        return;
    }
    let mut id = (*manager).AddVmVariant0(vm);
    let created = (*manager).FindVm(id);
    if created.is_null() {
        id.value = 0;
    }
    if let Some(setupCallback) = entry.setupCallback {
        setupCallback(created, setupArgument);
    }
    if !created.is_null() {
        (*created).positionCallback = entry.positionCallback;
        (*created).drawCallback = entry.drawCallback;
    }
    if !result.is_null() {
        *result = id;
    }
}

// Target 0x0040B1B0: explicit script and callback slots.
pub unsafe fn CreateConfiguredAnmVmWithCallbacks(
    result: *mut AnmVmIdView,
    loaded: *mut AnmLoadedView,
    scriptIndex: i32,
    setupArgument: i32,
    setupCallback: AnmSpecialSetupCallback,
    positionCallback: AnmVmCallback,
    drawCallback: AnmVmCallback,
) {
    let manager = g_AnmRenderManagerView;
    if manager.is_null() {
        return;
    }
    let vm = (*manager).AllocateVm();
    if vm.is_null() {
        return;
    }
    (*vm).renderLayer = 15;
    (*vm).flags35C |= 0x4000_0000u32;
    if !loaded.is_null() {
        (*loaded).InitializeVm(vm, scriptIndex);
    }

    let manager = g_AnmRenderManagerView;
    if manager.is_null() {
        return;
    }
    let mut id = (*manager).AddVmVariant0(vm);
    let created = (*manager).FindVm(id);
    if created.is_null() {
        id.value = 0;
    }
    if let Some(setupCallback) = setupCallback {
        setupCallback(created, setupArgument);
    }
    if !created.is_null() {
        (*created).positionCallback = positionCallback;
        (*created).drawCallback = drawCallback;
    }
    if !result.is_null() {
        *result = id;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn descriptor_layout_and_first_record() {
        #[cfg(target_pointer_width = "32")]
        {
            assert_eq!(core::mem::size_of::<AnmSpecialVmDescriptorView>(), 0x10);
            assert_eq!(
                core::mem::offset_of!(AnmSpecialVmDescriptorView, setupCallback),
                0x04
            );
            assert_eq!(
                core::mem::offset_of!(AnmSpecialVmDescriptorView, positionCallback),
                0x08
            );
            assert_eq!(
                core::mem::offset_of!(AnmSpecialVmDescriptorView, drawCallback),
                0x0C
            );
            assert_eq!(core::mem::size_of::<AnmSpecialVmOwnerView>(), 0x14);
        }
        #[cfg(target_pointer_width = "64")]
        {
            // Three 8-byte function pointers after the 4-byte i16/u16 header.
            assert_eq!(core::mem::size_of::<AnmSpecialVmDescriptorView>(), 0x20);
            assert_eq!(
                core::mem::offset_of!(AnmSpecialVmDescriptorView, setupCallback),
                0x08
            );
            assert_eq!(
                core::mem::offset_of!(AnmSpecialVmDescriptorView, positionCallback),
                0x10
            );
            assert_eq!(
                core::mem::offset_of!(AnmSpecialVmDescriptorView, drawCallback),
                0x18
            );
            assert_eq!(core::mem::size_of::<AnmSpecialVmOwnerView>(), 0x18);
        }
        assert_eq!(g_AnmSpecialVmDescriptors.len(), 1);
        assert_eq!(g_AnmSpecialVmDescriptors[0].scriptIndex, 0x0160);
        assert_eq!(g_AnmSpecialVmDescriptors[0].reserved02, 0);
        assert!(g_AnmSpecialVmDescriptors[0].setupCallback.is_some());
        assert!(g_AnmSpecialVmDescriptors[0].positionCallback.is_none());
        assert!(g_AnmSpecialVmDescriptors[0].drawCallback.is_none());
        assert_eq!(core::mem::offset_of!(AnmSpecialVmOwnerView, loaded), 0x10);
    }
}
