// Port of ReplayStageHelpers.cpp (ReplayFrameData ctor, ReplayAllocateFrameData,
// ReplayClearStageFrameData, ReplayAppendRecord).

use core::alloc::Layout;
use core::ffi::c_void;
use core::mem::size_of;
use core::ptr::{addr_of_mut, null_mut};

use crate::ReplayManager::{ReplayFrameData, ReplayListNode, ReplayManager, ReplayRecData};

impl ReplayFrameData {
    // ReplayFrameData::ReplayFrameData()
    //   memset(this, 0, sizeof(*this));
    //   recordEnd = records;
    //   fpsEnd = fpsSamples;
    //   link.value = this; link.next = link.previous = NULL;
    pub unsafe fn construct_at(this: *mut ReplayFrameData) {
        core::ptr::write_bytes(
            this as *mut u8,
            0,
            core::mem::size_of::<ReplayFrameData>(),
        );
        (*this).recordEnd = addr_of_mut!((*this).records) as *mut ReplayRecData;
        (*this).fpsEnd = addr_of_mut!((*this).fpsSamples) as *mut u8;
        (*this).link.value = this as *mut c_void;
        (*this).link.next = null_mut();
        (*this).link.previous = null_mut();
    }
}

// ReplayListNode *__stdcall ReplayAllocateFrameData(ReplayManager *manager, int stage)
// Target 42AA50. The frame allocation is 0x6284 bytes on the native target;
// pointer initialization follows the complete reset.
pub unsafe fn ReplayAllocateFrameData(
    manager: *mut ReplayManager,
    stage: i32,
) -> *mut ReplayListNode {
    let layout = Layout::new::<ReplayFrameData>();
    let data = std::alloc::alloc_zeroed(layout) as *mut ReplayFrameData;
    if data.is_null() {
        std::alloc::handle_alloc_error(layout);
    }
    ReplayFrameData::construct_at(data);

    let node: *mut ReplayListNode = addr_of_mut!((*data).link);
    let head: *mut ReplayListNode =
        addr_of_mut!((*manager).stageFrameLists[stage as usize]);
    let mut tail: *mut ReplayListNode = head;
    while !(*tail).next.is_null() {
        tail = (*tail).next;
    }
    if !(*tail).next.is_null() {
        (*node).next = (*tail).next;
        (*(*tail).next).previous = node;
    }
    (*tail).next = node;
    (*node).previous = tail;
    node
}

// void ReplayClearStageFrameData(ReplayManager *manager, int stage)
// Target 42AB20.
pub unsafe fn ReplayClearStageFrameData(manager: *mut ReplayManager, stage: i32) {
    let mut node: *mut ReplayListNode =
        (*manager).stageFrameLists[stage as usize].next;
    while !node.is_null() {
        let next: *mut ReplayListNode = (*node).next;
        let data = (*node).value as *mut ReplayFrameData;
        if !data.is_null() {
            let link = addr_of_mut!((*data).link);
            if !(*link).next.is_null() {
                (*(*link).next).previous = (*link).previous;
            }
            if !(*link).previous.is_null() {
                (*(*link).previous).next = (*link).next;
            }
            (*link).next = null_mut();
            (*link).previous = null_mut();
            std::alloc::dealloc(
                data as *mut u8,
                Layout::new::<ReplayFrameData>(),
            );
        }
        node = next;
    }
}

// int __stdcall ReplayAppendRecord(ReplayFrameData *frameData,
//     unsigned short input, unsigned short auxiliaryInput,
//     unsigned short inputFlags)
// Target 42A8A0 appends all three record words before advancing the cursor.
// The signed record count selects whether the caller allocates another block.
pub unsafe fn ReplayAppendRecord(
    frameData: *mut ReplayFrameData,
    input: u16,
    auxiliaryInput: u16,
    inputFlags: u16,
) -> i32 {
    let cursor = (*frameData).recordEnd;
    (*cursor).input = input;
    (*cursor).auxiliaryInput = auxiliaryInput;
    (*cursor).inputFlags = inputFlags;
    (*frameData).recordEnd = cursor.add(1);

    let records = addr_of_mut!((*frameData).records) as *mut ReplayRecData;
    let byteDiff = (*frameData).recordEnd as isize - records as isize;
    let recordCount = byteDiff / size_of::<ReplayRecData>() as isize;
    if recordCount >= 3600 {
        1
    } else {
        0
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ReplayManager::ReplayManager;
    use crate::Platform::g_PlatformTestLock;

    #[test]
    fn construct_frame_data_initializes_cursors_and_self_link() {
        let layout = Layout::new::<ReplayFrameData>();
        unsafe {
            let data = std::alloc::alloc_zeroed(layout) as *mut ReplayFrameData;
            assert!(!data.is_null());
            ReplayFrameData::construct_at(data);
            let records = addr_of_mut!((*data).records) as *mut ReplayRecData;
            let fps = addr_of_mut!((*data).fpsSamples) as *mut u8;
            assert_eq!((*data).recordEnd, records);
            assert_eq!((*data).fpsEnd, fps);
            assert_eq!((*data).link.value, data as *mut c_void);
            assert!((*data).link.next.is_null());
            assert!((*data).link.previous.is_null());
            std::alloc::dealloc(data as *mut u8, layout);
        }
    }

    #[test]
    fn append_record_writes_and_advances_cursor() {
        let layout = Layout::new::<ReplayFrameData>();
        unsafe {
            let data = std::alloc::alloc_zeroed(layout) as *mut ReplayFrameData;
            assert!(!data.is_null());
            ReplayFrameData::construct_at(data);
            let records = addr_of_mut!((*data).records) as *mut ReplayRecData;

            assert_eq!(ReplayAppendRecord(data, 0x0102, 0x0304, 0x0506), 0);
            assert_eq!((*data).recordEnd, records.add(1));
            assert_eq!((*records).input, 0x0102);
            assert_eq!((*records).auxiliaryInput, 0x0304);
            assert_eq!((*records).inputFlags, 0x0506);

            assert_eq!(ReplayAppendRecord(data, 0x1112, 0x1314, 0x1516), 0);
            assert_eq!((*data).recordEnd, records.add(2));
            assert_eq!((*(*data).recordEnd.sub(1)).input, 0x1112);
            std::alloc::dealloc(data as *mut u8, layout);
        }
    }

    #[test]
    fn append_record_reports_full_at_3600() {
        let layout = Layout::new::<ReplayFrameData>();
        unsafe {
            let data = std::alloc::alloc_zeroed(layout) as *mut ReplayFrameData;
            assert!(!data.is_null());
            ReplayFrameData::construct_at(data);
            let mut last = 0;
            for i in 0..3600u32 {
                last = ReplayAppendRecord(data, i as u16, 0, 0);
                if i < 3599 {
                    assert_eq!(last, 0);
                }
            }
            assert_eq!(last, 1);
            std::alloc::dealloc(data as *mut u8, layout);
        }
    }

    #[test]
    fn allocate_and_clear_stage_frame_data() {
        let _guard = g_PlatformTestLock
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        unsafe {
            let mut manager = ReplayManager::zeroed();
            let manager_ptr = &mut manager as *mut ReplayManager;
            let node0 = ReplayAllocateFrameData(manager_ptr, 2);
            let node1 = ReplayAllocateFrameData(manager_ptr, 2);
            assert!(!node0.is_null());
            assert!(!node1.is_null());
            assert_eq!(manager.stageFrameLists[2].next, node0);
            assert_eq!((*node0).next, node1);
            assert_eq!((*node1).previous, node0);
            assert_eq!((*node1).next, core::ptr::null_mut());

            // Frame payload is initialized with self link and cursors.
            let data1 = (*node1).value as *mut ReplayFrameData;
            assert_eq!((*data1).link.value, data1 as *mut c_void);
            assert_eq!(
                (*data1).recordEnd,
                addr_of_mut!((*data1).records) as *mut ReplayRecData
            );

            ReplayClearStageFrameData(manager_ptr, 2);
            assert!(manager.stageFrameLists[2].next.is_null());
        }
    }

    #[test]
    fn allocate_append_then_clear() {
        let _guard = g_PlatformTestLock
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        unsafe {
            let mut manager = ReplayManager::zeroed();
            let manager_ptr = &mut manager as *mut ReplayManager;
            let node = ReplayAllocateFrameData(manager_ptr, 0);
            let data = (*node).value as *mut ReplayFrameData;
            ReplayAppendRecord(data, 1, 2, 3);
            ReplayClearStageFrameData(manager_ptr, 0);
            assert!(manager.stageFrameLists[0].next.is_null());
        }
    }
}
