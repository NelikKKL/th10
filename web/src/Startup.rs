// Port of Startup.hpp + Startup.cpp.
//
// Naming/consolidation note: Main.rs currently declares an opaque placeholder
// `pub struct StartupWorkerView;` because Startup.hpp was not ported when Main
// landed. The full 0x3f0-byte header layout is implemented here under the name
// `StartupWorkerViewFull` to avoid duplicating that placeholder. Once the
// parent consolidates Main.rs (removes its placeholder and imports/aliases this
// type as StartupWorkerView), this type can be renamed to `StartupWorkerView`.
//
// Single-threaded web note: StartupWorkerView::RegisterTasks prepares the
// ScriptViewerWorkerView thread fields exactly like the original, but no
// _beginthreadex thread is created and StartupThread is not invoked
// automatically. SoundPlayerView setup in StartupThread is a local todo!()
// stub (Sound.cpp/Audio.rs are not ported yet).

use core::ffi::c_void;
use core::ptr::null_mut;

use crate::AnmManager::{
    g_AnmRenderManagerView, g_AsciiManagerView, AnmFloat3View, AnmLoadedView,
    AnmRenderManagerView, AnmVmView, AsciiManagerView,
};
use crate::AnmVmId::AnmVmIdView;
use crate::Chain::{self, ChainElem};
use crate::FileSystem;
use crate::GameErrorContext::g_GameErrorContext;
use crate::Platform;
use crate::ScriptViewerWorker::ScriptViewerWorkerView;

// Error strings from Startup.cpp (Shift-JIS bytes decoded to UTF-8 text).
pub static g_StartupTextError: &str = "文字の初期化に失敗しました\r\n";
pub static g_StartupBgmError: &str = "error : BGM の初期化に失敗しました\r\n";
pub static g_StartupFrontError: &str = "データが壊れています\r\n";
pub static g_StartupBulletError: &str =
    "敵弾データが見つかりません。データが壊れています\r\n";

// Startup.hpp extern StartupWorkerView *g_StartupWorker.
// NOTE: MainLifecycle.rs also declares an opaque placeholder global with the
// same name (typed *mut Main::StartupWorkerView); consolidate when Main.rs's
// placeholder is replaced by StartupWorkerViewFull.
pub static mut g_StartupWorker: *mut StartupWorkerViewFull = null_mut();

// Startup.cpp extern AnmLoadedView *g_FrontEndMusicCommentAnm (original
// storage 0x491FEC, owned by FrontEnd.cpp/ProductData.asm in the target).
pub static mut g_FrontEndMusicCommentAnm: *mut AnmLoadedView = null_mut();

// Opaque placeholder for GameStatistics.hpp's GameStatisticsOwner, which is
// not ported yet. Consolidate with GameStatistics.rs when it lands.
pub struct GameStatisticsOwner;

pub static mut g_GameStatisticsRows: *mut GameStatisticsOwner = null_mut();

// GameStatisticsLoad.cpp / GameStatistics.cpp stubs (not ported yet).
pub fn CreateStatistics42AF20() -> *mut GameStatisticsOwner {
    todo!("GameStatisticsLoad.cpp: CreateStatistics42AF20 not ported yet")
}

pub fn GameFinalizeStatistics42B1E0(_statistics: *mut GameStatisticsOwner) -> i32 {
    todo!("GameStatistics.cpp: GameFinalizeStatistics42B1E0 not ported yet")
}

// AnmManager.cpp: AsciiManagerCreate (not ported yet).
pub fn AsciiManagerCreate() -> *mut AsciiManagerView {
    todo!("AnmManager.cpp: AsciiManagerCreate not ported yet")
}

// ---------------------------------------------------------------------------
// StartupWorkerView (Startup.hpp)
// ---------------------------------------------------------------------------

#[repr(C)]
pub struct StartupWorkerViewFull {
    pub flags: u32,
    pub unknown004: u32,
    pub calcElement: *mut ChainElem,
    pub drawElement: *mut ChainElem,
    pub worker: ScriptViewerWorkerView,
    pub unknown02C: u32,
    pub vm: AnmVmView,
    pub signatureVmId: i32,
    pub signatureAnm: *mut AnmLoadedView,
    pub signatureReady: i32,
    pub textReady: i32,
    pub frames: i32,
}

impl StartupWorkerViewFull {
    // Rust-friendly placeholder constructor. The original constructor also
    // publishes `g_StartupWorker = this`; because a by-value Self does not have
    // its final address yet, use construct_at / CreateStartupWorker for the
    // exact original behavior.
    pub fn new() -> Self {
        let mut value: Self = unsafe { core::mem::zeroed() };
        value.flags |= 2;
        value
    }

    // Target41F850..41F8CF: memset(this, 0, sizeof(*this)); flags |= 2;
    // g_StartupWorker = this.
    pub unsafe fn construct_at(this: *mut StartupWorkerViewFull) {
        core::ptr::write_bytes(this, 0, 1);
        (*this).flags |= 2;
        g_StartupWorker = this;
    }

    // Target41F990..41FABA (static thread entry). Web port: reachable as a
    // plain function, not launched from RegisterTasks.
    pub unsafe extern "C" fn StartupThread(owner: *mut StartupWorkerViewFull) -> i32 {
        let worker = g_StartupWorker;
        if worker.is_null() {
            return 0;
        }
        let manager = g_AnmRenderManagerView;
        if manager.is_null() {
            return 0;
        }
        (*worker).signatureAnm = (*manager).PreloadAnm(1, "sig.anm");
        if (*worker).signatureAnm.is_null() {
            return StartupWorkerViewFull::StartupFail();
        }
        if !(*worker).drawElement.is_null() {
            (*(*worker).drawElement).flags |= 2;
        }
        (*worker).signatureReady = 1;
        if AsciiManagerCreate().is_null() {
            (*core::ptr::addr_of_mut!(g_GameErrorContext)).Log(g_StartupTextError);
            return StartupWorkerViewFull::StartupFail();
        }
        (*worker).textReady = 1;
        g_FrontEndMusicCommentAnm = (*manager).PreloadAnm(0, "text.anm");
        if g_FrontEndMusicCommentAnm.is_null() {
            return StartupWorkerViewFull::StartupFail();
        }
        // Sound.cpp: SoundPlayerView is not ported yet. The original block
        // opens "../../bgm/thbgm.fmt" into bgmFormats, logs g_StartupBgmError
        // on failure, calls PreparePlayback(), and then opens "thbgm.dat" (or
        // copies the name into unknownNameSlot when configuration.options has
        // bit 0x10 set).
        StartupConfigureSound();
        if !owner.is_null() {
            (*owner).FinalizeStartupResources();
        }
        if !(*worker).calcElement.is_null() {
            (*(*worker).calcElement).flags |= 2;
        }
        CreateStatistics42AF20();
        0
    }

    unsafe fn StartupFail() -> i32 {
        crate::Main::g_MainSupervisorView.nextGameMode = 3;
        let worker = g_StartupWorker;
        if !worker.is_null() && !(*worker).calcElement.is_null() {
            (*(*worker).calcElement).flags |= 2;
        }
        0
    }

    // Target41F8D0..41F921. Each failed preload emits its own original
    // diagnostic.
    pub unsafe fn FinalizeStartupResources(&mut self) -> i32 {
        let manager = g_AnmRenderManagerView;
        if manager.is_null() {
            return -1;
        }
        if (*manager).PreloadAnm(6, "front.anm").is_null() {
            (*core::ptr::addr_of_mut!(g_GameErrorContext)).Log(g_StartupFrontError);
            return -1;
        }
        if (*manager).PreloadAnm(7, "bullet.anm").is_null() {
            (*core::ptr::addr_of_mut!(g_GameErrorContext)).Log(g_StartupBulletError);
            return -1;
        }
        0
    }

    // Target41FAC0..41FB4B. The target expands the worker launch protocol
    // here; on the single-threaded web target the fields are prepared but no
    // thread is created.
    pub fn RegisterTasks(&mut self) -> i32 {
        unsafe {
            let owner = self as *mut StartupWorkerViewFull as *mut c_void;
            let calcChain = Chain::g_Chain;
            if !calcChain.is_null() {
                let element = Chain::Chain::AllocElem(Some(StartupWorkerViewFull::OnUpdate));
                (*element).flags &= !2u32;
                (*element).arg = owner;
                (*calcChain).AddToCalcChain(element, 3);
                self.calcElement = element;

                let element = Chain::Chain::AllocElem(Some(StartupWorkerViewFull::OnDraw));
                (*element).flags &= !2u32;
                (*element).arg = owner;
                (*calcChain).AddToDrawChain(element, 2);
                self.drawElement = element;
            }

            // TODO(ScriptViewerWorker.cpp): threadWorker.Stop() is not ported
            // yet and is skipped, as in GameManagerLifecycle::StartModeThread.
            let threadWorker = &mut self.worker;
            let entry: unsafe extern "C" fn(*mut StartupWorkerViewFull) -> i32 =
                StartupWorkerViewFull::StartupThread;
            threadWorker.entry018 = entry as usize as *mut c_void;
            threadWorker.running = 1;
            threadWorker.stopRequested = 0;
            // No _beginthreadex on wasm: thread/threadId stay zero and the
            // entry is not invoked.
        }
        0
    }

    // Target41FEB0: Chain calc callback (owner passed as void*).
    pub unsafe extern "C" fn OnUpdate(owner: *mut c_void) -> i32 {
        let owner = owner as *mut StartupWorkerViewFull;
        if owner.is_null() {
            return 1;
        }
        if ((*owner).flags & 2) != 0 {
            let ascii = g_AsciiManagerView;
            if !ascii.is_null() {
                let calc = (*ascii).calcChainElement as *mut ChainElem;
                if !calc.is_null() {
                    (*calc).flags |= 2;
                }
                let draw0 = (*ascii).drawChainElement0 as *mut ChainElem;
                if !draw0.is_null() {
                    (*draw0).flags |= 2;
                }
                let draw = (*ascii).drawChainElement as *mut ChainElem;
                if !draw.is_null() {
                    (*draw).flags |= 2;
                }
            }
            crate::Main::g_MainSupervisorView.flags &= !0x1000u32;
            crate::Main::g_MainSupervisorView.nextGameMode = 4;
            (*owner).flags &= !2u32;
        }
        1
    }

    // Target41FEF0: Chain draw callback.
    pub unsafe extern "C" fn OnDraw(owner: *mut c_void) -> i32 {
        let owner = owner as *mut StartupWorkerViewFull;
        if owner.is_null() {
            return 0;
        }
        (*owner).Draw()
    }

    // Target41FDD0..41FEAB: resource capture precedes allocation and VM setup.
    pub unsafe fn Draw(&mut self) -> i32 {
        if self.signatureReady == 1 {
            let loaded = self.signatureAnm;
            let manager = g_AnmRenderManagerView;
            if !manager.is_null() && !loaded.is_null() {
                let created = (*manager).AllocateVm();
                if !created.is_null() {
                    (*created).renderLayer = 15;
                    (*created).set_useAlternateRng(1);
                    (*loaded).InitializeVm(created, 0);
                    let resultId = (*manager).AddVmVariant0(created);
                    self.signatureVmId = resultId.value;
                }
                self.signatureReady += 1;
            }
        }
        if self.textReady == 1 {
            let position = AnmFloat3View::from_xyz(480.0f32, 392.0f32, 0.0f32);
            let ascii = g_AsciiManagerView;
            if !ascii.is_null() {
                let id = core::ptr::addr_of_mut!((*ascii).auxiliaryVm89A4);
                if *id == 0 {
                    let loaded = (*ascii).asciiAnm;
                    if !loaded.is_null() {
                        *id = (*loaded).CreateVmAtScreenVariant0(6, &position).value;
                    }
                }
            }
            self.textReady += 1;
        }
        self.frames += 1;
        1
    }
}

// Sound setup block from StartupThread (Sound.cpp/SoundPlayerView not ported).
fn StartupConfigureSound() {
    todo!("Sound.cpp: SoundPlayerView startup configuration not ported yet")
}

impl Drop for StartupWorkerViewFull {
    // Target41FB50..41FCF0, including the automatic VM/worker member cleanup.
    fn drop(&mut self) {
        unsafe {
            // worker.Stop() is not ported yet and is skipped.
            RemoveStartupElement(self.calcElement, Chain::g_Chain);
            RemoveStartupElement(self.drawElement, Chain::g_Chain);
            ReleaseStartupResources();
            ReleaseStartupBank(1);
            let ascii = g_AsciiManagerView;
            g_StartupWorker = null_mut();
            if !ascii.is_null() {
                drop(Box::from_raw(ascii));
            }
            ReleaseStartupBank(0);
            let statistics = g_GameStatisticsRows;
            if !statistics.is_null() {
                GameFinalizeStatistics42B1E0(statistics);
                drop(Box::from_raw(statistics));
            }
            g_GameStatisticsRows = null_mut();
        }
    }
}

// Target41FD00..41FD44. RegisterTasks is still called after a null allocation.
pub fn CreateStartupWorker() -> *mut StartupWorkerViewFull {
    unsafe {
        let owner = Box::into_raw(Box::new(core::mem::zeroed::<StartupWorkerViewFull>()));
        StartupWorkerViewFull::construct_at(owner);
        if (*owner).RegisterTasks() != 0 {
            drop(Box::from_raw(owner));
            return null_mut();
        }
        owner
    }
}

// Target41F930..41F98A: matching front/bullet preloads are slots6/7.
pub fn ReleaseStartupResources() -> i32 {
    unsafe {
        let manager = g_AnmRenderManagerView;
        if !manager.is_null() {
            (*manager).ReleaseAnm(6);
            (*manager).ReleaseAnm(7);
        }
    }
    0
}

// static void RemoveStartupElement(ChainElem *element, Chain *chain)
unsafe fn RemoveStartupElement(element: *mut ChainElem, chain: *mut Chain::Chain) {
    if element.is_null() || chain.is_null() {
        return;
    }
    let supervisor = core::ptr::addr_of_mut!(crate::Main::g_MainSupervisorView);
    Platform::EnterCriticalSection(&mut (*supervisor).criticalSections[0]);
    (*supervisor).criticalSectionLockCounts[0] =
        (*supervisor).criticalSectionLockCounts[0].wrapping_add(1);
    (*chain).UnregisterElem(element);
    Platform::LeaveCriticalSection(&mut (*supervisor).criticalSections[0]);
    (*supervisor).criticalSectionLockCounts[0] =
        (*supervisor).criticalSectionLockCounts[0].wrapping_sub(1);
}

// static inline void ReleaseStartupBank(int index)
unsafe fn ReleaseStartupBank(index: usize) {
    let manager = g_AnmRenderManagerView;
    if manager.is_null() {
        return;
    }
    let bank = (*manager).loadedAnms[index];
    if !bank.is_null() {
        (*bank).Release();
        drop(Box::from_raw(bank));
        (*manager).loadedAnms[index] = null_mut();
    }
}

// ---------------------------------------------------------------------------
// Stubs for AnmManager.cpp methods used by Startup.cpp but not yet ported in
// AnmManager.rs (owned by the ANM/gameplay agents). Private extension traits are
// used instead of inherent impl blocks so another module that already defines
// (or later adds) the real inherent method does not collide; Rust method
// resolution always prefers the inherent method when present.
// ---------------------------------------------------------------------------

trait AnmRenderManagerStartupStub {
    fn PreloadAnm(&mut self, index: i32, path: &str) -> *mut AnmLoadedView;
    fn ReleaseAnm(&mut self, index: i32);
}

impl AnmRenderManagerStartupStub for AnmRenderManagerView {
    fn PreloadAnm(&mut self, index: i32, path: &str) -> *mut AnmLoadedView {
        let _ = (index, path);
        todo!("AnmManager.cpp: AnmRenderManagerView::PreloadAnm not ported yet")
    }

    fn ReleaseAnm(&mut self, index: i32) {
        let _ = index;
        todo!("AnmManager.cpp: AnmRenderManagerView::ReleaseAnm not ported yet")
    }
}

trait AnmLoadedStartupStub {
    fn CreateVmAtScreenVariant0(
        &mut self,
        scriptIndex: i32,
        position: *const AnmFloat3View,
    ) -> AnmVmIdView;
    fn Release(&mut self);
}

impl AnmLoadedStartupStub for AnmLoadedView {
    fn CreateVmAtScreenVariant0(
        &mut self,
        scriptIndex: i32,
        position: *const AnmFloat3View,
    ) -> AnmVmIdView {
        let _ = (scriptIndex, position);
        todo!("AnmManager.cpp: AnmLoadedView::CreateVmAtScreenVariant0 not ported yet")
    }

    fn Release(&mut self) {
        todo!("AnmManager.cpp: AnmLoadedView::Release not ported yet")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Platform::g_PlatformTestLock;

    #[test]
    fn error_strings_match_decoded_source() {
        assert_eq!(g_StartupTextError, "文字の初期化に失敗しました\r\n");
        assert_eq!(
            g_StartupBgmError,
            "error : BGM の初期化に失敗しました\r\n"
        );
        assert_eq!(g_StartupFrontError, "データが壊れています\r\n");
        assert_eq!(
            g_StartupBulletError,
            "敵弾データが見つかりません。データが壊れています\r\n"
        );
    }

    #[test]
    fn constructor_sets_flag_and_publishes_global() {
        let _guard = g_PlatformTestLock
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        unsafe {
            let previous = g_StartupWorker;
            let mut storage = core::mem::MaybeUninit::<StartupWorkerViewFull>::zeroed();
            let ptr = storage.as_mut_ptr();
            (*ptr).flags = 0xffff_ffff;
            StartupWorkerViewFull::construct_at(ptr);
            assert_eq!(g_StartupWorker, ptr);
            assert_eq!((*ptr).flags, 2);
            assert_eq!((*ptr).unknown004, 0);
            assert!((*ptr).calcElement.is_null());
            assert!((*ptr).drawElement.is_null());
            assert_eq!((*ptr).worker.running, 0);
            assert_eq!((*ptr).signatureVmId, 0);
            assert!((*ptr).signatureAnm.is_null());
            assert_eq!((*ptr).signatureReady, 0);
            assert_eq!((*ptr).textReady, 0);
            assert_eq!((*ptr).frames, 0);
            // Do not run the real Drop (stubbed AnmManager/GameStatistics);
            // restore the global as a clean test.
            g_StartupWorker = previous;
        }
    }

    #[test]
    fn new_constructor_zeroes_with_flag() {
        let value = StartupWorkerViewFull::new();
        assert_eq!(value.flags, 2);
        assert_eq!(value.frames, 0);
        assert!(value.calcElement.is_null());
        // Avoid running Drop: unported AnmManager/GameStatistics owners are
        // todo!() stubs in the drop path.
        core::mem::forget(value);
    }

    #[cfg(target_pointer_width = "32")]
    #[test]
    fn startup_worker_layout_matches_native_32bit() {
        assert_eq!(core::mem::size_of::<StartupWorkerViewFull>(), 0x3f0);
        assert_eq!(
            core::mem::offset_of!(StartupWorkerViewFull, worker),
            0x10
        );
        assert_eq!(core::mem::offset_of!(StartupWorkerViewFull, vm), 0x30);
        assert_eq!(
            core::mem::offset_of!(StartupWorkerViewFull, signatureVmId),
            0x3dc
        );
        assert_eq!(
            core::mem::offset_of!(StartupWorkerViewFull, signatureAnm),
            0x3e0
        );
        assert_eq!(
            core::mem::offset_of!(StartupWorkerViewFull, frames),
            0x3ec
        );
    }
}
