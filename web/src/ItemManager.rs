// Port of ItemManager.hpp + ItemManager.cpp.
//
// Types:
//   - ItemVectorView (x/y/z + FromAngleMagnitude + operator*)
//   - ItemRecordView (0x3F0 bytes: embedded AnmVmView + world position,
//     velocity, timer, active/kind/spriteKind/attractionSpeed/delayFrames)
//   - ItemManagerView (0x21CEC0 bytes: fixed 0x896-record pool, animated count,
//     delayed kind-8 ring cursor and spawn request counter)
//
// Bodies ported here:
//   - ItemVectorView::FromAngleMagnitude
//   - GameScoreStateView::AddFaith / DecayFaith / SetFaith / SetTimerCurrent /
//     AddRank / ExtendFaithTimer / AddPower (all live in ItemManager.cpp)
//   - ItemPowerDisplayOwnerView::UpdatePowerDisplay lives in ItemPowerDisplay.rs
//   - ItemManagerView::OnUpdate / OnDraw / Draw / ConvertPowerItems / Spawn
//   - ItemManagerView constructor / destructor
//   - ItemManagerRegisterCallbacks, GameCreateItemManager
//   - ItemManagerUpdateBody lives in ItemManagerUpdate.rs
//
// EmitValuePopup / EnemySoundQueue methods are still todo!() in the modules
// that own them (ScriptViewer/EnemyEclDispatcher/Sound).

use core::ffi::c_void;
use core::mem::{size_of, MaybeUninit};
use core::ptr::{self, null_mut};

use crate::AnmManager::{
    g_AnmRenderManagerView, AnmFloat3View, AnmLoadedView, AnmRenderManagerView, AnmVmTimerView,
    AnmVmView,
};
use crate::AnmVmStartScript::AnmVmStartScript;
use crate::Chain::{g_Chain, Chain, ChainElem};
use crate::EnemyPrimaryResources::g_EnemyPrimaryResourceOwner;
use crate::ItemPowerDisplay::ItemPowerDisplayOwnerPointer;
use crate::GameScoreState::{g_PlayerTimerScale, GameScoreStateView, GameScoreTimerView};
use crate::Platform::{self, CRITICAL_SECTION};

// ---------------------------------------------------------------------------
// ItemManager.hpp types
// ---------------------------------------------------------------------------

#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ItemVectorView {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

impl ItemVectorView {
    pub const fn new() -> Self {
        Self {
            x: 0.0,
            y: 0.0,
            z: 0.0,
        }
    }

    // ItemManager.cpp: ItemVectorView::FromAngleMagnitude
    pub fn FromAngleMagnitude(&mut self, angle: f32, magnitude: f32) {
        self.x = (angle as f64).cos() as f32 * magnitude;
        self.y = (angle as f64).sin() as f32 * magnitude;
    }
}

impl core::ops::Mul<f32> for ItemVectorView {
    type Output = AnmFloat3View;
    fn mul(self, scale: f32) -> AnmFloat3View {
        AnmFloat3View::from_xyz(self.x * scale, self.y * scale, self.z * scale)
    }
}

#[repr(C)]
pub struct ItemRecordView {
    pub vm: AnmVmView,
    pub worldPosition: AnmFloat3View,
    pub velocity: ItemVectorView,
    pub unknown3C4: i32,
    pub timer: AnmVmTimerView,
    pub active: i32,
    pub kind: i32,
    pub spriteKind: i32,
    pub attractionSpeed: f32,
    pub delayFrames: i32,
}

#[repr(C)]
pub struct ItemManagerView {
    pub flags: u32,
    pub unknown004: [u8; 4],
    pub updateCallbackNode: *mut ChainElem,
    pub drawCallbackNode: *mut ChainElem,
    pub unknown010: [u8; 4],
    pub items: [ItemRecordView; 0x896],
    pub animatedItemCount: i32,
    pub delayedItemCursor: i32,
    pub delayedSpawnRequests: i32,
}

pub static mut g_ItemManager: *mut ItemManagerView = null_mut();

// ---------------------------------------------------------------------------
// GameScoreStateView methods defined in ItemManager.cpp
// ---------------------------------------------------------------------------

impl GameScoreStateView {
    // Target 0x4054B0 is ItemPowerDisplayOwnerView::UpdatePowerDisplay.

    // ItemManager.cpp: GameScoreStateView::AddFaith
    pub fn AddFaith(&mut self, amount: i32) {
        let nextFaithBits = (self.faith as u32).wrapping_add((amount / 10) as u32);
        self.faith = nextFaithBits as i32;
        if self.faith > 99999 {
            self.faith = 99999;
        }
    }

    // ItemManager.cpp: GameScoreStateView::DecayFaith
    pub fn DecayFaith(&mut self, amount: i32) {
        let nextFaithBits = (self.faith as u32).wrapping_sub((amount / 10) as u32);
        self.faith = nextFaithBits as i32;
        if self.faith < 5000 {
            self.faith = 5000;
        }
    }

    // ItemManager.cpp: GameScoreStateView::SetFaith
    pub fn SetFaith(&mut self, amount: i32) {
        self.faith = amount / 10;
        if (self.timer.flags & 1u32) == 0 {
            self.timer.current = 0;
            self.timer.previous = -999999;
            self.timer.subframe = 0.0f32;
            self.timer.scale = core::ptr::addr_of_mut!(g_PlayerTimerScale);
            self.timer.flags |= 1u32;
        }
        self.timer.current = 0;
        self.timer.subframe = 0.0f32;
        self.timer.previous = -1;
    }

    // ItemManager.cpp: GameScoreStateView::SetTimerCurrent
    pub fn SetTimerCurrent(&mut self, value: i32) {
        if (self.timer.flags & 1u32) == 0 {
            self.timer.current = 0;
            self.timer.previous = -999999;
            self.timer.subframe = 0.0f32;
            self.timer.scale = core::ptr::addr_of_mut!(g_PlayerTimerScale);
            self.timer.flags |= 1u32;
        }
        self.timer.current = value;
        let previousBits = (value as u32).wrapping_sub(1u32);
        self.timer.previous = previousBits as i32;
        self.timer.subframe = value as f32;
    }

    // ItemManager.cpp: GameScoreStateView::AddRank
    pub fn AddRank(&mut self, amount: i32) {
        let nextRankBits = (self.rank as u32).wrapping_add(amount as u32);
        self.rank = nextRankBits as i32;
        if self.rank > 0x400 {
            self.rank = 0x400;
        } else if self.rank < -0x400 {
            self.rank = -0x400;
        }
    }

    // ItemManager.cpp: GameScoreStateView::ExtendFaithTimer
    pub fn ExtendFaithTimer(&mut self, amount: i32) {
        if self.timer.current < 130 {
            let sharedTimer =
                &mut self.timer as *mut GameScoreTimerView as *mut AnmVmTimerView;
            unsafe {
                (*sharedTimer).Add(amount as f32);
                if self.timer.current > 130 {
                    (*sharedTimer).SetCurrent(130);
                }
            }
        }
    }

    // ItemManager.cpp: GameScoreStateView::AddPower (target 0x418930)
    pub fn AddPower(&mut self, amount: i16) -> i32 {
        if self.power >= 100 {
            return 0;
        }
        self.power = self.power.wrapping_add(amount);
        if self.power > 100 {
            self.power = 100;
            unsafe {
                let gui = ItemPowerDisplayOwnerPointer();
                if !gui.is_null() {
                    let vmId = (*gui).powerNoticeVmId;
                    if !g_AnmRenderManagerView.is_null() {
                        (*g_AnmRenderManagerView).MarkVmForDeletion(vmId);
                    }
                    (*gui).powerNoticeVmId = crate::AnmVmId::AnmVmIdView::new();
                    let anm = (*gui).frontAnm;
                    if !anm.is_null() {
                        let created = (*anm).CreateVmVariant0(0x49, 15);
                        (*gui).powerNoticeVmId.value = created.value;
                    }
                }
            }
        }
        (((self.power as i32) - (amount as i32)) / 20 != (self.power as i32) / 20) as i32
    }
}

// ---------------------------------------------------------------------------
// ItemManager.cpp helpers
// ---------------------------------------------------------------------------

unsafe extern "C" fn ItemManagerOnUpdateCallback(arg: *mut c_void) -> i32 {
    ItemManagerView::OnUpdate(arg as *mut ItemManagerView)
}

unsafe extern "C" fn ItemManagerOnDrawCallback(arg: *mut c_void) -> i32 {
    ItemManagerView::OnDraw(arg as *mut ItemManagerView)
}

// Serves as a stand-in for th10::Chain::RegisterCalc/RegisterDraw ordering:
// the original allocates the element, clears pendingRemoval and publishes the
// manager pointer, then links it with prio 21 (calc) or 25 (draw).
pub unsafe fn ItemManagerRegisterCallbacks(manager: *mut ItemManagerView) -> i32 {
    let mut node = Chain::AllocElem(Some(ItemManagerOnUpdateCallback));
    (*node).flags &= !2u32;
    (*node).arg = manager as *mut c_void;
    (*g_Chain).AddToCalcChain(node, 21);
    (*manager).updateCallbackNode = node;

    node = Chain::AllocElem(Some(ItemManagerOnDrawCallback));
    (*node).flags &= !2u32;
    (*node).arg = manager as *mut c_void;
    (*g_Chain).AddToDrawChain(node, 25);
    (*manager).drawCallbackNode = node;
    0
}

fn ItemPlayfieldToScreen(playfield: &AnmFloat3View, screen: &mut AnmFloat3View) {
    screen.x = playfield.x + 224.0f32;
    screen.y = playfield.y + 16.0f32;
    screen.z = playfield.z;
}

unsafe fn ItemFindFreeNormalItem(items: *mut ItemRecordView) -> *mut ItemRecordView {
    for slot in 0..150usize {
        let item = items.add(slot);
        if (*item).active == 0 {
            return item;
        }
    }
    null_mut()
}

unsafe fn ItemResetSpawnMotion(item: *mut ItemRecordView) {
    (*item).velocity.z = 0.0f32;
    (*item).timer.SetCurrent(0);
    (*item).unknown3C4 = 0;
}

// ---------------------------------------------------------------------------
// ItemManagerView methods
// ---------------------------------------------------------------------------

impl ItemManagerView {
    // ItemManager.cpp: ItemManagerView::ItemManagerView (target 0x41AED0)
    pub fn new() -> Self {
        let mut manager: Self = unsafe { MaybeUninit::<Self>::zeroed().assume_init() };
        manager.flags |= 2u32;
        manager
    }

    unsafe fn construct_at(this: *mut ItemManagerView) {
        ptr::write_bytes(this as *mut u8, 0, size_of::<ItemManagerView>());
        (*this).flags |= 2u32;
        g_ItemManager = this;
    }

    // ItemManager.cpp: ItemManagerView::Draw (target 0x0041B8E0)
    pub fn Draw(&mut self) -> i32 {
        unsafe {
            let manager = g_AnmRenderManagerView;
            let resourceOwner = g_EnemyPrimaryResourceOwner;
            let items = self.items.as_mut_ptr();
            for index in 0..0x896usize {
                let item = &mut *items.add(index);
                if item.active == 0 {
                    continue;
                }

                ItemPlayfieldToScreen(&item.worldPosition, &mut item.vm.position);
                if item.vm.position.y < 8.0f32 {
                    let distance = item.vm.position.y - 8.0f32;
                    item.vm.position.y = 24.0f32;
                    if distance >= 32.0f32 {
                        item.vm.primaryColor.set_alpha(0xff);
                    } else {
                        item.vm
                            .primaryColor
                            .set_alpha((255.0f32 * (distance / 32.0f32)) as u8);
                    }
                    if item.vm.activeSpriteIndex as i32 != item.spriteKind + 0x161 {
                        if !resourceOwner.is_null() {
                            let resource = (*resourceOwner).bulletAnm;
                            if !resource.is_null() {
                                (*resource)
                                    .SetSprite(&mut item.vm, item.spriteKind + 0x160);
                            }
                        }
                    }
                } else if item.vm.activeSpriteIndex as i32 != item.spriteKind + 0x158 {
                    if !resourceOwner.is_null() {
                        let resource = (*resourceOwner).bulletAnm;
                        if !resource.is_null() {
                            (*resource).SetSprite(&mut item.vm, item.spriteKind + 0x157);
                        }
                    }
                    item.vm.primaryColor.set_alpha(0xff);
                }

                if !manager.is_null() {
                    (*manager).Draw(&mut item.vm as *mut AnmVmView);
                }
            }
            1
        }
    }

    // ItemManager.cpp: ItemManagerView::OnUpdate (static callback)
    pub unsafe fn OnUpdate(manager: *mut ItemManagerView) -> i32 {
        let gate = crate::GameManager::g_GameManager as *mut crate::Main::FpsSampleGateView;
        if !gate.is_null() {
            let flags = (*gate).flags58;
            if ((flags | (flags >> 2)) & 1) != 0 || (flags & 0x400) != 0 {
                return 1;
            }
        }
        crate::ItemManagerUpdate::ItemManagerUpdateBody(manager)
    }

    // ItemManager.cpp: ItemManagerView::OnDraw (static callback)
    pub unsafe fn OnDraw(manager: *mut ItemManagerView) -> i32 {
        let gate = crate::GameManager::g_GameManager as *mut crate::Main::FpsSampleGateView;
        if !gate.is_null() && ((*gate).flags58 & 4) != 0 {
            return 1;
        }
        (*manager).Draw()
    }

    // ItemManager.cpp: ItemManagerView::ConvertPowerItems
    pub fn ConvertPowerItems(&mut self) -> i32 {
        unsafe {
            let this = self as *mut ItemManagerView;
            let items = (*this).items.as_mut_ptr();
            for index in 0..150usize {
                let item = &mut *items.add(index);
                if item.active == 0 {
                    continue;
                }
                let kind = item.kind;
                if kind != 1 && kind != 4 {
                    continue;
                }
                item.active = 0;
                let position = item.worldPosition;
                if kind == 1 {
                    (*this).Spawn(&position, 9, 0xffffffffu32, -1.5707964f32, 2.2f32);
                } else if kind == 4 {
                    (*this).Spawn(&position, 9, 0xffffffffu32, -1.5707964f32, 2.2f32);
                } else if kind == 10 || kind == 11 {
                    (*this).Spawn(&position, 5, 0xffffffffu32, -1.5707964f32, 2.2f32);
                } else {
                    continue;
                }
                let resourceOwner = g_EnemyPrimaryResourceOwner;
                if !resourceOwner.is_null() {
                    let resource = (*resourceOwner).bulletAnm;
                    if !resource.is_null() {
                        (*resource).CreateVmAtWorldVariant0(0x189, &position);
                    }
                }
            }
            0
        }
    }

    // ItemManager.cpp: ItemManagerView::Spawn (target 0x41BB00)
    pub fn Spawn(
        &mut self,
        position: *const AnmFloat3View,
        mut kind: i32,
        color: u32,
        angle: f32,
        magnitude: f32,
    ) -> i32 {
        unsafe {
            let this = self as *mut ItemManagerView;
            if kind != 8 {
                let mut item = ItemFindFreeNormalItem((*this).items.as_mut_ptr());
                if item.is_null() {
                    return 0;
                }

                (*item).active = 1;
                let location = &mut (*item).worldPosition as *mut AnmFloat3View;
                *location = *position;
                if (*location).x <= -192.0f32 {
                    (*location).x = -192.0f32;
                } else if (*location).x >= 192.0f32 {
                    (*location).x = 192.0f32;
                }
                (*item).velocity.FromAngleMagnitude(angle, magnitude);
                ItemResetSpawnMotion(item);

                let power = crate::GameScoreState::g_GameScoreState.power;
                if power >= 100 {
                    match kind {
                        10 | 11 => kind = 5,
                        1 | 4 => kind = 9,
                        _ => {}
                    }
                }

                // The previous slot contents determine whether to spawn the effect.
                if (*item).kind == 3 {
                    let resourceOwner = g_EnemyPrimaryResourceOwner;
                    if !resourceOwner.is_null() {
                        let resource = (*resourceOwner).bulletAnm;
                        if !resource.is_null() {
                            (*resource).CreateVmAtWorldVariant0(0x189, location);
                        }
                    }
                }
                (*item).kind = kind;
                (*item).spriteKind = kind;
                let resourceOwner = g_EnemyPrimaryResourceOwner;
                let resource = if resourceOwner.is_null() {
                    null_mut::<AnmLoadedView>()
                } else {
                    (*resourceOwner).bulletAnm
                };
                if !resource.is_null() {
                    if kind == 10 {
                        (*item).spriteKind = 1;
                        AnmVmStartScript(resource, &mut (*item).vm, 0x177);
                    } else if kind == 11 {
                        (*item).spriteKind = 4;
                        AnmVmStartScript(resource, &mut (*item).vm, 0x17a);
                    } else {
                        AnmVmStartScript(resource, &mut (*item).vm, kind + 0x176);
                    }
                }
                (*item).vm.primaryColor.value = color;
                return 0;
            }

            let cursor = (*this).delayedItemCursor;
            let item = (&mut (*this).items[150usize + cursor as usize]) as *mut ItemRecordView;
            let requests = (*this).delayedSpawnRequests.wrapping_add(1);
            (*this).delayedSpawnRequests = requests;
            if (*item).active == 0 {
                let delayFrames = if requests >= 1024 {
                    cursor % 32 + 16
                } else if requests >= 512 {
                    cursor % 16 + 8
                } else if requests >= 256 {
                    cursor % 8 + 4
                } else {
                    cursor % 4
                };
                (*item).delayFrames = delayFrames;
                (*item).kind = 8;
                (*item).spriteKind = 8;
                (*item).active = 5;
                (*item).worldPosition = *position;
                (*item).velocity.FromAngleMagnitude(angle, magnitude);
                ItemResetSpawnMotion(item);
            }
            (*this).delayedItemCursor = ((*this).delayedItemCursor + 1) % 2048;
            0
        }
    }
}

impl Drop for ItemManagerView {
    fn drop(&mut self) {
        unsafe {
            RemoveItemCallbackNode(self.updateCallbackNode);
            RemoveItemCallbackNode(self.drawCallbackNode);
            g_ItemManager = null_mut();
        }
    }
}

// ---------------------------------------------------------------------------
// Destructor callback cleanup
// ---------------------------------------------------------------------------

#[repr(C)]
pub struct ItemCriticalSectionView {
    pub storage: [u8; 0x18],
}

pub static mut g_ItemCallbackCriticalSection: CRITICAL_SECTION = CRITICAL_SECTION::new();
pub static mut g_ItemCallbackLockDepth: u8 = 0;

unsafe fn RemoveItemCallbackNode(node: *mut ChainElem) {
    let chain = g_Chain;
    if node.is_null() {
        return;
    }
    Platform::EnterCriticalSection(&mut g_ItemCallbackCriticalSection);
    g_ItemCallbackLockDepth = g_ItemCallbackLockDepth.wrapping_add(1);
    if !chain.is_null() {
        (*chain).UnregisterElem(node);
    }
    Platform::LeaveCriticalSection(&mut g_ItemCallbackCriticalSection);
    g_ItemCallbackLockDepth = g_ItemCallbackLockDepth.wrapping_sub(1);
}

// ItemManager.cpp: GameCreateItemManager
pub fn GameCreateItemManager() -> *mut ItemManagerView {
    unsafe {
        let manager =
            Box::into_raw(Box::<ItemManagerView>::new_uninit()) as *mut ItemManagerView;
        ItemManagerView::construct_at(manager);
        if ItemManagerRegisterCallbacks(manager) != 0 {
            if !manager.is_null() {
                drop(Box::from_raw(manager));
            }
            return null_mut();
        }
        manager
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn item_vector_size() {
        assert_eq!(size_of::<ItemVectorView>(), 0x0c);
    }

    #[cfg(target_pointer_width = "32")]
    #[test]
    fn item_record_and_manager_layout_sizes_match_native_32bit() {
        assert_eq!(size_of::<ItemRecordView>(), 0x3f0);
        assert_eq!(core::mem::offset_of!(ItemRecordView, worldPosition), 0x3ac);
        assert_eq!(core::mem::offset_of!(ItemRecordView, active), 0x3dc);
        assert_eq!(core::mem::offset_of!(ItemRecordView, kind), 0x3e0);
        assert_eq!(core::mem::offset_of!(ItemRecordView, spriteKind), 0x3e4);
        assert_eq!(core::mem::offset_of!(ItemRecordView, attractionSpeed), 0x3e8);
        assert_eq!(core::mem::offset_of!(ItemRecordView, delayFrames), 0x3ec);
        assert_eq!(
            core::mem::offset_of!(ItemManagerView, animatedItemCount),
            0x21ceb4
        );
        assert_eq!(
            core::mem::offset_of!(ItemManagerView, delayedItemCursor),
            0x21ceb8
        );
        assert_eq!(
            core::mem::offset_of!(ItemManagerView, delayedSpawnRequests),
            0x21cebc
        );
        assert_eq!(size_of::<ItemManagerView>(), 0x21cec0);
    }

    #[test]
    fn item_vector_angle_magnitude_matches_polar_projection() {
        let mut v = ItemVectorView::new();
        v.z = 5.0;
        v.FromAngleMagnitude(1.5707964f32, 2.0f32);
        assert!((v.x - 0.0).abs() < 1e-4);
        assert!((v.y - 2.0).abs() < 1e-4);
        assert_eq!(v.z, 5.0);
        let scaled = v * 2.0f32;
        assert!((scaled.y - 4.0).abs() < 1e-4);
    }

    #[test]
    fn game_score_faith_and_rank_clamp() {
        let mut state = GameScoreStateView::new();
        state.faith = 0;
        state.AddFaith(50000); // +5000
        assert_eq!(state.faith, 5000);
        state.AddFaith(10_000_000);
        assert_eq!(state.faith, 99999);
        state.DecayFaith(1_000_000);
        assert_eq!(state.faith, 5000);

        state.rank = 0;
        state.AddRank(2000);
        assert_eq!(state.rank, 0x400);
        state.AddRank(-5000);
        assert_eq!(state.rank, -0x400);
    }
}
