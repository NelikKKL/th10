// Port of DecomphelpLeafAccessors.cpp (generated leaf accessors).
//
// The original file is machine-generated verifier glue: small straight-line
// getters/setters over raw x86 byte layouts (th10::leaf namespace) plus a few
// address-based typed-class views. The Rust port keeps every function name
// and the byte-offset semantics, using unaligned typed loads/stores over
// `usize` addresses. Absolute image addresses (LEAF_GLOB) are mapped into a
// lazy shadow image buffer so the accessors stay memory-safe in the port.
//
// Functions Fn0040B050 and Fn0040B060 already live in GameManager::leaf (and
// are re-exported below); they are not duplicated here.

use crate::AnmManager::{AnmVmView, g_AnmRenderManagerView};
use crate::Enemy::EnemyFullObjectView;
use crate::Gui::{GameStatisticsOwner, GameStatisticsRecord};
use crate::StageScript::{StageFogInterpolationView, StageScriptView};

// ---------------------------------------------------------------------------
// Unaligned memory helpers over byte addresses
// ---------------------------------------------------------------------------

#[inline]
pub unsafe fn leaf_rd_u8(a: usize) -> u8 { core::ptr::read_unaligned(a as *const u8) }
#[inline]
pub unsafe fn leaf_rd_i8(a: usize) -> i8 { core::ptr::read_unaligned(a as *const i8) }
#[inline]
pub unsafe fn leaf_rd_u16(a: usize) -> u16 { core::ptr::read_unaligned(a as *const u16) }
#[inline]
pub unsafe fn leaf_rd_i16(a: usize) -> i16 { core::ptr::read_unaligned(a as *const i16) }
#[inline]
pub unsafe fn leaf_rd_u32(a: usize) -> u32 { core::ptr::read_unaligned(a as *const u32) }
#[inline]
pub unsafe fn leaf_rd_i32(a: usize) -> i32 { core::ptr::read_unaligned(a as *const i32) }
#[inline]
pub unsafe fn leaf_rd_u64(a: usize) -> u64 { core::ptr::read_unaligned(a as *const u64) }
#[inline]
pub unsafe fn leaf_rd_i64(a: usize) -> i64 { core::ptr::read_unaligned(a as *const i64) }
#[inline]
pub unsafe fn leaf_rd_f32(a: usize) -> f32 { core::ptr::read_unaligned(a as *const f32) }
#[inline]
pub unsafe fn leaf_rd_f64(a: usize) -> f64 { core::ptr::read_unaligned(a as *const f64) }
#[inline]
pub unsafe fn leaf_rd_ptr(a: usize) -> usize { leaf_rd_u32(a) as usize }

#[inline]
pub unsafe fn leaf_wr_u8(a: usize, v: u8) { core::ptr::write_unaligned(a as *mut u8, v) }
#[inline]
pub unsafe fn leaf_wr_i8(a: usize, v: i8) { core::ptr::write_unaligned(a as *mut i8, v) }
#[inline]
pub unsafe fn leaf_wr_u16(a: usize, v: u16) { core::ptr::write_unaligned(a as *mut u16, v) }
#[inline]
pub unsafe fn leaf_wr_i16(a: usize, v: i16) { core::ptr::write_unaligned(a as *mut i16, v) }
#[inline]
pub unsafe fn leaf_wr_u32(a: usize, v: u32) { core::ptr::write_unaligned(a as *mut u32, v) }
#[inline]
pub unsafe fn leaf_wr_i32(a: usize, v: i32) { core::ptr::write_unaligned(a as *mut i32, v) }
#[inline]
pub unsafe fn leaf_wr_u64(a: usize, v: u64) { core::ptr::write_unaligned(a as *mut u64, v) }
#[inline]
pub unsafe fn leaf_wr_i64(a: usize, v: i64) { core::ptr::write_unaligned(a as *mut i64, v) }
#[inline]
pub unsafe fn leaf_wr_f32(a: usize, v: f32) { core::ptr::write_unaligned(a as *mut f32, v) }
#[inline]
pub unsafe fn leaf_wr_f64(a: usize, v: f64) { core::ptr::write_unaligned(a as *mut f64, v) }
#[inline]
pub unsafe fn leaf_wr_ptr(a: usize, v: usize) { leaf_wr_u32(a, v as u32) }

// ---------------------------------------------------------------------------
// LEAF_GLOB absolute-address image shadow (max VA in the original: 0x497d8c)
// ---------------------------------------------------------------------------

pub const LEAF_GLOB_IMAGE_SIZE: usize = 0x498000;

static mut LEAF_GLOB_IMAGE: Option<Vec<u8>> = None;

/// C++ `LEAF_GLOB(a)` returns `(u8 *)(uintptr_t)a` into the fixed TH10 image
/// (base 0x00400000). The web port has no image at that virtual address, so a
/// lazily allocated shadow image with the same offsets backs those accesses.
pub unsafe fn LEAF_GLOB(address: u32) -> *mut u8 {
    let addr = address as usize;
    if LEAF_GLOB_IMAGE.is_none() {
        LEAF_GLOB_IMAGE = Some(vec![0u8; LEAF_GLOB_IMAGE_SIZE]);
    }
    let image = LEAF_GLOB_IMAGE.as_mut().unwrap();
    if addr < image.len() {
        image.as_mut_ptr().add(addr)
    } else {
        core::ptr::null_mut()
    }
}

// ---------------------------------------------------------------------------
// Already implemented leaf helpers (GameManager.cpp): delegate, do not duplicate
// ---------------------------------------------------------------------------

pub use crate::GameManager::leaf::{Fn0040B050, Fn0040B060};

// ---------------------------------------------------------------------------
// Named typed accessors and address-based class views
// ---------------------------------------------------------------------------

#[repr(C)]
pub struct LeafCompare00404E90View {
    pub _opaque: [u8; 0],
}

impl LeafCompare00404E90View {
    // 0x00404E90: signed comparison of the word at +0x04 against value.
    pub unsafe fn Compare(this: *mut Self, value: i32) -> i32 {
        let rhs = value;
        let lhs = leaf_rd_i32(this as usize + 4);
        (lhs >= rhs) as i32
    }
}

// 0x00404990-style typed leaf accessors from the top of the original file.
// 0x00404c90: StageFogInterpolationView-compatible receiver; duration is +0x84.
pub unsafe fn SetStageFogInterpolationDuration(
    value: u32,
    pThis: *mut StageFogInterpolationView,
) {
    (*pThis).duration = value as i32;
}

// 0x00404d30: clear duration at +0x84.
pub unsafe fn ClearStageFogInterpolationDuration(pThis: *mut StageFogInterpolationView) {
    (*pThis).duration = 0;
}

// 0x00404f20: clear AnmVmView visible bit (flags35C bit 0).
pub unsafe fn ClearAnmVmVisible(pThis: *mut AnmVmView) {
    (*pThis).set_visible(0);
}

// 0x004087d0: set AnmVmView pendingInterrupt at +0x304.
pub unsafe fn SetAnmVmPendingInterrupt(value: u16, pThis: *mut AnmVmView) {
    (*pThis).pendingInterrupt = value as i16;
}

// 0x00408820: EnemyFullObjectView::runtime.worldMotion.position.x at +0x1068.
pub unsafe fn EnemyWorldPositionXPointer(
    enemy: *mut EnemyFullObjectView,
) -> *mut f32 {
    core::ptr::addr_of_mut!((*enemy).runtime.worldMotion.position.x)
}

// 0x00408830: read one raw word from AnmVmView::angularVelocity at +0x30.
pub unsafe fn ReadAnmVmAngularVelocityWord(index: i32, vm: *mut AnmVmView) -> u32 {
    let base = core::ptr::addr_of_mut!((*vm).angularVelocity) as *mut u32;
    core::ptr::read_unaligned(base.wrapping_offset(index as isize))
}

// 0x00408840 / 0x00408850: clear/set bit 0 of StageScriptView::flags at +0x2a18.
pub unsafe fn ClearStageScriptFlag0(stage: *mut StageScriptView) {
    (*stage).flags &= !1u32;
}

pub unsafe fn SetStageScriptFlag0(stage: *mut StageScriptView) {
    (*stage).flags |= 1u32;
}

// 0x004088a0: address one GameStatisticsOwner::records entry.
pub unsafe fn GameStatisticsRecordAt(
    index: i32,
    owner: *mut GameStatisticsOwner,
) -> *mut GameStatisticsRecord {
    let base = core::ptr::addr_of_mut!((*owner).records) as *mut GameStatisticsRecord;
    base.wrapping_offset(index as isize)
}

// Identity / getter / flag / setter address-based views.
macro_rules! leaf_identity_view {
    ($name:ident) => {
        #[repr(C)]
        pub struct $name {
            pub _opaque: [u8; 0],
        }
        impl $name {
            pub unsafe fn Get(this: *mut Self) -> u32 {
                this as usize as u32
            }
        }
    };
}
leaf_identity_view!(LeafIdentity00401100View);
leaf_identity_view!(LeafIdentity00401FA0View);
leaf_identity_view!(LeafIdentity00405400View);
leaf_identity_view!(LeafIdentity00413240View);
leaf_identity_view!(LeafIdentity00427E10View);
leaf_identity_view!(LeafIdentity00438400View);
leaf_identity_view!(LeafIdentity0043BF90View);
leaf_identity_view!(LeafIdentity004458D0View);
leaf_identity_view!(LeafIdentity004458E0View);
leaf_identity_view!(LeafIdentity004458F0View);
leaf_identity_view!(LeafIdentity00446210View);

// 0x00438250: __thiscall dword getter at +0x14.
#[repr(C)]
pub struct LeafGetter00438250View {
    pub _opaque: [u8; 0],
}
impl LeafGetter00438250View {
    pub unsafe fn Get(this: *mut Self) -> u32 {
        leaf_rd_u32(this as usize + 0x14)
    }
}

// 0x004383F0 / 0x00438410: member identity helpers with one stack argument.
#[repr(C)]
pub struct LeafIdentity004383F0View {
    pub _opaque: [u8; 0],
}
impl LeafIdentity004383F0View {
    pub unsafe fn Get(this: *mut Self, unused: u32) -> *mut u8 {
        let _ = unused;
        this as *mut u8
    }
}

#[repr(C)]
pub struct LeafIdentity00438410View {
    pub _opaque: [u8; 0],
}
impl LeafIdentity00438410View {
    pub unsafe fn Get(this: *mut Self, unused: u32) -> *mut u8 {
        let _ = unused;
        this as *mut u8
    }
}

// 0x00405e10: one-argument __thiscall flag-clear helper at +0x10.
#[repr(C)]
pub struct LeafFlag00405E10View {
    pub _opaque: [u8; 0],
}
impl LeafFlag00405E10View {
    pub unsafe fn Clear(this: *mut Self) -> *mut u8 {
        let p = this as usize;
        let old = leaf_rd_u32(p + 0x10);
        leaf_wr_u32(p + 0x10, old & !1u32);
        this as *mut u8
    }
}

macro_rules! leaf_value_setter_view {
    ($name:ident, $offset:expr) => {
        #[repr(C)]
        pub struct $name {
            pub _opaque: [u8; 0],
        }
        impl $name {
            pub unsafe fn Set(this: *mut Self, value: u32) -> u32 {
                leaf_wr_u32(this as usize + $offset, value);
                value
            }
        }
    };
}
leaf_value_setter_view!(LeafValueSetter00405370View, 0x0);
leaf_value_setter_view!(LeafValueSetter00412F10View, 0x10);
leaf_value_setter_view!(LeafValueSetter00412F20View, 0x0c);
leaf_value_setter_view!(LeafValueSetter0040CF00View, 0x3c);
leaf_value_setter_view!(LeafValueSetter0040CF10View, 0x44);
leaf_value_setter_view!(LeafValueSetter0040CF20View, 0x48);
leaf_value_setter_view!(LeafValueSetter0040CF80View, 0x440);

// Fn00427E20 uses a local `struct Pair`; ported explicitly (pair copy order).
pub unsafe fn Fn00427E20(p0: *mut u8, p1: *mut u8, p2: *mut u8) -> *mut u8 {
    let out = p0 as usize;
    let middle = p1 as usize;
    let input = p2 as usize;
    // *middle = *in; *out = *middle;
    let first = leaf_rd_u32(input);
    let second = leaf_rd_u32(input + 4);
    leaf_wr_u32(middle, first);
    leaf_wr_u32(middle + 4, second);
    let first2 = leaf_rd_u32(middle);
    let second2 = leaf_rd_u32(middle + 4);
    leaf_wr_u32(out, first2);
    leaf_wr_u32(out + 4, second2);
    p0
}

// ---------------------------------------------------------------------------
// Generated leaf accessors (th10::leaf)
// ---------------------------------------------------------------------------

// // 0x404990: return this->field_44
pub unsafe fn Fn00404990(mut pThis: *mut u8) -> u32 {
    let mut pThis: usize = pThis as usize;
    return ((leaf_rd_u32((((((pThis).wrapping_add(((0x44) as usize))))) as usize))) as u32);
}

// // 0x405150: pOther->field_48 = value (value in eax, object in ecx)
pub unsafe fn Fn00405150(mut pObj: *mut u8, mut value: u32) {
    let mut pObj: usize = pObj as usize;
    ({ let __a1 = (((((pObj).wrapping_add(((0x48) as usize))))) as usize); let __v = (value); leaf_wr_u32((__a1), (value) as u32); __v });
}

// // 0x408790: bit 0 of (flags_58 >> 2 | flags_58)
pub unsafe fn Fn00408790(mut pThis: *mut u8) -> u32 {
    let mut pThis: usize = pThis as usize;
    let mut flags: u32 = 0;
    ({ let __v = (leaf_rd_u32((((((pThis).wrapping_add(((0x58) as usize))))) as usize))); flags = __v; __v });
    return ((((((((flags) >> (2))) | (flags))) & (((1) as u32)))) as u32);
}

// // 0x4087c0: bit 1 of flags_58
pub unsafe fn Fn004087C0(mut pThis: *mut u8) -> u32 {
    let mut pThis: usize = pThis as usize;
    return ((((((leaf_rd_u32((((((pThis).wrapping_add(((0x58) as usize))))) as usize))) >> (1))) & (((1) as u32)))) as u32);
}

// // 0x408aa0: return 0
pub unsafe fn Fn00408AA0() -> i32 {
    return ((0) as i32);
}

// // 0x408800: empty body
pub unsafe fn Fn00408800() {
}

// // 0x40acc0: this->word_8 & mask
pub unsafe fn Fn0040ACC0(mut pThis: *mut u8, mut mask: u32) -> u32 {
    let mut pThis: usize = pThis as usize;
    return ((((((leaf_rd_u16((((((pThis).wrapping_add(((8) as usize))))) as usize))) as u32)) & (mask))) as u32);
}

// // 0x40ad10: this->field_4 = this->field_0
pub unsafe fn Fn0040AD10(mut pThis: *mut u8) {
    let mut pThis: usize = pThis as usize;
    ({ let __a1 = (((((pThis).wrapping_add(((4) as usize))))) as usize); let __v = (leaf_rd_u32((((pThis)) as usize))); leaf_wr_u32((__a1), (leaf_rd_u32((((pThis)) as usize))) as u32); __v });
}

// // 0x40b030: return 1
pub unsafe fn Fn0040B030() -> i32 {
    return ((1) as i32);
}

// // 0x40b500: bit 0 of flags_20
pub unsafe fn Fn0040B500(mut pThis: *mut u8) -> u32 {
    let mut pThis: usize = pThis as usize;
    return ((((leaf_rd_u32((((((pThis).wrapping_add(((0x20) as usize))))) as usize))) & (((1) as u32)))) as u32);
}

// // 0x40c5d0: zero the two dwords at +0x1000
pub unsafe fn Fn0040C5D0(mut pThis: *mut u8) {
    let mut pThis: usize = pThis as usize;
    ({ let __a1 = (((((pThis).wrapping_add(((0x1000) as usize))))) as usize); let __v = (((0) as u32)); leaf_wr_u32((__a1), (((0) as u32)) as u32); __v });
    ({ let __a2 = (((((pThis).wrapping_add(((0x1004) as usize))))) as usize); let __v = (((0) as u32)); leaf_wr_u32((__a2), (((0) as u32)) as u32); __v });
}

// // 0x40c940: zero the first three dwords (a vector reset)
pub unsafe fn Fn0040C940(mut pThis: *mut u8) {
    let mut pThis: usize = pThis as usize;
    ({ let __a1 = (((((pThis).wrapping_add(((0) as usize))))) as usize); let __v = (((0) as u32)); leaf_wr_u32((__a1), (((0) as u32)) as u32); __v });
    ({ let __a2 = (((((pThis).wrapping_add(((4) as usize))))) as usize); let __v = (((0) as u32)); leaf_wr_u32((__a2), (((0) as u32)) as u32); __v });
    ({ let __a3 = (((((pThis).wrapping_add(((8) as usize))))) as usize); let __v = (((0) as u32)); leaf_wr_u32((__a3), (((0) as u32)) as u32); __v });
}

// // 0x40cc40: this->field_4->field_4
pub unsafe fn Fn0040CC40(mut pThis: *mut u8) -> u32 {
    let mut pThis: usize = pThis as usize;
    return ((leaf_rd_u32((((((leaf_rd_ptr((((((pThis).wrapping_add(((4) as usize))))) as usize))).wrapping_add(((4) as usize))))) as usize))) as u32);
}

// // 0x40ce40: this->field_9eb8->field_78
pub unsafe fn Fn0040CE40(mut pThis: *mut u8) -> u32 {
    let mut pThis: usize = pThis as usize;
    return ((leaf_rd_u32((((((leaf_rd_ptr((((((pThis).wrapping_add(((0x9eb8) as usize))))) as usize))).wrapping_add(((0x78) as usize))))) as usize))) as u32);
}

// // 0x421cd0: return this->byte_13d
pub unsafe fn Fn00421CD0(mut pThis: *mut u8) -> u32 {
    let mut pThis: usize = pThis as usize;
    return ((leaf_rd_u8((((((pThis).wrapping_add(((0x13d) as usize))))) as usize))) as u32);
}

// // 0x42a810: write the 'USER' magic
pub unsafe fn Fn0042A810(mut pThis: *mut u8) {
    let mut pThis: usize = pThis as usize;
    ({ let __a1 = (((pThis)) as usize); let __v = (((0x52455355) as u32)); leaf_wr_u32((__a1), (((0x52455355) as u32)) as u32); __v });
}

// // 0x434bf0: pTable->entries_b0[index * 9]
pub unsafe fn Fn00434BF0(mut index: i32, mut pTable: *mut u8) -> u32 {
    let mut pTable: usize = pTable as usize;
    return ((leaf_rd_u32((((((((pTable).wrapping_add(((0xb0) as usize))))) as usize).wrapping_add(((((index).wrapping_mul(9))) as usize).wrapping_mul(4usize)))))) as u32);
}

// // 0x4381e0: reset a small string-ish header (capacity 0xf, size 0, empty)
pub unsafe fn Fn004381E0(mut pThis: *mut u8) {
    let mut pThis: usize = pThis as usize;
    ({ let __a1 = (((((pThis).wrapping_add(((0x18) as usize))))) as usize); let __v = (((0xf) as u32)); leaf_wr_u32((__a1), (((0xf) as u32)) as u32); __v });
    ({ let __a2 = (((((pThis).wrapping_add(((0x14) as usize))))) as usize); let __v = (((0) as u32)); leaf_wr_u32((__a2), (((0) as u32)) as u32); __v });
    ({ let __a3 = (((((pThis).wrapping_add(((4) as usize))))) as usize); let __v = (((0) as u8)); leaf_wr_u8((__a3), (((0) as u8)) as u8); __v });
}

// // 0x449860: *a == *b
pub unsafe fn Fn00449860(mut a: *mut u8, mut b: *mut u8) -> i32 {
    let mut a: usize = a as usize;
    let mut b: usize = b as usize;
    return ((((leaf_rd_i32((((a)) as usize))) == (leaf_rd_i32((((b)) as usize))))) as i32);
}

// // 0x44c620: reset a (scale, bias) pair to (1.0f, 0)
pub unsafe fn Fn0044C620(mut pThis: *mut u8) {
    let mut pThis: usize = pThis as usize;
    ({ let __a1 = (((((pThis).wrapping_add(((4) as usize))))) as usize); let __v = (((0) as u32)); leaf_wr_u32((__a1), (((0) as u32)) as u32); __v });
    ({ let __a2 = (((((pThis).wrapping_add(((0) as usize))))) as usize); let __v = (((0x3f800000) as u32)); leaf_wr_u32((__a2), (((0x3f800000) as u32)) as u32); __v });
}

// // 0x404410: mov dword ptr [eax + 1ee4h],1h; ret
pub unsafe fn Fn00404410(mut pThis: *mut u8) {
    let mut pThis: usize = pThis as usize;
    ({ let __a1 = (((((pThis).wrapping_add(((0x1ee4) as usize))))) as usize); let __v = (((0x1) as u32)); leaf_wr_u32((__a1), (((0x1) as u32)) as u32); __v });
}

// // 0x404ce0: mov eax,dword ptr [eax + 84h]; ret
pub unsafe fn Fn00404CE0(mut pThis: *mut u8) -> u32 {
    let mut pThis: usize = pThis as usize;
    return ((leaf_rd_u32((((((pThis).wrapping_add(((0x84) as usize))))) as usize))) as u32);
}

// // 0x405160: mov dword ptr [eax + 44h],ecx; ret
pub unsafe fn Fn00405160(mut value: u32, mut pThis: *mut u8) {
    let mut pThis: usize = pThis as usize;
    ({ let __a1 = (((((pThis).wrapping_add(((0x44) as usize))))) as usize); let __v = (value); leaf_wr_u32((__a1), (value) as u32); __v });
}

// // 0x4051b0: mov byte ptr [eax + 3ada6ch],cl; ret
pub unsafe fn Fn004051B0(mut value: u8, mut pThis: *mut u8) {
    let mut pThis: usize = pThis as usize;
    ({ let __a1 = (((((pThis).wrapping_add(((0x3ada6c) as usize))))) as usize); let __v = (value); leaf_wr_u8((__a1), (value) as u8); __v });
}

// // 0x405340: mov dword ptr [eax + 73245ch],1h; mov dword ptr [eax + 732458h],ecx; ret
pub unsafe fn Fn00405340(mut pThis: *mut u8, mut value: u32) {
    let mut pThis: usize = pThis as usize;
    ({ let __a1 = (((((pThis).wrapping_add(((0x73245c) as usize))))) as usize); let __v = (((0x1) as u32)); leaf_wr_u32((__a1), (((0x1) as u32)) as u32); __v });
    ({ let __a2 = (((((pThis).wrapping_add(((0x732458) as usize))))) as usize); let __v = (value); leaf_wr_u32((__a2), (value) as u32); __v });
}

// // 0x405360: mov eax,dword ptr [eax + 8h]; ret
pub unsafe fn Fn00405360(mut pThis: *mut u8) -> u32 {
    let mut pThis: usize = pThis as usize;
    return ((leaf_rd_u32((((((pThis).wrapping_add(((0x8) as usize))))) as usize))) as u32);
}

// // 0x405390: mov eax,dword ptr [eax + 4h]; ret
pub unsafe fn Fn00405390(mut pThis: *mut u8) -> u32 {
    let mut pThis: usize = pThis as usize;
    return ((leaf_rd_u32((((((pThis).wrapping_add(((0x4) as usize))))) as usize))) as u32);
}

// // 0x4053a0: mov eax,dword ptr [eax + 60h]; and eax,1h; ret
pub unsafe fn Fn004053A0(mut pThis: *mut u8) -> u32 {
    let mut pThis: usize = pThis as usize;
    return ((((leaf_rd_u32((((((pThis).wrapping_add(((0x60) as usize))))) as usize))) & (((1) as u32)))) as u32);
}

// // 0x4053d0: mov eax,dword ptr [eax + 3ch]; ret
pub unsafe fn Fn004053D0(mut pThis: *mut u8) -> u32 {
    let mut pThis: usize = pThis as usize;
    return ((leaf_rd_u32((((((pThis).wrapping_add(((0x3c) as usize))))) as usize))) as u32);
}

// // 0x4054a0: add eax,3c0h; ret
pub unsafe fn Fn004054A0(mut pThis: *mut u8) -> *mut u8 {
    let mut pThis: usize = pThis as usize;
    return ((((pThis).wrapping_add(((0x3c0) as usize)))) as usize) as *mut u8;
}

// // 0x405560: mov eax,dword ptr [eax + 378ch]; and eax,1h; ret
pub unsafe fn Fn00405560(mut pThis: *mut u8) -> u32 {
    let mut pThis: usize = pThis as usize;
    return ((((leaf_rd_u32((((((pThis).wrapping_add(((0x378c) as usize))))) as usize))) & (((1) as u32)))) as u32);
}

// // 0x405580: mov eax,dword ptr [eax + 3788h]; ret
pub unsafe fn Fn00405580(mut pThis: *mut u8) -> u32 {
    let mut pThis: usize = pThis as usize;
    return ((leaf_rd_u32((((((pThis).wrapping_add(((0x3788) as usize))))) as usize))) as u32);
}

// // 0x405590: mov eax,dword ptr [eax + ecx*4+10h]; ret
pub unsafe fn Fn00405590(mut index: i32, mut pThis: *mut u8) -> u32 {
    let mut pThis: usize = pThis as usize;
    return ((leaf_rd_u32((((((((pThis).wrapping_add(((0x10) as usize))))) as usize).wrapping_add(((index) as usize).wrapping_mul(4usize)))))) as u32);
}

// // 0x405850: mov eax,1h; ret
pub unsafe fn Fn00405850() -> i32 {
    return ((1) as i32);
}

// // 0x405b90: mov ax,word ptr [eax + 8h]; ret
pub unsafe fn Fn00405B90(mut pThis: *mut u8) -> u16 {
    let mut pThis: usize = pThis as usize;
    return ((leaf_rd_u16((((((pThis).wrapping_add(((0x8) as usize))))) as usize))) as u16);
}

// // 0x405bb0: mov eax,dword ptr [eax + 28h]; ret
pub unsafe fn Fn00405BB0(mut pThis: *mut u8) -> u32 {
    let mut pThis: usize = pThis as usize;
    return ((leaf_rd_u32((((((pThis).wrapping_add(((0x28) as usize))))) as usize))) as u32);
}

// // 0x405ca0: mov eax,dword ptr [eax + 3e0b50h]; ret
pub unsafe fn Fn00405CA0(mut pThis: *mut u8) -> u32 {
    let mut pThis: usize = pThis as usize;
    return ((leaf_rd_u32((((((pThis).wrapping_add(((0x3e0b50) as usize))))) as usize))) as u32);
}

// // 0x408780: mov eax,dword ptr [eax + 58h]; shr eax,2h; and eax,1h; ret
pub unsafe fn Fn00408780(mut pThis: *mut u8) -> u32 {
    let mut pThis: usize = pThis as usize;
    return ((((((leaf_rd_u32((((((pThis).wrapping_add(((0x58) as usize))))) as usize))) >> (2))) & (((1) as u32)))) as u32);
}

// // 0x4088b0: mov eax,dword ptr [eax + 9ec8h]; ret
pub unsafe fn Fn004088B0(mut pThis: *mut u8) -> u32 {
    let mut pThis: usize = pThis as usize;
    return ((leaf_rd_u32((((((pThis).wrapping_add(((0x9ec8) as usize))))) as usize))) as u32);
}

// // 0x408ab0: xor eax,eax; ret
pub unsafe fn Fn00408AB0() -> i32 {
    return ((0) as i32);
}

// // 0x40ac00: mov eax,dword ptr [eax]; ret
pub unsafe fn Fn0040AC00(mut pThis: *mut u8) -> u32 {
    let mut pThis: usize = pThis as usize;
    return ((leaf_rd_u32((((pThis)) as usize))) as u32);
}

// // 0x40ac10: mov dword ptr [eax + 8974h],ecx; ret
pub unsafe fn Fn0040AC10(mut value: u32, mut pThis: *mut u8) {
    let mut pThis: usize = pThis as usize;
    ({ let __a1 = (((((pThis).wrapping_add(((0x8974) as usize))))) as usize); let __v = (value); leaf_wr_u32((__a1), (value) as u32); __v });
}

// // 0x40acd0: movzx  eax,word ptr [eax + 6h]; and eax,ecx; ret
pub unsafe fn Fn0040ACD0(mut pThis: *mut u8, mut mask: u32) -> u32 {
    let mut pThis: usize = pThis as usize;
    return ((((((leaf_rd_u16((((((pThis).wrapping_add(((0x6) as usize))))) as usize))) as u32)) & (mask))) as u32);
}

// // 0x40ad50: mov dword ptr [eax + 0d0h],ecx; ret
pub unsafe fn Fn0040AD50(mut value: u32, mut pThis: *mut u8) {
    let mut pThis: usize = pThis as usize;
    ({ let __a1 = (((((pThis).wrapping_add(((0xd0) as usize))))) as usize); let __v = (value); leaf_wr_u32((__a1), (value) as u32); __v });
}

// // 0x40ad80: mov dword ptr [eax + 8h],ecx; ret
pub unsafe fn Fn0040AD80(mut value: u32, mut pThis: *mut u8) {
    let mut pThis: usize = pThis as usize;
    ({ let __a1 = (((((pThis).wrapping_add(((0x8) as usize))))) as usize); let __v = (value); leaf_wr_u32((__a1), (value) as u32); __v });
}

// // 0x40ad90: mov eax,dword ptr [eax]; ret
pub unsafe fn Fn0040AD90(mut pThis: *mut u8) -> u32 {
    let mut pThis: usize = pThis as usize;
    return ((leaf_rd_u32((((pThis)) as usize))) as u32);
}

// // 0x40ae30: mov eax,dword ptr [eax]; ret
pub unsafe fn Fn0040AE30(mut pThis: *mut u8) -> u32 {
    let mut pThis: usize = pThis as usize;
    return ((leaf_rd_u32((((pThis)) as usize))) as u32);
}

// // 0x40ae40: mov eax,dword ptr [eax + 4h]; ret
pub unsafe fn Fn0040AE40(mut pThis: *mut u8) -> u32 {
    let mut pThis: usize = pThis as usize;
    return ((leaf_rd_u32((((((pThis).wrapping_add(((0x4) as usize))))) as usize))) as u32);
}

// // 0x40b040: mov eax,1h; ret
pub unsafe fn Fn0040B040() -> i32 {
    return ((1) as i32);
}

// // 0x40b310: xor eax,eax; ret
pub unsafe fn Fn0040B310() -> i32 {
    return ((0) as i32);
}

// // 0x40b470: mov eax,dword ptr [eax + 74h]; shr eax,2h; and eax,1h; ret
pub unsafe fn Fn0040B470(mut pThis: *mut u8) -> u32 {
    let mut pThis: usize = pThis as usize;
    return ((((((leaf_rd_u32((((((pThis).wrapping_add(((0x74) as usize))))) as usize))) >> (2))) & (((1) as u32)))) as u32);
}

// // 0x40b510: mov eax,dword ptr [eax + 20h]; shr eax,1; and eax,1h; ret
pub unsafe fn Fn0040B510(mut pThis: *mut u8) -> u32 {
    let mut pThis: usize = pThis as usize;
    return ((((((leaf_rd_u32((((((pThis).wrapping_add(((0x20) as usize))))) as usize))) >> (1))) & (((1) as u32)))) as u32);
}

// // 0x40b520: add eax,1d86ch; ret
pub unsafe fn Fn0040B520(mut pThis: *mut u8) -> *mut u8 {
    let mut pThis: usize = pThis as usize;
    return ((((pThis).wrapping_add(((0x1d86c) as usize)))) as usize) as *mut u8;
}

// // 0x40c460: mov dword ptr [eax],ecx; ret
pub unsafe fn Fn0040C460(mut value: u32, mut pThis: *mut u8) {
    let mut pThis: usize = pThis as usize;
    ({ let __a1 = (((pThis)) as usize); let __v = (value); leaf_wr_u32((__a1), (value) as u32); __v });
}

// // 0x40c520: mov eax,dword ptr [eax + 4h]; ret
pub unsafe fn Fn0040C520(mut pThis: *mut u8) -> u32 {
    let mut pThis: usize = pThis as usize;
    return ((leaf_rd_u32((((((pThis).wrapping_add(((0x4) as usize))))) as usize))) as u32);
}

// // 0x40c530: movzx  eax,word ptr [eax]; and eax,ecx; ret
pub unsafe fn Fn0040C530(mut pThis: *mut u8, mut mask: u32) -> u32 {
    let mut pThis: usize = pThis as usize;
    return ((((((leaf_rd_u16((((pThis)) as usize))) as u32)) & (mask))) as u32);
}

// // 0x40c5b0: mov eax,dword ptr [eax + 50h]; ret
pub unsafe fn Fn0040C5B0(mut pThis: *mut u8) -> u32 {
    let mut pThis: usize = pThis as usize;
    return ((leaf_rd_u32((((((pThis).wrapping_add(((0x50) as usize))))) as usize))) as u32);
}

// // 0x40c5c0: mov eax,dword ptr [eax + 34h]; ret
pub unsafe fn Fn0040C5C0(mut pThis: *mut u8) -> u32 {
    let mut pThis: usize = pThis as usize;
    return ((leaf_rd_u32((((((pThis).wrapping_add(((0x34) as usize))))) as usize))) as u32);
}

// // 0x40c5e0: xor eax,eax; ret
pub unsafe fn Fn0040C5E0() -> i32 {
    return ((0) as i32);
}

// // 0x40c820: mov eax,dword ptr [eax + ecx*4+0ch]; ret
pub unsafe fn Fn0040C820(mut index: i32, mut pThis: *mut u8) -> u32 {
    let mut pThis: usize = pThis as usize;
    return ((leaf_rd_u32((((((((pThis).wrapping_add(((0xc) as usize))))) as usize).wrapping_add(((index) as usize).wrapping_mul(4usize)))))) as u32);
}

// // 0x40c890: mov eax,dword ptr [eax]; ret
pub unsafe fn Fn0040C890(mut pThis: *mut u8) -> u32 {
    let mut pThis: usize = pThis as usize;
    return ((leaf_rd_u32((((pThis)) as usize))) as u32);
}

// // 0x40c8a0: mov dword ptr [eax],ecx; ret
pub unsafe fn Fn0040C8A0(mut value: u32, mut pThis: *mut u8) {
    let mut pThis: usize = pThis as usize;
    ({ let __a1 = (((pThis)) as usize); let __v = (value); leaf_wr_u32((__a1), (value) as u32); __v });
}

// // 0x40c8b0: mov eax,dword ptr [eax]; ret
pub unsafe fn Fn0040C8B0(mut pThis: *mut u8) -> u32 {
    let mut pThis: usize = pThis as usize;
    return ((leaf_rd_u32((((pThis)) as usize))) as u32);
}

// // 0x40c8c0: mov dword ptr [eax],ecx; ret
pub unsafe fn Fn0040C8C0(mut value: u32, mut pThis: *mut u8) {
    let mut pThis: usize = pThis as usize;
    ({ let __a1 = (((pThis)) as usize); let __v = (value); leaf_wr_u32((__a1), (value) as u32); __v });
}

// // 0x40c8d0: mov eax,dword ptr [eax + 4h]; ret
pub unsafe fn Fn0040C8D0(mut pThis: *mut u8) -> u32 {
    let mut pThis: usize = pThis as usize;
    return ((leaf_rd_u32((((((pThis).wrapping_add(((0x4) as usize))))) as usize))) as u32);
}

// // 0x40c8e0: mov dword ptr [eax + 4h],ecx; ret
pub unsafe fn Fn0040C8E0(mut value: u32, mut pThis: *mut u8) {
    let mut pThis: usize = pThis as usize;
    ({ let __a1 = (((((pThis).wrapping_add(((0x4) as usize))))) as usize); let __v = (value); leaf_wr_u32((__a1), (value) as u32); __v });
}

// // 0x40c8f0: mov eax,dword ptr [eax + 8h]; ret
pub unsafe fn Fn0040C8F0(mut pThis: *mut u8) -> u32 {
    let mut pThis: usize = pThis as usize;
    return ((leaf_rd_u32((((((pThis).wrapping_add(((0x8) as usize))))) as usize))) as u32);
}

// // 0x40c900: mov dword ptr [eax + 8h],ecx; ret
pub unsafe fn Fn0040C900(mut value: u32, mut pThis: *mut u8) {
    let mut pThis: usize = pThis as usize;
    ({ let __a1 = (((((pThis).wrapping_add(((0x8) as usize))))) as usize); let __v = (value); leaf_wr_u32((__a1), (value) as u32); __v });
}

// // 0x40c980: mov dword ptr [eax],ecx; ret
pub unsafe fn Fn0040C980(mut value: u32, mut pThis: *mut u8) {
    let mut pThis: usize = pThis as usize;
    ({ let __a1 = (((pThis)) as usize); let __v = (value); leaf_wr_u32((__a1), (value) as u32); __v });
}

// // 0x40c990: mov eax,dword ptr [eax]; ret
pub unsafe fn Fn0040C990(mut pThis: *mut u8) -> u32 {
    let mut pThis: usize = pThis as usize;
    return ((leaf_rd_u32((((pThis)) as usize))) as u32);
}

// // 0x40cc10: add eax,2ch; ret
pub unsafe fn Fn0040CC10(mut pThis: *mut u8) -> *mut u8 {
    let mut pThis: usize = pThis as usize;
    return ((((pThis).wrapping_add(((0x2c) as usize)))) as usize) as *mut u8;
}

// // 0x40cc20: add eax,13c0h; ret
pub unsafe fn Fn0040CC20(mut pThis: *mut u8) -> *mut u8 {
    let mut pThis: usize = pThis as usize;
    return ((((pThis).wrapping_add(((0x13c0) as usize)))) as usize) as *mut u8;
}

// // 0x40cc30: add eax,23fch; ret
pub unsafe fn Fn0040CC30(mut pThis: *mut u8) -> *mut u8 {
    let mut pThis: usize = pThis as usize;
    return ((((pThis).wrapping_add(((0x23fc) as usize)))) as usize) as *mut u8;
}

// // 0x40cd10: and dword ptr [eax + 30h],0fffffffeh; ret
pub unsafe fn Fn0040CD10(mut pThis: *mut u8) {
    let mut pThis: usize = pThis as usize;
    ({ let __a1 = (((((pThis).wrapping_add(((0x30) as usize))))) as usize); let __v = (((leaf_rd_u32((__a1))) & ((!(0x1u32))))); leaf_wr_u32((__a1), (((leaf_rd_u32((__a1))) & ((!(0x1u32))))) as u32); __v });
}

// // 0x40cda0: mov eax,dword ptr [eax + 458h]; ret
pub unsafe fn Fn0040CDA0(mut pThis: *mut u8) -> u32 {
    let mut pThis: usize = pThis as usize;
    return ((leaf_rd_u32((((((pThis).wrapping_add(((0x458) as usize))))) as usize))) as u32);
}

// // 0x40cdb0: mov eax,dword ptr [eax + 3504h]; ret
pub unsafe fn Fn0040CDB0(mut pThis: *mut u8) -> u32 {
    let mut pThis: usize = pThis as usize;
    return ((leaf_rd_u32((((((pThis).wrapping_add(((0x3504) as usize))))) as usize))) as u32);
}

// // 0x40cde0: mov byte ptr [eax + 3508h],1h; ret
pub unsafe fn Fn0040CDE0(mut pThis: *mut u8) {
    let mut pThis: usize = pThis as usize;
    ({ let __a1 = (((((pThis).wrapping_add(((0x3508) as usize))))) as usize); let __v = (((0x1) as u8)); leaf_wr_u8((__a1), (((0x1) as u8)) as u8); __v });
}

// // 0x40cdf0: mov eax,dword ptr [eax + 78h]; ret
pub unsafe fn Fn0040CDF0(mut pThis: *mut u8) -> u32 {
    let mut pThis: usize = pThis as usize;
    return ((leaf_rd_u32((((((pThis).wrapping_add(((0x78) as usize))))) as usize))) as u32);
}

// // 0x40ce00: mov dword ptr [eax + 9e90h],ecx; ret
pub unsafe fn Fn0040CE00(mut value: u32, mut pThis: *mut u8) {
    let mut pThis: usize = pThis as usize;
    ({ let __a1 = (((((pThis).wrapping_add(((0x9e90) as usize))))) as usize); let __v = (value); leaf_wr_u32((__a1), (value) as u32); __v });
}

// // 0x40ce70: add eax,9a48h; ret
pub unsafe fn Fn0040CE70(mut pThis: *mut u8) -> *mut u8 {
    let mut pThis: usize = pThis as usize;
    return ((((pThis).wrapping_add(((0x9a48) as usize)))) as usize) as *mut u8;
}

// // 0x40ce90: or  dword ptr [eax + 378ch],8h; ret
pub unsafe fn Fn0040CE90(mut pThis: *mut u8) {
    let mut pThis: usize = pThis as usize;
    ({ let __a1 = (((((pThis).wrapping_add(((0x378c) as usize))))) as usize); let __v = (((leaf_rd_u32((__a1))) | (0x8u32))); leaf_wr_u32((__a1), (((leaf_rd_u32((__a1))) | (0x8u32))) as u32); __v });
}

// // 0x40ced0: mov eax,dword ptr [eax + 378ch]; shr eax,3h; and eax,1h; ret
pub unsafe fn Fn0040CED0(mut pThis: *mut u8) -> u32 {
    let mut pThis: usize = pThis as usize;
    return ((((((leaf_rd_u32((((((pThis).wrapping_add(((0x378c) as usize))))) as usize))) >> (3))) & (((1) as u32)))) as u32);
}

// // 0x412da0: mov dword ptr [eax + 34h],ecx; ret
pub unsafe fn Fn00412DA0(mut value: u32, mut pThis: *mut u8) {
    let mut pThis: usize = pThis as usize;
    ({ let __a1 = (((((pThis).wrapping_add(((0x34) as usize))))) as usize); let __v = (value); leaf_wr_u32((__a1), (value) as u32); __v });
}

// // 0x412df0: mov eax,dword ptr [eax + 34h]; ret
pub unsafe fn Fn00412DF0(mut pThis: *mut u8) -> u32 {
    let mut pThis: usize = pThis as usize;
    return ((leaf_rd_u32((((((pThis).wrapping_add(((0x34) as usize))))) as usize))) as u32);
}

// // 0x412e00: mov dword ptr [eax + 34h],0h; ret
pub unsafe fn Fn00412E00(mut pThis: *mut u8) {
    let mut pThis: usize = pThis as usize;
    ({ let __a1 = (((((pThis).wrapping_add(((0x34) as usize))))) as usize); let __v = (((0x0) as u32)); leaf_wr_u32((__a1), (((0x0) as u32)) as u32); __v });
}

// // 0x412f50: or  dword ptr [eax + 28h],1h; ret
pub unsafe fn Fn00412F50(mut pThis: *mut u8) {
    let mut pThis: usize = pThis as usize;
    ({ let __a1 = (((((pThis).wrapping_add(((0x28) as usize))))) as usize); let __v = (((leaf_rd_u32((__a1))) | (0x1u32))); leaf_wr_u32((__a1), (((leaf_rd_u32((__a1))) | (0x1u32))) as u32); __v });
}

// // 0x412f60: mov eax,dword ptr [eax + 28h]; and eax,1h; ret
pub unsafe fn Fn00412F60(mut pThis: *mut u8) -> u32 {
    let mut pThis: usize = pThis as usize;
    return ((((leaf_rd_u32((((((pThis).wrapping_add(((0x28) as usize))))) as usize))) & (((1) as u32)))) as u32);
}

// // 0x412fa0: and dword ptr [eax + 28h],0fffffffeh; ret
pub unsafe fn Fn00412FA0(mut pThis: *mut u8) {
    let mut pThis: usize = pThis as usize;
    ({ let __a1 = (((((pThis).wrapping_add(((0x28) as usize))))) as usize); let __v = (((leaf_rd_u32((__a1))) & ((!(0x1u32))))); leaf_wr_u32((__a1), (((leaf_rd_u32((__a1))) & ((!(0x1u32))))) as u32); __v });
}

// // 0x41ff30: mov dword ptr [eax + 390h],ecx; ret
pub unsafe fn Fn0041FF30(mut value: u32, mut pThis: *mut u8) {
    let mut pThis: usize = pThis as usize;
    ({ let __a1 = (((((pThis).wrapping_add(((0x390) as usize))))) as usize); let __v = (value); leaf_wr_u32((__a1), (value) as u32); __v });
}

// // 0x41ff40: mov eax,dword ptr [eax + 150h]; shr eax,4h; and eax,1h; ret
pub unsafe fn Fn0041FF40(mut pThis: *mut u8) -> u32 {
    let mut pThis: usize = pThis as usize;
    return ((((((leaf_rd_u32((((((pThis).wrapping_add(((0x150) as usize))))) as usize))) >> (4))) & (((1) as u32)))) as u32);
}

// // 0x4200c0: mov eax,1h; ret
pub unsafe fn Fn004200C0() -> i32 {
    return ((1) as i32);
}

// // 0x421c90: mov eax,dword ptr [eax + 150h]; shr eax,6h; and eax,1h; ret
pub unsafe fn Fn00421C90(mut pThis: *mut u8) -> u32 {
    let mut pThis: usize = pThis as usize;
    return ((((((leaf_rd_u32((((((pThis).wrapping_add(((0x150) as usize))))) as usize))) >> (6))) & (((1) as u32)))) as u32);
}

// // 0x421ca0: mov eax,dword ptr [eax + 150h]; shr eax,5h; and eax,1h; ret
pub unsafe fn Fn00421CA0(mut pThis: *mut u8) -> u32 {
    let mut pThis: usize = pThis as usize;
    return ((((((leaf_rd_u32((((((pThis).wrapping_add(((0x150) as usize))))) as usize))) >> (5))) & (((1) as u32)))) as u32);
}

// // 0x421cb0: mov eax,dword ptr [eax + 150h]; shr eax,3h; and eax,1h; ret
pub unsafe fn Fn00421CB0(mut pThis: *mut u8) -> u32 {
    let mut pThis: usize = pThis as usize;
    return ((((((leaf_rd_u32((((((pThis).wrapping_add(((0x150) as usize))))) as usize))) >> (3))) & (((1) as u32)))) as u32);
}

// // 0x421cc0: mov eax,dword ptr [eax + 150h]; shr eax,1; and eax,1h; ret
pub unsafe fn Fn00421CC0(mut pThis: *mut u8) -> u32 {
    let mut pThis: usize = pThis as usize;
    return ((((((leaf_rd_u32((((((pThis).wrapping_add(((0x150) as usize))))) as usize))) >> (1))) & (((1) as u32)))) as u32);
}

// // 0x421ce0: mov eax,dword ptr [eax + 150h]; and eax,1h; ret
pub unsafe fn Fn00421CE0(mut pThis: *mut u8) -> u32 {
    let mut pThis: usize = pThis as usize;
    return ((((leaf_rd_u32((((((pThis).wrapping_add(((0x150) as usize))))) as usize))) & (((1) as u32)))) as u32);
}

// // 0x421cf0: mov eax,dword ptr [eax + 150h]; shr eax,2h; and eax,1h; ret
pub unsafe fn Fn00421CF0(mut pThis: *mut u8) -> u32 {
    let mut pThis: usize = pThis as usize;
    return ((((((leaf_rd_u32((((((pThis).wrapping_add(((0x150) as usize))))) as usize))) >> (2))) & (((1) as u32)))) as u32);
}

// // 0x421d70: mov word ptr [eax],cx; ret
pub unsafe fn Fn00421D70(mut value: u16, mut pThis: *mut u8) {
    let mut pThis: usize = pThis as usize;
    ({ let __a1 = (((pThis)) as usize); let __v = (value); leaf_wr_u16((__a1), (value) as u16); __v });
}

// // 0x421d80: mov byte ptr [eax + 3ada6ah],0ffh; ret
pub unsafe fn Fn00421D80(mut pThis: *mut u8) {
    let mut pThis: usize = pThis as usize;
    ({ let __a1 = (((((pThis).wrapping_add(((0x3ada6a) as usize))))) as usize); let __v = (((0xff) as u8)); leaf_wr_u8((__a1), (((0xff) as u8)) as u8); __v });
}

// // 0x421d90: mov byte ptr [eax + 3ada6eh],0ffh; ret
pub unsafe fn Fn00421D90(mut pThis: *mut u8) {
    let mut pThis: usize = pThis as usize;
    ({ let __a1 = (((((pThis).wrapping_add(((0x3ada6e) as usize))))) as usize); let __v = (((0xff) as u8)); leaf_wr_u8((__a1), (((0xff) as u8)) as u8); __v });
}

// // 0x421da0: mov byte ptr [eax + 3ada6ch],0ffh; ret
pub unsafe fn Fn00421DA0(mut pThis: *mut u8) {
    let mut pThis: usize = pThis as usize;
    ({ let __a1 = (((((pThis).wrapping_add(((0x3ada6c) as usize))))) as usize); let __v = (((0xff) as u8)); leaf_wr_u8((__a1), (((0xff) as u8)) as u8); __v });
}

// // 0x421db0: mov byte ptr [eax + 3ada6bh],0ffh; ret
pub unsafe fn Fn00421DB0(mut pThis: *mut u8) {
    let mut pThis: usize = pThis as usize;
    ({ let __a1 = (((((pThis).wrapping_add(((0x3ada6b) as usize))))) as usize); let __v = (((0xff) as u8)); leaf_wr_u8((__a1), (((0xff) as u8)) as u8); __v });
}

// // 0x421dc0: mov byte ptr [eax + 3ada68h],3h; ret
pub unsafe fn Fn00421DC0(mut pThis: *mut u8) {
    let mut pThis: usize = pThis as usize;
    ({ let __a1 = (((((pThis).wrapping_add(((0x3ada68) as usize))))) as usize); let __v = (((0x3) as u8)); leaf_wr_u8((__a1), (((0x3) as u8)) as u8); __v });
}

// // 0x421dd0: mov byte ptr [eax + 3ada69h],0ffh; ret
pub unsafe fn Fn00421DD0(mut pThis: *mut u8) {
    let mut pThis: usize = pThis as usize;
    ({ let __a1 = (((((pThis).wrapping_add(((0x3ada69) as usize))))) as usize); let __v = (((0xff) as u8)); leaf_wr_u8((__a1), (((0xff) as u8)) as u8); __v });
}

// // 0x421de0: mov dword ptr [eax + 3ada64h],0h; ret
pub unsafe fn Fn00421DE0(mut pThis: *mut u8) {
    let mut pThis: usize = pThis as usize;
    ({ let __a1 = (((((pThis).wrapping_add(((0x3ada64) as usize))))) as usize); let __v = (((0x0) as u32)); leaf_wr_u32((__a1), (((0x0) as u32)) as u32); __v });
}

// // 0x421df0: mov dword ptr [eax + 3ada70h],0h; ret
pub unsafe fn Fn00421DF0(mut pThis: *mut u8) {
    let mut pThis: usize = pThis as usize;
    ({ let __a1 = (((((pThis).wrapping_add(((0x3ada70) as usize))))) as usize); let __v = (((0x0) as u32)); leaf_wr_u32((__a1), (((0x0) as u32)) as u32); __v });
}

// // 0x421ef0: mov eax,dword ptr [eax + 10h]; ret
pub unsafe fn Fn00421EF0(mut pThis: *mut u8) -> u32 {
    let mut pThis: usize = pThis as usize;
    return ((leaf_rd_u32((((((pThis).wrapping_add(((0x10) as usize))))) as usize))) as u32);
}

// // 0x4221e0: xor eax,eax; ret
pub unsafe fn Fn004221E0() -> i32 {
    return ((0) as i32);
}

// // 0x4221f0: xor eax,eax; ret
pub unsafe fn Fn004221F0() -> i32 {
    return ((0) as i32);
}

// // 0x424590: mov eax,dword ptr [eax + 18h]; ret
pub unsafe fn Fn00424590(mut pThis: *mut u8) -> u32 {
    let mut pThis: usize = pThis as usize;
    return ((leaf_rd_u32((((((pThis).wrapping_add(((0x18) as usize))))) as usize))) as u32);
}

// // 0x4245a0: mov dword ptr [eax + 8988h],ecx; ret
pub unsafe fn Fn004245A0(mut value: u32, mut pThis: *mut u8) {
    let mut pThis: usize = pThis as usize;
    ({ let __a1 = (((((pThis).wrapping_add(((0x8988) as usize))))) as usize); let __v = (value); leaf_wr_u32((__a1), (value) as u32); __v });
}

// // 0x424600: mov eax,dword ptr [eax + 8998h]; ret
pub unsafe fn Fn00424600(mut pThis: *mut u8) -> u32 {
    let mut pThis: usize = pThis as usize;
    return ((leaf_rd_u32((((((pThis).wrapping_add(((0x8998) as usize))))) as usize))) as u32);
}

// // 0x424610: add eax,3cch; ret
pub unsafe fn Fn00424610(mut pThis: *mut u8) -> *mut u8 {
    let mut pThis: usize = pThis as usize;
    return ((((pThis).wrapping_add(((0x3cc) as usize)))) as usize) as *mut u8;
}

// // 0x424640: mov eax,dword ptr [eax + 4h]; ret
pub unsafe fn Fn00424640(mut pThis: *mut u8) -> u32 {
    let mut pThis: usize = pThis as usize;
    return ((leaf_rd_u32((((((pThis).wrapping_add(((0x4) as usize))))) as usize))) as u32);
}

// // 0x424eb0: xor eax,eax; ret
pub unsafe fn Fn00424EB0() -> i32 {
    return ((0) as i32);
}

// // 0x424ec0: xor eax,eax; ret
pub unsafe fn Fn00424EC0() -> i32 {
    return ((0) as i32);
}

// // 0x427c40: sub dword ptr [eax + 30h],ecx; ret
pub unsafe fn Fn00427C40(mut pThis: *mut u8, mut value: u32) {
    let mut pThis: usize = pThis as usize;
    ({ let __a1 = (((((pThis).wrapping_add(((0x30) as usize))))) as usize); let __v = (((leaf_rd_u32((__a1))).wrapping_sub(value))); leaf_wr_u32((__a1), (((leaf_rd_u32((__a1))).wrapping_sub(value))) as u32); __v });
}

// // 0x427df0: mov eax,dword ptr [eax + 2ch]; ret
pub unsafe fn Fn00427DF0(mut pThis: *mut u8) -> u32 {
    let mut pThis: usize = pThis as usize;
    return ((leaf_rd_u32((((((pThis).wrapping_add(((0x2c) as usize))))) as usize))) as u32);
}

// // 0x42a970: mov dword ptr [eax + 2ch],ecx; ret
pub unsafe fn Fn0042A970(mut value: u32, mut pThis: *mut u8) {
    let mut pThis: usize = pThis as usize;
    ({ let __a1 = (((((pThis).wrapping_add(((0x2c) as usize))))) as usize); let __v = (value); leaf_wr_u32((__a1), (value) as u32); __v });
}

// // 0x42a980: mov dword ptr [eax + 28h],ecx; ret
pub unsafe fn Fn0042A980(mut value: u32, mut pThis: *mut u8) {
    let mut pThis: usize = pThis as usize;
    ({ let __a1 = (((((pThis).wrapping_add(((0x28) as usize))))) as usize); let __v = (value); leaf_wr_u32((__a1), (value) as u32); __v });
}

// // 0x42a9c0: mov dword ptr [eax + 4h],0h; ret
pub unsafe fn Fn0042A9C0(mut pThis: *mut u8) {
    let mut pThis: usize = pThis as usize;
    ({ let __a1 = (((((pThis).wrapping_add(((0x4) as usize))))) as usize); let __v = (((0x0) as u32)); leaf_wr_u32((__a1), (((0x0) as u32)) as u32); __v });
}

// // 0x42a9d0: mov ax,word ptr [eax]; ret
pub unsafe fn Fn0042A9D0(mut pThis: *mut u8) -> u16 {
    let mut pThis: usize = pThis as usize;
    return ((leaf_rd_u16((((pThis)) as usize))) as u16);
}

// // 0x434b70: mov dword ptr [eax + 0d4h],0h; ret
pub unsafe fn Fn00434B70(mut pThis: *mut u8) {
    let mut pThis: usize = pThis as usize;
    ({ let __a1 = (((((pThis).wrapping_add(((0xd4) as usize))))) as usize); let __v = (((0x0) as u32)); leaf_wr_u32((__a1), (((0x0) as u32)) as u32); __v });
}

// // 0x434b90: mov eax,dword ptr [eax]; add eax,ecx; ret
pub unsafe fn Fn00434B90(mut pThis: *mut u8, mut offset: u32) -> u32 {
    let mut pThis: usize = pThis as usize;
    return ((((leaf_rd_u32((((pThis)) as usize))).wrapping_add(offset))) as u32);
}

// // 0x434be0: mov eax,dword ptr [eax + ecx*4+3ad06ch]; ret
pub unsafe fn Fn00434BE0(mut index: i32, mut pThis: *mut u8) -> u32 {
    let mut pThis: usize = pThis as usize;
    return ((leaf_rd_u32((((((((pThis).wrapping_add(((0x3ad06c) as usize))))) as usize).wrapping_add(((index) as usize).wrapping_mul(4usize)))))) as u32);
}

// // 0x4359a0: mov eax,dword ptr [eax + 8h]; ret
pub unsafe fn Fn004359A0(mut pThis: *mut u8) -> u32 {
    let mut pThis: usize = pThis as usize;
    return ((leaf_rd_u32((((((pThis).wrapping_add(((0x8) as usize))))) as usize))) as u32);
}

// // 0x4367e0: mov dword ptr [eax + 4h],0h; mov dword ptr [eax + 8h],ecx; ret
pub unsafe fn Fn004367E0(mut pThis: *mut u8, mut value: u32) {
    let mut pThis: usize = pThis as usize;
    ({ let __a1 = (((((pThis).wrapping_add(((0x4) as usize))))) as usize); let __v = (((0x0) as u32)); leaf_wr_u32((__a1), (((0x0) as u32)) as u32); __v });
    ({ let __a2 = (((((pThis).wrapping_add(((0x8) as usize))))) as usize); let __v = (value); leaf_wr_u32((__a2), (value) as u32); __v });
}

// // 0x4367f0: mov eax,dword ptr [eax]; ret
pub unsafe fn Fn004367F0(mut pThis: *mut u8) -> u32 {
    let mut pThis: usize = pThis as usize;
    return ((leaf_rd_u32((((pThis)) as usize))) as u32);
}

// // 0x436800: mov eax,dword ptr [eax + 120h]; ret
pub unsafe fn Fn00436800(mut pThis: *mut u8) -> u32 {
    let mut pThis: usize = pThis as usize;
    return ((leaf_rd_u32((((((pThis).wrapping_add(((0x120) as usize))))) as usize))) as u32);
}

// // 0x436810: mov eax,dword ptr [eax + 100h]; ret
pub unsafe fn Fn00436810(mut pThis: *mut u8) -> u32 {
    let mut pThis: usize = pThis as usize;
    return ((leaf_rd_u32((((((pThis).wrapping_add(((0x100) as usize))))) as usize))) as u32);
}

// // 0x436820: mov eax,dword ptr [eax + 114h]; ret
pub unsafe fn Fn00436820(mut pThis: *mut u8) -> u32 {
    let mut pThis: usize = pThis as usize;
    return ((leaf_rd_u32((((((pThis).wrapping_add(((0x114) as usize))))) as usize))) as u32);
}

// // 0x436830: mov eax,dword ptr [eax + 110h]; ret
pub unsafe fn Fn00436830(mut pThis: *mut u8) -> u32 {
    let mut pThis: usize = pThis as usize;
    return ((leaf_rd_u32((((((pThis).wrapping_add(((0x110) as usize))))) as usize))) as u32);
}

// // 0x436840: mov eax,dword ptr [eax + 104h]; ret
pub unsafe fn Fn00436840(mut pThis: *mut u8) -> u32 {
    let mut pThis: usize = pThis as usize;
    return ((leaf_rd_u32((((((pThis).wrapping_add(((0x104) as usize))))) as usize))) as u32);
}

// // 0x436850: mov eax,dword ptr [eax + 108h]; ret
pub unsafe fn Fn00436850(mut pThis: *mut u8) -> u32 {
    let mut pThis: usize = pThis as usize;
    return ((leaf_rd_u32((((((pThis).wrapping_add(((0x108) as usize))))) as usize))) as u32);
}

// // 0x4389c0: mov dword ptr [eax + 4h],ecx; ret
pub unsafe fn Fn004389C0(mut value: u32, mut pThis: *mut u8) {
    let mut pThis: usize = pThis as usize;
    ({ let __a1 = (((((pThis).wrapping_add(((0x4) as usize))))) as usize); let __v = (value); leaf_wr_u32((__a1), (value) as u32); __v });
}

// // 0x4389d0: mov eax,dword ptr [eax + 4h]; ret
pub unsafe fn Fn004389D0(mut pThis: *mut u8) -> u32 {
    let mut pThis: usize = pThis as usize;
    return ((leaf_rd_u32((((((pThis).wrapping_add(((0x4) as usize))))) as usize))) as u32);
}

// // 0x4389e0: add eax,8h; ret
pub unsafe fn Fn004389E0(mut pThis: *mut u8) -> *mut u8 {
    let mut pThis: usize = pThis as usize;
    return ((((pThis).wrapping_add(((0x8) as usize)))) as usize) as *mut u8;
}

// // 0x43a490: mov dword ptr [eax],0h; mov dword ptr [eax + 4h],0h; ret
pub unsafe fn Fn0043A490(mut pThis: *mut u8) {
    let mut pThis: usize = pThis as usize;
    ({ let __a1 = (((pThis)) as usize); let __v = (((0x0) as u32)); leaf_wr_u32((__a1), (((0x0) as u32)) as u32); __v });
    ({ let __a2 = (((((pThis).wrapping_add(((0x4) as usize))))) as usize); let __v = (((0x0) as u32)); leaf_wr_u32((__a2), (((0x0) as u32)) as u32); __v });
}

// // 0x43bbf0: mov eax,dword ptr [eax + 0ch]; ret
pub unsafe fn Fn0043BBF0(mut pThis: *mut u8) -> u32 {
    let mut pThis: usize = pThis as usize;
    return ((leaf_rd_u32((((((pThis).wrapping_add(((0xc) as usize))))) as usize))) as u32);
}

// // 0x43bc00: mov dword ptr [eax + 0ch],ecx; ret
pub unsafe fn Fn0043BC00(mut value: u32, mut pThis: *mut u8) {
    let mut pThis: usize = pThis as usize;
    ({ let __a1 = (((((pThis).wrapping_add(((0xc) as usize))))) as usize); let __v = (value); leaf_wr_u32((__a1), (value) as u32); __v });
}

// // 0x43bc10: add eax,0ch; ret
pub unsafe fn Fn0043BC10(mut pThis: *mut u8) -> *mut u8 {
    let mut pThis: usize = pThis as usize;
    return ((((pThis).wrapping_add(((0xc) as usize)))) as usize) as *mut u8;
}

// // 0x43e520: mov eax,dword ptr [eax + 90h]; ret
pub unsafe fn Fn0043E520(mut pThis: *mut u8) -> u32 {
    let mut pThis: usize = pThis as usize;
    return ((leaf_rd_u32((((((pThis).wrapping_add(((0x90) as usize))))) as usize))) as u32);
}

// // 0x43e530: mov eax,dword ptr [eax + 0ch]; ret
pub unsafe fn Fn0043E530(mut pThis: *mut u8) -> u32 {
    let mut pThis: usize = pThis as usize;
    return ((leaf_rd_u32((((((pThis).wrapping_add(((0xc) as usize))))) as usize))) as u32);
}

// // 0x441940: mov eax,dword ptr [eax + 44h]; ret
pub unsafe fn Fn00441940(mut pThis: *mut u8) -> u32 {
    let mut pThis: usize = pThis as usize;
    return ((leaf_rd_u32((((((pThis).wrapping_add(((0x44) as usize))))) as usize))) as u32);
}

// // 0x441d60: mov eax,dword ptr [eax + 34h]; ret
pub unsafe fn Fn00441D60(mut pThis: *mut u8) -> u32 {
    let mut pThis: usize = pThis as usize;
    return ((leaf_rd_u32((((((pThis).wrapping_add(((0x34) as usize))))) as usize))) as u32);
}

// // 0x441fd0: mov dword ptr [eax + 24h],ecx; ret
pub unsafe fn Fn00441FD0(mut value: u32, mut pThis: *mut u8) {
    let mut pThis: usize = pThis as usize;
    ({ let __a1 = (((((pThis).wrapping_add(((0x24) as usize))))) as usize); let __v = (value); leaf_wr_u32((__a1), (value) as u32); __v });
}

// // 0x4452e0: mov eax,dword ptr [eax + 35ch]; and eax,1h; ret
pub unsafe fn Fn004452E0(mut pThis: *mut u8) -> u32 {
    let mut pThis: usize = pThis as usize;
    return ((((leaf_rd_u32((((((pThis).wrapping_add(((0x35c) as usize))))) as usize))) & (((1) as u32)))) as u32);
}

// // 0x4458a0: mov eax,dword ptr [eax + 2fch]; ret
pub unsafe fn Fn004458A0(mut pThis: *mut u8) -> u32 {
    let mut pThis: usize = pThis as usize;
    return ((leaf_rd_u32((((((pThis).wrapping_add(((0x2fc) as usize))))) as usize))) as u32);
}

// // 0x44c250: or  dword ptr [eax],2h; ret
pub unsafe fn Fn0044C250(mut pThis: *mut u8) {
    let mut pThis: usize = pThis as usize;
    ({ let __a1 = (((pThis)) as usize); let __v = (((leaf_rd_u32((__a1))) | (0x2u32))); leaf_wr_u32((__a1), (((leaf_rd_u32((__a1))) | (0x2u32))) as u32); __v });
}

// // 0x44c600: dec dword ptr [eax + 4h]; ret
pub unsafe fn Fn0044C600(mut pThis: *mut u8) {
    let mut pThis: usize = pThis as usize;
    ({ let __a1 = (((((pThis).wrapping_add(((0x4) as usize))))) as usize); let __v = (((leaf_rd_u32((__a1))).wrapping_sub(((1) as u32)))); leaf_wr_u32((__a1), (((leaf_rd_u32((__a1))).wrapping_sub(((1) as u32)))) as u32); __v });
}

// // 0x44c760: mov dword ptr [eax],0h; ret
pub unsafe fn Fn0044C760(mut pThis: *mut u8) {
    let mut pThis: usize = pThis as usize;
    ({ let __a1 = (((pThis)) as usize); let __v = (((0x0) as u32)); leaf_wr_u32((__a1), (((0x0) as u32)) as u32); __v });
}

// // 0x44dd30: mov eax,dword ptr [eax + 2ch]; ret
pub unsafe fn Fn0044DD30(mut pThis: *mut u8) -> u32 {
    let mut pThis: usize = pThis as usize;
    return ((leaf_rd_u32((((((pThis).wrapping_add(((0x2c) as usize))))) as usize))) as u32);
}

// // 0x44df40: mov eax,dword ptr [eax + 1000h]; ret
pub unsafe fn Fn0044DF40(mut pThis: *mut u8) -> u32 {
    let mut pThis: usize = pThis as usize;
    return ((leaf_rd_u32((((((pThis).wrapping_add(((0x1000) as usize))))) as usize))) as u32);
}

// // 0x44df50: mov dword ptr [eax + 1000h],ecx; ret
pub unsafe fn Fn0044DF50(mut value: u32, mut pThis: *mut u8) {
    let mut pThis: usize = pThis as usize;
    ({ let __a1 = (((((pThis).wrapping_add(((0x1000) as usize))))) as usize); let __v = (value); leaf_wr_u32((__a1), (value) as u32); __v });
}

// // 0x44df60: mov eax,dword ptr [eax + 102ch]; ret
pub unsafe fn Fn0044DF60(mut pThis: *mut u8) -> u32 {
    let mut pThis: usize = pThis as usize;
    return ((leaf_rd_u32((((((pThis).wrapping_add(((0x102c) as usize))))) as usize))) as u32);
}

// // 0x00004014d0: generated
pub unsafe fn Fn004014D0(mut p0: *mut u8, mut p1: u32) -> u32 {
    let mut p0: usize = p0 as usize;
    ({ let __a1 = ((((((((p0) as usize)).wrapping_add(((0x896c) as usize)))))) as usize); let __v = (((((((p1) ^ (p1))) & (0xffffffffu32))) as u32)); leaf_wr_u32((__a1), (((((((p1) ^ (p1))) & (0xffffffffu32))) as u32)) as u32); __v });
    ({ let __a2 = ((((((((p0) as usize)).wrapping_add(((0x8970) as usize)))))) as usize); let __v = (((((((p1) ^ (p1))) & (0xffffffffu32))) as u32)); leaf_wr_u32((__a2), (((((((p1) ^ (p1))) & (0xffffffffu32))) as u32)) as u32); __v });
    ({ let __a3 = ((((((((p0) as usize)).wrapping_add(((0x8990) as usize)))))) as usize); let __v = (((leaf_rd_u32(((((((((p0) as usize)).wrapping_add(((0x8990) as usize)))))) as usize))).wrapping_add(((1) as u32)))); leaf_wr_u32((__a3), (((leaf_rd_u32(((((((((p0) as usize)).wrapping_add(((0x8990) as usize)))))) as usize))).wrapping_add(((1) as u32)))) as u32); __v });
    return ((0x1u32) as u32);
}

// // 0x000040add0: generated
pub unsafe fn Fn0040ADD0(mut p0: *mut u8, mut p1: u32) -> *mut u8 {
    let mut p0: usize = p0 as usize;
    ({ let __a1 = ((((((((p0) as usize)).wrapping_add(((0x8c) as usize)))))) as usize); let __v = (((((((p1) ^ (p1))) & (0xffffffffu32))) as u32)); leaf_wr_u32((__a1), (((((((p1) ^ (p1))) & (0xffffffffu32))) as u32)) as u32); __v });
    ({ let __a2 = ((((((p0) as usize)))) as usize); let __v = (((((((p1) ^ (p1))) & (0xffffffffu32))) as u32)); leaf_wr_u32((__a2), (((((((p1) ^ (p1))) & (0xffffffffu32))) as u32)) as u32); __v });
    ({ let __a3 = ((((((((p0) as usize)).wrapping_add(((0xd4) as usize)))))) as usize); let __v = (((((((p1) ^ (p1))) & (0xffffffffu32))) as u32)); leaf_wr_u32((__a3), (((((((p1) ^ (p1))) & (0xffffffffu32))) as u32)) as u32); __v });
    ({ let __a4 = ((((((((p0) as usize)).wrapping_add(((0xd0) as usize)))))) as usize); let __v = (((((0x1u32) & (0xffffffffu32))) as u32)); leaf_wr_u32((__a4), (((((0x1u32) & (0xffffffffu32))) as u32)) as u32); __v });
    ({ let __a5 = ((((((((p0) as usize)).wrapping_add(((0x8) as usize)))))) as usize); let __v = (((((0x3e7u32) & (0xffffffffu32))) as u32)); leaf_wr_u32((__a5), (((((0x3e7u32) & (0xffffffffu32))) as u32)) as u32); __v });
    return (((p0)) as usize) as *mut u8;
}

// // 0x000040c910: generated
pub unsafe fn Fn0040C910(mut p0: u32, mut p1: *mut u8) -> u32 {
    let mut p1: usize = p1 as usize;
    ({ let __a1 = ((((((p1) as usize)))) as usize); let __v = (((((p0) & (0xffffffffu32))) as u32)); leaf_wr_u32((__a1), (((((p0) & (0xffffffffu32))) as u32)) as u32); __v });
    return ((p0) as u32);
}

// // 0x000041f820: generated
pub unsafe fn Fn0041F820(mut p0: *mut u8, mut p1: u32) -> *mut u8 {
    let mut p0: usize = p0 as usize;
    ({ let __a1 = ((((((((p0) as usize)).wrapping_add(((0x35c) as usize)))))) as usize); let __v = (((((((((leaf_rd_u32(((((((((p0) as usize)).wrapping_add(((0x35c) as usize)))))) as usize))) & (0xffffffdfu32))) | (0x10u32))) & (0xffffffffu32))) as u32)); leaf_wr_u32((__a1), (((((((((leaf_rd_u32(((((((((p0) as usize)).wrapping_add(((0x35c) as usize)))))) as usize))) & (0xffffffdfu32))) | (0x10u32))) & (0xffffffffu32))) as u32)) as u32); __v });
    return (((p0)) as usize) as *mut u8;
}

// // 0x0000424620: generated
pub unsafe fn Fn00424620(mut p0: u32, mut p1: *mut u8) -> u32 {
    let mut p1: usize = p1 as usize;
    ({ let __a1 = ((((((((p1) as usize)).wrapping_add(((0x332c) as usize)))))) as usize); let __v = (((((p0) & (0xffffffffu32))) as u32)); leaf_wr_u32((__a1), (((((p0) & (0xffffffffu32))) as u32)) as u32); __v });
    ({ let __a2 = ((((((((p1) as usize)).wrapping_add(((0x33c4) as usize)))))) as usize); let __v = (((((p0) & (0xffffffffu32))) as u32)); leaf_wr_u32((__a2), (((((p0) & (0xffffffffu32))) as u32)) as u32); __v });
    ({ let __a3 = ((((((((p1) as usize)).wrapping_add(((0x345c) as usize)))))) as usize); let __v = (((((p0) & (0xffffffffu32))) as u32)); leaf_wr_u32((__a3), (((((p0) & (0xffffffffu32))) as u32)) as u32); __v });
    ({ let __a4 = ((((((((p1) as usize)).wrapping_add(((0x34f4) as usize)))))) as usize); let __v = (((((p0) & (0xffffffffu32))) as u32)); leaf_wr_u32((__a4), (((((p0) & (0xffffffffu32))) as u32)) as u32); __v });
    return ((p0) as u32);
}

// // 0x00004369e0: generated
pub unsafe fn Fn004369E0(mut p0: *mut u8, mut p1: u32) -> *mut u8 {
    let mut p0: usize = p0 as usize;
    ({ let __a1 = ((((((((p0) as usize)).wrapping_add(((0x100) as usize)))))) as usize); let __v = (((((0xffffffffu32) & (0xffffffffu32))) as u32)); leaf_wr_u32((__a1), (((((0xffffffffu32) & (0xffffffffu32))) as u32)) as u32); __v });
    ({ let __a2 = ((((((((p0) as usize)).wrapping_add(((0x104) as usize)))))) as usize); let __v = (((((((p1) ^ (p1))) & (0xffffffffu32))) as u32)); leaf_wr_u32((__a2), (((((((p1) ^ (p1))) & (0xffffffffu32))) as u32)) as u32); __v });
    ({ let __a3 = ((((((((p0) as usize)).wrapping_add(((0x108) as usize)))))) as usize); let __v = (((((((p1) ^ (p1))) & (0xffffffffu32))) as u32)); leaf_wr_u32((__a3), (((((((p1) ^ (p1))) & (0xffffffffu32))) as u32)) as u32); __v });
    ({ let __a4 = ((((((((p0) as usize)).wrapping_add(((0x114) as usize)))))) as usize); let __v = (((((((p1) ^ (p1))) & (0xffffffffu32))) as u32)); leaf_wr_u32((__a4), (((((((p1) ^ (p1))) & (0xffffffffu32))) as u32)) as u32); __v });
    ({ let __a5 = ((((((((p0) as usize)).wrapping_add(((0x11c) as usize)))))) as usize); let __v = (((((((p1) ^ (p1))) & (0xffffffffu32))) as u32)); leaf_wr_u32((__a5), (((((((p1) ^ (p1))) & (0xffffffffu32))) as u32)) as u32); __v });
    ({ let __a6 = ((((((((p0) as usize)).wrapping_add(((0x118) as usize)))))) as usize); let __v = (((((((p1) ^ (p1))) & (0xffffffffu32))) as u32)); leaf_wr_u32((__a6), (((((((p1) ^ (p1))) & (0xffffffffu32))) as u32)) as u32); __v });
    ({ let __a7 = ((((((((p0) as usize)).wrapping_add(((0x120) as usize)))))) as usize); let __v = (((((((p1) ^ (p1))) & (0xffffffffu32))) as u32)); leaf_wr_u32((__a7), (((((((p1) ^ (p1))) & (0xffffffffu32))) as u32)) as u32); __v });
    return (((p0)) as usize) as *mut u8;
}

// // 0x0000438940: generated
pub unsafe fn Fn00438940(mut p0: *mut u8) -> *mut u8 {
    let mut p0: usize = p0 as usize;
    ({ let __a1 = ((((((((p0) as usize)).wrapping_add(((0x2000) as usize)))))) as usize); let __v = (((((((((p0) as usize)) as u32)) & (0xffffffffu32))) as u32)); leaf_wr_u32((__a1), (((((((((p0) as usize)) as u32)) & (0xffffffffu32))) as u32)) as u32); __v });
    ({ let __a2 = ((((((p0) as usize)))) as usize); let __v = (((((0x0u32) & (((0xff) as u32)))) as u8)); leaf_wr_u8((__a2), (((((0x0u32) & (((0xff) as u32)))) as u8)) as u8); __v });
    return (((p0)) as usize) as *mut u8;
}

// // 0x000043cc30: generated
pub unsafe fn Fn0043CC30(mut p0: *mut u8) -> *mut u8 {
    let mut p0: usize = p0 as usize;
    ({ let __a1 = ((((((((p0) as usize)).wrapping_add(((0x5224) as usize)))))) as usize); let __v = (((((0x2u32) & (0xffffffffu32))) as u32)); leaf_wr_u32((__a1), (((((0x2u32) & (0xffffffffu32))) as u32)) as u32); __v });
    return ((((((((((p0) as usize)) as u32)) ^ (((((p0) as usize)) as u32)))) as usize)) as usize) as *mut u8;
}

// // 0x000044c640: generated
pub unsafe fn Fn0044C640(mut p0: *mut u8) -> *mut u8 {
    let mut p0: usize = p0 as usize;
    ({ let __a1 = ((((((((p0) as usize)).wrapping_add(((0x2000) as usize)))))) as usize); let __v = (((((((((p0) as usize)) as u32)) & (0xffffffffu32))) as u32)); leaf_wr_u32((__a1), (((((((((p0) as usize)) as u32)) & (0xffffffffu32))) as u32)) as u32); __v });
    ({ let __a2 = ((((((p0) as usize)))) as usize); let __v = (((((0x0u32) & (((0xff) as u32)))) as u8)); leaf_wr_u8((__a2), (((((0x0u32) & (((0xff) as u32)))) as u8)) as u8); __v });
    ({ let __a3 = ((((((((p0) as usize)).wrapping_add(((0x2004) as usize)))))) as usize); let __v = (((((0x0u32) & (((0xff) as u32)))) as u8)); leaf_wr_u8((__a3), (((((0x0u32) & (((0xff) as u32)))) as u8)) as u8); __v });
    return (((p0)) as usize) as *mut u8;
}

// // 0x000044c6d0: generated
pub unsafe fn Fn0044C6D0(mut p0: *mut u8, mut p1: u32) -> *mut u8 {
    let mut p0: usize = p0 as usize;
    ({ let __a1 = ((((((((p0) as usize)).wrapping_add(((0x8) as usize)))))) as usize); let __v = (((((p1) & (0xffffffffu32))) as u32)); leaf_wr_u32((__a1), (((((p1) & (0xffffffffu32))) as u32)) as u32); __v });
    ({ let __a2 = ((((((((p0) as usize)).wrapping_add(((0xc) as usize)))))) as usize); let __v = (((((((p1) ^ (p1))) & (0xffffffffu32))) as u32)); leaf_wr_u32((__a2), (((((((p1) ^ (p1))) & (0xffffffffu32))) as u32)) as u32); __v });
    ({ let __a3 = ((((((((p0) as usize)).wrapping_add(((0x10) as usize)))))) as usize); let __v = (((((((p1) ^ (p1))) & (0xffffffffu32))) as u32)); leaf_wr_u32((__a3), (((((((p1) ^ (p1))) & (0xffffffffu32))) as u32)) as u32); __v });
    return (((p0)) as usize) as *mut u8;
}

// // 0x000044dbb0: generated
pub unsafe fn Fn0044DBB0(mut p0: *mut u8, mut p1: u32) -> *mut u8 {
    let mut p0: usize = p0 as usize;
    ({ let __a1 = ((((((((p0) as usize)).wrapping_add(((0x90) as usize)))))) as usize); let __v = (((((((p1) ^ (p1))) & (0xffffffffu32))) as u32)); leaf_wr_u32((__a1), (((((((p1) ^ (p1))) & (0xffffffffu32))) as u32)) as u32); __v });
    ({ let __a2 = ((((((p0) as usize)))) as usize); let __v = (((((((p1) ^ (p1))) & (0xffffffffu32))) as u32)); leaf_wr_u32((__a2), (((((((p1) ^ (p1))) & (0xffffffffu32))) as u32)) as u32); __v });
    ({ let __a3 = ((((((((p0) as usize)).wrapping_add(((0x2c) as usize)))))) as usize); let __v = (((((((p1) ^ (p1))) & (0xffffffffu32))) as u32)); leaf_wr_u32((__a3), (((((((p1) ^ (p1))) & (0xffffffffu32))) as u32)) as u32); __v });
    ({ let __a4 = ((((((((p0) as usize)).wrapping_add(((0x7c) as usize)))))) as usize); let __v = (((((((p1) ^ (p1))) & (0xffffffffu32))) as u32)); leaf_wr_u32((__a4), (((((((p1) ^ (p1))) & (0xffffffffu32))) as u32)) as u32); __v });
    return (((p0)) as usize) as *mut u8;
}

// // 0x401cd0: cloned shape of th10::leaf::Fn00404990 (verify_leaves --from-exe)
pub unsafe fn Fn00401CD0(mut pThis: *mut u8) -> u32 {
    let mut pThis: usize = pThis as usize;
    return ((leaf_rd_u32((((((pThis).wrapping_add(((0x394) as usize))))) as usize))) as u32);
}

// // 0x401d90: cloned shape of th10::leaf::Fn0040C5D0 (verify_leaves --from-exe)
pub unsafe fn Fn00401D90(mut pThis: *mut u8) {
    let mut pThis: usize = pThis as usize;
    ({ let __a1 = (((((pThis).wrapping_add(((0x896c) as usize))))) as usize); let __v = (((0) as u32)); leaf_wr_u32((__a1), (((0) as u32)) as u32); __v });
    ({ let __a2 = (((((pThis).wrapping_add(((0x8970) as usize))))) as usize); let __v = (((0) as u32)); leaf_wr_u32((__a2), (((0) as u32)) as u32); __v });
}

// // 0x401f60: cloned shape of th10::leaf::Fn00404410 (verify_leaves --from-exe)
pub unsafe fn Fn00401F60(mut pThis: *mut u8) {
    let mut pThis: usize = pThis as usize;
    ({ let __a1 = (((((pThis).wrapping_add(((0x34) as usize))))) as usize); let __v = (((0x0) as u32)); leaf_wr_u32((__a1), (((0x0) as u32)) as u32); __v });
}

// // 0x401f70: cloned shape of th10::leaf::Fn00404410 (verify_leaves --from-exe)
pub unsafe fn Fn00401F70(mut pThis: *mut u8) {
    let mut pThis: usize = pThis as usize;
    ({ let __a1 = (((((pThis).wrapping_add(((0x44) as usize))))) as usize); let __v = (((0x0) as u32)); leaf_wr_u32((__a1), (((0x0) as u32)) as u32); __v });
}

// // 0x401f80: cloned shape of th10::leaf::Fn00404410 (verify_leaves --from-exe)
pub unsafe fn Fn00401F80(mut pThis: *mut u8) {
    let mut pThis: usize = pThis as usize;
    ({ let __a1 = (((((pThis).wrapping_add(((0x24) as usize))))) as usize); let __v = (((0x0) as u32)); leaf_wr_u32((__a1), (((0x0) as u32)) as u32); __v });
}

// // 0x409dc0: cloned shape of th10::leaf::Fn00404990 (verify_leaves --from-exe)
pub unsafe fn Fn00409DC0(mut pThis: *mut u8) -> u32 {
    let mut pThis: usize = pThis as usize;
    return ((leaf_rd_u32((((((pThis).wrapping_add(((0x44) as usize))))) as usize))) as u32);
}

// // 0x409dd0: cloned shape of th10::leaf::Fn00404990 (verify_leaves --from-exe)
pub unsafe fn Fn00409DD0(mut pThis: *mut u8) -> u32 {
    let mut pThis: usize = pThis as usize;
    return ((leaf_rd_u32((((((pThis).wrapping_add(((0xc) as usize))))) as usize))) as u32);
}

// // 0x409de0: cloned shape of th10::leaf::Fn00404990 (verify_leaves --from-exe)
pub unsafe fn Fn00409DE0(mut pThis: *mut u8) -> u32 {
    let mut pThis: usize = pThis as usize;
    return ((leaf_rd_u32((((((pThis).wrapping_add(((0x899c) as usize))))) as usize))) as u32);
}

// // 0x409df0: cloned shape of th10::leaf::Fn00404990 (verify_leaves --from-exe)
pub unsafe fn Fn00409DF0(mut pThis: *mut u8) -> u32 {
    let mut pThis: usize = pThis as usize;
    return ((leaf_rd_u32((((((pThis).wrapping_add(((0x8994) as usize))))) as usize))) as u32);
}

// // 0x409f30: cloned shape of th10::leaf::Fn00404990 (verify_leaves --from-exe)
pub unsafe fn Fn00409F30(mut pThis: *mut u8) -> u32 {
    let mut pThis: usize = pThis as usize;
    return ((leaf_rd_u32((((((pThis).wrapping_add(((0x8) as usize))))) as usize))) as u32);
}

// // 0x409f60: cloned shape of th10::leaf::Fn00404990 (verify_leaves --from-exe)
pub unsafe fn Fn00409F60(mut pThis: *mut u8) -> u32 {
    let mut pThis: usize = pThis as usize;
    return ((leaf_rd_u32((((((pThis).wrapping_add(((0x60) as usize))))) as usize))) as u32);
}

// // 0x409f70: cloned shape of th10::leaf::Fn0040CE40 (verify_leaves --from-exe)
pub unsafe fn Fn00409F70(mut pThis: *mut u8) -> u32 {
    let mut pThis: usize = pThis as usize;
    return ((leaf_rd_u32((((((leaf_rd_ptr((((((pThis).wrapping_add(((0x54) as usize))))) as usize))).wrapping_add(((0x8) as usize))))) as usize))) as u32);
}

// // 0x409f80: cloned shape of th10::leaf::Fn00404990 (verify_leaves --from-exe)
pub unsafe fn Fn00409F80(mut pThis: *mut u8) -> u32 {
    let mut pThis: usize = pThis as usize;
    return ((leaf_rd_u32((((((pThis).wrapping_add(((0x54) as usize))))) as usize))) as u32);
}

// // 0x40c800: cloned shape of th10::leaf::Fn0040C5D0 (verify_leaves --from-exe)
pub unsafe fn Fn0040C800(mut pThis: *mut u8) {
    let mut pThis: usize = pThis as usize;
    ({ let __a1 = (((((pThis).wrapping_add(((0x1008) as usize))))) as usize); let __v = (((0) as u32)); leaf_wr_u32((__a1), (((0) as u32)) as u32); __v });
    ({ let __a2 = (((((pThis).wrapping_add(((0x100c) as usize))))) as usize); let __v = (((0) as u32)); leaf_wr_u32((__a2), (((0) as u32)) as u32); __v });
}

// // 0x40d4f0: cloned shape of th10::leaf::Fn00408AA0 (verify_leaves --from-exe)
pub unsafe fn Fn0040D4F0() -> i32 {
    return ((0) as i32);
}

// // 0x40d500: cloned shape of th10::leaf::Fn00408AA0 (verify_leaves --from-exe)
pub unsafe fn Fn0040D500() -> i32 {
    return ((0) as i32);
}

// // 0x4130c0: cloned shape of th10::leaf::Fn004054A0 (verify_leaves --from-exe)
pub unsafe fn Fn004130C0(mut pThis: *mut u8) -> *mut u8 {
    let mut pThis: usize = pThis as usize;
    return ((((pThis).wrapping_add(((0xc) as usize)))) as usize) as *mut u8;
}

// // 0x4131f0: cloned shape of th10::leaf::Fn00404990 (verify_leaves --from-exe)
pub unsafe fn Fn004131F0(mut pThis: *mut u8) -> u32 {
    let mut pThis: usize = pThis as usize;
    return ((leaf_rd_u32((((((pThis).wrapping_add(((0x8) as usize))))) as usize))) as u32);
}

// // 0x4136a0: cloned shape of th10::leaf::Fn00404990 (verify_leaves --from-exe)
pub unsafe fn Fn004136A0(mut pThis: *mut u8) -> u32 {
    let mut pThis: usize = pThis as usize;
    return ((leaf_rd_u32((((((pThis).wrapping_add(((0x390) as usize))))) as usize))) as u32);
}

// // 0x413730: cloned shape of th10::leaf::Fn00404990 (verify_leaves --from-exe)
pub unsafe fn Fn00413730(mut pThis: *mut u8) -> u32 {
    let mut pThis: usize = pThis as usize;
    return ((leaf_rd_u32((((((pThis).wrapping_add(((0x9e80) as usize))))) as usize))) as u32);
}

// // 0x4137e0: cloned shape of th10::leaf::Fn00404990 (verify_leaves --from-exe)
pub unsafe fn Fn004137E0(mut pThis: *mut u8) -> u32 {
    let mut pThis: usize = pThis as usize;
    return ((leaf_rd_u32((((((pThis).wrapping_add(((0x10) as usize))))) as usize))) as u32);
}

// // 0x417590: cloned shape of th10::leaf::Fn00404990 (verify_leaves --from-exe)
pub unsafe fn Fn00417590(mut pThis: *mut u8) -> u32 {
    let mut pThis: usize = pThis as usize;
    return ((leaf_rd_u32((((((pThis).wrapping_add(((0x5c) as usize))))) as usize))) as u32);
}

// // 0x4175a0: cloned shape of th10::leaf::Fn00404990 (verify_leaves --from-exe)
pub unsafe fn Fn004175A0(mut pThis: *mut u8) -> u32 {
    let mut pThis: usize = pThis as usize;
    return ((leaf_rd_u32((((((pThis).wrapping_add(((0x54) as usize))))) as usize))) as u32);
}

// // 0x417610: cloned shape of th10::leaf::Fn0040ACD0 (verify_leaves --from-exe)
pub unsafe fn Fn00417610(mut pThis: *mut u8, mut mask: u32) -> u32 {
    let mut pThis: usize = pThis as usize;
    return ((((((leaf_rd_u16((((((pThis).wrapping_add(((0x32) as usize))))) as usize))) as u32)) & (mask))) as u32);
}

// // 0x417620: cloned shape of th10::leaf::Fn0040ACD0 (verify_leaves --from-exe)
pub unsafe fn Fn00417620(mut pThis: *mut u8, mut mask: u32) -> u32 {
    let mut pThis: usize = pThis as usize;
    return ((((((leaf_rd_u16((((((pThis).wrapping_add(((0x2c) as usize))))) as usize))) as u32)) & (mask))) as u32);
}

// // 0x417630: cloned shape of th10::leaf::Fn004054A0 (verify_leaves --from-exe)
pub unsafe fn Fn00417630(mut pThis: *mut u8) -> *mut u8 {
    let mut pThis: usize = pThis as usize;
    return ((((pThis).wrapping_add(((0x2fc) as usize)))) as usize) as *mut u8;
}

// // 0x417640: cloned shape of th10::leaf::Fn00404990 (verify_leaves --from-exe)
pub unsafe fn Fn00417640(mut pThis: *mut u8) -> u32 {
    let mut pThis: usize = pThis as usize;
    return ((leaf_rd_u32((((((pThis).wrapping_add(((0x18) as usize))))) as usize))) as u32);
}

// // 0x417650: cloned shape of th10::leaf::Fn004054A0 (verify_leaves --from-exe)
pub unsafe fn Fn00417650(mut pThis: *mut u8) -> *mut u8 {
    let mut pThis: usize = pThis as usize;
    return ((((pThis).wrapping_add(((0x340) as usize)))) as usize) as *mut u8;
}

// // 0x417680: cloned shape of th10::leaf::Fn00404990 (verify_leaves --from-exe)
pub unsafe fn Fn00417680(mut pThis: *mut u8) -> u32 {
    let mut pThis: usize = pThis as usize;
    return ((leaf_rd_u32((((((pThis).wrapping_add(((0x5c) as usize))))) as usize))) as u32);
}

// // 0x4176a0: cloned shape of th10::leaf::Fn00404990 (verify_leaves --from-exe)
pub unsafe fn Fn004176A0(mut pThis: *mut u8) -> u32 {
    let mut pThis: usize = pThis as usize;
    return ((leaf_rd_u32((((((pThis).wrapping_add(((0x30) as usize))))) as usize))) as u32);
}

// // 0x4176d0: cloned shape of th10::leaf::Fn0040AC00 (verify_leaves --from-exe)
pub unsafe fn Fn004176D0(mut pThis: *mut u8) -> u32 {
    let mut pThis: usize = pThis as usize;
    return ((leaf_rd_u32((((pThis)) as usize))) as u32);
}

// // 0x4176e0: cloned shape of th10::leaf::Fn00404990 (verify_leaves --from-exe)
pub unsafe fn Fn004176E0(mut pThis: *mut u8) -> u32 {
    let mut pThis: usize = pThis as usize;
    return ((leaf_rd_u32((((((pThis).wrapping_add(((0x4) as usize))))) as usize))) as u32);
}

// // 0x418ab0: cloned shape of th10::leaf::Fn00404990 (verify_leaves --from-exe)
pub unsafe fn Fn00418AB0(mut pThis: *mut u8) -> u32 {
    let mut pThis: usize = pThis as usize;
    return ((leaf_rd_u32((((((pThis).wrapping_add(((0x40) as usize))))) as usize))) as u32);
}

// // 0x418c10: cloned shape of th10::leaf::Fn0040C5D0 (verify_leaves --from-exe)
pub unsafe fn Fn00418C10(mut pThis: *mut u8) {
    let mut pThis: usize = pThis as usize;
    ({ let __a1 = (((((pThis).wrapping_add(((0x48) as usize))))) as usize); let __v = (((0) as u32)); leaf_wr_u32((__a1), (((0) as u32)) as u32); __v });
    ({ let __a2 = (((((pThis).wrapping_add(((0x4c) as usize))))) as usize); let __v = (((0) as u32)); leaf_wr_u32((__a2), (((0) as u32)) as u32); __v });
}

// // 0x41ab50: cloned shape of th10::leaf::Fn00404990 (verify_leaves --from-exe)
pub unsafe fn Fn0041AB50(mut pThis: *mut u8) -> u32 {
    let mut pThis: usize = pThis as usize;
    return ((leaf_rd_u32((((((pThis).wrapping_add(((0x12c) as usize))))) as usize))) as u32);
}

// // 0x41ab60: cloned shape of th10::leaf::Fn00404990 (verify_leaves --from-exe)
pub unsafe fn Fn0041AB60(mut pThis: *mut u8) -> u32 {
    let mut pThis: usize = pThis as usize;
    return ((leaf_rd_u32((((((pThis).wrapping_add(((0x24) as usize))))) as usize))) as u32);
}

// // 0x41aca0: cloned shape of th10::leaf::Fn00404990 (verify_leaves --from-exe)
pub unsafe fn Fn0041ACA0(mut pThis: *mut u8) -> u32 {
    let mut pThis: usize = pThis as usize;
    return ((leaf_rd_u32((((((pThis).wrapping_add(((0x45c) as usize))))) as usize))) as u32);
}

// // 0x41bf10: cloned shape of th10::leaf::Fn00408AA0 (verify_leaves --from-exe)
pub unsafe fn Fn0041BF10() -> i32 {
    return ((0) as i32);
}

// // 0x41bf20: cloned shape of th10::leaf::Fn00408AA0 (verify_leaves --from-exe)
pub unsafe fn Fn0041BF20() -> i32 {
    return ((0) as i32);
}

// // 0x41d870: cloned shape of th10::leaf::Fn00408AA0 (verify_leaves --from-exe)
pub unsafe fn Fn0041D870() -> i32 {
    return ((0) as i32);
}

// // 0x41eaf0: cloned shape of th10::leaf::Fn00408AA0 (verify_leaves --from-exe)
pub unsafe fn Fn0041EAF0() -> i32 {
    return ((0) as i32);
}

// // 0x42c830: cloned shape of th10::leaf::Fn00404990 (verify_leaves --from-exe)
pub unsafe fn Fn0042C830(mut pThis: *mut u8) -> u32 {
    let mut pThis: usize = pThis as usize;
    return ((leaf_rd_u32((((((pThis).wrapping_add(((0x3ec) as usize))))) as usize))) as u32);
}

// // 0x401cb0: cloned shape of th10::leaf::Fn004051B0 (verify_leaves --from-exe)
pub unsafe fn Fn00401CB0(mut value: u8, mut pThis: *mut u8) {
    let mut pThis: usize = pThis as usize;
    ({ let __a1 = (((((pThis).wrapping_add(((0x2ff) as usize))))) as usize); let __v = (value); leaf_wr_u8((__a1), (value) as u8); __v });
}

// // 0x401cc0: cloned shape of th10::leaf::SetStageFogInterpolationDuration (verify_leaves --from-exe)
pub unsafe fn Fn00401CC0(mut value: u32, mut pThis: *mut u8) {
    let mut pThis: usize = pThis as usize;
    ({ let __a1 = (((((pThis).wrapping_add(((0x2fc) as usize))))) as usize); let __v = (value); leaf_wr_u32((__a1), (value) as u32); __v });
}

// // 0x401d10: cloned shape of th10::leaf::SetStageFogInterpolationDuration (verify_leaves --from-exe)
pub unsafe fn Fn00401D10(mut value: u32, mut pThis: *mut u8) {
    let mut pThis: usize = pThis as usize;
    ({ let __a1 = (((((pThis).wrapping_add(((0x394) as usize))))) as usize); let __v = (value); leaf_wr_u32((__a1), (value) as u32); __v });
}

// // 0x401fb0: cloned shape of th10::leaf::SetStageFogInterpolationDuration (verify_leaves --from-exe)
pub unsafe fn Fn00401FB0(mut value: u32, mut pThis: *mut u8) {
    let mut pThis: usize = pThis as usize;
    ({ let __a1 = (((((pThis).wrapping_add(((0x898c) as usize))))) as usize); let __v = (value); leaf_wr_u32((__a1), (value) as u32); __v });
}

// // 0x412d50: cloned shape of th10::leaf::Fn00405150 (verify_leaves --from-exe)
pub unsafe fn Fn00412D50(mut pObj: *mut u8, mut value: u32) {
    let mut pObj: usize = pObj as usize;
    ({ let __a1 = (((((pObj).wrapping_add(((0x38) as usize))))) as usize); let __v = (value); leaf_wr_u32((__a1), (value) as u32); __v });
}

// // 0x4130a0: cloned shape of th10::leaf::SetStageFogInterpolationDuration (verify_leaves --from-exe)
pub unsafe fn Fn004130A0(mut value: u32, mut pThis: *mut u8) {
    let mut pThis: usize = pThis as usize;
    ({ let __a1 = (((((pThis).wrapping_add(((0x300) as usize))))) as usize); let __v = (value); leaf_wr_u32((__a1), (value) as u32); __v });
}

// // 0x4130d0: cloned shape of th10::leaf::SetStageFogInterpolationDuration (verify_leaves --from-exe)
pub unsafe fn Fn004130D0(mut value: u32, mut pThis: *mut u8) {
    let mut pThis: usize = pThis as usize;
    ({ let __a1 = (((((pThis).wrapping_add(((0x10) as usize))))) as usize); let __v = (value); leaf_wr_u32((__a1), (value) as u32); __v });
}

// // 0x417580: cloned shape of th10::leaf::SetStageFogInterpolationDuration (verify_leaves --from-exe)
pub unsafe fn Fn00417580(mut value: u32, mut pThis: *mut u8) {
    let mut pThis: usize = pThis as usize;
    ({ let __a1 = (((((pThis).wrapping_add(((0x5c) as usize))))) as usize); let __v = (value); leaf_wr_u32((__a1), (value) as u32); __v });
}

// // 0x4175d0: cloned shape of th10::leaf::SetStageFogInterpolationDuration (verify_leaves --from-exe)
pub unsafe fn Fn004175D0(mut value: u32, mut pThis: *mut u8) {
    let mut pThis: usize = pThis as usize;
    ({ let __a1 = (((((pThis).wrapping_add(((0x54) as usize))))) as usize); let __v = (value); leaf_wr_u32((__a1), (value) as u32); __v });
}

// // 0x4176c0: cloned shape of th10::leaf::Fn0040C460 (verify_leaves --from-exe)
pub unsafe fn Fn004176C0(mut value: u32, mut pThis: *mut u8) {
    let mut pThis: usize = pThis as usize;
    ({ let __a1 = (((pThis)) as usize); let __v = (value); leaf_wr_u32((__a1), (value) as u32); __v });
}

// // 0x418b40: cloned shape of th10::leaf::SetStageFogInterpolationDuration (verify_leaves --from-exe)
pub unsafe fn Fn00418B40(mut value: u32, mut pThis: *mut u8) {
    let mut pThis: usize = pThis as usize;
    ({ let __a1 = (((((pThis).wrapping_add(((0x58) as usize))))) as usize); let __v = (value); leaf_wr_u32((__a1), (value) as u32); __v });
}

// // 0x418b60: cloned shape of th10::leaf::SetAnmVmPendingInterrupt (verify_leaves --from-exe)
pub unsafe fn Fn00418B60(mut value: u16, mut pThis: *mut u8) {
    let mut pThis: usize = pThis as usize;
    ({ let __a1 = (((((pThis).wrapping_add(((0x8) as usize))))) as usize); let __v = (value); leaf_wr_u16((__a1), (value) as u16); __v });
}

// // 0x418b70: cloned shape of th10::leaf::SetStageFogInterpolationDuration (verify_leaves --from-exe)
pub unsafe fn Fn00418B70(mut value: u32, mut pThis: *mut u8) {
    let mut pThis: usize = pThis as usize;
    ({ let __a1 = (((((pThis).wrapping_add(((0x30) as usize))))) as usize); let __v = (value); leaf_wr_u32((__a1), (value) as u32); __v });
}

// // 0x418bd0: cloned shape of th10::leaf::SetStageFogInterpolationDuration (verify_leaves --from-exe)
pub unsafe fn Fn00418BD0(mut value: u32, mut pThis: *mut u8) {
    let mut pThis: usize = pThis as usize;
    ({ let __a1 = (((((pThis).wrapping_add(((0x4) as usize))))) as usize); let __v = (value); leaf_wr_u32((__a1), (value) as u32); __v });
}

// // 0x418be0: cloned shape of th10::leaf::SetStageFogInterpolationDuration (verify_leaves --from-exe)
pub unsafe fn Fn00418BE0(mut value: u32, mut pThis: *mut u8) {
    let mut pThis: usize = pThis as usize;
    ({ let __a1 = (((((pThis).wrapping_add(((0x50) as usize))))) as usize); let __v = (value); leaf_wr_u32((__a1), (value) as u32); __v });
}

// // 0x418bf0: cloned shape of th10::leaf::SetStageFogInterpolationDuration (verify_leaves --from-exe)
pub unsafe fn Fn00418BF0(mut value: u32, mut pThis: *mut u8) {
    let mut pThis: usize = pThis as usize;
    ({ let __a1 = (((((pThis).wrapping_add(((0x34) as usize))))) as usize); let __v = (value); leaf_wr_u32((__a1), (value) as u32); __v });
}

// // 0x41ac00: cloned shape of th10::leaf::SetStageFogInterpolationDuration (verify_leaves --from-exe)
pub unsafe fn Fn0041AC00(mut value: u32, mut pThis: *mut u8) {
    let mut pThis: usize = pThis as usize;
    ({ let __a1 = (((((pThis).wrapping_add(((0x34) as usize))))) as usize); let __v = (value); leaf_wr_u32((__a1), (value) as u32); __v });
}

// // 0x41ac10: cloned shape of th10::leaf::Fn00405150 (verify_leaves --from-exe)
pub unsafe fn Fn0041AC10(mut pObj: *mut u8, mut value: u32) {
    let mut pObj: usize = pObj as usize;
    ({ let __a1 = (((((pObj).wrapping_add(((0x38) as usize))))) as usize); let __v = (value); leaf_wr_u32((__a1), (value) as u32); __v });
}

// // 0x441fe0: cloned shape of th10::leaf::Fn00405150 (verify_leaves --from-exe)
pub unsafe fn Fn00441FE0(mut pObj: *mut u8, mut value: u32) {
    let mut pObj: usize = pObj as usize;
    ({ let __a1 = (((((pObj).wrapping_add(((0x28) as usize))))) as usize); let __v = (value); leaf_wr_u32((__a1), (value) as u32); __v });
}

// // 0x442170: cloned shape of th10::leaf::Fn00405150 (verify_leaves --from-exe)
pub unsafe fn Fn00442170(mut pObj: *mut u8, mut value: u32) {
    let mut pObj: usize = pObj as usize;
    ({ let __a1 = (((((pObj).wrapping_add(((0x48) as usize))))) as usize); let __v = (value); leaf_wr_u32((__a1), (value) as u32); __v });
}

// // 0x000000401c90: generated
pub unsafe fn Fn00401C90() -> u32 {
    return ((0x89acu32) as u32);
}

// // 0x000000401db0: generated
pub unsafe fn Fn00401DB0() {
}

// // 0x000000401f00: generated
pub unsafe fn Fn00401F00(mut p0: *mut u8, mut p1: u32) -> *mut u8 {
    let mut p0: usize = p0 as usize;
    ({ let __a1 = ((((((((p0) as usize)).wrapping_add(((0x38) as usize)))))) as usize); let __v = (((((((p1) ^ (p1))) & (0xffffffffu32))) as u32)); leaf_wr_u32((__a1), (((((((p1) ^ (p1))) & (0xffffffffu32))) as u32)) as u32); __v });
    ({ let __a2 = ((((((((p0) as usize)).wrapping_add(((0x34) as usize)))))) as usize); let __v = (((((((p1) ^ (p1))) & (0xffffffffu32))) as u32)); leaf_wr_u32((__a2), (((((((p1) ^ (p1))) & (0xffffffffu32))) as u32)) as u32); __v });
    ({ let __a3 = ((((((((p0) as usize)).wrapping_add(((0x30) as usize)))))) as usize); let __v = (((((((p1) ^ (p1))) & (0xffffffffu32))) as u32)); leaf_wr_u32((__a3), (((((((p1) ^ (p1))) & (0xffffffffu32))) as u32)) as u32); __v });
    ({ let __a4 = ((((((((p0) as usize)).wrapping_add(((0x2c) as usize)))))) as usize); let __v = (((((((p1) ^ (p1))) & (0xffffffffu32))) as u32)); leaf_wr_u32((__a4), (((((((p1) ^ (p1))) & (0xffffffffu32))) as u32)) as u32); __v });
    ({ let __a5 = ((((((((p0) as usize)).wrapping_add(((0x24) as usize)))))) as usize); let __v = (((((((p1) ^ (p1))) & (0xffffffffu32))) as u32)); leaf_wr_u32((__a5), (((((((p1) ^ (p1))) & (0xffffffffu32))) as u32)) as u32); __v });
    ({ let __a6 = ((((((((p0) as usize)).wrapping_add(((0x20) as usize)))))) as usize); let __v = (((((((p1) ^ (p1))) & (0xffffffffu32))) as u32)); leaf_wr_u32((__a6), (((((((p1) ^ (p1))) & (0xffffffffu32))) as u32)) as u32); __v });
    ({ let __a7 = ((((((((p0) as usize)).wrapping_add(((0x1c) as usize)))))) as usize); let __v = (((((((p1) ^ (p1))) & (0xffffffffu32))) as u32)); leaf_wr_u32((__a7), (((((((p1) ^ (p1))) & (0xffffffffu32))) as u32)) as u32); __v });
    ({ let __a8 = ((((((((p0) as usize)).wrapping_add(((0x18) as usize)))))) as usize); let __v = (((((((p1) ^ (p1))) & (0xffffffffu32))) as u32)); leaf_wr_u32((__a8), (((((((p1) ^ (p1))) & (0xffffffffu32))) as u32)) as u32); __v });
    ({ let __a9 = ((((((((p0) as usize)).wrapping_add(((0x10) as usize)))))) as usize); let __v = (((((((p1) ^ (p1))) & (0xffffffffu32))) as u32)); leaf_wr_u32((__a9), (((((((p1) ^ (p1))) & (0xffffffffu32))) as u32)) as u32); __v });
    ({ let __a10 = ((((((((p0) as usize)).wrapping_add(((0xc) as usize)))))) as usize); let __v = (((((((p1) ^ (p1))) & (0xffffffffu32))) as u32)); leaf_wr_u32((__a10), (((((((p1) ^ (p1))) & (0xffffffffu32))) as u32)) as u32); __v });
    ({ let __a11 = ((((((((p0) as usize)).wrapping_add(((0x8) as usize)))))) as usize); let __v = (((((((p1) ^ (p1))) & (0xffffffffu32))) as u32)); leaf_wr_u32((__a11), (((((((p1) ^ (p1))) & (0xffffffffu32))) as u32)) as u32); __v });
    ({ let __a12 = ((((((((p0) as usize)).wrapping_add(((0x4) as usize)))))) as usize); let __v = (((((((p1) ^ (p1))) & (0xffffffffu32))) as u32)); leaf_wr_u32((__a12), (((((((p1) ^ (p1))) & (0xffffffffu32))) as u32)) as u32); __v });
    ({ let __a13 = ((((((((p0) as usize)).wrapping_add(((0x3c) as usize)))))) as usize); let __v = (((((0x3f800000u32) & (0xffffffffu32))) as u32)); leaf_wr_u32((__a13), (((((0x3f800000u32) & (0xffffffffu32))) as u32)) as u32); __v });
    ({ let __a14 = ((((((((p0) as usize)).wrapping_add(((0x28) as usize)))))) as usize); let __v = (((((0x3f800000u32) & (0xffffffffu32))) as u32)); leaf_wr_u32((__a14), (((((0x3f800000u32) & (0xffffffffu32))) as u32)) as u32); __v });
    ({ let __a15 = ((((((((p0) as usize)).wrapping_add(((0x14) as usize)))))) as usize); let __v = (((((0x3f800000u32) & (0xffffffffu32))) as u32)); leaf_wr_u32((__a15), (((((0x3f800000u32) & (0xffffffffu32))) as u32)) as u32); __v });
    ({ let __a16 = ((((((p0) as usize)))) as usize); let __v = (((((0x3f800000u32) & (0xffffffffu32))) as u32)); leaf_wr_u32((__a16), (((((0x3f800000u32) & (0xffffffffu32))) as u32)) as u32); __v });
    return (((p0)) as usize) as *mut u8;
}

// // 0x000000401f40: generated
pub unsafe fn Fn00401F40(mut p0: *mut u8, mut p1: u32) -> *mut u8 {
    let mut p0: usize = p0 as usize;
    ({ let __a1 = ((((((((p0) as usize)).wrapping_add(((0x4) as usize)))))) as usize); let __v = (((((((p1) ^ (p1))) & (0xffffffffu32))) as u32)); leaf_wr_u32((__a1), (((((((p1) ^ (p1))) & (0xffffffffu32))) as u32)) as u32); __v });
    ({ let __a2 = ((((((p0) as usize)))) as usize); let __v = (((((0xfff0bdc1u32) & (0xffffffffu32))) as u32)); leaf_wr_u32((__a2), (((((0xfff0bdc1u32) & (0xffffffffu32))) as u32)) as u32); __v });
    ({ let __a3 = ((((((((p0) as usize)).wrapping_add(((0x8) as usize)))))) as usize); let __v = (((((((p1) ^ (p1))) & (0xffffffffu32))) as u32)); leaf_wr_u32((__a3), (((((((p1) ^ (p1))) & (0xffffffffu32))) as u32)) as u32); __v });
    return (((p0)) as usize) as *mut u8;
}

// // 0x000000401f90: generated
pub unsafe fn Fn00401F90(mut p0: *mut u8, mut p1: u32) -> *mut u8 {
    let mut p0: usize = p0 as usize;
    ({ let __a1 = ((((((p0) as usize)))) as usize); let __v = (((((p1) & (0xffffffffu32))) as u32)); leaf_wr_u32((__a1), (((((p1) & (0xffffffffu32))) as u32)) as u32); __v });
    ({ let __a2 = ((((((((p0) as usize)).wrapping_add(((0x4) as usize)))))) as usize); let __v = (((((((p1) ^ (p1))) & (0xffffffffu32))) as u32)); leaf_wr_u32((__a2), (((((((p1) ^ (p1))) & (0xffffffffu32))) as u32)) as u32); __v });
    ({ let __a3 = ((((((((p0) as usize)).wrapping_add(((0x8) as usize)))))) as usize); let __v = (((((((p1) ^ (p1))) & (0xffffffffu32))) as u32)); leaf_wr_u32((__a3), (((((((p1) ^ (p1))) & (0xffffffffu32))) as u32)) as u32); __v });
    return (((p0)) as usize) as *mut u8;
}

// // 0x000000401fc0: generated
pub unsafe fn Fn00401FC0() {
}

// // 0x0000004020f0: generated
pub unsafe fn Fn004020F0(mut p0: *mut u8) -> *mut u8 {
    let mut p0: usize = p0 as usize;
    ({ let __a1 = ((((((((p0) as usize)).wrapping_add(((0x40) as usize)))))) as usize); let __v = (((((leaf_rd_u32(((((((((p0) as usize)).wrapping_add(((0x40) as usize)))))) as usize))) & (0xfffffffeu32))) as u32)); leaf_wr_u32((__a1), (((((leaf_rd_u32(((((((((p0) as usize)).wrapping_add(((0x40) as usize)))))) as usize))) & (0xfffffffeu32))) as u32)) as u32); __v });
    return (((p0)) as usize) as *mut u8;
}

// // 0x000000402100: generated
pub unsafe fn Fn00402100(mut p0: *mut u8) -> *mut u8 {
    let mut p0: usize = p0 as usize;
    ({ let __a1 = ((((((((p0) as usize)).wrapping_add(((0x30) as usize)))))) as usize); let __v = (((((leaf_rd_u32(((((((((p0) as usize)).wrapping_add(((0x30) as usize)))))) as usize))) & (0xfffffffeu32))) as u32)); leaf_wr_u32((__a1), (((((leaf_rd_u32(((((((((p0) as usize)).wrapping_add(((0x30) as usize)))))) as usize))) & (0xfffffffeu32))) as u32)) as u32); __v });
    return (((p0)) as usize) as *mut u8;
}

// // 0x000000402110: generated
pub unsafe fn Fn00402110(mut p0: *mut u8) -> *mut u8 {
    let mut p0: usize = p0 as usize;
    ({ let __a1 = ((((((((p0) as usize)).wrapping_add(((0x40) as usize)))))) as usize); let __v = (((((leaf_rd_u32(((((((((p0) as usize)).wrapping_add(((0x40) as usize)))))) as usize))) & (0xfffffffeu32))) as u32)); leaf_wr_u32((__a1), (((((leaf_rd_u32(((((((((p0) as usize)).wrapping_add(((0x40) as usize)))))) as usize))) & (0xfffffffeu32))) as u32)) as u32); __v });
    return (((p0)) as usize) as *mut u8;
}

// // 0x000000402120: generated
pub unsafe fn Fn00402120() {
}

// // 0x000000402130: generated
pub unsafe fn Fn00402130(mut p0: *mut u8) -> *mut u8 {
    let mut p0: usize = p0 as usize;
    ({ let __a1 = ((((((((p0) as usize)).wrapping_add(((0x20) as usize)))))) as usize); let __v = (((((leaf_rd_u32(((((((((p0) as usize)).wrapping_add(((0x20) as usize)))))) as usize))) & (0xfffffffeu32))) as u32)); leaf_wr_u32((__a1), (((((leaf_rd_u32(((((((((p0) as usize)).wrapping_add(((0x20) as usize)))))) as usize))) & (0xfffffffeu32))) as u32)) as u32); __v });
    return (((p0)) as usize) as *mut u8;
}

// // 0x000000402140: generated
pub unsafe fn Fn00402140() {
}

// // 0x000000402150: generated
pub unsafe fn Fn00402150() {
}

// // 0x000000402220: generated
pub unsafe fn Fn00402220(mut p0: *mut u8) -> *mut u8 {
    let mut p0: usize = p0 as usize;
    ({ let __a1 = ((((((((p0) as usize)).wrapping_add(((0x80) as usize)))))) as usize); let __v = (((((leaf_rd_u32(((((((((p0) as usize)).wrapping_add(((0x80) as usize)))))) as usize))) & (0xfffffffeu32))) as u32)); leaf_wr_u32((__a1), (((((leaf_rd_u32(((((((((p0) as usize)).wrapping_add(((0x80) as usize)))))) as usize))) & (0xfffffffeu32))) as u32)) as u32); __v });
    return (((p0)) as usize) as *mut u8;
}

// // 0x000000409e40: generated
pub unsafe fn Fn00409E40() {
}

// // 0x000000409ea0: generated
pub unsafe fn Fn00409EA0() {
}

// // 0x00000040c710: generated
pub unsafe fn Fn0040C710(mut p0: *mut u8, mut p1: u32) -> *mut u8 {
    let mut p0: usize = p0 as usize;
    ({ let __a1 = ((((((p0) as usize)))) as usize); let __v = (((((0x46d0d8u32) & (0xffffffffu32))) as u32)); leaf_wr_u32((__a1), (((((0x46d0d8u32) & (0xffffffffu32))) as u32)) as u32); __v });
    ({ let __a2 = ((((((((p0) as usize)).wrapping_add(((0x1010) as usize)))))) as usize); let __v = (((((((p1) ^ (p1))) & (0xffffffffu32))) as u32)); leaf_wr_u32((__a2), (((((((p1) ^ (p1))) & (0xffffffffu32))) as u32)) as u32); __v });
    ({ let __a3 = ((((((((p0) as usize)).wrapping_add(((0x1014) as usize)))))) as usize); let __v = (((((((p1) ^ (p1))) & (0xffffffffu32))) as u32)); leaf_wr_u32((__a3), (((((((p1) ^ (p1))) & (0xffffffffu32))) as u32)) as u32); __v });
    return (((p0)) as usize) as *mut u8;
}

// // 0x00000040d800: generated
pub unsafe fn Fn0040D800() -> u32 {
    return ((0x1u32) as u32);
}

// // 0x00000040d820: generated
pub unsafe fn Fn0040D820() -> u32 {
    return ((0x1u32) as u32);
}

// // 0x0000004131b0: generated
pub unsafe fn Fn004131B0() {
}

// // 0x0000004136b0: generated
pub unsafe fn Fn004136B0() {
}

// // 0x000000413740: generated
pub unsafe fn Fn00413740(mut p0: *mut u8) -> *mut u8 {
    let mut p0: usize = p0 as usize;
    ({ let __a1 = ((((((((p0) as usize)).wrapping_add(((0x9eb4) as usize)))))) as usize); let __v = (((((leaf_rd_u32(((((((((p0) as usize)).wrapping_add(((0x9eb4) as usize)))))) as usize))) | (0x10u32))) as u32)); leaf_wr_u32((__a1), (((((leaf_rd_u32(((((((((p0) as usize)).wrapping_add(((0x9eb4) as usize)))))) as usize))) | (0x10u32))) as u32)) as u32); __v });
    ({ let __a2 = ((((((((p0) as usize)).wrapping_add(((0x9ecc) as usize)))))) as usize); let __v = (((((0x0u32) & (0xffffffffu32))) as u32)); leaf_wr_u32((__a2), (((((0x0u32) & (0xffffffffu32))) as u32)) as u32); __v });
    return (((p0)) as usize) as *mut u8;
}

// // 0x000000413760: generated
pub unsafe fn Fn00413760(mut p0: *mut u8) -> *mut u8 {
    let mut p0: usize = p0 as usize;
    return ((((((((((p0) as usize)) as u32)) & (0x1u32))) as usize)) as usize) as *mut u8;
}

// // 0x000000413770: generated
pub unsafe fn Fn00413770(mut p0: *mut u8) -> *mut u8 {
    let mut p0: usize = p0 as usize;
    ({ let __a1 = ((((((((p0) as usize)).wrapping_add(((0x9eb4) as usize)))))) as usize); let __v = (((((leaf_rd_u32(((((((((p0) as usize)).wrapping_add(((0x9eb4) as usize)))))) as usize))) | (0x20u32))) as u32)); leaf_wr_u32((__a1), (((((leaf_rd_u32(((((((((p0) as usize)).wrapping_add(((0x9eb4) as usize)))))) as usize))) | (0x20u32))) as u32)) as u32); __v });
    return (((p0)) as usize) as *mut u8;
}

// // 0x000000413780: generated
pub unsafe fn Fn00413780(mut p0: *mut u8) -> *mut u8 {
    let mut p0: usize = p0 as usize;
    return ((((((((((p0) as usize)) as u32)) & (0x1u32))) as usize)) as usize) as *mut u8;
}

// // 0x0000004175c0: generated
pub unsafe fn Fn004175C0(mut p0: *mut u8) -> *mut u8 {
    let mut p0: usize = p0 as usize;
    ({ let __a1 = ((((((((p0) as usize)).wrapping_add(((0x60) as usize)))))) as usize); let __v = (((((leaf_rd_u32(((((((((p0) as usize)).wrapping_add(((0x60) as usize)))))) as usize))) | (0x4u32))) as u32)); leaf_wr_u32((__a1), (((((leaf_rd_u32(((((((((p0) as usize)).wrapping_add(((0x60) as usize)))))) as usize))) | (0x4u32))) as u32)) as u32); __v });
    return (((p0)) as usize) as *mut u8;
}

// // 0x0000004176b0: generated
pub unsafe fn Fn004176B0() {
}

// // 0x0000004176f0: generated
pub unsafe fn Fn004176F0(mut p0: *mut u8) -> *mut u8 {
    let mut p0: usize = p0 as usize;
    ({ let __a1 = ((((((((p0) as usize)).wrapping_add(((0x35c) as usize)))))) as usize); let __v = (((((leaf_rd_u32(((((((((p0) as usize)).wrapping_add(((0x35c) as usize)))))) as usize))) & (0xfffffffdu32))) as u32)); leaf_wr_u32((__a1), (((((leaf_rd_u32(((((((((p0) as usize)).wrapping_add(((0x35c) as usize)))))) as usize))) & (0xfffffffdu32))) as u32)) as u32); __v });
    return (((p0)) as usize) as *mut u8;
}

// // 0x000000417700: generated
pub unsafe fn Fn00417700(mut p0: *mut u8) -> *mut u8 {
    let mut p0: usize = p0 as usize;
    ({ let __a1 = ((((((((p0) as usize)).wrapping_add(((0x35c) as usize)))))) as usize); let __v = (((((leaf_rd_u32(((((((((p0) as usize)).wrapping_add(((0x35c) as usize)))))) as usize))) | (0x2u32))) as u32)); leaf_wr_u32((__a1), (((((leaf_rd_u32(((((((((p0) as usize)).wrapping_add(((0x35c) as usize)))))) as usize))) | (0x2u32))) as u32)) as u32); __v });
    return (((p0)) as usize) as *mut u8;
}

// // 0x0000004189e0: generated
pub unsafe fn Fn004189E0(mut p0: *mut u8, mut p1: u32) -> *mut u8 {
    let mut p0: usize = p0 as usize;
    ({ let __a1 = ((((((((p0) as usize)).wrapping_add(((0x50) as usize)))))) as usize); let __v = (((((((p1) ^ (p1))) & (0xffffffffu32))) as u32)); leaf_wr_u32((__a1), (((((((p1) ^ (p1))) & (0xffffffffu32))) as u32)) as u32); __v });
    ({ let __a2 = ((((((((p0) as usize)).wrapping_add(((0x54) as usize)))))) as usize); let __v = (((((((p1) ^ (p1))) & (0xffffffffu32))) as u32)); leaf_wr_u32((__a2), (((((((p1) ^ (p1))) & (0xffffffffu32))) as u32)) as u32); __v });
    ({ let __a3 = ((((((((p0) as usize)).wrapping_add(((0x4c) as usize)))))) as usize); let __v = (((((((p1) ^ (p1))) & (0xffffffffu32))) as u32)); leaf_wr_u32((__a3), (((((((p1) ^ (p1))) & (0xffffffffu32))) as u32)) as u32); __v });
    ({ let __a4 = ((((((((p0) as usize)).wrapping_add(((0x58) as usize)))))) as usize); let __v = (((((((p1) ^ (p1))) & (0xffffffffu32))) as u32)); leaf_wr_u32((__a4), (((((((p1) ^ (p1))) & (0xffffffffu32))) as u32)) as u32); __v });
    return (((p0)) as usize) as *mut u8;
}

// // 0x0000004189f0: generated
pub unsafe fn Fn004189F0(mut p0: *mut u8) -> *mut u8 {
    let mut p0: usize = p0 as usize;
    ({ let __a1 = ((((((((p0) as usize)).wrapping_add(((0x48) as usize)))))) as usize); let __v = (((leaf_rd_u32(((((((((p0) as usize)).wrapping_add(((0x48) as usize)))))) as usize))).wrapping_add(((1) as u32)))); leaf_wr_u32((__a1), (((leaf_rd_u32(((((((((p0) as usize)).wrapping_add(((0x48) as usize)))))) as usize))).wrapping_add(((1) as u32)))) as u32); __v });
    ({ let __a2 = ((((((((p0) as usize)).wrapping_add(((0x4c) as usize)))))) as usize); let __v = (((leaf_rd_u32(((((((((p0) as usize)).wrapping_add(((0x4c) as usize)))))) as usize))).wrapping_add(((1) as u32)))); leaf_wr_u32((__a2), (((leaf_rd_u32(((((((((p0) as usize)).wrapping_add(((0x4c) as usize)))))) as usize))).wrapping_add(((1) as u32)))) as u32); __v });
    return (((p0)) as usize) as *mut u8;
}

// // 0x000000418ac0: generated
pub unsafe fn Fn00418AC0(mut p0: *mut u8) -> *mut u8 {
    let mut p0: usize = p0 as usize;
    ({ let __a1 = ((((((((p0) as usize)).wrapping_add(((0x10) as usize)))))) as usize); let __v = (((((0x0u32) & (0xffffffffu32))) as u32)); leaf_wr_u32((__a1), (((((0x0u32) & (0xffffffffu32))) as u32)) as u32); __v });
    ({ let __a2 = ((((((((p0) as usize)).wrapping_add(((0xc) as usize)))))) as usize); let __v = (((((0x1u32) & (0xffffffffu32))) as u32)); leaf_wr_u32((__a2), (((((0x1u32) & (0xffffffffu32))) as u32)) as u32); __v });
    return (((p0)) as usize) as *mut u8;
}

// // 0x000000418b50: generated
pub unsafe fn Fn00418B50(mut p0: *mut u8) -> *mut u8 {
    let mut p0: usize = p0 as usize;
    ({ let __a1 = ((((((((p0) as usize)).wrapping_add(((0x60) as usize)))))) as usize); let __v = (((((leaf_rd_u32(((((((((p0) as usize)).wrapping_add(((0x60) as usize)))))) as usize))) & (0xfffffffbu32))) as u32)); leaf_wr_u32((__a1), (((((leaf_rd_u32(((((((((p0) as usize)).wrapping_add(((0x60) as usize)))))) as usize))) & (0xfffffffbu32))) as u32)) as u32); __v });
    return (((p0)) as usize) as *mut u8;
}

// // 0x000000418c20: generated
pub unsafe fn Fn00418C20() {
}

// // 0x000000419890: generated
pub unsafe fn Fn00419890() -> u32 {
    return ((0x1u32) as u32);
}

// // 0x0000004198b0: generated
pub unsafe fn Fn004198B0() -> u32 {
    return ((0x1u32) as u32);
}

// // 0x00000041bee0: generated
pub unsafe fn Fn0041BEE0(mut p0: *mut u8, mut p1: *mut u8) -> *mut u8 {
    let mut p0: usize = p0 as usize;
    let mut p1: usize = p1 as usize;
    ({ let __a1 = ((((((((p1) as usize)).wrapping_add(((0x4) as usize)))))) as usize); let __v = (((((((((p0) as usize)) as u32)) & (0xffffffffu32))) as u32)); leaf_wr_u32((__a1), (((((((((p0) as usize)) as u32)) & (0xffffffffu32))) as u32)) as u32); __v });
    ({ let __a2 = ((((((((p0) as usize)).wrapping_add(((0x8) as usize)))))) as usize); let __v = (((((((((p1) as usize)) as u32)) & (0xffffffffu32))) as u32)); leaf_wr_u32((__a2), (((((((((p1) as usize)) as u32)) & (0xffffffffu32))) as u32)) as u32); __v });
    return (((p0)) as usize) as *mut u8;
}

// // 0x00000041bef0: generated
pub unsafe fn Fn0041BEF0() {
}

// // 0x00000041bf90: generated
pub unsafe fn Fn0041BF90() {
}

// // 0x00000041bfa0: generated
pub unsafe fn Fn0041BFA0() {
}

// // 0x00000041bfb0: generated
pub unsafe fn Fn0041BFB0() {
}

// // 0x00000041bfc0: generated
pub unsafe fn Fn0041BFC0() {
}

// // 0x00000041bfd0: generated
pub unsafe fn Fn0041BFD0() {
}

// // 0x00000041bfe0: generated
pub unsafe fn Fn0041BFE0() {
}

// // 0x00000041bff0: generated
pub unsafe fn Fn0041BFF0() {
}

// // 0x00000041c000: generated
pub unsafe fn Fn0041C000() {
}

// // 0x00000041c010: generated
pub unsafe fn Fn0041C010() {
}

// // 0x00000041c020: generated
pub unsafe fn Fn0041C020() {
}

// // 0x00000041f840: generated
pub unsafe fn Fn0041F840() {
}

// // 0x00000042a820: generated
pub unsafe fn Fn0042A820(mut p0: u32, mut p1: *mut u8) -> *mut u8 {
    let mut p1: usize = p1 as usize;
    return ((((((((leaf_rd_u32(((((((((p1) as usize)).wrapping_add(((0x6274) as usize)))))) as usize))).wrapping_sub(((((p1) as usize)) as u32)))).wrapping_sub(0x5464u32))) as usize)) as usize) as *mut u8;
}

// // 0x00000042b420: generated
pub unsafe fn Fn0042B420() {
}

// // 0x00000042bab0: generated
pub unsafe fn Fn0042BAB0() {
}

// // 0x00000042c5a0: generated
pub unsafe fn Fn0042C5A0() {
}

// // 0x00000042c5b0: generated
pub unsafe fn Fn0042C5B0() -> u32 {
    return ((0x5accu32) as u32);
}

// // 0x000000435300: generated
pub unsafe fn Fn00435300(mut p0: *mut u8) -> *mut u8 {
    let mut p0: usize = p0 as usize;
    ({ let __a1 = ((((((p0) as usize)))) as usize); let __v = (((((0x46f230u32) & (0xffffffffu32))) as u32)); leaf_wr_u32((__a1), (((((0x46f230u32) & (0xffffffffu32))) as u32)) as u32); __v });
    ({ let __a2 = ((((((((p0) as usize)).wrapping_add(((0x4) as usize)))))) as usize); let __v = (((((0xffffffffu32) & (0xffffffffu32))) as u32)); leaf_wr_u32((__a2), (((((0xffffffffu32) & (0xffffffffu32))) as u32)) as u32); __v });
    ({ let __a3 = ((((((((p0) as usize)).wrapping_add(((0x8) as usize)))))) as usize); let __v = (((((0x0u32) & (0xffffffffu32))) as u32)); leaf_wr_u32((__a3), (((((0x0u32) & (0xffffffffu32))) as u32)) as u32); __v });
    return (((p0)) as usize) as *mut u8;
}

// // 0x000000435690: generated
pub unsafe fn Fn00435690(mut p0: u32, mut p1: *mut u8) {
    let mut p1: usize = p1 as usize;
    ({ let __a1 = ((((((p1) as usize)))) as usize); let __v = (((((0x46f210u32) & (0xffffffffu32))) as u32)); leaf_wr_u32((__a1), (((((0x46f210u32) & (0xffffffffu32))) as u32)) as u32); __v });
}

// // 0x000000436380: generated
pub unsafe fn Fn00436380(mut p0: *mut u8, mut p1: u32) -> *mut u8 {
    let mut p0: usize = p0 as usize;
    ({ let __a1 = ((((((p0) as usize)))) as usize); let __v = (((((0x46f308u32) & (0xffffffffu32))) as u32)); leaf_wr_u32((__a1), (((((0x46f308u32) & (0xffffffffu32))) as u32)) as u32); __v });
    ({ let __a2 = ((((((((p0) as usize)).wrapping_add(((0x4) as usize)))))) as usize); let __v = (((((((p1) ^ (p1))) & (0xffffffffu32))) as u32)); leaf_wr_u32((__a2), (((((((p1) ^ (p1))) & (0xffffffffu32))) as u32)) as u32); __v });
    ({ let __a3 = ((((((((p0) as usize)).wrapping_add(((0x8) as usize)))))) as usize); let __v = (((((((p1) ^ (p1))) & (0xffffffffu32))) as u32)); leaf_wr_u32((__a3), (((((((p1) ^ (p1))) & (0xffffffffu32))) as u32)) as u32); __v });
    ({ let __a4 = ((((((((p0) as usize)).wrapping_add(((0xc) as usize)))))) as usize); let __v = (((((((p1) ^ (p1))) & (0xffffffffu32))) as u32)); leaf_wr_u32((__a4), (((((((p1) ^ (p1))) & (0xffffffffu32))) as u32)) as u32); __v });
    return (((p0)) as usize) as *mut u8;
}

// // 0x000000436640: generated
pub unsafe fn Fn00436640(mut p0: *mut u8, mut p1: u32) -> *mut u8 {
    let mut p0: usize = p0 as usize;
    ({ let __a1 = ((((((((p0) as usize)).wrapping_add(((0x4) as usize)))))) as usize); let __v = (((((((p1) ^ (p1))) & (0xffffffffu32))) as u32)); leaf_wr_u32((__a1), (((((((p1) ^ (p1))) & (0xffffffffu32))) as u32)) as u32); __v });
    ({ let __a2 = ((((((((p0) as usize)).wrapping_add(((0x8) as usize)))))) as usize); let __v = (((((((p1) ^ (p1))) & (0xffffffffu32))) as u32)); leaf_wr_u32((__a2), (((((((p1) ^ (p1))) & (0xffffffffu32))) as u32)) as u32); __v });
    ({ let __a3 = ((((((((p0) as usize)).wrapping_add(((0xc) as usize)))))) as usize); let __v = (((((((p1) ^ (p1))) & (0xffffffffu32))) as u32)); leaf_wr_u32((__a3), (((((((p1) ^ (p1))) & (0xffffffffu32))) as u32)) as u32); __v });
    ({ let __a4 = ((((((p0) as usize)))) as usize); let __v = (((((0x46f328u32) & (0xffffffffu32))) as u32)); leaf_wr_u32((__a4), (((((0x46f328u32) & (0xffffffffu32))) as u32)) as u32); __v });
    return (((p0)) as usize) as *mut u8;
}

// // 0x00000044c0e0: generated
pub unsafe fn Fn0044C0E0(mut p0: *mut u8, mut p1: u32) -> *mut u8 {
    let mut p0: usize = p0 as usize;
    ({ let __a1 = ((((((p0) as usize)))) as usize); let __v = (((((0x4703e4u32) & (0xffffffffu32))) as u32)); leaf_wr_u32((__a1), (((((0x4703e4u32) & (0xffffffffu32))) as u32)) as u32); __v });
    ({ let __a2 = ((((((((p0) as usize)).wrapping_add(((0x4) as usize)))))) as usize); let __v = (((((((p1) ^ (p1))) & (0xffffffffu32))) as u32)); leaf_wr_u32((__a2), (((((((p1) ^ (p1))) & (0xffffffffu32))) as u32)) as u32); __v });
    ({ let __a3 = ((((((((p0) as usize)).wrapping_add(((0x8) as usize)))))) as usize); let __v = (((((((p1) ^ (p1))) & (0xffffffffu32))) as u32)); leaf_wr_u32((__a3), (((((((p1) ^ (p1))) & (0xffffffffu32))) as u32)) as u32); __v });
    ({ let __a4 = ((((((((p0) as usize)).wrapping_add(((0xc) as usize)))))) as usize); let __v = (((((((p1) ^ (p1))) & (0xffffffffu32))) as u32)); leaf_wr_u32((__a4), (((((((p1) ^ (p1))) & (0xffffffffu32))) as u32)) as u32); __v });
    ({ let __a5 = ((((((((p0) as usize)).wrapping_add(((0x10) as usize)))))) as usize); let __v = (((((((p1) ^ (p1))) & (0xffffffffu32))) as u32)); leaf_wr_u32((__a5), (((((((p1) ^ (p1))) & (0xffffffffu32))) as u32)) as u32); __v });
    return (((p0)) as usize) as *mut u8;
}

// // 0x0000004501e0: generated
pub unsafe fn Fn004501E0(mut p0: *mut u8, mut p1: u32) -> *mut u8 {
    let mut p0: usize = p0 as usize;
    ({ let __a1 = ((((((((p0) as usize)).wrapping_add(((0x102c) as usize)))))) as usize); let __v = (((((p1) & (0xffffffffu32))) as u32)); leaf_wr_u32((__a1), (((((p1) & (0xffffffffu32))) as u32)) as u32); __v });
    return (((p0)) as usize) as *mut u8;
}

// // 0x00000045e3a0: generated
pub unsafe fn Fn0045E3A0(mut p0: u32) -> u32 {
    return ((((p0) ^ (p0))) as u32);
}

// // 0x4053e0: cloned shape of th10::leaf::Fn004053E0 (verify_leaves --from-exe)
pub unsafe fn Fn004053E0() {
}

// // 0x4053f0: cloned shape of th10::leaf::Fn004053E0 (verify_leaves --from-exe)
pub unsafe fn Fn004053F0() {
}

// // 0x405bc0: cloned shape of th10::leaf::Fn004053E0 (verify_leaves --from-exe)
pub unsafe fn Fn00405BC0() {
}

// // 0x408810: cloned shape of th10::leaf::Fn004053E0 (verify_leaves --from-exe)
pub unsafe fn Fn00408810() {
}

// // 0x40adc0: cloned shape of th10::leaf::Fn004053E0 (verify_leaves --from-exe)
pub unsafe fn Fn0040ADC0() {
}

// // 0x40b290: cloned shape of th10::leaf::Fn004053E0 (verify_leaves --from-exe)
pub unsafe fn Fn0040B290() {
}

// // 0x40b390: cloned shape of th10::leaf::Fn004053E0 (verify_leaves --from-exe)
pub unsafe fn Fn0040B390() {
}

// // 0x412fe0: cloned shape of th10::leaf::Fn004053E0 (verify_leaves --from-exe)
pub unsafe fn Fn00412FE0() {
}

// // 0x420dc0: cloned shape of th10::leaf::Fn004053E0 (verify_leaves --from-exe)
pub unsafe fn Fn00420DC0() {
}

// // 0x421d40: cloned shape of th10::leaf::Fn004053E0 (verify_leaves --from-exe)
pub unsafe fn Fn00421D40() {
}

// // 0x4245f0: cloned shape of th10::leaf::Fn004053E0 (verify_leaves --from-exe)
pub unsafe fn Fn004245F0() {
}

// // 0x427e00: cloned shape of th10::leaf::Fn004053E0 (verify_leaves --from-exe)
pub unsafe fn Fn00427E00() {
}

// // 0x42ac10: cloned shape of th10::leaf::Fn004053E0 (verify_leaves --from-exe)
pub unsafe fn Fn0042AC10() {
}

// // 0x434c00: cloned shape of th10::leaf::Fn004053E0 (verify_leaves --from-exe)
pub unsafe fn Fn00434C00() {
}

// // 0x4352d0: cloned shape of th10::leaf::Fn004053E0 (verify_leaves --from-exe)
pub unsafe fn Fn004352D0() {
}

// // 0x4352e0: cloned shape of th10::leaf::Fn004053E0 (verify_leaves --from-exe)
pub unsafe fn Fn004352E0() {
}

// // 0x4352f0: cloned shape of th10::leaf::Fn004053E0 (verify_leaves --from-exe)
pub unsafe fn Fn004352F0() {
}

// // 0x438870: cloned shape of th10::leaf::Fn004053E0 (verify_leaves --from-exe)
pub unsafe fn Fn00438870() {
}

// // 0x43b8c0: cloned shape of th10::leaf::Fn004053E0 (verify_leaves --from-exe)
pub unsafe fn Fn0043B8C0() {
}

// // 0x43cbe0: cloned shape of th10::leaf::Fn004053E0 (verify_leaves --from-exe)
pub unsafe fn Fn0043CBE0() {
}

// // 0x43e570: cloned shape of th10::leaf::Fn004053E0 (verify_leaves --from-exe)
pub unsafe fn Fn0043E570() {
}

// // 0x44c610: cloned shape of th10::leaf::Fn004053E0 (verify_leaves --from-exe)
pub unsafe fn Fn0044C610() {
}

// // 0x44c660: cloned shape of th10::leaf::Fn004053E0 (verify_leaves --from-exe)
pub unsafe fn Fn0044C660() {
}

// // 0x44df10: cloned shape of th10::leaf::Fn004053E0 (verify_leaves --from-exe)
pub unsafe fn Fn0044DF10() {
}

// // 0x44df30: cloned shape of th10::leaf::Fn0044DF30 (verify_leaves --from-exe)
pub unsafe fn Fn0044DF30(mut p0: u32, mut p1: u32) -> u32 {
    return ((((p0).wrapping_add(p1))) as u32);
}

// // 0x4364e0: cloned shape of th10::leaf::Fn004364E0 (verify_leaves --from-exe)
pub unsafe fn Fn004364E0(mut pThis: *mut u8) -> u32 {
    let mut pThis: usize = pThis as usize;
    return ((leaf_rd_u32((((((pThis).wrapping_add(((4) as usize))))) as usize))) as u32);
}

// // 0x004175b0: generated
pub unsafe fn Fn004175B0(mut p0: *mut u8) -> *mut u8 {
    let mut p0: usize = p0 as usize;
    return ((((((((((((((((leaf_rd_u32((((((((p0) as usize)).wrapping_add(((0x60) as usize))))) as usize))) as usize)) as u32)) >> (2))) as usize)) as u32)) & (((0x1) as u32)))) as usize)) as usize) as *mut u8;
}

// // 0x00417690: generated
pub unsafe fn Fn00417690(mut p0: *mut u8) -> *mut u8 {
    let mut p0: usize = p0 as usize;
    return ((((((((((((((((leaf_rd_u32((((((((p0) as usize)).wrapping_add(((0x60) as usize))))) as usize))) as usize)) as u32)) >> (5))) as usize)) as u32)) & (((0x1) as u32)))) as usize)) as usize) as *mut u8;
}

// // 0x00417710: generated
pub unsafe fn Fn00417710(mut p0: *mut u8) -> *mut u8 {
    let mut p0: usize = p0 as usize;
    return ((((((((((((((((leaf_rd_u32((((((((p0) as usize)).wrapping_add(((0x2a18) as usize))))) as usize))) as usize)) as u32)) >> (3))) as usize)) as u32)) & (((0x1) as u32)))) as usize)) as usize) as *mut u8;
}

// // 0x00418b30: generated
pub unsafe fn Fn00418B30(mut p0: *mut u8) -> *mut u8 {
    let mut p0: usize = p0 as usize;
    return ((((((((((((((((leaf_rd_u32((((((((p0) as usize)).wrapping_add(((0x60) as usize))))) as usize))) as usize)) as u32)) >> (1))) as usize)) as u32)) & (((0x1) as u32)))) as usize)) as usize) as *mut u8;
}

// // 0x00417600: generated
pub unsafe fn Fn00417600(mut p0: *mut u8) -> *mut u8 {
    let mut p0: usize = p0 as usize;
    return ((((((((((((((((leaf_rd_u32((((((((p0) as usize)).wrapping_add(((0x60) as usize))))) as usize))) as usize)) as u32)) >> (4))) as usize)) as u32)) & (((0x1) as u32)))) as usize)) as usize) as *mut u8;
}

// // 0x004137f0: generated
pub unsafe fn Fn004137F0(mut p0: *mut u8) -> *mut u8 {
    let mut p0: usize = p0 as usize;
    return (((((((((((!(((((((((((((leaf_rd_u32((((((((p0) as usize)).wrapping_add(((0x2480) as usize))))) as usize))) as usize)) as u32)) >> (4))) as usize)) as u32)) as u32)))) as usize)) as u32)) & (((0x1) as u32)))) as usize)) as usize) as *mut u8;
}

// // 0x004131a0: generated
pub unsafe fn Fn004131A0(mut p0: *mut u8) -> *mut u8 {
    let mut p0: usize = p0 as usize;
    return ((((((((((((((((leaf_rd_u32((((((((p0) as usize)).wrapping_add(((0x60) as usize))))) as usize))) as usize)) as u32)) >> (3))) as usize)) as u32)) & (((0x1) as u32)))) as usize)) as usize) as *mut u8;
}

// // 0x00413800: generated
pub unsafe fn Fn00413800(mut p0: *mut u8) -> *mut u8 {
    let mut p0: usize = p0 as usize;
    return (((((((((((!(((((((leaf_rd_u32((((((((p0) as usize)).wrapping_add(((0x2480) as usize))))) as usize))) as usize)) as u32)) as u32)))) as usize)) as u32)) & (((0x1) as u32)))) as usize)) as usize) as *mut u8;
}

// // 0x004247c0: generated
pub unsafe fn Fn004247C0(mut p0: *mut u8, mut p1: *mut u8) -> *mut u8 {
    let mut p0: usize = p0 as usize;
    let mut p1: usize = p1 as usize;
    ({ let __a1 = (((((((((((p1) as usize)) as u32)) as usize)).wrapping_add(((0x10) as usize))))) as usize); let __v = (((((leaf_rd_u32((((((((((((p1) as usize)) as u32)) as usize)).wrapping_add(((0x10) as usize))))) as usize))) & (0xfffffffeu32))) as u32)); leaf_wr_u32((__a1), (((((leaf_rd_u32((((((((((((p1) as usize)) as u32)) as usize)).wrapping_add(((0x10) as usize))))) as usize))) & (0xfffffffeu32))) as u32)) as u32); __v });
    return ((((((((p1) as usize)) as u32)) as usize)) as usize) as *mut u8;
}

// // 0x004247d0: generated
pub unsafe fn Fn004247D0(mut p0: *mut u8, mut p1: *mut u8) -> *mut u8 {
    let mut p0: usize = p0 as usize;
    let mut p1: usize = p1 as usize;
    ({ let __a1 = (((((((((((p1) as usize)) as u32)) as usize)).wrapping_add(((0x80) as usize))))) as usize); let __v = (((((leaf_rd_u32((((((((((((p1) as usize)) as u32)) as usize)).wrapping_add(((0x80) as usize))))) as usize))) & (0xfffffffeu32))) as u32)); leaf_wr_u32((__a1), (((((leaf_rd_u32((((((((((((p1) as usize)) as u32)) as usize)).wrapping_add(((0x80) as usize))))) as usize))) & (0xfffffffeu32))) as u32)) as u32); __v });
    return ((((((((p1) as usize)) as u32)) as usize)) as usize) as *mut u8;
}

// // 0x004247e0: generated
pub unsafe fn Fn004247E0(mut p0: *mut u8, mut p1: *mut u8) -> *mut u8 {
    let mut p0: usize = p0 as usize;
    let mut p1: usize = p1 as usize;
    ({ let __a1 = (((((((((((p1) as usize)) as u32)) as usize)).wrapping_add(((0x54) as usize))))) as usize); let __v = (((((leaf_rd_u32((((((((((((p1) as usize)) as u32)) as usize)).wrapping_add(((0x54) as usize))))) as usize))) & (0xfffffffeu32))) as u32)); leaf_wr_u32((__a1), (((((leaf_rd_u32((((((((((((p1) as usize)) as u32)) as usize)).wrapping_add(((0x54) as usize))))) as usize))) & (0xfffffffeu32))) as u32)) as u32); __v });
    return ((((((((p1) as usize)) as u32)) as usize)) as usize) as *mut u8;
}

// // 0x00434c10: generated
pub unsafe fn Fn00434C10(mut p0: *mut u8, mut p1: *mut u8) -> *mut u8 {
    let mut p0: usize = p0 as usize;
    let mut p1: usize = p1 as usize;
    ({ let __a1 = (((((((((p1) as usize)) as u32)) as usize))) as usize); let __v = (((((((((((((((p1) as usize)) as u32)) ^ (((((p1) as usize)) as u32)))) as usize)) as u32)) & (0xffffffffu32))) as u32)); leaf_wr_u32((__a1), (((((((((((((((p1) as usize)) as u32)) ^ (((((p1) as usize)) as u32)))) as usize)) as u32)) & (0xffffffffu32))) as u32)) as u32); __v });
    ({ let __a2 = (((((((((((p1) as usize)) as u32)) as usize)).wrapping_add(((0x4) as usize))))) as usize); let __v = (((((((((((((((p1) as usize)) as u32)) ^ (((((p1) as usize)) as u32)))) as usize)) as u32)) & (0xffffffffu32))) as u32)); leaf_wr_u32((__a2), (((((((((((((((p1) as usize)) as u32)) ^ (((((p1) as usize)) as u32)))) as usize)) as u32)) & (0xffffffffu32))) as u32)) as u32); __v });
    ({ let __a3 = (((((((((((p1) as usize)) as u32)) as usize)).wrapping_add(((0x8) as usize))))) as usize); let __v = (((((((((((((((p1) as usize)) as u32)) ^ (((((p1) as usize)) as u32)))) as usize)) as u32)) & (0xffffffffu32))) as u32)); leaf_wr_u32((__a3), (((((((((((((((p1) as usize)) as u32)) ^ (((((p1) as usize)) as u32)))) as usize)) as u32)) & (0xffffffffu32))) as u32)) as u32); __v });
    ({ let __a4 = (((((((((((p1) as usize)) as u32)) as usize)).wrapping_add(((0xc) as usize))))) as usize); let __v = (((((((((((((((p1) as usize)) as u32)) ^ (((((p1) as usize)) as u32)))) as usize)) as u32)) & (0xffffffffu32))) as u32)); leaf_wr_u32((__a4), (((((((((((((((p1) as usize)) as u32)) ^ (((((p1) as usize)) as u32)))) as usize)) as u32)) & (0xffffffffu32))) as u32)) as u32); __v });
    return ((((((((p1) as usize)) as u32)) as usize)) as usize) as *mut u8;
}

// // 0x004352c0: generated
pub unsafe fn Fn004352C0(mut p0: *mut u8, mut p1: *mut u8) -> *mut u8 {
    let mut p0: usize = p0 as usize;
    let mut p1: usize = p1 as usize;
    ({ let __a1 = (((((((((p1) as usize)) as u32)) as usize))) as usize); let __v = (((((((0x0) as u32)) & (0xffffffffu32))) as u32)); leaf_wr_u32((__a1), (((((((0x0) as u32)) & (0xffffffffu32))) as u32)) as u32); __v });
    return ((((((((p1) as usize)) as u32)) as usize)) as usize) as *mut u8;
}

// // 0x00442f30: generated
pub unsafe fn Fn00442F30(mut p0: *mut u8, mut p1: u32) -> *mut u8 {
    let mut p0: usize = p0 as usize;
    ({ let __a1 = (((((((p0) as usize)).wrapping_add(((0x3adac8) as usize))))) as usize); let __v = (((((((0x0) as u32)) & (0xffffffffu32))) as u32)); leaf_wr_u32((__a1), (((((((0x0) as u32)) & (0xffffffffu32))) as u32)) as u32); __v });
    ({ let __a2 = (((((((p0) as usize)).wrapping_add(((0x72dacc) as usize))))) as usize); let __v = (((((((((((((((((p0) as usize)).wrapping_add(((0x3adacc) as usize)))) as usize)) as u32)) as usize)) as u32)) & (0xffffffffu32))) as u32)); leaf_wr_u32((__a2), (((((((((((((((((p0) as usize)).wrapping_add(((0x3adacc) as usize)))) as usize)) as u32)) as usize)) as u32)) & (0xffffffffu32))) as u32)) as u32); __v });
    ({ let __a3 = (((((((p0) as usize)).wrapping_add(((0x72dad0) as usize))))) as usize); let __v = (((((((((((((((((p0) as usize)).wrapping_add(((0x3adacc) as usize)))) as usize)) as u32)) as usize)) as u32)) & (0xffffffffu32))) as u32)); leaf_wr_u32((__a3), (((((((((((((((((p0) as usize)).wrapping_add(((0x3adacc) as usize)))) as usize)) as u32)) as usize)) as u32)) & (0xffffffffu32))) as u32)) as u32); __v });
    return (((p0)) as usize) as *mut u8;
}

// // 0x0044c670: generated
pub unsafe fn Fn0044C670(mut p0: *mut u8, mut p1: *mut u8) -> *mut u8 {
    let mut p0: usize = p0 as usize;
    let mut p1: usize = p1 as usize;
    ({ let __a1 = (((((((((((p1) as usize)) as u32)) as usize)).wrapping_add(((0x58) as usize))))) as usize); let __v = (((((0x0) & (0xffff))) as u16)); leaf_wr_u16((__a1), (((((0x0) & (0xffff))) as u16)) as u16); __v });
    ({ let __a2 = (((((((((((p1) as usize)) as u32)) as usize)).wrapping_add(((0x5a) as usize))))) as usize); let __v = (((((0x1) & (0xffff))) as u16)); leaf_wr_u16((__a2), (((((0x1) & (0xffff))) as u16)) as u16); __v });
    ({ let __a3 = (((((((((((p1) as usize)) as u32)) as usize)).wrapping_add(((0x5c) as usize))))) as usize); let __v = (((((0x2) & (0xffff))) as u16)); leaf_wr_u16((__a3), (((((0x2) & (0xffff))) as u16)) as u16); __v });
    ({ let __a4 = (((((((((((p1) as usize)) as u32)) as usize)).wrapping_add(((0x5e) as usize))))) as usize); let __v = (((((0x3) & (0xffff))) as u16)); leaf_wr_u16((__a4), (((((0x3) & (0xffff))) as u16)) as u16); __v });
    ({ let __a5 = (((((((((((p1) as usize)) as u32)) as usize)).wrapping_add(((0x60) as usize))))) as usize); let __v = (((((((((((((((((p1) as usize)) as u32)) | (0xffffffffu32))) as usize)) as u32)) & (((0xffff) as u32)))) & (((0xffff) as u32)))) as u16)); leaf_wr_u16((__a5), (((((((((((((((((p1) as usize)) as u32)) | (0xffffffffu32))) as usize)) as u32)) & (((0xffff) as u32)))) & (((0xffff) as u32)))) as u16)) as u16); __v });
    ({ let __a6 = (((((((((((p1) as usize)) as u32)) as usize)).wrapping_add(((0x62) as usize))))) as usize); let __v = (((((((((((((((((p1) as usize)) as u32)) | (0xffffffffu32))) as usize)) as u32)) & (((0xffff) as u32)))) & (((0xffff) as u32)))) as u16)); leaf_wr_u16((__a6), (((((((((((((((((p1) as usize)) as u32)) | (0xffffffffu32))) as usize)) as u32)) & (((0xffff) as u32)))) & (((0xffff) as u32)))) as u16)) as u16); __v });
    ({ let __a7 = (((((((((((p1) as usize)) as u32)) as usize)).wrapping_add(((0x64) as usize))))) as usize); let __v = (((((((((((((((((p1) as usize)) as u32)) | (0xffffffffu32))) as usize)) as u32)) & (((0xffff) as u32)))) & (((0xffff) as u32)))) as u16)); leaf_wr_u16((__a7), (((((((((((((((((p1) as usize)) as u32)) | (0xffffffffu32))) as usize)) as u32)) & (((0xffff) as u32)))) & (((0xffff) as u32)))) as u16)) as u16); __v });
    ({ let __a8 = (((((((((((p1) as usize)) as u32)) as usize)).wrapping_add(((0x66) as usize))))) as usize); let __v = (((((((((((((((((p1) as usize)) as u32)) | (0xffffffffu32))) as usize)) as u32)) & (((0xffff) as u32)))) & (((0xffff) as u32)))) as u16)); leaf_wr_u16((__a8), (((((((((((((((((p1) as usize)) as u32)) | (0xffffffffu32))) as usize)) as u32)) & (((0xffff) as u32)))) & (((0xffff) as u32)))) as u16)) as u16); __v });
    ({ let __a9 = (((((((((((p1) as usize)) as u32)) as usize)).wrapping_add(((0x68) as usize))))) as usize); let __v = (((((0x4) & (0xffff))) as u16)); leaf_wr_u16((__a9), (((((0x4) & (0xffff))) as u16)) as u16); __v });
    return ((((((((p1) as usize)) as u32)) as usize)) as usize) as *mut u8;
}

// // 0x0042b4c0: generated
pub unsafe fn Fn0042B4C0(mut p0: *mut u8, mut p1: *mut u8) -> *mut u8 {
    let mut p0: usize = p0 as usize;
    let mut p1: usize = p1 as usize;
    ({ let __a1 = (((((((((((p1) as usize)) as u32)) as usize)).wrapping_add(((0x2c) as usize))))) as usize); let __v = (((((leaf_rd_u32((((((((((((p1) as usize)) as u32)) as usize)).wrapping_add(((0x2c) as usize))))) as usize))) & (0xfffffffeu32))) as u32)); leaf_wr_u32((__a1), (((((leaf_rd_u32((((((((((((p1) as usize)) as u32)) as usize)).wrapping_add(((0x2c) as usize))))) as usize))) & (0xfffffffeu32))) as u32)) as u32); __v });
    return ((((((((p1) as usize)) as u32)) as usize)) as usize) as *mut u8;
}

// // 0x00427cb0: generated
pub unsafe fn Fn00427CB0(mut p0: *mut u8) -> *mut u8 {
    let mut p0: usize = p0 as usize;
    ({ let __a1 = (((((((p0) as usize)).wrapping_add(((0x8) as usize))))) as usize); let __v = (((((((leaf_rd_u16((((((((p0) as usize)).wrapping_add(((0x8) as usize))))) as usize))) as u32)).wrapping_add(0xffffffecu32))) as u16)); leaf_wr_u16((__a1), (((((((leaf_rd_u16((((((((p0) as usize)).wrapping_add(((0x8) as usize))))) as usize))) as u32)).wrapping_add(0xffffffecu32))) as u16)) as u16); __v });
    return (((p0)) as usize) as *mut u8;
}

// // 0x00427e40: generated
pub unsafe fn Fn00427E40(mut p0: *mut u8, mut p1: *mut u8) -> *mut u8 {
    let mut p0: usize = p0 as usize;
    let mut p1: usize = p1 as usize;
    return ((((((((((((((((((((((p0) as usize)) as u32)).wrapping_mul(((0x98) as u32)))) as u32)) as usize)).wrapping_add(((((p1) as usize)).wrapping_mul(((1) as usize)))))).wrapping_add(((0x32dc) as usize)))) as usize)) as u32)) as usize)) as usize) as *mut u8;
}

// // 0x00428e70: generated
pub unsafe fn Fn00428E70(mut p0: *mut u8, mut p1: *mut u8) -> *mut u8 {
    let mut p0: usize = p0 as usize;
    let mut p1: usize = p1 as usize;
    return ((((((((((((((((((((((p0) as usize)) as u32)).wrapping_mul(((0x98) as u32)))) as u32)) as usize)).wrapping_add(((((p1) as usize)).wrapping_mul(((1) as usize)))))).wrapping_add(((0x32d4) as usize)))) as usize)) as u32)) as usize)) as usize) as *mut u8;
}

// // 0x004364d0: generated
pub unsafe fn Fn004364D0(mut p0: u32, mut p1: *mut u8) -> *mut u8 {
    let mut p1: usize = p1 as usize;
    return ((((((((((leaf_rd_u32((((((((p1) as usize)).wrapping_add(((0x8) as usize))))) as usize))) as usize)) as u32)).wrapping_sub(leaf_rd_u32((((((((p1) as usize)).wrapping_add(((0xc) as usize))))) as usize))))) as usize)) as usize) as *mut u8;
}

// // 0x0042c840: generated
pub unsafe fn Fn0042C840(mut p0: u32, mut p1: *mut u8) -> *mut u8 {
    let mut p1: usize = p1 as usize;
    return ((((((((leaf_rd_u8((((((((((p1) as usize)).wrapping_add(((((p0) as usize)).wrapping_mul(((1) as usize)))))).wrapping_add(((0x1d888) as usize))))) as usize))) as i32)) as u32)) as usize)) as usize) as *mut u8;
}

// // 0x00408860: generated
pub unsafe fn Fn00408860(mut p0: *mut u8) {
    let mut p0: usize = p0 as usize;
    let mut v: u32 = leaf_rd_u32((((((p0).wrapping_add(((0x80) as usize))))) as usize));
    if (((((v) as i32)) < (0x1869f))) {
        ({ let __a1 = (((((p0).wrapping_add(((0x80) as usize))))) as usize); let __v = (((v).wrapping_add(((1) as u32)))); leaf_wr_u32((__a1), (((v).wrapping_add(((1) as u32)))) as u32); __v });
    }
}

// // 0x00408880: generated
pub unsafe fn Fn00408880(mut p0: *mut u8) {
    let mut p0: usize = p0 as usize;
    let mut v: u32 = leaf_rd_u32((((((p0).wrapping_add(((0x84) as usize))))) as usize));
    if (((((v) as i32)) < (0x1869f))) {
        ({ let __a1 = (((((p0).wrapping_add(((0x84) as usize))))) as usize); let __v = (((v).wrapping_add(((1) as u32)))); leaf_wr_u32((__a1), (((v).wrapping_add(((1) as u32)))) as u32); __v });
    }
}

// // 0x0040ce50: generated
pub unsafe fn Fn0040CE50(mut p0: *mut u8, mut p1: u32) {
    let mut p0: usize = p0 as usize;
    let mut v: u32 = p1;
    if (((v) > (((0x63) as u32)))) {
        ({ let __v = (((0x63) as u32)); v = __v; __v });
    }
    ({ let __a1 = (((((p0).wrapping_add(((0x9ec0) as usize))))) as usize); let __v = (v); leaf_wr_u32((__a1), (v) as u32); __v });
}

// // 0x00412ed0: generated
pub unsafe fn Fn00412ED0(mut p0: *mut u8, mut p1: u32) {
    let mut p0: usize = p0 as usize;
    let mut old: u32 = leaf_rd_u32((((((p0).wrapping_add(((0x44) as usize))))) as usize));
    ({ let __a1 = (((((p0).wrapping_add(((0x44) as usize))))) as usize); let __v = (p1); leaf_wr_u32((__a1), (p1) as u32); __v });
    if (((old) != (p1))) {
        ({ let __a2 = (((((p0).wrapping_add(((0x4c) as usize))))) as usize); let __v = (((0) as u32)); leaf_wr_u32((__a2), (((0) as u32)) as u32); __v });
    }
}

// // 0x00436560: generated
pub unsafe fn Fn00436560(mut p0: *mut u8) -> u32 {
    let mut p0: usize = p0 as usize;
    let mut x: u32 = leaf_rd_u32((((p0)) as usize));
    if (((((x) as i32)) < (0))) {
        ({ let __v = (((((((x) as i32)).wrapping_neg())) as u32)); x = __v; __v });
    }
    return ((x) as u32);
}

// // 0x0040cf90: generated
pub unsafe fn Fn0040CF90(mut p0: *mut u8, mut p1: u32) -> *mut u8 {
    let mut p0: usize = p0 as usize;
    let mut cur: usize = leaf_rd_ptr((((((p0).wrapping_add(((0x18) as usize))))) as usize));
    while ((cur) != 0) {
        if (((leaf_rd_u32((((((cur).wrapping_add(((0x54) as usize))))) as usize))) == (p1))) {
            return ((cur) as usize) as *mut u8;
        }
        ({ let __v = (leaf_rd_ptr((((((cur).wrapping_add(((8) as usize))))) as usize))); cur = __v; __v });
    }
    return ((0) as usize) as *mut u8;
}

// // 0x004423c0: generated
pub unsafe fn Fn004423C0(mut p0: u32, mut p1: u32) -> u32 {
    let mut e: u32 = ((((((p0) & (((0xff) as u32)))).wrapping_mul(((p1) & (((0xff) as u32)))))) >> (7));
    return (((if (((e) < (((0x100) as u32)))) { e } else { ((0xff) as u32) })) as u32);
}

// // 0x004020b0: generated
pub unsafe fn Fn004020B0(mut p0: *mut u8, mut p1: u32, mut p2: u32) -> *mut u8 {
    let mut p0: usize = p0 as usize;
    ({ let __a1 = (((((((p0) as usize)).wrapping_add(((0x6c) as usize))))) as usize); let __v = (((((((((((((((leaf_rd_u32((((((((p0) as usize)).wrapping_add(((0x6c) as usize))))) as usize))) as usize)) as u32)) & (((((0xfffffffeu32) as usize)) as u32)))) as usize)) as u32)) & (0xffffffffu32))) as u32)); leaf_wr_u32((__a1), (((((((((((((((leaf_rd_u32((((((((p0) as usize)).wrapping_add(((0x6c) as usize))))) as usize))) as usize)) as u32)) & (((((0xfffffffeu32) as usize)) as u32)))) as usize)) as u32)) & (0xffffffffu32))) as u32)) as u32); __v });
    ({ let __a2 = (((((((p0) as usize)).wrapping_add(((0xb0) as usize))))) as usize); let __v = (((((leaf_rd_u32((((((((p0) as usize)).wrapping_add(((0xb0) as usize))))) as usize))) & (((((0xfffffffeu32) as usize)) as u32)))) as u32)); leaf_wr_u32((__a2), (((((leaf_rd_u32((((((((p0) as usize)).wrapping_add(((0xb0) as usize))))) as usize))) & (((((0xfffffffeu32) as usize)) as u32)))) as u32)) as u32); __v });
    ({ let __a3 = (((((((p0) as usize)).wrapping_add(((0xfc) as usize))))) as usize); let __v = (((((leaf_rd_u32((((((((p0) as usize)).wrapping_add(((0xfc) as usize))))) as usize))) & (((((0xfffffffeu32) as usize)) as u32)))) as u32)); leaf_wr_u32((__a3), (((((leaf_rd_u32((((((((p0) as usize)).wrapping_add(((0xfc) as usize))))) as usize))) & (((((0xfffffffeu32) as usize)) as u32)))) as u32)) as u32); __v });
    ({ let __a4 = (((((((p0) as usize)).wrapping_add(((0x128) as usize))))) as usize); let __v = (((((leaf_rd_u32((((((((p0) as usize)).wrapping_add(((0x128) as usize))))) as usize))) & (((((0xfffffffeu32) as usize)) as u32)))) as u32)); leaf_wr_u32((__a4), (((((leaf_rd_u32((((((((p0) as usize)).wrapping_add(((0x128) as usize))))) as usize))) & (((((0xfffffffeu32) as usize)) as u32)))) as u32)) as u32); __v });
    ({ let __a5 = (((((((p0) as usize)).wrapping_add(((0x174) as usize))))) as usize); let __v = (((((leaf_rd_u32((((((((p0) as usize)).wrapping_add(((0x174) as usize))))) as usize))) & (((((0xfffffffeu32) as usize)) as u32)))) as u32)); leaf_wr_u32((__a5), (((((leaf_rd_u32((((((((p0) as usize)).wrapping_add(((0x174) as usize))))) as usize))) & (((((0xfffffffeu32) as usize)) as u32)))) as u32)) as u32); __v });
    ({ let __a6 = (((((((p0) as usize)).wrapping_add(((0x1b0) as usize))))) as usize); let __v = (((((leaf_rd_u32((((((((p0) as usize)).wrapping_add(((0x1b0) as usize))))) as usize))) & (((((0xfffffffeu32) as usize)) as u32)))) as u32)); leaf_wr_u32((__a6), (((((leaf_rd_u32((((((((p0) as usize)).wrapping_add(((0x1b0) as usize))))) as usize))) & (((((0xfffffffeu32) as usize)) as u32)))) as u32)) as u32); __v });
    ({ let __a7 = (((((((p0) as usize)).wrapping_add(((0x1fc) as usize))))) as usize); let __v = (((((leaf_rd_u32((((((((p0) as usize)).wrapping_add(((0x1fc) as usize))))) as usize))) & (((((0xfffffffeu32) as usize)) as u32)))) as u32)); leaf_wr_u32((__a7), (((((leaf_rd_u32((((((((p0) as usize)).wrapping_add(((0x1fc) as usize))))) as usize))) & (((((0xfffffffeu32) as usize)) as u32)))) as u32)) as u32); __v });
    ({ let __a8 = (((((((p0) as usize)).wrapping_add(((0x228) as usize))))) as usize); let __v = (((((leaf_rd_u32((((((((p0) as usize)).wrapping_add(((0x228) as usize))))) as usize))) & (((((0xfffffffeu32) as usize)) as u32)))) as u32)); leaf_wr_u32((__a8), (((((leaf_rd_u32((((((((p0) as usize)).wrapping_add(((0x228) as usize))))) as usize))) & (((((0xfffffffeu32) as usize)) as u32)))) as u32)) as u32); __v });
    return (((p0)) as usize) as *mut u8;
}

// // 0x00405000: generated
pub unsafe fn Fn00405000(mut p0: *mut u8, mut p1: *mut u8, mut p2: u32) -> *mut u8 {
    let mut p0: usize = p0 as usize;
    let mut p1: usize = p1 as usize;
    ({ let __a1 = (((((((((((p1) as usize)) as u32)).wrapping_add(((0x24) as u32)))) as usize))) as usize); let __v = (((((((((leaf_rd_u32((((((p0) as usize))) as usize))) as usize)) as u32)) & (0xffffffffu32))) as u32)); leaf_wr_u32((__a1), (((((((((leaf_rd_u32((((((p0) as usize))) as usize))) as usize)) as u32)) & (0xffffffffu32))) as u32)) as u32); __v });
    ({ let __a2 = (((((((((((((p1) as usize)) as u32)).wrapping_add(((0x24) as u32)))) as usize)).wrapping_add(((0x4) as usize))))) as usize); let __v = (((((((((leaf_rd_u32((((((((p0) as usize)).wrapping_add(((0x4) as usize))))) as usize))) as usize)) as u32)) & (0xffffffffu32))) as u32)); leaf_wr_u32((__a2), (((((((((leaf_rd_u32((((((((p0) as usize)).wrapping_add(((0x4) as usize))))) as usize))) as usize)) as u32)) & (0xffffffffu32))) as u32)) as u32); __v });
    ({ let __a3 = (((((((((((((p1) as usize)) as u32)).wrapping_add(((0x24) as u32)))) as usize)).wrapping_add(((0x8) as usize))))) as usize); let __v = (((((((((leaf_rd_u32((((((((p0) as usize)).wrapping_add(((0x8) as usize))))) as usize))) as usize)) as u32)) & (0xffffffffu32))) as u32)); leaf_wr_u32((__a3), (((((((((leaf_rd_u32((((((((p0) as usize)).wrapping_add(((0x8) as usize))))) as usize))) as usize)) as u32)) & (0xffffffffu32))) as u32)) as u32); __v });
    return ((((leaf_rd_u32((((((((p0) as usize)).wrapping_add(((0x8) as usize))))) as usize))) as usize)) as usize) as *mut u8;
}

// // 0x00405020: generated
pub unsafe fn Fn00405020(mut p0: *mut u8, mut p1: *mut u8, mut p2: u32) -> *mut u8 {
    let mut p0: usize = p0 as usize;
    let mut p1: usize = p1 as usize;
    ({ let __a1 = (((((((((((p1) as usize)) as u32)).wrapping_add(((0x18) as u32)))) as usize))) as usize); let __v = (((((((((leaf_rd_u32((((((p0) as usize))) as usize))) as usize)) as u32)) & (0xffffffffu32))) as u32)); leaf_wr_u32((__a1), (((((((((leaf_rd_u32((((((p0) as usize))) as usize))) as usize)) as u32)) & (0xffffffffu32))) as u32)) as u32); __v });
    ({ let __a2 = (((((((((((((p1) as usize)) as u32)).wrapping_add(((0x18) as u32)))) as usize)).wrapping_add(((0x4) as usize))))) as usize); let __v = (((((((((leaf_rd_u32((((((((p0) as usize)).wrapping_add(((0x4) as usize))))) as usize))) as usize)) as u32)) & (0xffffffffu32))) as u32)); leaf_wr_u32((__a2), (((((((((leaf_rd_u32((((((((p0) as usize)).wrapping_add(((0x4) as usize))))) as usize))) as usize)) as u32)) & (0xffffffffu32))) as u32)) as u32); __v });
    ({ let __a3 = (((((((((((((p1) as usize)) as u32)).wrapping_add(((0x18) as u32)))) as usize)).wrapping_add(((0x8) as usize))))) as usize); let __v = (((((((((leaf_rd_u32((((((((p0) as usize)).wrapping_add(((0x8) as usize))))) as usize))) as usize)) as u32)) & (0xffffffffu32))) as u32)); leaf_wr_u32((__a3), (((((((((leaf_rd_u32((((((((p0) as usize)).wrapping_add(((0x8) as usize))))) as usize))) as usize)) as u32)) & (0xffffffffu32))) as u32)) as u32); __v });
    return ((((leaf_rd_u32((((((((p0) as usize)).wrapping_add(((0x8) as usize))))) as usize))) as usize)) as usize) as *mut u8;
}

// // 0x00405130: generated
pub unsafe fn Fn00405130(mut p0: *mut u8, mut p1: *mut u8, mut p2: u32) -> *mut u8 {
    let mut p0: usize = p0 as usize;
    let mut p1: usize = p1 as usize;
    ({ let __a1 = (((((p1) as usize))) as usize); let __v = (((((((((leaf_rd_u32((((((p0) as usize))) as usize))) as usize)) as u32)) & (0xffffffffu32))) as u32)); leaf_wr_u32((__a1), (((((((((leaf_rd_u32((((((p0) as usize))) as usize))) as usize)) as u32)) & (0xffffffffu32))) as u32)) as u32); __v });
    ({ let __a2 = (((((((p1) as usize)).wrapping_add(((0x4) as usize))))) as usize); let __v = (((((((((leaf_rd_u32((((((((p0) as usize)).wrapping_add(((0x4) as usize))))) as usize))) as usize)) as u32)) & (0xffffffffu32))) as u32)); leaf_wr_u32((__a2), (((((((((leaf_rd_u32((((((((p0) as usize)).wrapping_add(((0x4) as usize))))) as usize))) as usize)) as u32)) & (0xffffffffu32))) as u32)) as u32); __v });
    ({ let __a3 = (((((((p1) as usize)).wrapping_add(((0x8) as usize))))) as usize); let __v = (((((((((leaf_rd_u32((((((((p0) as usize)).wrapping_add(((0x8) as usize))))) as usize))) as usize)) as u32)) & (0xffffffffu32))) as u32)); leaf_wr_u32((__a3), (((((((((leaf_rd_u32((((((((p0) as usize)).wrapping_add(((0x8) as usize))))) as usize))) as usize)) as u32)) & (0xffffffffu32))) as u32)) as u32); __v });
    return ((((leaf_rd_u32((((((((p0) as usize)).wrapping_add(((0x8) as usize))))) as usize))) as usize)) as usize) as *mut u8;
}

// // 0x00409e10: generated
pub unsafe fn Fn00409E10(mut p0: *mut u8, mut p1: *mut u8, mut p2: u32) -> *mut u8 {
    let mut p0: usize = p0 as usize;
    let mut p1: usize = p1 as usize;
    return ((((((((((((((((((leaf_rd_u32((((((((p1) as usize)).wrapping_add(((0x28) as usize))))) as usize))) as usize)).wrapping_add(((((leaf_rd_u32((((((((p1) as usize)).wrapping_add(((0x28) as usize))))) as usize))) as usize)).wrapping_mul(((2) as usize)))))) as usize)) as u32)) as usize)) as u32)).wrapping_add(((((leaf_rd_u32((((((((p1) as usize)).wrapping_add(((0x2c) as usize))))) as usize))) as usize)) as u32)))) as usize)) as usize) as *mut u8;
}

// // 0x0040b370: generated
pub unsafe fn Fn0040B370(mut p0: *mut u8, mut p1: *mut u8, mut p2: u32) -> *mut u8 {
    let mut p0: usize = p0 as usize;
    let mut p1: usize = p1 as usize;
    ({ let __a1 = (((((((((((p1) as usize)) as u32)).wrapping_add(((0x340) as u32)))) as usize))) as usize); let __v = (((((((((leaf_rd_u32((((((p0) as usize))) as usize))) as usize)) as u32)) & (0xffffffffu32))) as u32)); leaf_wr_u32((__a1), (((((((((leaf_rd_u32((((((p0) as usize))) as usize))) as usize)) as u32)) & (0xffffffffu32))) as u32)) as u32); __v });
    ({ let __a2 = (((((((((((((p1) as usize)) as u32)).wrapping_add(((0x340) as u32)))) as usize)).wrapping_add(((0x4) as usize))))) as usize); let __v = (((((((((leaf_rd_u32((((((((p0) as usize)).wrapping_add(((0x4) as usize))))) as usize))) as usize)) as u32)) & (0xffffffffu32))) as u32)); leaf_wr_u32((__a2), (((((((((leaf_rd_u32((((((((p0) as usize)).wrapping_add(((0x4) as usize))))) as usize))) as usize)) as u32)) & (0xffffffffu32))) as u32)) as u32); __v });
    ({ let __a3 = (((((((((((((p1) as usize)) as u32)).wrapping_add(((0x340) as u32)))) as usize)).wrapping_add(((0x8) as usize))))) as usize); let __v = (((((((((leaf_rd_u32((((((((p0) as usize)).wrapping_add(((0x8) as usize))))) as usize))) as usize)) as u32)) & (0xffffffffu32))) as u32)); leaf_wr_u32((__a3), (((((((((leaf_rd_u32((((((((p0) as usize)).wrapping_add(((0x8) as usize))))) as usize))) as usize)) as u32)) & (0xffffffffu32))) as u32)) as u32); __v });
    return ((((leaf_rd_u32((((((((p0) as usize)).wrapping_add(((0x8) as usize))))) as usize))) as usize)) as usize) as *mut u8;
}

// // 0x0040c950: generated
pub unsafe fn Fn0040C950(mut p0: *mut u8, mut index: u32, mut value: u32) -> *mut u8 {
    let mut p0: usize = p0 as usize;
    ({ let __a1 = (((((((p0) as usize)).wrapping_add(((((index) as usize)).wrapping_mul(((4) as usize))))))) as usize); let __v = (((((((((value) as usize)) as u32)) & (0xffffffffu32))) as u32)); leaf_wr_u32((__a1), (((((((((value) as usize)) as u32)) & (0xffffffffu32))) as u32)) as u32); __v });
    return (((p0)) as usize) as *mut u8;
}

// // 0x0040cd90: generated
pub unsafe fn Fn0040CD90(mut p0: *mut u8, mut index: u32, mut value: u32) -> *mut u8 {
    let mut p0: usize = p0 as usize;
    ({ let __a1 = (((((((((p0) as usize)).wrapping_add(((((index) as usize)).wrapping_mul(((4) as usize)))))).wrapping_add(((0x10) as usize))))) as usize); let __v = (((((((((value) as usize)) as u32)) & (0xffffffffu32))) as u32)); leaf_wr_u32((__a1), (((((((((value) as usize)) as u32)) & (0xffffffffu32))) as u32)) as u32); __v });
    return (((p0)) as usize) as *mut u8;
}

// // 0x0040cee0: generated
pub unsafe fn Fn0040CEE0(mut p0: *mut u8, mut p1: *mut u8, mut p2: u32) -> *mut u8 {
    let mut p0: usize = p0 as usize;
    let mut p1: usize = p1 as usize;
    ({ let __a1 = (((((((((((p1) as usize)) as u32)).wrapping_add(((0x24) as u32)))) as usize))) as usize); let __v = (((((((((leaf_rd_u32((((((p0) as usize))) as usize))) as usize)) as u32)) & (0xffffffffu32))) as u32)); leaf_wr_u32((__a1), (((((((((leaf_rd_u32((((((p0) as usize))) as usize))) as usize)) as u32)) & (0xffffffffu32))) as u32)) as u32); __v });
    ({ let __a2 = (((((((((((((p1) as usize)) as u32)).wrapping_add(((0x24) as u32)))) as usize)).wrapping_add(((0x4) as usize))))) as usize); let __v = (((((((((leaf_rd_u32((((((((p0) as usize)).wrapping_add(((0x4) as usize))))) as usize))) as usize)) as u32)) & (0xffffffffu32))) as u32)); leaf_wr_u32((__a2), (((((((((leaf_rd_u32((((((((p0) as usize)).wrapping_add(((0x4) as usize))))) as usize))) as usize)) as u32)) & (0xffffffffu32))) as u32)) as u32); __v });
    ({ let __a3 = (((((((((((((p1) as usize)) as u32)).wrapping_add(((0x24) as u32)))) as usize)).wrapping_add(((0x8) as usize))))) as usize); let __v = (((((((((leaf_rd_u32((((((((p0) as usize)).wrapping_add(((0x8) as usize))))) as usize))) as usize)) as u32)) & (0xffffffffu32))) as u32)); leaf_wr_u32((__a3), (((((((((leaf_rd_u32((((((((p0) as usize)).wrapping_add(((0x8) as usize))))) as usize))) as usize)) as u32)) & (0xffffffffu32))) as u32)) as u32); __v });
    return ((((leaf_rd_u32((((((((p0) as usize)).wrapping_add(((0x8) as usize))))) as usize))) as usize)) as usize) as *mut u8;
}

// // 0x0040cf60: generated
pub unsafe fn Fn0040CF60(mut p0: *mut u8, mut p1: *mut u8, mut p2: u32) -> *mut u8 {
    let mut p0: usize = p0 as usize;
    let mut p1: usize = p1 as usize;
    ({ let __a1 = (((((((((((p1) as usize)) as u32)).wrapping_add(((0x430) as u32)))) as usize))) as usize); let __v = (((((((((leaf_rd_u32((((((p0) as usize))) as usize))) as usize)) as u32)) & (0xffffffffu32))) as u32)); leaf_wr_u32((__a1), (((((((((leaf_rd_u32((((((p0) as usize))) as usize))) as usize)) as u32)) & (0xffffffffu32))) as u32)) as u32); __v });
    ({ let __a2 = (((((((((((((p1) as usize)) as u32)).wrapping_add(((0x430) as u32)))) as usize)).wrapping_add(((0x4) as usize))))) as usize); let __v = (((((((((leaf_rd_u32((((((((p0) as usize)).wrapping_add(((0x4) as usize))))) as usize))) as usize)) as u32)) & (0xffffffffu32))) as u32)); leaf_wr_u32((__a2), (((((((((leaf_rd_u32((((((((p0) as usize)).wrapping_add(((0x4) as usize))))) as usize))) as usize)) as u32)) & (0xffffffffu32))) as u32)) as u32); __v });
    ({ let __a3 = (((((((((((((p1) as usize)) as u32)).wrapping_add(((0x430) as u32)))) as usize)).wrapping_add(((0x8) as usize))))) as usize); let __v = (((((((((leaf_rd_u32((((((((p0) as usize)).wrapping_add(((0x8) as usize))))) as usize))) as usize)) as u32)) & (0xffffffffu32))) as u32)); leaf_wr_u32((__a3), (((((((((leaf_rd_u32((((((((p0) as usize)).wrapping_add(((0x8) as usize))))) as usize))) as usize)) as u32)) & (0xffffffffu32))) as u32)) as u32); __v });
    return ((((leaf_rd_u32((((((((p0) as usize)).wrapping_add(((0x8) as usize))))) as usize))) as usize)) as usize) as *mut u8;
}

// // 0x00412d60: generated
pub unsafe fn Fn00412D60(mut p0: *mut u8, mut p1: *mut u8, mut p2: u32) -> *mut u8 {
    let mut p0: usize = p0 as usize;
    let mut p1: usize = p1 as usize;
    let mut first: u32 = leaf_rd_u32((((p0)) as usize));
    ({ let __a1 = (((p1)) as usize); let __v = (first); leaf_wr_u32((__a1), (first) as u32); __v });
    core::sync::atomic::compiler_fence(core::sync::atomic::Ordering::SeqCst);
    let mut second: u32 = leaf_rd_u32((((((p0).wrapping_add(((4) as usize))))) as usize));
    ({ let __a2 = (((((p1).wrapping_add(((4) as usize))))) as usize); let __v = (second); leaf_wr_u32((__a2), (second) as u32); __v });
    return (((((second) as usize))) as usize) as *mut u8;
}

// // 0x00412d70: generated
pub unsafe fn Fn00412D70(mut p0: *mut u8, mut p1: *mut u8, mut p2: u32) -> *mut u8 {
    let mut p0: usize = p0 as usize;
    let mut p1: usize = p1 as usize;
    let mut first: u32 = leaf_rd_u32((((p0)) as usize));
    ({ let __a1 = (((((p1).wrapping_add(((8) as usize))))) as usize); let __v = (first); leaf_wr_u32((__a1), (first) as u32); __v });
    core::sync::atomic::compiler_fence(core::sync::atomic::Ordering::SeqCst);
    let mut second: u32 = leaf_rd_u32((((((p0).wrapping_add(((4) as usize))))) as usize));
    ({ let __a2 = (((((p1).wrapping_add(((0xc) as usize))))) as usize); let __v = (second); leaf_wr_u32((__a2), (second) as u32); __v });
    return (((((second) as usize))) as usize) as *mut u8;
}

// // 0x00412d80: generated
pub unsafe fn Fn00412D80(mut p0: *mut u8, mut p1: *mut u8, mut p2: u32) -> *mut u8 {
    let mut p0: usize = p0 as usize;
    let mut p1: usize = p1 as usize;
    let mut first: u32 = leaf_rd_u32((((p0)) as usize));
    ({ let __a1 = (((((p1).wrapping_add(((0x10) as usize))))) as usize); let __v = (first); leaf_wr_u32((__a1), (first) as u32); __v });
    core::sync::atomic::compiler_fence(core::sync::atomic::Ordering::SeqCst);
    let mut second: u32 = leaf_rd_u32((((((p0).wrapping_add(((4) as usize))))) as usize));
    ({ let __a2 = (((((p1).wrapping_add(((0x14) as usize))))) as usize); let __v = (second); leaf_wr_u32((__a2), (second) as u32); __v });
    return (((((second) as usize))) as usize) as *mut u8;
}

// // 0x00412d90: generated
pub unsafe fn Fn00412D90(mut p0: *mut u8, mut p1: *mut u8, mut p2: u32) -> *mut u8 {
    let mut p0: usize = p0 as usize;
    let mut p1: usize = p1 as usize;
    let mut first: u32 = leaf_rd_u32((((p0)) as usize));
    ({ let __a1 = (((((p1).wrapping_add(((0x18) as usize))))) as usize); let __v = (first); leaf_wr_u32((__a1), (first) as u32); __v });
    core::sync::atomic::compiler_fence(core::sync::atomic::Ordering::SeqCst);
    let mut second: u32 = leaf_rd_u32((((((p0).wrapping_add(((4) as usize))))) as usize));
    ({ let __a2 = (((((p1).wrapping_add(((0x1c) as usize))))) as usize); let __v = (second); leaf_wr_u32((__a2), (second) as u32); __v });
    return (((((second) as usize))) as usize) as *mut u8;
}

// // 0x00413220: generated
pub unsafe fn Fn00413220(mut p0: *mut u8, mut p1: *mut u8, mut p2: u32) -> *mut u8 {
    let mut p0: usize = p0 as usize;
    let mut p1: usize = p1 as usize;
    ({ let __a1 = (((((p1) as usize))) as usize); let __v = (((((((((leaf_rd_u32((((((p0) as usize))) as usize))) as usize)) as u32)) & (0xffffffffu32))) as u32)); leaf_wr_u32((__a1), (((((((((leaf_rd_u32((((((p0) as usize))) as usize))) as usize)) as u32)) & (0xffffffffu32))) as u32)) as u32); __v });
    ({ let __a2 = (((((((p1) as usize)).wrapping_add(((0x4) as usize))))) as usize); let __v = (((((((((leaf_rd_u32((((((((p0) as usize)).wrapping_add(((0x4) as usize))))) as usize))) as usize)) as u32)) & (0xffffffffu32))) as u32)); leaf_wr_u32((__a2), (((((((((leaf_rd_u32((((((((p0) as usize)).wrapping_add(((0x4) as usize))))) as usize))) as usize)) as u32)) & (0xffffffffu32))) as u32)) as u32); __v });
    ({ let __a3 = (((((((p1) as usize)).wrapping_add(((0x8) as usize))))) as usize); let __v = (((((((((leaf_rd_u32((((((((p0) as usize)).wrapping_add(((0x8) as usize))))) as usize))) as usize)) as u32)) & (0xffffffffu32))) as u32)); leaf_wr_u32((__a3), (((((((((leaf_rd_u32((((((((p0) as usize)).wrapping_add(((0x8) as usize))))) as usize))) as usize)) as u32)) & (0xffffffffu32))) as u32)) as u32); __v });
    return ((((leaf_rd_u32((((((((p0) as usize)).wrapping_add(((0x8) as usize))))) as usize))) as usize)) as usize) as *mut u8;
}

// // 0x00418af0: generated
pub unsafe fn Fn00418AF0(mut p0: *mut u8, mut p1: *mut u8, mut p2: u32) -> *mut u8 {
    let mut p0: usize = p0 as usize;
    let mut p1: usize = p1 as usize;
    ({ let __a1 = (((((((p0) as usize)).wrapping_add(((0x60) as usize))))) as usize); let __v = (((((((((((((((leaf_rd_u32((((((((p0) as usize)).wrapping_add(((0x60) as usize))))) as usize))) as usize)) as u32)) ^ (((((((((((((((((((((((((p1) as usize)).wrapping_add(((((p1) as usize)).wrapping_mul(((1) as usize)))))) as usize)) as u32)) as usize)) as u32)) ^ (((((leaf_rd_u32((((((((p0) as usize)).wrapping_add(((0x60) as usize))))) as usize))) as usize)) as u32)))) as usize)) as u32)) & (((0x2) as u32)))) as usize)) as u32)))) as usize)) as u32)) & (0xffffffffu32))) as u32)); leaf_wr_u32((__a1), (((((((((((((((leaf_rd_u32((((((((p0) as usize)).wrapping_add(((0x60) as usize))))) as usize))) as usize)) as u32)) ^ (((((((((((((((((((((((((p1) as usize)).wrapping_add(((((p1) as usize)).wrapping_mul(((1) as usize)))))) as usize)) as u32)) as usize)) as u32)) ^ (((((leaf_rd_u32((((((((p0) as usize)).wrapping_add(((0x60) as usize))))) as usize))) as usize)) as u32)))) as usize)) as u32)) & (((0x2) as u32)))) as usize)) as u32)))) as usize)) as u32)) & (0xffffffffu32))) as u32)) as u32); __v });
    return (((p0)) as usize) as *mut u8;
}

// // 0x00418b10: generated
pub unsafe fn Fn00418B10(mut p0: *mut u8, mut p1: u32, mut p2: u32) -> *mut u8 {
    let mut p0: usize = p0 as usize;
    ({ let __a1 = (((((((p0) as usize)).wrapping_add(((0x60) as usize))))) as usize); let __v = (((((((((((((((leaf_rd_u32((((((((p0) as usize)).wrapping_add(((0x60) as usize))))) as usize))) as usize)) as u32)) ^ (((((((((((((((((leaf_rd_u32((((((((p0) as usize)).wrapping_add(((0x60) as usize))))) as usize))) as usize)) as u32)) ^ (((((p2) as usize)) as u32)))) as usize)) as u32)) & (((0x1) as u32)))) as usize)) as u32)))) as usize)) as u32)) & (0xffffffffu32))) as u32)); leaf_wr_u32((__a1), (((((((((((((((leaf_rd_u32((((((((p0) as usize)).wrapping_add(((0x60) as usize))))) as usize))) as usize)) as u32)) ^ (((((((((((((((((leaf_rd_u32((((((((p0) as usize)).wrapping_add(((0x60) as usize))))) as usize))) as usize)) as u32)) ^ (((((p2) as usize)) as u32)))) as usize)) as u32)) & (((0x1) as u32)))) as usize)) as u32)))) as usize)) as u32)) & (0xffffffffu32))) as u32)) as u32); __v });
    return (((p0)) as usize) as *mut u8;
}

// // 0x0041ac20: generated
pub unsafe fn Fn0041AC20(mut p0: *mut u8, mut p1: *mut u8, mut p2: u32) -> *mut u8 {
    let mut p0: usize = p0 as usize;
    let mut p1: usize = p1 as usize;
    let mut first: u32 = leaf_rd_u32((((p0)) as usize));
    ({ let __a1 = (((p1)) as usize); let __v = (first); leaf_wr_u32((__a1), (first) as u32); __v });
    core::sync::atomic::compiler_fence(core::sync::atomic::Ordering::SeqCst);
    let mut second: u32 = leaf_rd_u32((((((p0).wrapping_add(((4) as usize))))) as usize));
    ({ let __a2 = (((((p1).wrapping_add(((4) as usize))))) as usize); let __v = (second); leaf_wr_u32((__a2), (second) as u32); __v });
    return (((((second) as usize))) as usize) as *mut u8;
}

// // 0x0041ac30: generated
pub unsafe fn Fn0041AC30(mut p0: *mut u8, mut p1: *mut u8, mut p2: u32) -> *mut u8 {
    let mut p0: usize = p0 as usize;
    let mut p1: usize = p1 as usize;
    let mut first: u32 = leaf_rd_u32((((p0)) as usize));
    ({ let __a1 = (((((p1).wrapping_add(((8) as usize))))) as usize); let __v = (first); leaf_wr_u32((__a1), (first) as u32); __v });
    core::sync::atomic::compiler_fence(core::sync::atomic::Ordering::SeqCst);
    let mut second: u32 = leaf_rd_u32((((((p0).wrapping_add(((4) as usize))))) as usize));
    ({ let __a2 = (((((p1).wrapping_add(((0xc) as usize))))) as usize); let __v = (second); leaf_wr_u32((__a2), (second) as u32); __v });
    return (((((second) as usize))) as usize) as *mut u8;
}

// // 0x00427d70: generated
pub unsafe fn Fn00427D70(mut p0: *mut u8, mut p1: u32, mut p2: u32) -> *mut u8 {
    let mut p0: usize = p0 as usize;
    ({ let __a1 = (((((p0) as usize))) as usize); let __v = (((((((((p1) as usize)) as u32)) & (0xffffffffu32))) as u32)); leaf_wr_u32((__a1), (((((((((p1) as usize)) as u32)) & (0xffffffffu32))) as u32)) as u32); __v });
    ({ let __a2 = (((((((p0) as usize)).wrapping_add(((0x4) as usize))))) as usize); let __v = (((((((((p2) as usize)) as u32)) & (0xffffffffu32))) as u32)); leaf_wr_u32((__a2), (((((((((p2) as usize)) as u32)) & (0xffffffffu32))) as u32)) as u32); __v });
    return (((p0)) as usize) as *mut u8;
}

// // 0x0042a990: generated
pub unsafe fn Fn0042A990(mut p0: *mut u8, mut p1: u32, mut p2: u32) -> *mut u8 {
    let mut p0: usize = p0 as usize;
    ({ let __a1 = (((((((p0) as usize)).wrapping_add(((0x4) as usize))))) as usize); let __v = (((((((((leaf_rd_u32((((((p0) as usize))) as usize))) as usize)) as u32)) & (0xffffffffu32))) as u32)); leaf_wr_u32((__a1), (((((((((leaf_rd_u32((((((p0) as usize))) as usize))) as usize)) as u32)) & (0xffffffffu32))) as u32)) as u32); __v });
    ({ let __a2 = (((((((p0) as usize)).wrapping_add(((0xc) as usize))))) as usize); let __v = (((((((((leaf_rd_u32((((((((p0) as usize)).wrapping_add(((0x8) as usize))))) as usize))) as usize)) as u32)) & (0xffffffffu32))) as u32)); leaf_wr_u32((__a2), (((((((((leaf_rd_u32((((((((p0) as usize)).wrapping_add(((0x8) as usize))))) as usize))) as usize)) as u32)) & (0xffffffffu32))) as u32)) as u32); __v });
    ({ let __a3 = (((((((p0) as usize)).wrapping_add(((0x14) as usize))))) as usize); let __v = (((((((0x0) as u32)) & (0xffffffffu32))) as u32)); leaf_wr_u32((__a3), (((((((0x0) as u32)) & (0xffffffffu32))) as u32)) as u32); __v });
    return (((p0)) as usize) as *mut u8;
}

// // 0x0042aa10: generated
pub unsafe fn Fn0042AA10(mut p0: *mut u8, mut p1: u32, mut p2: *mut u8) -> *mut u8 {
    let mut p0: usize = p0 as usize;
    let mut p2: usize = p2 as usize;
    ({ let __a1 = (((((((((p0) as usize)) as u32)) as usize))) as usize); let __v = (((((((((((((((p1) as usize)) as u32)) ^ (((((p1) as usize)) as u32)))) as usize)) as u32)) & (0xffffffffu32))) as u32)); leaf_wr_u32((__a1), (((((((((((((((p1) as usize)) as u32)) ^ (((((p1) as usize)) as u32)))) as usize)) as u32)) & (0xffffffffu32))) as u32)) as u32); __v });
    ({ let __a2 = (((((((((((p0) as usize)) as u32)) as usize)).wrapping_add(((0x4) as usize))))) as usize); let __v = (((((((((((((((p1) as usize)) as u32)) ^ (((((p1) as usize)) as u32)))) as usize)) as u32)) & (0xffffffffu32))) as u32)); leaf_wr_u32((__a2), (((((((((((((((p1) as usize)) as u32)) ^ (((((p1) as usize)) as u32)))) as usize)) as u32)) & (0xffffffffu32))) as u32)) as u32); __v });
    ({ let __a3 = (((((((((((p0) as usize)) as u32)) as usize)).wrapping_add(((0x8) as usize))))) as usize); let __v = (((((((((((((((p1) as usize)) as u32)) ^ (((((p1) as usize)) as u32)))) as usize)) as u32)) & (0xffffffffu32))) as u32)); leaf_wr_u32((__a3), (((((((((((((((p1) as usize)) as u32)) ^ (((((p1) as usize)) as u32)))) as usize)) as u32)) & (0xffffffffu32))) as u32)) as u32); __v });
    ({ let __a4 = (((((((((((p0) as usize)) as u32)) as usize)).wrapping_add(((0xc) as usize))))) as usize); let __v = (((((((((((((((p1) as usize)) as u32)) ^ (((((p1) as usize)) as u32)))) as usize)) as u32)) & (0xffffffffu32))) as u32)); leaf_wr_u32((__a4), (((((((((((((((p1) as usize)) as u32)) ^ (((((p1) as usize)) as u32)))) as usize)) as u32)) & (0xffffffffu32))) as u32)) as u32); __v });
    ({ let __a5 = (((((((((((p0) as usize)) as u32)) as usize)).wrapping_add(((0x10) as usize))))) as usize); let __v = (((((((((((((((p1) as usize)) as u32)) ^ (((((p1) as usize)) as u32)))) as usize)) as u32)) & (0xffffffffu32))) as u32)); leaf_wr_u32((__a5), (((((((((((((((p1) as usize)) as u32)) ^ (((((p1) as usize)) as u32)))) as usize)) as u32)) & (0xffffffffu32))) as u32)) as u32); __v });
    ({ let __a6 = (((((((((((p0) as usize)) as u32)) as usize)).wrapping_add(((0x14) as usize))))) as usize); let __v = (((((((((((((((p1) as usize)) as u32)) ^ (((((p1) as usize)) as u32)))) as usize)) as u32)) & (0xffffffffu32))) as u32)); leaf_wr_u32((__a6), (((((((((((((((p1) as usize)) as u32)) ^ (((((p1) as usize)) as u32)))) as usize)) as u32)) & (0xffffffffu32))) as u32)) as u32); __v });
    ({ let __a7 = (((((((((((p0) as usize)) as u32)) as usize)).wrapping_add(((0x18) as usize))))) as usize); let __v = (((((((((((((((p1) as usize)) as u32)) ^ (((((p1) as usize)) as u32)))) as usize)) as u32)) & (0xffffffffu32))) as u32)); leaf_wr_u32((__a7), (((((((((((((((p1) as usize)) as u32)) ^ (((((p1) as usize)) as u32)))) as usize)) as u32)) & (0xffffffffu32))) as u32)) as u32); __v });
    ({ let __a8 = (((((((((((p0) as usize)) as u32)) as usize)).wrapping_add(((0x1c) as usize))))) as usize); let __v = (((((((((((((((p1) as usize)) as u32)) ^ (((((p1) as usize)) as u32)))) as usize)) as u32)) & (0xffffffffu32))) as u32)); leaf_wr_u32((__a8), (((((((((((((((p1) as usize)) as u32)) ^ (((((p1) as usize)) as u32)))) as usize)) as u32)) & (0xffffffffu32))) as u32)) as u32); __v });
    ({ let __a9 = (((((((((((p0) as usize)) as u32)) as usize)).wrapping_add(((0x20) as usize))))) as usize); let __v = (((((((((((((((p1) as usize)) as u32)) ^ (((((p1) as usize)) as u32)))) as usize)) as u32)) & (0xffffffffu32))) as u32)); leaf_wr_u32((__a9), (((((((((((((((p1) as usize)) as u32)) ^ (((((p1) as usize)) as u32)))) as usize)) as u32)) & (0xffffffffu32))) as u32)) as u32); __v });
    ({ let __a10 = (((((p0) as usize))) as usize); let __v = (((((((0x72303174) as u32)) & (0xffffffffu32))) as u32)); leaf_wr_u32((__a10), (((((((0x72303174) as u32)) & (0xffffffffu32))) as u32)) as u32); __v });
    ({ let __a11 = (((((((p0) as usize)).wrapping_add(((0x4) as usize))))) as usize); let __v = (((((0x5) & (0xffff))) as u16)); leaf_wr_u16((__a11), (((((0x5) & (0xffff))) as u16)) as u16); __v });
    ({ let __a12 = (((((((p0) as usize)).wrapping_add(((0x10) as usize))))) as usize); let __v = (((((((0x100) as u32)) & (0xffffffffu32))) as u32)); leaf_wr_u32((__a12), (((((((0x100) as u32)) & (0xffffffffu32))) as u32)) as u32); __v });
    return (((p0)) as usize) as *mut u8;
}

// // 0x0042ac20: generated
pub unsafe fn Fn0042AC20(mut p0: *mut u8, mut p1: *mut u8, mut p2: *mut u8) -> *mut u8 {
    let mut p0: usize = p0 as usize;
    let mut p1: usize = p1 as usize;
    let mut p2: usize = p2 as usize;
    ({ let __a1 = (((((((((((((p1) as usize)) as u32)) as usize)) as u32)) as usize))) as usize); let __v = (((((((((((((((p1) as usize)) as u32)) ^ (((((p1) as usize)) as u32)))) as usize)) as u32)) & (0xffffffffu32))) as u32)); leaf_wr_u32((__a1), (((((((((((((((p1) as usize)) as u32)) ^ (((((p1) as usize)) as u32)))) as usize)) as u32)) & (0xffffffffu32))) as u32)) as u32); __v });
    ({ let __a2 = (((((((((((((((p1) as usize)) as u32)) as usize)) as u32)) as usize)).wrapping_add(((0x4) as usize))))) as usize); let __v = (((((((((((((((p1) as usize)) as u32)) ^ (((((p1) as usize)) as u32)))) as usize)) as u32)) & (0xffffffffu32))) as u32)); leaf_wr_u32((__a2), (((((((((((((((p1) as usize)) as u32)) ^ (((((p1) as usize)) as u32)))) as usize)) as u32)) & (0xffffffffu32))) as u32)) as u32); __v });
    ({ let __a3 = (((((((((((((((p1) as usize)) as u32)) as usize)) as u32)) as usize)).wrapping_add(((0x8) as usize))))) as usize); let __v = (((((((((((((((p1) as usize)) as u32)) ^ (((((p1) as usize)) as u32)))) as usize)) as u32)) & (0xffffffffu32))) as u32)); leaf_wr_u32((__a3), (((((((((((((((p1) as usize)) as u32)) ^ (((((p1) as usize)) as u32)))) as usize)) as u32)) & (0xffffffffu32))) as u32)) as u32); __v });
    ({ let __a4 = (((((((((((((((p1) as usize)) as u32)) as usize)) as u32)) as usize)).wrapping_add(((0xc) as usize))))) as usize); let __v = (((((((((((((((p1) as usize)) as u32)) ^ (((((p1) as usize)) as u32)))) as usize)) as u32)) & (0xffffffffu32))) as u32)); leaf_wr_u32((__a4), (((((((((((((((p1) as usize)) as u32)) ^ (((((p1) as usize)) as u32)))) as usize)) as u32)) & (0xffffffffu32))) as u32)) as u32); __v });
    ({ let __a5 = (((((((((((((((p1) as usize)) as u32)) as usize)) as u32)) as usize)).wrapping_add(((0x10) as usize))))) as usize); let __v = (((((((((((((((p1) as usize)) as u32)) ^ (((((p1) as usize)) as u32)))) as usize)) as u32)) & (0xffffffffu32))) as u32)); leaf_wr_u32((__a5), (((((((((((((((p1) as usize)) as u32)) ^ (((((p1) as usize)) as u32)))) as usize)) as u32)) & (0xffffffffu32))) as u32)) as u32); __v });
    ({ let __a6 = (((((((((((((((p1) as usize)) as u32)) as usize)) as u32)) as usize)).wrapping_add(((0x14) as usize))))) as usize); let __v = (((((((((((((((p1) as usize)) as u32)) ^ (((((p1) as usize)) as u32)))) as usize)) as u32)) & (0xffffffffu32))) as u32)); leaf_wr_u32((__a6), (((((((((((((((p1) as usize)) as u32)) ^ (((((p1) as usize)) as u32)))) as usize)) as u32)) & (0xffffffffu32))) as u32)) as u32); __v });
    ({ let __a7 = (((((((((((((((p1) as usize)) as u32)) as usize)) as u32)) as usize)).wrapping_add(((0x18) as usize))))) as usize); let __v = (((((((((((((((p1) as usize)) as u32)) ^ (((((p1) as usize)) as u32)))) as usize)) as u32)) & (0xffffffffu32))) as u32)); leaf_wr_u32((__a7), (((((((((((((((p1) as usize)) as u32)) ^ (((((p1) as usize)) as u32)))) as usize)) as u32)) & (0xffffffffu32))) as u32)) as u32); __v });
    ({ let __a8 = (((((((((((((((p1) as usize)) as u32)) as usize)) as u32)) as usize)).wrapping_add(((0x1c) as usize))))) as usize); let __v = (((((((((((((((p1) as usize)) as u32)) ^ (((((p1) as usize)) as u32)))) as usize)) as u32)) & (0xffffffffu32))) as u32)); leaf_wr_u32((__a8), (((((((((((((((p1) as usize)) as u32)) ^ (((((p1) as usize)) as u32)))) as usize)) as u32)) & (0xffffffffu32))) as u32)) as u32); __v });
    ({ let __a9 = (((((((((((((((p1) as usize)) as u32)) as usize)) as u32)) as usize)).wrapping_add(((0x20) as usize))))) as usize); let __v = (((((((((((((((p1) as usize)) as u32)) ^ (((((p1) as usize)) as u32)))) as usize)) as u32)) & (0xffffffffu32))) as u32)); leaf_wr_u32((__a9), (((((((((((((((p1) as usize)) as u32)) ^ (((((p1) as usize)) as u32)))) as usize)) as u32)) & (0xffffffffu32))) as u32)) as u32); __v });
    ({ let __a10 = (((((((((((p1) as usize)) as u32)) as usize)).wrapping_add(((0x4) as usize))))) as usize); let __v = (((((((((leaf_rd_u32((((((((((p1) as usize)) as u32)) as usize))) as usize))) as usize)) as u32)) & (0xffffffffu32))) as u32)); leaf_wr_u32((__a10), (((((((((leaf_rd_u32((((((((((p1) as usize)) as u32)) as usize))) as usize))) as usize)) as u32)) & (0xffffffffu32))) as u32)) as u32); __v });
    ({ let __a11 = (((((((((((p1) as usize)) as u32)) as usize)).wrapping_add(((0xc) as usize))))) as usize); let __v = (((((((((leaf_rd_u32((((((((((((p1) as usize)) as u32)) as usize)).wrapping_add(((0x8) as usize))))) as usize))) as usize)) as u32)) & (0xffffffffu32))) as u32)); leaf_wr_u32((__a11), (((((((((leaf_rd_u32((((((((((((p1) as usize)) as u32)) as usize)).wrapping_add(((0x8) as usize))))) as usize))) as usize)) as u32)) & (0xffffffffu32))) as u32)) as u32); __v });
    ({ let __a12 = (((((((((((p1) as usize)) as u32)) as usize)).wrapping_add(((0x18) as usize))))) as usize); let __v = (((((((((((((p1) as usize)) as u32)) as usize)) as u32)) & (0xffffffffu32))) as u32)); leaf_wr_u32((__a12), (((((((((((((p1) as usize)) as u32)) as usize)) as u32)) & (0xffffffffu32))) as u32)) as u32); __v });
    ({ let __a13 = (((((((((((p1) as usize)) as u32)) as usize)).wrapping_add(((0x1c) as usize))))) as usize); let __v = (((((((((((((((leaf_rd_u32((((((((((p1) as usize)) as u32)) as usize))) as usize))) as usize)) as u32)) ^ (((((leaf_rd_u32((((((((((p1) as usize)) as u32)) as usize))) as usize))) as usize)) as u32)))) as usize)) as u32)) & (0xffffffffu32))) as u32)); leaf_wr_u32((__a13), (((((((((((((((leaf_rd_u32((((((((((p1) as usize)) as u32)) as usize))) as usize))) as usize)) as u32)) ^ (((((leaf_rd_u32((((((((((p1) as usize)) as u32)) as usize))) as usize))) as usize)) as u32)))) as usize)) as u32)) & (0xffffffffu32))) as u32)) as u32); __v });
    ({ let __a14 = (((((((((((p1) as usize)) as u32)) as usize)).wrapping_add(((0x20) as usize))))) as usize); let __v = (((((((((((((((leaf_rd_u32((((((((((p1) as usize)) as u32)) as usize))) as usize))) as usize)) as u32)) ^ (((((leaf_rd_u32((((((((((p1) as usize)) as u32)) as usize))) as usize))) as usize)) as u32)))) as usize)) as u32)) & (0xffffffffu32))) as u32)); leaf_wr_u32((__a14), (((((((((((((((leaf_rd_u32((((((((((p1) as usize)) as u32)) as usize))) as usize))) as usize)) as u32)) ^ (((((leaf_rd_u32((((((((((p1) as usize)) as u32)) as usize))) as usize))) as usize)) as u32)))) as usize)) as u32)) & (0xffffffffu32))) as u32)) as u32); __v });
    return ((((((((p1) as usize)) as u32)) as usize)) as usize) as *mut u8;
}

// // 0x0043af00: generated
pub unsafe fn Fn0043AF00(mut p0: *mut u8, mut p1: u32, mut p2: u32) -> *mut u8 {
    let mut p0: usize = p0 as usize;
    ({ let __a1 = (((((((p0) as usize)).wrapping_add(((0x2c8) as usize))))) as usize); let __v = (((((((((((((((p1) as usize)) as u32)) ^ (((((p1) as usize)) as u32)))) as usize)) as u32)) & (0xffffffffu32))) as u32)); leaf_wr_u32((__a1), (((((((((((((((p1) as usize)) as u32)) ^ (((((p1) as usize)) as u32)))) as usize)) as u32)) & (0xffffffffu32))) as u32)) as u32); __v });
    ({ let __a2 = (((((((p0) as usize)).wrapping_add(((0x2e4) as usize))))) as usize); let __v = (((((((((p2) as usize)) as u32)) & (0xffffffffu32))) as u32)); leaf_wr_u32((__a2), (((((((((p2) as usize)) as u32)) & (0xffffffffu32))) as u32)) as u32); __v });
    ({ let __a3 = (((((((p0) as usize)).wrapping_add(((0x2e8) as usize))))) as usize); let __v = (((((((((((((((p1) as usize)) as u32)) ^ (((((p1) as usize)) as u32)))) as usize)) as u32)) & (0xffffffffu32))) as u32)); leaf_wr_u32((__a3), (((((((((((((((p1) as usize)) as u32)) ^ (((((p1) as usize)) as u32)))) as usize)) as u32)) & (0xffffffffu32))) as u32)) as u32); __v });
    ({ let __a4 = (((((((p0) as usize)).wrapping_add(((0x2dc) as usize))))) as usize); let __v = (((((((((((((((p1) as usize)) as u32)) ^ (((((p1) as usize)) as u32)))) as usize)) as u32)) & (0xffffffffu32))) as u32)); leaf_wr_u32((__a4), (((((((((((((((p1) as usize)) as u32)) ^ (((((p1) as usize)) as u32)))) as usize)) as u32)) & (0xffffffffu32))) as u32)) as u32); __v });
    ({ let __a5 = (((((((p0) as usize)).wrapping_add(((0x2e0) as usize))))) as usize); let __v = (((((((0x1) as u32)) & (0xffffffffu32))) as u32)); leaf_wr_u32((__a5), (((((((0x1) as u32)) & (0xffffffffu32))) as u32)) as u32); __v });
    return ((((((((((p0) as usize)) as u32)) ^ (((((p0) as usize)) as u32)))) as usize)) as usize) as *mut u8;
}

// // 0x00441ff0: generated
pub unsafe fn Fn00441FF0(mut p0: *mut u8, mut p1: u32, mut p2: *mut u8) -> *mut u8 {
    let mut p0: usize = p0 as usize;
    let mut p2: usize = p2 as usize;
    ({ let __a1 = (((((p2) as usize))) as usize); let __v = (((((((((leaf_rd_u32((((((p0) as usize))) as usize))) as usize)) as u32)) & (0xffffffffu32))) as u32)); leaf_wr_u32((__a1), (((((((((leaf_rd_u32((((((p0) as usize))) as usize))) as usize)) as u32)) & (0xffffffffu32))) as u32)) as u32); __v });
    return (((p0)) as usize) as *mut u8;
}

// // 0x00442000: generated
pub unsafe fn Fn00442000(mut p0: *mut u8, mut p1: u32, mut p2: *mut u8) -> *mut u8 {
    let mut p0: usize = p0 as usize;
    let mut p2: usize = p2 as usize;
    ({ let __a1 = (((((((p2) as usize)).wrapping_add(((0x4) as usize))))) as usize); let __v = (((((((((leaf_rd_u32((((((p0) as usize))) as usize))) as usize)) as u32)) & (0xffffffffu32))) as u32)); leaf_wr_u32((__a1), (((((((((leaf_rd_u32((((((p0) as usize))) as usize))) as usize)) as u32)) & (0xffffffffu32))) as u32)) as u32); __v });
    return (((p0)) as usize) as *mut u8;
}

// // 0x00442130: generated
pub unsafe fn Fn00442130(mut p0: *mut u8, mut p1: *mut u8, mut p2: u32) -> *mut u8 {
    let mut p0: usize = p0 as usize;
    let mut p1: usize = p1 as usize;
    ({ let __a1 = (((((((((((p1) as usize)) as u32)).wrapping_add(((0x18) as u32)))) as usize))) as usize); let __v = (((((((((leaf_rd_u32((((((p0) as usize))) as usize))) as usize)) as u32)) & (0xffffffffu32))) as u32)); leaf_wr_u32((__a1), (((((((((leaf_rd_u32((((((p0) as usize))) as usize))) as usize)) as u32)) & (0xffffffffu32))) as u32)) as u32); __v });
    ({ let __a2 = (((((((((((((p1) as usize)) as u32)).wrapping_add(((0x18) as u32)))) as usize)).wrapping_add(((0x4) as usize))))) as usize); let __v = (((((((((leaf_rd_u32((((((((p0) as usize)).wrapping_add(((0x4) as usize))))) as usize))) as usize)) as u32)) & (0xffffffffu32))) as u32)); leaf_wr_u32((__a2), (((((((((leaf_rd_u32((((((((p0) as usize)).wrapping_add(((0x4) as usize))))) as usize))) as usize)) as u32)) & (0xffffffffu32))) as u32)) as u32); __v });
    ({ let __a3 = (((((((((((((p1) as usize)) as u32)).wrapping_add(((0x18) as u32)))) as usize)).wrapping_add(((0x8) as usize))))) as usize); let __v = (((((((((leaf_rd_u32((((((((p0) as usize)).wrapping_add(((0x8) as usize))))) as usize))) as usize)) as u32)) & (0xffffffffu32))) as u32)); leaf_wr_u32((__a3), (((((((((leaf_rd_u32((((((((p0) as usize)).wrapping_add(((0x8) as usize))))) as usize))) as usize)) as u32)) & (0xffffffffu32))) as u32)) as u32); __v });
    return ((((leaf_rd_u32((((((((p0) as usize)).wrapping_add(((0x8) as usize))))) as usize))) as usize)) as usize) as *mut u8;
}

// // 0x00442150: generated
pub unsafe fn Fn00442150(mut p0: *mut u8, mut p1: *mut u8, mut p2: u32) -> *mut u8 {
    let mut p0: usize = p0 as usize;
    let mut p1: usize = p1 as usize;
    ({ let __a1 = (((((((((((p1) as usize)) as u32)).wrapping_add(((0x24) as u32)))) as usize))) as usize); let __v = (((((((((leaf_rd_u32((((((p0) as usize))) as usize))) as usize)) as u32)) & (0xffffffffu32))) as u32)); leaf_wr_u32((__a1), (((((((((leaf_rd_u32((((((p0) as usize))) as usize))) as usize)) as u32)) & (0xffffffffu32))) as u32)) as u32); __v });
    ({ let __a2 = (((((((((((((p1) as usize)) as u32)).wrapping_add(((0x24) as u32)))) as usize)).wrapping_add(((0x4) as usize))))) as usize); let __v = (((((((((leaf_rd_u32((((((((p0) as usize)).wrapping_add(((0x4) as usize))))) as usize))) as usize)) as u32)) & (0xffffffffu32))) as u32)); leaf_wr_u32((__a2), (((((((((leaf_rd_u32((((((((p0) as usize)).wrapping_add(((0x4) as usize))))) as usize))) as usize)) as u32)) & (0xffffffffu32))) as u32)) as u32); __v });
    ({ let __a3 = (((((((((((((p1) as usize)) as u32)).wrapping_add(((0x24) as u32)))) as usize)).wrapping_add(((0x8) as usize))))) as usize); let __v = (((((((((leaf_rd_u32((((((((p0) as usize)).wrapping_add(((0x8) as usize))))) as usize))) as usize)) as u32)) & (0xffffffffu32))) as u32)); leaf_wr_u32((__a3), (((((((((leaf_rd_u32((((((((p0) as usize)).wrapping_add(((0x8) as usize))))) as usize))) as usize)) as u32)) & (0xffffffffu32))) as u32)) as u32); __v });
    return ((((leaf_rd_u32((((((((p0) as usize)).wrapping_add(((0x8) as usize))))) as usize))) as usize)) as usize) as *mut u8;
}

// // 0x00442180: generated
pub unsafe fn Fn00442180(mut p0: *mut u8, mut p1: *mut u8, mut p2: u32) -> *mut u8 {
    let mut p0: usize = p0 as usize;
    let mut p1: usize = p1 as usize;
    ({ let __a1 = (((((((p0) as usize)).wrapping_add(((0x8) as usize))))) as usize); let __v = (((((((((leaf_rd_u8((((((((p1) as usize)).wrapping_add(((0x2) as usize))))) as usize))) as usize)) as u32)) & (0xffffffffu32))) as u32)); leaf_wr_u32((__a1), (((((((((leaf_rd_u8((((((((p1) as usize)).wrapping_add(((0x2) as usize))))) as usize))) as usize)) as u32)) & (0xffffffffu32))) as u32)) as u32); __v });
    ({ let __a2 = (((((((p0) as usize)).wrapping_add(((0x4) as usize))))) as usize); let __v = (((((((((leaf_rd_u8((((((((p1) as usize)).wrapping_add(((0x1) as usize))))) as usize))) as usize)) as u32)) & (0xffffffffu32))) as u32)); leaf_wr_u32((__a2), (((((((((leaf_rd_u8((((((((p1) as usize)).wrapping_add(((0x1) as usize))))) as usize))) as usize)) as u32)) & (0xffffffffu32))) as u32)) as u32); __v });
    ({ let __a3 = (((((p0) as usize))) as usize); let __v = (((((((((leaf_rd_u8((((((p1) as usize))) as usize))) as usize)) as u32)) & (0xffffffffu32))) as u32)); leaf_wr_u32((__a3), (((((((((leaf_rd_u8((((((p1) as usize))) as usize))) as usize)) as u32)) & (0xffffffffu32))) as u32)) as u32); __v });
    return (((p0)) as usize) as *mut u8;
}

// // 0x004421a0: generated
pub unsafe fn Fn004421A0(mut p0: *mut u8, mut p1: *mut u8, mut p2: u32) -> *mut u8 {
    let mut p0: usize = p0 as usize;
    let mut p1: usize = p1 as usize;
    ({ let __a1 = (((((p1) as usize))) as usize); let __v = (((((((((leaf_rd_u32((((((p0) as usize))) as usize))) as usize)) as u32)) & (0xffffffffu32))) as u32)); leaf_wr_u32((__a1), (((((((((leaf_rd_u32((((((p0) as usize))) as usize))) as usize)) as u32)) & (0xffffffffu32))) as u32)) as u32); __v });
    ({ let __a2 = (((((((p1) as usize)).wrapping_add(((0x4) as usize))))) as usize); let __v = (((((((((leaf_rd_u32((((((((p0) as usize)).wrapping_add(((0x4) as usize))))) as usize))) as usize)) as u32)) & (0xffffffffu32))) as u32)); leaf_wr_u32((__a2), (((((((((leaf_rd_u32((((((((p0) as usize)).wrapping_add(((0x4) as usize))))) as usize))) as usize)) as u32)) & (0xffffffffu32))) as u32)) as u32); __v });
    ({ let __a3 = (((((((p1) as usize)).wrapping_add(((0x8) as usize))))) as usize); let __v = (((((((((leaf_rd_u32((((((((p0) as usize)).wrapping_add(((0x8) as usize))))) as usize))) as usize)) as u32)) & (0xffffffffu32))) as u32)); leaf_wr_u32((__a3), (((((((((leaf_rd_u32((((((((p0) as usize)).wrapping_add(((0x8) as usize))))) as usize))) as usize)) as u32)) & (0xffffffffu32))) as u32)) as u32); __v });
    return ((((leaf_rd_u32((((((((p0) as usize)).wrapping_add(((0x8) as usize))))) as usize))) as usize)) as usize) as *mut u8;
}

// // 0x00442390: generated
pub unsafe fn Fn00442390(mut p0: *mut u8, mut p1: u32, mut p2: *mut u8) -> *mut u8 {
    let mut p0: usize = p0 as usize;
    let mut p2: usize = p2 as usize;
    ({ let __a1 = (((((((p2) as usize)).wrapping_add(((0x8) as usize))))) as usize); let __v = (((((((((leaf_rd_u32((((((p0) as usize))) as usize))) as usize)) as u32)) & (0xffffffffu32))) as u32)); leaf_wr_u32((__a1), (((((((((leaf_rd_u32((((((p0) as usize))) as usize))) as usize)) as u32)) & (0xffffffffu32))) as u32)) as u32); __v });
    return (((p0)) as usize) as *mut u8;
}

// // 0x004423a0: generated
pub unsafe fn Fn004423A0(mut p0: *mut u8, mut p1: u32, mut p2: *mut u8) -> *mut u8 {
    let mut p0: usize = p0 as usize;
    let mut p2: usize = p2 as usize;
    ({ let __a1 = (((((((p2) as usize)).wrapping_add(((0xc) as usize))))) as usize); let __v = (((((((((leaf_rd_u32((((((p0) as usize))) as usize))) as usize)) as u32)) & (0xffffffffu32))) as u32)); leaf_wr_u32((__a1), (((((((((leaf_rd_u32((((((p0) as usize))) as usize))) as usize)) as u32)) & (0xffffffffu32))) as u32)) as u32); __v });
    return (((p0)) as usize) as *mut u8;
}

// // 0x00449a50: generated
pub unsafe fn Fn00449A50(mut p0: *mut u8, mut p1: u32, mut p2: u32) -> *mut u8 {
    let mut p0: usize = p0 as usize;
    ({ let __a1 = (((((((p0) as usize)).wrapping_add(((0x8) as usize))))) as usize); let __v = (((((((((((((((p1) as usize)) as u32)) ^ (((((p1) as usize)) as u32)))) as usize)) as u32)) & (0xffffffffu32))) as u32)); leaf_wr_u32((__a1), (((((((((((((((p1) as usize)) as u32)) ^ (((((p1) as usize)) as u32)))) as usize)) as u32)) & (0xffffffffu32))) as u32)) as u32); __v });
    ({ let __a2 = (((((((p0) as usize)).wrapping_add(((0xc) as usize))))) as usize); let __v = (((((((((((((((p1) as usize)) as u32)) ^ (((((p1) as usize)) as u32)))) as usize)) as u32)) & (0xffffffffu32))) as u32)); leaf_wr_u32((__a2), (((((((((((((((p1) as usize)) as u32)) ^ (((((p1) as usize)) as u32)))) as usize)) as u32)) & (0xffffffffu32))) as u32)) as u32); __v });
    ({ let __a3 = (((((((p0) as usize)).wrapping_add(((0x10) as usize))))) as usize); let __v = (((((((((((((((p1) as usize)) as u32)) ^ (((((p1) as usize)) as u32)))) as usize)) as u32)) & (0xffffffffu32))) as u32)); leaf_wr_u32((__a3), (((((((((((((((p1) as usize)) as u32)) ^ (((((p1) as usize)) as u32)))) as usize)) as u32)) & (0xffffffffu32))) as u32)) as u32); __v });
    ({ let __a4 = (((((p0) as usize))) as usize); let __v = (((((((((((((((p1) as usize)) as u32)) ^ (((((p1) as usize)) as u32)))) as usize)) as u32)) & (0xffffffffu32))) as u32)); leaf_wr_u32((__a4), (((((((((((((((p1) as usize)) as u32)) ^ (((((p1) as usize)) as u32)))) as usize)) as u32)) & (0xffffffffu32))) as u32)) as u32); __v });
    ({ let __a5 = (((((((p0) as usize)).wrapping_add(((0x4) as usize))))) as usize); let __v = (((((((((((((((leaf_rd_u32((((((((p0) as usize)).wrapping_add(((0x4) as usize))))) as usize))) as usize)) as u32)) & (0xfffffffeu32))) as usize)) as u32)) & (0xffffffffu32))) as u32)); leaf_wr_u32((__a5), (((((((((((((((leaf_rd_u32((((((((p0) as usize)).wrapping_add(((0x4) as usize))))) as usize))) as usize)) as u32)) & (0xfffffffeu32))) as usize)) as u32)) & (0xffffffffu32))) as u32)) as u32); __v });
    ({ let __a6 = (((((((p0) as usize)).wrapping_add(((0x14) as usize))))) as usize); let __v = (((((((((p0) as usize)) as u32)) & (0xffffffffu32))) as u32)); leaf_wr_u32((__a6), (((((((((p0) as usize)) as u32)) & (0xffffffffu32))) as u32)) as u32); __v });
    ({ let __a7 = (((((((p0) as usize)).wrapping_add(((0x18) as usize))))) as usize); let __v = (((((((((((((((p1) as usize)) as u32)) ^ (((((p1) as usize)) as u32)))) as usize)) as u32)) & (0xffffffffu32))) as u32)); leaf_wr_u32((__a7), (((((((((((((((p1) as usize)) as u32)) ^ (((((p1) as usize)) as u32)))) as usize)) as u32)) & (0xffffffffu32))) as u32)) as u32); __v });
    ({ let __a8 = (((((((p0) as usize)).wrapping_add(((0x1c) as usize))))) as usize); let __v = (((((((((((((((p1) as usize)) as u32)) ^ (((((p1) as usize)) as u32)))) as usize)) as u32)) & (0xffffffffu32))) as u32)); leaf_wr_u32((__a8), (((((((((((((((p1) as usize)) as u32)) ^ (((((p1) as usize)) as u32)))) as usize)) as u32)) & (0xffffffffu32))) as u32)) as u32); __v });
    return (((p0)) as usize) as *mut u8;
}

// // 0x00449aa0: generated
pub unsafe fn Fn00449AA0(mut p0: *mut u8, mut p1: *mut u8, mut p2: u32) -> *mut u8 {
    let mut p0: usize = p0 as usize;
    let mut p1: usize = p1 as usize;
    ({ let __a1 = (((((((p0) as usize)).wrapping_add(((0x8) as usize))))) as usize); let __v = (((((((((((((((p2) as usize)) as u32)) ^ (((((p2) as usize)) as u32)))) as usize)) as u32)) & (0xffffffffu32))) as u32)); leaf_wr_u32((__a1), (((((((((((((((p2) as usize)) as u32)) ^ (((((p2) as usize)) as u32)))) as usize)) as u32)) & (0xffffffffu32))) as u32)) as u32); __v });
    ({ let __a2 = (((((((p0) as usize)).wrapping_add(((0xc) as usize))))) as usize); let __v = (((((((((((((((p2) as usize)) as u32)) ^ (((((p2) as usize)) as u32)))) as usize)) as u32)) & (0xffffffffu32))) as u32)); leaf_wr_u32((__a2), (((((((((((((((p2) as usize)) as u32)) ^ (((((p2) as usize)) as u32)))) as usize)) as u32)) & (0xffffffffu32))) as u32)) as u32); __v });
    ({ let __a3 = (((((((p0) as usize)).wrapping_add(((0x10) as usize))))) as usize); let __v = (((((((((((((((p2) as usize)) as u32)) ^ (((((p2) as usize)) as u32)))) as usize)) as u32)) & (0xffffffffu32))) as u32)); leaf_wr_u32((__a3), (((((((((((((((p2) as usize)) as u32)) ^ (((((p2) as usize)) as u32)))) as usize)) as u32)) & (0xffffffffu32))) as u32)) as u32); __v });
    ({ let __a4 = (((((p0) as usize))) as usize); let __v = (((((((((((((((p2) as usize)) as u32)) ^ (((((p2) as usize)) as u32)))) as usize)) as u32)) & (0xffffffffu32))) as u32)); leaf_wr_u32((__a4), (((((((((((((((p2) as usize)) as u32)) ^ (((((p2) as usize)) as u32)))) as usize)) as u32)) & (0xffffffffu32))) as u32)) as u32); __v });
    ({ let __a5 = (((((((p0) as usize)).wrapping_add(((0x4) as usize))))) as usize); let __v = (((((((((((((((leaf_rd_u32((((((((p0) as usize)).wrapping_add(((0x4) as usize))))) as usize))) as usize)) as u32)) & (0xfffffffeu32))) as usize)) as u32)) & (0xffffffffu32))) as u32)); leaf_wr_u32((__a5), (((((((((((((((leaf_rd_u32((((((((p0) as usize)).wrapping_add(((0x4) as usize))))) as usize))) as usize)) as u32)) & (0xfffffffeu32))) as usize)) as u32)) & (0xffffffffu32))) as u32)) as u32); __v });
    ({ let __a6 = (((((((p0) as usize)).wrapping_add(((0x14) as usize))))) as usize); let __v = (((((((((p0) as usize)) as u32)) & (0xffffffffu32))) as u32)); leaf_wr_u32((__a6), (((((((((p0) as usize)) as u32)) & (0xffffffffu32))) as u32)) as u32); __v });
    ({ let __a7 = (((((((p0) as usize)).wrapping_add(((0x18) as usize))))) as usize); let __v = (((((((((((((((p2) as usize)) as u32)) ^ (((((p2) as usize)) as u32)))) as usize)) as u32)) & (0xffffffffu32))) as u32)); leaf_wr_u32((__a7), (((((((((((((((p2) as usize)) as u32)) ^ (((((p2) as usize)) as u32)))) as usize)) as u32)) & (0xffffffffu32))) as u32)) as u32); __v });
    ({ let __a8 = (((((((p0) as usize)).wrapping_add(((0x1c) as usize))))) as usize); let __v = (((((((((((((((p2) as usize)) as u32)) ^ (((((p2) as usize)) as u32)))) as usize)) as u32)) & (0xffffffffu32))) as u32)); leaf_wr_u32((__a8), (((((((((((((((p2) as usize)) as u32)) ^ (((((p2) as usize)) as u32)))) as usize)) as u32)) & (0xffffffffu32))) as u32)) as u32); __v });
    ({ let __a9 = (((((((((((((((p0) as usize)).wrapping_add(((0x24) as usize)))) as usize)) as u32)) as usize)).wrapping_add(((0x4) as usize))))) as usize); let __v = (((((leaf_rd_u32((((((((((((((((p0) as usize)).wrapping_add(((0x24) as usize)))) as usize)) as u32)) as usize)).wrapping_add(((0x4) as usize))))) as usize))) & (0xfffffffeu32))) as u32)); leaf_wr_u32((__a9), (((((leaf_rd_u32((((((((((((((((p0) as usize)).wrapping_add(((0x24) as usize)))) as usize)) as u32)) as usize)).wrapping_add(((0x4) as usize))))) as usize))) & (0xfffffffeu32))) as u32)) as u32); __v });
    ({ let __a10 = (((((((((((((((p0) as usize)).wrapping_add(((0x24) as usize)))) as usize)) as u32)) as usize)).wrapping_add(((0x8) as usize))))) as usize); let __v = (((((((((((((((p2) as usize)) as u32)) ^ (((((p2) as usize)) as u32)))) as usize)) as u32)) & (0xffffffffu32))) as u32)); leaf_wr_u32((__a10), (((((((((((((((p2) as usize)) as u32)) ^ (((((p2) as usize)) as u32)))) as usize)) as u32)) & (0xffffffffu32))) as u32)) as u32); __v });
    ({ let __a11 = (((((((((((((((p0) as usize)).wrapping_add(((0x24) as usize)))) as usize)) as u32)) as usize)).wrapping_add(((0xc) as usize))))) as usize); let __v = (((((((((((((((p2) as usize)) as u32)) ^ (((((p2) as usize)) as u32)))) as usize)) as u32)) & (0xffffffffu32))) as u32)); leaf_wr_u32((__a11), (((((((((((((((p2) as usize)) as u32)) ^ (((((p2) as usize)) as u32)))) as usize)) as u32)) & (0xffffffffu32))) as u32)) as u32); __v });
    ({ let __a12 = (((((((((((((((p0) as usize)).wrapping_add(((0x24) as usize)))) as usize)) as u32)) as usize)).wrapping_add(((0x10) as usize))))) as usize); let __v = (((((((((((((((p2) as usize)) as u32)) ^ (((((p2) as usize)) as u32)))) as usize)) as u32)) & (0xffffffffu32))) as u32)); leaf_wr_u32((__a12), (((((((((((((((p2) as usize)) as u32)) ^ (((((p2) as usize)) as u32)))) as usize)) as u32)) & (0xffffffffu32))) as u32)) as u32); __v });
    ({ let __a13 = (((((((((((((p0) as usize)).wrapping_add(((0x24) as usize)))) as usize)) as u32)) as usize))) as usize); let __v = (((((((((((((((p2) as usize)) as u32)) ^ (((((p2) as usize)) as u32)))) as usize)) as u32)) & (0xffffffffu32))) as u32)); leaf_wr_u32((__a13), (((((((((((((((p2) as usize)) as u32)) ^ (((((p2) as usize)) as u32)))) as usize)) as u32)) & (0xffffffffu32))) as u32)) as u32); __v });
    ({ let __a14 = (((((((((((((((p0) as usize)).wrapping_add(((0x24) as usize)))) as usize)) as u32)) as usize)).wrapping_add(((0x14) as usize))))) as usize); let __v = (((((((((((((((((p0) as usize)).wrapping_add(((0x24) as usize)))) as usize)) as u32)) as usize)) as u32)) & (0xffffffffu32))) as u32)); leaf_wr_u32((__a14), (((((((((((((((((p0) as usize)).wrapping_add(((0x24) as usize)))) as usize)) as u32)) as usize)) as u32)) & (0xffffffffu32))) as u32)) as u32); __v });
    ({ let __a15 = (((((((((((((((p0) as usize)).wrapping_add(((0x24) as usize)))) as usize)) as u32)) as usize)).wrapping_add(((0x18) as usize))))) as usize); let __v = (((((((((((((((p2) as usize)) as u32)) ^ (((((p2) as usize)) as u32)))) as usize)) as u32)) & (0xffffffffu32))) as u32)); leaf_wr_u32((__a15), (((((((((((((((p2) as usize)) as u32)) ^ (((((p2) as usize)) as u32)))) as usize)) as u32)) & (0xffffffffu32))) as u32)) as u32); __v });
    ({ let __a16 = (((((((((((((((p0) as usize)).wrapping_add(((0x24) as usize)))) as usize)) as u32)) as usize)).wrapping_add(((0x1c) as usize))))) as usize); let __v = (((((((((((((((p2) as usize)) as u32)) ^ (((((p2) as usize)) as u32)))) as usize)) as u32)) & (0xffffffffu32))) as u32)); leaf_wr_u32((__a16), (((((((((((((((p2) as usize)) as u32)) ^ (((((p2) as usize)) as u32)))) as usize)) as u32)) & (0xffffffffu32))) as u32)) as u32); __v });
    return (((p0)) as usize) as *mut u8;
}

// // 0x0044df20: generated
pub unsafe fn Fn0044DF20(mut p0: u32, mut p1: *mut u8, mut p2: u32) -> *mut u8 {
    let mut p1: usize = p1 as usize;
    return ((((((((((((((((leaf_rd_u32((((((((p1) as usize)).wrapping_add(((0x1004) as usize))))) as usize))) as usize)) as u32)).wrapping_add(((((p2) as usize)) as u32)))) as usize)) as u32)).wrapping_add(((((p1) as usize)) as u32)))) as usize)) as usize) as *mut u8;
}

// // 0x4051c0: this->field_390 != 0
pub unsafe fn Fn004051C0(mut pThis: *mut u8) -> u32 {
    let mut pThis: usize = pThis as usize;
    return ((((leaf_rd_u32((((((pThis).wrapping_add(((0x390) as usize))))) as usize))) != (((0) as u32)))) as u32);
}

// // 0x405570: signed field_3738 >= 0x3c
pub unsafe fn Fn00405570(mut pThis: *mut u8) -> u32 {
    let mut pThis: usize = pThis as usize;
    return ((((((leaf_rd_u32((((((pThis).wrapping_add(((0x3738) as usize))))) as usize))) as i32)) >= (0x3c))) as u32);
}

// // 0x40c920: *p - value, store and return
pub unsafe fn Fn0040C920(mut pThis: *mut u8, mut value: u32) -> u32 {
    let mut pThis: usize = pThis as usize;
    let mut t: u32 = ((leaf_rd_u32((((pThis)) as usize))).wrapping_sub(value));
    ({ let __a1 = (((pThis)) as usize); let __v = (t); leaf_wr_u32((__a1), (t) as u32); __v });
    return ((t) as u32);
}

// // 0x40c930: signed *p > 0
pub unsafe fn Fn0040C930(mut pThis: *mut u8) -> u32 {
    let mut pThis: usize = pThis as usize;
    return ((((((leaf_rd_u32((((pThis)) as usize))) as i32)) > (0))) as u32);
}

// // 0x40ce30: field_9eb8 != 0
pub unsafe fn Fn0040CE30(mut pThis: *mut u8) -> u32 {
    let mut pThis: usize = pThis as usize;
    return ((((leaf_rd_u32((((((pThis).wrapping_add(((0x9eb8) as usize))))) as usize))) != (((0) as u32)))) as u32);
}

// // 0x40ce80: field_28 != 0
pub unsafe fn Fn0040CE80(mut pThis: *mut u8) -> u32 {
    let mut pThis: usize = pThis as usize;
    return ((((leaf_rd_u32((((((pThis).wrapping_add(((0x28) as usize))))) as usize))) != (((0) as u32)))) as u32);
}

// // 0x412790: arr[(idx+0x24a)<<4] = value
pub unsafe fn Fn00412790(mut index: u32, mut value: u32, mut pThis: *mut u8) {
    let mut pThis: usize = pThis as usize;
    ({ let __a1 = (((((pThis).wrapping_add(((((((index).wrapping_add(((0x24a) as u32)))) << (4))) as usize))))) as usize); let __v = (value); leaf_wr_u32((__a1), (value) as u32); __v });
}

// // 0x428ec0: arr[idx*0x98 + 0x32d4] = *src; [+4] = src[4]
pub unsafe fn Fn00428EC0(mut index: u32, mut src: *mut u8, mut arr: *mut u8) {
    let mut src: usize = src as usize;
    let mut arr: usize = arr as usize;
    let mut dst: usize = ((((arr).wrapping_add(((((index).wrapping_mul(((0x98) as u32)))) as usize)))).wrapping_add(((0x32d4) as usize)));
    ({ let __a1 = (((dst)) as usize); let __v = (leaf_rd_u32((((src)) as usize))); leaf_wr_u32((__a1), (leaf_rd_u32((((src)) as usize))) as u32); __v });
    ({ let __a2 = (((((dst).wrapping_add(((4) as usize))))) as usize); let __v = (leaf_rd_u32((((((src).wrapping_add(((4) as usize))))) as usize))); leaf_wr_u32((__a2), (leaf_rd_u32((((((src).wrapping_add(((4) as usize))))) as usize))) as u32); __v });
}

// // 0x428ee0: same family, offset 0x32e4
pub unsafe fn Fn00428EE0(mut index: u32, mut src: *mut u8, mut arr: *mut u8) {
    let mut src: usize = src as usize;
    let mut arr: usize = arr as usize;
    let mut dst: usize = ((((arr).wrapping_add(((((index).wrapping_mul(((0x98) as u32)))) as usize)))).wrapping_add(((0x32e4) as usize)));
    ({ let __a1 = (((dst)) as usize); let __v = (leaf_rd_u32((((src)) as usize))); leaf_wr_u32((__a1), (leaf_rd_u32((((src)) as usize))) as u32); __v });
    ({ let __a2 = (((((dst).wrapping_add(((4) as usize))))) as usize); let __v = (leaf_rd_u32((((((src).wrapping_add(((4) as usize))))) as usize))); leaf_wr_u32((__a2), (leaf_rd_u32((((((src).wrapping_add(((4) as usize))))) as usize))) as u32); __v });
}

// // 0x428f00: same family, offset 0x32ec
pub unsafe fn Fn00428F00(mut index: u32, mut src: *mut u8, mut arr: *mut u8) {
    let mut src: usize = src as usize;
    let mut arr: usize = arr as usize;
    let mut dst: usize = ((((arr).wrapping_add(((((index).wrapping_mul(((0x98) as u32)))) as usize)))).wrapping_add(((0x32ec) as usize)));
    ({ let __a1 = (((dst)) as usize); let __v = (leaf_rd_u32((((src)) as usize))); leaf_wr_u32((__a1), (leaf_rd_u32((((src)) as usize))) as u32); __v });
    ({ let __a2 = (((((dst).wrapping_add(((4) as usize))))) as usize); let __v = (leaf_rd_u32((((((src).wrapping_add(((4) as usize))))) as usize))); leaf_wr_u32((__a2), (leaf_rd_u32((((((src).wrapping_add(((4) as usize))))) as usize))) as u32); __v });
}

// // 0x434ba0: toggle bit 4 in field_60, return the mask
pub unsafe fn Fn00434BA0(mut value: u32, mut pThis: *mut u8) -> u32 {
    let mut pThis: usize = pThis as usize;
    let mut f: u32 = leaf_rd_u32((((((pThis).wrapping_add(((0x60) as usize))))) as usize));
    let mut t: u32 = ((((((value) << (4))) ^ (f))) & (((0x10) as u32)));
    ({ let __a1 = (((((pThis).wrapping_add(((0x60) as usize))))) as usize); let __v = (((f) ^ (t))); leaf_wr_u32((__a1), (((f) ^ (t))) as u32); __v });
    return ((t) as u32);
}

// // 0x435270: pop-like: advance pointer at *p, return *new
pub unsafe fn Fn00435270(mut pThis: *mut u8) -> u32 {
    let mut pThis: usize = pThis as usize;
    let mut q: usize = leaf_rd_ptr((((pThis)) as usize));
    ({ let __v = (((q).wrapping_add(((1i32) as usize)))); q = __v; __v });
    ({ let __a1 = (((pThis)) as usize); let __v = (q); leaf_wr_ptr((__a1), (q) as usize); __v });
    return ((leaf_rd_u32(((q) as usize))) as u32);
}

// // 0x436860: field_11c != 0
pub unsafe fn Fn00436860(mut pThis: *mut u8) -> u32 {
    let mut pThis: usize = pThis as usize;
    return ((((leaf_rd_u32((((((pThis).wrapping_add(((0x11c) as usize))))) as usize))) != (((0) as u32)))) as u32);
}

// // 0x449a20: *p = *p + 1, return old value
pub unsafe fn Fn00449A20(mut pThis: *mut u8) -> u32 {
    let mut pThis: usize = pThis as usize;
    let mut old: u32 = leaf_rd_u32((((pThis)) as usize));
    ({ let __a1 = (((pThis)) as usize); let __v = (((old).wrapping_add(((1) as u32)))); leaf_wr_u32((__a1), (((old).wrapping_add(((1) as u32)))) as u32); __v });
    return ((old) as u32);
}

// // 0x44b9b0: mixed 16/32 ladder
pub unsafe fn Fn0044B9B0(mut pThis: *mut u8) -> u32 {
    let mut pThis: usize = pThis as usize;
    let mut w: u32 = ((leaf_rd_u16((((pThis)) as usize))) as u32);
    let mut v: u32 = ((((w) ^ (((0x9630) as u32)))) & (0xffffffffu32));
    let mut e: u32 = ((((v).wrapping_sub(((0x6553) as u32)))) & (0xffffffffu32));
    let mut dx: u32 = ((((e) & (((0xffff) as u32)))) >> (0xe));
    let mut out: u32 = ((((((e) << (2))).wrapping_add(dx))) & (0xffffffffu32));
    let mut d4: u32 = ((leaf_rd_u32((((((pThis).wrapping_add(((4) as usize))))) as usize))).wrapping_add(((1) as u32)));
    ({ let __a1 = (((pThis)) as usize); let __v = (((out) as u16)); leaf_wr_u16((__a1), (((out) as u16)) as u16); __v });
    ({ let __a2 = (((((pThis).wrapping_add(((4) as usize))))) as usize); let __v = (d4); leaf_wr_u32((__a2), (d4) as u32); __v });
    return ((out) as u32);
}

// // 0x004043d0: generated2
pub unsafe fn Fn004043D0(mut p0: *mut u8, mut p1: *mut u8, mut p2: *mut u8) -> u32 {
    let mut p0: usize = p0 as usize;
    let mut p1: usize = p1 as usize;
    let mut p2: usize = p2 as usize;
    let mut t1: u32 = 0;
    let mut t2: u32 = 0;
    let mut t3: u32 = 0;
    let mut t4: u32 = 0;
    let mut t5: u32 = 0;
    let mut t6: u32 = 0;
    let mut t7: u32 = 0;
    ({ let __a1 = ((((((((((((((p2) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0x1eec) as usize)))))) as usize); let __v = (((0x1u32) as u32)); leaf_wr_u32((__a1), (((0x1u32) as u32)) as u32); __v });
    ({ let __v = (leaf_rd_u32(((((((((((((p1) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))))) as usize))); t1 = __v; __v });
    ({ let __a2 = (((((((((((((((((((((((p2) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0x1ef0) as usize))))) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))))) as usize); let __v = (((t1) as u32)); leaf_wr_u32((__a2), (((t1) as u32)) as u32); __v });
    ({ let __v = (leaf_rd_u32(((((((((((((((p1) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0x4) as usize)))))) as usize))); t2 = __v; __v });
    ({ let __a3 = (((((((((((((((((((((((((p2) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0x1ef0) as usize))))) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0x4) as usize)))))) as usize); let __v = (((t2) as u32)); leaf_wr_u32((__a3), (((t2) as u32)) as u32); __v });
    ({ let __v = (leaf_rd_u32(((((((((((((((p1) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0x8) as usize)))))) as usize))); t3 = __v; __v });
    ({ let __a4 = (((((((((((((((((((((((((p2) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0x1ef0) as usize))))) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0x8) as usize)))))) as usize); let __v = (((t3) as u32)); leaf_wr_u32((__a4), (((t3) as u32)) as u32); __v });
    ({ let __v = (leaf_rd_u32(((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))))) as usize))); t4 = __v; __v });
    ({ let __v = (((((((p2) as usize)) as u32)).wrapping_add(0x1efcu32))); t5 = __v; __v });
    ({ let __a5 = ((((((((t5) as usize)).wrapping_mul(((1) as usize)))))) as usize); let __v = (((t4) as u32)); leaf_wr_u32((__a5), (((t4) as u32)) as u32); __v });
    ({ let __v = (leaf_rd_u32(((((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0x4) as usize)))))) as usize))); t6 = __v; __v });
    ({ let __a6 = ((((((((((t5) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0x4) as usize)))))) as usize); let __v = (((t6) as u32)); leaf_wr_u32((__a6), (((t6) as u32)) as u32); __v });
    ({ let __v = (leaf_rd_u32(((((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0x8) as usize)))))) as usize))); t7 = __v; __v });
    ({ let __a7 = ((((((((((t5) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0x8) as usize)))))) as usize); let __v = (((t7) as u32)); leaf_wr_u32((__a7), (((t7) as u32)) as u32); __v });
    return ((t7) as u32);
}

// // 0x00405cb0: generated2
pub unsafe fn Fn00405CB0(mut p0: u32) -> u32 {
    let mut t1: u32 = 0;
    ({ let __v = (leaf_rd_u32((((((((LEAF_GLOB((0x474170) as u32) as usize)).wrapping_add(((((p0) as usize)).wrapping_mul(((4) as usize)))))))) as usize))); t1 = __v; __v });
    return ((t1) as u32);
}

// // 0x00409e00: generated2
pub unsafe fn Fn00409E00(mut p0: *mut u8) -> u32 {
    let mut p0: usize = p0 as usize;
    let mut t1: u32 = 0;
    ({ let __v = (leaf_rd_u32(((((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0x10) as usize)))))) as usize))); t1 = __v; __v });
    return ((((((((0) ^ (0))) & ((!(0xff))))) | ((((if (((t1) == (0x1u32))) { 1 } else { 0 })) & (0xff))))) as u32);
}

// // 0x00409f40: generated2
pub unsafe fn Fn00409F40(mut p0: *mut u8, mut p1: u32) -> u32 {
    let mut p0: usize = p0 as usize;
    let mut t1: u32 = 0;
    let mut t2: u32 = 0;
    ({ let __v = (leaf_rd_u32(((((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0x8c) as usize)))))) as usize))); t1 = __v; __v });
    ({ let __v = (leaf_rd_u32(((((((((((t1) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((((p1) as usize)).wrapping_mul(((8) as usize)))))))) as usize))); t2 = __v; __v });
    return ((t2) as u32);
}

// // 0x0040ada0: generated2
pub unsafe fn Fn0040ADA0(mut p0: *mut u8, mut p1: *mut u8) -> *mut u8 {
    let mut p0: usize = p0 as usize;
    let mut p1: usize = p1 as usize;
    ({ let __a1 = ((((LEAF_GLOB((0x477848) as u32) as usize))) as usize); let __v = ((((((((((((((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((2) as usize))))))) as usize)) as u32)) << (4))) & (0xffffffffu32))).wrapping_add(0x474788u32))) as u32)); leaf_wr_u32((__a1), ((((((((((((((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((2) as usize))))))) as usize)) as u32)) << (4))) & (0xffffffffu32))).wrapping_add(0x474788u32))) as u32)) as u32); __v });
    ({ let __a2 = ((((((((((((((p1) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0x3c) as usize)))))) as usize); let __v = (((((((p0) as usize)) as u32)) as u32)); leaf_wr_u32((__a2), (((((((p0) as usize)) as u32)) as u32)) as u32); __v });
    ({ let __a3 = ((((((((((((((p1) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0x40) as usize)))))) as usize); let __v = (((((((p0) as usize)) as u32)) as u32)); leaf_wr_u32((__a3), (((((((p0) as usize)) as u32)) as u32)) as u32); __v });
    return (((p0)) as usize) as *mut u8;
}

// // 0x0040ae50: generated2
pub unsafe fn Fn0040AE50(mut p0: *mut u8) -> *mut u8 {
    let mut p0: usize = p0 as usize;
    ({ let __a1 = ((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))))) as usize); let __v = (((((0) ^ (0))) as u32)); leaf_wr_u32((__a1), (((((0) ^ (0))) as u32)) as u32); __v });
    ({ let __a2 = ((((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0x4) as usize)))))) as usize); let __v = (((((0) ^ (0))) as u32)); leaf_wr_u32((__a2), (((((0) ^ (0))) as u32)) as u32); __v });
    ({ let __a3 = ((((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0x8) as usize)))))) as usize); let __v = (((((0) ^ (0))) as u32)); leaf_wr_u32((__a3), (((((0) ^ (0))) as u32)) as u32); __v });
    ({ let __a4 = ((((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0xc) as usize)))))) as usize); let __v = (((((0) ^ (0))) as u32)); leaf_wr_u32((__a4), (((((0) ^ (0))) as u32)) as u32); __v });
    ({ let __a5 = ((((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0x10) as usize)))))) as usize); let __v = (((((0) ^ (0))) as u32)); leaf_wr_u32((__a5), (((((0) ^ (0))) as u32)) as u32); __v });
    ({ let __a6 = ((((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0x14) as usize)))))) as usize); let __v = (((((0) ^ (0))) as u32)); leaf_wr_u32((__a6), (((((0) ^ (0))) as u32)) as u32); __v });
    ({ let __a7 = ((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))))) as usize); let __v = (((leaf_rd_u32(((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))))) as usize))) | (0x2u32))); leaf_wr_u32((__a7), (((leaf_rd_u32(((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))))) as usize))) | (0x2u32))) as u32); __v });
    ({ let __a8 = ((((LEAF_GLOB((0x4776fc) as u32) as usize))) as usize); let __v = (((((((p0) as usize)) as u32)) as u32)); leaf_wr_u32((__a8), (((((((p0) as usize)) as u32)) as u32)) as u32); __v });
    return (((p0)) as usize) as *mut u8;
}

// // 0x0040b530: generated2
pub unsafe fn Fn0040B530(mut p0: *mut u8) -> *mut u8 {
    let mut p0: usize = p0 as usize;
    ({ let __a1 = ((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))))) as usize); let __v = (((((0) ^ (0))) as u32)); leaf_wr_u32((__a1), (((((0) ^ (0))) as u32)) as u32); __v });
    ({ let __a2 = ((((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0x4) as usize)))))) as usize); let __v = (((((0) ^ (0))) as u32)); leaf_wr_u32((__a2), (((((0) ^ (0))) as u32)) as u32); __v });
    ({ let __a3 = ((((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0x8) as usize)))))) as usize); let __v = (((((0) ^ (0))) as u32)); leaf_wr_u32((__a3), (((((0) ^ (0))) as u32)) as u32); __v });
    ({ let __a4 = ((((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0xc) as usize)))))) as usize); let __v = (((((0) ^ (0))) as u32)); leaf_wr_u32((__a4), (((((0) ^ (0))) as u32)) as u32); __v });
    ({ let __a5 = ((((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0x10) as usize)))))) as usize); let __v = (((((0) ^ (0))) as u32)); leaf_wr_u32((__a5), (((((0) ^ (0))) as u32)) as u32); __v });
    ({ let __a6 = ((((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0x14) as usize)))))) as usize); let __v = (((((0) ^ (0))) as u32)); leaf_wr_u32((__a6), (((((0) ^ (0))) as u32)) as u32); __v });
    ({ let __a7 = ((((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0x18) as usize)))))) as usize); let __v = (((((0) ^ (0))) as u32)); leaf_wr_u32((__a7), (((((0) ^ (0))) as u32)) as u32); __v });
    ({ let __a8 = ((((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0x1c) as usize)))))) as usize); let __v = (((((0) ^ (0))) as u32)); leaf_wr_u32((__a8), (((((0) ^ (0))) as u32)) as u32); __v });
    ({ let __a9 = ((((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0x20) as usize)))))) as usize); let __v = (((((0) ^ (0))) as u32)); leaf_wr_u32((__a9), (((((0) ^ (0))) as u32)) as u32); __v });
    ({ let __a10 = ((((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0x24) as usize)))))) as usize); let __v = (((((0) ^ (0))) as u32)); leaf_wr_u32((__a10), (((((0) ^ (0))) as u32)) as u32); __v });
    ({ let __a11 = ((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))))) as usize); let __v = (((leaf_rd_u32(((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))))) as usize))) | (0x2u32))); leaf_wr_u32((__a11), (((leaf_rd_u32(((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))))) as usize))) | (0x2u32))) as u32); __v });
    ({ let __a12 = ((((LEAF_GLOB((0x477700) as u32) as usize))) as usize); let __v = (((((((p0) as usize)) as u32)) as u32)); leaf_wr_u32((__a12), (((((((p0) as usize)) as u32)) as u32)) as u32); __v });
    return (((p0)) as usize) as *mut u8;
}

// // 0x0040c730: generated2
pub unsafe fn Fn0040C730(mut p0: *mut u8) -> *mut u8 {
    let mut p0: usize = p0 as usize;
    let mut t1: u32 = 0;
    ({ let __v = (leaf_rd_u32(((((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0x1028) as usize)))))) as usize))); t1 = __v; __v });
    ({ let __a1 = ((((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0x1028) as usize)))))) as usize); let __v = (((((t1) & (0xfffffffeu32))) as u32)); leaf_wr_u32((__a1), (((((t1) & (0xfffffffeu32))) as u32)) as u32); __v });
    ({ let __a2 = (((((((((((((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0x8) as usize))))) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))))) as usize); let __v = (((((0) ^ (0))) as u32)); leaf_wr_u32((__a2), (((((0) ^ (0))) as u32)) as u32); __v });
    ({ let __a3 = ((((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0xc) as usize)))))) as usize); let __v = (((((0) ^ (0))) as u32)); leaf_wr_u32((__a3), (((((0) ^ (0))) as u32)) as u32); __v });
    ({ let __a4 = ((((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0x101c) as usize)))))) as usize); let __v = (((((((p0) as usize)) as u32)) as u32)); leaf_wr_u32((__a4), (((((((p0) as usize)) as u32)) as u32)) as u32); __v });
    ({ let __a5 = ((((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0x1018) as usize)))))) as usize); let __v = (((0xffffffffu32) as u32)); leaf_wr_u32((__a5), (((0xffffffffu32) as u32)) as u32); __v });
    ({ let __a6 = ((((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0x1020) as usize)))))) as usize); let __v = (((((0) ^ (0))) as u32)); leaf_wr_u32((__a6), (((((0) ^ (0))) as u32)) as u32); __v });
    ({ let __a7 = ((((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0x4) as usize)))))) as usize); let __v = ((((((((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0x8) as usize))))) as usize)) as u32)) as u32)); leaf_wr_u32((__a7), ((((((((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0x8) as usize))))) as usize)) as u32)) as u32)) as u32); __v });
    ({ let __a8 = ((((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0x1030) as usize)))))) as usize); let __v = ((((((((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0x8) as usize))))) as usize)) as u32)) as u32)); leaf_wr_u32((__a8), ((((((((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0x8) as usize))))) as usize)) as u32)) as u32)) as u32); __v });
    ({ let __a9 = ((((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0x1034) as usize)))))) as usize); let __v = (((((0) ^ (0))) as u32)); leaf_wr_u32((__a9), (((((0) ^ (0))) as u32)) as u32); __v });
    ({ let __a10 = ((((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0x1038) as usize)))))) as usize); let __v = (((((0) ^ (0))) as u32)); leaf_wr_u32((__a10), (((((0) ^ (0))) as u32)) as u32); __v });
    return (((p0)) as usize) as *mut u8;
}

// // 0x004177c0: generated2
pub unsafe fn Fn004177C0(mut p0: *mut u8) -> u32 {
    let mut p0: usize = p0 as usize;
    let mut t1: u32 = 0;
    let mut t2: u32 = 0;
    let mut t3: u32 = 0;
    ({ let __v = (leaf_rd_u32(((((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0x8) as usize)))))) as usize))); t1 = __v; __v });
    ({ let __v = (leaf_rd_u32(((((((((((t1) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0x4) as usize)))))) as usize))); t2 = __v; __v });
    ({ let __a1 = ((((((((((t1) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0x4) as usize)))))) as usize); let __v = (((((t2) | (0x2u32))) as u32)); leaf_wr_u32((__a1), (((((t2) | (0x2u32))) as u32)) as u32); __v });
    ({ let __v = (leaf_rd_u32(((((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0xc) as usize)))))) as usize))); t3 = __v; __v });
    ({ let __a2 = ((((((((((t3) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0x4) as usize)))))) as usize); let __v = (((leaf_rd_u32(((((((((((t3) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0x4) as usize)))))) as usize))) | (0x2u32))); leaf_wr_u32((__a2), (((leaf_rd_u32(((((((((((t3) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0x4) as usize)))))) as usize))) | (0x2u32))) as u32); __v });
    return ((t3) as u32);
}

// // 0x004177e0: generated2
pub unsafe fn Fn004177E0(mut p0: *mut u8) -> u32 {
    let mut p0: usize = p0 as usize;
    let mut t1: u32 = 0;
    let mut t2: u32 = 0;
    let mut t3: u32 = 0;
    ({ let __v = (leaf_rd_u32(((((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0x8) as usize)))))) as usize))); t1 = __v; __v });
    ({ let __v = (leaf_rd_u32(((((((((((t1) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0x4) as usize)))))) as usize))); t2 = __v; __v });
    ({ let __a1 = ((((((((((t1) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0x4) as usize)))))) as usize); let __v = (((((t2) | (0x2u32))) as u32)); leaf_wr_u32((__a1), (((((t2) | (0x2u32))) as u32)) as u32); __v });
    ({ let __v = (leaf_rd_u32(((((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0xc) as usize)))))) as usize))); t3 = __v; __v });
    ({ let __a2 = ((((((((((t3) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0x4) as usize)))))) as usize); let __v = (((leaf_rd_u32(((((((((((t3) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0x4) as usize)))))) as usize))) | (0x2u32))); leaf_wr_u32((__a2), (((leaf_rd_u32(((((((((((t3) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0x4) as usize)))))) as usize))) | (0x2u32))) as u32); __v });
    return ((t3) as u32);
}

// // 0x00418c00: generated2
pub unsafe fn Fn00418C00() -> u32 {
    let mut t1: u32 = 0;
    ({ let __v = (leaf_rd_u32(((((LEAF_GLOB((0x491fc4) as u32) as usize))) as usize))); t1 = __v; __v });
    return ((t1) as u32);
}

// // 0x0041ff00: generated2
pub unsafe fn Fn0041FF00(mut p0: *mut u8) -> u32 {
    let mut p0: usize = p0 as usize;
    let mut t1: u32 = 0;
    let mut t2: u32 = 0;
    let mut t3: u32 = 0;
    let mut t4: u32 = 0;
    ({ let __v = (leaf_rd_u32(((((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0xc) as usize)))))) as usize))); t1 = __v; __v });
    ({ let __v = (leaf_rd_u32(((((((((((t1) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0x4) as usize)))))) as usize))); t2 = __v; __v });
    ({ let __a1 = ((((((((((t1) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0x4) as usize)))))) as usize); let __v = (((((t2) | (0x2u32))) as u32)); leaf_wr_u32((__a1), (((((t2) | (0x2u32))) as u32)) as u32); __v });
    ({ let __v = (leaf_rd_u32(((((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0x10) as usize)))))) as usize))); t3 = __v; __v });
    ({ let __a2 = ((((((((((t3) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0x4) as usize)))))) as usize); let __v = (((leaf_rd_u32(((((((((((t3) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0x4) as usize)))))) as usize))) | (0x2u32))); leaf_wr_u32((__a2), (((leaf_rd_u32(((((((((((t3) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0x4) as usize)))))) as usize))) | (0x2u32))) as u32); __v });
    ({ let __v = (leaf_rd_u32(((((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0x89a8) as usize)))))) as usize))); t4 = __v; __v });
    ({ let __a3 = ((((((((((t4) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0x4) as usize)))))) as usize); let __v = (((leaf_rd_u32(((((((((((t4) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0x4) as usize)))))) as usize))) | (0x2u32))); leaf_wr_u32((__a3), (((leaf_rd_u32(((((((((((t4) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0x4) as usize)))))) as usize))) | (0x2u32))) as u32); __v });
    return ((t4) as u32);
}

// // 0x00421b70: generated2
pub unsafe fn Fn00421B70(mut p0: *mut u8) -> u32 {
    let mut p0: usize = p0 as usize;
    let mut t1: u32 = 0;
    ({ let __v = (leaf_rd_u32(((((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0x40) as usize)))))) as usize))); t1 = __v; __v });
    ({ let __a1 = ((((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0x3c) as usize)))))) as usize); let __v = (((t1) as u32)); leaf_wr_u32((__a1), (((t1) as u32)) as u32); __v });
    ({ let __a2 = ((((LEAF_GLOB((0x477848) as u32) as usize))) as usize); let __v = ((((((((((((((((((((t1) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((((t1) as usize)).wrapping_mul(((2) as usize))))))) as usize)) as u32)) << (4))) & (0xffffffffu32))).wrapping_add(0x474788u32))) as u32)); leaf_wr_u32((__a2), ((((((((((((((((((((t1) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((((t1) as usize)).wrapping_mul(((2) as usize))))))) as usize)) as u32)) << (4))) & (0xffffffffu32))).wrapping_add(0x474788u32))) as u32)) as u32); __v });
    return (((((((((((((((((((t1) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((((t1) as usize)).wrapping_mul(((2) as usize))))))) as usize)) as u32)) << (4))) & (0xffffffffu32))).wrapping_add(0x474788u32))) as u32);
}

// // 0x00421f50: generated2
pub unsafe fn Fn00421F50() -> u32 {
    let mut t1: u32 = 0;
    let mut t2: u32 = 0;
    ({ let __v = (leaf_rd_u32(((((LEAF_GLOB((0x4776e0) as u32) as usize))) as usize))); t1 = __v; __v });
    ({ let __v = (leaf_rd_u32(((((((((((t1) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0x8998) as usize)))))) as usize))); t2 = __v; __v });
    return ((t2) as u32);
}

// // 0x00424440: generated2
pub unsafe fn Fn00424440(mut p0: *mut u8) -> u32 {
    let mut p0: usize = p0 as usize;
    let mut t1: u32 = 0;
    let mut t2: u32 = 0;
    let mut t3: u32 = 0;
    ({ let __v = (leaf_rd_u32(((((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0x4) as usize)))))) as usize))); t1 = __v; __v });
    ({ let __v = (leaf_rd_u32(((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))))) as usize))); t2 = __v; __v });
    ({ let __v = (((((((((0) ^ (0))) & ((!(0xff))))) | ((((if (((t1) != (t2))) { 1 } else { 0 })) & (0xff))))) as u32)); t3 = __v; __v });
    return ((t3) as u32);
}

// // 0x00427d00: generated2
pub unsafe fn Fn00427D00(mut p0: *mut u8, mut p1: *mut u8, mut p2: *mut u8) -> *mut u8 {
    let mut p0: usize = p0 as usize;
    let mut p1: usize = p1 as usize;
    let mut p2: usize = p2 as usize;
    let mut t1: u32 = 0;
    let mut t2: u32 = 0;
    let mut t3: u32 = 0;
    let mut t4: u32 = 0;
    let mut t5: u32 = 0;
    let mut t6: u32 = 0;
    ({ let __v = (leaf_rd_u32(((((((((((((p2) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))))) as usize))); t1 = __v; __v });
    ({ let __v = (leaf_rd_u32(((((((((((((p1) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))))) as usize))); t2 = __v; __v });
    ({ let __v = (leaf_rd_u32(((((((((((((((p1) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0x4) as usize)))))) as usize))); t3 = __v; __v });
    ({ let __a1 = ((((((((((((p1) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))))) as usize); let __v = (((((t2).wrapping_add(t1))) as u32)); leaf_wr_u32((__a1), (((((t2).wrapping_add(t1))) as u32)) as u32); __v });
    ({ let __v = (leaf_rd_u32(((((((((((((((p2) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0x4) as usize)))))) as usize))); t4 = __v; __v });
    ({ let __a2 = ((((((((((((((p1) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0x4) as usize)))))) as usize); let __v = (((((t3).wrapping_add(t4))) as u32)); leaf_wr_u32((__a2), (((((t3).wrapping_add(t4))) as u32)) as u32); __v });
    ({ let __v = (((t2).wrapping_add(t1))); t5 = __v; __v });
    ({ let __a3 = ((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))))) as usize); let __v = (((t5) as u32)); leaf_wr_u32((__a3), (((t5) as u32)) as u32); __v });
    ({ let __v = (leaf_rd_u32(((((((((((((((p1) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0x4) as usize)))))) as usize))); t6 = __v; __v });
    ({ let __a4 = ((((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0x4) as usize)))))) as usize); let __v = (((t6) as u32)); leaf_wr_u32((__a4), (((t6) as u32)) as u32); __v });
    return (((p0)) as usize) as *mut u8;
}

// // 0x00427d50: generated2
pub unsafe fn Fn00427D50(mut p0: *mut u8, mut p1: *mut u8, mut p2: *mut u8) -> *mut u8 {
    let mut p0: usize = p0 as usize;
    let mut p1: usize = p1 as usize;
    let mut p2: usize = p2 as usize;
    let mut t1: u32 = 0;
    let mut t2: u32 = 0;
    let mut t3: u32 = 0;
    let mut t4: u32 = 0;
    let mut t5: u32 = 0;
    ({ let __v = (leaf_rd_u32(((((((((((((((p2) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0x4) as usize)))))) as usize))); t1 = __v; __v });
    ({ let __v = (leaf_rd_u32(((((((((((((((p1) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0x4) as usize)))))) as usize))); t2 = __v; __v });
    ({ let __v = (leaf_rd_u32(((((((((((((p1) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))))) as usize))); t3 = __v; __v });
    ({ let __v = (((t2).wrapping_sub(t1))); t4 = __v; __v });
    ({ let __v = (((t3).wrapping_sub(leaf_rd_u32(((((((((((((p2) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))))) as usize))))); t5 = __v; __v });
    ({ let __a1 = ((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))))) as usize); let __v = (((t5) as u32)); leaf_wr_u32((__a1), (((t5) as u32)) as u32); __v });
    ({ let __a2 = ((((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0x4) as usize)))))) as usize); let __v = (((t4) as u32)); leaf_wr_u32((__a2), (((t4) as u32)) as u32); __v });
    return (((p0)) as usize) as *mut u8;
}

// // 0x00427d80: generated2
pub unsafe fn Fn00427D80(mut p0: *mut u8, mut p1: *mut u8, mut p2: u32) -> *mut u8 {
    let mut p0: usize = p0 as usize;
    let mut p1: usize = p1 as usize;
    let mut t1: u32 = 0;
    let mut t2: u32 = 0;
    let mut t3: u32 = 0;
    ({ let __v = (leaf_rd_u32(((((((((((((((p1) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0x4) as usize)))))) as usize))); t1 = __v; __v });
    ({ let __v = (leaf_rd_u32(((((((((((((p1) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))))) as usize))); t2 = __v; __v });
    ({ let __v = (((((t1).wrapping_mul(p2))) as u32)); t3 = __v; __v });
    ({ let __a1 = ((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))))) as usize); let __v = (((((((t2).wrapping_mul(p2))) as u32)) as u32)); leaf_wr_u32((__a1), (((((((t2).wrapping_mul(p2))) as u32)) as u32)) as u32); __v });
    ({ let __a2 = ((((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0x4) as usize)))))) as usize); let __v = (((t3) as u32)); leaf_wr_u32((__a2), (((t3) as u32)) as u32); __v });
    return (((p0)) as usize) as *mut u8;
}

// // 0x00427dc0: generated2
pub unsafe fn Fn00427DC0(mut p0: *mut u8, mut p1: *mut u8, mut p2: *mut u8) -> *mut u8 {
    let mut p0: usize = p0 as usize;
    let mut p1: usize = p1 as usize;
    let mut p2: usize = p2 as usize;
    let mut t1: u32 = 0;
    let mut t2: u32 = 0;
    let mut t3: u32 = 0;
    let mut t4: u32 = 0;
    ({ let __v = (leaf_rd_u32(((((((((((((((p1) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0x4) as usize)))))) as usize))); t1 = __v; __v });
    ({ let __v = (leaf_rd_u32(((((((((((((p1) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))))) as usize))); t2 = __v; __v });
    ({ let __v = (((t1).wrapping_add(leaf_rd_u32(((((((((((((((p2) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0x4) as usize)))))) as usize))))); t3 = __v; __v });
    ({ let __v = (((t2).wrapping_add(leaf_rd_u32(((((((((((((p2) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))))) as usize))))); t4 = __v; __v });
    ({ let __a1 = ((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))))) as usize); let __v = (((t4) as u32)); leaf_wr_u32((__a1), (((t4) as u32)) as u32); __v });
    ({ let __a2 = ((((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0x4) as usize)))))) as usize); let __v = (((t3) as u32)); leaf_wr_u32((__a2), (((t3) as u32)) as u32); __v });
    return (((p0)) as usize) as *mut u8;
}

// // 0x00428df0: generated2
pub unsafe fn Fn00428DF0(mut p0: *mut u8) -> u32 {
    let mut p0: usize = p0 as usize;
    let mut t1: u32 = 0;
    let mut t2: u32 = 0;
    let mut t3: u32 = 0;
    ({ let __v = (leaf_rd_u32(((((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0x4) as usize)))))) as usize))); t1 = __v; __v });
    ({ let __v = (leaf_rd_u32(((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))))) as usize))); t2 = __v; __v });
    ({ let __v = (((((((((0) ^ (0))) & ((!(0xff))))) | ((((if (((t1) != (t2))) { 1 } else { 0 })) & (0xff))))) as u32)); t3 = __v; __v });
    return ((t3) as u32);
}

// // 0x0042a830: generated2
pub unsafe fn Fn0042A830(mut p0: *mut u8) -> u32 {
    let mut p0: usize = p0 as usize;
    let mut t1: u32 = 0;
    let mut t2: u32 = 0;
    let mut t3: u32 = 0;
    let mut t4: u32 = 0;
    let mut t5: u32 = 0;
    let mut t6: u32 = 0;
    let mut t7: u32 = 0;
    let mut t8: u32 = 0;
    ({ let __v = (leaf_rd_u32(((((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0x5460) as usize)))))) as usize))); t1 = __v; __v });
    ({ let __v = (0x2aaaaaabu32); t2 = __v; __v });
    ({ let __v = (((((((t2) as u64)).wrapping_mul(((((t1).wrapping_sub(((((p0) as usize)) as u32)))) as u64)))) as u32)); t3 = __v; __v });
    ({ let __v = (((((((((t2) as u64)).wrapping_mul(((((t1).wrapping_sub(((((p0) as usize)) as u32)))) as u64)))) >> (32))) as u32)); t4 = __v; __v });
    ({ let __v = (((t4) >> (31))); t5 = __v; __v });
    ({ let __v = (((t5).wrapping_add(((((((((t2) as u64)).wrapping_mul(((((t1).wrapping_sub(((((p0) as usize)) as u32)))) as u64)))) >> (32))) as u32)))); t6 = __v; __v });
    ({ let __v = ((((((((((((t6) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((((t6) as usize)).wrapping_mul(((2) as usize))))))) as usize)) as u32)); t7 = __v; __v });
    ({ let __v = (((((t7) << (1))) & (0xffffffffu32))); t8 = __v; __v });
    return ((t8) as u32);
}

// // 0x0042a850: generated2
pub unsafe fn Fn0042A850(mut p0: *mut u8) -> u32 {
    let mut p0: usize = p0 as usize;
    let mut t1: u32 = 0;
    let mut t2: u32 = 0;
    let mut t3: u32 = 0;
    let mut t4: u32 = 0;
    let mut t5: u32 = 0;
    let mut t6: u32 = 0;
    ({ let __v = (leaf_rd_u32(((((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0x5460) as usize)))))) as usize))); t1 = __v; __v });
    ({ let __v = (0x2aaaaaabu32); t2 = __v; __v });
    ({ let __v = (((((((t2) as u64)).wrapping_mul(((((((((t1).wrapping_sub(((((p0) as usize)) as u32)))) as i32)) as i64)) as u64)))) as u32)); t3 = __v; __v });
    ({ let __v = (((((((((t2) as u64)).wrapping_mul(((((((((t1).wrapping_sub(((((p0) as usize)) as u32)))) as i32)) as i64)) as u64)))) >> (32))) as u32)); t4 = __v; __v });
    ({ let __v = (((t4) >> (31))); t5 = __v; __v });
    ({ let __v = (((t5).wrapping_add(((((((((t2) as u64)).wrapping_mul(((((((((t1).wrapping_sub(((((p0) as usize)) as u32)))) as i32)) as i64)) as u64)))) >> (32))) as u32)))); t6 = __v; __v });
    return ((t6) as u32);
}

// // 0x0042a870: generated2
pub unsafe fn Fn0042A870(mut p0: *mut u8) -> *mut u8 {
    let mut p0: usize = p0 as usize;
    let mut t1: u32 = 0;
    let mut t2: u32 = 0;
    ({ let __v = (leaf_rd_u32(((((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0x5460) as usize)))))) as usize))); t1 = __v; __v });
    ({ let __v = (leaf_rd_u32(((((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0x6274) as usize)))))) as usize))); t2 = __v; __v });
    return (((((((((((((((((t2) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((((((((((((((((((((((((((((((((((((0x2aaaaaabu32) as u64)).wrapping_mul(((((t1).wrapping_sub(((((p0) as usize)) as u32)))) as u64)))) >> (32))) as u32)) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((((((((((((((0x2aaaaaabu32) as u64)).wrapping_mul(((((t1).wrapping_sub(((((p0) as usize)) as u32)))) as u64)))) >> (32))) as u32)) >> (31))) as usize)).wrapping_mul(((1) as usize)))))).wrapping_add(((0x2aaa9c9a) as usize))))) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))).wrapping_add((((((((((((((((((((((((((0x2aaaaaabu32) as u64)).wrapping_mul(((((t1).wrapping_sub(((((p0) as usize)) as u32)))) as u64)))) >> (32))) as u32)) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((((((((((((((0x2aaaaaabu32) as u64)).wrapping_mul(((((t1).wrapping_sub(((((p0) as usize)) as u32)))) as u64)))) >> (32))) as u32)) >> (31))) as usize)).wrapping_mul(((1) as usize)))))).wrapping_add(((0x2aaa9c9a) as usize))))) as usize)) as u32)) as usize)).wrapping_mul(((2) as usize))))))) as usize)) as u32)) as usize)).wrapping_mul(((2) as usize))))))) as usize)) as u32)).wrapping_sub(((((p0) as usize)) as u32)))) as usize)) as usize) as *mut u8;
}

// // 0x0042a900: generated2
pub unsafe fn Fn0042A900(mut p0: *mut u8, mut p1: u32) -> u32 {
    let mut p0: usize = p0 as usize;
    let mut t1: u32 = 0;
    let mut t2: u32 = 0;
    let mut t3: u32 = 0;
    let mut t4: u32 = 0;
    ({ let __v = (leaf_rd_u32(((((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0x6274) as usize)))))) as usize))); t1 = __v; __v });
    ({ let __a1 = ((((((((t1) as usize)).wrapping_mul(((1) as usize)))))) as usize); let __v = (((((p1) & (((0xff) as u32)))) as u8)); leaf_wr_u8((__a1), (((((p1) & (((0xff) as u32)))) as u8)) as u8); __v });
    ({ let __v = (leaf_rd_u32(((((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0x6274) as usize)))))) as usize))); t2 = __v; __v });
    ({ let __a2 = ((((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0x6274) as usize)))))) as usize); let __v = (((((t2).wrapping_add(((1) as u32)))) as u32)); leaf_wr_u32((__a2), (((((t2).wrapping_add(((1) as u32)))) as u32)) as u32); __v });
    ({ let __v = (((((((p0) as usize)) as u32)) ^ (((((p0) as usize)) as u32)))); t3 = __v; __v });
    ({ let __v = (((((t3) & ((((!(0xff))) as u32)))) | ((((((if (((((((((((t2).wrapping_add(((1) as u32)))).wrapping_sub(((((p0) as usize)) as u32)))).wrapping_sub(0x5464u32))) as i32)) >= (((0x78u32) as i32)))) { 1 } else { 0 })) & (0xff))) as u32)))); t4 = __v; __v });
    return ((t4) as u32);
}

// // 0x0042a9b0: generated2
pub unsafe fn Fn0042A9B0() -> u32 {
    let mut t1: u32 = 0;
    ({ let __v = (leaf_rd_u32(((((LEAF_GLOB((0x491fc4) as u32) as usize))) as usize))); t1 = __v; __v });
    return ((t1) as u32);
}

// // 0x0042bac0: generated2
pub unsafe fn Fn0042BAC0(mut p0: *mut u8) -> u32 {
    let mut p0: usize = p0 as usize;
    let mut t1: u32 = 0;
    let mut t2: u32 = 0;
    let mut t3: u32 = 0;
    let mut t4: u32 = 0;
    ({ let __v = (leaf_rd_u32(((((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0x4) as usize)))))) as usize))); t1 = __v; __v });
    ({ let __v = (leaf_rd_u32(((((((((((t1) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0x4) as usize)))))) as usize))); t2 = __v; __v });
    ({ let __v = (((((((p0) as usize)) as u32)) ^ (((((p0) as usize)) as u32)))); t3 = __v; __v });
    ({ let __v = (((((t3) & ((((!(0xff))) as u32)))) | ((((((if (((((0) as u32)) != (((t2) & (t2))))) { 1 } else { 0 })) & (0xff))) as u32)))); t4 = __v; __v });
    return ((t4) as u32);
}

// // 0x00434bc0: generated2
pub unsafe fn Fn00434BC0(mut p0: *mut u8, mut p1: u32) -> *mut u8 {
    let mut p0: usize = p0 as usize;
    let mut t1: u32 = 0;
    ({ let __v = (leaf_rd_u32(((((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0xd4) as usize)))))) as usize))); t1 = __v; __v });
    ({ let __a1 = ((((((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((((t1) as usize)).wrapping_mul(((4) as usize)))))).wrapping_add(((0x90) as usize)))))) as usize); let __v = (((p1) as u32)); leaf_wr_u32((__a1), (((p1) as u32)) as u32); __v });
    ({ let __a2 = ((((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0xd4) as usize)))))) as usize); let __v = (((leaf_rd_u32(((((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0xd4) as usize)))))) as usize))).wrapping_add(((1) as u32)))); leaf_wr_u32((__a2), (((leaf_rd_u32(((((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0xd4) as usize)))))) as usize))).wrapping_add(((1) as u32)))) as u32); __v });
    return (((p0)) as usize) as *mut u8;
}

// // 0x00435fa0: generated2
pub unsafe fn Fn00435FA0(mut p0: u32) -> u32 {
    let mut t1: u32 = 0;
    let mut t2: u32 = 0;
    ({ let __a1 = ((((LEAF_GLOB((0x48f860) as u32) as usize))) as usize); let __v = (((p0) as u32)); leaf_wr_u32((__a1), (((p0) as u32)) as u32); __v });
    ({ let __v = ((((((((((((p0) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((((p0) as usize)).wrapping_mul(((2) as usize))))))) as usize)) as u32)); t1 = __v; __v });
    ({ let __v = (((((t1) << (2))) & (0xffffffffu32))); t2 = __v; __v });
    ({ let __a2 = (((((((LEAF_GLOB((0x477858) as u32) as usize)).wrapping_add(((((t2) as usize)).wrapping_mul(((1) as usize)))))))) as usize); let __v = (((0x2000u32) as u32)); leaf_wr_u32((__a2), (((0x2000u32) as u32)) as u32); __v });
    ({ let __a3 = (((((((LEAF_GLOB((0x477860) as u32) as usize)).wrapping_add(((((t2) as usize)).wrapping_mul(((1) as usize)))))))) as usize); let __v = (((((0) ^ (0))) as u32)); leaf_wr_u32((__a3), (((((0) ^ (0))) as u32)) as u32); __v });
    ({ let __a4 = (((((((LEAF_GLOB((0x47785c) as u32) as usize)).wrapping_add(((((t2) as usize)).wrapping_mul(((1) as usize)))))))) as usize); let __v = (((((0) ^ (0))) as u32)); leaf_wr_u32((__a4), (((((0) ^ (0))) as u32)) as u32); __v });
    return ((t2) as u32);
}

// // 0x00441e90: generated2
pub unsafe fn Fn00441E90(mut p0: *mut u8, mut p1: *mut u8, mut p2: *mut u8) -> *mut u8 {
    let mut p0: usize = p0 as usize;
    let mut p1: usize = p1 as usize;
    let mut p2: usize = p2 as usize;
    let mut t1: u32 = 0;
    let mut t2: u32 = 0;
    let mut t3: u32 = 0;
    let mut t4: u32 = 0;
    let mut t5: u32 = 0;
    let mut t6: u32 = 0;
    let mut t7: u32 = 0;
    ({ let __v = (leaf_rd_u32(((((((((((((((p2) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0x4) as usize)))))) as usize))); t1 = __v; __v });
    ({ let __v = (leaf_rd_u32(((((((((((((((p2) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0x8) as usize)))))) as usize))); t2 = __v; __v });
    ({ let __v = (leaf_rd_u32(((((((((((((((p1) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0x4) as usize)))))) as usize))); t3 = __v; __v });
    ({ let __v = (((t3).wrapping_add(t1))); t4 = __v; __v });
    ({ let __v = (leaf_rd_u32(((((((((((((((p1) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0x8) as usize)))))) as usize))); t5 = __v; __v });
    ({ let __v = (leaf_rd_u32(((((((((((((p1) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))))) as usize))); t6 = __v; __v });
    ({ let __v = (((t6).wrapping_add(leaf_rd_u32(((((((((((((p2) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))))) as usize))))); t7 = __v; __v });
    ({ let __a1 = ((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))))) as usize); let __v = (((t7) as u32)); leaf_wr_u32((__a1), (((t7) as u32)) as u32); __v });
    ({ let __a2 = ((((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0x4) as usize)))))) as usize); let __v = (((t4) as u32)); leaf_wr_u32((__a2), (((t4) as u32)) as u32); __v });
    ({ let __a3 = ((((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0x8) as usize)))))) as usize); let __v = (((((t5).wrapping_add(t2))) as u32)); leaf_wr_u32((__a3), (((((t5).wrapping_add(t2))) as u32)) as u32); __v });
    return (((p0)) as usize) as *mut u8;
}

// // 0x0044b9e0: generated2
pub unsafe fn Fn0044B9E0(mut p0: *mut u8) -> u32 {
    let mut p0: usize = p0 as usize;
    let mut t1: u32 = 0;
    let mut t2: u32 = 0;
    ({ let __v = (((((((((((((((0) ^ (0))) & ((!(0xffff))))) | (((((leaf_rd_u16(((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))))) as usize))) as i32)) & (0xffff))))) & ((!(0xffff))))) as u32)) | (((((((((((((((0) ^ (0))) & ((!(0xffff))))) | (((((leaf_rd_u16(((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))))) as usize))) as i32)) & (0xffff))))) & (0xffff))) as u32)) ^ (0x9630u32))) & (((0xffff) as u32)))))).wrapping_sub(0x6553u32))); t1 = __v; __v });
    ({ let __a1 = ((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))))) as usize); let __v = (((((((((((((((((((0) ^ (0))) & ((!(0xffff))))) as u32)) | (((((t1) & (((0xffff) as u32)))) & (((0xffff) as u32)))))) & ((((!(0xffff))) as u32)))) | (((((((((((((((0) ^ (0))) & ((!(0xffff))))) as u32)) | (((((t1) & (((0xffff) as u32)))) & (((0xffff) as u32)))))) & (((0xffff) as u32)))) >> (14))) & (((0xffff) as u32)))))).wrapping_add(((((t1) << (2))) & (0xffffffffu32))))) & (((0xffff) as u32)))) as u16)); leaf_wr_u16((__a1), (((((((((((((((((((0) ^ (0))) & ((!(0xffff))))) as u32)) | (((((t1) & (((0xffff) as u32)))) & (((0xffff) as u32)))))) & ((((!(0xffff))) as u32)))) | (((((((((((((((0) ^ (0))) & ((!(0xffff))))) as u32)) | (((((t1) & (((0xffff) as u32)))) & (((0xffff) as u32)))))) & (((0xffff) as u32)))) >> (14))) & (((0xffff) as u32)))))).wrapping_add(((((t1) << (2))) & (0xffffffffu32))))) & (((0xffff) as u32)))) as u16)) as u16); __v });
    ({ let __a2 = ((((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0x4) as usize)))))) as usize); let __v = (((leaf_rd_u32(((((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0x4) as usize)))))) as usize))).wrapping_add(0x2u32))); leaf_wr_u32((__a2), (((leaf_rd_u32(((((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0x4) as usize)))))) as usize))).wrapping_add(0x2u32))) as u32); __v });
    ({ let __a3 = ((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))))) as usize); let __v = (((((((((((((((((((0) ^ (0))) & ((!(0xffff))))) as u32)) | (((((((((((((((((((((((0) ^ (0))) & ((!(0xffff))))) as u32)) | (((((t1) & (((0xffff) as u32)))) & (((0xffff) as u32)))))) & ((((!(0xffff))) as u32)))) | (((((((((((((((0) ^ (0))) & ((!(0xffff))))) as u32)) | (((((t1) & (((0xffff) as u32)))) & (((0xffff) as u32)))))) & (((0xffff) as u32)))) >> (14))) & (((0xffff) as u32)))))).wrapping_add(((((t1) << (2))) & (0xffffffffu32))))) ^ (0x9630u32))).wrapping_sub(0x6553u32))) & (((0xffff) as u32)))) & (((0xffff) as u32)))))) & ((((!(0xffff))) as u32)))) | (((((((((((((((0) ^ (0))) & ((!(0xffff))))) as u32)) | (((((((((((((((((((((((0) ^ (0))) & ((!(0xffff))))) as u32)) | (((((t1) & (((0xffff) as u32)))) & (((0xffff) as u32)))))) & ((((!(0xffff))) as u32)))) | (((((((((((((((0) ^ (0))) & ((!(0xffff))))) as u32)) | (((((t1) & (((0xffff) as u32)))) & (((0xffff) as u32)))))) & (((0xffff) as u32)))) >> (14))) & (((0xffff) as u32)))))).wrapping_add(((((t1) << (2))) & (0xffffffffu32))))) ^ (0x9630u32))).wrapping_sub(0x6553u32))) & (((0xffff) as u32)))) & (((0xffff) as u32)))))) & (((0xffff) as u32)))) >> (14))) & (((0xffff) as u32)))))).wrapping_add(((((((((((((((((((((((0) ^ (0))) & ((!(0xffff))))) as u32)) | (((((t1) & (((0xffff) as u32)))) & (((0xffff) as u32)))))) & ((((!(0xffff))) as u32)))) | (((((((((((((((0) ^ (0))) & ((!(0xffff))))) as u32)) | (((((t1) & (((0xffff) as u32)))) & (((0xffff) as u32)))))) & (((0xffff) as u32)))) >> (14))) & (((0xffff) as u32)))))).wrapping_add(((((t1) << (2))) & (0xffffffffu32))))) ^ (0x9630u32))).wrapping_sub(0x6553u32))) << (2))) & (0xffffffffu32))))) & (((0xffff) as u32)))) as u16)); leaf_wr_u16((__a3), (((((((((((((((((((0) ^ (0))) & ((!(0xffff))))) as u32)) | (((((((((((((((((((((((0) ^ (0))) & ((!(0xffff))))) as u32)) | (((((t1) & (((0xffff) as u32)))) & (((0xffff) as u32)))))) & ((((!(0xffff))) as u32)))) | (((((((((((((((0) ^ (0))) & ((!(0xffff))))) as u32)) | (((((t1) & (((0xffff) as u32)))) & (((0xffff) as u32)))))) & (((0xffff) as u32)))) >> (14))) & (((0xffff) as u32)))))).wrapping_add(((((t1) << (2))) & (0xffffffffu32))))) ^ (0x9630u32))).wrapping_sub(0x6553u32))) & (((0xffff) as u32)))) & (((0xffff) as u32)))))) & ((((!(0xffff))) as u32)))) | (((((((((((((((0) ^ (0))) & ((!(0xffff))))) as u32)) | (((((((((((((((((((((((0) ^ (0))) & ((!(0xffff))))) as u32)) | (((((t1) & (((0xffff) as u32)))) & (((0xffff) as u32)))))) & ((((!(0xffff))) as u32)))) | (((((((((((((((0) ^ (0))) & ((!(0xffff))))) as u32)) | (((((t1) & (((0xffff) as u32)))) & (((0xffff) as u32)))))) & (((0xffff) as u32)))) >> (14))) & (((0xffff) as u32)))))).wrapping_add(((((t1) << (2))) & (0xffffffffu32))))) ^ (0x9630u32))).wrapping_sub(0x6553u32))) & (((0xffff) as u32)))) & (((0xffff) as u32)))))) & (((0xffff) as u32)))) >> (14))) & (((0xffff) as u32)))))).wrapping_add(((((((((((((((((((((((0) ^ (0))) & ((!(0xffff))))) as u32)) | (((((t1) & (((0xffff) as u32)))) & (((0xffff) as u32)))))) & ((((!(0xffff))) as u32)))) | (((((((((((((((0) ^ (0))) & ((!(0xffff))))) as u32)) | (((((t1) & (((0xffff) as u32)))) & (((0xffff) as u32)))))) & (((0xffff) as u32)))) >> (14))) & (((0xffff) as u32)))))).wrapping_add(((((t1) << (2))) & (0xffffffffu32))))) ^ (0x9630u32))).wrapping_sub(0x6553u32))) << (2))) & (0xffffffffu32))))) & (((0xffff) as u32)))) as u16)) as u16); __v });
    ({ let __v = (((((((((((((((((0) ^ (0))) & ((!(0xffff))))) as u32)) | (((((((((((((((((((((((0) ^ (0))) & ((!(0xffff))))) as u32)) | (((((t1) & (((0xffff) as u32)))) & (((0xffff) as u32)))))) & ((((!(0xffff))) as u32)))) | (((((((((((((((0) ^ (0))) & ((!(0xffff))))) as u32)) | (((((t1) & (((0xffff) as u32)))) & (((0xffff) as u32)))))) & (((0xffff) as u32)))) >> (14))) & (((0xffff) as u32)))))).wrapping_add(((((t1) << (2))) & (0xffffffffu32))))) ^ (0x9630u32))).wrapping_sub(0x6553u32))) & (((0xffff) as u32)))) & (((0xffff) as u32)))))) & ((((!(0xffff))) as u32)))) | (((((((((((((((0) ^ (0))) & ((!(0xffff))))) as u32)) | (((((((((((((((((((((((0) ^ (0))) & ((!(0xffff))))) as u32)) | (((((t1) & (((0xffff) as u32)))) & (((0xffff) as u32)))))) & ((((!(0xffff))) as u32)))) | (((((((((((((((0) ^ (0))) & ((!(0xffff))))) as u32)) | (((((t1) & (((0xffff) as u32)))) & (((0xffff) as u32)))))) & (((0xffff) as u32)))) >> (14))) & (((0xffff) as u32)))))).wrapping_add(((((t1) << (2))) & (0xffffffffu32))))) ^ (0x9630u32))).wrapping_sub(0x6553u32))) & (((0xffff) as u32)))) & (((0xffff) as u32)))))) & (((0xffff) as u32)))) >> (14))) & (((0xffff) as u32)))))).wrapping_add(((((((((((((((((((((((0) ^ (0))) & ((!(0xffff))))) as u32)) | (((((t1) & (((0xffff) as u32)))) & (((0xffff) as u32)))))) & ((((!(0xffff))) as u32)))) | (((((((((((((((0) ^ (0))) & ((!(0xffff))))) as u32)) | (((((t1) & (((0xffff) as u32)))) & (((0xffff) as u32)))))) & (((0xffff) as u32)))) >> (14))) & (((0xffff) as u32)))))).wrapping_add(((((t1) << (2))) & (0xffffffffu32))))) ^ (0x9630u32))).wrapping_sub(0x6553u32))) << (2))) & (0xffffffffu32))))) & (((0xffff) as u32)))); t2 = __v; __v });
    return ((((((((((((((((((((((((0) ^ (0))) & ((!(0xffff))))) as u32)) | (((((t1) & (((0xffff) as u32)))) & (((0xffff) as u32)))))) & ((((!(0xffff))) as u32)))) | (((((((((((((((0) ^ (0))) & ((!(0xffff))))) as u32)) | (((((t1) & (((0xffff) as u32)))) & (((0xffff) as u32)))))) & (((0xffff) as u32)))) >> (14))) & (((0xffff) as u32)))))).wrapping_add(((((t1) << (2))) & (0xffffffffu32))))) & (((0xffff) as u32)))) << (16))) & (0xffffffffu32))) | (t2))) as u32);
}

// // 0x0044ba30: generated2
pub unsafe fn Fn0044BA30(mut p0: *mut u8) -> u32 {
    let mut p0: usize = p0 as usize;
    let mut t1: u32 = 0;
    let mut t2: u32 = 0;
    ({ let __v = (((((((((((((((0) ^ (0))) & ((!(0xffff))))) | (((((leaf_rd_u16(((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))))) as usize))) as i32)) & (0xffff))))) & ((!(0xffff))))) as u32)) | (((((((((((((((0) ^ (0))) & ((!(0xffff))))) | (((((leaf_rd_u16(((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))))) as usize))) as i32)) & (0xffff))))) & (0xffff))) as u32)) ^ (0x9630u32))) & (((0xffff) as u32)))))).wrapping_sub(0x6553u32))); t1 = __v; __v });
    ({ let __a1 = ((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))))) as usize); let __v = (((((((((((((((((((0) ^ (0))) & ((!(0xffff))))) as u32)) | (((((t1) & (((0xffff) as u32)))) & (((0xffff) as u32)))))) & ((((!(0xffff))) as u32)))) | (((((((((((((((0) ^ (0))) & ((!(0xffff))))) as u32)) | (((((t1) & (((0xffff) as u32)))) & (((0xffff) as u32)))))) & (((0xffff) as u32)))) >> (14))) & (((0xffff) as u32)))))).wrapping_add(((((t1) << (2))) & (0xffffffffu32))))) & (((0xffff) as u32)))) as u16)); leaf_wr_u16((__a1), (((((((((((((((((((0) ^ (0))) & ((!(0xffff))))) as u32)) | (((((t1) & (((0xffff) as u32)))) & (((0xffff) as u32)))))) & ((((!(0xffff))) as u32)))) | (((((((((((((((0) ^ (0))) & ((!(0xffff))))) as u32)) | (((((t1) & (((0xffff) as u32)))) & (((0xffff) as u32)))))) & (((0xffff) as u32)))) >> (14))) & (((0xffff) as u32)))))).wrapping_add(((((t1) << (2))) & (0xffffffffu32))))) & (((0xffff) as u32)))) as u16)) as u16); __v });
    ({ let __a2 = ((((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0x4) as usize)))))) as usize); let __v = (((leaf_rd_u32(((((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0x4) as usize)))))) as usize))).wrapping_add(0x2u32))); leaf_wr_u32((__a2), (((leaf_rd_u32(((((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0x4) as usize)))))) as usize))).wrapping_add(0x2u32))) as u32); __v });
    ({ let __a3 = ((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))))) as usize); let __v = (((((((((((((((((((0) ^ (0))) & ((!(0xffff))))) as u32)) | (((((((((((((((((((((((0) ^ (0))) & ((!(0xffff))))) as u32)) | (((((t1) & (((0xffff) as u32)))) & (((0xffff) as u32)))))) & ((((!(0xffff))) as u32)))) | (((((((((((((((0) ^ (0))) & ((!(0xffff))))) as u32)) | (((((t1) & (((0xffff) as u32)))) & (((0xffff) as u32)))))) & (((0xffff) as u32)))) >> (14))) & (((0xffff) as u32)))))).wrapping_add(((((t1) << (2))) & (0xffffffffu32))))) ^ (0x9630u32))).wrapping_sub(0x6553u32))) & (((0xffff) as u32)))) & (((0xffff) as u32)))))) & ((((!(0xffff))) as u32)))) | (((((((((((((((0) ^ (0))) & ((!(0xffff))))) as u32)) | (((((((((((((((((((((((0) ^ (0))) & ((!(0xffff))))) as u32)) | (((((t1) & (((0xffff) as u32)))) & (((0xffff) as u32)))))) & ((((!(0xffff))) as u32)))) | (((((((((((((((0) ^ (0))) & ((!(0xffff))))) as u32)) | (((((t1) & (((0xffff) as u32)))) & (((0xffff) as u32)))))) & (((0xffff) as u32)))) >> (14))) & (((0xffff) as u32)))))).wrapping_add(((((t1) << (2))) & (0xffffffffu32))))) ^ (0x9630u32))).wrapping_sub(0x6553u32))) & (((0xffff) as u32)))) & (((0xffff) as u32)))))) & (((0xffff) as u32)))) >> (14))) & (((0xffff) as u32)))))).wrapping_add(((((((((((((((((((((((0) ^ (0))) & ((!(0xffff))))) as u32)) | (((((t1) & (((0xffff) as u32)))) & (((0xffff) as u32)))))) & ((((!(0xffff))) as u32)))) | (((((((((((((((0) ^ (0))) & ((!(0xffff))))) as u32)) | (((((t1) & (((0xffff) as u32)))) & (((0xffff) as u32)))))) & (((0xffff) as u32)))) >> (14))) & (((0xffff) as u32)))))).wrapping_add(((((t1) << (2))) & (0xffffffffu32))))) ^ (0x9630u32))).wrapping_sub(0x6553u32))) << (2))) & (0xffffffffu32))))) & (((0xffff) as u32)))) as u16)); leaf_wr_u16((__a3), (((((((((((((((((((0) ^ (0))) & ((!(0xffff))))) as u32)) | (((((((((((((((((((((((0) ^ (0))) & ((!(0xffff))))) as u32)) | (((((t1) & (((0xffff) as u32)))) & (((0xffff) as u32)))))) & ((((!(0xffff))) as u32)))) | (((((((((((((((0) ^ (0))) & ((!(0xffff))))) as u32)) | (((((t1) & (((0xffff) as u32)))) & (((0xffff) as u32)))))) & (((0xffff) as u32)))) >> (14))) & (((0xffff) as u32)))))).wrapping_add(((((t1) << (2))) & (0xffffffffu32))))) ^ (0x9630u32))).wrapping_sub(0x6553u32))) & (((0xffff) as u32)))) & (((0xffff) as u32)))))) & ((((!(0xffff))) as u32)))) | (((((((((((((((0) ^ (0))) & ((!(0xffff))))) as u32)) | (((((((((((((((((((((((0) ^ (0))) & ((!(0xffff))))) as u32)) | (((((t1) & (((0xffff) as u32)))) & (((0xffff) as u32)))))) & ((((!(0xffff))) as u32)))) | (((((((((((((((0) ^ (0))) & ((!(0xffff))))) as u32)) | (((((t1) & (((0xffff) as u32)))) & (((0xffff) as u32)))))) & (((0xffff) as u32)))) >> (14))) & (((0xffff) as u32)))))).wrapping_add(((((t1) << (2))) & (0xffffffffu32))))) ^ (0x9630u32))).wrapping_sub(0x6553u32))) & (((0xffff) as u32)))) & (((0xffff) as u32)))))) & (((0xffff) as u32)))) >> (14))) & (((0xffff) as u32)))))).wrapping_add(((((((((((((((((((((((0) ^ (0))) & ((!(0xffff))))) as u32)) | (((((t1) & (((0xffff) as u32)))) & (((0xffff) as u32)))))) & ((((!(0xffff))) as u32)))) | (((((((((((((((0) ^ (0))) & ((!(0xffff))))) as u32)) | (((((t1) & (((0xffff) as u32)))) & (((0xffff) as u32)))))) & (((0xffff) as u32)))) >> (14))) & (((0xffff) as u32)))))).wrapping_add(((((t1) << (2))) & (0xffffffffu32))))) ^ (0x9630u32))).wrapping_sub(0x6553u32))) << (2))) & (0xffffffffu32))))) & (((0xffff) as u32)))) as u16)) as u16); __v });
    ({ let __v = (((((((((((((((((0) ^ (0))) & ((!(0xffff))))) as u32)) | (((((((((((((((((((((((0) ^ (0))) & ((!(0xffff))))) as u32)) | (((((t1) & (((0xffff) as u32)))) & (((0xffff) as u32)))))) & ((((!(0xffff))) as u32)))) | (((((((((((((((0) ^ (0))) & ((!(0xffff))))) as u32)) | (((((t1) & (((0xffff) as u32)))) & (((0xffff) as u32)))))) & (((0xffff) as u32)))) >> (14))) & (((0xffff) as u32)))))).wrapping_add(((((t1) << (2))) & (0xffffffffu32))))) ^ (0x9630u32))).wrapping_sub(0x6553u32))) & (((0xffff) as u32)))) & (((0xffff) as u32)))))) & ((((!(0xffff))) as u32)))) | (((((((((((((((0) ^ (0))) & ((!(0xffff))))) as u32)) | (((((((((((((((((((((((0) ^ (0))) & ((!(0xffff))))) as u32)) | (((((t1) & (((0xffff) as u32)))) & (((0xffff) as u32)))))) & ((((!(0xffff))) as u32)))) | (((((((((((((((0) ^ (0))) & ((!(0xffff))))) as u32)) | (((((t1) & (((0xffff) as u32)))) & (((0xffff) as u32)))))) & (((0xffff) as u32)))) >> (14))) & (((0xffff) as u32)))))).wrapping_add(((((t1) << (2))) & (0xffffffffu32))))) ^ (0x9630u32))).wrapping_sub(0x6553u32))) & (((0xffff) as u32)))) & (((0xffff) as u32)))))) & (((0xffff) as u32)))) >> (14))) & (((0xffff) as u32)))))).wrapping_add(((((((((((((((((((((((0) ^ (0))) & ((!(0xffff))))) as u32)) | (((((t1) & (((0xffff) as u32)))) & (((0xffff) as u32)))))) & ((((!(0xffff))) as u32)))) | (((((((((((((((0) ^ (0))) & ((!(0xffff))))) as u32)) | (((((t1) & (((0xffff) as u32)))) & (((0xffff) as u32)))))) & (((0xffff) as u32)))) >> (14))) & (((0xffff) as u32)))))).wrapping_add(((((t1) << (2))) & (0xffffffffu32))))) ^ (0x9630u32))).wrapping_sub(0x6553u32))) << (2))) & (0xffffffffu32))))) & (((0xffff) as u32)))); t2 = __v; __v });
    return ((((((((((((((((((((((((0) ^ (0))) & ((!(0xffff))))) as u32)) | (((((t1) & (((0xffff) as u32)))) & (((0xffff) as u32)))))) & ((((!(0xffff))) as u32)))) | (((((((((((((((0) ^ (0))) & ((!(0xffff))))) as u32)) | (((((t1) & (((0xffff) as u32)))) & (((0xffff) as u32)))))) & (((0xffff) as u32)))) >> (14))) & (((0xffff) as u32)))))).wrapping_add(((((t1) << (2))) & (0xffffffffu32))))) & (((0xffff) as u32)))) << (16))) & (0xffffffffu32))) | (t2))) as u32);
}

// // 0x00401ca0: generated2
pub unsafe fn Fn00401CA0(mut p0: *mut u8) -> f32 {
    let mut p0: usize = p0 as usize;
    let mut t1: f64 = 0.0;
    ({ let __v = (((leaf_rd_f32(((((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0x3c) as usize)))))) as usize))) as f64)); t1 = __v; __v });
    return ((((t1) as f32)) as f32);
}

// // 0x00404ec0: generated2
pub unsafe fn Fn00404EC0(mut p0: *mut u8) -> f32 {
    let mut p0: usize = p0 as usize;
    let mut t1: f64 = 0.0;
    ({ let __v = (((leaf_rd_f32(((((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0x8) as usize)))))) as usize))) as f64)); t1 = __v; __v });
    return ((((t1) as f32)) as f32);
}

// // 0x00405260: generated2
pub unsafe fn Fn00405260(mut p0: *mut u8, mut p1: *mut u8, mut p2: *mut u8) -> *mut u8 {
    let mut p0: usize = p0 as usize;
    let mut p1: usize = p1 as usize;
    let mut p2: usize = p2 as usize;
    let mut t1: f64 = 0.0;
    let mut t2: f64 = 0.0;
    let mut t3: f64 = 0.0;
    let mut t4: f64 = 0.0;
    let mut t5: f64 = 0.0;
    let mut t6: f64 = 0.0;
    ({ let __v = (((leaf_rd_f32(((((((((((((((p1) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0x8) as usize)))))) as usize))) as f64)); t1 = __v; __v });
    ({ let __v = (((((t1) + (((leaf_rd_f32(((((((((((((((p2) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0x8) as usize)))))) as usize))) as f64)))) as f64)); t2 = __v; __v });
    ({ let __v = (((leaf_rd_f32(((((((((((((((p1) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0x4) as usize)))))) as usize))) as f64)); t3 = __v; __v });
    ({ let __v = (((((t3) + (((leaf_rd_f32(((((((((((((((p2) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0x4) as usize)))))) as usize))) as f64)))) as f64)); t4 = __v; __v });
    ({ let __v = (((leaf_rd_f32(((((((((((((p1) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))))) as usize))) as f64)); t5 = __v; __v });
    ({ let __v = (((((t5) + (((leaf_rd_f32(((((((((((((p2) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))))) as usize))) as f64)))) as f64)); t6 = __v; __v });
    ({ let __a1 = ((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))))) as usize); let __v = (((t6) as f32)); leaf_wr_f32((__a1), (((t6) as f32)) as f32); __v });
    ({ let __a2 = ((((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0x4) as usize)))))) as usize); let __v = (((t4) as f32)); leaf_wr_f32((__a2), (((t4) as f32)) as f32); __v });
    ({ let __a3 = ((((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0x8) as usize)))))) as usize); let __v = (((t2) as f32)); leaf_wr_f32((__a3), (((t2) as f32)) as f32); __v });
    return (((p0)) as usize) as *mut u8;
}

// // 0x00405380: generated2
pub unsafe fn Fn00405380(mut p0: *mut u8) -> f32 {
    let mut p0: usize = p0 as usize;
    let mut t1: f64 = 0.0;
    ({ let __v = (((leaf_rd_f32(((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))))) as usize))) as f64)); t1 = __v; __v });
    return ((((t1) as f32)) as f32);
}

// // 0x00405490: generated2
pub unsafe fn Fn00405490(mut p0: *mut u8) -> f32 {
    let mut p0: usize = p0 as usize;
    let mut t1: f64 = 0.0;
    ({ let __v = (((leaf_rd_f32(((((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0x8) as usize)))))) as usize))) as f64)); t1 = __v; __v });
    return ((((t1) as f32)) as f32);
}

// // 0x00405ba0: generated2
pub unsafe fn Fn00405BA0(mut p0: *mut u8) -> f32 {
    let mut p0: usize = p0 as usize;
    let mut t1: f64 = 0.0;
    ({ let __v = (((leaf_rd_f32(((((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0x40) as usize)))))) as usize))) as f64)); t1 = __v; __v });
    return ((((t1) as f32)) as f32);
}

// // 0x00408730: generated2
pub unsafe fn Fn00408730(mut p0: *mut u8, mut p1: *mut u8) -> *mut u8 {
    let mut p0: usize = p0 as usize;
    let mut p1: usize = p1 as usize;
    let mut t1: f64 = 0.0;
    let mut t2: f64 = 0.0;
    let mut t3: f64 = 0.0;
    let mut t4: f64 = 0.0;
    let mut t5: f64 = 0.0;
    let mut t6: f64 = 0.0;
    ({ let __v = (((leaf_rd_f32(((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))))) as usize))) as f64)); t1 = __v; __v });
    ({ let __v = (((((t1) - (((leaf_rd_f32(((((((((((((p1) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))))) as usize))) as f64)))) as f64)); t2 = __v; __v });
    ({ let __a1 = ((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))))) as usize); let __v = (((t2) as f32)); leaf_wr_f32((__a1), (((t2) as f32)) as f32); __v });
    ({ let __v = (((leaf_rd_f32(((((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0x4) as usize)))))) as usize))) as f64)); t3 = __v; __v });
    ({ let __v = (((((t3) - (((leaf_rd_f32(((((((((((((((p1) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0x4) as usize)))))) as usize))) as f64)))) as f64)); t4 = __v; __v });
    ({ let __a2 = ((((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0x4) as usize)))))) as usize); let __v = (((t4) as f32)); leaf_wr_f32((__a2), (((t4) as f32)) as f32); __v });
    ({ let __v = (((leaf_rd_f32(((((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0x8) as usize)))))) as usize))) as f64)); t5 = __v; __v });
    ({ let __v = (((((t5) - (((leaf_rd_f32(((((((((((((((p1) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0x8) as usize)))))) as usize))) as f64)))) as f64)); t6 = __v; __v });
    ({ let __a3 = ((((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0x8) as usize)))))) as usize); let __v = (((t6) as f32)); leaf_wr_f32((__a3), (((t6) as f32)) as f32); __v });
    return (((p0)) as usize) as *mut u8;
}

// // 0x004087e0: generated2
pub unsafe fn Fn004087E0(mut p0: *mut u8, mut p1: *mut u8) -> *mut u8 {
    let mut p0: usize = p0 as usize;
    let mut p1: usize = p1 as usize;
    let mut t1: f64 = 0.0;
    let mut t2: f64 = 0.0;
    let mut t3: f64 = 0.0;
    let mut t4: f64 = 0.0;
    let mut t5: f64 = 0.0;
    let mut t6: f64 = 0.0;
    ({ let __v = (((leaf_rd_f32(((((((((((((p1) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))))) as usize))) as f64)); t1 = __v; __v });
    ({ let __v = (((((t1) + (((leaf_rd_f32(((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))))) as usize))) as f64)))) as f64)); t2 = __v; __v });
    ({ let __a1 = ((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))))) as usize); let __v = (((t2) as f32)); leaf_wr_f32((__a1), (((t2) as f32)) as f32); __v });
    ({ let __v = (((leaf_rd_f32(((((((((((((((p1) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0x4) as usize)))))) as usize))) as f64)); t3 = __v; __v });
    ({ let __v = (((((t3) + (((leaf_rd_f32(((((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0x4) as usize)))))) as usize))) as f64)))) as f64)); t4 = __v; __v });
    ({ let __a2 = ((((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0x4) as usize)))))) as usize); let __v = (((t4) as f32)); leaf_wr_f32((__a2), (((t4) as f32)) as f32); __v });
    ({ let __v = (((leaf_rd_f32(((((((((((((((p1) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0x8) as usize)))))) as usize))) as f64)); t5 = __v; __v });
    ({ let __v = (((((t5) + (((leaf_rd_f32(((((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0x8) as usize)))))) as usize))) as f64)))) as f64)); t6 = __v; __v });
    ({ let __a3 = ((((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0x8) as usize)))))) as usize); let __v = (((t6) as f32)); leaf_wr_f32((__a3), (((t6) as f32)) as f32); __v });
    return (((p0)) as usize) as *mut u8;
}

// // 0x00412e30: generated2
pub unsafe fn Fn00412E30(mut p0: *mut u8, mut p1: *mut u8, mut p2: *mut u8) -> *mut u8 {
    let mut p0: usize = p0 as usize;
    let mut p1: usize = p1 as usize;
    let mut p2: usize = p2 as usize;
    let mut t1: f64 = 0.0;
    let mut t2: f64 = 0.0;
    let mut t3: f64 = 0.0;
    let mut t4: f64 = 0.0;
    ({ let __v = (((leaf_rd_f32(((((((((((((((p2) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0x4) as usize)))))) as usize))) as f64)); t1 = __v; __v });
    ({ let __v = (((((t1) - (((leaf_rd_f32(((((((((((((((p1) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0x4) as usize)))))) as usize))) as f64)))) as f64)); t2 = __v; __v });
    ({ let __v = (((leaf_rd_f32(((((((((((((p2) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))))) as usize))) as f64)); t3 = __v; __v });
    ({ let __v = (((((t3) - (((leaf_rd_f32(((((((((((((p1) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))))) as usize))) as f64)))) as f64)); t4 = __v; __v });
    ({ let __a1 = ((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))))) as usize); let __v = (((t4) as f32)); leaf_wr_f32((__a1), (((t4) as f32)) as f32); __v });
    ({ let __a2 = ((((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0x4) as usize)))))) as usize); let __v = (((t2) as f32)); leaf_wr_f32((__a2), (((t2) as f32)) as f32); __v });
    return (((p0)) as usize) as *mut u8;
}

// // 0x00412e60: generated2
pub unsafe fn Fn00412E60(mut p0: *mut u8, mut p1: *mut u8, mut p2: *mut u8) -> *mut u8 {
    let mut p0: usize = p0 as usize;
    let mut p1: usize = p1 as usize;
    let mut p2: usize = p2 as usize;
    let mut t1: f64 = 0.0;
    let mut t2: f64 = 0.0;
    let mut t3: f64 = 0.0;
    let mut t4: f64 = 0.0;
    ({ let __v = (((leaf_rd_f32(((((((((((((((p1) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0x4) as usize)))))) as usize))) as f64)); t1 = __v; __v });
    ({ let __v = (((((t1) + (((leaf_rd_f32(((((((((((((((p2) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0x4) as usize)))))) as usize))) as f64)))) as f64)); t2 = __v; __v });
    ({ let __v = (((leaf_rd_f32(((((((((((((p1) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))))) as usize))) as f64)); t3 = __v; __v });
    ({ let __v = (((((t3) + (((leaf_rd_f32(((((((((((((p2) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))))) as usize))) as f64)))) as f64)); t4 = __v; __v });
    ({ let __a1 = ((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))))) as usize); let __v = (((t4) as f32)); leaf_wr_f32((__a1), (((t4) as f32)) as f32); __v });
    ({ let __a2 = ((((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0x4) as usize)))))) as usize); let __v = (((t2) as f32)); leaf_wr_f32((__a2), (((t2) as f32)) as f32); __v });
    return (((p0)) as usize) as *mut u8;
}

// // 0x00412f30: generated2
pub unsafe fn Fn00412F30(mut p0: *mut u8) -> f32 {
    let mut p0: usize = p0 as usize;
    let mut t1: f64 = 0.0;
    ({ let __v = (((leaf_rd_f32(((((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0x20) as usize)))))) as usize))) as f64)); t1 = __v; __v });
    return ((((t1) as f32)) as f32);
}

// // 0x00412f40: generated2
pub unsafe fn Fn00412F40(mut p0: *mut u8) -> f32 {
    let mut p0: usize = p0 as usize;
    let mut t1: f64 = 0.0;
    ({ let __v = (((leaf_rd_f32(((((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0x24) as usize)))))) as usize))) as f64)); t1 = __v; __v });
    return ((((t1) as f32)) as f32);
}

// // 0x00412f90: generated2
pub unsafe fn Fn00412F90(mut p0: *mut u8) -> f32 {
    let mut p0: usize = p0 as usize;
    let mut t1: f64 = 0.0;
    ({ let __v = (((leaf_rd_f32(((((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0x1c) as usize)))))) as usize))) as f64)); t1 = __v; __v });
    return ((((t1) as f32)) as f32);
}

// // 0x00412fb0: generated2
pub unsafe fn Fn00412FB0(mut p0: *mut u8) -> f32 {
    let mut p0: usize = p0 as usize;
    let mut t1: f64 = 0.0;
    let mut t2: f64 = 0.0;
    ({ let __v = (((leaf_rd_f32(((((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0x4c) as usize)))))) as usize))) as f64)); t1 = __v; __v });
    ({ let __v = (((((t1) * (((leaf_rd_f32(((((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0x3c) as usize)))))) as usize))) as f64)))) as f64)); t2 = __v; __v });
    return ((((t2) as f32)) as f32);
}

// // 0x00412fc0: generated2
pub unsafe fn Fn00412FC0(mut p0: *mut u8) -> f32 {
    let mut p0: usize = p0 as usize;
    let mut t1: f64 = 0.0;
    let mut t2: f64 = 0.0;
    ({ let __v = (((leaf_rd_f32(((((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0x50) as usize)))))) as usize))) as f64)); t1 = __v; __v });
    ({ let __v = (((((t1) * (((leaf_rd_f32(((((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0x40) as usize)))))) as usize))) as f64)))) as f64)); t2 = __v; __v });
    return ((((t2) as f32)) as f32);
}

// // 0x00412fd0: generated2
pub unsafe fn Fn00412FD0(mut p0: *mut u8) -> f32 {
    let mut p0: usize = p0 as usize;
    let mut t1: f64 = 0.0;
    ({ let __v = (((leaf_rd_f32(((((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0x8) as usize)))))) as usize))) as f64)); t1 = __v; __v });
    return ((((t1) as f32)) as f32);
}

// // 0x004130f0: generated2
pub unsafe fn Fn004130F0(mut p0: *mut u8) -> f32 {
    let mut p0: usize = p0 as usize;
    let mut t1: f64 = 0.0;
    ({ let __v = (((leaf_rd_f32(((((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0x4) as usize)))))) as usize))) as f64)); t1 = __v; __v });
    return ((((t1) as f32)) as f32);
}

// // 0x00413110: generated2
pub unsafe fn Fn00413110(mut p0: *mut u8) -> f32 {
    let mut p0: usize = p0 as usize;
    let mut t1: f64 = 0.0;
    ({ let __v = (((leaf_rd_f32(((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))))) as usize))) as f64)); t1 = __v; __v });
    return ((((t1) as f32)) as f32);
}

// // 0x00428d60: generated2
pub unsafe fn Fn00428D60(mut p0: *mut u8) -> f32 {
    let mut p0: usize = p0 as usize;
    let mut t1: f64 = 0.0;
    ({ let __v = (((leaf_rd_f32(((((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0x2c) as usize)))))) as usize))) as f64)); t1 = __v; __v });
    return ((((t1) as f32)) as f32);
}

// // 0x00428f20: generated2
pub unsafe fn Fn00428F20(mut p0: *mut u8) -> f32 {
    let mut p0: usize = p0 as usize;
    let mut t1: f64 = 0.0;
    ({ let __v = (((leaf_rd_f32(((((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0x34) as usize)))))) as usize))) as f64)); t1 = __v; __v });
    return ((((t1) as f32)) as f32);
}

// // 0x00441dd0: generated2
pub unsafe fn Fn00441DD0(mut p0: *mut u8, mut p1: *mut u8, mut p2: *mut u8) -> *mut u8 {
    let mut p0: usize = p0 as usize;
    let mut p1: usize = p1 as usize;
    let mut p2: usize = p2 as usize;
    let mut t1: f64 = 0.0;
    let mut t2: f64 = 0.0;
    let mut t3: f64 = 0.0;
    let mut t4: f64 = 0.0;
    ({ let __v = (((leaf_rd_f32(((((((((((((((p2) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0x4) as usize)))))) as usize))) as f64)); t1 = __v; __v });
    ({ let __v = (((((t1) - (((leaf_rd_f32(((((((((((((((p1) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0x4) as usize)))))) as usize))) as f64)))) as f64)); t2 = __v; __v });
    ({ let __v = (((leaf_rd_f32(((((((((((((p2) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))))) as usize))) as f64)); t3 = __v; __v });
    ({ let __v = (((((t3) - (((leaf_rd_f32(((((((((((((p1) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))))) as usize))) as f64)))) as f64)); t4 = __v; __v });
    ({ let __a1 = ((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))))) as usize); let __v = (((t4) as f32)); leaf_wr_f32((__a1), (((t4) as f32)) as f32); __v });
    ({ let __a2 = ((((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0x4) as usize)))))) as usize); let __v = (((t2) as f32)); leaf_wr_f32((__a2), (((t2) as f32)) as f32); __v });
    return (((p0)) as usize) as *mut u8;
}

// // 0x00441e00: generated2
pub unsafe fn Fn00441E00(mut p0: *mut u8, mut p1: *mut u8, mut p2: *mut u8) -> *mut u8 {
    let mut p0: usize = p0 as usize;
    let mut p1: usize = p1 as usize;
    let mut p2: usize = p2 as usize;
    let mut t1: f64 = 0.0;
    let mut t2: f64 = 0.0;
    let mut t3: f64 = 0.0;
    let mut t4: f64 = 0.0;
    ({ let __v = (((leaf_rd_f32(((((((((((((((p1) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0x4) as usize)))))) as usize))) as f64)); t1 = __v; __v });
    ({ let __v = (((((t1) + (((leaf_rd_f32(((((((((((((((p2) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0x4) as usize)))))) as usize))) as f64)))) as f64)); t2 = __v; __v });
    ({ let __v = (((leaf_rd_f32(((((((((((((p1) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))))) as usize))) as f64)); t3 = __v; __v });
    ({ let __v = (((((t3) + (((leaf_rd_f32(((((((((((((p2) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))))) as usize))) as f64)))) as f64)); t4 = __v; __v });
    ({ let __a1 = ((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))))) as usize); let __v = (((t4) as f32)); leaf_wr_f32((__a1), (((t4) as f32)) as f32); __v });
    ({ let __a2 = ((((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0x4) as usize)))))) as usize); let __v = (((t2) as f32)); leaf_wr_f32((__a2), (((t2) as f32)) as f32); __v });
    return (((p0)) as usize) as *mut u8;
}

// // 0x0044bff0: generated2
pub unsafe fn Fn0044BFF0(mut p0: *mut u8) -> f32 {
    let mut p0: usize = p0 as usize;
    let mut t1: u32 = 0;
    let mut t2: f64 = 0.0;
    ({ let __v = (leaf_rd_u32(((((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0xc) as usize)))))) as usize))); t1 = __v; __v });
    ({ let __v = (((leaf_rd_f32(((((((((t1) as usize)).wrapping_mul(((1) as usize)))))) as usize))) as f64)); t2 = __v; __v });
    return ((((t2) as f32)) as f32);
}

// // 0x00402050: generated2
pub unsafe fn Fn00402050(mut p0: *mut u8) -> *mut u8 {
    let mut p0: usize = p0 as usize;
    let mut t1: u32 = 0;
    let mut t2: u32 = 0;
    let mut t3: u32 = 0;
    ({ let __v = (leaf_rd_u32(((((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0x6c) as usize)))))) as usize))); t1 = __v; __v });
    ({ let __v = (((t1) & (0xfffffffeu32))); t2 = __v; __v });
    ({ let __a1 = ((((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0x6c) as usize)))))) as usize); let __v = (((t2) as u32)); leaf_wr_u32((__a1), (((t2) as u32)) as u32); __v });
    ({ let __a2 = ((((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0xb0) as usize)))))) as usize); let __v = (((leaf_rd_u32(((((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0xb0) as usize)))))) as usize))) & (0xfffffffeu32))); leaf_wr_u32((__a2), (((leaf_rd_u32(((((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0xb0) as usize)))))) as usize))) & (0xfffffffeu32))) as u32); __v });
    ({ let __a3 = ((((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0xfc) as usize)))))) as usize); let __v = (((leaf_rd_u32(((((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0xfc) as usize)))))) as usize))) & (0xfffffffeu32))); leaf_wr_u32((__a3), (((leaf_rd_u32(((((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0xfc) as usize)))))) as usize))) & (0xfffffffeu32))) as u32); __v });
    ({ let __a4 = ((((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0x128) as usize)))))) as usize); let __v = (((leaf_rd_u32(((((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0x128) as usize)))))) as usize))) & (0xfffffffeu32))); leaf_wr_u32((__a4), (((leaf_rd_u32(((((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0x128) as usize)))))) as usize))) & (0xfffffffeu32))) as u32); __v });
    ({ let __a5 = ((((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0x174) as usize)))))) as usize); let __v = (((leaf_rd_u32(((((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0x174) as usize)))))) as usize))) & (0xfffffffeu32))); leaf_wr_u32((__a5), (((leaf_rd_u32(((((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0x174) as usize)))))) as usize))) & (0xfffffffeu32))) as u32); __v });
    ({ let __a6 = ((((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0x1b0) as usize)))))) as usize); let __v = (((leaf_rd_u32(((((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0x1b0) as usize)))))) as usize))) & (0xfffffffeu32))); leaf_wr_u32((__a6), (((leaf_rd_u32(((((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0x1b0) as usize)))))) as usize))) & (0xfffffffeu32))) as u32); __v });
    ({ let __a7 = ((((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0x1fc) as usize)))))) as usize); let __v = (((leaf_rd_u32(((((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0x1fc) as usize)))))) as usize))) & (0xfffffffeu32))); leaf_wr_u32((__a7), (((leaf_rd_u32(((((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0x1fc) as usize)))))) as usize))) & (0xfffffffeu32))) as u32); __v });
    ({ let __a8 = ((((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0x228) as usize)))))) as usize); let __v = (((leaf_rd_u32(((((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0x228) as usize)))))) as usize))) & (0xfffffffeu32))); leaf_wr_u32((__a8), (((leaf_rd_u32(((((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0x228) as usize)))))) as usize))) & (0xfffffffeu32))) as u32); __v });
    ({ let __a9 = ((((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0x378) as usize)))))) as usize); let __v = (((leaf_rd_u32(((((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0x378) as usize)))))) as usize))) & (0xfffffffeu32))); leaf_wr_u32((__a9), (((leaf_rd_u32(((((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0x378) as usize)))))) as usize))) & (0xfffffffeu32))) as u32); __v });
    ({ let __v = (0xebu32); t3 = __v; __v });
    {
        let mut i: u32 = ((0) as u32);
        while (((i) < (0xebu32))) {
            ({ let __a10 = ((((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize))))).wrapping_add(((((i) as usize)).wrapping_mul(((4) as usize))))))) as usize); let __v = (((0xfffffffeu32) ^ (0xfffffffeu32))); leaf_wr_u32((__a10), (((0xfffffffeu32) ^ (0xfffffffeu32))) as u32); __v });
            ({ let __v = (((i).wrapping_add(((1i32) as u32)))); i = __v; __v });
        }
    }
    ({ let __a11 = ((((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0x384) as usize)))))) as usize); let __v = (((0xffffu32) as u16)); leaf_wr_u16((__a11), (((0xffffu32) as u16)) as u16); __v });
    return ((((((((p0) as usize)) as u32)) as usize)) as usize) as *mut u8;
}

// // 0x00404c60: generated2
pub unsafe fn Fn00404C60(mut p0: *mut u8, mut p1: *mut u8) -> *mut u8 {
    let mut p0: usize = p0 as usize;
    let mut p1: usize = p1 as usize;
    {
        let mut i: u32 = ((0) as u32);
        while (((i) < (0x7u32))) {
            ({ let __a1 = ((((((((((((((p1) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize))))).wrapping_add(((((i) as usize)).wrapping_mul(((4) as usize))))))) as usize); let __v = (leaf_rd_u32(((((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize))))).wrapping_add(((((i) as usize)).wrapping_mul(((4) as usize))))))) as usize))); leaf_wr_u32((__a1), (leaf_rd_u32(((((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize))))).wrapping_add(((((i) as usize)).wrapping_mul(((4) as usize))))))) as usize))) as u32); __v });
            ({ let __v = (((i).wrapping_add(((1i32) as u32)))); i = __v; __v });
        }
    }
    return (((p0)) as usize) as *mut u8;
}

// // 0x00405110: generated2
pub unsafe fn Fn00405110(mut p0: *mut u8, mut p1: *mut u8) -> u32 {
    let mut p0: usize = p0 as usize;
    let mut p1: usize = p1 as usize;
    let mut t1: u32 = 0;
    let mut t2: u32 = 0;
    let mut t3: u32 = 0;
    let mut t4: u32 = 0;
    ({ let __v = (leaf_rd_u32(((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))))) as usize))); t1 = __v; __v });
    ({ let __v = (((((((p1) as usize)) as u32)).wrapping_add(((0xc) as u32)))); t2 = __v; __v });
    ({ let __a1 = ((((((((t2) as usize)).wrapping_mul(((1) as usize)))))) as usize); let __v = (((t1) as u32)); leaf_wr_u32((__a1), (((t1) as u32)) as u32); __v });
    ({ let __v = (leaf_rd_u32(((((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0x4) as usize)))))) as usize))); t3 = __v; __v });
    ({ let __a2 = ((((((((((t2) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0x4) as usize)))))) as usize); let __v = (((t3) as u32)); leaf_wr_u32((__a2), (((t3) as u32)) as u32); __v });
    ({ let __v = (leaf_rd_u32(((((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0x8) as usize)))))) as usize))); t4 = __v; __v });
    ({ let __a3 = ((((((((((t2) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0x8) as usize)))))) as usize); let __v = (((t4) as u32)); leaf_wr_u32((__a3), (((t4) as u32)) as u32); __v });
    return ((t4) as u32);
}

// // 0x004055a0: generated2
pub unsafe fn Fn004055A0(mut p0: *mut u8) -> *mut u8 {
    let mut p0: usize = p0 as usize;
    ({ let __a1 = ((((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0x24) as usize)))))) as usize); let __v = (((leaf_rd_u32(((((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0x24) as usize)))))) as usize))) & (0xfffffffeu32))); leaf_wr_u32((__a1), (((leaf_rd_u32(((((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0x24) as usize)))))) as usize))) & (0xfffffffeu32))) as u32); __v });
    {
        let mut i: u32 = ((0) as u32);
        while (((i) < (0x12u32))) {
            ({ let __a2 = ((((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize))))).wrapping_add(((((i) as usize)).wrapping_mul(((4) as usize))))))) as usize); let __v = (((((0) ^ (0))) as u32)); leaf_wr_u32((__a2), (((((0) ^ (0))) as u32)) as u32); __v });
            ({ let __v = (((i).wrapping_add(((1i32) as u32)))); i = __v; __v });
        }
    }
    ({ let __a3 = ((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))))) as usize); let __v = (((leaf_rd_u32(((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))))) as usize))) | (0x2u32))); leaf_wr_u32((__a3), (((leaf_rd_u32(((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))))) as usize))) | (0x2u32))) as u32); __v });
    ({ let __a4 = ((((LEAF_GLOB((0x4776ec) as u32) as usize))) as usize); let __v = (((((((p0) as usize)) as u32)) as u32)); leaf_wr_u32((__a4), (((((((p0) as usize)) as u32)) as u32)) as u32); __v });
    return ((((((((p0) as usize)) as u32)) as usize)) as usize) as *mut u8;
}

// // 0x00405c80: generated2
pub unsafe fn Fn00405C80(mut p0: *mut u8) -> *mut u8 {
    let mut p0: usize = p0 as usize;
    let mut t1: u32 = 0;
    ({ let __v = (0x84u32); t1 = __v; __v });
    {
        let mut i: u32 = ((0) as u32);
        while (((i) < (0x84u32))) {
            ({ let __a1 = ((((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize))))).wrapping_add(((((i) as usize)).wrapping_mul(((4) as usize))))))) as usize); let __v = (((((0) ^ (0))) as u32)); leaf_wr_u32((__a1), (((((0) ^ (0))) as u32)) as u32); __v });
            ({ let __v = (((i).wrapping_add(((1i32) as u32)))); i = __v; __v });
        }
    }
    ({ let __a2 = ((((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0x204) as usize)))))) as usize); let __v = (((0xffffffffu32) as u32)); leaf_wr_u32((__a2), (((0xffffffffu32) as u32)) as u32); __v });
    return ((((((((p0) as usize)) as u32)) as usize)) as usize) as *mut u8;
}

// // 0x00409f10: generated2
pub unsafe fn Fn00409F10(mut p0: *mut u8) -> u32 {
    let mut p0: usize = p0 as usize;
    {
        let mut i: u32 = ((0) as u32);
        while (((i) < (0x873a8u32))) {
            ({ let __a1 = ((((((((((((((((p0) as usize)) as u32)).wrapping_add(0x14u32))) as usize)).wrapping_mul(((1) as usize))))).wrapping_add(((((i) as usize)).wrapping_mul(((4) as usize))))))) as usize); let __v = (((((0) ^ (0))) as u32)); leaf_wr_u32((__a1), (((((0) ^ (0))) as u32)) as u32); __v });
            ({ let __v = (((i).wrapping_add(((1i32) as u32)))); i = __v; __v });
        }
    }
    return ((((0) ^ (0))) as u32);
}

// // 0x00409f50: generated2
pub unsafe fn Fn00409F50(mut p0: *mut u8) -> *mut u8 {
    let mut p0: usize = p0 as usize;
    {
        let mut i: u32 = ((0) as u32);
        while (((i) < (0x10u32))) {
            ({ let __a1 = ((((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize))))).wrapping_add(((((i) as usize)).wrapping_mul(((4) as usize))))))) as usize); let __v = (((((0) ^ (0))) as u32)); leaf_wr_u32((__a1), (((((0) ^ (0))) as u32)) as u32); __v });
            ({ let __v = (((i).wrapping_add(((1i32) as u32)))); i = __v; __v });
        }
    }
    return ((((((((p0) as usize)) as u32)) as usize)) as usize) as *mut u8;
}

// // 0x0040c830: generated2
pub unsafe fn Fn0040C830(mut p0: *mut u8) -> *mut u8 {
    let mut p0: usize = p0 as usize;
    ({ let __a1 = ((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))))) as usize); let __v = (((0x46d0f0u32) as u32)); leaf_wr_u32((__a1), (((0x46d0f0u32) as u32)) as u32); __v });
    ({ let __a2 = ((((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0x1090) as usize)))))) as usize); let __v = (((((0) ^ (0))) as u32)); leaf_wr_u32((__a2), (((((0) ^ (0))) as u32)) as u32); __v });
    ({ let __a3 = ((((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0x1094) as usize)))))) as usize); let __v = (((((0) ^ (0))) as u32)); leaf_wr_u32((__a3), (((((0) ^ (0))) as u32)) as u32); __v });
    {
        let mut i: u32 = ((0) as u32);
        while (((i) < (0x426u32))) {
            ({ let __a4 = ((((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize))))).wrapping_add(((((i) as usize)).wrapping_mul(((4) as usize))))))) as usize); let __v = (((((0) ^ (0))) as u32)); leaf_wr_u32((__a4), (((((0) ^ (0))) as u32)) as u32); __v });
            ({ let __v = (((i).wrapping_add(((1i32) as u32)))); i = __v; __v });
        }
    }
    return ((((((((p0) as usize)) as u32)) as usize)) as usize) as *mut u8;
}

// // 0x0040cbd0: generated2
pub unsafe fn Fn0040CBD0(mut p0: *mut u8) -> u32 {
    let mut p0: usize = p0 as usize;
    {
        let mut i: u32 = ((0) as u32);
        while (((i) < (0xfu32))) {
            ({ let __a1 = ((((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize))))).wrapping_add(((((i) as usize)).wrapping_mul(((4) as usize))))))) as usize); let __v = (((((0) ^ (0))) as u32)); leaf_wr_u32((__a1), (((((0) ^ (0))) as u32)) as u32); __v });
            ({ let __v = (((i).wrapping_add(((1i32) as u32)))); i = __v; __v });
        }
    }
    ({ let __a2 = ((((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0x38) as usize)))))) as usize); let __v = (((0x42000000u32) as u32)); leaf_wr_u32((__a2), (((0x42000000u32) as u32)) as u32); __v });
    ({ let __a3 = ((((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0x34) as usize)))))) as usize); let __v = (((0x42000000u32) as u32)); leaf_wr_u32((__a3), (((0x42000000u32) as u32)) as u32); __v });
    return ((0x42000000u32) as u32);
}

// // 0x0040cbf0: generated2
pub unsafe fn Fn0040CBF0(mut p0: *mut u8) -> u32 {
    let mut p0: usize = p0 as usize;
    {
        let mut i: u32 = ((0) as u32);
        while (((i) < (((0) as u32)))) {
            ({ let __a1 = ((((((((((((((((p0) as usize)) as u32)).wrapping_add(0x4u32))) as usize)).wrapping_mul(((1) as usize))))).wrapping_add(((((i) as usize)).wrapping_mul(((4) as usize))))))) as usize); let __v = (((((0) ^ (0))) as u32)); leaf_wr_u32((__a1), (((((0) ^ (0))) as u32)) as u32); __v });
            ({ let __v = (((i).wrapping_add(((1i32) as u32)))); i = __v; __v });
        }
    }
    return ((((0) ^ (0))) as u32);
}

// // 0x0040cf30: generated2
pub unsafe fn Fn0040CF30(mut p0: *mut u8) -> *mut u8 {
    let mut p0: usize = p0 as usize;
    {
        let mut i: u32 = ((0) as u32);
        while (((i) < (0x77u32))) {
            ({ let __a1 = ((((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize))))).wrapping_add(((((i) as usize)).wrapping_mul(((4) as usize))))))) as usize); let __v = (((((0) ^ (0))) as u32)); leaf_wr_u32((__a1), (((((0) ^ (0))) as u32)) as u32); __v });
            ({ let __v = (((i).wrapping_add(((1i32) as u32)))); i = __v; __v });
        }
    }
    return ((((((((p0) as usize)) as u32)) as usize)) as usize) as *mut u8;
}

// // 0x0040cf40: generated2
pub unsafe fn Fn0040CF40(mut p0: *mut u8) -> *mut u8 {
    let mut p0: usize = p0 as usize;
    {
        let mut i: u32 = ((0) as u32);
        while (((i) < (0x7eu32))) {
            ({ let __a1 = ((((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize))))).wrapping_add(((((i) as usize)).wrapping_mul(((4) as usize))))))) as usize); let __v = (((((0) ^ (0))) as u32)); leaf_wr_u32((__a1), (((((0) ^ (0))) as u32)) as u32); __v });
            ({ let __v = (((i).wrapping_add(((1i32) as u32)))); i = __v; __v });
        }
    }
    ({ let __a2 = ((((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0x2c) as usize)))))) as usize); let __v = (((0x41000000u32) as u32)); leaf_wr_u32((__a2), (((0x41000000u32) as u32)) as u32); __v });
    return ((((((((p0) as usize)) as u32)) as usize)) as usize) as *mut u8;
}

// // 0x0040d260: generated2
pub unsafe fn Fn0040D260(mut p0: *mut u8) -> *mut u8 {
    let mut p0: usize = p0 as usize;
    ({ let __a1 = ((((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0x50) as usize)))))) as usize); let __v = (((leaf_rd_u32(((((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0x50) as usize)))))) as usize))) & (0xfffffffeu32))); leaf_wr_u32((__a1), (((leaf_rd_u32(((((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0x50) as usize)))))) as usize))) & (0xfffffffeu32))) as u32); __v });
    {
        let mut i: u32 = ((0) as u32);
        while (((i) < (0x1au32))) {
            ({ let __a2 = ((((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize))))).wrapping_add(((((i) as usize)).wrapping_mul(((4) as usize))))))) as usize); let __v = (((((0) ^ (0))) as u32)); leaf_wr_u32((__a2), (((((0) ^ (0))) as u32)) as u32); __v });
            ({ let __v = (((i).wrapping_add(((1i32) as u32)))); i = __v; __v });
        }
    }
    ({ let __a3 = ((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))))) as usize); let __v = (((leaf_rd_u32(((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))))) as usize))) | (0x2u32))); leaf_wr_u32((__a3), (((leaf_rd_u32(((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))))) as usize))) | (0x2u32))) as u32); __v });
    ({ let __a4 = ((((LEAF_GLOB((0x477704) as u32) as usize))) as usize); let __v = (((((((p0) as usize)) as u32)) as u32)); leaf_wr_u32((__a4), (((((((p0) as usize)) as u32)) as u32)) as u32); __v });
    return ((((((((p0) as usize)) as u32)) as usize)) as usize) as *mut u8;
}

// // 0x0040d3d0: generated2
pub unsafe fn Fn0040D3D0(mut p0: *mut u8) -> *mut u8 {
    let mut p0: usize = p0 as usize;
    ({ let __a1 = ((((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0x1090) as usize)))))) as usize); let __v = (((((0) ^ (0))) as u32)); leaf_wr_u32((__a1), (((((0) ^ (0))) as u32)) as u32); __v });
    ({ let __a2 = ((((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0x1094) as usize)))))) as usize); let __v = (((((0) ^ (0))) as u32)); leaf_wr_u32((__a2), (((((0) ^ (0))) as u32)) as u32); __v });
    {
        let mut i: u32 = ((0) as u32);
        while (((i) < (0x426u32))) {
            ({ let __a3 = ((((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize))))).wrapping_add(((((i) as usize)).wrapping_mul(((4) as usize))))))) as usize); let __v = (((((0) ^ (0))) as u32)); leaf_wr_u32((__a3), (((((0) ^ (0))) as u32)) as u32); __v });
            ({ let __v = (((i).wrapping_add(((1i32) as u32)))); i = __v; __v });
        }
    }
    ({ let __a4 = ((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))))) as usize); let __v = (((0x46d0b4u32) as u32)); leaf_wr_u32((__a4), (((0x46d0b4u32) as u32)) as u32); __v });
    return ((((((((p0) as usize)) as u32)) as usize)) as usize) as *mut u8;
}

// // 0x00413120: generated2
pub unsafe fn Fn00413120(mut p0: *mut u8, mut p1: *mut u8) -> u32 {
    let mut p0: usize = p0 as usize;
    let mut p1: usize = p1 as usize;
    let mut t1: u32 = 0;
    let mut t2: u32 = 0;
    let mut t3: u32 = 0;
    let mut t4: u32 = 0;
    ({ let __v = (leaf_rd_u32(((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))))) as usize))); t1 = __v; __v });
    ({ let __v = (((((((p1) as usize)) as u32)).wrapping_add(((0xc) as u32)))); t2 = __v; __v });
    ({ let __a1 = ((((((((t2) as usize)).wrapping_mul(((1) as usize)))))) as usize); let __v = (((t1) as u32)); leaf_wr_u32((__a1), (((t1) as u32)) as u32); __v });
    ({ let __v = (leaf_rd_u32(((((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0x4) as usize)))))) as usize))); t3 = __v; __v });
    ({ let __a2 = ((((((((((t2) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0x4) as usize)))))) as usize); let __v = (((t3) as u32)); leaf_wr_u32((__a2), (((t3) as u32)) as u32); __v });
    ({ let __v = (leaf_rd_u32(((((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0x8) as usize)))))) as usize))); t4 = __v; __v });
    ({ let __a3 = ((((((((((t2) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0x8) as usize)))))) as usize); let __v = (((t4) as u32)); leaf_wr_u32((__a3), (((t4) as u32)) as u32); __v });
    return ((t4) as u32);
}

// // 0x00413190: generated2
pub unsafe fn Fn00413190(mut p0: *mut u8, mut p1: u32) -> u32 {
    let mut p0: usize = p0 as usize;
    {
        let mut i: u32 = ((0) as u32);
        while (((i) < (((0xb) as u32)))) {
            return ((((0) ^ (0))) as u32);
            ({ let __v = (((i).wrapping_add(((1i32) as u32)))); i = __v; __v });
        }
    }
    unreachable!()
}

// // 0x004132a0: generated2
pub unsafe fn Fn004132A0(mut p0: *mut u8) -> *mut u8 {
    let mut p0: usize = p0 as usize;
    {
        let mut i: u32 = ((0) as u32);
        while (((i) < (0x23u32))) {
            ({ let __a1 = ((((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize))))).wrapping_add(((((i) as usize)).wrapping_mul(((4) as usize))))))) as usize); let __v = (((((0) ^ (0))) as u32)); leaf_wr_u32((__a1), (((((0) ^ (0))) as u32)) as u32); __v });
            ({ let __v = (((i).wrapping_add(((1i32) as u32)))); i = __v; __v });
        }
    }
    ({ let __a2 = ((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))))) as usize); let __v = (((leaf_rd_u32(((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))))) as usize))) | (0x2u32))); leaf_wr_u32((__a2), (((leaf_rd_u32(((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))))) as usize))) | (0x2u32))) as u32); __v });
    ({ let __a3 = ((((LEAF_GLOB((0x477708) as u32) as usize))) as usize); let __v = (((((((p0) as usize)) as u32)) as u32)); leaf_wr_u32((__a3), (((((((p0) as usize)) as u32)) as u32)) as u32); __v });
    return ((((((((p0) as usize)) as u32)) as usize)) as usize) as *mut u8;
}

// // 0x00418d00: generated2
pub unsafe fn Fn00418D00(mut p0: *mut u8) -> *mut u8 {
    let mut p0: usize = p0 as usize;
    {
        let mut i: u32 = ((0) as u32);
        while (((i) < (0x22u32))) {
            ({ let __a1 = ((((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize))))).wrapping_add(((((i) as usize)).wrapping_mul(((4) as usize))))))) as usize); let __v = (((((0) ^ (0))) as u32)); leaf_wr_u32((__a1), (((((0) ^ (0))) as u32)) as u32); __v });
            ({ let __v = (((i).wrapping_add(((1i32) as u32)))); i = __v; __v });
        }
    }
    ({ let __a2 = ((((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0x10) as usize)))))) as usize); let __v = (((((0) ^ (0))) as u32)); leaf_wr_u32((__a2), (((((0) ^ (0))) as u32)) as u32); __v });
    ({ let __a3 = ((((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0x14) as usize)))))) as usize); let __v = (((((0) ^ (0))) as u32)); leaf_wr_u32((__a3), (((((0) ^ (0))) as u32)) as u32); __v });
    ({ let __a4 = ((((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0xc) as usize)))))) as usize); let __v = (((((((p0) as usize)) as u32)) as u32)); leaf_wr_u32((__a4), (((((((p0) as usize)) as u32)) as u32)) as u32); __v });
    ({ let __a5 = ((((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0x84) as usize)))))) as usize); let __v = (((((((((0) ^ (0))) as u32)) | (0xffffffffu32))) as u32)); leaf_wr_u32((__a5), (((((((((0) ^ (0))) as u32)) | (0xffffffffu32))) as u32)) as u32); __v });
    ({ let __a6 = ((((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0x70) as usize)))))) as usize); let __v = (((((((((0) ^ (0))) as u32)) | (0xffffffffu32))) as u32)); leaf_wr_u32((__a6), (((((((((0) ^ (0))) as u32)) | (0xffffffffu32))) as u32)) as u32); __v });
    ({ let __a7 = ((((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0x6c) as usize)))))) as usize); let __v = (((0x12cu32) as u32)); leaf_wr_u32((__a7), (((0x12cu32) as u32)) as u32); __v });
    ({ let __a8 = ((((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0x7c) as usize)))))) as usize); let __v = (((0x3f800000u32) as u32)); leaf_wr_u32((__a8), (((0x3f800000u32) as u32)) as u32); __v });
    return ((((((((p0) as usize)) as u32)) as usize)) as usize) as *mut u8;
}

// // 0x0041acf0: generated2
pub unsafe fn Fn0041ACF0(mut p0: *mut u8) -> *mut u8 {
    let mut p0: usize = p0 as usize;
    let mut t1: u32 = 0;
    let mut t2: u32 = 0;
    let mut t3: u32 = 0;
    ({ let __v = (leaf_rd_u32(((((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0x6c) as usize)))))) as usize))); t1 = __v; __v });
    ({ let __a1 = ((((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0x6c) as usize)))))) as usize); let __v = (((((t1) & (0xfffffffeu32))) as u32)); leaf_wr_u32((__a1), (((((t1) & (0xfffffffeu32))) as u32)) as u32); __v });
    ({ let __a2 = ((((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0xb0) as usize)))))) as usize); let __v = (((leaf_rd_u32(((((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0xb0) as usize)))))) as usize))) & (0xfffffffeu32))); leaf_wr_u32((__a2), (((leaf_rd_u32(((((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0xb0) as usize)))))) as usize))) & (0xfffffffeu32))) as u32); __v });
    ({ let __a3 = ((((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0xfc) as usize)))))) as usize); let __v = (((leaf_rd_u32(((((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0xfc) as usize)))))) as usize))) & (0xfffffffeu32))); leaf_wr_u32((__a3), (((leaf_rd_u32(((((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0xfc) as usize)))))) as usize))) & (0xfffffffeu32))) as u32); __v });
    ({ let __a4 = ((((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0x128) as usize)))))) as usize); let __v = (((leaf_rd_u32(((((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0x128) as usize)))))) as usize))) & (0xfffffffeu32))); leaf_wr_u32((__a4), (((leaf_rd_u32(((((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0x128) as usize)))))) as usize))) & (0xfffffffeu32))) as u32); __v });
    ({ let __a5 = ((((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0x174) as usize)))))) as usize); let __v = (((leaf_rd_u32(((((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0x174) as usize)))))) as usize))) & (0xfffffffeu32))); leaf_wr_u32((__a5), (((leaf_rd_u32(((((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0x174) as usize)))))) as usize))) & (0xfffffffeu32))) as u32); __v });
    ({ let __a6 = ((((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0x1b0) as usize)))))) as usize); let __v = (((leaf_rd_u32(((((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0x1b0) as usize)))))) as usize))) & (0xfffffffeu32))); leaf_wr_u32((__a6), (((leaf_rd_u32(((((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0x1b0) as usize)))))) as usize))) & (0xfffffffeu32))) as u32); __v });
    ({ let __a7 = ((((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0x1fc) as usize)))))) as usize); let __v = (((leaf_rd_u32(((((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0x1fc) as usize)))))) as usize))) & (0xfffffffeu32))); leaf_wr_u32((__a7), (((leaf_rd_u32(((((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0x1fc) as usize)))))) as usize))) & (0xfffffffeu32))) as u32); __v });
    ({ let __a8 = ((((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0x228) as usize)))))) as usize); let __v = (((leaf_rd_u32(((((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0x228) as usize)))))) as usize))) & (0xfffffffeu32))); leaf_wr_u32((__a8), (((leaf_rd_u32(((((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0x228) as usize)))))) as usize))) & (0xfffffffeu32))) as u32); __v });
    ({ let __a9 = ((((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0x378) as usize)))))) as usize); let __v = (((leaf_rd_u32(((((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0x378) as usize)))))) as usize))) & (0xfffffffeu32))); leaf_wr_u32((__a9), (((leaf_rd_u32(((((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0x378) as usize)))))) as usize))) & (0xfffffffeu32))) as u32); __v });
    ({ let __v = (0xebu32); t2 = __v; __v });
    {
        let mut i: u32 = ((0) as u32);
        while (((i) < (0xebu32))) {
            ({ let __a10 = ((((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize))))).wrapping_add(((((i) as usize)).wrapping_mul(((4) as usize))))))) as usize); let __v = (((((t1) & (0xfffffffeu32))) ^ (((t1) & (0xfffffffeu32))))); leaf_wr_u32((__a10), (((((t1) & (0xfffffffeu32))) ^ (((t1) & (0xfffffffeu32))))) as u32); __v });
            ({ let __v = (((i).wrapping_add(((1i32) as u32)))); i = __v; __v });
        }
    }
    ({ let __a11 = ((((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0x384) as usize)))))) as usize); let __v = (((0xffffu32) as u16)); leaf_wr_u16((__a11), (((0xffffu32) as u16)) as u16); __v });
    ({ let __v = (leaf_rd_u32(((((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0x3d8) as usize)))))) as usize))); t3 = __v; __v });
    ({ let __a12 = ((((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0x3d8) as usize)))))) as usize); let __v = (((((t3) & (0xfffffffeu32))) as u32)); leaf_wr_u32((__a12), (((((t3) & (0xfffffffeu32))) as u32)) as u32); __v });
    return ((((((((p0) as usize)) as u32)) as usize)) as usize) as *mut u8;
}

// // 0x0041c0a0: generated2
pub unsafe fn Fn0041C0A0(mut p0: *mut u8, mut p1: *mut u8) -> *mut u8 {
    let mut p0: usize = p0 as usize;
    let mut p1: usize = p1 as usize;
    {
        let mut i: u32 = ((0) as u32);
        while (((i) < (0x77u32))) {
            ({ let __a1 = ((((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize))))).wrapping_add(((((i) as usize)).wrapping_mul(((4) as usize))))))) as usize); let __v = (leaf_rd_u32(((((((((((((((p1) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize))))).wrapping_add(((((i) as usize)).wrapping_mul(((4) as usize))))))) as usize))); leaf_wr_u32((__a1), (leaf_rd_u32(((((((((((((((p1) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize))))).wrapping_add(((((i) as usize)).wrapping_mul(((4) as usize))))))) as usize))) as u32); __v });
            ({ let __v = (((i).wrapping_add(((1i32) as u32)))); i = __v; __v });
        }
    }
    return (((p0)) as usize) as *mut u8;
}

// // 0x004220e0: generated2
pub unsafe fn Fn004220E0(mut p0: *mut u8) -> *mut u8 {
    let mut p0: usize = p0 as usize;
    let mut t1: u32 = 0;
    ({ let __v = (leaf_rd_u32(((((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0x20) as usize)))))) as usize))); t1 = __v; __v });
    ({ let __a1 = ((((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0x20) as usize)))))) as usize); let __v = (((((t1) & (0xfffffffeu32))) as u32)); leaf_wr_u32((__a1), (((((t1) & (0xfffffffeu32))) as u32)) as u32); __v });
    ({ let __a2 = ((((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0xb0) as usize)))))) as usize); let __v = (((((0) ^ (0))) as u32)); leaf_wr_u32((__a2), (((((0) ^ (0))) as u32)) as u32); __v });
    ({ let __a3 = ((((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0x24) as usize)))))) as usize); let __v = (((((0) ^ (0))) as u32)); leaf_wr_u32((__a3), (((((0) ^ (0))) as u32)) as u32); __v });
    ({ let __a4 = ((((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0xf8) as usize)))))) as usize); let __v = (((((0) ^ (0))) as u32)); leaf_wr_u32((__a4), (((((0) ^ (0))) as u32)) as u32); __v });
    ({ let __a5 = ((((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0xf4) as usize)))))) as usize); let __v = (((0x1u32) as u32)); leaf_wr_u32((__a5), (((0x1u32) as u32)) as u32); __v });
    ({ let __a6 = ((((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0x2c) as usize)))))) as usize); let __v = (((0x3e7u32) as u32)); leaf_wr_u32((__a6), (((0x3e7u32) as u32)) as u32); __v });
    ({ let __a7 = ((((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0x104) as usize)))))) as usize); let __v = (((0x3e7u32) as u32)); leaf_wr_u32((__a7), (((0x3e7u32) as u32)) as u32); __v });
    ({ let __a8 = ((((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0x188) as usize)))))) as usize); let __v = (((((0) ^ (0))) as u32)); leaf_wr_u32((__a8), (((((0) ^ (0))) as u32)) as u32); __v });
    ({ let __a9 = ((((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0xfc) as usize)))))) as usize); let __v = (((((0) ^ (0))) as u32)); leaf_wr_u32((__a9), (((((0) ^ (0))) as u32)) as u32); __v });
    ({ let __a10 = ((((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0x1d0) as usize)))))) as usize); let __v = (((((0) ^ (0))) as u32)); leaf_wr_u32((__a10), (((((0) ^ (0))) as u32)) as u32); __v });
    ({ let __a11 = ((((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0x1cc) as usize)))))) as usize); let __v = (((0x1u32) as u32)); leaf_wr_u32((__a11), (((0x1u32) as u32)) as u32); __v });
    {
        let mut i: u32 = ((0) as u32);
        while (((i) < (0xb2u32))) {
            ({ let __a12 = ((((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize))))).wrapping_add(((((i) as usize)).wrapping_mul(((4) as usize))))))) as usize); let __v = (((((0) ^ (0))) as u32)); leaf_wr_u32((__a12), (((((0) ^ (0))) as u32)) as u32); __v });
            ({ let __v = (((i).wrapping_add(((1i32) as u32)))); i = __v; __v });
        }
    }
    ({ let __a13 = ((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))))) as usize); let __v = (((leaf_rd_u32(((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))))) as usize))) | (0x2u32))); leaf_wr_u32((__a13), (((leaf_rd_u32(((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))))) as usize))) | (0x2u32))) as u32); __v });
    ({ let __a14 = ((((LEAF_GLOB((0x477830) as u32) as usize))) as usize); let __v = (((((((p0) as usize)) as u32)) as u32)); leaf_wr_u32((__a14), (((((((p0) as usize)) as u32)) as u32)) as u32); __v });
    return ((((((((p0) as usize)) as u32)) as usize)) as usize) as *mut u8;
}

// // 0x0042a9e0: generated2
pub unsafe fn Fn0042A9E0(mut p0: *mut u8) -> *mut u8 {
    let mut p0: usize = p0 as usize;
    {
        let mut i: u32 = ((0) as u32);
        while (((i) < (0x71u32))) {
            ({ let __a1 = ((((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize))))).wrapping_add(((((i) as usize)).wrapping_mul(((4) as usize))))))) as usize); let __v = (((((0) ^ (0))) as u32)); leaf_wr_u32((__a1), (((((0) ^ (0))) as u32)) as u32); __v });
            ({ let __v = (((i).wrapping_add(((1i32) as u32)))); i = __v; __v });
        }
    }
    return ((((((((p0) as usize)) as u32)) as usize)) as usize) as *mut u8;
}

// // 0x0042aae0: generated2
pub unsafe fn Fn0042AAE0(mut p0: *mut u8) -> *mut u8 {
    let mut p0: usize = p0 as usize;
    {
        let mut i: u32 = ((0) as u32);
        while (((i) < (0x18a1u32))) {
            ({ let __a1 = ((((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize))))).wrapping_add(((((i) as usize)).wrapping_mul(((4) as usize))))))) as usize); let __v = (((((0) ^ (0))) as u32)); leaf_wr_u32((__a1), (((((0) ^ (0))) as u32)) as u32); __v });
            ({ let __v = (((i).wrapping_add(((1i32) as u32)))); i = __v; __v });
        }
    }
    ({ let __a2 = ((((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0x6274) as usize)))))) as usize); let __v = ((((((((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0x5464) as usize))))) as usize)) as u32)) as u32)); leaf_wr_u32((__a2), ((((((((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0x5464) as usize))))) as usize)) as u32)) as u32)) as u32); __v });
    ({ let __a3 = ((((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0x5460) as usize)))))) as usize); let __v = (((((((p0) as usize)) as u32)) as u32)); leaf_wr_u32((__a3), (((((((p0) as usize)) as u32)) as u32)) as u32); __v });
    ({ let __a4 = ((((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0x627c) as usize)))))) as usize); let __v = ((((((((((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0x5464) as usize))))) as usize)) as u32)) ^ ((((((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0x5464) as usize))))) as usize)) as u32)))) as u32)); leaf_wr_u32((__a4), ((((((((((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0x5464) as usize))))) as usize)) as u32)) ^ ((((((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0x5464) as usize))))) as usize)) as u32)))) as u32)) as u32); __v });
    ({ let __a5 = ((((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0x6280) as usize)))))) as usize); let __v = ((((((((((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0x5464) as usize))))) as usize)) as u32)) ^ ((((((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0x5464) as usize))))) as usize)) as u32)))) as u32)); leaf_wr_u32((__a5), ((((((((((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0x5464) as usize))))) as usize)) as u32)) ^ ((((((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0x5464) as usize))))) as usize)) as u32)))) as u32)) as u32); __v });
    ({ let __a6 = ((((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0x6278) as usize)))))) as usize); let __v = (((((((p0) as usize)) as u32)) as u32)); leaf_wr_u32((__a6), (((((((p0) as usize)) as u32)) as u32)) as u32); __v });
    return ((((((((p0) as usize)) as u32)) as usize)) as usize) as *mut u8;
}

// // 0x004388f0: generated2
pub unsafe fn Fn004388F0(mut p0: *mut u8) -> *mut u8 {
    let mut p0: usize = p0 as usize;
    {
        let mut i: u32 = ((0) as u32);
        while (((i) < (0x2801u32))) {
            ({ let __a1 = ((((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize))))).wrapping_add(((((i) as usize)).wrapping_mul(((4) as usize))))))) as usize); let __v = (((((0) ^ (0))) as u32)); leaf_wr_u32((__a1), (((((0) ^ (0))) as u32)) as u32); __v });
            ({ let __v = (((i).wrapping_add(((1i32) as u32)))); i = __v; __v });
        }
    }
    ({ let __a2 = ((((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0xa000) as usize)))))) as usize); let __v = (((((0) ^ (0))) as u32)); leaf_wr_u32((__a2), (((((0) ^ (0))) as u32)) as u32); __v });
    return ((((((((p0) as usize)) as u32)) as usize)) as usize) as *mut u8;
}

// // 0x004389a0: generated2
pub unsafe fn Fn004389A0(mut p0: *mut u8) -> *mut u8 {
    let mut p0: usize = p0 as usize;
    {
        let mut i: u32 = ((0) as u32);
        while (((i) < (0x16u32))) {
            ({ let __a1 = ((((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize))))).wrapping_add(((((i) as usize)).wrapping_mul(((4) as usize))))))) as usize); let __v = (((((0) ^ (0))) as u32)); leaf_wr_u32((__a1), (((((0) ^ (0))) as u32)) as u32); __v });
            ({ let __v = (((i).wrapping_add(((1i32) as u32)))); i = __v; __v });
        }
    }
    return ((((((((p0) as usize)) as u32)) as usize)) as usize) as *mut u8;
}

// // 0x0043bc20: generated2
pub unsafe fn Fn0043BC20(mut p0: *mut u8) -> *mut u8 {
    let mut p0: usize = p0 as usize;
    ({ let __a1 = ((((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0x40) as usize)))))) as usize); let __v = (((leaf_rd_u32(((((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0x40) as usize)))))) as usize))) & (0xfffffffeu32))); leaf_wr_u32((__a1), (((leaf_rd_u32(((((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0x40) as usize)))))) as usize))) & (0xfffffffeu32))) as u32); __v });
    {
        let mut i: u32 = ((0) as u32);
        while (((i) < (0x11u32))) {
            ({ let __a2 = ((((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize))))).wrapping_add(((((i) as usize)).wrapping_mul(((4) as usize))))))) as usize); let __v = (((((0) ^ (0))) as u32)); leaf_wr_u32((__a2), (((((0) ^ (0))) as u32)) as u32); __v });
            ({ let __v = (((i).wrapping_add(((1i32) as u32)))); i = __v; __v });
        }
    }
    ({ let __a3 = ((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))))) as usize); let __v = (((leaf_rd_u32(((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))))) as usize))) | (0x2u32))); leaf_wr_u32((__a3), (((leaf_rd_u32(((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))))) as usize))) | (0x2u32))) as u32); __v });
    return ((((((((p0) as usize)) as u32)) as usize)) as usize) as *mut u8;
}

// // 0x0043e580: generated2
pub unsafe fn Fn0043E580(mut p0: *mut u8) -> *mut u8 {
    let mut p0: usize = p0 as usize;
    {
        let mut i: u32 = ((0) as u32);
        while (((i) < (0x14b4u32))) {
            ({ let __a1 = ((((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize))))).wrapping_add(((((i) as usize)).wrapping_mul(((4) as usize))))))) as usize); let __v = (((((0) ^ (0))) as u32)); leaf_wr_u32((__a1), (((((0) ^ (0))) as u32)) as u32); __v });
            ({ let __v = (((i).wrapping_add(((1i32) as u32)))); i = __v; __v });
        }
    }
    {
        let mut i: u32 = ((0) as u32);
        while (((i) < (0x80u32))) {
            ({ let __a2 = (((((((((((((((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0x408) as usize))))) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize))))).wrapping_add(((((i) as usize)).wrapping_mul(((4) as usize))))))) as usize); let __v = (((((((0) ^ (0))) as u32)) | (0xffffffffu32))); leaf_wr_u32((__a2), (((((((0) ^ (0))) as u32)) | (0xffffffffu32))) as u32); __v });
            ({ let __v = (((i).wrapping_add(((1i32) as u32)))); i = __v; __v });
        }
    }
    return ((((((((p0) as usize)) as u32)) as usize)) as usize) as *mut u8;
}

// // 0x004421c0: generated2
pub unsafe fn Fn004421C0(mut p0: *mut u8, mut p1: *mut u8) -> u32 {
    let mut p0: usize = p0 as usize;
    let mut p1: usize = p1 as usize;
    let mut t1: u32 = 0;
    let mut t2: u32 = 0;
    let mut t3: u32 = 0;
    let mut t4: u32 = 0;
    ({ let __v = (leaf_rd_u32(((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))))) as usize))); t1 = __v; __v });
    ({ let __v = (((((((p1) as usize)) as u32)).wrapping_add(((0xc) as u32)))); t2 = __v; __v });
    ({ let __a1 = ((((((((t2) as usize)).wrapping_mul(((1) as usize)))))) as usize); let __v = (((t1) as u32)); leaf_wr_u32((__a1), (((t1) as u32)) as u32); __v });
    ({ let __v = (leaf_rd_u32(((((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0x4) as usize)))))) as usize))); t3 = __v; __v });
    ({ let __a2 = ((((((((((t2) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0x4) as usize)))))) as usize); let __v = (((t3) as u32)); leaf_wr_u32((__a2), (((t3) as u32)) as u32); __v });
    ({ let __v = (leaf_rd_u32(((((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0x8) as usize)))))) as usize))); t4 = __v; __v });
    ({ let __a3 = ((((((((((t2) as usize)).wrapping_mul(((1) as usize)))).wrapping_add(((0x8) as usize)))))) as usize); let __v = (((t4) as u32)); leaf_wr_u32((__a3), (((t4) as u32)) as u32); __v });
    return ((t4) as u32);
}

// // 0x00449a30: generated2
pub unsafe fn Fn00449A30(mut p0: *mut u8) -> *mut u8 {
    let mut p0: usize = p0 as usize;
    {
        let mut i: u32 = ((0) as u32);
        while (((i) < (0x4cu32))) {
            ({ let __a1 = ((((((((((((((p0) as usize)) as u32)) as usize)).wrapping_mul(((1) as usize))))).wrapping_add(((((i) as usize)).wrapping_mul(((4) as usize))))))) as usize); let __v = (((((0) ^ (0))) as u32)); leaf_wr_u32((__a1), (((((0) ^ (0))) as u32)) as u32); __v });
            ({ let __v = (((i).wrapping_add(((1i32) as u32)))); i = __v; __v });
        }
    }
    return ((((((((p0) as usize)) as u32)) as usize)) as usize) as *mut u8;
}

// // 0x0040ba80: ghidra (inventoried as th10::Ending::OnDraw)
pub unsafe fn Fn0040BA80() -> u32 {
    return ((1) as u32);
}

// // 0x0041feb0: ghidra (inventoried as FUN_0041FEB0)
pub unsafe fn Fn0041FEB0(mut p0: *mut u8) -> u32 {
    let mut p0: usize = p0 as usize;
    let mut p0_: u32 = ((((p0) as usize)) as u32);
    let mut puVar1: u32 = 0;
    let mut iVar2: i32 = 0;
    ({ let __v = (((leaf_rd_u32(((((LEAF_GLOB((0x4776e0u32) as u32) as usize))) as usize))) as i32)); iVar2 = __v; __v });
    if (((((leaf_rd_u32((((((((p0_) as u32)) as usize))) as usize))) & (((2) as u32)))) != (((0) as u32)))) {
        ({ let __v = (((leaf_rd_u32((((((((((leaf_rd_u32(((((LEAF_GLOB((0x4776e0u32) as u32) as usize))) as usize))).wrapping_add(((0xc) as u32)))) as u32)) as usize))) as usize))).wrapping_add(((4) as u32)))); puVar1 = __v; __v });
        ({ let __a1 = (((((((puVar1) as u32)) as usize))) as usize); let __v = (((leaf_rd_u32((((((((puVar1) as u32)) as usize))) as usize))) | (((2) as u32)))); leaf_wr_u32((__a1), (((leaf_rd_u32((((((((puVar1) as u32)) as usize))) as usize))) | (((2) as u32)))) as u32); __v });
        ({ let __v = (((leaf_rd_u32((((((((((iVar2).wrapping_add(0x10))) as u32)) as usize))) as usize))).wrapping_add(((4) as u32)))); puVar1 = __v; __v });
        ({ let __a2 = (((((((puVar1) as u32)) as usize))) as usize); let __v = (((leaf_rd_u32((((((((puVar1) as u32)) as usize))) as usize))) | (((2) as u32)))); leaf_wr_u32((__a2), (((leaf_rd_u32((((((((puVar1) as u32)) as usize))) as usize))) | (((2) as u32)))) as u32); __v });
        ({ let __v = (((leaf_rd_u32((((((((((iVar2).wrapping_add(0x89a8))) as u32)) as usize))) as usize))).wrapping_add(((4) as u32)))); puVar1 = __v; __v });
        ({ let __a3 = (((((((puVar1) as u32)) as usize))) as usize); let __v = (((leaf_rd_u32((((((((puVar1) as u32)) as usize))) as usize))) | (((2) as u32)))); leaf_wr_u32((__a3), (((leaf_rd_u32((((((((puVar1) as u32)) as usize))) as usize))) | (((2) as u32)))) as u32); __v });
        ({ let __a4 = ((((LEAF_GLOB((0x491ff4u32) as u32) as usize))) as usize); let __v = (((leaf_rd_u32(((((LEAF_GLOB((0x491ff4u32) as u32) as usize))) as usize))) & (0xffffefffu32))); leaf_wr_u32((__a4), (((leaf_rd_u32(((((LEAF_GLOB((0x491ff4u32) as u32) as usize))) as usize))) & (0xffffefffu32))) as u32); __v });
        ({ let __a5 = ((((LEAF_GLOB((0x491fb8u32) as u32) as usize))) as usize); let __v = (((4) as u32)); leaf_wr_u32((__a5), (((4) as u32)) as u32); __v });
        ({ let __a6 = (((((((p0_) as u32)) as usize))) as usize); let __v = (((leaf_rd_u32((((((((p0_) as u32)) as usize))) as usize))) & (0xfffffffdu32))); leaf_wr_u32((__a6), (((leaf_rd_u32((((((((p0_) as u32)) as usize))) as usize))) & (0xfffffffdu32))) as u32); __v });
    }
    return ((1) as u32);
}

// // 0x004246c0: ghidra (inventoried as FUN_004246C0)
pub unsafe fn Fn004246C0(mut p0: *mut u8) {
    let mut p0: usize = p0 as usize;
    let mut p0_: u32 = ((((p0) as usize)) as u32);
    let mut puVar1: u32 = 0;
    let mut iVar2: i32 = 0;
    let mut puVar3: u32 = 0;
    ({ let __a1 = (((((((((p0_).wrapping_add(((0x80) as u32)))) as u32)) as usize))) as usize); let __v = (((leaf_rd_u32((((((((((p0_).wrapping_add(((0x80) as u32)))) as u32)) as usize))) as usize))) & (0xfffffffeu32))); leaf_wr_u32((__a1), (((leaf_rd_u32((((((((((p0_).wrapping_add(((0x80) as u32)))) as u32)) as usize))) as usize))) & (0xfffffffeu32))) as u32); __v });
    ({ let __a2 = (((((((((p0_).wrapping_add(((0xc4) as u32)))) as u32)) as usize))) as usize); let __v = (((leaf_rd_u32((((((((((p0_).wrapping_add(((0xc4) as u32)))) as u32)) as usize))) as usize))) & (0xfffffffeu32))); leaf_wr_u32((__a2), (((leaf_rd_u32((((((((((p0_).wrapping_add(((0xc4) as u32)))) as u32)) as usize))) as usize))) & (0xfffffffeu32))) as u32); __v });
    ({ let __a3 = (((((((((p0_).wrapping_add(((0x110) as u32)))) as u32)) as usize))) as usize); let __v = (((leaf_rd_u32((((((((((p0_).wrapping_add(((0x110) as u32)))) as u32)) as usize))) as usize))) & (0xfffffffeu32))); leaf_wr_u32((__a3), (((leaf_rd_u32((((((((((p0_).wrapping_add(((0x110) as u32)))) as u32)) as usize))) as usize))) & (0xfffffffeu32))) as u32); __v });
    ({ let __a4 = (((((((((p0_).wrapping_add(((0x13c) as u32)))) as u32)) as usize))) as usize); let __v = (((leaf_rd_u32((((((((((p0_).wrapping_add(((0x13c) as u32)))) as u32)) as usize))) as usize))) & (0xfffffffeu32))); leaf_wr_u32((__a4), (((leaf_rd_u32((((((((((p0_).wrapping_add(((0x13c) as u32)))) as u32)) as usize))) as usize))) & (0xfffffffeu32))) as u32); __v });
    ({ let __a5 = (((((((((p0_).wrapping_add(((0x188) as u32)))) as u32)) as usize))) as usize); let __v = (((leaf_rd_u32((((((((((p0_).wrapping_add(((0x188) as u32)))) as u32)) as usize))) as usize))) & (0xfffffffeu32))); leaf_wr_u32((__a5), (((leaf_rd_u32((((((((((p0_).wrapping_add(((0x188) as u32)))) as u32)) as usize))) as usize))) & (0xfffffffeu32))) as u32); __v });
    ({ let __a6 = (((((((((p0_).wrapping_add(((0x1c4) as u32)))) as u32)) as usize))) as usize); let __v = (((leaf_rd_u32((((((((((p0_).wrapping_add(((0x1c4) as u32)))) as u32)) as usize))) as usize))) & (0xfffffffeu32))); leaf_wr_u32((__a6), (((leaf_rd_u32((((((((((p0_).wrapping_add(((0x1c4) as u32)))) as u32)) as usize))) as usize))) & (0xfffffffeu32))) as u32); __v });
    ({ let __a7 = (((((((((p0_).wrapping_add(((0x210) as u32)))) as u32)) as usize))) as usize); let __v = (((leaf_rd_u32((((((((((p0_).wrapping_add(((0x210) as u32)))) as u32)) as usize))) as usize))) & (0xfffffffeu32))); leaf_wr_u32((__a7), (((leaf_rd_u32((((((((((p0_).wrapping_add(((0x210) as u32)))) as u32)) as usize))) as usize))) & (0xfffffffeu32))) as u32); __v });
    ({ let __a8 = (((((((((p0_).wrapping_add(((0x23c) as u32)))) as u32)) as usize))) as usize); let __v = (((leaf_rd_u32((((((((((p0_).wrapping_add(((0x23c) as u32)))) as u32)) as usize))) as usize))) & (0xfffffffeu32))); leaf_wr_u32((__a8), (((leaf_rd_u32((((((((((p0_).wrapping_add(((0x23c) as u32)))) as u32)) as usize))) as usize))) & (0xfffffffeu32))) as u32); __v });
    ({ let __a9 = (((((((((p0_).wrapping_add(((0x38c) as u32)))) as u32)) as usize))) as usize); let __v = (((leaf_rd_u32((((((((((p0_).wrapping_add(((0x38c) as u32)))) as u32)) as usize))) as usize))) & (0xfffffffeu32))); leaf_wr_u32((__a9), (((leaf_rd_u32((((((((((p0_).wrapping_add(((0x38c) as u32)))) as u32)) as usize))) as usize))) & (0xfffffffeu32))) as u32); __v });
    ({ let __v = (((p0_).wrapping_add(((0x14) as u32)))); puVar3 = __v; __v });
    {
        ({ let __v = (0xeb); iVar2 = __v; __v });
        while (((iVar2) != (0))) {
            ({ let __a10 = (((((((puVar3) as u32)) as usize))) as usize); let __v = (((0) as u32)); leaf_wr_u32((__a10), (((0) as u32)) as u32); __v });
            ({ let __v = (((puVar3).wrapping_add(((0x4) as u32)))); puVar3 = __v; __v });
            ({ let __v = (((iVar2).wrapping_add((-((1) as i32))))); iVar2 = __v; __v });
        }
    }
    ({ let __a11 = (((((((((p0_).wrapping_add(((0x398) as u32)))) as u32)) as usize))) as usize); let __v = (((0xffff) as u32)); leaf_wr_u32((__a11), (((0xffff) as u32)) as u32); __v });
    ({ let __a12 = (((((((((p0_).wrapping_add(((0x470) as u32)))) as u32)) as usize))) as usize); let __v = (((leaf_rd_u32((((((((((p0_).wrapping_add(((0x470) as u32)))) as u32)) as usize))) as usize))) & (0xfffffffeu32))); leaf_wr_u32((__a12), (((leaf_rd_u32((((((((((p0_).wrapping_add(((0x470) as u32)))) as u32)) as usize))) as usize))) & (0xfffffffeu32))) as u32); __v });
    ({ let __a13 = (((((((((p0_).wrapping_add(((0x484) as u32)))) as u32)) as usize))) as usize); let __v = (((leaf_rd_u32((((((((((p0_).wrapping_add(((0x484) as u32)))) as u32)) as usize))) as usize))) & (0xfffffffeu32))); leaf_wr_u32((__a13), (((leaf_rd_u32((((((((((p0_).wrapping_add(((0x484) as u32)))) as u32)) as usize))) as usize))) & (0xfffffffeu32))) as u32); __v });
    ({ let __a14 = (((((((((p0_).wrapping_add(((0x498) as u32)))) as u32)) as usize))) as usize); let __v = (((leaf_rd_u32((((((((((p0_).wrapping_add(((0x498) as u32)))) as u32)) as usize))) as usize))) & (0xfffffffeu32))); leaf_wr_u32((__a14), (((leaf_rd_u32((((((((((p0_).wrapping_add(((0x498) as u32)))) as u32)) as usize))) as usize))) & (0xfffffffeu32))) as u32); __v });
    ({ let __v = (((p0_).wrapping_add(((0x4ac) as u32)))); puVar1 = __v; __v });
    ({ let __v = (0x80); iVar2 = __v; __v });
    loop {
        ({ let __a15 = (((((((puVar1) as u32)) as usize))) as usize); let __v = (((leaf_rd_u32((((((((puVar1) as u32)) as usize))) as usize))) & (0xfffffffeu32))); leaf_wr_u32((__a15), (((leaf_rd_u32((((((((puVar1) as u32)) as usize))) as usize))) & (0xfffffffeu32))) as u32); __v });
        ({ let __v = (((puVar1).wrapping_add(((0x5c) as u32)))); puVar1 = __v; __v });
        ({ let __v = (((iVar2).wrapping_add((-((1) as i32))))); iVar2 = __v; __v });
        if !(((iVar2) != (0))) { break; }
    }
    ({ let __a16 = (((((((((p0_).wrapping_add(((0x3320) as u32)))) as u32)) as usize))) as usize); let __v = (((leaf_rd_u32((((((((((p0_).wrapping_add(((0x3320) as u32)))) as u32)) as usize))) as usize))) & (0xfffffffeu32))); leaf_wr_u32((__a16), (((leaf_rd_u32((((((((((p0_).wrapping_add(((0x3320) as u32)))) as u32)) as usize))) as usize))) & (0xfffffffeu32))) as u32); __v });
    ({ let __a17 = (((((((((p0_).wrapping_add(((0x33b8) as u32)))) as u32)) as usize))) as usize); let __v = (((leaf_rd_u32((((((((((p0_).wrapping_add(((0x33b8) as u32)))) as u32)) as usize))) as usize))) & (0xfffffffeu32))); leaf_wr_u32((__a17), (((leaf_rd_u32((((((((((p0_).wrapping_add(((0x33b8) as u32)))) as u32)) as usize))) as usize))) & (0xfffffffeu32))) as u32); __v });
    ({ let __a18 = (((((((((p0_).wrapping_add(((0x3450) as u32)))) as u32)) as usize))) as usize); let __v = (((leaf_rd_u32((((((((((p0_).wrapping_add(((0x3450) as u32)))) as u32)) as usize))) as usize))) & (0xfffffffeu32))); leaf_wr_u32((__a18), (((leaf_rd_u32((((((((((p0_).wrapping_add(((0x3450) as u32)))) as u32)) as usize))) as usize))) & (0xfffffffeu32))) as u32); __v });
    ({ let __a19 = (((((((((p0_).wrapping_add(((0x34e8) as u32)))) as u32)) as usize))) as usize); let __v = (((leaf_rd_u32((((((((((p0_).wrapping_add(((0x34e8) as u32)))) as u32)) as usize))) as usize))) & (0xfffffffeu32))); leaf_wr_u32((__a19), (((leaf_rd_u32((((((((((p0_).wrapping_add(((0x34e8) as u32)))) as u32)) as usize))) as usize))) & (0xfffffffeu32))) as u32); __v });
    ({ let __v = (((p0_).wrapping_add(((0x3560) as u32)))); puVar1 = __v; __v });
    ({ let __v = (0x21); iVar2 = __v; __v });
    loop {
        ({ let __a20 = (((((((puVar1) as u32)) as usize))) as usize); let __v = (((leaf_rd_u32((((((((puVar1) as u32)) as usize))) as usize))) & (0xfffffffeu32))); leaf_wr_u32((__a20), (((leaf_rd_u32((((((((puVar1) as u32)) as usize))) as usize))) & (0xfffffffeu32))) as u32); __v });
        ({ let __v = (((puVar1).wrapping_add(((0x6c) as u32)))); puVar1 = __v; __v });
        ({ let __v = (((iVar2).wrapping_add((-((1) as i32))))); iVar2 = __v; __v });
        if !(((iVar2) != (0))) { break; }
    }
    ({ let __a21 = (((((((((p0_).wrapping_add(((0x431c) as u32)))) as u32)) as usize))) as usize); let __v = (((leaf_rd_u32((((((((((p0_).wrapping_add(((0x431c) as u32)))) as u32)) as usize))) as usize))) & (0xfffffffeu32))); leaf_wr_u32((__a21), (((leaf_rd_u32((((((((((p0_).wrapping_add(((0x431c) as u32)))) as u32)) as usize))) as usize))) & (0xfffffffeu32))) as u32); __v });
    ({ let __v = (p0_); puVar3 = __v; __v });
    {
        ({ let __v = (0x111e); iVar2 = __v; __v });
        while (((iVar2) != (0))) {
            ({ let __a22 = (((((((puVar3) as u32)) as usize))) as usize); let __v = (((0) as u32)); leaf_wr_u32((__a22), (((0) as u32)) as u32); __v });
            ({ let __v = (((puVar3).wrapping_add(((0x4) as u32)))); puVar3 = __v; __v });
            ({ let __v = (((iVar2).wrapping_add((-((1) as i32))))); iVar2 = __v; __v });
        }
    }
    ({ let __a23 = ((((LEAF_GLOB((0x477834u32) as u32) as usize))) as usize); let __v = (p0_); leaf_wr_u32((__a23), (p0_) as u32); __v });
    return;
}

// // 0x00429a30: ghidra (inventoried as FUN_00429A30)
pub unsafe fn Fn00429A30(mut p0: *mut u8) -> u32 {
    let mut p0: usize = p0 as usize;
    let mut p0_: u32 = ((((p0) as usize)) as u32);
    let mut uVar1: u32 = 0;
    let mut bVar2: bool = false;
    if (((((((leaf_rd_u32(((((LEAF_GLOB((0x477810u32) as u32) as usize))) as usize))) != (((0) as u32)))) && (((leaf_rd_u32((((((((((p0_).wrapping_add(((0x10) as u32)))) as u32)) as usize))) as usize))) == (((1) as u32)))))) && (((((leaf_rd_u32(((((LEAF_GLOB((0x474e30u32) as u32) as usize))) as usize))) & (((0x100) as u32)))) != (((0) as u32)))))) {
        ({ let __v = (((leaf_rd_u32((((((((((p0_).wrapping_add(((0x1c8) as u32)))) as u32)) as usize))) as usize))) & (0x80000003u32))); uVar1 = __v; __v });
        ({ let __v = (((uVar1) == (((0) as u32)))); bVar2 = __v; __v });
        if (((uVar1) < (((0) as u32)))) {
            ({ let __v = (((((((uVar1).wrapping_sub(((1) as u32)))) | (0xfffffffcu32))) == (0xffffffffu32))); bVar2 = __v; __v });
        }
        if ((!(bVar2))) {
            return ((6) as u32);
        }
    }
    return ((1) as u32);
}

// // 0x00412300: ghidra (inventoried as FUN_00412300)
pub unsafe fn Fn00412300(mut p0: i32, mut p1: u32) -> i32 {
    match p1 {
        0xffffd8ffu32 => {
        return ((((p0).wrapping_add(0x1138))) as i32);
    }
        0xffffd900u32 => {
        return ((((p0).wrapping_add(0x113c))) as i32);
    }
        0xffffd901u32 => {
        return ((((p0).wrapping_add(0x1140))) as i32);
    }
        0xffffd902u32 => {
        return ((((p0).wrapping_add(0x1144))) as i32);
    }
        _ => {
        return ((0) as i32);
    }
    }
    unreachable!()
}

// // 0x004126d0: ghidra (inventoried as FUN_004126D0)
pub unsafe fn Fn004126D0(mut p0: i32, mut p1: u32) -> i32 {
    match p1 {
        0xffffd903u32 => {
        return ((((p0).wrapping_add(0x1148))) as i32);
    }
        0xffffd904u32 => {
        return ((((p0).wrapping_add(0x114c))) as i32);
    }
        0xffffd905u32 => {
        return ((((p0).wrapping_add(0x1150))) as i32);
    }
        0xffffd906u32 => {
        return ((((p0).wrapping_add(0x1154))) as i32);
    }
        _ => {
        return ((0) as i32);
    }
    }
    unreachable!()
}

// // 0x00420b60: ghidra (inventoried as FUN_00420B60)
pub unsafe fn Fn00420B60() -> u32 {
    if (((((leaf_rd_u8(((((LEAF_GLOB((0x491d63u32) as u32) as usize))) as usize))) != (((0x02i8) as u8)))) && (((leaf_rd_u8(((((LEAF_GLOB((0x491d63u32) as u32) as usize))) as usize))) != (((0x01i8) as u8)))))) {
        return ((0xffffffffu32) as u32);
    }
    return ((0) as u32);
}

// // 0x00427c70: ghidra (inventoried as FUN_00427C70)
pub unsafe fn Fn00427C70(mut p0: *mut u8, mut p1: i32) -> u32 {
    let mut p0: usize = p0 as usize;
    let mut p0_: u32 = ((((p0) as usize)) as u32);
    if (((((leaf_rd_i32((((((((((p0_).wrapping_add(((0x4) as u32)))) as u32)) as usize))) as usize))) != (leaf_rd_i32((((((((p0_) as u32)) as usize))) as usize))))) && (((((leaf_rd_i32((((((((((p0_).wrapping_add(((0x4) as u32)))) as u32)) as usize))) as usize))) % (p1))) == (0))))) {
        return ((1) as u32);
    }
    return ((0) as u32);
}

// // 0x00427d30: ghidra (inventoried as FUN_00427D30)
pub unsafe fn Fn00427D30(mut p0: i32, mut p1: *mut u8) -> u32 {
    let mut p1: usize = p1 as usize;
    let mut p1_: u32 = ((((p1) as usize)) as u32);
    if (((((leaf_rd_i32((((((((p1_) as u32)) as usize))) as usize))) == (p0))) && (((leaf_rd_i32((((((((((p1_).wrapping_add(((0x4) as u32)))) as u32)) as usize))) as usize))) == (p0))))) {
        return ((0) as u32);
    }
    return ((1) as u32);
}

// // 0x004464d0: ghidra (inventoried as FUN_004464D0)
pub unsafe fn Fn004464D0(mut p0: i32) -> i32 {
    let mut iVar1: i32 = 0;
    if (((((((leaf_rd_u8(((((LEAF_GLOB((0x491d78u32) as u32) as usize))) as usize))) as i32)) & (1))) != (0))) {
        ({ let __v = (((leaf_rd_u32((((((((((((((p0).wrapping_mul(4))) as u32)).wrapping_add((((((LEAF_GLOB((0x46f288u32) as u32) as usize)) as usize)) as u32)))) as u32)) as usize))) as usize))) as i32)); iVar1 = __v; __v });
        if (((((iVar1) == (0x15))) || (((iVar1) == (0))))) {
            ({ let __v = (5); p0 = __v; __v });
        } else {
            if (((iVar1) == (0x14))) {
                return ((3) as i32);
            }
        }
    }
    return ((p0) as i32);
}

// // 0x00449a00: ghidra (inventoried as FUN_00449A00)
pub unsafe fn Fn00449A00(mut p0: u32, mut p1: i32) -> u32 {
    if (((((((((p1) as u32)).wrapping_add(0x68u32))) <= (p0))) && (((p0) < (((((p1) as u32)).wrapping_add(0x3ac068u32))))))) {
        return ((1) as u32);
    }
    return ((0) as u32);
}

// // 0x004059f0: ghidra (inventoried as FUN_004059F0)
pub unsafe fn Fn004059F0(mut p0: *mut u8, mut p1: *mut u8) -> i32 {
    let mut p0: usize = p0 as usize;
    let mut p1: usize = p1 as usize;
    let mut p0_: u32 = ((((p0) as usize)) as u32);
    let mut p1_: u32 = ((((p1) as usize)) as u32);
    let mut fVar1: f32 = 0.0;
    let mut fVar2: f32 = 0.0;
    let mut iVar3: i32 = 0;
    if (((leaf_rd_u32((((((((((p1_).wrapping_add(((0x28) as u32)))) as u32)) as usize))) as usize))) == (((0) as u32)))) {
        return ((0) as i32);
    }
    ({ let __v = (0); iVar3 = __v; __v });
    ({ let __v = (((leaf_rd_f32((((((((((p0_).wrapping_add(((0x4) as u32)))) as u32)) as usize))) as usize))) - (leaf_rd_f32((((((((((p1_).wrapping_add(((0x34) as u32)))) as u32)) as usize))) as usize))))); fVar1 = __v; __v });
    ({ let __v = (((leaf_rd_f32((((((((p0_) as u32)) as usize))) as usize))) - (leaf_rd_f32((((((((((p1_).wrapping_add(((0x30) as u32)))) as u32)) as usize))) as usize))))); fVar2 = __v; __v });
    if (((((((fVar1) * (fVar1))) + (((fVar2) * (fVar2))))) < (((leaf_rd_f32((((((((((p1_).wrapping_add(((0x3c) as u32)))) as u32)) as usize))) as usize))) * (leaf_rd_f32((((((((((p1_).wrapping_add(((0x3c) as u32)))) as u32)) as usize))) as usize))))))) {
        if (((leaf_rd_u32((((((((((p1_).wrapping_add(((0x44) as u32)))) as u32)) as usize))) as usize))) == (((0) as u32)))) {
            if (((((leaf_rd_u32((((((((((leaf_rd_u32(((((LEAF_GLOB((0x4776f4u32) as u32) as usize))) as usize))).wrapping_add(((0x378c) as u32)))) as u32)) as usize))) as usize))) & (((1) as u32)))) != (((0) as u32)))) {
                return ((3) as i32);
            }
        } else {
            if (((((leaf_rd_u32((((((((((leaf_rd_u32(((((LEAF_GLOB((0x4776f4u32) as u32) as usize))) as usize))).wrapping_add(((0x378c) as u32)))) as u32)) as usize))) as usize))) & (((1) as u32)))) != (((0) as u32)))) {
                return ((0x26) as i32);
            }
        }
        return (((((((-((((leaf_rd_u32((((((((((leaf_rd_u32(((((LEAF_GLOB((0x477704u32) as u32) as usize))) as usize))).wrapping_add(((0x10) as u32)))) as u32)) as usize))) as usize))) != (((0) as u32)))) as i32))) & (0x21))).wrapping_add(5))) as i32);
    }
    if (((((leaf_rd_u32((((((((((leaf_rd_u32(((((LEAF_GLOB((0x4776f4u32) as u32) as usize))) as usize))).wrapping_add(((0x378c) as u32)))) as u32)) as usize))) as usize))) & (((1) as u32)))) == (((0) as u32)))) {
        if (((((leaf_rd_u32((((((((((leaf_rd_u32(((((LEAF_GLOB((0x477704u32) as u32) as usize))) as usize))).wrapping_add(((0x10) as u32)))) as u32)) as usize))) as usize))) != (((0) as u32)))) && (((leaf_rd_u32((((((((((p1_).wrapping_add(((0x44) as u32)))) as u32)) as usize))) as usize))) == (((0) as u32)))))) {
            ({ let __v = (((((((((leaf_rd_u32(((((LEAF_GLOB((0x474c68u32) as u32) as usize))) as usize))) == (((0) as u32)))) as i32)).wrapping_mul(4))).wrapping_add(0x10))); iVar3 = __v; __v });
        }
    } else {
        if (((leaf_rd_u32((((((((((p1_).wrapping_add(((0x44) as u32)))) as u32)) as usize))) as usize))) == (((1) as u32)))) {
            return (((((((((-((((leaf_rd_u32(((((LEAF_GLOB((0x474c68u32) as u32) as usize))) as usize))) != (((0) as u32)))) as i32))) as u32)) & (0xfffffffdu32))).wrapping_add(((0x1a) as u32)))) as i32);
        }
    }
    return ((iVar3) as i32);
}

// // 0x00405b60: ghidra (inventoried as FUN_00405B60)
pub unsafe fn Fn00405B60(mut p0: *mut u8, mut p1: i32) {
    let mut p0: usize = p0 as usize;
    let mut p0_: u32 = ((((p0) as usize)) as u32);
    ({ let __v = (((((leaf_rd_u32((((((((((p0_).wrapping_add(((0x58) as u32)))) as u32)) as usize))) as usize))).wrapping_add(((p1) as u32)))) as i32)); p1 = __v; __v });
    ({ let __a1 = (((((((((p0_).wrapping_add(((0x58) as u32)))) as u32)) as usize))) as usize); let __v = (((p1) as u32)); leaf_wr_u32((__a1), (((p1) as u32)) as u32); __v });
    if (((0x400) < (p1))) {
        ({ let __a2 = (((((((((p0_).wrapping_add(((0x58) as u32)))) as u32)) as usize))) as usize); let __v = (((0x400) as u32)); leaf_wr_u32((__a2), (((0x400) as u32)) as u32); __v });
        return;
    }
    if (((p1) < ((-((0x400) as i32))))) {
        ({ let __a3 = (((((((((p0_).wrapping_add(((0x58) as u32)))) as u32)) as usize))) as usize); let __v = (0xfffffc00u32); leaf_wr_u32((__a3), (0xfffffc00u32) as u32); __v });
    }
    return;
}

// // 0x0040cc70: ghidra (inventoried as FUN_0040CC70)
pub unsafe fn Fn0040CC70(mut p0: u32, mut p1: *mut u8) -> i32 {
    let mut p1: usize = p1 as usize;
    let mut p1_: u32 = ((((p1) as usize)) as u32);
    let mut iVar1: i32 = 0;
    let mut iVar2: i32 = 0;
    let mut puVar3: u32 = 0;
    let mut puVar4: u32 = 0;
    ({ let __a1 = (((((((((p1_).wrapping_add(((300) as u32)))) as u32)) as usize))) as usize); let __v = (((leaf_rd_u32((((((((((p1_).wrapping_add(((300) as u32)))) as u32)) as usize))) as usize))) & (0xfffffffeu32))); leaf_wr_u32((__a1), (((leaf_rd_u32((((((((((p1_).wrapping_add(((300) as u32)))) as u32)) as usize))) as usize))) & (0xfffffffeu32))) as u32); __v });
    ({ let __a2 = (((((((((p1_).wrapping_add(((0x17c) as u32)))) as u32)) as usize))) as usize); let __v = (((leaf_rd_u32((((((((((p1_).wrapping_add(((0x17c) as u32)))) as u32)) as usize))) as usize))) & (0xfffffffeu32))); leaf_wr_u32((__a2), (((leaf_rd_u32((((((((((p1_).wrapping_add(((0x17c) as u32)))) as u32)) as usize))) as usize))) & (0xfffffffeu32))) as u32); __v });
    ({ let __a3 = (((((((((p1_).wrapping_add(((0x1c8) as u32)))) as u32)) as usize))) as usize); let __v = (((leaf_rd_u32((((((((((p1_).wrapping_add(((0x1c8) as u32)))) as u32)) as usize))) as usize))) & (0xfffffffeu32))); leaf_wr_u32((__a3), (((leaf_rd_u32((((((((((p1_).wrapping_add(((0x1c8) as u32)))) as u32)) as usize))) as usize))) & (0xfffffffeu32))) as u32); __v });
    ({ let __a4 = (((((((((p1_).wrapping_add(((0x204) as u32)))) as u32)) as usize))) as usize); let __v = (((leaf_rd_u32((((((((((p1_).wrapping_add(((0x204) as u32)))) as u32)) as usize))) as usize))) & (0xfffffffeu32))); leaf_wr_u32((__a4), (((leaf_rd_u32((((((((((p1_).wrapping_add(((0x204) as u32)))) as u32)) as usize))) as usize))) & (0xfffffffeu32))) as u32); __v });
    ({ let __a5 = (((((((((p1_).wrapping_add(((0x240) as u32)))) as u32)) as usize))) as usize); let __v = (((leaf_rd_u32((((((((((p1_).wrapping_add(((0x240) as u32)))) as u32)) as usize))) as usize))) & (0xfffffffeu32))); leaf_wr_u32((__a5), (((leaf_rd_u32((((((((((p1_).wrapping_add(((0x240) as u32)))) as u32)) as usize))) as usize))) & (0xfffffffeu32))) as u32); __v });
    ({ let __a6 = (((((((((p1_).wrapping_add(((0x27c) as u32)))) as u32)) as usize))) as usize); let __v = (((leaf_rd_u32((((((((((p1_).wrapping_add(((0x27c) as u32)))) as u32)) as usize))) as usize))) & (0xfffffffeu32))); leaf_wr_u32((__a6), (((leaf_rd_u32((((((((((p1_).wrapping_add(((0x27c) as u32)))) as u32)) as usize))) as usize))) & (0xfffffffeu32))) as u32); __v });
    ({ let __a7 = (((((((((p1_).wrapping_add(((0x2b8) as u32)))) as u32)) as usize))) as usize); let __v = (((leaf_rd_u32((((((((((p1_).wrapping_add(((0x2b8) as u32)))) as u32)) as usize))) as usize))) & (0xfffffffeu32))); leaf_wr_u32((__a7), (((leaf_rd_u32((((((((((p1_).wrapping_add(((0x2b8) as u32)))) as u32)) as usize))) as usize))) & (0xfffffffeu32))) as u32); __v });
    ({ let __v = (((p1_).wrapping_add(((0x2c4) as u32)))); puVar3 = __v; __v });
    ({ let __v = (8); iVar2 = __v; __v });
    loop {
        ({ let __v = (puVar3); puVar4 = __v; __v });
        {
            ({ let __v = (0x84); iVar1 = __v; __v });
            while (((iVar1) != (0))) {
                ({ let __a8 = (((((((puVar4) as u32)) as usize))) as usize); let __v = (((0) as u32)); leaf_wr_u32((__a8), (((0) as u32)) as u32); __v });
                ({ let __v = (((puVar4).wrapping_add(((0x4) as u32)))); puVar4 = __v; __v });
                ({ let __v = (((iVar1).wrapping_add((-((1) as i32))))); iVar1 = __v; __v });
            }
        }
        ({ let __a9 = (((((((((puVar3).wrapping_add(((0x204) as u32)))) as u32)) as usize))) as usize); let __v = (0xffffffffu32); leaf_wr_u32((__a9), (0xffffffffu32) as u32); __v });
        ({ let __v = (((puVar3).wrapping_add(((0x210) as u32)))); puVar3 = __v; __v });
        ({ let __v = (((iVar2).wrapping_add((-((1) as i32))))); iVar2 = __v; __v });
        if !(((iVar2) != (0))) { break; }
    }
    ({ let __a10 = (((((((((p1_).wrapping_add(((0x142c) as u32)))) as u32)) as usize))) as usize); let __v = (((leaf_rd_u32((((((((((p1_).wrapping_add(((0x142c) as u32)))) as u32)) as usize))) as usize))) & (0xfffffffeu32))); leaf_wr_u32((__a10), (((leaf_rd_u32((((((((((p1_).wrapping_add(((0x142c) as u32)))) as u32)) as usize))) as usize))) & (0xfffffffeu32))) as u32); __v });
    ({ let __a11 = (((((((((p1_).wrapping_add(((0x1440) as u32)))) as u32)) as usize))) as usize); let __v = (((leaf_rd_u32((((((((((p1_).wrapping_add(((0x1440) as u32)))) as u32)) as usize))) as usize))) & (0xfffffffeu32))); leaf_wr_u32((__a11), (((leaf_rd_u32((((((((((p1_).wrapping_add(((0x1440) as u32)))) as u32)) as usize))) as usize))) & (0xfffffffeu32))) as u32); __v });
    return ((p1_) as i32);
}

// // 0x00418ec0: ghidra (inventoried as th10::Hint::MarkChainFinished)
pub unsafe fn Fn00418EC0(mut p0: *mut u8) {
    let mut p0: usize = p0 as usize;
    let mut p0_: u32 = ((((p0) as usize)) as u32);
    let mut puVar1: u32 = 0;
    if (((leaf_rd_u32((((((((((p0_).wrapping_add(((8) as u32)))) as u32)) as usize))) as usize))) != (((0) as u32)))) {
        ({ let __v = (((leaf_rd_u32((((((((((p0_).wrapping_add(((8) as u32)))) as u32)) as usize))) as usize))).wrapping_add(((4) as u32)))); puVar1 = __v; __v });
        ({ let __a1 = (((((((puVar1) as u32)) as usize))) as usize); let __v = (((leaf_rd_u32((((((((puVar1) as u32)) as usize))) as usize))) | (((2) as u32)))); leaf_wr_u32((__a1), (((leaf_rd_u32((((((((puVar1) as u32)) as usize))) as usize))) | (((2) as u32)))) as u32); __v });
    }
    if (((leaf_rd_u32((((((((((p0_).wrapping_add(((0xc) as u32)))) as u32)) as usize))) as usize))) != (((0) as u32)))) {
        ({ let __v = (((leaf_rd_u32((((((((((p0_).wrapping_add(((0xc) as u32)))) as u32)) as usize))) as usize))).wrapping_add(((4) as u32)))); puVar1 = __v; __v });
        ({ let __a2 = (((((((puVar1) as u32)) as usize))) as usize); let __v = (((leaf_rd_u32((((((((puVar1) as u32)) as usize))) as usize))) | (((2) as u32)))); leaf_wr_u32((__a2), (((leaf_rd_u32((((((((puVar1) as u32)) as usize))) as usize))) | (((2) as u32)))) as u32); __v });
    }
    return;
}

// // 0x00419930: ghidra (inventoried as FUN_00419930)
pub unsafe fn Fn00419930(mut p0: u32, mut p1: i32, mut p2: i32, mut p3: *mut u8) -> u32 {
    let mut p3: usize = p3 as usize;
    let mut p3_: u32 = ((((p3) as usize)) as u32);
    let mut iVar1: i32 = 0;
    let mut piVar2: u32 = 0;
    ({ let __v = (0); iVar1 = __v; __v });
    if (((0) < (p1))) {
        ({ let __v = (((p3_).wrapping_add(((4) as u32)))); piVar2 = __v; __v });
        loop {
            if (((leaf_rd_i32((((((((piVar2) as u32)) as usize))) as usize))) == (p2))) {
                return ((leaf_rd_u32((((((((((p3_).wrapping_add(((((iVar1).wrapping_mul(8))) as u32)))) as u32)) as usize))) as usize))) as u32);
            }
            ({ let __v = (((iVar1).wrapping_add(1))); iVar1 = __v; __v });
            ({ let __v = (((piVar2).wrapping_add(((0x8) as u32)))); piVar2 = __v; __v });
            if !(((iVar1) < (p1))) { break; }
        }
    }
    return ((0) as u32);
}

// // 0x0041ab00: ghidra (inventoried as FUN_0041AB00)
pub unsafe fn Fn0041AB00(mut p0: *mut u8) -> u32 {
    let mut p0: usize = p0 as usize;
    let mut p0_: u32 = ((((p0) as usize)) as u32);
    if (((leaf_rd_u32((((((((((p0_).wrapping_add(((0x44) as u32)))) as u32)) as usize))) as usize))) != (((0) as u32)))) {
        return ((leaf_rd_u32((((((((((p0_).wrapping_add(((0x4c) as u32)))) as u32)) as usize))) as usize))) as u32);
    }
    return ((leaf_rd_u32((((((((((p0_).wrapping_add(((0x48) as u32)))) as u32)) as usize))) as usize))) as u32);
}

// // 0x00421f60: ghidra (inventoried as FUN_00421F60)
pub unsafe fn Fn00421F60(mut p0: *mut u8) {
    let mut p0: usize = p0 as usize;
    let mut p0_: u32 = ((((p0) as usize)) as u32);
    let mut iVar1: i32 = 0;
    ({ let __v = (((leaf_rd_u32(((((LEAF_GLOB((0x474c44u32) as u32) as usize))) as usize))) as i32)); iVar1 = __v; __v });
    ({ let __a1 = (((((((((p0_).wrapping_add(((0x9e78) as u32)))) as u32)) as usize))) as usize); let __v = (leaf_rd_u32(((((LEAF_GLOB((0x474c44u32) as u32) as usize))) as usize))); leaf_wr_u32((__a1), (leaf_rd_u32(((((LEAF_GLOB((0x474c44u32) as u32) as usize))) as usize))) as u32); __v });
    if (((leaf_rd_u32(((((LEAF_GLOB((0x474c40u32) as u32) as usize))) as usize))) < (((iVar1) as u32)))) {
        ({ let __a2 = ((((LEAF_GLOB((0x474c40u32) as u32) as usize))) as usize); let __v = (((iVar1) as u32)); leaf_wr_u32((__a2), (((iVar1) as u32)) as u32); __v });
    }
    return;
}

// // 0x00427e50: ghidra (inventoried as FUN_00427E50)
pub unsafe fn Fn00427E50(mut p0: *mut u8) -> u32 {
    let mut p0: usize = p0 as usize;
    let mut p0_: u32 = ((((p0) as usize)) as u32);
    if (((((((leaf_rd_u32((((((((((p0_).wrapping_add(((0x1444) as u32)))) as u32)) as usize))) as usize))) & (((0x11) as u32)))) == (((0) as u32)))) && (((((leaf_rd_u32((((((((((p0_).wrapping_add(((0x1444) as u32)))) as u32)) as usize))) as usize))) & (((0xc0000) as u32)))) == (((0) as u32)))))) {
        return ((0) as u32);
    }
    return ((1) as u32);
}

// // 0x00427e70: ghidra (inventoried as FUN_00427E70)
pub unsafe fn Fn00427E70(mut p0: *mut u8) -> u32 {
    let mut p0: usize = p0 as usize;
    let mut p0_: u32 = ((((p0) as usize)) as u32);
    if (((((((leaf_rd_u32((((((((((p0_).wrapping_add(((0x2480) as u32)))) as u32)) as usize))) as usize))) & (((0x11) as u32)))) == (((0) as u32)))) && (((((leaf_rd_u32((((((((((p0_).wrapping_add(((0x2480) as u32)))) as u32)) as usize))) as usize))) & (((0xc0000) as u32)))) == (((0) as u32)))))) {
        return ((0) as u32);
    }
    return ((1) as u32);
}

// // 0x0042a3e0: ghidra (inventoried as FUN_0042A3E0)
pub unsafe fn Fn0042A3E0(mut p0: *mut u8) -> u32 {
    let mut p0: usize = p0 as usize;
    let mut p0_: u32 = ((((p0) as usize)) as u32);
    let mut uVar1: u32 = 0;
    let mut uVar2: u32 = 0;
    let mut bVar3: bool = false;
    if (((leaf_rd_u32(((((LEAF_GLOB((0x477810u32) as u32) as usize))) as usize))) != (((0) as u32)))) {
        ({ let __v = (((1) as u32)); uVar1 = __v; __v });
        if (((((((((((leaf_rd_u8((((((((((leaf_rd_u32(((((LEAF_GLOB((0x477810u32) as u32) as usize))) as usize))).wrapping_add(((0x58) as u32)))) as u32)) as usize))) as usize))) as i32)) & (4))) == (0))) && (((leaf_rd_u32((((((((((p0_).wrapping_add(((0x10) as u32)))) as u32)) as usize))) as usize))) == (((1) as u32)))))) && (((((leaf_rd_u32(((((LEAF_GLOB((0x474e30u32) as u32) as usize))) as usize))) & (((0x100) as u32)))) != (((0) as u32)))))) {
            ({ let __v = (((leaf_rd_u32((((((((((p0_).wrapping_add(((0x1c8) as u32)))) as u32)) as usize))) as usize))) & (0x80000003u32))); uVar2 = __v; __v });
            ({ let __v = (((uVar2) == (((0) as u32)))); bVar3 = __v; __v });
            if (((uVar2) < (((0) as u32)))) {
                ({ let __v = (((((((uVar2).wrapping_sub(((1) as u32)))) | (0xfffffffcu32))) == (0xffffffffu32))); bVar3 = __v; __v });
            }
            if ((!(bVar3))) {
                ({ let __v = (((6) as u32)); uVar1 = __v; __v });
            }
        }
        return ((uVar1) as u32);
    }
    return ((1) as u32);
}

// // 0x00438240: ghidra (inventoried as FUN_00438240)
pub unsafe fn Fn00438240(mut p0: *mut u8) -> i32 {
    let mut p0: usize = p0 as usize;
    let mut p0_: u32 = ((((p0) as usize)) as u32);
    if (((((0xf) as u32)) < (leaf_rd_u32((((((((((p0_).wrapping_add(((0x18) as u32)))) as u32)) as usize))) as usize))))) {
        return ((leaf_rd_u32((((((((((p0_).wrapping_add(((4) as u32)))) as u32)) as usize))) as usize))) as i32);
    }
    return ((((p0_).wrapping_add(((4) as u32)))) as i32);
}

// // 0x004383e0: ghidra (inventoried as FUN_004383E0)
pub unsafe fn Fn004383E0(mut p0: *mut u8) -> i32 {
    let mut p0: usize = p0 as usize;
    let mut p0_: u32 = ((((p0) as usize)) as u32);
    if (((((0xf) as u32)) < (leaf_rd_u32((((((((((p0_).wrapping_add(((0x18) as u32)))) as u32)) as usize))) as usize))))) {
        return ((leaf_rd_u32((((((((((p0_).wrapping_add(((4) as u32)))) as u32)) as usize))) as usize))) as i32);
    }
    return ((((p0_).wrapping_add(((4) as u32)))) as i32);
}

// // 0x00438680: ghidra (inventoried as FUN_00438680)
pub unsafe fn Fn00438680(mut p0: *mut u8) -> i32 {
    let mut p0: usize = p0 as usize;
    let mut p0_: u32 = ((((p0) as usize)) as u32);
    if (((((0xf) as u32)) < (leaf_rd_u32((((((((((p0_).wrapping_add(((0x18) as u32)))) as u32)) as usize))) as usize))))) {
        return ((leaf_rd_u32((((((((((p0_).wrapping_add(((4) as u32)))) as u32)) as usize))) as usize))) as i32);
    }
    return ((((p0_).wrapping_add(((4) as u32)))) as i32);
}

// // 0x0044d3e0: ghidra (inventoried as FUN_0044D3E0)
pub unsafe fn Fn0044D3E0(mut p0: *mut u8, mut p1: u32) -> u32 {
    let mut p0: usize = p0 as usize;
    let mut p0_: u32 = ((((p0) as usize)) as u32);
    if (((((leaf_rd_u32((((((((((p0_).wrapping_add(((4) as u32)))) as u32)) as usize))) as usize))) != (((0) as u32)))) && (((p1) < (leaf_rd_u32((((((((((p0_).wrapping_add(((0x10) as u32)))) as u32)) as usize))) as usize))))))) {
        return ((leaf_rd_u32((((((((((leaf_rd_u32((((((((((p0_).wrapping_add(((4) as u32)))) as u32)) as usize))) as usize))).wrapping_add(((p1).wrapping_mul(((4) as u32)))))) as u32)) as usize))) as usize))) as u32);
    }
    return ((0) as u32);
}

// // 0x004045b0: ghidra (inventoried as FUN_004045B0)
pub unsafe fn Fn004045B0(mut p0: *mut u8) {
    let mut p0: usize = p0 as usize;
    let mut p0_: u32 = ((((p0) as usize)) as u32);
    if (((((leaf_rd_u32((((((((((p0_).wrapping_add(((0x2a2c) as u32)))) as u32)) as usize))) as usize))) & (((1) as u32)))) == (((0) as u32)))) {
        ({ let __a1 = (((((((((p0_).wrapping_add(((0x2a20) as u32)))) as u32)) as usize))) as usize); let __v = (((0) as u32)); leaf_wr_u32((__a1), (((0) as u32)) as u32); __v });
        ({ let __a2 = (((((((((p0_).wrapping_add(((0x2a1c) as u32)))) as u32)) as usize))) as usize); let __v = (0xfff0bdc1u32); leaf_wr_u32((__a2), (0xfff0bdc1u32) as u32); __v });
        ({ let __a3 = (((((((((p0_).wrapping_add(((0x2a24) as u32)))) as u32)) as usize))) as usize); let __v = (((0) as u32)); leaf_wr_u32((__a3), (((0) as u32)) as u32); __v });
        ({ let __a4 = (((((((((p0_).wrapping_add(((0x2a28) as u32)))) as u32)) as usize))) as usize); let __v = (((0x476f78) as u32)); leaf_wr_u32((__a4), (((0x476f78) as u32)) as u32); __v });
        ({ let __a5 = (((((((((p0_).wrapping_add(((0x2a2c) as u32)))) as u32)) as usize))) as usize); let __v = (((leaf_rd_u32((((((((((p0_).wrapping_add(((0x2a2c) as u32)))) as u32)) as usize))) as usize))) | (((1) as u32)))); leaf_wr_u32((__a5), (((leaf_rd_u32((((((((((p0_).wrapping_add(((0x2a2c) as u32)))) as u32)) as usize))) as usize))) | (((1) as u32)))) as u32); __v });
    }
    ({ let __a6 = (((((((((p0_).wrapping_add(((0x2a20) as u32)))) as u32)) as usize))) as usize); let __v = (((0x3c) as u32)); leaf_wr_u32((__a6), (((0x3c) as u32)) as u32); __v });
    ({ let __a7 = (((((((((p0_).wrapping_add(((0x2a24) as u32)))) as u32)) as usize))) as usize); let __v = (((0x42700000) as u32)); leaf_wr_u32((__a7), (((0x42700000) as u32)) as u32); __v });
    ({ let __a8 = (((((((((p0_).wrapping_add(((0x2a1c) as u32)))) as u32)) as usize))) as usize); let __v = (((0x3b) as u32)); leaf_wr_u32((__a8), (((0x3b) as u32)) as u32); __v });
    ({ let __a9 = (((((((((p0_).wrapping_add(((0x2a18) as u32)))) as u32)) as usize))) as usize); let __v = (((leaf_rd_u32((((((((((p0_).wrapping_add(((0x2a18) as u32)))) as u32)) as usize))) as usize))) | (((4) as u32)))); leaf_wr_u32((__a9), (((leaf_rd_u32((((((((((p0_).wrapping_add(((0x2a18) as u32)))) as u32)) as usize))) as usize))) | (((4) as u32)))) as u32); __v });
    return;
}

// // 0x00404ca0: ghidra (inventoried as FUN_00404CA0)
pub unsafe fn Fn00404CA0(mut p0: *mut u8) {
    let mut p0: usize = p0 as usize;
    let mut p0_: u32 = ((((p0) as usize)) as u32);
    if (((((leaf_rd_u32((((((((((p0_).wrapping_add(((0x80) as u32)))) as u32)) as usize))) as usize))) & (((1) as u32)))) == (((0) as u32)))) {
        ({ let __a1 = (((((((((p0_).wrapping_add(((0x74) as u32)))) as u32)) as usize))) as usize); let __v = (((0) as u32)); leaf_wr_u32((__a1), (((0) as u32)) as u32); __v });
        ({ let __a2 = (((((((((p0_).wrapping_add(((0x70) as u32)))) as u32)) as usize))) as usize); let __v = (0xfff0bdc1u32); leaf_wr_u32((__a2), (0xfff0bdc1u32) as u32); __v });
        ({ let __a3 = (((((((((p0_).wrapping_add(((0x78) as u32)))) as u32)) as usize))) as usize); let __v = (((0) as u32)); leaf_wr_u32((__a3), (((0) as u32)) as u32); __v });
        ({ let __a4 = (((((((((p0_).wrapping_add(((0x7c) as u32)))) as u32)) as usize))) as usize); let __v = (((0x476f78) as u32)); leaf_wr_u32((__a4), (((0x476f78) as u32)) as u32); __v });
        ({ let __a5 = (((((((((p0_).wrapping_add(((0x80) as u32)))) as u32)) as usize))) as usize); let __v = (((leaf_rd_u32((((((((((p0_).wrapping_add(((0x80) as u32)))) as u32)) as usize))) as usize))) | (((1) as u32)))); leaf_wr_u32((__a5), (((leaf_rd_u32((((((((((p0_).wrapping_add(((0x80) as u32)))) as u32)) as usize))) as usize))) | (((1) as u32)))) as u32); __v });
    }
    ({ let __a6 = (((((((((p0_).wrapping_add(((0x74) as u32)))) as u32)) as usize))) as usize); let __v = (((0) as u32)); leaf_wr_u32((__a6), (((0) as u32)) as u32); __v });
    ({ let __a7 = (((((((((p0_).wrapping_add(((0x78) as u32)))) as u32)) as usize))) as usize); let __v = (((0) as u32)); leaf_wr_u32((__a7), (((0) as u32)) as u32); __v });
    ({ let __a8 = (((((((((p0_).wrapping_add(((0x70) as u32)))) as u32)) as usize))) as usize); let __v = (0xffffffffu32); leaf_wr_u32((__a8), (0xffffffffu32) as u32); __v });
    return;
}

// // 0x004050d0: ghidra (inventoried as FUN_004050D0)
pub unsafe fn Fn004050D0(mut p0: *mut u8) {
    let mut p0: usize = p0 as usize;
    let mut p0_: u32 = ((((p0) as usize)) as u32);
    if (((((leaf_rd_u32((((((((((p0_).wrapping_add(((0x40) as u32)))) as u32)) as usize))) as usize))) & (((1) as u32)))) == (((0) as u32)))) {
        ({ let __a1 = (((((((((p0_).wrapping_add(((0x34) as u32)))) as u32)) as usize))) as usize); let __v = (((0) as u32)); leaf_wr_u32((__a1), (((0) as u32)) as u32); __v });
        ({ let __a2 = (((((((((p0_).wrapping_add(((0x30) as u32)))) as u32)) as usize))) as usize); let __v = (0xfff0bdc1u32); leaf_wr_u32((__a2), (0xfff0bdc1u32) as u32); __v });
        ({ let __a3 = (((((((((p0_).wrapping_add(((0x38) as u32)))) as u32)) as usize))) as usize); let __v = (((0) as u32)); leaf_wr_u32((__a3), (((0) as u32)) as u32); __v });
        ({ let __a4 = (((((((((p0_).wrapping_add(((0x3c) as u32)))) as u32)) as usize))) as usize); let __v = (((0x476f78) as u32)); leaf_wr_u32((__a4), (((0x476f78) as u32)) as u32); __v });
        ({ let __a5 = (((((((((p0_).wrapping_add(((0x40) as u32)))) as u32)) as usize))) as usize); let __v = (((leaf_rd_u32((((((((((p0_).wrapping_add(((0x40) as u32)))) as u32)) as usize))) as usize))) | (((1) as u32)))); leaf_wr_u32((__a5), (((leaf_rd_u32((((((((((p0_).wrapping_add(((0x40) as u32)))) as u32)) as usize))) as usize))) | (((1) as u32)))) as u32); __v });
    }
    ({ let __a6 = (((((((((p0_).wrapping_add(((0x34) as u32)))) as u32)) as usize))) as usize); let __v = (((0) as u32)); leaf_wr_u32((__a6), (((0) as u32)) as u32); __v });
    ({ let __a7 = (((((((((p0_).wrapping_add(((0x38) as u32)))) as u32)) as usize))) as usize); let __v = (((0) as u32)); leaf_wr_u32((__a7), (((0) as u32)) as u32); __v });
    ({ let __a8 = (((((((((p0_).wrapping_add(((0x30) as u32)))) as u32)) as usize))) as usize); let __v = (0xffffffffu32); leaf_wr_u32((__a8), (0xffffffffu32) as u32); __v });
    return;
}

// // 0x00405be0: ghidra (inventoried as FUN_00405BE0)
pub unsafe fn Fn00405BE0(mut p0: *mut u8) {
    let mut p0: usize = p0 as usize;
    let mut p0_: u32 = ((((p0) as usize)) as u32);
    ({ let __a1 = (((((((((p0_).wrapping_add(((0x446) as u32)))) as u32)) as usize))) as usize); let __v = (((0) as u16)); leaf_wr_u16((__a1), (((0) as u16)) as u16); __v });
    if (((((leaf_rd_u32((((((((((p0_).wrapping_add(((0x408) as u32)))) as u32)) as usize))) as usize))) & (((1) as u32)))) == (((0) as u32)))) {
        ({ let __a2 = (((((((((p0_).wrapping_add(((0x3fc) as u32)))) as u32)) as usize))) as usize); let __v = (((0) as u32)); leaf_wr_u32((__a2), (((0) as u32)) as u32); __v });
        ({ let __a3 = (((((((((p0_).wrapping_add(((0x3f8) as u32)))) as u32)) as usize))) as usize); let __v = (0xfff0bdc1u32); leaf_wr_u32((__a3), (0xfff0bdc1u32) as u32); __v });
        ({ let __a4 = (((((((((p0_).wrapping_add(((0x400) as u32)))) as u32)) as usize))) as usize); let __v = (((0) as u32)); leaf_wr_u32((__a4), (((0) as u32)) as u32); __v });
        ({ let __a5 = (((((((((p0_).wrapping_add(((0x404) as u32)))) as u32)) as usize))) as usize); let __v = (((0x476f78) as u32)); leaf_wr_u32((__a5), (((0x476f78) as u32)) as u32); __v });
        ({ let __a6 = (((((((((p0_).wrapping_add(((0x408) as u32)))) as u32)) as usize))) as usize); let __v = (((leaf_rd_u32((((((((((p0_).wrapping_add(((0x408) as u32)))) as u32)) as usize))) as usize))) | (((1) as u32)))); leaf_wr_u32((__a6), (((leaf_rd_u32((((((((((p0_).wrapping_add(((0x408) as u32)))) as u32)) as usize))) as usize))) | (((1) as u32)))) as u32); __v });
    }
    ({ let __a7 = (((((((((p0_).wrapping_add(((0x3fc) as u32)))) as u32)) as usize))) as usize); let __v = (((0) as u32)); leaf_wr_u32((__a7), (((0) as u32)) as u32); __v });
    ({ let __a8 = (((((((((p0_).wrapping_add(((0x400) as u32)))) as u32)) as usize))) as usize); let __v = (((0) as u32)); leaf_wr_u32((__a8), (((0) as u32)) as u32); __v });
    ({ let __a9 = (((((((((p0_).wrapping_add(((0x3f8) as u32)))) as u32)) as usize))) as usize); let __v = (0xffffffffu32); leaf_wr_u32((__a9), (0xffffffffu32) as u32); __v });
    if (((((leaf_rd_u32((((((((((p0_).wrapping_add(((0x41c) as u32)))) as u32)) as usize))) as usize))) & (((1) as u32)))) == (((0) as u32)))) {
        ({ let __a10 = (((((((((p0_).wrapping_add(((0x410) as u32)))) as u32)) as usize))) as usize); let __v = (((0) as u32)); leaf_wr_u32((__a10), (((0) as u32)) as u32); __v });
        ({ let __a11 = (((((((((p0_).wrapping_add(((0x40c) as u32)))) as u32)) as usize))) as usize); let __v = (0xfff0bdc1u32); leaf_wr_u32((__a11), (0xfff0bdc1u32) as u32); __v });
        ({ let __a12 = (((((((((p0_).wrapping_add(((0x414) as u32)))) as u32)) as usize))) as usize); let __v = (((0) as u32)); leaf_wr_u32((__a12), (((0) as u32)) as u32); __v });
        ({ let __a13 = (((((((((p0_).wrapping_add(((0x418) as u32)))) as u32)) as usize))) as usize); let __v = (((0x476f78) as u32)); leaf_wr_u32((__a13), (((0x476f78) as u32)) as u32); __v });
        ({ let __a14 = (((((((((p0_).wrapping_add(((0x41c) as u32)))) as u32)) as usize))) as usize); let __v = (((leaf_rd_u32((((((((((p0_).wrapping_add(((0x41c) as u32)))) as u32)) as usize))) as usize))) | (((1) as u32)))); leaf_wr_u32((__a14), (((leaf_rd_u32((((((((((p0_).wrapping_add(((0x41c) as u32)))) as u32)) as usize))) as usize))) | (((1) as u32)))) as u32); __v });
    }
    ({ let __a15 = (((((((((p0_).wrapping_add(((0x410) as u32)))) as u32)) as usize))) as usize); let __v = (((0) as u32)); leaf_wr_u32((__a15), (((0) as u32)) as u32); __v });
    ({ let __a16 = (((((((((p0_).wrapping_add(((0x414) as u32)))) as u32)) as usize))) as usize); let __v = (((0) as u32)); leaf_wr_u32((__a16), (((0) as u32)) as u32); __v });
    ({ let __a17 = (((((((((p0_).wrapping_add(((0x40c) as u32)))) as u32)) as usize))) as usize); let __v = (0xffffffffu32); leaf_wr_u32((__a17), (0xffffffffu32) as u32); __v });
    return;
}

// // 0x00412db0: ghidra (inventoried as FUN_00412DB0)
pub unsafe fn Fn00412DB0(mut p0: *mut u8) {
    let mut p0: usize = p0 as usize;
    let mut p0_: u32 = ((((p0) as usize)) as u32);
    if (((((leaf_rd_u32((((((((((p0_).wrapping_add(((0x30) as u32)))) as u32)) as usize))) as usize))) & (((1) as u32)))) == (((0) as u32)))) {
        ({ let __a1 = (((((((((p0_).wrapping_add(((0x24) as u32)))) as u32)) as usize))) as usize); let __v = (((0) as u32)); leaf_wr_u32((__a1), (((0) as u32)) as u32); __v });
        ({ let __a2 = (((((((((p0_).wrapping_add(((0x20) as u32)))) as u32)) as usize))) as usize); let __v = (0xfff0bdc1u32); leaf_wr_u32((__a2), (0xfff0bdc1u32) as u32); __v });
        ({ let __a3 = (((((((((p0_).wrapping_add(((0x28) as u32)))) as u32)) as usize))) as usize); let __v = (((0) as u32)); leaf_wr_u32((__a3), (((0) as u32)) as u32); __v });
        ({ let __a4 = (((((((((p0_).wrapping_add(((0x2c) as u32)))) as u32)) as usize))) as usize); let __v = (((0x476f78) as u32)); leaf_wr_u32((__a4), (((0x476f78) as u32)) as u32); __v });
        ({ let __a5 = (((((((((p0_).wrapping_add(((0x30) as u32)))) as u32)) as usize))) as usize); let __v = (((leaf_rd_u32((((((((((p0_).wrapping_add(((0x30) as u32)))) as u32)) as usize))) as usize))) | (((1) as u32)))); leaf_wr_u32((__a5), (((leaf_rd_u32((((((((((p0_).wrapping_add(((0x30) as u32)))) as u32)) as usize))) as usize))) | (((1) as u32)))) as u32); __v });
    }
    ({ let __a6 = (((((((((p0_).wrapping_add(((0x24) as u32)))) as u32)) as usize))) as usize); let __v = (((0) as u32)); leaf_wr_u32((__a6), (((0) as u32)) as u32); __v });
    ({ let __a7 = (((((((((p0_).wrapping_add(((0x28) as u32)))) as u32)) as usize))) as usize); let __v = (((0) as u32)); leaf_wr_u32((__a7), (((0) as u32)) as u32); __v });
    ({ let __a8 = (((((((((p0_).wrapping_add(((0x20) as u32)))) as u32)) as usize))) as usize); let __v = (0xffffffffu32); leaf_wr_u32((__a8), (0xffffffffu32) as u32); __v });
    return;
}

// // 0x00418b80: ghidra (inventoried as FUN_00418B80)
pub unsafe fn Fn00418B80(mut p0: *mut u8, mut p1: i32) {
    let mut p0: usize = p0 as usize;
    let mut p0_: u32 = ((((p0) as usize)) as u32);
    ({ let __a1 = (((((((((p0_).wrapping_add(((0xc) as u32)))) as u32)) as usize))) as usize); let __v = (((((p1) / (10))) as u32)); leaf_wr_u32((__a1), (((((p1) / (10))) as u32)) as u32); __v });
    if (((((leaf_rd_u32((((((((((p0_).wrapping_add(((0x24) as u32)))) as u32)) as usize))) as usize))) & (((1) as u32)))) == (((0) as u32)))) {
        ({ let __a2 = (((((((((p0_).wrapping_add(((0x18) as u32)))) as u32)) as usize))) as usize); let __v = (((0) as u32)); leaf_wr_u32((__a2), (((0) as u32)) as u32); __v });
        ({ let __a3 = (((((((((p0_).wrapping_add(((0x14) as u32)))) as u32)) as usize))) as usize); let __v = (0xfff0bdc1u32); leaf_wr_u32((__a3), (0xfff0bdc1u32) as u32); __v });
        ({ let __a4 = (((((((((p0_).wrapping_add(((0x1c) as u32)))) as u32)) as usize))) as usize); let __v = (((0) as u32)); leaf_wr_u32((__a4), (((0) as u32)) as u32); __v });
        ({ let __a5 = (((((((((p0_).wrapping_add(((0x20) as u32)))) as u32)) as usize))) as usize); let __v = (((0x476f78) as u32)); leaf_wr_u32((__a5), (((0x476f78) as u32)) as u32); __v });
        ({ let __a6 = (((((((((p0_).wrapping_add(((0x24) as u32)))) as u32)) as usize))) as usize); let __v = (((leaf_rd_u32((((((((((p0_).wrapping_add(((0x24) as u32)))) as u32)) as usize))) as usize))) | (((1) as u32)))); leaf_wr_u32((__a6), (((leaf_rd_u32((((((((((p0_).wrapping_add(((0x24) as u32)))) as u32)) as usize))) as usize))) | (((1) as u32)))) as u32); __v });
    }
    ({ let __a7 = (((((((((p0_).wrapping_add(((0x18) as u32)))) as u32)) as usize))) as usize); let __v = (((0) as u32)); leaf_wr_u32((__a7), (((0) as u32)) as u32); __v });
    ({ let __a8 = (((((((((p0_).wrapping_add(((0x1c) as u32)))) as u32)) as usize))) as usize); let __v = (((0) as u32)); leaf_wr_u32((__a8), (((0) as u32)) as u32); __v });
    ({ let __a9 = (((((((((p0_).wrapping_add(((0x14) as u32)))) as u32)) as usize))) as usize); let __v = (0xffffffffu32); leaf_wr_u32((__a9), (0xffffffffu32) as u32); __v });
    return;
}

// // 0x00418cc0: ghidra (inventoried as FUN_00418CC0)
pub unsafe fn Fn00418CC0(mut p0: *mut u8) {
    let mut p0: usize = p0 as usize;
    let mut p0_: u32 = ((((p0) as usize)) as u32);
    let mut uVar1: u32 = 0;
    ({ let __v = (((leaf_rd_u32((((((((((p0_).wrapping_add(((0x24) as u32)))) as u32)) as usize))) as usize))) & (0xfffffffeu32))); uVar1 = __v; __v });
    ({ let __a1 = (((((((((p0_).wrapping_add(((0x24) as u32)))) as u32)) as usize))) as usize); let __v = (uVar1); leaf_wr_u32((__a1), (uVar1) as u32); __v });
    ({ let __a2 = (((((((((p0_).wrapping_add(((0x18) as u32)))) as u32)) as usize))) as usize); let __v = (((0) as u32)); leaf_wr_u32((__a2), (((0) as u32)) as u32); __v });
    ({ let __a3 = (((((((((p0_).wrapping_add(((0x14) as u32)))) as u32)) as usize))) as usize); let __v = (0xfff0bdc1u32); leaf_wr_u32((__a3), (0xfff0bdc1u32) as u32); __v });
    ({ let __a4 = (((((((((p0_).wrapping_add(((0x1c) as u32)))) as u32)) as usize))) as usize); let __v = (((0) as u32)); leaf_wr_u32((__a4), (((0) as u32)) as u32); __v });
    ({ let __a5 = (((((((((p0_).wrapping_add(((0x20) as u32)))) as u32)) as usize))) as usize); let __v = (((0x476f78) as u32)); leaf_wr_u32((__a5), (((0x476f78) as u32)) as u32); __v });
    ({ let __a6 = (((((((((p0_).wrapping_add(((0x24) as u32)))) as u32)) as usize))) as usize); let __v = (((uVar1) | (((1) as u32)))); leaf_wr_u32((__a6), (((uVar1) | (((1) as u32)))) as u32); __v });
    ({ let __a7 = (((((((((p0_).wrapping_add(((0x18) as u32)))) as u32)) as usize))) as usize); let __v = (((0) as u32)); leaf_wr_u32((__a7), (((0) as u32)) as u32); __v });
    ({ let __a8 = (((((((((p0_).wrapping_add(((0x1c) as u32)))) as u32)) as usize))) as usize); let __v = (((0) as u32)); leaf_wr_u32((__a8), (((0) as u32)) as u32); __v });
    ({ let __a9 = (((((((((p0_).wrapping_add(((0x14) as u32)))) as u32)) as usize))) as usize); let __v = (0xffffffffu32); leaf_wr_u32((__a9), (0xffffffffu32) as u32); __v });
    ({ let __a10 = (((((((((p0_).wrapping_add(((0x34) as u32)))) as u32)) as usize))) as usize); let __v = (((1) as u32)); leaf_wr_u32((__a10), (((1) as u32)) as u32); __v });
    return;
}

// // 0x0041ac40: ghidra (inventoried as FUN_0041AC40)
pub unsafe fn Fn0041AC40(mut p0: *mut u8) {
    let mut p0: usize = p0 as usize;
    let mut p0_: u32 = ((((p0) as usize)) as u32);
    if (((((leaf_rd_u32((((((((((p0_).wrapping_add(((0x30) as u32)))) as u32)) as usize))) as usize))) & (((1) as u32)))) == (((0) as u32)))) {
        ({ let __a1 = (((((((((p0_).wrapping_add(((0x24) as u32)))) as u32)) as usize))) as usize); let __v = (((0) as u32)); leaf_wr_u32((__a1), (((0) as u32)) as u32); __v });
        ({ let __a2 = (((((((((p0_).wrapping_add(((0x20) as u32)))) as u32)) as usize))) as usize); let __v = (0xfff0bdc1u32); leaf_wr_u32((__a2), (0xfff0bdc1u32) as u32); __v });
        ({ let __a3 = (((((((((p0_).wrapping_add(((0x28) as u32)))) as u32)) as usize))) as usize); let __v = (((0) as u32)); leaf_wr_u32((__a3), (((0) as u32)) as u32); __v });
        ({ let __a4 = (((((((((p0_).wrapping_add(((0x2c) as u32)))) as u32)) as usize))) as usize); let __v = (((0x476f78) as u32)); leaf_wr_u32((__a4), (((0x476f78) as u32)) as u32); __v });
        ({ let __a5 = (((((((((p0_).wrapping_add(((0x30) as u32)))) as u32)) as usize))) as usize); let __v = (((leaf_rd_u32((((((((((p0_).wrapping_add(((0x30) as u32)))) as u32)) as usize))) as usize))) | (((1) as u32)))); leaf_wr_u32((__a5), (((leaf_rd_u32((((((((((p0_).wrapping_add(((0x30) as u32)))) as u32)) as usize))) as usize))) | (((1) as u32)))) as u32); __v });
    }
    ({ let __a6 = (((((((((p0_).wrapping_add(((0x24) as u32)))) as u32)) as usize))) as usize); let __v = (((0) as u32)); leaf_wr_u32((__a6), (((0) as u32)) as u32); __v });
    ({ let __a7 = (((((((((p0_).wrapping_add(((0x28) as u32)))) as u32)) as usize))) as usize); let __v = (((0) as u32)); leaf_wr_u32((__a7), (((0) as u32)) as u32); __v });
    ({ let __a8 = (((((((((p0_).wrapping_add(((0x20) as u32)))) as u32)) as usize))) as usize); let __v = (0xffffffffu32); leaf_wr_u32((__a8), (0xffffffffu32) as u32); __v });
    return;
}

// // 0x0043c930: ghidra (inventoried as FUN_0043C930)
pub unsafe fn Fn0043C930(mut p0: *mut u8) {
    let mut p0: usize = p0 as usize;
    let mut p0_: u32 = ((((p0) as usize)) as u32);
    ({ let __a1 = (((((((((p0_).wrapping_add(((0x2c) as u32)))) as u32)) as usize))) as usize); let __v = (((1) as u32)); leaf_wr_u32((__a1), (((1) as u32)) as u32); __v });
    if (((((leaf_rd_u32((((((((((p0_).wrapping_add(((0x40) as u32)))) as u32)) as usize))) as usize))) & (((1) as u32)))) == (((0) as u32)))) {
        ({ let __a2 = (((((((((p0_).wrapping_add(((0x34) as u32)))) as u32)) as usize))) as usize); let __v = (((0) as u32)); leaf_wr_u32((__a2), (((0) as u32)) as u32); __v });
        ({ let __a3 = (((((((((p0_).wrapping_add(((0x30) as u32)))) as u32)) as usize))) as usize); let __v = (0xfff0bdc1u32); leaf_wr_u32((__a3), (0xfff0bdc1u32) as u32); __v });
        ({ let __a4 = (((((((((p0_).wrapping_add(((0x38) as u32)))) as u32)) as usize))) as usize); let __v = (((0) as u32)); leaf_wr_u32((__a4), (((0) as u32)) as u32); __v });
        ({ let __a5 = (((((((((p0_).wrapping_add(((0x3c) as u32)))) as u32)) as usize))) as usize); let __v = (((0x476f78) as u32)); leaf_wr_u32((__a5), (((0x476f78) as u32)) as u32); __v });
        ({ let __a6 = (((((((((p0_).wrapping_add(((0x40) as u32)))) as u32)) as usize))) as usize); let __v = (((leaf_rd_u32((((((((((p0_).wrapping_add(((0x40) as u32)))) as u32)) as usize))) as usize))) | (((1) as u32)))); leaf_wr_u32((__a6), (((leaf_rd_u32((((((((((p0_).wrapping_add(((0x40) as u32)))) as u32)) as usize))) as usize))) | (((1) as u32)))) as u32); __v });
    }
    ({ let __a7 = (((((((((p0_).wrapping_add(((0x34) as u32)))) as u32)) as usize))) as usize); let __v = (((0) as u32)); leaf_wr_u32((__a7), (((0) as u32)) as u32); __v });
    ({ let __a8 = (((((((((p0_).wrapping_add(((0x38) as u32)))) as u32)) as usize))) as usize); let __v = (((0) as u32)); leaf_wr_u32((__a8), (((0) as u32)) as u32); __v });
    ({ let __a9 = (((((((((p0_).wrapping_add(((0x30) as u32)))) as u32)) as usize))) as usize); let __v = (0xffffffffu32); leaf_wr_u32((__a9), (0xffffffffu32) as u32); __v });
    return;
}

// // 0x00442010: ghidra (inventoried as FUN_00442010)
pub unsafe fn Fn00442010(mut p0: *mut u8) {
    let mut p0: usize = p0 as usize;
    let mut p0_: u32 = ((((p0) as usize)) as u32);
    if (((((leaf_rd_u32((((((((((p0_).wrapping_add(((0x20) as u32)))) as u32)) as usize))) as usize))) & (((1) as u32)))) == (((0) as u32)))) {
        ({ let __a1 = (((((((((p0_).wrapping_add(((0x14) as u32)))) as u32)) as usize))) as usize); let __v = (((0) as u32)); leaf_wr_u32((__a1), (((0) as u32)) as u32); __v });
        ({ let __a2 = (((((((((p0_).wrapping_add(((0x10) as u32)))) as u32)) as usize))) as usize); let __v = (0xfff0bdc1u32); leaf_wr_u32((__a2), (0xfff0bdc1u32) as u32); __v });
        ({ let __a3 = (((((((((p0_).wrapping_add(((0x18) as u32)))) as u32)) as usize))) as usize); let __v = (((0) as u32)); leaf_wr_u32((__a3), (((0) as u32)) as u32); __v });
        ({ let __a4 = (((((((((p0_).wrapping_add(((0x1c) as u32)))) as u32)) as usize))) as usize); let __v = (((0x476f78) as u32)); leaf_wr_u32((__a4), (((0x476f78) as u32)) as u32); __v });
        ({ let __a5 = (((((((((p0_).wrapping_add(((0x20) as u32)))) as u32)) as usize))) as usize); let __v = (((leaf_rd_u32((((((((((p0_).wrapping_add(((0x20) as u32)))) as u32)) as usize))) as usize))) | (((1) as u32)))); leaf_wr_u32((__a5), (((leaf_rd_u32((((((((((p0_).wrapping_add(((0x20) as u32)))) as u32)) as usize))) as usize))) | (((1) as u32)))) as u32); __v });
    }
    ({ let __a6 = (((((((((p0_).wrapping_add(((0x14) as u32)))) as u32)) as usize))) as usize); let __v = (((0) as u32)); leaf_wr_u32((__a6), (((0) as u32)) as u32); __v });
    ({ let __a7 = (((((((((p0_).wrapping_add(((0x18) as u32)))) as u32)) as usize))) as usize); let __v = (((0) as u32)); leaf_wr_u32((__a7), (((0) as u32)) as u32); __v });
    ({ let __a8 = (((((((((p0_).wrapping_add(((0x10) as u32)))) as u32)) as usize))) as usize); let __v = (0xffffffffu32); leaf_wr_u32((__a8), (0xffffffffu32) as u32); __v });
    return;
}

// // 0x004421e0: ghidra (inventoried as FUN_004421E0)
pub unsafe fn Fn004421E0(mut p0: *mut u8) {
    let mut p0: usize = p0 as usize;
    let mut p0_: u32 = ((((p0) as usize)) as u32);
    if (((((leaf_rd_u32((((((((((p0_).wrapping_add(((0x40) as u32)))) as u32)) as usize))) as usize))) & (((1) as u32)))) == (((0) as u32)))) {
        ({ let __a1 = (((((((((p0_).wrapping_add(((0x34) as u32)))) as u32)) as usize))) as usize); let __v = (((0) as u32)); leaf_wr_u32((__a1), (((0) as u32)) as u32); __v });
        ({ let __a2 = (((((((((p0_).wrapping_add(((0x30) as u32)))) as u32)) as usize))) as usize); let __v = (0xfff0bdc1u32); leaf_wr_u32((__a2), (0xfff0bdc1u32) as u32); __v });
        ({ let __a3 = (((((((((p0_).wrapping_add(((0x38) as u32)))) as u32)) as usize))) as usize); let __v = (((0) as u32)); leaf_wr_u32((__a3), (((0) as u32)) as u32); __v });
        ({ let __a4 = (((((((((p0_).wrapping_add(((0x3c) as u32)))) as u32)) as usize))) as usize); let __v = (((0x476f78) as u32)); leaf_wr_u32((__a4), (((0x476f78) as u32)) as u32); __v });
        ({ let __a5 = (((((((((p0_).wrapping_add(((0x40) as u32)))) as u32)) as usize))) as usize); let __v = (((leaf_rd_u32((((((((((p0_).wrapping_add(((0x40) as u32)))) as u32)) as usize))) as usize))) | (((1) as u32)))); leaf_wr_u32((__a5), (((leaf_rd_u32((((((((((p0_).wrapping_add(((0x40) as u32)))) as u32)) as usize))) as usize))) | (((1) as u32)))) as u32); __v });
    }
    ({ let __a6 = (((((((((p0_).wrapping_add(((0x34) as u32)))) as u32)) as usize))) as usize); let __v = (((0) as u32)); leaf_wr_u32((__a6), (((0) as u32)) as u32); __v });
    ({ let __a7 = (((((((((p0_).wrapping_add(((0x38) as u32)))) as u32)) as usize))) as usize); let __v = (((0) as u32)); leaf_wr_u32((__a7), (((0) as u32)) as u32); __v });
    ({ let __a8 = (((((((((p0_).wrapping_add(((0x30) as u32)))) as u32)) as usize))) as usize); let __v = (0xffffffffu32); leaf_wr_u32((__a8), (0xffffffffu32) as u32); __v });
    return;
}

// // 0x0044bc10: ghidra (inventoried as FUN_0044BC10)
pub unsafe fn Fn0044BC10(mut p0: f32, mut p1: f32) {
    let mut bVar1: bool = false;
    let mut iVar2: i32 = 0;
    let mut iVar3: i32 = 0;
    ({ let __v = (((p0) + (p1))); p0 = __v; __v });
    ({ let __v = (0); iVar2 = __v; __v });
    loop {
        if (((p0) <= (((leaf_rd_u32(((((LEAF_GLOB((0x470b18u32) as u32) as usize))) as usize))) as f32)))) {
            break;
        }
        ({ let __v = (((p0) - (((leaf_rd_u32(((((LEAF_GLOB((0x470b14u32) as u32) as usize))) as usize))) as f32)))); p0 = __v; __v });
        ({ let __v = (((iVar2).wrapping_add(1))); iVar3 = __v; __v });
        ({ let __v = (((iVar2) < (0x21))); bVar1 = __v; __v });
        ({ let __v = (iVar3); iVar2 = __v; __v });
        if !(bVar1) { break; }
    }
    loop {
        if (((((leaf_rd_u32(((((LEAF_GLOB((0x470b10u32) as u32) as usize))) as usize))) as f32)) <= (p0))) {
            return;
        }
        ({ let __v = (((p0) + (((leaf_rd_u32(((((LEAF_GLOB((0x470b14u32) as u32) as usize))) as usize))) as f32)))); p0 = __v; __v });
        ({ let __v = (((iVar2) < (0x21))); bVar1 = __v; __v });
        ({ let __v = (((iVar2).wrapping_add(1))); iVar2 = __v; __v });
        if !(bVar1) { break; }
    }
    return;
}

// // 0x0044bc70: ghidra (inventoried as FUN_0044BC70)
pub unsafe fn Fn0044BC70(mut p0: f32) {
    let mut bVar1: bool = false;
    let mut iVar2: i32 = 0;
    let mut iVar3: i32 = 0;
    ({ let __v = (0); iVar2 = __v; __v });
    loop {
        if (((p0) <= (((leaf_rd_u32(((((LEAF_GLOB((0x470b18u32) as u32) as usize))) as usize))) as f32)))) {
            break;
        }
        ({ let __v = (((p0) - (((leaf_rd_u32(((((LEAF_GLOB((0x470b14u32) as u32) as usize))) as usize))) as f32)))); p0 = __v; __v });
        ({ let __v = (((iVar2).wrapping_add(1))); iVar3 = __v; __v });
        ({ let __v = (((iVar2) < (0x21))); bVar1 = __v; __v });
        ({ let __v = (iVar3); iVar2 = __v; __v });
        if !(bVar1) { break; }
    }
    loop {
        if (((((leaf_rd_u32(((((LEAF_GLOB((0x470b10u32) as u32) as usize))) as usize))) as f32)) <= (p0))) {
            return;
        }
        ({ let __v = (((p0) + (((leaf_rd_u32(((((LEAF_GLOB((0x470b14u32) as u32) as usize))) as usize))) as f32)))); p0 = __v; __v });
        ({ let __v = (((iVar2) < (0x21))); bVar1 = __v; __v });
        ({ let __v = (((iVar2).wrapping_add(1))); iVar2 = __v; __v });
        if !(bVar1) { break; }
    }
    return;
}

// // 0x004245d0: ghidra (inventoried as FUN_004245D0)
pub unsafe fn Fn004245D0(mut p0: *mut u8) -> u32 {
    let mut p0: usize = p0 as usize;
    let mut p0_: u32 = ((((p0) as usize)) as u32);
    if (((((leaf_rd_u32((((((((((p0_).wrapping_add(((8) as u32)))) as u32)) as usize))) as usize))) != (((0) as u32)))) && (((((((leaf_rd_u8((((((((((leaf_rd_u32((((((((((p0_).wrapping_add(((8) as u32)))) as u32)) as usize))) as usize))).wrapping_add(((4) as u32)))) as u32)) as usize))) as usize))) as i32)) & (2))) != (0))))) {
        return ((1) as u32);
    }
    return ((0) as u32);
}

// // 0x004216f0: ghidra (inventoried as FUN_004216F0)
pub unsafe fn Fn004216F0() {
    ({ let __a1 = ((((LEAF_GLOB((0x491e94u32) as u32) as usize))) as usize); let __v = (((0) as u32)); leaf_wr_u32((__a1), (((0) as u32)) as u32); __v });
    ({ let __a2 = ((((LEAF_GLOB((0x491e98u32) as u32) as usize))) as usize); let __v = (((0) as u32)); leaf_wr_u32((__a2), (((0) as u32)) as u32); __v });
    ({ let __a3 = ((((LEAF_GLOB((0x491e9cu32) as u32) as usize))) as usize); let __v = (((0x447a0000) as u32)); leaf_wr_u32((__a3), (((0x447a0000) as u32)) as u32); __v });
    ({ let __a4 = ((((LEAF_GLOB((0x491ea0u32) as u32) as usize))) as usize); let __v = (((0) as u32)); leaf_wr_u32((__a4), (((0) as u32)) as u32); __v });
    ({ let __a5 = ((((LEAF_GLOB((0x491ea4u32) as u32) as usize))) as usize); let __v = (((0) as u32)); leaf_wr_u32((__a5), (((0) as u32)) as u32); __v });
    ({ let __a6 = ((((LEAF_GLOB((0x491ea8u32) as u32) as usize))) as usize); let __v = (((0) as u32)); leaf_wr_u32((__a6), (((0) as u32)) as u32); __v });
    ({ let __a7 = ((((LEAF_GLOB((0x491eacu32) as u32) as usize))) as usize); let __v = (((0) as u32)); leaf_wr_u32((__a7), (((0) as u32)) as u32); __v });
    ({ let __a8 = ((((LEAF_GLOB((0x491eb0u32) as u32) as usize))) as usize); let __v = (((0x3f800000) as u32)); leaf_wr_u32((__a8), (((0x3f800000) as u32)) as u32); __v });
    ({ let __a9 = ((((LEAF_GLOB((0x491eb4u32) as u32) as usize))) as usize); let __v = (((0) as u32)); leaf_wr_u32((__a9), (((0) as u32)) as u32); __v });
    ({ let __a10 = ((((LEAF_GLOB((0x491ed0u32) as u32) as usize))) as usize); let __v = (((0) as u32)); leaf_wr_u32((__a10), (((0) as u32)) as u32); __v });
    ({ let __a11 = ((((LEAF_GLOB((0x491ed4u32) as u32) as usize))) as usize); let __v = (((0) as u32)); leaf_wr_u32((__a11), (((0) as u32)) as u32); __v });
    ({ let __a12 = ((((LEAF_GLOB((0x491ed8u32) as u32) as usize))) as usize); let __v = (((0) as u32)); leaf_wr_u32((__a12), (((0) as u32)) as u32); __v });
    ({ let __a13 = ((((LEAF_GLOB((0x491d7cu32) as u32) as usize))) as usize); let __v = (((0) as u32)); leaf_wr_u32((__a13), (((0) as u32)) as u32); __v });
    ({ let __a14 = ((((LEAF_GLOB((0x491d80u32) as u32) as usize))) as usize); let __v = (((0) as u32)); leaf_wr_u32((__a14), (((0) as u32)) as u32); __v });
    ({ let __a15 = ((((LEAF_GLOB((0x491d88u32) as u32) as usize))) as usize); let __v = (((0) as u32)); leaf_wr_u32((__a15), (((0) as u32)) as u32); __v });
    ({ let __a16 = ((((LEAF_GLOB((0x491d90u32) as u32) as usize))) as usize); let __v = (((0) as u32)); leaf_wr_u32((__a16), (((0) as u32)) as u32); __v });
    ({ let __a17 = ((((LEAF_GLOB((0x491d84u32) as u32) as usize))) as usize); let __v = (((0x447a0000) as u32)); leaf_wr_u32((__a17), (((0x447a0000) as u32)) as u32); __v });
    ({ let __a18 = ((((LEAF_GLOB((0x491d98u32) as u32) as usize))) as usize); let __v = (((0x3f800000) as u32)); leaf_wr_u32((__a18), (((0x3f800000) as u32)) as u32); __v });
    ({ let __a19 = ((((LEAF_GLOB((0x491edcu32) as u32) as usize))) as usize); let __v = (((0x3f060a92) as u32)); leaf_wr_u32((__a19), (((0x3f060a92) as u32)) as u32); __v });
    ({ let __a20 = ((((LEAF_GLOB((0x491f60u32) as u32) as usize))) as usize); let __v = (((0) as u32)); leaf_wr_u32((__a20), (((0) as u32)) as u32); __v });
    ({ let __a21 = ((((LEAF_GLOB((0x491f64u32) as u32) as usize))) as usize); let __v = (((0) as u32)); leaf_wr_u32((__a21), (((0) as u32)) as u32); __v });
    ({ let __a22 = ((((LEAF_GLOB((0x491f68u32) as u32) as usize))) as usize); let __v = (((0x280) as u32)); leaf_wr_u32((__a22), (((0x280) as u32)) as u32); __v });
    ({ let __a23 = ((((LEAF_GLOB((0x491f6cu32) as u32) as usize))) as usize); let __v = (((0x1e0) as u32)); leaf_wr_u32((__a23), (((0x1e0) as u32)) as u32); __v });
    ({ let __a24 = ((((LEAF_GLOB((0x491f70u32) as u32) as usize))) as usize); let __v = (((0) as u32)); leaf_wr_u32((__a24), (((0) as u32)) as u32); __v });
    ({ let __a25 = ((((LEAF_GLOB((0x491f74u32) as u32) as usize))) as usize); let __v = (((0x3f800000) as u32)); leaf_wr_u32((__a25), (((0x3f800000) as u32)) as u32); __v });
    ({ let __a26 = ((((LEAF_GLOB((0x491f78u32) as u32) as usize))) as usize); let __v = (((1) as u32)); leaf_wr_u32((__a26), (((1) as u32)) as u32); __v });
    ({ let __a27 = ((((LEAF_GLOB((0x491d8cu32) as u32) as usize))) as usize); let __v = (((0) as u32)); leaf_wr_u32((__a27), (((0) as u32)) as u32); __v });
    ({ let __a28 = ((((LEAF_GLOB((0x491d94u32) as u32) as usize))) as usize); let __v = (((0) as u32)); leaf_wr_u32((__a28), (((0) as u32)) as u32); __v });
    ({ let __a29 = ((((LEAF_GLOB((0x491d9cu32) as u32) as usize))) as usize); let __v = (((0) as u32)); leaf_wr_u32((__a29), (((0) as u32)) as u32); __v });
    ({ let __a30 = ((((LEAF_GLOB((0x491dc4u32) as u32) as usize))) as usize); let __v = (((0x3f060a92) as u32)); leaf_wr_u32((__a30), (((0x3f060a92) as u32)) as u32); __v });
    ({ let __a31 = ((((LEAF_GLOB((0x491e48u32) as u32) as usize))) as usize); let __v = (((0x20) as u32)); leaf_wr_u32((__a31), (((0x20) as u32)) as u32); __v });
    ({ let __a32 = ((((LEAF_GLOB((0x491e4cu32) as u32) as usize))) as usize); let __v = (((0x10) as u32)); leaf_wr_u32((__a32), (((0x10) as u32)) as u32); __v });
    ({ let __a33 = ((((LEAF_GLOB((0x491e50u32) as u32) as usize))) as usize); let __v = (((0x180) as u32)); leaf_wr_u32((__a33), (((0x180) as u32)) as u32); __v });
    ({ let __a34 = ((((LEAF_GLOB((0x491e54u32) as u32) as usize))) as usize); let __v = (((0x1c0) as u32)); leaf_wr_u32((__a34), (((0x1c0) as u32)) as u32); __v });
    ({ let __a35 = ((((LEAF_GLOB((0x491e58u32) as u32) as usize))) as usize); let __v = (((0) as u32)); leaf_wr_u32((__a35), (((0) as u32)) as u32); __v });
    ({ let __a36 = ((((LEAF_GLOB((0x491e5cu32) as u32) as usize))) as usize); let __v = (((0x3f800000) as u32)); leaf_wr_u32((__a36), (((0x3f800000) as u32)) as u32); __v });
    ({ let __a37 = ((((LEAF_GLOB((0x491e60u32) as u32) as usize))) as usize); let __v = (((0) as u32)); leaf_wr_u32((__a37), (((0) as u32)) as u32); __v });
    ({ let __a38 = ((((LEAF_GLOB((0x491db8u32) as u32) as usize))) as usize); let __v = (((0) as u32)); leaf_wr_u32((__a38), (((0) as u32)) as u32); __v });
    ({ let __a39 = ((((LEAF_GLOB((0x491dbcu32) as u32) as usize))) as usize); let __v = (((0) as u32)); leaf_wr_u32((__a39), (((0) as u32)) as u32); __v });
    ({ let __a40 = ((((LEAF_GLOB((0x491dc0u32) as u32) as usize))) as usize); let __v = (((0) as u32)); leaf_wr_u32((__a40), (((0) as u32)) as u32); __v });
    return;
}

// // 0x00428ad0: ghidra (inventoried as FUN_00428AD0)
pub unsafe fn Fn00428AD0(mut p0: *mut u8, mut p1: *mut u8) -> u32 {
    let mut p0: usize = p0 as usize;
    let mut p1: usize = p1 as usize;
    let mut p0_: u32 = ((((p0) as usize)) as u32);
    let mut p1_: u32 = ((((p1) as usize)) as u32);
    let mut iVar1: i32 = 0;
    ({ let __a1 = (((((((((p1_).wrapping_add(((0x4c) as u32)))) as u32)) as usize))) as usize); let __v = (((0) as u32)); leaf_wr_u32((__a1), (((0) as u32)) as u32); __v });
    ({ let __v = (((leaf_rd_u32((((((((((p0_).wrapping_add(((0x3504) as u32)))) as u32)) as usize))) as usize))) as i32)); iVar1 = __v; __v });
    if (((((iVar1) != (0))) && (({ ({ let __a2 = (((((((((p1_).wrapping_add(((0x4c) as u32)))) as u32)) as usize))) as usize); let __v = (((iVar1) as u32)); leaf_wr_u32((__a2), (((iVar1) as u32)) as u32); __v }); (((leaf_rd_u32(((((LEAF_GLOB((0x470b4cu32) as u32) as usize))) as usize))) < ((leaf_rd_u32((((((((((iVar1).wrapping_add(0x1068))) as u32)) as usize))) as usize)))))) })))) {
        ({ let __a3 = (((((((((p1_).wrapping_add(((0x4c) as u32)))) as u32)) as usize))) as usize); let __v = (((0) as u32)); leaf_wr_u32((__a3), (((0) as u32)) as u32); __v });
    }
    return ((0) as u32);
}

// // 0x004086b0: ghidra (inventoried as FUN_004086B0)
pub unsafe fn Fn004086B0(mut p0: *mut u8, mut p1: f32, mut p2: f32) -> u32 {
    let mut p0: usize = p0 as usize;
    let mut p0_: u32 = ((((p0) as usize)) as u32);
    if (((((((((((((p1) + (leaf_rd_f32((((((((p0_) as u32)) as usize))) as usize))))) < (((leaf_rd_u32(((((LEAF_GLOB((0x470b40u32) as u32) as usize))) as usize))) as f32)))) == (((((p1) + (leaf_rd_f32((((((((p0_) as u32)) as usize))) as usize))))) == (((leaf_rd_u32(((((LEAF_GLOB((0x470b40u32) as u32) as usize))) as usize))) as f32)))))) && (((((leaf_rd_f32((((((((p0_) as u32)) as usize))) as usize))) - (p1))) < (((leaf_rd_u32(((((LEAF_GLOB((0x470b3cu32) as u32) as usize))) as usize))) as f32)))))) && (((((((p2) + (leaf_rd_f32((((((((((p0_).wrapping_add(((0x4) as u32)))) as u32)) as usize))) as usize))))) < (((leaf_rd_u32(((((LEAF_GLOB((0x470b04u32) as u32) as usize))) as usize))) as f32)))) == (((((p2) + (leaf_rd_f32((((((((((p0_).wrapping_add(((0x4) as u32)))) as u32)) as usize))) as usize))))) == (((leaf_rd_u32(((((LEAF_GLOB((0x470b04u32) as u32) as usize))) as usize))) as f32)))))))) && (((((leaf_rd_f32((((((((((p0_).wrapping_add(((0x4) as u32)))) as u32)) as usize))) as usize))) - (p2))) < (((leaf_rd_u32(((((LEAF_GLOB((0x470b38u32) as u32) as usize))) as usize))) as f32)))))) {
        return ((0) as u32);
    }
    return ((1) as u32);
}

// // 0x0041f7a0: ghidra (inventoried as FUN_0041F7A0)
pub unsafe fn Fn0041F7A0(mut p0: *mut u8, mut p1: f32, mut p2: f32) -> u32 {
    let mut p0: usize = p0 as usize;
    let mut p0_: u32 = ((((p0) as usize)) as u32);
    if (((((((((((((p1) + (leaf_rd_f32((((((((p0_) as u32)) as usize))) as usize))))) < (((leaf_rd_u32(((((LEAF_GLOB((0x470b40u32) as u32) as usize))) as usize))) as f32)))) == (((((p1) + (leaf_rd_f32((((((((p0_) as u32)) as usize))) as usize))))) == (((leaf_rd_u32(((((LEAF_GLOB((0x470b40u32) as u32) as usize))) as usize))) as f32)))))) && (((((leaf_rd_f32((((((((p0_) as u32)) as usize))) as usize))) - (p1))) < (((leaf_rd_u32(((((LEAF_GLOB((0x470b3cu32) as u32) as usize))) as usize))) as f32)))))) && (((((((p2) + (leaf_rd_f32((((((((((p0_).wrapping_add(((0x4) as u32)))) as u32)) as usize))) as usize))))) < (((leaf_rd_u32(((((LEAF_GLOB((0x470b04u32) as u32) as usize))) as usize))) as f32)))) == (((((p2) + (leaf_rd_f32((((((((((p0_).wrapping_add(((0x4) as u32)))) as u32)) as usize))) as usize))))) == (((leaf_rd_u32(((((LEAF_GLOB((0x470b04u32) as u32) as usize))) as usize))) as f32)))))))) && (((((leaf_rd_f32((((((((((p0_).wrapping_add(((0x4) as u32)))) as u32)) as usize))) as usize))) - (p2))) < (((leaf_rd_u32(((((LEAF_GLOB((0x470b38u32) as u32) as usize))) as usize))) as f32)))))) {
        return ((0) as u32);
    }
    return ((1) as u32);
}

// // 0x00428d70: ghidra (inventoried as FUN_00428D70)
pub unsafe fn Fn00428D70(mut p0: *mut u8, mut p1: f32, mut p2: f32) -> u32 {
    let mut p0: usize = p0 as usize;
    let mut p0_: u32 = ((((p0) as usize)) as u32);
    if (((((((((((((p1) + (leaf_rd_f32((((((((p0_) as u32)) as usize))) as usize))))) < (((leaf_rd_u32(((((LEAF_GLOB((0x470b40u32) as u32) as usize))) as usize))) as f32)))) == (((((p1) + (leaf_rd_f32((((((((p0_) as u32)) as usize))) as usize))))) == (((leaf_rd_u32(((((LEAF_GLOB((0x470b40u32) as u32) as usize))) as usize))) as f32)))))) && (((((leaf_rd_f32((((((((p0_) as u32)) as usize))) as usize))) - (p1))) < (((leaf_rd_u32(((((LEAF_GLOB((0x470b3cu32) as u32) as usize))) as usize))) as f32)))))) && (((((((p2) + (leaf_rd_f32((((((((((p0_).wrapping_add(((0x4) as u32)))) as u32)) as usize))) as usize))))) < (((leaf_rd_u32(((((LEAF_GLOB((0x470b04u32) as u32) as usize))) as usize))) as f32)))) == (((((p2) + (leaf_rd_f32((((((((((p0_).wrapping_add(((0x4) as u32)))) as u32)) as usize))) as usize))))) == (((leaf_rd_u32(((((LEAF_GLOB((0x470b04u32) as u32) as usize))) as usize))) as f32)))))))) && (((((leaf_rd_f32((((((((((p0_).wrapping_add(((0x4) as u32)))) as u32)) as usize))) as usize))) - (p2))) < (((leaf_rd_u32(((((LEAF_GLOB((0x470b38u32) as u32) as usize))) as usize))) as f32)))))) {
        return ((0) as u32);
    }
    return ((1) as u32);
}

// // 0x00436da0: ghidra (inventoried as FUN_00436DA0)
pub unsafe fn Fn00436DA0(mut p0: *mut u8, mut p1: u32) -> u32 {
    let mut p0: usize = p0 as usize;
    let mut p0_: u32 = ((((p0) as usize)) as u32);
    let mut uVar1: u16 = 0;
    let mut puVar2: u32 = 0;
    let mut iVar3: i32 = 0;
    let mut uVar4: u32 = 0;
    let mut puVar5: u32 = 0;
    let mut uVar6: u32 = 0;
    let mut uVar7: u32 = 0;
    let mut puVar8: u32 = 0;
    let mut uVar9: u32 = 0;
    let mut puVar10: u32 = 0;
    let mut uStack_14: u32 = 0;
    let mut uStack_10: u32 = 0;
    let mut uStack_8: u32 = 0;
    let mut uStack_4: u32 = 0;
    if (((leaf_rd_u32((((((((((p0_).wrapping_add(((0x100) as u32)))) as u32)) as usize))) as usize))) == (((0x15) as u32)))) {
        ({ let __v = (leaf_rd_u32((((((((((p0_).wrapping_add(((0x120) as u32)))) as u32)) as usize))) as usize))); puVar8 = __v; __v });
        ({ let __v = (((0) as u32)); uStack_14 = __v; __v });
        if (((p1) != (((0) as u32)))) {
            loop {
                ({ let __v = (leaf_rd_u32((((((((((p0_).wrapping_add(((0x104) as u32)))) as u32)) as usize))) as usize))); uVar6 = __v; __v });
                ({ let __v = (((0) as u32)); uStack_10 = __v; __v });
                if (((uVar6) != (((0) as u32)))) {
                    ({ let __v = (((puVar8).wrapping_add((((-((2) as i32))) as u32)))); puVar5 = __v; __v });
                    loop {
                        ({ let __v = (((0) as u32)); uVar4 = __v; __v });
                        if (((((leaf_rd_u8((((((((((puVar5).wrapping_add(((0x5) as u32)))) as u32)) as usize))) as usize))) as i32)) == (0))) {
                            ({ let __v = (((0) as u32)); uVar7 = __v; __v });
                            ({ let __v = (((0) as u32)); uStack_4 = __v; __v });
                            ({ let __v = (((0) as u32)); uStack_8 = __v; __v });
                            if (((((uStack_10) != (((0) as u32)))) && (((((leaf_rd_u8((((((((((puVar5).wrapping_add(((0x1) as u32)))) as u32)) as usize))) as usize))) as i32)) != (0))))) {
                                ({ let __v = (((leaf_rd_u8((((((((((puVar5).wrapping_add((((-((0x1) as i32))) as u32)))) as u32)) as usize))) as usize))) as u32)); uStack_8 = __v; __v });
                                ({ let __v = (((leaf_rd_u8((((((((puVar5) as u32)) as usize))) as usize))) as u32)); uVar4 = __v; __v });
                                ({ let __v = (((leaf_rd_u8((((((((((puVar5).wrapping_add((((-((0x2) as i32))) as u32)))) as u32)) as usize))) as usize))) as u32)); uStack_4 = __v; __v });
                                ({ let __v = (((1) as u32)); uVar7 = __v; __v });
                            }
                            if (((((uStack_10) < (((uVar6).wrapping_sub(((1) as u32)))))) && (((((leaf_rd_u8((((((((((puVar5).wrapping_add(((0x9) as u32)))) as u32)) as usize))) as usize))) as i32)) != (0))))) {
                                ({ let __v = (((uVar4).wrapping_add(((leaf_rd_u8((((((((((puVar5).wrapping_add(((0x8) as u32)))) as u32)) as usize))) as usize))) as u32)))); uVar4 = __v; __v });
                                ({ let __v = (((uStack_8).wrapping_add(((leaf_rd_u8((((((((((puVar5).wrapping_add(((0x7) as u32)))) as u32)) as usize))) as usize))) as u32)))); uStack_8 = __v; __v });
                                ({ let __v = (((uStack_4).wrapping_add(((leaf_rd_u8((((((((((puVar5).wrapping_add(((0x6) as u32)))) as u32)) as usize))) as usize))) as u32)))); uStack_4 = __v; __v });
                                ({ let __v = (((uVar7).wrapping_add(((1) as u32)))); uVar7 = __v; __v });
                            }
                            if (((((uStack_14) != (((0) as u32)))) && (({ ({ let __v = (((puVar8).wrapping_add(((((((leaf_rd_u32((((((((((p0_).wrapping_add(((0x110) as u32)))) as u32)) as usize))) as usize))).wrapping_add(((((leaf_rd_u32((((((((((p0_).wrapping_add(((0x110) as u32)))) as u32)) as usize))) as usize))) >> (0x1f))) & (3u32))))) >> (2))).wrapping_mul((((-((4) as i32))) as u32)))))); puVar2 = __v; __v }); (((((leaf_rd_u8((((((((((puVar2).wrapping_add(((0x3) as u32)))) as u32)) as usize))) as usize))) as i32)) != (0))) })))) {
                                ({ let __v = (((uVar4).wrapping_add(((leaf_rd_u8((((((((((puVar2).wrapping_add(((0x2) as u32)))) as u32)) as usize))) as usize))) as u32)))); uVar4 = __v; __v });
                                ({ let __v = (((uStack_8).wrapping_add(((leaf_rd_u8((((((((((puVar2).wrapping_add(((0x1) as u32)))) as u32)) as usize))) as usize))) as u32)))); uStack_8 = __v; __v });
                                ({ let __v = (((uStack_4).wrapping_add(((leaf_rd_u8((((((((puVar2) as u32)) as usize))) as usize))) as u32)))); uStack_4 = __v; __v });
                                ({ let __v = (((uVar7).wrapping_add(((1) as u32)))); uVar7 = __v; __v });
                            }
                            if (((((uStack_14) < (((leaf_rd_u32((((((((((p0_).wrapping_add(((0x108) as u32)))) as u32)) as usize))) as usize))).wrapping_sub(1u32))))) && (({ ({ let __v = (((((((leaf_rd_u32((((((((((p0_).wrapping_add(((0x110) as u32)))) as u32)) as usize))) as usize))).wrapping_add(((((leaf_rd_u32((((((((((p0_).wrapping_add(((0x110) as u32)))) as u32)) as usize))) as usize))) >> (0x1f))) & (3u32))))) >> (2))) as i32)); iVar3 = __v; __v }); ({ let __v = (((puVar8).wrapping_add(((((iVar3).wrapping_mul(4))) as u32)))); puVar2 = __v; __v }); (((leaf_rd_u8((((((((((puVar8).wrapping_add(((((((((iVar3).wrapping_mul(4))).wrapping_add(3))).wrapping_mul(1))) as u32)))) as u32)) as usize))) as usize))) != (((0i8) as u8)))) })))) {
                                ({ let __v = (((uVar4).wrapping_add(((leaf_rd_u8((((((((((puVar2).wrapping_add(((0x2) as u32)))) as u32)) as usize))) as usize))) as u32)))); uVar4 = __v; __v });
                                ({ let __v = (((uStack_8).wrapping_add(((leaf_rd_u8((((((((((puVar2).wrapping_add(((0x1) as u32)))) as u32)) as usize))) as usize))) as u32)))); uStack_8 = __v; __v });
                                ({ let __v = (((uStack_4).wrapping_add(((leaf_rd_u8((((((((puVar2) as u32)) as usize))) as usize))) as u32)))); uStack_4 = __v; __v });
                                ({ let __v = (((uVar7).wrapping_add(((1) as u32)))); uVar7 = __v; __v });
                            }
                            if (((((1) as u32)) < (uVar7))) {
                                ({ let __v = (((uVar4) / (uVar7))); uVar4 = __v; __v });
                                ({ let __v = (((uStack_8) / (uVar7))); uStack_8 = __v; __v });
                                ({ let __v = (((uStack_4) / (uVar7))); uStack_4 = __v; __v });
                            }
                            ({ let __a1 = (((((((((puVar5).wrapping_add(((0x4) as u32)))) as u32)) as usize))) as usize); let __v = (((uVar4) as u8)); leaf_wr_u8((__a1), (((uVar4) as u8)) as u8); __v });
                            ({ let __a2 = (((((((((puVar5).wrapping_add(((0x3) as u32)))) as u32)) as usize))) as usize); let __v = (((uStack_8) as u8)); leaf_wr_u8((__a2), (((uStack_8) as u8)) as u8); __v });
                            ({ let __a3 = (((((((puVar8) as u32)) as usize))) as usize); let __v = (((uStack_4) as u8)); leaf_wr_u8((__a3), (((uStack_4) as u8)) as u8); __v });
                        }
                        ({ let __v = (leaf_rd_u32((((((((((p0_).wrapping_add(((0x104) as u32)))) as u32)) as usize))) as usize))); uVar6 = __v; __v });
                        ({ let __v = (((puVar8).wrapping_add(((4) as u32)))); puVar8 = __v; __v });
                        ({ let __v = (((puVar5).wrapping_add(((4) as u32)))); puVar5 = __v; __v });
                        ({ let __v = (((uStack_10).wrapping_add(((1) as u32)))); uStack_10 = __v; __v });
                        if !(((uStack_10) < (uVar6))) { break; }
                    }
                }
                ({ let __v = (((uStack_14).wrapping_add(((1) as u32)))); uStack_14 = __v; __v });
                if !(((uStack_14) < (p1))) { break; }
            }
        }
    } else {
        if (((leaf_rd_u32((((((((((p0_).wrapping_add(((0x100) as u32)))) as u32)) as usize))) as usize))) == (((0x1a) as u32)))) {
            ({ let __v = (leaf_rd_u32((((((((((p0_).wrapping_add(((0x120) as u32)))) as u32)) as usize))) as usize))); puVar10 = __v; __v });
            ({ let __v = (((0) as u32)); uStack_14 = __v; __v });
            if (((p1) != (((0) as u32)))) {
                loop {
                    ({ let __v = (leaf_rd_u32((((((((((p0_).wrapping_add(((0x104) as u32)))) as u32)) as usize))) as usize))); uVar6 = __v; __v });
                    ({ let __v = (((0) as u32)); uStack_10 = __v; __v });
                    if (((uVar6) != (((0) as u32)))) {
                        loop {
                            if (((((((leaf_rd_u16((((((((puVar10) as u32)) as usize))) as usize))) as i32)) & (0xf000))) == (0))) {
                                ({ let __v = (((0) as u32)); uVar4 = __v; __v });
                                ({ let __v = (((0) as u32)); uVar7 = __v; __v });
                                ({ let __v = (((0) as u32)); uVar9 = __v; __v });
                                ({ let __v = (((0) as u32)); uStack_4 = __v; __v });
                                if (((uStack_10) != (((0) as u32)))) {
                                    ({ let __v = (leaf_rd_u16((((((((((puVar10).wrapping_add((((-((0x2) as i32))) as u32)))) as u32)) as usize))) as usize))); uVar1 = __v; __v });
                                    if (((((((uVar1) as i32)) & (0xf000))) != (0))) {
                                        ({ let __v = (((((((((uVar1) >> (8))) as i32)) & (0xf))) as u32)); uVar4 = __v; __v });
                                        ({ let __v = (((((((((uVar1) >> (4))) as i32)) & (0xf))) as u32)); uVar7 = __v; __v });
                                        ({ let __v = (((((((uVar1) as i32)) & (0xf))) as u32)); uStack_4 = __v; __v });
                                        ({ let __v = (((1) as u32)); uVar9 = __v; __v });
                                    }
                                }
                                if (((uStack_10) < (((uVar6).wrapping_sub(((1) as u32)))))) {
                                    ({ let __v = (leaf_rd_u16((((((((((puVar10).wrapping_add(((0x2) as u32)))) as u32)) as usize))) as usize))); uVar1 = __v; __v });
                                    if (((((((uVar1) as i32)) & (0xf000))) != (0))) {
                                        ({ let __v = (((uVar4).wrapping_add(((((((((uVar1) >> (8))) as i32)) & (0xf))) as u32)))); uVar4 = __v; __v });
                                        ({ let __v = (((uVar7).wrapping_add(((((((((uVar1) >> (4))) as i32)) & (0xf))) as u32)))); uVar7 = __v; __v });
                                        ({ let __v = (((uStack_4).wrapping_add(((((((uVar1) as i32)) & (0xf))) as u32)))); uStack_4 = __v; __v });
                                        ({ let __v = (((uVar9).wrapping_add(((1) as u32)))); uVar9 = __v; __v });
                                    }
                                }
                                if (((uStack_14) != (((0) as u32)))) {
                                    ({ let __v = (leaf_rd_u16((((((((((puVar10).wrapping_add(((((((leaf_rd_u32((((((((((p0_).wrapping_add(((0x110) as u32)))) as u32)) as usize))) as usize))) / (((2) as u32)))).wrapping_neg())).wrapping_mul(((2) as u32)))))) as u32)) as usize))) as usize))); uVar1 = __v; __v });
                                    if (((((((uVar1) as i32)) & (0xf000))) != (0))) {
                                        ({ let __v = (((uVar4).wrapping_add(((((((((uVar1) >> (8))) as i32)) & (0xf))) as u32)))); uVar4 = __v; __v });
                                        ({ let __v = (((uVar7).wrapping_add(((((((((uVar1) >> (4))) as i32)) & (0xf))) as u32)))); uVar7 = __v; __v });
                                        ({ let __v = (((uStack_4).wrapping_add(((((((uVar1) as i32)) & (0xf))) as u32)))); uStack_4 = __v; __v });
                                        ({ let __v = (((uVar9).wrapping_add(((1) as u32)))); uVar9 = __v; __v });
                                    }
                                }
                                if (((((uStack_14) < (((leaf_rd_u32((((((((((p0_).wrapping_add(((0x108) as u32)))) as u32)) as usize))) as usize))).wrapping_sub(1u32))))) && (({ ({ let __v = (leaf_rd_u16((((((((((puVar10).wrapping_add(((((leaf_rd_u32((((((((((p0_).wrapping_add(((0x110) as u32)))) as u32)) as usize))) as usize))) / (((2) as u32)))).wrapping_mul(((2) as u32)))))) as u32)) as usize))) as usize))); uVar1 = __v; __v }); (((((((uVar1) as i32)) & (0xf000))) != (0))) })))) {
                                    ({ let __v = (((uVar4).wrapping_add(((((((((uVar1) >> (8))) as i32)) & (0xf))) as u32)))); uVar4 = __v; __v });
                                    ({ let __v = (((uVar7).wrapping_add(((((((((uVar1) >> (4))) as i32)) & (0xf))) as u32)))); uVar7 = __v; __v });
                                    ({ let __v = (((uStack_4).wrapping_add(((((((uVar1) as i32)) & (0xf))) as u32)))); uStack_4 = __v; __v });
                                    ({ let __v = (((uVar9).wrapping_add(((1) as u32)))); uVar9 = __v; __v });
                                }
                                if (((((1) as u32)) < (uVar9))) {
                                    ({ let __v = (((uVar4) / (uVar9))); uVar4 = __v; __v });
                                    ({ let __v = (((uVar7) / (uVar9))); uVar7 = __v; __v });
                                    ({ let __v = (((uStack_4) / (uVar9))); uStack_4 = __v; __v });
                                }
                                ({ let __v = (((((uStack_4) & (0xffffff00u32))) | (((((((uStack_4) >> (1))) << (0))) & (0xffu32))))); uStack_4 = __v; __v });
                                ({ let __a4 = (((((((puVar10) as u32)) as usize))) as usize); let __v = (((((((((((((((((uVar4) >> (1))) & (0xffffff0fu32))) << (4))) | (((((uVar7) >> (1))) & (0xffffff0fu32))))) << (4))) | (((((((leaf_rd_u16((((((((puVar10) as u32)) as usize))) as usize))) as i32)) & (0xf000))) as u32)))) | (((uStack_4) & (((0xf) as u32)))))) as u16)); leaf_wr_u16((__a4), (((((((((((((((((uVar4) >> (1))) & (0xffffff0fu32))) << (4))) | (((((uVar7) >> (1))) & (0xffffff0fu32))))) << (4))) | (((((((leaf_rd_u16((((((((puVar10) as u32)) as usize))) as usize))) as i32)) & (0xf000))) as u32)))) | (((uStack_4) & (((0xf) as u32)))))) as u16)) as u16); __v });
                            }
                            ({ let __v = (leaf_rd_u32((((((((((p0_).wrapping_add(((0x104) as u32)))) as u32)) as usize))) as usize))); uVar6 = __v; __v });
                            ({ let __v = (((puVar10).wrapping_add(((0x2) as u32)))); puVar10 = __v; __v });
                            ({ let __v = (((uStack_10).wrapping_add(((1) as u32)))); uStack_10 = __v; __v });
                            if !(((uStack_10) < (uVar6))) { break; }
                        }
                    }
                    ({ let __v = (((uStack_14).wrapping_add(((1) as u32)))); uStack_14 = __v; __v });
                    if !(((uStack_14) < (p1))) { break; }
                }
                return ((1) as u32);
            }
        }
    }
    return ((1) as u32);
}

// // 0x004088c0: ghidra (inventoried as FUN_004088C0)
pub unsafe fn Fn004088C0(mut p0: u32, mut p1: i32) -> i32 {
    let mut iVar1: i32 = 0;
    let mut iVar2: i32 = 0;
    ({ let __v = (0); iVar1 = __v; __v });
    ({ let __v = (0); iVar2 = __v; __v });
    loop {
        if (((((leaf_rd_i8((((((((((((iVar2) as u32)).wrapping_add((((((LEAF_GLOB((0x4743c0u32) as u32) as usize)) as usize)) as u32)))) as u32)) as usize))) as usize))) as i32)) == (p1))) {
            ({ let __v = (((iVar1).wrapping_add(1))); iVar1 = __v; __v });
        }
        if (((((leaf_rd_i8((((((((((((iVar2) as u32)).wrapping_add((((((LEAF_GLOB((0x4743c1u32) as u32) as usize)) as usize)) as u32)))) as u32)) as usize))) as usize))) as i32)) == (p1))) {
            ({ let __v = (((iVar1).wrapping_add(1))); iVar1 = __v; __v });
        }
        if (((((leaf_rd_i8((((((((((((iVar2) as u32)).wrapping_add((((((LEAF_GLOB((0x4743c2u32) as u32) as usize)) as usize)) as u32)))) as u32)) as usize))) as usize))) as i32)) == (p1))) {
            ({ let __v = (((iVar1).wrapping_add(1))); iVar1 = __v; __v });
        }
        if (((((leaf_rd_i8((((((((((((iVar2) as u32)).wrapping_add((((((LEAF_GLOB((0x4743c3u32) as u32) as usize)) as usize)) as u32)))) as u32)) as usize))) as usize))) as i32)) == (p1))) {
            ({ let __v = (((iVar1).wrapping_add(1))); iVar1 = __v; __v });
        }
        if (((((leaf_rd_i8((((((((((((iVar2) as u32)).wrapping_add((((((LEAF_GLOB((0x4743c4u32) as u32) as usize)) as usize)) as u32)))) as u32)) as usize))) as usize))) as i32)) == (p1))) {
            ({ let __v = (((iVar1).wrapping_add(1))); iVar1 = __v; __v });
        }
        ({ let __v = (((iVar2).wrapping_add(5))); iVar2 = __v; __v });
        if !(((iVar2) < (0x6e))) { break; }
    }
    return ((iVar1) as i32);
}

// // 0x00418d40: ghidra (inventoried as FUN_00418D40)
pub unsafe fn Fn00418D40(mut p0: u32, mut p1: *mut u8) -> u32 {
    let mut p1: usize = p1 as usize;
    let mut p1_: u32 = ((((p1) as usize)) as u32);
    let mut iVar1: i32 = 0;
    let mut puVar2: u32 = 0;
    ({ let __v = (p1_); puVar2 = __v; __v });
    {
        ({ let __v = (0x6a); iVar1 = __v; __v });
        while (((iVar1) != (0))) {
            ({ let __a1 = (((((((puVar2) as u32)) as usize))) as usize); let __v = (((0) as u32)); leaf_wr_u32((__a1), (((0) as u32)) as u32); __v });
            ({ let __v = (((puVar2).wrapping_add(((0x4) as u32)))); puVar2 = __v; __v });
            ({ let __v = (((iVar1).wrapping_add((-((1) as i32))))); iVar1 = __v; __v });
        }
    }
    ({ let __a2 = (((((((p1_) as u32)) as usize))) as usize); let __v = (((leaf_rd_u32((((((((p1_) as u32)) as usize))) as usize))) | (((2) as u32)))); leaf_wr_u32((__a2), (((leaf_rd_u32((((((((p1_) as u32)) as usize))) as usize))) | (((2) as u32)))) as u32); __v });
    ({ let __a3 = (((((((((p1_).wrapping_add(((0x18) as u32)))) as u32)) as usize))) as usize); let __v = (p1_); leaf_wr_u32((__a3), (p1_) as u32); __v });
    ({ let __a4 = (((((((((p1_).wrapping_add(((0x24) as u32)))) as u32)) as usize))) as usize); let __v = (p1_); leaf_wr_u32((__a4), (p1_) as u32); __v });
    ({ let __a5 = (((((((((p1_).wrapping_add(((0x1c) as u32)))) as u32)) as usize))) as usize); let __v = (((0) as u32)); leaf_wr_u32((__a5), (((0) as u32)) as u32); __v });
    ({ let __a6 = (((((((((p1_).wrapping_add(((0x20) as u32)))) as u32)) as usize))) as usize); let __v = (((0) as u32)); leaf_wr_u32((__a6), (((0) as u32)) as u32); __v });
    ({ let __a7 = (((((((((p1_).wrapping_add(((0x28) as u32)))) as u32)) as usize))) as usize); let __v = (((0) as u32)); leaf_wr_u32((__a7), (((0) as u32)) as u32); __v });
    ({ let __a8 = (((((((((p1_).wrapping_add(((0x2c) as u32)))) as u32)) as usize))) as usize); let __v = (((0) as u32)); leaf_wr_u32((__a8), (((0) as u32)) as u32); __v });
    ({ let __a9 = (((((((((p1_).wrapping_add(((0x30) as u32)))) as u32)) as usize))) as usize); let __v = (p1_); leaf_wr_u32((__a9), (p1_) as u32); __v });
    ({ let __a10 = (((((((((p1_).wrapping_add(((0x34) as u32)))) as u32)) as usize))) as usize); let __v = (((0) as u32)); leaf_wr_u32((__a10), (((0) as u32)) as u32); __v });
    ({ let __a11 = (((((((((p1_).wrapping_add(((0x38) as u32)))) as u32)) as usize))) as usize); let __v = (((0) as u32)); leaf_wr_u32((__a11), (((0) as u32)) as u32); __v });
    ({ let __a12 = (((((((((p1_).wrapping_add(((0x3c) as u32)))) as u32)) as usize))) as usize); let __v = (p1_); leaf_wr_u32((__a12), (p1_) as u32); __v });
    ({ let __a13 = (((((((((p1_).wrapping_add(((0x40) as u32)))) as u32)) as usize))) as usize); let __v = (((0) as u32)); leaf_wr_u32((__a13), (((0) as u32)) as u32); __v });
    ({ let __a14 = (((((((((p1_).wrapping_add(((0x44) as u32)))) as u32)) as usize))) as usize); let __v = (((0) as u32)); leaf_wr_u32((__a14), (((0) as u32)) as u32); __v });
    ({ let __a15 = (((((((((p1_).wrapping_add(((0x48) as u32)))) as u32)) as usize))) as usize); let __v = (p1_); leaf_wr_u32((__a15), (p1_) as u32); __v });
    ({ let __a16 = (((((((((p1_).wrapping_add(((0x4c) as u32)))) as u32)) as usize))) as usize); let __v = (((0) as u32)); leaf_wr_u32((__a16), (((0) as u32)) as u32); __v });
    ({ let __a17 = (((((((((p1_).wrapping_add(((0x50) as u32)))) as u32)) as usize))) as usize); let __v = (((0) as u32)); leaf_wr_u32((__a17), (((0) as u32)) as u32); __v });
    ({ let __a18 = (((((((((p1_).wrapping_add(((0x54) as u32)))) as u32)) as usize))) as usize); let __v = (p1_); leaf_wr_u32((__a18), (p1_) as u32); __v });
    ({ let __a19 = (((((((((p1_).wrapping_add(((0x58) as u32)))) as u32)) as usize))) as usize); let __v = (((0) as u32)); leaf_wr_u32((__a19), (((0) as u32)) as u32); __v });
    ({ let __a20 = (((((((((p1_).wrapping_add(((0x5c) as u32)))) as u32)) as usize))) as usize); let __v = (((0) as u32)); leaf_wr_u32((__a20), (((0) as u32)) as u32); __v });
    ({ let __a21 = (((((((((p1_).wrapping_add(((0x60) as u32)))) as u32)) as usize))) as usize); let __v = (p1_); leaf_wr_u32((__a21), (p1_) as u32); __v });
    ({ let __a22 = (((((((((p1_).wrapping_add(((0x64) as u32)))) as u32)) as usize))) as usize); let __v = (((0) as u32)); leaf_wr_u32((__a22), (((0) as u32)) as u32); __v });
    ({ let __a23 = (((((((((p1_).wrapping_add(((0x68) as u32)))) as u32)) as usize))) as usize); let __v = (((0) as u32)); leaf_wr_u32((__a23), (((0) as u32)) as u32); __v });
    ({ let __a24 = (((((((((p1_).wrapping_add(((0x6c) as u32)))) as u32)) as usize))) as usize); let __v = (p1_); leaf_wr_u32((__a24), (p1_) as u32); __v });
    ({ let __a25 = (((((((((p1_).wrapping_add(((0x70) as u32)))) as u32)) as usize))) as usize); let __v = (((0) as u32)); leaf_wr_u32((__a25), (((0) as u32)) as u32); __v });
    ({ let __a26 = (((((((((p1_).wrapping_add(((0x74) as u32)))) as u32)) as usize))) as usize); let __v = (((0) as u32)); leaf_wr_u32((__a26), (((0) as u32)) as u32); __v });
    ({ let __a27 = (((((((((p1_).wrapping_add(((0x78) as u32)))) as u32)) as usize))) as usize); let __v = (p1_); leaf_wr_u32((__a27), (p1_) as u32); __v });
    ({ let __a28 = (((((((((p1_).wrapping_add(((0x84) as u32)))) as u32)) as usize))) as usize); let __v = (p1_); leaf_wr_u32((__a28), (p1_) as u32); __v });
    ({ let __a29 = (((((((((p1_).wrapping_add(((0x7c) as u32)))) as u32)) as usize))) as usize); let __v = (((0) as u32)); leaf_wr_u32((__a29), (((0) as u32)) as u32); __v });
    ({ let __a30 = (((((((((p1_).wrapping_add(((0x80) as u32)))) as u32)) as usize))) as usize); let __v = (((0) as u32)); leaf_wr_u32((__a30), (((0) as u32)) as u32); __v });
    ({ let __a31 = (((((((((p1_).wrapping_add(((0x88) as u32)))) as u32)) as usize))) as usize); let __v = (((0) as u32)); leaf_wr_u32((__a31), (((0) as u32)) as u32); __v });
    ({ let __a32 = (((((((((p1_).wrapping_add(((0x8c) as u32)))) as u32)) as usize))) as usize); let __v = (((0) as u32)); leaf_wr_u32((__a32), (((0) as u32)) as u32); __v });
    ({ let __a33 = (((((((((p1_).wrapping_add(((0x90) as u32)))) as u32)) as usize))) as usize); let __v = (p1_); leaf_wr_u32((__a33), (p1_) as u32); __v });
    ({ let __a34 = (((((((((p1_).wrapping_add(((0x94) as u32)))) as u32)) as usize))) as usize); let __v = (((0) as u32)); leaf_wr_u32((__a34), (((0) as u32)) as u32); __v });
    ({ let __a35 = (((((((((p1_).wrapping_add(((0x98) as u32)))) as u32)) as usize))) as usize); let __v = (((0) as u32)); leaf_wr_u32((__a35), (((0) as u32)) as u32); __v });
    ({ let __a36 = (((((((((p1_).wrapping_add(((0x9c) as u32)))) as u32)) as usize))) as usize); let __v = (p1_); leaf_wr_u32((__a36), (p1_) as u32); __v });
    ({ let __a37 = (((((((((p1_).wrapping_add(((0xa0) as u32)))) as u32)) as usize))) as usize); let __v = (((0) as u32)); leaf_wr_u32((__a37), (((0) as u32)) as u32); __v });
    ({ let __a38 = (((((((((p1_).wrapping_add(((0xa4) as u32)))) as u32)) as usize))) as usize); let __v = (((0) as u32)); leaf_wr_u32((__a38), (((0) as u32)) as u32); __v });
    ({ let __a39 = (((((((((p1_).wrapping_add(((0xa8) as u32)))) as u32)) as usize))) as usize); let __v = (p1_); leaf_wr_u32((__a39), (p1_) as u32); __v });
    ({ let __a40 = (((((((((p1_).wrapping_add(((0xac) as u32)))) as u32)) as usize))) as usize); let __v = (((0) as u32)); leaf_wr_u32((__a40), (((0) as u32)) as u32); __v });
    ({ let __a41 = (((((((((p1_).wrapping_add(((0xb0) as u32)))) as u32)) as usize))) as usize); let __v = (((0) as u32)); leaf_wr_u32((__a41), (((0) as u32)) as u32); __v });
    ({ let __a42 = (((((((((p1_).wrapping_add(((0xb4) as u32)))) as u32)) as usize))) as usize); let __v = (p1_); leaf_wr_u32((__a42), (p1_) as u32); __v });
    ({ let __a43 = (((((((((p1_).wrapping_add(((0xb8) as u32)))) as u32)) as usize))) as usize); let __v = (((0) as u32)); leaf_wr_u32((__a43), (((0) as u32)) as u32); __v });
    ({ let __a44 = (((((((((p1_).wrapping_add(((0xbc) as u32)))) as u32)) as usize))) as usize); let __v = (((0) as u32)); leaf_wr_u32((__a44), (((0) as u32)) as u32); __v });
    ({ let __a45 = (((((((((p1_).wrapping_add(((0xc0) as u32)))) as u32)) as usize))) as usize); let __v = (p1_); leaf_wr_u32((__a45), (p1_) as u32); __v });
    ({ let __a46 = (((((((((p1_).wrapping_add(((0xc4) as u32)))) as u32)) as usize))) as usize); let __v = (((0) as u32)); leaf_wr_u32((__a46), (((0) as u32)) as u32); __v });
    ({ let __a47 = (((((((((p1_).wrapping_add(((0xc8) as u32)))) as u32)) as usize))) as usize); let __v = (((0) as u32)); leaf_wr_u32((__a47), (((0) as u32)) as u32); __v });
    ({ let __a48 = (((((((((p1_).wrapping_add(((0xcc) as u32)))) as u32)) as usize))) as usize); let __v = (p1_); leaf_wr_u32((__a48), (p1_) as u32); __v });
    ({ let __a49 = (((((((((p1_).wrapping_add(((0xd0) as u32)))) as u32)) as usize))) as usize); let __v = (((0) as u32)); leaf_wr_u32((__a49), (((0) as u32)) as u32); __v });
    ({ let __a50 = (((((((((p1_).wrapping_add(((0xd4) as u32)))) as u32)) as usize))) as usize); let __v = (((0) as u32)); leaf_wr_u32((__a50), (((0) as u32)) as u32); __v });
    ({ let __a51 = ((((LEAF_GLOB((0x477814u32) as u32) as usize))) as usize); let __v = (p1_); leaf_wr_u32((__a51), (p1_) as u32); __v });
    return ((p1_) as u32);
}

// // 0x0042c920: ghidra (inventoried as FUN_0042C920)
pub unsafe fn Fn0042C920(mut p0: u32, mut p1: *mut u8) -> u32 {
    let mut p1: usize = p1 as usize;
    let mut p1_: u32 = ((((p1) as usize)) as u32);
    let mut iVar1: i32 = 0;
    let mut puVar2: u32 = 0;
    ({ let __a1 = (((((((p1_) as u32)) as usize))) as usize); let __v = (((0x46ecf0) as u32)); leaf_wr_u32((__a1), (((0x46ecf0) as u32)) as u32); __v });
    ({ let __a2 = (((((((((p1_).wrapping_add(((0xb0) as u32)))) as u32)) as usize))) as usize); let __v = (((0) as u32)); leaf_wr_u32((__a2), (((0) as u32)) as u32); __v });
    ({ let __a3 = (((((((((p1_).wrapping_add(((0x24) as u32)))) as u32)) as usize))) as usize); let __v = (((0) as u32)); leaf_wr_u32((__a3), (((0) as u32)) as u32); __v });
    ({ let __a4 = (((((((((p1_).wrapping_add(((0xf8) as u32)))) as u32)) as usize))) as usize); let __v = (((0) as u32)); leaf_wr_u32((__a4), (((0) as u32)) as u32); __v });
    ({ let __a5 = (((((((((p1_).wrapping_add(((0xf4) as u32)))) as u32)) as usize))) as usize); let __v = (((1) as u32)); leaf_wr_u32((__a5), (((1) as u32)) as u32); __v });
    ({ let __a6 = (((((((((p1_).wrapping_add(((0x2c) as u32)))) as u32)) as usize))) as usize); let __v = (((999) as u32)); leaf_wr_u32((__a6), (((999) as u32)) as u32); __v });
    ({ let __a7 = (((((((((p1_).wrapping_add(((0x188) as u32)))) as u32)) as usize))) as usize); let __v = (((0) as u32)); leaf_wr_u32((__a7), (((0) as u32)) as u32); __v });
    ({ let __a8 = (((((((((p1_).wrapping_add(((0xfc) as u32)))) as u32)) as usize))) as usize); let __v = (((0) as u32)); leaf_wr_u32((__a8), (((0) as u32)) as u32); __v });
    ({ let __a9 = (((((((((p1_).wrapping_add(((0x1d0) as u32)))) as u32)) as usize))) as usize); let __v = (((0) as u32)); leaf_wr_u32((__a9), (((0) as u32)) as u32); __v });
    ({ let __a10 = (((((((((p1_).wrapping_add(((0x1cc) as u32)))) as u32)) as usize))) as usize); let __v = (((1) as u32)); leaf_wr_u32((__a10), (((1) as u32)) as u32); __v });
    ({ let __a11 = (((((((((p1_).wrapping_add(((0x104) as u32)))) as u32)) as usize))) as usize); let __v = (((999) as u32)); leaf_wr_u32((__a11), (((999) as u32)) as u32); __v });
    ({ let __a12 = (((((((((p1_).wrapping_add(((0x260) as u32)))) as u32)) as usize))) as usize); let __v = (((0) as u32)); leaf_wr_u32((__a12), (((0) as u32)) as u32); __v });
    ({ let __a13 = (((((((((p1_).wrapping_add(((0x1d4) as u32)))) as u32)) as usize))) as usize); let __v = (((0) as u32)); leaf_wr_u32((__a13), (((0) as u32)) as u32); __v });
    ({ let __a14 = (((((((((p1_).wrapping_add(((0x2a8) as u32)))) as u32)) as usize))) as usize); let __v = (((0) as u32)); leaf_wr_u32((__a14), (((0) as u32)) as u32); __v });
    ({ let __a15 = (((((((((p1_).wrapping_add(((0x2a4) as u32)))) as u32)) as usize))) as usize); let __v = (((1) as u32)); leaf_wr_u32((__a15), (((1) as u32)) as u32); __v });
    ({ let __a16 = (((((((((p1_).wrapping_add(((0x1dc) as u32)))) as u32)) as usize))) as usize); let __v = (((999) as u32)); leaf_wr_u32((__a16), (((999) as u32)) as u32); __v });
    ({ let __a17 = (((((((((p1_).wrapping_add(((0x2c0) as u32)))) as u32)) as usize))) as usize); let __v = (((leaf_rd_u32((((((((((p1_).wrapping_add(((0x2c0) as u32)))) as u32)) as usize))) as usize))) & (0xfffffffeu32))); leaf_wr_u32((__a17), (((leaf_rd_u32((((((((((p1_).wrapping_add(((0x2c0) as u32)))) as u32)) as usize))) as usize))) & (0xfffffffeu32))) as u32); __v });
    ({ let __a18 = (((((((((p1_).wrapping_add(((0x5980) as u32)))) as u32)) as usize))) as usize); let __v = (((0) as u32)); leaf_wr_u32((__a18), (((0) as u32)) as u32); __v });
    ({ let __a19 = (((((((((p1_).wrapping_add(((0x58f4) as u32)))) as u32)) as usize))) as usize); let __v = (((0) as u32)); leaf_wr_u32((__a19), (((0) as u32)) as u32); __v });
    ({ let __a20 = (((((((((p1_).wrapping_add(((0x59c8) as u32)))) as u32)) as usize))) as usize); let __v = (((0) as u32)); leaf_wr_u32((__a20), (((0) as u32)) as u32); __v });
    ({ let __a21 = (((((((((p1_).wrapping_add(((0x58fc) as u32)))) as u32)) as usize))) as usize); let __v = (((999) as u32)); leaf_wr_u32((__a21), (((999) as u32)) as u32); __v });
    ({ let __a22 = (((((((((p1_).wrapping_add(((0x59c4) as u32)))) as u32)) as usize))) as usize); let __v = (((1) as u32)); leaf_wr_u32((__a22), (((1) as u32)) as u32); __v });
    ({ let __a23 = (((((((((p1_).wrapping_add(((0x5ab4) as u32)))) as u32)) as usize))) as usize); let __v = (((0) as u32)); leaf_wr_u32((__a23), (((0) as u32)) as u32); __v });
    ({ let __a24 = (((((((((p1_).wrapping_add(((0x5ab8) as u32)))) as u32)) as usize))) as usize); let __v = (((0) as u32)); leaf_wr_u32((__a24), (((0) as u32)) as u32); __v });
    ({ let __a25 = (((((((((p1_).wrapping_add(((0x5abc) as u32)))) as u32)) as usize))) as usize); let __v = (((0) as u32)); leaf_wr_u32((__a25), (((0) as u32)) as u32); __v });
    ({ let __a26 = (((((((((p1_).wrapping_add(((0x5ac0) as u32)))) as u32)) as usize))) as usize); let __v = (((0) as u32)); leaf_wr_u32((__a26), (((0) as u32)) as u32); __v });
    ({ let __a27 = (((((((((p1_).wrapping_add(((0x5ab0) as u32)))) as u32)) as usize))) as usize); let __v = (((0x4703e4) as u32)); leaf_wr_u32((__a27), (((0x4703e4) as u32)) as u32); __v });
    ({ let __v = (p1_); puVar2 = __v; __v });
    {
        ({ let __v = (0x16b3); iVar1 = __v; __v });
        while (((iVar1) != (0))) {
            ({ let __a28 = (((((((puVar2) as u32)) as usize))) as usize); let __v = (((0) as u32)); leaf_wr_u32((__a28), (((0) as u32)) as u32); __v });
            ({ let __v = (((puVar2).wrapping_add(((0x4) as u32)))); puVar2 = __v; __v });
            ({ let __v = (((iVar1).wrapping_add((-((1) as i32))))); iVar1 = __v; __v });
        }
    }
    ({ let __a29 = (((((((((p1_).wrapping_add(((0x4) as u32)))) as u32)) as usize))) as usize); let __v = (((leaf_rd_u32((((((((((p1_).wrapping_add(((0x4) as u32)))) as u32)) as usize))) as usize))) | (((2) as u32)))); leaf_wr_u32((__a29), (((leaf_rd_u32((((((((((p1_).wrapping_add(((0x4) as u32)))) as u32)) as usize))) as usize))) | (((2) as u32)))) as u32); __v });
    ({ let __a30 = ((((LEAF_GLOB((0x47784cu32) as u32) as usize))) as usize); let __v = (p1_); leaf_wr_u32((__a30), (p1_) as u32); __v });
    return ((p1_) as u32);
}

// // 0x0040c6b0: ghidra (inventoried as FUN_0040C6B0)
pub unsafe fn Fn0040C6B0() -> f64 {
    return ((leaf_rd_u32(((((LEAF_GLOB((0x470b04u32) as u32) as usize))) as usize))) as f64);
}

// // 0x004505b0: ghidra (inventoried as FUN_004505B0)
pub unsafe fn Fn004505B0(mut p0: *mut u8, mut p1: u32, mut p2: i8, mut p3: u32, mut p4: *mut u8) -> u32 {
    let mut p0: usize = p0 as usize;
    let mut p4: usize = p4 as usize;
    let mut p0_: u32 = ((((p0) as usize)) as u32);
    let mut p4_: u32 = ((((p4) as usize)) as u32);
    let mut uVar1: u32 = 0;
    let mut puVar2: u32 = 0;
    if (((((0xfff) as u32)) < (((leaf_rd_u32((((((((((p0_).wrapping_add(((0x1000) as u32)))) as u32)) as usize))) as usize))).wrapping_add(p3))))) {
        return ((0xffffffffu32) as u32);
    }
    if (((p2) != (0i8))) {
        ({ let __a1 = (((((((((leaf_rd_u32((((((((((p0_).wrapping_add(((0x1000) as u32)))) as u32)) as usize))) as usize))).wrapping_add(p0_))) as u32)) as usize))) as usize); let __v = (((p2) as u32)); leaf_wr_u32((__a1), (((p2) as u32)) as u32); __v });
        ({ let __a2 = (((((((((p0_).wrapping_add(((0x1000) as u32)))) as u32)) as usize))) as usize); let __v = (((leaf_rd_u32((((((((((p0_).wrapping_add(((0x1000) as u32)))) as u32)) as usize))) as usize))).wrapping_add(((4) as u32)))); leaf_wr_u32((__a2), (((leaf_rd_u32((((((((((p0_).wrapping_add(((0x1000) as u32)))) as u32)) as usize))) as usize))).wrapping_add(((4) as u32)))) as u32); __v });
    }
    ({ let __v = (((leaf_rd_u32((((((((((p0_).wrapping_add(((0x1000) as u32)))) as u32)) as usize))) as usize))).wrapping_add(p0_))); puVar2 = __v; __v });
    {
        ({ let __v = (((p3) >> (2))); uVar1 = __v; __v });
        while (((uVar1) != (((0) as u32)))) {
            ({ let __a3 = (((((((puVar2) as u32)) as usize))) as usize); let __v = (leaf_rd_u32((((((((p4_) as u32)) as usize))) as usize))); leaf_wr_u32((__a3), (leaf_rd_u32((((((((p4_) as u32)) as usize))) as usize))) as u32); __v });
            ({ let __v = (((p4_).wrapping_add(((0x4) as u32)))); p4_ = __v; __v });
            ({ let __v = (((puVar2).wrapping_add(((0x4) as u32)))); puVar2 = __v; __v });
            ({ let __v = (((uVar1).wrapping_sub(((1) as u32)))); uVar1 = __v; __v });
        }
    }
    {
        ({ let __v = (((p3) & (((3) as u32)))); uVar1 = __v; __v });
        while (((uVar1) != (((0) as u32)))) {
            ({ let __a4 = (((((((puVar2) as u32)) as usize))) as usize); let __v = (leaf_rd_u8((((((((p4_) as u32)) as usize))) as usize))); leaf_wr_u8((__a4), (leaf_rd_u8((((((((p4_) as u32)) as usize))) as usize))) as u8); __v });
            ({ let __v = (((p4_).wrapping_add(((0x1) as u32)))); p4_ = __v; __v });
            ({ let __v = (((puVar2).wrapping_add(((0x1) as u32)))); puVar2 = __v; __v });
            ({ let __v = (((uVar1).wrapping_sub(((1) as u32)))); uVar1 = __v; __v });
        }
    }
    ({ let __a5 = (((((((((p0_).wrapping_add(((0x1000) as u32)))) as u32)) as usize))) as usize); let __v = (((leaf_rd_u32((((((((((p0_).wrapping_add(((0x1000) as u32)))) as u32)) as usize))) as usize))).wrapping_add(p3))); leaf_wr_u32((__a5), (((leaf_rd_u32((((((((((p0_).wrapping_add(((0x1000) as u32)))) as u32)) as usize))) as usize))).wrapping_add(p3))) as u32); __v });
    return ((0) as u32);
}

// // 0x00450690: ghidra (inventoried as FUN_00450690)
pub unsafe fn Fn00450690(mut p0: *mut u8, mut p1: *mut u8) -> u32 {
    let mut p0: usize = p0 as usize;
    let mut p1: usize = p1 as usize;
    let mut p0_: u32 = ((((p0) as usize)) as u32);
    let mut p1_: u32 = ((((p1) as usize)) as u32);
    let mut iVar1: i32 = 0;
    ({ let __v = (((leaf_rd_u32((((((((((p0_).wrapping_add(((0x1000) as u32)))) as u32)) as usize))) as usize))) as i32)); iVar1 = __v; __v });
    ({ let __v = (((p1_).wrapping_add(((iVar1) as u32)))); p1_ = __v; __v });
    if (((((0xfff) as u32)) < (p1_))) {
        return ((0xffffffffu32) as u32);
    }
    ({ let __a1 = (((((((((p0_).wrapping_add(((0x1000) as u32)))) as u32)) as usize))) as usize); let __v = (p1_); leaf_wr_u32((__a1), (p1_) as u32); __v });
    if (((((p1_).wrapping_add(((4) as u32)))) < (((0x1000) as u32)))) {
        ({ let __a2 = (((((((((p1_).wrapping_add(p0_))) as u32)) as usize))) as usize); let __v = (leaf_rd_u32((((((((((p0_).wrapping_add(((0x1004) as u32)))) as u32)) as usize))) as usize))); leaf_wr_u32((__a2), (leaf_rd_u32((((((((((p0_).wrapping_add(((0x1004) as u32)))) as u32)) as usize))) as usize))) as u32); __v });
        ({ let __a3 = (((((((((p0_).wrapping_add(((0x1000) as u32)))) as u32)) as usize))) as usize); let __v = (((leaf_rd_u32((((((((((p0_).wrapping_add(((0x1000) as u32)))) as u32)) as usize))) as usize))).wrapping_add(((4) as u32)))); leaf_wr_u32((__a3), (((leaf_rd_u32((((((((((p0_).wrapping_add(((0x1000) as u32)))) as u32)) as usize))) as usize))).wrapping_add(((4) as u32)))) as u32); __v });
    }
    ({ let __a4 = (((((((((p0_).wrapping_add(((0x1004) as u32)))) as u32)) as usize))) as usize); let __v = (((iVar1) as u32)); leaf_wr_u32((__a4), (((iVar1) as u32)) as u32); __v });
    return ((0) as u32);
}

// // 0x00405410: ghidra (inventoried as FUN_00405410)
pub unsafe fn Fn00405410(mut p0: *mut u8, mut p1: i32) {
    let mut p0: usize = p0 as usize;
    let mut p0_: u32 = ((((p0) as usize)) as u32);
    if (((((leaf_rd_u32((((((((((p0_).wrapping_add(((0x10) as u32)))) as u32)) as usize))) as usize))) & (1u32))) == (((0) as u32)))) {
        ({ let __a1 = (((((((((p0_).wrapping_add(((0x4) as u32)))) as u32)) as usize))) as usize); let __v = (((0) as u32)); leaf_wr_u32((__a1), (((0) as u32)) as u32); __v });
        ({ let __a2 = (((((((p0_) as u32)) as usize))) as usize); let __v = ((-((999999) as i32))); leaf_wr_i32((__a2), ((-((999999) as i32))) as i32); __v });
        ({ let __a3 = (((((((((p0_).wrapping_add(((0x8) as u32)))) as u32)) as usize))) as usize); let __v = (((0) as f32)); leaf_wr_f32((__a3), (((0) as f32)) as f32); __v });
        ({ let __a4 = (((((((((p0_).wrapping_add(((0xc) as u32)))) as u32)) as usize))) as usize); let __v = (((0x476f78) as u32)); leaf_wr_u32((__a4), (((0x476f78) as u32)) as u32); __v });
        ({ let __a5 = (((((((((p0_).wrapping_add(((0x10) as u32)))) as u32)) as usize))) as usize); let __v = (((leaf_rd_u32((((((((((p0_).wrapping_add(((0x10) as u32)))) as u32)) as usize))) as usize))) | (((1) as u32)))); leaf_wr_u32((__a5), (((leaf_rd_u32((((((((((p0_).wrapping_add(((0x10) as u32)))) as u32)) as usize))) as usize))) | (((1) as u32)))) as u32); __v });
    }
    ({ let __a6 = (((((((((p0_).wrapping_add(((0x4) as u32)))) as u32)) as usize))) as usize); let __v = (((p1) as u32)); leaf_wr_u32((__a6), (((p1) as u32)) as u32); __v });
    ({ let __a7 = (((((((p0_) as u32)) as usize))) as usize); let __v = (((p1).wrapping_add((-((1) as i32))))); leaf_wr_i32((__a7), (((p1).wrapping_add((-((1) as i32))))) as i32); __v });
    ({ let __a8 = (((((((((p0_).wrapping_add(((0x8) as u32)))) as u32)) as usize))) as usize); let __v = (((p1) as f32)); leaf_wr_f32((__a8), (((p1) as f32)) as f32); __v });
    return;
}

// // 0x00405450: ghidra (inventoried as FUN_00405450)
pub unsafe fn Fn00405450(mut p0: *mut u8, mut p1: i32) {
    let mut p0: usize = p0 as usize;
    let mut p0_: u32 = ((((p0) as usize)) as u32);
    if (((((leaf_rd_u32((((((((((p0_).wrapping_add(((0x10) as u32)))) as u32)) as usize))) as usize))) & (1u32))) == (((0) as u32)))) {
        ({ let __a1 = (((((((((p0_).wrapping_add(((0x4) as u32)))) as u32)) as usize))) as usize); let __v = (((0) as u32)); leaf_wr_u32((__a1), (((0) as u32)) as u32); __v });
        ({ let __a2 = (((((((p0_) as u32)) as usize))) as usize); let __v = ((-((999999) as i32))); leaf_wr_i32((__a2), ((-((999999) as i32))) as i32); __v });
        ({ let __a3 = (((((((((p0_).wrapping_add(((0x8) as u32)))) as u32)) as usize))) as usize); let __v = (((0) as f32)); leaf_wr_f32((__a3), (((0) as f32)) as f32); __v });
        ({ let __a4 = (((((((((p0_).wrapping_add(((0xc) as u32)))) as u32)) as usize))) as usize); let __v = (((0x476f78) as u32)); leaf_wr_u32((__a4), (((0x476f78) as u32)) as u32); __v });
        ({ let __a5 = (((((((((p0_).wrapping_add(((0x10) as u32)))) as u32)) as usize))) as usize); let __v = (((leaf_rd_u32((((((((((p0_).wrapping_add(((0x10) as u32)))) as u32)) as usize))) as usize))) | (((1) as u32)))); leaf_wr_u32((__a5), (((leaf_rd_u32((((((((((p0_).wrapping_add(((0x10) as u32)))) as u32)) as usize))) as usize))) | (((1) as u32)))) as u32); __v });
    }
    ({ let __a6 = (((((((((p0_).wrapping_add(((0x4) as u32)))) as u32)) as usize))) as usize); let __v = (((p1) as u32)); leaf_wr_u32((__a6), (((p1) as u32)) as u32); __v });
    ({ let __a7 = (((((((p0_) as u32)) as usize))) as usize); let __v = (((p1).wrapping_add((-((1) as i32))))); leaf_wr_i32((__a7), (((p1).wrapping_add((-((1) as i32))))) as i32); __v });
    ({ let __a8 = (((((((((p0_).wrapping_add(((0x8) as u32)))) as u32)) as usize))) as usize); let __v = (((p1) as f32)); leaf_wr_f32((__a8), (((p1) as f32)) as f32); __v });
    return;
}

// // 0x0042a930: ghidra (inventoried as FUN_0042A930)
pub unsafe fn Fn0042A930(mut p0: *mut u8, mut p1: i32) {
    let mut p0: usize = p0 as usize;
    let mut p0_: u32 = ((((p0) as usize)) as u32);
    if (((((leaf_rd_u32((((((((((p0_).wrapping_add(((0x24) as u32)))) as u32)) as usize))) as usize))) & (((1) as u32)))) == (((0) as u32)))) {
        ({ let __a1 = (((((((((p0_).wrapping_add(((0x18) as u32)))) as u32)) as usize))) as usize); let __v = (((0) as u32)); leaf_wr_u32((__a1), (((0) as u32)) as u32); __v });
        ({ let __a2 = (((((((((p0_).wrapping_add(((0x14) as u32)))) as u32)) as usize))) as usize); let __v = (0xfff0bdc1u32); leaf_wr_u32((__a2), (0xfff0bdc1u32) as u32); __v });
        ({ let __a3 = (((((((((p0_).wrapping_add(((0x1c) as u32)))) as u32)) as usize))) as usize); let __v = (((0) as f32)); leaf_wr_f32((__a3), (((0) as f32)) as f32); __v });
        ({ let __a4 = (((((((((p0_).wrapping_add(((0x20) as u32)))) as u32)) as usize))) as usize); let __v = (((0x476f78) as u32)); leaf_wr_u32((__a4), (((0x476f78) as u32)) as u32); __v });
        ({ let __a5 = (((((((((p0_).wrapping_add(((0x24) as u32)))) as u32)) as usize))) as usize); let __v = (((leaf_rd_u32((((((((((p0_).wrapping_add(((0x24) as u32)))) as u32)) as usize))) as usize))) | (((1) as u32)))); leaf_wr_u32((__a5), (((leaf_rd_u32((((((((((p0_).wrapping_add(((0x24) as u32)))) as u32)) as usize))) as usize))) | (((1) as u32)))) as u32); __v });
    }
    ({ let __a6 = (((((((((p0_).wrapping_add(((0x18) as u32)))) as u32)) as usize))) as usize); let __v = (((p1) as u32)); leaf_wr_u32((__a6), (((p1) as u32)) as u32); __v });
    ({ let __a7 = (((((((((p0_).wrapping_add(((0x14) as u32)))) as u32)) as usize))) as usize); let __v = (((((p1).wrapping_add((-((1) as i32))))) as u32)); leaf_wr_u32((__a7), (((((p1).wrapping_add((-((1) as i32))))) as u32)) as u32); __v });
    ({ let __a8 = (((((((((p0_).wrapping_add(((0x1c) as u32)))) as u32)) as usize))) as usize); let __v = (((p1) as f32)); leaf_wr_f32((__a8), (((p1) as f32)) as f32); __v });
    return;
}

// // 0x00406160: ghidra (inventoried as FUN_00406160)
pub unsafe fn Fn00406160(mut p0: *mut u8, mut p1: f32, mut p2: f32) -> u32 {
    let mut p0: usize = p0 as usize;
    let mut p0_: u32 = ((((p0) as usize)) as u32);
    let mut fVar1: f32 = 0.0;
    ({ let __v = (((((p1) * (((leaf_rd_u32(((((LEAF_GLOB((0x470b0cu32) as u32) as usize))) as usize))) as f32)))) + (leaf_rd_f32((((((((p0_) as u32)) as usize))) as usize))))); fVar1 = __v; __v });
    if (((((((((((fVar1) < (((leaf_rd_u32(((((LEAF_GLOB((0x470b40u32) as u32) as usize))) as usize))) as f32)))) == (((fVar1) == (((leaf_rd_u32(((((LEAF_GLOB((0x470b40u32) as u32) as usize))) as usize))) as f32)))))) && (((((leaf_rd_f32((((((((p0_) as u32)) as usize))) as usize))) - (((p1) * (((leaf_rd_u32(((((LEAF_GLOB((0x470b0cu32) as u32) as usize))) as usize))) as f32)))))) < (((leaf_rd_u32(((((LEAF_GLOB((0x470b3cu32) as u32) as usize))) as usize))) as f32)))))) && (({ ({ let __v = (((((p2) * (((leaf_rd_u32(((((LEAF_GLOB((0x470b0cu32) as u32) as usize))) as usize))) as f32)))) + (leaf_rd_f32((((((((((p0_).wrapping_add(((0x4) as u32)))) as u32)) as usize))) as usize))))); fVar1 = __v; __v }); (((((fVar1) < (((leaf_rd_u32(((((LEAF_GLOB((0x470b5cu32) as u32) as usize))) as usize))) as f32)))) == (((fVar1) == (((leaf_rd_u32(((((LEAF_GLOB((0x470b5cu32) as u32) as usize))) as usize))) as f32)))))) })))) && (((((leaf_rd_f32((((((((((p0_).wrapping_add(((0x4) as u32)))) as u32)) as usize))) as usize))) - (((p2) * (((leaf_rd_u32(((((LEAF_GLOB((0x470b0cu32) as u32) as usize))) as usize))) as f32)))))) < (((leaf_rd_u32(((((LEAF_GLOB((0x470b38u32) as u32) as usize))) as usize))) as f32)))))) {
        return ((0) as u32);
    }
    return ((1) as u32);
}

// // 0x004061d0: ghidra (inventoried as FUN_004061D0)
pub unsafe fn Fn004061D0(mut p0: *mut u8, mut p1: f32, mut p2: f32) -> u32 {
    let mut p0: usize = p0 as usize;
    let mut p0_: u32 = ((((p0) as usize)) as u32);
    let mut fVar1: f32 = 0.0;
    ({ let __v = (((((p1) * (((leaf_rd_u32(((((LEAF_GLOB((0x470b0cu32) as u32) as usize))) as usize))) as f32)))) + (leaf_rd_f32((((((((p0_) as u32)) as usize))) as usize))))); fVar1 = __v; __v });
    if (((((((((((fVar1) < (((leaf_rd_u32(((((LEAF_GLOB((0x470b40u32) as u32) as usize))) as usize))) as f32)))) == (((fVar1) == (((leaf_rd_u32(((((LEAF_GLOB((0x470b40u32) as u32) as usize))) as usize))) as f32)))))) && (((((leaf_rd_f32((((((((p0_) as u32)) as usize))) as usize))) - (((p1) * (((leaf_rd_u32(((((LEAF_GLOB((0x470b0cu32) as u32) as usize))) as usize))) as f32)))))) < (((leaf_rd_u32(((((LEAF_GLOB((0x470b3cu32) as u32) as usize))) as usize))) as f32)))))) && (({ ({ let __v = (((((p2) * (((leaf_rd_u32(((((LEAF_GLOB((0x470b0cu32) as u32) as usize))) as usize))) as f32)))) + (leaf_rd_f32((((((((((p0_).wrapping_add(((0x4) as u32)))) as u32)) as usize))) as usize))))); fVar1 = __v; __v }); (((((fVar1) < (((leaf_rd_u32(((((LEAF_GLOB((0x470b04u32) as u32) as usize))) as usize))) as f32)))) == (((fVar1) == (((leaf_rd_u32(((((LEAF_GLOB((0x470b04u32) as u32) as usize))) as usize))) as f32)))))) })))) && (((((leaf_rd_f32((((((((((p0_).wrapping_add(((0x4) as u32)))) as u32)) as usize))) as usize))) - (((p2) * (((leaf_rd_u32(((((LEAF_GLOB((0x470b0cu32) as u32) as usize))) as usize))) as f32)))))) < (((leaf_rd_u32(((((LEAF_GLOB((0x470b38u32) as u32) as usize))) as usize))) as f32)))))) {
        return ((0) as u32);
    }
    return ((1) as u32);
}

// // 0x004285f0: ghidra (inventoried as FUN_004285F0)
pub unsafe fn Fn004285F0(mut p0: *mut u8, mut p1: *mut u8, mut p2: *mut u8, mut p3: *mut u8) {
    let mut p0: usize = p0 as usize;
    let mut p1: usize = p1 as usize;
    let mut p2: usize = p2 as usize;
    let mut p3: usize = p3 as usize;
    let mut p0_: u32 = ((((p0) as usize)) as u32);
    let mut p1_: u32 = ((((p1) as usize)) as u32);
    let mut p2_: u32 = ((((p2) as usize)) as u32);
    let mut p3_: u32 = ((((p3) as usize)) as u32);
    ({ let __a1 = (((((((p3_) as u32)) as usize))) as usize); let __v = (((((((leaf_rd_f32((((((((p1_) as u32)) as usize))) as usize))) as f64)) - (((((leaf_rd_f32((((((((p0_) as u32)) as usize))) as usize))) as f64)) * (((leaf_rd_f32(((((LEAF_GLOB((0x470b0cu32) as u32) as usize))) as usize))) as f64)))))) as f32)); leaf_wr_f32((__a1), (((((((leaf_rd_f32((((((((p1_) as u32)) as usize))) as usize))) as f64)) - (((((leaf_rd_f32((((((((p0_) as u32)) as usize))) as usize))) as f64)) * (((leaf_rd_f32(((((LEAF_GLOB((0x470b0cu32) as u32) as usize))) as usize))) as f64)))))) as f32)) as f32); __v });
    ({ let __a2 = (((((((((p3_).wrapping_add(((0x4) as u32)))) as u32)) as usize))) as usize); let __v = (((((((leaf_rd_f32((((((((((p1_).wrapping_add(((0x4) as u32)))) as u32)) as usize))) as usize))) as f64)) - (((((leaf_rd_f32((((((((((p0_).wrapping_add(((0x4) as u32)))) as u32)) as usize))) as usize))) as f64)) * (((leaf_rd_f32(((((LEAF_GLOB((0x470b0cu32) as u32) as usize))) as usize))) as f64)))))) as f32)); leaf_wr_f32((__a2), (((((((leaf_rd_f32((((((((((p1_).wrapping_add(((0x4) as u32)))) as u32)) as usize))) as usize))) as f64)) - (((((leaf_rd_f32((((((((((p0_).wrapping_add(((0x4) as u32)))) as u32)) as usize))) as usize))) as f64)) * (((leaf_rd_f32(((((LEAF_GLOB((0x470b0cu32) as u32) as usize))) as usize))) as f64)))))) as f32)) as f32); __v });
    ({ let __a3 = (((((((p2_) as u32)) as usize))) as usize); let __v = (((((((((leaf_rd_f32((((((((p0_) as u32)) as usize))) as usize))) as f64)) * (((leaf_rd_f32(((((LEAF_GLOB((0x470b0cu32) as u32) as usize))) as usize))) as f64)))) + (((leaf_rd_f32((((((((p1_) as u32)) as usize))) as usize))) as f64)))) as f32)); leaf_wr_f32((__a3), (((((((((leaf_rd_f32((((((((p0_) as u32)) as usize))) as usize))) as f64)) * (((leaf_rd_f32(((((LEAF_GLOB((0x470b0cu32) as u32) as usize))) as usize))) as f64)))) + (((leaf_rd_f32((((((((p1_) as u32)) as usize))) as usize))) as f64)))) as f32)) as f32); __v });
    ({ let __a4 = (((((((((p2_).wrapping_add(((0x4) as u32)))) as u32)) as usize))) as usize); let __v = (((((((((leaf_rd_f32((((((((((p0_).wrapping_add(((0x4) as u32)))) as u32)) as usize))) as usize))) as f64)) * (((leaf_rd_f32(((((LEAF_GLOB((0x470b0cu32) as u32) as usize))) as usize))) as f64)))) + (((leaf_rd_f32((((((((((p1_).wrapping_add(((0x4) as u32)))) as u32)) as usize))) as usize))) as f64)))) as f32)); leaf_wr_f32((__a4), (((((((((leaf_rd_f32((((((((((p0_).wrapping_add(((0x4) as u32)))) as u32)) as usize))) as usize))) as f64)) * (((leaf_rd_f32(((((LEAF_GLOB((0x470b0cu32) as u32) as usize))) as usize))) as f64)))) + (((leaf_rd_f32((((((((((p1_).wrapping_add(((0x4) as u32)))) as u32)) as usize))) as usize))) as f64)))) as f32)) as f32); __v });
    return;
}

// // 0x00418810: ghidra (inventoried as FUN_00418810)
pub unsafe fn Fn00418810(mut p0: *mut u8) -> u32 {
    let mut p0: usize = p0 as usize;
    let mut p0_: u32 = ((((p0) as usize)) as u32);
    if (((((leaf_rd_u32(((((LEAF_GLOB((0x497d8cu32) as u32) as usize))) as usize))) & (((1) as u32)))) == (((0) as u32)))) {
        ({ let __a1 = ((((LEAF_GLOB((0x497d8cu32) as u32) as usize))) as usize); let __v = (((leaf_rd_u32(((((LEAF_GLOB((0x497d8cu32) as u32) as usize))) as usize))) | (((1) as u32)))); leaf_wr_u32((__a1), (((leaf_rd_u32(((((LEAF_GLOB((0x497d8cu32) as u32) as usize))) as usize))) | (((1) as u32)))) as u32); __v });
    }
    ({ let __a2 = ((((LEAF_GLOB((0x497d80u32) as u32) as usize))) as usize); let __v = (((((((leaf_rd_f32((((((((p0_) as u32)) as usize))) as usize))) as f64)) + (((leaf_rd_f32(((((LEAF_GLOB((0x470b4cu32) as u32) as usize))) as usize))) as f64)))) as f32)); leaf_wr_f32((__a2), (((((((leaf_rd_f32((((((((p0_) as u32)) as usize))) as usize))) as f64)) + (((leaf_rd_f32(((((LEAF_GLOB((0x470b4cu32) as u32) as usize))) as usize))) as f64)))) as f32)) as f32); __v });
    ({ let __a3 = ((((LEAF_GLOB((0x497d84u32) as u32) as usize))) as usize); let __v = (((((((leaf_rd_f32((((((((((p0_).wrapping_add(((0x4) as u32)))) as u32)) as usize))) as usize))) as f64)) + (((leaf_rd_f32(((((LEAF_GLOB((0x470b48u32) as u32) as usize))) as usize))) as f64)))) as f32)); leaf_wr_f32((__a3), (((((((leaf_rd_f32((((((((((p0_).wrapping_add(((0x4) as u32)))) as u32)) as usize))) as usize))) as f64)) + (((leaf_rd_f32(((((LEAF_GLOB((0x470b48u32) as u32) as usize))) as usize))) as f64)))) as f32)) as f32); __v });
    ({ let __a4 = ((((LEAF_GLOB((0x497d88u32) as u32) as usize))) as usize); let __v = (leaf_rd_u32((((((((((p0_).wrapping_add(((0x8) as u32)))) as u32)) as usize))) as usize))); leaf_wr_u32((__a4), (leaf_rd_u32((((((((((p0_).wrapping_add(((0x8) as u32)))) as u32)) as usize))) as usize))) as u32); __v });
    return ((0x497d80) as u32);
}

// // 0x00405d00: ghidra (inventoried as FUN_00405D00)
pub unsafe fn Fn00405D00(mut p0: *mut u8) -> i32 {
    let mut p0: usize = p0 as usize;
    let mut p0_: u32 = ((((p0) as usize)) as u32);
    let mut iVar1: i32 = 0;
    let mut puVar2: u32 = 0;
    ({ let __a1 = (((((((((p0_).wrapping_add(((0x74) as u32)))) as u32)) as usize))) as usize); let __v = (((leaf_rd_u32((((((((((p0_).wrapping_add(((0x74) as u32)))) as u32)) as usize))) as usize))) & (0xfffffffeu32))); leaf_wr_u32((__a1), (((leaf_rd_u32((((((((((p0_).wrapping_add(((0x74) as u32)))) as u32)) as usize))) as usize))) & (0xfffffffeu32))) as u32); __v });
    ({ let __a2 = (((((((((p0_).wrapping_add(((0xb8) as u32)))) as u32)) as usize))) as usize); let __v = (((leaf_rd_u32((((((((((p0_).wrapping_add(((0xb8) as u32)))) as u32)) as usize))) as usize))) & (0xfffffffeu32))); leaf_wr_u32((__a2), (((leaf_rd_u32((((((((((p0_).wrapping_add(((0xb8) as u32)))) as u32)) as usize))) as usize))) & (0xfffffffeu32))) as u32); __v });
    ({ let __a3 = (((((((((p0_).wrapping_add(((0x104) as u32)))) as u32)) as usize))) as usize); let __v = (((leaf_rd_u32((((((((((p0_).wrapping_add(((0x104) as u32)))) as u32)) as usize))) as usize))) & (0xfffffffeu32))); leaf_wr_u32((__a3), (((leaf_rd_u32((((((((((p0_).wrapping_add(((0x104) as u32)))) as u32)) as usize))) as usize))) & (0xfffffffeu32))) as u32); __v });
    ({ let __a4 = (((((((((p0_).wrapping_add(((0x130) as u32)))) as u32)) as usize))) as usize); let __v = (((leaf_rd_u32((((((((((p0_).wrapping_add(((0x130) as u32)))) as u32)) as usize))) as usize))) & (0xfffffffeu32))); leaf_wr_u32((__a4), (((leaf_rd_u32((((((((((p0_).wrapping_add(((0x130) as u32)))) as u32)) as usize))) as usize))) & (0xfffffffeu32))) as u32); __v });
    ({ let __a5 = (((((((((p0_).wrapping_add(((0x17c) as u32)))) as u32)) as usize))) as usize); let __v = (((leaf_rd_u32((((((((((p0_).wrapping_add(((0x17c) as u32)))) as u32)) as usize))) as usize))) & (0xfffffffeu32))); leaf_wr_u32((__a5), (((leaf_rd_u32((((((((((p0_).wrapping_add(((0x17c) as u32)))) as u32)) as usize))) as usize))) & (0xfffffffeu32))) as u32); __v });
    ({ let __a6 = (((((((((p0_).wrapping_add(((0x1b8) as u32)))) as u32)) as usize))) as usize); let __v = (((leaf_rd_u32((((((((((p0_).wrapping_add(((0x1b8) as u32)))) as u32)) as usize))) as usize))) & (0xfffffffeu32))); leaf_wr_u32((__a6), (((leaf_rd_u32((((((((((p0_).wrapping_add(((0x1b8) as u32)))) as u32)) as usize))) as usize))) & (0xfffffffeu32))) as u32); __v });
    ({ let __a7 = (((((((((p0_).wrapping_add(((0x204) as u32)))) as u32)) as usize))) as usize); let __v = (((leaf_rd_u32((((((((((p0_).wrapping_add(((0x204) as u32)))) as u32)) as usize))) as usize))) & (0xfffffffeu32))); leaf_wr_u32((__a7), (((leaf_rd_u32((((((((((p0_).wrapping_add(((0x204) as u32)))) as u32)) as usize))) as usize))) & (0xfffffffeu32))) as u32); __v });
    ({ let __a8 = (((((((((p0_).wrapping_add(((0x230) as u32)))) as u32)) as usize))) as usize); let __v = (((leaf_rd_u32((((((((((p0_).wrapping_add(((0x230) as u32)))) as u32)) as usize))) as usize))) & (0xfffffffeu32))); leaf_wr_u32((__a8), (((leaf_rd_u32((((((((((p0_).wrapping_add(((0x230) as u32)))) as u32)) as usize))) as usize))) & (0xfffffffeu32))) as u32); __v });
    ({ let __a9 = (((((((((p0_).wrapping_add(((0x380) as u32)))) as u32)) as usize))) as usize); let __v = (((leaf_rd_u32((((((((((p0_).wrapping_add(((0x380) as u32)))) as u32)) as usize))) as usize))) & (0xfffffffeu32))); leaf_wr_u32((__a9), (((leaf_rd_u32((((((((((p0_).wrapping_add(((0x380) as u32)))) as u32)) as usize))) as usize))) & (0xfffffffeu32))) as u32); __v });
    ({ let __v = (((p0_).wrapping_add(((8) as u32)))); puVar2 = __v; __v });
    {
        ({ let __v = (0xeb); iVar1 = __v; __v });
        while (((iVar1) != (0))) {
            ({ let __a10 = (((((((puVar2) as u32)) as usize))) as usize); let __v = (((0) as u32)); leaf_wr_u32((__a10), (((0) as u32)) as u32); __v });
            ({ let __v = (((puVar2).wrapping_add(((0x4) as u32)))); puVar2 = __v; __v });
            ({ let __v = (((iVar1).wrapping_add((-((1) as i32))))); iVar1 = __v; __v });
        }
    }
    ({ let __a11 = (((((((((p0_).wrapping_add(((0x38c) as u32)))) as u32)) as usize))) as usize); let __v = (((0xffff) as u32)); leaf_wr_u32((__a11), (((0xffff) as u32)) as u32); __v });
    ({ let __a12 = (((((((((p0_).wrapping_add(((0x408) as u32)))) as u32)) as usize))) as usize); let __v = (((leaf_rd_u32((((((((((p0_).wrapping_add(((0x408) as u32)))) as u32)) as usize))) as usize))) & (0xfffffffeu32))); leaf_wr_u32((__a12), (((leaf_rd_u32((((((((((p0_).wrapping_add(((0x408) as u32)))) as u32)) as usize))) as usize))) & (0xfffffffeu32))) as u32); __v });
    ({ let __a13 = (((((((((p0_).wrapping_add(((0x41c) as u32)))) as u32)) as usize))) as usize); let __v = (((leaf_rd_u32((((((((((p0_).wrapping_add(((0x41c) as u32)))) as u32)) as usize))) as usize))) & (0xfffffffeu32))); leaf_wr_u32((__a13), (((leaf_rd_u32((((((((((p0_).wrapping_add(((0x41c) as u32)))) as u32)) as usize))) as usize))) & (0xfffffffeu32))) as u32); __v });
    ({ let __a14 = (((((((((p0_).wrapping_add(((0x624) as u32)))) as u32)) as usize))) as usize); let __v = (((leaf_rd_u32((((((((((p0_).wrapping_add(((0x624) as u32)))) as u32)) as usize))) as usize))) & (0xfffffffeu32))); leaf_wr_u32((__a14), (((leaf_rd_u32((((((((((p0_).wrapping_add(((0x624) as u32)))) as u32)) as usize))) as usize))) & (0xfffffffeu32))) as u32); __v });
    ({ let __a15 = (((((((((p0_).wrapping_add(((0x658) as u32)))) as u32)) as usize))) as usize); let __v = (((leaf_rd_u32((((((((((p0_).wrapping_add(((0x658) as u32)))) as u32)) as usize))) as usize))) & (0xfffffffeu32))); leaf_wr_u32((__a15), (((leaf_rd_u32((((((((((p0_).wrapping_add(((0x658) as u32)))) as u32)) as usize))) as usize))) & (0xfffffffeu32))) as u32); __v });
    ({ let __a16 = (((((((((p0_).wrapping_add(((0x68c) as u32)))) as u32)) as usize))) as usize); let __v = (((leaf_rd_u32((((((((((p0_).wrapping_add(((0x68c) as u32)))) as u32)) as usize))) as usize))) & (0xfffffffeu32))); leaf_wr_u32((__a16), (((leaf_rd_u32((((((((((p0_).wrapping_add(((0x68c) as u32)))) as u32)) as usize))) as usize))) & (0xfffffffeu32))) as u32); __v });
    ({ let __a17 = (((((((((p0_).wrapping_add(((0x6c0) as u32)))) as u32)) as usize))) as usize); let __v = (((leaf_rd_u32((((((((((p0_).wrapping_add(((0x6c0) as u32)))) as u32)) as usize))) as usize))) & (0xfffffffeu32))); leaf_wr_u32((__a17), (((leaf_rd_u32((((((((((p0_).wrapping_add(((0x6c0) as u32)))) as u32)) as usize))) as usize))) & (0xfffffffeu32))) as u32); __v });
    ({ let __a18 = (((((((((p0_).wrapping_add(((0x6f4) as u32)))) as u32)) as usize))) as usize); let __v = (((leaf_rd_u32((((((((((p0_).wrapping_add(((0x6f4) as u32)))) as u32)) as usize))) as usize))) & (0xfffffffeu32))); leaf_wr_u32((__a18), (((leaf_rd_u32((((((((((p0_).wrapping_add(((0x6f4) as u32)))) as u32)) as usize))) as usize))) & (0xfffffffeu32))) as u32); __v });
    ({ let __a19 = (((((((((p0_).wrapping_add(((0x728) as u32)))) as u32)) as usize))) as usize); let __v = (((leaf_rd_u32((((((((((p0_).wrapping_add(((0x728) as u32)))) as u32)) as usize))) as usize))) & (0xfffffffeu32))); leaf_wr_u32((__a19), (((leaf_rd_u32((((((((((p0_).wrapping_add(((0x728) as u32)))) as u32)) as usize))) as usize))) & (0xfffffffeu32))) as u32); __v });
    ({ let __a20 = (((((((((p0_).wrapping_add(((0x75c) as u32)))) as u32)) as usize))) as usize); let __v = (((leaf_rd_u32((((((((((p0_).wrapping_add(((0x75c) as u32)))) as u32)) as usize))) as usize))) & (0xfffffffeu32))); leaf_wr_u32((__a20), (((leaf_rd_u32((((((((((p0_).wrapping_add(((0x75c) as u32)))) as u32)) as usize))) as usize))) & (0xfffffffeu32))) as u32); __v });
    ({ let __a21 = (((((((((p0_).wrapping_add(((0x790) as u32)))) as u32)) as usize))) as usize); let __v = (((leaf_rd_u32((((((((((p0_).wrapping_add(((0x790) as u32)))) as u32)) as usize))) as usize))) & (0xfffffffeu32))); leaf_wr_u32((__a21), (((leaf_rd_u32((((((((((p0_).wrapping_add(((0x790) as u32)))) as u32)) as usize))) as usize))) & (0xfffffffeu32))) as u32); __v });
    ({ let __a22 = (((((((((p0_).wrapping_add(((0x7c4) as u32)))) as u32)) as usize))) as usize); let __v = (((leaf_rd_u32((((((((((p0_).wrapping_add(((0x7c4) as u32)))) as u32)) as usize))) as usize))) & (0xfffffffeu32))); leaf_wr_u32((__a22), (((leaf_rd_u32((((((((((p0_).wrapping_add(((0x7c4) as u32)))) as u32)) as usize))) as usize))) & (0xfffffffeu32))) as u32); __v });
    return ((p0_) as i32);
}

// // 0x0040a040: ghidra (inventoried as FUN_0040A040)
pub unsafe fn Fn0040A040(mut p0: u32, mut p1: *mut u8) -> u32 {
    let mut p1: usize = p1 as usize;
    let mut p1_: u32 = ((((p1) as usize)) as u32);
    let mut iVar1: i32 = 0;
    let mut puVar2: u32 = 0;
    ({ let __a1 = (((((((((p1_).wrapping_add(((0x10) as u32)))) as u32)) as usize))) as usize); let __v = (((0x4703e4) as u32)); leaf_wr_u32((__a1), (((0x4703e4) as u32)) as u32); __v });
    ({ let __a2 = (((((((((p1_).wrapping_add(((0x14) as u32)))) as u32)) as usize))) as usize); let __v = (((0) as u32)); leaf_wr_u32((__a2), (((0) as u32)) as u32); __v });
    ({ let __a3 = (((((((((p1_).wrapping_add(((0x18) as u32)))) as u32)) as usize))) as usize); let __v = (((0) as u32)); leaf_wr_u32((__a3), (((0) as u32)) as u32); __v });
    ({ let __a4 = (((((((((p1_).wrapping_add(((0x1c) as u32)))) as u32)) as usize))) as usize); let __v = (((0) as u32)); leaf_wr_u32((__a4), (((0) as u32)) as u32); __v });
    ({ let __a5 = (((((((((p1_).wrapping_add(((0x20) as u32)))) as u32)) as usize))) as usize); let __v = (((0) as u32)); leaf_wr_u32((__a5), (((0) as u32)) as u32); __v });
    ({ let __a6 = (((((((((p1_).wrapping_add(((0xc8) as u32)))) as u32)) as usize))) as usize); let __v = (((0) as u32)); leaf_wr_u32((__a6), (((0) as u32)) as u32); __v });
    ({ let __a7 = (((((((((p1_).wrapping_add(((0x3c) as u32)))) as u32)) as usize))) as usize); let __v = (((0) as u32)); leaf_wr_u32((__a7), (((0) as u32)) as u32); __v });
    ({ let __a8 = (((((((((p1_).wrapping_add(((0x110) as u32)))) as u32)) as usize))) as usize); let __v = (((0) as u32)); leaf_wr_u32((__a8), (((0) as u32)) as u32); __v });
    ({ let __a9 = (((((((((p1_).wrapping_add(((0x10c) as u32)))) as u32)) as usize))) as usize); let __v = (((1) as u32)); leaf_wr_u32((__a9), (((1) as u32)) as u32); __v });
    ({ let __a10 = (((((((((p1_).wrapping_add(((0x44) as u32)))) as u32)) as usize))) as usize); let __v = (((999) as u32)); leaf_wr_u32((__a10), (((999) as u32)) as u32); __v });
    ({ let __a11 = (((((((((p1_).wrapping_add(((0x11c) as u32)))) as u32)) as usize))) as usize); let __v = (((999) as u32)); leaf_wr_u32((__a11), (((999) as u32)) as u32); __v });
    ({ let __a12 = (((((((((p1_).wrapping_add(((0x1a0) as u32)))) as u32)) as usize))) as usize); let __v = (((0) as u32)); leaf_wr_u32((__a12), (((0) as u32)) as u32); __v });
    ({ let __a13 = (((((((((p1_).wrapping_add(((0x114) as u32)))) as u32)) as usize))) as usize); let __v = (((0) as u32)); leaf_wr_u32((__a13), (((0) as u32)) as u32); __v });
    ({ let __a14 = (((((((((p1_).wrapping_add(((0x1e8) as u32)))) as u32)) as usize))) as usize); let __v = (((0) as u32)); leaf_wr_u32((__a14), (((0) as u32)) as u32); __v });
    ({ let __a15 = (((((((((p1_).wrapping_add(((0x1e4) as u32)))) as u32)) as usize))) as usize); let __v = (((1) as u32)); leaf_wr_u32((__a15), (((1) as u32)) as u32); __v });
    ({ let __a16 = (((((((((p1_).wrapping_add(((0x1f4) as u32)))) as u32)) as usize))) as usize); let __v = (((999) as u32)); leaf_wr_u32((__a16), (((999) as u32)) as u32); __v });
    ({ let __a17 = (((((((((p1_).wrapping_add(((0x278) as u32)))) as u32)) as usize))) as usize); let __v = (((0) as u32)); leaf_wr_u32((__a17), (((0) as u32)) as u32); __v });
    ({ let __a18 = (((((((((p1_).wrapping_add(((0x1ec) as u32)))) as u32)) as usize))) as usize); let __v = (((0) as u32)); leaf_wr_u32((__a18), (((0) as u32)) as u32); __v });
    ({ let __a19 = (((((((((p1_).wrapping_add(((0x2c0) as u32)))) as u32)) as usize))) as usize); let __v = (((0) as u32)); leaf_wr_u32((__a19), (((0) as u32)) as u32); __v });
    ({ let __a20 = (((((((((p1_).wrapping_add(((0x2bc) as u32)))) as u32)) as usize))) as usize); let __v = (((1) as u32)); leaf_wr_u32((__a20), (((1) as u32)) as u32); __v });
    ({ let __a21 = (((((((((p1_).wrapping_add(((0x334) as u32)))) as u32)) as usize))) as usize); let __v = (((leaf_rd_u32((((((((((p1_).wrapping_add(((0x334) as u32)))) as u32)) as usize))) as usize))) & (0xfffffffeu32))); leaf_wr_u32((__a21), (((leaf_rd_u32((((((((((p1_).wrapping_add(((0x334) as u32)))) as u32)) as usize))) as usize))) & (0xfffffffeu32))) as u32); __v });
    ({ let __a22 = (((((((((p1_).wrapping_add(((0x378) as u32)))) as u32)) as usize))) as usize); let __v = (((leaf_rd_u32((((((((((p1_).wrapping_add(((0x378) as u32)))) as u32)) as usize))) as usize))) & (0xfffffffeu32))); leaf_wr_u32((__a22), (((leaf_rd_u32((((((((((p1_).wrapping_add(((0x378) as u32)))) as u32)) as usize))) as usize))) & (0xfffffffeu32))) as u32); __v });
    ({ let __a23 = (((((((((p1_).wrapping_add(((0x3c4) as u32)))) as u32)) as usize))) as usize); let __v = (((leaf_rd_u32((((((((((p1_).wrapping_add(((0x3c4) as u32)))) as u32)) as usize))) as usize))) & (0xfffffffeu32))); leaf_wr_u32((__a23), (((leaf_rd_u32((((((((((p1_).wrapping_add(((0x3c4) as u32)))) as u32)) as usize))) as usize))) & (0xfffffffeu32))) as u32); __v });
    ({ let __a24 = (((((((((p1_).wrapping_add(((0x3f0) as u32)))) as u32)) as usize))) as usize); let __v = (((leaf_rd_u32((((((((((p1_).wrapping_add(((0x3f0) as u32)))) as u32)) as usize))) as usize))) & (0xfffffffeu32))); leaf_wr_u32((__a24), (((leaf_rd_u32((((((((((p1_).wrapping_add(((0x3f0) as u32)))) as u32)) as usize))) as usize))) & (0xfffffffeu32))) as u32); __v });
    ({ let __a25 = (((((((((p1_).wrapping_add(((0x43c) as u32)))) as u32)) as usize))) as usize); let __v = (((leaf_rd_u32((((((((((p1_).wrapping_add(((0x43c) as u32)))) as u32)) as usize))) as usize))) & (0xfffffffeu32))); leaf_wr_u32((__a25), (((leaf_rd_u32((((((((((p1_).wrapping_add(((0x43c) as u32)))) as u32)) as usize))) as usize))) & (0xfffffffeu32))) as u32); __v });
    ({ let __a26 = (((((((((p1_).wrapping_add(((0x478) as u32)))) as u32)) as usize))) as usize); let __v = (((leaf_rd_u32((((((((((p1_).wrapping_add(((0x478) as u32)))) as u32)) as usize))) as usize))) & (0xfffffffeu32))); leaf_wr_u32((__a26), (((leaf_rd_u32((((((((((p1_).wrapping_add(((0x478) as u32)))) as u32)) as usize))) as usize))) & (0xfffffffeu32))) as u32); __v });
    ({ let __a27 = (((((((((p1_).wrapping_add(((0x4c4) as u32)))) as u32)) as usize))) as usize); let __v = (((leaf_rd_u32((((((((((p1_).wrapping_add(((0x4c4) as u32)))) as u32)) as usize))) as usize))) & (0xfffffffeu32))); leaf_wr_u32((__a27), (((leaf_rd_u32((((((((((p1_).wrapping_add(((0x4c4) as u32)))) as u32)) as usize))) as usize))) & (0xfffffffeu32))) as u32); __v });
    ({ let __a28 = (((((((((p1_).wrapping_add(((0x4f0) as u32)))) as u32)) as usize))) as usize); let __v = (((leaf_rd_u32((((((((((p1_).wrapping_add(((0x4f0) as u32)))) as u32)) as usize))) as usize))) & (0xfffffffeu32))); leaf_wr_u32((__a28), (((leaf_rd_u32((((((((((p1_).wrapping_add(((0x4f0) as u32)))) as u32)) as usize))) as usize))) & (0xfffffffeu32))) as u32); __v });
    ({ let __a29 = (((((((((p1_).wrapping_add(((0x640) as u32)))) as u32)) as usize))) as usize); let __v = (((leaf_rd_u32((((((((((p1_).wrapping_add(((0x640) as u32)))) as u32)) as usize))) as usize))) & (0xfffffffeu32))); leaf_wr_u32((__a29), (((leaf_rd_u32((((((((((p1_).wrapping_add(((0x640) as u32)))) as u32)) as usize))) as usize))) & (0xfffffffeu32))) as u32); __v });
    ({ let __v = (((p1_).wrapping_add(((0x2c8) as u32)))); puVar2 = __v; __v });
    {
        ({ let __v = (0xeb); iVar1 = __v; __v });
        while (((iVar1) != (0))) {
            ({ let __a30 = (((((((puVar2) as u32)) as usize))) as usize); let __v = (((0) as u32)); leaf_wr_u32((__a30), (((0) as u32)) as u32); __v });
            ({ let __v = (((puVar2).wrapping_add(((0x4) as u32)))); puVar2 = __v; __v });
            ({ let __v = (((iVar1).wrapping_add((-((1) as i32))))); iVar1 = __v; __v });
        }
    }
    ({ let __a31 = (((((((((p1_).wrapping_add(((0x64c) as u32)))) as u32)) as usize))) as usize); let __v = (((0xffff) as u32)); leaf_wr_u32((__a31), (((0xffff) as u32)) as u32); __v });
    ({ let __v = (p1_); puVar2 = __v; __v });
    {
        ({ let __v = (0x1a2); iVar1 = __v; __v });
        while (((iVar1) != (0))) {
            ({ let __a32 = (((((((puVar2) as u32)) as usize))) as usize); let __v = (((0) as u32)); leaf_wr_u32((__a32), (((0) as u32)) as u32); __v });
            ({ let __v = (((puVar2).wrapping_add(((0x4) as u32)))); puVar2 = __v; __v });
            ({ let __v = (((iVar1).wrapping_add((-((1) as i32))))); iVar1 = __v; __v });
        }
    }
    ({ let __a33 = (((((((p1_) as u32)) as usize))) as usize); let __v = (((leaf_rd_u32((((((((p1_) as u32)) as usize))) as usize))) | (((2) as u32)))); leaf_wr_u32((__a33), (((leaf_rd_u32((((((((p1_) as u32)) as usize))) as usize))) | (((2) as u32)))) as u32); __v });
    ({ let __a34 = ((((LEAF_GLOB((0x4776f8u32) as u32) as usize))) as usize); let __v = (p1_); leaf_wr_u32((__a34), (p1_) as u32); __v });
    return ((p1_) as u32);
}

// // 0x004187a0: ghidra (inventoried as FUN_004187A0)
pub unsafe fn Fn004187A0(mut p0: *mut u8) -> u32 {
    let mut p0: usize = p0 as usize;
    let mut p0_: u32 = ((((p0) as usize)) as u32);
    let mut iVar1: i32 = 0;
    ({ let __v = (((leaf_rd_u32(((((LEAF_GLOB((0x491c10u32) as u32) as usize))) as usize))) as i32)); iVar1 = __v; __v });
    if (((((leaf_rd_u32((((((((((p0_).wrapping_add(((0x58) as u32)))) as u32)) as usize))) as usize))) & (((4) as u32)))) == (((0) as u32)))) {
        ({ let __a1 = (((((((((leaf_rd_u32(((((LEAF_GLOB((0x491c10u32) as u32) as usize))) as usize))).wrapping_add(((0x50) as u32)))) as u32)) as usize))) as usize); let __v = (((0) as u32)); leaf_wr_u32((__a1), (((0) as u32)) as u32); __v });
        ({ let __a2 = (((((((((iVar1).wrapping_add(0x54))) as u32)) as usize))) as usize); let __v = (((0) as u32)); leaf_wr_u32((__a2), (((0) as u32)) as u32); __v });
        ({ let __a3 = (((((((((iVar1).wrapping_add(0x4c))) as u32)) as usize))) as usize); let __v = (((0) as u32)); leaf_wr_u32((__a3), (((0) as u32)) as u32); __v });
        ({ let __a4 = (((((((((iVar1).wrapping_add(0x58))) as u32)) as usize))) as usize); let __v = (((0) as u32)); leaf_wr_u32((__a4), (((0) as u32)) as u32); __v });
    }
    return ((1) as u32);
}

// // 0x0041f850: ghidra (inventoried as FUN_0041F850)
pub unsafe fn Fn0041F850(mut p0: *mut u8) {
    let mut p0: usize = p0 as usize;
    let mut p0_: u32 = ((((p0) as usize)) as u32);
    let mut iVar1: i32 = 0;
    let mut puVar2: u32 = 0;
    ({ let __a1 = (((((((((p0_).wrapping_add(((0x10) as u32)))) as u32)) as usize))) as usize); let __v = (((0x4703e4) as u32)); leaf_wr_u32((__a1), (((0x4703e4) as u32)) as u32); __v });
    ({ let __a2 = (((((((((p0_).wrapping_add(((0x14) as u32)))) as u32)) as usize))) as usize); let __v = (((0) as u32)); leaf_wr_u32((__a2), (((0) as u32)) as u32); __v });
    ({ let __a3 = (((((((((p0_).wrapping_add(((0x18) as u32)))) as u32)) as usize))) as usize); let __v = (((0) as u32)); leaf_wr_u32((__a3), (((0) as u32)) as u32); __v });
    ({ let __a4 = (((((((((p0_).wrapping_add(((0x1c) as u32)))) as u32)) as usize))) as usize); let __v = (((0) as u32)); leaf_wr_u32((__a4), (((0) as u32)) as u32); __v });
    ({ let __a5 = (((((((((p0_).wrapping_add(((0x20) as u32)))) as u32)) as usize))) as usize); let __v = (((0) as u32)); leaf_wr_u32((__a5), (((0) as u32)) as u32); __v });
    ({ let __a6 = (((((((((p0_).wrapping_add(((0x9c) as u32)))) as u32)) as usize))) as usize); let __v = (((leaf_rd_u32((((((((((p0_).wrapping_add(((0x9c) as u32)))) as u32)) as usize))) as usize))) & (0xfffffffeu32))); leaf_wr_u32((__a6), (((leaf_rd_u32((((((((((p0_).wrapping_add(((0x9c) as u32)))) as u32)) as usize))) as usize))) & (0xfffffffeu32))) as u32); __v });
    ({ let __a7 = (((((((((p0_).wrapping_add(((0xe0) as u32)))) as u32)) as usize))) as usize); let __v = (((leaf_rd_u32((((((((((p0_).wrapping_add(((0xe0) as u32)))) as u32)) as usize))) as usize))) & (0xfffffffeu32))); leaf_wr_u32((__a7), (((leaf_rd_u32((((((((((p0_).wrapping_add(((0xe0) as u32)))) as u32)) as usize))) as usize))) & (0xfffffffeu32))) as u32); __v });
    ({ let __a8 = (((((((((p0_).wrapping_add(((0x12c) as u32)))) as u32)) as usize))) as usize); let __v = (((leaf_rd_u32((((((((((p0_).wrapping_add(((0x12c) as u32)))) as u32)) as usize))) as usize))) & (0xfffffffeu32))); leaf_wr_u32((__a8), (((leaf_rd_u32((((((((((p0_).wrapping_add(((0x12c) as u32)))) as u32)) as usize))) as usize))) & (0xfffffffeu32))) as u32); __v });
    ({ let __a9 = (((((((((p0_).wrapping_add(((0x158) as u32)))) as u32)) as usize))) as usize); let __v = (((leaf_rd_u32((((((((((p0_).wrapping_add(((0x158) as u32)))) as u32)) as usize))) as usize))) & (0xfffffffeu32))); leaf_wr_u32((__a9), (((leaf_rd_u32((((((((((p0_).wrapping_add(((0x158) as u32)))) as u32)) as usize))) as usize))) & (0xfffffffeu32))) as u32); __v });
    ({ let __a10 = (((((((((p0_).wrapping_add(((0x1a4) as u32)))) as u32)) as usize))) as usize); let __v = (((leaf_rd_u32((((((((((p0_).wrapping_add(((0x1a4) as u32)))) as u32)) as usize))) as usize))) & (0xfffffffeu32))); leaf_wr_u32((__a10), (((leaf_rd_u32((((((((((p0_).wrapping_add(((0x1a4) as u32)))) as u32)) as usize))) as usize))) & (0xfffffffeu32))) as u32); __v });
    ({ let __a11 = (((((((((p0_).wrapping_add(((0x1e0) as u32)))) as u32)) as usize))) as usize); let __v = (((leaf_rd_u32((((((((((p0_).wrapping_add(((0x1e0) as u32)))) as u32)) as usize))) as usize))) & (0xfffffffeu32))); leaf_wr_u32((__a11), (((leaf_rd_u32((((((((((p0_).wrapping_add(((0x1e0) as u32)))) as u32)) as usize))) as usize))) & (0xfffffffeu32))) as u32); __v });
    ({ let __a12 = (((((((((p0_).wrapping_add(((0x22c) as u32)))) as u32)) as usize))) as usize); let __v = (((leaf_rd_u32((((((((((p0_).wrapping_add(((0x22c) as u32)))) as u32)) as usize))) as usize))) & (0xfffffffeu32))); leaf_wr_u32((__a12), (((leaf_rd_u32((((((((((p0_).wrapping_add(((0x22c) as u32)))) as u32)) as usize))) as usize))) & (0xfffffffeu32))) as u32); __v });
    ({ let __a13 = (((((((((p0_).wrapping_add(((0x258) as u32)))) as u32)) as usize))) as usize); let __v = (((leaf_rd_u32((((((((((p0_).wrapping_add(((0x258) as u32)))) as u32)) as usize))) as usize))) & (0xfffffffeu32))); leaf_wr_u32((__a13), (((leaf_rd_u32((((((((((p0_).wrapping_add(((0x258) as u32)))) as u32)) as usize))) as usize))) & (0xfffffffeu32))) as u32); __v });
    ({ let __a14 = (((((((((p0_).wrapping_add(((0x3a8) as u32)))) as u32)) as usize))) as usize); let __v = (((leaf_rd_u32((((((((((p0_).wrapping_add(((0x3a8) as u32)))) as u32)) as usize))) as usize))) & (0xfffffffeu32))); leaf_wr_u32((__a14), (((leaf_rd_u32((((((((((p0_).wrapping_add(((0x3a8) as u32)))) as u32)) as usize))) as usize))) & (0xfffffffeu32))) as u32); __v });
    ({ let __v = (((p0_).wrapping_add(((0x30) as u32)))); puVar2 = __v; __v });
    {
        ({ let __v = (0xeb); iVar1 = __v; __v });
        while (((iVar1) != (0))) {
            ({ let __a15 = (((((((puVar2) as u32)) as usize))) as usize); let __v = (((0) as u32)); leaf_wr_u32((__a15), (((0) as u32)) as u32); __v });
            ({ let __v = (((puVar2).wrapping_add(((0x4) as u32)))); puVar2 = __v; __v });
            ({ let __v = (((iVar1).wrapping_add((-((1) as i32))))); iVar1 = __v; __v });
        }
    }
    ({ let __a16 = (((((((((p0_).wrapping_add(((0x3b4) as u32)))) as u32)) as usize))) as usize); let __v = (((0xffff) as u32)); leaf_wr_u32((__a16), (((0xffff) as u32)) as u32); __v });
    ({ let __v = (p0_); puVar2 = __v; __v });
    {
        ({ let __v = (0xfc); iVar1 = __v; __v });
        while (((iVar1) != (0))) {
            ({ let __a17 = (((((((puVar2) as u32)) as usize))) as usize); let __v = (((0) as u32)); leaf_wr_u32((__a17), (((0) as u32)) as u32); __v });
            ({ let __v = (((puVar2).wrapping_add(((0x4) as u32)))); puVar2 = __v; __v });
            ({ let __v = (((iVar1).wrapping_add((-((1) as i32))))); iVar1 = __v; __v });
        }
    }
    ({ let __a18 = (((((((p0_) as u32)) as usize))) as usize); let __v = (((leaf_rd_u32((((((((p0_) as u32)) as usize))) as usize))) | (((2) as u32)))); leaf_wr_u32((__a18), (((leaf_rd_u32((((((((p0_) as u32)) as usize))) as usize))) | (((2) as u32)))) as u32); __v });
    ({ let __a19 = ((((LEAF_GLOB((0x477820u32) as u32) as usize))) as usize); let __v = (p0_); leaf_wr_u32((__a19), (p0_) as u32); __v });
    return;
}

// // 0x00438590: ghidra (inventoried as FUN_00438590)
pub unsafe fn Fn00438590(mut p0: *mut u8, mut p1: i32) {
    let mut p0: usize = p0 as usize;
    let mut p0_: u32 = ((((p0) as usize)) as u32);
    ({ let __a1 = (((((((((p0_).wrapping_add(((0x14) as u32)))) as u32)) as usize))) as usize); let __v = (((p1) as u32)); leaf_wr_u32((__a1), (((p1) as u32)) as u32); __v });
    if (((((0xf) as u32)) < (leaf_rd_u32((((((((((p0_).wrapping_add(((0x18) as u32)))) as u32)) as usize))) as usize))))) {
        ({ let __a2 = (((((((((leaf_rd_u32((((((((((p0_).wrapping_add(((4) as u32)))) as u32)) as usize))) as usize))).wrapping_add(((p1) as u32)))) as u32)) as usize))) as usize); let __v = (((0) as u32)); leaf_wr_u32((__a2), (((0) as u32)) as u32); __v });
        return;
    }
    ({ let __a3 = (((((((((((p0_).wrapping_add(((4) as u32)))).wrapping_add(((p1) as u32)))) as u32)) as usize))) as usize); let __v = (((0) as u32)); leaf_wr_u32((__a3), (((0) as u32)) as u32); __v });
    return;
}

// // 0x00441f50: ghidra (inventoried as FUN_00441F50)
pub unsafe fn Fn00441F50(mut p0: *mut u8, mut p1: u32, mut p2: u32, mut p3: u8, mut p4: u8) {
    let mut p0: usize = p0 as usize;
    let mut p0_: u32 = ((((p0) as usize)) as u32);
    ({ let __a1 = (((((((((p0_).wrapping_add(((0x230) as u32)))) as u32)) as usize))) as usize); let __v = (((p2) & (((0xff) as u32)))); leaf_wr_u32((__a1), (((p2) & (((0xff) as u32)))) as u32); __v });
    ({ let __a2 = (((((((((p0_).wrapping_add(((0x22c) as u32)))) as u32)) as usize))) as usize); let __v = (p1); leaf_wr_u32((__a2), (p1) as u32); __v });
    ({ let __a3 = (((((((((p0_).wrapping_add(((0x20c) as u32)))) as u32)) as usize))) as usize); let __v = (((p4) as u32)); leaf_wr_u32((__a3), (((p4) as u32)) as u32); __v });
    ({ let __a4 = (((((((((p0_).wrapping_add(((0x208) as u32)))) as u32)) as usize))) as usize); let __v = (((p3) as u32)); leaf_wr_u32((__a4), (((p3) as u32)) as u32); __v });
    if (((((leaf_rd_u32((((((((((p0_).wrapping_add(((0x228) as u32)))) as u32)) as usize))) as usize))) & (((1) as u32)))) == (((0) as u32)))) {
        ({ let __a5 = (((((((((p0_).wrapping_add(((0x21c) as u32)))) as u32)) as usize))) as usize); let __v = (((0) as u32)); leaf_wr_u32((__a5), (((0) as u32)) as u32); __v });
        ({ let __a6 = (((((((((p0_).wrapping_add(((0x218) as u32)))) as u32)) as usize))) as usize); let __v = (0xfff0bdc1u32); leaf_wr_u32((__a6), (0xfff0bdc1u32) as u32); __v });
        ({ let __a7 = (((((((((p0_).wrapping_add(((0x220) as u32)))) as u32)) as usize))) as usize); let __v = (((0) as u32)); leaf_wr_u32((__a7), (((0) as u32)) as u32); __v });
        ({ let __a8 = (((((((((p0_).wrapping_add(((0x224) as u32)))) as u32)) as usize))) as usize); let __v = (((0x476f78) as u32)); leaf_wr_u32((__a8), (((0x476f78) as u32)) as u32); __v });
        ({ let __a9 = (((((((((p0_).wrapping_add(((0x228) as u32)))) as u32)) as usize))) as usize); let __v = (((leaf_rd_u32((((((((((p0_).wrapping_add(((0x228) as u32)))) as u32)) as usize))) as usize))) | (((1) as u32)))); leaf_wr_u32((__a9), (((leaf_rd_u32((((((((((p0_).wrapping_add(((0x228) as u32)))) as u32)) as usize))) as usize))) | (((1) as u32)))) as u32); __v });
    }
    ({ let __a10 = (((((((((p0_).wrapping_add(((0x21c) as u32)))) as u32)) as usize))) as usize); let __v = (((0) as u32)); leaf_wr_u32((__a10), (((0) as u32)) as u32); __v });
    ({ let __a11 = (((((((((p0_).wrapping_add(((0x220) as u32)))) as u32)) as usize))) as usize); let __v = (((0) as u32)); leaf_wr_u32((__a11), (((0) as u32)) as u32); __v });
    ({ let __a12 = (((((((((p0_).wrapping_add(((0x218) as u32)))) as u32)) as usize))) as usize); let __v = (0xffffffffu32); leaf_wr_u32((__a12), (0xffffffffu32) as u32); __v });
    return;
}

// // 0x00442300: ghidra (inventoried as FUN_00442300)
pub unsafe fn Fn00442300(mut p0: *mut u8, mut p1: u32, mut p2: u8, mut p3: u8, mut p4: u8) {
    let mut p0: usize = p0 as usize;
    let mut p0_: u32 = ((((p0) as usize)) as u32);
    ({ let __a1 = (((((((((p0_).wrapping_add(((300) as u32)))) as u32)) as usize))) as usize); let __v = (p1); leaf_wr_u32((__a1), (p1) as u32); __v });
    ({ let __a2 = (((((((((p0_).wrapping_add(((0x130) as u32)))) as u32)) as usize))) as usize); let __v = (((p2) as u32)); leaf_wr_u32((__a2), (((p2) as u32)) as u32); __v });
    ({ let __a3 = (((((((((p0_).wrapping_add(((0x108) as u32)))) as u32)) as usize))) as usize); let __v = (((p3) as u32)); leaf_wr_u32((__a3), (((p3) as u32)) as u32); __v });
    ({ let __a4 = (((((((((p0_).wrapping_add(((0x110) as u32)))) as u32)) as usize))) as usize); let __v = (((0) as u32)); leaf_wr_u32((__a4), (((0) as u32)) as u32); __v });
    ({ let __a5 = (((((((((p0_).wrapping_add(((0x114) as u32)))) as u32)) as usize))) as usize); let __v = (((0) as u32)); leaf_wr_u32((__a5), (((0) as u32)) as u32); __v });
    ({ let __a6 = (((((((((p0_).wrapping_add(((0x10c) as u32)))) as u32)) as usize))) as usize); let __v = (((p4) as u32)); leaf_wr_u32((__a6), (((p4) as u32)) as u32); __v });
    if (((((leaf_rd_u32((((((((((p0_).wrapping_add(((0x128) as u32)))) as u32)) as usize))) as usize))) & (((1) as u32)))) == (((0) as u32)))) {
        ({ let __a7 = (((((((((p0_).wrapping_add(((0x11c) as u32)))) as u32)) as usize))) as usize); let __v = (((0) as u32)); leaf_wr_u32((__a7), (((0) as u32)) as u32); __v });
        ({ let __a8 = (((((((((p0_).wrapping_add(((0x118) as u32)))) as u32)) as usize))) as usize); let __v = (0xfff0bdc1u32); leaf_wr_u32((__a8), (0xfff0bdc1u32) as u32); __v });
        ({ let __a9 = (((((((((p0_).wrapping_add(((0x120) as u32)))) as u32)) as usize))) as usize); let __v = (((0) as u32)); leaf_wr_u32((__a9), (((0) as u32)) as u32); __v });
        ({ let __a10 = (((((((((p0_).wrapping_add(((0x124) as u32)))) as u32)) as usize))) as usize); let __v = (((0x476f78) as u32)); leaf_wr_u32((__a10), (((0x476f78) as u32)) as u32); __v });
        ({ let __a11 = (((((((((p0_).wrapping_add(((0x128) as u32)))) as u32)) as usize))) as usize); let __v = (((leaf_rd_u32((((((((((p0_).wrapping_add(((0x128) as u32)))) as u32)) as usize))) as usize))) | (((1) as u32)))); leaf_wr_u32((__a11), (((leaf_rd_u32((((((((((p0_).wrapping_add(((0x128) as u32)))) as u32)) as usize))) as usize))) | (((1) as u32)))) as u32); __v });
    }
    ({ let __a12 = (((((((((p0_).wrapping_add(((0x11c) as u32)))) as u32)) as usize))) as usize); let __v = (((0) as u32)); leaf_wr_u32((__a12), (((0) as u32)) as u32); __v });
    ({ let __a13 = (((((((((p0_).wrapping_add(((0x120) as u32)))) as u32)) as usize))) as usize); let __v = (((0) as u32)); leaf_wr_u32((__a13), (((0) as u32)) as u32); __v });
    ({ let __a14 = (((((((((p0_).wrapping_add(((0x118) as u32)))) as u32)) as usize))) as usize); let __v = (0xffffffffu32); leaf_wr_u32((__a14), (0xffffffffu32) as u32); __v });
    return;
}

// // 0x0041ab70: ghidra (inventoried as FUN_0041AB70)
pub unsafe fn Fn0041AB70(mut p0: *mut u8, mut p1: *mut u8, mut p2: *mut u8, mut p3: u32, mut p4: u8) {
    let mut p0: usize = p0 as usize;
    let mut p1: usize = p1 as usize;
    let mut p2: usize = p2 as usize;
    let mut p0_: u32 = ((((p0) as usize)) as u32);
    let mut p1_: u32 = ((((p1) as usize)) as u32);
    let mut p2_: u32 = ((((p2) as usize)) as u32);
    ({ let __a1 = (((((((((p0_).wrapping_add(((0x1b4) as u32)))) as u32)) as usize))) as usize); let __v = (p3); leaf_wr_u32((__a1), (p3) as u32); __v });
    ({ let __a2 = (((((((((p0_).wrapping_add(((0x1b8) as u32)))) as u32)) as usize))) as usize); let __v = (((p4) as u32)); leaf_wr_u32((__a2), (((p4) as u32)) as u32); __v });
    ({ let __a3 = (((((((((p0_).wrapping_add(((0x180) as u32)))) as u32)) as usize))) as usize); let __v = (leaf_rd_u32((((((((p2_) as u32)) as usize))) as usize))); leaf_wr_u32((__a3), (leaf_rd_u32((((((((p2_) as u32)) as usize))) as usize))) as u32); __v });
    ({ let __a4 = (((((((((p0_).wrapping_add(((0x184) as u32)))) as u32)) as usize))) as usize); let __v = (leaf_rd_u32((((((((((p2_).wrapping_add(((0x4) as u32)))) as u32)) as usize))) as usize))); leaf_wr_u32((__a4), (leaf_rd_u32((((((((((p2_).wrapping_add(((0x4) as u32)))) as u32)) as usize))) as usize))) as u32); __v });
    ({ let __a5 = (((((((((p0_).wrapping_add(((0x188) as u32)))) as u32)) as usize))) as usize); let __v = (leaf_rd_u32((((((((p1_) as u32)) as usize))) as usize))); leaf_wr_u32((__a5), (leaf_rd_u32((((((((p1_) as u32)) as usize))) as usize))) as u32); __v });
    ({ let __a6 = (((((((((p0_).wrapping_add(((0x18c) as u32)))) as u32)) as usize))) as usize); let __v = (leaf_rd_u32((((((((((p1_).wrapping_add(((0x4) as u32)))) as u32)) as usize))) as usize))); leaf_wr_u32((__a6), (leaf_rd_u32((((((((((p1_).wrapping_add(((0x4) as u32)))) as u32)) as usize))) as usize))) as u32); __v });
    if (((((leaf_rd_u32((((((((((p0_).wrapping_add(((0x1b0) as u32)))) as u32)) as usize))) as usize))) & (((1) as u32)))) == (((0) as u32)))) {
        ({ let __a7 = (((((((((p0_).wrapping_add(((0x1a4) as u32)))) as u32)) as usize))) as usize); let __v = (((0) as u32)); leaf_wr_u32((__a7), (((0) as u32)) as u32); __v });
        ({ let __a8 = (((((((((p0_).wrapping_add(((0x1a0) as u32)))) as u32)) as usize))) as usize); let __v = (0xfff0bdc1u32); leaf_wr_u32((__a8), (0xfff0bdc1u32) as u32); __v });
        ({ let __a9 = (((((((((p0_).wrapping_add(((0x1a8) as u32)))) as u32)) as usize))) as usize); let __v = (((0) as u32)); leaf_wr_u32((__a9), (((0) as u32)) as u32); __v });
        ({ let __a10 = (((((((((p0_).wrapping_add(((0x1ac) as u32)))) as u32)) as usize))) as usize); let __v = (((0x476f78) as u32)); leaf_wr_u32((__a10), (((0x476f78) as u32)) as u32); __v });
        ({ let __a11 = (((((((((p0_).wrapping_add(((0x1b0) as u32)))) as u32)) as usize))) as usize); let __v = (((leaf_rd_u32((((((((((p0_).wrapping_add(((0x1b0) as u32)))) as u32)) as usize))) as usize))) | (((1) as u32)))); leaf_wr_u32((__a11), (((leaf_rd_u32((((((((((p0_).wrapping_add(((0x1b0) as u32)))) as u32)) as usize))) as usize))) | (((1) as u32)))) as u32); __v });
    }
    ({ let __a12 = (((((((((p0_).wrapping_add(((0x1a4) as u32)))) as u32)) as usize))) as usize); let __v = (((0) as u32)); leaf_wr_u32((__a12), (((0) as u32)) as u32); __v });
    ({ let __a13 = (((((((((p0_).wrapping_add(((0x1a8) as u32)))) as u32)) as usize))) as usize); let __v = (((0) as u32)); leaf_wr_u32((__a13), (((0) as u32)) as u32); __v });
    ({ let __a14 = (((((((((p0_).wrapping_add(((0x1a0) as u32)))) as u32)) as usize))) as usize); let __v = (0xffffffffu32); leaf_wr_u32((__a14), (0xffffffffu32) as u32); __v });
    return;
}

// // 0x0041c030: ghidra (inventoried as FUN_0041C030)
pub unsafe fn Fn0041C030(mut p0: u32, mut p1: *mut u8) -> u32 {
    let mut p1: usize = p1 as usize;
    let mut p1_: u32 = ((((p1) as usize)) as u32);
    let mut puVar1: u32 = 0;
    let mut iVar2: i32 = 0;
    let mut puVar3: u32 = 0;
    ({ let __a1 = (((((((p1_) as u32)) as usize))) as usize); let __v = (((0x46dab0) as u32)); leaf_wr_u32((__a1), (((0x46dab0) as u32)) as u32); __v });
    core::sync::atomic::compiler_fence(core::sync::atomic::Ordering::SeqCst);
    ({ let __a2 = (((((((((p1_).wrapping_add(((0x20) as u32)))) as u32)) as usize))) as usize); let __v = (((leaf_rd_u32((((((((((p1_).wrapping_add(((0x20) as u32)))) as u32)) as usize))) as usize))) & (0xfffffffeu32))); leaf_wr_u32((__a2), (((leaf_rd_u32((((((((((p1_).wrapping_add(((0x20) as u32)))) as u32)) as usize))) as usize))) & (0xfffffffeu32))) as u32); __v });
    ({ let __v = (((p1_).wrapping_add(((0x68) as u32)))); puVar1 = __v; __v });
    ({ let __v = (0x12); iVar2 = __v; __v });
    loop {
        ({ let __a3 = (((((((puVar1) as u32)) as usize))) as usize); let __v = (((leaf_rd_u32((((((((puVar1) as u32)) as usize))) as usize))) & (0xfffffffeu32))); leaf_wr_u32((__a3), (((leaf_rd_u32((((((((puVar1) as u32)) as usize))) as usize))) & (0xfffffffeu32))) as u32); __v });
        ({ let __v = (((puVar1).wrapping_add(((0x34) as u32)))); puVar1 = __v; __v });
        ({ let __v = (((iVar2).wrapping_add((-((1) as i32))))); iVar2 = __v; __v });
        if !(((iVar2) != (0))) { break; }
    }
    ({ let __a4 = (((((((((p1_).wrapping_add(((0x420) as u32)))) as u32)) as usize))) as usize); let __v = (((leaf_rd_u32((((((((((p1_).wrapping_add(((0x420) as u32)))) as u32)) as usize))) as usize))) & (0xfffffffeu32))); leaf_wr_u32((__a4), (((leaf_rd_u32((((((((((p1_).wrapping_add(((0x420) as u32)))) as u32)) as usize))) as usize))) & (0xfffffffeu32))) as u32); __v });
    ({ let __v = (p1_); puVar3 = __v; __v });
    {
        ({ let __v = (0x109); iVar2 = __v; __v });
        while (((iVar2) != (0))) {
            ({ let __a5 = (((((((puVar3) as u32)) as usize))) as usize); let __v = (((0) as u32)); leaf_wr_u32((__a5), (((0) as u32)) as u32); __v });
            ({ let __v = (((puVar3).wrapping_add(((0x4) as u32)))); puVar3 = __v; __v });
            ({ let __v = (((iVar2).wrapping_add((-((1) as i32))))); iVar2 = __v; __v });
        }
    }
    if (((((leaf_rd_u32((((((((((p1_).wrapping_add(((0x20) as u32)))) as u32)) as usize))) as usize))) & (((1) as u32)))) == (((0) as u32)))) {
        ({ let __a6 = (((((((((p1_).wrapping_add(((0x14) as u32)))) as u32)) as usize))) as usize); let __v = (((0) as u32)); leaf_wr_u32((__a6), (((0) as u32)) as u32); __v });
        ({ let __a7 = (((((((((p1_).wrapping_add(((0x10) as u32)))) as u32)) as usize))) as usize); let __v = (0xfff0bdc1u32); leaf_wr_u32((__a7), (0xfff0bdc1u32) as u32); __v });
        ({ let __a8 = (((((((((p1_).wrapping_add(((0x18) as u32)))) as u32)) as usize))) as usize); let __v = (((0) as u32)); leaf_wr_u32((__a8), (((0) as u32)) as u32); __v });
        ({ let __a9 = (((((((((p1_).wrapping_add(((0x1c) as u32)))) as u32)) as usize))) as usize); let __v = (((0x476f78) as u32)); leaf_wr_u32((__a9), (((0x476f78) as u32)) as u32); __v });
        ({ let __a10 = (((((((((p1_).wrapping_add(((0x20) as u32)))) as u32)) as usize))) as usize); let __v = (((leaf_rd_u32((((((((((p1_).wrapping_add(((0x20) as u32)))) as u32)) as usize))) as usize))) | (((1) as u32)))); leaf_wr_u32((__a10), (((leaf_rd_u32((((((((((p1_).wrapping_add(((0x20) as u32)))) as u32)) as usize))) as usize))) | (((1) as u32)))) as u32); __v });
    }
    ({ let __a11 = (((((((((p1_).wrapping_add(((0x14) as u32)))) as u32)) as usize))) as usize); let __v = (((0) as u32)); leaf_wr_u32((__a11), (((0) as u32)) as u32); __v });
    ({ let __a12 = (((((((((p1_).wrapping_add(((0x18) as u32)))) as u32)) as usize))) as usize); let __v = (((0) as u32)); leaf_wr_u32((__a12), (((0) as u32)) as u32); __v });
    ({ let __a13 = (((((((((p1_).wrapping_add(((0x10) as u32)))) as u32)) as usize))) as usize); let __v = (0xffffffffu32); leaf_wr_u32((__a13), (0xffffffffu32) as u32); __v });
    return ((p1_) as u32);
}

// // 0x00421c00: ghidra (inventoried as FUN_00421C00)
pub unsafe fn Fn00421C00(mut p0: *mut u8, mut p1: u32, mut p2: i32, mut p3: i32, mut p4: i32, mut p5: i32, mut p6: i32, mut p7: i32, mut p8: i32, mut p9: i32, mut p10: i32) -> u32 {
    let mut p0: usize = p0 as usize;
    let mut p0_: u32 = ((((p0) as usize)) as u32);
    if ((((-((1) as i32))) < (leaf_rd_i32((((((((p0_) as u32)) as usize))) as usize))))) {
        return ((0xffffffffu32) as u32);
    }
    ({ let __a1 = (((((((p0_) as u32)) as usize))) as usize); let __v = (p3); leaf_wr_i32((__a1), (p3) as i32); __v });
    ({ let __a2 = (((((((((p0_).wrapping_add(((0x2c) as u32)))) as u32)) as usize))) as usize); let __v = (p2); leaf_wr_i32((__a2), (p2) as i32); __v });
    ({ let __a3 = (((((((((p0_).wrapping_add(((0x30) as u32)))) as u32)) as usize))) as usize); let __v = (p4); leaf_wr_i32((__a3), (p4) as i32); __v });
    ({ let __a4 = (((((((((p0_).wrapping_add(((0x34) as u32)))) as u32)) as usize))) as usize); let __v = (p5); leaf_wr_i32((__a4), (p5) as i32); __v });
    ({ let __a5 = (((((((((p0_).wrapping_add(((0x38) as u32)))) as u32)) as usize))) as usize); let __v = (p6); leaf_wr_i32((__a5), (p6) as i32); __v });
    ({ let __a6 = (((((((((p0_).wrapping_add(((0x3c) as u32)))) as u32)) as usize))) as usize); let __v = (p7); leaf_wr_i32((__a6), (p7) as i32); __v });
    ({ let __a7 = (((((((((p0_).wrapping_add(((0x40) as u32)))) as u32)) as usize))) as usize); let __v = (p8); leaf_wr_i32((__a7), (p8) as i32); __v });
    ({ let __a8 = (((((((((p0_).wrapping_add(((0x44) as u32)))) as u32)) as usize))) as usize); let __v = (p9); leaf_wr_i32((__a8), (p9) as i32); __v });
    ({ let __a9 = (((((((((p0_).wrapping_add(((0x48) as u32)))) as u32)) as usize))) as usize); let __v = (p10); leaf_wr_i32((__a9), (p10) as i32); __v });
    return ((0) as u32);
}

// // 0x00434a80: ghidra (inventoried as FUN_00434A80)
pub unsafe fn Fn00434A80(mut p0: *mut u8, mut p1: *mut u8, mut p2: *mut u8, mut p3: u32, mut p4: u8) {
    let mut p0: usize = p0 as usize;
    let mut p1: usize = p1 as usize;
    let mut p2: usize = p2 as usize;
    let mut p0_: u32 = ((((p0) as usize)) as u32);
    let mut p1_: u32 = ((((p1) as usize)) as u32);
    let mut p2_: u32 = ((((p2) as usize)) as u32);
    ({ let __a1 = (((((((((p0_).wrapping_add(((0xb4) as u32)))) as u32)) as usize))) as usize); let __v = (p3); leaf_wr_u32((__a1), (p3) as u32); __v });
    ({ let __a2 = (((((((((p0_).wrapping_add(((0x88) as u32)))) as u32)) as usize))) as usize); let __v = (leaf_rd_u32(((((LEAF_GLOB((0x491c14u32) as u32) as usize))) as usize))); leaf_wr_u32((__a2), (leaf_rd_u32(((((LEAF_GLOB((0x491c14u32) as u32) as usize))) as usize))) as u32); __v });
    ({ let __a3 = (((((((((p0_).wrapping_add(((0x8c) as u32)))) as u32)) as usize))) as usize); let __v = (leaf_rd_u32(((((LEAF_GLOB((0x491c18u32) as u32) as usize))) as usize))); leaf_wr_u32((__a3), (leaf_rd_u32(((((LEAF_GLOB((0x491c18u32) as u32) as usize))) as usize))) as u32); __v });
    ({ let __a4 = (((((((((p0_).wrapping_add(((0x90) as u32)))) as u32)) as usize))) as usize); let __v = (leaf_rd_u32(((((LEAF_GLOB((0x491c1cu32) as u32) as usize))) as usize))); leaf_wr_u32((__a4), (leaf_rd_u32(((((LEAF_GLOB((0x491c1cu32) as u32) as usize))) as usize))) as u32); __v });
    ({ let __a5 = (((((((((p0_).wrapping_add(((0x94) as u32)))) as u32)) as usize))) as usize); let __v = (leaf_rd_u32(((((LEAF_GLOB((0x491c14u32) as u32) as usize))) as usize))); leaf_wr_u32((__a5), (leaf_rd_u32(((((LEAF_GLOB((0x491c14u32) as u32) as usize))) as usize))) as u32); __v });
    ({ let __a6 = (((((((((p0_).wrapping_add(((0x98) as u32)))) as u32)) as usize))) as usize); let __v = (leaf_rd_u32(((((LEAF_GLOB((0x491c18u32) as u32) as usize))) as usize))); leaf_wr_u32((__a6), (leaf_rd_u32(((((LEAF_GLOB((0x491c18u32) as u32) as usize))) as usize))) as u32); __v });
    ({ let __a7 = (((((((((p0_).wrapping_add(((0x9c) as u32)))) as u32)) as usize))) as usize); let __v = (leaf_rd_u32(((((LEAF_GLOB((0x491c1cu32) as u32) as usize))) as usize))); leaf_wr_u32((__a7), (leaf_rd_u32(((((LEAF_GLOB((0x491c1cu32) as u32) as usize))) as usize))) as u32); __v });
    ({ let __a8 = (((((((((p0_).wrapping_add(((0xb8) as u32)))) as u32)) as usize))) as usize); let __v = (((p4) as u32)); leaf_wr_u32((__a8), (((p4) as u32)) as u32); __v });
    ({ let __a9 = (((((((((p0_).wrapping_add(((0x70) as u32)))) as u32)) as usize))) as usize); let __v = (leaf_rd_u32((((((((p2_) as u32)) as usize))) as usize))); leaf_wr_u32((__a9), (leaf_rd_u32((((((((p2_) as u32)) as usize))) as usize))) as u32); __v });
    ({ let __a10 = (((((((((p0_).wrapping_add(((0x74) as u32)))) as u32)) as usize))) as usize); let __v = (leaf_rd_u32((((((((((p2_).wrapping_add(((0x4) as u32)))) as u32)) as usize))) as usize))); leaf_wr_u32((__a10), (leaf_rd_u32((((((((((p2_).wrapping_add(((0x4) as u32)))) as u32)) as usize))) as usize))) as u32); __v });
    ({ let __a11 = (((((((((p0_).wrapping_add(((0x78) as u32)))) as u32)) as usize))) as usize); let __v = (leaf_rd_u32((((((((((p2_).wrapping_add(((0x8) as u32)))) as u32)) as usize))) as usize))); leaf_wr_u32((__a11), (leaf_rd_u32((((((((((p2_).wrapping_add(((0x8) as u32)))) as u32)) as usize))) as usize))) as u32); __v });
    ({ let __a12 = (((((((((p0_).wrapping_add(((0x7c) as u32)))) as u32)) as usize))) as usize); let __v = (leaf_rd_u32((((((((p1_) as u32)) as usize))) as usize))); leaf_wr_u32((__a12), (leaf_rd_u32((((((((p1_) as u32)) as usize))) as usize))) as u32); __v });
    ({ let __a13 = (((((((((p0_).wrapping_add(((0x80) as u32)))) as u32)) as usize))) as usize); let __v = (leaf_rd_u32((((((((((p1_).wrapping_add(((0x4) as u32)))) as u32)) as usize))) as usize))); leaf_wr_u32((__a13), (leaf_rd_u32((((((((((p1_).wrapping_add(((0x4) as u32)))) as u32)) as usize))) as usize))) as u32); __v });
    ({ let __a14 = (((((((((p0_).wrapping_add(((0x84) as u32)))) as u32)) as usize))) as usize); let __v = (leaf_rd_u32((((((((((p1_).wrapping_add(((0x8) as u32)))) as u32)) as usize))) as usize))); leaf_wr_u32((__a14), (leaf_rd_u32((((((((((p1_).wrapping_add(((0x8) as u32)))) as u32)) as usize))) as usize))) as u32); __v });
    if (((((leaf_rd_u32((((((((((p0_).wrapping_add(((0xb0) as u32)))) as u32)) as usize))) as usize))) & (((1) as u32)))) == (((0) as u32)))) {
        ({ let __a15 = (((((((((p0_).wrapping_add(((0xa4) as u32)))) as u32)) as usize))) as usize); let __v = (((0) as u32)); leaf_wr_u32((__a15), (((0) as u32)) as u32); __v });
        ({ let __a16 = (((((((((p0_).wrapping_add(((0xa0) as u32)))) as u32)) as usize))) as usize); let __v = (0xfff0bdc1u32); leaf_wr_u32((__a16), (0xfff0bdc1u32) as u32); __v });
        ({ let __a17 = (((((((((p0_).wrapping_add(((0xa8) as u32)))) as u32)) as usize))) as usize); let __v = (((0) as u32)); leaf_wr_u32((__a17), (((0) as u32)) as u32); __v });
        ({ let __a18 = (((((((((p0_).wrapping_add(((0xac) as u32)))) as u32)) as usize))) as usize); let __v = (((0x476f78) as u32)); leaf_wr_u32((__a18), (((0x476f78) as u32)) as u32); __v });
        ({ let __a19 = (((((((((p0_).wrapping_add(((0xb0) as u32)))) as u32)) as usize))) as usize); let __v = (((leaf_rd_u32((((((((((p0_).wrapping_add(((0xb0) as u32)))) as u32)) as usize))) as usize))) | (((1) as u32)))); leaf_wr_u32((__a19), (((leaf_rd_u32((((((((((p0_).wrapping_add(((0xb0) as u32)))) as u32)) as usize))) as usize))) | (((1) as u32)))) as u32); __v });
    }
    ({ let __a20 = (((((((((p0_).wrapping_add(((0xa4) as u32)))) as u32)) as usize))) as usize); let __v = (((0) as u32)); leaf_wr_u32((__a20), (((0) as u32)) as u32); __v });
    ({ let __a21 = (((((((((p0_).wrapping_add(((0xa8) as u32)))) as u32)) as usize))) as usize); let __v = (((0) as u32)); leaf_wr_u32((__a21), (((0) as u32)) as u32); __v });
    ({ let __a22 = (((((((((p0_).wrapping_add(((0xa0) as u32)))) as u32)) as usize))) as usize); let __v = (0xffffffffu32); leaf_wr_u32((__a22), (0xffffffffu32) as u32); __v });
    return;
}

// // 0x0041a0a0: ghidra (inventoried as FUN_0041A0A0)
pub unsafe fn Fn0041A0A0(mut p0: *mut u8) {
    let mut p0: usize = p0 as usize;
    let mut p0_: u32 = ((((p0) as usize)) as u32);
    let mut cVar1: i8 = 0;
    let mut pcVar2: u32 = 0;
    let mut iVar3: i32 = 0;
    let mut pcVar4: u32 = 0;
    while (((((({ ({ let __v = (leaf_rd_i8((((((((p0_) as u32)) as usize))) as usize))); cVar1 = __v; __v }); (((((cVar1) == (0x20i8))) || (((cVar1) == (b'\t' as i8))))) })) || (((cVar1) == (b'\n' as i8))))) || (((cVar1) == (b'\r' as i8))))) {
        ({ let __v = (p0_); pcVar2 = __v; __v });
        loop {
            ({ let __v = (leaf_rd_i8((((((((pcVar2) as u32)) as usize))) as usize))); cVar1 = __v; __v });
            ({ let __v = (((pcVar2).wrapping_add(((1) as u32)))); pcVar2 = __v; __v });
            if !(((cVar1) != (0i8))) { break; }
        }
        ({ let __v = (((((pcVar2).wrapping_sub(((p0_).wrapping_add(((1) as u32)))))) as i32)); iVar3 = __v; __v });
        if (((0) < (iVar3))) {
            ({ let __v = (p0_); pcVar4 = __v; __v });
            ({ let __v = (p0_); pcVar2 = __v; __v });
            {
                while (({ ({ let __v = (((pcVar2).wrapping_add(((1) as u32)))); pcVar2 = __v; __v }); (((iVar3) != (0))) })) {
                    ({ let __a1 = (((((((pcVar4) as u32)) as usize))) as usize); let __v = (leaf_rd_i8((((((((pcVar2) as u32)) as usize))) as usize))); leaf_wr_i8((__a1), (leaf_rd_i8((((((((pcVar2) as u32)) as usize))) as usize))) as i8); __v });
                    ({ let __v = (((pcVar4).wrapping_add(((1) as u32)))); pcVar4 = __v; __v });
                    ({ let __v = (((iVar3).wrapping_add((-((1) as i32))))); iVar3 = __v; __v });
                }
            }
        }
    }
    ({ let __v = (p0_); pcVar2 = __v; __v });
    loop {
        ({ let __v = (leaf_rd_i8((((((((pcVar2) as u32)) as usize))) as usize))); cVar1 = __v; __v });
        ({ let __v = (((pcVar2).wrapping_add(((1) as u32)))); pcVar2 = __v; __v });
        if !(((cVar1) != (0i8))) { break; }
    }
    ({ let __v = (((((pcVar2).wrapping_sub(((p0_).wrapping_add(((1) as u32)))))) as i32)); iVar3 = __v; __v });
    while (({ ({ let __v = (((iVar3).wrapping_add((-((1) as i32))))); iVar3 = __v; __v }); ((((((-((1) as i32))) < (iVar3))) && (((({ ({ let __v = (leaf_rd_i8((((((((((p0_).wrapping_add(((((iVar3).wrapping_mul(1))) as u32)))) as u32)) as usize))) as usize))); cVar1 = __v; __v }); (((((cVar1) == (0x20i8))) || (((cVar1) == (b'\t' as i8))))) })) || (((((cVar1) == (b'\n' as i8))) || (((cVar1) == (b'\r' as i8))))))))) })) {
        ({ let __a2 = (((((((((p0_).wrapping_add(((((iVar3).wrapping_mul(1))) as u32)))) as u32)) as usize))) as usize); let __v = (0i8); leaf_wr_i8((__a2), (0i8) as i8); __v });
    }
    return;
}

// // 0x00421f80: ghidra (inventoried as FUN_00421F80)
pub unsafe fn Fn00421F80(mut p0: *mut u8) -> f64 {
    let mut p0: usize = p0 as usize;
    let mut p0_: u32 = ((((p0) as usize)) as u32);
    return ((((((leaf_rd_f32(((((LEAF_GLOB((0x470b44u32) as u32) as usize))) as usize))) as f64)) - (((((leaf_rd_f64((((((((((p0_).wrapping_add(((0x24) as u32)))) as u32)) as usize))) as usize))) / (leaf_rd_f64((((((((((p0_).wrapping_add(((0x2c) as u32)))) as u32)) as usize))) as usize))))) * (((leaf_rd_f32(((((LEAF_GLOB((0x470b44u32) as u32) as usize))) as usize))) as f64)))))) as f64);
}

// // 0x0043e460: ghidra (inventoried as FUN_0043E460)
pub unsafe fn Fn0043E460(mut p0: *mut u8, mut p1: u32, mut p2: *mut u8, mut p3: u32, mut p4: u32) {
    let mut p0: usize = p0 as usize;
    let mut p2: usize = p2 as usize;
    let mut p0_: u32 = ((((p0) as usize)) as u32);
    let mut p2_: u32 = ((((p2) as usize)) as u32);
    let mut cVar1: i8 = 0;
    let mut iVar2: i32 = 0;
    let mut piVar3: u32 = 0;
    let mut iVar4: i32 = 0;
    ({ let __v = (0); iVar2 = __v; __v });
    ({ let __v = (((p0_).wrapping_add(((0x1f88) as u32)))); piVar3 = __v; __v });
    loop {
        if (((leaf_rd_i32((((((((piVar3) as u32)) as usize))) as usize))) == (0))) {
            ({ let __v = (((((((((iVar2).wrapping_mul(0x10c))) as u32)).wrapping_add(p0_))) as i32)); iVar2 = __v; __v });
            ({ let __a1 = (((((((((iVar2).wrapping_add(0x1f88))) as u32)) as usize))) as usize); let __v = (p3); leaf_wr_u32((__a1), (p3) as u32); __v });
            ({ let __a2 = (((((((((iVar2).wrapping_add(0x1f8c))) as u32)) as usize))) as usize); let __v = (p4); leaf_wr_u32((__a2), (p4) as u32); __v });
            ({ let __v = (((((((((iVar2).wrapping_add(0x1f94))) as u32)).wrapping_sub(p2_))) as i32)); iVar4 = __v; __v });
            loop {
                ({ let __v = (leaf_rd_i8((((((((p2_) as u32)) as usize))) as usize))); cVar1 = __v; __v });
                ({ let __a3 = (((((((((p2_).wrapping_add(((((iVar4).wrapping_mul(1))) as u32)))) as u32)) as usize))) as usize); let __v = (cVar1); leaf_wr_i8((__a3), (cVar1) as i8); __v });
                ({ let __v = (((p2_).wrapping_add(((1) as u32)))); p2_ = __v; __v });
                if !(((cVar1) != (0i8))) { break; }
            }
            ({ let __a4 = (((((((((iVar2).wrapping_add(0x1f90))) as u32)) as usize))) as usize); let __v = (((0) as u32)); leaf_wr_u32((__a4), (((0) as u32)) as u32); __v });
            return;
        }
        ({ let __v = (((iVar2).wrapping_add(1))); iVar2 = __v; __v });
        ({ let __v = (((piVar3).wrapping_add(((0x10c) as u32)))); piVar3 = __v; __v });
        if !(((iVar2) < (0x1f))) { break; }
    }
    return;
}

// // 0x0043eda0: ghidra (inventoried as FUN_0043EDA0)
pub unsafe fn Fn0043EDA0(mut p0: *mut u8, mut p1: u8, mut p2: *mut u8, mut p3: u16) -> u32 {
    let mut p0: usize = p0 as usize;
    let mut p2: usize = p2 as usize;
    let mut p0_: u32 = ((((p0) as usize)) as u32);
    let mut p2_: u32 = ((((p2) as usize)) as u32);
    if (((((((p3) as i32)) & (((1) << (((((p1) as i32)) & (0x1f))))))) != (0))) {
        match leaf_rd_u32((((((((p0_) as u32)) as usize))) as usize)) {
            10000 => {
            return ((((p2_).wrapping_add(((0x30c) as u32)))) as u32);
        }
            0x2711 => {
            return ((((p2_).wrapping_add(((0x310) as u32)))) as u32);
        }
            0x2712 => {
            return ((((p2_).wrapping_add(((0x314) as u32)))) as u32);
        }
            0x2713 => {
            return ((((p2_).wrapping_add(((0x318) as u32)))) as u32);
        }
            0x2718 => {
            return ((((p2_).wrapping_add(((0x32c) as u32)))) as u32);
        }
            0x2719 => {
            ({ let __v = (((p2_).wrapping_add(((0x330) as u32)))); p0_ = __v; __v });
        }
            _ => {}
        }
    }
    return ((p0_) as u32);
}

// // 0x00442050: ghidra (inventoried as FUN_00442050)
pub unsafe fn Fn00442050(mut p0: *mut u8, mut p1: *mut u8, mut p2: *mut u8, mut p3: u32, mut p4: u8) {
    let mut p0: usize = p0 as usize;
    let mut p1: usize = p1 as usize;
    let mut p2: usize = p2 as usize;
    let mut p0_: u32 = ((((p0) as usize)) as u32);
    let mut p1_: u32 = ((((p1) as usize)) as u32);
    let mut p2_: u32 = ((((p2) as usize)) as u32);
    let mut uVar1: u8 = 0;
    let mut uVar2: u8 = 0;
    let mut uVar3: u8 = 0;
    let mut uVar4: u8 = 0;
    let mut uVar5: u8 = 0;
    ({ let __a1 = (((((((((p0_).wrapping_add(((0x200) as u32)))) as u32)) as usize))) as usize); let __v = (p3); leaf_wr_u32((__a1), (p3) as u32); __v });
    ({ let __a2 = (((((((((p0_).wrapping_add(((0x1d4) as u32)))) as u32)) as usize))) as usize); let __v = (((0) as u32)); leaf_wr_u32((__a2), (((0) as u32)) as u32); __v });
    ({ let __a3 = (((((((((p0_).wrapping_add(((0x1d8) as u32)))) as u32)) as usize))) as usize); let __v = (((0) as u32)); leaf_wr_u32((__a3), (((0) as u32)) as u32); __v });
    ({ let __a4 = (((((((((p0_).wrapping_add(((0x1dc) as u32)))) as u32)) as usize))) as usize); let __v = (((0) as u32)); leaf_wr_u32((__a4), (((0) as u32)) as u32); __v });
    ({ let __a5 = (((((((((p0_).wrapping_add(((0x1e0) as u32)))) as u32)) as usize))) as usize); let __v = (((0) as u32)); leaf_wr_u32((__a5), (((0) as u32)) as u32); __v });
    ({ let __a6 = (((((((((p0_).wrapping_add(((0x1e4) as u32)))) as u32)) as usize))) as usize); let __v = (((0) as u32)); leaf_wr_u32((__a6), (((0) as u32)) as u32); __v });
    ({ let __a7 = (((((((((p0_).wrapping_add(((0x1e8) as u32)))) as u32)) as usize))) as usize); let __v = (((0) as u32)); leaf_wr_u32((__a7), (((0) as u32)) as u32); __v });
    ({ let __a8 = (((((((((p0_).wrapping_add(((0x204) as u32)))) as u32)) as usize))) as usize); let __v = (((p4) as u32)); leaf_wr_u32((__a8), (((p4) as u32)) as u32); __v });
    ({ let __v = (leaf_rd_u8((((((((((p1_).wrapping_add(((0x2) as u32)))) as u32)) as usize))) as usize))); uVar1 = __v; __v });
    ({ let __v = (leaf_rd_u8((((((((((p1_).wrapping_add(((0x1) as u32)))) as u32)) as usize))) as usize))); uVar2 = __v; __v });
    ({ let __v = (leaf_rd_u8((((((((p1_) as u32)) as usize))) as usize))); uVar3 = __v; __v });
    ({ let __v = (leaf_rd_u8((((((((((p2_).wrapping_add(((0x2) as u32)))) as u32)) as usize))) as usize))); uVar4 = __v; __v });
    ({ let __v = (leaf_rd_u8((((((((((p2_).wrapping_add(((0x1) as u32)))) as u32)) as usize))) as usize))); uVar5 = __v; __v });
    ({ let __a9 = (((((((((p0_).wrapping_add(((0x1bc) as u32)))) as u32)) as usize))) as usize); let __v = (((leaf_rd_u8((((((((p2_) as u32)) as usize))) as usize))) as u32)); leaf_wr_u32((__a9), (((leaf_rd_u8((((((((p2_) as u32)) as usize))) as usize))) as u32)) as u32); __v });
    ({ let __a10 = (((((((((p0_).wrapping_add(((0x1c0) as u32)))) as u32)) as usize))) as usize); let __v = (((uVar5) as u32)); leaf_wr_u32((__a10), (((uVar5) as u32)) as u32); __v });
    ({ let __a11 = (((((((((p0_).wrapping_add(((0x1c4) as u32)))) as u32)) as usize))) as usize); let __v = (((uVar4) as u32)); leaf_wr_u32((__a11), (((uVar4) as u32)) as u32); __v });
    ({ let __a12 = (((((((((p0_).wrapping_add(((0x1c8) as u32)))) as u32)) as usize))) as usize); let __v = (((uVar3) as u32)); leaf_wr_u32((__a12), (((uVar3) as u32)) as u32); __v });
    ({ let __a13 = (((((((((p0_).wrapping_add(((0x1cc) as u32)))) as u32)) as usize))) as usize); let __v = (((uVar2) as u32)); leaf_wr_u32((__a13), (((uVar2) as u32)) as u32); __v });
    ({ let __a14 = (((((((((p0_).wrapping_add(((0x1d0) as u32)))) as u32)) as usize))) as usize); let __v = (((uVar1) as u32)); leaf_wr_u32((__a14), (((uVar1) as u32)) as u32); __v });
    if (((((leaf_rd_u32((((((((((p0_).wrapping_add(((0x1fc) as u32)))) as u32)) as usize))) as usize))) & (((1) as u32)))) == (((0) as u32)))) {
        ({ let __a15 = (((((((((p0_).wrapping_add(((0x1f0) as u32)))) as u32)) as usize))) as usize); let __v = (((0) as u32)); leaf_wr_u32((__a15), (((0) as u32)) as u32); __v });
        ({ let __a16 = (((((((((p0_).wrapping_add(((0x1ec) as u32)))) as u32)) as usize))) as usize); let __v = (0xfff0bdc1u32); leaf_wr_u32((__a16), (0xfff0bdc1u32) as u32); __v });
        ({ let __a17 = (((((((((p0_).wrapping_add(((500) as u32)))) as u32)) as usize))) as usize); let __v = (((0) as u32)); leaf_wr_u32((__a17), (((0) as u32)) as u32); __v });
        ({ let __a18 = (((((((((p0_).wrapping_add(((0x1f8) as u32)))) as u32)) as usize))) as usize); let __v = (((0x476f78) as u32)); leaf_wr_u32((__a18), (((0x476f78) as u32)) as u32); __v });
        ({ let __a19 = (((((((((p0_).wrapping_add(((0x1fc) as u32)))) as u32)) as usize))) as usize); let __v = (((leaf_rd_u32((((((((((p0_).wrapping_add(((0x1fc) as u32)))) as u32)) as usize))) as usize))) | (((1) as u32)))); leaf_wr_u32((__a19), (((leaf_rd_u32((((((((((p0_).wrapping_add(((0x1fc) as u32)))) as u32)) as usize))) as usize))) | (((1) as u32)))) as u32); __v });
    }
    ({ let __a20 = (((((((((p0_).wrapping_add(((0x1f0) as u32)))) as u32)) as usize))) as usize); let __v = (((0) as u32)); leaf_wr_u32((__a20), (((0) as u32)) as u32); __v });
    ({ let __a21 = (((((((((p0_).wrapping_add(((500) as u32)))) as u32)) as usize))) as usize); let __v = (((0) as u32)); leaf_wr_u32((__a21), (((0) as u32)) as u32); __v });
    ({ let __a22 = (((((((((p0_).wrapping_add(((0x1ec) as u32)))) as u32)) as usize))) as usize); let __v = (0xffffffffu32); leaf_wr_u32((__a22), (0xffffffffu32) as u32); __v });
    return;
}

// // 0x00442220: ghidra (inventoried as FUN_00442220)
pub unsafe fn Fn00442220(mut p0: *mut u8, mut p1: *mut u8, mut p2: *mut u8, mut p3: u32, mut p4: u8) {
    let mut p0: usize = p0 as usize;
    let mut p1: usize = p1 as usize;
    let mut p2: usize = p2 as usize;
    let mut p0_: u32 = ((((p0) as usize)) as u32);
    let mut p1_: u32 = ((((p1) as usize)) as u32);
    let mut p2_: u32 = ((((p2) as usize)) as u32);
    let mut uVar1: u8 = 0;
    let mut uVar2: u8 = 0;
    let mut uVar3: u8 = 0;
    let mut uVar4: u8 = 0;
    let mut uVar5: u8 = 0;
    ({ let __a1 = (((((((((p0_).wrapping_add(((0x100) as u32)))) as u32)) as usize))) as usize); let __v = (p3); leaf_wr_u32((__a1), (p3) as u32); __v });
    ({ let __a2 = (((((((((p0_).wrapping_add(((0xd4) as u32)))) as u32)) as usize))) as usize); let __v = (((0) as u32)); leaf_wr_u32((__a2), (((0) as u32)) as u32); __v });
    ({ let __a3 = (((((((((p0_).wrapping_add(((0xd8) as u32)))) as u32)) as usize))) as usize); let __v = (((0) as u32)); leaf_wr_u32((__a3), (((0) as u32)) as u32); __v });
    ({ let __a4 = (((((((((p0_).wrapping_add(((0xdc) as u32)))) as u32)) as usize))) as usize); let __v = (((0) as u32)); leaf_wr_u32((__a4), (((0) as u32)) as u32); __v });
    ({ let __a5 = (((((((((p0_).wrapping_add(((0xe0) as u32)))) as u32)) as usize))) as usize); let __v = (((0) as u32)); leaf_wr_u32((__a5), (((0) as u32)) as u32); __v });
    ({ let __a6 = (((((((((p0_).wrapping_add(((0xe4) as u32)))) as u32)) as usize))) as usize); let __v = (((0) as u32)); leaf_wr_u32((__a6), (((0) as u32)) as u32); __v });
    ({ let __a7 = (((((((((p0_).wrapping_add(((0xe8) as u32)))) as u32)) as usize))) as usize); let __v = (((0) as u32)); leaf_wr_u32((__a7), (((0) as u32)) as u32); __v });
    ({ let __a8 = (((((((((p0_).wrapping_add(((0x104) as u32)))) as u32)) as usize))) as usize); let __v = (((p4) as u32)); leaf_wr_u32((__a8), (((p4) as u32)) as u32); __v });
    ({ let __v = (leaf_rd_u8((((((((((p1_).wrapping_add(((0x2) as u32)))) as u32)) as usize))) as usize))); uVar1 = __v; __v });
    ({ let __v = (leaf_rd_u8((((((((((p1_).wrapping_add(((0x1) as u32)))) as u32)) as usize))) as usize))); uVar2 = __v; __v });
    ({ let __v = (leaf_rd_u8((((((((p1_) as u32)) as usize))) as usize))); uVar3 = __v; __v });
    ({ let __v = (leaf_rd_u8((((((((((p2_).wrapping_add(((0x2) as u32)))) as u32)) as usize))) as usize))); uVar4 = __v; __v });
    ({ let __v = (leaf_rd_u8((((((((((p2_).wrapping_add(((0x1) as u32)))) as u32)) as usize))) as usize))); uVar5 = __v; __v });
    ({ let __a9 = (((((((((p0_).wrapping_add(((0xbc) as u32)))) as u32)) as usize))) as usize); let __v = (((leaf_rd_u8((((((((p2_) as u32)) as usize))) as usize))) as u32)); leaf_wr_u32((__a9), (((leaf_rd_u8((((((((p2_) as u32)) as usize))) as usize))) as u32)) as u32); __v });
    ({ let __a10 = (((((((((p0_).wrapping_add(((0xc0) as u32)))) as u32)) as usize))) as usize); let __v = (((uVar5) as u32)); leaf_wr_u32((__a10), (((uVar5) as u32)) as u32); __v });
    ({ let __a11 = (((((((((p0_).wrapping_add(((0xc4) as u32)))) as u32)) as usize))) as usize); let __v = (((uVar4) as u32)); leaf_wr_u32((__a11), (((uVar4) as u32)) as u32); __v });
    ({ let __a12 = (((((((((p0_).wrapping_add(((200) as u32)))) as u32)) as usize))) as usize); let __v = (((uVar3) as u32)); leaf_wr_u32((__a12), (((uVar3) as u32)) as u32); __v });
    ({ let __a13 = (((((((((p0_).wrapping_add(((0xcc) as u32)))) as u32)) as usize))) as usize); let __v = (((uVar2) as u32)); leaf_wr_u32((__a13), (((uVar2) as u32)) as u32); __v });
    ({ let __a14 = (((((((((p0_).wrapping_add(((0xd0) as u32)))) as u32)) as usize))) as usize); let __v = (((uVar1) as u32)); leaf_wr_u32((__a14), (((uVar1) as u32)) as u32); __v });
    if (((((leaf_rd_u32((((((((((p0_).wrapping_add(((0xfc) as u32)))) as u32)) as usize))) as usize))) & (((1) as u32)))) == (((0) as u32)))) {
        ({ let __a15 = (((((((((p0_).wrapping_add(((0xf0) as u32)))) as u32)) as usize))) as usize); let __v = (((0) as u32)); leaf_wr_u32((__a15), (((0) as u32)) as u32); __v });
        ({ let __a16 = (((((((((p0_).wrapping_add(((0xec) as u32)))) as u32)) as usize))) as usize); let __v = (0xfff0bdc1u32); leaf_wr_u32((__a16), (0xfff0bdc1u32) as u32); __v });
        ({ let __a17 = (((((((((p0_).wrapping_add(((0xf4) as u32)))) as u32)) as usize))) as usize); let __v = (((0) as u32)); leaf_wr_u32((__a17), (((0) as u32)) as u32); __v });
        ({ let __a18 = (((((((((p0_).wrapping_add(((0xf8) as u32)))) as u32)) as usize))) as usize); let __v = (((0x476f78) as u32)); leaf_wr_u32((__a18), (((0x476f78) as u32)) as u32); __v });
        ({ let __a19 = (((((((((p0_).wrapping_add(((0xfc) as u32)))) as u32)) as usize))) as usize); let __v = (((leaf_rd_u32((((((((((p0_).wrapping_add(((0xfc) as u32)))) as u32)) as usize))) as usize))) | (((1) as u32)))); leaf_wr_u32((__a19), (((leaf_rd_u32((((((((((p0_).wrapping_add(((0xfc) as u32)))) as u32)) as usize))) as usize))) | (((1) as u32)))) as u32); __v });
    }
    ({ let __a20 = (((((((((p0_).wrapping_add(((0xf0) as u32)))) as u32)) as usize))) as usize); let __v = (((0) as u32)); leaf_wr_u32((__a20), (((0) as u32)) as u32); __v });
    ({ let __a21 = (((((((((p0_).wrapping_add(((0xf4) as u32)))) as u32)) as usize))) as usize); let __v = (((0) as u32)); leaf_wr_u32((__a21), (((0) as u32)) as u32); __v });
    ({ let __a22 = (((((((((p0_).wrapping_add(((0xec) as u32)))) as u32)) as usize))) as usize); let __v = (0xffffffffu32); leaf_wr_u32((__a22), (0xffffffffu32) as u32); __v });
    return;
}

// // 0x00447790: ghidra (inventoried as FUN_00447790)
pub unsafe fn Fn00447790(mut p0: *mut u8) -> u32 {
    let mut p0: usize = p0 as usize;
    let mut p0_: u32 = ((((p0) as usize)) as u32);
    let mut iVar1: i32 = 0;
    let mut piVar2: u32 = 0;
    let mut uVar3: u32 = 0;
    ({ let __v = (((0) as u32)); uVar3 = __v; __v });
    ({ let __v = (((p0_).wrapping_add(((0x3ad06c) as u32)))); piVar2 = __v; __v });
    while (({ ({ let __v = (leaf_rd_i32((((((((piVar2) as u32)) as usize))) as usize))); iVar1 = __v; __v }); (((((iVar1) == (0))) || (((((leaf_rd_u32((((((((((iVar1).wrapping_add(0x128))) as u32)) as usize))) as usize))) == (((0) as u32)))) && (((leaf_rd_u32((((((((((iVar1).wrapping_add(0x124))) as u32)) as usize))) as usize))) == (((0) as u32)))))))) })) {
        ({ let __v = (((uVar3).wrapping_add(((1) as u32)))); uVar3 = __v; __v });
        ({ let __v = (((piVar2).wrapping_add(((0x4) as u32)))); piVar2 = __v; __v });
        if (((((0x20) as u32)) < (uVar3))) {
            return ((1) as u32);
        }
    }
    return ((0) as u32);
}

// // 0x004051f0: ghidra (inventoried as FUN_004051F0)
pub unsafe fn Fn004051F0(mut p0: *mut u8, mut p1: *mut u8, mut p2: f32) {
    let mut p0: usize = p0 as usize;
    let mut p1: usize = p1 as usize;
    let mut p0_: u32 = ((((p0) as usize)) as u32);
    let mut p1_: u32 = ((((p1) as usize)) as u32);
    let mut fVar1: f32 = 0.0;
    let mut fVar2: f32 = 0.0;
    ({ let __v = (((leaf_rd_f32(((((LEAF_GLOB((0x470afcu32) as u32) as usize))) as usize))) / (p2))); p2 = __v; __v });
    ({ let __v = (((((leaf_rd_f32((((((((((p1_).wrapping_add(((0x8) as u32)))) as u32)) as usize))) as usize))) as f64)) as f32)); fVar1 = __v; __v });
    ({ let __v = (((((leaf_rd_f32((((((((((p1_).wrapping_add(((0x4) as u32)))) as u32)) as usize))) as usize))) as f64)) as f32)); fVar2 = __v; __v });
    ({ let __a1 = (((((((p0_) as u32)) as usize))) as usize); let __v = (((((((p2) as f64)) * (((leaf_rd_f32((((((((p1_) as u32)) as usize))) as usize))) as f64)))) as f32)); leaf_wr_f32((__a1), (((((((p2) as f64)) * (((leaf_rd_f32((((((((p1_) as u32)) as usize))) as usize))) as f64)))) as f32)) as f32); __v });
    ({ let __a2 = (((((((((p0_).wrapping_add(((0x4) as u32)))) as u32)) as usize))) as usize); let __v = (((p2) * (fVar2))); leaf_wr_f32((__a2), (((p2) * (fVar2))) as f32); __v });
    ({ let __a3 = (((((((((p0_).wrapping_add(((0x8) as u32)))) as u32)) as usize))) as usize); let __v = (((p2) * (fVar1))); leaf_wr_f32((__a3), (((p2) * (fVar1))) as f32); __v });
    return;
}

// // 0x00408660: ghidra (inventoried as FUN_00408660)
pub unsafe fn Fn00408660(mut p0: f32, mut p1: f32) -> f64 {
    let mut fVar1: f64 = 0.0;
    ({ let __v = (((((p0) as f64)) - (((p1) as f64)))); fVar1 = __v; __v });
    if (((((leaf_rd_f32(((((LEAF_GLOB((0x470b18u32) as u32) as usize))) as usize))) as f64)) < (fVar1))) {
        return ((((((p0) as f64)) - (((((p1) as f64)) + (((leaf_rd_f32(((((LEAF_GLOB((0x470b14u32) as u32) as usize))) as usize))) as f64)))))) as f64);
    }
    if (((((leaf_rd_f32(((((LEAF_GLOB((0x470b18u32) as u32) as usize))) as usize))) as f64)) < (((((p1) as f64)) - (((p0) as f64)))))) {
        ({ let __v = (((((p0) as f64)) - (((((p1) as f64)) - (((leaf_rd_f32(((((LEAF_GLOB((0x470b14u32) as u32) as usize))) as usize))) as f64)))))); fVar1 = __v; __v });
    }
    return ((fVar1) as f64);
}

// // 0x00428ce0: ghidra (inventoried as FUN_00428CE0)
pub unsafe fn Fn00428CE0(mut p0: f32, mut p1: f32) -> f64 {
    let mut fVar1: f64 = 0.0;
    ({ let __v = (((((p0) as f64)) - (((p1) as f64)))); fVar1 = __v; __v });
    if (((((leaf_rd_f32(((((LEAF_GLOB((0x470b18u32) as u32) as usize))) as usize))) as f64)) < (fVar1))) {
        return ((((((p0) as f64)) - (((((p1) as f64)) + (((leaf_rd_f32(((((LEAF_GLOB((0x470b14u32) as u32) as usize))) as usize))) as f64)))))) as f64);
    }
    if (((((leaf_rd_f32(((((LEAF_GLOB((0x470b18u32) as u32) as usize))) as usize))) as f64)) < (((((p1) as f64)) - (((p0) as f64)))))) {
        ({ let __v = (((((p0) as f64)) - (((((p1) as f64)) - (((leaf_rd_f32(((((LEAF_GLOB((0x470b14u32) as u32) as usize))) as usize))) as f64)))))); fVar1 = __v; __v });
    }
    return ((fVar1) as f64);
}

// // 0x0044bb20: ghidra (inventoried as FUN_0044BB20)
pub unsafe fn Fn0044BB20(mut p0: *mut u8) -> f64 {
    let mut p0: usize = p0 as usize;
    let mut p0_: u32 = ((((p0) as usize)) as u32);
    let mut uVar1: u16 = 0;
    let mut uVar2: u16 = 0;
    let mut uVar3: u32 = 0;
    let mut iVar4: i32 = 0;
    let mut fVar5: f64 = 0.0;
    ({ let __v = (((((((((leaf_rd_u16((((((((p0_) as u32)) as usize))) as usize))) as i32)) ^ (0x9630))).wrapping_sub(0x6553))) as u32)); uVar3 = __v; __v });
    ({ let __v = (((((((((uVar3) >> (0xe))) & (((3) as u32)))).wrapping_add(((uVar3).wrapping_mul(((4) as u32)))))) as i32)); iVar4 = __v; __v });
    ({ let __v = (((iVar4) as u16)); uVar1 = __v; __v });
    ({ let __v = (((((((((uVar1) as i32)) ^ (0x9630))).wrapping_add(0x9aad))) as u16)); uVar2 = __v; __v });
    ({ let __a1 = (((((((p0_) as u32)) as usize))) as usize); let __v = (uVar1); leaf_wr_u16((__a1), (uVar1) as u16); __v });
    ({ let __v = (((((((((uVar2) as i32)).wrapping_mul(4))).wrapping_add(((((uVar2) >> (0xe))) as i32)))) as u16)); uVar2 = __v; __v });
    ({ let __a2 = (((((((p0_) as u32)) as usize))) as usize); let __v = (uVar2); leaf_wr_u16((__a2), (uVar2) as u16); __v });
    ({ let __a3 = (((((((((p0_).wrapping_add(((0x4) as u32)))) as u32)) as usize))) as usize); let __v = (((leaf_rd_u32((((((((((p0_).wrapping_add(((0x4) as u32)))) as u32)) as usize))) as usize))).wrapping_add(((2) as u32)))); leaf_wr_u32((__a3), (((leaf_rd_u32((((((((((p0_).wrapping_add(((0x4) as u32)))) as u32)) as usize))) as usize))).wrapping_add(((2) as u32)))) as u32); __v });
    ({ let __v = (((((((iVar4).wrapping_mul(0x10000))) | (((uVar2) as i32)))) as u32)); uVar3 = __v; __v });
    ({ let __v = (((((uVar3) as i32)) as f64)); fVar5 = __v; __v });
    if (((((uVar3) as i32)) < (0))) {
        ({ let __v = (((fVar5) + (((leaf_rd_f32(((((LEAF_GLOB((0x470b98u32) as u32) as usize))) as usize))) as f64)))); fVar5 = __v; __v });
    }
    return ((((fVar5) * (((leaf_rd_f32(((((LEAF_GLOB((0x470bf0u32) as u32) as usize))) as usize))) as f64)))) as f64);
}

// // 0x0044bb90: ghidra (inventoried as FUN_0044BB90)
pub unsafe fn Fn0044BB90(mut p0: *mut u8) -> f64 {
    let mut p0: usize = p0 as usize;
    let mut p0_: u32 = ((((p0) as usize)) as u32);
    let mut uVar1: u16 = 0;
    let mut uVar2: u16 = 0;
    let mut uVar3: u32 = 0;
    let mut iVar4: i32 = 0;
    let mut fVar5: f64 = 0.0;
    ({ let __v = (((((((((leaf_rd_u16((((((((p0_) as u32)) as usize))) as usize))) as i32)) ^ (0x9630))).wrapping_sub(0x6553))) as u32)); uVar3 = __v; __v });
    ({ let __v = (((((((((uVar3) >> (0xe))) & (((3) as u32)))).wrapping_add(((uVar3).wrapping_mul(((4) as u32)))))) as i32)); iVar4 = __v; __v });
    ({ let __v = (((iVar4) as u16)); uVar1 = __v; __v });
    ({ let __v = (((((((((uVar1) as i32)) ^ (0x9630))).wrapping_add(0x9aad))) as u16)); uVar2 = __v; __v });
    ({ let __a1 = (((((((p0_) as u32)) as usize))) as usize); let __v = (uVar1); leaf_wr_u16((__a1), (uVar1) as u16); __v });
    ({ let __v = (((((((((uVar2) as i32)).wrapping_mul(4))).wrapping_add(((((uVar2) >> (0xe))) as i32)))) as u16)); uVar2 = __v; __v });
    ({ let __a2 = (((((((p0_) as u32)) as usize))) as usize); let __v = (uVar2); leaf_wr_u16((__a2), (uVar2) as u16); __v });
    ({ let __a3 = (((((((((p0_).wrapping_add(((0x4) as u32)))) as u32)) as usize))) as usize); let __v = (((leaf_rd_u32((((((((((p0_).wrapping_add(((0x4) as u32)))) as u32)) as usize))) as usize))).wrapping_add(((2) as u32)))); leaf_wr_u32((__a3), (((leaf_rd_u32((((((((((p0_).wrapping_add(((0x4) as u32)))) as u32)) as usize))) as usize))).wrapping_add(((2) as u32)))) as u32); __v });
    ({ let __v = (((((((iVar4).wrapping_mul(0x10000))) | (((uVar2) as i32)))) as u32)); uVar3 = __v; __v });
    ({ let __v = (((((uVar3) as i32)) as f64)); fVar5 = __v; __v });
    if (((((uVar3) as i32)) < (0))) {
        ({ let __v = (((fVar5) + (((leaf_rd_f32(((((LEAF_GLOB((0x470b98u32) as u32) as usize))) as usize))) as f64)))); fVar5 = __v; __v });
    }
    return ((((((fVar5) * (((leaf_rd_f32(((((LEAF_GLOB((0x470becu32) as u32) as usize))) as usize))) as f64)))) - (((leaf_rd_f32(((((LEAF_GLOB((0x470afcu32) as u32) as usize))) as usize))) as f64)))) as f64);
}

// // 0x0040ad20: ghidra (inventoried as FUN_0040AD20)
pub unsafe fn Fn0040AD20(mut p0: u32, mut p1: *mut u8) -> u32 {
    let mut p1: usize = p1 as usize;
    let mut p1_: u32 = ((((p1) as usize)) as u32);
    let mut uVar1: u32 = 0;
    ({ let __v = (leaf_rd_u32((((((((((p1_).wrapping_add(((0x8) as u32)))) as u32)) as usize))) as usize))); uVar1 = __v; __v });
    if (((uVar1) == (((0) as u32)))) {
        ({ let __a1 = (((((((p1_) as u32)) as usize))) as usize); let __v = (((((p0) as i32)) as u32)); leaf_wr_u32((__a1), (((((p0) as i32)) as u32)) as u32); __v });
        return ((((p0) as i32)) as u32);
    }
    if (((((uVar1) as i32)) <= (((p0) as i32)))) {
        ({ let __a2 = (((((((p1_) as u32)) as usize))) as usize); let __v = (((uVar1).wrapping_sub(((1) as u32)))); leaf_wr_u32((__a2), (((uVar1).wrapping_sub(((1) as u32)))) as u32); __v });
        return ((((uVar1).wrapping_sub(((1) as u32)))) as u32);
    }
    ({ let __v = (((((((((((((p0) as i32)) < (0))) as i32)).wrapping_sub(1))) as u32)) & (p0))); p0 = __v; __v });
    ({ let __a3 = (((((((p1_) as u32)) as usize))) as usize); let __v = (((((p0) as i32)) as u32)); leaf_wr_u32((__a3), (((((p0) as i32)) as u32)) as u32); __v });
    return ((((p0) as i32)) as u32);
}

// // 0x004127a0: ghidra (inventoried as FUN_004127A0)
pub unsafe fn Fn004127A0(mut p0: *mut u8) -> u32 {
    let mut p0: usize = p0 as usize;
    let mut p0_: u32 = ((((p0) as usize)) as u32);
    let mut puVar1: u32 = 0;
    let mut iVar2: i32 = 0;
    let mut uVar3: u32 = 0;
    let mut piVar4: u32 = 0;
    let mut iVar5: i32 = 0;
    ({ let __v = (((0) as u32)); uVar3 = __v; __v });
    ({ let __v = (((p0_).wrapping_add(((0x2494) as u32)))); piVar4 = __v; __v });
    loop {
        if ((((-((1) as i32))) < (leaf_rd_i32((((((((piVar4) as u32)) as usize))) as usize))))) {
            ({ let __v = (((((((uVar3).wrapping_mul(((0x10) as u32)))).wrapping_add(p0_))) as i32)); iVar2 = __v; __v });
            ({ let __a1 = (((((((((p0_).wrapping_add(((0x2404) as u32)))) as u32)) as usize))) as usize); let __v = (((leaf_rd_u32((((((((((p0_).wrapping_add(((0x23fc) as u32)))) as u32)) as usize))) as usize))).wrapping_sub(leaf_rd_u32((((((((((((((uVar3).wrapping_mul(((0x10) as u32)))).wrapping_add(((0x2494) as u32)))).wrapping_add(p0_))) as u32)) as usize))) as usize))))); leaf_wr_u32((__a1), (((leaf_rd_u32((((((((((p0_).wrapping_add(((0x23fc) as u32)))) as u32)) as usize))) as usize))).wrapping_sub(leaf_rd_u32((((((((((((((uVar3).wrapping_mul(((0x10) as u32)))).wrapping_add(((0x2494) as u32)))).wrapping_add(p0_))) as u32)) as usize))) as usize))))) as u32); __v });
            if (((leaf_rd_u32((((((((((p0_).wrapping_add(((0x23fc) as u32)))) as u32)) as usize))) as usize))) <= (leaf_rd_u32((((((((((iVar2).wrapping_add(0x2494))) as u32)) as usize))) as usize))))) {
                ({ let __a2 = (((((((((p0_).wrapping_add(((0x23fc) as u32)))) as u32)) as usize))) as usize); let __v = (leaf_rd_u32((((((((((iVar2).wrapping_add(0x2494))) as u32)) as usize))) as usize))); leaf_wr_u32((__a2), (leaf_rd_u32((((((((((iVar2).wrapping_add(0x2494))) as u32)) as usize))) as usize))) as u32); __v });
                ({ let __a3 = (((((((((iVar2).wrapping_add(0x2494))) as u32)) as usize))) as usize); let __v = (0xffffffffu32); leaf_wr_u32((__a3), (0xffffffffu32) as u32); __v });
                if (((((leaf_rd_u32((((((((((p0_).wrapping_add(((0x1168) as u32)))) as u32)) as usize))) as usize))) & (((1) as u32)))) == (((0) as u32)))) {
                    ({ let __a4 = (((((((((p0_).wrapping_add(((0x115c) as u32)))) as u32)) as usize))) as usize); let __v = (((0) as u32)); leaf_wr_u32((__a4), (((0) as u32)) as u32); __v });
                    ({ let __a5 = (((((((((p0_).wrapping_add(((0x1158) as u32)))) as u32)) as usize))) as usize); let __v = (0xfff0bdc1u32); leaf_wr_u32((__a5), (0xfff0bdc1u32) as u32); __v });
                    ({ let __a6 = (((((((((p0_).wrapping_add(((0x1160) as u32)))) as u32)) as usize))) as usize); let __v = (((0) as u32)); leaf_wr_u32((__a6), (((0) as u32)) as u32); __v });
                    ({ let __a7 = (((((((((p0_).wrapping_add(((0x1164) as u32)))) as u32)) as usize))) as usize); let __v = (((0x476f78) as u32)); leaf_wr_u32((__a7), (((0x476f78) as u32)) as u32); __v });
                    ({ let __a8 = (((((((((p0_).wrapping_add(((0x1168) as u32)))) as u32)) as usize))) as usize); let __v = (((leaf_rd_u32((((((((((p0_).wrapping_add(((0x1168) as u32)))) as u32)) as usize))) as usize))) | (((1) as u32)))); leaf_wr_u32((__a8), (((leaf_rd_u32((((((((((p0_).wrapping_add(((0x1168) as u32)))) as u32)) as usize))) as usize))) | (((1) as u32)))) as u32); __v });
                }
                ({ let __a9 = (((((((((p0_).wrapping_add(((0x115c) as u32)))) as u32)) as usize))) as usize); let __v = (((0) as u32)); leaf_wr_u32((__a9), (((0) as u32)) as u32); __v });
                ({ let __a10 = (((((((((p0_).wrapping_add(((0x1160) as u32)))) as u32)) as usize))) as usize); let __v = (((0) as u32)); leaf_wr_u32((__a10), (((0) as u32)) as u32); __v });
                ({ let __a11 = (((((((((p0_).wrapping_add(((0x1158) as u32)))) as u32)) as usize))) as usize); let __v = (0xffffffffu32); leaf_wr_u32((__a11), (0xffffffffu32) as u32); __v });
                ({ let __a12 = (((((((((p0_).wrapping_add(((0x2480) as u32)))) as u32)) as usize))) as usize); let __v = (((leaf_rd_u32((((((((((p0_).wrapping_add(((0x2480) as u32)))) as u32)) as usize))) as usize))) & (0xfffeffffu32))); leaf_wr_u32((__a12), (((leaf_rd_u32((((((((((p0_).wrapping_add(((0x2480) as u32)))) as u32)) as usize))) as usize))) & (0xfffeffffu32))) as u32); __v });
                return ((leaf_rd_u32((((((((((iVar2).wrapping_add(0x249c))) as u32)) as usize))) as usize))) as u32);
            }
            break;
        }
        ({ let __v = (((uVar3).wrapping_add(((1) as u32)))); uVar3 = __v; __v });
        ({ let __v = (((piVar4).wrapping_add(((0x10) as u32)))); piVar4 = __v; __v });
        if !(((uVar3) < (((8) as u32)))) { break; }
    }
    ({ let __v = (((0) as u32)); uVar3 = __v; __v });
    ({ let __v = (((p0_).wrapping_add(((0x2498) as u32)))); piVar4 = __v; __v });
    while (((((leaf_rd_u32((((((((((piVar4).wrapping_add((((-((0x4) as i32))) as u32)))) as u32)) as usize))) as usize))) < (((0) as u32)))) || (((leaf_rd_i32((((((((piVar4) as u32)) as usize))) as usize))) < (1))))) {
        ({ let __v = (((uVar3).wrapping_add(((1) as u32)))); uVar3 = __v; __v });
        ({ let __v = (((piVar4).wrapping_add(((0x10) as u32)))); piVar4 = __v; __v });
        if (((((7) as u32)) < (uVar3))) {
            return ((0) as u32);
        }
    }
    ({ let __v = (((((((uVar3).wrapping_mul(((0x10) as u32)))).wrapping_add(p0_))) as i32)); iVar2 = __v; __v });
    ({ let __v = (((((((((leaf_rd_u32((((((((((((((uVar3).wrapping_mul(((0x10) as u32)))).wrapping_add(((0x2498) as u32)))).wrapping_add(p0_))) as u32)) as usize))) as usize))).wrapping_sub(leaf_rd_u32((((((((((p0_).wrapping_add(((0x115c) as u32)))) as u32)) as usize))) as usize))))).wrapping_add(((0x3b) as u32)))) as i32)) / (0x3c))); iVar5 = __v; __v });
    if (((99) < (iVar5))) {
        ({ let __v = (99); iVar5 = __v; __v });
    }
    ({ let __a13 = (((((((((leaf_rd_u32(((((LEAF_GLOB((0x47770cu32) as u32) as usize))) as usize))).wrapping_add(((0x9ec0) as u32)))) as u32)) as usize))) as usize); let __v = (((iVar5) as u32)); leaf_wr_u32((__a13), (((iVar5) as u32)) as u32); __v });
    if (((leaf_rd_u32((((((((((p0_).wrapping_add(((0x115c) as u32)))) as u32)) as usize))) as usize))) < (leaf_rd_u32((((((((((iVar2).wrapping_add(0x2498))) as u32)) as usize))) as usize))))) {
        return ((0) as u32);
    }
    ({ let __a14 = (((((((((p0_).wrapping_add(((0x23fc) as u32)))) as u32)) as usize))) as usize); let __v = (leaf_rd_u32((((((((((iVar2).wrapping_add(0x2494))) as u32)) as usize))) as usize))); leaf_wr_u32((__a14), (leaf_rd_u32((((((((((iVar2).wrapping_add(0x2494))) as u32)) as usize))) as usize))) as u32); __v });
    ({ let __a15 = (((((((((iVar2).wrapping_add(0x2494))) as u32)) as usize))) as usize); let __v = (0xffffffffu32); leaf_wr_u32((__a15), (0xffffffffu32) as u32); __v });
    if (((((leaf_rd_u32((((((((((p0_).wrapping_add(((0x1168) as u32)))) as u32)) as usize))) as usize))) & (((1) as u32)))) == (((0) as u32)))) {
        ({ let __a16 = (((((((((p0_).wrapping_add(((0x115c) as u32)))) as u32)) as usize))) as usize); let __v = (((0) as u32)); leaf_wr_u32((__a16), (((0) as u32)) as u32); __v });
        ({ let __a17 = (((((((((p0_).wrapping_add(((0x1158) as u32)))) as u32)) as usize))) as usize); let __v = (0xfff0bdc1u32); leaf_wr_u32((__a17), (0xfff0bdc1u32) as u32); __v });
        ({ let __a18 = (((((((((p0_).wrapping_add(((0x1160) as u32)))) as u32)) as usize))) as usize); let __v = (((0) as u32)); leaf_wr_u32((__a18), (((0) as u32)) as u32); __v });
        ({ let __a19 = (((((((((p0_).wrapping_add(((0x1164) as u32)))) as u32)) as usize))) as usize); let __v = (((0x476f78) as u32)); leaf_wr_u32((__a19), (((0x476f78) as u32)) as u32); __v });
        ({ let __a20 = (((((((((p0_).wrapping_add(((0x1168) as u32)))) as u32)) as usize))) as usize); let __v = (((leaf_rd_u32((((((((((p0_).wrapping_add(((0x1168) as u32)))) as u32)) as usize))) as usize))) | (((1) as u32)))); leaf_wr_u32((__a20), (((leaf_rd_u32((((((((((p0_).wrapping_add(((0x1168) as u32)))) as u32)) as usize))) as usize))) | (((1) as u32)))) as u32); __v });
    }
    ({ let __a21 = (((((((((p0_).wrapping_add(((0x115c) as u32)))) as u32)) as usize))) as usize); let __v = (((0) as u32)); leaf_wr_u32((__a21), (((0) as u32)) as u32); __v });
    ({ let __a22 = (((((((((p0_).wrapping_add(((0x1160) as u32)))) as u32)) as usize))) as usize); let __v = (((0) as u32)); leaf_wr_u32((__a22), (((0) as u32)) as u32); __v });
    ({ let __a23 = (((((((((p0_).wrapping_add(((0x1158) as u32)))) as u32)) as usize))) as usize); let __v = (0xffffffffu32); leaf_wr_u32((__a23), (0xffffffffu32) as u32); __v });
    ({ let __a24 = (((((((((p0_).wrapping_add(((0x2480) as u32)))) as u32)) as usize))) as usize); let __v = (((leaf_rd_u32((((((((((p0_).wrapping_add(((0x2480) as u32)))) as u32)) as usize))) as usize))) | (((0x10000) as u32)))); leaf_wr_u32((__a24), (((leaf_rd_u32((((((((((p0_).wrapping_add(((0x2480) as u32)))) as u32)) as usize))) as usize))) | (((0x10000) as u32)))) as u32); __v });
    ({ let __v = (((leaf_rd_u32(((((LEAF_GLOB((0x4776f4u32) as u32) as usize))) as usize))) as i32)); iVar2 = __v; __v });
    ({ let __a25 = ((((LEAF_GLOB((0x474c4cu32) as u32) as usize))) as usize); let __v = (((leaf_rd_u32(((((LEAF_GLOB((0x474c4cu32) as u32) as usize))) as usize))).wrapping_add((((-((3000) as i32))) as u32)))); leaf_wr_u32((__a25), (((leaf_rd_u32(((((LEAF_GLOB((0x474c4cu32) as u32) as usize))) as usize))).wrapping_add((((-((3000) as i32))) as u32)))) as u32); __v });
    if (((leaf_rd_u32(((((LEAF_GLOB((0x474c4cu32) as u32) as usize))) as usize))) < (((5000) as u32)))) {
        ({ let __a26 = ((((LEAF_GLOB((0x474c4cu32) as u32) as usize))) as usize); let __v = (((5000) as u32)); leaf_wr_u32((__a26), (((5000) as u32)) as u32); __v });
    }
    ({ let __v = (((leaf_rd_u32(((((LEAF_GLOB((0x4776f4u32) as u32) as usize))) as usize))).wrapping_add(((0x378c) as u32)))); puVar1 = __v; __v });
    if (((((((leaf_rd_u32((((((((puVar1) as u32)) as usize))) as usize))) & (((8) as u32)))) == (((0) as u32)))) && (((((0x3b) as u32)) < (leaf_rd_u32((((((((((leaf_rd_u32(((((LEAF_GLOB((0x4776f4u32) as u32) as usize))) as usize))).wrapping_add(((0x3738) as u32)))) as u32)) as usize))) as usize))))))) {
        ({ let __a27 = (((((((((leaf_rd_u32(((((LEAF_GLOB((0x4776f4u32) as u32) as usize))) as usize))).wrapping_add(((0x3790) as u32)))) as u32)) as usize))) as usize); let __v = (((0) as u32)); leaf_wr_u32((__a27), (((0) as u32)) as u32); __v });
        ({ let __a28 = (((((((((iVar2).wrapping_add(0x378c))) as u32)) as usize))) as usize); let __v = (((leaf_rd_u32((((((((puVar1) as u32)) as usize))) as usize))) & (0xfffffffdu32))); leaf_wr_u32((__a28), (((leaf_rd_u32((((((((puVar1) as u32)) as usize))) as usize))) & (0xfffffffdu32))) as u32); __v });
        ({ let __a29 = (((((((((iVar2).wrapping_add(0xad4))) as u32)) as usize))) as usize); let __v = (((leaf_rd_u32((((((((((iVar2).wrapping_add(0xad4))) as u32)) as usize))) as usize))) & (0xfffffffdu32))); leaf_wr_u32((__a29), (((leaf_rd_u32((((((((((iVar2).wrapping_add(0xad4))) as u32)) as usize))) as usize))) & (0xfffffffdu32))) as u32); __v });
        ({ let __a30 = (((((((((iVar2).wrapping_add(0xe80))) as u32)) as usize))) as usize); let __v = (((leaf_rd_u32((((((((((iVar2).wrapping_add(0xe80))) as u32)) as usize))) as usize))) & (0xfffffffdu32))); leaf_wr_u32((__a30), (((leaf_rd_u32((((((((((iVar2).wrapping_add(0xe80))) as u32)) as usize))) as usize))) & (0xfffffffdu32))) as u32); __v });
        ({ let __a31 = (((((((((iVar2).wrapping_add(0x15d8))) as u32)) as usize))) as usize); let __v = (((leaf_rd_u32((((((((((iVar2).wrapping_add(0x15d8))) as u32)) as usize))) as usize))) & (0xfffffffdu32))); leaf_wr_u32((__a31), (((leaf_rd_u32((((((((((iVar2).wrapping_add(0x15d8))) as u32)) as usize))) as usize))) & (0xfffffffdu32))) as u32); __v });
        ({ let __a32 = (((((((((iVar2).wrapping_add(0x1984))) as u32)) as usize))) as usize); let __v = (((leaf_rd_u32((((((((((iVar2).wrapping_add(0x1984))) as u32)) as usize))) as usize))) & (0xfffffffdu32))); leaf_wr_u32((__a32), (((leaf_rd_u32((((((((((iVar2).wrapping_add(0x1984))) as u32)) as usize))) as usize))) & (0xfffffffdu32))) as u32); __v });
        ({ let __a33 = (((((((((iVar2).wrapping_add(0x1d30))) as u32)) as usize))) as usize); let __v = (((leaf_rd_u32((((((((((iVar2).wrapping_add(0x1d30))) as u32)) as usize))) as usize))) & (0xfffffffdu32))); leaf_wr_u32((__a33), (((leaf_rd_u32((((((((((iVar2).wrapping_add(0x1d30))) as u32)) as usize))) as usize))) & (0xfffffffdu32))) as u32); __v });
        ({ let __a34 = (((((((((iVar2).wrapping_add(0x20dc))) as u32)) as usize))) as usize); let __v = (((leaf_rd_u32((((((((((iVar2).wrapping_add(0x20dc))) as u32)) as usize))) as usize))) & (0xfffffffdu32))); leaf_wr_u32((__a34), (((leaf_rd_u32((((((((((iVar2).wrapping_add(0x20dc))) as u32)) as usize))) as usize))) & (0xfffffffdu32))) as u32); __v });
        ({ let __a35 = (((((((((iVar2).wrapping_add(0x2488))) as u32)) as usize))) as usize); let __v = (((leaf_rd_u32((((((((((iVar2).wrapping_add(0x2488))) as u32)) as usize))) as usize))) & (0xfffffffdu32))); leaf_wr_u32((__a35), (((leaf_rd_u32((((((((((iVar2).wrapping_add(0x2488))) as u32)) as usize))) as usize))) & (0xfffffffdu32))) as u32); __v });
    }
    return ((leaf_rd_u32((((((((((((((uVar3).wrapping_add(((0x24a) as u32)))).wrapping_mul(((0x10) as u32)))).wrapping_add(p0_))) as u32)) as usize))) as usize))) as u32);
}

// // 0x0041fd90: ghidra (inventoried as FUN_0041FD90)
pub unsafe fn Fn0041FD90(mut p0: *mut u8) -> u32 {
    let mut p0: usize = p0 as usize;
    let mut p0_: u32 = ((((p0) as usize)) as u32);
    let mut puVar1: u32 = 0;
    let mut iVar2: i32 = 0;
    ({ let __v = (((leaf_rd_u32(((((LEAF_GLOB((0x4776e0u32) as u32) as usize))) as usize))) as i32)); iVar2 = __v; __v });
    if (((((leaf_rd_u32((((((((p0_) as u32)) as usize))) as usize))) & (((2) as u32)))) != (((0) as u32)))) {
        ({ let __v = (((leaf_rd_u32((((((((((leaf_rd_u32(((((LEAF_GLOB((0x4776e0u32) as u32) as usize))) as usize))).wrapping_add(((0xc) as u32)))) as u32)) as usize))) as usize))).wrapping_add(((4) as u32)))); puVar1 = __v; __v });
        ({ let __a1 = (((((((puVar1) as u32)) as usize))) as usize); let __v = (((leaf_rd_u32((((((((puVar1) as u32)) as usize))) as usize))) | (((2) as u32)))); leaf_wr_u32((__a1), (((leaf_rd_u32((((((((puVar1) as u32)) as usize))) as usize))) | (((2) as u32)))) as u32); __v });
        ({ let __v = (((leaf_rd_u32((((((((((iVar2).wrapping_add(0x10))) as u32)) as usize))) as usize))).wrapping_add(((4) as u32)))); puVar1 = __v; __v });
        ({ let __a2 = (((((((puVar1) as u32)) as usize))) as usize); let __v = (((leaf_rd_u32((((((((puVar1) as u32)) as usize))) as usize))) | (((2) as u32)))); leaf_wr_u32((__a2), (((leaf_rd_u32((((((((puVar1) as u32)) as usize))) as usize))) | (((2) as u32)))) as u32); __v });
        ({ let __v = (((leaf_rd_u32((((((((((iVar2).wrapping_add(0x89a8))) as u32)) as usize))) as usize))).wrapping_add(((4) as u32)))); puVar1 = __v; __v });
        ({ let __a3 = (((((((puVar1) as u32)) as usize))) as usize); let __v = (((leaf_rd_u32((((((((puVar1) as u32)) as usize))) as usize))) | (((2) as u32)))); leaf_wr_u32((__a3), (((leaf_rd_u32((((((((puVar1) as u32)) as usize))) as usize))) | (((2) as u32)))) as u32); __v });
        ({ let __a4 = ((((LEAF_GLOB((0x491ff4u32) as u32) as usize))) as usize); let __v = (((leaf_rd_u32(((((LEAF_GLOB((0x491ff4u32) as u32) as usize))) as usize))) & (0xffffefffu32))); leaf_wr_u32((__a4), (((leaf_rd_u32(((((LEAF_GLOB((0x491ff4u32) as u32) as usize))) as usize))) & (0xffffefffu32))) as u32); __v });
        ({ let __a5 = ((((LEAF_GLOB((0x491fb8u32) as u32) as usize))) as usize); let __v = (((4) as u32)); leaf_wr_u32((__a5), (((4) as u32)) as u32); __v });
        ({ let __a6 = (((((((p0_) as u32)) as usize))) as usize); let __v = (((leaf_rd_u32((((((((p0_) as u32)) as usize))) as usize))) & (0xfffffffdu32))); leaf_wr_u32((__a6), (((leaf_rd_u32((((((((p0_) as u32)) as usize))) as usize))) & (0xfffffffdu32))) as u32); __v });
    }
    return ((1) as u32);
}

// // 0x00424530: ghidra (inventoried as FUN_00424530)
pub unsafe fn Fn00424530(mut p0: *mut u8, mut p1: u32, mut p2: u32, mut p3: u32, mut p4: u32, mut p5: u32, mut p6: u32, mut p7: u32, mut p8: u32, mut p9: u32, mut p10: u32) -> u32 {
    let mut p0: usize = p0 as usize;
    let mut p0_: u32 = ((((p0) as usize)) as u32);
    if ((((-((1) as i32))) < (leaf_rd_i32((((((((((p0_).wrapping_add(((4) as u32)))) as u32)) as usize))) as usize))))) {
        return ((0xffffffffu32) as u32);
    }
    ({ let __a1 = (((((((((p0_).wrapping_add(((4) as u32)))) as u32)) as usize))) as usize); let __v = (((((p2) as i32)) as u32)); leaf_wr_u32((__a1), (((((p2) as i32)) as u32)) as u32); __v });
    ({ let __a2 = (((((((((p0_).wrapping_add(((8) as u32)))) as u32)) as usize))) as usize); let __v = (((((p1) as i32)) as u32)); leaf_wr_u32((__a2), (((((p1) as i32)) as u32)) as u32); __v });
    ({ let __a3 = (((((((((p0_).wrapping_add(((0xc) as u32)))) as u32)) as usize))) as usize); let __v = (((((p4) as i32)) as u32)); leaf_wr_u32((__a3), (((((p4) as i32)) as u32)) as u32); __v });
    ({ let __a4 = (((((((((p0_).wrapping_add(((0x10) as u32)))) as u32)) as usize))) as usize); let __v = (((((p5) as i32)) as u32)); leaf_wr_u32((__a4), (((((p5) as i32)) as u32)) as u32); __v });
    ({ let __a5 = (((((((((p0_).wrapping_add(((0x14) as u32)))) as u32)) as usize))) as usize); let __v = (((((p6) as i32)) as u32)); leaf_wr_u32((__a5), (((((p6) as i32)) as u32)) as u32); __v });
    ({ let __a6 = (((((((((p0_).wrapping_add(((0x18) as u32)))) as u32)) as usize))) as usize); let __v = (((((p7) as i32)) as u32)); leaf_wr_u32((__a6), (((((p7) as i32)) as u32)) as u32); __v });
    ({ let __a7 = (((((((((p0_).wrapping_add(((0x1c) as u32)))) as u32)) as usize))) as usize); let __v = (((((p8) as i32)) as u32)); leaf_wr_u32((__a7), (((((p8) as i32)) as u32)) as u32); __v });
    ({ let __a8 = (((((((((p0_).wrapping_add(((0x20) as u32)))) as u32)) as usize))) as usize); let __v = (((((p9) as i32)) as u32)); leaf_wr_u32((__a8), (((((p9) as i32)) as u32)) as u32); __v });
    ({ let __a9 = (((((((((p0_).wrapping_add(((0x24) as u32)))) as u32)) as usize))) as usize); let __v = (((((p10) as i32)) as u32)); leaf_wr_u32((__a9), (((((p10) as i32)) as u32)) as u32); __v });
    ({ let __a10 = (((((((((p0_).wrapping_add(((0x28) as u32)))) as u32)) as usize))) as usize); let __v = (((((p3) as i32)) as u32)); leaf_wr_u32((__a10), (((((p3) as i32)) as u32)) as u32); __v });
    return ((0) as u32);
}

// // 0x00427ce0: ghidra (inventoried as FUN_00427CE0)
pub unsafe fn Fn00427CE0(mut p0: *mut u8, mut p1: *mut u8) {
    let mut p0: usize = p0 as usize;
    let mut p1: usize = p1 as usize;
    let mut p0_: u32 = ((((p0) as usize)) as u32);
    let mut p1_: u32 = ((((p1) as usize)) as u32);
    let mut iVar1: i32 = 0;
    ({ let __a1 = (((((((p0_) as u32)) as usize))) as usize); let __v = (((((((leaf_rd_i32((((((((p1_) as u32)) as usize))) as usize))) as f64)) * (((leaf_rd_f32(((((LEAF_GLOB((0x470b00u32) as u32) as usize))) as usize))) as f64)))) as f32)); leaf_wr_f32((__a1), (((((((leaf_rd_i32((((((((p1_) as u32)) as usize))) as usize))) as f64)) * (((leaf_rd_f32(((((LEAF_GLOB((0x470b00u32) as u32) as usize))) as usize))) as f64)))) as f32)) as f32); __v });
    ({ let __v = (leaf_rd_i32((((((((((p1_).wrapping_add(((0x4) as u32)))) as u32)) as usize))) as usize))); iVar1 = __v; __v });
    ({ let __a2 = (((((((((p0_).wrapping_add(((0x8) as u32)))) as u32)) as usize))) as usize); let __v = (((0.0) as u32)); leaf_wr_u32((__a2), (((0.0) as u32)) as u32); __v });
    ({ let __a3 = (((((((((p0_).wrapping_add(((0x4) as u32)))) as u32)) as usize))) as usize); let __v = (((((((iVar1) as f64)) * (((leaf_rd_f32(((((LEAF_GLOB((0x470b00u32) as u32) as usize))) as usize))) as f64)))) as f32)); leaf_wr_f32((__a3), (((((((iVar1) as f64)) * (((leaf_rd_f32(((((LEAF_GLOB((0x470b00u32) as u32) as usize))) as usize))) as f64)))) as f32)) as f32); __v });
    return;
}

// // 0x00428e10: ghidra (inventoried as FUN_00428E10)
pub unsafe fn Fn00428E10(mut p0: *mut u8, mut p1: *mut u8) {
    let mut p0: usize = p0 as usize;
    let mut p1: usize = p1 as usize;
    let mut p0_: u32 = ((((p0) as usize)) as u32);
    let mut p1_: u32 = ((((p1) as usize)) as u32);
    ({ let __a1 = (((((((((p0_).wrapping_add(((0x3cc) as u32)))) as u32)) as usize))) as usize); let __v = (leaf_rd_u32((((((((p1_) as u32)) as usize))) as usize))); leaf_wr_u32((__a1), (leaf_rd_u32((((((((p1_) as u32)) as usize))) as usize))) as u32); __v });
    ({ let __a2 = (((((((((p0_).wrapping_add(((0x3d0) as u32)))) as u32)) as usize))) as usize); let __v = (leaf_rd_u32((((((((((p1_).wrapping_add(((0x4) as u32)))) as u32)) as usize))) as usize))); leaf_wr_u32((__a2), (leaf_rd_u32((((((((((p1_).wrapping_add(((0x4) as u32)))) as u32)) as usize))) as usize))) as u32); __v });
    ({ let __a3 = (((((((((p0_).wrapping_add(((0x3c0) as u32)))) as u32)) as usize))) as usize); let __v = (((((((leaf_rd_u32((((((((((p0_).wrapping_add(((0x3cc) as u32)))) as u32)) as usize))) as usize))) as f64)) * (((leaf_rd_f32(((((LEAF_GLOB((0x470b00u32) as u32) as usize))) as usize))) as f64)))) as f32)); leaf_wr_f32((__a3), (((((((leaf_rd_u32((((((((((p0_).wrapping_add(((0x3cc) as u32)))) as u32)) as usize))) as usize))) as f64)) * (((leaf_rd_f32(((((LEAF_GLOB((0x470b00u32) as u32) as usize))) as usize))) as f64)))) as f32)) as f32); __v });
    ({ let __a4 = (((((((((p0_).wrapping_add(((0x3c4) as u32)))) as u32)) as usize))) as usize); let __v = (((((((leaf_rd_u32((((((((((p0_).wrapping_add(((0x3d0) as u32)))) as u32)) as usize))) as usize))) as f64)) * (((leaf_rd_f32(((((LEAF_GLOB((0x470b00u32) as u32) as usize))) as usize))) as f64)))) as f32)); leaf_wr_f32((__a4), (((((((leaf_rd_u32((((((((((p0_).wrapping_add(((0x3d0) as u32)))) as u32)) as usize))) as usize))) as f64)) * (((leaf_rd_f32(((((LEAF_GLOB((0x470b00u32) as u32) as usize))) as usize))) as f64)))) as f32)) as f32); __v });
    ({ let __a5 = (((((((((p0_).wrapping_add(((0x332c) as u32)))) as u32)) as usize))) as usize); let __v = (((1) as u32)); leaf_wr_u32((__a5), (((1) as u32)) as u32); __v });
    ({ let __a6 = (((((((((p0_).wrapping_add(((0x33c4) as u32)))) as u32)) as usize))) as usize); let __v = (((1) as u32)); leaf_wr_u32((__a6), (((1) as u32)) as u32); __v });
    ({ let __a7 = (((((((((p0_).wrapping_add(((0x345c) as u32)))) as u32)) as usize))) as usize); let __v = (((1) as u32)); leaf_wr_u32((__a7), (((1) as u32)) as u32); __v });
    ({ let __a8 = (((((((((p0_).wrapping_add(((0x34f4) as u32)))) as u32)) as usize))) as usize); let __v = (((1) as u32)); leaf_wr_u32((__a8), (((1) as u32)) as u32); __v });
    return;
}

// // 0x00436260: ghidra (inventoried as FUN_00436260)
pub unsafe fn Fn00436260(mut p0: i32, mut p1: i32) {
    let mut iVar1: i32 = 0;
    ({ let __a1 = (((((((((((((p0).wrapping_mul(0xc))) as u32)).wrapping_add((((((LEAF_GLOB((0x477858u32) as u32) as usize)) as usize)) as u32)))) as u32)) as usize))) as usize); let __v = (leaf_rd_u32((((((((((((((p1).wrapping_mul(0xc))) as u32)).wrapping_add((((((LEAF_GLOB((0x477858u32) as u32) as usize)) as usize)) as u32)))) as u32)) as usize))) as usize))); leaf_wr_u32((__a1), (leaf_rd_u32((((((((((((((p1).wrapping_mul(0xc))) as u32)).wrapping_add((((((LEAF_GLOB((0x477858u32) as u32) as usize)) as usize)) as u32)))) as u32)) as usize))) as usize))) as u32); __v });
    ({ let __v = (((((leaf_rd_u32((((((((((((((p1).wrapping_mul(0xc))) as u32)).wrapping_add((((((LEAF_GLOB((0x477858u32) as u32) as usize)) as usize)) as u32)))) as u32)) as usize))) as usize))).wrapping_mul(((0xc) as u32)))) as i32)); iVar1 = __v; __v });
    if (((leaf_rd_u32((((((((((((iVar1) as u32)).wrapping_add((((((LEAF_GLOB((0x477860u32) as u32) as usize)) as usize)) as u32)))) as u32)) as usize))) as usize))) == (((p1) as u32)))) {
        ({ let __a2 = (((((((((((iVar1) as u32)).wrapping_add((((((LEAF_GLOB((0x477860u32) as u32) as usize)) as usize)) as u32)))) as u32)) as usize))) as usize); let __v = (((p0) as u32)); leaf_wr_u32((__a2), (((p0) as u32)) as u32); __v });
        ({ let __a3 = (((((((((((((p1).wrapping_mul(0xc))) as u32)).wrapping_add((((((LEAF_GLOB((0x477858u32) as u32) as usize)) as usize)) as u32)))) as u32)) as usize))) as usize); let __v = (((0) as u32)); leaf_wr_u32((__a3), (((0) as u32)) as u32); __v });
        return;
    }
    ({ let __a4 = (((((((((((iVar1) as u32)).wrapping_add((((((LEAF_GLOB((0x47785cu32) as u32) as usize)) as usize)) as u32)))) as u32)) as usize))) as usize); let __v = (((p0) as u32)); leaf_wr_u32((__a4), (((p0) as u32)) as u32); __v });
    ({ let __a5 = (((((((((((((p1).wrapping_mul(0xc))) as u32)).wrapping_add((((((LEAF_GLOB((0x477858u32) as u32) as usize)) as usize)) as u32)))) as u32)) as usize))) as usize); let __v = (((0) as u32)); leaf_wr_u32((__a5), (((0) as u32)) as u32); __v });
    return;
}

// // 0x00436460: ghidra (inventoried as FUN_00436460)
pub unsafe fn Fn00436460(mut p0: *mut u8, mut p1: *mut u8, mut p2: u32) -> u32 {
    let mut p0: usize = p0 as usize;
    let mut p1: usize = p1 as usize;
    let mut p0_: u32 = ((((p0) as usize)) as u32);
    let mut p1_: u32 = ((((p1) as usize)) as u32);
    let mut uVar1: u32 = 0;
    let mut uVar2: u32 = 0;
    let mut puVar3: u32 = 0;
    ({ let __v = (leaf_rd_u32((((((((((p0_).wrapping_add(((8) as u32)))) as u32)) as usize))) as usize))); puVar3 = __v; __v });
    ({ let __v = (((((leaf_rd_u32((((((((((p0_).wrapping_add(((0xc) as u32)))) as u32)) as usize))) as usize))).wrapping_add(leaf_rd_u32((((((((((p0_).wrapping_add(((4) as u32)))) as u32)) as usize))) as usize))))).wrapping_sub(puVar3))); uVar1 = __v; __v });
    if (((p2) <= (uVar1))) {
        {
            ({ let __v = (((p2) >> (2))); uVar1 = __v; __v });
            while (((uVar1) != (((0) as u32)))) {
                ({ let __a1 = (((((((p1_) as u32)) as usize))) as usize); let __v = (leaf_rd_u32((((((((puVar3) as u32)) as usize))) as usize))); leaf_wr_u32((__a1), (leaf_rd_u32((((((((puVar3) as u32)) as usize))) as usize))) as u32); __v });
                ({ let __v = (((puVar3).wrapping_add(((0x4) as u32)))); puVar3 = __v; __v });
                ({ let __v = (((p1_).wrapping_add(((0x4) as u32)))); p1_ = __v; __v });
                ({ let __v = (((uVar1).wrapping_sub(((1) as u32)))); uVar1 = __v; __v });
            }
        }
        {
            ({ let __v = (((p2) & (((3) as u32)))); uVar1 = __v; __v });
            while (((uVar1) != (((0) as u32)))) {
                ({ let __a2 = (((((((p1_) as u32)) as usize))) as usize); let __v = (leaf_rd_u8((((((((puVar3) as u32)) as usize))) as usize))); leaf_wr_u8((__a2), (leaf_rd_u8((((((((puVar3) as u32)) as usize))) as usize))) as u8); __v });
                ({ let __v = (((puVar3).wrapping_add(((0x1) as u32)))); puVar3 = __v; __v });
                ({ let __v = (((p1_).wrapping_add(((0x1) as u32)))); p1_ = __v; __v });
                ({ let __v = (((uVar1).wrapping_sub(((1) as u32)))); uVar1 = __v; __v });
            }
        }
        ({ let __a3 = (((((((((p0_).wrapping_add(((8) as u32)))) as u32)) as usize))) as usize); let __v = (((leaf_rd_u32((((((((((p0_).wrapping_add(((8) as u32)))) as u32)) as usize))) as usize))).wrapping_add(p2))); leaf_wr_u32((__a3), (((leaf_rd_u32((((((((((p0_).wrapping_add(((8) as u32)))) as u32)) as usize))) as usize))).wrapping_add(p2))) as u32); __v });
        return ((((p2) as i32)) as u32);
    }
    if (((uVar1) != (((0) as u32)))) {
        {
            ({ let __v = (((uVar1) >> (2))); uVar2 = __v; __v });
            while (((uVar2) != (((0) as u32)))) {
                ({ let __a4 = (((((((p1_) as u32)) as usize))) as usize); let __v = (leaf_rd_u32((((((((puVar3) as u32)) as usize))) as usize))); leaf_wr_u32((__a4), (leaf_rd_u32((((((((puVar3) as u32)) as usize))) as usize))) as u32); __v });
                ({ let __v = (((puVar3).wrapping_add(((0x4) as u32)))); puVar3 = __v; __v });
                ({ let __v = (((p1_).wrapping_add(((0x4) as u32)))); p1_ = __v; __v });
                ({ let __v = (((uVar2).wrapping_sub(((1) as u32)))); uVar2 = __v; __v });
            }
        }
        {
            ({ let __v = (((uVar1) & (((3) as u32)))); uVar2 = __v; __v });
            while (((uVar2) != (((0) as u32)))) {
                ({ let __a5 = (((((((p1_) as u32)) as usize))) as usize); let __v = (leaf_rd_u8((((((((puVar3) as u32)) as usize))) as usize))); leaf_wr_u8((__a5), (leaf_rd_u8((((((((puVar3) as u32)) as usize))) as usize))) as u8); __v });
                ({ let __v = (((puVar3).wrapping_add(((0x1) as u32)))); puVar3 = __v; __v });
                ({ let __v = (((p1_).wrapping_add(((0x1) as u32)))); p1_ = __v; __v });
                ({ let __v = (((uVar2).wrapping_sub(((1) as u32)))); uVar2 = __v; __v });
            }
        }
        ({ let __a6 = (((((((((p0_).wrapping_add(((8) as u32)))) as u32)) as usize))) as usize); let __v = (((leaf_rd_u32((((((((((p0_).wrapping_add(((8) as u32)))) as u32)) as usize))) as usize))).wrapping_add(uVar1))); leaf_wr_u32((__a6), (((leaf_rd_u32((((((((((p0_).wrapping_add(((8) as u32)))) as u32)) as usize))) as usize))).wrapping_add(uVar1))) as u32); __v });
        return ((((uVar1) as i32)) as u32);
    }
    return ((0) as u32);
}

// // 0x00449770: ghidra (inventoried as FUN_00449770)
pub unsafe fn Fn00449770(mut p0: *mut u8, mut p1: *mut u8, mut p2: i32) {
    let mut p0: usize = p0 as usize;
    let mut p1: usize = p1 as usize;
    let mut p0_: u32 = ((((p0) as usize)) as u32);
    let mut p1_: u32 = ((((p1) as usize)) as u32);
    let mut piVar1: u32 = 0;
    ({ let __v = (((p1_).wrapping_add(((0x10) as u32)))); piVar1 = __v; __v });
    while (true) {
        if (((((piVar1) as usize)) == (0usize))) {
            ({ let __a1 = (((((((p0_) as u32)) as usize))) as usize); let __v = (((0) as u32)); leaf_wr_u32((__a1), (((0) as u32)) as u32); __v });
            return;
        }
        if (((((leaf_rd_i16((((((((((leaf_rd_i32((((((((piVar1) as u32)) as usize))) as usize))).wrapping_add(0x38a))) as u32)) as usize))) as usize))) as i32)) == (p2))) {
            break;
        }
        ({ let __v = (leaf_rd_u32((((((((((piVar1).wrapping_add(((0x4) as u32)))) as u32)) as usize))) as usize))); piVar1 = __v; __v });
    }
    ({ let __a2 = (((((((p0_) as u32)) as usize))) as usize); let __v = (leaf_rd_u32((((((((leaf_rd_u32((((((((piVar1) as u32)) as usize))) as usize))) as u32)) as usize))) as usize))); leaf_wr_u32((__a2), (leaf_rd_u32((((((((leaf_rd_u32((((((((piVar1) as u32)) as usize))) as usize))) as u32)) as usize))) as usize))) as u32); __v });
    return;
}

// // 0x00441ec0: ghidra (inventoried as FUN_00441EC0)
pub unsafe fn Fn00441EC0(mut p0: *mut u8, mut p1: *mut u8) -> u8 {
    let mut p0: usize = p0 as usize;
    let mut p1: usize = p1 as usize;
    let mut p0_: u32 = ((((p0) as usize)) as u32);
    let mut p1_: u32 = ((((p1) as usize)) as u32);
    let mut iVar1: i32 = 0;
    if (((((((((leaf_rd_i32((((((((((p0_).wrapping_add(((0x394) as u32)))) as u32)) as usize))) as usize))) as usize)) != (0usize))) && (({ ({ let __v = (leaf_rd_i32((((((((leaf_rd_u32((((((((((p0_).wrapping_add(((0x394) as u32)))) as u32)) as usize))) as usize))) as u32)) as usize))) as usize))); iVar1 = __v; __v }); ((((-((1) as i32))) < (iVar1))) })))) && (({ ({ let __v = (((leaf_rd_u32((((((((((((p1_).wrapping_add(((0x3ad06c) as u32)))).wrapping_add(((((iVar1).wrapping_mul(4))) as u32)))) as u32)) as usize))) as usize))) as i32)); iVar1 = __v; __v }); (((iVar1) != (0))) })))) {
        return ((((leaf_rd_u32((((((((((iVar1).wrapping_add(0x120))) as u32)) as usize))) as usize))) != (((0) as u32)))) as u8);
    }
    return ((false) as u8);
}

// // 0x00427b50: ghidra (inventoried as FUN_00427B50)
pub unsafe fn Fn00427B50(mut p0: *mut u8, mut p1: *mut u8, mut p2: u32, mut p3: u32, mut p4: i32, mut p5: u32) -> u32 {
    let mut p0: usize = p0 as usize;
    let mut p1: usize = p1 as usize;
    let mut p0_: u32 = ((((p0) as usize)) as u32);
    let mut p1_: u32 = ((((p1) as usize)) as u32);
    let mut iVar1: i32 = 0;
    let mut puVar2: u32 = 0;
    let mut puVar3: u32 = 0;
    ({ let __v = (((p0_).wrapping_add(((0x350c) as u32)))); puVar2 = __v; __v });
    ({ let __v = (0); iVar1 = __v; __v });
    loop {
        if (((((((leaf_rd_u8((((((((((puVar2).wrapping_add(((0x68) as u32)))) as u32)) as usize))) as usize))) as i32)) & (1))) == (0))) {
            ({ let __v = (puVar2); puVar3 = __v; __v });
            {
                ({ let __v = (0x1b); iVar1 = __v; __v });
                while (((iVar1) != (0))) {
                    ({ let __a1 = (((((((puVar3) as u32)) as usize))) as usize); let __v = (((0) as u32)); leaf_wr_u32((__a1), (((0) as u32)) as u32); __v });
                    ({ let __v = (((puVar3).wrapping_add(((0x4) as u32)))); puVar3 = __v; __v });
                    ({ let __v = (((iVar1).wrapping_add((-((1) as i32))))); iVar1 = __v; __v });
                }
            }
            ({ let __a2 = (((((((((puVar2).wrapping_add(((0x68) as u32)))) as u32)) as usize))) as usize); let __v = (((((((leaf_rd_u8((((((((((puVar2).wrapping_add(((0x68) as u32)))) as u32)) as usize))) as usize))) as i32)) | (3))) as u8)); leaf_wr_u8((__a2), (((((((leaf_rd_u8((((((((((puVar2).wrapping_add(((0x68) as u32)))) as u32)) as usize))) as usize))) as i32)) | (3))) as u8)) as u8); __v });
            ({ let __v = (((puVar2).wrapping_add(((0x18) as u32)))); puVar3 = __v; __v });
            {
                ({ let __v = (0xb); iVar1 = __v; __v });
                while (((iVar1) != (0))) {
                    ({ let __a3 = (((((((puVar3) as u32)) as usize))) as usize); let __v = (((0) as u32)); leaf_wr_u32((__a3), (((0) as u32)) as u32); __v });
                    ({ let __v = (((puVar3).wrapping_add(((0x4) as u32)))); puVar3 = __v; __v });
                    ({ let __v = (((iVar1).wrapping_add((-((1) as i32))))); iVar1 = __v; __v });
                }
            }
            ({ let __a4 = (((((((((puVar2).wrapping_add(((0x18) as u32)))) as u32)) as usize))) as usize); let __v = (leaf_rd_u32((((((((p1_) as u32)) as usize))) as usize))); leaf_wr_u32((__a4), (leaf_rd_u32((((((((p1_) as u32)) as usize))) as usize))) as u32); __v });
            ({ let __a5 = (((((((((puVar2).wrapping_add(((0x1c) as u32)))) as u32)) as usize))) as usize); let __v = (leaf_rd_u32((((((((((p1_).wrapping_add(((0x4) as u32)))) as u32)) as usize))) as usize))); leaf_wr_u32((__a5), (leaf_rd_u32((((((((((p1_).wrapping_add(((0x4) as u32)))) as u32)) as usize))) as usize))) as u32); __v });
            ({ let __a6 = (((((((((puVar2).wrapping_add(((0x20) as u32)))) as u32)) as usize))) as usize); let __v = (leaf_rd_u32((((((((((p1_).wrapping_add(((0x8) as u32)))) as u32)) as usize))) as usize))); leaf_wr_u32((__a6), (leaf_rd_u32((((((((((p1_).wrapping_add(((0x8) as u32)))) as u32)) as usize))) as usize))) as u32); __v });
            ({ let __a7 = (((((((puVar2) as u32)) as usize))) as usize); let __v = (((((p2) as i32)) as u32)); leaf_wr_u32((__a7), (((((p2) as i32)) as u32)) as u32); __v });
            ({ let __a8 = (((((((((puVar2).wrapping_add(((0x4) as u32)))) as u32)) as usize))) as usize); let __v = (((((p3) as i32)) as u32)); leaf_wr_u32((__a8), (((((p3) as i32)) as u32)) as u32); __v });
            if (((((leaf_rd_u32((((((((((puVar2).wrapping_add(((0x54) as u32)))) as u32)) as usize))) as usize))) & (((1) as u32)))) == (((0) as u32)))) {
                ({ let __a9 = (((((((((puVar2).wrapping_add(((0x48) as u32)))) as u32)) as usize))) as usize); let __v = (((0) as u32)); leaf_wr_u32((__a9), (((0) as u32)) as u32); __v });
                ({ let __a10 = (((((((((puVar2).wrapping_add(((0x44) as u32)))) as u32)) as usize))) as usize); let __v = (0xfff0bdc1u32); leaf_wr_u32((__a10), (0xfff0bdc1u32) as u32); __v });
                ({ let __a11 = (((((((((puVar2).wrapping_add(((0x4c) as u32)))) as u32)) as usize))) as usize); let __v = (((0) as u32)); leaf_wr_u32((__a11), (((0) as u32)) as u32); __v });
                ({ let __a12 = (((((((((puVar2).wrapping_add(((0x50) as u32)))) as u32)) as usize))) as usize); let __v = (((0x476f78) as u32)); leaf_wr_u32((__a12), (((0x476f78) as u32)) as u32); __v });
                ({ let __a13 = (((((((((puVar2).wrapping_add(((0x54) as u32)))) as u32)) as usize))) as usize); let __v = (((leaf_rd_u32((((((((((puVar2).wrapping_add(((0x54) as u32)))) as u32)) as usize))) as usize))) | (((1) as u32)))); leaf_wr_u32((__a13), (((leaf_rd_u32((((((((((puVar2).wrapping_add(((0x54) as u32)))) as u32)) as usize))) as usize))) | (((1) as u32)))) as u32); __v });
            }
            ({ let __a14 = (((((((((puVar2).wrapping_add(((0x48) as u32)))) as u32)) as usize))) as usize); let __v = (((p4) as u32)); leaf_wr_u32((__a14), (((p4) as u32)) as u32); __v });
            ({ let __a15 = (((((((((puVar2).wrapping_add(((0x44) as u32)))) as u32)) as usize))) as usize); let __v = (((((p4).wrapping_add((-((1) as i32))))) as u32)); leaf_wr_u32((__a15), (((((p4).wrapping_add((-((1) as i32))))) as u32)) as u32); __v });
            ({ let __a16 = (((((((((puVar2).wrapping_add(((0x4c) as u32)))) as u32)) as usize))) as usize); let __v = (((p4) as f32)); leaf_wr_f32((__a16), (((p4) as f32)) as f32); __v });
            ({ let __a17 = (((((((((puVar2).wrapping_add(((0x58) as u32)))) as u32)) as usize))) as usize); let __v = (((((p5) as i32)) as u32)); leaf_wr_u32((__a17), (((((p5) as i32)) as u32)) as u32); __v });
            ({ let __a18 = (((((((((puVar2).wrapping_add(((0x5c) as u32)))) as u32)) as usize))) as usize); let __v = (((0) as u32)); leaf_wr_u32((__a18), (((0) as u32)) as u32); __v });
            ({ let __a19 = (((((((((puVar2).wrapping_add(((0x60) as u32)))) as u32)) as usize))) as usize); let __v = (((999999) as u32)); leaf_wr_u32((__a19), (((999999) as u32)) as u32); __v });
            ({ let __a20 = (((((((((puVar2).wrapping_add(((0x64) as u32)))) as u32)) as usize))) as usize); let __v = (((4) as u32)); leaf_wr_u32((__a20), (((4) as u32)) as u32); __v });
            return ((puVar2) as u32);
        }
        ({ let __v = (((iVar1).wrapping_add(1))); iVar1 = __v; __v });
        ({ let __v = (((puVar2).wrapping_add(((0x6c) as u32)))); puVar2 = __v; __v });
        if !(((iVar1) < (0x20))) { break; }
    }
    return ((puVar2) as u32);
}

// // 0x004506d0: ghidra (inventoried as FUN_004506D0)
pub unsafe fn Fn004506D0(mut p0: *mut u8) -> u32 {
    let mut p0: usize = p0 as usize;
    let mut p0_: u32 = ((((p0) as usize)) as u32);
    let mut uVar1: u32 = 0;
    let mut iVar2: i32 = 0;
    ({ let __v = (((((leaf_rd_u32((((((((((p0_).wrapping_add(((0x1000) as u32)))) as u32)) as usize))) as usize))).wrapping_add((((-((4) as i32))) as u32)))) as i32)); iVar2 = __v; __v });
    ({ let __v = (leaf_rd_u32((((((((((p0_).wrapping_add(((0x1004) as u32)))) as u32)) as usize))) as usize))); uVar1 = __v; __v });
    if ((((-((1) as i32))) < (iVar2))) {
        ({ let __a1 = (((((((((p0_).wrapping_add(((0x1000) as u32)))) as u32)) as usize))) as usize); let __v = (((iVar2) as u32)); leaf_wr_u32((__a1), (((iVar2) as u32)) as u32); __v });
        ({ let __a2 = (((((((((p0_).wrapping_add(((0x1004) as u32)))) as u32)) as usize))) as usize); let __v = (leaf_rd_u32((((((((((((iVar2) as u32)).wrapping_add(p0_))) as u32)) as usize))) as usize))); leaf_wr_u32((__a2), (leaf_rd_u32((((((((((((iVar2) as u32)).wrapping_add(p0_))) as u32)) as usize))) as usize))) as u32); __v });
    }
    ({ let __a3 = (((((((((p0_).wrapping_add(((0x1000) as u32)))) as u32)) as usize))) as usize); let __v = (((((uVar1) as i32)) as u32)); leaf_wr_u32((__a3), (((((uVar1) as i32)) as u32)) as u32); __v });
    return ((0) as u32);
}

// // 0x00435fd0: ghidra (inventoried as FUN_00435FD0)
pub unsafe fn Fn00435FD0() {
    let mut puVar1: u32 = 0;
    let mut iVar2: i32 = 0;
    ({ let __v = ((((((LEAF_GLOB((0x48f868u32) as u32) as usize)) as usize)) as u32)); puVar1 = __v; __v });
    {
        ({ let __v = (0x800); iVar2 = __v; __v });
        while (((iVar2) != (0))) {
            ({ let __a1 = (((((((puVar1) as u32)) as usize))) as usize); let __v = (((0) as u32)); leaf_wr_u32((__a1), (((0) as u32)) as u32); __v });
            ({ let __v = (((puVar1).wrapping_add(((0x4) as u32)))); puVar1 = __v; __v });
            ({ let __v = (((iVar2).wrapping_add((-((1) as i32))))); iVar2 = __v; __v });
        }
    }
    ({ let __v = ((((((LEAF_GLOB((0x47785cu32) as u32) as usize)) as usize)) as u32)); puVar1 = __v; __v });
    loop {
        ({ let __a2 = (((((((((puVar1).wrapping_add((((-((0x4) as i32))) as u32)))) as u32)) as usize))) as usize); let __v = (((0) as u32)); leaf_wr_u32((__a2), (((0) as u32)) as u32); __v });
        ({ let __a3 = (((((((puVar1) as u32)) as usize))) as usize); let __v = (((0) as u32)); leaf_wr_u32((__a3), (((0) as u32)) as u32); __v });
        ({ let __a4 = (((((((((puVar1).wrapping_add(((0x4) as u32)))) as u32)) as usize))) as usize); let __v = (((0) as u32)); leaf_wr_u32((__a4), (((0) as u32)) as u32); __v });
        ({ let __v = (((puVar1).wrapping_add(((0xc) as u32)))); puVar1 = __v; __v });
        if !(((puVar1) < ((((((LEAF_GLOB((0x48f868u32) as u32) as usize)) as usize)) as u32)))) { break; }
    }
    return;
}

// // 0x0041aad0: ghidra (inventoried as FUN_0041AAD0)
pub unsafe fn Fn0041AAD0(mut p0: *mut u8) {
    let mut p0: usize = p0 as usize;
    let mut p0_: u32 = ((((p0) as usize)) as u32);
    let mut piVar1: u32 = 0;
    let mut iVar2: i32 = 0;
    let mut iVar3: i32 = 0;
    let mut piVar4: u32 = 0;
    ({ let __v = (leaf_rd_u32((((((((((((p0_).wrapping_add(((0x7c) as u32)))).wrapping_add(((leaf_rd_u32(((((LEAF_GLOB((0x474c7cu32) as u32) as usize))) as usize))).wrapping_mul(((0xc) as u32)))))) as u32)) as usize))) as usize))); piVar4 = __v; __v });
    while (((((piVar4) as usize)) != (0usize))) {
        ({ let __v = (leaf_rd_u32((((((((((piVar4).wrapping_add(((0x4) as u32)))) as u32)) as usize))) as usize))); piVar1 = __v; __v });
        ({ let __v = (leaf_rd_i32((((((((piVar4) as u32)) as usize))) as usize))); iVar2 = __v; __v });
        ({ let __v = (((leaf_rd_u32((((((((((iVar2).wrapping_add(0x70))) as u32)) as usize))) as usize))) as i32)); iVar3 = __v; __v });
        ({ let __v = (piVar1); piVar4 = __v; __v });
        if (((0) < (iVar3))) {
            ({ let __a1 = (((((((((iVar2).wrapping_add(0x70))) as u32)) as usize))) as usize); let __v = (((((iVar3).wrapping_add((-((1) as i32))))) as u32)); leaf_wr_u32((__a1), (((((iVar3).wrapping_add((-((1) as i32))))) as u32)) as u32); __v });
        }
    }
    return;
}

// // 0x004497b0: ghidra (inventoried as FUN_004497B0)
pub unsafe fn Fn004497B0(mut p0: *mut u8, mut p1: i32) -> i32 {
    let mut p0: usize = p0 as usize;
    let mut p0_: u32 = ((((p0) as usize)) as u32);
    let mut piVar1: u32 = 0;
    ({ let __v = (((p0_).wrapping_add(((0x10) as u32)))); piVar1 = __v; __v });
    while (true) {
        if (((((piVar1) as usize)) == (0usize))) {
            return ((0) as i32);
        }
        if (((((leaf_rd_i16((((((((((leaf_rd_i32((((((((piVar1) as u32)) as usize))) as usize))).wrapping_add(0x38a))) as u32)) as usize))) as usize))) as i32)) == (p1))) {
            break;
        }
        ({ let __v = (leaf_rd_u32((((((((((piVar1).wrapping_add(((0x4) as u32)))) as u32)) as usize))) as usize))); piVar1 = __v; __v });
    }
    return ((leaf_rd_i32((((((((piVar1) as u32)) as usize))) as usize))) as i32);
}

// // 0x00428c20: ghidra (inventoried as FUN_00428C20)
pub unsafe fn Fn00428C20(mut p0: *mut u8, mut p1: *mut u8) -> u32 {
    let mut p0: usize = p0 as usize;
    let mut p1: usize = p1 as usize;
    let mut p0_: u32 = ((((p0) as usize)) as u32);
    let mut p1_: u32 = ((((p1) as usize)) as u32);
    let mut pfVar1: u32 = 0;
    let mut fVar2: f32 = 0.0;
    let mut iVar3: i32 = 0;
    ({ let __v = (((((leaf_rd_i8((((((((((leaf_rd_u32((((((((((p1_).wrapping_add(((0x58) as u32)))) as u32)) as usize))) as usize))).wrapping_add(((0x1c) as u32)))) as u32)) as usize))) as usize))) as i32)).wrapping_mul(0x98))); iVar3 = __v; __v });
    ({ let __v = (((((((leaf_rd_i32((((((((((((((iVar3).wrapping_add(0x3248))) as u32)).wrapping_add(p0_))) as u32)) as usize))) as usize))) as f64)) * (((leaf_rd_f32(((((LEAF_GLOB((0x470b00u32) as u32) as usize))) as usize))) as f64)))) as f32)); fVar2 = __v; __v });
    ({ let __v = (((p1_).wrapping_add(((0x14) as u32)))); pfVar1 = __v; __v });
    ({ let __a1 = (((((((pfVar1) as u32)) as usize))) as usize); let __v = (((((((leaf_rd_i32((((((((((((((iVar3).wrapping_add(0x3244))) as u32)).wrapping_add(p0_))) as u32)) as usize))) as usize))) as f64)) * (((leaf_rd_f32(((((LEAF_GLOB((0x470b00u32) as u32) as usize))) as usize))) as f64)))) as f32)); leaf_wr_f32((__a1), (((((((leaf_rd_i32((((((((((((((iVar3).wrapping_add(0x3244))) as u32)).wrapping_add(p0_))) as u32)) as usize))) as usize))) as f64)) * (((leaf_rd_f32(((((LEAF_GLOB((0x470b00u32) as u32) as usize))) as usize))) as f64)))) as f32)) as f32); __v });
    ({ let __a2 = (((((((((p1_).wrapping_add(((0x18) as u32)))) as u32)) as usize))) as usize); let __v = (fVar2); leaf_wr_f32((__a2), (fVar2) as f32); __v });
    ({ let __a3 = (((((((((p1_).wrapping_add(((0x1c) as u32)))) as u32)) as usize))) as usize); let __v = (((0) as i8)); leaf_wr_i8((__a3), (((0) as i8)) as i8); __v });
    ({ let __a4 = (((((((pfVar1) as u32)) as usize))) as usize); let __v = (((((((((leaf_rd_f32((((((((((leaf_rd_u32((((((((((p1_).wrapping_add(((0x58) as u32)))) as u32)) as usize))) as usize))).wrapping_add(((4) as u32)))) as u32)) as usize))) as usize))) as f64)) - (((leaf_rd_f32((((((((((p1_).wrapping_add(((0x20) as u32)))) as u32)) as usize))) as usize))) as f64)))) + (((leaf_rd_f32((((((((pfVar1) as u32)) as usize))) as usize))) as f64)))) as f32)); leaf_wr_f32((__a4), (((((((((leaf_rd_f32((((((((((leaf_rd_u32((((((((((p1_).wrapping_add(((0x58) as u32)))) as u32)) as usize))) as usize))).wrapping_add(((4) as u32)))) as u32)) as usize))) as usize))) as f64)) - (((leaf_rd_f32((((((((((p1_).wrapping_add(((0x20) as u32)))) as u32)) as usize))) as usize))) as f64)))) + (((leaf_rd_f32((((((((pfVar1) as u32)) as usize))) as usize))) as f64)))) as f32)) as f32); __v });
    ({ let __a5 = (((((((((p1_).wrapping_add(((0x18) as u32)))) as u32)) as usize))) as usize); let __v = (((((((((leaf_rd_f32((((((((((leaf_rd_u32((((((((((p1_).wrapping_add(((0x58) as u32)))) as u32)) as usize))) as usize))).wrapping_add(((8) as u32)))) as u32)) as usize))) as usize))) as f64)) - (((leaf_rd_f32((((((((((p1_).wrapping_add(((0x24) as u32)))) as u32)) as usize))) as usize))) as f64)))) + (((leaf_rd_f32((((((((((p1_).wrapping_add(((0x18) as u32)))) as u32)) as usize))) as usize))) as f64)))) as f32)); leaf_wr_f32((__a5), (((((((((leaf_rd_f32((((((((((leaf_rd_u32((((((((((p1_).wrapping_add(((0x58) as u32)))) as u32)) as usize))) as usize))).wrapping_add(((8) as u32)))) as u32)) as usize))) as usize))) as f64)) - (((leaf_rd_f32((((((((((p1_).wrapping_add(((0x24) as u32)))) as u32)) as usize))) as usize))) as f64)))) + (((leaf_rd_f32((((((((((p1_).wrapping_add(((0x18) as u32)))) as u32)) as usize))) as usize))) as f64)))) as f32)) as f32); __v });
    return ((0) as u32);
}

// // 0x00436000: ghidra (inventoried as FUN_00436000)
pub unsafe fn Fn00436000(mut p0: i32, mut p1: *mut u8) -> i32 {
    let mut p1: usize = p1 as usize;
    let mut p1_: u32 = ((((p1) as usize)) as u32);
    let mut iVar1: i32 = 0;
    let mut piVar2: u32 = 0;
    let mut iVar3: i32 = 0;
    let mut iVar4: i32 = 0;
    let mut iVar5: i32 = 0;
    if (((p0) == (0))) {
        return ((0) as i32);
    }
    ({ let __v = (0); iVar5 = __v; __v });
    ({ let __v = (((leaf_rd_u32(((((LEAF_GLOB((0x48f860u32) as u32) as usize))) as usize))) as i32)); iVar4 = __v; __v });
    loop {
        ({ let __v = (0); iVar1 = __v; __v });
        loop {
            ({ let __v = (((((leaf_rd_u32((((((((((((((((iVar1).wrapping_add(p0))) as u32)) & (0x1fffu32))).wrapping_add((((((LEAF_GLOB((0x48f868u32) as u32) as usize)) as usize)) as u32)))) as u32)) as usize))) as usize))).wrapping_sub(leaf_rd_u32((((((((((((((((((((iVar4).wrapping_sub(p0))).wrapping_add(iVar1))).wrapping_add(p0))) as u32)) & (0x1fffu32))).wrapping_add((((((LEAF_GLOB((0x48f868u32) as u32) as usize)) as usize)) as u32)))) as u32)) as usize))) as usize))))) as i32)); iVar3 = __v; __v });
            if (((iVar3) != (0))) {
                break;
            }
            ({ let __v = (((((leaf_rd_u32((((((((((((((((((iVar1).wrapping_add(1))).wrapping_add(p0))) as u32)) & (0x1fffu32))).wrapping_add((((((LEAF_GLOB((0x48f868u32) as u32) as usize)) as usize)) as u32)))) as u32)) as usize))) as usize))).wrapping_sub(leaf_rd_u32((((((((((((((((((iVar1).wrapping_add(1))).wrapping_add(iVar4))) as u32)) & (0x1fffu32))).wrapping_add((((((LEAF_GLOB((0x48f868u32) as u32) as usize)) as usize)) as u32)))) as u32)) as usize))) as usize))))) as i32)); iVar3 = __v; __v });
            if (((iVar3) != (0))) {
                ({ let __v = (((iVar1).wrapping_add(1))); iVar1 = __v; __v });
                break;
            }
            ({ let __v = (((((leaf_rd_u32((((((((((((((((((iVar1).wrapping_add(2))).wrapping_add(p0))) as u32)) & (0x1fffu32))).wrapping_add((((((LEAF_GLOB((0x48f868u32) as u32) as usize)) as usize)) as u32)))) as u32)) as usize))) as usize))).wrapping_sub(leaf_rd_u32((((((((((((((((((iVar1).wrapping_add(2))).wrapping_add(iVar4))) as u32)) & (0x1fffu32))).wrapping_add((((((LEAF_GLOB((0x48f868u32) as u32) as usize)) as usize)) as u32)))) as u32)) as usize))) as usize))))) as i32)); iVar3 = __v; __v });
            if (((iVar3) != (0))) {
                ({ let __v = (((iVar1).wrapping_add(2))); iVar1 = __v; __v });
                break;
            }
            ({ let __v = (((((leaf_rd_u32((((((((((((((((((iVar1).wrapping_add(3))).wrapping_add(p0))) as u32)) & (0x1fffu32))).wrapping_add((((((LEAF_GLOB((0x48f868u32) as u32) as usize)) as usize)) as u32)))) as u32)) as usize))) as usize))).wrapping_sub(leaf_rd_u32((((((((((((((((((iVar1).wrapping_add(3))).wrapping_add(iVar4))) as u32)) & (0x1fffu32))).wrapping_add((((((LEAF_GLOB((0x48f868u32) as u32) as usize)) as usize)) as u32)))) as u32)) as usize))) as usize))))) as i32)); iVar3 = __v; __v });
            if (((iVar3) != (0))) {
                ({ let __v = (((iVar1).wrapping_add(3))); iVar1 = __v; __v });
                break;
            }
            ({ let __v = (((((leaf_rd_u32((((((((((((((((((iVar1).wrapping_add(4))).wrapping_add(p0))) as u32)) & (0x1fffu32))).wrapping_add((((((LEAF_GLOB((0x48f868u32) as u32) as usize)) as usize)) as u32)))) as u32)) as usize))) as usize))).wrapping_sub(leaf_rd_u32((((((((((((((((((iVar1).wrapping_add(4))).wrapping_add(iVar4))) as u32)) & (0x1fffu32))).wrapping_add((((((LEAF_GLOB((0x48f868u32) as u32) as usize)) as usize)) as u32)))) as u32)) as usize))) as usize))))) as i32)); iVar3 = __v; __v });
            if (((iVar3) != (0))) {
                ({ let __v = (((iVar1).wrapping_add(4))); iVar1 = __v; __v });
                break;
            }
            ({ let __v = (((((leaf_rd_u32((((((((((((((((((iVar1).wrapping_add(5))).wrapping_add(p0))) as u32)) & (0x1fffu32))).wrapping_add((((((LEAF_GLOB((0x48f868u32) as u32) as usize)) as usize)) as u32)))) as u32)) as usize))) as usize))).wrapping_sub(leaf_rd_u32((((((((((((((((((iVar1).wrapping_add(5))).wrapping_add(iVar4))) as u32)) & (0x1fffu32))).wrapping_add((((((LEAF_GLOB((0x48f868u32) as u32) as usize)) as usize)) as u32)))) as u32)) as usize))) as usize))))) as i32)); iVar3 = __v; __v });
            if (((iVar3) != (0))) {
                ({ let __v = (((iVar1).wrapping_add(5))); iVar1 = __v; __v });
                break;
            }
            ({ let __v = (((iVar1).wrapping_add(6))); iVar1 = __v; __v });
            if !(((iVar1) < (0x12))) { break; }
        }
        if (((((iVar5) <= (iVar1))) && (({ ({ let __a1 = (((((((p1_) as u32)) as usize))) as usize); let __v = (iVar4); leaf_wr_i32((__a1), (iVar4) as i32); __v }); ({ let __v = (iVar1); iVar5 = __v; __v }); (((0x11) < (iVar1))) })))) {
            ({ let __v = (((iVar4).wrapping_mul(0xc))); iVar5 = __v; __v });
            ({ let __v = (((((iVar5) as u32)).wrapping_add((((((LEAF_GLOB((0x477858u32) as u32) as usize)) as usize)) as u32)))); piVar2 = __v; __v });
            ({ let __v = (((leaf_rd_i32((((((((piVar2) as u32)) as usize))) as usize))).wrapping_mul(0xc))); iVar3 = __v; __v });
            if (((leaf_rd_u32((((((((((((iVar3) as u32)).wrapping_add((((((LEAF_GLOB((0x47785cu32) as u32) as usize)) as usize)) as u32)))) as u32)) as usize))) as usize))) == (((iVar4) as u32)))) {
                ({ let __a2 = (((((((((((iVar3) as u32)).wrapping_add((((((LEAF_GLOB((0x47785cu32) as u32) as usize)) as usize)) as u32)))) as u32)) as usize))) as usize); let __v = (((p0) as u32)); leaf_wr_u32((__a2), (((p0) as u32)) as u32); __v });
            } else {
                ({ let __a3 = (((((((((((iVar3) as u32)).wrapping_add((((((LEAF_GLOB((0x477860u32) as u32) as usize)) as usize)) as u32)))) as u32)) as usize))) as usize); let __v = (((p0) as u32)); leaf_wr_u32((__a3), (((p0) as u32)) as u32); __v });
            }
            ({ let __v = (((p0).wrapping_mul(0xc))); iVar4 = __v; __v });
            ({ let __a4 = (((((((((((iVar4) as u32)).wrapping_add((((((LEAF_GLOB((0x477858u32) as u32) as usize)) as usize)) as u32)))) as u32)) as usize))) as usize); let __v = (((leaf_rd_i32((((((((piVar2) as u32)) as usize))) as usize))) as u32)); leaf_wr_u32((__a4), (((leaf_rd_i32((((((((piVar2) as u32)) as usize))) as usize))) as u32)) as u32); __v });
            ({ let __a5 = (((((((((((iVar4) as u32)).wrapping_add((((((LEAF_GLOB((0x47785cu32) as u32) as usize)) as usize)) as u32)))) as u32)) as usize))) as usize); let __v = (leaf_rd_u32((((((((((((iVar5) as u32)).wrapping_add((((((LEAF_GLOB((0x47785cu32) as u32) as usize)) as usize)) as u32)))) as u32)) as usize))) as usize))); leaf_wr_u32((__a5), (leaf_rd_u32((((((((((((iVar5) as u32)).wrapping_add((((((LEAF_GLOB((0x47785cu32) as u32) as usize)) as usize)) as u32)))) as u32)) as usize))) as usize))) as u32); __v });
            ({ let __a6 = (((((((((((iVar4) as u32)).wrapping_add((((((LEAF_GLOB((0x477860u32) as u32) as usize)) as usize)) as u32)))) as u32)) as usize))) as usize); let __v = (leaf_rd_u32((((((((((((iVar5) as u32)).wrapping_add((((((LEAF_GLOB((0x477860u32) as u32) as usize)) as usize)) as u32)))) as u32)) as usize))) as usize))); leaf_wr_u32((__a6), (leaf_rd_u32((((((((((((iVar5) as u32)).wrapping_add((((((LEAF_GLOB((0x477860u32) as u32) as usize)) as usize)) as u32)))) as u32)) as usize))) as usize))) as u32); __v });
            ({ let __a7 = (((((((((((leaf_rd_u32((((((((((((iVar4) as u32)).wrapping_add((((((LEAF_GLOB((0x47785cu32) as u32) as usize)) as usize)) as u32)))) as u32)) as usize))) as usize))).wrapping_mul(((0xc) as u32)))).wrapping_add((((((LEAF_GLOB((0x477858u32) as u32) as usize)) as usize)) as u32)))) as u32)) as usize))) as usize); let __v = (((p0) as u32)); leaf_wr_u32((__a7), (((p0) as u32)) as u32); __v });
            ({ let __a8 = (((((((((((leaf_rd_u32((((((((((((iVar4) as u32)).wrapping_add((((((LEAF_GLOB((0x477860u32) as u32) as usize)) as usize)) as u32)))) as u32)) as usize))) as usize))).wrapping_mul(((0xc) as u32)))).wrapping_add((((((LEAF_GLOB((0x477858u32) as u32) as usize)) as usize)) as u32)))) as u32)) as usize))) as usize); let __v = (((p0) as u32)); leaf_wr_u32((__a8), (((p0) as u32)) as u32); __v });
            ({ let __a9 = (((((((piVar2) as u32)) as usize))) as usize); let __v = (0); leaf_wr_i32((__a9), (0) as i32); __v });
            return ((iVar1) as i32);
        }
        if (((iVar3) < (0))) {
            ({ let __v = (((((((iVar4).wrapping_mul(0xc))) as u32)).wrapping_add((((((LEAF_GLOB((0x47785cu32) as u32) as usize)) as usize)) as u32)))); piVar2 = __v; __v });
        } else {
            ({ let __v = (((((((iVar4).wrapping_mul(0xc))) as u32)).wrapping_add((((((LEAF_GLOB((0x477860u32) as u32) as usize)) as usize)) as u32)))); piVar2 = __v; __v });
        }
        if (((leaf_rd_i32((((((((piVar2) as u32)) as usize))) as usize))) == (0))) {
            ({ let __a10 = (((((((piVar2) as u32)) as usize))) as usize); let __v = (p0); leaf_wr_i32((__a10), (p0) as i32); __v });
            ({ let __v = (((p0).wrapping_mul(0xc))); p0 = __v; __v });
            ({ let __a11 = (((((((((((p0) as u32)).wrapping_add((((((LEAF_GLOB((0x477858u32) as u32) as usize)) as usize)) as u32)))) as u32)) as usize))) as usize); let __v = (((iVar4) as u32)); leaf_wr_u32((__a11), (((iVar4) as u32)) as u32); __v });
            ({ let __a12 = (((((((((((p0) as u32)).wrapping_add((((((LEAF_GLOB((0x477860u32) as u32) as usize)) as usize)) as u32)))) as u32)) as usize))) as usize); let __v = (((0) as u32)); leaf_wr_u32((__a12), (((0) as u32)) as u32); __v });
            ({ let __a13 = (((((((((((p0) as u32)).wrapping_add((((((LEAF_GLOB((0x47785cu32) as u32) as usize)) as usize)) as u32)))) as u32)) as usize))) as usize); let __v = (((0) as u32)); leaf_wr_u32((__a13), (((0) as u32)) as u32); __v });
            return ((iVar5) as i32);
        }
        ({ let __v = (leaf_rd_i32((((((((piVar2) as u32)) as usize))) as usize))); iVar4 = __v; __v });
        if !(true) { break; }
    }
    unreachable!()
}

// // 0x00442fe0: ghidra (inventoried as FUN_00442FE0)
pub unsafe fn Fn00442FE0(mut p0: *mut u8, mut p1: *mut u8) -> u32 {
    let mut p0: usize = p0 as usize;
    let mut p1: usize = p1 as usize;
    let mut p0_: u32 = ((((p0) as usize)) as u32);
    let mut p1_: u32 = ((((p1) as usize)) as u32);
    let mut iVar1: i32 = 0;
    let mut puVar2: u32 = 0;
    let mut puVar3: u32 = 0;
    ({ let __v = (p1_); puVar2 = __v; __v });
    ({ let __v = (leaf_rd_u32((((((((((p0_).wrapping_add(((0x72dacc) as u32)))) as u32)) as usize))) as usize))); puVar3 = __v; __v });
    {
        ({ let __v = (7); iVar1 = __v; __v });
        while (((iVar1) != (0))) {
            ({ let __a1 = (((((((puVar3) as u32)) as usize))) as usize); let __v = (leaf_rd_u32((((((((puVar2) as u32)) as usize))) as usize))); leaf_wr_u32((__a1), (leaf_rd_u32((((((((puVar2) as u32)) as usize))) as usize))) as u32); __v });
            ({ let __v = (((puVar2).wrapping_add(((0x4) as u32)))); puVar2 = __v; __v });
            ({ let __v = (((puVar3).wrapping_add(((0x4) as u32)))); puVar3 = __v; __v });
            ({ let __v = (((iVar1).wrapping_add((-((1) as i32))))); iVar1 = __v; __v });
        }
    }
    ({ let __v = (((p1_).wrapping_add(((0x1c) as u32)))); puVar2 = __v; __v });
    ({ let __v = (((leaf_rd_u32((((((((((p0_).wrapping_add(((0x72dacc) as u32)))) as u32)) as usize))) as usize))).wrapping_add(((0x1c) as u32)))); puVar3 = __v; __v });
    {
        ({ let __v = (7); iVar1 = __v; __v });
        while (((iVar1) != (0))) {
            ({ let __a2 = (((((((puVar3) as u32)) as usize))) as usize); let __v = (leaf_rd_u32((((((((puVar2) as u32)) as usize))) as usize))); leaf_wr_u32((__a2), (leaf_rd_u32((((((((puVar2) as u32)) as usize))) as usize))) as u32); __v });
            ({ let __v = (((puVar2).wrapping_add(((0x4) as u32)))); puVar2 = __v; __v });
            ({ let __v = (((puVar3).wrapping_add(((0x4) as u32)))); puVar3 = __v; __v });
            ({ let __v = (((iVar1).wrapping_add((-((1) as i32))))); iVar1 = __v; __v });
        }
    }
    ({ let __v = (((p1_).wrapping_add(((0x38) as u32)))); puVar2 = __v; __v });
    ({ let __v = (((leaf_rd_u32((((((((((p0_).wrapping_add(((0x72dacc) as u32)))) as u32)) as usize))) as usize))).wrapping_add(((0x38) as u32)))); puVar3 = __v; __v });
    {
        ({ let __v = (7); iVar1 = __v; __v });
        while (((iVar1) != (0))) {
            ({ let __a3 = (((((((puVar3) as u32)) as usize))) as usize); let __v = (leaf_rd_u32((((((((puVar2) as u32)) as usize))) as usize))); leaf_wr_u32((__a3), (leaf_rd_u32((((((((puVar2) as u32)) as usize))) as usize))) as u32); __v });
            ({ let __v = (((puVar2).wrapping_add(((0x4) as u32)))); puVar2 = __v; __v });
            ({ let __v = (((puVar3).wrapping_add(((0x4) as u32)))); puVar3 = __v; __v });
            ({ let __v = (((iVar1).wrapping_add((-((1) as i32))))); iVar1 = __v; __v });
        }
    }
    ({ let __v = (((p1_).wrapping_add(((0x1c) as u32)))); puVar2 = __v; __v });
    ({ let __v = (((leaf_rd_u32((((((((((p0_).wrapping_add(((0x72dacc) as u32)))) as u32)) as usize))) as usize))).wrapping_add(((0x54) as u32)))); puVar3 = __v; __v });
    {
        ({ let __v = (7); iVar1 = __v; __v });
        while (((iVar1) != (0))) {
            ({ let __a4 = (((((((puVar3) as u32)) as usize))) as usize); let __v = (leaf_rd_u32((((((((puVar2) as u32)) as usize))) as usize))); leaf_wr_u32((__a4), (leaf_rd_u32((((((((puVar2) as u32)) as usize))) as usize))) as u32); __v });
            ({ let __v = (((puVar2).wrapping_add(((0x4) as u32)))); puVar2 = __v; __v });
            ({ let __v = (((puVar3).wrapping_add(((0x4) as u32)))); puVar3 = __v; __v });
            ({ let __v = (((iVar1).wrapping_add((-((1) as i32))))); iVar1 = __v; __v });
        }
    }
    ({ let __v = (((p1_).wrapping_add(((0x38) as u32)))); puVar2 = __v; __v });
    ({ let __v = (((leaf_rd_u32((((((((((p0_).wrapping_add(((0x72dacc) as u32)))) as u32)) as usize))) as usize))).wrapping_add(((0x70) as u32)))); puVar3 = __v; __v });
    {
        ({ let __v = (7); iVar1 = __v; __v });
        while (((iVar1) != (0))) {
            ({ let __a5 = (((((((puVar3) as u32)) as usize))) as usize); let __v = (leaf_rd_u32((((((((puVar2) as u32)) as usize))) as usize))); leaf_wr_u32((__a5), (leaf_rd_u32((((((((puVar2) as u32)) as usize))) as usize))) as u32); __v });
            ({ let __v = (((puVar2).wrapping_add(((0x4) as u32)))); puVar2 = __v; __v });
            ({ let __v = (((puVar3).wrapping_add(((0x4) as u32)))); puVar3 = __v; __v });
            ({ let __v = (((iVar1).wrapping_add((-((1) as i32))))); iVar1 = __v; __v });
        }
    }
    ({ let __v = (((p1_).wrapping_add(((0x54) as u32)))); puVar2 = __v; __v });
    ({ let __v = (((leaf_rd_u32((((((((((p0_).wrapping_add(((0x72dacc) as u32)))) as u32)) as usize))) as usize))).wrapping_add(((0x8c) as u32)))); puVar3 = __v; __v });
    {
        ({ let __v = (7); iVar1 = __v; __v });
        while (((iVar1) != (0))) {
            ({ let __a6 = (((((((puVar3) as u32)) as usize))) as usize); let __v = (leaf_rd_u32((((((((puVar2) as u32)) as usize))) as usize))); leaf_wr_u32((__a6), (leaf_rd_u32((((((((puVar2) as u32)) as usize))) as usize))) as u32); __v });
            ({ let __v = (((puVar2).wrapping_add(((0x4) as u32)))); puVar2 = __v; __v });
            ({ let __v = (((puVar3).wrapping_add(((0x4) as u32)))); puVar3 = __v; __v });
            ({ let __v = (((iVar1).wrapping_add((-((1) as i32))))); iVar1 = __v; __v });
        }
    }
    ({ let __a7 = (((((((((p0_).wrapping_add(((0x72dacc) as u32)))) as u32)) as usize))) as usize); let __v = (((leaf_rd_u32((((((((((p0_).wrapping_add(((0x72dacc) as u32)))) as u32)) as usize))) as usize))).wrapping_add(((0xa8) as u32)))); leaf_wr_u32((__a7), (((leaf_rd_u32((((((((((p0_).wrapping_add(((0x72dacc) as u32)))) as u32)) as usize))) as usize))).wrapping_add(((0xa8) as u32)))) as u32); __v });
    ({ let __a8 = (((((((((p0_).wrapping_add(((0x3adac8) as u32)))) as u32)) as usize))) as usize); let __v = (((leaf_rd_u32((((((((((p0_).wrapping_add(((0x3adac8) as u32)))) as u32)) as usize))) as usize))).wrapping_add(((1) as u32)))); leaf_wr_u32((__a8), (((leaf_rd_u32((((((((((p0_).wrapping_add(((0x3adac8) as u32)))) as u32)) as usize))) as usize))).wrapping_add(((1) as u32)))) as u32); __v });
    return ((0) as u32);
}

// // 0x00436cf0: ghidra (inventoried as FUN_00436CF0)
pub unsafe fn Fn00436CF0(mut p0: i32) -> i32 {
    let mut iVar1: i32 = 0;
    let mut iVar2: i32 = 0;
    ({ let __v = (0); iVar1 = __v; __v });
    if (((leaf_rd_u32(((((LEAF_GLOB((0x474918u32) as u32) as usize))) as usize))) != ((((-((1) as i32))) as u32)))) {
        ({ let __v = (((leaf_rd_u32(((((LEAF_GLOB((0x474918u32) as u32) as usize))) as usize))) as i32)); iVar2 = __v; __v });
        loop {
            if (((iVar2) == (p0))) {
                break;
            }
            ({ let __v = (((iVar1).wrapping_add(1))); iVar1 = __v; __v });
            ({ let __v = (((leaf_rd_u32((((((((((((((iVar1).wrapping_mul(0x18))) as u32)).wrapping_add((((((LEAF_GLOB((0x474918u32) as u32) as usize)) as usize)) as u32)))) as u32)) as usize))) as usize))) as i32)); iVar2 = __v; __v });
            if !(((iVar2) != ((-((1) as i32))))) { break; }
        }
    }
    if (((p0) == ((-((1) as i32))))) {
        return ((0) as i32);
    }
    return ((((((((iVar1).wrapping_mul(0x18))) as u32)).wrapping_add((((((LEAF_GLOB((0x474918u32) as u32) as usize)) as usize)) as u32)))) as i32);
}

// // 0x00441520: ghidra (inventoried as FUN_00441520)
pub unsafe fn Fn00441520(mut p0: i32, mut p1: *mut u8, mut p2: u16) {
    let mut p1: usize = p1 as usize;
    let mut p1_: u32 = ((((p1) as usize)) as u32);
    let mut iVar1: i32 = 0;
    let mut iVar2: i32 = 0;
    let mut piVar3: u32 = 0;
    ({ let __v = (((leaf_rd_u32(((((LEAF_GLOB((0x491c10u32) as u32) as usize))) as usize))) as i32)); iVar2 = __v; __v });
    if (((p0) != (0))) {
        ({ let __v = (((p1_).wrapping_add(((0x394) as u32)))); piVar3 = __v; __v });
        loop {
            if (((((((((((leaf_rd_i32((((((((piVar3) as u32)) as usize))) as usize))) as usize)) != (0usize))) && (({ ({ let __v = (leaf_rd_i32((((((((leaf_rd_u32((((((((piVar3) as u32)) as usize))) as usize))) as u32)) as usize))) as usize))); iVar1 = __v; __v }); ((((-((1) as i32))) < (iVar1))) })))) && (({ ({ let __v = (((leaf_rd_u32((((((((((((iVar2).wrapping_add(0x3ad06c))).wrapping_add(((iVar1).wrapping_mul(4))))) as u32)) as usize))) as usize))) as i32)); iVar1 = __v; __v }); (((iVar1) != (0))) })))) && (((leaf_rd_u32((((((((((iVar1).wrapping_add(0x120))) as u32)) as usize))) as usize))) != (((0) as u32)))))) {
                ({ let __a1 = (((((((((piVar3).wrapping_sub(((0x90) as u32)))) as u32)) as usize))) as usize); let __v = (p2); leaf_wr_u16((__a1), (p2) as u16); __v });
            }
            ({ let __v = (((piVar3).wrapping_add(((0x3ac) as u32)))); piVar3 = __v; __v });
            ({ let __v = (((p0).wrapping_add((-((1) as i32))))); p0 = __v; __v });
            if !(((p0) != (0))) { break; }
        }
    }
    return;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn leaf_memory_helpers_roundtrip() {
        let mut buffer = [0u8; 16];
        unsafe {
            let base = buffer.as_mut_ptr() as usize;
            leaf_wr_u32(base, 0x1234_5678);
            leaf_wr_u16(base + 4, 0xabcd);
            leaf_wr_u8(base + 6, 0x5a);
            leaf_wr_f32(base + 8, 1.5);
            assert_eq!(leaf_rd_u32(base), 0x1234_5678);
            assert_eq!(leaf_rd_u16(base + 4), 0xabcd);
            assert_eq!(leaf_rd_u8(base + 6), 0x5a);
            assert_eq!(leaf_rd_f32(base + 8), 1.5);
        }
    }

    #[test]
    fn simple_accessors_preserve_raw_layout() {
        let mut buffer = vec![0u8; 0xa000];
        unsafe {
            let p = buffer.as_mut_ptr();
            let base = p as usize;
            Fn00404990(p);
            assert_eq!(Fn00404990(p), 0);
            leaf_wr_u32(base + 0x44, 0xdead_beef);
            assert_eq!(Fn00404990(p), 0xdead_beef);
            Fn00405150(p, 0x1122_3344);
            assert_eq!(leaf_rd_u32(base + 0x48), 0x1122_3344);
            Fn0040C5D0(p);
            assert_eq!(leaf_rd_u32(base + 0x1000), 0);
        }
    }

    #[test]
    fn flag_and_arithmetic_accessors() {
        let mut buffer = vec![0u8; 0xa000];
        unsafe {
            let p = buffer.as_mut_ptr();
            let base = p as usize;
            leaf_wr_u32(base + 0x80, 5);
            Fn00408860(p);
            assert_eq!(leaf_rd_u32(base + 0x80), 6);
            leaf_wr_u32(base + 0x9ec0, 0);
            Fn0040CE50(p, 200);
            assert_eq!(leaf_rd_u32(base + 0x9ec0), 0x63);
            assert_eq!(Fn0040B030(), 1);
            assert_eq!(Fn00408AA0(), 0);
        }
    }

    #[test]
    fn named_typed_accessors() {
        let mut fog: StageFogInterpolationView = unsafe { core::mem::zeroed() };
        unsafe {
            SetStageFogInterpolationDuration(7, &mut fog);
            assert_eq!(fog.duration, 7);
            ClearStageFogInterpolationDuration(&mut fog);
            assert_eq!(fog.duration, 0);
        }
        let mut vm: AnmVmView = unsafe { core::mem::zeroed() };
        unsafe {
            vm.flags35C = 0xffff_ffff;
            ClearAnmVmVisible(&mut vm);
            assert_eq!(vm.flags35C & 1, 0);
            SetAnmVmPendingInterrupt(0x1234, &mut vm);
            assert_eq!(vm.pendingInterrupt, 0x1234);
            vm.angularVelocity.x = 1.5f32;
            assert_eq!(ReadAnmVmAngularVelocityWord(0, &mut vm), 1.5f32.to_bits());
        }
    }

    #[test]
    fn leaf_glob_shadow_is_lazily_allocated() {
        unsafe {
            let first = LEAF_GLOB(0x4776ec);
            let second = LEAF_GLOB(0x4776ec);
            assert!(!first.is_null());
            assert_eq!(first, second);
            leaf_wr_u32(first as usize, 0x1357_9bdf);
            assert_eq!(leaf_rd_u32(second as usize), 0x1357_9bdf);
            assert!(LEAF_GLOB(0xffff_ffff).is_null());
        }
    }
}
