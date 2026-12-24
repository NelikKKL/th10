// Port of GameObjectReset.cpp.
//
// Target 0x00417770 walks the existing laser owner's intrusive list. The
// virtual Unlink slot call precedes the link rereads and ordinary scalar
// deallocation.
//
// NOTE: when this file was originally scheduled, EnemyLaser.hpp's storage
// views were not ported yet. They have since landed in EnemyLaser.rs
// (EnemyLaserCommonStorageView / EnemyLaserManagerStorageView /
// EnemyLaserConstructionBaseView / EnemyLaserDeleteNode), so this port uses
// those real views instead of temporary minimal ones.

use crate::EnemyLaser::{
    EnemyLaserCommonStorageView, EnemyLaserConstructionBaseView,
    EnemyLaserDeleteNode, EnemyLaserManagerStorageView,
};
use crate::Gui::GameChainOwnerView;

// Target 0x00417770: walk the laser owner's intrusive list.
pub unsafe fn GameClearLinkedObjects(owner: *mut GameChainOwnerView) {
    let manager = owner as *mut EnemyLaserManagerStorageView;
    if manager.is_null() {
        return;
    }
    let mut node = (*manager).sentinel.next;
    while !node.is_null() {
        let next = (*node).next;
        let base = node as *mut EnemyLaserConstructionBaseView;
        (*base).Unlink();
        (*(*node).previous).next = (*node).next;
        if !(*node).next.is_null() {
            (*(*node).next).previous = (*node).previous;
        }
        EnemyLaserDeleteNode(base);
        node = next;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use core::ptr::{addr_of_mut, null_mut};

    #[cfg(target_pointer_width = "32")]
    #[test]
    fn laser_storage_view_offsets_match_native_32bit() {
        assert_eq!(
            core::mem::offset_of!(EnemyLaserCommonStorageView, previous),
            0x04
        );
        assert_eq!(core::mem::offset_of!(EnemyLaserCommonStorageView, next), 0x08);
        assert_eq!(
            core::mem::offset_of!(EnemyLaserManagerStorageView, sentinel) +
                core::mem::offset_of!(EnemyLaserConstructionBaseView, next),
            0x18
        );
    }

    #[test]
    fn clear_linked_objects_walks_and_updates_sentinel_links() {
        unsafe {
            let mut manager =
                Box::new(EnemyLaserManagerStorageView::zeroed());
            let manager_ptr = &mut *manager as *mut EnemyLaserManagerStorageView;

            let node1 =
                Box::into_raw(Box::new(EnemyLaserCommonStorageView::zeroed()));
            let node2 =
                Box::into_raw(Box::new(EnemyLaserCommonStorageView::zeroed()));
            let sentinel = addr_of_mut!((*manager_ptr).sentinel)
                as *mut EnemyLaserConstructionBaseView
                as *mut EnemyLaserCommonStorageView;

            (*node1).previous = sentinel;
            (*node1).next = node2;
            (*node2).previous = node1;
            (*node2).next = null_mut();
            (*manager_ptr).sentinel.next = node1;

            // Note: the zeroed nodes have a null vtable, so
            // EnemyLaserDeleteNode does not free them; the test frees the
            // boxes explicitly after checking the list state.
            GameClearLinkedObjects(manager_ptr as *mut GameChainOwnerView);
            assert!((*manager_ptr).sentinel.next.is_null());

            drop(Box::from_raw(node1));
            drop(Box::from_raw(node2));
            drop(manager);
        }
    }

    #[test]
    fn clear_linked_objects_on_empty_list_is_noop() {
        unsafe {
            let mut manager =
                Box::new(EnemyLaserManagerStorageView::zeroed());
            let manager_ptr = &mut *manager as *mut EnemyLaserManagerStorageView;
            (*manager_ptr).sentinel.next = null_mut();
            GameClearLinkedObjects(manager_ptr as *mut GameChainOwnerView);
            assert!((*manager_ptr).sentinel.next.is_null());
            drop(manager);
        }
    }
}
