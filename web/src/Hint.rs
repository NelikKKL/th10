// Port of Hint.hpp + Hint.cpp (HintLoad.cpp lives in HintLoad.rs).
//
// Shift-JIS hint text bytes are kept as raw bytes in fixed-size byte buffers
// and in the exported file; the CP932 comment header literals are written as
// raw bytes exactly like the original.

use core::ffi::c_void;
use core::ptr::{addr_of_mut, null_mut, read_volatile, write_bytes};

use crate::AnmManager::{
    g_AnmRenderManagerView, AnmFloat2View, AnmFloat3View, AnmRenderManagerView, AnmVmView,
};
use crate::AnmVmId::AnmVmIdView;
use crate::Chain::{g_Chain, Chain, ChainElem};
use crate::GameEffectUpdate::GameEffectUpdatePointer;
use crate::Gui::PlayerFloat3;
use crate::HintLoad::LoadHintFile;
use crate::Main::g_MainSupervisorView;
use crate::Platform;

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

// ---------------------------------------------------------------------------
// Hint.cpp helpers
// ---------------------------------------------------------------------------

fn hint_stage_index() -> usize {
    // g_GameStartupMode is the active stage index in [0, 8). Defensive clamp
    // keeps out-of-range sentinel values from indexing past the lists.
    let mode = unsafe { crate::GameScoreState::g_GameScoreState.selectedStage };
    if (0..8).contains(&mode) {
        mode as usize
    } else {
        0
    }
}

fn hint_find_name(names: &[HintNameValue], value: i32) -> Option<&'static str> {
    for name in names {
        if name.value == value {
            return Some(name.name);
        }
    }
    None
}

unsafe fn hint_cstr_len(text: *const u8) -> usize {
    if text.is_null() {
        return 0;
    }
    let mut length = 0usize;
    while *text.add(length) != 0 {
        length += 1;
    }
    length
}

fn hint_entry_text_len(text: &[u8; 68]) -> usize {
    let mut length = 0usize;
    while length < text.len() && text[length] != 0 {
        length += 1;
    }
    length
}

unsafe fn hint_entry_text_ptr(entry: *const HintEntryView) -> *const u8 {
    core::ptr::addr_of!((*entry).text) as *const u8
}

unsafe fn hint_entry_text_ptr_mut(entry: *mut HintEntryView) -> *mut u8 {
    core::ptr::addr_of_mut!((*entry).text) as *mut u8
}

unsafe fn hint_find_vm_by_id(manager: *mut AnmRenderManagerView, vmId: i32) -> *mut AnmVmView {
    if manager.is_null() || vmId == 0 {
        return null_mut();
    }
    let target = vmId as u32;
    let mut node = (*manager).primaryVmListHead;
    while !node.is_null() {
        let owner = (*node).owner as *mut AnmVmView;
        if !owner.is_null() && ((*owner).id as u32) == target {
            return owner;
        }
        node = (*node).next;
    }
    let mut node = (*manager).secondaryVmListHead;
    while !node.is_null() {
        let owner = (*node).owner as *mut AnmVmView;
        if !owner.is_null() && ((*owner).id as u32) == target {
            return owner;
        }
        node = (*node).next;
    }
    null_mut()
}

unsafe fn hint_mark_vm_for_deletion(vm: *mut AnmVmView) {
    if vm.is_null() {
        return;
    }
    (*vm).flags35C |= 0x0400_0000u32;
    if (*vm).layerNode.previous.is_null() {
        let mut child = (*vm).layerNode.next;
        while !child.is_null() {
            let childVm = (*child).owner as *mut AnmVmView;
            if !childVm.is_null() {
                (*childVm).flags35C |= 0x0400_0000u32;
            }
            child = (*child).next;
        }
    }
}

// Byte-based equivalents of AnmRenderManagerView::DrawText*; they preserve
// Shift-JIS bytes in HintEntryView::text through DrawTextInner.
unsafe fn hint_draw_text_left(
    manager: &mut AnmRenderManagerView,
    vm: *mut AnmVmView,
    color: u32,
    text: *const u8,
) {
    if vm.is_null() {
        return;
    }
    let sprite = (*vm).loadedSprite;
    if sprite.is_null() {
        return;
    }
    let textGlyphWidth = (*vm).glyphWidth as i32;
    manager.DrawTextInner(
        (*sprite).texture,
        sprite,
        0,
        textGlyphWidth,
        color,
        text,
        (((*vm).textFlags360 >> 1) & 1) as i32,
    );
    (*vm).flags35C |= 1;
}

unsafe fn hint_draw_text_right(
    manager: &mut AnmRenderManagerView,
    vm: *mut AnmVmView,
    color: u32,
    text: *const u8,
) {
    if vm.is_null() {
        return;
    }
    let sprite = (*vm).loadedSprite;
    if sprite.is_null() {
        return;
    }
    let textGlyphWidth = if (*vm).glyphWidth <= 0 {
        17
    } else {
        (*vm).glyphWidth as i32
    };
    let length = hint_cstr_len(text) as i32;
    let span = length.wrapping_mul(textGlyphWidth - 1) / 2;
    let textX = ((*sprite).width - span as f32) as i32;
    manager.DrawTextInner(
        (*sprite).texture,
        sprite,
        textX,
        textGlyphWidth,
        color,
        text,
        (((*vm).textFlags360 >> 1) & 1) as i32,
    );
    (*vm).flags35C |= 1;
}

unsafe fn hint_draw_text_centered(
    manager: &mut AnmRenderManagerView,
    vm: *mut AnmVmView,
    color: u32,
    text: *const u8,
) {
    if vm.is_null() {
        return;
    }
    let sprite = (*vm).loadedSprite;
    if sprite.is_null() {
        return;
    }
    let textGlyphWidth = if (*vm).glyphWidth <= 0 {
        17
    } else {
        (*vm).glyphWidth as i32
    };
    let length = hint_cstr_len(text) as i32;
    let textX = ((*sprite).width as i32) / 2
        - (length.wrapping_mul(textGlyphWidth - 1)) / 4;
    manager.DrawTextInner(
        (*sprite).texture,
        sprite,
        textX,
        textGlyphWidth,
        color,
        text,
        (((*vm).textFlags360 >> 1) & 1) as i32,
    );
    (*vm).flags35C |= 1;
}

// Complete failed-ID clearing before the per-frame interpolation gate.
unsafe fn ResolveHintFrameVm(id: *mut AnmVmIdView) -> *mut AnmVmView {
    if id.is_null() {
        return null_mut();
    }
    let manager = g_AnmRenderManagerView;
    if manager.is_null() {
        return null_mut();
    }
    let vm = (*manager).FindVm(*id);
    if vm.is_null() {
        (*id).value = 0;
    }
    vm
}

struct HintLocalTime {
    tm_year: i32,
    tm_mon: i32,
    tm_mday: i32,
    tm_hour: i32,
    tm_min: i32,
}

// localtime equivalent: the browser has no libc timezone database, so the
// timestamp is converted as UTC (same deterministic approach as ReplayManager).
fn hint_localtime_utc(timestamp: i64) -> HintLocalTime {
    let days = timestamp.div_euclid(86400);
    let secondsOfDay = timestamp.rem_euclid(86400);
    let tm_hour = (secondsOfDay / 3600) as i32;
    let tm_min = ((secondsOfDay % 3600) / 60) as i32;

    // Howard Hinnant civil_from_days.
    let z = days + 719468;
    let era = if z >= 0 { z } else { z - 146096 } / 146097;
    let doe = z - era * 146097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = if m <= 2 { y + 1 } else { y };

    HintLocalTime {
        tm_year: (year - 1900) as i32,
        tm_mon: (m - 1) as i32,
        tm_mday: d as i32,
        tm_hour,
        tm_min,
    }
}

unsafe extern "C" fn hint_on_update(owner: *mut c_void) -> i32 {
    HintOwnerView::OnUpdate(owner)
}

unsafe extern "C" fn hint_on_draw(owner: *mut c_void) -> i32 {
    HintOwnerView::OnDraw(owner)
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

    // Target418E30. Register the actual callbacks, preserving bit-2 clearing.
    pub unsafe fn Initialize(&mut self) -> i32 {
        let this = self as *mut HintOwnerView;
        let chain = g_Chain;

        let element = Chain::AllocElem(Some(hint_on_update));
        (*element).arg = this as *mut c_void;
        (*element).flags &= !2u32;
        if !chain.is_null() {
            (*chain).AddToCalcChain(element, 25);
        }
        (*this).updateChain = element;

        let element = Chain::AllocElem(Some(hint_on_draw));
        (*element).arg = this as *mut c_void;
        (*element).flags &= !2u32;
        if !chain.is_null() {
            (*chain).AddToDrawChain(element, 44);
        }
        (*this).drawChain = element;

        (*this).counter10 = 0;
        let hintMode = (*addr_of_mut!(g_MainSupervisorView)).configuration.hintMode;
        if hintMode != 0 {
            LoadHintFile(this, "hint/hint_auto.txt", 0);
            LoadHintFile(this, "hint/hint_user.txt", 1);
        }
        0
    }

    // Hint.cpp: HintOwnerView::OnUpdate
    pub unsafe fn OnUpdate(owner: *mut c_void) -> i32 {
        (*(owner as *mut HintOwnerView)).Update()
    }

    // Hint.cpp: HintOwnerView::OnDraw
    pub unsafe fn OnDraw(_owner: *mut c_void) -> i32 {
        1
    }

    // Target419120. Natural member boundary; no forced private EAX/stack ABI.
    pub unsafe fn ConsumeEntries(
        &mut self,
        first: *mut HintLinkView,
        freeEntries: i32,
    ) -> i32 {
        let this = self as *mut HintOwnerView;
        let mut first = first;
        if first.is_null() {
            return 0;
        }
        while !first.is_null() {
            let next = (*first).next;
            let entry = (*first).payload as *mut HintEntryView;
            if !entry.is_null() {
                if (*entry).base == 0 || (*entry).base == crate::GameScoreState::g_GameScoreState.dialogIndex {
                    (*entry).count = (*entry).count.wrapping_sub(1);
                }
                if (*entry).count <= 0 {
                    let slot = ((*this).nextVmSlot as u32 % 10) as usize;
                    let oldValue = (*this).vmIds[slot].value;
                    if oldValue != 0 {
                        let manager = g_AnmRenderManagerView;
                        let oldVm = hint_find_vm_by_id(manager, oldValue);
                        if !oldVm.is_null() {
                            hint_mark_vm_for_deletion(oldVm);
                        }
                    }
                    (*this).vmIds[slot].value = 0;
                    (*entry).position.y = (*entry).scale * 8.0f32 + (*entry).position.y;

                    let mut manager = g_AnmRenderManagerView;
                    let effectOwner = GameEffectUpdatePointer();
                    let resource = if effectOwner.is_null() {
                        null_mut()
                    } else {
                        (*effectOwner).loadedResource
                    };
                    let mut vm: *mut AnmVmView = null_mut();
                    if !resource.is_null() && !manager.is_null() {
                        let scriptIndex = if (*entry).scale <= 1.0f32 {
                            slot as i32 + 2
                        } else {
                            slot as i32 + 12
                        };
                        (*this).vmIds[slot] = (*resource)
                            .CreateVmAtWorldVariant0(scriptIndex, &(*entry).position);
                        manager = g_AnmRenderManagerView;
                        let mut createdVm = if manager.is_null() {
                            null_mut()
                        } else {
                            (*manager).FindVm(AnmVmIdView::from_value(
                                (*this).vmIds[slot].value,
                            ))
                        };
                        if createdVm.is_null() {
                            (*this).vmIds[slot].value = 0;
                        }
                        if !createdVm.is_null() {
                            let mut initial = AnmFloat2View::new();
                            let mut finalValue = AnmFloat2View::new();
                            if (*entry).scale <= 1.0f32 {
                                (*createdVm).glyphWidth = 15;
                                (*createdVm).glyphHeight = 15;
                                initial.x = (*entry).scale * 1.5f32;
                                initial.y = 0.0f32;
                                finalValue.x = (*entry).scale;
                                finalValue.y = (*entry).scale;
                            } else if (*entry).scale <= 2.0f32 {
                                let glyphSize =
                                    ((*entry).scale * 15.0f32) as i32 as u8;
                                (*createdVm).glyphWidth = glyphSize;
                                (*createdVm).glyphHeight = glyphSize;
                                initial.x = (*entry).scale * 0.75f32;
                                initial.y = 0.0f32;
                                finalValue.x = (*entry).scale * 0.5f32;
                                finalValue.y = finalValue.x;
                            } else {
                                (*createdVm).glyphWidth = 30;
                                (*createdVm).glyphHeight = 30;
                                initial.x = (*entry).scale * 0.75f32;
                                initial.y = 0.0f32;
                                finalValue.x = (*entry).scale * 0.5f32;
                                finalValue.y = finalValue.x;
                            }
                            (*createdVm).StartScaleInterpolation(
                                8,
                                4,
                                &initial,
                                &finalValue,
                            );
                            vm = createdVm;
                            manager = g_AnmRenderManagerView;
                        }
                    }

                    if !vm.is_null() && !manager.is_null() {
                        match (*entry).alignment {
                            2 => {
                                (*this).cachedPositions[slot] = [
                                    (*vm).positionOffset.x,
                                    (*vm).positionOffset.y,
                                    (*vm).positionOffset.z,
                                ];
                                (*this).cachedPositions[slot][0] -=
                                    (*entry).textWidth * 0.5f32;
                                (*this).cachedWidths[slot] = (*entry).textWidth;
                                hint_draw_text_right(
                                    &mut *manager,
                                    vm,
                                    0x00FFFFFF,
                                    hint_entry_text_ptr(entry),
                                );
                                (*vm).flags35C = ((*vm).flags35C & !0x0004_0000u32)
                                    | 0x0008_0000u32;
                                manager = g_AnmRenderManagerView;
                            }
                            1 => {
                                (*this).cachedPositions[slot] = [
                                    (*vm).positionOffset.x,
                                    (*vm).positionOffset.y,
                                    (*vm).positionOffset.z,
                                ];
                                (*this).cachedPositions[slot][0] +=
                                    (*entry).textWidth * 0.5f32;
                                (*this).cachedWidths[slot] = (*entry).textWidth;
                                hint_draw_text_left(
                                    &mut *manager,
                                    vm,
                                    0x00FFFFFF,
                                    hint_entry_text_ptr(entry),
                                );
                                (*vm).flags35C = ((*vm).flags35C & !0x0008_0000u32)
                                    | 0x0004_0000u32;
                                manager = g_AnmRenderManagerView;
                            }
                            0 => {
                                (*this).cachedPositions[slot] = [
                                    (*vm).positionOffset.x,
                                    (*vm).positionOffset.y,
                                    (*vm).positionOffset.z,
                                ];
                                (*this).cachedWidths[slot] = (*entry).textWidth;
                                hint_draw_text_centered(
                                    &mut *manager,
                                    vm,
                                    0x00FFFFFF,
                                    hint_entry_text_ptr(entry),
                                );
                                manager = g_AnmRenderManagerView;
                            }
                            _ => {}
                        }
                        (*vm).primaryColor.value = (*entry).color;
                        (*vm).primaryColor.set_alpha(0);
                        (*vm).intVar0 = (*entry).time;
                        (*vm).intVar1 = (*entry).alpha() as i32;
                    }

                    (*this).nextVmSlot = (*this).nextVmSlot.wrapping_add(1) % 10;

                    let linkNext = (*entry).link.next;
                    let linkPrev = (*entry).link.previous;
                    if !linkNext.is_null() {
                        (*linkNext).previous = linkPrev;
                    }
                    if !linkPrev.is_null() {
                        (*linkPrev).next = linkNext;
                    }
                    (*entry).link.next = null_mut();
                    (*entry).link.previous = null_mut();
                    if freeEntries != 0 {
                        drop(Box::from_raw(entry));
                        manager = g_AnmRenderManagerView;
                        let _ = manager;
                    }
                }
            }
            first = next;
        }
        0
    }

    // Target419650. Player coordinates and horizontal distance stay in x87;
    // only the observed dy/width/outer-width values are materialized as floats.
    pub unsafe fn Update(&mut self) -> i32 {
        let this = self as *mut HintOwnerView;
        if (*this).currentBase != crate::GameScoreState::g_GameScoreState.dialogIndex {
            (*this).counter14 = 0;
        }
        let stage = hint_stage_index();
        let first = (*this).loadedStageLists[stage].next;
        (*this).ConsumeEntries(first, 1);

        let player = crate::BulletManager::g_Player;
        let (playerX, playerY) = if player.is_null() {
            (0.0f32, 0.0f32)
        } else {
            (
                (*player).drawPosition.x + 224.0f32,
                (*player).drawPosition.y + 16.0f32,
            )
        };

        for slot in 0..10usize {
            let vm = ResolveHintFrameVm(&mut (*this).vmIds[slot]);
            if vm.is_null() || (*vm).primaryAlphaInterpolation.duration != 0 {
                continue;
            }
            let dx = (playerX - (*this).cachedPositions[slot][0]).abs() as f32;
            let dy = (playerY - (*this).cachedPositions[slot][1]).abs() as f32;
            let halfW = (*this).cachedWidths[slot] * 0.5f32;
            let halfH = (*vm).spriteHeight * (*vm).scaleY * 0.5f32;
            if dx < halfW && halfH > dy {
                let alpha = ((*vm).intVar1 as u8) >> 2;
                (*vm).primaryColor.set_alpha(alpha);
            } else {
                let outerW = (*this).cachedWidths[slot] * 0.5f32 + 32.0f32;
                if dx < outerW && halfH > dy {
                    let alpha = (*vm).intVar1;
                    let q = (3i32.wrapping_mul(alpha)) / 4;
                    let value = alpha as f32 - (outerW - dx) * q as f32 * 0.03125f32;
                    (*vm).primaryColor.set_alpha(value as i32 as u8);
                } else if dx < halfW && dy < halfH + 32.0f32 {
                    let alpha = (*vm).intVar1;
                    let q = (3i32.wrapping_mul(alpha)) / 4;
                    let value =
                        alpha as f32 - ((halfH + 32.0f32) - dy) * q as f32 * 0.03125f32;
                    (*vm).primaryColor.set_alpha(value as i32 as u8);
                } else {
                    (*vm).primaryColor.set_alpha((*vm).intVar1 as u8);
                }
            }
        }
        (*this).counter10 = (*this).counter10.wrapping_add(1);
        (*this).counter14 = (*this).counter14.wrapping_add(1);
        1
    }

    // Target41A120. Append before copying the supplied position and text,
    // preserving the target's allocation/publication order and 64-byte
    // bounded copy.
    pub unsafe fn AddAutomaticEntry(
        &mut self,
        text: *const u8,
        position: *const PlayerFloat3,
    ) -> *mut HintEntryView {
        let this = self as *mut HintOwnerView;
        let entry = Box::into_raw(Box::new(HintEntryView::zeroed()));
        HintEntryView::construct_at(entry);
        let stage = hint_stage_index();
        (*this).exportStageLists[stage].Append(&mut (*entry).link as *mut HintLinkView);
        (*entry).remaining = 30;
        if !position.is_null() {
            let p = &*position;
            (*entry).position = AnmFloat3View::from_xyz(p.x, p.y, p.z);
        }
        // strncpy(entry->text, text, 64); entry.text was zeroed by the
        // constructor, so the zero padding after the copied bytes is implicit.
        if !text.is_null() {
            let destination = (*entry).text.as_mut_ptr();
            let mut i = 0usize;
            while i < 64 {
                let byte = *text.add(i);
                if byte == 0 {
                    break;
                }
                *destination.add(i) = byte;
                i += 1;
            }
        }
        (*entry).alignment = 0;
        // Observe the two distinct global reads present in the original owner.
        let stageFlag = read_volatile(addr_of_mut!(crate::GameScoreState::g_GameScoreState.dialogIndex));
        (*entry).base = stageFlag;
        (*entry).count = if stageFlag != 0 {
            crate::GameScoreState::g_GameScoreState.dialogState
        } else {
            crate::GameScoreState::g_GameScoreState.frameCounter0
        };
        entry
    }

    // Target424650. Existing positive remaining counts are decremented once
    // before the new caution entry is published.
    pub unsafe fn AddCaution(&mut self, text: *const u8, position: *const PlayerFloat3) {
        let this = self as *mut HintOwnerView;
        let stage = hint_stage_index();
        let mut node = (*this).exportStageLists[stage].next;
        while !node.is_null() {
            let next = (*node).next;
            let entry = (*node).payload as *mut HintEntryView;
            if !entry.is_null() && (*entry).remaining > 0 {
                (*entry).remaining = (*entry).remaining.wrapping_sub(1);
            }
            node = next;
        }
        let entry = (*this).AddAutomaticEntry(text, position);
        if !entry.is_null() {
            (*entry).count = (*entry).count.wrapping_sub(60);
            if (*entry).count <= 0 {
                (*entry).count = 1;
            }
            (*entry).time = 90;
            (*entry).color = 0xffff_8080u32;
            (*entry).remaining = 30;
        }
    }
}

// ---------------------------------------------------------------------------
// Hint.cpp free functions
// ---------------------------------------------------------------------------

fn hint_push(out: &mut Vec<u8>, bytes: &[u8]) {
    out.extend_from_slice(bytes);
}

// Target41A200: two stack arguments, RET8.
pub unsafe fn ExportAutomaticHints(owner: *mut HintOwnerView, path: &str) -> i32 {
    // _mkdir("hint"): the web VFS is flat, so directory creation is a no-op.
    let mut output: Vec<u8> = Vec::new();
    if crate::FileSystem::OpenWriteFile(path) == 0 {
        hint_push(
            &mut output,
            b"# ========================================================= \r\n",
        );
        // CP932 literals46D510,46D4D8,46D490, kept as raw bytes.
        hint_push(
            &mut output,
            b"# \x93\x8c\x95\xfb\x95\x97\x90\x5f\x98\x5e\x81\x40\x8d\x55\x97\xaa\x83\x71\x83\x93\x83\x67\x83\x74\x83\x40\x83\x43\x83\x8b \r\n",
        );
        hint_push(&mut output, b"#\r\n");
        hint_push(
            &mut output,
            b"# \x82\xb1\x82\xcc\x83\x74\x83\x40\x83\x43\x83\x8b\x82\xcd\x81\x41\x8e\xa9\x93\xae\x93\x49\x82\xc9\x90\xb6\x90\xac\x81\x41\x8f\xe3\x8f\x91\x82\xab\x82\xb3\x82\xea\x82\xdc\x82\xb7 \r\n",
        );
        hint_push(
            &mut output,
            b"# \x8e\xa9\x95\xaa\x82\xc5\x8d\x55\x97\xaa\x83\x71\x83\x93\x83\x67\x82\xf0\x8d\x5c\x90\xac\x82\xb5\x82\xbd\x82\xa2\x8f\xea\x8d\x87\x82\xcd\x81\x41\x95\xca\x82\xcc\x83\x74\x83\x40\x83\x43\x83\x8b\x82\xf0\x8e\x67\x97\x70\x82\xb5\x82\xc4\x82\xad\x82\xbe\x82\xb3\x82\xa2 \r\n",
        );
        hint_push(&mut output, b"#\r\n");

        let now = (Platform::now_ms() / 1000.0) as i64;
        let stamp = hint_localtime_utc(now);
        let stampLine = format!(
            "#                                Time-stamp: <{:04}/{:02}/{:02} {:02}:{:02}>\r\n",
            stamp.tm_year + 1900,
            stamp.tm_mon + 1,
            stamp.tm_mday,
            stamp.tm_hour,
            stamp.tm_min
        );
        hint_push(&mut output, stampLine.as_bytes());
        hint_push(&mut output, b"\r\n\r\n");
        hint_push(&mut output, b"Version = 0.0\r\n\r\n");

        if !owner.is_null() {
            let mut stage = 0usize;
            while stage < 8 {
                let mut node = (*owner).exportStageLists[stage].next;
                let mut emitted: i32 = 0;
                if !node.is_null() {
                    loop {
                        let next = (*node).next;
                        let entry = (*node).payload as *mut HintEntryView;
                        if entry.is_null() || (*entry).remaining == 0 {
                            node = next;
                        } else {
                            if emitted == 0 {
                                hint_push(&mut output, b"# ================================== \r\n");
                                let stageLine = format!("Stage : {}\r\n\r\n", stage);
                                hint_push(&mut output, stageLine.as_bytes());
                            }
                            hint_push(&mut output, b"Tips\r\n");
                            if (*entry).remaining > 0 {
                                let remainLine =
                                    format!("\tRemain\t: {}\r\n", (*entry).remaining);
                                hint_push(&mut output, remainLine.as_bytes());
                            }
                            // Native negative-remaining path writes the prior
                            // Tips again.
                            hint_push(&mut output, b"Tips\r\n");
                            hint_push(&mut output, b"\tText\t: \"");
                            let textLen =
                                hint_entry_text_len(&*core::ptr::addr_of!((*entry).text));
                            hint_push(
                                &mut output,
                                core::slice::from_raw_parts(hint_entry_text_ptr(entry), textLen),
                            );
                            hint_push(&mut output, b"\"\r\n");
                            let posLine = format!(
                                "\tPos\t\t: {}, {}\r\n",
                                (*entry).position.x as i32,
                                (*entry).position.y as i32
                            );
                            hint_push(&mut output, posLine.as_bytes());
                            let countLine = format!("\tCount\t: {}\r\n", (*entry).count);
                            hint_push(&mut output, countLine.as_bytes());
                            let baseName = hint_find_name(&g_HintBaseNames, (*entry).base)
                                .unwrap_or("(null)");
                            let baseLine = format!("\tBase\t: {}\r\n", baseName);
                            hint_push(&mut output, baseLine.as_bytes());
                            let alignName =
                                hint_find_name(&g_HintAlignmentNames, (*entry).alignment)
                                    .unwrap_or("(null)");
                            let alignLine = format!("\tAlign\t: {}\r\n", alignName);
                            hint_push(&mut output, alignLine.as_bytes());
                            let timeLine = format!("\tTime\t: {}\r\n", (*entry).time);
                            hint_push(&mut output, timeLine.as_bytes());
                            let alphaLine =
                                format!("\tAlpha\t: {}\r\n", (*entry).alpha() as i32);
                            hint_push(&mut output, alphaLine.as_bytes());
                            let colorLine = format!(
                                "\tColor\t: {}, {}, {}\r\n",
                                (*entry).red() as i32,
                                (*entry).green() as i32,
                                (*entry).blue() as i32
                            );
                            hint_push(&mut output, colorLine.as_bytes());
                            let scaleLine =
                                format!("\tScale\t: {:.1}\r\n", (*entry).scale as f64);
                            hint_push(&mut output, scaleLine.as_bytes());
                            hint_push(&mut output, b"End\r\n\r\n");
                            emitted = emitted.wrapping_add(1);
                            if emitted >= 255 {
                                break;
                            }
                            node = next;
                        }
                        if next.is_null() {
                            break;
                        }
                    }
                    if emitted != 0 {
                        hint_push(&mut output, b"StageEnd\r\n");
                    }
                }
                stage += 1;
            }
        }
        crate::FileSystem::WriteToOpenFile(&output, output.len() as u32);
    }
    crate::FileSystem::CloseWriteFile();
    0
}

// Target419040. Entries have trivial destruction; the target call4524A1 is a
// free-tail runtime wrapper, whose original delete/free symbol is unresolved.
pub unsafe fn ClearHintLists(owner: *mut HintOwnerView) {
    if owner.is_null() {
        return;
    }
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
        let mut node = (*owner).exportStageLists[stage].next;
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

// Target419090. No extra null-allocation recovery is invented.
// Allocation-failure ABI/exception behavior remains outside source-test scope.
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

// Target418EE0. Chain pointers and freed sentinels are intentionally not reset.
pub unsafe fn CleanupHintOwner(owner: *mut HintOwnerView) {
    if owner.is_null() {
        return;
    }
    let supervisor = addr_of_mut!(g_MainSupervisorView);
    let chain = g_Chain;

    let mut element = (*owner).updateChain;
    if !element.is_null() {
        Platform::EnterCriticalSection(&mut (*supervisor).criticalSections[0]);
        (*supervisor).criticalSectionLockCounts[0] =
            (*supervisor).criticalSectionLockCounts[0].wrapping_add(1);
        if !chain.is_null() {
            (*chain).UnregisterElem(element);
        }
        Platform::LeaveCriticalSection(&mut (*supervisor).criticalSections[0]);
        (*supervisor).criticalSectionLockCounts[0] =
            (*supervisor).criticalSectionLockCounts[0].wrapping_sub(1);
    }
    element = (*owner).drawChain;
    let chain = g_Chain;
    if !element.is_null() {
        Platform::EnterCriticalSection(&mut (*supervisor).criticalSections[0]);
        (*supervisor).criticalSectionLockCounts[0] =
            (*supervisor).criticalSectionLockCounts[0].wrapping_add(1);
        if !chain.is_null() {
            (*chain).UnregisterElem(element);
        }
        Platform::LeaveCriticalSection(&mut (*supervisor).criticalSections[0]);
        (*supervisor).criticalSectionLockCounts[0] =
            (*supervisor).criticalSectionLockCounts[0].wrapping_sub(1);
    }

    let manager = g_AnmRenderManagerView;
    for index in 0..10usize {
        let vmId = (*owner).vmIds[index].value;
        if vmId != 0 {
            let vm = hint_find_vm_by_id(manager, vmId);
            if !vm.is_null() {
                hint_mark_vm_for_deletion(vm);
            }
        }
        (*owner).vmIds[index].value = 0;
    }
    if (*addr_of_mut!(g_MainSupervisorView)).configuration.hintMode == 2 {
        ExportAutomaticHints(owner, "hint/hint_auto.txt");
    }
    ClearHintLists(owner);
    g_GameOwner477814 = null_mut();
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
    fn hint_name_tables_have_expected_counts() {
        assert_eq!(g_HintAlignmentNames.len(), 3);
        assert_eq!(g_HintBaseNames.len(), 61);
        assert_eq!(g_HintAlignmentNames[1].name, "left");
        assert_eq!(g_HintAlignmentNames[1].value, 1);
        assert_eq!(g_HintBaseNames[0].name, "start");
        assert_eq!(g_HintBaseNames[60].name, "boss_card_19");
        assert_eq!(g_HintBaseNames[60].value, 60);
        assert_eq!(hint_find_name(&g_HintBaseNames, 60), Some("boss_card_19"));
        assert_eq!(hint_find_name(&g_HintBaseNames, 61), None);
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
        let _guard = lock();
        let previous_owner = unsafe { g_GameOwner477814 };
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
            g_GameOwner477814 = previous_owner;
        }
    }

    #[test]
    fn add_automatic_entry_and_caution_counts() {
        let _guard = lock();
        unsafe {
            let previous_mode = crate::GameScoreState::g_GameScoreState.selectedStage;
            let previous_base = crate::GameScoreState::g_GameScoreState.dialogIndex;
            let previous_counter0 = crate::GameScoreState::g_GameScoreState.frameCounter0;
            let previous_counter1 = crate::GameScoreState::g_GameScoreState.dialogState;
            crate::GameScoreState::g_GameScoreState.selectedStage = 0;
            crate::GameScoreState::g_GameScoreState.dialogIndex = 1;
            crate::GameScoreState::g_GameScoreState.frameCounter0 = 7;
            crate::GameScoreState::g_GameScoreState.dialogState = 42;

            let mut owner = HintOwnerView::zeroed();
            let ptr = &mut owner as *mut HintOwnerView;
            HintOwnerView::construct_at(ptr);
            let position = PlayerFloat3::from_xyz(10.5, 20.5, 0.0);
            let entry = owner.AddAutomaticEntry(b"hello\0".as_ptr(), &position);
            assert!(!entry.is_null());
            assert_eq!((*entry).remaining, 30);
            assert_eq!((*entry).base, 1);
            assert_eq!((*entry).count, 42);
            assert_eq!((*entry).alignment, 0);
            assert_eq!((*entry).position.x, 10.5);
            assert_eq!((*entry).position.y, 20.5);
            assert_eq!(
                core::slice::from_raw_parts(hint_entry_text_ptr(entry), 5),
                b"hello"
            );
            assert_eq!(*hint_entry_text_ptr(entry).add(5), 0);

            owner.AddCaution(b"care\0".as_ptr(), &position);
            // Existing positive remaining decremented once.
            assert_eq!((*entry).remaining, 29);
            let cautionLink = (*entry).link.next;
            assert!(!cautionLink.is_null());
            let cautionEntry = (*cautionLink).payload as *mut HintEntryView;
            assert!(!cautionEntry.is_null());
            // count 42 - 60 <= 0 -> 1; time 90; color 0xffff8080; remaining 30.
            assert_eq!((*cautionEntry).count, 1);
            assert_eq!((*cautionEntry).time, 90);
            assert_eq!((*cautionEntry).color, 0xffff_8080);
            assert_eq!((*cautionEntry).remaining, 30);

            ClearHintLists(ptr);
            crate::GameScoreState::g_GameScoreState.selectedStage = previous_mode;
            crate::GameScoreState::g_GameScoreState.dialogIndex = previous_base;
            crate::GameScoreState::g_GameScoreState.frameCounter0 = previous_counter0;
            crate::GameScoreState::g_GameScoreState.dialogState = previous_counter1;
            g_GameOwner477814 = null_mut();
        }
    }

    #[test]
    fn consume_entries_updates_count_position_and_unlinks() {
        let _guard = lock();
        unsafe {
            let previous_base = crate::GameScoreState::g_GameScoreState.dialogIndex;
            let previous_manager = g_AnmRenderManagerView;
            let previous_effect = crate::AnmManager::g_AsciiManagerView;
            crate::GameScoreState::g_GameScoreState.dialogIndex = 0;
            g_AnmRenderManagerView = null_mut();
            crate::AnmManager::g_AsciiManagerView = null_mut();

            let mut owner = HintOwnerView::zeroed();
            let ptr = &mut owner as *mut HintOwnerView;
            HintOwnerView::construct_at(ptr);

            let entryPtr = Box::into_raw(Box::new(HintEntryView::zeroed()));
            HintEntryView::construct_at(entryPtr);
            (*entryPtr).count = 1;
            (*entryPtr).base = 0;
            (*entryPtr).scale = 1.0;
            (*entryPtr).position = AnmFloat3View::from_xyz(0.0, 0.0, 0.0);
            owner.loadedStageLists[0].Append(&mut (*entryPtr).link as *mut HintLinkView);

            let first = owner.loadedStageLists[0].next;
            assert_eq!(owner.ConsumeEntries(first, 0), 0);
            // count 1 -> 0, position.y += scale * 8.0, entry unlinked, slot advanced.
            assert_eq!((*entryPtr).count, 0);
            assert_eq!((*entryPtr).position.y, 8.0);
            assert!(owner.loadedStageLists[0].next.is_null());
            assert!((*entryPtr).link.next.is_null());
            assert!((*entryPtr).link.previous.is_null());
            assert_eq!(owner.nextVmSlot, 1);

            drop(Box::from_raw(entryPtr));
            crate::GameScoreState::g_GameScoreState.dialogIndex = previous_base;
            g_AnmRenderManagerView = previous_manager;
            crate::AnmManager::g_AsciiManagerView = previous_effect;
            g_GameOwner477814 = null_mut();
        }
    }

    #[test]
    fn update_without_vms_increments_counters() {
        let _guard = lock();
        unsafe {
            let previous_manager = g_AnmRenderManagerView;
            let previous_mode = crate::GameScoreState::g_GameScoreState.selectedStage;
            let previous_base = crate::GameScoreState::g_GameScoreState.dialogIndex;
            let previous_player = crate::BulletManager::g_Player;
            g_AnmRenderManagerView = null_mut();
            crate::GameScoreState::g_GameScoreState.selectedStage = 0;
            crate::GameScoreState::g_GameScoreState.dialogIndex = 0;
            crate::BulletManager::g_Player = null_mut();

            let mut owner = HintOwnerView::zeroed();
            let ptr = &mut owner as *mut HintOwnerView;
            HintOwnerView::construct_at(ptr);
            owner.currentBase = 0;
            owner.counter10 = 4;
            owner.counter14 = 2;
            assert_eq!(owner.Update(), 1);
            assert_eq!(owner.counter10, 5);
            assert_eq!(owner.counter14, 3);

            g_AnmRenderManagerView = previous_manager;
            crate::GameScoreState::g_GameScoreState.selectedStage = previous_mode;
            crate::GameScoreState::g_GameScoreState.dialogIndex = previous_base;
            crate::BulletManager::g_Player = previous_player;
            g_GameOwner477814 = null_mut();
        }
    }

    #[test]
    fn initialize_registers_chain_and_cleanup_unregisters() {
        let _guard = lock();
        unsafe {
            let previous_chain = g_Chain;
            let previous_owner = g_GameOwner477814;
            let previous_mode = (*addr_of_mut!(g_MainSupervisorView)).configuration.hintMode;
            let mut chain = Box::new(Chain::new());
            g_Chain = &mut *chain as *mut Chain;
            (*addr_of_mut!(g_MainSupervisorView)).configuration.hintMode = 0;

            let mut owner = HintOwnerView::zeroed();
            let ptr = &mut owner as *mut HintOwnerView;
            HintOwnerView::construct_at(ptr);
            assert_eq!(owner.Initialize(), 0);
            assert!(!owner.updateChain.is_null());
            assert!(!owner.drawChain.is_null());
            assert_eq!((*owner.updateChain).prio, 25);
            assert_eq!((*owner.drawChain).prio, 44);
            assert!((*owner.updateChain).callback.is_some());
            assert!((*owner.drawChain).callback.is_some());

            CleanupHintOwner(ptr);
            assert!(g_GameOwner477814.is_null());
            owner.updateChain = null_mut();
            owner.drawChain = null_mut();

            g_Chain = previous_chain;
            g_GameOwner477814 = previous_owner;
            (*addr_of_mut!(g_MainSupervisorView)).configuration.hintMode = previous_mode;
        }
    }

    #[test]
    fn export_automatic_hints_writes_cp932_header_and_entry() {
        let _guard = lock();
        unsafe {
            let path = "hint/hint_export_test.txt";
            let mut owner = HintOwnerView::zeroed();
            let ptr = &mut owner as *mut HintOwnerView;
            HintOwnerView::construct_at(ptr);

            let entryPtr = Box::into_raw(Box::new(HintEntryView::zeroed()));
            HintEntryView::construct_at(entryPtr);
            (*entryPtr).remaining = 5;
            (*entryPtr).count = 3;
            (*entryPtr).base = 0;
            (*entryPtr).alignment = 1;
            (*entryPtr).time = 300;
            (*entryPtr).scale = 1.5;
            (*entryPtr).color = 0xff_ff_80_40;
            core::ptr::copy_nonoverlapping(
                b"Test".as_ptr(),
                hint_entry_text_ptr_mut(entryPtr),
                4,
            );
            owner.exportStageLists[2].Append(&mut (*entryPtr).link as *mut HintLinkView);

            assert_eq!(ExportAutomaticHints(ptr, path), 0);
            let written = crate::Platform::vfs_read_file(path).expect("hint file written");
            let text = String::from_utf8_lossy(&written);
            assert!(text.contains("Version = 0.0"));
            assert!(text.contains("Time-stamp: <"));
            assert!(text.contains("Stage : 2"));
            assert!(text.contains("\tRemain\t: 5\r\n"));
            assert!(text.contains("\tText\t: \"Test\"\r\n"));
            assert!(text.contains("\tCount\t: 3\r\n"));
            assert!(text.contains("\tBase\t: start\r\n"));
            assert!(text.contains("\tAlign\t: left\r\n"));
            assert!(text.contains("\tTime\t: 300\r\n"));
            assert!(text.contains("\tAlpha\t: 255\r\n"));
            assert!(text.contains("\tColor\t: 255, 128, 64\r\n"));
            assert!(text.contains("\tScale\t: 1.5\r\n"));
            assert!(text.contains("StageEnd\r\n"));
            // CP932 header bytes remain raw Shift-JIS, not UTF-8.
            assert!(written.windows(6).any(|w| w == b"\x93\x8c\x95\xfb\x95\x97"));

            ClearHintLists(ptr);
            crate::Platform::vfs_remove_file(path);
            g_GameOwner477814 = null_mut();
        }
    }

    #[test]
    fn localtime_utc_components() {
        let t = hint_localtime_utc(946684800); // 2000-01-01 00:00 UTC
        assert_eq!(t.tm_year + 1900, 2000);
        assert_eq!(t.tm_mon + 1, 1);
        assert_eq!(t.tm_mday, 1);
        assert_eq!(t.tm_hour, 0);
        assert_eq!(t.tm_min, 0);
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
