// Port of VmIdInterrupt.hpp + VmIdInterrupt.cpp.
//
// Target 0x00409E50..0x00409E90 is shared by Enemy and FrontEnd VM-id
// retirement.

use core::ptr::null_mut;

use crate::AnmManager::{g_AnmRenderManagerView, AnmVmView};
use crate::AnmVmId::AnmVmIdView;

// __declspec(noinline) void EnemyMarkPendingInterrupt(int *id)
pub unsafe fn EnemyMarkPendingInterrupt(id: *mut i32) {
    if id.is_null() {
        return;
    }

    let manager = g_AnmRenderManagerView;
    if manager.is_null() {
        return;
    }

    let vm = (*manager).FindVm(AnmVmIdView::from_value(*id));
    if vm.is_null() {
        return;
    }

    (*vm).pendingInterrupt = 1;
    if !(*vm).layerNode.previous.is_null() {
        return;
    }

    let mut node = (*vm).layerNode.next;
    while !node.is_null() {
        let child = (*node).owner as *mut AnmVmView;
        if !child.is_null() {
            (*child).pendingInterrupt = 1;
        }
        node = (*node).next;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use core::ffi::c_void;
    use core::mem::MaybeUninit;

    use crate::AnmManager::{AnmRenderManagerView, AnmVmLayerNodeView};
    use crate::Platform::g_PlatformTestLock;

    #[test]
    fn null_render_manager_returns_without_panic() {
        let _guard = g_PlatformTestLock
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        unsafe {
            let previous = g_AnmRenderManagerView;
            g_AnmRenderManagerView = null_mut();
            let mut id: i32 = 42;
            EnemyMarkPendingInterrupt(&mut id);
            assert_eq!(id, 42);
            g_AnmRenderManagerView = previous;
        }
    }

    #[test]
    fn marks_vm_and_layer_children() {
        let _guard = g_PlatformTestLock
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        unsafe {
            let previous = g_AnmRenderManagerView;

            let mut manager_uninit = Box::<AnmRenderManagerView>::new_uninit();
            manager_uninit.as_mut_ptr().write_bytes(0, 1);
            let mut manager = manager_uninit.assume_init();

            let mut vm: Box<AnmVmView> =
                Box::new(MaybeUninit::<AnmVmView>::zeroed().assume_init());
            vm.id = 7;
            let vm_ptr = &mut *vm as *mut AnmVmView;

            let mut list_node = Box::new(AnmVmLayerNodeView {
                owner: vm_ptr as *mut c_void,
                next: null_mut(),
                previous: null_mut(),
            });
            manager.primaryVmListHead = &mut *list_node;

            let mut child: Box<AnmVmView> =
                Box::new(MaybeUninit::<AnmVmView>::zeroed().assume_init());
            child.id = 99;
            let child_ptr = &mut *child as *mut AnmVmView;
            let mut layer_child = Box::new(AnmVmLayerNodeView {
                owner: child_ptr as *mut c_void,
                next: null_mut(),
                previous: null_mut(),
            });
            vm.layerNode.next = &mut *layer_child;

            g_AnmRenderManagerView = &mut *manager;
            let mut id: i32 = 7;
            EnemyMarkPendingInterrupt(&mut id);
            assert_eq!(vm.pendingInterrupt, 1);
            assert_eq!(child.pendingInterrupt, 1);

            // Non-root VM (layerNode.previous != 0) does not walk children.
            vm.pendingInterrupt = 0;
            child.pendingInterrupt = 0;
            vm.layerNode.previous = &mut *layer_child;
            EnemyMarkPendingInterrupt(&mut id);
            assert_eq!(vm.pendingInterrupt, 1);
            assert_eq!(child.pendingInterrupt, 0);

            // Unknown id leaves every VM untouched.
            vm.pendingInterrupt = 0;
            let mut unknown: i32 = 1234;
            EnemyMarkPendingInterrupt(&mut unknown);
            assert_eq!(vm.pendingInterrupt, 0);

            // Detach the heap VM from the manager list: RemoveVm frees
            // heap-fallback VMs, while this test drops `vm` itself below.
            manager.primaryVmListHead = null_mut();
            manager.primaryVmListTail = null_mut();
            g_AnmRenderManagerView = previous;
            drop(manager);
            drop(vm);
            drop(list_node);
            drop(child);
            drop(layer_child);
        }
    }
}
