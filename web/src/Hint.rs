// Port of Hint.hpp plus the pure pieces of Hint.cpp that HintLoad.cpp depends
// on (name tables, HintEntryView/HintOwnerView constructors, HintLinkView
// methods and ClearHintLists). The remaining Hint.cpp bodies (exporter, chain
// registration, frame update and automatic entries) remain todo!() stubs.

use core::ffi::c_void;
use core::ptr::{null_mut, write_bytes};

use crate::AnmManager::AnmFloat3View;
use crate::AnmVmId::AnmVmIdView;
use crate::Chain::ChainElem;
use crate::Gui::PlayerFloat3;

#[derive(Clone, Copy, Debug)]
pub struct HintNameValue {
    // C++ const char *; ASCII names are represented as &'static str.
    pub name: &'static str,
    pub value: i32,
}

pub static g_HintAlignmentNames: [HintNameValue; 3] = [
    HintNameValue { name: "center", value: 0 },
    HintNameValue { name: "left", value: 1 },
    HintNameValue { name: "right", value: 2 },
];

pub static g_HintBaseNames: [HintNameValue; 61] = [
    HintNameValue { name: "start", value: 0 },
    HintNameValue { name: "converse_1", value: 1 },
    HintNameValue { name: "converse_2", value: 2 },
    HintNameValue { name: "converse_3", value: 3 },
    HintNameValue { name: "converse_4", value: 4 },
    HintNameValue { name: "converse_5", value: 5 },
    HintNameValue { name: "mboss_1", value: 6 },
    HintNameValue { name: "mboss_2", value: 7 },
    HintNameValue { name: "mboss_3", value: 8 },
    HintNameValue { name: "mboss_4", value: 9 },
    HintNameValue { name: "mboss_5", value: 10 },
    HintNameValue { name: "mboss_6", value: 11 },
    HintNameValue { name: "mboss_7", value: 12 },
    HintNameValue { name: "mboss_8", value: 13 },
    HintNameValue { name: "mboss_9", value: 14 },
    HintNameValue { name: "mboss_card_1", value: 15 },
    HintNameValue { name: "mboss_card_2", value: 16 },
    HintNameValue { name: "mboss_card_3", value: 17 },
    HintNameValue { name: "mboss_card_4", value: 18 },
    HintNameValue { name: "mboss_card_5", value: 19 },
    HintNameValue { name: "mboss_card_6", value: 20 },
    HintNameValue { name: "mboss_card_7", value: 21 },
    HintNameValue { name: "mboss_card_8", value: 22 },
    HintNameValue { name: "mboss_card_9", value: 23 },
    HintNameValue { name: "boss_1", value: 24 },
    HintNameValue { name: "boss_2", value: 25 },
    HintNameValue { name: "boss_3", value: 26 },
    HintNameValue { name: "boss_4", value: 27 },
    HintNameValue { name: "boss_5", value: 28 },
    HintNameValue { name: "boss_6", value: 29 },
    HintNameValue { name: "boss_7", value: 30 },
    HintNameValue { name: "boss_8", value: 31 },
    HintNameValue { name: "boss_9", value: 32 },
    HintNameValue { name: "boss_10", value: 33 },
    HintNameValue { name: "boss_11", value: 34 },
    HintNameValue { name: "boss_12", value: 35 },
    HintNameValue { name: "boss_13", value: 36 },
    HintNameValue { name: "boss_14", value: 37 },
    HintNameValue { name: "boss_15", value: 38 },
    HintNameValue { name: "boss_16", value: 39 },
    HintNameValue { name: "boss_17", value: 40 },
    HintNameValue { name: "boss_18", value: 41 },
    HintNameValue { name: "boss_19", value: 42 },
    HintNameValue { name: "boss_card_1", value: 43 },
    HintNameValue { name: "boss_card_2", value: 44 },
    HintNameValue { name: "boss_card_3", value: 45 },
    HintNameValue { name: "boss_card_4", value: 46 },
    HintNameValue { name: "boss_card_5", value: 47 },
    HintNameValue { name: "boss_card_6", value: 48 },
    HintNameValue { name: "boss_card_7", value: 49 },
    HintNameValue { name: "boss_card_8", value: 50 },
    HintNameValue { name: "boss_card_9", value: 51 },
    HintNameValue { name: "boss_card_10", value: 52 },
    HintNameValue { name: "boss_card_12", value: 53 },
    HintNameValue { name: "boss_card_13", value: 54 },
    HintNameValue { name: "boss_card_14", value: 55 },
    HintNameValue { name: "boss_card_15", value: 56 },
    HintNameValue { name: "boss_card_16", value: 57 },
    HintNameValue { name: "boss_card_17", value: 58 },
    HintNameValue { name: "boss_card_18", value: 59 },
    HintNameValue { name: "boss_card_19", value: 60 },
];

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HintLinkView {
    pub payload: *mut c_void, // Entry on real nodes; HintOwnerView on sentinels.
    pub next: *mut HintLinkView,
    pub previous: *mut HintLinkView,
}

impl HintLinkView {
    pub fn ClearLinks(&mut self) {
        self.next = null_mut();
        self.previous = null_mut();
    }

    // Hint.cpp: HintLinkView::Append (target41AB10). Preserve the final
    // next-pointer recheck and both link updates.
    pub unsafe fn Append(&mut self, node: *mut HintLinkView) {
        let mut head = self as *mut HintLinkView;
        while !(*head).next.is_null() {
            head = (*head).next;
        }
        if !(*head).next.is_null() {
            (*node).next = (*head).next;
            (*(*head).next).previous = node;
        }
        (*head).next = node;
        (*node).previous = head;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HintEntryView {
    pub position: AnmFloat3View,
    pub link: HintLinkView,
    pub reserved18: u32,
    // Storage through +0x5F includes constructor-zeroed bytes after the
    // 65-byte copy. Original array size is unknown.
    pub text: [u8; 68],
    pub count: i32,
    pub alignment: i32,
    pub base: i32,
    pub time: i32,
    pub remaining: i32,
    pub unknown74: [u8; 8],
    pub scale: f32,
    pub textWidth: f32,
    // C++ union { unsigned int color; struct { blue, green, red, alpha; }; }.
    // Kept as the packed word with channel accessors.
    pub color: u32,
}

impl HintEntryView {
    pub fn zeroed() -> Self {
        unsafe { core::mem::MaybeUninit::<HintEntryView>::zeroed().assume_init() }
    }

    // Hint.cpp: HintEntryView::HintEntryView (target418D00).
    pub unsafe fn construct_at(this: *mut HintEntryView) {
        write_bytes(this, 0, 1);
        (*this).link.next = null_mut();
        (*this).link.previous = null_mut();
        (*this).link.payload = this as *mut c_void;
        (*this).color = 0xffff_ffffu32;
        (*this).time = 300;
        (*this).scale = 1.0f32;
        (*this).remaining = -1;
    }

    // Value-returning constructor for callers that do not need the payload
    // self-pointer; construct_at remains the faithful heap constructor.
    pub fn new() -> Self {
        let mut entry = Self::zeroed();
        entry.link.next = null_mut();
        entry.link.previous = null_mut();
        entry.color = 0xffff_ffffu32;
        entry.time = 300;
        entry.scale = 1.0f32;
        entry.remaining = -1;
        entry
    }

    pub fn blue(&self) -> u8 {
        (self.color & 0xff) as u8
    }

    pub fn green(&self) -> u8 {
        ((self.color >> 8) & 0xff) as u8
    }

    pub fn red(&self) -> u8 {
        ((self.color >> 16) & 0xff) as u8
    }

    pub fn alpha(&self) -> u8 {
        ((self.color >> 24) & 0xff) as u8
    }

    pub fn set_blue(&mut self, value: u8) {
        self.color = (self.color & !0xffu32) | value as u32;
    }

    pub fn set_green(&mut self, value: u8) {
        self.color = (self.color & !(0xffu32 << 8)) | ((value as u32) << 8);
    }

    pub fn set_red(&mut self, value: u8) {
        self.color = (self.color & !(0xffu32 << 16)) | ((value as u32) << 16);
    }

    pub fn set_alpha(&mut self, value: u8) {
        self.color = (self.color & !(0xffu32 << 24)) | ((value as u32) << 24);
    }
}

#[repr(C)]
pub struct HintOwnerView {
    pub flags: u32,
    pub unknown04: [u8; 4],
    pub updateChain: *mut ChainElem,
    pub drawChain: *mut ChainElem,
    pub counter10: i32,
    pub counter14: i32,
    pub loadedStageLists: [HintLinkView; 8],
    pub exportStageLists: [HintLinkView; 8],
    pub currentBase: i32,
    pub vmIds: [AnmVmIdView; 10],
    pub cachedPositions: [[f32; 3]; 10],
    pub cachedWidths: [f32; 10],
    pub nextVmSlot: i32,
}

impl HintOwnerView {
    pub fn zeroed() -> Self {
        unsafe { core::mem::MaybeUninit::<HintOwnerView>::zeroed().assume_init() }
    }

    // Hint.cpp: HintOwnerView::HintOwnerView (target418D40). Sentinel payloads
    // carry the owner, never a fake entry.
    pub unsafe fn construct_at(this: *mut HintOwnerView) {
        write_bytes(this, 0, 1);
        (*this).flags |= 2;
        let mut stage = 0;
        while stage < 8 {
            (*this).loadedStageLists[stage].payload = this as *mut c_void;
            (*this).exportStageLists[stage].payload = this as *mut c_void;
            stage += 1;
        }
        g_GameOwner477814 = this;
    }

    // Hint.cpp: HintOwnerView::Initialize (not ported in this batch).
    pub unsafe fn Initialize(&mut self) -> i32 {
        todo!("Hint.cpp: HintOwnerView::Initialize not ported yet")
    }

    // Hint.cpp: HintOwnerView::OnUpdate
    pub unsafe fn OnUpdate(owner: *mut c_void) -> i32 {
        (*(owner as *mut HintOwnerView)).Update()
    }

    // Hint.cpp: HintOwnerView::OnDraw
    pub unsafe fn OnDraw(_owner: *mut c_void) -> i32 {
        1
    }

    // Hint.cpp: HintOwnerView::ConsumeEntries (not ported in this batch).
    pub unsafe fn ConsumeEntries(
        &mut self,
        first: *mut HintLinkView,
        freeEntries: i32,
    ) -> i32 {
        let _ = (first, freeEntries);
        todo!("Hint.cpp: HintOwnerView::ConsumeEntries not ported yet")
    }

    // Hint.cpp: HintOwnerView::Update (not ported in this batch).
    pub unsafe fn Update(&mut self) -> i32 {
        todo!("Hint.cpp: HintOwnerView::Update not ported yet")
    }

    // Hint.cpp: HintOwnerView::AddAutomaticEntry (not ported in this batch).
    pub unsafe fn AddAutomaticEntry(
        &mut self,
        text: *const u8,
        position: *const PlayerFloat3,
    ) -> *mut HintEntryView {
        let _ = (text, position);
        todo!("Hint.cpp: HintOwnerView::AddAutomaticEntry not ported yet")
    }

    // Hint.cpp: HintOwnerView::AddCaution (not ported in this batch).
    pub unsafe fn AddCaution(&mut self, text: *const u8, position: *const PlayerFloat3) {
        let _ = (text, position);
        todo!("Hint.cpp: HintOwnerView::AddCaution not ported yet")
    }
}

// Target41A200 (not ported in this batch).
pub unsafe fn ExportAutomaticHints(owner: *mut HintOwnerView, path: &str) -> i32 {
    let _ = (owner, path);
    todo!("Hint.cpp: ExportAutomaticHints not ported yet")
}

// Target419040: both list groups are freed; sentinel pointers are not cleared.
pub unsafe fn ClearHintLists(owner: *mut HintOwnerView) {
    let mut stage = 0;
    while stage < 8 {
        let mut node = (*owner).loadedStageLists[stage].next;
        while !node.is_null() {
            let next = (*node).next;
            let payload = (*node).payload as *mut HintEntryView;
            if !payload.is_null() {
                drop(Box::from_raw(payload));
            }
            node = next;
        }
        node = (*owner).exportStageLists[stage].next;
        while !node.is_null() {
            let next = (*node).next;
            let payload = (*node).payload as *mut HintEntryView;
            if !payload.is_null() {
                drop(Box::from_raw(payload));
            }
            node = next;
        }
        stage += 1;
    }
}

// Single canonical binding for target 0x00477814.
pub static mut g_GameOwner477814: *mut HintOwnerView = null_mut();

// Target419090 (Hint.cpp): create and initialize a HintOwnerView.
pub unsafe fn CreateHintOwner() -> *mut HintOwnerView {
    let owner = Box::into_raw(Box::new(HintOwnerView::zeroed()));
    HintOwnerView::construct_at(owner);
    if (*owner).Initialize() != 0 {
        CleanupHintOwner(owner);
        drop(Box::from_raw(owner));
        return null_mut();
    }
    owner
}

// Target418EE0 (not ported in this batch).
pub unsafe fn CleanupHintOwner(owner: *mut HintOwnerView) {
    let _ = owner;
    todo!("Hint.cpp: CleanupHintOwner not ported yet")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hint_name_tables_have_expected_counts() {
        assert_eq!(g_HintAlignmentNames.len(), 3);
        assert_eq!(g_HintBaseNames.len(), 61);
        assert_eq!(g_HintAlignmentNames[1].name, "left");
        assert_eq!(g_HintAlignmentNames[1].value, 1);
        assert_eq!(g_HintBaseNames[0].name, "start");
        assert_eq!(g_HintBaseNames[60].name, "boss_card_19");
        assert_eq!(g_HintBaseNames[60].value, 60);
    }

    #[test]
    fn hint_entry_constructor_and_color_channels() {
        let mut entry = HintEntryView::zeroed();
        let ptr = &mut entry as *mut HintEntryView;
        unsafe {
            HintEntryView::construct_at(ptr);
        }
        assert_eq!(entry.link.payload, ptr as *mut c_void);
        assert!(entry.link.next.is_null());
        assert!(entry.link.previous.is_null());
        assert_eq!(entry.color, 0xffff_ffff);
        assert_eq!(entry.time, 300);
        assert_eq!(entry.scale, 1.0);
        assert_eq!(entry.remaining, -1);

        entry.set_red(0x12);
        entry.set_green(0x34);
        entry.set_blue(0x56);
        entry.set_alpha(0x78);
        assert_eq!(entry.red(), 0x12);
        assert_eq!(entry.green(), 0x34);
        assert_eq!(entry.blue(), 0x56);
        assert_eq!(entry.alpha(), 0x78);
        assert_eq!(entry.color, 0x7812_3456);
    }

    #[test]
    fn hint_link_append_and_clear() {
        let mut sentinel = HintLinkView {
            payload: null_mut(),
            next: null_mut(),
            previous: null_mut(),
        };
        let mut a = HintLinkView {
            payload: null_mut(),
            next: null_mut(),
            previous: null_mut(),
        };
        let mut b = HintLinkView {
            payload: null_mut(),
            next: null_mut(),
            previous: null_mut(),
        };
        unsafe {
            sentinel.Append(&mut a as *mut HintLinkView);
            sentinel.Append(&mut b as *mut HintLinkView);
        }
        assert_eq!(sentinel.next, &mut a as *mut HintLinkView);
        assert_eq!(a.previous, &mut sentinel as *mut HintLinkView);
        assert_eq!(a.next, &mut b as *mut HintLinkView);
        assert_eq!(b.previous, &mut a as *mut HintLinkView);
        assert!(b.next.is_null());

        b.ClearLinks();
        assert!(b.next.is_null());
        assert!(b.previous.is_null());
    }

    #[test]
    fn hint_owner_constructor_initializes_sentinels() {
        let mut owner = HintOwnerView::zeroed();
        let ptr = &mut owner as *mut HintOwnerView;
        unsafe {
            HintOwnerView::construct_at(ptr);
            assert_eq!(owner.flags, 2);
            for stage in 0..8 {
                assert_eq!(
                    owner.loadedStageLists[stage].payload,
                    ptr as *mut c_void
                );
                assert_eq!(
                    owner.exportStageLists[stage].payload,
                    ptr as *mut c_void
                );
                assert!(owner.loadedStageLists[stage].next.is_null());
                assert!(owner.exportStageLists[stage].next.is_null());
            }
            assert_eq!(g_GameOwner477814, ptr);
            // ClearHintLists on empty sentinels is a no-op.
            ClearHintLists(ptr);
            g_GameOwner477814 = null_mut();
        }
    }

    #[cfg(target_pointer_width = "32")]
    #[test]
    fn hint_layout_matches_native_32bit() {
        assert_eq!(core::mem::size_of::<HintEntryView>(), 0x88);
        assert_eq!(core::mem::offset_of!(HintEntryView, position), 0x00);
        assert_eq!(core::mem::offset_of!(HintEntryView, link), 0x0c);
        assert_eq!(core::mem::offset_of!(HintEntryView, text), 0x1c);
        assert_eq!(core::mem::offset_of!(HintEntryView, count), 0x60);
        assert_eq!(core::mem::offset_of!(HintEntryView, alignment), 0x64);
        assert_eq!(core::mem::offset_of!(HintEntryView, base), 0x68);
        assert_eq!(core::mem::offset_of!(HintEntryView, time), 0x6c);
        assert_eq!(core::mem::offset_of!(HintEntryView, remaining), 0x70);
        assert_eq!(core::mem::offset_of!(HintEntryView, scale), 0x7c);
        assert_eq!(core::mem::offset_of!(HintEntryView, textWidth), 0x80);
        assert_eq!(core::mem::offset_of!(HintEntryView, color), 0x84);

        assert_eq!(core::mem::size_of::<HintLinkView>(), 12);
        assert_eq!(core::mem::offset_of!(HintLinkView, payload), 0);
        assert_eq!(core::mem::offset_of!(HintLinkView, next), 4);
        assert_eq!(core::mem::offset_of!(HintLinkView, previous), 8);

        assert_eq!(core::mem::size_of::<HintOwnerView>(), 0x1a8);
        assert_eq!(core::mem::offset_of!(HintOwnerView, flags), 0x00);
        assert_eq!(core::mem::offset_of!(HintOwnerView, unknown04), 0x04);
        assert_eq!(core::mem::offset_of!(HintOwnerView, updateChain), 0x08);
        assert_eq!(core::mem::offset_of!(HintOwnerView, drawChain), 0x0c);
        assert_eq!(core::mem::offset_of!(HintOwnerView, counter10), 0x10);
        assert_eq!(core::mem::offset_of!(HintOwnerView, counter14), 0x14);
        assert_eq!(core::mem::offset_of!(HintOwnerView, loadedStageLists), 0x18);
        assert_eq!(core::mem::offset_of!(HintOwnerView, exportStageLists), 0x78);
        assert_eq!(core::mem::offset_of!(HintOwnerView, currentBase), 0xd8);
        assert_eq!(core::mem::offset_of!(HintOwnerView, vmIds), 0xdc);
        assert_eq!(core::mem::offset_of!(HintOwnerView, cachedPositions), 0x104);
        assert_eq!(core::mem::offset_of!(HintOwnerView, cachedWidths), 0x17c);
        assert_eq!(core::mem::offset_of!(HintOwnerView, nextVmSlot), 0x1a4);
    }
}
