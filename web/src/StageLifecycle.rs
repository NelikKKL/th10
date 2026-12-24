// Port of StageLifecycle.cpp.

use core::alloc::Layout;
use core::ffi::c_void;
use core::mem::MaybeUninit;
use core::ptr::null_mut;

use crate::AnmManager::{AnmFloat3View, AnmLoadedView, AnmRenderManagerView, AnmVmView};
use crate::Chain::{Chain, ChainElem};
use crate::FileSystem;
use crate::StageCameraDefaults::g_StagePublishedCamera;
use crate::StageScript::{
    StageCameraStateView, StageDataHeaderView, StageInstanceView, StageInstructionView,
    StageObjectView, StageScriptView,
};

// Target storage aliases, not storage definitions or whole-product closure.
// 0x4776E8 / 0x4776E4 (GameAnimationSlots / GameMenu view elsewhere).
pub static mut g_StagePrimary: *mut StageScriptView = null_mut();
pub static mut g_StageSecondary: *mut StageScriptView = null_mut();

// extern char g_StageFilePath[]; // 0x497C38, capacity unproved.
// Ending.cpp and Gui.cpp also build paths through this shared buffer; 260
// bytes (MAX_PATH) is the placeholder capacity until those call sites are
// consolidated.
pub static mut g_StageFilePath: [u8; crate::Platform::MAX_PATH] = [0; crate::Platform::MAX_PATH];

// Original Shift-JIS bytes from StageLifecycle.cpp (kept as raw bytes so the
// log buffer never goes through a lossy UTF-8 conversion).
const STAGE_TEXT_LOAD_LOG: &[u8] =
    b"\x83\x58\x83\x65\x81\x5b\x83\x57\x83\x66\x81\x5b\x83\x5e\x82\xaa\x8c\xa9\x82\xc2\x82\xa9\x82\xe8\x82\xdc\x82\xb9\x82\xf1\x81\x42\x83\x66\x81\x5b\x83\x5e\x82\xaa\x89\xf3\x82\xea\x82\xc4\x82\xa2\x82\xdc\x82\xb7\r\n";
const STAGE_TEXT_LOAD_FATAL: &[u8] =
    b"\x83\x58\x83\x65\x81\x5b\x83\x57\x83\x66\x81\x5b\x83\x5e\x82\xaa\x93\xc7\x82\xdd\x8d\x9e\x82\xdf\x82\xdc\x82\xb9\x82\xf1\x81\x42\x83\x66\x81\x5b\x83\x5e\x82\xaa\x89\xf3\x82\xea\x82\xc4\x82\xa2\x82\xdc\x82\xb7\r\n";

// ---------------------------------------------------------------------------
// Temporary bridge for AnmManager.cpp's PreloadAnm, which is not ported into
// AnmManager.rs yet (ReleaseAnm/FlushVertexBuffer/DrawLayer are present there).
// An inherent stub in BulletManager.rs currently takes precedence; this trait
// is the fallback if that stub is consolidated away first.
// ---------------------------------------------------------------------------

trait AnmRenderManagerStageLifecycleStub {
    fn PreloadAnm(&mut self, index: i32, path: &str) -> *mut AnmLoadedView;
}

impl AnmRenderManagerStageLifecycleStub for AnmRenderManagerView {
    fn PreloadAnm(&mut self, index: i32, path: &str) -> *mut AnmLoadedView {
        let _ = (index, path);
        todo!("AnmManager.cpp: AnmRenderManagerView::PreloadAnm not ported yet")
    }
}

// th10::g_GameErrorContext.Log/Fatal with raw Shift-JIS bytes (the ported
// GameErrorContext::Log takes &str, so the bytes are appended directly to the
// public buffer with the same 0x1fff capacity test).
unsafe fn StageErrorLogBytes(bytes: &[u8]) {
    let context = core::ptr::addr_of_mut!(crate::GameErrorContext::g_GameErrorContext);
    let tmpBufferSize = bytes.len();
    if (*context).m_BufferEnd + tmpBufferSize < 0x1fff {
        if (*context).m_Buffer.len() < (*context).m_BufferEnd {
            (*context).m_Buffer.resize((*context).m_BufferEnd, 0);
        }
        (*context).m_Buffer.extend_from_slice(bytes);
        (*context).m_BufferEnd += tmpBufferSize;
    }
}

unsafe fn StageErrorFatalBytes(bytes: &[u8]) {
    StageErrorLogBytes(bytes);
    let context = core::ptr::addr_of_mut!(crate::GameErrorContext::g_GameErrorContext);
    (*context).m_Fatal = 1;
}

// g_StageFilePath[0] = '\0'; strcat(g_StageFilePath, path);
fn StagePublishFilePath(path: &str) {
    let bytes = path.as_bytes();
    unsafe {
        let capacity = g_StageFilePath.len();
        let length = bytes.len().min(capacity - 1);
        g_StageFilePath[..length].copy_from_slice(&bytes[..length]);
        g_StageFilePath[length] = 0;
    }
}

// Target 0x402160/188: member constructors precede the whole-object clear.
// The eleven embedded VMs remain real members with reverse destruction order.
impl StageScriptView {
    pub fn new() -> Self {
        let mut stage: StageScriptView =
            unsafe { MaybeUninit::<StageScriptView>::zeroed().assume_init() };
        stage.lifecycleFlags |= 2u32;
        stage
    }

    // Target 0x403850/308: original cached file is kept separate from the
    // mutable copy whose object offsets become pointers. Target omits
    // allocation/count/path bounds checks; this is fidelity to the original,
    // not a safety guarantee.
    pub fn LoadData(&mut self, path: &str) -> i32 {
        let this = self as *mut StageScriptView;
        unsafe {
            if (*this).originalData.is_null() {
                StagePublishFilePath(path);
                let mut size: i32 = 0;
                let opened = FileSystem::OpenFile(path, Some(&mut size), 0);
                (*this).originalDataSize = size;
                match opened {
                    None => return -1,
                    Some(mut data) => {
                        // C++ keeps originalDataSize from OpenFile and copies
                        // exactly that many bytes on later loads.
                        let length = if size > 0 { size as usize } else { 0 };
                        if data.len() < length {
                            data.resize(length, 0);
                        } else {
                            data.truncate(length);
                        }
                        let mut boxed = data.into_boxed_slice();
                        let pointer = boxed.as_mut_ptr();
                        let _ = Box::into_raw(boxed);
                        (*this).originalData = pointer;
                    }
                }
            }

            let originalSize = (*this).originalDataSize;
            let copySize = if originalSize > 0 {
                originalSize as usize
            } else {
                0
            };
            let mut copy = vec![0u8; copySize];
            if copySize != 0 {
                copy.copy_from_slice(core::slice::from_raw_parts(
                    (*this).originalData,
                    copySize,
                ));
            }
            let mut boxedCopy = copy.into_boxed_slice();
            let copyPointer = boxedCopy.as_mut_ptr();
            let _ = Box::into_raw(boxedCopy);
            (*this).data = copyPointer as *mut StageDataHeaderView;

            let data = (*this).data;
            let anmPathPointer = (*data).anmPath.as_ptr();
            let mut anmPathLength = 0usize;
            while anmPathLength < 0x80 && *anmPathPointer.add(anmPathLength) != 0 {
                anmPathLength += 1;
            }
            let anmPathBytes = core::slice::from_raw_parts(anmPathPointer, anmPathLength);
            let anmPath = core::str::from_utf8(anmPathBytes).unwrap_or("");

            let manager = crate::AnmManager::g_AnmRenderManagerView;
            let loaded = if manager.is_null() {
                null_mut()
            } else {
                (*manager).PreloadAnm(((*this).unknown2A30 & 1) + 4, anmPath)
            };
            (*this).anm = loaded;
            if loaded.is_null() {
                StageErrorLogBytes(STAGE_TEXT_LOAD_LOG);
                return -1;
            }

            (*this).objects = data.add(1) as *mut *mut StageObjectView;
            (*this).instances = (data as *mut u8)
                .wrapping_add((*data).instancesOffset as usize)
                as *mut StageInstanceView;
            (*this).scriptBase =
                (data as *mut u8).wrapping_add((*data).scriptOffset as usize);
            let objectCount = (*data).objectCount;
            let objects = (*this).objects;
            for i in 0..objectCount {
                let slot = objects.wrapping_offset(i as isize);
                let offset = *slot as usize;
                *slot = (data as *mut u8).wrapping_add(offset) as *mut StageObjectView;
            }

            let vmCount = (*data).objectVmCount as isize as usize;
            let vmBytes = vmCount.wrapping_mul(core::mem::size_of::<AnmVmView>());
            if vmBytes == 0 {
                (*this).objectVms = null_mut();
            } else {
                let layout =
                    Layout::from_size_align(vmBytes, core::mem::align_of::<AnmVmView>())
                        .unwrap();
                let pointer = std::alloc::alloc_zeroed(layout);
                (*this).objectVms = pointer as *mut AnmVmView;
            }
        }
        0
    }

    // Target 0x402230/522: EAX receiver, ECX path, stack priority offset/RET4.
    pub fn Initialize(&mut self, path: &str, priorityOffset: i32) -> i32 {
        let this = self as *mut StageScriptView;
        unsafe {
            if priorityOffset == 0 {
                g_StagePrimary = this;
            } else {
                g_StageSecondary = this;
            }
            (*this).unknown2A30 = crate::ReplayHeaderStamp::g_GameStartupMode;
            if (*this).LoadData(path) != 0 {
                StageErrorFatalBytes(STAGE_TEXT_LOAD_FATAL);
                return -1;
            }
            (*this).camera = g_StagePublishedCamera;
            (*this).camera.position = AnmFloat3View::from_xyz(0.0f32, 0.0f32, -600.0f32);
            (*this).camera.direction = AnmFloat3View::from_xyz(0.0f32, 300.0f32, 600.0f32);
            (*this).camera.up = AnmFloat3View::from_xyz(0.0f32, 1.0f32, 0.0f32);
            (*this).camera.rockingOffset = AnmFloat3View::from_xyz(0.0f32, 0.0f32, 0.0f32);
            (*this).cullDistanceSquared = 9610000.0f32;

            let chain = crate::Chain::g_Chain;
            let element = Chain::AllocElem(Some(StageUpdateCallback));
            (*element).arg = this as *mut c_void;
            (*element).flags &= !2u32;
            if !chain.is_null() {
                (*chain).AddToCalcChain(element, priorityOffset + 12);
            }
            (*this).updateChain = element;

            let element = Chain::AllocElem(Some(crate::StageDraw::StageDrawEarlyCallback));
            (*element).flags &= !2u32;
            (*element).arg = this as *mut c_void;
            if !chain.is_null() {
                (*chain).AddToDrawChain(element, priorityOffset + 7);
            }
            (*this).earlyDrawChain = element;

            let element = Chain::AllocElem(Some(crate::StageDraw::StageDrawLateCallback));
            (*element).arg = this as *mut c_void;
            (*element).flags &= !2u32;
            if !chain.is_null() {
                (*chain).AddToDrawChain(element, priorityOffset + 10);
            }
            (*this).lateDrawChain = element;

            (*this).frame = 0;
            (*this).scriptTimer.SetCurrent(0);
            (*this).flags |= 1u32;
            (*this).directionInterpolation.duration = 0;
            (*this).positionInterpolation.duration = 0;
        }
        0
    }
}

unsafe fn StageRemoveChain(element: *mut ChainElem) {
    let chain = crate::Chain::g_Chain;
    if !element.is_null() && !chain.is_null() {
        let supervisor = core::ptr::addr_of_mut!(crate::Main::g_MainSupervisorView);
        crate::Platform::EnterCriticalSection(&mut (*supervisor).criticalSections[0]);
        (*supervisor).criticalSectionLockCounts[0] =
            (*supervisor).criticalSectionLockCounts[0].wrapping_add(1);
        (*chain).UnregisterElem(element);
        crate::Platform::LeaveCriticalSection(&mut (*supervisor).criticalSections[0]);
        (*supervisor).criticalSectionLockCounts[0] =
            (*supervisor).criticalSectionLockCounts[0].wrapping_sub(1);
    }
}

// Target 0x402440/499. Dynamically allocated objectVms are raw storage here;
// only the eleven embedded VMs have automatic destructors in this owner.
impl Drop for StageScriptView {
    fn drop(&mut self) {
        let this = self as *mut StageScriptView;
        unsafe {
            StageRemoveChain((*this).updateChain);
            StageRemoveChain((*this).earlyDrawChain);
            StageRemoveChain((*this).lateDrawChain);

            // Capture objectVmCount before data is released (the raw objectVms
            // allocation uses this layout length).
            let objectVmCount = if (*this).data.is_null() {
                0
            } else {
                (*(*this).data).objectVmCount as isize as usize
            };
            let dataSize = (*this).originalDataSize;

            if !(*this).data.is_null() {
                if dataSize > 0 {
                    let slicePointer = core::ptr::slice_from_raw_parts_mut(
                        (*this).data as *mut u8,
                        dataSize as usize,
                    );
                    drop(Box::from_raw(slicePointer));
                }
                (*this).data = null_mut();
            }
            if !(*this).originalData.is_null() {
                if dataSize > 0 {
                    let slicePointer = core::ptr::slice_from_raw_parts_mut(
                        (*this).originalData,
                        dataSize as usize,
                    );
                    drop(Box::from_raw(slicePointer));
                }
                (*this).originalData = null_mut();
            }
            (*this).originalData = null_mut();
            if !(*this).objectVms.is_null() {
                if objectVmCount != 0 {
                    if let Ok(layout) = Layout::array::<AnmVmView>(objectVmCount) {
                        std::alloc::dealloc((*this).objectVms as *mut u8, layout);
                    }
                }
                (*this).objectVms = null_mut();
            }
            if (crate::Gui::g_GameRuntimeFlags & 1) == 0 {
                let manager = crate::AnmManager::g_AnmRenderManagerView;
                if !manager.is_null() {
                    (*manager).ReleaseAnm(((*this).unknown2A30 & 1) + 4);
                }
            }
            if g_StagePrimary == this {
                g_StagePrimary = null_mut();
            }
            if g_StageSecondary == this {
                g_StageSecondary = null_mut();
            }
        }
    }
}

// Target 0x402640/151. Target calls Initialize even if operator new returned
// null; no synthetic safety repair is introduced. Factory has RET8.
pub fn StageCreate(path: &str, priorityOffset: i32) -> *mut StageScriptView {
    let mut stage = Box::new(StageScriptView::new());
    let pointer: *mut StageScriptView = &mut *stage as *mut StageScriptView;
    let result = unsafe { (*pointer).Initialize(path, priorityOffset) };
    if result != 0 {
        drop(stage);
        return null_mut();
    }
    Box::into_raw(stage)
}

pub unsafe extern "C" fn StageUpdateCallback(arg: *mut c_void) -> i32 {
    let stage = arg as *mut StageScriptView;
    if stage.is_null() {
        return 0;
    }
    (*stage).Update()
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
    fn constructor_mirrors_memset_and_lifecycle_flag() {
        let _guard = lock();
        unsafe {
            let previousFlags = crate::Gui::g_GameRuntimeFlags;
            let previousManager = crate::AnmManager::g_AnmRenderManagerView;
            crate::Gui::g_GameRuntimeFlags = previousFlags | 1;
            crate::AnmManager::g_AnmRenderManagerView = null_mut();

            let stage = StageScriptView::new();
            assert_eq!(stage.lifecycleFlags, 2);
            assert_eq!(stage.unknown004, 0);
            assert!(stage.updateChain.is_null());
            assert!(stage.earlyDrawChain.is_null());
            assert!(stage.lateDrawChain.is_null());
            assert!(stage.data.is_null());
            assert!(stage.originalData.is_null());
            assert_eq!(stage.frame, 0);
            assert_eq!(stage.flags, 0);
            assert_eq!(stage.scriptTimer.current, 0);
            assert_eq!(stage.camera.position.z, 0.0);

            crate::Gui::g_GameRuntimeFlags = previousFlags;
            crate::AnmManager::g_AnmRenderManagerView = previousManager;
        }
    }

    #[test]
    fn destructor_clears_primary_and_secondary_aliases() {
        let _guard = lock();
        unsafe {
            let previousFlags = crate::Gui::g_GameRuntimeFlags;
            let previousManager = crate::AnmManager::g_AnmRenderManagerView;
            crate::Gui::g_GameRuntimeFlags = previousFlags | 1;
            crate::AnmManager::g_AnmRenderManagerView = null_mut();

            let pointer = Box::into_raw(Box::new(StageScriptView::new()));
            g_StagePrimary = pointer;
            g_StageSecondary = pointer;
            drop(Box::from_raw(pointer));
            assert!(g_StagePrimary.is_null());
            assert!(g_StageSecondary.is_null());

            crate::Gui::g_GameRuntimeFlags = previousFlags;
            crate::AnmManager::g_AnmRenderManagerView = previousManager;
        }
    }

    #[test]
    fn publish_file_path_matches_strcat_into_global_buffer() {
        let _guard = lock();
        unsafe {
            let previous = g_StageFilePath;
            StagePublishFilePath("stage1.dat");
            assert_eq!(&g_StageFilePath[..10], b"stage1.dat");
            assert_eq!(g_StageFilePath[10], 0);
            StagePublishFilePath("menu.anm");
            assert_eq!(&g_StageFilePath[..8], b"menu.anm");
            assert_eq!(g_StageFilePath[8], 0);
            g_StageFilePath = previous;
        }
    }

    #[test]
    fn error_strings_keep_shift_jis_bytes() {
        assert_eq!(STAGE_TEXT_LOAD_LOG.len(), 54);
        assert_eq!(STAGE_TEXT_LOAD_FATAL.len(), 54);
        assert_eq!(&STAGE_TEXT_LOAD_LOG[..3], b"\x83\x58\x83");
        assert_eq!(&STAGE_TEXT_LOAD_FATAL[..3], b"\x83\x58\x83");
        assert_eq!(&STAGE_TEXT_LOAD_LOG[STAGE_TEXT_LOAD_LOG.len() - 2..], b"\r\n");
    }
}
