// Port of Chain.hpp + Chain.cpp (namespace th10; types live at module level).
//
// Layout note: ListNode overlays each ChainElem's {self, next, prev} fields at
// offset 0x14 (node = &elem->self). After linking, `next`/`prev` therefore hold
// ListNode pointers (elem + 0x14), not raw ChainElem pointers; `self_` holds
// the element's own address. The C++ header types them as ChainElem* and
// reinterpret_casts; the port types them as *mut ListNode directly.

use core::ffi::c_void;
use core::ptr::null_mut;

use crate::Platform::{self, CRITICAL_SECTION};

// typedef int (__fastcall *ChainCallback)(void *arg);
pub type ChainCallback = Option<unsafe extern "C" fn(arg: *mut c_void) -> i32>;

// offsetof(ChainElem, self) — the embedded ListNode's base offset
// (0x14 on the original 32-bit target, 0x20 on 64-bit test hosts).
const CHAIN_ELEM_NODE_OFFSET: usize = core::mem::offset_of!(ChainElem, self_);

#[repr(C)]
pub struct ChainElem {
    pub prio: i32,
    // C++ union { unsigned int flags; struct { heapAllocated:1; pendingRemoval:1; otherFlags:30; } };
    // Bit 1 is named pendingRemoval in the maintained source; the frame
    // dispatchers use it to gate callback execution.
    pub flags: u32,
    pub callback: ChainCallback, // +0x08
    pub addedCallback: ChainCallback, // +0x0C
    pub deletedCallback: ChainCallback, // +0x10
    pub self_: *mut ChainElem, // +0x14; C++ name: self (keyword in Rust)
    pub next: *mut ListNode, // +0x18
    pub prev: *mut ListNode, // +0x1C
    pub arg: *mut c_void, // +0x20
}

impl ChainElem {
    // Mirrors the C++ default constructor in place: preserves the existing
    // flag word except bit 0, clears callbacks/prio, publishes the self link
    // and nulls the list links.
    pub fn construct_at(this: *mut ChainElem) {
        unsafe {
            (*this).prio = 0;
            (*this).flags &= !1u32;
            (*this).callback = None;
            (*this).addedCallback = None;
            (*this).deletedCallback = None;
            (*this).self_ = this;
            (*this).next = null_mut();
            (*this).prev = null_mut();
        }
    }

    // The ListNode embedded at &elem->self. wrapping_add is safe and has the
    // same address arithmetic as the original's pointer math.
    pub fn node(elem: *mut ChainElem) -> *mut ListNode {
        (elem as *mut u8).wrapping_add(CHAIN_ELEM_NODE_OFFSET) as *mut ListNode
    }

    pub fn heapAllocated(&self) -> bool {
        (self.flags & 1) != 0
    }

    pub fn set_heapAllocated(&mut self, value: bool) {
        if value {
            self.flags |= 1;
        } else {
            self.flags &= !1u32;
        }
    }

    pub fn pendingRemoval(&self) -> bool {
        (self.flags & 2) != 0
    }

    pub fn set_pendingRemoval(&mut self, value: bool) {
        if value {
            self.flags |= 2;
        } else {
            self.flags &= !2u32;
        }
    }
}

impl Drop for ChainElem {
    fn drop(&mut self) {
        self.callback = None;
        self.addedCallback = None;
        self.deletedCallback = None;
    }
}

#[repr(C)]
pub struct ListNode {
    pub elem: *mut ChainElem,
    pub next: *mut ListNode,
    pub prev: *mut ListNode,
}

#[repr(C)]
pub struct Chain {
    pub calcHead: ChainElem,
    pub drawHead: ChainElem,
}

impl Chain {
    // The C++ constructor is empty; the web port zeroes both sentinels and
    // publishes their self links so the list invariants hold from the start.
    pub fn new() -> Self {
        let mut chain = Chain {
            calcHead: ChainElem {
                prio: 0,
                flags: 0,
                callback: None,
                addedCallback: None,
                deletedCallback: None,
                self_: null_mut(),
                next: null_mut(),
                prev: null_mut(),
                arg: null_mut(),
            },
            drawHead: ChainElem {
                prio: 0,
                flags: 0,
                callback: None,
                addedCallback: None,
                deletedCallback: None,
                self_: null_mut(),
                next: null_mut(),
                prev: null_mut(),
                arg: null_mut(),
            },
        };
        unsafe {
            ChainElem::construct_at(core::ptr::addr_of_mut!(chain.calcHead));
            ChainElem::construct_at(core::ptr::addr_of_mut!(chain.drawHead));
        }
        chain
    }

    // ListNode *CalcList() { return reinterpret_cast<ListNode *>(&calcHead.self); }
    pub fn CalcList(&mut self) -> *mut ListNode {
        ChainElem::node(&mut self.calcHead)
    }

    pub fn DrawList(&mut self) -> *mut ListNode {
        ChainElem::node(&mut self.drawHead)
    }

    // static ChainElem *Chain::AllocElem(ChainCallback callback)
    pub fn AllocElem(callback: ChainCallback) -> *mut ChainElem {
        let elem: *mut ChainElem = Box::into_raw(Box::new(ChainElem {
            prio: 0,
            flags: 0,
            callback: None,
            addedCallback: None,
            deletedCallback: None,
            self_: null_mut(),
            next: null_mut(),
            prev: null_mut(),
            arg: null_mut(),
        }));
        unsafe {
            ChainElem::construct_at(elem);
            // Publish heap ownership before binding the callback.
            (*elem).flags |= 1u32;
            (*elem).callback = callback;
        }
        elem
    }

    // int Chain::AddToCalcChain(ChainElem *elem, i32 prio)
    pub unsafe fn AddToCalcChain(&mut self, elem: *mut ChainElem, prio: i32) -> i32 {
        let mut result: i32 = 0;
        if let Some(added) = (*elem).addedCallback {
            result = added((*elem).arg);
            (*elem).addedCallback = None;
        }
        let supervisor = core::ptr::addr_of_mut!(crate::Main::g_MainSupervisorView);
        Platform::EnterCriticalSection(&mut (*supervisor).criticalSections[0]);
        (*supervisor).criticalSectionLockCounts[0] =
            (*supervisor).criticalSectionLockCounts[0].wrapping_add(1);
        {
            (*elem).prio = prio;
            let mut cur: *mut ListNode = self.CalcList();
            while !(*cur).next.is_null() {
                let next_elem = (*(*cur).next).elem;
                if !next_elem.is_null() && (*next_elem).prio >= prio {
                    break;
                }
                cur = (*cur).next;
            }
            let node = ChainElem::node(elem);
            if !(*cur).next.is_null() {
                (*node).next = (*cur).next;
                (*(*cur).next).prev = node;
            }
            (*cur).next = node;
            (*node).prev = cur;
        }
        Platform::LeaveCriticalSection(&mut (*supervisor).criticalSections[0]);
        (*supervisor).criticalSectionLockCounts[0] =
            (*supervisor).criticalSectionLockCounts[0].wrapping_sub(1);
        result
    }

    pub unsafe fn AddToDrawChain(&mut self, elem: *mut ChainElem, prio: i32) -> i32 {
        let mut result: i32 = 0;
        if let Some(added) = (*elem).addedCallback {
            result = added((*elem).arg);
            (*elem).addedCallback = None;
        }
        let supervisor = core::ptr::addr_of_mut!(crate::Main::g_MainSupervisorView);
        Platform::EnterCriticalSection(&mut (*supervisor).criticalSections[0]);
        (*supervisor).criticalSectionLockCounts[0] =
            (*supervisor).criticalSectionLockCounts[0].wrapping_add(1);
        {
            (*elem).prio = prio;
            let mut cur: *mut ListNode = self.DrawList();
            while !(*cur).next.is_null() {
                let next_elem = (*(*cur).next).elem;
                if !next_elem.is_null() && (*next_elem).prio >= prio {
                    break;
                }
                cur = (*cur).next;
            }
            let node = ChainElem::node(elem);
            if !(*cur).next.is_null() {
                (*node).next = (*cur).next;
                (*(*cur).next).prev = node;
            }
            (*cur).next = node;
            (*node).prev = cur;
        }
        Platform::LeaveCriticalSection(&mut (*supervisor).criticalSections[0]);
        (*supervisor).criticalSectionLockCounts[0] =
            (*supervisor).criticalSectionLockCounts[0].wrapping_sub(1);
        result
    }

    // void Chain::UnregisterElem(ChainElem *elem)
    pub unsafe fn UnregisterElem(&mut self, elem: *mut ChainElem) {
        if elem.is_null() {
            return;
        }
        let mut node: *mut ListNode = self.CalcList();
        let mut found: *mut ListNode = null_mut();
        while !node.is_null() {
            if (*node).elem == elem {
                found = node;
                break;
            }
            node = (*node).next;
        }
        if found.is_null() {
            node = self.DrawList();
            while !node.is_null() {
                if (*node).elem == elem {
                    found = node;
                    break;
                }
                node = (*node).next;
            }
        }
        if found.is_null() {
            return;
        }

        let prev: *mut ListNode = (*found).prev;
        if prev.is_null() {
            return;
        }
        let next: *mut ListNode = (*found).next;
        if !next.is_null() {
            (*next).prev = prev;
        }
        let prev2: *mut ListNode = (*found).prev;
        if !prev2.is_null() {
            (*prev2).next = (*found).next;
        }
        (*found).next = null_mut();
        (*found).prev = null_mut();
        (*elem).callback = None;
        if (*elem).flags & 1 != 0 {
            (*elem).callback = None;
            (*elem).addedCallback = None;
            (*elem).deletedCallback = None;
            drop(Box::from_raw(elem));
        }
    }

    // static void Chain::RemoveAllFromList(u8 *listBase, Chain *chain)
    pub unsafe fn RemoveAllFromList(listBase: *mut u8, chain: *mut Chain) {
        let mut node: *mut ListNode = *(listBase.add(0x18) as *mut *mut ListNode);
        while !node.is_null() {
            let elem: *mut ChainElem = (*node).elem;
            let next: *mut ListNode = (*node).next;
            if !elem.is_null() {
                Platform::EnterCriticalSection(&mut g_CriticalSections[0]);
                g_ChainNestCounter = g_ChainNestCounter.wrapping_add(1);
                (*chain).UnregisterElem(elem);
                Platform::LeaveCriticalSection(&mut g_CriticalSections[0]);
                g_ChainNestCounter = g_ChainNestCounter.wrapping_sub(1);
            }
            node = next;
        }
    }

    // static ChainElem *Chain::RegisterCalc(void *arg, i32 prio, ChainCallback callback)
    pub unsafe fn RegisterCalc(
        arg: *mut c_void,
        prio: i32,
        callback: ChainCallback,
    ) -> *mut ChainElem {
        let elem = Chain::AllocElem(callback);
        (*elem).arg = arg;
        (*elem).flags |= 2;
        (*g_Chain).AddToCalcChain(elem, prio);
        elem
    }

    pub unsafe fn RegisterDraw(
        arg: *mut c_void,
        prio: i32,
        callback: ChainCallback,
    ) -> *mut ChainElem {
        let elem = Chain::AllocElem(callback);
        (*elem).arg = arg;
        (*elem).flags |= 2;
        (*g_Chain).AddToDrawChain(elem, prio);
        elem
    }
}

impl Drop for Chain {
    fn drop(&mut self) {
        // The original destructor first calls g_MainSupervisorView.modeWorker.Stop();
        // ScriptViewerWorkerView::Stop() is not ported yet, so the call is
        // intentionally skipped here (TODO: restore with ScriptViewerWorker.cpp).
        unsafe {
            let calc = core::ptr::addr_of_mut!(self.calcHead) as *mut u8;
            let draw = core::ptr::addr_of_mut!(self.drawHead) as *mut u8;
            Chain::RemoveAllFromList(calc, self);
            Chain::RemoveAllFromList(draw, self);
        }
    }
}

// Original globals live in ProductData.asm.
pub static mut g_Chain: *mut Chain = null_mut();
pub static mut g_CriticalSections: [CRITICAL_SECTION; 7] = [CRITICAL_SECTION::new(); 7];
pub static mut g_ChainNestCounter: u8 = 0;

// TH10 frame dispatchers. Both entries take the chain owner as a void pointer
// and run their list under the supervisor's first critical section.
pub unsafe fn MainRunCalcChain(owner: *mut c_void) -> i32 {
    let chain = owner as *mut Chain;
    let supervisor = core::ptr::addr_of_mut!(crate::Main::g_MainSupervisorView);
    Platform::EnterCriticalSection(&mut (*supervisor).criticalSections[0]);
    (*supervisor).criticalSectionLockCounts[0] = (*supervisor).criticalSectionLockCounts[0].wrapping_add(1);

    let mut updatedCount: i32 = 0;
    'restart: loop {
        updatedCount = 0;
        let mut node: *mut ListNode = (*(*chain).CalcList()).next;
        'outer: while !node.is_null() {
            let next: *mut ListNode = (*node).next;
            let elem: *mut ChainElem = (*node).elem;
            if !elem.is_null() {
                let callback = (*elem).callback;
                if callback.is_some() {
                    'execute_again: loop {
                        if (*elem).flags & 2 != 0 {
                            Platform::LeaveCriticalSection(&mut (*supervisor).criticalSections[0]);
                            (*supervisor).criticalSectionLockCounts[0] = (*supervisor)
                                .criticalSectionLockCounts[0]
                                .wrapping_sub(1);
                            let result = callback.unwrap_unchecked()((*elem).arg);
                            Platform::EnterCriticalSection(&mut (*supervisor).criticalSections[0]);
                            (*supervisor).criticalSectionLockCounts[0] = (*supervisor)
                                .criticalSectionLockCounts[0]
                                .wrapping_add(1);
                            match result {
                                0 => {
                                    (*chain).UnregisterElem(elem);
                                    updatedCount = updatedCount.wrapping_add(1);
                                    node = next;
                                    continue 'outer;
                                }
                                2 => {
                                    continue 'execute_again;
                                }
                                4 => {
                                    updatedCount = 0;
                                    break 'outer;
                                }
                                3 => {
                                    updatedCount = 1;
                                    break 'outer;
                                }
                                5 => {
                                    updatedCount = -1;
                                    break 'outer;
                                }
                                6 => {
                                    continue 'restart;
                                }
                                7 => {
                                    if let Some(deleted) = (*elem).deletedCallback {
                                        deleted((*elem).arg);
                                    }
                                    // Fall through the switch to ++updatedCount.
                                }
                                _ => {}
                            }
                        }
                        updatedCount = updatedCount.wrapping_add(1);
                        break;
                    }
                }
            }
            node = next;
        }
        break;
    }

    Platform::LeaveCriticalSection(&mut (*supervisor).criticalSections[0]);
    (*supervisor).criticalSectionLockCounts[0] = (*supervisor).criticalSectionLockCounts[0].wrapping_sub(1);
    updatedCount
}

pub unsafe fn MainRunDrawChain(owner: *mut c_void) -> i32 {
    let chain = owner as *mut Chain;
    let supervisor = core::ptr::addr_of_mut!(crate::Main::g_MainSupervisorView);
    Platform::EnterCriticalSection(&mut (*supervisor).criticalSections[0]);
    (*supervisor).criticalSectionLockCounts[0] = (*supervisor).criticalSectionLockCounts[0].wrapping_add(1);

    // The draw dispatcher has no restart case, so the loop body is flat.
    let mut updatedCount: i32 = 0;
    {
        let mut node: *mut ListNode = (*(*chain).DrawList()).next;
        'outer: while !node.is_null() {
            let next: *mut ListNode = (*node).next;
            let elem: *mut ChainElem = (*node).elem;
            if !elem.is_null() {
                let callback = (*elem).callback;
                if callback.is_some() {
                    'execute_again: loop {
                        if (*elem).flags & 2 != 0 {
                            Platform::LeaveCriticalSection(&mut (*supervisor).criticalSections[0]);
                            (*supervisor).criticalSectionLockCounts[0] = (*supervisor)
                                .criticalSectionLockCounts[0]
                                .wrapping_sub(1);
                            let result = callback.unwrap_unchecked()((*elem).arg);
                            Platform::EnterCriticalSection(&mut (*supervisor).criticalSections[0]);
                            (*supervisor).criticalSectionLockCounts[0] = (*supervisor)
                                .criticalSectionLockCounts[0]
                                .wrapping_add(1);
                            match result {
                                0 => {
                                    (*chain).UnregisterElem(elem);
                                }
                                2 => {
                                    continue 'execute_again;
                                }
                                4 => {
                                    updatedCount = 0;
                                    break 'outer;
                                }
                                3 => {
                                    updatedCount = 1;
                                    break 'outer;
                                }
                                5 => {
                                    updatedCount = -1;
                                    break 'outer;
                                }
                                _ => {}
                            }
                        }
                        updatedCount = updatedCount.wrapping_add(1);
                        break;
                    }
                }
            }
            node = next;
        }
    }

    Platform::LeaveCriticalSection(&mut (*supervisor).criticalSections[0]);
    (*supervisor).criticalSectionLockCounts[0] = (*supervisor).criticalSectionLockCounts[0].wrapping_sub(1);
    updatedCount
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Platform::g_PlatformTestLock;

    static mut TEST_CALL_COUNT: i32 = 0;

    unsafe extern "C" fn counting_callback(_arg: *mut c_void) -> i32 {
        TEST_CALL_COUNT += 1;
        1
    }

    unsafe extern "C" fn unregister_callback(_arg: *mut c_void) -> i32 {
        TEST_CALL_COUNT += 1;
        0
    }

    unsafe extern "C" fn repeat_once_callback(_arg: *mut c_void) -> i32 {
        TEST_CALL_COUNT += 1;
        if TEST_CALL_COUNT < 2 {
            2
        } else {
            1
        }
    }

    fn walk_calc_prios(chain: &mut Chain) -> Vec<i32> {
        let mut prios = Vec::new();
        unsafe {
            let mut node = (*chain.CalcList()).next;
            while !node.is_null() {
                let elem = (*node).elem;
                if !elem.is_null() {
                    prios.push((*elem).prio);
                }
                node = (*node).next;
            }
        }
        prios
    }

    #[test]
    fn chain_registration_order_and_run() {
        let _guard = g_PlatformTestLock
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        unsafe {
            TEST_CALL_COUNT = 0;
            let previous_chain = g_Chain;
            let chain = Box::into_raw(Box::new(Chain::new()));
            g_Chain = chain;

            Chain::RegisterCalc(null_mut(), 5, Some(counting_callback));
            Chain::RegisterCalc(null_mut(), 1, Some(counting_callback));
            Chain::RegisterCalc(null_mut(), 3, Some(counting_callback));

            let prios = walk_calc_prios(&mut *chain);
            assert_eq!(prios, vec![1, 3, 5]);

            assert_eq!(MainRunCalcChain(chain as *mut c_void), 3);
            assert_eq!(TEST_CALL_COUNT, 3);
            assert_eq!(
                crate::Main::g_MainSupervisorView.criticalSectionLockCounts[0],
                0
            );

            // Dropping the chain removes and frees the remaining elements.
            drop(Box::from_raw(chain));
            g_Chain = previous_chain;
            TEST_CALL_COUNT = 0;
        }
    }

    #[test]
    fn chain_unregister_during_run() {
        let _guard = g_PlatformTestLock
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        unsafe {
            TEST_CALL_COUNT = 0;
            let previous_chain = g_Chain;
            let chain = Box::into_raw(Box::new(Chain::new()));
            g_Chain = chain;

            Chain::RegisterCalc(null_mut(), 1, Some(unregister_callback));
            Chain::RegisterCalc(null_mut(), 2, Some(counting_callback));

            assert_eq!(MainRunCalcChain(chain as *mut c_void), 2);
            assert_eq!(TEST_CALL_COUNT, 2);

            // The first element was unregistered and freed during the run.
            let prios = walk_calc_prios(&mut *chain);
            assert_eq!(prios, vec![2]);

            drop(Box::from_raw(chain));
            g_Chain = previous_chain;
            TEST_CALL_COUNT = 0;
        }
    }

    #[test]
    fn chain_repeat_result_two() {
        let _guard = g_PlatformTestLock
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        unsafe {
            TEST_CALL_COUNT = 0;
            let previous_chain = g_Chain;
            let chain = Box::into_raw(Box::new(Chain::new()));
            g_Chain = chain;

            Chain::RegisterCalc(null_mut(), 1, Some(repeat_once_callback));
            assert_eq!(MainRunCalcChain(chain as *mut c_void), 1);
            assert_eq!(TEST_CALL_COUNT, 2);

            drop(Box::from_raw(chain));
            g_Chain = previous_chain;
            TEST_CALL_COUNT = 0;
        }
    }

    #[test]
    fn chain_draw_run_and_layout() {
        let _guard = g_PlatformTestLock
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        unsafe {
            TEST_CALL_COUNT = 0;
            let previous_chain = g_Chain;
            let chain = Box::into_raw(Box::new(Chain::new()));
            g_Chain = chain;

            Chain::RegisterDraw(null_mut(), 4, Some(counting_callback));
            assert_eq!(MainRunDrawChain(chain as *mut c_void), 1);
            assert_eq!(TEST_CALL_COUNT, 1);

            drop(Box::from_raw(chain));
            g_Chain = previous_chain;
            TEST_CALL_COUNT = 0;
        }

        #[cfg(target_pointer_width = "32")]
        {
            assert_eq!(core::mem::size_of::<ChainElem>(), 0x24);
            assert_eq!(core::mem::offset_of!(ChainElem, callback), 0x08);
            assert_eq!(core::mem::offset_of!(ChainElem, addedCallback), 0x0c);
            assert_eq!(core::mem::offset_of!(ChainElem, deletedCallback), 0x10);
            assert_eq!(core::mem::offset_of!(ChainElem, self_), 0x14);
            assert_eq!(core::mem::size_of::<Chain>(), 0x48);
        }
        #[cfg(target_pointer_width = "64")]
        {
            assert_eq!(core::mem::offset_of!(ChainElem, callback), 0x08);
            assert_eq!(core::mem::offset_of!(ChainElem, addedCallback), 0x10);
            assert_eq!(core::mem::offset_of!(ChainElem, deletedCallback), 0x18);
            assert_eq!(core::mem::offset_of!(ChainElem, self_), 0x20);
        }
    }
}
