// Port of ReplayChain.hpp (types and inline constructor only).
//
// The inline bitfield group
//   unsigned int isHeapAllocated : 1;
//   unsigned int unknownFlag1 : 1;
//   unsigned int unknownFlags : 30;
// is stored as a single u32 `flags` field with accessor methods, following the
// Chain.rs pattern for ChainElem.

use core::ffi::c_void;
use core::ptr::null_mut;

use crate::ReplayManager::{ReplayListNode, ReplayManager};

// Existing ReplayManager.cpp declaration and assertions shared unchanged.
// TH10 chain dispatch and all three replay callback entries pass the owner in
// ECX.
pub type ReplayChainCallback = Option<unsafe extern "C" fn(manager: *mut ReplayManager) -> i32>;

#[repr(C)]
pub struct ReplayChainElement {
    pub priority: i32,
    // bit 0: isHeapAllocated, bit 1: unknownFlag1, bits 2..31: unknownFlags
    pub flags: u32,
    pub callback: ReplayChainCallback,
    pub addedCallback: ReplayChainCallback,
    pub deletedCallback: ReplayChainCallback,
    pub link: ReplayListNode,
    pub argument: *mut ReplayManager,
}

impl ReplayChainElement {
    // Rust-safe placeholder. The C++ in-class constructor sets link.value = this;
    // a by-value Rust value moves after construction, so the exact self-link is
    // established by construct_at (or by writing into heap storage).
    pub fn new() -> Self {
        Self {
            priority: 0,
            flags: 0,
            callback: None,
            addedCallback: None,
            deletedCallback: None,
            link: ReplayListNode::new(),
            argument: null_mut(),
        }
    }

    // Mirrors the C++ in-class default constructor in place:
    //   priority = 0;
    //   isHeapAllocated = 0;
    //   callback = addedCallback = deletedCallback = NULL;
    //   link.value = this; link.next = link.previous = NULL;
    // The remaining bitfield bits (unknownFlag1/unknownFlags) and `argument`
    // are not written by the C++ constructor and are left untouched here.
    pub unsafe fn construct_at(this: *mut ReplayChainElement) {
        (*this).priority = 0;
        (*this).flags &= !1u32;
        (*this).callback = None;
        (*this).addedCallback = None;
        (*this).deletedCallback = None;
        (*this).link.value = this as *mut c_void;
        (*this).link.next = null_mut();
        (*this).link.previous = null_mut();
    }

    pub fn isHeapAllocated(&self) -> bool {
        (self.flags & 1) != 0
    }

    pub fn set_isHeapAllocated(&mut self, value: bool) {
        if value {
            self.flags |= 1;
        } else {
            self.flags &= !1u32;
        }
    }

    pub fn unknownFlag1(&self) -> bool {
        (self.flags & 2) != 0
    }

    pub fn set_unknownFlag1(&mut self, value: bool) {
        if value {
            self.flags |= 2;
        } else {
            self.flags &= !2u32;
        }
    }

    pub fn unknownFlags(&self) -> u32 {
        self.flags >> 2
    }

    pub fn set_unknownFlags(&mut self, value: u32) {
        self.flags = (self.flags & 3u32) | ((value & 0x3fff_ffffu32) << 2);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn constructor_sets_fields_and_self_link() {
        let mut storage = core::mem::MaybeUninit::<ReplayChainElement>::zeroed();
        let ptr = storage.as_mut_ptr();
        unsafe {
            (*ptr).flags = 0xffff_fffe; // bits 1..31 set, bit0 pending clear
            (*ptr).argument = 0x1234 as *mut ReplayManager;
            ReplayChainElement::construct_at(ptr);

            assert_eq!((*ptr).priority, 0);
            assert!(!(*ptr).isHeapAllocated());
            assert!((*ptr).callback.is_none());
            assert!((*ptr).addedCallback.is_none());
            assert!((*ptr).deletedCallback.is_none());
            assert_eq!((*ptr).link.value, ptr as *mut c_void);
            assert!((*ptr).link.next.is_null());
            assert!((*ptr).link.previous.is_null());
            // C++ leaves unknown bits and argument untouched.
            assert_eq!((*ptr).flags, 0xffff_fffe);
            assert_eq!((*ptr).argument, 0x1234 as *mut ReplayManager);
        }
    }

    #[test]
    fn new_constructor_zeroes_all_fields() {
        let element = ReplayChainElement::new();
        assert_eq!(element.priority, 0);
        assert_eq!(element.flags, 0);
        assert!(!element.isHeapAllocated());
        assert!(!element.unknownFlag1());
        assert_eq!(element.unknownFlags(), 0);
        assert!(element.callback.is_none());
        assert!(element.addedCallback.is_none());
        assert!(element.deletedCallback.is_none());
        assert!(element.link.value.is_null());
        assert!(element.link.next.is_null());
        assert!(element.link.previous.is_null());
        assert!(element.argument.is_null());
    }

    #[test]
    fn bitfield_accessors() {
        let mut element = ReplayChainElement::new();
        element.set_isHeapAllocated(true);
        assert_eq!(element.flags, 1);
        element.set_unknownFlag1(true);
        assert_eq!(element.flags, 3);
        element.set_unknownFlags(0x3fff_ffff);
        assert_eq!(element.flags, 0xffff_ffff);
        assert!(element.isHeapAllocated());
        assert!(element.unknownFlag1());
        assert_eq!(element.unknownFlags(), 0x3fff_ffff);
        element.set_isHeapAllocated(false);
        element.set_unknownFlag1(false);
        assert_eq!(element.flags, 0xffff_fffc);
        element.set_unknownFlags(0x5);
        assert_eq!(element.flags, 0x14);
    }

    #[cfg(target_pointer_width = "32")]
    #[test]
    fn replay_chain_element_layout_32() {
        assert_eq!(core::mem::size_of::<ReplayChainElement>(), 0x24);
        assert_eq!(
            core::mem::offset_of!(ReplayChainElement, callback),
            0x08
        );
        assert_eq!(core::mem::offset_of!(ReplayChainElement, link), 0x14);
        assert_eq!(
            core::mem::offset_of!(ReplayChainElement, argument),
            0x20
        );
    }
}
