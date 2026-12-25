// Port of Ending.hpp + Ending.cpp.
//
// Ending script data uses serialized variable-length records; the inline
// record helpers keep the original flat-address arithmetic. The ending text
// VM drives the ANM text rows and background animation through the existing
// AnmManager/Chain/TransitionEffect ports. Dependencies that still live in
// unported translation units (FrontEnd music queue, FrontEnd.cpp's
// EnsureSelectionVm, ProductData.asm string tables) are handled through
// existing modules or marked TODO with the real data decoded from
// ProductData.asm.

use core::ffi::c_void;
use core::ptr::{addr_of_mut, null_mut, read_unaligned, write_bytes};

use crate::AnmManager::{
    g_AnmRenderManagerView, g_AsciiManagerView, AnmFloat3View, AnmLoadedView, AnmRenderManagerView,
    AnmVmTimerView, AnmVmView, AsciiManagerView,
};
use crate::AnmVmId::AnmVmIdView;
use crate::Chain::ChainElem;
use crate::EnemySoundQueue::EnemySoundQueueView;
use crate::GameErrorContext::g_GameErrorContext;
use crate::Gui::{g_GuiDifficulty, g_GuiPersistentData};
use crate::InputState::g_FrontEndInput;
use crate::Main::{g_MainSoundOwner, g_MainSupervisorView};
use crate::Platform;
use crate::ScriptViewerWorker::ScriptViewerWorkerView;
use crate::TransitionEffect::{g_GameStartupCounter, StageCreateTransitionEffect};

// ProductData.asm rdata_00046D0AC..00046D054: ending script paths.
pub static g_EndingScriptPaths: [&str; 12] = [
    "e00.msg", "e01.msg", "e02.msg", "e03.msg", "e04.msg", "e05.msg", "e06.msg", "e07.msg",
    "e08.msg", "e09.msg", "e10.msg", "e11.msg",
];

// ProductData.asm rdata_00046CB68 (Shift-JIS decoded to UTF-8):
// "データが壊れています\r\n".
pub static g_EndingDataErrorMessage: &str = "データが壊れています\r\n";

// Ending.hpp: extern EndingView *g_EndingView (target 477700).
pub static mut g_EndingView: *mut EndingView = null_mut();

// ---------------------------------------------------------------------------
// Serialized record helpers (Ending.hpp inline functions)
// ---------------------------------------------------------------------------

// inline unsigned short EndingRecordTime(const unsigned char *p)
pub unsafe fn EndingRecordTime(p: *const u8) -> u16 {
    u16::from_le_bytes([*p, *p.add(1)])
}

// inline int EndingRecordInt(const unsigned char *p, int operand = 0)
pub unsafe fn EndingRecordIntOperand(p: *const u8, operand: i32) -> i32 {
    let address = (p as usize)
        .wrapping_add(4)
        .wrapping_add((operand as u32 as usize).wrapping_mul(4));
    read_unaligned(address as *const i32)
}

pub unsafe fn EndingRecordInt(p: *const u8) -> i32 {
    EndingRecordIntOperand(p, 0)
}

// inline unsigned char *EndingRecordNext(unsigned char *p)
// Retain the original wrapping cursor arithmetic for malformed lengths.
pub unsafe fn EndingRecordNext(p: *mut u8) -> *mut u8 {
    let length = *p.add(3) as usize;
    (p as usize).wrapping_add(4).wrapping_add(length) as *mut u8
}

// File header+4 supplies the first instruction offset (EndingScriptStart).
unsafe fn EndingScriptStart(file: *mut u8) -> *mut u8 {
    let offset = EndingRecordInt(file) as u32 as usize;
    (file as usize).wrapping_add(offset) as *mut u8
}

// Opcodes 8 and 15..17 carry destination, resource and script dwords.
#[repr(C)]
#[derive(Clone, Copy)]
struct EndingAnimationCommand {
    pub time: u16,
    pub opcode: u8,
    pub payloadBytes: u8,
    pub destination: i32,
    pub resource: i32,
    pub script: i32,
}

// ---------------------------------------------------------------------------
// Small helpers
// ---------------------------------------------------------------------------

unsafe fn ending_cstr_bytes<'a>(ptr: *const u8) -> &'a [u8] {
    if ptr.is_null() {
        return &[];
    }
    let mut length = 0usize;
    while *ptr.add(length) != 0 {
        length += 1;
    }
    core::slice::from_raw_parts(ptr, length)
}

unsafe fn ending_copy_stage_file_path(path: &[u8]) {
    let buffer = core::ptr::addr_of_mut!(crate::StageLifecycle::g_StageFilePath) as *mut u8;
    let capacity = crate::StageLifecycle::g_StageFilePath.len();
    *buffer = 0;
    let length = path.len().min(capacity - 1);
    let mut i = 0usize;
    while i < length {
        *buffer.add(i) = path[i];
        i += 1;
    }
    *buffer.add(length) = 0;
}

unsafe fn ending_stage_file_path_string() -> String {
    let buffer = core::ptr::addr_of!(crate::StageLifecycle::g_StageFilePath) as *const u8;
    let bytes = ending_cstr_bytes(buffer);
    String::from_utf8_lossy(bytes).into_owned()
}

unsafe fn ending_view_flags() -> u32 {
    if g_EndingView.is_null() {
        0
    } else {
        (*g_EndingView).flags
    }
}

unsafe fn ending_id_ptr(id: &mut i32) -> *mut AnmVmIdView {
    id as *mut i32 as *mut AnmVmIdView
}

unsafe fn ending_queue_sound_sample(soundId: i32, sample: i32) {
    let sound = core::ptr::addr_of_mut!(g_MainSoundOwner) as *mut EnemySoundQueueView;
    if !sound.is_null() {
        (*sound).QueueSoundSample(soundId, sample);
    }
}

// FrontEnd.cpp: AsciiManagerView::EnsureSelectionVm (target 0x42...).
// TODO(consolidate with FrontEnd.rs): the canonical body lives in FrontEnd.cpp.
unsafe fn ending_ensure_selection_vm(ascii: *mut AsciiManagerView, x: f32, y: f32) -> i32 {
    if ascii.is_null() {
        return 0;
    }
    let position = AnmFloat3View::from_xyz(x, y, 0.0f32);
    let mut vmId = (*ascii).auxiliaryVm89A4;
    if vmId == 0 {
        let asciiAnm = (*ascii).asciiAnm;
        if !asciiAnm.is_null() {
            vmId = (*asciiAnm).CreateVmAtScreenVariant0(6, &position).value;
            (*ascii).auxiliaryVm89A4 = vmId;
        }
    }
    vmId
}

// FrontEnd.cpp: GameQueueScaledSoundCommand (owner: FrontEnd.rs).
pub unsafe fn GameQueueScaledSoundCommand(magnitude: f32) -> i32 {
    crate::FrontEnd::GameQueueScaledSoundCommand(magnitude)
}

// C++ AnmRenderManagerView::DrawTextLeft(vm, color, text) with a raw C string.
// The byte-based DrawTextInner preserves Shift-JIS text bytes without a lossy
// UTF-8 round-trip.
unsafe fn ending_draw_text_left(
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

// ---------------------------------------------------------------------------
// EndingTextVmView
// ---------------------------------------------------------------------------

#[repr(C)]
pub struct EndingTextVmView {
    pub unknown000: i32,
    pub frameTimer: AnmVmTimerView,
    pub instructionTimer: AnmVmTimerView,
    pub waitTimer: AnmVmTimerView,
    // Target construction does not run ID constructors for these word slots.
    pub textIds: [i32; 5],
    pub instruction: *mut u8,
    pub unknown058: [u8; 0x18],
    pub backgroundPath: *const u8,
    pub flags: u32,
    pub textLine: i32,
    pub color: u32,
    pub resources: [*mut AnmLoadedView; 4],
    pub animationIds: [i32; 16],
    pub worker: ScriptViewerWorkerView,
}

// Ordinary shared lookup used by the constructor's three direct consumers.
unsafe fn ResolveEndingTextVm(
    manager: *mut AnmRenderManagerView,
    id: &mut i32,
) -> *mut AnmVmView {
    if manager.is_null() {
        *id = 0;
        return null_mut();
    }
    let vm = (*manager).FindVm(AnmVmIdView::from_value(*id));
    if vm.is_null() {
        *id = 0;
    }
    vm
}

unsafe fn ReleaseEndingTextVm(manager: *mut AnmRenderManagerView, id: &mut i32) {
    if !manager.is_null() {
        let vm = (*manager).FindVm(AnmVmIdView::from_value(*id));
        if !vm.is_null() {
            (*vm).flags35C |= 0x0400_0000u32;
            if (*vm).layerNode.previous.is_null() {
                let mut node = (*vm).layerNode.next;
                while !node.is_null() {
                    let child = (*node).owner as *mut AnmVmView;
                    if !child.is_null() {
                        (*child).flags35C |= 0x0400_0000u32;
                    }
                    node = (*node).next;
                }
            }
        }
    }
    *id = 0;
}

// Text slots already contain IDs; lookup consumes that stored ID value.
unsafe fn ResolveEndingTextSlot(id: *mut i32) -> *mut AnmVmView {
    if id.is_null() {
        return null_mut();
    }
    let manager = g_AnmRenderManagerView;
    if manager.is_null() {
        return null_mut();
    }
    let vm = (*manager).FindVm(AnmVmIdView::from_value(*id));
    if vm.is_null() {
        *id = 0;
    }
    vm
}

// Creation completes before this helper reads the current destination cursor.
unsafe fn PublishEndingAnimation(text: *mut EndingTextVmView, created: AnmVmIdView) {
    let destination = EndingRecordInt((*text).instruction);
    if (0..16).contains(&destination) {
        (*text).animationIds[destination as usize] = created.value;
    }
}

// Web single-threaded stand-in for ScriptViewerWorker.cpp's Stop/Start.
// TODO(ScriptViewerWorker.cpp): replace with the real ScriptViewerWorkerView
// methods when ScriptViewerWorker.rs is ported.
unsafe fn ending_worker_stop(worker: &mut ScriptViewerWorkerView) {
    if !worker.thread.is_null() {
        worker.stopRequested = 1;
        worker.running = 0;
        // No OS thread handle exists in the browser port.
        worker.thread = null_mut();
        worker.entry018 = null_mut();
    }
}

unsafe fn ending_worker_start(
    worker: &mut ScriptViewerWorkerView,
    context: *mut c_void,
    entry: unsafe extern "C" fn() -> i32,
) {
    ending_worker_stop(worker);
    worker.entry018 = entry as usize as *mut c_void;
    worker.running = 1;
    worker.stopRequested = 0;
    // The browser has no worker threads: the load entry runs synchronously so
    // the ending background resource is ready for the next frame.
    let _ = context;
    let _ = entry();
}

impl EndingTextVmView {
    pub fn zeroed() -> Self {
        unsafe { core::mem::MaybeUninit::<EndingTextVmView>::zeroed().assume_init() }
    }

    pub unsafe fn construct_at(this: *mut EndingTextVmView, command: *mut u8) {
        write_bytes(this, 0, 1);
        for i in 0..5usize {
            let ascii = g_AsciiManagerView;
            if ascii.is_null() {
                continue;
            }
            let bank = (*ascii).textAnm;
            let manager = g_AnmRenderManagerView;
            if bank.is_null() || manager.is_null() {
                continue;
            }
            let vm = (*manager).AllocateVm();
            if vm.is_null() {
                continue;
            }
            (*vm).renderLayer = 15;
            (*vm).flags35C |= 0x4000_0000u32;
            (*bank).InitializeVm(vm, i as i32 + 0x42);
            let created = (*manager).AddVmVariant0(vm);
            (*this).textIds[i] = created.value;
            let resolved = ResolveEndingTextVm(manager, &mut (*this).textIds[i]);
            if !resolved.is_null() {
                (*resolved).glyphWidth = 16;
                (*resolved).glyphHeight = 16;
                (*resolved).textFlags360 |= 2;
            }
        }
        (*this).instruction = command;
        (*this).frameTimer.SetCurrent(0);
        (*this).instructionTimer.SetCurrent(0);
        (*this).waitTimer.SetCurrent(0);
        (*this).flags |= 1;
        (*this).color = 0xffffff;
    }

    pub unsafe fn Tick(&mut self) -> i32 {
        if self.Run() != 0 {
            return 1;
        }
        self.frameTimer.Tick();
        0
    }

    // Target40B3A0/192; worker destruction performs the final second Stop.
    pub unsafe fn destroy(&mut self) {
        ending_worker_stop(&mut self.worker);
        let manager = g_AnmRenderManagerView;
        for i in 0..5 {
            ReleaseEndingTextVm(manager, &mut self.textIds[i]);
        }
    }

    // Target40B... Run: observed one stack receiver and RET4.
    pub unsafe fn Run(&mut self) -> i32 {
        let this = self as *mut EndingTextVmView;
        if ((*this).flags & 4) != 0 {
            return 0;
        }
        if (ending_view_flags() & 1) == 0
            && ((*this).flags & 2) == 0
            && (g_FrontEndInput.current & 0x100) != 0
            && ((*this).flags & 1) != 0
        {
            let time = EndingRecordTime((*this).instruction) as i32;
            (*this).instructionTimer.SetCurrent(time);
        }
        while (*this).instructionTimer.current >= EndingRecordTime((*this).instruction) as i32 {
            let opcode = *(*this).instruction.add(2);
            match opcode {
                0 => return -1,
                3 => {
                    if (*this).textLine == 0 {
                        for i in 0..5usize {
                            let vm = ResolveEndingTextSlot(&mut (*this).textIds[i]);
                            let manager = g_AnmRenderManagerView;
                            if !manager.is_null() {
                                ending_draw_text_left(
                                    &mut *manager,
                                    vm,
                                    0xffffff,
                                    b" \0".as_ptr(),
                                );
                            }
                            crate::ResultMenu::ResultMenuPendingThree(ending_id_ptr(
                                &mut (*this).textIds[i],
                            ));
                        }
                        let vm = ResolveEndingTextSlot(&mut (*this).textIds[0]);
                        let decoded = crate::GuiMessageLeaves::Fn00417010((*this).instruction.add(4));
                        let manager = g_AnmRenderManagerView;
                        if !manager.is_null() {
                            ending_draw_text_left(
                                &mut *manager,
                                vm,
                                (*this).color,
                                decoded as *const u8,
                            );
                        }
                        crate::Player::PlayerSetShotVmInterrupt2(
                            &mut (*this).textIds[0] as *mut i32 as *mut u32,
                        );
                        (*this).textLine = (*this).textLine.wrapping_add(1);
                    } else {
                        let line = (*this).textLine;
                        if (0..5).contains(&line) {
                            let mut idView =
                                AnmVmIdView::from_value((*this).textIds[line as usize]);
                            let vm = idView.GetVm();
                            (*this).textIds[line as usize] = idView.value;
                            let decoded =
                                crate::GuiMessageLeaves::Fn00417010((*this).instruction.add(4));
                            let manager = g_AnmRenderManagerView;
                            if !manager.is_null() {
                                ending_draw_text_left(
                                    &mut *manager,
                                    vm,
                                    (*this).color,
                                    decoded as *const u8,
                                );
                            }
                            crate::Player::PlayerSetShotVmInterrupt2(
                                &mut (*this).textIds[line as usize] as *mut i32 as *mut u32,
                            );
                        }
                        // Native i386 INC with low-DWORD wrap before the
                        // signed five-row guard.
                        (*this).textLine =
                            ((*this).textLine as u32).wrapping_add(1) as i32;
                        if (*this).textLine >= 5 {
                            (*this).textLine = 0;
                        }
                    }
                }
                4 => {
                    for i in 0..5usize {
                        crate::ResultMenu::ResultMenuPendingThree(ending_id_ptr(
                            &mut (*this).textIds[i],
                        ));
                    }
                }
                5 => {
                    let recordInt = EndingRecordInt((*this).instruction);
                    if (*this).waitTimer.current <= 0 {
                        (*this).waitTimer.SetCurrent(recordInt);
                    }
                    (*this).waitTimer.Add(-1.0f32);
                    if recordInt < 0 {
                        (*this).waitTimer.SetCurrent(999);
                    }
                    if (g_FrontEndInput.pressed & 0x1001) == 0
                        && (*this).waitTimer.current > 0
                    {
                        if (ending_view_flags() & 1) != 0 {
                            return 0;
                        }
                        if (g_FrontEndInput.current & 0x100) == 0 {
                            return 0;
                        }
                        if (*this).waitTimer.current % 6 != 0 {
                            return 0;
                        }
                        (*this).waitTimer.SetCurrent(0);
                    } else {
                        ending_queue_sound_sample(0, 0);
                        (*this).waitTimer.SetCurrent(0);
                    }
                }
                6 => {
                    let recordInt = EndingRecordInt((*this).instruction);
                    if (*this).waitTimer.current <= 0 {
                        (*this).waitTimer.SetCurrent(recordInt);
                    }
                    (*this).waitTimer.Add(-1.0f32);
                    if (g_FrontEndInput.pressed & 0x1001) == 0
                        && (*this).waitTimer.current > 0
                    {
                        if (ending_view_flags() & 1) != 0 {
                            return 0;
                        }
                        if (g_FrontEndInput.current & 0x100) == 0 {
                            return 0;
                        }
                        if (*this).waitTimer.current % 6 != 0 {
                            return 0;
                        }
                    } else {
                        ending_queue_sound_sample(0, 0);
                    }
                    (*this).waitTimer.SetCurrent(0);
                    (*this).textLine = 0;
                    g_GameStartupCounter = 0;
                }
                7 => {
                    ending_ensure_selection_vm(g_AsciiManagerView, 480.0f32, 392.0f32);
                    let manager = g_AnmRenderManagerView;
                    if !manager.is_null() {
                        let resourceIndex = (EndingRecordInt((*this).instruction) as u32)
                            .wrapping_add(29u32)
                            as i32;
                        (*manager).ReleaseAnm(resourceIndex);
                    }
                    (*this).flags |= 4;
                    (*this).backgroundPath = (*this).instruction.add(8);
                    ending_worker_start(
                        &mut (*this).worker,
                        this as *mut c_void,
                        EndingLoadAnimationCallback,
                    );
                    (*this).instruction = EndingRecordNext((*this).instruction);
                    return 0;
                }
                // Creation may change instruction; resolve its destination
                // afterwards.
                8 => {
                    let destination = EndingRecordInt((*this).instruction);
                    if (0..16).contains(&destination) {
                        let oldId = (*this).animationIds[destination as usize];
                        let manager = g_AnmRenderManagerView;
                        if !manager.is_null() {
                            (*manager).MarkVmForDeletion(AnmVmIdView::from_value(oldId));
                        }
                        (*this).animationIds[destination as usize] = 0;
                    }
                    let command =
                        read_unaligned((*this).instruction as *const EndingAnimationCommand);
                    let created = ending_create_animation(this, &command);
                    PublishEndingAnimation(this, created);
                }
                15 => {
                    if g_GuiDifficulty == 1 {
                        ending_difficulty_animation(this);
                    }
                }
                16 => {
                    if g_GuiDifficulty == 2 {
                        ending_difficulty_animation(this);
                    }
                }
                17 => {
                    if g_GuiDifficulty == 3 {
                        ending_difficulty_animation(this);
                    }
                }
                9 => {
                    (*this).color = EndingRecordInt((*this).instruction) as u32;
                }
                10 => {
                    let pathPtr = (*this).instruction.add(4);
                    let pathBytes = ending_cstr_bytes(pathPtr);
                    let pathStr = String::from_utf8_lossy(pathBytes).into_owned();
                    crate::GameManager::FrontEndLoadMusic(0, &pathStr);
                    if pathBytes == b"bgm/th10_13.wav" {
                        crate::GameManager::FrontEndPlayMusic(0, 15);
                    } else {
                        crate::GameManager::FrontEndPlayMusic(0, 16);
                    }
                }
                11 => {
                    GameQueueScaledSoundCommand(3.0f32);
                    (*this).flags &= !1u32;
                }
                12 => {
                    let manager = g_AnmRenderManagerView;
                    for i in 0..5usize {
                        if !manager.is_null() {
                            (*manager).MarkVmForDeletion(AnmVmIdView::from_value(
                                (*this).textIds[i],
                            ));
                        }
                        (*this).textIds[i] = 0;
                    }
                    let pathPtr = (*this).instruction.add(4);
                    let pathBytes = ending_cstr_bytes(pathPtr);
                    let pathStr = String::from_utf8_lossy(pathBytes).into_owned();
                    let loaded = if g_EndingView.is_null() {
                        null_mut()
                    } else {
                        (*g_EndingView).LoadScript(&pathStr)
                    };
                    if loaded.is_null() {
                        return -1;
                    }
                    write_bytes(this, 0, 1);
                    (*this).instruction = EndingScriptStart(loaded);
                    (*this).frameTimer.SetCurrent(0);
                    (*this).instructionTimer.SetCurrent(0);
                    (*this).waitTimer.SetCurrent(0);
                    (*this).color = 0xffffff;
                    (*this).flags |= 2;
                    continue;
                }
                13 => {
                    StageCreateTransitionEffect(
                        0x31,
                        0,
                        EndingRecordInt((*this).instruction),
                        0,
                        0,
                        0,
                    );
                }
                14 => {
                    StageCreateTransitionEffect(
                        0x31,
                        5,
                        EndingRecordInt((*this).instruction),
                        0,
                        0,
                        0,
                    );
                }
                _ => {}
            }
            (*this).instruction = EndingRecordNext((*this).instruction);
        }
        (*this).instructionTimer.Tick();
        0
    }

    // Target40B480/106: load first, then release the previous buffer even on
    // failure.
    pub unsafe fn LoadAnimation(&mut self) -> i32 {
        let this = self as *mut EndingTextVmView;
        let path = (*this).backgroundPath;
        let pathBytes = ending_cstr_bytes(path);
        ending_copy_stage_file_path(pathBytes);
        let manager = g_AnmRenderManagerView;
        if manager.is_null() {
            return 0;
        }
        let pathStr = ending_stage_file_path_string();
        let index =
            read_unaligned((*this).instruction.add(4) as *const i32).wrapping_add(29);
        let bank = (*manager).PreloadAnm(index, &pathStr);
        let slot = EndingRecordInt((*this).instruction);
        if (0..4).contains(&slot) {
            (*this).resources[slot as usize] = bank;
        }
        (*this).flags &= !4u32;
        let ascii = g_AsciiManagerView;
        if !ascii.is_null() {
            let id = &mut (*ascii).auxiliaryVm89A4 as *mut i32;
            crate::VmIdInterrupt::EnemyMarkPendingInterrupt(id);
            *id = 0;
        }
        0
    }
}

impl Drop for EndingTextVmView {
    fn drop(&mut self) {
        unsafe {
            self.destroy();
        }
    }
}

unsafe fn ending_create_animation(
    text: *mut EndingTextVmView,
    command: *const EndingAnimationCommand,
) -> AnmVmIdView {
    let command = &*command;
    let resourceIndex = command.resource;
    if (0..4).contains(&resourceIndex) {
        let resource = (*text).resources[resourceIndex as usize];
        if !resource.is_null() {
            return (*resource).CreateVmVariant0(command.script, 15);
        }
    }
    AnmVmIdView::new()
}

unsafe fn ending_difficulty_animation(text: *mut EndingTextVmView) {
    let destination = EndingRecordInt((*text).instruction);
    if (0..16).contains(&destination) {
        let mut idView = AnmVmIdView::from_value((*text).animationIds[destination as usize]);
        idView.Release();
        (*text).animationIds[destination as usize] = idView.value;
    }
    let command = read_unaligned((*text).instruction as *const EndingAnimationCommand);
    let created = ending_create_animation(text, &command);
    PublishEndingAnimation(text, created);
}

pub unsafe extern "C" fn EndingLoadAnimationCallback() -> i32 {
    if !g_EndingView.is_null() && !(*g_EndingView).text.is_null() {
        (*(*g_EndingView).text).LoadAnimation();
    }
    0
}

// ---------------------------------------------------------------------------
// EndingView
// ---------------------------------------------------------------------------

#[repr(C)]
pub struct EndingView {
    pub flags000: u32,
    pub unknown004: u32,
    pub updateTask: *mut ChainElem,
    pub drawTask: *mut ChainElem,
    pub unknown010: u32,
    pub scriptData: *mut u8,
    pub text: *mut EndingTextVmView,
    pub endingIndex: i32,
    pub flags: u32,
    pub skipCounter: i32,
    // Web port ownership length for the leaked Box<[u8]> behind scriptData;
    // appended after the original fields so their offsets stay intact.
    pub scriptDataLength: usize,
}

impl EndingView {
    pub fn zeroed() -> Self {
        unsafe { core::mem::MaybeUninit::<EndingView>::zeroed().assume_init() }
    }

    // Ending.hpp inline constructor: memset(this, 0, sizeof(*this));
    // flags000 |= 2; g_EndingView = this;
    pub unsafe fn construct_at(this: *mut EndingView) {
        write_bytes(this, 0, 1);
        (*this).flags000 |= 2;
        g_EndingView = this;
    }

    unsafe fn free_script_data(&mut self) {
        if !self.scriptData.is_null() {
            let slice = core::ptr::slice_from_raw_parts_mut(self.scriptData, self.scriptDataLength);
            drop(Box::from_raw(slice));
            self.scriptData = null_mut();
        }
        self.scriptDataLength = 0;
    }

    unsafe fn store_script_data(&mut self, data: Vec<u8>) -> *mut u8 {
        let mut boxed: Box<[u8]> = data.into_boxed_slice();
        let len = boxed.len();
        let raw = boxed.as_mut_ptr();
        core::mem::forget(boxed);
        self.scriptData = raw;
        self.scriptDataLength = len;
        raw
    }

    // Target40B480/106: load first, then release the previous buffer even on
    // failure.
    pub unsafe fn LoadScript(&mut self, path: &str) -> *mut u8 {
        ending_copy_stage_file_path(path.as_bytes());
        let loaded = crate::FileSystem::OpenFile(path, None, 0);
        self.free_script_data();
        match loaded {
            Some(data) => self.store_script_data(data),
            None => {
                self.scriptData = null_mut();
                self.scriptDataLength = 0;
                null_mut()
            }
        }
    }

    pub unsafe fn Initialize(&mut self) -> i32 {
        let this = self as *mut EndingView;
        let chain = crate::Chain::g_Chain;

        // Update task (target 0x...): new ChainElem with flags | 3.
        let update = Box::into_raw(Box::new(ChainElem {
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
        ChainElem::construct_at(update);
        (*update).flags |= 3;
        (*update).callback = Some(EndingUpdateCallback);
        (*update).addedCallback = None;
        (*update).deletedCallback = None;
        (*update).arg = this as *mut c_void;
        if !chain.is_null() {
            (*chain).AddToCalcChain(update, 28);
        }
        (*this).updateTask = update;

        // Draw task: heapAllocated + pendingRemoval flags, callback Fn0040BA80
        // (which simply returns 1; DecomphelpLeafAccessors.cpp is unported).
        let draw = Box::into_raw(Box::new(ChainElem {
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
        ChainElem::construct_at(draw);
        (*draw).flags |= 1;
        (*draw).flags |= 2;
        (*draw).callback = Some(ending_draw_callback);
        (*draw).addedCallback = None;
        (*draw).deletedCallback = None;
        (*draw).arg = this as *mut c_void;
        if !chain.is_null() {
            (*chain).AddToDrawChain(draw, 6);
        }
        (*this).drawTask = draw;

        // Auxiliary selection VM.
        let ascii = g_AsciiManagerView;
        if !ascii.is_null() {
            let auxPtr = &mut (*ascii).auxiliaryVm89A4 as *mut i32;
            if *auxPtr == 0 {
                let resource = (*ascii).asciiAnm;
                if !resource.is_null() {
                    let position = AnmFloat3View::from_xyz(480.0f32, 392.0f32, 0.0f32);
                    *auxPtr = (*resource).CreateVmAtScreenVariant0(6, &position).value;
                }
            }
        }

        // EndingGameCountersView overlays g_GameScoreState:
        // character +0x28, shotType +0x2c, difficulty +0x34, continueState +0x50.
        let counters =
            core::ptr::addr_of_mut!(crate::GameScoreState::g_GameScoreState) as *const u8;
        let character = read_unaligned(counters.add(0x28) as *const i32);
        let shotType = read_unaligned(counters.add(0x2c) as *const i32);
        let difficulty = read_unaligned(counters.add(0x34) as *const i32);
        let continueState = read_unaligned(counters.add(0x50) as *const i32);
        let mut endingIndex = character.wrapping_mul(3).wrapping_add(shotType);
        if continueState == 0 && difficulty >= 1 {
            endingIndex = endingIndex.wrapping_add(6);
        }
        (*this).endingIndex = endingIndex;

        // EndingUnlocksView overlays g_GuiPersistentData:
        // seen[12] at +0x1d882, alternateSeen at +0x1d88e.
        let unlocks = g_GuiPersistentData;
        let mut seenValue: u8 = 0;
        let mut alternateSeen: u8 = 0;
        if !unlocks.is_null() {
            if (0..12).contains(&endingIndex) {
                seenValue = *unlocks.add(0x1d882 + endingIndex as usize);
            }
            alternateSeen = *unlocks.add(0x1d88e);
        }
        if seenValue == 0 {
            (*this).flags |= 1;
        }
        if alternateSeen == 0 {
            (*this).flags |= 2;
        }
        if !unlocks.is_null() {
            if (0..12).contains(&endingIndex) {
                *unlocks.add(0x1d882 + endingIndex as usize) = 1;
            }
            if endingIndex >= 6 {
                *unlocks.add(0x1d88e) = 1;
            }
        }

        if !(0..12).contains(&endingIndex) {
            (*addr_of_mut!(g_GameErrorContext)).Log(g_EndingDataErrorMessage);
            return -1;
        }
        let scriptPath = g_EndingScriptPaths[endingIndex as usize];
        ending_copy_stage_file_path(scriptPath.as_bytes());
        match crate::FileSystem::OpenFile(scriptPath, None, 0) {
            Some(data) => {
                if data.len() < 4 {
                    (*addr_of_mut!(g_GameErrorContext)).Log(g_EndingDataErrorMessage);
                    return -1;
                }
                let raw = (*this).store_script_data(data);
                let start = EndingScriptStart(raw);
                let text = Box::into_raw(Box::new(EndingTextVmView::zeroed()));
                EndingTextVmView::construct_at(text, start);
                (*this).text = text;
                0
            }
            None => {
                (*addr_of_mut!(g_GameErrorContext)).Log(g_EndingDataErrorMessage);
                -1
            }
        }
    }

    pub unsafe fn Update(&mut self) -> i32 {
        let text = self.text;
        if !text.is_null() && (*text).Tick() != 0 {
            let supervisor = addr_of_mut!(g_MainSupervisorView);
            (*supervisor).nextGameMode = if ((*supervisor).flags & 0x1000) != 0 { 2 } else { 15 };
            return 1;
        }
        // The native ending frame gate uses a wrapping 32-bit INC before the
        // signed modulo-twelve skip check.
        let nextSkipBits = (self.skipCounter as u32).wrapping_add(1);
        self.skipCounter = nextSkipBits as i32;
        if !text.is_null() {
            let textFlags = (*text).flags;
            if (textFlags & 4) == 0
                && (self.flags & 2) == 0
                && (textFlags & 2) != 0
                && (g_FrontEndInput.current & 0x100) != 0
            {
                if self.skipCounter % 12 != 0 {
                    return 6;
                }
            }
        }
        1
    }
}

impl Drop for EndingView {
    fn drop(&mut self) {
        unsafe {
            let supervisor = addr_of_mut!(g_MainSupervisorView);
            let chain = crate::Chain::g_Chain;
            let task = self.updateTask;
            if !task.is_null() {
                Platform::EnterCriticalSection(&mut (*supervisor).criticalSections[0]);
                (*supervisor).criticalSectionLockCounts[0] =
                    (*supervisor).criticalSectionLockCounts[0].wrapping_add(1);
                if !chain.is_null() {
                    (*chain).UnregisterElem(task);
                }
                Platform::LeaveCriticalSection(&mut (*supervisor).criticalSections[0]);
                (*supervisor).criticalSectionLockCounts[0] =
                    (*supervisor).criticalSectionLockCounts[0].wrapping_sub(1);
            }
            let task = self.drawTask;
            let chain = crate::Chain::g_Chain;
            if !task.is_null() {
                Platform::EnterCriticalSection(&mut (*supervisor).criticalSections[0]);
                (*supervisor).criticalSectionLockCounts[0] =
                    (*supervisor).criticalSectionLockCounts[0].wrapping_add(1);
                if !chain.is_null() {
                    (*chain).UnregisterElem(task);
                }
                Platform::LeaveCriticalSection(&mut (*supervisor).criticalSections[0]);
                (*supervisor).criticalSectionLockCounts[0] =
                    (*supervisor).criticalSectionLockCounts[0].wrapping_sub(1);
            }
            let manager = g_AnmRenderManagerView;
            if !manager.is_null() {
                (*manager).ReleaseSurface(0);
            }
            if !self.text.is_null() {
                drop(Box::from_raw(self.text));
                self.text = null_mut();
            }
            if !manager.is_null() {
                (*manager).ReleaseAnm(29);
                (*manager).ReleaseAnm(30);
                (*manager).ReleaseAnm(31);
                (*manager).ReleaseAnm(32);
            }
            self.free_script_data();
            self.scriptData = null_mut();
            g_EndingView = null_mut();
            g_GameStartupCounter = 0;
        }
    }
}

unsafe extern "C" fn ending_draw_callback(_arg: *mut c_void) -> i32 {
    // th10::leaf::Fn0040BA80 (DecomphelpLeafAccessors.cpp, unported) returns 1.
    1
}

pub unsafe fn EndingCreate() -> *mut EndingView {
    let ending = Box::into_raw(Box::new(EndingView::zeroed()));
    EndingView::construct_at(ending);
    if (*ending).Initialize() != 0 {
        EndingDelete(ending);
        return null_mut();
    }
    ending
}

pub unsafe fn EndingDelete(ending: *mut EndingView) {
    if !ending.is_null() {
        drop(Box::from_raw(ending));
    }
}

pub unsafe extern "C" fn EndingUpdateCallback(ending: *mut c_void) -> i32 {
    if ending.is_null() {
        return 0;
    }
    (*(ending as *mut EndingView)).Update()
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
    fn record_helpers_read_time_and_ints() {
        let mut record = [0u8; 16];
        record[0] = 0x34;
        record[1] = 0x12;
        record[2] = 8;
        record[3] = 12;
        record[4..8].copy_from_slice(&(-7i32).to_le_bytes());
        record[8..12].copy_from_slice(&(123456i32).to_le_bytes());
        let p = record.as_ptr();
        unsafe {
            assert_eq!(EndingRecordTime(p), 0x1234);
            assert_eq!(EndingRecordInt(p), -7);
            assert_eq!(EndingRecordIntOperand(p, 1), 123456);
            let next = EndingRecordNext(p as *mut u8);
            assert_eq!(next as usize, p as usize + 4 + 12);
        }
    }

    #[test]
    fn script_start_uses_header_offset() {
        let mut file = [0u8; 32];
        // EndingScriptStart reads the offset through EndingRecordInt (+4).
        file[4..8].copy_from_slice(&16i32.to_le_bytes());
        let p = file.as_mut_ptr();
        unsafe {
            let start = EndingScriptStart(p);
            assert_eq!(start as usize, p as usize + 16);
        }
    }

    #[test]
    fn animation_command_layout() {
        assert_eq!(core::mem::size_of::<EndingAnimationCommand>(), 16);
        assert_eq!(core::mem::offset_of!(EndingAnimationCommand, destination), 4);
        assert_eq!(core::mem::offset_of!(EndingAnimationCommand, resource), 8);
        assert_eq!(core::mem::offset_of!(EndingAnimationCommand, script), 12);
    }

    #[test]
    fn constructor_publishes_ending_view() {
        let _guard = lock();
        unsafe {
            let previous = g_EndingView;
            let mut ending = EndingView::zeroed();
            let ptr = &mut ending as *mut EndingView;
            EndingView::construct_at(ptr);
            assert_eq!(ending.flags000, 2);
            assert_eq!(g_EndingView, ptr);
            // Avoid Drop clobbering unrelated test state through the destructor.
            core::mem::forget(ending);
            g_EndingView = previous;
        }
    }

    #[test]
    fn update_selects_next_mode_from_supervisor_flag() {
        let _guard = lock();
        unsafe {
            let previous_ending = g_EndingView;
            let previous_input = g_FrontEndInput.current;
            let previous_next = g_MainSupervisorView.nextGameMode;
            let previous_flags = g_MainSupervisorView.flags;

            // Record with time 0 and opcode 0 makes Run return -1 -> Tick 1.
            static mut TERMINATE_RECORD: [u8; 8] = [0; 8];
            let mut ending = EndingView::zeroed();
            let endingPtr = &mut ending as *mut EndingView;
            EndingView::construct_at(endingPtr);
            let text = Box::into_raw(Box::new(EndingTextVmView::zeroed()));
            (*text).instruction = core::ptr::addr_of_mut!(TERMINATE_RECORD) as *mut u8;
            (*text).flags = 0;
            ending.text = text;

            g_FrontEndInput.current = 0;
            g_MainSupervisorView.flags = 0;
            g_MainSupervisorView.nextGameMode = 0;
            assert_eq!(ending.Update(), 1);
            assert_eq!(g_MainSupervisorView.nextGameMode, 15);

            g_MainSupervisorView.flags = 0x1000;
            g_MainSupervisorView.nextGameMode = 0;
            assert_eq!(ending.Update(), 1);
            assert_eq!(g_MainSupervisorView.nextGameMode, 2);

            // Restore globals before drop (drop resets g_EndingView/counter).
            g_FrontEndInput.current = previous_input;
            g_MainSupervisorView.nextGameMode = previous_next;
            g_MainSupervisorView.flags = previous_flags;
            ending.text = null_mut();
            drop(Box::from_raw(text));
            g_EndingView = previous_ending;
            core::mem::forget(ending);
        }
    }

    #[test]
    fn update_skip_counter_modulo_twelve() {
        let _guard = lock();
        unsafe {
            let previous_ending = g_EndingView;
            let previous_input = g_FrontEndInput.current;

            static mut WAIT_RECORD: [u8; 8] = [0; 8];
            // time = 1000 -> Run's while loop is skipped, Run returns 0.
            WAIT_RECORD[0] = 0xe8;
            WAIT_RECORD[1] = 0x03;

            let mut ending = EndingView::zeroed();
            let endingPtr = &mut ending as *mut EndingView;
            EndingView::construct_at(endingPtr);
            let text = Box::into_raw(Box::new(EndingTextVmView::zeroed()));
            (*text).instruction = core::ptr::addr_of_mut!(WAIT_RECORD) as *mut u8;
            (*text).flags = 2;
            ending.text = text;
            ending.flags = 0;
            ending.skipCounter = 0;
            g_FrontEndInput.current = 0x100;
            g_EndingView = endingPtr;

            assert_eq!(ending.Update(), 6); // skipCounter 1
            ending.skipCounter = 11;
            assert_eq!(ending.Update(), 1); // skipCounter 12
            // flags & 4 on text disables the skip gate.
            (*text).flags = 6;
            ending.skipCounter = 0;
            assert_eq!(ending.Update(), 1);
            // ending.flags & 2 also disables it.
            (*text).flags = 2;
            ending.flags = 2;
            ending.skipCounter = 0;
            assert_eq!(ending.Update(), 1);

            g_FrontEndInput.current = previous_input;
            ending.text = null_mut();
            drop(Box::from_raw(text));
            g_EndingView = previous_ending;
            core::mem::forget(ending);
        }
    }

    #[cfg(target_pointer_width = "32")]
    #[test]
    fn ending_text_layout_matches_native_32bit() {
        assert_eq!(core::mem::size_of::<EndingTextVmView>(), 0xec);
        assert_eq!(
            core::mem::offset_of!(EndingTextVmView, instructionTimer),
            0x18
        );
        assert_eq!(core::mem::offset_of!(EndingTextVmView, textIds), 0x40);
        assert_eq!(core::mem::offset_of!(EndingTextVmView, instruction), 0x54);
        assert_eq!(
            core::mem::offset_of!(EndingTextVmView, backgroundPath),
            0x70
        );
        assert_eq!(core::mem::offset_of!(EndingTextVmView, flags), 0x74);
        assert_eq!(core::mem::offset_of!(EndingTextVmView, resources), 0x80);
        assert_eq!(core::mem::offset_of!(EndingTextVmView, animationIds), 0x90);
        assert_eq!(core::mem::offset_of!(EndingTextVmView, worker), 0xd0);

        assert_eq!(core::mem::offset_of!(EndingView, scriptData), 0x14);
        assert_eq!(core::mem::offset_of!(EndingView, text), 0x18);
        assert_eq!(core::mem::offset_of!(EndingView, endingIndex), 0x1c);
        assert_eq!(core::mem::offset_of!(EndingView, flags), 0x20);
        assert_eq!(core::mem::offset_of!(EndingView, skipCounter), 0x24);
    }
}
