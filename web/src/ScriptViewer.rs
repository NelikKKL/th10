// Port of ScriptViewer.hpp + ScriptViewer.cpp.
//
// ScriptViewerCursorView / FrontEndCursorView are the local cursor views
// currently defined in SptTest.rs (consolidate with FrontEnd.rs when it lands).
// ScriptViewerWorker.hpp/.cpp types and methods live in ScriptViewerWorker.rs.
// ScriptViewerOwners.hpp types live in ScriptViewerOwners.rs; Bomb/Popup bodies
// live in ScriptViewerBombCreate/BombEmit/PopupCreate/Lifecycle.rs.

use core::ffi::c_void;
use core::mem::{size_of, MaybeUninit};
use core::ptr::{null_mut, write_bytes};

use crate::AnmManager::{g_AnmRenderManagerView, g_AsciiManagerView, AnmFloat3View, AnmVmView};
use crate::Chain::{g_Chain, Chain, ChainElem};
use crate::EclVm::EclVmScriptDatabase;
use crate::Enemy::{
    EnemyManagerClear, EnemyManagerCreate, EnemySpawn, EnemySpawnRequestView,
};
use crate::InputState::g_FrontEndInput;
use crate::ScriptViewerWorker::ScriptViewerWorkerView;
use crate::SptTest::{
    FindClose, FindFirstFileA, FindNextFileA, ScriptViewerCursorView, WIN32_FIND_DATAA,
};

// ---------------------------------------------------------------------------
// Globals (extern in ScriptViewer.cpp / header; ProductData.asm storage)
// ---------------------------------------------------------------------------

pub static mut g_ScriptViewer: *mut ScriptViewerView = null_mut();
// ProductData.asm aliases crate::GameScoreState::g_GameScoreState.selectedStage with g_GameStartupMode /
// crate::GameScoreState::g_GameScoreState.selectedStage / crate::GameScoreState::g_GameScoreState.selectedStage at 0x474C7C, and
// g_ScriptViewerShownStage with g_FrontEndSelectedStageMirror at 0x474C80.
pub use crate::FrontEnd::g_FrontEndSelectedStageMirror as g_ScriptViewerShownStage;

// ---------------------------------------------------------------------------
// ScriptViewerView (ScriptViewer.hpp)
// ---------------------------------------------------------------------------

#[repr(C)]
pub struct ScriptViewerView {
    pub unknown000: u32,
    pub unknown004: u32,
    pub updateTask: *mut ChainElem,
    pub drawTask: *mut ChainElem,
    pub worker: ScriptViewerWorkerView,
    pub unknown02C: u32,
    pub state: i32,
    pub scriptNames: *mut *mut u8,
    pub scriptCount: i32,
    pub menu: ScriptViewerCursorView,
    pub files: ScriptViewerCursorView,
    pub entries: ScriptViewerCursorView,
    pub unknown2C4: u32,
    pub vm: AnmVmView,
    pub position: AnmFloat3View,
    pub value680: i32,
    pub flags: u32,
}

// Descriptive chain-owner overlay used by Resume/Suspend and destructor paths.
// The first 0x10 bytes of Player/BulletManagerView/EnemyManagerView/
// ItemManagerView all hold {unknown[8], updateTask, drawTask} natively.
#[repr(C)]
pub struct ScriptViewerChainOwnerView {
    pub unknown00: [u8; 8],
    pub update: *mut ChainElem,
    pub draw: *mut ChainElem,
}

impl ScriptViewerView {
    pub fn zeroed() -> Self {
        unsafe { MaybeUninit::<ScriptViewerView>::zeroed().assume_init() }
    }

    // ScriptViewer.cpp: ScriptViewerView::ScriptViewerView
    pub unsafe fn construct_at(this: *mut ScriptViewerView) {
        write_bytes(this as *mut u8, 0, size_of::<ScriptViewerView>());
        (*this).unknown000 |= 2u32;
        g_ScriptViewer = this;
    }

    pub unsafe fn new_boxed() -> *mut ScriptViewerView {
        let mut view = Box::new(ScriptViewerView::zeroed());
        let ptr = &mut *view as *mut ScriptViewerView;
        ScriptViewerView::construct_at(ptr);
        Box::into_raw(view)
    }

    // ScriptViewer.cpp: ScriptViewerView::RegisterTasks
    // In particular task registration sets bit 2 (not bit 1).
    pub unsafe fn RegisterTasks(&mut self) -> i32 {
        crate::Gui::g_ScriptViewerStageRoute =
            core::ptr::addr_of_mut!(crate::SupervisorModes::g_ScriptViewerRouteDescriptor)
                as *mut c_void;
        crate::GameScoreState::g_GameScoreState.selectedStage = 0;
        g_ScriptViewerShownStage = 0;
        let this = self as *mut ScriptViewerView;
        let task = Chain::AllocElem(Some(ScriptViewerUpdateCallback));
        (*task).flags |= 2u32;
        (*task).arg = this as *mut c_void;
        if !g_Chain.is_null() {
            (*g_Chain).AddToCalcChain(task, 5);
        }
        self.updateTask = task;
        let task = Chain::AllocElem(Some(ScriptViewerDrawCallback));
        (*task).flags |= 2u32;
        (*task).arg = this as *mut c_void;
        if !g_Chain.is_null() {
            (*g_Chain).AddToDrawChain(task, 0x27);
        }
        self.drawTask = task;
        0
    }

    // ScriptViewer.cpp: ScriptViewerView::InitializeManagers
    pub unsafe fn InitializeManagers(&mut self) -> i32 {
        let _ = crate::Player::PlayerCreate();
        let _ = crate::BulletPoolCreation::CreateBulletManager();
        let _ = crate::ScriptViewerBombCreate::ScriptViewerCreateBomb();
        let _ = crate::ItemManager::GameCreateItemManager();
        let _ = crate::ScriptViewerPopupCreate::GameCreateOwner42B660();
        let eclName = if self.scriptNames.is_null() {
            b"\0".as_ptr()
        } else {
            let index = if self.files.current < 0 {
                0
            } else {
                self.files.current as usize
            };
            let name = *self.scriptNames.add(index);
            if name.is_null() {
                b"\0".as_ptr()
            } else {
                name as *const u8
            }
        };
        let _ = EnemyManagerCreate(eclName);
        // Gui.cpp: ScriptViewerCreateGui is still a todo!() stub in GameManager.rs.
        let _ = crate::GameManager::ScriptViewerCreateGui();
        let db = script_database();
        self.entries.count = if db.is_null() {
            0
        } else {
            (*db).subroutineCount
        };
        self.entries.Move(1);
        self.entries.Move(-1);
        self.state = 1;
        0
    }

    // ScriptViewer.cpp: ScriptViewerView::ClearScriptNames
    pub unsafe fn ClearScriptNames(&mut self) {
        if !self.scriptNames.is_null() {
            let names = self.scriptNames;
            let mut i = 0i32;
            while i < self.scriptCount {
                let slot = names.add(i as usize);
                if !(*slot).is_null() {
                    drop(std::ffi::CString::from_raw(
                        *slot as *mut core::ffi::c_char,
                    ));
                    *slot = null_mut();
                }
                i += 1;
            }
            let count = if self.scriptCount > 0 {
                self.scriptCount as usize
            } else {
                0
            };
            if count > 0 {
                drop(Vec::from_raw_parts(names, count, count));
            }
            self.scriptNames = null_mut();
        }
    }

    unsafe fn script_name_ptr(&self, index: i32) -> *const u8 {
        if self.scriptNames.is_null() || index < 0 {
            return null_mut();
        }
        (*self.scriptNames.add(index as usize)) as *const u8
    }

    unsafe fn script_name_string(&self, index: i32) -> String {
        cstr_to_string(self.script_name_ptr(index))
    }

    // ScriptViewer.cpp: ScriptViewerView::Update
    pub unsafe fn Update(&mut self) -> i32 {
        let mut find = WIN32_FIND_DATAA::zeroed();
        match self.state {
            4 => {
                g_FrontEndInput.previousHeld = g_FrontEndInput.previousRaw;
                g_FrontEndInput.previousRaw = g_FrontEndInput.raw();
                g_FrontEndInput.UpdateDebugRepeat();
                g_FrontEndInput.frameMask032 = g_FrontEndInput.pressed;
                if (g_FrontEndInput.frameMask032 & 8) != 0 {
                    ResumeScriptViewerOwner(crate::BulletManager::g_Player as *mut c_void);
                    let player =
                        crate::BulletManager::g_Player as *mut crate::Player::Player;
                    if !player.is_null() {
                        crate::Player::PlayerResetRuntimeState(player);
                    }
                    let bullets = crate::BulletManager::g_ScriptViewerBullets;
                    ResumeScriptViewerOwner(bullets as *mut c_void);
                    if !bullets.is_null() {
                        (*bullets).ResetPool();
                    }
                    let manager = crate::Gui::g_EnemyManager;
                    ResumeScriptViewerOwner(manager as *mut c_void);
                    if !manager.is_null() {
                        EnemyManagerClear(manager);
                    }
                    let items = crate::ItemManager::g_ItemManager;
                    ResumeScriptViewerOwner(items as *mut c_void);
                    if !items.is_null() {
                        write_bytes(
                            (*items).items.as_mut_ptr(),
                            0,
                            (*items).items.len(),
                        );
                    }
                    self.state = 1;
                }
            }
            1 => {
                RememberScriptViewerCursor(&mut self.menu);
                if g_FrontEndInput.IsActiveInline(0x20) {
                    self.menu.Move(1);
                }
                if g_FrontEndInput.IsActiveInline(0x10) {
                    self.menu.Move(-1);
                }
                match self.menu.current {
                    2 => {
                        if (g_FrontEndInput.pressed & 0x1001) != 0 {
                            let supervisor =
                                core::ptr::addr_of_mut!(crate::Main::g_MainSupervisorView);
                            (*supervisor).SetNextGameMode(3);
                        }
                    }
                    1 => {
                        let manager = crate::Gui::g_EnemyManager;
                        if !manager.is_null() {
                            RememberScriptViewerCursor(&mut self.entries);
                            if (g_FrontEndInput.IsRepeated(0x80) as u16) != 0 {
                                self.entries.Move(1);
                            }
                            if (g_FrontEndInput.IsRepeated(0x40) as u16) != 0 {
                                self.entries.Move(-1);
                            }
                            if (g_FrontEndInput.mask008 & 0x1001) != 0 {
                                let player =
                                    crate::BulletManager::g_Player as *mut crate::Player::Player;
                                ScriptViewerSuspendPlayer(player);
                                if !player.is_null() {
                                    crate::Player::PlayerResetRuntimeState(player);
                                }
                                let bullets = crate::BulletManager::g_ScriptViewerBullets;
                                SuspendScriptViewerOwner(bullets as *mut c_void);
                                if !bullets.is_null() {
                                    (*bullets).ResetPool();
                                }
                                (*manager).SuspendCallbacks();
                                EnemyManagerClear(manager);
                                let gui = crate::Gui::g_GuiView;
                                if !gui.is_null() {
                                    crate::Gui::GameResetGui(gui);
                                }
                                let items = crate::ItemManager::g_ItemManager;
                                SuspendScriptViewerOwner(items as *mut c_void);
                                if !items.is_null() {
                                    write_bytes(
                                        (*items).items.as_mut_ptr(),
                                        0,
                                        (*items).items.len(),
                                    );
                                }
                                let mut request = EnemySpawnRequestView::default();
                                request.position.x = 0.0f32;
                                request.position.y = 0.0f32;
                                request.position.z = 0.0f32;
                                request.life = 10000;
                                let db = script_database();
                                let name = if !db.is_null()
                                    && !(*db).subroutines.is_null()
                                {
                                    let index = if self.entries.current < 0 {
                                        0
                                    } else {
                                        self.entries.current as usize
                                    };
                                    (*(*db).subroutines.add(index)).name
                                } else {
                                    null_mut()
                                };
                                let _ = EnemySpawn(manager, name, &request);
                                self.state = 4;
                            }
                        }
                    }
                    0 => {
                        RememberScriptViewerCursor(&mut self.files);
                        if g_FrontEndInput.IsActiveInline(0x80) {
                            self.files.Move(1);
                        }
                        if g_FrontEndInput.IsActiveInline(0x40) {
                            self.files.Move(-1);
                        }
                        if (g_FrontEndInput.pressed & 0x1001) != 0 {
                            crate::ScriptViewerLifecycle::ScriptViewerReleaseGui(
                                crate::Gui::g_GuiView,
                            );
                            crate::ScriptViewerLifecycle::ScriptViewerReleasePlayer(
                                crate::BulletManager::g_Player as *mut crate::Player::Player,
                            );
                            crate::ScriptViewerLifecycle::ScriptViewerReleaseBullets(
                                crate::BulletManager::g_ScriptViewerBullets,
                            );
                            crate::ScriptViewerLifecycle::ScriptViewerReleaseBomb(
                                crate::ScriptViewerOwners::g_ScriptViewerBomb,
                            );
                            crate::ScriptViewerLifecycle::ScriptViewerReleaseItems(
                                crate::ItemManager::g_ItemManager,
                            );
                            crate::ScriptViewerLifecycle::ScriptViewerReleasePopups(
                                crate::ScriptViewerOwners::g_ScriptViewerPopups,
                            );
                            crate::ScriptViewerLifecycle::ScriptViewerReleaseEnemies(
                                crate::Gui::g_EnemyManager,
                            );
                            self.flags &= !2u32;
                            let ctx = self as *mut ScriptViewerView as *mut c_void;
                            self.worker.Start(ctx, Some(ScriptViewerLoadThread));
                            self.state = 2;
                        }
                    }
                    _ => {}
                }
            }
            0 => {
                self.ClearScriptNames();
                let mut count = 0i32;
                let search = FindFirstFileA("../../data/*.ecl", &mut find);
                if search != crate::Platform::INVALID_HANDLE_VALUE {
                    loop {
                        count += 1;
                        if FindNextFileA(search, &mut find) == 0 {
                            break;
                        }
                    }
                }
                FindClose(search);
                self.scriptCount = count;
                if count != 0 {
                    let mut names: Vec<*mut u8> = vec![null_mut(); count as usize];
                    let search = FindFirstFileA("../../data/*.ecl", &mut find);
                    let mut i = 0i32;
                    while i < count {
                        let nameLen = find
                            .cFileName
                            .iter()
                            .position(|&b| b == 0)
                            .unwrap_or(find.cFileName.len());
                        let cstr =
                            std::ffi::CString::new(find.cFileName[..nameLen].to_vec())
                                .unwrap_or_else(|_| {
                                    std::ffi::CString::new("").unwrap()
                                });
                        names[i as usize] = cstr.into_raw() as *mut u8;
                        if FindNextFileA(search, &mut find) == 0 {
                            break;
                        }
                        i += 1;
                    }
                    FindClose(search);
                    let ptr = names.as_mut_ptr();
                    core::mem::forget(names);
                    self.scriptNames = ptr;
                }
                self.menu.count = 3;
                self.menu.wraps = 1;
                SelectScriptViewerEntry(&mut self.menu, 0);
                self.files.count = count;
                self.files.wraps = 1;
                SelectScriptViewerEntry(&mut self.files, 0);
                self.entries.count = 1;
                self.entries.wraps = 1;
                SelectScriptViewerEntry(&mut self.entries, 0);
                self.state = 1;
                self.position.x = 0.0f32;
                self.position.y = 32.0f32;
                self.position.z = 0.0f32;
                self.value680 = 1000;
            }
            _ => {}
        }
        1
    }

    // ScriptViewer.cpp: ScriptViewerView::Draw
    pub unsafe fn Draw(&mut self) -> i32 {
        let mut textPosition = AnmFloat3View::from_xyz(0.0f32, 0.0f32, 0.0f32);
        let ascii = g_AsciiManagerView;
        if !ascii.is_null() {
            (*ascii).AddSmallFormatText(&mut textPosition as *mut AnmFloat3View, "SprtView\n");
        }
        match self.state {
            2 => {
                if !ascii.is_null() {
                    (*ascii).color = 0xffff_4040;
                }
                textPosition.x = 32.0f32;
                textPosition.y = 16.0f32;
                textPosition.z = 0.0f32;
                if !ascii.is_null() {
                    let name = self.script_name_string(self.files.current);
                    let text = format!("Loading {}", name);
                    (*ascii).AddSmallFormatText(
                        &mut textPosition as *mut AnmFloat3View,
                        &text,
                    );
                    (*ascii).color = 0xffff_ffff;
                }
                return 1;
            }
            1 => {
                textPosition.x = 42.0f32;
                textPosition.y = 16.0f32;
                textPosition.z = 0.0f32;
                if !ascii.is_null() {
                    if self.scriptCount != 0 {
                        let name = self.script_name_string(self.files.current);
                        let text = format!("File {}", name);
                        (*ascii).AddSmallFormatText(
                            &mut textPosition as *mut AnmFloat3View,
                            &text,
                        );
                    } else {
                        (*ascii).AddSmallFormatText(
                            &mut textPosition as *mut AnmFloat3View,
                            "File not found.",
                        );
                    }
                    textPosition.y = 26.0f32;
                    let manager = crate::Gui::g_EnemyManager;
                    if !manager.is_null() {
                        let db = script_database();
                        let name = if !db.is_null() && !(*db).subroutines.is_null() {
                            let index = if self.entries.current < 0 {
                                0
                            } else {
                                self.entries.current as usize
                            };
                            cstr_to_string((*(*db).subroutines.add(index)).name)
                        } else {
                            String::new()
                        };
                        let text = format!("Ecl {}", name);
                        (*ascii).AddSmallFormatText(
                            &mut textPosition as *mut AnmFloat3View,
                            &text,
                        );
                    } else {
                        let text = format!("Ecl {}", self.entries.current);
                        (*ascii).AddSmallFormatText(
                            &mut textPosition as *mut AnmFloat3View,
                            &text,
                        );
                    }
                    textPosition.y = 36.0f32;
                    (*ascii).AddSmallFormatText(
                        &mut textPosition as *mut AnmFloat3View,
                        "Quit",
                    );
                    textPosition.x = 32.0f32;
                    textPosition.y = self.menu.current as f32 * 10.0f32 + 16.0f32;
                    (*ascii).AddSmallFormatText(
                        &mut textPosition as *mut AnmFloat3View,
                        ">",
                    );
                    (*ascii).color = 0xffff_ffff;
                }
            }
            4 => {
                textPosition.x = 500.0f32;
                textPosition.y = 240.0f32;
                textPosition.z = 0.0f32;
                if !ascii.is_null() {
                    let manager = crate::Gui::g_EnemyManager;
                    let enemyCount = if manager.is_null() {
                        0
                    } else {
                        (*manager).activeEnemyCount
                    };
                    let text = format!("Enemy {}", enemyCount);
                    (*ascii).AddSmallFormatText(
                        &mut textPosition as *mut AnmFloat3View,
                        &text,
                    );
                }
                return 1;
            }
            3 => {
                if !ascii.is_null() {
                    (*ascii).color = 0xffa0_a0a0;
                    let mut statusPosition =
                        AnmFloat3View::from_xyz(32.0f32, 16.0f32, 0.0f32);
                    let text = format!(
                        "Pos {:03} {:03}",
                        self.position.x as i32, self.position.y as i32
                    );
                    (*ascii).AddSmallFormatText(
                        &mut statusPosition as *mut AnmFloat3View,
                        &text,
                    );
                    (*ascii).color = 0xffff_ffff;
                }
            }
            _ => return 1,
        }
        if (self.flags & 2u32) != 0 {
            let renderer = g_AnmRenderManagerView;
            if !renderer.is_null() {
                self.vm.position = AnmFloat3View::from_xyz(320.0f32, 240.0f32, 0.0f32);
                (*renderer).DrawNoRotation(&mut self.vm as *mut AnmVmView);
            }
        }
        1
    }
}

impl Drop for ScriptViewerView {
    // ScriptViewer.cpp: ScriptViewerView::~ScriptViewerView
    fn drop(&mut self) {
        unsafe {
            self.ClearScriptNames();
            crate::ScriptViewerLifecycle::ScriptViewerUnregisterChainTask(self.updateTask);
            crate::ScriptViewerLifecycle::ScriptViewerUnregisterChainTask(self.drawTask);
            crate::ScriptViewerLifecycle::ScriptViewerReleaseGui(crate::Gui::g_GuiView);
            crate::ScriptViewerLifecycle::ScriptViewerReleasePlayer(
                crate::BulletManager::g_Player as *mut crate::Player::Player,
            );
            crate::ScriptViewerLifecycle::ScriptViewerReleaseBullets(
                crate::BulletManager::g_ScriptViewerBullets,
            );
            crate::ScriptViewerLifecycle::ScriptViewerReleaseEnemies(
                crate::Gui::g_EnemyManager,
            );
            crate::ScriptViewerLifecycle::ScriptViewerReleaseBomb(
                crate::ScriptViewerOwners::g_ScriptViewerBomb,
            );
            crate::ScriptViewerLifecycle::ScriptViewerReleaseItems(
                crate::ItemManager::g_ItemManager,
            );
            crate::ScriptViewerLifecycle::ScriptViewerReleasePopups(
                crate::ScriptViewerOwners::g_ScriptViewerPopups,
            );
            g_ScriptViewer = null_mut();
        }
    }
}

// ---------------------------------------------------------------------------
// Free functions / inline helpers
// ---------------------------------------------------------------------------

// ScriptViewer.cpp: ScriptViewerCreate
pub unsafe fn ScriptViewerCreate() -> *mut ScriptViewerView {
    let view = ScriptViewerView::new_boxed();
    if (*view).RegisterTasks() != 0 {
        drop(Box::from_raw(view));
        return null_mut();
    }
    view
}

// ScriptViewer.cpp: ScriptViewerLoadThread (0x40A340)
pub unsafe extern "C" fn ScriptViewerLoadThread() -> i32 {
    if !g_ScriptViewer.is_null() {
        (*g_ScriptViewer).InitializeManagers();
    }
    0
}

// ScriptViewer.cpp: ResumeScriptViewerOwner / SuspendScriptViewerOwner
unsafe fn ResumeScriptViewerOwner(owner: *mut c_void) {
    if owner.is_null() {
        return;
    }
    let chains = owner as *mut ScriptViewerChainOwnerView;
    if !(*chains).update.is_null() {
        let task = (*chains).update;
        (*task).flags &= !2u32;
    }
    if !(*chains).draw.is_null() {
        let task = (*chains).draw;
        (*task).flags &= !2u32;
    }
}

unsafe fn SuspendScriptViewerOwner(owner: *mut c_void) {
    if owner.is_null() {
        return;
    }
    let chains = owner as *mut ScriptViewerChainOwnerView;
    if !(*chains).update.is_null() {
        let task = (*chains).update;
        (*task).flags |= 2u32;
    }
    if !(*chains).draw.is_null() {
        let task = (*chains).draw;
        (*task).flags |= 2u32;
    }
}

// 0x40A010 dereferences both tasks unconditionally, then rebuilds options.
// The null-tolerant retirement helper at 0x409E20 is a different owner.
pub unsafe fn ScriptViewerSuspendPlayer(player: *mut crate::Player::Player) {
    if player.is_null() {
        return;
    }
    let chains = player as *mut ScriptViewerChainOwnerView;
    if !(*chains).update.is_null() {
        let task = (*chains).update;
        (*task).flags |= 2u32;
    }
    if !(*chains).draw.is_null() {
        let task = (*chains).draw;
        (*task).flags |= 2u32;
    }
    crate::Player::RebuildPlayerOptions(player);
}

// ScriptViewer.cpp: SelectScriptViewerEntry
unsafe fn SelectScriptViewerEntry(cursor: &mut ScriptViewerCursorView, value: i32) {
    if cursor.count != 0 {
        cursor.current = if value >= cursor.count {
            cursor.count - 1
        } else {
            value
        };
    } else {
        cursor.current = 0;
    }
}

// ScriptViewer.cpp: RememberScriptViewerCursor
unsafe fn RememberScriptViewerCursor(cursor: &mut ScriptViewerCursorView) {
    cursor.previous = cursor.current;
}

unsafe fn script_database() -> *mut EclVmScriptDatabase {
    let manager = crate::Gui::g_EnemyManager;
    if manager.is_null() {
        return null_mut();
    }
    let resource = (*manager).scriptDatabase;
    if resource.is_null() {
        return null_mut();
    }
    core::ptr::addr_of_mut!((*resource).base.database)
}

fn cstr_to_string(ptr: *const u8) -> String {
    if ptr.is_null() {
        return String::new();
    }
    unsafe {
        let mut len = 0usize;
        while *ptr.add(len) != 0 {
            len += 1;
        }
        String::from_utf8_lossy(core::slice::from_raw_parts(ptr, len)).into_owned()
    }
}

// ScriptViewer.cpp: ScriptViewerUpdateCallback
pub unsafe extern "C" fn ScriptViewerUpdateCallback(context: *mut c_void) -> i32 {
    if context.is_null() {
        return 0;
    }
    (*(context as *mut ScriptViewerView)).Update()
}

// ScriptViewer.cpp: ScriptViewerDrawCallback
pub unsafe extern "C" fn ScriptViewerDrawCallback(context: *mut c_void) -> i32 {
    if context.is_null() {
        return 0;
    }
    (*(context as *mut ScriptViewerView)).Draw()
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
    fn view_constructor_zeroes_and_sets_flag_and_global() {
        let _guard = lock();
        unsafe {
            let previous = g_ScriptViewer;
            let mut view = ScriptViewerView::zeroed();
            let ptr = &mut view as *mut ScriptViewerView;
            ScriptViewerView::construct_at(ptr);
            assert_eq!(view.unknown000, 2);
            assert_eq!(view.state, 0);
            assert_eq!(view.scriptCount, 0);
            assert!(view.scriptNames.is_null());
            assert_eq!(view.menu.count, 0);
            assert_eq!(view.flags, 0);
            assert_eq!(g_ScriptViewer, ptr);
            g_ScriptViewer = previous;
            // Stack view has no allocation; do not run the destructor.
            core::mem::forget(view);
        }
    }

    #[test]
    fn cursor_helpers_clamp_and_remember() {
        let mut cursor = ScriptViewerCursorView::zeroed();
        unsafe {
            SelectScriptViewerEntry(&mut cursor, 5);
            assert_eq!(cursor.current, 0);
            cursor.count = 3;
            SelectScriptViewerEntry(&mut cursor, 2);
            assert_eq!(cursor.current, 2);
            SelectScriptViewerEntry(&mut cursor, 10);
            assert_eq!(cursor.current, 2);
            cursor.previous = 0;
            RememberScriptViewerCursor(&mut cursor);
            assert_eq!(cursor.previous, 2);

            cursor.count = 0;
            SelectScriptViewerEntry(&mut cursor, 5);
            assert_eq!(cursor.current, 0);
        }
    }

    #[test]
    fn clear_script_names_on_zeroed_view() {
        let mut view = ScriptViewerView::zeroed();
        unsafe {
            view.ClearScriptNames();
            assert!(view.scriptNames.is_null());
            assert_eq!(view.scriptCount, 0);

            view.scriptCount = 4;
            view.ClearScriptNames();
            assert!(view.scriptNames.is_null());
            assert_eq!(view.scriptCount, 4);
            core::mem::forget(view);
        }
    }

    #[test]
    fn register_tasks_uses_prios_and_flags() {
        let _guard = lock();
        unsafe {
            let previousChain = g_Chain;
            let previousRoute = crate::Gui::g_ScriptViewerStageRoute;
            let chain = Box::into_raw(Box::new(Chain::new()));
            g_Chain = chain;

            let mut view = ScriptViewerView::zeroed();
            let ptr = &mut view as *mut ScriptViewerView;
            assert_eq!(view.RegisterTasks(), 0);
            assert_eq!(crate::GameScoreState::g_GameScoreState.selectedStage, 0);
            assert_eq!(g_ScriptViewerShownStage, 0);
            assert_eq!(
                crate::Gui::g_ScriptViewerStageRoute as usize,
                core::ptr::addr_of_mut!(crate::SupervisorModes::g_ScriptViewerRouteDescriptor)
                    as usize
            );
            assert!(!view.updateTask.is_null());
            assert!(!view.drawTask.is_null());
            assert_eq!((*view.updateTask).prio, 5);
            assert_eq!((*view.drawTask).prio, 0x27);
            assert_eq!((*view.updateTask).flags & 2, 2);
            assert_eq!((*view.drawTask).flags & 2, 2);
            assert_eq!((*view.updateTask).arg, ptr as *mut c_void);
            assert_eq!((*view.drawTask).arg, ptr as *mut c_void);

            // Manually unregister because `view` was not created on the heap.
            crate::ScriptViewerLifecycle::ScriptViewerUnregisterChainTask(view.updateTask);
            crate::ScriptViewerLifecycle::ScriptViewerUnregisterChainTask(view.drawTask);
            view.updateTask = null_mut();
            view.drawTask = null_mut();
            crate::Gui::g_ScriptViewerStageRoute = previousRoute;
            g_Chain = previousChain;
            drop(Box::from_raw(chain));
            core::mem::forget(view);
        }
    }

    #[test]
    fn suspend_and_resume_toggle_owner_task_flags() {
        let _guard = lock();
        unsafe {
            let mut update = MaybeUninit::<ChainElem>::zeroed().assume_init();
            let mut draw = MaybeUninit::<ChainElem>::zeroed().assume_init();
            update.flags = 0;
            draw.flags = 0;
            let mut owner = ScriptViewerChainOwnerView {
                unknown00: [0; 8],
                update: &mut update as *mut ChainElem,
                draw: &mut draw as *mut ChainElem,
            };
            let owner_ptr = &mut owner as *mut ScriptViewerChainOwnerView as *mut c_void;

            SuspendScriptViewerOwner(owner_ptr);
            assert_eq!(update.flags & 2, 2);
            assert_eq!(draw.flags & 2, 2);
            ResumeScriptViewerOwner(owner_ptr);
            assert_eq!(update.flags & 2, 0);
            assert_eq!(draw.flags & 2, 0);

            // Null owner is tolerated by the web null-safe guard.
            SuspendScriptViewerOwner(null_mut());
            ResumeScriptViewerOwner(null_mut());
        }
    }

    #[cfg(target_pointer_width = "32")]
    #[test]
    fn script_viewer_layout_matches_native_32bit() {
        use core::mem::offset_of;
        assert_eq!(size_of::<ScriptViewerView>(), 0x688);
        assert_eq!(offset_of!(ScriptViewerView, worker), 0x10);
        assert_eq!(offset_of!(ScriptViewerView, state), 0x30);
        assert_eq!(offset_of!(ScriptViewerView, menu), 0x3c);
        assert_eq!(offset_of!(ScriptViewerView, files), 0x114);
        assert_eq!(offset_of!(ScriptViewerView, entries), 0x1ec);
        assert_eq!(offset_of!(ScriptViewerView, vm), 0x2c8);
        assert_eq!(offset_of!(ScriptViewerView, flags), 0x684);
    }
}
